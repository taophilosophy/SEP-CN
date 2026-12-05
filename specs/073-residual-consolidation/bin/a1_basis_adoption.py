#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""073-A1.3／A1.4 依据档位复算与审定采信率复算（一次性脚本，Python 3.15）。

输入（只读）:
  * baseline/termbase/terms.tbx 的 9,244 条 conceptEntry
  * specs/058-term-full-reextraction/results/basis-tier-prefix-2026-11-26.tsv（1,446 行）
  * state/a1-pair-index.json.gz（sep registry pair-index 产物；不存在时回退
    specs/058-term-full-reextraction/results/term-pair-index.json.gz）
  * state/a1-std-pair-index.json.gz（同上，标准库索引）
  * tools/term_pairing.py 的 classify_row／classify_std_row（ADR-0088 oracle，只读）

输出（本任务允许的四份 TSV）:
  * specs/073-residual-consolidation/results/a1-basis-tier-2026-12-04.tsv
  * specs/073-residual-consolidation/results/a1-058-reconcile.tsv
  * specs/073-residual-consolidation/results/a1-adoption-2026-12-04.tsv（主 population 1,622）
  * specs/073-residual-consolidation/results/a1-adoption-positive-2026-12-04.tsv（正称子集 888）

口径（确定性规则，报告正文同文）:
  1. 首段 = 依据列按第一个“；”或“;”简单切分（不感知括号），strip。
  2. 审定 = 首段含“审定”或“术语在线”或“标准库”（071 §1.3 宽口径，含否认式）；
     subclaim 再分 positive／denial／std_only。
  3. 权威译本 = 首段含“译本”。
  4. 学界惯例／通行 = 首段含“惯例”或“通行”。
  5. 其他／专名 = 其余。
  档位优先级：审定 > 权威译本 > 学界惯例／通行 > 其他／专名。

运行（仓库根）:
  python -I specs/073-residual-consolidation/bin/a1_basis_adoption.py
