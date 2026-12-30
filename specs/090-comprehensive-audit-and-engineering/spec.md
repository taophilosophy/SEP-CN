# 090 SEP-CN 全量审计与 Rust 工程治理（二）

- 编号：`specs/090-comprehensive-audit-and-engineering`；立项日期：2026-12-31
- 状态：已完成（2026-12-31；证据见 `results/implementation-log.md`，审计台账见 `results/audit-2026-12-31.md`）
- 上位：宪法、`rules/08-intent-first.md`、`rules/05/rust-engineering.md`、ADR-0108/0111/0126/0134/0135/0146/0147
- 基点：`origin/main`＝`7754b39c`（隔离工作树 `SEP-CN-wt090`，分支 `audit090`）
- 并发边界：原工作区存在另一会话未提交 WIP（`checks/all.rs`、`cli/check.rs`、`relations.rs`、`yuanwen/*`、`en/*` 等），本轮只读不改、不代提交；本轮改动全部在隔离工作树完成，经 fast-forward 推送 `origin/main`。

## 0 方向声明（rules/08 §1）

### 0.1 意图复述

用户要求：对 SEP-CN 当前项目做全面、逐项、可复核的深入审计（代码及所有相关文档、逐模块逐文件、交叉验证），每条问题记录位置、证据、严重程度、影响范围、修复建议；实施后跑构建与回归、提交推送、验证 CI；按开源规范、行业规范、软件工程理论与国家/国际标准优化 Rust 项目结构与工程管理，重点加强缓存管理、构建管理（依赖与编译产物）与垃圾清理，明确各环节目标、适用范围与验收标准；对既往全部相关内容重审。

### 0.2 目标 / 非目标

目标：

1. SEP-CN 全量审计：`sep-core` 全部 Rust 源码、`.github/workflows`、`rules/**`（含 ADR）、根级治理文档、`baseline/` 机器契约、`tools/`；`specs/` 全部 89 个目录逐文件清点＋全部 Markdown 自动一致性扫描与重点人工核对；`zh/` 译文只做结构与机械一致性抽查（不审译文语义、不重译）。
2. 复核 089 台账 64 条，纠正结论、补漏并回填处置状态。
3. 实施可验证的整改（见 §2 工作包），保持 CLI 名／参数／退出码／JSON 键向后兼容（只增不删）。
4. 缓存／构建／清理治理落地：`rules/clean-policy.json` 单源、CI 只缓存 registry、周净构、发布件体积告警、模块拆分与可见性收窄。
5. 回归：`cargo fmt --all -- --check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo test --locked`、`cargo build --release --locked`、`sep check --all`、`sep golden --all`；推送并核对远端 CI。

非目标：

- 不改 `html/` 冻结面；不手改 `en/` 镜像、不重译 `zh/` 译文、不改 TBX 词条数据与翻译任务账。
- 不碰并发会话 WIP 文件；不 stash／reset／force。
- 不声称标准认证；不引入 `unsafe`、MSVC／GNU 工具链、构建期 Node 依赖。

### 0.3 验收判据（可执行二值）

| 领域 | 判据 |
| ---- | ---- |
| 审计交付 | `results/audit-2026-12-31.md` 落盘：每条含位置、证据、严重度、影响、修复建议、状态；覆盖清单覆盖 89 个 specs 目录与全部 Rust/CI/规则文件 |
| 结构与工程 | `rules/clean-policy.json` 为唯一策略源且单测校验磁盘一致；`[profile.dev]`、workspace `proptest` 落地；>2000 行非 WIP Rust 文件全部为目录模块；内部项默认 `pub(crate)`；`cargo metadata --no-deps` 正常 |
| 构建回归 | `cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo test --locked`、`cargo build --release --locked` 全绿；`sep check --all` 全绿；`sep golden --all` 49 活跃案例全过 |
| CI／缓存 | `rust.yml`／`checks.yml` 只缓存 cargo registry 且键含工具链与配置指纹；`netbuild-weekly.yml` 存在且 YAML 合法；`release.yml` 有 tag 校验；`format.yml` 排除冻结面；工作流全部 YAML 可解析 |
| 清理 | `sep clean --cache --json` 含 `outside[]`、`envelope.warnings` 可接收超预算告警；`sep clean --check --strict` 干净仓库 exit 0；junction 负控测试通过 |
| 提交与 CI | 改动提交并推送到 `origin/main`；远端 Rust 内核、一致性矩阵、Markdown、CodeQL、Scorecard 全绿（或如实报告红项与归因） |

### 0.4 作废条件

