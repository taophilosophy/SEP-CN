# specs/094 — 规则登记册下沉宿主检查器（批次 1 prose 语言族）

- 编号：`specs/094-rule-registry-prose`；立项日期：2027-01-01
- 状态：**批次 1 已实现，试金石通过**（style／punct 留批次 2／3）
- 承办：主代理（本轮未派生）
- 上位：宪法、`rules/08-intent-first.md`、`rules/02-style.md`、ADR-0033、ADR-0155、ADR-0156、ADR-0158、`specs/092-rule-registry-density`

## 0 方向声明（`rules/08-intent-first.md` §1）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户 2027-01-01“全部复核后批准”：按建议 3 把规则登记册的阈值与规则 ID 下沉到 SEP-CN 宿主检查器，单独开规格、按规则族逐批迁移，并经 ≥3 样本试金石后不改门禁。 |
| 目标 | ① 新增共享只读登记册加载器 `sep-core/src/rule_registry.rs`（默认路径 `rules/reference/translation-methodology/assets/rules/rule-registry.json`）；② `sep check prose` 从登记册读取 `lang.sentence-length.threshold.default`（缺失回退 70，`data.registry` 标明 `found`／`path`／`long_sentence_threshold`）；③ 建立 11 条 prose 规则到登记册 ID 的跨表，已确认的 8 条在 issue JSON 输出 `registry_rule`，无直接对应者留空；④ 试金石 ≥3 件证明既有告警计数与退出码不变；⑤ 单测覆盖加载错误、阈值覆盖与未映射规则。 |
| 非目标 | 本批不改 `style`／`punct`（排批次 2／3）；不改 `sep audit grammar` 既有 `check_file` 默认阈值；不改任何阈值数值、警告级别、退出码与门禁矩阵；不改规则登记册、参考副本与 `rules/02-style.md` 语义判定。 |
| 验收判据 | ① `cargo test --locked -p sep-core --lib prose`（18 项，含 `checks::prose::tests` 12 项）与 `cargo test --locked -p sep-core --lib rule_registry`（2 项）通过；② `cargo fmt --all -- --check`、`cargo clippy -p sep-core --all-targets --locked -- -D warnings -D unsafe_code` 通过；③ `sep check prose --json zh/a/action.md zh/h/habermas.md zh/i/imprecise-probabilities.md` 退出码 0、告警数 9／138／7 与改动前一致，`registry.found=true`、`long_sentence_threshold=70`；④ 临时登记册阈值 10 的夹具能改变长句判定并带 `registry_rule=lang.sentence-length`；⑤ `sep specs index --check`、`sep check doc-shape`、`sep check doc-size`、`sep check python-zero` 通过；⑥ `tools/golden/cases/check_prose/expected.json` 重录并 `sep golden --all` 49/49 通过。 |
| 作废条件 | 任何既有 prose 告警计数或退出码变化；误把未映射规则写入 `registry_rule`；登记册缺失时引发 prose 恒红或静默改阈值（应回退 70 且 `found=false`）；未经新 ADR 就把本批接入硬门。 |
| 约束与代价 | 登记册缺失/损坏时 `check prose` 回退内置 70（`registry.found=false`），保持离线可跑；`plural-men`／`exists-there`／`chenggong-de` 暂无直接登记册对应，留待上游补规则或后续批次，不强行映射；阈值单源仍在登记册，后续调值无需改 Rust 代码。 |
| 适用规范基线 | `translation-methodology v3.2.1` `rule-registry.json`（`lang.sentence-length` 70、`lang.de-chain`、`lang.passive`、`lang.weak-verb`、`deeuro.d-*`）；ADR-0155／0156；GB/T 15834-2011；`rules/02-style.md`。 |

## 1 现状与依据

* 规则登记册 `rule-registry.json`（v3.2.1，75 条）已是 translation-methodology 检查器的单一事实源；SEP-CN 侧此前只有 `sep check density` 读取 `punct.dash.density`（specs/092），`sep check prose` 仍把长句阈值 70 写死在 `check_line`，issue 仅有本地 `rule` 名（`long-sentence` 等），无法回溯登记册 ID。
* 本批按“规则族逐批迁移”先做 **prose 语言族**：它只涉及阈值（`lang.sentence-length`）与规则身份映射，不改判定算法，风险最低，适合作第一批试金石。`style`（体例）与 `punct`（GB/T 15834 十七种）规则面更广，留批次 2／3 逐条建跨表后迁移。
* `sep audit grammar` 复用 `prose::check_file`；本批保持 `check_file` 默认 70 不变（`check_file_with` 供 `sep check prose` 传入登记册阈值），不改变 q3 语法审计输出。

