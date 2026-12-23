# T012 EP-06 PE 工时度量：字段、台账与缺口（070-1）

- 日期：2026-12-01
- 范围：定义“错误类型×方向”字段与计时台账；判断是否有真实工时数据
- 结论：**台账 schema 已建；无真实工时记录，pe_hours／cycle_cost 继续留 null**
- **后续（2026-12-04）**：用户决定注销 EP-06，不再执行；schema 与缺口记录保留作历史追溯，`rules/metrics-baseline.json` 已同步注销。

## 1 字段

schema：`results/t012-pe-ledger.schema.json`（`sep-cn-t012-pe-ledger/1`）。每条记录一段／一次动作：

| 字段 | 取值 | 说明 |
| ---- | ---- | ---- |
| entry_slug | 词条 slug | 与 tasks／journal 对齐 |
| direction | `en→zh` | 本项目固定方向；不得省略 |
| phase | tr-02／tr-03／tr-04／rv-01／rv-02／rv-09／q1–q6／sg-01–sg-03 | 工时发生的节点 |
| error_category | 评分卡七类 | 术语／准确性／语言规范／风格／地区惯例／受众／设计 |
| severity | Critical／Major／Minor | 与评分卡一致 |
| segment_id | 段号或 H2 抽样段 | 可回溯到正文 |
| started_at／ended_at | ISO 8601 | 实际起止 |
| minutes | ≥0 | 由起止计算或手工计时；不用编辑距离推算 |
| actor | 会话名／人名 | 单审／同人如实记录 |
| action | translate／post-edit／review／rework | 初译／译后编辑／审校／返工 |
| evidence | 路径 | 任务 evidence、journal 或计时表 |

## 2 计时口径

1. 一段一记录；同一段发生多次动作（初译→返工）分别记录，不合并。
2. `minutes` 取实际计时；编辑距离、改动字符数只可作辅助字段，**不得**换算成“省力”结论。
3. 错误类型取该段被定性的主类；一困难以归类时记主类并在 `note` 写次类，不新增第八类。
4. 同人／同源按 ADR-0103 如实写 `actor`，不伪装独立。
5. 台账只追加；修正用新记录＋`note`，不改旧行。

## 3 缺口记录

| 指标 | 现值 | 原因 |
| ---- | ---- | ---- |
| pe_hours | null | 11 件 pilot 的 P3/P4/P5/P6 未按错误类型×方向计时；只有评分卡问题单，无起止时间 |
| cycle_cost | null | 同上；无逐件总工时 |
| 分层基线 | 未建立 | 无真实工时，不得用字数／编辑距离推算 |

`rules/metrics-baseline.json` 的 limitations 已补记“台账 schema 已定义、仍无实际记录”；基线值继续为 null。

## 4 何时可出基线

- 至少 3 件、≥20 条有效记录，覆盖至少 3 个节点与 2 类错误；
- 按 `minutes / 千字` 与 `minutes / 件` 两个口径统计，按错误类型分层；
- 先测后定阈值，不预设 KPI；样本不足时只登记缺口。

## 5 验收对照

| 验收项 | 结果 |
| ---- | ---- |
| 字段与方向定义 | §1；schema 文件 |
| 计时台账 | schema 已建；无伪造记录 |
| 分层基线或缺口记录 | §3 缺口记录 |
| 无“编辑距离＝省力”表述 | 全文遵守 |