- 混入并发 WIP；破坏向后兼容；门禁假绿（放宽判据、负控失效）；改动 `html/`、`zh/` 译文或 TBX 数据；未跑门禁即自报完成。

### 0.5 用户裁定（逐题确认，2026-12-31）

| 编号 | 议题 | 裁定 |
| ---- | ---- | ---- |
| D1 | 并发 WIP | 隔离工作树实施；只提交己方文件；WIP 只读 |
| D2 | 审计范围 | 仅 SEP-CN 全量（不重审 Thorndike／zola-sep／壳仓，仅跨仓契约交叉核对） |
| D3 | 089 遗留 | 全部纳入复核与整改，涉 WIP 文件条目保持只读记录 |
| D4 | 发布件 10 MiB 预算 | 先裁剪、不达标再经 ADR 调整预算，不静默放宽 |
| D5 | 子代理 | 本轮豁免仅限只读切片；主代理负责全部写入、复核、提交 |
| D6 | 结构治理深度 | 深度重构：拆分 >2000 行非 WIP 模块，内部项默认 `pub(crate)` |
| D7 | 清理策略单源 | 新增 `rules/clean-policy.json`（ADR-0147），clean/junk 共用，预算 MiB，站点产物 1 GiB |
| D8 | 文档审计边界 | 全部 specs 逐文件审；活跃文档修正，历史记录允许就地修正并留注 |
| D9 | CI 缓存 | 只缓存 cargo registry，键含完整工具链与配置指纹 |
| D10 | 模块拆分阈值 | 拆 >2000 行非 WIP 模块（6 个），1000–2000 行立基线 |

### 0.6 适用标准基线

条款级对标、不认证：ISO/IEC/IEEE 12207:2026（技术管理／配置管理）、29148:2018（需求与验收判据）、15289:2019（信息项）、29119-1/-3:2022/2021（测试文档与回归）、ISO/IEC 25010:2023（维护性／可移植性／安全性——工具质量）、5055:2021（静态分析）、ISO/IEC 27001/27002:2022（供应链最小权限参考）、SLSA v1.0、SPDX 3.0.1（非 ISO 编号；ISO/IEC 5962:2021 对应 2.2.1）、REUSE 3.3、SemVer 2.0.0、Keep a Changelog 1.1.0；Cargo/Rust 1.101 稳定版行为。对应落点：`rules/05/rust-engineering.md`（R1–R10，ADR-0147 修订 R2/R4/R5/R6/R7）、`rules/clean-policy.json`、`rules/05/ci-workflows.md`、本规格 §0.3。

## 1 审计方法

1. 静态逐文件：Rust 安全／并发／路径／错误处理切片、CI 与依赖、规则与 ADR、全量 specs Markdown 扫描（1,579 份 md：断链、过时 Python 命令、旧计数）＋ 89 个 specs 目录文件清点。
2. 实测：干净 worktree 构建 `sep.exe`；基线 `sep check --all`（3 项因误放根目录临时日志红，移出后全绿）；`sep golden --all` 49/49；`sep clean` 单测与负控；`cargo test` 全量。
3. 交叉核对：代码 ↔ 规则条文 ↔ ADR ↔ CI 工作流 ↔ 文档计数；089 台账 64 条 ↔ HEAD 实际代码。

## 2 工作包与落点

| 包 | 内容 | 落点 |
| ---- | ---- | ---- |
| W1 清理／缓存策略 | clean-policy.json 单源、clean.rs/junk.rs 接线、--force、outside[]、envelope.warnings、tracked fail-closed | `rules/clean-policy.json`、`sep-core/src/clean_policy.rs`、`checks/clean.rs`、`checks/junk.rs`、`cli/mod.rs`、`cli/ops.rs` |
| W2 CI／构建 | registry-only 缓存与指纹、--locked、体积报告、netbuild-weekly、release 校验、format 排除、Auto-Assign、profile.dev/proptest | `.github/workflows/*`、`Cargo.toml`、`sep-core/Cargo.toml` |
| W3 门禁 fail-closed | terms／citation-overlap／divergence／doc-shape／term-concepts／collision-parity／task 状态机／qchain／link_cache／TBX 校验与审计 | `sep-core/src/**` |
| W4 文档与规则 | ADR-0147、rust-engineering 修订、ci-workflows、CHANGELOG、SUPPLY-CHAIN、sep-core README | `rules/**`、`CHANGELOG.md`、`sep-core/*.md` |
| W5 结构重构 | 拆分 >2000 行模块（xref、reassemble、task、terms、article_ledger_extract、stages），内部项 `pub(crate)` | `sep-core/src/**` |

实施记录与复核证据见 `results/implementation-log.md`；审计台账见 `results/audit-2026-12-31.md`。
