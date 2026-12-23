# 任务书：Rust 工程治理、缓存／构建／清理与全面 Rust 化

- 出单：2026-12-03（用户指令）
- 状态：**任务书（Q1–Q8 已裁，2026-12-03）；用户 2026-12-03 批准开工；T063 已完成，T064–T070 进行中；2026-12-04 起剩余全部并入 `specs/073-residual-consolidation`，本任务书转历史正本，不再单独执行**
- 裁定台账：`results/w6-rulings.md`（逐项记录，只记裁定不执行）
- 依据：用户 2026-12-03 指令——① 全面优化 Rust 项目结构与工程管理，符合开源／行业／软件工程／国家与国际标准及最佳实践，重点缓存、构建（依赖与产物）、垃圾清理，明确目标／范围／验收，重审既往全部相关内容；② 除 CI 必要第三方工具外，本地长期脚本与 CI 全面 Rust 化；③ 仅修订任务书，暂不执行；实施前有歧义逐个提问
- 上位：宪法、`rules/`、ADR-0039（知难行易五机制）、ADR-0102（全量 Rust）、ADR-0104（缓存治理）、ADR-0107（CI 全 Rust）
- 关联：`specs/070-full-rust-migration/spec.md` §7、`plan.md` 070-6、`tasks.md` T063–T070
- 定位：本文件是 T063–T070 的**任务正本**；`tasks.md` 只存摘要与勾选，冲突以本文件的任务定义为准，计数以 `tasks.md` 与实测为准

## 0 方向声明（rules/08 §1）

### 0.1 意图复述

用户要求把 `sep-core` 从“能跑、能迁”的工程，提升为**结构、依赖、构建、缓存、产物、清理、发布、开源治理、标准对标**均有明文目标与可复核验收的工程；同时把本地长期脚本与 CI 的 Python 面清零，只保留确有必要且逐项登记的第三方工具。只出任务书，不动代码、不删文件、不切 CI。

### 0.2 目标

1. **结构可演进**：明确 workspace／crate／lib＋bin／模块边界与公共 API，消除 `main.rs` 单文件承载全部命令的结构性耦合；开源治理文件齐备，社区健康度可度量。
2. **构建可复现（Q5 裁 C：滚动 stable，不钉版本）**：依赖、profile、锁文件、特性、目标三元组显式；工具链按 release 记录 `rustc -V`；**同一 rustc 版本内**两次净构可复现，跨版本不承诺；cold／warm 构建时间、二进制体积、目标目录体积有基线、预算与回归门；release 产物可追溯。
3. **缓存可治理**：本地与 CI 缓存有分类、白名单、键设计、失效条件、体积预算、命中率与冷构建复验；禁止整仓 `target` 入 CI 缓存；缓存不得成为“绿在缓存、红在净构”的假绿来源。
4. **产物与垃圾可清理**：编译产物、测试产物、运行报告、会话草稿、工具缓存、站点缓存、Python 缓存、密钥材料分类管理；默认干跑、显式删除、保护件不可越界、保留期与预算可审计。
5. **全面 Rust 化**：`rules/05/tools.md` 登记的非废弃长期工具、CI 直接调用的脚本、CI 门禁与巡检全部由 `sep` 承担；除白名单第三方工具（Q2 已裁 B：仅格式／分析／PDF 三类）外，工作流中无 `setup-python`、无 `python tools/`、无内联 Python。
6. **标准可对标**：建立“标准—条款—任务—证据”矩阵；已登记标准复用，软件工程／供应链标准按 `rules/03` 核证后入 `rules/standards.json`；对标（alignment）而非认证（certification），不声称未取得的认证。

### 0.3 非目标

- 不改译文内容、不改 `en/`／`html/` 冻结面、不改翻译状态机、不改站点技术栈（Bun／VitePress）。
- 不引入数据库、不引入 SaaS 构建平台、不把项目迁入 Cargo workspace 之外的构建系统（Bazel／Buck 等）。
- 不追求“零第三方依赖”；CI 必要第三方工具按白名单保留并逐项说明理由。
- 不做安全认证、ISO 认证、等级保护测评；只做条款映射、证据与偏离登记。
- 不把 `specs/**/bin` 的一次性战役脚本全部重写；按 §7 分层处置。
- 不在本任务书阶段执行任何命令性变更；不得以“先跑一下看看”代替裁定。

### 0.4 总体验收判据

| 维度 | 判据（二值） |
| ---- | ---- |
| 结构 | `cargo metadata --no-deps` 能列 workspace／crate；`main.rs` 不再承载全部命令注册；`cargo build/test/clippy/fmt --check/doc` 全绿 |
| 构建 | 同一 rustc 版本下两次净构产物 SHA-256 相同（跨版本不承诺；非确定性逐项登记）；cold／warm 构建时间与二进制体积在预算内；`cargo tree -d` 为空或白名单登记 |
| 依赖 | `cargo deny check` 全绿；无 yanked／advisory；许可证全在白名单；新增依赖有 `DEPENDENCIES.md` 理由与替代方案 |
| 缓存 | 本地／CI 缓存分类表 100% 覆盖；CI 缓存键含 OS＋工具链＋锁文件＋profile；命中率与体积有报告；净构复验通过 |
| 清理 | `sep clean --cache --json` 覆盖全部缓存类；默认干跑；保护件 0 误删；预算超限可红；`check junk` 绿 |
| 全面 Rust | `git ls-files 'tools/*.py'` 为空；Tier A／B 脚本 0 残留；除白名单外工作流无 `setup-python`／`python tools/`；`sep check --list-gates` 25 门全 Rust |
| 标准 | `rules/standards.json` 新增条目均有 owner／tool／evidence；`sep check standards` 与 `standards-table --check` 绿；矩阵无“未核证即声称符合” |
| 文档 | README／CONTRIBUTING／SECURITY／CHANGELOG／GOVERNANCE／CODEOWNERS／issue／PR 模板齐备；Rust 命令与 CI 表同步 |

### 0.5 作废条件（ADR-0039）

出现以下任一，本任务书对应批次产物作废，回到 §10 重裁：

