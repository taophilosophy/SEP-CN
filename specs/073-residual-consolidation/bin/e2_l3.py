# -*- coding: utf-8 -*-
"""E2 L3 书名／刊名分层器（specs/073 E 组，只读、可复跑）。

对象：`term-pool.json` 中 `status=new` 且 `type=italic` 的 20,140 条。

口径（073 任务书 E2）：
* 只登记“本库正文将用到”的——判据为首字母大写且含冠词／介词，或与
  termonline 书目库配对；其余留池（deferred）；
* 不把整句当书名；入册者须有配对或正文用例。

本脚本做形态机判与 TBX／058 已有人工译名对账，产出候选清单；
termonline 配对为可选补充通道（联网，另行记录），不阻断分层。
机检为筛、人审为判：`in_catalog` 只是候选，译名与登记仍须人工。

用法：
  python -I specs/073-residual-consolidation/bin/e2_l3.py           # 写 results/
  python -I specs/073-residual-consolidation/bin/e2_l3.py --check   # 只复算，不写
"""
import json
import re
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]


def _p(*parts):
    p = ROOT.joinpath(*parts).resolve()
    p.relative_to(ROOT)
    return p


sys.path.insert(0, str(_p("specs", "073-residual-consolidation", "bin")))
from e_tbx import load_tbx  # noqa: E402
from register_lib import norm_key  # noqa: E402

POOL = _p("tasks", "term-pool.json")
CURATED_GLOB = _p("specs", "058-term-full-reextraction", "results")
OUT_DIR = _p("specs", "073-residual-consolidation", "results")
OUT_TSV = OUT_DIR / "pool-l3.tsv"

STOP = set("a an the of in on for to and or at by with from its his her their concerning towards toward".split())
JOURNAL_WORDS = (
    "Journal", "Review", "Studies", "Zeitschrift", "Quarterly", "Transactions",
    "Proceedings", "Bulletin", "Annual", "Archiv", "Revue", "Rivista", "Annals",
)
LATIN_WORK = re.compile(
    r"^(De |Summa |Commentar|Elementatio|Instauratio|Opera |Tractatus |"
    r"Meditationes|Principia |Ethica|Prolegomena|Critique |Essay |Treatise |"
    r"Enquiry |An Essay|A Treatise|On the |Of the |The )"
)
ABBREV = re.compile(r"^[A-Z]{2,5}$")
# 结构/泛用词：单 token 大写但不是书名。
STRUCT_CAP = {
    "Figure", "Figures", "Table", "Tables", "Example", "Examples", "Analysis",
    "Introduction", "Chapter", "Appendix", "Notes", "Note", "References",
    "Summary", "Conclusion", "Preface", "Glossary", "Contents", "Index",
    "Part", "Section", "Volume", "Vol", "Pace", "Metaph", "Phys",
}


def shape(en):
    """形态机判：abbrev／journal／latin_work／title_case／mixed_title／single_cap／
    lower_single／lower_phrase。"""
    ws = [w for w in en.split() if w]
    if not ws:
        return "empty"
    if ABBREV.match(en):
        return "abbrev"
    if any(w in en for w in JOURNAL_WORDS):
        return "journal"
    if LATIN_WORK.match(en):
        return "latin_work"
    caps = sum(1 for w in ws if w[:1].isupper())
    if len(ws) == 1:
        if en in STRUCT_CAP:
            return "struct_cap"
        return "single_cap" if en[:1].isupper() else "lower_single"
    small = [w for w in ws if not w[:1].isupper()]
    if not small:
        if len(ws) == 2 and not any(w.lower() in STOP for w in ws):
            return "person_like"
        return "title_case"
    if caps >= 2 and all(w.lower() in STOP for w in small):
        return "title_case"
    if caps >= 2:
        return "mixed_title"
    return "lower_phrase"


def load_curated():
    """058 curated-works*：英文书名 → 中文译名（人工已给）。"""
    out = {}
    if not CURATED_GLOB.exists():
        return out
    for p in sorted(CURATED_GLOB.glob("curated-works*.tsv")):
        with p.open(encoding="utf-8") as fh:
            for line in fh:
                parts = line.rstrip("\n").split("\t")
                if len(parts) >= 2 and parts[0].strip():
                    out[norm_key(parts[0])] = parts[1].strip()
    return out


def main():
    check = "--check" in sys.argv
    pool = json.loads(POOL.read_text(encoding="utf-8"))
    by_key, _by_src, _by_zh = load_tbx()
    curated = load_curated()
    rows = [c for c in pool["candidates"] if c.get("status") == "new" and c.get("type") == "italic"]
    rows.sort(key=lambda c: (-c.get("freq", 0), c["en"]))
    out = []
    stat = {}
    for c in rows:
        en = c["en"]
        sh = shape(en)
        k = norm_key(en)
        docs = len(c.get("sources") or [])
        hit = by_key.get(k)
        if hit:
            dec, note = "registered", "TBX 键已存在（%s）" % hit["key"]
        elif k in curated:
            dec, note = "in_catalog", "058 已有人工译名：%s" % curated[k]
        elif sh in ("abbrev", "lower_single", "lower_phrase", "empty", "struct_cap", "person_like"):
            dec, note = "deferred", "非书名形态（%s），留池" % sh
        elif c.get("freq", 0) < 5:
            dec, note = "deferred", "书名形态（%s）但频次<5，留池" % sh
        elif c.get("freq", 0) >= 2 or docs >= 2:
            dec, note = "in_catalog", "书名形态（%s）且在本库复现" % sh
        else:
            dec, note = "deferred", "书名形态（%s）但仅单次出现，留池" % sh
        stat[(sh, dec)] = stat.get((sh, dec), 0) + 1
        out.append((
            en, str(c.get("freq", 0)), str(docs), str(len(en.split())),
            sh, dec, note,
            (c.get("sources") or [""])[0],
        ))
    print("L3 italic new=%d" % len(rows))
    for k in sorted(stat):
        print("  %-12s -> %-10s %d" % (k[0], k[1], stat[k]))
    print("in_catalog=%d deferred=%d registered=%d" % (
        sum(1 for r in out if r[5] == "in_catalog"),
        sum(1 for r in out if r[5] == "deferred"),
        sum(1 for r in out if r[5] == "registered"),
    ))
    if not check:
        OUT_DIR.mkdir(parents=True, exist_ok=True)
        with OUT_TSV.open("w", encoding="utf-8", newline="\n") as fh:
            fh.write("key\tfreq\tdocs\tword_count\tshape\tdecision\tnote\tfirst_source\towner\tdate\n")
            for r in out:
                owner = "术语员" if r[5] == "in_catalog" else ""
                fh.write("\t".join(r + (owner, "2026-12-05" if owner else "")) + "\n")
        print("写 %s（%d 行）" % (OUT_TSV, len(out)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
