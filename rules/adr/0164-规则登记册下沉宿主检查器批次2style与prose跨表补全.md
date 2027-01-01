# 0164. 规则登记册下沉宿主检查器批次 2（style）与 prose 跨表补全

accepted | 2027-01-01 | 依据：用户 2027-01-01“暂不推进073，先解决其他问题”＋ADR-0158 已批准的规则族逐批下沉方案 | 关联：ADR-0158（批次 1 prose）、ADR-0161（方法论 v3.4.0）、`specs/098-rule-registry-style`

## 背景

1. ADR-0158 规定：规则登记册下沉宿主检查器按 `prose`（批次 1 已完成）→ `style`（批次 2）→ `punct`（批次 3）逐批迁移，先只做阈值读取与规则身份映射，经 ≥3 样本试金石验证，未经新裁定不接入门禁调整。原执行结果将“style／punct 批次 2／3 迁移”列为遗留事项。
2. `sep check style`（`sep-core/src/checks/style.rs`）的 9 个本地规则名没有数值阈值（均为形态／空格正则判据），因此批次 2 的核心工作是**把规则 ID 身份映射接入 `style` 输出并注明登记册可读状态**，不发明阈值、不改任何判据算法。
3. 批次 1 在 `prose.rs` 的 `REGISTRY_CROSSWALK` 留有 3 条 `None`：`plural-men`、`exists-there`、`chenggong-de`。上游方法论 v3.4.0（ADR-0161）已正式新增对应规则 `lang.plural-men`、`lang.existential-sentence`、`lang.successfully-adverb`，现可完成补全，使 `prose` 跨表达到 **11/11**。

## 决策

1. **`style` 接入共享加载器与逐实例精确映射**（`specs/098-rule-registry-style/`）：
   - 每个 `Issue` 在生成处记录内部字段 `registry_id: Option<&'static str>`（`#[serde(skip)]`，不直接序列化该内部键），在 `run` 输出信封的 `issues` 与（`--connector-scan` 时的）`warnings` 中对非空映射写出 `registry_rule`，并在 `data.registry` 输出 `path` 与 `found`（登记册可否读取）。
   - 仅在语义精确对应时映射：非法字符中的 U+0027 → `punct.quote.ascii-single`（其余 `"`、`＂`、直角引号等 → `punct.quote.curly`）；引号不成对／右引号先到 → `punct.quote.paired`；`cjk-spacing` → `space.cjk-latin`；`connector-form` 的 `12~34` 半角浪纹线子模式 → `punct.connector.tilde`，`1920-1930 年` 短横线子模式 → `punct.connector.hyphen-range`。
   - **不映射并如实留空的规则（防假对应）**：`quote-spacing`（SEP-CN 偏离①要求引号与西文间留空格，与 `punct.space-near`“不留空格”方向相反）；`no-text-fence`（SEP-CN 禁 `text`，与上游 `W_FENCE_LANG`“缺语言标注提示、允许 text”方向相反）；`no-html`（SEP-CN 禁一切 HTML 标签，严于 `struct.html` 允许 `sub/sup/br` 口径）；`italic-cjk`、`bold-spacing`、`no-asciiart`（登记册无专条）；`curly-quotes` 中不含上述明确对应的新形态不设兜底；`connector-form` 含 `U+2015` 横杠或复合字符类的三条子模式（`punct.connector.*` 未覆盖 `U+2015`）。
2. **`prose` 跨表 3 条补齐**（`prose.rs`）：`plural-men → lang.plural-men`、`exists-there → lang.existential-sentence`、`chenggong-de → lang.successfully-adverb`；同步更新批次 1 中“`plural-men` 预期为 `None`”的测试为断言新 ID 存在且 11/11 全映射，保留 `no-such-local-rule → None` 的不伪造断言。
3. **范围边界（与批次 1 一致）**：`style` 与 `prose` 的判定正则、阈值数值、严重度、issue 数量与顺序、退出码、门禁矩阵、`sep audit grammar` 默认阈值全部不变；`style` 仍不入门禁矩阵（`--all` 内为 `pairs`，不含 `style`，存量清零另案）；`registry_rule` 只作身份回溯，不传递上游 `level`（例如宿主 `cjk-spacing` 为硬档而 `space.cjk-latin` 在登记册为 `info`）。
4. 因 `check_style` 黄金期望只增 `registry_rule` 与 `registry` 字段，重录该案例 `expected.json` 并附“剥离新增字段后与旧期望深度相等”证明；`punct_audit`、`grammar_audit`、`logic_audit` 因本批译文基线清理引起对应样本变化的重录说明见 ADR-0163 与 specs/097 结果（本批代码本身不改 `punct` 判据——`punct` 映射代码归 ADR-0165，其 `punct_audit` 黄金只记录一次并同时核对两类差异，见 ADR-0165 说明）。

## 四件套与试金石（`rules/08` §14）

- **机检谓词**：`issue.registry_rule == crosswalk(issue)`（`Some` 时存在、`None` 时键不存在）；`data.registry.found == RuleRegistry::load(root, None).is_ok()`。
- **预期命中数**：无新增违规、无退出码变化；3 件主样本 `action`／`habermas`／`imprecise-probabilities` 的 `style` issue 数保持 0／0／0（`--connector-scan` warnings 亦 0／0／0）；`prose` 三件保持 9／138／7，合成夹具命中 3 条新规则各 1 次并全部写出新 `registry_rule`。
- **幂等证明**：只读检查器，不写盘；单测断言剥离新增字段后新旧 JSON 深度相等。
- **一行回退**：`git revert` 本批提交即可移除 `style` 映射字段与 `prose` 新增三行映射（注意若上游参考副本回退须连同 ADR-0161 处理）。

## 后果

- 正面：`sep check style` 的已映射问题可回溯到登记册规则 ID；`sep check prose` 实现 11/11 规则身份闭环，消除 ADR-0158 遗留空白。
- 负面：部分复合或宿主特有规则仍无 `registry_rule`（有意留白优于假对应）；未映射清单后续若上游补专条可再扩。
- 回退：见四件套。
