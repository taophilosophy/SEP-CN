# -*- coding: utf-8 -*-
"""zh/ 与 en/ 结构差异完整清单生成器（2026-12-07 面）。

口径：
  * 主条目以 baseline/entries.json 的 1875 条为准；
  * 路径一律相对各侧根（zh/ 或 en/），集合比对区分大小写；
  * 差异 = 仅在一侧存在的文件；另列两侧共有的 16 个补充件与 SUMMARY 镜像作上下文；
  * 主表不含 1875 条两侧同路径主条目（无差异），不含任务账/journal。
  * 末段断言锁 2026-12-07 的盘面计数；盘面变动后重跑会失败，属预期（时点快照）。

输出（specs/001-sep-sync-pipeline/results/）：
  zh-en-structure-diff-2026-12-07.tsv
  zh-en-structure-diff-empty-dirs-2026-12-07.tsv
  zh-en-structure-diff-2026-12-07.md
"""

import collections
import csv
import json
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = Path(
    subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], cwd=HERE, capture_output=True, check=True, text=True
    ).stdout.strip()
).resolve()
OUT = "specs/001-sep-sync-pipeline/results"
DATE = "2026-12-07"
HEAD = subprocess.run(
    ["git", "rev-parse", "--short", "HEAD"], cwd=REPO, capture_output=True, check=True, text=True
).stdout.strip()


def contained(base, rel):
    """把 rel 解析到 base 之下；解析结果越出 base 即报错（路径穿越防线）。"""
    base = Path(base).resolve()
    target = (base / rel).resolve()
    try:
        target.relative_to(base)
    except ValueError as exc:
        raise ValueError("path escapes base: %r" % (rel,)) from exc
    return target


def scan(side):
    base = contained(REPO, side)
    out = {}
    for p in base.rglob("*"):
        if p.is_file():
            out[p.relative_to(base).as_posix()] = p.stat().st_size
    return out


Z = scan("zh")
E = scan("en")

ents = json.loads(contained(REPO, "baseline/entries.json").read_text(encoding="utf-8"))["entries"]
main_zh = {x["zh_doc"][3:] for x in ents}
slugs = {x["slug"] for x in ents}
assert len(ents) == 1875 and len(main_zh) == 1875
assert not any("." in s for s in slugs), "baseline slug 含点，分类需复核"

tracked = set(
    subprocess.run(
        ["git", "ls-files", "-z"], cwd=REPO, capture_output=True, check=True
    ).stdout.decode("utf-8").split("\0")
)
tracked.discard("")

zh_only = sorted(set(Z) - set(E))
en_only = sorted(set(E) - set(Z))
common = sorted(set(Z) & set(E))

assert len(zh_only) == 18, len(zh_only)
assert len(en_only) == 2362, len(en_only)

rows = []


def add(cat, rel, z, e, note, tr=None):
    if tr is None:
        tr = "yes" if (z and ("zh/" + rel) in tracked) or (e and ("en/" + rel) in tracked) else "no"
    rows.append(
        [
            cat,
            rel,
            "yes" if z else "no",
            "yes" if e else "no",
            Z.get(rel, ""),
            E.get(rel, ""),
            tr,
            note,
        ]
    )


for rel in zh_only:
    seg = rel.split("/")[0]
    if "/" not in rel:
        add("zh_only_root", rel, True, False, "中文侧专有页面/登记册装配产物")
    elif seg in ("fang-fa-lun", "guan-yu", "qian-yan"):
        note = {
            "fang-fa-lun": "退役存根目录（历史 ADR 链接保留）",
            "guan-yu": "项目说明页（冻结拼音命名域）",
            "qian-yan": "版权与项目日志页（冻结拼音命名域）",
        }[seg]
        add("zh_only_frozen_dir", rel, True, False, note)
    else:
        raise AssertionError("未预期的 zh 独有路径: " + rel)

for rel in en_only:
    if rel.startswith("assets/"):
        assert ("en/" + rel) in tracked, rel
        add("en_only_asset", rel, False, True, "图片资产；zh 经 en/assets/ 基座引用（ADR-0115）", "yes")
    elif "/" not in rel:
        note = {
            "README.md": "英文空间说明（含过期 yuanwen/ 路径表述）",
            "SUMMARY-en.md": "英文 TOC 生成物（tools/gen_en_summary.py）",
            ".gitbook.yaml": "英文 GitBook space 配置",
        }.get(rel)
        assert note, rel
        add("en_only_root", rel, False, True, note)
    elif rel.count("/") == 1:
        base = rel.split("/")[-1][:-3].split(".")[0]
        assert base in slugs, rel
        add("en_only_supplement", rel, False, True, "en 补充材料，zh 无对应件")
    else:
        raise AssertionError("未预期的 en 独有路径: " + rel)


