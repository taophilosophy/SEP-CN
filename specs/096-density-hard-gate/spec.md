# specs/096 — 密度独立硬门（破折号／量词“一个”）与门禁接入

- 编号：`specs/096-density-hard-gate`；立项日期：2027-01-01
- 状态：**完成**（独立硬门已实现并接入门禁矩阵；存量两项以基线棘轮登记）
- 承办：主代理（本轮未派生）
- 上位：宪法、`rules/08-intent-first.md`、`rules/02-style.md`、ADR-0033、ADR-0156、ADR-0157、ADR-0158、ADR-0159、ADR-0160、`specs/093-threshold-calibration`、`specs/094-rule-registry-prose`

## 0 方向声明（`rules/08-intent-first.md` §1）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户 2027-01-01：“一个、破折号必须限制（独立为 AI 味检测，后续再加）独立，且按我之前设置的值。联网查询去 ai 味词表技能 学习”；并经逐项确认：**量词“一个”限值 6.0/千 units；破折号与“一个”均为独立硬门**（技能 `check_output.py` 判 error，宿主 `sep check density` 升级硬门并接入门禁矩阵／CI），AI 味检测另立后续。 |
| 目标 | ① `sep check density` 读取登记册 `punct.dash.density` 与 `style.yige` 阈值（均 6.0/千 N 单位，`N = 汉字数＋西文词数＋数字串数`），正文 `units ≥ 500` 才判定，`>` 阈值判 `E_DASH_DENSITY`／`E_YIGE_DENSITY`（error，退出码 1）；② 排除 5 个生成物与 `zh/qian-yan`／`zh/guan-yu`／`zh/fang-fa-lun` 非词条目录；③ 新增 `rules/density-baseline.json` 存量棘轮（仅两项既有完整译文：`axiom-choice` yige 11.53、`japanese-aesthetics` dash 6.21），仅允许持平或下降；④ `density` 接入 `sep check --all`／`--list-gates` 与 CI 矩阵；⑤ 试金石 ≥3 件、单测、文档与 ADR-0160。 |
| 非目标 | 本轮不执行存量两项的回源重译／语义改写（棘轮登记，后续另批）；不新增 AI 味词表判错或关键词机检（仍 info 线索，独立后续）；不改 `rules/02-style.md` 的语义节制与修复方式；不改参考副本以外的宿主业务规则。 |
| 验收判据 | ① `cargo test --locked -p sep-core --lib density` 7 项通过；② `sep check density --all --json` 退出 0、`files_scanned=2423`、`violations=[]`、`baseline_suppressed` 2 项（`axiom-choice` yige 11.53、`japanese-aesthetics` dash 6.21）；③ 三主样本 `action` 2.08／3.39、`habermas` 1.49／1.83、`imprecise-probabilities` 2.28／3.81（dash／yige 每千 units）均 `< 6` 且不报错；④ `sep check --list-gates` 含 `density` 且 `jobs`／`gates` 键集一致；⑤ `cargo fmt`／`clippy -D warnings -D unsafe_code` 失败 0；⑥ `sep check doc-shape`／`doc-size`／`layout`／`--all` 与 CI 通过；⑦ 三仓 clean 0/0。 |
| 作废条件 | 若硬门误把 `units < 500` 的短文本判错、或未登记基线的新违规／数值上升未失败、或排除目录外的既有存量被静默跳过，则回退本批并在修复前不入门禁矩阵。 |
| 约束与代价 | 口径由 `dash_scan` 分母（汉字＋中文标点）改为方法论 N 单位，属于对既有 `sep check density` 输出的不兼容变更（`specs/096` 记迁移说明）；两项存量需后续改进才能从基线移除；不设跨工具链的豁免白名单，仅登记到期可删的基线条目。 |
| 适用规范基线 | `translation-methodology v3.3.0` `rule-registry.json`（`punct.dash.density`、`style.yige`，level=error）；GB/T 15834-2011 §4.10；`rules/02-style.md`；ADR-0033／0156／0157／0159／0160。 |

## 1 现状与依据

* 用户 2027-01-01 之前把破折号 6/千字设为 SEP-CN `specs/015` 的高密度复核线；v3.2.0 收为登记册默认 info 复核线，v3.2.1 的 `sep check density` 只读、info-only、不入门禁。
* 用户新裁定明确：破折号与量词“一个”必须限制、彼此独立且独立于 AI 味检测；经 `AskUserQuestion` 确认“一个”限值为 6.0/千 units、强度为独立硬门。故原 info-only 状态被本规格升级取代。
* 校准（`specs/093`）：LCMC J 最大破折号 4.20 units、SEP 最大 6.35；`一个` LCMC J P95 6.56 units、SEP P90 5.95 units。按 N 单位口径全量扫描 SEP-CN 词条，仅两项存量超线：`zh/a/axiom-choice.md`（yige 11.53）与 `zh/j/japanese-aesthetics.md`（dash 6.21）。
* 用户另指示“联网查询去 AI 味词表技能学习”：已调研 `lieflat-less-ai-tone`（1,169 篇／520 万汉字／50 万次语义判断）、`qu-ai-wei`、`speak-human-tw`、`ai-flavor-remover`，结论与证据记入 `translation-methodology v3.3.0` 证据登记册 §8 与词表 README；AI 味检测独立后续，不并入本硬门。

