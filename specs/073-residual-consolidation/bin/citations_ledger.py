# -*- coding: utf-8 -*-
"""073-F1 Q 层引文台账生成器（正本 baseline/citations/，060 镜像自动生成）。

口径：071-T056／q1-cite。扫描器复刻 specs/060 的 nonlatin_scan.py **2026-11-25
07:17 之前的判定逻辑**（每个提示词按词表去重计 1 次），这是 314 条基线的
可复现口径；现行 nonlatin_scan.py 改为按出现次数累计，会另出 2,284 条，两者
不可混读。差异与定性见 results/f1-report.md。

用法：
  python specs/073-residual-consolidation/bin/citations_ledger.py scan   # 只读扫描，摘要
  python specs/073-residual-consolidation/bin/citations_ledger.py build   # 生成/更新正本
  python specs/073-residual-consolidation/bin/citations_ledger.py mirror  # 生成 060 镜像
  python specs/073-residual-consolidation/bin/citations_ledger.py check   # 校验正本与镜像

纪律：正本是手工维护的唯一事实源；build 对已存在条目只更新自动字段
（loc／anchor／hash／quote 文本变化），不覆盖人工字段；mirror 只读生成；
check 幂等只读判官。
"""
import argparse
import collections
import glob
import hashlib
import json
import os
import re
import sys
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(
    os.path.dirname(os.path.abspath(__file__)))))
LEDGER = os.path.join(ROOT, "baseline", "citations", "citations.json")
MIRROR = os.path.join(ROOT, "specs", "060-six-axis-quality-gates", "results",
                      "q1-cite-ledger.md")
SCHEMA = os.path.join(ROOT, "baseline", "citations", "schema.json")


def _write(path, text):
    root = Path(ROOT).resolve()
    target = Path(path).resolve()
    target.relative_to(root)
    with target.open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)

QUOTE_RE = re.compile(r"[“]([^”\n]{3,500})[”]")
FENCE_RE = re.compile(r"^\s*```.*?^\s*```", re.S | re.M)
MATH_RE = re.compile(r"\$\$.*?\$\$|\$[^$\n]{1,400}\$")
BIB_HEAD_RE = re.compile(
    r"^#{1,3}\s*(References|Bibliography|Works Cited|参考文献)", re.I | re.M)
PAREN_RE = re.compile(r"\(([^)[]{5,400})\)")
BRACKET_RE = re.compile(r"\[([^\][]{3,400})\]")
URL_RE = re.compile(r"https?://\S+")
H2_RE = re.compile(r"^##\s+(.+)$", re.M)

SCRIPT_RANGES = [
    ("greek", r"\u0370-\u03ff"),
    ("cyrillic", r"\u0400-\u04ff"),
    ("hebrew", r"\u0590-\u05ff"),
    ("arabic", r"\u0600-\u06ff"),
    ("devanagari", r"\u0900-\u097f"),
    ("tibetan", r"\u0f00-\u0fff"),
    ("kana", r"\u3040-\u30ff"),
    ("cjk", r"\u4e00-\u9fff\u3400-\u4dbf"),
]
DIACRITIC_RE = re.compile(
    r"[àáâãäåæçèéêëìíîïðñòóôõöøùúûüýþÿ]"
    r"|[ĀāĂăĄąĆćĈĉĊċČčĎđĘęĚěĞğİıŁłŃŅņŌōŐőŘřŚŜśŠšŢţŤůŮŰũỸźŻżž]")

