# 096 任务清单

- [x] T-01 立卡 `specs/096-density-hard-gate/`（spec／plan／tasks）与索引。
- [x] T-02 ADR-0159（v3.3.0 参考副本同步）与 ADR-0160（宿主密度独立硬门与门禁接入）。
- [x] T-03 `sep-core/src/checks/density.rs`：双阈值、N 单位、硬门错误码、排除非词条目录、基线棘轮、7 项单测。
- [x] T-04 `checks/all.rs` 增 `density` 作业／门禁；`cli/check.rs` 帮助文案；`rules/density-baseline.json` 初始两项存量。
- [x] T-05 试金石三主样本＋`--all`（2423 件，2 项基线压制，`violations=[]`）；写 `results/touchstone.md`。
- [x] T-06 `rules/02-style.md` 增两项独立硬上限；`rules/05/tools.md` 更新命令说明；`CHANGELOG.md`；`rules/adr/README.md` 索引。
- [x] T-07 全量门禁（fmt／clippy／单测／doc-shape／doc-size／layout／python-zero／`sep check --all`）、提交推送、CI 与三仓 clean 0/0。
