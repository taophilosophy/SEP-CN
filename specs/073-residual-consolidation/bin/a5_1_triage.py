# -*- coding: utf-8 -*-
"""A5.1 账外 77 件定性（073-A5.1，2026-12-06）。

输入：crosswalk（071 W8）的 unledgered 77 件＋baseline/entries.json。
输出：results/supplement-ledger-gap.tsv（path／slug／file／class／定性／处置／sha256／bytes／依据）。

定性规则（任务书 073-A5.1）：
- 误判：entries 的 files[] 已有同名 basename（大小写不敏感）或该 slug 有 notes 承载；
- 闭包补抓：class ∈ {body, chain}，或 class=cross 且本包含入边（shared 归属含包）；
- 上游残留：class=orphan，或 class=cross 且本包无入边；
只读；不改 html/、不改 entries（写回批次另跑 --apply）。
"""

import hashlib
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
CROSSWALK = ROOT / "specs/071-az-term-person-sweep/results/supplement-crosswalk.json"
ENTRIES = ROOT / "baseline/entries.json"
OUT = ROOT / "specs/073-residual-consolidation/results/supplement-ledger-gap.tsv"


def sha256(path: pathlib.Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def main() -> int:
    cross = json.loads(CROSSWALK.read_text(encoding="utf-8"))
    entries = json.loads(ENTRIES.read_text(encoding="utf-8"))
    by_slug = {e["slug"]: e for e in entries["entries"]}
    rows = []
    for item in cross["unledgered"]:
        slug, file = item["slug"], item["file"]
        path = ROOT / item["path"]
        rec = by_slug.get(slug)
        files = (rec or {}).get("files", [])
        same_base = [f for f in files if pathlib.PurePosixPath(f["path"]).name.lower() == file.lower()]
        notes_carrier = bool((rec or {}).get("notes")) or any(
            pathlib.PurePosixPath(f["path"]).name == "notes.html" for f in files
        )
        if rec is None:
            kind = "误判"
            action = "slug 不在 entries；核 slug 拼写，暂不补"
        elif same_base:
            kind = "误判"
            action = "files[] 已有同名登记，不补"
        elif file == "notes.html" and notes_carrier:
            kind = "误判"
            action = "notes 已由主文承载，不补"
        elif item["class"] in ("body", "chain"):
            kind = "闭包补抓"
            action = "补 files[]（kind=supplement）"
        elif item["class"] == "cross" and item["inbound_files"]:
            kind = "闭包补抓"
            action = "补 files[]（shared 归属含包；kind=supplement）"
        else:
            kind = "上游残留"
            action = "标 orphan_retained=true，不补抓"
        rows.append(
            {
                "path": item["path"],
                "slug": slug,
                "file": file,
                "class": item["class"],
                "verdict": kind,
                "action": action,
                "sha256": sha256(path) if path.is_file() else "MISSING",
                "bytes": path.stat().st_size if path.is_file() else 0,
                "evidence": f"inbound={','.join(item['inbound_files']) or '-'}; cross={','.join(item['cross_refs']) or '-'}",
            }
        )

    OUT.parent.mkdir(parents=True, exist_ok=True)
    cols = ["path", "slug", "file", "class", "verdict", "action", "sha256", "bytes", "evidence"]
    OUT.write_text(
        "\n".join(["\t".join(cols)] + ["\t".join(str(r[c]) for c in cols) for r in rows]) + "\n",
        encoding="utf-8",
        newline="\n",
    )
    from collections import Counter

    print(json.dumps({"out": str(OUT), "count": len(rows), "verdicts": Counter(r["verdict"] for r in rows)}, ensure_ascii=False, indent=2))
    return 0 if len(rows) == 77 and all(r["sha256"] != "MISSING" for r in rows) else 1


if __name__ == "__main__":
    sys.exit(main())
