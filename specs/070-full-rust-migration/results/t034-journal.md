# 070 T034：journal 原语与 journal_view 迁 Rust（2026-12-02）

- 范围：`tools/journal_lib.py` 的读/只追加/step→event 原语 → `sep-core/src/journal.rs`；`tools/journal_view.py` → `sep journal view`。
- 事实源不变：journal 是事件事实，tasks.state 是视图；本刀不改状态机（task_ops 仍 Python）。

## 1 journal 原语

| Python | Rust | 语义 |
| ---- | ---- | ---- |
| `read_events(slug)` | `journal::read_events` | 逐行解析 NDJSON；无文件空列表；坏行报错 |
| `append_event(slug, event)` | `journal::append_event` | `O_APPEND` 只追加；`seq` 自动 `max+1`；写后读回校验 |
| `step_to_event(...)` | `journal::step_to_event` | pass／revert-state／reopen／rework；非节点动作返回 None |
| `NODE_MAP`／`NODE_TO_STATE` | `Registry.by_alias`／`node_to_state` | naming.json 三层标识归一 |
| `normalize_state`／`node_of_state` | `Registry::normalize_state`／`node_of_state` | state_aliases 归一 |

## 2 journal_view 全库对拍

| 字段 | Python `journal_view.py --json` | Rust `sep journal view` | 相等 |
| ---- | ----: | ----: | ---- |
| total | 1873 | 1873 | 是 |
| core_done | 11 | 11 | 是 |
| mandatory_ok | 11 | 11 | 是 |
| saturate | 0 | 0 | 是 |
| node_count | — | — | 是（整对象） |
| core_done_slugs | — | — | 是（排序后逐项） |

## 3 单元测试

`cargo test journal` → **7 passed／0 failed**：append 序号与只追加、读回、step→event（pass／reopen／clear 跳过）、revert-state 旧状态名归一、state 别名、view 计数、缺 pipeline 输入缺失。

## 4 余项（T034）

`compare`／`detect_updates`／`task_ops`／`journal_migrate`／`repair_loop`／`replay_state`／`migrate_exec`／`progress`。`task_ops` 迁移时须以本模块原语替换 Python 双写，并完成 `task_plan` 决策逐条一致＋二次序列化字节一致验收。
