# 094 任务清单

- [x] T-01 立卡 `specs/094-rule-registry-prose/`（spec／plan／tasks）并索引。
- [x] T-02 ADR-0158「规则登记册下沉宿主检查器（批次 1：prose 语言族）」。
- [x] T-03 `sep-core/src/rule_registry.rs`：加载器＋2 项单测；`lib.rs` 注册 `mod rule_registry`。
- [x] T-04 `sep-core/src/checks/prose.rs`：读取 `lang.sentence-length` 阈值、跨表 `registry_rule`、`check_file_with`、数据 `registry` 字段、2 项新单测。
- [x] T-05 试金石三件（`action`／`habermas`／`imprecise-probabilities`）＋阈值 10 夹具；写 `results/touchstone.md`。
- [x] T-06 `rules/05/tools.md` 追加 `sep check prose` 批次 1 说明；`specs index`／`doc-shape`／`doc-size`／`python-zero`。
- [x] T-07 提交推送并核对三仓 clean 0/0。
- [x] T-08 重录 `tools/golden/cases/check_prose/expected.json`（新增 `registry_rule`／`registry` 字段），`sep golden --all` 49/49 通过。
