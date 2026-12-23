# -*- coding: utf-8 -*-
"""P11 分诊修正版（073-H1 证据，只读、可复跑）。

相对 H0 的 bin/p11_triage.py（保留原样以复算 484），本脚本修正三处解析缺陷：

1. norm 大小写：H0 为 `re.sub(非字母数字, s).strip().lower()`，先替换后小写，
   凡首字母大写的标题／索引项均被替换掉首字母而变形；本脚本先 lower 再替换。
2. 上游 `<li>` 缺 `</li>`：快照第 441 行 `Averroes — see Ibn Rushd` 无闭合标签，
   H0 正则要求 `</li>` 而漏抓；本脚本不要求闭合。
3. 上游内联 `<em>`：第 912 行 `from the <em>Origin of Species</em> ...` 使
   H0 的 `[^<]*?` 在标签处截断；本脚本先剥内联标签再解析。

输出 results/h1-484-reclass.tsv（484 行新旧类对照与 L/R 状态）；
`--check` 只复算不写盘，打印计数。

新谓词口径（ADR-0116）：
  P11a_upstream_or_title：左段∉上游索引∪baseline标题∪变体登记 → 命中（左段无来源）
  P11b_orphan_left：左段无来源 且 右段∉baseline标题∪上游目标 → 命中（真残段）
变体登记 baseline/p11-variants.tsv 第 1 列按 norm 比较。
"""
import glob
import html
import io
import json
import os
import re
import sys

sys.dont_write_bytecode = True
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
SUMMARY = os.path.join(ROOT, "zh", "SUMMARY.md")
TRIAGE = os.path.join(ROOT, "specs", "073-residual-consolidation", "results", "p11-triage.json")
OUT_TSV = os.path.join(ROOT, "specs", "073-residual-consolidation", "results", "h1-484-reclass.tsv")
VARIANTS = os.path.join(ROOT, "baseline", "p11-variants.tsv")
COLS = ["line", "old_class", "new_class", "left", "right", "zh_index", "zh_target", "L", "R", "orphan"]
INLINE = ("em", "i", "strong", "b", "span")


def norm(s):
    return re.sub(r"[^a-z0-9]+", " ", s.lower()).strip()


def load_upstream():
    snap = sorted(glob.glob(os.path.join(ROOT, "html", "_catalog", "*-contents.html")))
    if not snap:
        raise SystemExit("缺 html/_catalog/*-contents.html，无法定性上游")
    path = snap[-1]
    text = io.open(path, encoding="utf-8", errors="replace").read()
    for tag in INLINE:
        text = text.replace("<%s>" % tag, "").replace("</%s>" % tag, "")
    pat = re.compile(r"<li>\s*([^<]*?)\s*&mdash;\s*see\s*<a[^>]*>([^<]*)</a>")
    lefts, rights, pairs = set(), set(), set()
    for m in pat.finditer(text):
        left = norm(html.unescape(m.group(1)).strip())
        right = norm(html.unescape(m.group(2)).strip())
        lefts.add(left)
        rights.add(right)
        pairs.add((left, right))
    return os.path.relpath(path, ROOT), lefts, rights, pairs


def load_titles():
    data = json.load(io.open(os.path.join(ROOT, "baseline", "entries.json"), encoding="utf-8"))
    ents = data["entries"] if isinstance(data, dict) and "entries" in data else data
    if isinstance(ents, dict):
        ents = list(ents.values())
    return {norm((e.get("title") or "").strip()) for e in ents if isinstance(e, dict) and e.get("title")}


def load_variants():
    if not os.path.isfile(VARIANTS):
        return set()
    got = set()
    for raw in io.open(VARIANTS, encoding="utf-8").read().split("\n")[1:]:
        if raw.strip():
            got.add(norm(raw.split("\t")[0]))
    return got


def split_left(row):
    """切分假象：中文目标题含西文括注时，闭括号会落入英文段首；与 recheck 同口径统一剥除。

    H0 只把“英文段起于闭括号”的 6 条标 F 类；1717（精神障碍（精神疾病））右段是标题，
    被归 B 类而漏剥。判定不受影响（norm 后等价），但展示列须与 recheck 一致。
    """
    return re.sub(r"^[）)》)\s]+", "", row["left"])


def classify(row, left, lefts, rights, titles, pairs):
    nf, nr = norm(left), norm(row["right"])
    if (nf, nr) in pairs:
        return "A_upstream"
    if nf in lefts and nr in titles:
        return "B_index_title"
    if nf in lefts and nr in rights:
        return "B2_index_uptarget"
    if nf in lefts:
        return "B3_index_other"
    if nf in titles:
        return "C_title"
    zi = re.sub(r"（[^）]*）", "", row["zh_index"]).strip()
    zt = re.sub(r"（[^）]*）", "", row["zh_target"]).strip()
    if zi == zt:
        return "E_selfref"
    return "D_variant"


def main():
    check = "--check" in sys.argv[1:]
    snap, lefts, rights, pairs = load_upstream()
    titles = load_titles()
    variants = load_variants()
    data = json.load(io.open(TRIAGE, encoding="utf-8"))
    rows = data["rows"]
    out = []
    counts = {"A_upstream": 0, "B_index_title": 0, "B2_index_uptarget": 0,
              "B3_index_other": 0, "C_title": 0, "D_variant": 0, "E_selfref": 0}
    p11a = p11b = 0
    for row in rows:
        left = split_left(row)
        right = row["right"]
        nf, nr = norm(left), norm(right)
        new = classify(row, left, lefts, rights, titles, pairs)
        counts[new] += 1
        lok = (nf in lefts) or (nf in titles) or (nf in variants)
        rok = (nr in titles) or (nr in rights) or (nf in variants)
        orphan = "ok"
        if not lok and not rok:
            orphan = "both_orphan"
            p11b += 1
        elif not lok:
            orphan = "left_orphan"
        elif not rok:
            orphan = "right_orphan"
        if not lok:
            p11a += 1
        out.append({"line": row["line"], "old_class": row["class"], "new_class": new,
                    "left": left, "right": right, "zh_index": row["zh_index"],
                    "zh_target": row["zh_target"], "L": "ok" if lok else "NONE",
                    "R": "ok" if rok else "NONE", "orphan": orphan})
    summary = {"snapshot": snap, "rows": len(out), "new_classes": counts,
               "P11a_upstream_or_title": p11a, "P11b_orphan_left": p11b,
               "variants": len(variants)}
    print(json.dumps(summary, ensure_ascii=False, indent=1))
    if check:
        return 0
    os.makedirs(os.path.dirname(OUT_TSV), exist_ok=True)
    with io.open(OUT_TSV, "w", encoding="utf-8", newline="\n") as f:
        f.write("\t".join(COLS) + "\n")
        for r in out:
            f.write("\t".join(str(r[c]).replace("\t", " ") for c in COLS) + "\n")
    print("写出 %s（%d 行）" % (os.path.relpath(OUT_TSV, ROOT), len(out)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
