# -*- coding: utf-8 -*-
"""E3 L4 引文层分流器（specs/073 E 组，只读、可复跑）。

对象：`term-pool.json` 中 `status=new` 且 `type=quoted` 的 7,619 条。
判据（071 spec §3.1／073 任务书 E3）：含限定动词或句末标点者转 Q 层，
纯引号片段留池；**不裁为术语**。

机检为筛、人审为判（ADR-0070）：本脚本只给机检判据与建议去向，
转 Q 清单须人工逐条复核后才交 F 组；留池者按判据码归档。

限定动词口径（保守，避免把名词/形容词当动词）：
* 助动词/情态的限定形：is/are/was/were/has/have/had/does/do/did/
  can/could/may/might/must/shall/should/will/would；
* 实义动词词表（第三人称单数/过去式/原形，手工维护于 VERBS）；
* `to be` 等不定式不计（前词为 to）。

用法：
  python -I specs/073-residual-consolidation/bin/e3_l4.py           # 写 results/
  python -I specs/073-residual-consolidation/bin/e3_l4.py --check   # 只复算，不写
"""
import json
import os
import re
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
POOL = os.path.join(ROOT, "tasks", "term-pool.json")
OUT_DIR = os.path.join(ROOT, "specs", "073-residual-consolidation", "results")
OUT_TSV = os.path.join(OUT_DIR, "pool-l4.tsv")


def _write(path, text):
    root = Path(ROOT).resolve()
    target = Path(path).resolve()
    target.relative_to(root)
    with target.open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)
MANUAL = os.path.join(OUT_DIR, "pool-l4-manual.tsv")

AUX = {
    "is", "are", "was", "were", "has", "have", "had", "does", "do", "did",
    "can", "could", "may", "might", "must", "shall", "should", "will", "would",
    "isn't", "aren't", "wasn't", "weren't", "doesn't", "don't", "didn't",
    "can't", "couldn't", "won't", "wouldn't", "shouldn't", "mustn't",
}