1. **基准漂移**：未钉 commit／toolchain／`Cargo.lock` 哈希／target triple 即开工，或中途换工具链未重钉。
2. **结构变更未过 ADR**：workspace／lib＋bin／模块边界变更未出 ADR 或未列替代方案即实施。
3. **缓存假绿**：净构（清 `target` 与 CI 缓存）失败，而缓存构建通过且未登记。
4. **依赖越权**：新增依赖未登记用途／许可证／替代方案，或 `cargo deny` 白名单被放宽而未留痕。
5. **删除越界**：`sep clean` 删除保护件、符号链接目标、仓外路径，或未默认干跑即 `--go`。
6. **标准虚标**：未按 `rules/03` 核证标准号／版本／现行状态，即写入“符合某标准”或验收依据。
7. **Rust 化假完成**：只改调用入口、保留 Python 兜底，或未做逐字节／逐字段 parity 即宣称迁移完成。
8. **证据推演**：以“业界惯例”“工具默认”“上一个任务如此”代替本任务书的验收判据。

### 0.6 约束与代价

- 同树串行提交；并行只经 `origin/main`；不调用子代理（ADR-0034）。
- 破坏性动作（删 Python、删缓存、改工作流、改结构）逐项前置确认；先干跑、后执行、再复算。
- 新工具／新流程按 ADR-0039 §10 先做 **≥3 件试金石**，样本不过即停。
- 工程治理会增加构建与留痕成本；以“减少返工、减少假绿、减少磁盘与 CI 浪费”为净收益判据，不以文件数量或工具数量论完成。

### 0.7 适用规范基线（初筛，T063 定稿）

- 已登记可复用：ISO/IEC/IEEE 12207:2026（C45／S21）、ISO/IEC/IEEE 29148:2018（C50）、ISO/IEC/IEEE 15289:2019（C52）、ISO/IEC/IEEE 26514:2022（C51）、ISO 15489-1／GB/T 26162（记录管理）、ISO/IEC 11179-5（标识）。
- 候选待核证：ISO/IEC 25010:2023（仅 `sep-core` 软件产品质量，不用于译文质量）、ISO/IEC 25040、ISO/IEC/IEEE 29119 系列、ISO/IEC 5055、ISO/IEC 27001／27002（参考，不认证）、ISO/IEC 5230（OpenChain）、ISO/IEC 5962（SPDX 2.2.1）、GB/T 8567（软件文档）、GB/T 25000.51（SQuaRE 就绪可用软件产品）、GB/T 22239（等级保护，适用性待裁）、GB/T 38674（应用软件安全编程，待核）。
- 行业框架：SLSA v1.0、OpenSSF Scorecard、NIST SSDF SP 800-218、SPDX 3.0.1（Q6 裁 B；CycloneDX 1.7／ECMA-424 列为备选不采用）、Sigstore／in-toto、REUSE 3.3、SemVer 2.0.0、Keep a Changelog 1.1.0、Conventional Commits 1.0.0。
- 规则：候选标准未按 `rules/03` 核证并写入 `rules/standards.json` 前，**不得**作为验收依据或对外声称“符合”。

## 1 现状基线（2026-12-03 实测，T063 复核）

| 项 | 现状 | 证据／口径 |
| ---- | ---- | ---- |
| crate 结构 | 单 crate `sep-core`，无根 workspace；`src/main.rs` 1589 行、76 个命令变体 | `wc -l`、`Command` 枚举计数 |
| 工具链 | `rust-toolchain.toml` 钉 1.100；edition 2024；`rust-version = 1.100` | `sep-core/Cargo.toml` |
| 依赖 | 11 个直接依赖；`fancy-regex`／`ureq` 精确钉版；`Cargo.lock` 入库；`cargo tree -d` 无重复 | `Cargo.toml`、`cargo tree -d` |
| 依赖门禁 | `cargo deny` 绿；许可证 10 项白名单；`multiple-versions = warn`；无 `cargo fmt --check` 入 CI | `deny.toml`、`rust.yml` |
| 格式 | `cargo fmt --check` **有差异**（如 `catalog_snapshot.rs` import 排序） | 2026-12-03 实跑 |
| 测试 | 208 单测＋4 golden 全绿；13 项 mech_audit 单测；31/31 黄金 | `cargo test`、`sep golden --all` |
| 二进制 | release `sep.exe` **8,999,424 B**（2026-12-03）；12-02 报告 6,910,464 B，差异待 T065 复核 | `ls -l`、`cache-2026-12-01.md` |
| 本地体积 | `sep-core/target` **4.0 GB**；`script/` **2.1 GB**；`state/` **667 MB**；`.mimosa` **605 MB** | `du -sh` 2026-12-03 |
| 缓存清理 | `sep clean --cache` 11 个候选；`target`／`.mimosa` 需显式开关；不含 `script/`、`state/` | `checks/clean.rs` |
| CI | 10 个工作流；4 个用 `setup-python`（checks／catalog-drift／en-roundtrip／create-pdf）；2 个巡检全 Python | `.github/workflows` |
| 门禁 | 25 门，24 Rust＋1 Python（unittest）；`sep check --all` 只覆盖 9 门 | `sep check --list-gates`、`sep check --all` |
| Python 存量 | 196 tracked＝非测试 112＋golden 2＋tests 82；非测试 ported 58／partial 7／missing 36／retire 11；测试余 74 | `tool-inventory.json` |
| 供应链 | `SUPPLY-CHAIN.md` 为草案；无 SBOM 生成器、无 provenance、无 release 签名、无 checksum 发布 | `sep-core/SUPPLY-CHAIN.md` |
| 开源治理 | 有 LICENSE／README／CONTRIBUTING／CODE_OF_CONDUCT／`.github/SECURITY.md`／dependabot；缺 CHANGELOG／GOVERNANCE／CODEOWNERS／issue／PR 模板／CITATION／REUSE／rustfmt／clippy 配置 | 根目录与 `.github/` 清单 |
| 标准 | 65 cited／23 adopted／5 deviations／9 not_adopted；软件工程与供应链仅零散引用，无条款矩阵 | `rules/standards.json` |

## 2 标准、规范与工程理论基线

### 2.1 对标口径

1. **对标≠认证**：每条标准取“条款→要求→承接规则／代码→判定器／证据→偏离”五元组；不声称取得认证。
2. **三层清单**：已登记（直接复用）／候选（T063 核证后入 register）／明确不适用（写入 `not_adopted` 并给理由）。
3. **单一事实源**：标准登记只改 `rules/standards.json`；README 标准表由 `standards_table` 生成；`sep check standards` 与 `standards-table --check` 为门。
4. **范围隔离**：ISO/IEC 25010 只用于 `sep-core` 软件产品质量，不用于译文质量；译文质量仍用 ISO 5060／CY/T 266，避免与既有 `not_adopted` 裁定冲突。
5. **核证纪律**：标准号、版本、现行／废止状态、条款号须按 `rules/03` 联网核证，留存检索日与官方 URL；未核证只写“候选”。
6. **Q3 裁定（2026-12-03）**：采用 **A——条款级对标，不认证**。每条标准必须落到“条款→要求→承接规则／代码→判定器／证据→偏离”；不申请、不声称 ISO／GB 认证或等级保护测评。矩阵见 `results/engineering-standards-matrix.md`。

