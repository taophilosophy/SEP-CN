# -*- coding: utf-8 -*-
"""D7 W3 收口双向核对。

校验：
  1 rules/03 撞形判例表 27 行 ↔ D3 清单 27 行（编号／撞形／出口一致，无表外新增）
  2 当前 termbase relations ① 的每一组都在判例表内（并键组已消失，允许表内多于当前）
  3 D1 52／D5 251／D6 336 三份清单 0 未判
退出码：0 全过；1 有不一致。

用法：python specs/073-residual-consolidation/bin/d7_check.py
"""

import csv
import io
import os
import re
import subprocess
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
RES = os.path.join(ROOT, "specs", "073-residual-consolidation", "results")
BIN = os.path.join(ROOT, "sep-core", "target", "debug", "sep.exe")
RULES = os.path.join(ROOT, "rules", "03-terminology.md")
START, END = "<!-- d3-collision-cases:start -->", "<!-- d3-collision-cases:end -->"


def read_tsv(name):
    return list(csv.reader(io.open(os.path.join(RES, name), encoding="utf-8"), delimiter="\t"))[1:]


def table_rows():
    text = io.open(RULES, encoding="utf-8").read()
    block = text.split(START, 1)[1].split(END, 1)[0]
    out = []
    for ln in block.split("\n"):
        if not ln.startswith("| ") or "---" in ln or "| # |" in ln:
            continue
        cells = [c.strip() for c in ln.strip().strip("|").split("|")]
        if len(cells) >= 5:
            out.append(cells[:5])
    return out


def norm_form(x):
    return "—" if x.startswith("—（无原文）") else x


def main():
    problems = []
    d3 = read_tsv("d3-collisions.tsv")
    tab = table_rows()
    if len(d3) != 27:
        problems.append(f"D3 清单应 27 行，实 {len(d3)}")
    if len(tab) != 27:
        problems.append(f"判例表应 27 行，实 {len(tab)}")
    for i, (a, b) in enumerate(zip(d3, tab), 1):
        if a[0] != b[0] or a[1] != norm_form(b[1]) or a[4] != b[3]:
            problems.append(f"第 {i} 行不一致：清单({a[0]},{a[1]},{a[4]}) vs 表({b[0]},{b[1]},{b[3]})")
    d3_forms = {r[1] for r in d3}
    tab_forms = {norm_form(r[1]) for r in tab}
    if d3_forms != tab_forms:
        problems.append(f"清单与判例表撞形集合不同：清单独有 {d3_forms - tab_forms}；表独有 {tab_forms - d3_forms}")

    # 当前 ①
    tmp = os.path.join(RES, "d7-relations.tsv")
    p = subprocess.run([BIN, "termbase", "relations", "--all", "--tsv", "--out", tmp, "--json"],
                       cwd=ROOT, capture_output=True, text=True, encoding="utf-8")
    if p.returncode != 0:
        problems.append(f"relations 失败：{p.stdout}\n{p.stderr}")
        cur = []
    else:
        cur = [r[1] for r in read_tsv("d7-relations.tsv") if r[0] == "collision"]
        for f in cur:
            if f not in tab_forms:
                problems.append(f"当前撞形组不在判例表：{f}")
    os.remove(tmp)

    # 三清单 0 未判
    d1 = read_tsv("pool-d1.tsv")
    if len(d1) != 52 or any(not r[12] for r in d1):
        problems.append(f"D1 应为 52 行且结论齐全，实 {len(d1)}")
    d5 = read_tsv("d5-variants.tsv")
    if len(d5) != 251 or any(not r[5] for r in d5):
        problems.append(f"D5 应为 251 行且结论齐全，实 {len(d5)}")
    d6 = read_tsv("d6-judgments.tsv")
    if len(d6) != 336 or any(not r[7] for r in d6):
        problems.append(f"D6 应为 336 行且结论齐全，实 {len(d6)}")

    print(f"判例表 {len(tab)} 行；D3 清单 {len(d3)} 行；当前 ① {len(cur)} 组")
    print(f"D1 {len(d1)} 行；D5 {len(d5)} 行；D6 {len(d6)} 行")
    if problems:
        print("FAIL")
        for x in problems:
            print(" -", x)
        return 1
    print("OK: 判例表双向一致；三清单 0 未判；当前撞形组全部有判例")
    return 0


if __name__ == "__main__":
    sys.exit(main())
