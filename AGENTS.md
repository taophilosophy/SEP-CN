# AGENTS.md

本文件是 AI 编码代理在本仓库工作的**入口指针**：只放仓库定位、规范层级、按任务必读与硬约束，规则正文一律以 `rules/` 为准。仓库是《斯坦福哲学百科全书》（Stanford Encyclopedia of Philosophy, SEP）简体中文翻译项目：GitBook 格式，辅以 Zola 阅读站（构建壳 taophilosophy.github.io）。

> 历史注记：本文件曾误植另一项目（UNIX 书翻译）的规范全文，2026-10-27（ADR-0001）改写为入口指针。

**当前工程治理（2026-12-03 已开工）**：Rust 项目结构、缓存／构建／产物／清理、标准对标与全面 Rust 化；自 2026-12-04 起剩余任务并入 `specs/073-residual-consolidation/` 收尾（任务正本与计数以该任务书为准），Python 面已清零（ADR-0126）。Rust 约束正文见 `rules/05/rust-engineering.md`；本文件只做入口指针。

## 规范层级（冲突时上位覆盖下位）

1. **项目宪法** `.specify/memory/constitution.md`：零信任、可追溯、单一事实源、流程先行、抓取失败显式化、体例即契约、知难行易。
2. **全局规则** `rules/`：宪法的操作性展开；修订走 `rules/adr/`（ADR 只追加，取代链完整）；存放位置见 `rules/README.md` 的规则地图。
3. **参考方法论** `rules/reference/`：engineering-doctrine，不具约束力，采纳进 `rules/` 才生效。
4. **工程规格** `specs/<NNN>-*/`：规格、任务书（如 070 W6）、契约（`contracts/cli.md` 职责权属）与执行记录。
5. **访客说明** `README.md`。

## 按任务类型的必读

| 要做什么 | 先读 |
| -------- | ---- |
| 收到新指令、需求含糊 | `rules/08-intent-first.md`：先复述目标、非目标与验收判据，再选手段；含糊先问不猜 |
| 翻译、校对词条 | `rules/04-translation-workflow.md`（任务先行，状态机禁跳步）、`rules/02-style.md`、`rules/03-terminology.md`（含正反误用手册）、`rules/07-academic-norms.md`（含缺陷分类 A–D） |
| 改目录、标题、结构 | `rules/01-repository-structure.md`：`zh/SUMMARY.md` 唯一数据源；词条为 `zh/<letter>/<slug>.md`（ADR-0009）；`zh/mu-lu-s.md` 为手编分类目录 |
| 接入新词条、更新任务 | `specs/001-sep-sync-pipeline/contracts/cli.md` 职责权属表：`sep catalog summary-add` 唯一入口；`sep compare` 产出变更文件后先按 ADR-0151 分级，仅 T6 置空重译（done 件 `sep task reopen --reason ...` 后接 `sep task clear`、在途件 `sep task reopen --upstream-sync --reason ...` 后接 `sep task clear`、无账件 `sep task create --from`，现行 CLI 无 `--clear` 旗标，ADR-0050/0051/0151、ADR-0163） |
| 提交、用工具、CI | `rules/05/index.md`、`rules/05/ci-workflows.md`、`rules/05/tools.md` |
| Rust 工程改动／构建／缓存／CI／脚本迁移 | `rules/05/rust-engineering.md`（唯一正文）、`specs/070-full-rust-migration/ren-wu-shu-rust-engineering.md`（任务正本与 Q1–Q8）、`rules/10`、`sep-core/README.md` |
| 贡献、安全、发布与开源治理 | `CONTRIBUTING.md`、`.github/SECURITY.md`、`CODE_OF_CONDUCT.md`、`LICENSE`、`CHANGELOG.md`／`GOVERNANCE.md`（T064 建） |
| 标准与合规 | `rules/10-standards-clauses.md`、`rules/standards.json`、任务书 §2；Q3 A：条款级对标，不认证，未核证不得写“符合” |
| 引入新手段、新工具、新脚本、新写回流程 | `rules/08-intent-first.md` §10：先选 **≥3 件**试金石＋回源定性＋论证留痕（为何此手段／替代方案／替换条件）；样本不过即停（ADR-0039） |
| 过程符合性、信息项凭证、评审与度量 | `rules/09-process-standard.md`（ADR-0044） |
| 修订规则、批量与破坏性动作、多会话协作 | `rules/06-governance.md`、`rules/adr/` |

