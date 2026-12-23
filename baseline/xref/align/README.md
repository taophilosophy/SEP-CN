# baseline/xref/align — 段落级 0 信任对齐数据

> 归属：`specs/083-multilingual-xref-archive/spec.md` §11；083 为 073 子任务（073 任务书 §13）。
> 原则：英语底本 `en/` 是唯一正确性依据；中文译本只是待核对象。所有映射均为**启发式自动生成，须人工复核**，不得直接据此改 `zh/`。

## 文件

| 文件 | schema | 一行含义 |
| ---- | ---- | ---- |
| `align.jsonl` | `sep-cn-xref-align/1` | 一个「中文段落 ↔ 一段英文段落跨度」的对齐记录 |
| `quality.jsonl` | `sep-cn-xref-quality/1` | 一个结构／比例异常标记（不含正确性结论） |
| `quality-review.jsonl` | `sep-cn-xref-quality-review/1` | 对每条 quality 的复核结论与依据（独立存放，不改原标记） |
| `lex.jsonl` | `sep-cn-xref-lex/1` | 从中文译本抽取的术语／人名／目录候选 |
| `lex-tbx.jsonl` | `sep-cn-xref-lex-tbx/1` | lex 逐条与 `terms.tbx`／`persons.tbx` 比对结果 |

## align 字段

`item_id`、`slug`、`p_id`、`en_path`、`en_line`、`en_heading`、`en_span`、`en_sha256`、`en_chars`、`zh_path`、`zh_heading`、`zh_sha256`、`zh_chars`、`len_ratio`（zh_chars/en_chars）、`mapping`（`dp-1:1`｜`merged`｜`heading`｜`unaligned`｜`front-matter`）、`confidence`（`high`｜`low`）、`review`、`notes`。

- `p_id` 形如 `<slug>#s<节号>.p<段号>`；译本无编号节标题时为 `<slug>#d.p<段号>`；前置元信息为 `<slug>#front.p<段号>`。
- `mapping=dp-1:1`：节内 DP 单调对齐的一段对一段；`merged` 为中文一段覆盖英文多段。
- `mapping=heading`（`role=heading`）：中文节标题段（含单独成段的编号行），**不参与逐句对齐**，故不计入 `unaligned`。
- `mapping=unaligned`：DP 未配对，且非本节标题——须人工判是漏译、衍文还是结构错位；宁可显式标出，不伪造配对。
- `mapping=front-matter`：刊载说明、译者行、「首次发表于」行、目录行等元信息，`en_chars=0`，**不参与正文对齐与漏译判定**。
- `len_ratio` 仅作提示；中文压缩、合段、未译文献节都会使其偏低，**不得据此判漏译**。

## quality 字段

`item_id`、`p_id`、`severity`（🟡 待核｜⚪ 提示；本轮不再自动发 🔴）、`type`：

| type | 含义 |
| ---- | ---- |
| `ratio-low` | 中文段显著短于英文跨度（en≥200 且 zh<25 且 ratio<0.08） |
| `ratio-high` | 中文段显著长于英文跨度（ratio>1.15 且 en≥120） |
| `section-unmatched` | 英文节在中文无对应 |
| `section-extra` | 中文节在英文无对应（含列表项误判为标题） |
| `paragraph-count` | 节内段数差异显著 |
| `no-zh-headings` | 译本无编号节标题，只能全文段序对齐 |
| `references-not-translated` | 工具／文献／相关条目节未译 |
| `untranslated-run` | 中文段内出现 ≥25 字母的连续拉丁串 |
| `coverage-partial` | 条目中文字符比 <0.12，疑似选译 |

## quality-review 字段

`verdict`：`mapping-merged`｜`mapping-short-para`｜`accepted-omission`｜`confirmed-structure`｜`needs-human-omission`｜`needs-human-addition`｜`needs-human-section`｜`needs-human-coverage`｜`needs-human-latin`；`basis` 为该条的判定依据（可逐条复算），`reviewer=auto-2026-12-23`，`status=reviewed`。

## lex 字段

`kind`（`term`｜`person`｜`toc`）、`zh`、`zh_quality`（`clean`｜`weak`——括注前为长句／否定短语时标 weak，**不参与冲突判定**）、`en_candidate`、`source`（`gloss`｜`latin-run`｜`zh-toc`｜`zh-toc-front`）、`context`、`conflict_tbx`。

## lex-tbx 字段

`tbx_key`、`tbx_zh`（TBX 译名，含「亦作」「或译」别名与「；」多值）、`verdict`：

| verdict | 含义 |
| ---- | ---- |
| `tbx-absent` | 两表无此 key（新候选） |
| `tbx-consistent` | 与 TBX 译名一致（含别名） |
| `tbx-conflict-high` | 译法冲突，切片可靠——交 073 裁定 |
| `tbx-conflict-low` | 译法冲突，切片不可靠——仅供参考 |
| `lex-no-zh` | TBX 有译名，候选无中文 |
| `tbx-no-zh` | TBX 条目无中文译名（如「无通行汉名」） |

## 使用规则

1. 先读 `quality.jsonl` 与 `quality-review.jsonl`；只有 `needs-human-*` 才进人工复判队列，`mapping-*`／`accepted-omission`／`confirmed-structure` 不必重复劳动。
2. 交叉校对一律以 `en_sha256` 定位原文段，不凭 `p_id` 直接断言。
3. `lex-tbx.jsonl` 只提供证据；两表写入权在 073 写队列，083 不写 TBX、不改 `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`。
4. 任何结论不得回写 `zh/`；仅作校对线索与 073 输入。
