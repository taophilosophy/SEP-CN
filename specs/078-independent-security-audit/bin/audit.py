#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""独立全量安全审计器（specs/078）。

设计原则：
- 零外部扫描器依赖：仅用标准库 ast / tomllib / json / re。
- 分层可判定：L1 Python AST、L2 Rust 结构、L3 CI YAML、L4 供应链、L5 密钥熵、L6 shell/PS。
- 规则数据与引擎分离：危险 API 名称/正则集中在 bin/signatures.json。
- 精度优先：只报「可判定为缺陷或需人工判定的候选」，不把语言惯用法当漏洞。
- 只读：不写任何被审计文件。

用法：
  python specs/078-independent-security-audit/bin/audit.py
  python specs/078-independent-security-audit/bin/audit.py --secrets-all   # 全文本密钥扫描
"""

from __future__ import annotations

import argparse
import ast
import hashlib
import json
import math
import re
import subprocess
import sys
import tomllib
from dataclasses import asdict, dataclass, field
from pathlib import Path

HERE = Path(__file__).resolve().parent
SIGNATURES = json.loads((HERE / "signatures.json").read_text(encoding="utf-8"))

SEVERITY_ORDER = {"high": 0, "medium": 1, "low": 2, "info": 3}

# 规则级默认处置：人工已复核各类命中（见 results/report.md §4）。
# CONFIRMED_DEFECT 的规则在报告里逐条给修复建议；ACCEPTED_RISK 给威胁模型理由。
RULE_DISPOSITION = {
    "PY-PATH-WRITE": "ACCEPTED_RISK",
    "PY-PATH-WRITE-GUARDED": "ACCEPTED_RISK",
    "PY-SINK-SUBPROCESS-RUN": "ACCEPTED_RISK",
    "PY-SINK-SUBPROCESS-POPEN": "ACCEPTED_RISK",
    "PY-SINK-EXEC": "ACCEPTED_RISK",
    "PY-SINK-__IMPORT__": "FALSE_POSITIVE",
    "PY-TASK-SLUG-JOIN": "CONFIRMED_DEFECT",
    "RS-TASK-SLUG-JOIN": "CONFIRMED_DEFECT",
    "RS-ZH-ABS-WRITE": "CONFIRMED_DEFECT",
    "RS-UNWRAP": "ACCEPTED_RISK",
    "RS-EXPECT": "ACCEPTED_RISK",
    "RS-FS-WRITE": "ACCEPTED_RISK",
    "RS-ENV": "ACCEPTED_RISK",
    "PS-REMOVE-VAR": "ACCEPTED_RISK",
    "CI-EXPR-TRUSTED": "ACCEPTED_RISK",
    "SEC-HIGH-ENTROPY": "FALSE_POSITIVE",
}


@dataclass
class Finding:
    rule_id: str
    cwe: str
    severity: str
    file: str
    line: int
    snippet: str
    rationale: str
    disposition: str = "NEEDS_REVIEW"
    layer: str = ""
    extra: dict = field(default_factory=dict)


CODE_EXTS = {".py", ".rs", ".sh", ".ps1", ".yml", ".yaml", ".toml"}
TEXT_EXTS = {".json", ".jsonl", ".ndjson", ".txt", ".md", ".tsv", ".csv", ".tbx", ".cff", ".cfg", ".ini"}
CONTENT_EXTS = {".html", ".js", ".css"}
EXCLUDE_DIRS = {"html", "node_modules", "target", ".git", "_site", "public", "en", "zh", ".venv", "__pycache__"}
CONTENT_DIRS = {"html", "en", "zh"}
TEXT_SCOPE_DIRS = (".github", ".specify", "baseline", "journal", "rules", "specs", "tasks", "tools", "sep-core")


def _git_files(root: Path) -> list[str]:
    try:
        out = subprocess.run(["git", "-C", str(root), "ls-files", "-z"],
                             check=True, capture_output=True).stdout
        return [n for n in out.decode("utf-8").split("\0") if n]
    except (subprocess.CalledProcessError, FileNotFoundError):
        return [str(p.relative_to(root)).replace("\\", "/") for p in root.rglob("*") if p.is_file()]


def collect_files(root: Path, with_text: bool, include_content: bool = False) -> tuple[list[Path], list[Path]]:
    """返回 (代码/配置文件, 仅密钥扫描的文本数据文件)。"""
    code, text = [], []
    for n in _git_files(root):
        p = Path(n)
        if any(part in EXCLUDE_DIRS for part in p.parts):
            if not (include_content and p.suffix.lower() in (TEXT_EXTS | CONTENT_EXTS)
                    and any(part in CONTENT_DIRS for part in p.parts)):
                continue
        ext = p.suffix.lower()
        if ext in CODE_EXTS:
            code.append(root / p)
        elif with_text and (ext in TEXT_EXTS or (include_content and ext in CONTENT_EXTS)):
            text.append(root / p)
    return sorted(code), sorted(text)


def read_text(p: Path) -> str:
    try:
        return p.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return ""


# ---------------------------------------------------------------------------
# L1 Python AST
# ---------------------------------------------------------------------------

def dotted_name(node: ast.AST) -> str:
    parts = []
    while isinstance(node, ast.Attribute):
        parts.append(node.attr)
        node = node.value
    if isinstance(node, ast.Name):
        parts.append(node.id)
    elif isinstance(node, ast.Call):
        return ""
    return ".".join(reversed(parts))


def _literal(node: ast.AST) -> bool:
    if isinstance(node, (ast.Constant, ast.List, ast.Tuple, ast.Set, ast.Dict)):
        return True
    if isinstance(node, ast.JoinedStr):
        return False
    if isinstance(node, ast.BinOp) and isinstance(node.op, (ast.Add, ast.Mod)):
        return _literal(node.left) and _literal(node.right)
    if isinstance(node, ast.UnaryOp):
        return _literal(node.operand)
    return False


def _module_constants(tree: ast.Module) -> set[str]:
    """收集模块级「由字面量/常量拼接」赋值的名字，如 ROOT、PROGRESS_LOG、MU。

    这类名字在调用点看似变量，实际是脚本内固定配置，不构成外部输入。
    """
    consts: set[str] = set()
    for node in tree.body:
        if isinstance(node, ast.Assign) and len(node.targets) == 1 and isinstance(node.targets[0], ast.Name):
            name = node.targets[0].id
            if _const_expr(node.value, consts):
                consts.add(name)
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name) and node.value:
            if _const_expr(node.value, consts):
                consts.add(node.target.id)
    return consts


def _const_expr(node: ast.AST, consts: set[str]) -> bool:
    """是否为「字面量或已知常量」构成的表达式（允许 os.path.join / Path 组合）。"""
    if isinstance(node, ast.Constant):
        return True
    if isinstance(node, ast.Name):
        return node.id in consts or node.id in {"__file__", "ROOT", "REPO", "REPO_ROOT", "HERE"}
    if isinstance(node, ast.BinOp) and isinstance(node.op, (ast.Add, ast.Mod)):
        return _const_expr(node.left, consts) and _const_expr(node.right, consts)
    if isinstance(node, ast.JoinedStr):
        return all(_const_expr(v, consts) for v in node.values if not isinstance(v, ast.FormattedValue))
    if isinstance(node, ast.Call):
        fn = dotted_name(node.func)
        if fn in {"os.path.join", "os.path.dirname", "os.path.abspath", "os.path.normpath",
                  "os.path.realpath", "str", "Path"}:
            return all(_const_expr(a, consts) for a in node.args)
    return False


def _kw_is(call: ast.Call, name: str, want: bool) -> bool:
    for kw in call.keywords:
        if kw.arg == name and isinstance(kw.value, ast.Constant) and isinstance(kw.value.value, bool):
            return bool(kw.value.value) is want
    return False


SENSITIVE_NAME_RE = re.compile(
    r"(^|_)(password|passwd|pwd|secret|token|api_?key|apikey|access_?key|private_?key|"
    r"credential|auth|jwt|session_?key|client_?secret)($|_)", re.I)
CONTAINMENT_RE = re.compile(
    r"contained_path|relative_to|is_relative_to|realpath|resolve\(\)|commonpath|safe_key|_contained"
)
# 上游内容派生的路径标识：只有这类变量才把「无包含性校验的写入」升为 medium。
UPSTREAM_PATH_RE = re.compile(
    r"\b(rel(path)?|href|src|asset|link|url|upstream|remote|filename|fname)\b", re.I)


def _sensitive_name(name: str) -> bool:
    return bool(SENSITIVE_NAME_RE.search(name))


def _in_secret_context(text: str, line: int) -> bool:
    lines = text.splitlines()[max(0, line - 4):line + 2]
    return bool(SENSITIVE_NAME_RE.search(" ".join(lines)))


def _write_sink(name: str, simple: str) -> bool:
    """只把「写入/删除」类路径操作当候选；纯读取不算安全缺陷。"""
    return name in {
        "os.replace", "os.rename", "shutil.copy", "shutil.copy2", "shutil.move",
        "shutil.rmtree", "os.remove", "os.unlink", "extractall",
    } or simple in {"write_text", "write_bytes"} or (
        name == "open" and False  # open 的写模式在 AST 中另行判定
    )


def _open_is_write(node: ast.Call) -> bool:
    mode = None
    if len(node.args) >= 2 and isinstance(node.args[1], ast.Constant):
        mode = node.args[1].value
    for kw in node.keywords:
        if kw.arg == "mode" and isinstance(kw.value, ast.Constant):
            mode = kw.value.value
    return isinstance(mode, str) and any(ch in mode for ch in "wax+")


def check_python_ast(path: Path, text: str) -> list[Finding]:
    findings: list[Finding] = []
    try:
        tree = ast.parse(text, filename=str(path))
    except SyntaxError as e:
        findings.append(Finding(
            rule_id="PY-SYNTAX", cwe="N/A", severity="info", file=str(path),
            line=e.lineno or 0, snippet=(e.text or "").strip()[:160],
            rationale=f"源码无法解析（{e.msg}），未进入 AST 审计面，需人工确认；不静默跳过。",
            layer="L1"))
        return findings

    sinks = SIGNATURES["python_sinks"]
    safe = set(SIGNATURES["python_safe_names"])
    tls = SIGNATURES["python_tls"]
    unverified_factory = "".join(tls["unverified_factory_parts"])
    verify_kw = tls["verify_keyword"]
    mktemp = tls["tempfile_mktemp"]
    has_containment = bool(CONTAINMENT_RE.search(text))
    consts = _module_constants(tree)

    aliases: dict[str, str] = {}
    for node in ast.walk(tree):
        if isinstance(node, ast.ImportFrom) and node.module:
            for a in node.names:
                aliases[a.asname or a.name] = f"{node.module}.{a.name}"
        elif isinstance(node, ast.Import):
            for a in node.names:
                aliases[a.asname or a.name] = a.name

    for node in ast.walk(tree):
        if not isinstance(node, ast.Call):
            continue
        name = aliases.get(dotted_name(node.func), dotted_name(node.func))
        if name in safe:
            continue
        src = (ast.get_source_segment(text, node) or "")[:200]

        hit = sinks.get(name)
        if hit:
            cwe, sev, title = hit["cwe"], hit["severity"], hit["title"]
            literal_arg = bool(node.args) and _literal(node.args[0])
            if name in ("__import__", "importlib.import_module") and literal_arg:
                sev, title = "info", title + "（实参为字面量，安全）"
            elif name.startswith("subprocess."):
                shell = _kw_is(node, "shell", True)
                non_literal = not all(_literal(a) for a in node.args)
                if not shell and not non_literal:
                    continue
                sev = "high" if shell else "low"
                title += "（shell 解释执行）" if shell else "（参数含非字面量，未用 shell）"
            elif name in ("eval", "exec", "compile") and literal_arg:
                sev, title = "low", title + "（实参为字面量，仍建议移除）"
            elif name in ("eval", "exec", "compile"):
                # 含变量时按「是否出现外部输入标识」分档：可远程触达才 high
                external = bool(re.search(
                    r"\b(input|argv|environ|request|response|resp|body|payload|raw|data|text|"
                    r"content|urlopen|read\(\)|recv|stdin)\b", src, re.I))
                sev = "high" if external else "medium"
                title += "（实参含变量）" if external else "（实参含变量，未见外部输入标识）"
            findings.append(Finding(
                rule_id="PY-SINK-" + name.upper().replace(".", "-"),
                cwe=cwe, severity=sev, file=str(path), line=node.lineno, snippet=src,
                rationale=f"{title}。静态可见实参{'为字面量' if literal_arg else '含变量/表达式'}；"
                          f"须判定该值是否外部可控。", layer="L1"))

        if name == unverified_factory:
            findings.append(Finding(
                rule_id="PY-TLS-UNVERIFIED", cwe="CWE-295", severity="high",
                file=str(path), line=node.lineno, snippet=src,
                rationale="创建未校验证书的 TLS 上下文，可被中间人攻击。", layer="L1"))

        if isinstance(node.func, ast.Attribute) and node.func.attr in (
                "urlopen", "get", "post", "request", "head", "put", "delete") \
                and _kw_is(node, verify_kw, False):
            findings.append(Finding(
                rule_id="PY-TLS-VERIFY-OFF", cwe="CWE-295", severity="high",
                file=str(path), line=node.lineno, snippet=src,
                rationale="HTTP 客户端关闭证书校验，可被中间人攻击。", layer="L1"))

        simple = node.func.attr if isinstance(node.func, ast.Attribute) else (
            node.func.id if isinstance(node.func, ast.Name) else "")
        is_write = _write_sink(name, simple) or (name == "open" and _open_is_write(node))

        if is_write and node.args and not _literal(node.args[0]) and not _const_expr(node.args[0], consts):
            if has_containment:
                findings.append(Finding(
                    rule_id="PY-PATH-WRITE-GUARDED", cwe="CWE-22", severity="info",
                    file=str(path), line=node.lineno, snippet=src,
                    rationale="写入路径含变量，但本文件存在包含性校验辅助（contained_path/relative_to"
                              "等）；须确认本调用点确被覆盖。", layer="L1"))
            else:
                # 只有「路径变量疑似来自上游内容」才升 medium；本地 CLI 参数/脚本配置属低危候选
                upstream = bool(UPSTREAM_PATH_RE.search(src))
                findings.append(Finding(
                    rule_id="PY-PATH-WRITE", cwe="CWE-22",
                    severity="medium" if upstream else "low",
                    file=str(path), line=node.lineno, snippet=src,
                    rationale=("写入/删除路径含变量且本文件无包含性校验辅助，变量名疑似来自上游内容"
                               "（rel/href/src/asset 等）；可越出目标目录。" if upstream else
                               "写入/删除路径含变量，无包含性校验辅助；来源多为本地 CLI 参数或脚本"
                               "内部路径，按本地单用户威胁模型为低危候选。"), layer="L1"))

        if name == mktemp:
            findings.append(Finding(
                rule_id="PY-TEMPFILE-MKTEMP", cwe="CWE-377", severity="medium",
                file=str(path), line=node.lineno, snippet=src,
                rationale="mktemp 存在 TOCTOU 竞态；应使用 NamedTemporaryFile / mkstemp。", layer="L1"))

        if name in ("random.random", "random.randint", "random.choice", "random.randrange") \
                and _in_secret_context(text, node.lineno):
            findings.append(Finding(
                rule_id="PY-WEAK-RANDOM", cwe="CWE-330", severity="medium",
                file=str(path), line=node.lineno, snippet=src,
                rationale="疑似在安全上下文使用非密码学随机数；应使用 secrets 模块。", layer="L1"))

        if name in ("hashlib.md5", "hashlib.sha1") and _in_secret_context(text, node.lineno):
            findings.append(Finding(
                rule_id="PY-WEAK-HASH", cwe="CWE-328", severity="medium",
                file=str(path), line=node.lineno, snippet=src,
                rationale="疑似在安全上下文使用 MD5/SHA1；若仅作校验和可接受，需注明。", layer="L1"))

        if name in ("subprocess.run", "subprocess.call", "subprocess.Popen") \
                and _kw_is(node, "shell", True) and node.args and isinstance(node.args[0], ast.JoinedStr):
            findings.append(Finding(
                rule_id="PY-SHELL-FSTRING", cwe="CWE-78", severity="high",
                file=str(path), line=node.lineno, snippet=src,
                rationale="shell 解释执行且命令为 f-string；若插值含外部数据即命令注入。", layer="L1"))

    for node in ast.walk(tree):
        if isinstance(node, ast.Assign):
            for tgt in node.targets:
                if not (isinstance(tgt, ast.Name) and _sensitive_name(tgt.id)):
                    continue
                v = node.value
                if not (isinstance(v, ast.Constant) and isinstance(v.value, str)):
                    continue
                val = v.value
                if len(val) < 12:
                    continue
                # 配置键名（全大写+下划线/点号/数字）不是密钥，如 localStorage 键名
                if re.fullmatch(r"[A-Z0-9_.\-]{12,}", val):
                    continue
                # 测试 fixture 标注（仅测试文件内豁免，避免生产代码借注释规避）
                ctx = "\n".join(text.splitlines()[max(0, node.lineno - 3):node.lineno])
                is_test_file = "tests" in path.parts or path.name.startswith("test_")
                if is_test_file and re.search(r"fixture|synthetic|合成|示例", ctx, re.I):
                    continue
                findings.append(Finding(
                    rule_id="PY-HARDCODED-SECRET", cwe="CWE-798", severity="high",
                    file=str(path), line=node.lineno, snippet=(ast.get_source_segment(text, node) or "")[:200],
                    rationale="变量名疑似凭证且赋值为较长字符串字面量；须核对是否真实密钥。", layer="L1"))

    # 路径拼接类：slug 未白名单直接拼入任务路径（AST 不便表达，按行匹配）
    for rule in SIGNATURES.get("python_path_rules", []):
        pat = re.compile(rule["pattern"])
        for i, line in enumerate(text.splitlines(), 1):
            if pat.search(line):
                findings.append(Finding(
                    rule_id=rule["id"], cwe=rule["cwe"], severity=rule["severity"],
                    file=str(path), line=i, snippet=line.strip()[:200],
                    rationale=rule["why"], layer="L1"))
    return findings


# ---------------------------------------------------------------------------
# L2 Rust
# ---------------------------------------------------------------------------

def check_rust(path: Path, text: str) -> list[Finding]:
    findings = []
    rules = [(re.compile(r["pattern"]), r) for r in SIGNATURES["rust_rules"]]
    lines = text.splitlines()
    allow = re.compile(r"//\s*(allow|ignore|security|safe|n/a)", re.I)
    for i, line in enumerate(lines, 1):
        for pat, r in rules:
            if not pat.search(line):
                continue
            if allow.search(line) or (i > 1 and allow.search(lines[i - 2])):
                continue
            findings.append(Finding(
                rule_id=r["id"], cwe=r["cwe"], severity=r["severity"],
                file=str(path), line=i, snippet=line.strip()[:200],
                rationale=r["why"], layer="L2"))
    return findings


# ---------------------------------------------------------------------------
# L3 CI 工作流
# ---------------------------------------------------------------------------

UNTRUSTED_CTX = re.compile(
    r"\bgithub\.(event\.|head_ref|ref_name\b)|"
    r"\bgithub\.event\.(pull_request|issue|comment|review|discussion|commits)\.|"
    r"\binputs\."
)
TRUSTED_CTX = re.compile(
    r"\bsteps\.[A-Za-z0-9_-]+\.outputs\.|"
    r"\bmatrix\.|\brunner\.|\bgithub\.(sha|run_id|run_number|repository|actor)\b|"
    r"\bneeds\.[A-Za-z0-9_-]+\.outputs\."
)


def _classify_expr(expr: str) -> str:
    if UNTRUSTED_CTX.search(expr):
        return "untrusted"
    if TRUSTED_CTX.search(expr):
        return "trusted"
    return "unknown"


def check_ci_yaml(path: Path, text: str) -> list[Finding]:
    findings = []
    if ".github/workflows" not in path.as_posix():
        return findings
    lines = text.splitlines()

    in_run, run_indent = False, 0
    for i, line in enumerate(lines, 1):
        m = re.match(r"^(\s*)(?:-\s+)?run:\s*\|?", line)
        if m:
            in_run, run_indent = True, len(m.group(1))
            for expr in re.findall(r"\$\{\{(.+?)\}\}", line):
                cls = _classify_expr(expr)
                findings.append(Finding(
                    rule_id=f"CI-EXPR-{cls.upper()}", cwe="CWE-78",
                    severity={"untrusted": "high", "unknown": "medium", "trusted": "info"}[cls],
                    file=str(path), line=i, snippet=line.strip()[:200],
                    rationale={"untrusted": "run 内联不可信上下文表达式，命令注入面明确。",
                               "unknown": "run 内联表达式来源不明，需人工判定是否外部可控。",
                               "trusted": "run 内联 step/matrix/runner 输出（工作流内部产生），"
                                          "非直接外部输入；若上游步骤处理了不可信数据则仍需转 env。"}[cls],
                    layer="L3"))
            continue
        if in_run:
            if line.strip() and not line.startswith(" " * (run_indent + 1)) and not line.startswith("\t"):
                in_run = False
            else:
                for expr in re.findall(r"\$\{\{(.+?)\}\}", line):
                    cls = _classify_expr(expr)
                    findings.append(Finding(
                        rule_id=f"CI-EXPR-{cls.upper()}", cwe="CWE-78",
                        severity={"untrusted": "high", "unknown": "medium", "trusted": "info"}[cls],
                        file=str(path), line=i, snippet=line.strip()[:200],
                        rationale={"untrusted": "run 内联不可信上下文表达式，命令注入面明确。",
                                   "unknown": "run 内联表达式来源不明，需人工判定是否外部可控。",
                                   "trusted": "run 内联工作流内部输出；非直接外部输入。"}[cls],
                        layer="L3"))

    for i, line in enumerate(lines, 1):
        if re.search(r"^\s*pull_request_target\s*:", line):
            findings.append(Finding(
                rule_id="CI-PR-TARGET", cwe="CWE-269", severity="high",
                file=str(path), line=i, snippet=line.strip(),
                rationale="pull_request_target 在基分支上下文运行且持有写权限/密钥；"
                          "若同工作流检出 PR 代码即被利用。", layer="L3"))

        m = re.search(r"^\s*(?:-\s+)?uses:\s*(\S+)", line)
        if m:
            ref = m.group(1).strip("\"'")
            if not (ref.startswith("./") or ref.startswith("docker://")):
                if "@" not in ref:
                    findings.append(Finding(
                        rule_id="CI-ACTION-UNPINNED", cwe="CWE-1357", severity="medium",
                        file=str(path), line=i, snippet=line.strip(),
                        rationale="第三方 Action 无版本引用，随上游变动，供应链风险。", layer="L3"))
                else:
                    _, ver = ref.rsplit("@", 1)
                    if not re.fullmatch(r"[0-9a-f]{40}", ver):
                        findings.append(Finding(
                            rule_id="CI-ACTION-TAG", cwe="CWE-1357", severity="medium",
                            file=str(path), line=i, snippet=line.strip(),
                            rationale=f"Action 引用 '{ver}' 为可移动标签/短 SHA，非 40 位 commit SHA；"
                                      f"上游可被篡改。", layer="L3"))

        if re.search(r"^\s*permissions\s*:\s*write-all", line):
            findings.append(Finding(
                rule_id="CI-PERM-WRITE-ALL", cwe="CWE-269", severity="high",
                file=str(path), line=i, snippet=line.strip(),
                rationale="GITHUB_TOKEN 授予 write-all，违反最小权限。", layer="L3"))

        if re.search(r"runs-on\s*:.*self-hosted", line):
            findings.append(Finding(
                rule_id="CI-SELF-HOSTED", cwe="CWE-269", severity="high",
                file=str(path), line=i, snippet=line.strip(),
                rationale="公共仓库使用自托管 runner，任意 PR 可污染环境。", layer="L3"))

        if re.search(r"(echo|print)\s+.*\$\{\{\s*secrets\.", line):
            findings.append(Finding(
                rule_id="CI-SECRET-ECHO", cwe="CWE-200", severity="medium",
                file=str(path), line=i, snippet=line.strip(),
                rationale="secret 直接进入 echo/print，日志可能泄露。", layer="L3"))

        if "workflow_run" in line and re.search(r"^\s*workflow_run\s*:", line):
            findings.append(Finding(
                rule_id="CI-WORKFLOW-RUN", cwe="CWE-269", severity="info",
                file=str(path), line=i, snippet=line.strip(),
                rationale="workflow_run 可访问上游工件；若下游以写权限消费不可信工件需审查。", layer="L3"))

        if re.search(r"^\s*secrets\s*:\s*inherit", line):
            findings.append(Finding(
                rule_id="CI-SECRETS-INHERIT", cwe="CWE-200", severity="medium",
                file=str(path), line=i, snippet=line.strip(),
                rationale="secrets: inherit 把全部密钥传给被调用工作流，扩大泄露面。", layer="L3"))
    return findings


# ---------------------------------------------------------------------------
# L4 供应链
# ---------------------------------------------------------------------------

KNOWN_BAD_PY = {
    "pycrypto": ("CWE-1104", "high", "pycrypto 已弃用且多年未修，含已知漏洞", None),
}
KNOWN_BAD_RS = {
    # (cwe, severity, why, 受影响上限版本)：仅当实际版本低于修复版本才报
    "time": ("CWE-1104", "high",
             "time crate 旧版 RUSTSEC-2020-0071（本地时区 UB）；需 >=0.3.36", "0.3.36"),
}


def _ver_tuple(v: str) -> tuple:
    parts = re.findall(r"\d+", v)
    return tuple(int(x) for x in parts[:4]) if parts else (0,)


def _find_line(text: str, needle: str) -> int:
    for i, line in enumerate(text.splitlines(), 1):
        if needle in line:
            return i
    return 0


def check_supply(path: Path, text: str) -> list[Finding]:
    findings = []
    if path.name not in ("Cargo.lock", "uv.lock"):
        return findings
    try:
        data = tomllib.loads(text)
    except tomllib.TOMLDecodeError:
        return findings
    table = KNOWN_BAD_RS if path.name == "Cargo.lock" else KNOWN_BAD_PY
    rid = "SUP-RS-KNOWN" if path.name == "Cargo.lock" else "SUP-PY-KNOWN"
    for pkg in data.get("package", []):
        pname = pkg.get("name", "")
        if pname in table:
            meta = table[pname]
            cwe, sev, why = meta[0], meta[1], meta[2]
            fix_ver = meta[3] if len(meta) > 3 else None
            ver = pkg.get("version", "")
            if fix_ver and _ver_tuple(ver) >= _ver_tuple(fix_ver):
                continue  # 已高于修复版本
            findings.append(Finding(
                rule_id=rid, cwe=cwe, severity=sev, file=str(path),
                line=_find_line(text, f'name = "{pname}"'),
                snippet=f"{pname} {ver}", rationale=why, layer="L4"))
    return findings


# ---------------------------------------------------------------------------
# L5 密钥与敏感数据
# ---------------------------------------------------------------------------

ENTROPY_THRESHOLD = 4.5
ENTROPY_MIN_LEN = 24
ENTROPY_RE = re.compile(r"[A-Za-z0-9+/=_-]{%d,}" % ENTROPY_MIN_LEN)
ALPHABET_RUN = re.compile(r"abcdefghij|0123456789|ABCDEFGHIJ|qwerty", re.I)


def shannon(s: str) -> float:
    if not s:
        return 0.0
    freq: dict[str, int] = {}
    for c in s:
        freq[c] = freq.get(c, 0) + 1
    n = len(s)
    return -sum((c / n) * math.log2(c / n) for c in freq.values())


def _redact(s: str) -> str:
    return "***" if len(s) <= 8 else s[:4] + "…" + s[-2:]


def _looks_like_key(tok: str, line: str = "") -> bool:
    if len(tok) < ENTROPY_MIN_LEN or ALPHABET_RUN.search(tok):
        return False
    if tok.isdigit() or tok.isalpha():
        return False
    # URL 路径/文件路径片段：含斜杠或反斜杠即排除（URL 与路径不是密钥）
    if "/" in tok or "\\" in tok:
        return False
    # 纯十六进制且长度为常见摘要长度：是哈希，不是密钥
    if re.fullmatch(r"[0-9a-fA-F]+", tok) and len(tok) in (32, 40, 64, 128):
        return False
    # 行内出现 http 且 token 紧邻 URL 上下文：排除
    if "http" in line and ("//" in line or "/" in tok):
        return False
    has_upper = any(c.isupper() for c in tok)
    has_lower = any(c.islower() for c in tok)
    has_digit = any(c.isdigit() for c in tok)
    return has_upper and has_lower and has_digit and shannon(tok) >= ENTROPY_THRESHOLD


def check_secrets(path: Path, text: str, entropy: bool = True) -> list[Finding]:
    findings = []
    patterns = [(p["id"], re.compile(p["pattern"]), p["cwe"], p["severity"], p["why"])
                for p in SIGNATURES["secret_patterns"]]
    for i, line in enumerate(text.splitlines(), 1):
        low = line.lower()
        # 占位降噪只作用于「猜出来的」熵候选；格式强匹配（JWT/私钥/AWS/GitHub/Slack/Google）
        # 即使行内含 example 也照报，交人工判定（AWS 文档自带 AKIA...EXAMPLE 假键即属此类）。
        skip_placeholder = any(tag in low for tag in
                               ("example", "placeholder", "your_", "xxxx", "redacted", "dummy"))
        for rid, pat, cwe, sev, why in patterns:
            for m in pat.finditer(line):
                if rid == "SEC-PHONE-CN" and not _sensitive_name(line):
                    continue
                if skip_placeholder and rid in ("SEC-PHONE-CN", "SEC-BEARER"):
                    continue
                findings.append(Finding(
                    rule_id=rid, cwe=cwe, severity=sev, file=str(path), line=i,
                    snippet=_redact(m.group(0)), rationale=why, layer="L5"))
        if skip_placeholder or not entropy:
            continue
        for m in ENTROPY_RE.finditer(line):
            tok = m.group(0)
            if _looks_like_key(tok, line):
                findings.append(Finding(
                    rule_id="SEC-HIGH-ENTROPY", cwe="CWE-798", severity="low",
                    file=str(path), line=i, snippet=_redact(tok[:40]),
                    rationale=f"高熵字符串（Shannon={shannon(tok):.2f}），疑似密钥/令牌；需人工确认。",
                    layer="L5"))
    return findings


# ---------------------------------------------------------------------------
# L6 shell / PowerShell
# ---------------------------------------------------------------------------

PS_RULES = [
    (re.compile(r"\bInvoke-Expression\b|\biex\b", re.I), "PS-INVOKE-EXPR", "CWE-94", "high",
     "PowerShell 动态执行字符串，等价于 eval。"),
    (re.compile(r"\bStart-Process\b.*\$\w+", re.I), "PS-START-PROC-VAR", "CWE-78", "low",
     "Start-Process 参数含变量，需确认是否外部可控。"),
    (re.compile(r"\bRemove-Item\b.*\$\w+", re.I), "PS-REMOVE-VAR", "CWE-22", "low",
     "Remove-Item 目标含变量，需确认路径边界。"),
    (re.compile(r"\bInvoke-WebRequest\b.*-Uri\s+\$\w+", re.I), "PS-WEB-VAR", "CWE-918", "low",
     "Invoke-WebRequest 目标为变量，需确认是否有主机白名单。"),
    (re.compile(r"\bSet-ExecutionPolicy\s+Unrestricted", re.I), "PS-EXEC-POLICY", "CWE-269", "medium",
     "放宽执行策略。"),
]
SH_RULES = [
    (re.compile(r"\beval\b"), "SH-EVAL", "CWE-94", "high", "shell eval 动态执行。"),
    (re.compile(r"curl[^|]*\|\s*(ba)?sh"), "SH-CURL-PIPE", "CWE-494", "high",
     "curl 管道到 shell，执行未经校验的远程内容。"),
    (re.compile(r"\brm\s+-rf\s+[\"']?\$\w+"), "SH-RM-VAR", "CWE-22", "medium",
     "rm -rf 目标含变量，需确认边界。"),
    (re.compile(r"chmod\s+777"), "SH-CHMOD-777", "CWE-732", "medium", "全局可写权限。"),
]


def check_shell(path: Path, text: str, rules) -> list[Finding]:
    findings = []
    for i, line in enumerate(text.splitlines(), 1):
        for pat, rid, cwe, sev, why in rules:
            if pat.search(line) and not line.strip().startswith("#"):
                findings.append(Finding(
                    rule_id=rid, cwe=cwe, severity=sev, file=str(path), line=i,
                    snippet=line.strip()[:200], rationale=why, layer="L6"))
    return findings


# ---------------------------------------------------------------------------
# 调度
# ---------------------------------------------------------------------------

def audit(root: Path, secrets_all: bool, include_content: bool) -> tuple[list[Finding], dict]:
    code_files, text_files = collect_files(root, secrets_all, include_content)
    inventory = {"root": str(root), "code_file_count": len(code_files),
                 "text_file_count": len(text_files), "by_ext": {}, "files": []}
    findings: list[Finding] = []
    for p in code_files:
        rel = p.relative_to(root).as_posix()
        text = read_text(p)
        inventory["by_ext"][p.suffix.lower()] = inventory["by_ext"].get(p.suffix.lower(), 0) + 1
        inventory["files"].append({
            "path": rel, "sha256": hashlib.sha256(text.encode("utf-8")).hexdigest(),
            "lines": text.count("\n")},)
        if p.suffix == ".py":
            findings += check_python_ast(p, text)
        elif p.suffix == ".rs":
            findings += check_rust(p, text)
        elif p.suffix in (".yml", ".yaml"):
            findings += check_ci_yaml(p, text)
        elif p.name in ("Cargo.lock", "uv.lock"):
            findings += check_supply(p, text)
        if p.suffix == ".ps1":
            findings += check_shell(p, text, PS_RULES)
        elif p.suffix == ".sh":
            findings += check_shell(p, text, SH_RULES)
        findings += check_secrets(p, text)

    for p in text_files:
        rel = p.relative_to(root).as_posix()
        inventory["files"].append({"path": rel, "secret_scan_only": True})
        is_content = any(part in CONTENT_DIRS for part in p.parts)
        findings += check_secrets(p, read_text(p), entropy=not is_content)

    # 人工深审发现（语义判断，静态规则表达不了）：随规则集一起复算
    manual_path = HERE / "manual_findings.json"
    if manual_path.is_file():
        for m in json.loads(manual_path.read_text(encoding="utf-8")).get("findings", []):
            findings.append(Finding(
                rule_id=m["rule_id"], cwe=m["cwe"], severity=m["severity"],
                file=str(root / m["file"]), line=m["line"], snippet=m["snippet"],
                rationale=m["rationale"], disposition=m.get("disposition", "NEEDS_REVIEW"),
                layer=m.get("layer", "M")))

    seen = set()
    uniq = []
    for f in findings:
        key = (f.rule_id, f.file, f.line, f.snippet[:60])
        if key in seen:
            continue
        seen.add(key)
        if f.disposition == "NEEDS_REVIEW":
            f.disposition = RULE_DISPOSITION.get(f.rule_id, "NEEDS_REVIEW")
        uniq.append(f)
    uniq.sort(key=lambda x: (SEVERITY_ORDER.get(x.severity, 9), x.rule_id, x.file, x.line))
    return uniq, inventory


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=".")
    ap.add_argument("--out", default=None)
    ap.add_argument("--secrets-all", action="store_true",
                    help="对全部被跟踪文本数据文件做密钥扫描（默认只扫代码/配置）")
    ap.add_argument("--include-content", action="store_true",
                    help="密钥扫描再纳入 en/zh/html 内容面（只做精确模式，熵检测仍限代码/数据）")
    args = ap.parse_args()
    root = Path(args.root).resolve()
    findings, inventory = audit(root, args.secrets_all, args.include_content)

    out = Path(args.out) if args.out else root / "specs" / "078-independent-security-audit" / "results"
    out.mkdir(parents=True, exist_ok=True)
    (out / "inventory.json").write_text(json.dumps(inventory, ensure_ascii=False, indent=1), encoding="utf-8")
    (out / "findings.json").write_text(
        json.dumps([asdict(f) for f in findings], ensure_ascii=False, indent=1), encoding="utf-8")

    manifest = {
        "tool": "specs/078-independent-security-audit/bin/audit.py",
        "version": "1.1.0",
        "secrets_all": args.secrets_all,
        "rules_hash": hashlib.sha256((HERE / "signatures.json").read_bytes()).hexdigest(),
        "engine_hash": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "code_file_count": inventory["code_file_count"],
        "text_file_count": inventory["text_file_count"],
        "finding_count": len(findings),
        "by_severity": {s: sum(1 for f in findings if f.severity == s)
                        for s in ("high", "medium", "low", "info")},
        "by_rule": {},
    }
    for f in findings:
        manifest["by_rule"][f.rule_id] = manifest["by_rule"].get(f.rule_id, 0) + 1
    (out / "run-manifest.json").write_text(json.dumps(manifest, ensure_ascii=False, indent=1), encoding="utf-8")

    import csv
    with (out / "disposition.csv").open("w", encoding="utf-8", newline="\n") as fh:
        w = csv.writer(fh)
        w.writerow(["rule_id", "cwe", "severity", "layer", "file", "line", "disposition", "rationale"])
        for f in findings:
            w.writerow([f.rule_id, f.cwe, f.severity, f.layer,
                        f.file, f.line, f.disposition, f.rationale])

    extra = f" + {inventory['text_file_count']} text files" if args.secrets_all else ""
    print(f"scanned {inventory['code_file_count']} code/config files{extra}, {len(findings)} findings")
    for s in ("high", "medium", "low", "info"):
        print(f"  {s}: {manifest['by_severity'][s]}")
    print("  by rule:", ", ".join(f"{k}={v}" for k, v in sorted(manifest["by_rule"].items())))
    return 0


if __name__ == "__main__":
    sys.exit(main())