### 2.2 候选标准矩阵（T063 定稿）

| 域 | 标准／框架 | 状态 | 适用面 | 现有承接 | 主要缺口 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| 生命周期 | ISO/IEC/IEEE 12207:2026 | 已登记 C45／S21 | 配置管理、验证、维护、发布 | rules/09 | 构建／发布／缓存条款未映射 |
| 需求 | ISO/IEC/IEEE 29148:2018 | 已登记 C50 | 任务书与验收判据 | specs 模板 | 工程质量需求未单列 |
| 信息项 | ISO/IEC/IEEE 15289:2019 | 已登记 C52 | 计划、报告、记录 | specs/results | 构建／SBOM／发布记录未覆盖 |
| 用户文档 | ISO/IEC/IEEE 26514:2022 | 已登记 C51 | README／CONTRIBUTING／运维手册 | README、CONTRIBUTING、`.github/SECURITY.md` | 缺 CHANGELOG／运维手册 |
| 产品质量 | ISO/IEC 25010:2023 | 候选（工具域） | `sep-core` 功能适合性、可靠性、维护性、性能、安全性 | 无 | 需限定“仅工具”，不碰译文质量 |
| 质量评价 | ISO/IEC 25040:2011 | 候选 | 评价过程与指标 | 无 | 需建评价计划 |
| 测试 | ISO/IEC/IEEE 29119 系列 | 候选（版本待核） | 测试过程、文档、技术 | cargo test／golden／parity | 缺测试计划与覆盖率口径 |
| 结构质量 | ISO/IEC 5055:2021 | 候选 | 自动源码质量度量 | clippy／Sonar | 缺度量基线与阈值 |
| 安全治理 | ISO/IEC 27001:2022／27002:2022 | 候选（参考，不认证） | 访问控制、供应链、事件 | `.github/SECURITY.md`、dependabot | 缺资产清单／风险评估／事件演练 |
| 许可合规 | ISO/IEC 5230:2020 | 候选 | 开源许可合规程序 | `deny.toml`、LICENSE | 缺 OpenChain 式程序与培训记录 |
| SBOM | SPDX 3.0.1（Q6 裁 B）；ISO/IEC 5962:2021 对应 SPDX 2.2.1；SPDX 3.0.x 非 ISO 编号 | 已裁 B | 依赖清单与许可证 | `SUPPLY-CHAIN.md` 草案 | 未生成、未随 release 归档 |
| 供应链 | SLSA v1.0／NIST SSDF／OpenSSF Scorecard | 候选 | 构建出处、基线加固、度量 | 无 | 无 provenance、无 scorecard 基线 |
| 文档（GB） | GB/T 8567（版本待核） | 候选 | 软件文档编制 | README／specs | 缺软件设计／测试／运维文档 |
| 质量（GB） | GB/T 25000.51（版本待核） | 候选 | 就绪可用软件产品质量要求与测试 | 无 | 需映射功能／性能／安全指标 |
| 安全（GB） | GB/T 22239-2019 | 候选（适用性待裁） | 若部署为公共服务则评估 | 无 | 本项目为静态站＋CLI，是否定级待裁 |
| 安全编码（GB） | GB/T 38674（版本待核） | 候选 | 输入校验、错误处理、最小权限 | clippy／审计 | 需条款映射 |
| 版本／变更 | SemVer 2.0.0／Keep a Changelog 1.1.0／Conventional Commits 1.0.0 | 行业规范 | 版本、变更日志、提交 | 中文一行提交 | 无版本策略与 CHANGELOG |
| 许可标注 | REUSE 3.3／SPDX license expressions | 行业规范 | 文件级许可与版权 | LICENSE | 无 SPDX 头／REUSE 清单 |

> 表中“候选”一律不得在核证前写成“已符合”；T063 产出 `results/engineering-standards-matrix.md`，逐条给 `status／applicability／clause／owner／evidence／gap／decision`。

### 2.3 工程理论原则（任务书内约束）

| 原则 | 在本任务中的落点 |
| ---- | ---- |
| 信息隐藏与模块边界（Parnas 1972） | lib＋bin 拆分；CLI 注册按域分区；模块只暴露必要接口 |
| 单一事实源（SSOT） | 门禁清单只由 `sep check --list-gates` 出；工作流不复制清单；标准只改 register |
| 高内聚低耦合 | 命令域（check／fetch／term／catalog／journal／ops）与共享库分离 |
| Fail-fast／显式失败 | 缺输入 exit 2、数据错误 exit 3；不得静默兜底；CI 失败显式归档 |
| 幂等与确定性 | 生成器两次运行字节一致；并行不改变输出集合与顺序 |
| 可复现构建 | 锁文件、工具链、profile、target triple、`SOURCE_DATE_EPOCH` 显式；两次净构比对 |
| 缓存失效正确性 | 键含输入指纹；净构周期复验；缓存不得掩盖依赖或工具链变化 |
| 最小权限 | 工作流 `permissions` 只读为默认；发布作业单独授权；缓存不存密钥 |
| 纵深防御 | `cargo deny`＋clippy＋fmt＋测试＋黄金＋provenance＋SBOM 多层，不靠单门 |
| 测试金字塔＋黄金／性质测试 | 单测→集成→黄金回放→全库 parity；解析器与分类器加性质测试 |
| 度量驱动 | 构建时间、缓存命中率、二进制体积、target 体积、依赖年龄、漏洞 MTTR、覆盖率基线 |

## 3 工作分解（T063–T070）

> 每个任务均须在开工前写方向声明，钉基准（commit＋toolchain＋`Cargo.lock` 哈希＋target triple＋日期），并按 ADR-0039 做独立复算。

### T063 工程基线与标准适用性裁定

- **目标**：把“现状”变成可复核基线，把“标准”变成可执行矩阵；为 T064–T069 出 4 份 ADR。
- **范围**：`sep-core`、`.github/workflows`、`rules/05`、`rules/10`、`rules/standards.json`、缓存与清理实现；不含译文。
- **任务**：
  1. 按 §1 清单逐项复算，记录命令与输出；补测 `cargo doc --no-deps`、`cargo build --timings`、cold／warm、`du`、CI 运行时长。
  2. 产出 `results/rust-engineering-baseline.md`（现状＋差距＋优先级）。
  3. 产出 `results/engineering-standards-matrix.md`（§2.2 全表，逐条核证）。
  4. 标准登记：按 `rules/03` 核证候选，写入 `rules/standards.json`（新增类别“软件工程”“供应链安全”），跑 `sep check standards`、`standards-table --check`，重生成 README 标准表。
  5. 出 4 份 ADR：结构（workspace／lib＋bin）、工具链与 MSRV、依赖与供应链、缓存与产物治理。
