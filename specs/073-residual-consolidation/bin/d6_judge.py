# -*- coding: utf-8 -*-
"""D6 336 条无原文归并行别名补齐判定。

口径：归并行（键含 /）且第二列（术语＝原文、人名＝别名）为“—”的 336 行，
逐条判是否应补该列；本批结论全部为不补，按四类理由落表。

产物：results/d6-judgments.tsv。只报告，不写库。

用法：python specs/073-residual-consolidation/bin/d6_judge.py
"""

import csv
import io
import os
import re
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
RES = os.path.join(ROOT, "specs", "073-residual-consolidation", "results")
BOOK = re.compile(r"(^|\s)(De |On |In |Ad |Contra |Commentarius|Quod |Fabula|Satellitium|Exercitationes|Dialectices|Censura|El examen|Either)")


def category(r):
    if r[0] == "人名":
        return "人名", "人名键已含姓名倒序／全名／简名；别名列“—”为体例常态，不补"
    basis = r[11]
    if "查无原生文字" in basis or "原文列：工具书查无" in basis or "查无" in basis and "原文列" in basis:
        return "非英语查无", "非英语原文查无，按 ADR-0087 留“—”为终态，不补"
    if BOOK.search(r[2]) or "Commentary" in r[2] or " / On " in r[2] or re.search(r"[A-Za-z]{4,} / [A-Za-z]{4,}", r[2]):
        return "书目", "书目键拉丁题／英译题并列，中文书名一形已覆盖，不补"
    if re.match(r"^(ens|esse|quid|actus|potentia|forma|materia|substantia|accidens)\b", r[2]):
        return "非英语原形", "键即拉丁原形（经院术语），原文列按体例作“—”，不补"
    return "英语术语", "英语术语按体例原文列作“—”；键内异形／单复数／全称简称已在键中，译名一形已足，不补"


def main():
    rows = list(csv.reader(io.open(os.path.join(RES, "d6-alias.tsv"), encoding="utf-8"), delimiter="\t"))
    out = []
    for i, r in enumerate(rows[1:], 1):
        cat, why = category(r)
        out.append([str(i), r[0], r[1], r[2], r[4], r[5], cat, "不补", why, r[11][:160]])
    with io.open(os.path.join(RES, "d6-judgments.tsv"), "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(["序号", "表", "行", "键", "译法", "首现", "类别", "结论", "理由", "依据摘录"])
        w.writerows(out)
    from collections import Counter
    print("行数", len(out), dict(Counter(r[6] for r in out)), dict(Counter(r[7] for r in out)))
    print("落盘", os.path.join(RES, "d6-judgments.tsv"))


if __name__ == "__main__":
    main()
