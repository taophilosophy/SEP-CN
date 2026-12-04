# -*- coding: utf-8 -*-
"""锚点零命中率门禁（073-A1.9 临时 Python 入口；Rust 主实现为 `sep check term-anchor`）。

只统计 `specs/073-residual-consolidation/results/anchor-none.tsv` 的零命中行，
不惩罚有效／可解析锚点；锚点表缺失即硬错误。阈值默认 2.0%（A1.5 实测 96/9244≈1.04%）。
A3.4 迁移后本文件删除，check_all 改走 `sep check term-anchor`。
"""

import argparse
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TBX = os.path.join(ROOT, "baseline", "termbase", "terms.tbx")
NONE = os.path.join(ROOT, "specs", "073-residual-consolidation", "results", "anchor-none.tsv")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--threshold", type=float, default=2.0)
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()
    try:
        text = open(TBX, encoding="utf-8").read()
    except OSError as exc:
        print(f"读 terms.tbx 失败: {exc}", file=sys.stderr)
        return 2
    total = text.count("<conceptEntry ")
    try:
        rows = open(NONE, encoding="utf-8").read().splitlines()
    except OSError as exc:
        print(f"锚点表缺失（先跑 sep termbase anchors）: {exc}", file=sys.stderr)
        return 2
    zero = sum(1 for line in rows[1:] if line.strip())
    rate = zero * 100.0 / total if total else 0.0
    ok = rate <= args.threshold
    data = {
        "total": total,
        "zero_hit": zero,
        "rate_pct": round(rate, 4),
        "threshold_pct": args.threshold,
        "anchor_none": os.path.relpath(NONE, ROOT).replace(os.sep, "/"),
        "ok": ok,
    }
    if args.json:
        print(json.dumps(data, ensure_ascii=False))
    else:
        print(
            f"term-anchor：零命中 {zero}/{total}＝{rate:.2f}%，阈值 {args.threshold:.2f}% → "
            + ("绿" if ok else "红")
        )
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
