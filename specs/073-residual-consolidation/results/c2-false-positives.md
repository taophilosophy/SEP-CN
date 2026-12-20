# 073-C2 G31 机检误报词表

> 历史快照：§1–§6 为 v1／v2 记录；现行口径（词表 v3、errors 判红、golden 同步）见 §7。

- 日期：2026-12-05
- 状态：完成（词表＋四器读取＋回归＋真实数据命中数）
- 依赖：A2.6（check_all 编排未完成；本卡只改四器读取与报告字段，不依赖 9→25 编排）

## 1 词表

- 路径：`tools/data/inspection-false-positives.json`
- `schema`：`inspection-false-positives/v1`；`version`：1；`updated`：2026-12-05
- 条目字段：`detector`（logic／register／measure／punct，支持 `*`）、`rule`（支持 `*`）、`scope`（`detail`／`line`／`any`）、`pattern`（Rust regex）、`reason`、`date`
- 初版 4 条，来自 064 E2E 复核 G31：logic 的 each／all／some；register 的“是＋以……”；measure 的 M-6 跨纪元范围；punct 的 P-13 页码 en dash（判例见 `specs/064-flow-spec-audit/results/e2e-findings.md` §三）

词表变更纪律：改 `version` 与 `updated`，条目留 `date`／`reason`；不得只写“已知误报”散记。

## 2 四器接线

| 程序 | 位置 | 行为 |
| ---- | ---- | ---- |
| 共用加载／匹配 | `sep-core/src/checks/false_positives.rs` | `List::load(root)`；`suppress(detector, rule, detail, line)`；词表缺失／坏正则显式进 `errors` |
| logic | `checks/logic.rs` | 候选生成后按 detector＋rule＋op/en/zh 文本过滤 |
| register | `checks/register.rs` | issues 生成后按 rule＋detail＋源行过滤 |
| measure | `checks/measure.rs` | `scan_text` 后按 rule＋detail＋源行过滤，`--init` 写盘前生效 |
| punct | `checks/punct.rs` | 同上，`--init` 写盘前生效 |

四器报告 `data.false_positive_list` 统一带：`version`／`updated`／`path`／`entries`／`rules`（逐条 detector／rule／scope／date／reason）／`suppressed`／`errors`。rv 记录引用 `version` 即对齐同一清单。

## 3 测试与真实数据

```text
cargo test -p sep-core --locked false_positives
running 3 tests ... test result: ok. 3 passed; 0 failed

cargo test -p sep-core --locked
test result: ok. 339 passed; 0 failed
```

真实数据实跑（词表 v1）：

| 程序 | 范围 | suppressed |
| ---- | ---- | ----: |
| logic | `zh/h/habermas.md` | 9 |
| register | `zh/h/habermas.md` | 6 |
| punct | `--all`（1,889 件） | 4 |
| measure | `--all`（1,889 件） | 0 |

measure 的 M-6 条目在全库当前无命中，条目保留为判例登记；不伪造命中。无词表反例：临时树删词表后 `version=0`、`suppressed=0`、`errors` 显式“词表缺失：tools/data/inspection-false-positives.json（本次不抑制）”。

## 4 验收对照

| 任务书验收 | 结果 |
| ---- | ---- |
| 四器共用词表 | 同一 JSON、同一加载器；detector 字段分派 |
| 回归用例绿 | 3 个单测（detail／line／缺表）＋全量 339 |
| `results/c2-*` 有词表版本与命中数 | 本文件；v1 命中数见 §3 |
| 不得只写“已知误报”散记 | 每条含 reason／date，版本化 |

## 5 复核修复（2026-12-05）

用户裁定两项，已落地：