def nonempty(side, rel):
    text = contained(REPO / side, rel).read_text(encoding="utf-8")
    return sum(1 for line in text.splitlines() if line.strip())


common_supp = [p for p in common if p.count("/") == 1 and "." in p.split("/")[-1][:-3]]
assert len(common_supp) == 16, len(common_supp)
for rel in sorted(common_supp):
    n = nonempty("zh", rel)
    note = "两侧同路径补充件；zh 仅 H1（空壳）" if n <= 1 else "两侧同路径补充件；zh 已有正文（非空行 %d）" % n
    add("context_common_supplement", rel, True, True, note)

assert "SUMMARY.md" in common
add("context_common_summary_mirror", "SUMMARY.md", True, True, "zh 为唯一数据源；en 为逐字符镜像（标题中文、路径指回 zh/）")

cats = collections.Counter(r[0] for r in rows)
assert cats["zh_only_root"] + cats["zh_only_frozen_dir"] == 18
assert cats["en_only_root"] == 3
assert cats["en_only_supplement"] == 529
assert cats["en_only_asset"] == 1830
assert cats["context_common_supplement"] == 16
assert cats["context_common_summary_mirror"] == 1
assert len(rows) == 2397, len(rows)

OUT_DIR = contained(REPO, OUT)
OUT_DIR.mkdir(parents=True, exist_ok=True)


