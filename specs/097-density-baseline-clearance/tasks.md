# specs/097 任务清单

- [x] T-01 独立复算 `(6.0, 6.005]` 舍入危险区间（全库 0 件）。
- [x] T-02 `axiom-choice` 回源语义改写“一个”并做 ∃ 显化复核（123→5，0.48/千 units）。
- [x] T-03 `japanese-aesthetics` 回源整句重译破折号句段（80→27，2.09/千 units）。
- [x] T-04 清空 `rules/density-baseline.json` 并在两任务顶层 `evidence` 补记凭证（断言 `state`／`steps` 不变）。
- [x] T-05 `density.rs` 未舍入比值判定与棘轮比较，补单测并全过。
- [x] T-06 两篇定点门禁、全量密度、全量任务账与 `pairs --gate --all` 通过；逐处对照落 results。
- [x] T-07 合并批次本地全量回归与提交（远端 CI 凭证推送后回填 `results/ci-verification.md`）。
