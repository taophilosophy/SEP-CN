# A2.6 `sep check --all` 全门编排报告（2026-12-05）

- 任务：073-A2.6（源 070-T035）`check_all` 9→25 编排：每门带必要参数；`sep check --all` 覆盖全部门禁。
- 基线：HEAD `9878365bd`；`rustc 1.100.1`；`Cargo.lock` 未改。
- 结论：完成。`--all` 作业表由 10 项扩到 26 项，与 `--list-gates` 键集合逐键相等；全量实测 26/26 绿，耗时 177.1 s。

## 1 口径说明

任务书验收写 `total:25`，该数字成文于 A1.9 `term-anchor` 接线之前。A1.9 后门禁由 25 增至 26（25 Rust＋1 Python `unittest`）。故本轮验收改为“`--all` 作业表键集合与 `--list-gates` 键集合相等”，不硬套 25；A3.4 移除 `unittest` 门后即为 25 门全 Rust，与原文数字自洽。

## 2 改动

- `sep-core/src/checks/all.rs`
  - `jobs()` 由 10 项扩为 26 项，逐项带与 CLI 同参：`clean` 以 `run(root, true, true, false)` 等价 `--check --strict` 干跑；`fidelity --gate`、`en-integrity --all`、`en-patches --strict`、`style --gate --all`、`mathzh --strict`、`images --gate`、`term-anchor --threshold 2.0`、`term-concepts` 默认起点 `2026-12-01`。
  - 键名对齐 `gates()`：`docsize`、`style`、`v2-checks` 等，去掉旧作业表的 `doc-size`／`pairs`／`catalog`。
  - 新增 `divergence_job`（verify＋退出码映射）与过渡期 `unittest_job`（子进程跑 `python -m unittest discover -s tools/tests`，A3.4 随门移除）。
  - 新增单测 `jobs_match_gates_exactly`、`keys_are_unique`，把“键集合一致”钉成回归。

## 3 验证

| 项 | 命令 | 结果 |
| ---- | ---- | ---- |
| 编译 | `cargo build --release --locked` | 成功（7m19s） |
| 单测 | `cargo test --locked --lib checks::all` | 2 passed（334 filtered） |
| 全量编排 | `sep check --all --json` | `total=26 passed=26 failed=0 elapsed_ms=177133` |
| 键集合 | `sep check --list-gates --json` 与 `--all` 输出比对 | 26↔26 逐键相等（单测断言） |

耗时分布（ms）：unittest 176158、images 38459、clean 25437、en-integrity 12796、style 11631、academic 4687、terms 4406、stages 3224、docsize 2627、fidelity 1868、ledger 1664、divergence 1316、summary 859、en-patches 896、catalog-net 684、mathzh 481、mulu 232、junk 222、term-anchor 207、term-concepts 64、layout 41、doc-shape 14、quotes 292、standards 8、standards-table 1、v2-checks 8。rayon 并行，总墙钟 177.1 s，瓶颈为 unittest。

## 4 红项归因

`run()` 保留原有归因：失败项逐项写入 `checks[].{ok,exit_code,warnings,errors}`，聚合错误 `E_CHECK_FAILED` 列出失败门名；`EXIT_DATA_ERROR` 优先于 `EXIT_VIOLATION`。单门红演练沿用 A1.9 `term-anchor --threshold 0.5` 退出 1 的记录（`results/a1-9-report.md`），本轮不改判据本身。

## 5 未做

- 未删任何 Python 工具；`unittest` 过渡门仍在，删除属 A3.2／A3.4。
- 未改 CI 工作流；`checks.yml` 仍按 `--list-gates` 矩阵逐门跑，`--all` 已具备替代能力，切换属 A3.4。
