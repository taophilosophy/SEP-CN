# -*- coding: utf-8 -*-
"""073-F2 候选筛选证据生成器：产出 results/f2-candidates.tsv（只读复算）。

判定清单（REGISTERED／INCLUDE／DEFER／EXCLUDE_OTHER）是 2026-12-05 B0 人工
审定的固化记录；本脚本负责重算全库同形件数与候选行，保证证据可重放。
改动判定须同时改本清单与 results/f2-verdicts.tsv，并在 f2-report 留痕。
"""
import glob
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
OUT = (ROOT / "specs" / "073-residual-consolidation" / "results"
       / "f2-candidates.tsv").resolve()
OUT.relative_to(ROOT)  # 越界即 ValueError，禁止写出仓库

REGISTERED = {
    "cogito ergo sum", "esse est percipi", "ens realissimum",
    "principium individuationis", "actus purus", "quid est", "quod est",
    "id quod est", "esse ad aliud", "id quod verum est", "non ens",
    "esse commune", "minimum quod non", "maximum quod non",
}
INCLUDE = {
    "adaequatio rei et intellectus": (
        "include", "2 件：truth-correspondence 整句＋transcendentals-medieval 术语提及"),
}
DEFER = {
    "credo quia absurdum": ("defer", "1 件同形；权威工具书独立条目兜底，待第二件或特批"),
    "persona est naturae rationalis individua substantia": (
        "defer", "1 件正文引用＋1 件书目标题（rationabilis 异拼），不构成 2 件同形"),
}
EXCLUDE_OTHER = {
    "sic volo eum manere donec veniam, quid ad te?": ("exclude_other", "圣经句（约 21:22），非概念单位"),
    "si volo eum manere donec veniam, quid ad te?": ("exclude_other", "圣经句异读，非概念单位"),
    "die hoffnung ist der regenbogen über den herabstürzenden jähen bach des lebens": ("exclude_other", "诗句（尼采）"),
    "kennst du das land, wo die zitronen blühen": ("exclude_other", "诗句（歌德）"),
    "die mulattin sind niedrig! sie fuhlen sich niedrig!": ("exclude_other", "自传引语"),
    "das erste der philosophie aber ist, das absolute nichts zu erdenken": ("exclude_other", "单件哲学命题，未达 ≥2 件"),
    "le caractère régional des religions n’implique pas leur régionalisation.": ("exclude_other", "单件，未达 ≥2 件"),
    "l’émotion est nègre, comme la raison héllène": ("exclude_other", "名言，单件，未达 ≥2 件"),
    "amicus plato vel aristoteles, sed magis amica veritas": ("exclude_other", "谚语，单件，未达 ≥2 件"),
    "veritas est adaequatio rei et intellectus": ("include", "与 adaequatio rei et intellectus 同族，合并入册"),
}


def norm(s):
    s = re.sub(r"[*_‘’“”\".,;:!?()\[\]…—–-]", " ", s)
    return re.sub(r"\s+", " ", s.strip().lower())


def main():
    en = {}
    for p in (ROOT / "en").glob("*/*.md"):
        if len(p.parent.name) == 1 and p.parent.name.isalpha():
            en[str(p)] = norm(p.read_text(encoding="utf-8", errors="replace"))

    def hits(q):
        n = norm(q)
        return sum(1 for t in en.values() if n in t)

    def nk(d):
        if isinstance(d, dict):
            return {norm(k): v for k, v in d.items()}
        return {norm(k) for k in d}

    inc, dfr, exc, reg = nk(INCLUDE), nk(DEFER), nk(EXCLUDE_OTHER), nk(REGISTERED)
    rows = []
    led = json.loads((ROOT / "baseline" / "citations" / "citations.json")
                     .read_text(encoding="utf-8"))
    seen = set()
    for e in led["citations"]:
        if not e["q_layer"] or e["words"] > 12:
            continue
        q = e["quote"]
        key = norm(q)
        if key in seen:
            continue
        seen.add(key)
        h = hits(q)
        low = key
        if low in inc:
            dec, why = inc[low]
        elif low in dfr:
            dec, why = dfr[low]
        elif low in exc:
            dec, why = exc[low]
        elif low in reg:
            dec, why = "exclude_t", "已登记 T 层，按 ADR-0118 决策 6 不双登记"
        elif h >= 2:
            dec, why = "exclude_nonprop", "≥2 件但非命题套语（诗句/引语/短语）"
        else:
            dec, why = "exclude_threshold", "<2 件同形，且无权威工具书独立条目主张"
        rows.append((e["id"], "q_layer", e["quote_lang"], e["words"], h, dec, why))

    # 池侧命题式候选（italic/foreign/quoted，2–12 词，≥2 件，含系词/动词）
    sys.path.insert(0, str(ROOT / "specs" / "073-residual-consolidation" / "bin"))
    from citations_ledger import lang_of
    verb = re.compile(r"\b(est|esse|sunt|sum|ergo|quod|quia|non|habet|dicitur|fit|facit|potest|debet|vult|sit)\b", re.I)
    pool = json.loads((ROOT / "tasks" / "term-pool.json").read_text(encoding="utf-8"))["candidates"]
    for c in pool:
        if c.get("type") not in ("italic", "foreign", "quoted"):
            continue
        t = c["en"]
        if not (2 <= len(t.split()) <= 12):
            continue
        if len(set(c.get("sources", []))) < 2 and norm(t) not in dfr:
            continue
        if lang_of(t) not in ("latin", "german", "french", "greek", "italian", "spanish") \
                and norm(t) not in dfr:
            continue
        if not verb.search(t):
            continue
        key = norm(t)
        if key in seen:
            continue
        seen.add(key)
        if key in reg:
            dec, why = "exclude_t", "已登记 T 层，按 ADR-0118 决策 6 不双登记"
        elif key in inc:
            dec, why = inc[key]
        elif key in dfr:
            dec, why = dfr[key]
        elif key in exc:
            dec, why = exc[key]
        else:
            dec, why = "exclude_nonprop", "短语片段/非概念单位引语"
        rows.append(("-", "pool:" + c.get("type", ""), lang_of(t),
                     len(t.split()), len(set(c.get("sources", []))), dec, t))

    OUT.parent.mkdir(parents=True, exist_ok=True)
    with OUT.open("w", encoding="utf-8", newline="\n") as f:
        f.write("id\tsource\tlang\twords\tsame_form_files\tdecision\tquote_or_reason\n")
        for r in rows:
            f.write("\t".join(str(x) for x in r) + "\n")
    from collections import Counter
    print("rows", len(rows), dict(Counter(r[5] for r in rows)))
    print("out", OUT)


if __name__ == "__main__":
    main()
