# 094 实施计划

| 批次 | 内容 | 验收 |
| ---- | ---- | ---- |
| B1 | 立卡 `specs/094-rule-registry-prose/`（spec／plan／tasks）并索引；ADR-0158 | 文档门禁通过 |
| B2 | `sep-core/src/rule_registry.rs` 共享只读加载器＋单测；`lib.rs` 注册模块 | `cargo test -p sep-core --lib rule_registry` 通过；无告警 |
| B3 | `checks/prose.rs` 阈值读取（`lang.sentence-length`，回退 70）、11 条跨表（8 映射／3 留空）、JSON `registry_rule`、`check_file_with`；补单测 | `cargo test -p sep-core --lib prose` 通过；既有计数不变 |
| B4 | 试金石三主样本（`action`／`habermas`／`imprecise-probabilities`）与临时阈值夹具；写 `results/touchstone.md` | 计数 9／138／7 与基线一致；`registry.found=true`、阈值 70；阈值 10 夹具反向对照成立 |
| B5 | `rules/05/tools.md` 追加批次说明；提交推送；核对三仓 clean 0/0 | `sep specs index --check`、`doc-shape`、`doc-size`、`python-zero`、CI 绿 |

## 边界与依赖

* 只做 prose 语言族；`style`／`punct` 留批次 2／3，不修改其代码与输出。
* 不改 `sep audit grammar` 对 `prose::check_file` 的调用（默认 70）；`check_file_with` 仅供 `sep check prose` 传入登记册阈值。
* 登记册缺失回退 70 并置 `registry.found=false`；不改变既有退出码与 `--strict` 语义。
* 不改规则登记册 JSON、参考副本与 `rules/02-style.md` 语义条款；本批不新增门禁。

## 回退

* 整批 `git revert` B2–B5 提交即可；登记册与参考副本不动。