LATIN_HINTS = {
    "german": ["der", "die", "das", "und", "ist", "nicht", "von", "als", "ein",
               "eine", "sich", "auch", "werden", "wurde", "dass", "was", "mit"],
    "french": ["le", "la", "les", "des", "est", "que", "pour", "dans", "ne",
               "pas", "qui", "sur", "avec", "cela", "être", "l'esprit"],
    "italian": ["il", "lo", "gli", "della", "che", "non", "sono", "questa",
                "questo", "per", "come", "anche", "del", "delle"],
    "latin": ["est", "non", "et", "in", "ad", "quod", "quae", "esse", "cum",
              "sed", "per", "sunt", "qui", "quid", "vel", "nec", "ita", "res",
              "anima", "Deus", "ens", "ratio", "naturae", "sciencia"],
    "spanish": ["el", "los", "las", "del", "que", "por", "una", "sono", "está"],
}
ENGLISH_STOP = frozenset(
    "the of and to a in that is are was were be been being it its as for with on by not this "
    "these those which or from at an has have had he she they we you i his her their our your "
    "there here what when who whom whose why how then so if but no yes all any some each every "
    "into over under between through during before after above below can could may might must "
    "shall should will would do does did done also only very just more most other another such "
    "than one two three first second third new other same own s t don now".split())

# 语种 → 转写系统（q1-cite §7）；拉丁系原文照录记 “—”。
REGISTER = {
    "greek": "iso-843",
    "arabic": "iso-233",
    "hebrew": "iso-233",
    "devanagari": "iast",
    "tibetan": "wylie",
    "kana": "iso-3602",
    "cjk": "—",
    "latin": "—",
    "german": "—",
    "french": "—",
    "italian": "—",
    "spanish": "—",
}

# 自动字段；build 时可刷新。人工字段一律不覆盖。
AUTO_FIELDS = ("loc", "anchor", "hash", "quote", "len", "words",
               "quote_lang", "suspect", "form")


def sha16(s):
    return hashlib.sha256(s.encode("utf-8")).hexdigest()[:16]


def lang_of(text):
    """2026-11-25 07:17 前口径：每个提示词去重计 1 次。"""
    low = text.lower()
    for name, rng in SCRIPT_RANGES:
        if len(re.findall("[" + rng + "]", text)) >= 2:
            if name == "greek" and re.search(r"[\^\\=₂³]|\d\s*[\^]", text):
                return "none"
            if name == "cjk" and re.search(r"[\u3040-\u30ff]", text):
                return "japanese"
            return name
    words = re.findall(r"[A-Za-zÀ-ÿĀ-ſ]+", low)
    if not words:
        return "none"
    en_ratio = sum(1 for w in words if w in ENGLISH_STOP) / max(len(words), 1)

    def scored():
        out = []
        for lang, hints in LATIN_HINTS.items():
            hit = sum(1 for h in hints if h.lower() in words)
            if hit:
                out.append((hit, lang))
        out.sort(reverse=True)
        return out

    sc = scored()
    if sc and sc[0][0] >= 2:
        return sc[0][1]
    if en_ratio >= 0.45:
        return "none"
    sc = scored()
    if sc and sc[0][0] >= 2:
        return sc[0][1]
    if DIACRITIC_RE.search(text):
        return "latin-diacritic"
    return "unclassified-latin" if len(words) > 2 else "none"


def source_files():
    files = sorted(glob.glob(os.path.join(ROOT, "en", "*", "*.md")))
    out = []
    for p in files:
        d = os.path.basename(os.path.dirname(p))
        if len(d) != 1 or not d.isalpha():
            continue
        stem = os.path.basename(p)[:-3]
        out.append((p, "supplement" if "." in stem else "main"))
    return out


def h2_at(txt, pos):
    best = ""
    for m in H2_RE.finditer(txt):
        if m.start() > pos:
            break
        best = m.group(1).strip()
    return best


def english_in_quote(quote):
    """引文内自带英文对译：方括号或圆括号内 ≥3 个英文词，且须有英文功能词。"""
    for pat in (BRACKET_RE, PAREN_RE):
        for m in pat.finditer(quote):
            inner = m.group(1).strip()
            words = re.findall(r"[A-Za-z][A-Za-z’'\-]+", inner)
            stops = sum(1 for w in words if w.lower().strip("’'") in ENGLISH_STOP)
            if len(words) >= 3 and stops >= 2 and lang_of(inner) in (
                    "none", "unclassified-latin", "latin-diacritic"):
                return inner
    return ""


