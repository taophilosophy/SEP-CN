# 085 — 全量工程审计、原生适配、测试密封化与覆盖率提升任务书（2026-12-25）

* 编号：`specs/085-full-audit-quality-hardening`；立项日期：2026-12-25
* **状态**：已移交 073（2026-12-25 用户指令“把085任务完全移交给073”；2026-12-27 余项入 073 K 组 K1–K3）。原“执行中”状态终止；剩余工作（findings 清单、覆盖率升 ≥80%、剩余缺陷修复）由 `specs/073-residual-consolidation/` 承接记账。移交记录见 `specs/073-residual-consolidation/results/085-handover-2026-12-25.md`。已完成部分：CI 结构修复（fmt 拆独立 job）＋golden 回放纳入 CI＋golden `retired` 机制与 4 例显式退役（`sep golden --all` = 53 例／49 通过／0 失败／4 退役，exit 0）。
* 承办：原主会话已终止；现由 073 会话承办
* 上位：`.specify/memory/constitution.md`、AGENTS.md、`rules/08-intent-first.md`、`rules/06-governance.md`、`rules/05/rust-engineering.md`、`rules/05/judgment-rights.md`、`rules/05/ci-workflows.md`、ADR-0034、ADR-0062、ADR-0120、ADR-0126、ADR-0059
* 关联：`specs/080-coverage-backfill/`（覆盖率门限承接与连续两次绿升门规则）、`specs/078-independent-security-audit/`（安全审计方法与威胁模型）、`specs/084-theme-security-audit/`（子代理分面先例）

## 0 方向声明（rules/08 §1）

### 0.1 用户指令与意图复述

> 用户原话：“对项目进行全量审计，包括不限于功能，安全，标准化，规范化，提高测试覆盖率，尽量避免手动hack等不规范做法。阅读有关源码进行深度原生适配。有问题问我，批准多个子代理，不计成本代价。然后进行全量测试，避免回归问题，再推送，确保把ci跑通，无告警。”
> 四项边界裁定（2026-12-25 AskUserQuestion 作答）：
>
>
> 1. 子代理写入边界：选“审计只读＋补测可写”；
> 2. 审计范围：选“聚焦本仓 SEP-CN”；
> 3. 整改权限：选“授权同步走 ADR 改规则”（仅追加新 ADR、不改旧 ADR；重大规则决策仍先问用户）；
> 4. 覆盖率目标：选“CI 实测 ≥80% 并升硬门”。

意图复述：用户对 `SEP-CN` 本仓做一次覆盖功能、安全、标准化与规范化的全量审计，以阅读 Rust 源码后的深度原生适配取代手动 hack、机械移植补丁与非密封测试，在提升真实测试覆盖率并确保零回归的前提下小步提交推送，使远端 CI 全量跑通且零新增告警。

### 0.2 目标

1. 消除 `main` 当前红灯：修复 `sep-core/src/xref.rs` 的 `cargo fmt --check` 与 `cargo clippy -D warnings -D unsafe_code` 失败，使 `Rust 内核（sep-core）` 恢复全绿，并修复 CI 中 fmt 失败掩盖 clippy/test 的执行结构。
2. 全量审计 `sep-core`（约 8.94 万行、146 个 `.rs` 文件）与 CI 工作流、供应链配置、规则/机器事实源一致性，产出可回源到 `file:line` 的 findings 清单与逐条处置（`CONFIRMED_DEFECT`／`ACCEPTED_RISK`／`FALSE_POSITIVE`／`FIXED`）。
3. *除已确认的测试非密封与假绿：
   * 替换依赖本机不入库目录 `state/t056-ra-fixtures`、`state/t056-ab-fixtures` 且缺失时静默 `return` 的测试；
   * 去除测试辅助函数中抹平差异的补丁式归一（如测试内 `unescape_literal_angles` 遮差）；
   * 解决 `sep golden --all` 在活体仓库根回放导致 4/31 漂移失败（`check_term_pool`、`check_terms`、`mech_audit`、`term_audit`）的问题，并纳入 CI 或明确其测试归属（升门按四件套，涉 R4.3 执行口径走 ADR）。