## 开工与收工

开工（每会话按序做完）：

0. **方向确认**：按 `rules/08-intent-first.md` 复述用户到底要什么，写清目标、非目标与验收判据；含糊先问不猜，禁止猜着做；动笔前按 `rules/08` §13 筛查适用标准文献（知难行易的重要体现，ADR-0042）；**若本轮采用新手段（新脚本／新工具链／新写回流程），先按 §10 列试金石件（≥3）并写入方向声明**。
1. **基点核对**：`git log --oneline -5`、`git status`；开工先 `sep sync pull`（判弃自检实拦，ADR-0028；T068 已迁），落后不干活。双机克隆任一机可做全部工作（定岗取消，ADR-0066 收编 2026-11-16 裁定）。**查 CI**（ADR-0135）：`gh run list --branch main --limit 8` 看 main 最近一次“Rust 内核（sep-core）”与“仓库一致性门禁（矩阵）”的结论，main 红则先修红再做新工作；把红项归因为“非本次引入”时须同时登记承接人与复核点，不得只写“以 CI 为准”。
2. **读规则地图**：`rules/README.md` 的规则地图与快速判例。
3. **跑门禁**：`sep check --all`（门禁清单以 `--list-gates` 为准，应全绿；本文件不复制项数）。涉及 Rust 时另跑 `cd sep-core && cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo deny check`；`sep check --list-gates` 是 CI 矩阵唯一事实源。改过 Rust 源码或新增门禁后须先重建二进制再跑（旧二进制看不见新门）；`--all` 含 `golden` 门（黄金回放，ADR-0135）。
4. **看进度与任务**：`zh/PROGRESS.md`、`sep task show <slug>`。

收工：复跑相关检查器；相关文件提交并推送（中文一行信息；提交即推，ADR-0059）；`git log origin/main..main` 为空；不留半成品。**新增根级目录、迁移冻结面或改检查器遍历范围的提交，推送前必跑 `sep check --all`（含 `golden` 门），推送后核对远端 CI 结论**（ADR-0135）。推送后站点更新走壳仓触发（ADR-0064，2026-12-26 按实际链路校正）：壳仓 `deploy.yml` 的定时档每 6 小时（UTC 00:17／06:17／12:17／18:17）开 320 分钟窗口、每 5 分钟轮询 `docs` 与 `themes/zola-sep` 子模块远端 `main`，有新指针才提交（`[skip ci]`）并先跑质量前置（`quality.yml`）再构建部署；手动两档 `gh workflow run -R taophilosophy/taophilosophy.github.io deploy.yml`（默认 `sync_docs=true`＝先拉取上游再构建；`-F sync_docs=false`＝不动指针按当前指针重建成站）；壳仓 `push main` 也会先过质量前置再部署触发提交（push 不再顺手拉上游）；`deploy_bump` 未恢复。

## 硬约束速览

