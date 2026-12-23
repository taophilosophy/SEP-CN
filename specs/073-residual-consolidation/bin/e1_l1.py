# -*- coding: utf-8 -*-
"""E1 L1 术语主战场分档器（specs/073 E 组，只读、可复跑）。

对象：`term-pool.json` 中 `status=new` 且 type 属 L1 的 15,721 条；
入队口径（073 任务书 E1）：过 `termhood_ok` 且（freq≥5 或跨≥2 件）→ 14,054 条。
`termhood_ok` 由候选池 I1 守卫保证（`tools/check_term_pool.py` 违例 0）。

产出：14,054 行建议档（A 直裁／B 查证／C 挂起或驳）＋理由码；
`final` 列留空，人工复核后填。机检为筛、人审为判（ADR-0070）。

理由码：
  registered    TBX 已有折叠键（不重复登记）
  person_like   人名形态，交 I 组人名线
  work_like     书名/著作形态，交 E2
  struct        章节/结构词
  bib_frag      书目残片（et al／ibid／vol.）
  trunc         截断（介词/连词/连字符结尾、单字母、日期残片）
  generic       泛搭配（泛修饰词＋泛中心词，且高频）
  verbal        动词/介词短语
  term_shape    术语形态（后缀/专名/连字符复合），建议 A/B
  unclear       其余，交人工

用法：
  python -I specs/073-residual-consolidation/bin/e1_l1.py           # 写 results/
  python -I specs/073-residual-consolidation/bin/e1_l1.py --check   # 只复算，不写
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
OUT_DIR = _p("specs", "073-residual-consolidation", "results")
OUT_TSV = OUT_DIR / "pool-l1.tsv"

L1_TYPES = ("phrase", "ism", "topic")
STRUCT_RE = re.compile(
    r"(?i)^(introduction|chapter|appendix|supplement|notes?|references?|bibliograph|"
    r"further reading|related entries|glossary|summary|conclusion|figure|table|"
    r"preface|foreword|afterword|abstract|keywords)\b"
)
BIB_RE = re.compile(
    r"(?i)(et al|ibid|op\.? ?cit|vols?\.|pp?\.|eds?\.|trans\.|n\.d\.|cf\.|"
    r"published (mon|tue|wed|thu|fri|sat|sun)|reprinted|press\b)"
)
TAIL_STOP = {
    "of", "the", "a", "an", "in", "on", "for", "to", "and", "or", "with", "by",
    "from", "at", "as", "than", "that", "which", "who", "into", "onto", "about",
}
VERBAL_HEAD = {
    "depends", "consists", "refers", "leads", "arises", "makes", "means", "seems",
    "follows", "requires", "contains", "occurs", "applies", "holds", "claims",
    "argues", "says", "shows", "gives", "takes", "comes", "goes", "gets",
    "wants", "needs", "works", "remains", "becomes", "appears", "entails",
    "presupposes", "asserts", "denies", "affirms", "rejects", "accepts",
    "explains", "describes", "defines", "distinguishes", "identifies", "causes",
    "produces", "determines", "constitutes", "represents", "expresses", "calls",
    "brings", "fails", "allows", "prevents", "provides", "presents", "supports",
    "opposes", "attacks", "defends", "criticizes", "proves", "demonstrates",
    "establishes", "derives", "yields", "adds", "notes", "observes", "points",
    "suggests", "proposes", "maintains", "insists", "admits", "agrees",
    "disagrees", "asks", "answers", "solves", "avoids", "faces", "raises",
    "increases", "decreases", "changes", "moves", "affects", "obtains",
    "happens", "matters", "counts", "fits", "lacks", "possesses", "includes",
    "excludes", "involves", "rests", "lies", "stands", "runs", "turns",
    "keeps", "leaves", "ends", "begins", "starts", "stops", "continues",
    "lasts", "dies", "grows", "falls", "rises", "sets", "opens", "closes",
    "writes", "reads", "hears", "sees", "looks", "finds", "loses", "wins",
    "plays", "serves", "acts", "tries", "aims", "seeks", "chooses", "decides",
    "judges",
}
GENERIC_MOD = {
    "important", "certain", "various", "different", "same", "other", "general",
    "particular", "basic", "main", "central", "key", "major", "minor", "common",
    "specific", "special", "similar", "distinct", "further", "additional",
    "previous", "recent", "current", "new", "old", "good", "bad", "true",
    "false", "real", "actual", "possible", "necessary", "sufficient", "normal",
    "ordinary", "simple", "complex", "natural", "social", "human", "physical",
    "mental", "moral", "political", "philosophical", "historical", "scientific",
    "logical", "practical", "theoretical", "empirical", "conceptual",
}
GENERIC_HEAD = {
    "role", "kind", "way", "form", "case", "question", "thing", "part", "aspect",
    "sense", "reason", "work", "discussion", "experience", "relation",
    "condition", "property", "object", "world", "principle", "fact", "view",
    "account", "theory", "claim", "argument", "idea", "notion", "concept",
    "belief", "knowledge", "action", "event", "state", "process", "system",
    "structure", "function", "meaning", "truth", "value", "norm", "rule",
    "language", "thought", "mind", "body", "person", "agent", "society",
}
TERM_SUFFIX = re.compile(
    r"(?i)(ism|isms|ology|ologies|morphism|morphisms|graphy|cracy|nomy|metry|"
    r"geny|hood|ship|ness)s?$"
)
DET = {
    "this", "that", "these", "those", "such", "any", "some", "all", "both",
    "each", "every", "no", "another", "other", "many", "most", "more", "less",
    "few", "several", "what", "whatever", "which", "whose", "one's",
}
PREP = {
    "without", "by", "in", "with", "for", "of", "on", "at", "to", "as", "from",
    "through", "according", "within", "upon", "under", "over", "between",
    "among", "against", "about", "after", "before", "during", "since", "like",
    "because", "if", "when", "where", "although", "though", "while", "unless",
    "until", "towards", "toward", "into", "onto", "beyond", "despite",
}
PRONOUN_TAIL = {
    "them", "itself", "ourselves", "themselves", "himself", "herself", "oneself",
    "one", "ones", "us", "it", "him", "her", "me", "you", "we", "they",
}
PERSON_RE = re.compile(r"(?i)(^ibn\b|\bibn\b|\babu\b|\bbint\b|\bban\b|\bben\b)")
WORK_RE = re.compile(
    r"^(De |Summa |Commentar|Elementatio|Instauratio|Opera |Tractatus |"
    r"Meditationes|Principia |Ethica|Prolegomena|Critique |Essay |Treatise |"
    r"Enquiry |Kitāb|Kitab|Tahāfut|Tahafut)\b"
)


def suggest(c):
    """返回 (suggest, reason)。suggest ∈ A_direct／B_check／C_deferred／
    registered／person_like／work_like。"""
    en = c["en"]
    ws = [w for w in en.split() if w]
    low = [w.lower() for w in ws]
    if norm_key(en) in _TBX_KEYS:
        return "registered", "registered"
    if PERSON_RE.search(en):
        return "person_like", "person_like"
    if WORK_RE.match(en):
        return "work_like", "work_like"
    if STRUCT_RE.match(en):
        return "C_deferred", "struct"
    if BIB_RE.search(en):
        return "C_deferred", "bib_frag"
    if not ws or len(en) == 1 or low[-1] in TAIL_STOP or en.endswith("-"):
        return "C_deferred", "trunc"
    if low[0] in VERBAL_HEAD:
        return "C_deferred", "verbal"
    if low[0] in DET or low[0] in PREP or low[-1] in PRONOUN_TAIL or "one's" in low:
        return "C_deferred", "fragment"
    if c.get("freq", 0) >= 20 and len(ws) <= 3:
        if (low[0] in GENERIC_MOD and low[-1] in GENERIC_HEAD) or (
                low[0] in DET and low[-1] in GENERIC_HEAD):
            return "C_deferred", "generic"
    if TERM_SUFFIX.search(en) or (ws and ws[0][:1].isupper()) or "-" in en:
        return "B_check", "term_shape"
    if c.get("freq", 0) >= 50:
        return "B_check", "unclear"
    return "C_deferred", "lowfreq_generic"


def main():
    check = "--check" in sys.argv
    global _TBX_KEYS
    by_key, _src, _zh = load_tbx()
    _TBX_KEYS = set(by_key)
    pool = json.loads(POOL.read_text(encoding="utf-8"))
    rows = [
        c for c in pool["candidates"]
        if c.get("status") == "new" and c.get("type") in L1_TYPES
        and (c.get("freq", 0) >= 5 or len(c.get("sources") or []) >= 2)
    ]
    rows.sort(key=lambda c: (-c.get("freq", 0), c["en"]))
    out = []
    stat = {}
    for c in rows:
        sg, reason = suggest(c)
        stat[(reason, sg)] = stat.get((reason, sg), 0) + 1
        out.append((
            c["en"], c["type"], str(c.get("freq", 0)),
            str(len(c.get("sources") or [])), str(len(c["en"].split())),
            sg, reason, "", "",
        ))
    print("L1 new=%d 入队=%d" % (
        sum(1 for c in pool["candidates"] if c.get("status") == "new" and c.get("type") in L1_TYPES),
        len(rows)))
    for k in sorted(stat, key=lambda x: -stat[x]):
        print("  %-12s -> %-11s %d" % (k[0], k[1], stat[k]))
    if not check:
        OUT_DIR.mkdir(parents=True, exist_ok=True)
        with OUT_TSV.open("w", encoding="utf-8", newline="\n") as fh:
            fh.write("key\ttype\tfreq\tdocs\tword_count\tsuggest\treason\tfinal\ttranslation\n")
            for r in out:
                fh.write("\t".join(r) + "\n")
        print("写 %s（%d 行）" % (OUT_TSV, len(out)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