4. 修复主代理复核确认的功能缺陷、安全缺陷与原生工程问题（硬编码、静默兜底、可触达 `panic`／`unwrap`、路径穿越、SSRF、命令参数注入、资源无上限、非原子写盘、Python 残留生成器标识等）；每处行为修复附“修前红、修后绿”回归测试。
5. 在有效断言前提下提升覆盖率：本地与 CI 行覆盖均 ≥80%，并按 `specs/080` §4 在连续两次 CI 绿后将 `.github/workflows/rust.yml` 的 `--fail-under-lines` 从 60 上调到不高于实测安全余量的目标值。
6. 收工全量验证：本地 Rust 全门（fmt、clippy、test、doc、deny）与 `sep check --all`（29/29）全绿，提交推送后本次触发的远端 CI 工作流全部 `conclusion=success`、code-scanning 开启告警 0、`git log origin/main..main` 为空。

### 0.3 非目标

1. 不修改 `html/` 任何字节（ADR-0062 绝对冻结）；不改动 `en/` 千文件级重转（ADR-0120 未单独获批）。
2. 不改写 `zh/` 译文正文（零信任与禁机械替换 ADR-0048）；不修改 `baseline/`、`tasks/`、`journal/` 的业务内容（除工具自身生成的派生索引或用户另批项）；不触碰并行会话的未跟踪文件（`baseline/xref/eval/issues/*.tsv` 等）。
3. 不重审重写主题仓 `zola-sep` 与壳仓 `taophilosophy.github.io` 的内部实现（仅核对与本仓的构建接口边界）。
4. 不追求 100% 覆盖率，不写无断言／恒真断言的“跑一遍”测试，不用 `#[ignore]`、`cfg` 排除或裁剪统计口径造假覆盖率。
5. 不推翻既有已裁定 `ACCEPTED_RISK` 与安全配置排除（如 `sonar.yml` 已登记理由的 SHA-1 parity 与 fancy-regex 排除、`deny.toml` 白名单）；确有异议列清单报用户裁定。
6. 不重写 git 历史、不 `force push`、不自行部署或修改远端 Release／Tag。

### 0.4 基线钉（rules/05 R10.1，2026-12-25 实测）

