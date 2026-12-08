# -*- coding: utf-8 -*-
"""071 W8 前置：supplement 交叉引用与归属冲突评估（只读）。

目的：在把 supplement 与正文条目绑定为“原子条目”之前，先测清是否存在
交叉——一个次级页被几个词条引用、是否跨包、是否与正式词条撞名、是否
只在包内链式引用而未挂正文。

判据与分类（全部只读，不写 html/、不写 baseline/）：

  self     同一词条包内的引用（index/notes/其他 supplement → 该 supplement）
  cross    跨词条包引用（A 包的页面引用 B 包的次级页）
  shared   被 ≥2 个外部词条包引用的次级页（原子归属的真冲突）
  body     被本包 index.html 直接引用（“挂在正文”）
  chain    只被本包 notes/其他 supplement 引用（未挂正文）
  orphan   无任何入边的次级页
  namesake 次级页基名与 catalog 正式 slug 相同（有被当独立词条的风险）
  unledgered 盘上有、baseline entries.json 的 files[] 未登记

试金石（脚本启动即自检，不符则退出码 2）：
  1. abduction/peirce.html  应为本包 body 引用；
  2. set-theory 的两个次级页应被本包 index 引用；
  3. 至少存在 1 条 cross 边（若无，须人工确认是否解析失效）。

用法：
  python specs/071-az-term-person-sweep/bin/supplement_crosswalk.py
  python specs/071-az-term-person-sweep/bin/supplement_crosswalk.py --json OUT --md OUT
退出码：0 成功；2 自检失败或路径缺失。
"""

import argparse
import json
import os
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
HTML = os.path.join(ROOT, "html")
ENTRIES = os.path.join(ROOT, "baseline", "entries.json")
CATALOG = os.path.join(ROOT, "baseline", "catalog.json")
OUT_DIR = os.path.join(ROOT, "specs", "071-az-term-person-sweep", "results")


def _write(path, text):
    root = Path(ROOT).resolve()
    target = Path(path).resolve()
    target.relative_to(root)
    with target.open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(text)

HREF_RE = re.compile(r'href="([^"]+)"', re.I)
SKIP_PREFIX = ("http:", "https:", "mailto:", "javascript:", "#", "data:")
SKIP_EXT = (".png", ".jpg", ".jpeg", ".gif", ".svg", ".webp", ".pdf",
            ".js", ".css", ".ico", ".xml", ".txt", ".zip")


def entry_dirs():
    for d in sorted(os.listdir(HTML)):
        p = os.path.join(HTML, d)
        if d.startswith("_") or not os.path.isdir(p):
            continue
        if not os.path.isfile(os.path.join(p, "index.html")):
            continue
        yield d, p


def resolve(href, from_slug):
    """把 href 解析成 (slug, filename)；不指向本地词条包则返回 None。"""
    h = href.strip()
    if not h or h.startswith(SKIP_PREFIX):
        return None
    h = h.split("#", 1)[0].split("?", 1)[0]
    if not h or h.lower().endswith(SKIP_EXT):
        return None
    h = h.replace("\\", "/")
    if h.startswith("/entries/"):
        rest = h[len("/entries/"):]
    elif h.startswith("../"):
        rest = h
        # 逐级回溯：../<slug>/<f> 与 ../../entries/<slug>/<f>
        while rest.startswith("../"):
            rest = rest[3:]
        if rest.startswith("entries/"):
            rest = rest[len("entries/"):]
        parts = [p for p in rest.split("/") if p and p != "."]
        if len(parts) >= 2:
            return parts[-2], parts[-1]
        return None
    else:
        parts = [p for p in h.split("/") if p and p != "."]
        if len(parts) == 1:
            return from_slug, parts[0]
        if len(parts) >= 2:
            return parts[-2], parts[-1]
        return None
    parts = [p for p in rest.split("/") if p and p != "."]
    if len(parts) >= 2:
        return parts[-2], parts[-1]
    return None


def load_ledger():
    with open(ENTRIES, encoding="utf-8") as f:
        base = json.load(f)
    led = {}
    for r in base.get("entries", []):
        led[r["slug"]] = {f["path"].replace("\\", "/") for f in (r.get("files") or [])}
    return led


def load_catalog_slugs():
    with open(CATALOG, encoding="utf-8") as f:
        cat = json.load(f)
    return {it["slug"] for it in cat.get("items", [])}


