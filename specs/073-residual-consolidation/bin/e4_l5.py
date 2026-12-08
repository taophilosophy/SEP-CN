# -*- coding: utf-8 -*-
"""E4 L5 原文层对账器（specs/073 E 组，只读、可复跑）。

对象：`term-pool.json` 中 `status=new` 且 type 属 L5 的 5,294 条
（foreign／arabic／greek／cjk／devanagari／hebrew／cyrillic）。

口径（073 任务书 E4）：
* 与 TBX 现有键对账，分“补原文列／新登记／留池”三态；
* 补列按 ADR-0087：只采来源页/权威工具书显式配对，查无留“—”为终态；
* 新登记走 W1 同批判定——本脚本只出清单，不写 TBX；
* 人名／书名不并入术语，分别交 I 组与 E2。

匹配口径：`tools/register_lib.norm_key`（B 基础折叠键：剥 *＋NFD 去组合符＋
空白归一＋casefold），与候选池/凭证键同口径。TBX 侧同时按 key 与源语 langSec
的 term 建索引。

用法：
  python -I specs/073-residual-consolidation/bin/e4_l5.py           # 写 results/
  python -I specs/073-residual-consolidation/bin/e4_l5.py --check   # 只复算，不写
"""
import html
import json
import re
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]


def _p(*parts):
    """仓库根内路径：resolve 后必须仍在 ROOT 下（防穿越）。"""
    p = ROOT.joinpath(*parts).resolve()
    p.relative_to(ROOT)
    return str(p)


def _write(path, text):
    target = Path(path).resolve()
    target.relative_to(ROOT)
    with target.open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)


sys.path.insert(0, _p("tools"))
from register_lib import norm_key  # noqa: E402

POOL = _p("tasks", "term-pool.json")
TBX = _p("baseline", "termbase", "terms.tbx")
OUT_DIR = _p("specs", "073-residual-consolidation", "results")
OUT_TSV = _p("specs", "073-residual-consolidation", "results", "pool-l5.tsv")
OUT_UND = _p("specs", "073-residual-consolidation", "results", "l5-und.tsv")

L5_TYPES = ("foreign", "arabic", "greek", "cjk", "devanagari", "hebrew", "cyrillic")
# 汉字功能字/虚词（单字且非术语）；只作减负预筛，边界交人审。
CJK_FUNCTION = set("之乎者也而其以於于与及则故若曰兮焉哉夫盖的是在有和就都这那我你他她它不很")
PERSON_RE = re.compile(r"(?i)(^ibn\b|\bibn\b|\babu\b|\bbint\b|\bban\b|\bben\b)")
WORK_RE = re.compile(
    r"(?i)^(kitāb|kitab|tahāfut|tahafut|risāla|risala|maqāla|maqala|"
    r"summa|commentaria|commentary|treatise|critique|prolegomena|"
    r"meditationes|meditations|ethica|ethica|principia|logos)\b"
)


def load_tbx():
    """返回 (by_key, by_src)；值为 dict(id/key/lang/term/zh/status/first)。

    TBX profile v1 冻结（baseline/termbase/tbx-profile.md）：两空格缩进、
    conceptEntry／descrip／langSec 结构固定，故用文本状态机解析（不引 XML 解析器，
    避免 XXE 面；输入为本仓库受版本控制的可信文件）。
    """
    with open(TBX, encoding="utf-8") as fh:
        text = fh.read()
    by_key, by_src = {}, {}
    by_zh = {}
    for m in re.finditer(r'<conceptEntry id="([^"]+)">(.*?)</conceptEntry>', text, re.S):
        eid, body = m.group(1), m.group(2)
        rec = {"id": eid, "key": "", "lang": "", "term": "", "zh": "", "status": "", "first": ""}
        for t, field in (("key", "key"), ("status", "status"), ("firstOccurrence", "first")):
            d = re.search(r'<descrip type="%s">(.*?)</descrip>' % t, body, re.S)
            if d:
                rec[field] = html.unescape(d.group(1)).strip()
        for ls in re.finditer(r'<langSec xml:lang="([^"]+)">(.*?)</langSec>', body, re.S):
            lang = ls.group(1)
            tm = re.search(r"<term>(.*?)</term>", ls.group(2), re.S)
            term = html.unescape(tm.group(1)).strip() if tm else ""
            if lang == "zh-Hans":
                rec["zh"] = term
            elif not rec["lang"]:
                rec["lang"], rec["term"] = lang, term
        by_key[norm_key(rec["key"])] = rec
        if rec["term"]:
            by_src.setdefault(norm_key(rec["term"]), rec)
        if rec["zh"]:
            by_zh.setdefault(norm_key(rec["zh"]), rec)
    return by_key, by_src, by_zh


def has_nonlatin(s):
    return any(ord(ch) > 0x24F for ch in s)