| 约束 | 要点 | 权威 |
| ---- | ---- | ---- |
| 知难行易 | 先明确方向与验收判据，再选手段；工具与文档篇幅都不是完成证据 | `rules/08-intent-first.md`、宪法 VII |
| 零信任 | 既有中文译文不作底稿或修改依据；可疑处回 `en/`、`html/` 核对；成品可回溯到英文源版本钉（pubinfo、存档版名、SHA-256） | 宪法、ADR-0027 |
| 主代理单干 | 禁止调用子代理（`Agent`、`Task` 及 workflow 扇出）与多子代理扇出；当轮例外须用户显式批准并写明范围；**常设例外两处**：073-I（AZ 遍历）只读裁定切片（ADR-0136）与 083 J 组（多语种译本对照）只读通读切片（ADR-0138）——子代理只写 `state/` 草稿，经 `sep slice verify-az`／`verify-xref` 校验与边界审计，写库／并账仍由主代理单线程并逐条核对；**个数不设上限、资源自适应调度**；073 关闭即失效（ADR-0153） | ADR-0034、ADR-0136、ADR-0138、ADR-0153、`rules/06-governance.md` |
| Rust 禁 unsafe | 一律禁止 `unsafe`；crate 级 `#![forbid(unsafe_code)]`＋根 `Cargo.toml [workspace.lints.rust]`＋CI `clippy -D unsafe_code`，违者即红 | 用户 2026-11-30 全局要求；`rules/05/rust-engineering.md` §4 |
| LLVM 原生工具链 | Windows 一律 `x86_64-pc-windows-gnullvm`＋llvm-mingw（clang 驱动 + lld）；**禁 MSVC 工具链**（不装／不用 BuildTools，不用 msvc 目标）；**不引入 GNU 工具**（不装 gcc／binutils／MSYS2）；本机 rustup 默认 host 为 gnullvm、仅保留滚动 stable；CI Windows 腿装钉版 llvm-mingw | 用户 2026-12-26 铁律；ADR-0134、`rules/05/rust-engineering.md` R2.5／R2.6 |
| Rust 工程治理 | Q1 A：Tier A＋B；Q2 B：CI 白名单仅格式／分析／PDF；Q3 A：标准条款级对标不认证；Q4 C：workspace＋lib＋bin；Q5 C：滚动 stable、不钉版本；Q6 B：SPDX 3.0.1＋attestation＋checksum；Q7 C：预算从宽档；Q8 A：第三方 Rust 辅助工具允许（钉版／理由／可替换，不进 CI 白名单）；缓存／产物／清理有预算；W6（T063–T070）自 2026-12-04 起并入 `specs/073-residual-consolidation/` 收尾，Python 面已清零（ADR-0126）；状态以 073 任务书为准 | `rules/05/rust-engineering.md`、073 任务书 |
| 单一事实源 | 结构 `zh/SUMMARY.md`、术语 `baseline/termbase/terms.tbx`、人名 `baseline/termbase/persons.tbx`（`zh/shu-yu-biao.md`／`ren-ming-biao.md` 为 `sep termbase render` 装配产物，禁手改）、版本 `baseline/`、任务 `tasks/`、标准 `rules/standards.json`；不一致时修弱势方 | ADR-0106、ADR-0012 |
| 流程先行 | 动笔前先建任务；术语经 `sep termbase` 写入 TBX 并 `sep termbase render` 后使用；每步留 `evidence` | `rules/04`、`rules/03`、ADR-0106 |
| 提交纪律 | 小步提交、中文一行信息、只提交相关文件、直接提交 main；**提交即推**（自动 push；推前 fetch，落后先 pull --rebase；禁 force）；收工核对 `git log origin/main..main` 为空 | `rules/06`、ADR-0026、ADR-0059 |
| 抓取失败显式化 | 4xx／5xx／超时退避重试并记录最终状态，禁止静默跳过；不设最小请求间隔（ADR-0069） | `rules/05` |
| 抓取完整性 | 词条包内被引用资产必须齐备；`sep fetch audit` 闭包迭代至不动点，缺件自动补抓 | `sep fetch audit`、`rules/05` |
| 更新流程 | `sep fetch catalog` 检测漂移，`sep compare` 产出变更文件，先按 ADR-0151 分级（仅 T6 全量置空：done 件 `sep task reopen --reason ...` 后接 `sep task clear`、在途件 `sep task reopen --upstream-sync --reason ...` 后接 `sep task clear`，现行 CLI 无 `--clear` 旗标；无账件 `sep task create --from`；ADR-0163），证据 `changes:` 开头；ADR-0050/0051/0151，置空后全量重译走 retranslate 链；**`html/` 原始 HTML 绝对冻结（ADR-0062）**——与原始钉逐字节一致，文字与格式层一律不改；文字缺陷入全局勘误表（`baseline/en-errata/en-errata.md`，ADR-0076）并在中文译文加译注，格式问题走 `baseline/en-patches/` 补丁池（一补丁一文件，转换层应用，命中计数硬校验）；`en/` 是 `html/` 的 Markdown 转换镜像（忠实转换，上游错字照录）；`en/` 与钉不一致未登记即门禁红（ADR-0045） | `specs/001-sep-sync-pipeline/contracts/cli.md`、`rules/adr/0062-*.md` |
| 结构形态 | 词条 `zh/<letter>/<slug>.md`，别名链目标；集群占位母行为无链接分组行（不指向文件）；`en/<letter>/<slug>.md` 为 `html/` 原文的逐字符镜像 | `rules/01`、ADR-0009、ADR-0057 |
| 单体文件 | 叙事、规则、规格类 md 超 1000 行或 100 KB 必须按文件夹拆分（登记册与生成物豁免） | ADR-0004、`sep check doc-size` |
| 根目录白名单 | 根层只放白名单条目；散件归 `script/`（本地）、`state/`（运行态）或 `specs/<NNN>-*/` 的 `bin`、`results` 子目录；新增根级条目走 ADR | ADR-0023、`sep check junk` |
| 批量改写 | 写回前置门（残余不为 0 禁止写回）、幂等、逐行身份追踪、改写前强制基线还原；**把译法套进正文不属于批量改写** | `rules/05` |
| en 千文件变动 | 一次操作／批次写入或重写 `en/**/*.md` 达到或超过 1000 件，或启动覆盖全部 `en/` 的重转，必须先询问用户并取得明确批准；不得拆批规避，批准不继承 | ADR-0120 |
| 术语落地 | 一致性以概念为单位、条目主题优先（同形不同义分行）；差异先定性 D1–D5 再处置，告警三出口；**禁机械替换**（回源逐句改）；涉译法抉择或登记改动须联网查证留凭证；**审定／GB 标准库引用须配对、库名如实**（模糊命中不构成凭证；机检口径与引证库名如实核验，ADR-0088/0089/0090）；非英语原文查无留“—”为终态，检查器输出为提醒（ADR-0087） | `rules/03`、ADR-0048、ADR-0087/0088/0090 |
| 检查 | `sep check --all`（门禁清单以 `--list-gates` 为准，应全绿）；定点 `sep check academic --docs <路径> --strict`；Rust 侧 `cargo test/clippy/deny` 与 `sep check --list-gates`；推送后 CI 为最终裁判 | `rules/05` |
| 开源与学术 | 目标态：贡献／安全／行为准则／许可／变更日志／治理文件齐备（CHANGELOG／GOVERNANCE 由 T064 建）；标准引用按 `rules/03` 核证，条款级对标不认证，禁止“未核证即符合” | `CONTRIBUTING.md`、`.github/SECURITY.md`、`rules/10`、任务书 §2 |
| 体例归一 | s2.4 三轴（术语＋体例＋勘误）：尾序 canonical（`脚注` 恒末位，`译者注释` 可选末节）、编号 `N.` 点号式与原文一致、H1 中英题＋作者括号、pubinfo 引块、勘误承载＝译者注释节（圈号锚点连续编号，句内括注为过渡形态）；空白类告警；判定权只读、规则所有权单表 | `rules/04`、`rules/05`、ADR-0063/0065 |
| Markdown lint | 中英共用规则面，以 `.markdownlint-cli2.jsonc` 为准；官方现行规则除 `MD013`／`MD024`／`MD026`／`MD033`／`MD036`／`MD043`／`MD044`／`MD045`／`MD053`／`MD059` 外从严启用（内容层规则按用户裁定关闭，上游没有描述的不强制生成；`MD053` 与 `[^脚注]` 定义冲突）；`MD060` 用 `compact`＋`aligned_delimiter`（CJK 记 2）；中文另过 `md-padding`＋`autocorrect`；`en/` 不通过项改转换器或打补丁，禁为 en 关规则 | ADR-0121、`rules/11`、`rules/05/tools.md` |
| 派生保真 | `yuanwen` 文字 ≡ `en`（I2 重放等值、I3 词元流等值），唯一合法偏离是格式补丁（准入谓词＋命中计数＋勘误表双向追溯）；禁手改产物 | ADR-0062/0063、`rules/05` |
| 知难行易落实 | 批量批次开工先立卡钉基准、列作废条件；新手段先 **≥3 件**试金石＋回源定性（§10）；自报完成须独立复算；返工先归因登记，同缺口二发升级防线 | ADR-0039、`rules/08` §9–12 |

## 现状与进度

阶段、计数与主战场一律看 `zh/PROGRESS.md`（`sep progress` 生成）与 `specs/005-translation-campaign/session-handoff.md`（开工卡：status、next、claim）；**本文件不复制数字**（ADR-0015）。多机克隆与同步协议（定岗已取消，ADR-0066；只经 `origin/main` 同步）见 `rules/06-governance.md` 的多机并行一节。Rust 工程治理（W6，T063–T070）的裁定看 `specs/070-full-rust-migration/results/w6-rulings.md`，剩余执行项已自 2026-12-04 起并入 `specs/073-residual-consolidation/`（状态以该任务书为准）；约束正文见 `rules/05/rust-engineering.md`；Python 面已清零（ADR-0126）。
