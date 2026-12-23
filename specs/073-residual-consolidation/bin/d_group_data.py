# -*- coding: utf-8 -*-
"""D 组数据准备：登记行 × TBX × 分类目录域。

只读。产出 specs/073-residual-consolidation/results/ 下三份工作 TSV：
  d1-rows.tsv     52 条多义行（第二列 ≥2 形）
  d3-groups-current.tsv  当前撞形（第二列同形 ↔ 多登记键）
  d3-groups.tsv   27 组冻结快照（D3 判例输入，不重生成）
  d6-alias.tsv    归并行中第二列为 "—" 的子集

用法：python specs/073-residual-consolidation/bin/d_group_data.py
"""

import csv
import io
import json
import os
import re
import sys
import xml.etree.ElementTree as ET

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
OUT = os.path.join(ROOT, "specs", "073-residual-consolidation", "results")
NS = {"t": "urn:iso:std:iso:30042:ed-2"}
FORM_SPLIT_RE = re.compile(r"[/／；、;，]")


def main_forms(trans):
    head = trans.split("（")[0].strip()
    return [v.strip() for v in FORM_SPLIT_RE.split(head) if v.strip()]


def load_registry(path, label):
    rows = []
    text = io.open(path, encoding="utf-8", newline="").read()
    in_fence = False
    for i, ln in enumerate(text.split("\n")):
        trimmed = ln.lstrip()
        if trimmed.startswith("```") or trimmed.startswith("~~~"):
            in_fence = not in_fence
            continue
        # 登记格式说明的代码围栏示例行不是登记行。
        if in_fence or not ln.startswith("| ") or "----" in ln:
            continue
        cells = [c.strip() for c in ln.strip().strip("|").split("|")]
        legacy_header = (
            cells[0].casefold() in ("原文", "term", "key")
            and len(cells) > 2
            and cells[2].casefold() in ("译法", "译文", "translation")
        )
        if (
            len(cells) < 2
            or not cells[0]
            or cells[0].casefold() == "键"
            or legacy_header
            or set(cells[0]) <= set(":-— ")
        ):
            continue
        rows.append(
            {
                "table": label,
                "line": i + 1,
                "key": cells[0],
                "orig": cells[1] if len(cells) > 1 else "",
                "trans": cells[2] if len(cells) > 2 else "",
                "first": cells[3] if len(cells) > 3 else "",
                "basis": cells[4] if len(cells) > 4 else "",
                "date": cells[5] if len(cells) > 5 else "",
                "forms": main_forms(cells[1] if len(cells) > 1 else ""),
            }
        )
    return rows


def load_tbx(path):
    # 输入为本仓库受版本控制的 TBX，非外部不可信数据；不引入 defusedxml 依赖。
    tree = ET.parse(path)  # nosemgrep: python.lang.security.use-defused-xml-parse
    out = {}
    for ce in tree.getroot().iter("{%s}conceptEntry" % NS["t"]):
        d = {"id": ce.get("id", ""), "terms": {}}
        for desc in ce.findall("t:descrip", NS):
            t = desc.get("type")
            if t in ("key", "source", "status", "date", "owner", "view", "section", "order", "firstOccurrence"):
                d[t] = (desc.text or "").strip()
        for ls in ce.findall("t:langSec", NS):
            lang = ls.get("{http://www.w3.org/XML/1998/namespace}lang", "")
            terms = []
            for term in ls.iter("{%s}term" % NS["t"]):
                terms.append((term.text or "").strip())
            d["terms"][lang] = terms
        key = d.get("key")
        if key:
            out[key] = d
    return out