| 项目 | 取值 |
| ---- | ---- |
| 开工基点 commit | `e22579c34ed132d5af3cb8538c27e708f84dfcd4`（`sep sync pull` 返回“本地与远端一致”） |
| git 历史深度 | 37 个提交（根提交 `2fa8fe1b` 2026-12-23“仓库重整：保留当前快照，清除历史生成物与大文件”） |
| `rustc -V`／`cargo -V` | `rustc 1.100.1 (20ddd0171 2026-11-25)`／`cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| host triple | `x86_64-pc-windows-msvc`（CI 另含 `ubuntu-latest`） |
| `Cargo.lock` SHA-256 | `d4ca9ccf662cecc63287eccc5c0800652fa3111d34daa644fa16f5f19d30711b` |
| `sep check --all` | 29/29 绿（exit 0） |
| `cargo fmt --all -- --check` | 失败（`sep-core/src/xref.rs`） |
| `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` | 失败（`xref.rs` 5 处：2 处 `needless_borrow`、3 处 `useless_vec`） |
| `cargo test`（跳过 `reassemble_matches_python_fixtures`） | 1260 lib ＋ 36 集成测试全过，0 失败；该 1 项因 `state/t056-ra-fixtures` 12-03 过期快照失败 |
| `sep golden --all` | 27/31 过、4 败（`check_term_pool`、`check_terms`、`mech_audit`、`term_audit`，活根数据漂移所致） |
| 覆盖率（当前测试口径） | 本地行 77.06%（函数 77.45%）；CI run 51715605390 行 75.28%（硬门 60%） |
| 远端 CI（基点） | `checks` 矩阵、CodeQL、Sonar、Scorecard、Markdown 格式均 success；`Rust 内核（sep-core）` failure（卡在格式检查步）；code-scanning／dependabot 开启告警均 0 |

### 0.5 验收判据（二值可执行）

1. `cargo fmt --all -- --check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo test --workspace --locked`（无任何跳过参数）、`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked`、`cargo deny --config deny.toml check` 在本地退出 0；`cargo test` 日志中 0 个测试因本机私有目录缺失而静默 return。
2. `./sep-core/target/release/sep.exe check --all` 输出 `total: 29, passed: 29, failed: 0`（或经 ADR 合法变更后的门禁集全过），`sep check clean`／`sep clean --check --strict` 通过。
3. `sep golden --all`（或替代其职能的密封金样测试集）在干净临时目录与非录制基线下重复运行结果一致（幂等、无活根数据依赖），31 例能力不被静默丢弃；若升 CI 门，四件套（机检谓词、预期命中、幂等证明、一行回退）写入 `specs/085-*/results/gate-four-piece.md` 或 `checks/all.rs` 登记位。
4. 覆盖率：CI `coverage` 作业实测 TOTAL 行覆盖 ≥80%，并在连续两次 CI 绿后 `--fail-under-lines` 上调至 ≤80 的核定值（如实测稳定在 80% 以上则门限升 80）。
5. 所有确认缺陷修复均有对应自动化回归测试（能说明修前失败机理或经独立复算修前红、修后绿），生产代码修改全部由主代理完成并可从提交 diff 复核。
6. 推送后通过 `gh run list`／`gh run view` 核对：本次推送触发的 `仓库一致性门禁（矩阵）`、`Rust 内核（sep-core）`、`CodeQL`、`sonar`、`OpenSSF Scorecard`、`Markdown 格式（矩阵：检查 / 自动修复开 PR）` 全部 `conclusion=success`；`gh api .../code-scanning/alerts?state=open` 计数为 0；`git log origin/main..main` 为空。
7. 审计交付物齐备：`results/findings.md`（或分域 JSON＋汇总 `report.md`）每条含 id、file、line、category、severity、cwe/标准锚、证据、disposition 与处理说明；`specs/README.md` 经 `sep specs index` 重生成且 `sep check doc-shape` 通过。

### 0.6 作废条件（含验收层）

* **测试有效性**：新增测试无断言、断言恒真、或为适配 bug 而断言错误行为 → 该批测试作废（语义留痕层：主代理逐批审读测试断言）。
* **密封性**：测试／golden 结果依赖本机 `state/` 私有目录、本机缓存、未钉定的活体 `tasks/`／`zh/` 内容或未钉 `commit` → 该测试或回放口径作废重做（机检层：在干净临时 clone／沙箱中复跑）。
* **覆盖率口径**：以排除文件、`#[ignore]`、裁剪 `--lib` 等方式抬高百分比 → 作废并回退（机检层：`cargo llvm-cov` 命令行参数核对）。
* **边界越权**：子代理改生产代码、二次扇出、自行提交推送、写 `baseline/`／`zh/`／`en/`／`html/`／`tasks/`／`journal/`／`rules/`／`.github/` → 产物作废，由主代理重做并记入 `results/rework-log.md`（ADR-0034、宪法 I/II）。
* **既有事实源破坏**：`html/` 字节变动、`en/` 未批千文件重写、译文机械替换、误提交并行会话未跟踪文件 → 立即回退该部分并重做（机检层：`git diff` 与 `sep check divergence`）。

### 0.7 适用规范基线（rules/08 §13 筛查结论）

已查 `rules/README.md`“规范性引用标准”节与 `rules/10-standards-clauses.md`：

