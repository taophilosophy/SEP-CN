#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""单体文件大小门禁（ADR-0004 + 2026-10-27 规则文本专用阈值）。

叙事/规则/规格/指南类 markdown 单文件超过阈值（1000 行或 100KB）任一，
必须按文件夹拆分：X.md → X/index.md + 按节/附录归类的子文件。
约束性规则（rules/0X.md）适用更严阈值（300 行或 30KB）：超过即按主题拆分为
目录 rules/0X/，每文件一主题，分别存放具体规则（rules/README 规则地图同步）。
SEP 词条本体不在管辖范围；数据登记册与工具生成物豁免（见 ADR-0004 豁免表）。
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LIMIT_LINES = 1000
LIMIT_BYTES = 100 * 1024

# 规则文本专用更严阈值：约束性规则 rules/0X.md 超 300 行或 30KB 任一即按主题拆目录
RULE_LIMIT_LINES = 300
RULE_LIMIT_BYTES = 30 * 1024
RULE_FILES = re.compile(r"^rules/0[1-9][^/]*\.md$")

# 扫描根：根级散页 + 叙事/规则/规格/指南目录；词条本体目录（zh/、en/、html/）不扫
SCAN_DIRS = ("rules", "specs", "qian-yan", "guan-yu", "fang-fa-lun", "jian-yi-shu", ".specify")

# 豁免：单一事实源登记册（工具按单文件解析，拆分须先走 spec 改解析器）与工具生成物
EXEMPT = {
    "SUMMARY.md",
    "mu-lu-s.md",
    "shu-yu-biao.md",  # 术语登记册（ADR-0036 改名，原 yi-zhe-shuo-ming.md）
    "ren-ming-biao.md",  # ADR-0012 人名登记册，同性质豁免
    "PROGRESS.md",
}

# 工具生成物（逐日重建、非叙事文档，ADR-0004 豁免表）：术语审阅报告由
# tools/term_audit.py 生成，体量随登记册行数增长，拆分须先改生成器与解析器。
# 2026-11-12 补记：016 目录重建预览稿由 bin/generate.py 单文件输出、仅供用户
# 审阅，无任何解析器依赖；拆分须先改生成器且破坏对照审阅，同按生成物豁免。
EXEMPT_RES = (
    re.compile(r"^specs/008-terminology-campaign/results/audit-\d{4}-\d{2}-\d{2}\.md$"),
    re.compile(r"^specs/016-mulu-history-recategorize/results/mu-lu-s\.preview\.md$"),
)


def is_exempt(rel: str) -> bool:
    return rel.split("/")[-1] in EXEMPT or any(p.match(rel) for p in EXEMPT_RES)


def limits_for(rel: str) -> tuple[int, int]:
    if RULE_FILES.match(rel):
        return RULE_LIMIT_LINES, RULE_LIMIT_BYTES
    return LIMIT_LINES, LIMIT_BYTES


def over_limit(lines: int, size: int, limits: tuple[int, int]) -> bool:
    ll, lb = limits
    return lines > ll or size > lb


def iter_docs(root: Path = ROOT):
    yield from sorted(root.glob("*.md"))
    for name in SCAN_DIRS:
        base = root / name
        if base.is_dir():
            yield from sorted(base.rglob("*.md"))


def scan(root: Path = ROOT):
    """返回 [(相对路径, 行数, 字节数)]，按字节数降序。"""
    rows = []
    for path in iter_docs(root):
        data = path.read_bytes()
        rows.append((path.relative_to(root).as_posix(), data.count(b"\n"), len(data)))
    rows.sort(key=lambda r: r[2], reverse=True)
    return rows


def main(argv=None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--json", action="store_true", help="结构化输出（黄金测试用）")
    args = ap.parse_args(argv)
    rows = scan()
    violations = []
    for rel, lines, size in rows:
        if is_exempt(rel):
            continue
        ll, lb = limits_for(rel)
        if lines > ll or size > lb:
            violations.append((rel, lines, size, (ll, lb)))

    if args.json:
        print(
            json.dumps(
                {
                    "scanned": len(rows),
                    "limits": {
                        "lines": LIMIT_LINES,
                        "bytes": LIMIT_BYTES,
                        "rule_lines": RULE_LIMIT_LINES,
                        "rule_bytes": RULE_LIMIT_BYTES,
                    },
                    "violations": [
                        {"path": rel, "lines": lines, "bytes": size, "limit_lines": ll, "limit_bytes": lb}
                        for rel, lines, size, (ll, lb) in violations
                    ],
                },
                ensure_ascii=False,
                sort_keys=True,
            )
        )
        return 1 if violations else 0

    print(
        f"单体文件门禁（ADR-0004 + 规则文本阈值）：扫描 {len(rows)} 个 markdown，"
        f"通用阈值 {LIMIT_LINES} 行 / {LIMIT_BYTES} 字节，"
        f"约束性规则 rules/0X 专用 {RULE_LIMIT_LINES} 行 / {RULE_LIMIT_BYTES} 字节"
    )
    print("体量前 10（* 为豁免登记册/生成物）：")
    for rel, lines, size in rows[:10]:
        mark = " *" if is_exempt(rel) else ""
        print(f"  {size:>9} 字节 {lines:>5} 行  {rel}{mark}")
    if violations:
        print(f"HARD ERRORS: {len(violations)}")
        for rel, lines, size, (ll, lb) in violations:
            why = []
            if lines > ll:
                why.append(f"{lines} 行 > {ll}")
            if size > lb:
                why.append(f"{size} 字节 > {lb}")
            if (ll, lb) == (RULE_LIMIT_LINES, RULE_LIMIT_BYTES):
                print(
                    f"  超限：{rel}（{'、'.join(why)}）→ 按主题拆分为目录 rules/{rel.split('/')[1].split('-')[0]}/，规则地图同步"  # noqa: E501
                )
            else:
                print(f"  超限：{rel}（{'、'.join(why)}）→ 按 ADR-0004 拆分为文件夹")
        return 1
    print("OK：受管文件全部达标")
    return 0


if __name__ == "__main__":
    sys.exit(main())