"""

from __future__ import annotations

import collections
import html
import io
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
RES = os.path.join(ROOT, "specs", "073-residual-consolidation", "results")

TBX = os.path.join(ROOT, "baseline", "termbase", "terms.tbx")
F058 = os.path.join(
    ROOT,
    "specs",
    "058-term-full-reextraction",
    "results",
    "basis-tier-prefix-2026-11-26.tsv",
)
# 058 档位文件的两列旧依据都被截断（第三列 ≤40 字、第四列 ≤50 字）。完整旧依据回
# 生成该文件的提交 bb178c753 的 shu-yu-biao.md 取，按“键＋截断前缀”唯一匹配。
OLD_BASIS_COMMIT = "bb178c753"
OLD_BASIS_PATH = "shu-yu-biao.md"
OUT_TIER = os.path.join(RES, "a1-basis-tier-2026-12-04.tsv")
OUT_RECON = os.path.join(RES, "a1-058-reconcile.tsv")
OUT_ADOPT = os.path.join(RES, "a1-adoption-2026-12-04.tsv")
OUT_ADOPT_POS = os.path.join(RES, "a1-adoption-positive-2026-12-04.tsv")
OUT_ADOPT_POST = os.path.join(RES, "a1-adoption-postfirst-2026-12-04.tsv")

AUDIT_INDEX_CANDIDATES = [
    os.path.join(ROOT, "state", "a1-pair-index.json.gz"),
    os.path.join(
        ROOT,
        "specs",
        "058-term-full-reextraction",
        "results",
        "term-pair-index.json.gz",
    ),
]
STD_INDEX_CANDIDATES = [
    os.path.join(ROOT, "state", "a1-std-pair-index.json.gz"),
    os.path.join(
        ROOT,
        "specs",
        "058-term-full-reextraction",
        "results",
        "std-pair-index.json.gz",
    ),
]

TIER_AUDIT = "审定"
TIER_TRANS = "权威译本"
TIER_CONV = "学界惯例／通行"
TIER_OTHER = "其他／专名"
TIERS = (TIER_AUDIT, TIER_TRANS, TIER_CONV, TIER_OTHER)

SEG_SPLIT_RE = re.compile(r"[；;]")
CLAUSE_SPLIT_RE = re.compile(r"[，,。]")

# 正称标记：出现即表示首段在正面引用审定／标准库（不是“查无”）。
POS_RE = re.compile(
    r"审定名词|审定作|审定“|审定＝|审定=|审定·|审定公布|审定库|"
    r"审定直接命中|审定词|名词库|标准库|术语在线"
)

# 否认标记：同子句出现即视为否认式（无条目／无对口／库别不符）。
NEG_RE = re.compile(
    r"无收录|不收录|查证无收录|无对口|首屏无|查无|未收|仅收|"
    r"非审定|无审定|审定无|审定库无|审定公布库无|无该键|无该条|"
    r"无命中|无相关|无直接|未见|命中他义|对照库|其他来源|不一致|"
    r"无精确命中|无查询件|无裸词|无独立|0 条"
)

ENTRY_RE = re.compile(r'<conceptEntry id="[^"]+">(.*?)</conceptEntry>', re.S)
DESCRIP_RE = {
    name: re.compile(r'<descrip type="%s">(.*?)</descrip>' % re.escape(name), re.S)
    for name in ("key", "source", "order")
}
ZH_TERM_RE = re.compile(
    r'<langSec xml:lang="zh-Hans"><termSec><term>(.*?)</term></termSec></langSec>',
    re.S,
)


def clean(value: str) -> str:
    """TSV 安全化：去制表／换行，首尾空白折叠。"""
    return str(value).replace("\t", " ").replace("\r", " ").replace("\n", " ").strip()


def first_segment(source: str) -> str:
    """依据列首段：按第一个分号简单切分，不感知括号（073／071 口径）。"""
    return SEG_SPLIT_RE.split(source, maxsplit=1)[0].strip()


def audit_positive(seg: str) -> bool:
    """首段是否“正声称审定”：子句含正称标记且不含否认标记。

    “原记无对口……复核改判：审定作 X”一类：只取最后一个“改判”之后的文字，
    使改判后的正称不被改判前的旧否认吃掉。
    """
    for clause in CLAUSE_SPLIT_RE.split(seg):
        part = clause.split("改判")[-1] if "改判" in clause else clause
        if POS_RE.search(part) and not NEG_RE.search(part):
            return True
    return False


def audit_mention(seg: str) -> bool:
    """首段是否提到“审定”（071 §1.3 口径）：含“审定”或“术语在线”。

    仅“标准库”不算审定档；这类行在 subclaim 标 std_only，并按首段其余
    关键词回落到权威译本／学界惯例／其他。
    """
    return ("审定" in seg) or ("术语在线" in seg)


def subclaim_of(seg: str) -> str:
    """子类：positive（审定正称）／denial（审定否认）／std_only（仅标准库）。"""
    if audit_mention(seg):
        return "positive" if audit_positive(seg) else "denial"
    if "标准库" in seg:
        return "std_only"
    return "—"


def tier_of(source: str) -> str:
    seg = first_segment(source)
    if audit_mention(seg):
        return TIER_AUDIT
    if "译本" in seg:
        return TIER_TRANS
    if "惯例" in seg or "通行" in seg:
        return TIER_CONV
    return TIER_OTHER


def load_tbx():
    text = io.open(TBX, encoding="utf-8").read()
    rows = []
    for body in ENTRY_RE.findall(text):
        fields = {}
        for name, pattern in DESCRIP_RE.items():
            m = pattern.search(body)
            if not m:
                raise SystemExit("TBX 条目缺 <%s>：%s" % (name, body[:120]))
            fields[name] = html.unescape(m.group(1))
        zh = ZH_TERM_RE.search(body)
        if not zh:
            raise SystemExit("TBX 条目缺 zh-Hans term：%s" % fields["key"])
        rows.append(
            {
                "order": int(fields["order"]),
                "key": fields["key"],
                "target": html.unescape(zh.group(1)),
                "source": fields["source"],
                "tier": tier_of(fields["source"]),
                "subclaim": subclaim_of(first_segment(fields["source"])),
            }
        )
    if len(rows) != 9244:
        raise SystemExit("TBX 条目数不是 9,244：%d" % len(rows))
    if len({r["key"] for r in rows}) != 9244:
        raise SystemExit("TBX 键不唯一")
    if len({r["order"] for r in rows}) != 9244:
        raise SystemExit("TBX order 不唯一")
    rows.sort(key=lambda r: r["order"])
    return rows


def write_tier_tsv(rows):
    with io.open(OUT_TIER, "w", encoding="utf-8", newline="\n") as f:
        f.write("order\tkey\ttarget\ttier\tsubclaim\tfirst_segment\tsource\n")
        for r in rows:
            f.write(
                "%d\t%s\t%s\t%s\t%s\t%s\t%s\n"
                % (
                    r["order"],
                    clean(r["key"]),
                    clean(r["target"]),
                    r["tier"],
                    r["subclaim"],
                    clean(first_segment(r["source"])),
                    clean(r["source"]),
                )
            )


def find_index(candidates):
    for path in candidates:
        if os.path.exists(path):
            return path
    raise SystemExit("配对索引缺失：%s" % ", ".join(candidates))


def load_pair_index():
    sys.path.insert(0, ROOT)
    from tools import term_pairing as tp  # noqa: E402

    audit_path = find_index(AUDIT_INDEX_CANDIDATES)
    std_path = find_index(STD_INDEX_CANDIDATES)
    audit_index = tp.load_index(audit_path)
    std_index = tp.load_index(std_path)
    return tp, audit_path, std_path, audit_index, std_index


def main_forms(tp, zh: str):
    """译法主形（剥括注、按分隔符拆形），用于区分主形配对与引形配对。"""
    base = re.sub(r"（[^）]*）|\([^)]*\)", "", zh)
    out = set()
    for part in re.split(r"[；;、／/|]", base):
        part = part.strip(" 《》\u3000")
        if part:
            out |= tp.cn_keys(part)
    return out


def load_old_basis_058():
    """从 bb178c753 的 shu-yu-biao.md 取 058 档位行的完整旧依据。

    058 结果文件第三列截断到 40 字、第四列截断到 50 字，不能直接当完整旧依据；
    以“键＋第四列前缀”唯一匹配旧表行。"""
    proc = subprocess.run(
        ["git", "show", "%s:%s" % (OLD_BASIS_COMMIT, OLD_BASIS_PATH)],
        cwd=ROOT,
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=False,
    )
    if proc.returncode != 0:
        raise SystemExit(
            "取旧表失败（git show %s:%s）：%s"
            % (OLD_BASIS_COMMIT, OLD_BASIS_PATH, proc.stderr.strip())
        )
    table = collections.defaultdict(list)
    for line in proc.stdout.split("\n"):
        if not line.startswith("| "):
            continue
        cols = [x.strip() for x in line.strip().strip("|").split("|")]
        if len(cols) < 6:
            continue
        if cols[0] in ("键", "") or set(cols[0]) <= set("-: "):
            continue
        table[cols[0]].append((html.unescape(cols[2]), html.unescape(cols[4])))
    return table


def reconcile_058(rows):
    by_key = {r["key"]: r for r in rows}
    old_table = load_old_basis_058()
    raw_lines = [
        line.rstrip("\n").split("\t")
        for line in io.open(F058, encoding="utf-8")
        if line.strip()
    ]
    if len(raw_lines) != 1446:
        raise SystemExit("058 档位文件行数不是 1,446：%d" % len(raw_lines))
    if any(len(cols) != 4 for cols in raw_lines):
        raise SystemExit("058 档位文件不是四列")

    stats = collections.Counter()
    out_rows = []
    for order_058, key_058, basis_old_trunc, basis_058_raw in raw_lines:
        basis_058_prefix = html.unescape(basis_058_raw)
        if not basis_058_prefix.startswith("学界惯例；"):
            raise SystemExit("058 行缺“学界惯例；”前缀：%s" % key_058)

        candidates = [
            item for item in old_table.get(key_058, []) if item[1].startswith(basis_058_prefix)
        ]
        if len(candidates) != 1:
            raise SystemExit(
                "058 旧依据在 %s 旧表找不到唯一匹配：%s（候选 %d）"
                % (OLD_BASIS_COMMIT, key_058, len(candidates))
            )
        _, old_basis = candidates[0]

        note = []
        key_now = key_058
        cur = by_key.get(key_058)
        if cur is None:
            merged = [
                key
                for key in by_key
                if key_058 in [part.strip() for part in key.split("/")]
            ]
            if len(merged) != 1:
                raise SystemExit(
                    "058 键在当前 TBX 找不到唯一对应：%s（候选 %s）"
                    % (key_058, merged)
                )
            key_now = merged[0]
            cur = by_key[key_now]
            note.append("key_merged:%s→%s" % (key_058, key_now))
            stats["key_merged"] += 1

        source_now = cur["source"]
        if source_now == old_basis:
            basis_diff = "unchanged"
        elif source_now.startswith(old_basis):
            basis_diff = "extended"
        else:
            basis_diff = "rewritten"
            note.append("basis_rewritten_after_058")
        stats["basis_" + basis_diff] += 1

        # 仅 XML 实体差异（&amp; → &）不算依据改写，单列备注便于复核。
        if source_now != old_basis and html.unescape(source_now) == html.unescape(old_basis):
            note.append("xml_entity_normalized")
            stats["xml_entity_normalized"] += 1

        order_diff = "same" if int(order_058) == cur["order"] else "renumbered"
        stats["order_" + order_diff] += 1

        tier_058 = tier_of(old_basis)
        tier_now = cur["tier"]
        tier_diff = "same" if tier_058 == tier_now else "changed"
        stats["tier_" + tier_diff] += 1

        out_rows.append(
            (
                order_058,
                key_058,
                str(cur["order"]),
                key_now,
                cur["target"],
                tier_058,
                tier_now,
                old_basis,
                source_now,
                basis_diff,
                order_diff,
                tier_diff,
                "；".join(note) if note else "",
            )
        )

    with io.open(OUT_RECON, "w", encoding="utf-8", newline="\n") as f:
        f.write(
            "order_058\tkey_058\torder_now\tkey_now\ttarget\ttier_058\ttier_now\t"
            "basis_058\tsource_now\tbasis_diff\torder_diff\ttier_diff\tnote\n"
        )
        for cols in out_rows:
            f.write("\t".join(clean(c) for c in cols) + "\n")
    return stats


def judge_row(tp, r, audit_index, std_index):
    """按首段判一行。首段只称标准库（不含审定）时走标准库索引。"""
    seg = first_segment(r["source"])
    if "标准库" in seg and "审定" not in seg:
        return tp.classify_std_row(r["key"], r["target"], seg, std_index)
    return tp.classify_row(r["key"], r["target"], seg, audit_index)


def tally(tp, rows, audit_index, std_index):
    """返回 (verdicts, main_pairs, variant_pairs, judged_rows, non_none)。"""
    verdicts = collections.Counter()
    main_pairs = 0
    variant_pairs = 0
    judged = []
    non_none = []
    for r in rows:
        verdict, hit = judge_row(tp, r, audit_index, std_index)
        verdicts[verdict] += 1
        is_main = verdict == "pair" and bool(
            tp.cn_keys(hit[0]) & main_forms(tp, r["target"])
        )
        if verdict == "pair":
            if is_main:
                main_pairs += 1
            else:
                variant_pairs += 1
        if verdict != "none":
            non_none.append((r["order"], r["key"], r["target"], verdict, hit[0]))
        judged.append((r, verdict, hit))
    return verdicts, main_pairs, variant_pairs, judged, non_none


def write_adoption_tsv(path, judged):
    with io.open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("order\tkey\ttarget\tbasis\tverdict\thit\n")
        for r, verdict, hit in judged:
            hit_text = "—" if verdict == "none" else "｜".join(clean(x) for x in hit)
            cols = (
                str(r["order"]),
                r["key"],
                r["target"],
                first_segment(r["source"]),
                verdict,
                hit_text,
            )
            f.write("\t".join(clean(c) for c in cols) + "\n")


def first_positive_segment(tp, source: str) -> str:
    """取整条依据列中第一个含正称审定的分句（括号感知）。

    postfirst 行的声明在首段之后；用“第一个正称分句”作 basis，既避开首段
    旧否认，也避开后文其他引形。
    """
    for seg in tp.split_segments(source):
        seg = seg.strip()
        if audit_positive(seg):
            return seg
    return source


def adoption(rows):
    tp, audit_path, std_path, audit_index, std_index = load_pair_index()

    seg_of = lambda r: first_segment(r["source"])
    primary_rows = [r for r in rows if audit_mention(seg_of(r))]
    positive_rows = [r for r in rows if r["subclaim"] == "positive"]
    denial_rows = [r for r in rows if r["subclaim"] == "denial"]
    std_only_rows = [r for r in rows if r["subclaim"] == "std_only"]
    audit_tier_rows = [r for r in rows if r["tier"] == TIER_AUDIT]

    # 首段不正称、整条依据列正称：审定声明出现在首段之后。
    postfirst_rows = [
        r for r in rows
        if not audit_positive(seg_of(r)) and audit_positive(r["source"])
    ]
    postfirst_overlap = [
        (r["order"], r["key"], r["target"])
        for r in postfirst_rows
        if audit_mention(seg_of(r))
    ]

    pv, pm, pvar, pjudged, pnon = tally(tp, primary_rows, audit_index, std_index)
    ov, om, ovar, ojudged, onon = tally(tp, positive_rows, audit_index, std_index)
    dv, dm, dvar, _, dnon = tally(tp, denial_rows, audit_index, std_index)
    sv, sm, svar, _, _ = tally(tp, std_only_rows, audit_index, std_index)

    # postfirst：以第一个正称分句为 basis，跑同一 oracle。
    qv = collections.Counter()
    qjudged = []
    qmain = qvar = 0
    for r in postfirst_rows:
        basis = first_positive_segment(tp, r["source"])
        if "标准库" in basis and "审定" not in basis:
            verdict, hit = tp.classify_std_row(r["key"], r["target"], basis, std_index)
        else:
            verdict, hit = tp.classify_row(r["key"], r["target"], basis, audit_index)
        qv[verdict] += 1
        if verdict == "pair":
            if tp.cn_keys(hit[0]) & main_forms(tp, r["target"]):
                qmain += 1
            else:
                qvar += 1
        qjudged.append((r, basis, verdict, hit))

    write_adoption_tsv(OUT_ADOPT, pjudged)
    write_adoption_tsv(OUT_ADOPT_POS, ojudged)
    with io.open(OUT_ADOPT_POST, "w", encoding="utf-8", newline="\n") as f:
        f.write("order\tkey\ttarget\tbasis\tverdict\thit\n")
        for r, basis, verdict, hit in qjudged:
            hit_text = "—" if verdict == "none" else "｜".join(clean(x) for x in hit)
            cols = (
                str(r["order"]),
                r["key"],
                r["target"],
                basis,
                verdict,
                hit_text,
            )
            f.write("\t".join(clean(c) for c in cols) + "\n")

    # 正称子集的类别拆解（与旧报告同口径）。
    categories = collections.Counter()
    category_verdicts = collections.defaultdict(collections.Counter)
    category_main = collections.defaultdict(int)
    reject_rows = []
    for r, verdict, hit in ojudged:
        seg = seg_of(r)
        if "审定名词库" in seg:
            category = "审定名词库"
        elif re.search(r"审定作|审定“|审定库作|审定直接命中|审定词", seg):
            category = "审定作／引形"
        else:
            category = "其他审定"
        categories[category] += 1
        category_verdicts[category][verdict] += 1
        if verdict == "pair" and bool(tp.cn_keys(hit[0]) & main_forms(tp, r["target"])):
            category_main[category] += 1
        if re.search(r"不采|非同概念|非哲学义|非本义", seg):
            reject_rows.append((r["order"], r["key"], r["target"], verdict))

    # 敏感性：否认式若喂完整依据列，后文引用的近形会被当配对；首段口径不采。
    denial_full = collections.Counter()
    denial_full_pairs = []
    for r in denial_rows:
        verdict, hit = tp.classify_row(r["key"], r["target"], r["source"], audit_index)
        denial_full[verdict] += 1
        if verdict == "pair":
            denial_full_pairs.append((r["order"], r["key"], r["target"], hit[0]))

    # 首段“无直接收录／无直接命中”族：批 53 的原始口径，当前 TBX 首段已无此写法。
    b53 = [
        r for r in denial_rows if re.search(r"无直接收录|无直接命中", seg_of(r))
    ]

    summary = {
        "tbx_entries": len(rows),
        "tier_counts": dict(collections.Counter(r["tier"] for r in rows)),
        "tier_sum": sum(1 for _ in rows),
        "subclaim_counts": dict(collections.Counter(r["subclaim"] for r in rows)),
        "first_segment_unbalanced": sum(
            1
            for r in rows
            if seg_of(r).count("（") != seg_of(r).count("）")
        ),
        "contains_audit_first": len(primary_rows),
        "contains_std_only_first": len(std_only_rows),
        "audit_tier": len(audit_tier_rows),
        "std_only_tier_counts": dict(
            collections.Counter(r["tier"] for r in std_only_rows)
        ),
        "primary_population": len(primary_rows),
        "primary_verdicts": dict(pv),
        "primary_pair_rate": round(pv["pair"] / len(primary_rows), 6),
        "primary_main_pairs": pm,
        "primary_variant_pairs": pvar,
        "primary_main_rate": round(pm / len(primary_rows), 6),
        "positive_population": len(positive_rows),
        "positive_verdicts": dict(ov),
        "positive_pair_rate": round(ov["pair"] / len(positive_rows), 6),
        "positive_main_pairs": om,
        "positive_variant_pairs": ovar,
        "positive_main_rate": round(om / len(positive_rows), 6),
        "denial_population": len(denial_rows),
        "denial_verdicts": dict(dv),
        "denial_pair_rate": round(dv["pair"] / len(denial_rows), 6),
        "denial_main_pairs": dm,
        "denial_variant_pairs": dvar,
        "denial_full_verdicts": dict(denial_full),
        "denial_full_pairs": denial_full_pairs,
        "std_only_population": len(std_only_rows),
        "std_only_verdicts": dict(sv),
        "std_only_pair_rate": round(sv["pair"] / len(std_only_rows), 6),
        "postfirst_population": len(postfirst_rows),
        "postfirst_overlap": postfirst_overlap,
        "postfirst_verdicts": dict(qv),
        "postfirst_pair_rate": round(qv["pair"] / len(postfirst_rows), 6),
        "postfirst_main_pairs": qmain,
        "postfirst_variant_pairs": qvar,
        "postfirst_main_rate": round(qmain / len(postfirst_rows), 6),
        "categories": dict(categories),
        "category_verdicts": {k: dict(v) for k, v in category_verdicts.items()},
        "category_main": dict(category_main),
        "reject_rows": reject_rows,
        "audit_positive_not_first": len(postfirst_rows),
        "b53_like_rows": len(b53),
        "index_paths": [audit_path, std_path],
    }
    return summary


def main():
    os.makedirs(RES, exist_ok=True)
    rows = load_tbx()
    write_tier_tsv(rows)

    tier_counts = collections.Counter(r["tier"] for r in rows)
    if sum(tier_counts.values()) != 9244:
        raise SystemExit("四档求和不是 9,244：%s" % dict(tier_counts))
    if set(tier_counts) - set(TIERS):
        raise SystemExit("出现未登记档位：%s" % (set(tier_counts) - set(TIERS)))

    sub_counts = collections.Counter(r["subclaim"] for r in rows)
    if sub_counts["positive"] + sub_counts["denial"] != tier_counts[TIER_AUDIT]:
        raise SystemExit(
            "审定档 positive＋denial 与审定档不等：%s vs %d"
            % (dict(sub_counts), tier_counts[TIER_AUDIT])
        )
    if any(r["subclaim"] == "std_only" and r["tier"] == TIER_AUDIT for r in rows):
        raise SystemExit("std_only 行不应留在审定档")

    recon_stats = reconcile_058(rows)
    summary = adoption(rows)
    summary["reconcile"] = dict(recon_stats)
    print(json.dumps(summary, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
