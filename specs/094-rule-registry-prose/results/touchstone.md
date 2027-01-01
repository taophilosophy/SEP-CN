# 094 试金石结果（2027-01-01）

## 1 命令与基线

* 改动前基线（`state/sep.exe --json check prose <file>`，2027-01-01）：
  * `zh/a/action.md`：exit 0，9 issues（`de-chain`、`long-sentence`、`weak-verb`）
  * `zh/h/habermas.md`：exit 0，138 issues（`de-chain`、`long-sentence`、`passive-bei`、`weak-verb`）
  * `zh/i/imprecise-probabilities.md`：exit 0，7 issues（`de-chain`、`long-sentence`、`weak-verb`）
* 改动后（`sep-core/target/debug/sep.exe --json check prose <file>`，带新登记册字段）：

| 样本 | 改动前 | 改动后 | 退出码 | registry.found | long_sentence_threshold | registry_rule 分布 |
| --- | ---: | ---: | ---: | --- | ---: | --- |
| `zh/a/action.md` | 9 | 9 | 0 | true | 70 | `lang.weak-verb` 4、`lang.sentence-length` 3、`lang.de-chain` 2 |
| `zh/h/habermas.md` | 138 | 138 | 0 | true | 70 | `lang.de-chain` 71、`deeuro.d-2` 2、`lang.sentence-length` 33、`lang.weak-verb` 32 |
| `zh/i/imprecise-probabilities.md` | 7 | 7 | 0 | true | 70 | `lang.sentence-length` 4、`lang.de-chain` 2、`lang.weak-verb` 1 |

结论：三样本告警计数与退出码零变化；全部 issue 均映射到登记册 ID（三样本未命中未映射规则）。

## 2 反向对照（单元测试）

* `registry_threshold_changes_long_sentence_detection`：
  * 无登记册时回退 70，`registry.found=false`，20 字句不报 `long-sentence`。
  * 临时登记册 `lang.sentence-length.threshold.default=10` 时同句触发 `long-sentence`，`detail` 含“阈值 10”，issue 带 `registry_rule=lang.sentence-length`。
  * 未映射规则 `plural-men` 只保留本地 `rule` 名，不写 `registry_rule`。
* `registry_crosswalk_targets_exist_in_repo_registry`：跨表 8 个已填 ID 均存在于仓库登记册；`plural-men` 留空。
* `rule_registry::tests`：真实登记册可读（`lang.sentence-length=70`、`punct.dash.density=6.0`）；缺文件、坏 JSON、缺 `rules` 数组、重复 `id` 均显式报错。

## 3 文件与命令

* 代码：`sep-core/src/rule_registry.rs`（新增）、`sep-core/src/lib.rs`（`mod rule_registry`）、`sep-core/src/checks/prose.rs`。
* 测试：`cargo test --locked -p sep-core --lib prose`（18 项通过，含 `checks::prose::tests` 12 项）；`cargo test --locked -p sep-core --lib rule_registry`（2 项通过）。
* 质量门：`cargo fmt --all -- --check`、`cargo clippy -p sep-core --all-targets --locked -- -D warnings -D unsafe_code`、`sep specs index --check`、`sep check doc-shape`、`sep check doc-size`、`sep check python-zero`。

## 4 黄金回放（check_prose）

* 因输出新增 `registry_rule` 与 `registry` 字段（有意的 JSON 扩展），重录 `tools/golden/cases/check_prose/expected.json`；同一行动文本的 9 条 issue 的 `path`／`line`／`rule`／`detail` 与旧期望逐字段一致，仅增 `registry_rule`（9 条）与顶层 `registry` 元数据。
* `sep golden --all`：53 例／49 active 全通过、0 失败（`check_prose` 单独回放亦通过）。

