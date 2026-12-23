# 070 T033：divergence verify 迁 Rust（2026-12-02）

- 范围：`tools/divergence.py verify` → `sep check divergence [--deep]`。
- 实现：`sep-core/src/checks/divergence.rs`；纯核验核心 `check_consistency` 可单测，CLI 入口 `sep check divergence`。
- 未迁：`register`／`carry`／`patch`／`list` 四子命令仍在 Python，`tools/divergence.py` 暂不可删。

## 1 口径修正

Python `ledger_index()` 以 `path` 为键：重复路径覆盖取值、保留首次出现位置。Rust 初版逐文件累加，`checked` 为 4960；修正后为 4847，与 Python 全等（多出的 113 条为重复路径）。

## 2 对拍结果（2026-12-02，仓库根）

| 字段 | Python | Rust | 相等 |
| ---- | ----: | ----: | ---- |
| schema | sep-cn-divergences/1 | sep-cn-divergences/1 | 是 |
| checked | 4847 | 4847 | 是 |
| pristine | 4847 | 4847 | 是 |
| divergent | 0 | 0 | 是 |
| registered | 0 | 0 | 是 |
| failures | [] | [] | 是 |

`--deep` 同表，逐字段全等。命令：

```text
python tools/divergence.py verify [--deep]
sep --json --root . check divergence [--deep]
```

退出码：全绿 0；有失败 `EXIT_VIOLATION`（对应 Python 的 1）。

## 3 单元测试

`cargo test checks::divergence` → **17 passed／0 failed**。覆盖：全绿、未登记分歧、已登记分歧、上游钉漂移、本地 sha 漂移、账过时、缺件、重复登记、缺锚点、deep blob 不一致／不可核、快照锚点／缺失、未知分歧路径、台账缺失、台账按 path 去重且末次取值。

## 4 余项

- `divergence` 四子命令（register／carry／patch／list）。
- T033 其余 4 件：`drift_scan`／`en_patch_lib`／`patch_pack`／`rebuild_dir`。
- 上述迁完并逐项对拍后，方可删除 `tools/divergence.py` 与对应 Python 测试（T041）。
