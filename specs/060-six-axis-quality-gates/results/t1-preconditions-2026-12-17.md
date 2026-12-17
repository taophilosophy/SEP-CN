# T1 前置条件复核（2026-12-17）

> 依 `specs/060-six-axis-quality-gates/trial.md` §4 逐项复核；用户 2026-12-17 批准 G4／G5／G6 与 T-18 最佳方案（LLM 初标＋人核路线）。

| 前置 | 落地 | 凭据 |
| ---- | ---- | ---- |
| G4 q1 自动对齐 | `sep audit cite --init` 新增 `anchor_candidates`：按“标题序＋节内段序”将中文引文段对齐到 `en/<letter>/<slug>.md`，预填 `en/…#Lnn`（仅两侧标题数相等时）；锚点正确性仍由人审（C-6 不降档） | `sep-core/src/checks/cite.rs`；单测 `anchor_prefilled_by_paragraph_layout`；`q1-cite.md` C-6 |
| G5 q5 误报排除 | M-4 上标候选只对单位底（小写单位符号／已知误写单位）生效，AC2／A2／fig2 等代号不判；共用误报表增加 Stepanus／Bekker 页码行掩码（如 467c–8d）；trial 三例（1920s／No. 5／2nd）已为现规则跳过（单测） | `sep-core/src/checks/measure.rs`；`tools/data/inspection-false-positives.json` v3；单测 `m4_unit_only_not_codes`／`trial_g5_false_positives_skipped` |
| G6 q6 P-13 豁免 | 共用误报表补 ISBN／书号行掩码（页码范围已有）； | `inspection-false-positives.json` v3；`q6-punct.md` §4 |
| 语域样章 | `baseline/register-baseline.md` 2026-12-01 用户裁定入库（T-17 done） | T-17 |
| 逻辑骨架金样本 | 抽自已审逻辑承载骨架（1,721 条，`verdict=equivalent`、`reviewer=trae-main`，11 件）中的 100 句，落 `baseline/logic-baseline.jsonl`（逐 slug：action 18／habermas 14／imprecise-probabilities 14／newton-principia 14／digital-art 9／logic-preference 7／axiom-choice 6／logic-dynamic 6／environmental-aesthetics 5／japanese-aesthetics 4／kokugaku-school 3）；扩至 500 待续 | 本文件；T-18 |

## 误报率与启用（2026-12-17）

* q5：修正前 state 裁定 52 条中 44 条 `false-positive`（84.6%，多为 M-4 代号误报）；修正后 `sep audit measure --all` 11 件 0 命中（M-4 只判单位底，M-6 排除页码与参考文献）。
* q6：`sep audit punct --all` 11 件 215 条（共域误报抑制 4 条）；state 已裁定 219 条中 11 条 `false-positive`（≈5.0% ≤ 30%）。
* T1 启用：rv-03–rv-08 六节点 `gate_owner=true`、六器 `criteria_carrier` level=`hard`；`sep check stages` S5 绿；T-19 转 done。