def load_domains(mulu_path):
    """slug → (level1, level2, path)。## 为二级分区，# 为一级域。"""
    slug_domain = {}
    stack = []  # [(level, text)]
    for ln in io.open(mulu_path, encoding="utf-8"):
        s = ln.rstrip("\n")
        m = re.match(r"^(#{1,6})\s+(.*)$", s)
        if m:
            level = len(m.group(1))
            text = m.group(2).strip()
            stack = [x for x in stack if x[0] < level]
            stack.append((level, text))
            continue
        m = re.search(r"\]\(([a-z0-9]+)/([a-z0-9-]+)\.md\)", s)
        if not m:
            continue
        slug = m.group(2)
        l1 = next((t for lv, t in stack if lv == 1), "")
        l2 = next((t for lv, t in reversed(stack) if lv == 2), "")
        path = "/".join(t for _, t in stack if _ <= 3)
        slug_domain[slug] = (l1, l2, path)
    return slug_domain


def domain_of(first, domains):
    m = re.search(r"([a-z0-9]+)/([a-z0-9-]+)\.md", first or "")
    if m:
        d = domains.get(m.group(2))
        if d:
            return d
    # 首现字段可能是裸 slug 或 "xxx 首译"/"语料回收"
    m = re.search(r"\b([a-z0-9][a-z0-9-]{2,})\b", first or "")
    if m:
        d = domains.get(m.group(1))
        if d:
            return d
    return ("", "", "")


def write_tsv(path, header, rows):
    with io.open(path, "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(header)
        w.writerows(rows)


def main():
    terms = load_registry(os.path.join(ROOT, "zh", "shu-yu-biao.md"), "术语")
    persons = load_registry(os.path.join(ROOT, "zh", "ren-ming-biao.md"), "人名")
    rows = terms + persons
    tbx = load_tbx(os.path.join(ROOT, "baseline", "termbase", "terms.tbx"))
    tbx_p = load_tbx(os.path.join(ROOT, "baseline", "termbase", "persons.tbx"))
    domains = load_domains(os.path.join(ROOT, "zh", "mu-lu-s.md"))

    def meta(r):
        t = (tbx if r["table"] == "术语" else tbx_p).get(r["key"], {})
        l1, l2, _ = domain_of(r["first"], domains)
        return [
            r["table"],
            str(r["line"]),
            r["key"],
            r["orig"],
            r["trans"],
            r["first"],
            f"{l1}.{l2}" if l1 and l2 else "",
            r["date"],
            t.get("id", ""),
            t.get("section", ""),
            t.get("order", ""),
            r["basis"],
        ]

    header = ["表", "行", "键", "原文/别名", "译法", "首现", "域", "日期", "id", "section", "order", "依据"]

    poly = [r for r in rows if len(r["forms"]) >= 2]
    write_tsv(os.path.join(OUT, "d1-rows.tsv"), header, [meta(r) for r in poly])

    idx = {}
    for r in rows:
        for f in r["forms"]:
            idx.setdefault(f, []).append(r)
    collisions = sorted((f, es) for f, es in idx.items() if len(es) > 1)
    g_rows = []
    for g, (f, es) in enumerate(collisions, 1):
        g_rows.append(["group", str(g), f, str(len(es)), "检测口径把无原文行并入 —，非真撞形" if f == "—" else ""] + [""] * 8)
        if f == "—":
            continue  # 12,205 行无原文成员不展开，只记组计数
        for r in es:
            g_rows.append(["member", str(g), f, str(len(es)), ""] + meta(r))
    write_tsv(
        os.path.join(OUT, "d3-groups-current.tsv"),
        ["类型", "组", "撞形", "成员数", "备注"] + header,
        g_rows,
    )

    alias = [r for r in rows if "/" in r["key"]]
    alias_na = [r for r in alias if not r["forms"] or r["forms"][0] in ("—", "-")]
    write_tsv(os.path.join(OUT, "d6-alias.tsv"), header, [meta(r) for r in alias_na])

    print(f"rows={len(rows)} poly={len(poly)} collisions={len(collisions)} alias={len(alias)} alias_na={len(alias_na)}")
    print(f"d1={os.path.join(OUT,'d1-rows.tsv')}")
    print(f"d3={os.path.join(OUT,'d3-groups-current.tsv')}")
    print(f"d6={os.path.join(OUT,'d6-alias.tsv')}")


if __name__ == "__main__":
    main()