def scan():
    rows = []
    files = source_files()
    for path, scope in files:
        rel = os.path.relpath(path, ROOT).replace(os.sep, "/")
        raw = open(path, encoding="utf-8", errors="replace").read()
        txt = FENCE_RE.sub(" ", raw)
        txt = MATH_RE.sub(" ", txt)
        m = BIB_HEAD_RE.search(txt)
        body_end = m.start() if m else len(txt)
        body = txt[:body_end]
        cursor = 0
        per_file = collections.Counter()
        for mt in QUOTE_RE.finditer(body):
            s = URL_RE.sub(" ", mt.group(1)).strip()
            if len(s) < 4:
                continue
            is_sent = len(s) >= 40 and len(s.split()) >= 6
            lg = lang_of(s)
            if not is_sent or lg in ("none", "unclassified-latin", "latin-diacritic"):
                continue
            pos = raw.find(s, cursor)
            if pos < 0:
                pos = raw.find(s)
            line = raw.count("\n", 0, pos) + 1 if pos >= 0 else 0
            if line == 0:
                off = 0
                for i, ln in enumerate(raw.splitlines(True), 1):
                    if s[:12] in ln:
                        line = i
                        pos = off + ln.find(s[:12])
                        break
                    off += len(ln)
            if line == 0:
                # 公式／占位被替换后整串失配：前 8 词弹性空白匹配定位
                words = s.split()
                if words:
                    pat = re.compile(r"\s+".join(re.escape(w) for w in words[:8]))
                    m2 = pat.search(raw)
                    if m2:
                        pos = m2.start()
                        line = raw.count("\n", 0, pos) + 1
            if line == 0:
                # 仍失配（公式跨断）：取最长的无占位片段定位
                parts = [p for p in re.split(r"\s{2,}", s) if len(p.strip()) >= 20]
                parts.sort(key=len, reverse=True)
                for p in parts:
                    for cand in (p, p.replace("*", "")):
                        m3 = raw.find(cand)
                        if m3 >= 0:
                            pos = m3
                            line = raw.count("\n", 0, pos) + 1
                            break
                    if line:
                        break
                if line == 0 and os.environ.get("CIT_DEBUG"):
                    print("NOLOC %s | parts=%d | %r" % (rel, len(parts), s[:60]), file=sys.stderr)
            cursor = pos + len(s) if pos >= 0 else cursor
            slug = os.path.basename(path)[:-3]
            first_line = raw.splitlines()[line - 1].lstrip() if line >= 1 else ""
            form = "block" if first_line.startswith(">") else "inline"
            per_file[slug] += 1
            idx = per_file[slug]
            rows.append({
                "id": "c-%s-%03d" % (slug, idx),
                "slug": slug,
                "scope": scope,
                "source_file": rel,
                "loc": "L%d §%s" % (line, h2_at(raw, pos)) if pos >= 0 else "",
                "anchor": "%s#L%d" % (rel, line) if pos >= 0 else rel,
                "quote": s,
                "len": len(s),
                "words": len(s.split()),
                "quote_lang": lg,
                "hash": sha16(s),
                "form": form,
            })
    return rows


