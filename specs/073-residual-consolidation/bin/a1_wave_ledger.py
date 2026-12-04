#!/usr/bin/env python3
"""A1.8 波次台账骨架：生成 results/az/ 下 27 个 TSV（1＋a..z）。

每个 TSV 一行一个主件：
  slug               zh/<letter>/<slug>.md 的文件名（不含 .md）
  title              该件 H1（首行 "# " 之后全文；无 H1 留空）
  source_words       en/<letter>/<slug>.md 的词数（空白分隔 token；文件缺失记 0）
  candidates         候选数（骨架留 0）
  new_registered     新登记数（骨架留 0）
  missing_concept    缺概念行数（骨架留 0）
  from_supplement    来自补充材料的候选数（骨架留 0）
  status             待执行
  evidence           凭证（骨架留空）

口径：
  * 只收主件 `zh/<letter>/*.md`；文件名含点号者为次级页（补充材料），不计入 27 波，排除；
  * 不读 SUMMARY（含别名与占位母行，非词条单位）；
  * 空表不等于完成：骨架只保证行与字段可用，内容由各波回填。

只读 zh/ 与 en/，只写 results/az/。重复运行应产生逐字节相同的文件（幂等）。
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

COLUMNS = [
    "slug",
    "title",
    "source_words",
    "candidates",
    "new_registered",
    "missing_concept",
    "from_supplement",
    "status",
    "evidence",
]

WAVES = ["1"] + list("abcdefghijklmnopqrstuvwxyz")


def repo_root() -> Path:
    # <root>/specs/073-residual-consolidation/bin/a1_wave_ledger.py
    return Path(__file__).resolve().parents[3]


def h1_of(text: str) -> str:
    for line in text.splitlines():
        if line.startswith("# "):
            return line[2:].strip().replace("\t", " ")
    return ""


def word_count(path: Path) -> int:
    if not path.is_file():
        return 0
    return len(path.read_text(encoding="utf-8").split())


def cell(value: object) -> str:
    return str(value).replace("\t", " ").replace("\r", " ").replace("\n", " ")


def build(root: Path, out_dir: Path) -> tuple[dict[str, int], int]:
    counts: dict[str, int] = {}
    excluded = 0
    out_dir.mkdir(parents=True, exist_ok=True)
    for wave in WAVES:
        zh_dir = root / "zh" / wave
        files = sorted(zh_dir.glob("*.md")) if zh_dir.is_dir() else []
        rows: list[list[object]] = []
        for path in files:
            if "." in path.stem:
                excluded += 1
                continue
            slug = path.stem
            title = h1_of(path.read_text(encoding="utf-8"))
            words = word_count(root / "en" / wave / f"{slug}.md")
            rows.append([slug, title, words, 0, 0, 0, 0, "待执行", ""])
        lines = ["\t".join(COLUMNS)]
        for row in rows:
            lines.append("\t".join(cell(v) for v in row))
        target = out_dir / f"{wave}.tsv"
        target.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
        counts[wave] = len(rows)
    return counts, excluded


def main(argv: list[str] | None = None) -> int:
    root = repo_root()
    default_out = root / "specs/073-residual-consolidation/results/az"
    ap = argparse.ArgumentParser(description="生成 27 波 TSV 骨架")
    ap.add_argument("--root", default=str(root), help="仓库根目录")
    ap.add_argument("--out", default=str(default_out), help="输出目录")
    args = ap.parse_args(argv)
    root = Path(args.root)
    out_dir = Path(args.out)

    if not (root / "zh").is_dir():
        print(f"FAIL 仓库根无 zh/：{root}")
        return 1
    counts, excluded = build(root, out_dir)
    total = sum(counts.values())
    print(f"out: {out_dir}")
    for wave in WAVES:
        print(f"  {wave}: {counts[wave]}")
    print(f"files: {len(WAVES)}")
    print(f"rows: {total}")
    print(f"excluded dotted secondary pages: {excluded}")
    print(f"expected 1873: {'OK' if total == 1873 else 'MISMATCH'}")
    return 0 if total == 1873 else 2


if __name__ == "__main__":
    sys.exit(main())
