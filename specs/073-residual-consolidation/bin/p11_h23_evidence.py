# -*- coding: utf-8 -*-
"""H2／H3 证据生成器（073-H，只读、可复跑）。

输入：results/p11-triage.json（H0 原分类，484 行）＋ results/h1-484-reclass.tsv（H1 修正分类）。
输出：results/h2-p11-e-class.tsv（H0 E 类 20 行）、results/h3-p11-d-class.tsv（H0 D 类 122 行）。
结论只做“保留／补全”二值；本卡 0 条补全（ADR-0078 存量不改），例外登记 baseline/p11-variants.tsv。
"""
import io
import json
import os
import sys

sys.dont_write_bytecode = True
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
RES = os.path.join(ROOT, "specs", "073-residual-consolidation", "results")
TRIAGE = os.path.join(RES, "p11-triage.json")
RECLASS = os.path.join(RES, "h1-484-reclass.tsv")
OUT_H2 = os.path.join(RES, "h2-p11-e-class.tsv")
OUT_H3 = os.path.join(RES, "h3-p11-d-class.tsv")

SPECIAL = {
    56: "本地短写索引词（条目正题 Croce, Benedetto）；右段为主题路径英文；变体登记",
    865: "上游索引项 abortion, ethics of 的倒装变体；变体登记",
    2125: "本地主题索引词；右段为主题路径英文（中文目标“生物医学伦理学：隐私与医疗”）；变体登记",
}
REASON = {
    "A_upstream": "与上游 contents 索引对逐字对应（A 类）；H0 分诊 norm 大小写缺陷误分",
    "B_index_title": "左段上游索引项、右段 baseline 标题（B 类）；H0 分诊 norm 大小写缺陷误分",
    "B2_index_uptarget": "左段上游索引项、右段上游目标（B2 类）；H0 误分",
    "B3_index_other": "左段上游索引项（B3 类）；H0 误分",
    "C_title": "左段 baseline 标题（C 类）；保留",
    "E_selfref": "上游索引项变体；变体登记",
    "D_variant": "本地主题式别名；变体登记",
}


def load_reclass():
    got = {}
    for raw in io.open(RECLASS, encoding="utf-8").read().split("\n")[1:]:
        if not raw.strip():
            continue
        c = raw.split("\t")
        got[int(c[0])] = {"new_class": c[2], "left": c[3], "right": c[4], "L": c[7], "R": c[8], "orphan": c[9]}
    return got


def main():
    data = json.load(io.open(TRIAGE, encoding="utf-8"))
    reclass = load_reclass()
    h2 = [r for r in data["rows"] if r["class"] == "E_selfref"]
    h3 = [r for r in data["rows"] if r["class"] == "D_variant"]
    for name, rows, path in (("H2", h2, OUT_H2), ("H3", h3, OUT_H3)):
        cols = ["line", "zh_index", "zh_target", "left", "right", "old_class", "new_class", "L", "R", "decision", "reason"]
        with io.open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write("\t".join(cols) + "\n")
            for r in rows:
                x = reclass[r["line"]]
                reason = SPECIAL.get(r["line"]) or REASON.get(x["new_class"], "保留")
                vals = [r["line"], r["zh_index"], r["zh_target"], r["left"], r["right"],
                        r["class"], x["new_class"], x["L"], x["R"], "retain", reason]
                f.write("\t".join(str(v).replace("\t", " ") for v in vals) + "\n")
        print("%s: %d 行 -> %s" % (name, len(rows), os.path.relpath(path, ROOT)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
