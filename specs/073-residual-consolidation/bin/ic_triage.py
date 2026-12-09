# -*- coding: utf-8 -*-
"""I-c 试点裁定表：对 freq≥5 的 new/pool_unjudged 候选逐条给档、译法、依据、出口。

人审判定（2026-12-09）；B_check 的译法为待核提案，未核证不得进正文/TBX。
用法：
  python specs/073-residual-consolidation/bin/ic_triage.py \
    --candidates state/az-c-pilot-candidates-v4.tsv \
    --out specs/073-residual-consolidation/results/az/c/adjudication.tsv
"""

import argparse
import csv
import json
import sys
from collections import Counter
from pathlib import Path

DECISIONS = {
    ("callicles-thrasymachus", "immoralism"): ("A_direct", "非道德主义", "学界通行（尼采研究常用“非道德主义”）；Tavily 核证 2026-12-09；首见 callicles-thrasymachus", "registered"),
    ("callicles-thrasymachus", "conventional justice"): ("A_direct", "习俗正义", "学界通行（柏拉图研究，与自然正义相对）；Tavily 核证 2026-12-09；首见 callicles-thrasymachus", "registered"),
    ("callicles-thrasymachus", "superior man"): ("B_check", "优越者", "待核：柏拉图《高尔吉亚篇》语境", "verify"),
    ("callicles-thrasymachus", "immoralist challenge"): ("C_deferred", "", "泛短语，待与 immoralism 合并", "deferred"),
    ("callicles-thrasymachus", "real ruler"): ("B_check", "真正的统治者", "待核：色拉叙马霍斯语境", "verify"),
    ("callicles-thrasymachus", "real ruler’"): ("C_deferred", "", "撇号残片（抽取伪形）", "reject_fragment"),
    ("cambridge-platonists", "henry more"): ("I_person", "亨利·莫尔", "人名线（I29/I30）", "person_line"),
    ("cambridge-platonists", "ralph cudworth"): ("I_person", "拉尔夫·卡德沃思", "人名线（I29/I30）", "person_line"),
    ("cambridge-platonists", "john smith"): ("I_person", "约翰·史密斯", "人名线（I29/I30）", "person_line"),
    ("cambridge-platonists", "benjamin whichcote"): ("I_person", "本杰明·惠奇科特", "人名线（I29/I30）", "person_line"),
    ("cambridge-platonists", "nathaniel culverwell"): ("I_person", "纳撒尼尔·卡尔弗韦尔", "人名线（I29/I30）", "person_line"),
    ("cambridge-platonists", "peter sterry"): ("I_person", "彼得·斯特里", "人名线（I29/I30）", "person_line"),
    ("cambridge-platonists", "enchiridion ethicum"): ("W_work", "《伦理学手册》", "著作名（E2 L3）", "work_line"),
    ("campanella", "atheismus triumphatus"): ("W_work", "《无神论被战胜》", "著作名（E2 L3）", "work_line"),
    ("campanella", "philosophia sensibus demonstrata"): ("W_work", "《感官所显示的哲学》", "著作名（E2 L3）", "work_line"),
    ("campanella", "philosophia realis"): ("W_work", "《实在哲学》", "著作名（E2 L3）", "work_line"),
    ("campanella", "tommaso campanella"): ("I_person", "托马索·康帕内拉", "人名线（I29/I30）", "person_line"),
    ("camus", "ms"): ("W_work", "《西西弗神话》缩写", "著作名缩写（E2 L3）", "work_line"),
    ("camus", "rebel camus"): ("W_work", "《反抗者》", "著作名（E2 L3）", "work_line"),
    ("camus", "sanitary squads"): ("C_deferred", "", "历史性组织名/引语，不裁为术语", "deferred"),
    ("camus", "absurd reasoning"): ("B_check", "荒诞推理", "待核：加缪研究", "verify"),
    ("camus", "worth living"): ("C_deferred", "", "句子片段（Is life worth living?）", "reject_fragment"),
    ("cancer", "cancer cells"): ("A_direct", "癌细胞", "学界通行（肿瘤生物学）；Tavily 核证 2026-12-09；首见 cancer", "registered"),
    ("cancer", "cancer research"): ("C_deferred", "", "泛搭配", "deferred"),
    ("cancer", "cancer stem"): ("C_deferred", "", "截断（cancer stem cell）", "reject_trunc"),
    ("cancer", "evolutionary history"): ("C_deferred", "", "泛搭配", "deferred"),
    ("cancer", "breast cancer"): ("A_direct", "乳腺癌", "学界通行（临床医学）；Tavily 核证 2026-12-09；首见 cancer", "registered"),
    ("cancer", "cancer risk"): ("A_direct", "癌症风险", "学界通行（肿瘤生物学／医学哲学）；Tavily 核证 2026-12-09；首见 cancer", "registered"),
    ("cancer", "important role"): ("C_deferred", "", "泛搭配", "deferred"),
    ("cancer", "cancer genome"): ("A_direct", "癌症基因组", "学界通行（肿瘤生物学／医学哲学）；Tavily 核证 2026-12-09；首见 cancer", "registered"),
    ("cancer", "cancer progression"): ("A_direct", "癌症进展", "学界通行（肿瘤生物学／医学哲学）；Tavily 核证 2026-12-09；首见 cancer", "registered"),
    ("cancer", "cancer types"): ("A_direct", "癌症类型", "学界通行（肿瘤生物学／医学哲学）；Tavily 核证 2026-12-09；首见 cancer", "registered"),
    ("cancer", "cell death"): ("A_direct", "细胞死亡", "学界通行（生物学／生物学哲学）；Tavily 核证 2026-12-09；首见 cancer", "registered"),
    ("cancer", "disease classification"): ("A_direct", "疾病分类", "学界通行（医学哲学）；Tavily 核证 2026-12-09；首见 cancer", "registered"),
    ("cancer", "cancer classification"): ("A_direct", "癌症分类", "学界通行（肿瘤生物学／医学哲学）；Tavily 核证 2026-12-09；首见 cancer", "registered"),
    ("cancer", "cancer researchers"): ("C_deferred", "", "泛称", "deferred"),
    ("cancer", "challenges facing"): ("C_deferred", "", "片段", "reject_fragment"),
    ("cancer", "evolutionary perspective"): ("C_deferred", "", "泛搭配", "deferred"),
    ("cancer", "immune system"): ("A_direct", "免疫系统", "学界通行（免疫学）；Tavily 核证 2026-12-09；首见 cancer", "registered"),
    ("cancer", "life history"): ("A_direct", "生活史", "学界通行（生物学／生物学哲学）；Tavily 核证 2026-12-09；首见 cancer", "registered"),
    ("cancer", "like cancer"): ("C_deferred", "", "片段", "reject_fragment"),
    ("cancer", "mutation theory"): ("A_direct", "突变理论", "学界通行（生物学／生物学哲学）；Tavily 核证 2026-12-09；首见 cancer", "registered"),
    ("cancer", "spatial scales"): ("C_deferred", "", "泛搭配", "deferred"),
    ("cancer", "tissue organization"): ("A_direct", "组织结构", "学界通行（生物学／生物学哲学）；Tavily 核证 2026-12-09；首见 cancer", "registered"),
}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--candidates", required=True)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    rows = list(csv.DictReader(open(args.candidates, encoding="utf-8"), delimiter="\t"))
    sel = [r for r in rows if r["state"] in ("new", "pool_unjudged") and int(r["freq"]) >= 5]
    out_rows = []
    missing = []
    for r in sorted(sel, key=lambda x: (x["slug"], -int(x["freq"]))):
        key = (r["slug"], r["key"])
        d = DECISIONS.get(key)
        if d is None:
            missing.append(key)
            d = ("C_deferred", "", "未裁定（保留下一步）", "deferred")
        grade, translation, basis, exit_ = d
        out_rows.append(
            (
                r["slug"], r["key"], r["type"], r["freq"], r["files"],
                r["from_supplement"], r["in_main"], r["state"],
                grade, translation, basis, exit_,
            )
        )
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("w", encoding="utf-8", newline="\n") as f:
        f.write("slug\tkey\ttype\tfreq\tfiles\tfrom_supplement\tin_main\tstate\tgrade\ttranslation\tbasis\texit\n")
        for r in out_rows:
            f.write("\t".join(str(x) for x in r) + "\n")
    print(json.dumps({
        "selected": len(sel),
        "written": len(out_rows),
        "missing_decisions": missing,
        "grades": dict(Counter(r[8] for r in out_rows)),
        "exits": dict(Counter(r[11] for r in out_rows)),
        "out": str(out).replace("\\", "/"),
    }, ensure_ascii=False, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