def initial_entry(row):
    """B0 机器初判：fields 齐全，人工字段可改；不伪造原文与英文。"""
    lang = row["quote_lang"]
    quote = row["quote"]
    english = english_in_quote(quote)
    # 英文疑似误判：拉丁系判定但提示词命中很弱且英文停用词比例高
    words = re.findall(r"[A-Za-zÀ-ÿĀ-ſ’'\-]+", quote.lower())
    en_ratio = (sum(1 for w in words if w in ENGLISH_STOP) / max(len(words), 1))
    suspect = lang in ("latin", "german", "french", "italian", "spanish") \
        and en_ratio >= 0.35
    if english:
        verdict, source, note = "pass", "sep-inline", "引文自带英文对译，B0 采信"
    elif suspect:
        verdict, source, note = "fail", "—", "B0：疑似英文片段被判为外语，待人工改判"
    else:
        verdict, source, note = "fail", "—", "B0：非英文直引，english 待补（B1–B3）"
    return {
        "id": row["id"],
        "loc": row["loc"],
        "form": row.get("form", "inline"),
        "carrier": "—",
        "quote_lang": lang,
        "origin_lang": lang,
        "original": quote,
        "original_status": "present",
        "english": english,
        "english_source": source,
        "register_system": REGISTER.get(lang, "—"),
        "anchor": row["anchor"],
        "hash": row["hash"],
        "verdict": verdict,
        "reviewer": "b0-machine",
        "note": note,
        "batch": "B0",
        "suspect": suspect,
        "slug": row["slug"],
        "scope": row["scope"],
        "source_file": row["source_file"],
        "quote": quote,
        "len": row["len"],
        "words": row["words"],
    }


def load_ledger():
    if not os.path.exists(LEDGER):
        return None
    return json.load(open(LEDGER, encoding="utf-8"))


def cmd_scan(args):
    rows = scan()
    by = collections.Counter(r["quote_lang"] for r in rows)
    sc = collections.Counter(r["scope"] for r in rows)
    print("files: %d; rows: %d" % (len(source_files()), len(rows)))
    print("by_lang: %s" % json.dumps(dict(by.most_common()), ensure_ascii=False))
    print("by_scope: %s" % json.dumps(dict(sc), ensure_ascii=False))
    return 0


def cmd_build(args):
    rows = scan()
    old = load_ledger()
    oldmap = {e["id"]: e for e in old["citations"]} if old else {}
    entries, drifted = [], []
    for r in rows:
        if r["id"] in oldmap:
            e = dict(oldmap[r["id"]])
            for f in AUTO_FIELDS:
                if f in r and e.get(f) != r[f]:
                    if f == "hash":
                        drifted.append(e["id"])
                    e[f] = r[f]
            e["slug"] = r["slug"]
            e["scope"] = r["scope"]
            e["source_file"] = r["source_file"]
            entries.append(e)
        else:
            entries.append(initial_entry(r))
    gone = sorted(set(oldmap) - {r["id"] for r in rows})
    doc = {
        "schema": "sep-cn/citations/v1",
        "generated_by": "specs/073-residual-consolidation/bin/citations_ledger.py",
        "scan_profile": "nonlatin-scan/pre-2026-11-25T0717 (dedup hint count)",
        "count": len(entries),
        "citations": entries,
    }
    os.makedirs(os.path.dirname(LEDGER), exist_ok=True)
    _write(LEDGER, json.dumps(doc, ensure_ascii=False, indent=1) + "\n")
    print("ledger: %d entries; drifted hash: %d; vanished: %d"
          % (len(entries), len(drifted), len(gone)))
    if drifted:
        print("drifted ids: %s" % ", ".join(drifted[:10]))
    if gone:
        print("vanished ids (保留需人工确认): %s" % ", ".join(gone[:10]))
    return 0


def ledger_sha():
    return sha16(open(LEDGER, encoding="utf-8").read())