- **验收**：基线表 100% 有实测值；标准矩阵 100% 有 `status／applicability／owner／evidence／gap`；register 校验绿；4 份 ADR accepted；无“未核证即符合”表述。
- **证据**：两份 results、4 份 ADR、register diff、门禁输出。
- **依赖**：无；先行。
- **待裁**：无（Q3／Q5 已裁）。

### T064 项目结构与开源治理

- **目标**：结构可演进、社区文件齐备、许可与版权可机器核验。
- **范围**：仓库根、`sep-core`、`.github/`；不含译文与站点壳仓。
- **任务**：
  1. 结构 ADR 定案（**Q4 已裁 C：workspace＋lib＋bin**，分两步）：C1 建根 workspace、统一 profiles／lints／dependencies；C2 拆 `src/lib.rs`（可测 API）＋`src/bin/sep.rs`（只做 CLI）＋`cli/{check,fetch,term,catalog,journal,ops}.rs`。C2 完成前不改命令语义；`sep golden --all` 31/31＋`cargo test` 全绿为硬门。
  2. 模块边界与公共 API 清单；`pub(crate)` 最小化；`rustdoc` 文档与 `cargo doc --no-deps` 0 warning。
  3. 开源治理文件：CHANGELOG、GOVERNANCE、MAINTAINERS／CODEOWNERS、issue／PR 模板、CITATION、SECURITY 复核、CONTRIBUTING 更新。
  4. 许可与版权：**代码／配置／规则**逐文件 REUSE 3.3 或 SPDX 头；**内容目录**（`zh/`／`en/`／`html/`）按 CC BY-NC-SA 整体登记，不逐文件加头；`LICENSES/` 分列 BSD-2-Clause 与 CC BY-NC-SA；第三方 NOTICE；`cargo about` 或等价许可证汇总。CHANGELOG 管 `sep` 与工程变更，不替代内容变更记录。
  5. 格式与静态配置：`rustfmt.toml`、`clippy.toml`、`.editorconfig`、`.gitattributes`（LF、UTF-8）。
- **验收**：`cargo metadata --no-deps` 显示 workspace；`cargo build/test/clippy/fmt --check/doc` 全绿；`main.rs` ≤300 行且无命令枚举；社区文件清单 100%；REUSE lint 在代码／配置／规则面 0 未标注；OpenSSF Scorecard 基线记录；黄金 31/31 不变。
- **证据**：结构 ADR、`cargo metadata`、`cargo doc`、社区文件清单、REUSE 输出、scorecard 基线。
- **依赖**：T063。
- **待裁**：无（Q4 已裁）。

### T065 构建、依赖与发布治理

- **目标**：构建可复现、依赖可追溯、发布可验证、体积可控制。
- **范围**：`Cargo.toml`／`Cargo.lock`／`rust-toolchain.toml`／`deny.toml`／`rust.yml`／`SUPPLY-CHAIN.md`／发布流程。
- **任务**：
  1. 工具链与 MSRV（**Q5 已裁 C**）：edition 2024；**滚动最新 stable，不钉版本，不承诺 MSRV**；`rust-toolchain.toml` 改 `channel = "stable"` 或移除；CI 用 latest stable；release 记录 `rustc -V`；可复现口径限定“同一 rustc 版本内两次净构”。
  2. 构建配置：workspace `[workspace.lints]`、`[workspace.dependencies]`、`[profile.release]`（LTO／codegen-units／strip／panic）、`[profile.dev]`；`cargo fmt --check`、`cargo clippy -D warnings -D unsafe_code`、`cargo doc` 入 CI。
  3. 依赖治理：`DEPENDENCIES.md` 逐项用途／许可证／替代方案／体积／MSRV；`cargo tree -d` 清零或白名单；`cargo deny` 收紧（`multiple-versions`、`bans`、`sources`）；`cargo machete`／`cargo shear` 查未用依赖；锁文件升级策略。
  4. 可复现：`--locked`、`--remap-path-prefix`、`SOURCE_DATE_EPOCH`、strip；两次净构 SHA-256 比对；非确定性逐项登记。
  5. 供应链（**Q6 已裁 B**）：SBOM 用 **SPDX 3.0.1**（生成器候选 `cargo-spdx`／`syft`，过 ≥3 件试金石后定；ISO/IEC 5962:2021 对应 SPDX 2.2.1，SPDX 3.0.x 非 ISO 编号；ISO/IEC 5962 Ed.2（对应 SPDX 3.0）2026-12 处 60.00 付印，发布后另评，不声称已获号）；`cargo auditable`；GitHub attest-build-provenance（SLSA）；SHA-256 checksums；release note 记 `rustc -V` 与锁文件哈希；不用 CycloneDX／cosign。
  6. 体积与性能：`cargo bloat` 基线；二进制预算（建议 ≤10 MB）；cold／warm 构建时间基线；`cargo build --timings` 热点。
- **验收**：`cargo fmt --check`／`clippy`／`test`／`deny`／`doc` 全绿；`cargo tree -d` 为空或有白名单；SBOM＋provenance＋checksums 随 release；两次净构字节一致；二进制与构建时间在预算内；`DEPENDENCIES.md` 覆盖全部直接依赖。
- **证据**：`DEPENDENCIES.md`、SBOM、provenance、checksums、两次净构哈希、`cargo bloat` 报告、CI 运行记录。
- **依赖**：T063；T064 的结构定案。
- **待裁**：无（Q7 已裁）。

### T066 缓存治理二期

- **目标**：缓存有分类、有预算、有键设计、有失效复验、有命中率与体积报告；本地与 CI 同一口径。
- **范围**：`~/.cargo`、`sep-core/target`、`.mimosa`、`script/`、`state/`、`.vitepress`、`node_modules`、Python 缓存、CI `actions/cache`。
- **任务**：
  1. 建缓存分类表（§4.1）：路径／类别／所有者／默认动作／预算／保留期／保护级／失效条件。
  2. CI 键设计：OS＋工具链版本（`rustc -V` 或 `rust-toolchain.toml` 哈希）＋`Cargo.lock` 哈希＋profile／target／`RUSTFLAGS`；禁止整仓 `target`；路径只保 registry 与必要 `.fingerprint`／`build`。
  3. 观测：`cache-hit`、恢复时长、缓存体积、命中率；job summary 输出；超预算告警。
  4. 失效复验：每周一次净构（清 target＋CI 缓存）跑全门；失败即红，防“缓存假绿”。
  5. 本地：`target` 预算、`CARGO_TARGET_DIR` 评估、`sccache` 试金石（≥3 件）、`cargo clean` 保留策略。