## 2 设计

1. **`sep check density` 硬门**（`sep-core/src/checks/density.rs`）：
   * 阈值从登记册读取 `punct.dash.density` 与 `style.yige`（经 `rule_registry::RuleRegistry`；缺失回退 6.0，JSON 不可读 exit 3 `E_REGISTRY`）。
   * 计数：`dash2`（`——`）＋`dash1`（孤立 `—`）；`N = 汉字数 + 西文词数 + 数字串数`（与 `check_output.count_units` 同口径）；`yige` 计“一个”；排除围栏代码、`>` 引块与 References 照录区。
   * 判定：`units ≥ 500`（沿用 `--min-han` 参数名，默认 500）且 `value > 6.0`；超线分别报 `E_DASH_DENSITY`／`E_YIGE_DENSITY`（error，rule 为登记册 ID）；有违规退出 1；输入缺失仍退出 2；只读不改文件。
   * `--all` 范围：`zh/**/*.md` 排除 5 个生成物与 `zh/qian-yan/`、`zh/guan-yu/`、`zh/fang-fa-lun/`（避免工作记录与说明页误报）。
   * 输出 `data`：`mode=hard-gate`、两项阈值／规则 ID、`registry_found`、`files_scanned`、`files[]`（含 `units`、`per_1000`、`yige_per_1000`、`over_dash`／`over_yige`／`suppressed`）、`candidates`、`violations`、`baseline_suppressed`。
2. **存量棘轮** `rules/density-baseline.json`（schema `sep-cn-density-baseline/1`，ADR-0160）：
   * 条目录入 `path` 与对应指标上限；文件超阈值但数值 `≤` 基线时降为 `baseline_suppressed`（不报错）；新违规或数值上升仍报 error。
   * 初始两项：`zh/a/axiom-choice.md` `yige_per_1000=11.53`；`zh/j/japanese-aesthetics.md` `dash_per_1000=6.21`。两项须按 `rules/02-style.md` 回源重译／语义改写后从基线删除。
3. **门禁矩阵**：`checks/all.rs` 的 `jobs()`／`gates()` 增 `density`（`state/sep check density --all`）；CI 矩阵由 `sep check --list-gates` 自动生成；不写死门数。
4. **规则与文档**：`rules/02-style.md` 增两项独立硬上限（语义节制与回源重译不变）；`rules/05/tools.md` 更新命令说明；`CHANGELOG.md`；ADR-0159（v3.3.0 同步）、ADR-0160（本硬门与门禁接入）；`rules/adr/README.md` 索引；`specs/README.md` 索引。
5. **试金石**（2027-01-01）：

| 样本 | dash2 | dash1 | han | units | per_1000 | yige_per_1000 | over |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `zh/a/action.md` | 54 | 9 | 28514 | 30343 | 2.08 | 3.39 | 否 |
| `zh/h/habermas.md` | 47 | 11 | 36450 | 38869 | 1.49 | 1.83 | 否 |
| `zh/i/imprecise-probabilities.md` | 40 | 3 | 16960 | 18880 | 2.28 | 3.81 | 否 |

* 全量：`sep check density --all` 扫描 2423 件，`violations=[]`，`baseline_suppressed` 2 项（`axiom-choice` 11.53、`japanese-aesthetics` 6.21），退出 0。
* 反向对照：单测 `hard_gate_fails_over_both_limits` 对同时超线样本报 `E_DASH_DENSITY`＋`E_YIGE_DENSITY`（exit 1）；`baseline_ratchet_suppresses_legacy_value_only` 仅基线内压制；`all_excludes_non_entry_dirs` 确认 `zh/qian-yan` 不参与；`below_min_units_and_within_limit_passes` 覆盖短文本与合规样本。

## 3 迁移与兼容

* `sep check density` 退出码由“恒 0（输入缺失除外）”改为硬门（违规 1）；`data.mode` 由 `info-only` 改为 `hard-gate`；密度分母由 `dash_scan`（汉字＋中文标点）改为方法论 N 单位（汉字＋西文词＋数字串），旧 `specs/092` 记录的数值为历史口径；字段 `han` 现为汉字数（新增 `units`）。
* 其余 `sep check` 子命令与既有门禁不变；CI 矩阵新增 `density` 作业（由 `--list-gates` 自动派生）。

## 4 任务与结果

见 [plan.md](plan.md)、[tasks.md](tasks.md)、[results/touchstone.md](results/touchstone.md)。

## 5 回退

* `git revert` 本批提交（`density.rs`、`all.rs`、`cli/check.rs`、`rules/density-baseline.json`、`rules/02` 两行、`rules/05/tools.md`、本规格与 ADR-0160、上游同步 ADR-0159 可独立保留）；回退后密度恢复 info-only（ADR-0156 旧态）。
