# -*- coding: utf-8 -*-
"""I0 前置核验：样本原子抽取 → 三源对账（只读）。

样本：en/j/japanese-aesthetics.md + 6 个 <slug>.<base>.md。
来源：harvest 临时缓存（counts/forms/types）、terms.tbx、tasks/term-pool.json。
输出：results/az/i0-sample-three-source.tsv + 汇总 JSON（stdout）。
"""

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
TBX = ROOT / "baseline" / "termbase" / "terms.tbx"
POOL = ROOT / "tasks" / "term-pool.json"


def load_cache(cache_dir: Path, stem_prefix: str):
    counts: dict[str, int] = {}
    types: dict[str, str] = {}
    forms: dict[str, str] = {}
    files: dict[str, set[str]] = {}
    for p in sorted(cache_dir.glob(stem_prefix + "*.json")):
        data = json.loads(p.read_text(encoding="utf-8"))
        is_supp = p.stem.count(".") > 1
        for k, n in data.get("counts", {}).items():
            counts[k] = counts.get(k, 0) + int(n)
            types.setdefault(k, data.get("types", {}).get(k, "phrase"))
            forms.setdefault(k, data.get("forms", {}).get(k, k))
            files.setdefault(k, set()).add(p.stem + ("" if not is_supp else " [supp]"))
    return counts, types, forms, files


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--cache", required=True)
    ap.add_argument("--prefix", default="j.japanese-aesthetics")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    counts, types, forms, files = load_cache(Path(args.cache), args.prefix)
    tbx = TBX.read_text(encoding="utf-8")
    tbx_keys = set(re.findall(r'<descrip type="key">(.*?)</descrip>', tbx))
    pool = json.loads(POOL.read_text(encoding="utf-8"))
    pool_status = {}
    for c in pool.get("candidates", []):
        pool_status[c.get("en", "").casefold()] = c.get("status", "")
    registered = {k.casefold() for k in tbx_keys}
    rows = []
    stat = {"registered": 0, "pool_unjudged": 0, "pool_rejected": 0, "new": 0}
    for k, n in counts.items():
        st = pool_status.get(k.casefold(), "")
        if k.casefold() in registered:
            state = "registered"
        elif st == "new":
            state = "pool_unjudged"
        elif st.startswith("rejected"):
            state = "pool_rejected"
        else:
            state = "new"
        stat[state] += 1
        supp = any(f.endswith("[supp]") for f in files[k])
        main = any(not f.endswith("[supp]") for f in files[k])
        rows.append((n, k, types.get(k, ""), len(files[k]), int(supp), int(main), state, forms.get(k, k)))
    rows.sort(reverse=True)
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("w", encoding="utf-8", newline="\n") as f:
        f.write("key\ttype\tfreq\tfiles\tfrom_supplement\tin_main\tstate\tform\n")
        for n, k, typ, nf, supp, main, state, form in rows:
            f.write(f"{k}\t{typ}\t{n}\t{nf}\t{supp}\t{main}\t{state}\t{form}\n")
    print(json.dumps({
        "sample": args.prefix,
        "cache_keys": len(counts),
        "states": stat,
        "from_supplement_only": sum(1 for r in rows if r[4] and not r[5]),
        "from_supplement_any": sum(1 for r in rows if r[4]),
        "top": [r[1] for r in rows[:10]],
        "out": str(out.relative_to(ROOT)).replace("\\", "/")
        if out.is_absolute()
        else str(out).replace("\\", "/"),
    }, ensure_ascii=False, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
