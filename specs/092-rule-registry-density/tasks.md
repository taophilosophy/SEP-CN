# 092 任务清单

- [x] T-01 立卡 `specs/092-rule-registry-density/`（spec／plan／tasks）并 `sep specs index`。
- [x] T-02 ADR-0156「规则登记册接入与密度只读检查（info-only，试金石通过）」。
- [x] T-03 `sep-core/src/checks/density.rs`：`measure_text`、`parse_threshold`、`run`、4 项单测。
- [x] T-04 `cli/check.rs` 注册 `Density` 变体与分发；`checks/mod.rs` 导出。
- [x] T-05 试金石：`action`／`habermas`／`imprecise-probabilities` 三主样本＋`ri-zhi-yu-bian-ji-gui-hua-1` 边界样本；`--all` 全量扫描；写 `results/touchstone.md`、`results/touchstone.json`。
- [x] T-06 `rules/05/tools.md` 登记 `sep check density` 一行（不入 CI 矩阵的独立命令）。
- [x] T-07 推送并核对 `origin/main`；本轮用 debug 构建跑试金石，`state/sep.exe`（release）未重建，另行审批。
