# 070 T038：qchain 迁 Rust（2026-12-03）

- 范围：`tools/qchain.py` → `sep qchain [paths...] [--all] [--gate] [--out PATH]`。
- 实现：`sep-core/src/qchain.rs`；直接调用 Rust 六器（cite／logic／grammar／register／measure／punct），不经 Python subprocess。

## 1 对拍

`zh/a/action.md`：

| 节点 | Python summary | Rust summary | rc |
| ---- | ---- | ---- | ---- |
| rv-03 cite | files 1／items 64／problems 0 | 同 | 0／0 |
| rv-04 logic | files 1／items 828／problems 0 | 同 | 0／0 |
| rv-05 grammar | files 1／items 9／problems 0 | 同 | 0／0 |
| rv-06 register | files 1／items 10／problems 0 | 同 | 0／0 |
| rv-07 measure | files 1／items 1／problems 0 | 同 | 0／0 |
| rv-08 punct | files 1／items 19／problems 0 | 同 | 0／0 |

- `schema`／`gate`／`failed_nodes` 全等；
- 工单文件 `--out` **逐字节相等**（indent 1、无末换行，`PrettyFormatter::with_indent(b" ")`）。

## 2 口径

- `--all` 用 `axis::target_paths(None)`；无路径且无 `--all` → 退出 2。
- 每节点写 `{tool, rc, summary{files,items,problems}, problems[:20]}`；
  `items`：cite 取 `quote_level` 和，logic 取 `sentences` 和，其余取 `issues` 和。
- `failed_nodes` 只计 rc==1；`--gate` 且有失败 → 退出 1。
- 默认工单 `state/axis/qchain-latest.json`；`--out` 可覆盖（相对 root 或绝对）。

## 3 单元测试

`cargo test qchain` → **3 passed／0 failed**：indent-1 序列化黄金、按节点 items 汇总、无路径退出 2。

## 4 余项（T038）

`registry_azsort`／`mandatory_backfill`／`mech_audit`／`sync_guard`／`indep_review` 等。