| 文献 | 登记版本与状态 | 本任务承接条款/落点 | 说明 |
| ---- | -------------- | ------------------- | ---- |
| ISO/IEC 25010:2023 | 现行 Ed.2 | 功能适合性、可靠性（容错/易恢复）、安全性、可维护性（模块化/可测试性）、性能效率 | 仅用于 `sep-core` 工具质量，不用于译文质量；条款级对标不认证 |
| ISO/IEC 25040:2024 | 现行 Ed.2 | 质量评价基线、度量记录与独立复算（R10.1） | 承接于基线表与批次结果表 |
| ISO/IEC/IEEE 29119-1:2022／-2:2021／-3:2021／-4:2021／-5:2024 | 现行 | 测试策略、测试条件/用例/规程记录、结构覆盖与基于风险的测试技术 | 沿用 080 §0.8 口径，落测试计划与用例命名 |
| ISO/IEC/IEEE 12207:2026 | 现行（2017 版已废止） | 验证（Verification）与确认（Validation）过程、质量保证与问题管理 | 承接于修前红/修后绿与独立复算 |
| ISO/IEC 5055:2021 | 现行 Ed.1 | 自动源码质量度量（安全、可靠、可维护维度的 CWE 指标子集） | 用于源码审计缺陷归类锚，不作合规认证 |
| GB/T 38674-2020／GB/T 25000.51-2016 | 现行（38674 复审结论待核） | 安全编程与软件质量要求 | 按 `rules/standards.json` 登记状态引用，未核证处写“候选” |
| GB/T 8567-2006 | 现行 | 工程文档清单与规格文档结构 | 落 `spec.md` 与 `results/report.md` |
| SPDX 3.0.1／SLSA v1.0／NIST SP 800-218（SSDF）／OpenSSF Scorecard／REUSE 3.3／SemVer 2.0.0 | 现行／行业规范 | 供应链钉版、最小权限、SBOM 与 provenance 边界 | 不改 release 链契约，只核 CI 安全纪律 |
| CWE Top 25 (2024)、OWASP ASVS 5.0.0、GitHub Actions Security Hardening、RustSec | 078 §0.8 已检索登记 | CWE-78/22/918/295/502/770/400/248/390 等与本项目 GitHub Actions 规则 | 沿用 078 威胁模型（本地单用户 CLI 为主，联网抓取与 CI 为次，远程可触发加权） |

筛查结论：本任务所有域均已在 `rules/README.md` 登记清单或 078/080 已核证域内命中，无未登记新域、无新增偏离，不宣称“符合/认证”。

### 0.8 子代理授权与操作纪律（ADR-0034 当轮例外，用户 2026-12-25 明确批准并确认边界）

1. **用户批准原文要点**：“批准多个子代理，不计成本代价”；并在结构化提问中选定“审计只读＋补测可写”。
2. **任务边界**：仅限 085 规格范围内的本仓审计与测试补测。子代理不得二次扇出（不得再调 `Agent`／`Task`／workflow 扇出）。
3. **可写文件面（白名单，逐个代理在派发提示词中写明具体文件，互不重叠）**：
   * 被明确分配的若干 `sep-core/src/<模块>.rs` 中**既有的或新建的 `#[cfg(test)] mod tests` 测试块**（严禁改动文件内任何非测试代码、imports 若仅测试所需须置于测试模块内）；
   * 分配给该代理独占的 `sep-core/tests/audit_<域>.rs` 新测试文件；
   * 分配给该代理独占的审计报告文件 `specs/085-full-audit-quality-hardening/results/audit-<域>.md`（及同名 `.json`）。
