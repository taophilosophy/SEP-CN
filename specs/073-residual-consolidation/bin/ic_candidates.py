# -*- coding: utf-8 -*-
"""I 组单波三源候选表（只读，试点用）。

对指定节与 slug：读 harvest 缓存（主文＋点号次级页）→ 聚合 key 频次／文件数／
是否来自 supplement → 对 terms.tbx 与 tasks/term-pool.json 求四态；输出候选表，
裁定列留空。写库不在此脚本。

用法：
  python specs/073-residual-consolidation/bin/ic_candidates.py \
    --section c --out specs/073-residual-consolidation/results/az/c/adjudication-candidates.tsv \
    --slugs callicles-thrasymachus cambridge-platonists campanella camus cancer
"""

import argparse
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
TBX = ROOT / "baseline" / "termbase" / "terms.tbx"
POOL = ROOT / "tasks" / "term-pool.json"
CACHE = ROOT / "specs" / "008-terminology-campaign" / "results" / "harvest-cache"


def load_tbx_keys() -> dict[str, str]:
    text = TBX.read_text(encoding="utf-8")
    keys = re.findall(r'<descrip type="key">(.*?)</descrip>', text)
    return {k.casefold(): k for k in keys}


SINGULAR_S = {
    "means", "series", "species", "politics", "ethics", "physics", "mathematics",
    "metaphysics", "economics", "statistics", "dynamics", "genetics", "semantics",
    "pragmatics", "aesthetics", "analysis", "basis", "crisis", "thesis", "hypothesis",
    "status", "apparatus", "corpus", "genus", "consensus", "nexus", "praxis", "logos",
    "ethos", "pathos", "cosmos", "telos", "polis", "campus", "virus", "focus", "locus",
    "modus", "habitus",
}


def variants(k: str) -> set[str]:
    """保守变体：复数→单数、连字符↔空格、backwards 类、-ise/-ize。

    只用于候选侧；不做词干化，避免把不同概念误并。
    """
    if k in SINGULAR_S:
        return set()
    out: set[str] = set()
    if "-" in k:
        out.add(k.replace("-", " "))
    if " " in k:
        out.add(k.replace(" ", "-"))
    for a, b in [
        ("backwards", "backward"),
        ("forwards", "forward"),
        ("towards", "toward"),
        ("afterwards", "afterward"),
        ("upwards", "upward"),
        ("downwards", "downward"),
    ]:
        if k.startswith(a + " "):
            out.add(b + k[len(a):])
        if k.startswith(b + " "):
            out.add(a + k[len(b):])
    for a, b in [("isation", "ization"), ("ization", "isation"), ("ise", "ize"), ("ize", "ise")]:
        if k.endswith(a) and len(k) > len(a):
            out.add(k[: -len(a)] + b)
    if k.endswith("ies") and len(k) > 3:
        out.add(k[:-3] + "y")
    if k.endswith("es") and len(k) > 2:
        out.add(k[:-2])
    if k.endswith("s") and not k.endswith("ss") and len(k) > 1:
        out.add(k[:-1])
    irregular = {"men": "man", "women": "woman", "children": "child", "people": "person"}
    for plur, sing in irregular.items():
        if k.endswith(" " + plur):
            out.add(k[: -len(plur)] + sing)
    out.discard(k)
    return out


def load_pool_status() -> dict[str, str]:
    pool = json.loads(POOL.read_text(encoding="utf-8"))
    out = {}
    for c in pool.get("candidates", []):
        out[c.get("en", "").casefold()] = c.get("status", "")
    return out


def cache_files(section: str, slug: str) -> list[Path]:
    main = CACHE / f"{section}.{slug}.json"
    out = [main] if main.is_file() else []
    out.extend(sorted(CACHE.glob(f"{section}.{slug}.*.json")))
    return out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--section", default="c")
    ap.add_argument("--slugs", nargs="*", default=[])
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    if args.slugs:
        slugs = args.slugs
    else:
        tsv = ROOT / "specs" / "073-residual-consolidation" / "results" / "az" / f"{args.section}.tsv"
        slugs = [line.split("\t", 1)[0] for line in tsv.read_text(encoding="utf-8").splitlines()[1:] if line]

    registered = load_tbx_keys()
    pool_status = load_pool_status()
    stat = defaultdict(int)
    rows = []
    for slug in slugs:
        files = cache_files(args.section, slug)
        if not files:
            rows.append((slug, "", "", 0, 0, 0, 0, "no_cache", "", "", "", "", "", ""))
            stat["no_cache"] += 1
            continue
        agg: dict[str, dict] = {}
        for p in files:
            data = json.loads(p.read_text(encoding="utf-8"))
            is_supp = p.name != f"{args.section}.{slug}.json"
            for key, n in data.get("counts", {}).items():
                rec = agg.setdefault(key, {"freq": 0, "files": 0, "supp": 0, "main": 0})
                rec["freq"] += int(n)
                rec["files"] += 1
                if is_supp:
                    rec["supp"] = 1
                else:
                    rec["main"] = 1
            for key, typ in data.get("types", {}).items():
                agg.setdefault(key, {"freq": 0, "files": 0, "supp": 0, "main": 0})["type"] = typ
            for key, form in data.get("forms", {}).items():
                agg.setdefault(key, {"freq": 0, "files": 0, "supp": 0, "main": 0})["form"] = form
        for key, rec in agg.items():
            kf = key.casefold()
            variant_of = ""
            if kf in registered:
                state = "registered"
            else:
                match = next((registered[v] for v in variants(kf) if v in registered), "")
                if match:
                    state = "registered_variant"
                    variant_of = match
                elif pool_status.get(kf, "") == "new":
                    state = "pool_unjudged"
                elif pool_status.get(kf, "").startswith("published"):
                    state = "registered"
                elif pool_status.get(kf, "").startswith("rejected"):
                    state = "pool_rejected"
                else:
                    state = "new"
            stat[state] += 1
            rows.append(
                (
                    slug,
                    key,
                    rec.get("type", ""),
                    rec["freq"],
                    rec["files"],
                    rec["supp"],
                    rec["main"],
                    state,
                    variant_of,
                    rec.get("form", key),
                    "",
                    "",
                    "",
                    "",
                )
            )
    rows.sort(key=lambda r: (r[0], -int(r[3]) if str(r[3]).isdigit() else 0, r[1].casefold()))
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("w", encoding="utf-8", newline="\n") as f:
        f.write("slug\tkey\ttype\tfreq\tfiles\tfrom_supplement\tin_main\tstate\tvariant_of\tform\tgrade\ttranslation\tbasis\texit\n")
        for r in rows:
            f.write("\t".join(str(x) for x in r) + "\n")
    print(
        json.dumps(
            {
                "section": args.section,
                "slugs": len(slugs),
                "rows": len(rows),
                "states": dict(stat),
                "out": str(out).replace("\\", "/"),
            },
            ensure_ascii=False,
            indent=1,
        )
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
