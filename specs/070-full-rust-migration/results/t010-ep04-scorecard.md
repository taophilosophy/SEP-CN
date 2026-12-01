# T010 EP-04 评分卡与单评校准（070-1）

- 日期：2026-12-01
- 依据：ISO 5060:2024；MQM 2.0；ADR-0103（双审豁免）；`rules/qa-scorecard.json`；`rules/evaluator-registry.json`
- 范围：EP-04 选型、评分卡版本化、抽样方案、单评校准记录、SQC 候选评估
- 不改：`html/`、`en/`、`zh/`；不伪造第二评估者或一致性数据

## 1 MQM 2.0 选型

**选定：Linear Calibrated（线性校准）。不选：Multi-Range（非线性／Non-Linear）。**

理由：

1. 本项目评价单位是 H2 抽样段（每段约数百至两千字），落在 MQM 2.0 的 medium 样本范围；Linear Calibrated 正是该范围的发布模型。
2. Multi-Range 需要多点容忍度校准（多个样本量的可接受错误数）才能拟合非线性曲线；当前没有利益相关方的多点校准数据，采用会制造虚假精度。
3. 现有评分卡公式、阈值（出版 90）与 11 件 pilot 首算可直接映射到 Linear Calibrated 的参数（PT=90、APP=10、参考单位 1000 字）；换模型会破坏与既有 pilot 分数的可比性。
4. 机器判据、七维类别、严重度权重不变；只把“计分模型”与“校准状态”写清。

参考：MQM Council《The MQM Scoring Models》（Linear Calibrated 与 Non-Linear 的分工）<https://www.themqm.org/mqm-pillars/the-mqm-scoring-models/>；Lommel 等《The Multi-Range Theory of Translation Quality Measurement》（三档样本与 SQC）<https://arxiv.org/html/2405.16969>。

## 2 评分卡版本化

- `rules/qa-scorecard.json` version：`2026-11-28` → **`2026-12-01`**。
- 新增字段：`model`（MQM 2.0 Linear Calibrated）、`model_decision`（选型与理由）、`calibration`（方法／状态／PT／APP／样本／局限）、`calibration_formula`。
- 公式：`score = PT + (1 - normed_penalty / APP) * (100 - PT)`；当 PT=90、APP=10 时等价于原 `100 - normed_penalty`。`tools/check_qa_scorecard.py::score()` 已按参数计算，并保留旧参数下的等价性。
- 阈值：出版 `min_score=90`、Critical=0；服务 `min_score=80`、Critical=0。**阈值是预设，不是利益相关方校准结果**，`calibration.status=preset_uncalibrated`。

## 3 抽样方案

沿用既有 H2 方案，不另造：

- 机检全量；人工按 H2 分层，每层至少 1 段；总量 ≥ max(20 段, 10%)。
- 抽取序 `sha256(slug + 段序号)` 升序取前 n，可复算；不靠人工挑段。
- 任一样本出现 Critical 即转全量复核。
- 评分单位与样本单位一致：按抽样段计分，不把整件字数当分母。

## 4 单评校准记录

按 ADR-0103，采用单评；不设第二评估者，不计算一致率，不称“统计一致性”。

| 项 | 记录 |
| ---- | ---- |
| 方法 | 单评：一位评估者按 `rules/qa-scorecard.json` 对 11 件 pilot 的 sg-01／sg-02 问题单计分 |
| 样本 | 11 件 pilot；`specs/064-flow-spec-audit/results/pilot/score-*.json`；复算合计 214,140 字 |
| 分数区间 | 96.63–100.00；均值 98.74；中位数 98.56 |
| 错误分布 | 45 Minor／0 Major／0 Critical；全部为语言规范类 Minor |
| 评估者 | `deepseek-sg02`；与初译同底层模型，`disclosure` 已逐件记录 |
| 局限 | 单评；无第二评估者；无一致率；PT／APP 为预设，不是校准结果；分数不可外推为全库分布 |
| 结论 | 评分卡可用于试点首算；**不得**表述为“校准通过”“独立双评”“统计一致性” |

复算口径：11 件 score 文件合计 214,140 字，`rules/metrics-baseline.json` 记 214,213 字（差 73 字，0.03%）；本任务不改指标基线，差异留待指标线复算。

## 5 SQC 候选评估

- MQM 2.0 的 Statistical Quality Control 适用于极小样本（约 <300 词，低至单句）；本项目人工样本 ≥20 段，按段计分，不属于 SQC 适用区间。
- 结论：**暂不采用 SQC**；保留为句级／单段快速抽检的未来候选，需先有句级金样本与重复测量数据。
- 不把 SQC 的“小样本区间”用于整件评分；不以 SQC 名义降低抽样量。

## 6 验收对照

| 验收项 | 结果 | 证据 |
| ---- | ---- | ---- |
| MQM 2.0 二选一并记录理由 | 选 Linear Calibrated，理由见 §1 | 本文件 §1 |
| 评分卡版本化 | version 2026-12-01，字段与公式入卡 | `rules/qa-scorecard.json` |
| 抽样方案 | H2／≥20 段／≥10%／sha256／Critical 全量 | `rules/qa-scorecard.json` sampling；本文件 §3 |
| 单评校准记录 | 方法／样本／局限／披露齐全 | 本文件 §4；`score-*.json` |
| SQC 候选评估 | 暂不采用，理由记录 | 本文件 §5 |
| 不称“统计一致性” | 该词仅出现于否定语境（§4“不计算一致率，不称统计一致性”、§6 结论“不得表述为…统计一致性”）；全文无“通过统计一致性／独立双评一致”之正向表述 | 本文件 §4／§6 |
