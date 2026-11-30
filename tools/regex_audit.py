# -*- coding: utf-8 -*-
"""正则语义审计（064 T080／R6）：列出无法直译到 Rust regex crate 的模式与处置。

扫描 tools/*.py 的 re 调用（compile/match/search/fullmatch/findall/finditer/sub/subn/split），
识别反向引用、lookaround、条件组、原子组、占有量词等 Rust regex 不支持或语义不同的构造。
用法: python tools/regex_audit.py [--json]
退出码: 0 完成（审计不是门禁）。
"""
import argparse
import ast
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

ISSUES = [
    (re.compile(r"\\[1-9]"), "backref", "反向引用（Rust regex 不支持）"),
    (re.compile(r"\\g<"), "backref", "命名反向引用（Rust regex 不支持）"),
    (re.compile(r"\(\?="), "lookahead", "正向前瞻（Rust regex 不支持）"),
    (re.compile(r"\(\?!"), "lookahead", "负向前瞻（Rust regex 不支持）"),
    (re.compile(r"\(\?<="), "lookbehind", "正向后顾（Rust regex 不支持）"),
    (re.compile(r"\(\?<!"), "lookbehind", "负向后顾（Rust regex 不支持）"),
    (re.compile(r"\(\?\("), "conditional", "条件组（Rust regex 不支持）"),
    (re.compile(r"\(\?>"), "atomic", "原子组（Rust regex 不支持）"),
    (re.compile(r"(?:\*|\+|\?|\{\d+(?:,\d*)?\})\+"), "possessive", "占有量词（Rust regex 语义不同）"),
    (re.compile(r"\\K"), "keep", "\\K 保持（Rust regex 不支持）"),
]
RE_FUNCS = {"compile", "match", "search", "fullmatch", "findall", "finditer", "sub", "subn", "split"}
# 逐文件处置判断：正则重度、依赖回溯语义的工具留 Python；其余迁移时改写
LEAVE_PYTHON = {
    "check_pairs.py": "回溯/条件多，留 Python 作判据基线",
    "check_academic.py": "规则密集，留 Python 作判据基线",
    "check_terms.py": "登记册解析规则密集，留 Python",
    "en_source_audit.py": "HTML 容错解析，留 Python",
    "parser.py": "HTML 解析器含大量容错分支，留 Python",
    "rebuild_catalog.py": "装配器与解析器耦合，留 Python",
    "catalog_drift.py": "网络/解析耦合，留 Python",
    "gen_en_summary.py": "纯函数但规则多，留 Python",
    "sync_official_snapshot.py": "解析器耦合，留 Python",
}


def _pattern(call):
    for arg in call.args:
        if isinstance(arg, ast.Constant) and isinstance(arg.value, str):
            return arg.value
        if isinstance(arg, ast.JoinedStr):
            return "<f-string>"
    return None


def scan_file(path):
    try:
        tree = ast.parse(open(path, encoding="utf-8").read())
    except (OSError, SyntaxError):
        return []
    out = []
    for node in ast.walk(tree):
        if not isinstance(node, ast.Call):
            continue
        fn = node.func
        name = fn.attr if isinstance(fn, ast.Attribute) else (fn.id if isinstance(fn, ast.Name) else "")
        if name not in RE_FUNCS:
            continue
        pat = _pattern(node)
        if pat is None or pat == "<f-string>":
            continue
        for rx, kind, desc in ISSUES:
            if rx.search(pat):
                out.append({
                    "file": os.path.relpath(path, ROOT).replace(os.sep, "/"),
                    "line": getattr(node, "lineno", 0),
                    "kind": kind,
                    "pattern": pat[:200],
                    "issue": desc,
                })
    return out


def audit():
    tools = os.path.join(ROOT, "tools")
    rows = []
    for fn in sorted(os.listdir(tools)):
        if fn.endswith(".py") and fn != "regex_audit.py":
            rows.extend(scan_file(os.path.join(tools, fn)))
    for row in rows:
        base = os.path.basename(row["file"])
        if base in LEAVE_PYTHON:
            row["disposition"] = "留 Python：" + LEAVE_PYTHON[base]
        elif row["kind"] == "backref":
            row["disposition"] = "留 Python（Rust regex 无反向引用）"
        elif row["kind"] in ("lookbehind", "conditional", "atomic", "possessive", "keep"):
            row["disposition"] = "迁移时改写（去回溯等价式）或留 Python"
        else:
            row["disposition"] = "迁移时改写（前瞻改两遍扫描）"
    by_kind = {}
    for row in rows:
        by_kind[row["kind"]] = by_kind.get(row["kind"], 0) + 1
    return {"rows": rows, "count": len(rows), "by_kind": by_kind}


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args(argv)
    result = audit()
    if args.json:
        print(json.dumps(result, ensure_ascii=False, sort_keys=True))
    else:
        print("正则语义审计：%d 条；分布 %s" % (result["count"], json.dumps(result["by_kind"], ensure_ascii=False)))
        for row in result["rows"][:40]:
            print("  %s:%d [%s] %s" % (row["file"], row["line"], row["kind"], row["issue"]))
        if result["count"] > 40:
            print("  … 其余 %d 条见 --json" % (result["count"] - 40))
    return 0


if __name__ == "__main__":
    sys.exit(main())
