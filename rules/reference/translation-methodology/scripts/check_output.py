#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""翻译交付物只读检查器（v3）。

用途：检查中文 Markdown 交付物的文件编码、标题层级、脚注配对、
表格列数、代码围栏、相对链接、引号与基础排版卫生。脚本只读本地文件，
不联网、不写文件、不执行源文。

用法：
    python scripts/check_output.py FILE [FILE ...]
    python scripts/check_output.py --dir output
    python scripts/check_output.py --strict FILE
    python scripts/check_output.py --json FILE

退出码：0 通过；1 有错误；2 参数或内部错误。
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
from pathlib import Path

TOOL_VERSION = "3.0.0"
SCHEMA = "translation-methodology/check-output/v1"

FENCE_RE = re.compile(r"^(\s{0,3})(`{3,}|~{3,})\s*([^\s`]*)")
ATX_RE = re.compile(r"^(#{1,6})\s+(.*?)\s*#*\s*$")
SETEXT_RE = re.compile(r"^\s{0,3}(=+|-+)\s*$")
FOOT_REF_RE = re.compile(r"\[\^([^\]\s]+)\](?!:)")
FOOT_DEF_RE = re.compile(r"(?m)^\s{0,3}\[\^([^\]\s]+)\]:")
LINK_RE = re.compile(r"!?\[([^\]]*)\]\(([^)\n]*)\)")
REF_DEF_RE = re.compile(r"^\s{0,3}\[([^\]]+)\]:\s*(\S+)(?:\s+[\"'(].*)?$")
REF_USE_RE = re.compile(r"!?\[([^\]]+)\]\[([^\]]*)\]")
HTML_COMMENT_RE = re.compile(r"<!--.*?-->", re.S)
RIGHT_ANGLE_RE = re.compile(r"[\u300c-\u300f\uff62\uff63]")
FULLWIDTH_STRAIGHT_RE = re.compile(r"[\uff02\uff07]")
CONTROL_RE = re.compile(r"[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]")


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

    def promote_warnings(self):
        for item in self.warnings:
            self.errors.append(dict(item, code="WARN-" + item["code"]))
        self.warnings = []


def mask_inline(line):
    """去掉行内代码（支持任意长度反引号串）。"""
    out = []
    i = 0
    n = len(line)
    while i < n:
        if line[i] == "`":
            j = i
            while j < n and line[j] == "`":
                j += 1
            run = line[i:j]
            k = line.find(run, j)
            if k == -1:
                out.append(line[i:])
                break
            out.append(" " * (k + len(run) - i))
            i = k + len(run)
        else:
            out.append(line[i])
            i += 1
    return "".join(out)


def mask_code(lines):
    """把代码围栏、行内代码与 HTML 注释替换为空白，保留行数。"""
    text = "\n".join(lines)
    text = HTML_COMMENT_RE.sub(lambda m: "\n" * m.group(0).count("\n"), text)
    src = text.splitlines()
    out = []
    in_fence = False
    fence_char = ""
    fence_len = 0
    for line in src:
        m = FENCE_RE.match(line)
        if m:
            marker = m.group(2)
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
        out.append(mask_inline(line))
    # 行数对齐（HTML 注释替换可能改变行数）
    while len(out) < len(lines):
        out.append("")
    return out[:len(lines)]


def split_cells(line):
    """按未转义、且不在行内代码中的竖线切分表格单元格。"""
    cells = []
    buf = []
    i = 0
    n = len(line)
    in_code = 0
    while i < n:
        ch = line[i]
        if ch == "`":
            j = i
            while j < n and line[j] == "`":
                j += 1
            run = j - i
            if in_code == 0:
                in_code = run
            elif in_code == run:
                in_code = 0
            buf.append(line[i:j])
            i = j
            continue
        if ch == "\\" and i + 1 < n and line[i + 1] == "|":
            buf.append("|")
            i += 2
            continue
        if ch == "|" and in_code == 0:
            cells.append("".join(buf))
            buf = []
            i += 1
            continue
        buf.append(ch)
        i += 1
    cells.append("".join(buf))
    stripped = line.strip()
    if stripped.startswith("|"):
        cells = cells[1:]
    if stripped.endswith("|") and not stripped.endswith("\\|"):
        cells = cells[:-1]
    return cells