# 高频实义动词（哲学文本），只收屈折形；宁缺勿滥，边界交人审。
VERBS = {
    "seems", "seem", "seemed", "makes", "make", "made", "means", "mean", "meant",
    "leads", "lead", "led", "consists", "consist", "consisted", "depends",
    "depend", "depended", "refers", "refer", "referred", "implies", "imply",
    "implied", "follows", "follow", "followed", "requires", "require",
    "required", "contains", "contain", "contained", "occurs", "occur",
    "occurred", "applies", "apply", "applied", "claims", "claim", "claimed",
    "holds", "hold", "held", "argues", "argue", "argued", "says", "say", "said",
    "shows", "show", "showed", "shown", "gives", "give", "gave", "given",
    "takes", "take", "took", "taken", "comes", "come", "came", "goes", "go",
    "went", "gone", "gets", "get", "got", "gotten", "knows", "know", "knew",
    "known", "thinks", "think", "thought", "believes", "believe", "believed",
    "wants", "want", "wanted", "needs", "need", "needed", "uses", "use", "used",
    "works", "work", "worked", "exists", "exist", "existed", "remains",
    "remain", "remained", "becomes", "become", "became", "appears", "appear",
    "appeared", "arises", "arise", "arose", "arisen", "entails", "entail",
    "entailed", "presupposes", "presuppose", "presupposed", "asserts",
    "assert", "asserted", "denies", "deny", "denied", "affirms", "affirm",
    "affirmed", "rejects", "reject", "rejected", "accepts", "accept",
    "accepted", "explains", "explain", "explained", "describes", "describe",
    "described", "defines", "define", "defined", "distinguishes",
    "distinguish", "distinguished", "identifies", "identify", "identified",
    "justifies", "justify", "justified", "grounds", "ground", "grounded",
    "causes", "cause", "caused", "produces", "produce", "produced",
    "determines", "determine", "determined", "constitutes", "constitute",
    "constituted", "represents", "represent", "represented", "expresses",
    "express", "expressed", "regards", "regard", "regarded", "treats", "treat",
    "treated", "calls", "call", "called", "puts", "put", "brings", "bring",
    "brought", "fails", "fail", "failed", "succeeds", "succeed", "succeeded",
    "allows", "allow", "allowed", "prevents", "prevent", "prevented",
    "provides", "provide", "provided", "presents", "present", "presented",
    "supports", "support", "supported", "opposes", "oppose", "opposed",
    "attacks", "attack", "attacked", "defends", "defend", "defended",
    "criticizes", "criticize", "criticized", "proves", "prove", "proved",
    "proven", "demonstrates", "demonstrate", "demonstrated", "establishes",
    "establish", "established", "derives", "derive", "derived", "yields",
    "yield", "yielded", "adds", "add", "added", "notes", "note", "noted",
    "observes", "observe", "observed", "points", "point", "pointed",
    "suggests", "suggest", "suggested", "proposes", "propose", "proposed",
    "maintains", "maintain", "maintained", "insists", "insist", "insisted",
    "admits", "admit", "admitted", "agrees", "agree", "agreed", "disagrees",
    "disagree", "disagreed", "asks", "ask", "asked", "answers", "answer",
    "answered", "solves", "solve", "solved", "avoids", "avoid", "avoided",
    "faces", "face", "faced", "raises", "raise", "raised", "lowers", "lower",
    "lowered", "increases", "increase", "increased", "decreases", "decrease",
    "decreased", "changes", "change", "changed", "moves", "move", "moved",
    "affects", "affect", "affected", "depends", "exists", "obtains", "obtain",
    "obtained", "happens", "happen", "happened", "matters", "matter",
    "mattered", "counts", "count", "counted", "applies", "fits", "fit",
    "fitted", "lacks", "lack", "lacked", "possesses", "possess", "possessed",
    "includes", "include", "included", "excludes", "exclude", "excluded",
    "involves", "involve", "involved", "rests", "rest", "rested", "lies",
    "lie", "lay", "lain", "stands", "stand", "stood", "runs", "run", "ran",
    "turns", "turn", "turned", "keeps", "keep", "kept", "leaves", "leave",
    "left", "ends", "end", "ended", "begins", "begin", "began", "begun",
    "starts", "start", "started", "stops", "stop", "stopped", "continues",
    "continue", "continued", "lasts", "last", "lasted", "dies", "die", "died",
    "lives", "live", "lived", "grows", "grow", "grew", "grown", "falls",
    "fall", "fell", "fallen", "rises", "rise", "rose", "risen", "sets", "set",
    "opens", "open", "opened", "closes", "close", "closed", "writes", "write",
    "wrote", "written", "reads", "read", "speaks", "speak", "spoke", "spoken",
    "hears", "hear", "heard", "sees", "see", "saw", "seen", "looks", "look",
    "looked", "finds", "find", "found", "loses", "lose", "lost", "wins",
    "win", "won", "plays", "play", "played", "serves", "serve", "served",
    "acts", "act", "acted", "tries", "try", "tried", "aims", "aim", "aimed",
    "seeks", "seek", "sought", "chooses", "choose", "chose", "chosen",
    "decides", "decide", "decided", "judges", "judge", "judged", "values",
    "value", "valued", "ought", "exists", "obtains",
}

TOKEN_RE = re.compile(r"[A-Za-z][A-Za-z'’\-]*")
PRONOUNS = {
    "i", "we", "you", "he", "she", "it", "they", "this", "that", "there",
    "one", "someone", "everyone", "nobody",
}
TAIL_STOP = {
    "of", "in", "on", "for", "to", "by", "with", "from", "at", "into", "onto",
    "about", "as", "than", "that", "which", "who", "and", "or", "but", "the",
    "a", "an",
}
# 明确动词（排除与名词高频兼类者）；只用于“首词大写主语＋第二词谓语”判据。
STRONG_VERBS = {
    "thinks", "exist", "exists", "seeks", "justifies", "believes", "lives",
    "ran", "speaks", "knows", "argues", "holds", "says", "shows", "gives",
    "takes", "comes", "goes", "wants", "needs", "remains", "becomes",
    "appears", "arises", "entails", "presupposes", "asserts", "denies",
    "affirms", "rejects", "accepts", "explains", "describes", "defines",
    "distinguishes", "identifies", "produces", "determines", "constitutes",
    "expresses", "calls", "brings", "fails", "allows", "prevents", "provides",
    "presents", "supports", "opposes", "attacks", "defends", "criticizes",
    "proves", "demonstrates", "establishes", "derives", "yields", "adds",
    "notes", "observes", "suggests", "proposes", "maintains", "insists",
    "admits", "agrees", "disagrees", "asks", "answers", "solves", "avoids",
    "faces", "raises", "increases", "decreases", "affects", "obtains",
    "happens", "matters", "counts", "lacks", "possesses", "includes",
    "excludes", "involves", "rests", "lies", "stands", "runs", "turns",
    "keeps", "leaves", "begins", "starts", "stops", "continues", "lasts",
    "dies", "grows", "falls", "rises", "opens", "closes", "writes", "reads",
    "hears", "sees", "loses", "wins", "plays", "serves", "tries", "aims",
    "chooses", "decides", "judges", "lay", "means", "refers", "implies",
    "follows", "requires", "contains", "occurs", "applies", "claims",
}


