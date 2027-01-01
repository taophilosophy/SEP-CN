# specs/099 试金石与黄金核验（2027-01-01）

## 1 三主样本试金石

核验脚本用同一工作树分别调用改动前二进制与改动后新二进制（`sep audit punct <file>`，只读，不带 `--init`／`--gate`／`--out`），断言：

* 退出码完全一致（均 0）；
* 剥离 `data.registry` 与各 `samples[].registry_rule` 后，输出 JSON 与旧二进制**深度相等**（含 `files[].issues`、`by_rule`、前 6 条 `samples` 全部原有字段、`problems`、`false_positive_list`）。

| 文件 | 旧退出码 | 新退出码 | files | 总 issues（保持） | 前 6 条 samples 中带 registry_rule 数 |
| ---- | ---: | ---: | ---: | ---: | ---: |
| `zh/a/action.md` | 0 | 0 | 1 | 15 | 6 |
| `zh/h/habermas.md` | 0 | 0 | 1 | 174 | 6 |
| `zh/i/imprecise-probabilities.md` | 0 | 0 | 1 | 10 | 6 |

注：`samples` 设计上每文件最多取前 6 条作展示（`data.issues.iter().take(6)`），故上表末列最大为 6；映射字段不改变被展示的 6 条身份与顺序（剥离比对已证）。

## 2 单测结果

`checks::punct` 15 项全部通过，其中新增两项：

* `registry_crosswalk_targets_exist_and_manifest_schema_unchanged`：含多种标点形态的样本同时产生 `Some(registry_id)` 与 `None` 映射项，所有 `Some` 目标在仓库 v3.4.0 登记册存在；并断言 `serde_json::to_value(&Issue)` 不含 `registry_id` 也不含 `registry_rule`（持久化 `Manifest` 契约不变）。
* `run_samples_carry_registry_rule_but_out_report_does_not`：stdout `data.files[0].samples[0]` 的 `P-13`（`12-34`）带 `registry_rule=punct.connector.hyphen-range`，`--out` 落盘报告不含 `registry_rule`，默认退出码保持 0。

## 3 黄金 `punct_audit` 重录核验

* 命令映射：`audit punct --all`（只读报告模式）。本次 `expected.json` 一次性包含两类预期变化：① ADR-0165 新增 `registry` 与样本 `registry_rule`；② ADR-0163 对 `zh/a/axiom-choice.md` 的正文精修引起的该文件标点扫描变化。
* 脚本自动核验结论：
  * 黄金 11 个采样文件中，**除 `zh/a/axiom-choice.md` 与 `zh/j/japanese-aesthetics.md` 外，其余全部文件剥离 `registry_rule` 后逐字段深度相等**；
  * 顶层 `problems` 与 `false_positive_list` 汇总与旧期望完全一致；
  * `zh/japanese-aesthetics.md` 的 `by_rule` 未发生变化（说明破折号精修未新增或误触标点判据告警）；
  * `zh/a/axiom-choice.md` 的 `by_rule` 由 `{'P-18': 1, 'P-7': 2}` 变为 `{'P-7': 1}`（**只减不增**）：`P-7` 减少 1 处源于 L107 双冒号句改写为单冒号从句（消除一处句内双冒号）；`P-18` 减少 1 处源于 L89 改写后原先数学掩码邻接造成的引号间距误命中消失；
  * `registry` 字段写入为 `found=true`，重录后用新二进制单独回放 `sep golden punct_audit` 退出 0（其余重录与核验汇总：`punct_audit`／`grammar_audit`／`logic_audit` 均在 ADR-0163 译文精修与本次映射核验后回放通过；`grammar_audit` 与 `logic_audit` 变化亦严格限定在上述两篇正文精修文件上，其他采样文件深度相等）。

## 4 回退

按 ADR-0165 说明：若单独回退代码需配套恢复 `punct_audit` 期望；正常按提交逆序整体 `git revert` 即可干净回退。
