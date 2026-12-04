# A5.7 证据：抽取扩源＋`from_supplement`＋任意 `<slug>.<base>` 锚点

- 日期：2026-12-05
- 范围：`term_harvest`／人名抽取输入扩为原子全量；波次 TSV `from_supplement`；首现锚点泛化
- 状态：完成（A5.7）

## 抽取扩源

- `sep termbase harvest` 遍历 `en/` 全量，含点号次级页；2026-12-05 实测 `files_processed=2420`、`supplement_files=545`。
- 缓存键保留文件级身份：`<letter>.<slug>.<base>.json`（例：`a.abduction.peirce.json`、`g.goedel-incompleteness.sup1.json`）。
- 全库 parity：2,420/2,420 文件 counts／forms／types 深度相等（见 `a2-7-report.md`）。

## 波次 TSV `from_supplement`

- A1.8 生成的 27 个 TSV 已含第九列 `from_supplement`；骨架阶段为 0，由各波抽取回填。
- I 组每波按 `en/<letter>/<slug>.md` 与 `<slug>.<base>.md` 的并集抽取，补充件命中的候选记入该列；主文候选优先。

## 任意 `<slug>.<base>` 锚点

- `sep-core/src/checks/terms.rs`：`SUPPLEMENT_RE` 由 `^(.+)\.supplement$` 泛化为 `^([a-z0-9][a-z0-9-]*)\.([A-Za-z0-9][A-Za-z0-9_.-]*)$`。
- `first_exists()` 检查 `html/<slug>/<base>.html`；legacy `supplement.html` 保留兼容。
- 单测 `supplement_anchor_accepts_any_base`：`abduction.peirce`、`goedel.incompleteness-hilbert`、`logic-preference.figdesc`、legacy 均通过；纯 slug 不误判。
- `sep check terms` 全量：`dangling=0`、硬错误 0；点号首现不再悬空。

## 主文与 supplement 并见

- A1.5 锚点重建按文件级计数：主文 `<slug>` 有命中时主锚点取主文；补充件 `<slug>.<base>` 只列副锚（例：`inductive leap` 主锚点 `learning-formal`，副锚 `learning-formal.supplement:1`）。
- 不改变既有终态：锚点重建只产报告（`anchor-map.tsv`／`anchor-none.tsv`），不写 TBX／池／正文。

## 备注

- `from_supplement` 的逐波回填属 I 组执行面；本任务保证列与抽取源已就绪。
- 人名抽取复用同一 `en/` 输入；点号件中的人名序列随缓存一并可用。
