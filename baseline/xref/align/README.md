# baseline/xref/align — 段落级 0 信任对齐数据

> 归属：`specs/083-multilingual-xref-archive/spec.md` §11；083 为 073 子任务（073 任务书 §13）。
> 原则：英语底本 `en/` 是唯一正确性依据；中文译本只是待核对象。所有映射均为**启发式自动生成，须人工复核**，不得直接据此改 `zh/`。

## 文件

| 文件 | schema | 一行含义 |
| ---- | ---- | ---- |
| `align.jsonl` | `sep-cn-xref-align/1` | 一个「中文段落 ↔ 一段英文段落跨度」的对齐记录 |
| `quality.jsonl` | `sep-cn-xref-quality/1` | 一个质量问题标记（漏译／衍文／未译长串／段数不符／整节缺失） |
| `lex.jsonl` | `sep-cn-xref-lex/1` | 从中文译本抽取的术语／人名／目录条目候选 |

## align 字段

`item_id`（083 条目 id）、`slug`、`p_id`（`<slug>#s<节>.p<段>`）、`en_path`、`en_line`、`en_heading`、`en_span`（该中文段覆盖的英文段数）、`en_sha256`、`en_chars`、`zh_path`、`zh_heading`、`zh_sha256`、`zh_chars`、`len_ratio`（zh_chars/en_chars）、`mapping`（`one-to-one`｜`merged`）、`confidence`（`high` 0.15–1.2｜`low`）、`review`（`ok`｜`needs_human`）、`notes`。

## quality 字段

`item_id`、`p_id`、`severity`（🔴 硬伤｜🟡 待核｜⚪ 提示）、`type`（`omission`｜`section-missing`｜`section-extra`｜`possible-omission`｜`possible-addition`｜`untranslated-run`｜`paragraph-count`）、`evidence`、`suggestion`、`status`（`open`｜`confirmed`｜`rejected`）。

## lex 字段

`item_id`、`kind`（`term`｜`person`｜`toc`）、`zh`、`en_candidate`、`source`（`gloss`＝「中文（English）」括注｜`latin-run`｜`zh-toc`）、`context`、`conflict_tbx`（`unchecked`｜`na`｜`conflict`｜`consistent`）、`status`。

## 使用规则

1. 先读 `quality.jsonl` 的 🔴 项；🟡 需对照 `en/` 原文逐段核实，不得凭比例判罪。
2. `align.jsonl` 的 `confidence=low` 一律人工复核；中文常合并英文多段，`mapping=merged` 属常态而非错误。
3. `lex.jsonl` 只作术语／人名候选；与 `baseline/termbase/terms.tbx`、`persons.tbx` 的冲突须交由 073 队列裁定，不手改 `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`。
4. 任何结论不得回写 `zh/`；仅作校对线索与 073 输入。
