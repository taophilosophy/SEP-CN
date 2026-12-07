# zh/ 与 en/ 结构差异完整清单（2026-12-07）

> 生成物：`specs/001-sep-sync-pipeline/bin/zh_en_structure_diff.py` 计算，勿手改。
> 基准：`baseline/entries.json` 1875 条主条目；仓库 HEAD `88b7e8392`。生成时工作区含并行会话未提交改动（en/ 重转换），字节数为时点快照；存在性结论不受正文改动影响。

## 口径

- 路径相对各侧根（`zh/` 或 `en/`），集合比对区分大小写；
- “差异”= 仅在一侧存在的文件。两侧同路径的 1875 条主条目无差异，不逐条列入；
- 另列 16 个两侧共有的补充件与 `SUMMARY.md` 镜像作上下文；
- 目录归属、任务账、`journal/` 不在本清单范围。

## 汇总

| 项 | zh | en |
| --- | ---: | ---: |
| 主条目 `<letter>/<slug>.md` | 1875 | 1875 |
| 补充材料 `<slug>.<x>.md` | 16 | 545 |
| 图片资产 | 0 | 1830（575 个 slug 目录） |
| 根层文件 | 6 个 md | 3 个 md ＋ `.gitbook.yaml` |
| 合计 | 1910 | 4254 |

两个总数相差 2344，等于 en 独有 2362 减 zh 独有 18。

## 清单文件

### `zh-en-structure-diff-2026-12-07.tsv`

列为 `category / path / zh_exists / en_exists / zh_bytes / en_bytes / tracked / note`，共 2397 行：

| category | 行数 | 含义 |
| --- | ---: | --- |
| `zh_only_root` | 5 | 中文侧根层专有页面（PROGRESS、RELEASE-NOTES、两本登记册、mu-lu-s） |
| `zh_only_frozen_dir` | 13 | `fang-fa-lun/`、`guan-yu/`、`qian-yan/` 下文件 |
| `en_only_root` | 3 | `README.md`、`SUMMARY-en.md`、`.gitbook.yaml` |
| `en_only_supplement` | 529 | en 补充材料，zh 无对应件 |
| `en_only_asset` | 1830 | `en/assets/` 图片资产 |
| `context_common_supplement` | 16 | 两侧同路径补充件（上下文） |
| `context_common_summary_mirror` | 1 | `SUMMARY.md` 镜像（上下文） |

en 独有补充件按字母：a 62、b 14、c 69、d 23、e 26、f 39、g 11、h 4、i 24、j 9、k 14、l 59、m 19、n 16、o 3、p 52、q 2、r 20、s 40、t 20、v 2、w 1。

### `zh-en-structure-diff-empty-dirs-2026-12-07.tsv`

`en/assets/` 下 314 个本地空目录（无任何文件、未被 git 跟踪；全新克隆不存在）。

## 已核验通过（无差异项）

- `baseline/entries.json` 1875 条主条目：zh、en 两侧精确大小写存在，缺失 0；
- 主条目所在字母目录 = slug 首字符，违规 0；
- `zh/SUMMARY.md` 与 `en/SUMMARY-en.md` 各 1875 条主条目链接，与 baseline 集合相等，悬空链接 0；
- 两侧别名索引集合各 638 条，相等；
- 16 个 zh 补充件在 en 侧均有逐字符同路径对应件；
- 图片引用与资产闭包不在本清单范围（由 `check_images`、`en_integrity` 门禁负责）。
- `en/assets/` 575 个目录名全部是 baseline slug，无游离目录。

## 需留意

1. `en/README.md` 仍写英文原文位于 `yuanwen/<letter>/<slug>.md`；该目录已在 064 S16 改名为 `en/`，应为 `en/<letter>/<slug>.md`。
2. `zh/SUMMARY.md` 第 580、730、1454 行三条别名行缺尾部 `— see <索引名>`（ADR-0078 体例），`check_summary` 不作硬错，`en/SUMMARY-en.md` 将其降级为无链接行。
3. 内容状态：1875 个 zh 主条目中 1864 个仅 H1（置空后重译起点），11 个已有正文；16 个 zh 补充件中 10 个仅 H1，6 个 japanese-aesthetics 子件已有正文。
4. 529 个 en 补充材料无 zh 对应件；16 个 zh 补充件不在 SUMMARY（`check_summary` 的 ORPHAN 提示，非硬错）。

## 复现

```bash
python -I specs/001-sep-sync-pipeline/bin/zh_en_structure_diff.py
```
