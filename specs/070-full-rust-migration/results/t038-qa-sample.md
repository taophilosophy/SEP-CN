# 070 T038：qa_sample 迁 Rust（2026-12-03）

- 范围：`tools/qa_sample.py` → `sep qa-sample <doc> [--min-ratio 0.1] [--min-segments 20]`。
- 实现：`sep-core/src/qa_sample.rs`；ISO 5060 人工抽样计划（T173／CP-S14-21；ADR-0095），只产计划不判定。

## 1 对拍

真实文档 `zh/a/action.md`：

| 字段 | Python | Rust | 相等 |
| ---- | ----: | ----: | ---- |
| slug | action | action | 是 |
| total | 539 | 539 | 是 |
| target | 54 | 54 | 是 |
| sections | 15 | 15 | 是 |
| selected | 54 条 | 54 条 | **逐项全等** |

选中项含 section／index／hash／preview 四字段；preview 为段首 40 字。

## 2 口径

- 段：`## ` 分节，连续非空行块；H1 跳过；首个 H2 前归“全文”。
- 目标量：`max(min_segments, ceil(段数 × min_ratio))`。
- 每层先取 `sha256(slug:段序号)` 最小段；不足目标量时按全库 hash 升序补齐；最终按段序号排序。
- 只读，不写盘；缺文件退出 2。

## 3 单元测试

`cargo test qa_sample` → **2 passed／0 failed**：H2/空行分段、分层最小段＋目标量补齐。

## 4 余项（T038）

`registry_azsort`／`mandatory_backfill`／`mech_audit`／`sync_guard` 等仍为 Python。