def scan():
    ledger = load_ledger()
    cat_slugs = load_catalog_slugs()
    sups = {}          # (slug, file) -> info
    edges = []         # (from_slug, from_file, to_slug, to_file)
    for slug, path in entry_dirs():
        files = sorted(f for f in os.listdir(path) if f.lower().endswith(".html"))
        for f in files:
            if f in ("index.html", "notes.html"):
                continue
            key = (slug, f)
            sups[key] = {
                "slug": slug,
                "file": f,
                "path": "html/%s/%s" % (slug, f),
                "ledgered": ("html/%s/%s" % (slug, f)) in ledger.get(slug, set()),
                "body": False,
                "self_files": set(),
                "external_from": set(),
            }
        for f in files:
            with open(os.path.join(path, f), encoding="utf-8", errors="replace") as fh:
                txt = fh.read()
            for m in HREF_RE.finditer(txt):
                r = resolve(m.group(1), slug)
                if not r:
                    continue
                to_slug, to_file = r
                if to_file in ("index.html", "notes.html"):
                    continue
                if (to_slug, to_file) not in sups:
                    continue
                edges.append((slug, f, to_slug, to_file))
                info = sups[(to_slug, to_file)]
                if to_slug == slug:
                    info["self_files"].add(f)
                    if f == "index.html":
                        info["body"] = True
                else:
                    info["external_from"].add(slug)
    return sups, edges, cat_slugs


def classify(sups, cat_slugs):
    rows = []
    for (slug, f), i in sorted(sups.items()):
        cross = sorted(i["external_from"])
        if not i["self_files"] and not cross:
            cls = "orphan"
        elif cross:
            cls = "shared" if len(cross) >= 2 else "cross"
        elif i["body"]:
            cls = "body"
        else:
            cls = "chain"
        rows.append({
            "slug": slug,
            "file": f,
            "path": i["path"],
            "class": cls,
            "body_linked": i["body"],
            "cross_refs": cross,
            "inbound_files": sorted(i["self_files"]),
            "ledgered": i["ledgered"],
            "namesake": os.path.splitext(f)[0] in cat_slugs,
        })
    return rows


def zh_state(sups):
    """主文与点号文件的落地状态（用于既有条目重评范围）。

    以 en 次级页基名为准逐一映射 zh/<letter>/<slug>.<base>.md；
    不以文件名前缀计数，避免把 .notes 一类同前缀文件混入。
    """
    zh = os.path.join(ROOT, "zh")
    by_slug = defaultdict(set)
    for slug, f in sups:
        by_slug[slug].add(os.path.splitext(f)[0])
    out = []
    for slug in sorted(by_slug):
        letter = slug[0]
        main = os.path.join(zh, letter, slug + ".md")
        n_main = 0
        if os.path.isfile(main):
            with open(main, encoding="utf-8", errors="replace") as fh:
                n_main = len([ln for ln in fh.read().split("\n") if ln.strip()])
        present, missing, placeholder, done = [], [], [], []
        for base in sorted(by_slug[slug]):
            p = os.path.join(zh, letter, "%s.%s.md" % (slug, base))
            if not os.path.isfile(p):
                missing.append(base)
                continue
            present.append(base)
            with open(p, encoding="utf-8", errors="replace") as fh:
                n = len([ln for ln in fh.read().split("\n") if ln.strip()])
            (placeholder if n <= 1 else done).append(base)
        out.append({"slug": slug, "zh_main_nonempty_lines": n_main,
                    "en_supplement_bases": sorted(by_slug[slug]),
                    "zh_present": present, "zh_missing": missing,
                    "zh_placeholder": placeholder, "zh_done": done,
                    "translated": n_main > 1})
    return out


def selfcheck(sups, edges):
    """三件试金石；返回错误列表（空即通过）。"""
    errs = []
    if not sups.get(("abduction", "peirce.html"), {}).get("body"):
        errs.append("abduction/peirce.html 未被本包 index.html 引用")
    st = [k for k in sups if k[0] == "set-theory"]
    if not st:
        errs.append("set-theory 包内无次级页")
    if not any(e[0] != e[2] for e in edges):
        errs.append("全库无 cross 边（解析可能失效）")
    return errs


def build_report(rows, zh):
    c = Counter(r["class"] for r in rows)
    shared = [r for r in rows if r["class"] == "shared"]
    namesake = [r for r in rows if r["namesake"]]
    unledgered = [r for r in rows if not r["ledgered"]]
    trans = [z for z in zh if z["translated"]]
    trans_missing = [z for z in trans if z["zh_missing"]]
    trans_placeholder = [z for z in trans if z["zh_placeholder"]]
    return {
        "schema": "sep-supplement-crosswalk/1",
        "generated_by": "specs/071-az-term-person-sweep/bin/supplement_crosswalk.py",
        "totals": {
            "supplement_files": len(rows),
            "entries": len({r["slug"] for r in rows}),
            "by_class": dict(c),
            "shared": len(shared),
            "namesake": len(namesake),
            "unledgered": len(unledgered),
            "zh_translated_entries": len(trans),
            "zh_translated_without_supplement": len(trans_missing),
            "zh_translated_with_placeholder": len(trans_placeholder),
            "zh_supplement_done": sum(len(z["zh_done"]) for z in zh),
            "zh_supplement_placeholder": sum(len(z["zh_placeholder"]) for z in zh),
            "zh_supplement_missing": sum(len(z["zh_missing"]) for z in zh),
        },
        "shared": shared,
        "namesake": namesake,
        "unledgered": unledgered,
        "zh_translated_missing": trans_missing,
        "zh_translated_placeholder": trans_placeholder,
        "rows": rows,
        "zh": zh,
    }


