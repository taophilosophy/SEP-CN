# 073-A3.1 测试与 golden 迁移收口报告

- 日期：2026-12-18
- 任务：073-A3.1（T040：测试与 golden 迁 Rust；以当前 Python 为 oracle 逐文件对拍，迁一件、验一件、删一件）
- 状态：**完成**。`results/a3-1-report.md`（2026-12-06）为首批快照；本报告为最终收口。

## 1 判据与实测

| 判据 | 命令 | 实测 |
| ---- | ---- | ---- |
| `tools/tests` 无 Python 测试 | `git ls-files 'tools/tests/*.py' 'tools/tests/**/*.py' \| wc -l` | 0（仅余 `fixtures/` 数据 38 件） |
| `tools` 全树无 Python | `git ls-files 'tools/*.py' 'tools/**/*.py' \| wc -l` | 0 |
| Rust 全量测试 | `cargo test --locked` | 1179 passed / 0 failed：lib 1156＋`d7_closure` 5＋`golden` 5＋`proptest_merkle` 3＋`proptest_termbase` 4＋`term_collision_notes` 6（另 doc-tests 0）；fmt 0、clippy（`-D warnings -D unsafe_code`）0 |
| golden 53 例 | `sep golden --all` | 53/53 通过（见 §4） |
| golden 无 Python 命令 | 扫描 53 个 `tools/golden/cases/*/meta.json` 的 `command` 与 `sep golden --check-map` | 53/53 mapped；`command: []`（A3.1c 换轨），meta 中 python/python3 命令 0 条；集成测试 `golden_metas_have_no_python_command` 守门 |
| 无 Python 测试门 | `sep check --list-gates --json` | 27 门无 `unittest`，全部 `state/sep ...`；`checks.yml` 无 `setup-python`／`unittest` |

## 2 迁移映射与批次

- 初始清点与 79 文件映射：`results/a3-1-test-map.tsv`、`results/a3-1-import-map.tsv`（任务书 60 件＝58 `test_*`＋2 辅助，按“单引用件→共享库→oracle 型＋辅助”分三批，逐件删件前有当前对拍或等价覆盖证据）。
- `test_yuanwen`／`test_yuanwen_backslash` 100 例映射：`results/a3-1-yuanwen-map.md`（新增 Rust 96 例，`cargo test --lib yuanwen` 189 passed）。
- 逐批记录与删件提交见 `tasks.md` rev 15–50 各条；golden 31 件 python-oracle 换轨见 rev 39（A3.1c）。

## 3 说明

- `a3-1-report.md` 保留为 2026-12-06 第 1 批快照（当时 79 文件口径与 415 lib 测试）；后续各批在 `tasks.md` 的修订记录与对应提交中留痕，最终计数以本报告 §1 为准。
- 辅助件 `test_check_all`／`test_golden`／`test_rust_parity` 等特殊删件分别由 Rust 单测、golden 集成测试与 `sep golden --all` 承接；详见 `tasks.md` rev 42／46／47。

## 4 golden 最终复核

- 命令：`sep golden --all --json`；2026-12-18 复跑：**53/53 通过、failed=0**（`check_stages` 在提交后干净树通过；`check_math` 优化后单案 126s 通过；3 例按 060 现行行为重录，见 `a3-4-report.md` §3.3）。
