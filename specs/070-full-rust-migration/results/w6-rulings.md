# W6 任务书裁定台账（2026-12-03 起）

- 用途：逐项记录用户对 `ren-wu-shu-rust-engineering.md` §10 Q1–Q8 的裁定；本文件只记裁定，不执行任务
- 状态：**Q1–Q8 已裁（全部闭合）**；另增补 T070（规则合入，2026-12-03）；用户 2026-12-03 批准开工，T063 已完成

## Q1 本地长期脚本范围：A（2026-12-03）

**裁定**：采用 **A＝Tier A＋Tier B**。

- **Tier A**：`rules/05/tools.md` 登记的非废弃长期工具（2026-12-03：非测试 112 件＝ported 58／partial 7／missing 36／retire 11；测试 81 件＝已迁 7／余 74）→ 全部 Rust 化。
- **Tier B**：CI 直接调用、未登记脚本（`specs/053-en-template-audit/bin/reassemble.py`／`page_assemble.py`，T056）→ 已迁 `sep assemble roundtrip|page`，2026-12-03 删脚本。
- **Tier C**：`specs/**/bin` 一次性战役脚本（404 个 py）→ 只分类留档；仍被文档调用者升 Tier B，不逐个重写。
- **Tier D**：`script/` 本地草稿（2.1 GB）→ 不迁，按 T067 清理。

**影响**：T068 验收面＝Tier A＋B；`git ls-files 'tools/*.py'` 为空＋Tier B 两脚本删除；Tier C 出清单与裁定，不计入“零 Python”红线。T069 的 `en-roundtrip` 去 Python 以 T056 完成前提。

**落点**：任务书 §3/T068、§7.1、§10 Q1；`tasks.md` T068；`spec.md` §7。

## Q2 CI 必要第三方白名单：B（2026-12-03）

**裁定**：采用 **B＝只把“格式／分析／PDF”三类放白名单**。

| 类别 | 工具 | 工作流 | 说明 |
| ---- | ---- | ---- | ---- |
| 格式 | markdownlint-cli2／autocorrect／md-padding | `format.yml` | Bun 直跑；无 Python |
| 分析 | lychee | `links.yml` | Rust 二进制，直接运行 |
| 分析 | CodeQL | `codeql.yml` | GitHub 原生；Rust 语言支持待核 |
| 分析 | SonarQube Cloud | `sonar.yml` | 外部服务；移除 Python coverage |
| PDF | weasyprint／mdconv | `create-pdf.yml` | 2026-12-03 已裁定豁免 |

**不计入白名单**：`Auto-Assign`（仅 issue／PR 自动化、无 Python、钉版）与 GitHub 平台 action（checkout／cache／artifact／attestation，平台原语）不占名额，但不得承载门禁判据；`cargo-deny-action` 改直跑 `cargo deny`。

**影响**：T069 验收以“五类白名单条目＋平台自动化”为准；白名单外一切 `setup-python`／`python tools/`／内联 Python 清除；`rules/05/ci-workflows.md` 逐项登记理由与替代方案。

## Q3 “符合标准”口径：A（2026-12-03）

**裁定**：采用 **A——条款级对标，不认证**。

- 每条标准落“条款→要求→承接规则／代码→判定器／证据→偏离”五元组；产出 `results/engineering-standards-matrix.md`。
- 标准号、版本、现行状态按 `rules/03` 核证后入 `rules/standards.json`；未核证只写“候选”。
- 不申请、不声称 ISO／GB 认证或等级保护测评；`spec.md` §0.3 非目标不变。
- ISO/IEC 25010 仅用于 `sep-core` 工具质量，不用于译文质量；译文质量仍用 ISO 5060／CY/T 266。

**影响**：T063 交付形态为“矩阵＋证据＋偏离”，不是证书；T064–T067 的验收均引用矩阵条目，不引用“符合某认证”。

## Q4 项目结构：C（2026-12-03）

**裁定**：采用 **C——workspace＋lib＋bin**，分两步。

- **C1**：根 `Cargo.toml` 虚拟 workspace；统一 `[workspace.lints]`、`[workspace.dependencies]`、`[profile.*]`；`sep-core` 仍是唯一成员。
- **C2**：`src/lib.rs` 暴露可测 API；`src/bin/sep.rs` 只做 CLI；`main.rs` 的 76 个命令按域拆 `cli/{check,fetch,term,catalog,journal,ops}.rs`。C2 完成前不改命令语义。
- **硬门**：`sep golden --all` 31/31、`cargo test` 208＋4 全绿、`cargo clippy -D warnings -D unsafe_code` 通过；任何一项红即停。

**影响**：T064 按 C1→C2 拆；C2 完成前并行仍受 `main.rs` 单点限制；C2 完成后 T068／T069 的共享面冲突显著下降。结构 ADR 仍须列 A／B 两案比较与回退。

## Q5 MSRV／工具链：C（2026-12-03）

**裁定**：采用 **C——滚动最新 stable，不钉版本，不承诺 MSRV**。