- **验收**：分类表 100% 覆盖；CI 键含四要素；缓存命中率与体积有报告；净构复验连续 4 周通过；`target` ≤4 GB、CI 缓存 ≤5 GB（Q7 裁 C）；无整仓 target 缓存。
- **证据**：`results/cache-policy.md`、CI 运行记录、`du` 报告、净构日志。
- **依赖**：T063；T065 的 profile／工具链定案。
- **待裁**：无（Q7／Q8 已裁）。

### T067 编译产物与垃圾清理二期

- **目标**：产物与垃圾有分类、保留期、预算、保护件与审计报告；默认干跑，删除可回滚／可追责。
- **范围**：`sep-core/target`、CI artifacts、`state/`、`script/`、`.mimosa`、`.vitepress`、`node_modules`、`public/mathjax`、Python 缓存、日志／截图／临时文件。
- **任务**：
  1. 建产物／垃圾分类表（§6.1）：类别／路径／生成者／可再生性／保留期／预算／保护级。
  2. 扩展 `sep clean`：`--cache` 覆盖 `script/`、`state/`、`.vitepress/cache-build`、`public/mathjax` 等；新增 `--state`／`--script`／`--artifacts` 或统一 `--class`；`--json` 输出预算与超限；默认干跑、`--go` 删除、保护件／符号链接／越界拒绝。
  3. 保留期：`target` release 二进制保留；debug／incremental 按天清；`state/` 30 天；`script/` 7 天；`.mimosa` 7 天；CI artifacts 14 天；release 资产永久。
  4. 垃圾门禁：`check junk` 与 `clean --check --strict` 对齐；根目录白名单；`git clean -ndX` 报告；不误删 `.secrets/`。
- **验收**：分类表 100%；`sep clean --cache --json` 覆盖全部类；干跑报告含路径／文件数／字节／预算／超限；`--go` 幂等；保护件 0 误删；`check junk` 绿；各分类不超预算（target ≤4 GB／script ≤1 GB／state ≤1 GB／.mimosa ≤1 GB；Q7 裁 C）。
- **证据**：`results/cleanup-policy.md`、`sep clean --cache --json` 报告、误删演练、`du` 前后对比。
- **依赖**：T063；T066 的分类口径。
- **待裁**：无（Q7 已裁）。

### T068 本地长期脚本全面 Rust 化

- **目标**：登记在册的长期脚本与 CI 调用脚本全部由 `sep` 承担；Python 仅存于明确退役／一次性留档。
- **范围**（分层，Q1 已裁 **A**：Tier A＋B）：
  - **Tier A**：`rules/05/tools.md` 登记的非废弃长期工具（当前非测试 112 件：ported 58／partial 7／missing 36／retire 11）。
  - **Tier B**：CI 直接调用的脚本（`specs/053` 的 `reassemble.py`／`page_assemble.py`，T056；2026-12-03 已迁 `sep assemble` 并删脚本）。
  - **Tier C**：`specs/**/bin` 一次性战役脚本（当前 404 个 py，含 `specs/001`、`005`、`007`–`011` 等）；不逐个重写，按“一次性／留档／仍被文档调用”分类，后者升 Tier B。
  - **Tier D**：`script/` 本地草稿（2.1 GB，已 gitignore）；不迁，按 T067 清理。
- **任务**：
  1. 逐件清单：路径／用途／Tier／现状（ported／partial／missing／retire）／parity 口径／测试／删除批次。
  2. 逐件迁移：先 T039 共享库、T031 HTTP、T034 残项；再 T035／T036／T037／T038；T056；T040 测试。
  3. 每件验收：Python 为 oracle，逐字节／逐字段 parity；≥3 件试金石（ADR-0039）；Rust 单测；删 Python；更新 `rules/05/tools.md`。
  4. 工具链退役：删 `pyproject.toml`／`uv.lock`／`uv-shadow.yml`／`tools/__init__.py`；`python -m unittest` 不再作为门禁。
- **验收**：Tier A＋B 的 `git ls-files` Python 计数 0；`git ls-files 'tools/*.py'` 为空；`sep` 覆盖登记表全部命令；`check_all` 的 25 门全 Rust；文档无 `python tools/`（Tier A／B 面）；`tools/README`／`rules/05/tools.md` 同步。
- **证据**：`results/rustification-inventory.md`、逐件 parity 报告、删除清单、`git ls-files` 输出、门禁绿。
- **依赖**：T039／T031／T034／T056／T040；T063 的标准与结构定案。
- **待裁**：无（Q1 已裁）。

### T069 CI 全面 Rust 化

- **目标**：CI 门禁、巡检、解析、汇总全部由 `sep` 承担；第三方工具只保留必要项并逐项登记。
- **范围**：`.github/workflows/*.yml`、`rules/05/ci-workflows.md`、`checks.yml` 矩阵、`catalog-drift`／`en-roundtrip`、`sonar`／`codeql` 的 Python 面。
- **任务**：
  1. 工作流逐项盘点：每步分类为“Rust 原生／必要第三方／待迁／可删”。
  2. 消除 `setup-python` 与 `python tools/`：`checks.yml` plan 的 `python3 -c` 改 `sep check --list-gates --matrix`；`catalog-drift` 各步改 `sep fetch catalog`／`sep check catalog-network`／`sep detect-updates`；`en-roundtrip` 各步改 `sep`（T056 完成后）。
  3. 必要第三方白名单（§7.2，Q2 已裁 B）：格式（markdownlint／autocorrect／md-padding）、分析（lychee／CodeQL／Sonar）、PDF（create-pdf）；Auto-Assign 与 GitHub 平台 action 不占白名单；`cargo-deny-action` 改直跑 `cargo deny`。
  4. 门禁矩阵单一事实源：`checks.yml` 只读 `sep check --list-gates`；矩阵 25 门；`unittest` 门移除（T040 完成后）。
  5. 新增 Rust 原生检查：`cargo fmt --check`、`cargo doc`、`zizmor`（Rust，试金石后）等；不引入无法说明理由的第三方。
  6. 文档与红项演练：`rules/05/ci-workflows.md` 同步；故意改一行触发红→恢复绿，记录 job 名与日志。
