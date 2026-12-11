# -*- coding: utf-8 -*-
"""A0.0：format-closure 当前 Python 与 Rust 全库对拍。

用法：python specs/073-residual-consolidation/bin/a0_0_fc_parity.py
输出：results/a0-0-fc-parity.json；stdout 摘要。
"""
import json
import os
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]
RESULTS = REPO / "specs" / "073-residual-consolidation" / "results"
PY = REPO / "tools" / "check_format_closure.py"
RS = REPO / "sep-core" / "target" / "release" / "sep.exe"
if os.name != "nt":
    RS = REPO / "sep-core" / "target" / "release" / "sep"


def contained(path):
    target = Path(path).resolve()
    target.relative_to(REPO)
    return target


def run_py(paths):
    proc = subprocess.run(
        [sys.executable, str(PY)] + paths, cwd=REPO,
        capture_output=True, text=True, encoding="utf-8", errors="replace")
    return json.loads(proc.stdout)


def run_rs(paths):
    proc = subprocess.run(
        [str(RS), "check", "format-closure", "--json"] + paths, cwd=REPO,
        capture_output=True, text=True, encoding="utf-8", errors="replace")
    return json.loads(proc.stdout)["data"]


def key(issue):
    return (issue["path"], issue["line"], issue["rule"], issue["detail"])


def main():
    files = sorted(
        str(p.relative_to(REPO)).replace(os.sep, "/")
        for p in contained(REPO / "en").rglob("*.md"))
    mismatches = []
    py_total = rs_total = 0
    for start in range(0, len(files), 150):
        chunk = files[start:start + 150]
        py = run_py(chunk)
        rs = run_rs(chunk)
        py_issues = {key(i) for i in py["issues"]}
        rs_issues = {key(i) for i in rs["issues"]}
        py_total += len(py_issues)
        rs_total += len(rs_issues)
        for k in sorted(py_issues - rs_issues):
            mismatches.append({"only": "python", "issue": list(k)})
        for k in sorted(rs_issues - py_issues):
            mismatches.append({"only": "rust", "issue": list(k)})
    out = {
        "files": len(files),
        "python_issues": py_total,
        "rust_issues": rs_total,
        "mismatches": mismatches,
        "pass": not mismatches,
    }
    with contained(RESULTS / "a0-0-fc-parity.json").open(
            "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(json.dumps({k: v for k, v in out.items() if k != "mismatches"},
                     ensure_ascii=False))
    print("mismatches:", len(mismatches))
    for m in mismatches[:20]:
        print(m)


if __name__ == "__main__":
    main()
