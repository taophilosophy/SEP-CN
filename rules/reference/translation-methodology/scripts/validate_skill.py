#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""translation-methodology skill 只读校验器（v3）。

用途：在本地与 CI 校验 Agent Skill 的结构、frontmatter、链接闭包、
版本一致性、文件预算、Markdown 卫生、秘密模式与脚本安全边界。
脚本只读本地文件，不联网、不写文件、不执行源文或外部命令。

用法：
    python scripts/validate_skill.py            # 校验本 skill
    python scripts/validate_skill.py --audit    # 额外列出文档中的危险命令示例
    python scripts/validate_skill.py --strict   # 警告按错误处理
    python scripts/validate_skill.py --json     # 机器可读输出
    python scripts/validate_skill.py --root DIR # 校验指定 skill 目录

退出码：0 通过；1 有错误；2 参数或内部错误。
"""

from __future__ import annotations

import argparse
import ast
import json
import os
import re
import sys
from pathlib import Path

TOOL_VERSION = "3.0.0"
SCHEMA = "translation-methodology/validate/v1"

# 只跳过 VCS 目录；运行态/缓存目录必须进入卫生检查，否则永远无法报错。
VCS_DIRS = {".git"}
ENTRY_FILES = {"SKILL.md", "README.md", "CHANGELOG.md", "SECURITY.md", "CONTRIBUTING.md", "LICENSE"}
HYGIENE_FORBIDDEN_DIRS = {
    ".work", "node_modules", "__pycache__", ".cache", ".tmp", "tmp",
    ".pytest_cache", ".mypy_cache", ".ruff_cache", ".venv", ".sass-cache",
}
HYGIENE_FORBIDDEN_FILES = {".DS_Store", "Thumbs.db", "desktop.ini"}
NAME_RE = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")
SEMVER_RE = re.compile(r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$")
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
MD_LINK_RE = re.compile(r"!?\[([^\]]*)\]\(([^)\n]*)\)")
REF_DEF_RE = re.compile(r"(?m)^\s{0,3}\[([^\]]+)\]:\s*(\S+)(?:\s+[\"'(].*)?$")
HEADING_RE = re.compile(r"^(#{1,6})\s+(.*?)\s*#*\s*$")
FENCE_RE = re.compile(r"^\s{0,3}(`{3,}|~{3,})(.*)$")
RIGHT_ANGLE_RE = re.compile(r"[\u300c-\u300f\uff62\uff63]")
ALLOW_MARKER = "audit-allow:"

SECRET_RES = [
    ("AWS access key", re.compile(r"AKIA[0-9A-Z]{16}")),
    ("GitHub token", re.compile(r"\bgh[pousr]_[A-Za-z0-9]{20,}")),
    ("GitHub fine-grained token", re.compile(r"\bgithub_pat_[A-Za-z0-9_]{20,}")),
    ("OpenAI-style key", re.compile(r"\bsk-[A-Za-z0-9]{20,}")),
    ("private key", re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----")),
    ("generic secret assignment", re.compile(r"(?i)(api[_-]?key|secret|token|password)\s*[:=]\s*[\"'][^\"']{16,}[\"']")),
]
ABSOLUTE_PATH_RES = [
    ("Windows 绝对路径", re.compile(r"\b[A-Za-z]:\\[A-Za-z0-9_][A-Za-z0-9_.\-]*")),
    ("Unix 用户目录", re.compile(r"(?<!\w)/(?:home|Users)/[^\s`\"'<>]+")),
]
DANGEROUS_MD_RES = [
    ("递归删除", re.compile(r"rm\s+-rf\b")),
    ("全仓清理", re.compile(r"git\s+clean\s+-fdx\b")),
    ("管道执行远程脚本", re.compile(r"(?:curl|wget)[^\n|]{0,200}\|\s*(?:sh|bash)\b")),
    ("eval/exec", re.compile(r"\b(?:eval|exec)\s*\(")),
    ("shell 执行", re.compile(r"\b(?:os\.system|subprocess\.(?:run|call|Popen|check_output))\b")),
    ("强制加入", re.compile(r"git\s+add\s+-f\b")),
]
# 脚本只允许标准库中与只读校验相关的模块；新增模块须先审阅安全边界。
ALLOWED_IMPORTS = {
    "__future__", "argparse", "ast", "collections", "dataclasses", "datetime",
    "fnmatch", "hashlib", "io", "itertools", "json", "os", "pathlib", "re",
    "string", "sys", "textwrap", "typing", "unicodedata", "urllib.parse",
}
FORBIDDEN_CALLS = {
    "eval", "exec", "compile", "__import__",
    "os.system", "os.popen", "os.remove", "os.unlink", "os.rmdir",
    "os.removedirs", "os.rename", "os.replace", "os.mkdir", "os.makedirs",
    "os.chmod", "os.chown", "os.fork", "os.execv", "os.execl",
    "shutil.rmtree", "shutil.copy", "shutil.copy2", "shutil.move",
    "subprocess.run", "subprocess.call", "subprocess.Popen", "subprocess.check_output",
}
PATH_WRITE_METHODS = {"write_text", "write_bytes", "mkdir", "touch", "unlink", "rmdir", "rename", "replace"}
WRITE_MODE_RE = re.compile(r"[wax+]")


class Report:
    def __init__(self):
        self.errors = []
        self.warnings = []

    def _add(self, bucket, code, kind, path, detail, line=None):
        bucket.append({
            "code": code,
            "kind": kind,
            "path": str(path),
            "line": line,
            "detail": detail,
        })

    def error(self, code, kind, path, detail, line=None):
        self._add(self.errors, code, kind, path, detail, line)

    def warn(self, code, kind, path, detail, line=None):
        self._add(self.warnings, code, kind, path, detail, line)

    @property
    def ok(self):
        return not self.errors

    def promote_warnings(self, exclude=()):
        keep = []
        for item in self.warnings:
            if item["code"] in exclude:
                keep.append(item)
                continue
            self.errors.append(dict(item, code="WARN-" + item["code"]))
        self.warnings = keep


def read_text(path):
    data = path.read_bytes()
    if len(data) > 5 * 1024 * 1024:
        raise ValueError("文件超过 5 MB 上限：%d 字节" % len(data))
    return data.decode("utf-8")


def iter_files(root, suffixes=None):
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in VCS_DIRS)
        for name in sorted(filenames):
            path = Path(dirpath) / name
            if suffixes and path.suffix.lower() not in suffixes:
                continue
            yield path


def iter_md(root):
    for path in iter_files(root, {".md"}):
        yield path


def strip_code(text):
    """去掉围栏代码块与行内代码，保留行号。"""
    out = []
    in_fence = False
    fence_char = ""
    fence_len = 0
    for line in text.splitlines():
        m = FENCE_RE.match(line)
        if m:
            marker = m.group(1)
            if not in_fence:
                in_fence = True
                fence_char = marker[0]
                fence_len = len(marker)
            elif marker[0] == fence_char and len(marker) >= fence_len:
                in_fence = False
            out.append("")
            continue
        if in_fence:
            out.append("")
            continue
        # 行内代码：支持任意长度的反引号串
        out.append(re.sub(r"(`+)(.+?)\1", "", line))
    return "\n".join(out)


def parse_frontmatter(text):
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        raise ValueError("SKILL.md 缺少 YAML frontmatter")
    end = None
    for i in range(1, len(lines)):
        if lines[i].strip() == "---":
            end = i
            break
    if end is None:
        raise ValueError("YAML frontmatter 未闭合")
    data = {}
    current = None
    block_key = None
    block_lines = []
    for raw in lines[1:end]:
        if block_key is not None:
            if raw.startswith((" ", "\t")):
                block_lines.append(raw.strip())
                continue
            data[block_key] = "\n".join(block_lines).strip()
            block_key = None
            block_lines = []
        if not raw.strip() or raw.lstrip().startswith("#"):
            continue
        m = re.match(r"^([A-Za-z0-9_-]+):\s*(.*)$", raw)
        if m:
            key, val = m.group(1), m.group(2).strip()
            if val in ("|", ">"):
                block_key = key
                block_lines = []
                continue
            if len(val) >= 2 and val[0] == val[-1] and val[0] in "\"'":
                val = val[1:-1]
            data[key] = val
            current = key
            continue
        m2 = re.match(r"^\s+([A-Za-z0-9_-]+):\s*(.*)$", raw)
        if m2 and current == "metadata":
            key, val = m2.group(1), m2.group(2).strip()
            if len(val) >= 2 and val[0] == val[-1] and val[0] in "\"'":
                val = val[1:-1]
            data["metadata." + key] = val
    if block_key is not None:
        data[block_key] = "\n".join(block_lines).strip()
    return data


def check_frontmatter(root, report):
    skill = root / "SKILL.md"
    if not skill.is_file():
        report.error("E_FRONTMATTER_MISSING", "frontmatter", skill, "缺少 SKILL.md")
        return {}
    try:
        data = parse_frontmatter(read_text(skill))
    except (ValueError, OSError, UnicodeDecodeError) as exc:
        report.error("E_FRONTMATTER_PARSE", "frontmatter", skill, str(exc))
        return {}
    name = data.get("name", "")
    if not name:
        report.error("E_NAME_MISSING", "frontmatter", skill, "缺少 name")
    elif not NAME_RE.fullmatch(name) or len(name) > 64:
        report.error("E_NAME_INVALID", "frontmatter", skill, "name 须为 1-64 位小写字母数字与连字符，且不得首尾或连续连字符")
    elif name != root.name:
        report.error("E_NAME_DIR", "frontmatter", skill, "name 必须与父目录名一致（%s != %s）" % (name, root.name))
    desc = data.get("description", "")
    if not desc:
        report.error("E_DESC_MISSING", "frontmatter", skill, "缺少 description")
    elif len(desc) > 1024:
        report.error("E_DESC_LENGTH", "frontmatter", skill, "description 超过 1024 字符（%d）" % len(desc))
    compat = data.get("compatibility", "")
    if compat and len(compat) > 500:
        report.error("E_COMPAT_LENGTH", "frontmatter", skill, "compatibility 超过 500 字符（%d）" % len(compat))
    if not data.get("license"):
        report.warn("W_LICENSE_MISSING", "frontmatter", skill, "建议填写 license")
    version = data.get("metadata.version", "")
    if not version:
        report.error("E_VERSION_MISSING", "frontmatter", skill, "metadata.version 缺失")
    elif not SEMVER_RE.fullmatch(version):
        report.error("E_VERSION_SEMVER", "frontmatter", skill, "metadata.version 不是 SemVer：%s" % version)
    updated = data.get("metadata.updated", "")
    if updated and not DATE_RE.fullmatch(updated):
        report.error("E_UPDATED_DATE", "frontmatter", skill, "metadata.updated 不是 YYYY-MM-DD：%s" % updated)
    allowed = {"name", "description", "license", "compatibility", "metadata", "allowed-tools"}
    for key in data:
        if key.split(".", 1)[0] not in allowed:
            report.warn("W_UNKNOWN_KEY", "frontmatter", skill, "未知 frontmatter 字段：%s" % key)
    text = read_text(skill)
    lines = len(text.splitlines())
    if lines > 500:
        report.error("E_BUDGET_SKILL_LINES", "budget", skill, "SKILL.md 超过 500 行（%d）" % lines)
    chars = len(text)
    if chars > 20000:
        report.warn("W_BUDGET_SKILL_CHARS", "budget", skill, "SKILL.md 约 %d 字符，可能超过 5000 tokens 建议值" % chars)
    for lineno, line in enumerate(text.splitlines(), 1):
        if RIGHT_ANGLE_RE.search(line):
            report.error("E_RIGHT_ANGLE_QUOTE", "quote", skill, "第 %d 行含直角引号" % lineno, lineno)
    return data


def iter_links(path, text):
    """产出 (raw, target, line) 元组；忽略外链、纯锚点与脚注定义。"""
    cleaned = strip_code(text)
    for lineno, line in enumerate(cleaned.splitlines(), 1):
        for m in MD_LINK_RE.finditer(line):
            raw = m.group(2).strip()
            if raw.startswith("<") and raw.endswith(">"):
                raw = raw[1:-1]
            # 去掉可选标题：path "title" / path 'title'
            parts = raw.split()
            target = parts[0] if parts else ""
            if not target or target.startswith(("http://", "https://", "mailto:", "#")):
                continue
            yield raw, target, lineno
        if line.lstrip().startswith("[^"):
            continue  # 脚注定义，不是链接引用定义
        for m in REF_DEF_RE.finditer(line):
            target = m.group(2).strip()
            if target.startswith(("http://", "https://", "mailto:", "#")):
                continue
            yield m.group(2), target, lineno


def _within(root, resolved):
    try:
        root_s = os.path.normcase(str(root.resolve()))
        target_s = os.path.normcase(str(resolved.resolve()))
        return os.path.commonpath([root_s, target_s]) == root_s
    except (ValueError, OSError):
        return False


def _slugify(title):
    slug = title.strip().lower()
    slug = re.sub(r"`[^`]*`", "", slug)
    slug = re.sub(r"[^\w\u4e00-\u9fff\s-]", "", slug)
    slug = re.sub(r"\s+", "-", slug)
    return slug.strip("-")


def _headings(path):
    text = strip_code(read_text(path))
    out = set()
    for line in text.splitlines():
        m = HEADING_RE.match(line)
        if m:
            out.add(_slugify(m.group(2)))
    return out


def check_links(root, report):
    seen = set()
    heading_cache = {}
    for path in iter_md(root):
        text = read_text(path)
        for raw, target, lineno in iter_links(path, text):
            clean_target = target.split("#", 1)[0]
            if not clean_target:
                continue
            resolved = (path.parent / clean_target).resolve()
            if not _within(root, resolved):
                report.error("E_LINK_ESCAPE", "link", path, "链接越出 skill 根目录：%s" % raw, lineno)
                continue
            if not resolved.exists():
                report.error("E_LINK_BROKEN", "link", path, "坏链：%s" % raw, lineno)
                continue
            seen.add(resolved)
            if "#" in target and resolved.is_file() and resolved.suffix.lower() == ".md":
                fragment = target.split("#", 1)[1]
                if fragment:
                    if resolved not in heading_cache:
                        heading_cache[resolved] = _headings(resolved)
                    if fragment not in heading_cache[resolved]:
                        report.warn("W_LINK_ANCHOR", "link", path, "锚点可能不存在：%s" % raw, lineno)
    return seen


def check_orphans(root, report, linked):
    for path in iter_md(root):
        rel = path.relative_to(root)
        if rel.parts and rel.parts[0] in {"references", "assets"}:
            if path.resolve() not in linked:
                report.error("E_ORPHAN", "orphan", path, "文件未被任何 Markdown 链接引用")


def check_versions(root, report, fm):
    version = fm.get("metadata.version", "")
    if not version:
        return
    changelog = root / "CHANGELOG.md"
    latest_version = None
    latest_date = None
    if not changelog.is_file():
        report.error("E_VERSION_FILE", "version", changelog, "版本文件缺失")
    else:
        text = read_text(changelog)
        for lineno, line in enumerate(text.splitlines(), 1):
            m = re.match(r"^##\s+\[?(?:Unreleased|(\d+\.\d+\.\d+))\]?(?:\s*[-–—]\s*(\d{4}-\d{2}-\d{2}))?", line)
            if m and m.group(1):
                latest_version = m.group(1)
                latest_date = m.group(2)
                break
        if not latest_version:
            report.error("E_VERSION_CHANGELOG", "version", changelog, "找不到版本号")
        elif latest_version != version:
            report.error("E_VERSION_MISMATCH", "version", changelog,
                         "CHANGELOG 最新版本 %s 与 SKILL metadata.version %s 不一致" % (latest_version, version))
        if latest_date and fm.get("metadata.updated") and latest_date != fm["metadata.updated"]:
            report.warn("W_VERSION_DATE", "version", changelog,
                        "CHANGELOG 日期 %s 与 metadata.updated %s 不一致" % (latest_date, fm["metadata.updated"]))
    patterns = [
        (root / "README.md", re.compile(r"版本[：:]\s*(\d+\.\d+\.\d+)")),
        (root / "references" / "README.md", re.compile(r"\*\*版本\*\*[：:]\s*(\d+\.\d+\.\d+)")),
    ]
    for path, pattern in patterns:
        if not path.is_file():
            report.error("E_VERSION_FILE", "version", path, "版本文件缺失")
            continue
        m = pattern.search(read_text(path))
        if not m:
            report.error("E_VERSION_TEXT", "version", path, "找不到版本号")
        elif m.group(1) != version:
            report.error("E_VERSION_MISMATCH", "version", path,
                         "版本 %s 与 SKILL metadata.version %s 不一致" % (m.group(1), version))
    skill = root / "SKILL.md"
    m = re.search(r"版本[：:]\s*(\d+\.\d+\.\d+)", read_text(skill))
    if m and m.group(1) != version:
        report.error("E_VERSION_MISMATCH", "version", skill,
                     "正文版本 %s 与 metadata.version %s 不一致" % (m.group(1), version))


def check_budget(root, report):
    for path in iter_md(root):
        data = read_text(path)
        lines = data.count("\n") + (1 if data and not data.endswith("\n") else 0)
        size = len(data.encode("utf-8"))
        if lines > 1000:
            report.error("E_BUDGET_LINES", "budget", path, "超过 1000 行（%d）" % lines)
        if size > 100000:
            report.error("E_BUDGET_BYTES", "budget", path, "超过 100 KB（%d 字节）" % size)


def check_secrets(root, report):
    for path in iter_files(root):
        if path.suffix.lower() not in {".md", ".py", ".yml", ".yaml", ".json", ".txt", ".toml", ".cff", ""}:
            continue
        try:
            text = read_text(path)
        except (UnicodeDecodeError, OSError, ValueError):
            continue
        for lineno, line in enumerate(text.splitlines(), 1):
            for label, pattern in SECRET_RES:
                if pattern.search(line):
                    report.error("E_SECRET", "secret", path, "疑似%s（第 %d 行）" % (label, lineno), lineno)
            if path.suffix.lower() in {".md", ".py", ".yml", ".yaml", ".toml", ".cff"}:
                for label, pattern in ABSOLUTE_PATH_RES:
                    if pattern.search(line):
                        report.warn("W_ABSOLUTE_PATH", "absolute-path", path,
                                    "疑似%s；skill 应使用相对路径（第 %d 行）" % (label, lineno), lineno)


def _call_name(node):
    if isinstance(node.func, ast.Name):
        return node.func.id
    if isinstance(node.func, ast.Attribute):
        parts = []
        cur = node.func
        while isinstance(cur, ast.Attribute):
            parts.append(cur.attr)
            cur = cur.value
        if isinstance(cur, ast.Name):
            parts.append(cur.id)
        return ".".join(reversed(parts))
    return ""


def check_scripts(root, report):
    scripts = root / "scripts"
    if not scripts.is_dir():
        return
    for path in sorted(scripts.rglob("*.py")):
        if any(part in VCS_DIRS for part in path.relative_to(root).parts):
            continue
        try:
            tree = ast.parse(read_text(path), filename=str(path))
        except (SyntaxError, UnicodeDecodeError, ValueError, OSError) as exc:
            report.error("E_SCRIPT_SYNTAX", "script", path, "语法错误：%s" % exc)
            continue
        for node in ast.walk(tree):
            if isinstance(node, ast.Import):
                for alias in node.names:
                    top = alias.name.split(".")[0]
                    if top not in ALLOWED_IMPORTS:
                        report.error("E_SCRIPT_IMPORT", "script", path,
                                     "未在只读白名单内的导入：%s（第 %d 行）" % (alias.name, getattr(node, "lineno", 0)))
            elif isinstance(node, ast.ImportFrom):
                top = (node.module or "").split(".")[0]
                if top not in ALLOWED_IMPORTS:
                    report.error("E_SCRIPT_IMPORT", "script", path,
                                 "未在只读白名单内的导入：%s（第 %d 行）" % (node.module, getattr(node, "lineno", 0)))
            elif isinstance(node, ast.Call):
                name = _call_name(node)
                if name in FORBIDDEN_CALLS:
                    report.error("E_SCRIPT_CALL", "script", path,
                                 "禁止的调用：%s（第 %d 行）" % (name, getattr(node, "lineno", 0)))
                if name == "open":
                    mode = None
                    if len(node.args) >= 2 and isinstance(node.args[1], ast.Constant):
                        mode = node.args[1].value
                    for kw in node.keywords:
                        if kw.arg == "mode" and isinstance(kw.value, ast.Constant):
                            mode = kw.value.value
                    if isinstance(mode, str) and WRITE_MODE_RE.search(mode):
                        report.error("E_SCRIPT_WRITE", "script", path,
                                     "脚本只读；发现写入模式 open(..., %r)" % mode)
                if isinstance(node.func, ast.Attribute) and node.func.attr in PATH_WRITE_METHODS:
                    report.error("E_SCRIPT_WRITE", "script", path,
                                 "脚本只读；发现写盘调用：%s" % name)


def check_hygiene(root, report):
    for path in iter_files(root):
        rel = path.relative_to(root)
        for part in rel.parts:
            if part in HYGIENE_FORBIDDEN_DIRS:
                report.error("E_HYGIENE_DIR", "hygiene", path,
                             "不应随 skill 分发的运行态／缓存路径：%s" % part)
                break
        if path.name in HYGIENE_FORBIDDEN_FILES:
            report.error("E_HYGIENE_FILE", "hygiene", path, "不应分发的系统文件：%s" % path.name)
        if path.suffix.lower() in {".pyc", ".pyo"}:
            report.error("E_HYGIENE_PYC", "hygiene", path, "不应分发编译缓存：%s" % path.name)


def check_markdown_basics(root, report):
    for path in iter_md(root):
        data = path.read_bytes()
        if data.startswith(b"\xef\xbb\xbf"):
            report.error("E_MD_BOM", "markdown", path, "文件含 UTF-8 BOM")
        if b"\r\n" in data:
            report.error("E_MD_CRLF", "markdown", path, "文件含 CRLF；应为 LF")
        if data and not data.endswith(b"\n"):
            report.error("E_MD_FINAL_NL", "markdown", path, "文件末尾缺少换行")
        try:
            text = data.decode("utf-8")
        except UnicodeDecodeError as exc:
            report.error("E_MD_UTF8", "markdown", path, "不是合法 UTF-8：%s" % exc)
            continue
        headings = {}
        cleaned_lines = strip_code(text).splitlines()
        raw_lines = text.splitlines()
        for lineno, line in enumerate(raw_lines, 1):
            if line.rstrip() != line:
                report.warn("W_MD_TRAILING_SPACE", "markdown", path, "第 %d 行有行尾空格" % lineno, lineno)
            if RIGHT_ANGLE_RE.search(line):
                report.error("E_RIGHT_ANGLE_QUOTE", "quote", path, "第 %d 行含直角引号" % lineno, lineno)
        for lineno, line in enumerate(cleaned_lines, 1):
            m = HEADING_RE.match(line)
            if m:
                title = m.group(2)
                level = len(m.group(1))
                if not title:
                    report.error("E_MD_EMPTY_HEADING", "markdown", path, "第 %d 行标题为空" % lineno, lineno)
                elif title in headings and level <= 2 and path.name != "CHANGELOG.md":
                    report.warn("W_MD_DUPLICATE_HEADING", "markdown", path,
                                "第 %d 行标题与第 %d 行重复：%s" % (lineno, headings[title], title), lineno)
                else:
                    headings.setdefault(title, lineno)


def audit_md(root, report):
    for path in iter_md(root):
        text = read_text(path)
        lines = text.splitlines()
        for lineno, line in enumerate(lines, 1):
            if ALLOW_MARKER in line:
                continue
            for label, pattern in DANGEROUS_MD_RES:
                if pattern.search(line):
                    report.warn("W_AUDIT_DANGEROUS", "audit", path,
                                "第 %d 行含%s：%s" % (lineno, label, line.strip()[:120]), lineno)


def main(argv=None):
    parser = argparse.ArgumentParser(description="只读校验 translation-methodology skill")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    parser.add_argument("--audit", action="store_true", help="列出文档中的危险命令示例")
    parser.add_argument("--strict", action="store_true", help="警告按错误处理")
    parser.add_argument("--json", action="store_true", help="输出 JSON")
    parser.add_argument("--format", choices=("text", "json"), default=None)
    parser.add_argument("--quiet", action="store_true", help="只输出汇总")
    parser.add_argument("--version", action="version", version="%(prog)s " + TOOL_VERSION)
    args = parser.parse_args(argv)
    root = Path(args.root).resolve()
    report = Report()
    if not root.is_dir():
        report.error("E_ROOT", "root", root, "目录不存在")
    else:
        fm = check_frontmatter(root, report)
        linked = check_links(root, report)
        check_orphans(root, report, linked)
        check_versions(root, report, fm)
        check_budget(root, report)
        check_secrets(root, report)
        check_scripts(root, report)
        check_hygiene(root, report)
        check_markdown_basics(root, report)
        if args.audit:
            audit_md(root, report)
    if args.strict:
        # 审计模式列出的危险命令示例是文档刻意展示的反面教材，不随 --strict 升级为错误。
        report.promote_warnings(exclude=("W_AUDIT_DANGEROUS",))
    result = {
        "schema": SCHEMA,
        "tool_version": TOOL_VERSION,
        "root": str(root),
        "ok": report.ok,
        "errors": report.errors,
        "warnings": report.warnings,
        "counts": {"errors": len(report.errors), "warnings": len(report.warnings)},
    }
    as_json = args.json or args.format == "json"
    if as_json:
        print(json.dumps(result, ensure_ascii=False, indent=1))
    else:
        if not args.quiet:
            print("skill 校验：%s" % root)
            for item in report.errors:
                loc = "%s:%d" % (item["path"], item["line"]) if item["line"] else item["path"]
                print("[FAIL] %s %s %s：%s" % (item["code"], item["kind"], loc, item["detail"]))
            for item in report.warnings:
                loc = "%s:%d" % (item["path"], item["line"]) if item["line"] else item["path"]
                print("[WARN] %s %s %s：%s" % (item["code"], item["kind"], loc, item["detail"]))
        print("结果：%s（错误 %d，警告 %d）" % ("通过" if report.ok else "失败", len(report.errors), len(report.warnings)))
    return 0 if report.ok else 1


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as exc:  # 明确失败，不静默跳过
        print("validate_skill 内部错误：%s" % exc, file=sys.stderr)
        sys.exit(2)
