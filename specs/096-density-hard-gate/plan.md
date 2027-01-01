# 096 实施计划

| 批次 | 内容 | 验收 |
| ---- | ---- | ---- |
| B1 | 同步 translation-methodology v3.3.0 参考副本（references／assets 逐字节一致）并立 ADR-0159 | 宿主 `sep check python-zero`、文档门禁通过 |
| B2 | 重构 `sep-core/src/checks/density.rs`：双阈值登记册读取、N 单位口径、硬门错误码、`--all` 排除非词条目录、存量基线棘轮；补 7 项单测 | `cargo test --locked -p sep-core --lib density` 通过；fmt／clippy／`-D unsafe_code` 通过 |
| B3 | `checks/all.rs` 增 `density` 作业与门禁；`cli/check.rs` 帮助文案更新；`rules/density-baseline.json` 初始两项存量 | `sep check --list-gates` 含密度门；`sep check density --all` 退出 0 且 `baseline_suppressed` 2 项 |
| B4 | 试金石三主样本与全量扫描；写 `results/touchstone.md`；更新 `rules/02-style.md`、`rules/05/tools.md`、`CHANGELOG.md`、ADR 索引 | 规格、索引与门禁通过 |
| B5 | 提交推送并核对 CI（矩阵自动含 density）与三仓 clean 0/0 | CI 全绿；三仓 0/0 |

## 边界与前置

* 前置：`translation-methodology` v3.3.0（tag `v3.3.0`，提交 `5805c1d`／`498a841`）已把 `punct.dash.density` 与 `style.yige` 设为 `level=error`、6.0/千 N 单位、`min_units=500`，并新增错误码 `E_DASH_DENSITY`／`E_YIGE_DENSITY`。
* 存量两项（`axiom-choice`、`japanese-aesthetics`）不改正文，仅基线棘轮登记；后续另立翻译/重译任务清零。
* AI 味检测不并入本批；开源调研结论已记在 v3.3.0 证据登记册 §8 与词表 README。

## 回退

* 整批 `git revert` B2–B5；参考副本同步与上游 v3.3.0 可保留。