def is_separator_row(line):
    stripped = line.strip()
    if not stripped or "|" not in stripped:
        return False
    cells = split_cells(stripped)
    if not cells:
        return False
    return all(re.fullmatch(r"\s*:?-{3,}:?\s*", c) for c in cells)


def check_file(path, report):
    data = path.read_bytes()
    if data.startswith(b"\xef\xbb\xbf"):
        report.error("E_BOM", "encoding", path, "文件含 UTF-8 BOM")
    if b"\r\n" in data:
        report.error("E_CRLF", "encoding", path, "文件含 CRLF；应为 LF")
    if data and not data.endswith(b"\n"):
        report.error("E_FINAL_NEWLINE", "encoding", path, "文件末尾缺少换行")
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError as exc:
        report.error("E_UTF8", "encoding", path, "不是合法 UTF-8：%s" % exc)
        return
    lines = text.splitlines()
    if CONTROL_RE.search(text):
        report.error("E_CONTROL", "encoding", path, "含不可见控制字符")
    masked = mask_code(lines)
    check_quotes(path, masked, report)
    check_headings(path, masked, report)
    check_footnotes(path, "\n".join(masked), report)
    check_tables(path, masked, report)
    check_fences(path, lines, report)
    check_links(path, masked, report)
    check_whitespace(path, lines, report)


def check_quotes(path, lines, report):
    for lineno, line in enumerate(lines, 1):
        if RIGHT_ANGLE_RE.search(line):
            report.error("E_RIGHT_ANGLE_QUOTE", "quote", path, "第 %d 行含直角引号" % lineno, lineno)
        if FULLWIDTH_STRAIGHT_RE.search(line):
            report.error("E_FULLWIDTH_QUOTE", "quote", path, "第 %d 行含全角直引号" % lineno, lineno)
        if '"' in line:
            report.error("E_STRAIGHT_QUOTE", "quote", path, "第 %d 行含英文直双引号" % lineno, lineno)
        for m in re.finditer(r"'", line):
            pos = m.start()
            prev = line[pos - 1] if pos > 0 else ""
            nxt = line[pos + 1] if pos + 1 < len(line) else ""
            if re.match(r"[A-Za-z0-9]", prev) and re.match(r"[A-Za-z0-9]", nxt):
                continue  # 英文撇号
            report.warn("W_STRAIGHT_SINGLE_QUOTE", "quote", path, "第 %d 行含英文直单引号" % lineno, lineno)


def check_headings(path, lines, report):
    levels = []
    i = 0
    n = len(lines)
    while i < n:
        line = lines[i]
        m = ATX_RE.match(line)
        if m:
            levels.append((i + 1, len(m.group(1)), m.group(2)))
            i += 1
            continue
        if i + 1 < n and line.strip() and SETEXT_RE.match(lines[i + 1]) and not line.lstrip().startswith((">", "|")):
            level = 1 if lines[i + 1].strip().startswith("=") else 2
            levels.append((i + 1, level, line.strip()))
            i += 2
            continue
        i += 1
    if not levels:
        report.error("E_NO_HEADING", "heading", path, "没有标题")
        return
    if levels[0][1] != 1:
        report.error("E_FIRST_H1", "heading", path, "第一个标题应为 H1，实际 H%d" % levels[0][1], levels[0][0])
    if sum(1 for _, lv, _ in levels if lv == 1) != 1:
        report.error("E_H1_COUNT", "heading", path, "应恰有一个 H1")
    prev = 0
    seen = {}
    for lineno, level, title in levels:
        if not title:
            report.error("E_EMPTY_HEADING", "heading", path, "第 %d 行标题为空" % lineno, lineno)
        if prev and level > prev + 1:
            report.error("E_HEADING_SKIP", "heading", path,
                         "第 %d 行 H%d 跳级（前一个 H%d）：%s" % (lineno, level, prev, title), lineno)
        if title in seen:
            report.warn("W_DUPLICATE_HEADING", "heading", path,
                        "第 %d 行标题与第 %d 行重复：%s" % (lineno, seen[title], title), lineno)
        else:
            seen[title] = lineno
        prev = level


