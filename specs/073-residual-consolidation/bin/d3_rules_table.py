# -*- coding: utf-8 -*-
"""把 D3 27 组判例写进 rules/03 的“撞形判例表”。

幂等：以 HTML 注释标记区间，重复运行只替换区间内容。
用法：python specs/073-residual-consolidation/bin/d3_rules_table.py
"""

import csv
import io
import os
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
RES = os.path.join(ROOT, "specs", "073-residual-consolidation", "results")
RULES = os.path.join(ROOT, "rules", "03-terminology.md")
START = "<!-- d3-collision-cases:start -->"
END = "<!-- d3-collision-cases:end -->"


def main():
    rows = list(csv.reader(io.open(os.path.join(RES, "d3-collisions.tsv"), encoding="utf-8"), delimiter="\t"))[1:]
    lines = [
        START,
        "## 撞形判例表（073-D3，2026-12-05）",
        "",
        "> 本表是 073-D3 的 27 组真撞形逐一裁定，也是 G-19 所称“本文件判例表”的落点。"
        "每行规范句同时落在对应登记行依据列（并键组落于存续行）；判据与四出口见 `specs/071-az-term-person-sweep/spec.md` §7.3。"
        "“残余并键”两组的原撞形已因并键消失，表中保留历史判定。",
        "",
        "| # | 撞形 | 成员键 | 出口 | 规范句 |",
        "| ---: | ---- | ---- | ---- | ---- |",
    ]
    for r in rows:
        g, form, members, n, exit_, sentence = r[0], r[1], r[2], r[3], r[4], r[5]
        form = form if form != "—" else "—（无原文）"
        lines.append(f"| {g} | {form} | {members} | {exit_} | {sentence} |")
    lines += ["", END]
    block = "\n".join(lines)

    text = io.open(RULES, encoding="utf-8").read()
    if START in text and END in text:
        pre = text.split(START)[0].rstrip("\n")
        post = text.split(END, 1)[1].lstrip("\n")
        new = pre + "\n\n" + block + "\n\n" + post
    else:
        anchor = "## 正反误用手册"
        if anchor not in text:
            raise SystemExit("未找到插入锚点")
        pre, post = text.split(anchor, 1)
        new = pre.rstrip("\n") + "\n\n" + block + "\n\n" + anchor + post
    io.open(RULES, "w", encoding="utf-8", newline="\n").write(new)
    print("写入", RULES, "行数", len(new.split("\n")))


if __name__ == "__main__":
    main()