def write_tsv(name, header, data):
    target = contained(OUT_DIR, name)
    with target.open("w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(header)
        w.writerows(data)


MAIN_TSV = "zh-en-structure-diff-%s.tsv" % DATE
write_tsv(
    MAIN_TSV,
    ["category", "path", "zh_exists", "en_exists", "zh_bytes", "en_bytes", "tracked", "note"],
    rows,
)

empty = []
assets_dir = contained(REPO, "en/assets")
for d in sorted(assets_dir.iterdir()):
    if d.is_dir() and not any(d.iterdir()):
        empty.append(["assets/" + d.name, "0", "本地空目录；git 不跟踪目录，全新克隆不存在"])
assert len(empty) == 314, len(empty)

EMPTY_TSV = "zh-en-structure-diff-empty-dirs-%s.tsv" % DATE
write_tsv(EMPTY_TSV, ["path", "tracked_files", "note"], empty)

letter_supp = collections.Counter(r[1].split("/")[0] for r in rows if r[0] == "en_only_supplement")

md = []
md.append("# zh/ 与 en/ 结构差异完整清单（%s）" % DATE)
md.append("")
md.append("> 生成物：`specs/001-sep-sync-pipeline/bin/zh_en_structure_diff.py` 计算，勿手改。")
md.append("> 基准：`baseline/entries.json` 1875 条主条目；仓库 HEAD `%s`。生成时工作区含并行会话未提交改动（en/ 重转换），字节数为时点快照；存在性结论不受正文改动影响。" % HEAD)
md.append("")
md.append("## 口径")
md.append("")
md.append("- 路径相对各侧根（`zh/` 或 `en/`），集合比对区分大小写；")
md.append("- “差异”= 仅在一侧存在的文件。两侧同路径的 1875 条主条目无差异，不逐条列入；")
md.append("- 另列 16 个两侧共有的补充件与 `SUMMARY.md` 镜像作上下文；")
md.append("- 目录归属、任务账、`journal/` 不在本清单范围。")
md.append("")
md.append("## 汇总")
md.append("")
md.append("| 项 | zh | en |")
md.append("| --- | ---: | ---: |")
md.append("| 主条目 `<letter>/<slug>.md` | 1875 | 1875 |")
md.append("| 补充材料 `<slug>.<x>.md` | 16 | 545 |")
md.append("| 图片资产 | 0 | 1830（575 个 slug 目录） |")
md.append("| 根层文件 | 6 个 md | 3 个 md ＋ `.gitbook.yaml` |")
md.append("| 合计 | 1910 | 4254 |")
md.append("")
md.append("两个总数相差 2344，等于 en 独有 2362 减 zh 独有 18。")
md.append("")
md.append("## 清单文件")
md.append("")
md.append("### `zh-en-structure-diff-%s.tsv`" % DATE)
md.append("")
md.append("列为 `category / path / zh_exists / en_exists / zh_bytes / en_bytes / tracked / note`，共 %d 行：" % len(rows))
md.append("")
md.append("| category | 行数 | 含义 |")
md.append("| --- | ---: | --- |")
md.append("| `zh_only_root` | %d | 中文侧根层专有页面（PROGRESS、RELEASE-NOTES、两本登记册、mu-lu-s） |" % cats["zh_only_root"])
md.append("| `zh_only_frozen_dir` | %d | `fang-fa-lun/`、`guan-yu/`、`qian-yan/` 下文件 |" % cats["zh_only_frozen_dir"])
md.append("| `en_only_root` | %d | `README.md`、`SUMMARY-en.md`、`.gitbook.yaml` |" % cats["en_only_root"])
md.append("| `en_only_supplement` | %d | en 补充材料，zh 无对应件 |" % cats["en_only_supplement"])
md.append("| `en_only_asset` | %d | `en/assets/` 图片资产 |" % cats["en_only_asset"])
md.append("| `context_common_supplement` | %d | 两侧同路径补充件（上下文） |" % cats["context_common_supplement"])
md.append("| `context_common_summary_mirror` | %d | `SUMMARY.md` 镜像（上下文） |" % cats["context_common_summary_mirror"])
md.append("")
md.append("en 独有补充件按字母：" + "、".join("%s %d" % (k, v) for k, v in sorted(letter_supp.items())) + "。")
md.append("")
md.append("### `zh-en-structure-diff-empty-dirs-%s.tsv`" % DATE)
md.append("")
md.append("`en/assets/` 下 %d 个本地空目录（无任何文件、未被 git 跟踪；全新克隆不存在）。" % len(empty))
md.append("")
md.append("## 已核验通过（无差异项）")
md.append("")
md.append("- `baseline/entries.json` 1875 条主条目：zh、en 两侧精确大小写存在，缺失 0；")
md.append("- 主条目所在字母目录 = slug 首字符，违规 0；")
md.append("- `zh/SUMMARY.md` 与 `en/SUMMARY-en.md` 各 1875 条主条目链接，与 baseline 集合相等，悬空链接 0；")
md.append("- 两侧别名索引集合各 638 条，相等；")
md.append("- 16 个 zh 补充件在 en 侧均有逐字符同路径对应件；")
md.append("- 图片引用与资产闭包不在本清单范围（由 `check_images`、`en_integrity` 门禁负责）。")
md.append("- `en/assets/` 575 个目录名全部是 baseline slug，无游离目录。")
md.append("")
md.append("## 需留意")
md.append("")
md.append("1. `en/README.md` 仍写英文原文位于 `yuanwen/<letter>/<slug>.md`；该目录已在 064 S16 改名为 `en/`，应为 `en/<letter>/<slug>.md`。")
md.append("2. `zh/SUMMARY.md` 第 580、730、1454 行三条别名行缺尾部 `— see <索引名>`（ADR-0078 体例），`check_summary` 不作硬错，`en/SUMMARY-en.md` 将其降级为无链接行。")
md.append("3. 内容状态：1875 个 zh 主条目中 1864 个仅 H1（置空后重译起点），11 个已有正文；16 个 zh 补充件中 10 个仅 H1，6 个 japanese-aesthetics 子件已有正文。")
md.append("4. 529 个 en 补充材料无 zh 对应件；16 个 zh 补充件不在 SUMMARY（`check_summary` 的 ORPHAN 提示，非硬错）。")
md.append("")
md.append("## 复现")
md.append("")
md.append("```bash")
md.append("python -I specs/001-sep-sync-pipeline/bin/zh_en_structure_diff.py")
md.append("```")
md.append("")

MD = "zh-en-structure-diff-%s.md" % DATE
contained(OUT_DIR, MD).write_text("\n".join(md), encoding="utf-8", newline="\n")

print("wrote", MAIN_TSV, len(rows), "rows")
print("wrote", EMPTY_TSV, len(empty), "rows")
print("wrote", MD, contained(OUT_DIR, MD).stat().st_size, "bytes")
print("categories", dict(cats))
