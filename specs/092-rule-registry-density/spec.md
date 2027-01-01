# specs/092 — 规则登记册接入与密度只读检查（试金石）

- 编号：`specs/092-rule-registry-density`；立项日期：2027-01-01
- 状态：**试金石通过**（2027-01-01：三件主样本＋一件边界样本；`sep check density` 已实现，info-only，不入门禁矩阵）
- 承办：主代理（ADR-0153 子代理规则；本轮未派生）
- 上位：宪法、`rules/08-intent-first.md`、`rules/05/rust-engineering.md`、`rules/02-style.md`、ADR-0033、ADR-0139、ADR-0155

## 0 方向声明（rules/08 §1）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户 2027-01-01：“批准补遗，建立规格过试金石”——按 ADR-0155 把 v3.2.0 规则登记册的破折号密度口径（`punct.dash.density`，默认 info 复核线 6/千字）接入 SEP-CN Rust 侧，只读、只报候选、不判错；先立规格，以 ≥3 件试金石验证。 |
| 目标 | ① 新增 `sep check density [--all] [--registry <路径>] [--min-han N] [路径...]` 只读子命令（info-only，不入门禁矩阵）：读规则登记册 JSON 的 `punct.dash.density` 阈值，按 `dash-scan` 口径统计破折号与量词“一个”密度，输出候选；② 试金石 ≥3 件（action／habermas／imprecise-probabilities）＋1 件边界样本，记录数字与结论；③ 规格、计划、任务与结果入库。 |
| 非目标 | 不把密度检查接入 `--all`／CI 门禁；不改 `rules/02` 语义判定与修复方式；不改提示词、账本、术语库与译文；不以密度计数判错（ADR-0033／ADR-0139 Q5）；不把其余 74 条规则移植为 Rust 实现。 |
| 验收判据 | ① `cargo test -p sep-core density --locked` 4 项通过；② `cargo fmt --all -- --check`、`cargo clippy -p sep-core --all-targets --locked -- -D warnings -D unsafe_code` 通过；③ `sep check density --json zh/a/action.md zh/h/habermas.md zh/i/imprecise-probabilities.md` 退出码 0，三件 `over_threshold=false` 且 `registry_found=true`、`threshold=6.0`；④ 边界样本 `zh/qian-yan/ri-zhi-yu-bian-ji-gui-hua-1.md` 被列为候选且仍退出 0；⑤ `--all` 扫描 2436 件仅 1 件候选；⑥ `sep specs index` 后 `sep check doc-shape` 通过。 |
| 作废条件 | Rust 输出与 Python oracle（`dash-scan` 口径）任一件数字不一致；改成退出码 1 或接入硬门；未留试金石记录即启用门禁。 |
| 约束与代价 | 信息级、不阻断；`state/sep.exe` 需重建后才会带上新子命令（CI 走构建产物）；只读，不改 `zh/` 与规则。 |
| 适用规范基线 | GB/T 15834-2011 §4.10、§5.1.4；ADR-0155；`translation-methodology v3.2.0` `rule-registry.json`（`punct.dash.density`）；`specs/015` dash-scan 口径。 |

## 1 现状与依据

* 上游规则登记册（`rules/reference/translation-methodology/assets/rules/rule-registry.json`，v3.2.0）把破折号拆成四个规则 ID：`punct.dash.form`（形式，warn）、`punct.dash.function`（语义，D-11）、`punct.dash.density`（密度，info，默认 6.0/千 N 单位，basis 引 SEP-CN `specs/015`）、`punct.dash.repair`（回源整句重译）。同时新增 M-42 量词“一个”密度（未校准）。
* SEP-CN 现行口径：`rules/02-style.md` 破折号节制为语义判定，不按个数机械判；`specs/015` 的 `per_1k ≥ 6/千字` 是 `dash-scan` 复核排序线；存量成稿抽测约 1.2–2.3/千字。
* 宿主 `sep-core` 尚无读取规则登记册的检查；`sep check --list-gates` 为 CI 门禁唯一源（ADR-0107）。本轮只增独立子命令，不改 `--list-gates` 与 `--all`。

