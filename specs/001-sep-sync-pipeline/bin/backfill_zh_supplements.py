# -*- coding: utf-8 -*-
"""为 en/ 侧点号补充材料补建 zh 对应件（仅 H1）。

规则：
  * 目标面 = `en/<letter>/<slug>.<part>.md` 且 `<slug>` 属于 baseline 1875 条主条目；
  * H1 取 en 首行，把后缀 `（supplement）` 机械替换为 `（补充材料）`，不做翻译；
  * 只创建 zh 侧缺失件，绝不覆盖已有文件（既有 16 件原样保留）；幂等；
  * 不建任务账、不改 `zh/SUMMARY.md`（与既有补充件同口径：补充件不入目录）。
输出：
  specs/001-sep-sync-pipeline/results/zh-supplement-backfill-2026-12-07.tsv
  specs/001-sep-sync-pipeline/results/zh-supplement-backfill-2026-12-07.md
"""

import csv
import json
import re
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = Path(
    subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], cwd=HERE, capture_output=True, check=True, text=True
    ).stdout.strip()
).resolve()
DATE = "2026-12-07"
OUT = "specs/001-sep-sync-pipeline/results"


def contained(base, rel):
    base = Path(base).resolve()
    target = (base / rel).resolve()
    try:
        target.relative_to(base)
    except ValueError as exc:
        raise ValueError("path escapes base: %r" % (rel,)) from exc
    return target


ents = json.loads(contained(REPO, "baseline/entries.json").read_text(encoding="utf-8"))["entries"]
slugs = {x["slug"] for x in ents}
main_en = {"en/" + x["zh_doc"][3:] for x in ents}
assert len(ents) == 1875

EN = contained(REPO, "en")
supplements = []
for d in sorted(EN.iterdir()):
    if not d.is_dir() or d.name == "assets" or not re.fullmatch(r"[0-9a-z]", d.name):
        continue
    for p in sorted(d.glob("*.md")):
        rel = p.relative_to(EN).as_posix()
        if ("en/" + rel) in main_en:
            continue
        stem = p.stem
        if "." not in stem:
            continue
        base_slug = stem.split(".")[0]
        if base_slug not in slugs:
            continue
        supplements.append(rel)

assert len(supplements) == 545, len(supplements)

H1_RE = re.compile(r"^# (.+)（supplement）$")
rows = []
created = existed = 0
for rel in supplements:
    en_file = contained(EN, rel)
    first = en_file.read_text(encoding="utf-8").splitlines()[0].strip()
    m = H1_RE.match(first)
    assert m, (rel, first)
    h1 = "# %s（补充材料）" % m.group(1)
    zh_rel = rel
    zh_file = contained(REPO / "zh", zh_rel)
    if zh_file.exists():
        existed += 1
        state = "existed"
    else:
        zh_file.write_text(h1 + "\n", encoding="utf-8", newline="\n")
        created += 1
        state = "created"
    rows.append([zh_rel, state, h1])

assert created + existed == 545
assert created == 529, created

OUT_DIR = contained(REPO, OUT)
OUT_DIR.mkdir(parents=True, exist_ok=True)


def write_tsv(name, header, data):
    with contained(OUT_DIR, name).open("w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(header)
        w.writerows(data)


TSV = "zh-supplement-backfill-%s.tsv" % DATE
write_tsv(TSV, ["path", "zh_state", "h1"], rows)

md = []
md.append("# zh 补充材料补建清单（%s）" % DATE)
md.append("")
md.append("> 生成物：`specs/001-sep-sync-pipeline/bin/backfill_zh_supplements.py` 计算，勿手改。")
md.append("")
md.append("## 口径")
md.append("")
md.append("- 目标面：`en/<letter>/<slug>.<part>.md`，`<slug>` 属于 baseline 1875 条主条目，共 545 件；")
md.append("- H1 取 en 首行，仅将后缀 `（supplement）` 替换为 `（补充材料）`，不做翻译；")
md.append("- 只建 zh 缺失件，不覆盖既有文件；不建任务账、不入 `zh/SUMMARY.md`。")
md.append("")
md.append("## 结果")
md.append("")
md.append("| 项 | 计数 |")
md.append("| --- | ---: |")
md.append("| en 补充材料总数 | %d |" % len(supplements))
md.append("| zh 原已存在（未改动） | %d |" % existed)
md.append("| 本次新建（仅 H1） | %d |" % created)
md.append("")
md.append("明细见 `%s`（`path / zh_state / h1`）。" % TSV)
md.append("")
md.append("## 复现")
md.append("")
md.append("```bash")
md.append("python -I specs/001-sep-sync-pipeline/bin/backfill_zh_supplements.py")
md.append("```")
md.append("")

MD = "zh-supplement-backfill-%s.md" % DATE
contained(OUT_DIR, MD).write_text("\n".join(md), encoding="utf-8", newline="\n")

print("supplements", len(supplements), "existed", existed, "created", created)
print("wrote", TSV, "rows", len(rows))
print("wrote", MD)
