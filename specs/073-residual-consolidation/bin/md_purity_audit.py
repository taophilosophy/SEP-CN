#!/usr/bin/env python3
"""en/ Markdown 纯度审计（只读）。

铁律（用户 2026-12-06；ADR-0121 §5）：非必要不转义；Markdown 非必要（如特殊表格）
不得出现 HTML；文字中的字面 `<...>` 若会被 CommonMark 当作 raw HTML，须以最小手段
保持可见。本脚本只盘点，不改文件：
  1. HTML 标签：按「表格内／表格外」「代码内／代码外」「数学内／数学外」分类；
  2. 反斜杠转义：按被转义字符与上下文分类；
  3. 违规清单：表格外、非必要行内语义（sub／sup／br／wbr／span／img）之外的裸尖括号，
     这些会被 CommonMark 吞字，属 A2.3b 转换器待修项。

用法: python specs/073-residual-consolidation/bin/md_purity_audit.py [--json]
输出: state/en-md-purity-audit.tsv（全量盘点，运行态不入库）、
      results/en-md-purity-violations.tsv（违规清单，入库证据）、stdout 摘要。
"""

from __future__ import annotations

import json
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
EN = ROOT / "en"
OUT = ROOT / "state" / "en-md-purity-audit.tsv"
VIOL = ROOT / "specs" / "073-residual-consolidation" / "results" / "en-md-purity-violations.tsv"

# ADR-0121 §5：表格外的「必要行内语义」白名单；此外的裸尖括号一律按违规计。
INLINE_OK = {"sub", "sup", "br", "wbr", "span", "img"}

TAG_RE = re.compile(r"</?([A-Za-z][A-Za-z0-9]*)(?:\s[^<>]*)?/?>")
ESC_RE = re.compile(r"\\([\\`*_{}\[\]()#+\-.!$<>|~])")
FENCE_RE = re.compile(r"^\s{0,3}(```|~~~)")
INLINE_CODE_RE = re.compile(r"`[^`\n]*`")
MATH_BLOCK_RE = re.compile(r"\$\$")


def strip_inline(line: str) -> str:
    """去掉行内代码与行内数学，避免把代码/公式里的标签或反斜杠计入。"""
    line = INLINE_CODE_RE.sub("``", line)
    # 行内数学 $...$（不跨行）；保留 $$ 块由调用方跳过。
    line = re.sub(r"(?<!\$)\$(?!\$)[^$\n]+\$(?!\$)", "$M$", line)
    return line


def audit_file(path: Path) -> list[dict]:
    rows: list[dict] = []
    in_fence = False
    in_table = False
    in_display_math = False
    text = path.read_text(encoding="utf-8", errors="replace")
    for no, raw in enumerate(text.splitlines(), 1):
        line = raw
        if FENCE_RE.match(line):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        # $$ 显示数学块（独占行或成对）
        if MATH_BLOCK_RE.search(line):
            if len(MATH_BLOCK_RE.findall(line)) % 2 == 1:
                in_display_math = not in_display_math
                continue
            if in_display_math:
                continue
        if in_display_math:
            continue
        low = line.lower()
        if "<table" in low:
            in_table = True
        table_ctx = in_table
        if "</table>" in low:
            in_table = False
        ctx = "table" if table_ctx else "outer"
        scan = strip_inline(line)
        for m in TAG_RE.finditer(scan):
            tag = m.group(1).lower()
            rows.append(
                {
                    "kind": "tag",
                    "path": path.relative_to(ROOT).as_posix(),
                    "line": no,
                    "item": tag,
                    "ctx": ctx,
                    "text": m.group(0)[:60],
                }
            )
        for m in ESC_RE.finditer(scan):
            rows.append(
                {
                    "kind": "escape",
                    "path": path.relative_to(ROOT).as_posix(),
                    "line": no,
                    "item": "\\" + m.group(1),
                    "ctx": ctx,
                    "text": scan[max(0, m.start() - 20) : m.end() + 20],
                }
            )
    return rows


def main() -> int:
    rows: list[dict] = []
    files = sorted(EN.rglob("*.md"))
    for p in files:
        rows.extend(audit_file(p))

    def write_tsv(path: Path, data: list[dict]) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("w", encoding="utf-8", newline="\n") as fh:
            fh.write("kind\tpath\tline\titem\tctx\ttext\n")
            for r in data:
                text = r["text"].replace("\t", " ").replace("\n", " ")
                fh.write(
                    f"{r['kind']}\t{r['path']}\t{r['line']}\t{r['item']}\t{r['ctx']}\t{text}\n"
                )

    violations = [
        r
        for r in rows
        if r["kind"] == "tag" and r["ctx"] == "outer" and r["item"] not in INLINE_OK
    ]
    write_tsv(OUT, rows)
    write_tsv(VIOL, violations)

    tags = Counter((r["item"], r["ctx"]) for r in rows if r["kind"] == "tag")
    escs = Counter((r["item"], r["ctx"]) for r in rows if r["kind"] == "escape")
    tag_files = Counter(r["path"] for r in rows if r["kind"] == "tag")
    esc_files = Counter(r["path"] for r in rows if r["kind"] == "escape")

    summary = {
        "files": len(files),
        "tag_occurrences": sum(tags.values()),
        "tag_files": len(tag_files),
        "escape_occurrences": sum(escs.values()),
        "escape_files": len(esc_files),
        "violations": len(violations),
        "violation_files": len({r["path"] for r in violations}),
        "tags": {f"{k[0]}@{k[1]}": v for k, v in tags.most_common()},
        "escapes": {f"{k[0]}@{k[1]}": v for k, v in escs.most_common()},
        "out": str(OUT.relative_to(ROOT)),
        "viol": str(VIOL.relative_to(ROOT)),
    }
    if "--json" in sys.argv:
        print(json.dumps(summary, ensure_ascii=False, indent=2))
    else:
        print(
            f"files={summary['files']} tag={summary['tag_occurrences']} "
            f"esc={summary['escape_occurrences']} "
            f"violations={summary['violations']}（{summary['violation_files']} 件）"
        )
        for k, v in summary["tags"].items():
            print(f"  tag {k}: {v}")
        for k, v in summary["escapes"].items():
            print(f"  esc {k}: {v}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