4. **禁写清单**：一切非测试生产代码；`baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`rules/`、`.github/`、`Cargo.toml`、`Cargo.lock`、`deny.toml`、根配置与其他代理未分配的文件；发现并行会话未跟踪文件不得触碰或清理。
5. **git 与进程纪律**：子代理不得执行 `git add`、`git commit`、`git push`、`git checkout`、`git restore`、`git reset`、`git clean`、`git stash`；由主代理统一审查 diff、整合与提交推送（ADR-0059）。禁止用 `python`／`py` 写分析或改写脚本（ADR-0126 零 Python 面与本轮原生要求）。测试运行只用 `cargo test --locked`（限定自身测试目标或过滤词）与只读命令；子代理不运行 `cargo llvm-cov`（避免合并 profile 冲突）。
6. **缺陷报告而非带病测试入树**：子代理测试若暴露生产缺陷，**不得留下导致测试套件失败的用例**，也不得改生产代码或把断言改成迎合 bug；应把最小复现代码、输入输出与失败栈写进自己的 `audit-<域>.md`（标 `CONFIRMED_DEFECT` 候选），主代理复现后连同生产修复一起落地回归测试。
7. **验证与重做**：所有子代理产物须经主代理回源复核与 `git diff` 审查后才计入质量门；凡无来源核对或无主代理复核记录的产物不计入验收，必要时按 ADR-0034 重做并登记。

### 0.9 手段与试金石说明

本轮不引入新第三方 Rust 依赖（不改 `Cargo.lock`）、不引入新 CI 白名单工具、不写 Python 脚本；测试与沙箱化复用现有 `std::fs` 临时目录（pid＋原子序号＋纳秒）、`serde_json` 与仓库既有 fixture 机制。若对 `golden` 回放机制做沙箱化改造（改变写盘隔离或基线读取方式），按 R10.2／rules/08 §10 先取 **≥3 个代表性案例**（含 1 个当前失败例如 `check_terms`、1 个含动态字段例、1 个无文件依赖纯函数例）做试金石验证，论证“为何此手段、替代方案（只删测试／只录新期望／沙箱重放）、替换条件”并写入 `results/touchstone-golden.md`。

## 待裁项（2026-12-25，073 会话经用户转达登记；083 代记）——**2026-12-26 全部已结，无遗留**

> 本节三条原为 085 的待裁项，现均已落定，**保留原文备查、不再构成待裁**：
>
> - **原第 1 条（golden 退役 vs 取回）**：用户 2026-12-25 **改裁为“接受退役，撤回取回”**；四例 `retired: true` 连同 CI 改造已提交 `10d36e4f`，073 侧取回的三个输入文件已撤除。原条目按用户 2026-12-26 指令删除（避免与改裁并存误导）。
> - **原第 2 条（全局重排归属）**：1,030 件 `.md` 重排已**全数 `git checkout` 还原**，冻结面 257 件与 3 个命令副作用文件一并还原（`10d36e4f`）；根因与防复发死规定见 `rules/adr/0133-markdownlint冻结面与fix适用范围死规定.md`。
> - **原第 3 条（`baseline/xref/texts/` 253 件被改）**：已还原，`sep check xref` 由 602 违规→**0**（`d8bf0db1` 台账合并后实测）；ADR-0133 §2.1 已把该目录列入冻结面（globs＋ignores 双排除）。

1. **全局 Markdown 重排的归属与影响**（已结，见上）：工作树 1,285 个 `.md`（mtime 13:14，`-`→`*`／删多余空行／裸 URL 包 `<>`）＋ 16:16–16:39 的 `sep-core/src/golden.rs`、`sep-core/src/progress.rs`、`tools/golden/cases/*/meta.json`、`.github/workflows/rust.yml` 未提交改动，083 会话确认**非其所为**（083 最后提交 `e4ceb512` 12:45，此后仅子代理写 4 个 issues TSV＋state JSON）。073 来函疑为 085 会话未提交遗留，**待 085 会话确认**；该脏态已致 `sep check --all` 24/29、golden 8 红，须由所属会话尽快收敛（提交或还原）。
2. **重排波及 `baseline/xref/texts/` 253 件**（已结，见上）：致 `sep check xref` 报 602 违规（`norm_sha256` 不符）。按 Q16“归档文本保持原样不改”（ADR-0132），重排必须排除 `baseline/xref/texts/` 或将其还原。