- **验收**：除白名单外，工作流无 `setup-python`／`python tools/`／内联 Python；25 门全 `sep`；`catalog-drift`／`en-roundtrip` 全 Rust；无重复工作流；CI 运行时长 ≤ 基线＋20%；红项演练通过。
- **证据**：`results/ci-rustification.md`、工作流 diff、`grep` 输出、CI 运行记录、红项演练日志。
- **依赖**：T068（Tier B）、T055、T063。
- **待裁**：无（Q8 已裁）。

### T070 Rust 规则合入既有规则与软件工程理论

- **目标**：把 W6 的结论（Q1–Q8、T063–T070）固化进既有规则体系与工程理论，不另立平行规则；同步 `AGENTS.md` 入口指针，使开源实践与学术规范可执行、可追溯。
- **范围**：`rules/README.md`、`rules/01`–`rules/11`（按需）、`rules/05/`（CI／工具）、`rules/09`、`rules/10`、`rules/standards.json`（与 T063 同步）、`rules/reference/engineering-doctrine/`、`AGENTS.md`；不含代码与译文。
- **任务**：
  1. 盘点 Rust 规则散落点：ADR-0102／0104／0107、`rules/05`、`sep-core/README.md`、`SUPPLY-CHAIN.md`、本任务书；逐条列“现值／归属／冲突／缺口”。
  2. 定归属：优先改既有规则；确需新文件时用 `rules/05/rust-engineering.md`（`rules/05` 子文件）；新增 `rules/12` 须 ADR。禁止同一约束两处正文。
  3. 写条款：结构（Q4 C：workspace＋lib＋bin）、工具链（Q5 C：滚动 stable）、依赖／构建／发布（Q6 B：SPDX＋attestation＋checksum）、缓存／清理（Q7）、CI 白名单（Q2 B：仅格式／分析／PDF）、脚本分层（Q1 A）、标准对标（Q3 A）、安全／供应链、开源治理。每条给 owner、判定器／证据、偏离出口。
  4. 工程理论：新增 `rules/reference/engineering-doctrine/11-rust-engineering.md`（参考层，不约束），写构建／缓存／供应链／测试／度量与引用；采纳进 `rules/` 才生效。
  5. 更新规则地图 `rules/README.md`、`rules/10` 标准条款、`rules/standards.json`（与 T063 同步）、`specs/README.md`（生成）。
  6. 更新 `AGENTS.md`：规范层级、必读表、硬约束、W6 状态与 Q1–Q8 裁定；不复制计数；链接 100% 有效。
  7. 学术规范：术语一致、标准号／版本按 `rules/03` 核证、引用可追溯；不写“符合某认证”；跑 `check_governance`／`check_doc_shape`／`check_doc_size`／链接检查。
- **验收**：每条 Rust 约束有单一 owner；`rules/README` 地图完整；无重复／冲突条款；`AGENTS.md` 链接 100% 有效且与任务书一致；`check_all` 25 门绿；`sep check standards`＋`standards-table --check` 绿；无“未核证即符合”。
- **证据**：`results/rust-rules-integration.md`、`rules/` diff、`AGENTS.md` diff、门禁输出、链接检查报告。
- **依赖**：T063（标准矩阵）、T064（结构）、T065–T069（结论）、Q7／Q8 已裁；排在 T069 之后。
- **待裁**：无（Q1–Q8 已裁）。

## 4 缓存治理专章（T066 细化）

### 4.1 缓存分类

| 类 | 路径 | 所有者 | 默认动作 | 预算／保留 | 保护级 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| 源码依赖缓存 | `~/.cargo/registry/{index,cache,src}`、`~/.cargo/git/db` | Cargo | 保留；可清 | 5 GB／30 天 | 中 |
| 构建缓存 | `sep-core/target/{debug,release}` | Cargo | 保留；按预算清 | 4 GB／7 天 | 中 |
| 构建加速 | `.sccache`（若采纳） | sccache | 保留；可清 | 2 GB／7 天 | 低 |
| 工具缓存 | `.mimosa` | 安全扫描插件 | 按开关清 | 1 GB／7 天 | 低 |
| 站点缓存 | `.vitepress/cache`、`cache-build`、`node_modules/.cache` | 站点 | 可清 | 1 GB／7 天 | 低 |
| 站点产物 | `.vitepress/dist`、`public/mathjax` | 构建 | 可清／可再生 | 500 MB／按需 | 低 |
| 运行报告 | `state/` | 各工具 | 保留近期；按天清 | 1 GB／30 天 | 中（含证据） |
| 会话草稿 | `script/` | 会话 | 按天清 | 1 GB／7 天 | 低（不可入库） |
| Python 缓存 | `__pycache__`、`.pytest_cache`、`.mypy_cache`、`.ruff_cache` | Python | 可清 | 100 MB／7 天 | 低 |
| CI 缓存 | `actions/cache` | CI | 键控；按预算 | 5 GB | 中 |
| 密钥／凭证 | `.secrets/`、环境变量 | 用户 | **永不清理** | — | 最高 |

### 4.2 优化目标

- 冷构（清 target＋CI 缓存）≤ 基线＋20%；热构（缓存命中）≤ 基线 50%。
- CI 缓存命中率 ≥80%（依赖不变时）；恢复时长 ≤60 s。
- 本地 `target` ≤4 GB；CI 缓存 ≤5 GB；`.mimosa` ≤1 GB；`script/` ≤1 GB；`state/` ≤1 GB（Q7 裁 C：从宽档，按需清理）。
- 净构复验每周一次；连续 4 周无“缓存假绿”。
- 超预算只告警并写报告，不自动删除；`--go` 仍需显式。
- 缓存键变更必须写 changelog；旧键保留 7 天后清理。

### 4.3 验收

`sep clean --cache --json` 输出 `targets[]`（路径／类别／文件数／字节／预算／超限／eligible／reason）、`total_bytes`、`budget`、`over_budget`；`--go` 幂等；CI job summary 输出 `cache-hit`、体积、恢复时长；`results/cache-policy.md` 有基线、预算、键设计、复验记录。

## 5 构建与依赖治理专章（T065 细化）

