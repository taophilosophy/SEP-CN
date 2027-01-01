# 092 实施计划

## 批次

| 批次 | 内容 | 验收 |
| ---- | ---- | ---- |
| B1 | 规格、计划、任务卡（本目录）；ADR-0156 | `sep specs index` 通过；`sep check doc-shape` 通过 |
| B2 | `sep check density` Rust 模块、CLI 接线与 4 项单测 | `cargo test -p sep-core density --locked` 通过；fmt／clippy／`-D unsafe_code` 通过 |
| B3 | 试金石四件（3 主＋1 边界）与 `--all` 扫描，记录结果 | `results/touchstone.md`、`results/touchstone.json`；数字与 Python oracle 一致 |
| B4 | `rules/05/tools.md` 登记子命令（一行）；提交推送 | 三仓无脏改动；`sep check doc-size`／`doc-shape` 绿 |

## 依赖与边界

* 规则登记册由 `translation-methodology v3.2.0` 参考副本提供（`assets/rules/rule-registry.json`）；本规格不修改该 JSON。
* 不接入 `sep check --all` 与 `--list-gates`；不改 `rules/02-style.md` 与 `rules/04` 语义判定条款。
* Python oracle 为历史 `specs/015-style-register-review/bin/dash_scan.py` 的计数口径（只读复算；不运行写盘脚本）。

## 试金石前置

* 先用 Python 同口径脚本独立复算四件样本，再与 `sep check density --json` 对照；任一字段不一致即停。

## 回退

* B2／B4 整批 `git revert`；登记册与参考副本不动。