## 2 设计

1. **只读子命令** `sep check density`（`sep-core/src/checks/density.rs`，CLI 在 `cli/check.rs`）：
   * 读取规则登记册中 `metric == "dash_per_1000"`（或 `id == "punct.dash.density"`）的 `threshold.default`（默认 6.0）；读取失败回退内置默认并在 `data.registry_found=false` 标明。
   * 计数口径与 `specs/015/bin/dash_scan.py` 一致：排除围栏代码块、`>` 引块、`## References（引用注释）`／`## 参考文献` 起头的照录区；`——` 与孤立 `—` 都计入；分母为汉字＋中文标点；同时统计“一个”。`--min-han` 默认 500，过滤极短子文档的候选误报。
   * `--all` 扫 `zh/**/*.md` 并排除 5 个生成物（`zh/SUMMARY.md`、`zh/mu-lu-s.md`、`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`、`zh/PROGRESS.md`）；`--registry` 可指定登记册路径。
   * 输出 `data.files[]`（`path`、`dash2`、`dash1`、`han`、`per_1000`、`yige`、`yige_per_1000`、`over_threshold`）与 `data.candidates[]`（含 `rule` ID）；**退出码恒为 0**（输入缺失除外），不写文件、不进入门禁矩阵。
2. **阈值来源单一**：默认 6.0 来自规则登记册 `punct.dash.density.threshold`，不另写死；如需调整改登记册并同步上游版本，Rust 侧无需改码。
3. **边界**：`over_threshold` 只表示“达到复核线”，不表示判错；语义是否滥用仍按 `rules/02-style.md` 由复核人判定（ADR-0033）。本命令不自动改写。 

## 3 试金石（2027-01-01）

| 样本 | 角色 | dash2 | dash1 | han | per_1000 | yige_per_1000 | over_threshold |
| ---- | ---- | ----- | ----- | --- | -------- | ------------- | -------------- |
| `zh/a/action.md` | 主样本 1 | 54 | 9 | 32007 | 1.97 | 3.22 | 否 |
| `zh/h/habermas.md` | 主样本 2 | 47 | 11 | 40912 | 1.42 | 1.74 | 否 |
| `zh/i/imprecise-probabilities.md` | 主样本 3 | 40 | 3 | 19001 | 2.26 | 3.79 | 否 |
| `zh/qian-yan/ri-zhi-yu-bian-ji-gui-hua-1.md` | 边界样本 | 31 | 3 | 4951 | 6.87 | 0.40 | 是（仅候选） |

* **parity**：四件数字与 Python `dash_scan` 口径逐项一致（同口径独立脚本复算）；`registry_found=true`，`threshold=6.0`，`rule=punct.dash.density`。
* **全量扫描**：`sep check density --all --json` 扫 2436 件（排除 5 个生成物），候选 1 件（即边界样本）；退出码 0。
* **结论**：三件主样本无误报、边界样本按复核线列为候选且不阻断——**试金石通过**。语义复核（`rules/02-style.md`）与“不得按个数判错”不变；该命令保持 info-only，不入门禁矩阵；若后续要升级为门禁，须另立 ADR 并再过 ≥3 件试金石。
* **边界样本语义复核**（2027-01-01）：`zh/qian-yan/ri-zhi-yu-bian-ji-gui-hua-1.md` 为《日志与编辑规划》工作记录，破折号用于列表字段分隔，非译文正文滥用，判 false-positive；不修改正文；详见 [results/dash-review-ri-zhi-yu.md](results/dash-review-ri-zhi-yu.md)。

## 4 任务与提交

见 [plan.md](plan.md)、[tasks.md](tasks.md)；结果见 [results/touchstone.md](results/touchstone.md) 与 `results/touchstone.json`。

## 5 回退

* 代码改动集中在 `sep-core/src/checks/density.rs`、`checks/mod.rs`、`cli/check.rs` 与 `rules/05/tools.md` 一行；整批 `git revert` 即可移除。
* 命令不写入、不改门禁矩阵；回退不影响现有 `--all`／CI。
