# -*- coding: utf-8 -*-
"""A2.5b/A2.3b：生成 en/ 本地链接缺失基线（已知缺口，供门只对新增项变红）。

用法：python specs/073-residual-consolidation/bin/a2_5b_known_missing.py
输出：results/a2-5b-known-missing.tsv
"""
import csv
import json
import os
import subprocess
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]
RES = REPO / "specs" / "073-residual-consolidation" / "results"
RS = REPO / "sep-core" / "target" / "release" / "sep.exe"
if os.name != "nt":
    RS = REPO / "sep-core" / "target" / "release" / "sep"


def contained(path):
    target = Path(path).resolve()
    target.relative_to(REPO)
    return target


def main():
    files = sorted(
        str(p.relative_to(REPO)).replace(os.sep, "/")
        for p in contained(REPO / "en").rglob("*.md"))
    rows = {}
    for start in range(0, len(files), 150):
        chunk = files[start:start + 150]
        proc = subprocess.run(
            [str(RS), "check", "en-lint", "--json"] + chunk, cwd=REPO,
            capture_output=True, text=True, encoding="utf-8", errors="replace")
        data = json.loads(proc.stdout)["data"]
        for m in data["missing"]:
            key = (m["target"], m["source"], m["link"])
            rows[key] = m
    out = RES / "a2-5b-known-missing.tsv"
    with contained(out).open("w", encoding="utf-8", newline="\n") as f:
        w = csv.writer(f, delimiter="\t")
        w.writerow(["target", "source", "link"])
        for (target, source, link) in sorted(rows):
            w.writerow([target, source, link])
    targets = sorted({t for t, _, _ in rows})
    print("missing links", len(rows), "targets", len(targets))
    print("targets:", ", ".join(targets))


if __name__ == "__main__":
    main()
