# 070 T034：stage_of 迁 Rust（2026-12-02）

- 范围：`tools/stage_of.py` → `sep stage <slug>`／`sep stage --all`／`sep stage --node <id>`。
- 实现：`sep-core/src/stage_of.rs`；只读 `rules/naming.json`、`rules/pipeline.json`、`tasks/**/*.json`，不写盘。
- 事实源不变：阶段号是 `tasks.state` 的派生视图，本工具不做裁决。

## 1 全库对拍

| 字段 | Python `--all --json` | Rust `stage --all` | 相等 |
| ---- | ----: | ----: | ---- |
| total | 1873 | 1873 | 是 |
| by_stage | — | — | 是（整对象） |
| by_state | — | — | 是（整对象） |
| unmapped | — | — | 是（整数组） |

比较方式：两侧 JSON 解析后整对象相等（`py == rs` 为 True），不是仅计数。

## 2 单件与节点抽样

| 样本 | 比对字段 | 结果 |
| ---- | ---- | ---- |
| slug `action`／`habermas`／`logic-preference` | slug／state／stage／derived_from／name／label／next | 全等（`next` 空值：Python 文本 `—`，Rust JSON `null`） |
| node `tr-03`／`rv-09`／`sg-03` | node／stage／name／label／derived_from／next | 全等 |
| node `ex-01` | 无状态位且无有状态前驱分支 | 文案与 stage／next 全等；`current_stage` 空值同上 |

## 3 单元测试

`cargo test stage_of` → **7 passed／0 failed**：单件派生与 next、未知 slug、`--all` 计数、节点最近前驱、预留节点、未知节点、`next` 起始 1.3.1。

## 4 余项（T034）

`compare`／`detect_updates`／`task_ops`（已部分）／`journal_lib`／`journal_migrate`／`journal_view`／`repair_loop`／`replay_state`／`migrate_exec`／`progress` 仍未迁；T034 验收的 `task_plan` 决策逐条一致与二次序列化字节一致待在 `task_ops` 迁移时完成。
