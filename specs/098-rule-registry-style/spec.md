# specs/098 — 规则登记册下沉宿主检查器批次 2（style）

- 编号：`specs/098-rule-registry-style`；立项日期：2027-01-01
- 状态：**本地验收通过**（远端 CI 结论以推送后 GitHub Actions 复核记录为准）
- 承办：主代理（隔离工作树实施，未派生子代理）
- 上位：宪法、`rules/08-intent-first.md`、`rules/02-style.md`、ADR-0039、ADR-0158（批次 1）、ADR-0164、ADR-0161

## 0 方向声明（`rules/08` §1）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户 2027-01-01：“暂不推进073，先解决其他问题”——落实原执行结果遗留事项 2 的前半部分：把方法论规则登记册按 ADR-0158 既定方案下沉到宿主 `sep check style`，并把批次 1 遗留的 3 条未映射 `prose` 规则借上游 v3.4.0 新规则 ID 补齐。 |
| 目标 | ① `sep check style` 的 `issues` 与 `warnings` 对精确对应项输出 `registry_rule`，`data` 输出 `registry`（`path`／`found`）；② 共享加载器 `RuleRegistry` 复用只读接口；③ `prose` `REGISTRY_CROSSWALK` 补齐 3 条至 11/11；④ ≥3 试金石与剥离比对验证本地 issue 计数与退出码不变；⑤ 单测与黄金回放同步。 |
| 非目标 | 不改任何正则判定算法、阈值数值、告警级别、issue 顺序与退出码；不把 `style` 接入 `--all` 或 CI 门禁矩阵；不伪造复合规则、SEP-CN 偏离项或无专条规则的 ID；不传上游 `level` 改变宿主严重度。 |
| 验收判据 | ① `checks::style`、`checks::prose`、`rule_registry` 单测全过；② 3 件主样本 `action`／`habermas`／`imprecise-probabilities` 的 `style` 计数与退出码与旧二进制完全一致，剥离 `registry`／`registry_rule` 后 JSON 深度相等；③ `prose` 三主样本计数 9／138／7 不变且全部带 `registry_rule`，合成夹具 3 条新映射精确命中；④ 跨表所有非空目标 ID 均存在于 v3.4.0 登记册（单测）；⑤ `check_style` 黄金剥离新增字段后与旧期望深度相等。 |
| 作废条件 | 发现任一样本本地 issue 数量、行号、`detail` 或退出码变化；发现把方向相反规则（如 `quote-spacing` ↔ `space-near`、`no-text-fence` ↔ `W_FENCE_LANG`）硬配成同一 ID；跨表目标在登记册不存在；静默改变 `prose` 阈值行为。 |
| 约束与代价 | `style` 多数规则为 Markdown／宿主偏离或复合判据，因此有意保留一部分 `registry_rule` 缺省（有映射才写，不强行凑满）；隔离工作树实施以避免与主工作区并发未提交 Rust 改动互踩。 |
| 适用规范基线 | GB/T 15834-2011 §4.8／§4.13（引号与连接号，引用登记）；CY/T 154-2017 及 `rules/README.md` 偏离①（引号与西文间半角空格）；`rules/05/tools.md`；ADR-0039／0158／0161／0164。 |

## 1 精确映射与不映射清单

见 [results/touchstone.md](results/touchstone.md) §1 跨表全表。设计原则：能唯一对应到登记册专条的实例才写 `registry_rule`；方向相反、白名单口径不同或登记册无专条的本地规则一律不写 `registry_rule`，并在跨表测试中固定验证。

## 2 prose 三规则补全（与 ADR-0161 的上下游衔接）

上游 v3.4.0 在登记册新增 `lang.plural-men`、`lang.existential-sentence`、`lang.successfully-adverb`（`mode=warn`、`level=warn`、`codes=[]`，由宿主预检出线索、人审裁定），本批将 `prose.rs` 的三条 `None` 分别指向这三个 ID。宿主 `check_output` 侧不因此新增任何判错码，`sep check prose` 仍默认退出 0（`--strict` 升硬）。

## 3 结果与回退

* 试金石与黄金核验见 [results/touchstone.md](results/touchstone.md)。
* 回退：`git revert` 本批代码与黄金期望提交（若参考副本亦回退，按 ADR-0161 回退顺序处理）。
