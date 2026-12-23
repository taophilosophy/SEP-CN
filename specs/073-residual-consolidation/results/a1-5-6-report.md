# A1.5／A1.6 证据：锚点重建与域聚类

> **2026-12-18 复核整改**：`results/anchor-map.tsv`／`domain-draft.tsv` 曾被后续无关提交 `6c9a5153b` 覆盖（丢失 `Mīmāṃsā`、`Sittlichkeit` 两键、rebuild 3593→3591、rows 9244→9242）。已恢复 `628cce74a` 版本并与本报告数字对齐：anchor-map 9,168 数据行（valid 3,747／parsed 1,828／rebuild 3,593）＋anchor-none 76＝9,244；domain-draft 9,244 行（domained 8,940／undetermined 304）；新增 Rust 测试 `a_group_evidence.rs` 守护。

- 日期：2026-12-05
- 范围：无有效首现术语的 `en/` 全文反查；以主锚点赋初域
- 状态：完成（A1.5、A1.6）

## A1.5 锚点重建

命令：

```bash
./sep-core/target/debug/sep.exe termbase anchors --json
```

实现：`sep-core/src/termbase/analysis.rs`。`en/` 2,418 件（主件 1,873＋点号 545）逐件 token 化；变音符按 NFD 去组合符、casefold；多词按 token 序列匹配（弹性空白）；文件级计数，主文优先：

- 若主文文件 `<slug>` 有命中，主锚点取主文；
- 补充件 `<slug>.<base>` 只列副锚；
- 同频按字母路径序；
- 零命中不猜，入 `anchor-none.tsv`。

实测（2026-12-05）：

```text
total=9244  valid=3747  parsed=1828  rebuild_hit=3593  zero_hit=76  docs=2418
```

- `valid`：`firstOccurrence` 直接是有效 slug。
- `parsed`：`首现（slug）`、`slug 首译`、`首译（slug）` 等可剥壳形式。
- `rebuild_hit`：原 `语料回收…`／其他写法，经全文反查命中。
- `zero_hit`：76 条，入 `anchor-none.tsv`（77 行含表头）。

五条已知样本（文件级命中／总出现次数／主锚点）：

| 键 | 文件数 | 出现次数 | 主锚点 | 副锚示例 |
| ---- | ----: | ----: | ---- | ---- |
| inductive leap | 3 | 4 | learning-formal | learning-formal.supplement:1；statphys-statmech:1 |
| bad faith | 32 | 116 | sartre | authenticity:12；beauvoir:12；… |
| Dasein | 42 | 218 | heidegger | authenticity:15；nicolai-hartmann:15；… |
| pietas | 5 | 20 | erasmus | cardano:1；hermeneutics:1；… |
| psychological functionalism | 1 | 2 | dewey | — |

说明：`bad faith`／`Dasein` 的文件数高于 071 抽样中的 5 件，因为本实现扫全 `en/` 全文；071 的“5 件”是当时抽样口径，不是全库上限。五条样本均命中且主锚点与主题相符。

零命中 76 条以书名／转写／“文献补编（源文未见原词）”为主；不猜、不填。

## A1.6 域聚类

命令：

```bash
./sep-core/target/debug/sep.exe termbase domains --json
```

实现：解析 `zh/mu-lu-s.md` 的 5 个一级域与 36 个二级分区（##），按 `[题名](letter/slug.md)` 建 slug→分区索引；主锚点落在分区内则赋 `一级域.二级域`，否则记“未定”。不读 `mulu-map.json` 作域源。

实测：

```text
rows=9244  domained=8940  undetermined=304
```

- 304＝主锚点不在 mu-lu-s 分区 228＋零命中 76。
- 输出 `domain-draft.tsv` 列：key／target／main_anchor／anchor_title／level1／level2／subject_field／note；note 恒为“候选，不是结论”或“零命中”。

## 产物

- `results/anchor-map.tsv`、`results/anchor-none.tsv`
- `results/domain-draft.tsv`
- 单测：`classify_first_forms`、`term_tokens_fold_diacritics`、`main_slug_strips_base`（`cargo test --locked --lib termbase::analysis`，3 passed）
