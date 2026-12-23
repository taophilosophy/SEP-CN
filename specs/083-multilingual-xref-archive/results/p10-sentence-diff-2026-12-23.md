# P10 句子级差异与校对排除范围（2026-12-23 23:40）

> 对应 §13.3（原文标准化与句子级差异）、Q12（全部条目做差异，不抽样）、§13.4 验收。产物 `baseline/xref/diff/items/<slug>.jsonl`＋`diff/manifest.jsonl` 与 `baseline/xref/align/scope.jsonl`。

## 1 交付统计

| 项 | 数值 |
| --- | --- |
| 可比条目 | **254／257**（3 条无法比对，见 §4） |
| 句对总数 | **164,492** |
| `same` | 86,132（52.4%） |
| `changed` | **24,026**（14.6%） |
| `only-src` | 15,865（9.6%，译本所据版次有、当前 `en/` 无） |
| `only-en` | 38,469（23.4%，当前 `en/` 新增） |
| 校对排除段 | **501 段／31 条**，覆盖 1,631 个 `changed` 句 |
| 差异句未能落到中文段 | 49 句（5 条），已计数不隐藏 |

## 2 口径（可复算）

- **句切分**：英文按 `[.!?]` 切分，保护缩写（Mr./Dr./etc./e.g./i.e./et al./pp. 等 45 项）、姓名缩写、小数、省略号；不足 8 字符或纯数字／标点句丢弃。
- **比较对象**：`src/<edition>/<slug>.jsonl`（译本所据版次，`role=body`）与 `en/<letter>/<slug>.md`（当前底本）。两侧均剔除：References／Bibliography／Further Reading／Other Internet Resources／Academic Tools／Related Entries，以及 `en/` 转换注记「原文参考文献已转为脚注引用」。
- **对齐**：句列上跑 `difflib.SequenceMatcher`；`replace` 段按序配对，相似度 ≥ 0.92 判 `same`，否则 `changed`；`delete`→`only-src`，`insert`→`only-en`。文本归一化去 markdown 链接语法、脚注标记、强调符与弯引号。
- **排除范围**：`changed` 句按 `en_line` 定位到当前底本段落，再经 `align.jsonl` 的 `en_line/en_span` 映射到中文 `p_id`；整段标 `proofread_scope=excluded`，`reason=edition-mismatch`，`granularity=paragraph`。
- **保守性**：段落级排除比句级更严——同段只要有一句差异，整段退出以 `en/` 为底本的校对；宁可少校，不拿错版次比对。

## 3 样例（justice，Winter 2023 → 2026 底本）

| verdict | sim | src（译本所据） | en（当前底本） |
| --- | --- | --- | --- |
| changed | 0.38 | Although justice is centrally a matter of how individuals are treated… | That justice is ultimately a matter of meeting the claims of individua… |
| changed | 0.76 | It requires that where two cases are relevantly alike, they should be… | （同句改写，措辞调整） |

## 4 缺口（显式登记，不静默跳过）

| 条目 | 原因 | 处置 |
| --- | --- | --- |
| `pt-sif-ufpel-15454063__scientific-explanation` | `en/` 无对应文件（当前底本无此词条路径） | 待核词条是否更名／下架；暂不比对 |
| `pt-sif-ufpel-15616889__sin-christian` | `src/` 无文件（manifest 无 edition／path） | 待定版次后补抓 |
| `pt-sif-ufpel-15616939__concepts-god` | 同上，且 `en/` 亦无 | 待核词条状态 |
| 49 句 `changed` | 中文译本缺对应段落，或落在对齐粗粒度行 | 计入 `unmapped`，不生成假排除 |

## 5 已知限制

1. **版次跨度大**：葡文多为 2008–2021 版次，当前 `en/` 为 2024–2026，`only-en` 占 23.4% 属正常版次增补，不是漏译。
2. **对齐粗粒度**：84 行／24 条的块级对齐（见 `align/coarse-rows.tsv`）会放大段落级排除范围；这些条目的 `scope` 只能当区间用。
3. **`scope` 只覆盖中文 35 条**：葡文／日文无中文译文，不存在“以 `en/` 为底本的中文校对”，故不生成排除项。

## 5.1 存储形态（rev 15）

原单体 `diff/sentence-diff.jsonl` 为 88.31 MB（超 GitHub 50 MB 建议上限）。按用户指令改为**按文章分片**：`diff/items/<slug>.jsonl` 共 **245 片**，同篇文章的多语种／多版次合入一片（9 片为多条目）；单片最大 1.5 MB（`epistemology.jsonl`）。索引 `diff/manifest.jsonl` 记录每片的条目、版次、句数、字节与 SHA-256，可逐片校验。删除单体后 `scope` 复算结果不变（501 段／1,576 句）。

## 6 验收对照（§13.4）

- `src/` 结构化文件＋manifest：253 个文件／257 条记录，2 条空记录与 2 条缺件已在 §4 登记；
- `diff/items/`（245 分片）覆盖 254／257，缺口 3 条显式登记；
- `scope.jsonl` 可由分片复算（`en_line` → `align` 映射）；
- `sep check xref`：0 违规（含 `aesthetic-judgment` 重建后的 `norm_sha256` 复核）。
