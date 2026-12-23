# 070 T034：replay_state 迁 Rust（2026-12-02）

- 范围：`tools/replay_state.py` → `sep journal replay`（诊断器，不是门禁）。
- 实现：`sep-core/src/replay_state.rs`；复用 `journal::Registry` 与 `journal::read_events`。

## 1 全库对拍

| 项 | Python `replay_state.py --json` | Rust `sep journal replay` | 相等 |
| ---- | ----: | ----: | ---- |
| total | 1873 | 1873 | 是 |
| classes | — | — | 是（整对象） |
| rows | 1873 | 1873 | 是（按 slug 逐行 0 差异） |

逐行比对字段：`slug`／`state`／`replay`／`class`／`last`（末 3 条依据）。1873 行全部相等，不是抽样。

## 2 判定口径

- `pass`：节点名经 naming.json 归一到 identifier，再取 `identifier → state`。
- `rework`：`from_node` 可归一则回到该节点状态，否则 `pending`。
- `import`：`state_at_import` 优先，否则 `basis=state:<s>`；经 `state_aliases` 归一。
- 分类：`match`／`no-journal-evidence`／`done-not-evented`／`terminal-vs-node`／`unknown-state`／`state-behind-journal`／`state-ahead-of-journal`。
- 退出码恒 0（诊断器）；仅 `tasks/` 缺失返回 2。

## 3 单元测试

`cargo test replay_state` → **5 passed／0 failed**：pass 匹配、reopen 回 pending、import 旧状态名归一、缺 tasks 输入缺失、分类边界（done／behind／ahead／无证据）。

## 4 余项（T034）

`compare`／`detect_updates`／`task_ops`／`journal_migrate`／`repair_loop`／`migrate_exec`／`progress`。
