# specs/099 — 规则登记册下沉宿主检查器批次 3（punct）

- 编号：`specs/099-rule-registry-punct`；立项日期：2027-01-01
- 状态：**本地验收通过**（远端 CI 结论以推送后 GitHub Actions 复核记录为准）
- 承办：主代理（隔离工作树实施，未派生子代理）
- 上位：宪法、`rules/08-intent-first.md`、GB/T 15834-2011、`rules/10-standards-clauses.md`、ADR-0158、ADR-0166、ADR-0162

## 0 方向声明（`rules/08` §1）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户 2027-01-01：“暂不推进073，先解决其他问题”——落实原执行结果遗留事项 2 的后半部分：把方法论登记册 `punct.*` 规则 ID 下沉接入六轴标点检查器 `sep audit punct`，同时不改六轴本地裁定文件契约。 |
| 目标 | ① 在 `punct.rs` 各发射点绑定精确对应的 `punct.*` ID（含复合规则 `P-8` 与多形态 `P-13` 的逐实例拆分）；② stdout `data` 的 `samples[]` 增 `registry_rule`、顶层 `registry` 增 `path`／`found`；③ `--init` 持久化报告与 `--out` 文件格式完全不变；④ ≥3 试金石与单测证明判定、计数、退出码与门禁逻辑零变化。 |
| 非目标 | 不修改 `punct` 正则与掩码；不改 `tools/data/punct-rules.json` 硬规则集或 `inspection-false-positives.json`；不将 `punct.gb-supplement` 汇总桶硬绑给具体正文条款；不把 `sep audit punct` 接入 `--all` 或改动 `pairs` 门禁。 |
| 验收判据 | ① `checks::punct` 单测全过（含 `--init`／`--out` 无 `registry_rule` 断言）；② 三主样本 `punct` issue 数 15／174／10 与退出码 0 保持，剥离新增字段后 JSON 深度相等；③ 跨表 `Some` ID 全部存在于 v3.4.0 登记册且测试样本同时覆盖 `Some` 与 `None`；④ 黄金 `punct_audit` 重录并通过非目标样本深度相等核验。 |
| 作废条件 | 本地告警计数或 `by_rule` 在无正文改动文件上变化；`--init` 或 `--out` 落盘 JSON 多出映射字段导致六轴报告契约漂移；把 `P-9`／`P-5` 等错配到语义不符的 ID；`--gate` 判定结果变化。 |
| 约束与代价 | `samples` 每文件只取前 6 条展示（原有设计不变），因此 `samples` 中映射数受 6 条上限限制，不代表全文告警映射率；部分 GB/T 正文细目在登记册无专条而留白；`punct_audit` 黄金因同一批还包含 specs/097 正文整改需一次性核对两类差异。 |
| 适用规范基线 | GB/T 15834-2011（§4.5、§4.7、§4.8、§4.11、§4.13、附录 A 范围）；`specs/060-six-axis-quality-gates/checklists/q6-punct.md` P 规则定义；`rules/10-standards-clauses.md`；ADR-0079／0158／0165。 |

## 1 逐实例映射表

| 发射点（rule / 情形） | `registry_rule` |
| ---- | ---- |
| `P-8` 直角引号 `「」『』`、英文直双引号 `"` | `punct.quote.curly` |
| `P-8` 孤立英文直单引号 `'` | `punct.quote.ascii-single` |
| `PAIRS` 循环中 `rule == "P-8"`（弯引号配对） | `punct.quote.paired`（其余 P-9／P-15 为 `None`） |
| `P-11`（`...` 与 `。。。` 形态错误） | `punct.ellipsis.form` |
| `P-13` 半角 `-` 数值区间 | `punct.connector.hyphen-range` |
| `P-13` en dash `–` 数值区间 | `punct.connector.en-dash`（其 `codes` 含 `I_RANGE_EN_DASH`） |
| `P-13` 半角 `~` 数值区间 | `punct.connector.tilde` |
| `P-18` 引号与汉字间空格 | `punct.space-near` |
| `P-20` 汉字旁半角标点 | `punct.halfwidth` |
| `P-7` 单句冒号 ≥2 | `punct.colon.nest` |
| `P-9` 括号配对、`P-14` 间隔号、`P-5` 概数顿号、`P-15` 书名号配对/嵌套 | 不映射（`None`，不混绑附录 A 汇总桶 `punct.gb-supplement`） |

## 2 结果与回退

* 试金石与黄金核验见 [results/touchstone.md](results/touchstone.md)。
* 回退：按 ADR-0166 四件套逆序 `git revert` 本批代码与对应黄金期望提交。
