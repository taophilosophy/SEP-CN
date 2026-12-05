# 073-C2 G31 机检误报词表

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