def cmd_mirror(args):
    doc = load_ledger()
    if doc is None:
        print("缺少正本 %s，先运行 build" % os.path.relpath(LEDGER, ROOT))
        return 1
    by = collections.Counter(e["quote_lang"] for e in doc["citations"])
    vd = collections.Counter(e["verdict"] for e in doc["citations"])
    suspect = sum(1 for e in doc["citations"] if e.get("suspect"))
    lines = [
        "# q1 引文台账（060 只读镜像）",
        "",
        "> 自动生成，勿手改。正本：`baseline/citations/citations.json`"
        "（SHA-256 前 16：`%s`）。生成器：`specs/073-residual-consolidation/bin/citations_ledger.py mirror`。"
        % ledger_sha(),
        "> 口径：071-T056／q1-cite；扫描复刻 2026-11-25 07:17 前 `nonlatin_scan.py` 的判定"
        "（每个提示词去重计 1 次），314 条基线可复现。",
        "",
        "## 汇总",
        "",
        "| 项 | 值 |",
        "| ---- | ---- |",
        "| 条数 | %d |" % doc["count"],
        "| 语种 | %s |" % "；".join("%s %d" % (k, v) for k, v in by.most_common()),
        "| 裁决 | %s |" % "；".join("%s %d" % (k, v) for k, v in vd.most_common()),
        "| 疑似英文误判 | %d |" % suspect,
        "",
        "## 条目",
        "",
        "| id | 语种 | original_status | english_source | verdict | anchor | 引文 |",
        "| ---- | ---- | ---- | ---- | ---- | ---- | ---- |",
    ]
    for e in doc["citations"]:
        q = e["quote"].replace("|", "\\|").replace("\n", " ")
        if len(q) > 80:
            q = q[:77] + "…"
        lines.append("| %s | %s | %s | %s | %s | %s | %s |" % (
            e["id"], e["quote_lang"], e["original_status"],
            e["english_source"], e["verdict"], e["anchor"], q))
    out = "\n".join(lines) + "\n"
    os.makedirs(os.path.dirname(MIRROR), exist_ok=True)
    _write(MIRROR, out)
    print("mirror: %s" % os.path.relpath(MIRROR, ROOT))
    return 0


def check_ledger():
    problems = []
    doc = load_ledger()
    if doc is None:
        return ["缺少正本 baseline/citations/citations.json"]
    req = ("id", "loc", "form", "carrier", "quote_lang", "origin_lang",
           "original", "original_status", "english", "english_source",
           "register_system", "anchor", "hash", "verdict", "reviewer")
    ids = set()
    for e in doc["citations"]:
        for f in req:
            if f not in e:
                problems.append("%s: 缺字段 %s" % (e.get("id", "?"), f))
        if e.get("verdict") == "pass" and e.get("quote_lang") not in ("en", None) \
                and not e.get("english"):
            problems.append("%s: verdict=pass 但非英文引文缺 english" % e["id"])
        if e["id"] in ids:
            problems.append("%s: id 重复" % e["id"])
        ids.add(e["id"])
        if sha16(e["quote"]) != e["hash"]:
            problems.append("%s: hash 不符（引文被改？）" % e["id"])
        if e["original_status"] not in ("na", "present", "verifiable", "unavailable"):
            problems.append("%s: original_status 非法" % e["id"])
        if e["english_source"] not in ("self", "sep-inline", "sep-paraphrase",
                                       "published", "editorial", "—"):
            problems.append("%s: english_source 非法" % e["id"])
        if e["verdict"] not in ("pass", "fail", "waived"):
            problems.append("%s: verdict 非法" % e["id"])
        if e["quote_lang"] == "—" or not e["quote_lang"]:
            problems.append("%s: quote_lang 空" % e["id"])
    if doc.get("count") != len(doc["citations"]):
        problems.append("count 与条目数不符")
    return problems


def cmd_check(args):
    problems = check_ledger()
    if not os.path.exists(MIRROR):
        problems.append("缺 060 镜像")
    else:
        txt = open(MIRROR, encoding="utf-8").read()
        if ledger_sha() not in txt:
            problems.append("镜像未反映当前正本（SHA 不符），重跑 mirror")
    for p in problems[:40]:
        print("FAIL %s" % p)
    if problems:
        print("共 %d 项" % len(problems))
        return 1
    print("OK：正本 %d 条，镜像与 SHA 一致" % len(load_ledger()["citations"]))
    return 0


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("scan").set_defaults(fn=cmd_scan)
    sub.add_parser("build").set_defaults(fn=cmd_build)
    sub.add_parser("mirror").set_defaults(fn=cmd_mirror)
    sub.add_parser("check").set_defaults(fn=cmd_check)
    args = ap.parse_args()
    return args.fn(args)


if __name__ == "__main__":
    sys.exit(main())