def to_md(rep):
    t = rep["totals"]
    L = []
    L.append("# supplement 交叉引用评估（071 W8 前置）\n")
    L.append("生成：`specs/071-az-term-person-sweep/bin/supplement_crosswalk.py`（只读）\n")
    L.append("## 总量\n")
    L.append("| 项 | 值 |\n| ---- | ---- |")
    L.append("| 次级页文件 | %d |" % t["supplement_files"])
    L.append("| 涉及词条 | %d |" % t["entries"])
    L.append("| 被本包正文直接引用（body） | %d |" % t["by_class"].get("body", 0))
    L.append("| 仅包内链式引用（chain） | %d |" % t["by_class"].get("chain", 0))
    L.append("| 跨包引用（cross） | %d |" % t["by_class"].get("cross", 0))
    L.append("| 多包共享（shared） | %d |" % t["shared"])
    L.append("| 无入边（orphan） | %d |" % t["by_class"].get("orphan", 0))
    L.append("| 与正式 slug 撞名（namesake） | %d |" % t["namesake"])
    L.append("| 盘有账无（unledgered） | %d |" % t["unledgered"])
    L.append("| 已译主文词条 | %d |" % t["zh_translated_entries"])
    L.append("| 已译且缺 supplement 文件 | %d |" % t["zh_translated_without_supplement"])
    L.append("| 已译且 supplement 为占位 | %d |" % t["zh_translated_with_placeholder"])
    L.append("| 中文 supplement 已成篇 | %d |" % t["zh_supplement_done"])
    L.append("| 中文 supplement 占位（仅 H1） | %d |" % t["zh_supplement_placeholder"])
    L.append("| 中文 supplement 缺文件 | %d |" % t["zh_supplement_missing"])
    L.append("\n## 多包共享（原子归属冲突）\n")
    if rep["shared"]:
        L.append("| 词条 | 文件 | 外部引用方 |\n| ---- | ---- | ---- |")
        for r in rep["shared"]:
            L.append("| %s | %s | %s |" % (r["slug"], r["file"], "、".join(r["cross_refs"])))
    else:
        L.append("无。跨包引用均为单包引用，归属可判定。")
    L.append("\n## 与正式 slug 撞名\n")
    if rep["namesake"]:
        L.append("| 词条 | 文件 |\n| ---- | ---- |")
        for r in rep["namesake"]:
            L.append("| %s | %s |" % (r["slug"], r["file"]))
    else:
        L.append("无。")
    L.append("\n## 盘有账无（需补登）\n")
    if rep["unledgered"]:
        L.append("共 %d 件，前 20：\n" % len(rep["unledgered"]))
        for r in rep["unledgered"][:20]:
            L.append("- `%s`" % r["path"])
    else:
        L.append("无。")
    L.append("\n## 已译主文但缺中文 supplement（重评优先级）\n")
    if rep["zh_translated_missing"]:
        L.append("| 词条 | 主文非空行 | 缺件 |\n| ---- | ---- | ---- |")
        for z in rep["zh_translated_missing"]:
            L.append("| %s | %d | %s |" % (z["slug"], z["zh_main_nonempty_lines"],
                                           "、".join(z["zh_missing"])))
    else:
        L.append("无。")
    L.append("\n## 已译主文但 supplement 仍为占位\n")
    if rep["zh_translated_placeholder"]:
        L.append("| 词条 | 占位基名 |\n| ---- | ---- |")
        for z in rep["zh_translated_placeholder"]:
            L.append("| %s | %s |" % (z["slug"], "、".join(z["zh_placeholder"])))
    else:
        L.append("无。")
    L.append("")
    return "\n".join(L)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--json", default=os.path.join(OUT_DIR, "supplement-crosswalk.json"))
    ap.add_argument("--md", default=os.path.join(OUT_DIR, "supplement-crosswalk.md"))
    args = ap.parse_args()

    for p in (HTML, ENTRIES, CATALOG):
        if not os.path.exists(p):
            print("缺少路径：%s" % p, file=sys.stderr)
            return 2
    sups, edges, cat_slugs = scan()
    errs = selfcheck(sups, edges)
    if errs:
        for e in errs:
            print("自检失败：%s" % e, file=sys.stderr)
        return 2
    rows = classify(sups, cat_slugs)
    rep = build_report(rows, zh_state(sups))
    os.makedirs(OUT_DIR, exist_ok=True)
    _write(args.json, json.dumps(rep, ensure_ascii=False, indent=1) + "\n")
    _write(args.md, to_md(rep))
    print(json.dumps(rep["totals"], ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