def check_footnotes(path, text, report):
    refs = FOOT_REF_RE.findall(text)
    defs = FOOT_DEF_RE.findall(text)
    def_counts = {}
    for key in defs:
        def_counts[key] = def_counts.get(key, 0) + 1
    for key, count in sorted(def_counts.items()):
        if count > 1:
            report.error("E_FOOTNOTE_DUP_DEF", "footnote", path, "脚注定义 [^%s] 重复 %d 次" % (key, count))
    for key in sorted(set(refs)):
        if key not in def_counts:
            report.error("E_FOOTNOTE_MISSING_DEF", "footnote", path, "脚注 marker [^%s] 无定义" % key)
    for key in sorted(set(def_counts)):
        if key not in refs:
            report.warn("W_FOOTNOTE_UNUSED", "footnote", path, "脚注定义 [^%s] 无 marker" % key)


def check_tables(path, lines, report):
    i = 0
    n = len(lines)
    while i < n:
        line = lines[i]
        if "|" not in line or line.lstrip().startswith(">"):
            i += 1
            continue
        # 表格：当前行有竖线，且下一行是分隔行
        if i + 1 < n and is_separator_row(lines[i + 1]):
            header = split_cells(line.strip())
            sep = split_cells(lines[i + 1].strip())
            expected = len(header)
            if len(sep) != expected:
                report.error("E_TABLE_SEP", "table", path,
                             "第 %d 行分隔行列数 %d，表头 %d" % (i + 2, len(sep), expected), i + 2)
            j = i + 2
            while j < n and lines[j].strip() and "|" in lines[j]:
                cols = len(split_cells(lines[j].strip()))
                if cols != expected:
                    report.error("E_TABLE_COLS", "table", path,
                                 "第 %d 行列数 %d，表头 %d" % (j + 1, cols, expected), j + 1)
                j += 1
            i = j
            continue
        i += 1


def check_fences(path, lines, report):
    in_fence = False
    fence_char = ""
    fence_len = 0
    start = 0
    for i, line in enumerate(lines, 1):
        m = FENCE_RE.match(line)
        if not m:
            continue
        marker = m.group(2)
        info = m.group(3)
        if not in_fence:
            in_fence = True
            fence_char = marker[0]
            fence_len = len(marker)
            start = i
            if not info:
                report.warn("W_FENCE_LANG", "code", path, "第 %d 行代码围栏缺语言标注" % i, i)
            elif "`" in info:
                report.error("E_FENCE_INFO", "code", path, "第 %d 行代码围栏信息串含反引号" % i, i)
        elif marker[0] == fence_char and len(marker) >= fence_len and not info:
            in_fence = False
            fence_char = ""
            fence_len = 0
    if in_fence:
        report.error("E_FENCE_UNCLOSED", "code", path, "第 %d 行代码围栏未闭合" % start, start)


def _slugify(title):
    slug = title.strip().lower()
    slug = re.sub(r"`[^`]*`", "", slug)
    slug = re.sub(r"[^\w\u4e00-\u9fff\s-]", "", slug)
    slug = re.sub(r"\s+", "-", slug)
    return slug.strip("-")


def _headings(path):
    text = path.read_text(encoding="utf-8")
    lines = mask_code(text.splitlines())
    out = set()
    for line in lines:
        m = ATX_RE.match(line)
        if m:
            out.add(_slugify(m.group(2)))
    return out


def _split_target(raw):
    raw = raw.strip()
    if raw.startswith("<"):
        end = raw.find(">")
        if end != -1:
            return raw[1:end]
    parts = raw.split()
    return parts[0] if parts else ""


