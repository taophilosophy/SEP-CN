# -*- coding: utf-8 -*-
"""A0.0 盘点：已替换未删 Python × Rust 替换台账 × 消费者。

输出三份产物到 specs/073-residual-consolidation/results/：
  a0-0-inventory.tsv      全量清单（三分类）
  a0-0-postport.tsv       移植后 git 变更史（逐件逐提交）
  a0-0-consumers.tsv      消费者清单

口径：
  - 范围 = git ls-files 'tools/*.py'
  - 替换状态取自 specs/070-full-rust-migration/results/tool-inventory.json
  - “移植基线提交”取该件在批次 parity 日期（含）之前最后一次提交；
    批次 parity 日期见 BATCH_PARITY_DATE（来自各 parity 报告落盘日期）。
  - 消费者 = tools/*.py、tools/tests/*.py、.github/workflows/*.yml、
    script/*.py|*.sh、rules/**/*.md 中对模块名或路径的字面引用。
"""
import hashlib
import json
import os
import re
import subprocess
from collections import Counter
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]
RESULTS = REPO / "specs" / "073-residual-consolidation" / "results"
INV = (REPO / "specs" / "070-full-rust-migration" / "results" /
       "tool-inventory.json")

# 各批 parity 落盘日期（results/a2-*.md 与 070 results/t03*.md）
BATCH_PARITY_DATE = {
    "T031": "2026-12-06",
    "T032": "2026-12-06",
    "T033": "2026-12-06",
    "T034": "2026-12-06",
    "T035": "2026-12-05",
    "T036": "2026-12-05",
    "T038": "2026-12-06",
    "T039": "2026-12-05",
    "T037": "2026-12-05",
    "T040": "2026-12-05",
    "T041": "2026-12-05",
}


def contained(path):
    """解析并限制在仓库根内；越界即拒绝（Mimosa 路径穿越判据）。"""
    target = Path(path).resolve()
    target.relative_to(REPO)
    return target


def sh(*args):
    return subprocess.run(args, cwd=REPO, capture_output=True, text=True,
                          encoding="utf-8", errors="replace").stdout


def sha256(path):
    with contained(REPO / path).open("rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def last_commit_before(path, date):
    return sh("git", "log", "-1", "--format=%h|%ci|%s", "--before",
              date + " 23:59:59", "--", path).strip()


def commits_after(path, date):
    out = sh("git", "log", "--format=%h|%ci|%s", "--since", date,
             "--", path).strip()
    return [line for line in out.splitlines() if line]


def walk_files(base, suffixes, skip_dirs=()):
    out = []
    for root, dirs, files in os.walk(REPO / base):
        dirs[:] = [d for d in dirs if d not in skip_dirs and d != "__pycache__"]
        for name in files:
            if name.endswith(suffixes):
                out.append(str(Path(root, name).relative_to(REPO)))
    return out


def load_consumers(paths):
    """返回 {path: [consumer 引用行]}。"""
    scan = walk_files("tools", (".py",))
    scan += walk_files(".github/workflows", (".yml", ".yaml"))
    scan += walk_files("script", (".py", ".sh"))
    scan += walk_files("rules", (".md",), skip_dirs=("reference",))

    refs = {p: [] for p in paths}
    for target in paths:
        stem = os.path.splitext(os.path.basename(target))[0]
        mod = "tools." + stem
        pat_mod = re.compile(r"\b" + re.escape(mod) + r"\b")
        pat_path = re.compile(re.escape(target).replace("/", r"[/\\]"))
        for src in scan:
            if src == target:
                continue
            try:
                text = contained(REPO / src).read_text(encoding="utf-8",
                                                       errors="replace")
            except (OSError, ValueError):
                continue
            for no, line in enumerate(text.splitlines(), 1):
                if pat_mod.search(line) or pat_path.search(line):
                    refs[target].append("%s:%d" % (src, no))
    return refs


def main():
    inv = json.load(contained(INV).open(encoding="utf-8"))
    tracked = sh("git", "ls-files", "tools/*.py").split()
    entries = {e["path"]: e for e in inv["entries"]}

    rows = []
    for path in sorted(tracked):
        e = entries.get(path, {})
        status = e.get("rust", "?")
        batch = e.get("batch", "")
        cls = {
            "ported": "已替换未删",
            "partial": "部分替换",
            "missing": "无替换件",
            "retire": "退役豁免",
        }.get(status, "台账外")
        cur = sha256(path)
        parity_date = BATCH_PARITY_DATE.get(batch, "")
        base = last_commit_before(path, parity_date) if parity_date else ""
        base_sha = ""
        base_commit = ""
        if base:
            parts = base.split("|")
            base_commit = parts[0]
            show = subprocess.run(
                ["git", "show", "%s:%s" % (base_commit, path)], cwd=REPO,
                capture_output=True)
            if show.returncode == 0:
                base_sha = hashlib.sha256(show.stdout).hexdigest()
        if base_sha:
            changed = "yes" if base_sha != cur else "no"
        else:
            changed = "?"
        rows.append((path, cls, status, batch, parity_date, base_commit,
                     base_sha[:16], cur[:16], changed))

    with contained(RESULTS / "a0-0-inventory.tsv").open(
            "w", encoding="utf-8", newline="\n") as f:
        f.write("path\tclass\trust\tbatch\tparity_date\tbase_commit\t"
                "base_sha16\tcurrent_sha16\tchanged_since_parity\n")
        for r in rows:
            f.write("\t".join(r) + "\n")

    with contained(RESULTS / "a0-0-postport.tsv").open(
            "w", encoding="utf-8", newline="\n") as f:
        f.write("path\tcommit\ttime\tsubject\n")
        for path, cls, status, batch, parity_date, *_ in rows:
            if status not in ("ported", "partial"):
                continue
            for line in commits_after(path, parity_date):
                c, t, s = line.split("|", 2)
                f.write("\t".join((path, c, t, s)) + "\n")

    refs = load_consumers([r[0] for r in rows])
    with contained(RESULTS / "a0-0-consumers.tsv").open(
            "w", encoding="utf-8", newline="\n") as f:
        f.write("path\tconsumer\n")
        for path in sorted(refs):
            for ref in refs[path]:
                f.write("%s\t%s\n" % (path, ref))

    print(Counter(r[1] for r in rows))
    print(Counter((r[1], r[8]) for r in rows))


if __name__ == "__main__":
    main()
