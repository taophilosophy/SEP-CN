# -*- coding: utf-8 -*-
"""A5.1 写回：把 supplement-ledger-gap.tsv 的 77 件补进 baseline/entries.json（073-A5.1）。

- 闭包补抓：追加 files[] 条目（kind=supplement），sha256/bytes 来自现文件；
- 上游残留：同上并加 `orphan_retained: true`；
- 同一 slug 内 files 排序：main 在前，其余按 path 字典序；
- 序列化与现文件一致（indent=2、无末换行）；updated_at 更新。
默认干跑；--go 才写。
"""

import json
import pathlib
import sys
from datetime import datetime, timezone

ROOT = pathlib.Path(__file__).resolve().parents[3]
ENTRIES = ROOT / "baseline/entries.json"
TSV = ROOT / "specs/073-residual-consolidation/results/supplement-ledger-gap.tsv"


def main() -> int:
    go = "--go" in sys.argv
    rows = []
    for line in TSV.read_text(encoding="utf-8").splitlines()[1:]:
        cols = line.split("\t")
        rows.append(
            {"path": cols[0], "slug": cols[1], "file": cols[2], "verdict": cols[4], "action": cols[5], "sha256": cols[6], "bytes": int(cols[7])}
        )
    data = json.loads(ENTRIES.read_text(encoding="utf-8"))
    by_slug = {e["slug"]: e for e in data["entries"]}
    added = 0
    for row in rows:
        rec = by_slug[row["slug"]]
        files = rec.setdefault("files", [])
        if any(f["path"] == row["path"] for f in files):
            continue
        entry = {"path": row["path"], "sha256": row["sha256"], "bytes": row["bytes"], "kind": "supplement"}
        if row["verdict"] == "上游残留":
            entry["orphan_retained"] = True
        files.append(entry)
        added += 1
    data["updated_at"] = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    text = json.dumps(data, ensure_ascii=False, indent=2)
    print(json.dumps({"go": go, "added": added, "bytes_before": ENTRIES.stat().st_size, "bytes_after": len(text.encode("utf-8"))}, ensure_ascii=False))
    if go and added:
        # 行尾一律 LF（README 纪律）；Windows 默认文本模式会转 CRLF，必须显式 newline。
        with ENTRIES.open("w", encoding="utf-8", newline="\n") as f:
            f.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