def check_links(path, lines, report):
    text = "\n".join(lines)
    definitions = {}
    for lineno, line in enumerate(lines, 1):
        m = REF_DEF_RE.match(line)
        if m:
            key = m.group(1).strip().lower()
            if key in definitions:
                report.warn("W_REF_DEF_DUP", "link", path, "第 %d 行引用定义重复：%s" % (lineno, key), lineno)
            definitions[key] = m.group(2)
    for lineno, line in enumerate(lines, 1):
        for m in LINK_RE.finditer(line):
            label, raw = m.group(1), m.group(2)
            target = _split_target(raw)
            if not target:
                report.error("E_LINK_EMPTY", "link", path, "第 %d 行链接目标为空" % lineno, lineno)
                continue
            if target.startswith(("http://", "https://", "mailto:", "tel:")):
                continue
            if target.startswith("#"):
                fragment = target[1:]
                if fragment and fragment not in _headings(path):
                    report.warn("W_LINK_ANCHOR", "link", path,
                                "第 %d 行锚点可能不存在：%s" % (lineno, target), lineno)
                continue
            clean = target.split("#", 1)[0]
            resolved = (path.parent / clean).resolve()
            if not resolved.exists():
                report.error("E_LINK_BROKEN", "link", path, "第 %d 行坏链：%s" % (lineno, raw), lineno)
        for m in REF_USE_RE.finditer(line):
            key = (m.group(2) or m.group(1)).strip().lower()
            if key and key not in definitions:
                report.warn("W_REF_UNDEFINED", "link", path,
                            "第 %d 行引用链接未定义：%s" % (lineno, key), lineno)


def check_whitespace(path, lines, report):
    blank_run = 0
    for lineno, line in enumerate(lines, 1):
        if line.rstrip() != line:
            report.warn("W_TRAILING_SPACE", "whitespace", path, "第 %d 行有行尾空格" % lineno, lineno)
        if "\t" in line:
            report.warn("W_TAB", "whitespace", path, "第 %d 行含制表符" % lineno, lineno)
        if not line.strip():
            blank_run += 1
            if blank_run > 2:
                report.warn("W_BLANK_RUN", "whitespace", path, "第 %d 行出现连续 3 个以上空行" % lineno, lineno)
        else:
            blank_run = 0
        if len(line) > 200:
            report.warn("W_LONG_LINE", "whitespace", path, "第 %d 行超过 200 字符（%d）" % (lineno, len(line)), lineno)


def main(argv=None):
    parser = argparse.ArgumentParser(description="只读检查中文 Markdown 交付物")
    parser.add_argument("files", nargs="*", help="待检查的 Markdown 文件")
    parser.add_argument("--dir", help="递归检查目录下的 *.md")
    parser.add_argument("--exclude", action="append", default=[], help="排除的目录名或 glob 模式（可重复）")
    parser.add_argument("--strict", action="store_true", help="警告按错误处理")
    parser.add_argument("--json", action="store_true", help="输出 JSON")
    parser.add_argument("--format", choices=("text", "json"), default=None)
    parser.add_argument("--quiet", action="store_true", help="只输出汇总")
    parser.add_argument("--version", action="version", version="%(prog)s " + TOOL_VERSION)
    args = parser.parse_args(argv)
    paths = []
    if args.dir:
        d = Path(args.dir)
        if not d.is_dir():
            print("错误：目录不存在：%s" % d, file=sys.stderr)
            return 2
        import fnmatch
        for path in sorted(d.rglob("*.md")):
            rel = path.relative_to(d)
            if any(fnmatch.fnmatch(part, pat) for part in rel.parts for pat in args.exclude):
                continue
            paths.append(path)
    paths.extend(Path(p) for p in args.files)
    seen = set()
    unique = []
    for p in paths:
        key = str(p.resolve())
        if key not in seen:
            seen.add(key)
            unique.append(p)
    report = Report()
    if not unique:
        report.error("E_NO_INPUT", "input", Path("."), "没有输入文件")
    for path in unique:
        if not path.is_file():
            report.error("E_INPUT_MISSING", "input", path, "文件不存在")
            continue
        check_file(path, report)
    if args.strict:
        report.promote_warnings()
    result = {
        "schema": SCHEMA,
        "tool_version": TOOL_VERSION,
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
        print("check_output 内部错误：%s" % exc, file=sys.stderr)
        sys.exit(2)
