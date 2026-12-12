# -*- coding: utf-8 -*-
"""A2.2b/A2.3b 补遗：en/ 全库 en-lint 扫描聚合。

用法：python specs/073-residual-consolidation/bin/a2_lint_scan.py
输出：results/a2-lint-supplement-scan.json；stdout 摘要。
"""
import json
import os
import subprocess
from collections import Counter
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
    rules = Counter()
    issues_by_file = {}
    missing_all = {}
    known = set()
    new = set()
    anchors_missing = set()
    for start in range(0, len(files), 150):
        chunk = files[start:start + 150]
        proc = subprocess.run(
            [str(RS), "check", "en-lint", "--json"] + chunk, cwd=REPO,
            capture_output=True, text=True, encoding="utf-8", errors="replace")
        data = json.loads(proc.stdout)["data"]
        for i in data["issues"]:
            rules[i["rule"]] += 1
            issues_by_file.setdefault(i["path"], Counter())[i["rule"]] += 1
        for m in data["missing"]:
            missing_all[(m["target"], m["source"], m["link"])] = m
        for m in data["known_missing"]:
            known.add((m["target"], m["source"], m["link"]))
        for m in data["new_missing"]:
            new.add((m["target"], m["source"], m["link"]))
        for a in data["anchors_missing"]:
            anchors_missing.add(a)
    out = {
        "files": len(files),
        "issues_total": sum(rules.values()),
        "by_rule": dict(rules),
        "files_with_issues": len(issues_by_file),
        "top_files": sorted(
            ({"path": p, "issues": sum(c.values()), "rules": dict(c)}
             for p, c in issues_by_file.items()),
            key=lambda x: -x["issues"])[:30],
        "missing_total": len(missing_all),
        "known_missing": len(known),
        "new_missing": len(new),
        "missing_targets": sorted({t for t, _, _ in missing_all}),
        "anchors_missing": sorted(anchors_missing),
        "date": "2026-12-12",
    }
    with contained(RES / "a2-lint-supplement-scan.json").open(
            "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(json.dumps({k: v for k, v in out.items()
                      if k not in ("top_files", "missing_targets", "anchors_missing")},
                     ensure_ascii=False))
    print("anchors_missing", out["anchors_missing"][:10])


if __name__ == "__main__":
    main()