def decision_for(c, hit, by_src_hit, zh_hit):
    """返回 (decision, note)。"""
    if zh_hit and c["type"] == "cjk":
        return "registered", "汉字候选等于 TBX 中文译名（%s）" % zh_hit["key"]
    if by_src_hit:
        return "registered", "TBX 源语列已含该原文（%s）" % by_src_hit["key"]
    if hit:
        if has_nonlatin(c["en"]) and not hit["term"]:
            return "add_original", "TBX 键已登记但缺源语 langSec，候选含非拉丁原文"
        if norm_key(c["en"]) != norm_key(hit["key"]):
            return "add_original", "折叠键命中且候选为原文形，核 TBX 源语列"
        return "registered", "TBX 键已存在"
    en = c["en"]
    if c["type"] in ("arabic", "foreign") and PERSON_RE.search(en):
        return "person_like", "人名形态（Ibn/Abu/bint 明确标记），交 I 组人名线"
    if c["type"] in ("arabic", "foreign"):
        ws = [w for w in en.split() if w]
        if re.search(r"(?i)\b(für|der|die|das|zeitschrift)\b", en):
            return "work_like", "期刊/著作形态（德语冠词/Zeitschrift），交 E2"
        if re.search(r"\b(I|II|III|IV|V|VI|VII|VIII|IX|X)\b", en):
            return "work_like", "著作卷次形态（罗马数字），交 E2"
        if len(ws) >= 2 and all(w[:1].isupper() or not w[:1].isalpha() for w in ws):
            return "new_candidate", "双词以上全大写开头（人名/专名/书名形态），待人工判"
    if WORK_RE.search(en):
        return "work_like", "书名/著作形态，交 E2 书名线"
    if c["type"] == "cjk":
        if len(en) == 1 and en in CJK_FUNCTION:
            return "pool", "汉字虚词/功能字，非术语"
        return "new_candidate", "汉字词/字，候选中文术语；核英文键后新登记"
    if c["type"] in ("greek", "hebrew", "devanagari", "cyrillic"):
        return "new_candidate", "原生文字术语候选；核拉丁转写键后新登记"
    if c["freq"] >= 5:
        return "new_candidate", "拉丁化外来词且频次≥5，新登记候选"
    return "pool", "低频外来片段，留池"


def main():
    check = "--check" in sys.argv
    with open(POOL, encoding="utf-8") as fh:
        pool = json.load(fh)
    by_key, by_src, by_zh = load_tbx()
    rows = [
        c for c in pool["candidates"]
        if c.get("status") == "new" and c.get("type") in L5_TYPES
    ]
    rows.sort(key=lambda c: (-c.get("freq", 0), c["en"]))
    out = []
    stat = {}
    for c in rows:
        k = norm_key(c["en"])
        hit = by_key.get(k)
        src_hit = by_src.get(k)
        zh_hit = by_zh.get(k)
        dec, note = decision_for(c, hit, src_hit, zh_hit)
        stat[dec] = stat.get(dec, 0) + 1
        out.append((
            c["en"], c["type"], str(c.get("freq", 0)),
            str(len(c.get("sources") or [])), k,
            hit["id"] if hit else (src_hit["id"] if src_hit else ""),
            hit["key"] if hit else (src_hit["key"] if src_hit else ""),
            (hit["lang"] if hit else (src_hit["lang"] if src_hit else "")),
            dec, note,
        ))
    print("L5 new=%d；TBX keys=%d src_terms=%d" % (len(rows), len(by_key), len(by_src)))
    for k in sorted(stat, key=lambda x: -stat[x]):
        print("  %-14s %d" % (k, stat[k]))
    if not check:
        Path(OUT_DIR).mkdir(parents=True, exist_ok=True)
        lines = ["key\ttype\tfreq\tdocs\tnorm_key\ttbx_id\ttbx_key\ttbx_src_lang\tdecision\tnote\towner\tdate\n"]
        for r in out:
            owner = "术语员（交 I 组同批）" if r[8] == "new_candidate" else ""
            lines.append("\t".join(r + (owner, "2026-12-05" if owner else "")) + "\n")
        _write(OUT_TSV, "".join(lines))
        print("写 %s（%d 行）" % (OUT_TSV, len(out)))
        und = [rec for rec in by_key.values() if rec["lang"] == "und"]
        und.sort(key=lambda r: r["key"])
        lines = ["tbx_id\tkey\tcurrent_lang\tkey_paren\tdecision\tnote\n"]
        for rec in und:
            pm = re.search(r"\(([^)]+)\)\s*$", rec["key"])
            lines.append("\t".join((
                rec["id"], rec["key"], rec["lang"],
                pm.group(1) if pm else "",
                "review", "und 源语待核：有显式配对补 langSec，查无留 —（ADR-0087）",
            )) + "\n")
        _write(OUT_UND, "".join(lines))
        print("写 %s（%d 行）" % (OUT_UND, len(und)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
