# C-01 历史 backfill pass 事件复算（2026-12-28，只读）

- 目的：K3 第一批修复 C-01 时已让 `sep-core/src/backfill.rs` 改由 `rules/pipeline.json` 单一事实源驱动并真正执行 `errata_check`；本复算按用户 2026-12-28 批准，对历史 `backfill pass` 记录只读重跑新判据，确认是否存在需要重开的历史 pass。
- 输入范围：`specs/052-mandatory-backfill/results/backfill-*.json` 中所有 `nodes.*.status=="pass"` 且 `gate` 含 `errata_check` 的事件。
  - `backfill-20261119-run1.json`：383 条（s2.4）；`backfill-20261119-partial.json`：1 条（s2.4）；其余 `backfill-20261119.json`／`backfill-20261205-partial.json` 无此类事件。去重后共 384 个 slug。
  - 仓库内仅上述两文件含 `"errata_check"`（`tasks/`、`journal/` 无其他引用）。
- 复算方法：只读运行 `sep check pairs --json` 对 384 个对应 `zh/<zh_doc>` 文档重算；取 `data.issues` 中 `rule=="errata-apply"` 的条目（与 `backfill.rs` 的 `errata_issues` 同口径），按 slug 对照历史 pass 事件。
- 结果：384 份文档共 661 个 `check pairs` issue，其中 **`errata-apply` 0 条**，0 个历史 pass 因新 `errata_check` 判据变为失败；无需重开历史状态。
- 说明：历史结果文件的 `gate` 列表来自当时 pipeline 版本（s2.4/global 节点），并非现行 `rules/pipeline.json` 的 `rv-01`/`rv-02` 节点；本次复算只校验 K1 C-01 指出的 `errata_check` 缺口，其他历史 gate 未改写。证据文件：`C:/Users/ykla/AppData/Local/Temp/backfill-errata-recheck.json`（临时运行产物，方法可复跑）。