def finite_verb(text):
    """返回首个命中的限定动词及其词位；未命中返回 (None, -1)。"""
    toks = TOKEN_RE.findall(text)
    low = [t.lower().replace("’", "'") for t in toks]
    for i, w in enumerate(low):
        if w in AUX or w in VERBS:
            if i > 0 and low[i - 1] == "to":
                continue
            return toks[i], i
    return None, -1


def criterion(en):
    """机检判据：end_punct／multi_clause／sentence_like／verb_review／pure_fragment。

    * sentence_like —— 有主语结构或 ≥4 词且含限定动词，按句子级引文转 Q；
    * verb_review —— 含限定动词但结构不完整（如格言、祈使、残句），交人审；
    * pure_fragment —— 无句末标点、无多子句、无主语结构，留池。
    """
    t = en.strip()
    if re.search(r"[.?!][\"'”’]?$", t):
        return "end_punct", ""
    if re.search(r"[,;:]", t):
        return "multi_clause", ""
    toks = TOKEN_RE.findall(t)
    low = [x.lower().replace("’", "'") for x in toks]
    v, pos = finite_verb(t)
    if v is None:
        return "pure_fragment", ""
    n = len(toks)
    if low and low[-1] in TAIL_STOP:
        return "verb_review", v
    if n >= 4 and pos > 0 and (v.lower() in AUX or v.lower() in STRONG_VERBS):
        return "sentence_like", v
    first = low[0] if low else ""
    if first in PRONOUNS:
        return "sentence_like", v
    if toks and toks[0][:1].isupper() and pos >= 1 and low[pos] in STRONG_VERBS:
        return "sentence_like", v
    if "that" in low[:pos]:
        return "sentence_like", v
    return "verb_review", v


def main():
    check = "--check" in sys.argv
    with open(POOL, encoding="utf-8") as fh:
        pool = json.load(fh)
    manual = {}
    if os.path.exists(MANUAL):
        with open(MANUAL, encoding="utf-8") as fh:
            next(fh, None)
            for line in fh:
                parts = line.rstrip("\n").split("\t")
                if len(parts) >= 2 and parts[0]:
                    manual[parts[0]] = (parts[1], parts[2] if len(parts) > 2 else "")
    rows = [
        c for c in pool["candidates"]
        if c.get("status") == "new" and c.get("type") == "quoted"
    ]
    rows.sort(key=lambda c: (-c.get("freq", 0), c["en"]))
    out = []
    stat = {}
    for c in rows:
        crit, ev = criterion(c["en"])
        if crit in ("end_punct", "finite_verb", "multi_clause", "sentence_like"):
            dest = "q_layer"
        else:
            # verb_review＝含动词词形但无主谓结构（格言、祈使、残句），按片段留池。
            dest = "pool"
        note = ""
        if c["en"] in manual:
            dest, note = manual[c["en"]]
        stat[(crit, dest)] = stat.get((crit, dest), 0) + 1
        out.append((
            c["en"], str(c.get("freq", 0)), str(len(c.get("sources") or [])),
            str(len(c["en"].split())), crit, dest, ev, note,
        ))
    print("L4 quoted new=%d" % len(rows))
    for k in sorted(stat):
        print("  %-14s -> %-7s %d" % (k[0], k[1], stat[k]))
    q = [r for r in out if r[5] == "q_layer"]
    print("转 Q 清单 %d 条（整句；交 F 组对账，不裁为术语）" % len(q))
    if not check:
        os.makedirs(OUT_DIR, exist_ok=True)
        lines = ["key\tfreq\tdocs\tword_count\tcriterion\tdestination\tevidence\tmanual_note\n"]
        lines.extend("\t".join(r) + "\n" for r in out)
        _write(OUT_TSV, "".join(lines))
        q_tsv = os.path.join(OUT_DIR, "pool-l4-q.tsv")
        lines = ["key\tfreq\tdocs\tword_count\tcriterion\tevidence\n"]
        lines.extend("\t".join(r[:5] + (r[6],)) + "\n" for r in q)
        _write(q_tsv, "".join(lines))
        print("写 %s（%d 行）" % (OUT_TSV, len(out)))
        print("写 %s（%d 行）" % (q_tsv, len(q)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