- `rust-toolchain.toml` 改 `channel = "stable"` 或移除；CI 用 latest stable，不固定 1.100。
- 不设 MSRV 承诺；edition 2024 保持；`rust-version` 移除或仅作信息字段（若保留须注明不构成承诺）。
- 可复现口径限定为 **同一 `rustc` 版本内**两次净构字节一致；跨版本不承诺。
- release note／SBOM 必须记录 `rustc -V`；CI 缓存键必须含 `rustc -V`（滚动 stable 下尤其重要）。
- 构建失败若由 stable 升级引入，按“工具链漂移”事件登记，不静默回退。

**影响**：T065 的工具链验收从“钉版一致”改为“同版本可复现＋release 记录版本”；T066 缓存键四要素中的“工具链”由 `rustc -V` 承担；T069 的 CI 安装步骤改为 stable。

## Q6 SBOM／签名：B（2026-12-03）

**裁定**：采用 **B——SPDX 3.0.1＋GitHub attestation＋SHA-256 checksum**。

- SBOM 用 SPDX 3.0.1；生成器候选 `cargo-spdx`／`syft`，过 ≥3 件试金石后定；ISO/IEC 5962:2021 对应 SPDX 2.2.1，SPDX 3.0.x 非 ISO 编号；ISO/IEC 5962 Ed.2（对应 SPDX 3.0）2026-12 处 60.00 付印，发布后另评，不声称已获号。
- GitHub `actions/attest-build-provenance` 出 SLSA provenance；SHA-256 checksums 随 release。
- 不用 CycloneDX，不用 cosign 额外签名。
- release note 记录 `rustc -V`、`Cargo.lock` 哈希、SPDX 文件与校验和。

**影响**：T065 发布链按 SPDX 3.0.1 落地；`SUPPLY-CHAIN.md` 从草案转正时同步格式选择与证据；T070 把该规则写入既有规则。

## 任务增补：T070（2026-12-03）

**指令**：把 Rust 规则合入既有规则与软件工程理论；同步按 070 任务书修订 `AGENTS.md`，符合最佳开源实践与项目学术规范。

**落点**：任务书 §3/T070；`tasks.md` W6；`spec.md` §7；`AGENTS.md` 已按 Q1–Q8 与任务书更新。

## Q7 预算数值：C（2026-12-03）

**裁定**：采用 **C——从宽档**。

| 类别 | 预算 | 备注 |
| ---- | ----: | ---- |
| `sep-core/target` | 4 GB | 维持现状量级；按需清 |
| CI 缓存 | 5 GB | 不整仓 target |
| `.mimosa` | 1 GB | 按开关清 |
| `script/` | 1 GB | 7 天保留 |
| `state/` | 1 GB | 30 天保留 |
| release 二进制 | 10 MB | `cargo bloat` 基线 |
| `~/.cargo/registry` | 5 GB／30 天 | 可清 |
| `.sccache`（若采纳） | 2 GB | 可清 |
| 站点缓存 | 1 GB | 可清 |
| Python 缓存 | 100 MB | 可清 |

- 超预算只告警并写报告，**不自动删除**；`sep clean --go` 仍需显式。
- 不设单一总盘硬线；按分类预算验收，避免“总盘下降 30%”这类与从宽档冲突的指标。

**影响**：T066 的 `target` 验收改为 ≤4 GB；T067 改为分类预算（target 4 GB／script 1 GB／state 1 GB／.mimosa 1 GB）；清理频率按需，不强制每周全清。

## Q8 第三方 Rust 工具：A（2026-12-03）

**裁定**：采用 **A——允许第三方 Rust 工具作为构建／测试／审计辅助层**。

| 工具 | 用途 | 默认使用面 | 硬条件 |
| ---- | ---- | ---- | ---- |
| `sccache` | 编译缓存 | 本地；可选 CI | 钉版；命中率与净构复验；不替代 registry 缓存 |
| `cargo-nextest` | 测试运行器 | 本地；可选 CI | 与 `cargo test` 同 pass／fail |
| `cargo-llvm-cov` | 覆盖率 | 本地／CI 报告 | 基线＋ratchet；2026-12-14 用户批准 CI 硬门 46%（CI Linux 实测 46.13%；Windows 本地同套测试 51.75%），后续按 `specs/080-coverage-backfill` 逐级上调 |
| `zizmor` | Actions 安全分析 | 本地；进 CI 须增 §7.2 行 | 只产报告；规则稳定前不阻断 |
| `cargo-spdx`／`syft` | SPDX 3.0.1 SBOM | release | 钉版；SPDX 3.0.1 校验；不声称 ISO 编号 |
| `cargo-bloat` | 体积分析 | 本地／报告 | 对照 10 MB 预算 |
| `cargo-machete`／`cargo-shear` | 未用依赖 | 本地／审计 | 只产候选，人工裁定 |
| `cargo-semver-checks` | API 兼容 | lib 化后 | 仅公共 API；基线前不阻断 |

**共同条件**：钉版并记入依赖清单；写用途／替代方案／替换条件；过 ≥3 件试金石；不得成为运行时依赖；不得借辅助工具进入门禁或绕过 Q2 白名单。进 CI 门禁须按 §11 另行批准并补 §7.2。

## 全部闭合

Q1–Q8 已于 2026-12-03 全部裁定；`ren-wu-shu-rust-engineering.md` §10 为唯一裁定表，本文件为过程台账。用户 2026-12-03 批准开工；T063 已完成，T064–T070 进行中。
