# -*- coding: utf-8 -*-
"""D3 判例表落盘。

rules/03 受 300 行／30KB 规则文件硬限（ADR-0004），容不下 27 行全表；
故全表落 specs/073-residual-consolidation/results/d3-cases.md，
rules/03 保留四出口规则＋稳定指针（HTML 注释区间，幂等重生成）。
D7 双向核对读全表文件。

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
CASES = os.path.join(RES, "d3-cases.md")
START = "<!-- d3-collision-cases:start -->"
END = "<!-- d3-collision-cases:end -->"


def main():
    rows = list(csv.reader(io.open(os.path.join(RES, "d3-collisions.tsv"), encoding="utf-8"), delimiter="\t"))[1:]
    lines = [
        "# D3 撞形判例表（27 组）",
        "",
        "> 073-D3 于 2026-12-05 裁定；四出口：豁免／改定／处置／残余并键（判据见 `specs/071-az-term-person-sweep/spec.md` §7.3）。"
        "规范句同时落在对应登记行依据列（并键组落于存续行）；“残余并键”两组的原撞形已因并键消失，表中保留历史判定。"
        "本表是 `rules/03-terminology.md` 撞形判例表的正文，机器核对见 `bin/d7_check.py`。",
        "",
        "| # | 撞形 | 成员键 | 出口 | 规范句 |",
        "| ---: | ---- | ---- | ---- | ---- |",
    ]
    for r in rows:
        form = r[1] if r[1] != "—" else "—（无原文）"
        lines.append(f"| {r[0]} | {form} | {r[2]} | {r[4]} | {r[5]} |")
    io.open(CASES, "w", encoding="utf-8", newline="\n").write("\n".join(lines) + "\n")

    block = "\n".join([
        START,
        "## 撞形判例表（073-D3）",
        "",
        "四出口：**豁免**（同概念异语）／**改定**（一方译法确错）／**处置**（同形异义，按语境分列）／**残余并键**（同概念重复登记，formerId 留痕）。"
        "27 组逐组规范句与成员键见 `specs/073-residual-consolidation/results/d3-cases.md`（机器核对 `bin/d7_check.py`）；改判须同步本指针与表文件。",
        "",
        END,
    ])
    text = io.open(RULES, encoding="utf-8").read()
    if START in text and END in text:
        pre = text.split(START)[0].rstrip("\n")
        post = text.split(END, 1)[1].lstrip("\n")
        new = pre + "\n\n" + block + "\n\n" + post
    else:
        anchor = "## 正反误用手册"
        pre, post = text.split(anchor, 1)
        new = pre.rstrip("\n") + "\n\n" + block + "\n\n" + anchor + post
    io.open(RULES, "w", encoding="utf-8", newline="\n").write(new)
    print("写入", CASES, "行数", len(lines))
    print("更新", RULES, "字节", len(new.encode("utf-8")))


if __name__ == "__main__":
    main()