| 环节 | 目标 | 验收 |
| ---- | ---- | ---- |
| 工具链 | Q5 裁 C：滚动 latest stable，不钉版本；release 记录 `rustc -V`；不承诺 MSRV | CI 与本地同版本；release note 有 `rustc -V`；跨版本不承诺字节一致 |
| 依赖 | 直接依赖有理由；传递依赖无重复／无漏洞／许可证合规 | `DEPENDENCIES.md` 100%；`cargo deny` 绿；`cargo tree -d` 空或白名单 |
| 锁文件 | 入库、`--locked`、升级独立提交 | `Cargo.lock` 变更单独 commit；CI `--locked` |
| Profile | release 体积／性能平衡；dev 可调试 | `cargo bloat` 基线；二进制 ≤10 MB；`panic=abort` 保留 |
| 可复现 | 两次净构字节一致 | SHA-256 比对；差异逐项登记 |
| 供应链 | SBOM＋provenance＋checksum | release 附件齐全；`SUPPLY-CHAIN.md` 从草案转正 |
| 发布 | SemVer＋CHANGELOG＋tag | `CHANGELOG.md` 有 `Unreleased`；tag 与版本一致 |
| 文档 | README／设计／测试／运维 | `cargo doc` 0 warning；文档清单 100% |

## 6 垃圾清理专章（T067 细化）

### 6.1 分类与保留

| 类 | 示例 | 可再生 | 保留 | 删除方式 |
| ---- | ---- | ---- | ---- | ---- |
| 构建产物 | `target/debug`、`target/release`、`.rlib`、`.rmeta` | 是 | release 二进制保留；其余 7 天 | `sep clean --cache --include-target` |
| 测试产物 | `target/debug/deps`、覆盖率、快照临时 | 是 | 7 天 | 同上 |
| 运行报告 | `state/*.json`、`state/axis/*` | 部分 | 30 天 | `sep clean --state`（新增） |
| 会话草稿 | `script/*` | 否（但非源） | 7 天 | `sep clean --script`（新增） |
| 工具缓存 | `.mimosa` | 是 | 7 天 | `--include-mimosa` |
| 站点缓存 | `.vitepress/cache`、`dist`、`public/mathjax` | 是 | 7 天 | `sep clean --cache` 扩展 |
| Python 缓存 | `__pycache__`、`.pytest_cache` 等 | 是 | 7 天 | `sep clean --cache` |
| CI 工件 | artifact、日志 | 是 | 14 天 | GitHub retention |
| 密钥 | `.secrets/`、token | 否 | 永久 | **不删** |

### 6.2 验收

- 分类表 100%；`sep clean --cache --json` 覆盖全部类；干跑含预算与超限；`--go` 幂等；保护件 0 误删；符号链接／越界拒绝；Windows 长路径与只读文件失败逐项报告。
- 磁盘目标（Q7 裁 C，从宽档）：`target` ≤4 GB、`script/` ≤1 GB、`state/` ≤1 GB、`.mimosa` ≤1 GB；不设单一总盘硬线；超预算告警，按需清理，不自动删除。
- `check junk`＋`clean --check --strict` 双绿；根目录白名单不变；`git clean -ndX` 无意外可删源文件。

## 7 全面 Rust 化范围矩阵（T068／T069）

### 7.1 本地脚本分层

| 层 | 范围 | 数量（2026-12-03） | 处置 | 验收 |
| ---- | ---- | ---- | ---- | ---- |
| A | `rules/05/tools.md` 登记、非废弃 | 112 非测试（58 ported／7 partial／36 missing／11 retire）＋81 测试（7 迁／74 余） | 全部 Rust 化；retire 者删除 | Tier A 计数 0 |
| B | CI 直接调用、未登记 | `specs/053` 2 件（T056） | Rust 化 | 工作流无 Python |
| C | `specs/**/bin` 一次性战役脚本 | 404 py | 分类：一次性留档／仍被文档调用者升 B；不逐个重写 | 清单＋裁定 |
| D | `script/` 本地草稿 | 2.1 GB | 不迁；按 T067 清理 | 预算与保留期 |

> 2026-12-03 Q1 裁定 **A**：Tier A＋B 全迁；Tier C 只分类留档（仍被文档调用者升 B）；Tier D 只清理，不迁。

### 7.2 CI 第三方白名单（Q2 已裁 **B**：仅格式／分析／PDF）

| 类别 | 工具 | 工作流 | 用途 | 保留理由 | 替代评估 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| 格式 | markdownlint-cli2／autocorrect／md-padding | `format.yml` | Markdown 格式与机械修复 | Rust 无等价规则集；ADR-0014 已定 Bun 直跑 | 自研成本高于收益 |
| 分析 | lychee | `links.yml` | 链接检查 | Rust 二进制；直接运行，不经 Python | 保留 |
| 分析 | CodeQL | `codeql.yml` | SAST | GitHub 原生；Rust 支持待核 | 保留 actions／JS；Rust 语言支持核证后定 |
| 分析 | SonarQube Cloud | `sonar.yml` | 静态分析／质量门 | 外部服务；Rust 覆盖率接入待核 | 保留，移除 Python coverage |
| PDF | weasyprint／mdconv | `create-pdf.yml` | PDF／EPUB | 2026-12-03 用户裁定豁免 | 保留 |

> 白名单**只有三类**：格式／分析／PDF。以下不占白名单名额，但也不得承载门禁判据：`cargo-deny-action` 改直跑 `cargo deny`；`Auto-Assign` 仅 issue／PR 自动化、无 Python、钉版；GitHub 平台 action 属平台原语。白名单外的一切 `setup-python`／`python tools/`／内联 Python 均须清除；白名单每项在 `rules/05/ci-workflows.md` 注明理由与替代方案。

### 7.3 第三方 Rust 辅助工具（Q8 已裁 A）

| 工具 | 用途 | 默认使用面 | 硬条件 |
| ---- | ---- | ---- | ---- |
| `sccache` | 编译缓存 | 本地；可选 CI | 钉版；报命中率与净构复验；不替代 registry 缓存 |
| `cargo-nextest` | 测试运行器 | 本地；可选 CI | 与 `cargo test` 同 pass／fail；不改变门禁判据 |
| `cargo-llvm-cov` | 覆盖率 | 本地／CI 报告 | 基线＋ratchet；2026-12-14 用户批准 CI 硬门 46%（CI Linux 实测 46.13%；Windows 本地同套测试 51.75%），后续按 `specs/080-coverage-backfill` 逐级上调 |
| `zizmor` | GitHub Actions 安全分析 | 本地；进 CI 须归“分析”类并增 §7.2 行 | 只产报告；规则稳定前不阻断 |
| `cargo-spdx`／`syft` | SPDX 3.0.1 SBOM | release | 钉版；SPDX 3.0.1 校验；不声称 ISO 编号 |
| `cargo-bloat` | 体积分析 | 本地／报告 | 基线；对照 10 MB 预算 |
| `cargo-machete`／`cargo-shear` | 未用依赖 | 本地／审计 | 只产候选，人工裁定 |
| `cargo-semver-checks` | API 兼容 | lib 化后本地／CI | 仅公共 API；基线前不阻断 |