1. **logic 收紧为 op 精确匹配**：词表 v2 的 logic 条目 pattern 改为 `^(each|all|some)$`，`logic.rs` 只把 `op` 字段传给过滤器，不再扫 en／zh 文本；habermas 抑制数仍为 9（op=all 7＋some 2），非目标算子不再有误伤面。
2. **rv 记录写入词表版本**：measure／punct／register 的 `state/axis/*.json` 内嵌 `false_positive_list`（version／updated／suppressed／rules）；logic 的逐句 jsonl 不嵌 meta，另写同目录 `<slug>.logic.false-positive.json`（schema `false-positive-ref/v1`）。实跑临时树确认四类 rv 文件均带版本，logic 旁文件 version=2、suppressed=9。

复核报告：`results/c-group-review-2026-12-05.md`。

## 6 留项

- 词表是人工裁定清单，不扩大自动豁免；新增条目须有判例依据，不能按“看起来像误报”批量加。
- A2.6 完成后，`check_all`／CI 的四器门是否把 `false_positive_list.errors` 升为红，留待 A2.6／A3.4 接线时定。

## 7 2026-12-19 复核整改

- **版本与历史**：§1–§6 的 v1／v2 记录为历史快照，不回写；当前词表为 v3（`version=3`、`updated=2026-12-17`），6 条：logic `L-3/4/5/6` op 精确 `^(each|all|some)$`、register `R-d` “是…以”、measure `M-6` 跨纪元范围、punct `P-13` 页码范围、measure `M-2` Stepanus／Bekker 页码行（如 `467c–8d`）、punct `P-13` ISBN／书号行（2026-12-17 补入后两条）。
- **当前实跑（v3，2026-12-19）**：以现有 `./sep-core/target/debug/sep.exe` 只读执行四条 `audit <detector> --all --json`（开工 HEAD `92ba94ace5983fdd43f4bb53388f0132964a546d`，当前 `--all` 范围 11 件）。`data.false_positive_list` 均为 version 3／updated 2026-12-17／entries 6／errors `[]`；suppressed：logic **78**、register **19**、measure **1**、punct **4**。证据：`results/c2-false-positives-v3-2026-12-19.json`。
- **errors 判红策略**：`false_positives::List` 新增 `error_diagnostics()`，加载错误统一映射为信封诊断 `E_FALSE_POSITIVES`；四器 `run` 在 `false_positive_list.errors` 非空时（词表缺失、非合法 JSON、缺 entries、条目缺 detector／rule／pattern、scope 非法、缺 reason／date、正则非法）一律返回 `EXIT_VIOLATION`（非零）并输出 errors，同时保留 `data.false_positive_list.errors` 原始信息；`errors=[]` 的正常数据退出码仍为 0。`check_all` 作业表不编入四器 audit，无额外门禁接线；`sep audit --axis`、任务轴门均消费退出码而随之判红，qchain 节点 rc=1 且 `--gate` 下计入 failed_nodes。加载器同时按文件头契约校验 reason／date：缺失或空白视为条目错误并跳过该条（不静默豁免）。
- **测试增强（本轮未运行 cargo，待统一构建执行）**：`false_positives.rs` 增 `*` detector／rule 通配、`scope=any`、detail／line 互斥边界、坏正则入 errors 且跳过、非法 scope、缺 reason／date 拒绝、缺词表不抑制且 errors 显式等用例；四器各增最小夹具词表抑制回归与缺表判红用例：logic 仅抑制 op=all／some（`No birds are all blue` 的 op=no 保留），register 抑制“是…以”并保留“然则”R-d，measure 抑制 `467c–8d` M-2 与跨纪元 M-6 并保留 `5km` M-2，punct 抑制页码 `pp. 12–34` 与 ISBN en dash 行并保留普通 `12-34` 范围。
- **golden 更新**：四案例 `tools/golden/cases/{logic,register,measure,punct}_audit/meta.json` 的 `dynamic_fields` 均清空（不再跳过 `false_positive_list`，版本一致进入断言）；四份 `expected.json` 的 `stdout_json.false_positive_list` 按当前二进制 `audit --all` 真实输出同步为 v3／6 条（logic／register／punct 原为 v2／4 条，measure 原已 v3／6 条仅校验一致；除 `false_positive_list` 外，expected 与实跑数据逐字段一致），JSON 合法性已校验，未运行 golden 记录器。