## 2 设计

1. **共享加载器** `sep-core/src/rule_registry.rs`：
   * `RuleRegistry::load(root, rel)`／`load_path(path)` 只读解析 JSON；要求 `rules` 为数组、每项有非空唯一 `id`；读取 `family`／`title`／`mode`／`level`／`metric`／`threshold.default`／`codes`。
   * 提供 `find(id)` 与 `threshold_default(id)`；错误显式返回（读失败／JSON 非法／缺 `rules`／非对象／缺 id／id 重复），由调用方决定回退或报错。
2. **`sep check prose` 阈值读取**：
   * 读取 `lang.sentence-length` 的 `threshold.default`（合法值 ≥1 时四舍五入为整数，否则回退 70）；`data.registry` 增 `{path, found, long_sentence_threshold}`。
   * 登记册缺失或损坏不阻断：回退 70 并置 `found=false`；不改变退出码契约（默认 0，`--strict` 有 issue 为 1，输入缺失为 2）。
3. **规则 ID 跨表**（`REGISTRY_CROSSWALK`，11 条；8 条已确认，3 条留空）：

| 本地 `rule` | 登记册 ID | 说明 |
| --- | --- | --- |
| `long-sentence` | `lang.sentence-length` | 阈值驱动（默认 70） |
| `passive-bei` | `deeuro.d-2` | 被动与受事 |
| `weak-verb` | `lang.weak-verb` | 弱动词＋抽象名词 |
| `de-chain` | `lang.de-chain` | 定语链／“的” |
| `as-one` | `deeuro.d-7` | 量词与冠词 |
| `dang-shihou` | `deeuro.d-5` | 介词与框架 |
| `tense-adverb` | `deeuro.d-9` | 时态与体貌 |
| `conj-he-verb` | `deeuro.d-8` | 连词与并列 |
| `plural-men` | — | 暂无直接对应，留待后续 |
| `exists-there` | — | 暂无直接对应，留待后续 |
| `chenggong-de` | — | 暂无直接对应，留待后续 |

   * issue JSON 保留原有 `path`／`line`／`rule`／`detail`，仅当跨表有值时才增 `registry_rule`；不写空值、不伪造对应。跨表单测断言所有已填 ID 均存在于仓库登记册。
4. **测试**：`rule_registry` 2 项（真实登记册读取＋缺文件／坏 JSON／缺 `rules`／重复 id）；`prose` 原有 10 项＋新增 2 项（跨表目标存在、临时登记册阈值 10 改变长句判定并带 ID、未映射 `plural-men` 不写 `registry_rule`）。

## 3 试金石（2027-01-01）

| 样本 | 改动前 issue 数 | 改动后 issue 数 | 退出码 | registry.found | long_sentence_threshold | registry_rule 分布 |
| --- | ---: | ---: | ---: | --- | ---: | --- |
| `zh/a/action.md` | 9 | 9 | 0 | true | 70 | `lang.weak-verb` 4、`lang.sentence-length` 3、`lang.de-chain` 2 |
| `zh/h/habermas.md` | 138 | 138 | 0 | true | 70 | `lang.de-chain` 71、`deeuro.d-2` 2、`lang.sentence-length` 33、`lang.weak-verb` 32 |
| `zh/i/imprecise-probabilities.md` | 7 | 7 | 0 | true | 70 | `lang.sentence-length` 4、`lang.de-chain` 2、`lang.weak-verb` 1 |

* 三件主样本计数与退出码完全不变；全部 issue 均映射到登记册 ID（无未映射规则命中）。结论：**批次 1 试金石通过**。
* 反向对照：临时登记册阈值 10 时 20 字句由不报转为报 `long-sentence`，`registry_rule=lang.sentence-length`；无登记册时回退 70 且 `found=false`；`plural-men` 不写 `registry_rule`。
* **黄金回放**：输出新增 `registry_rule` 与 `registry` 属有意的 JSON 扩展；重录 `tools/golden/cases/check_prose/expected.json`（同批 9 条 issue 的 `rule`／`detail` 不变，仅增字段与 `registry` 元数据），`sep golden --all` 53 例／49 active 全通过、0 失败。

## 4 任务与结果

见 [plan.md](plan.md)、[tasks.md](tasks.md)、[results/touchstone.md](results/touchstone.md)。

## 5 回退

* `git revert` 本批提交（`rule_registry.rs`、`prose.rs`、`lib.rs`、`rules/05/tools.md` 一行、本规格与 ADR-0158）；登记册与参考副本不动，既有 prose 行为不受影响。