> 共同条件：钉版并记入 `DEPENDENCIES.md` 式清单；写用途、替代方案、替换条件；过 ≥3 件试金石（ADR-0039）；不得成为运行时依赖；不得借“辅助工具”进入门禁或绕过 Q2 白名单。任何一项要进 CI 门禁，须按 §11 另行批准并补 §7.2。

## 8 执行顺序与并行分组

| 阶段 | 组 | 任务 | 依赖 | 文件域 |
| ---- | ---- | ---- | ---- | ---- |
| P0 | 基线 | T063 | 无 | results／rules／ADR |
| P1 | 结构／构建／缓存／清理 | T064、T065、T066、T067 | T063；T065→T066 | 根／Cargo／CI／clean |
| P2 | 本地脚本 | T068 | T039／T031／T034／T056／T040；T063 | tools／sep-core |
| P3 | CI | T069 | T068、T055、T063 | workflows／rules/05 |
| P4 | 规则合入 | T070 | T063–T069；Q7／Q8 已裁 | rules／AGENTS.md |
| P5 | 收口 | T060–T062 | 全部 | 全仓 |

- 同树写串行提交；P1 四任务可跨会话并行，但 `Cargo.toml`／`main.rs`／`checks/all.rs` 为共享面，须先分区或串行。
- P2 与 P1 可部分并行（脚本域 vs 构建域），但 `sep-core/src/main.rs` 仍为单点；若并行，先完成 T064 的 CLI 分区。
- P3 必须等 T068 的 Tier B 与 T055 的门禁齐备；不得提前删 Python CI（ADR-0107 先补后删）。
- P4 的 T070 只改规则与 `AGENTS.md`，不改代码；Q7／Q8 未裁不得开工。
- P5 的 T060 全量验证、T061 文档同步、T062 收口不并行。

## 9 证据、独立复算与返工归因

1. **基准钉**：每任务开工记录 commit、`rustc -V`、`cargo -V`、`Cargo.lock` SHA-256、target triple、日期；写入 `results/<task>-baseline.md`。
2. **试金石**：新工具／新缓存／新发布链先做 ≥3 件样本（ADR-0039 §10）；样本不过即停，记录替代方案。
3. **独立复算**：完成主张须由另一会话或净构环境复跑验收命令；不以“已运行”“已提交”代验收；关键数字（体积、时间、计数）双次测量取中位数。
4. **返工归因**：按 R1 验收维度缺口／R2 手段先行／R3 基准漂移／R4 写入路径脱核／R5 证据推演登记；同一成因二次发案升级防线。
5. **证据落点**：`results/<task>-*.md`；标准矩阵 `results/engineering-standards-matrix.md`；缓存／清理策略 `results/cache-policy.md`／`results/cleanup-policy.md`；CI `results/ci-rustification.md`。

## 10 裁定问题（Q1–Q8 已闭合，2026-12-03）

> Q1–Q8 已全部裁定；实施前如需变更，按 §11 重新裁定并更新 `results/w6-rulings.md`。未获批开工前不得执行 T063–T070。

| 编号 | 问题 | 选项 | 推荐默认 | 影响 |
| ---- | ---- | ---- | ---- | ---- |
| Q1 | “本地长期脚本”范围 | A＝登记表＋CI 调用；B＝A＋全部 `specs/**/bin`；C＝仅 `tools/*.py` | **已裁 A（2026-12-03）**：Tier A＋B；Tier C 分类留档；Tier D 清理 | T068 范围为登记表＋CI 调用；404 个 `specs/**/bin` 不逐个重写 |
| Q2 | CI 必要第三方白名单 | 见 §7.2；可增删 | **已裁 B（2026-12-03）**：仅格式／分析／PDF 三类；Auto-Assign／平台 action 不计入；cargo-deny 直跑 | 决定 T069 验收口径 |
| Q3 | “符合标准”口径 | 对标＋条款映射＋证据；或认证 | **已裁 A（2026-12-03）**：条款级对标，不认证；矩阵逐条给证据与偏离 | 决定 T063 交付形态 |
| Q4 | 项目结构 | 单 crate；workspace＋单 crate；workspace＋lib＋bin | **已裁 C（2026-12-03）**：workspace＋lib＋bin，分 C1（workspace）／C2（lib＋bin）两步 | 决定 T064 改动面；C2 前并行仍受 `main.rs` 单点限制 |
| Q5 | MSRV／工具链 | 保持 1.100；或降至 edition 2024 最低 1.85；或滚动 latest stable | **已裁 C（2026-12-03）**：滚动 latest stable，不钉版本、不承诺 MSRV；可复现限同一 rustc 版本 | 决定 T065 工具链与 CI；跨版本不承诺字节一致 |
| Q6 | SBOM／签名 | SPDX 3.0.1 或 CycloneDX 1.7；GitHub attestation 或 Sigstore | **已裁 B（2026-12-03）**：SPDX 3.0.1＋GitHub attestation＋SHA-256；不用 CycloneDX／cosign | 决定 T065 发布链 |
| Q7 | 预算数值 | target 3 GB／CI 5 GB／.mimosa 1 GB／script 500 MB／state 500 MB／二进制 10 MB | **已裁 C（2026-12-03）从宽档**：target 4 GB／CI 5 GB／.mimosa 1 GB／script 1 GB／state 1 GB／二进制 10 MB；按需清理，不自动删除 | 决定 T066／T067 红线与清理频率 |
| Q8 | 第三方 Rust 工具 | 允许 sccache／nextest／llvm-cov／zizmor／cargo-spdx／syft 等 | **已裁 A（2026-12-03）**：允许作构建／测试／审计辅助；钉版、理由、可替换；不进 Q2 白名单、不承载门禁判据 | 决定 T065／T069 工具面 |

> Q1–Q8 已闭合；变更须按 §11 重新裁定并更新 `results/w6-rulings.md`。

## 11 变更控制

- 本任务书修订须经用户批准；任务号、验收判据、白名单、预算数值的任何变更记入 `tasks.md` 头注与 `results/` 变更记录。
- 新增标准、放宽依赖白名单、删除工作流、改变结构、删除 Python 均属不可逆或高影响动作，须先出 ADR／任务书修订，再执行。
- 执行中发现范围扩大、验收不可达或与既有规则冲突，立即停手，向用户提问并按 §10／§11 登记裁定，不得自行降级验收。
- 本任务书不替代 070 spec／plan／tasks；冲突时以用户最新裁定为准，其次本任务书，其次 070 tasks.md。
