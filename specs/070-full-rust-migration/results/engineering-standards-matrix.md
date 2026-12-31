# 工程标准适用性矩阵（T063，2026-12-03）

- 任务：`specs/070-full-rust-migration/ren-wu-shu-rust-engineering.md` §3/T063、§2
- 口径：Q3 裁 A——条款级对标，不认证；每条给“条款／要求→承接规则／代码→判定器／证据→偏离”
- 核证：标准号、版本、现行状态按 `rules/03` 查官方来源，检索日 2026-12-03；未核证只写“候选”
- 单一事实源：标准登记只改 `rules/standards.json`；本文件是矩阵与差距记录，不替代登记册
- 范围隔离：ISO/IEC 25010 仅用于 `sep-core` 工具质量，不用于译文质量；译文质量仍用 ISO 5060／CY/T 266

## 1 矩阵

| 域 | 标准／框架 | 版本／状态（2026-12-03） | 适用面 | 条款／要求 | 承接规则／代码 | 判定器／证据 | 缺口 | 决策 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| 生命周期 | ISO/IEC/IEEE 12207:2026 | 现行（2026-04；2017 版已废止） | 配置管理、验证、维护、发布 | 过程架构与生命周期过程 | `rules/09-process-standard.md`；`rules/06-governance.md` | `sep check v2`、`sep check stages` | 构建／发布／缓存条款未逐条映射 | 已登记 C45；条款级对标，不认证 |
| 需求 | ISO/IEC/IEEE 29148:2018 | 现行（2018 版；2024 复审确认） | 任务书与验收判据 | 需求规格、可验证性 | `specs/` 模板；T063 本文件 | `check_doc_shape`、`sep specs index --check` | 工程质量需求未单列 | 已登记 C50；T063 起补工程质量需求 |
| 信息项 | ISO/IEC/IEEE 15289:2019 | 现行（2019 版；2026-06-11 转 90.92 修订） | 计划、报告、记录 | 信息项内容与属性 | `specs/results/`；`rules/09` | `check_doc_shape`、`check_doc_size` | 构建／SBOM／发布记录未覆盖 | 已登记 C52；T065 补 SBOM／发布记录 |
| 用户文档 | ISO/IEC/IEEE 26514:2022 | 现行（2022 版） | README／CONTRIBUTING／运维手册 | 用户文档编制 | `README.md`、`CONTRIBUTING.md`、`.github/SECURITY.md` | 链接检查、`check_doc_shape` | 缺 CHANGELOG／运维手册 | 已登记 C51；T064 补 |
| 产品质量 | ISO/IEC 25010:2023 | 现行（Ed.2，2023-11，60.60） | **仅 `sep-core` 工具质量** | 九特性：功能适合性、可靠性、维护性、性能、安全性等 | `rules/10-standards-clauses.md`（T070 落 rust-engineering） | `cargo test`／`clippy`／`cargo deny`／`cargo bloat` | `not_adopted` 旧条允许仅作工具质量；无度量基线 | 候选；限定工具域，不碰译文 |
| 质量评价 | ISO/IEC 25040:2024 | 现行（Ed.2，2024-09） | 评价过程与指标 | 评价计划、指标、结论 | 本矩阵；T065／T066 度量 | `results/*` 基线表 | 无评价计划 | 候选；旧版 25040:2011 已撤销，禁用 |
| 测试 | ISO/IEC/IEEE 29119-1:2022 | 现行（Ed.2） | 测试概念与过程 | 测试过程、文档、技术 | `cargo test`、`sep golden`、parity 报告 | `cargo test --locked`；`sep golden --all` | 缺测试计划与覆盖率口径 | 候选；与 29119-2/-3/-4/-5 同组 |
| 测试 | ISO/IEC/IEEE 29119-2:2021 | 现行（Ed.2） | 测试过程 | 组织／管理／动态测试过程 | 同上 | 同上 | 同上 | 候选 |
| 测试 | ISO/IEC/IEEE 29119-3:2021 | 现行（Ed.2） | 测试文档 | 测试计划、设计、报告 | `results/` 测试记录 | `check_doc_shape` | 文档模板未建 | 候选 |
| 测试 | ISO/IEC/IEEE 29119-4:2021 | 现行（Ed.2） | 测试技术 | 黑盒／白盒技术 | 单测、黄金、性质测试 | `cargo test` | 性质测试覆盖待建 | 候选 |
| 测试 | ISO/IEC/IEEE 29119-5:2024 | 现行（Ed.2） | 关键字驱动测试 | 关键字驱动 | 暂不适用 | — | 无关键字驱动层 | 候选；本轮不落地 |
| 结构质量 | ISO/IEC 5055:2021 | 现行（Ed.1，2021-03） | 自动源码质量度量 | 结构质量度量（对应 25010 四特性） | `cargo clippy`；T065 度量基线 | `cargo clippy -D warnings` | 无度量基线与阈值 | 候选；T065 建基线 |
| 安全治理 | ISO/IEC 27001:2022 | 现行（含 Amd 1:2024） | 参考，不认证 | ISMS 要求 | `.github/SECURITY.md`、dependabot | 安全策略检查 | 缺资产清单／风险评估／演练 | 候选（参考）；不声称认证 |
| 安全治理 | ISO/IEC 27002:2022 | 现行（Ed.3） | 参考，不认证 | 信息安全控制 | 同上 | 同上 | 同上 | 候选（参考）；不声称认证 |
| 许可合规 | ISO/IEC 5230:2020 | 现行（Ed.1，2020-12） | 开源许可合规程序 | 许可政策、培训、审计 | `deny.toml`、`LICENSE`、T064 REUSE | `cargo deny check`；REUSE lint | 缺 OpenChain 式程序与培训记录 | 候选；T064 建程序 |
| SBOM | **SPDX 3.0.1** | 现行（2024-12 维护版） | 依赖清单与许可证 | SPDX 3.0.1 数据模型与序列化 | `sep-core/SUPPLY-CHAIN.md`；T065 发布链 | `release.yml` 生成 SPDX 3.0.1 SBOM（`sep-core.spdx.json`）＋`SHA256SUMS` | 已生成并随 release 归档（2026-12-31 复核） | **已登记 C68**；Q6 裁 B；不声称 ISO 编号 |
| SBOM／ISO | ISO/IEC 5962:2021 | 现行（2021；对应 SPDX 2.2.1） | SPDX 2.2.1 的 ISO 标准 | SPDX 2.2.1 | 同上 | 同上 | Ed.2（SPDX 3.0）2026-12 处 60.00 付印 | **已登记 C69**；SPDX 3.0.x 非 ISO 编号 |
| 供应链 | SLSA v1.0 | 行业框架（2023-04-19 稳定） | 构建出处 | provenance 等级 | GitHub `attest-build-provenance` | provenance 文件；release 附件 | 已接线：`release.yml` 的 `actions/attest-build-provenance`（2026-12-31 复核） | 候选；Q6 裁 B |
| 供应链 | NIST SP 800-218 SSDF v1.1 | 行业框架（2022-02 终稿；v1.2 草案待核） | 安全开发 | 组织／保护／生产／响应 | `.github/SECURITY.md`、CI | 安全策略与 CI 记录 | 无 SSDF 条款映射 | 候选；T070 映射 |
| 供应链 | OpenSSF Scorecard | 行业工具（持续更新，无固定版） | 仓库安全基线 | 分支保护、依赖更新、令牌权限等 | GitHub 设置、dependabot | Scorecard 报告 | 已建基线 `specs/070-full-rust-migration/results/scorecard-baseline.md`；`scorecard.yml` 周跑＋main push（2026-12-31 复核） | 候选；T064 记录基线 |
| 文档（GB） | GB/T 8567-2006 | 现行（2006-07-01 实施） | 软件文档编制 | 文档编制规范 | `README.md`、`specs/`、`sep-core/README.md` | `check_doc_shape`、`check_doc_size` | 缺软件设计／测试／运维文档 | 候选；T064／T061 补 |
| 质量（GB） | GB/T 25000.51-2016 | 现行（采 ISO/IEC 25051:2014） | 就绪可用软件产品质量要求与测试 | 质量要求与测试细则 | `sep-core` 测试与发布 | `cargo test`／`cargo bloat`／release 记录 | 未映射功能／性能／安全指标 | 候选；T065 映射 |
| 安全（GB） | GB/T 22239-2019 | 现行（2019-12-01 实施） | 等级保护基本要求 | 定级、备案、测评 | — | — | 本项目为静态站＋CLI，非境内定级对象 | **不采纳**；写入 `not_adopted` 并留理由 |
| 安全编码（GB） | GB/T 38674-2020 | 现行（2025-12-08 复审结论：继续有效） | 应用软件安全编程 | 输入校验、错误处理、最小权限 | `cargo clippy`、`sep` 错误码 | `cargo clippy -D warnings`；代码审计 | 无条款映射 | 已登记 C83；T070 映射 |
| 版本 | SemVer 2.0.0 | 行业规范 | 版本策略 | 主／次／补丁版本语义 | `CHANGELOG.md`、release tag | tag 与版本一致性检查 | 无版本策略 | 候选；T064／T065 建 |
| 变更日志 | Keep a Changelog 1.1.0 | 行业规范 | 变更日志 | Added／Changed／Fixed 等 | `CHANGELOG.md` | `check_doc_shape` | 缺 CHANGELOG | 候选；T064 建 |
| 提交 | Conventional Commits 1.0.0 | 行业规范 | 提交信息 | 类型／范围／描述 | 提交纪律（中文一行） | 人工复核 | 与现行中文一行提交不完全一致 | 候选；只作参考，不强制改写历史 |
| 许可标注 | REUSE 3.3 | 行业规范（2024-11-14） | 文件级许可与版权 | SPDX 头／`.reuse/dep5` | `LICENSES/`、代码／配置／规则文件 | REUSE lint | 已落地 `REUSE.toml` 全量覆盖（2026-12-26 起；2026-12-31 复核） | 候选（程序性认证）；T064 落地 |

## 2 核证要点

1. **ISO/IEC 25040**：2011 版已撤销（95.99），现行是 **25040:2024**；不得再登记 2011 版为现行。
2. **ISO/IEC/IEEE 29119**：2013／2015／2016 旧版已废止；现行 -1:2022、-2:2021、-3:2021、-4:2021、-5:2024。
3. **ISO/IEC 5962**：2021 版对应 **SPDX 2.2.1**；SPDX 3.0.1 是 2024-12 的 SPDX 维护版，**不是** ISO 编号。ISO/IEC 5962 Ed.2（对应 SPDX 3.0）2026-12 处 60.00 付印，未达 60.60，发布后另评。
4. **ISO/IEC 25010**：现行 2023 版；本项目只用于 `sep-core` 工具质量，不用于译文质量；`rules/standards.json` 的 `not_adopted` 条已明确“不直接适用于译文质量、仅可作工具产品质量”，不得据此声称译文符合 25010。
5. **GB/T 22239-2019**：本项目为静态站＋CLI，不是境内定级对象；列入 `not_adopted`，不声称等级保护测评。
6. **GB/T 8567-2006／GB/T 25000.51-2016／GB/T 38674-2020**：官方检索均为现行；GB/T 38674 2025-12-08 复审结论待核。
7. **行业框架**：SLSA、SSDF、Scorecard、REUSE、SemVer、Keep a Changelog、Conventional Commits 均非 ISO/GB 标准，登记时注明“框架／行业规范”，不得写成“符合某标准”。

## 3 登记与证据

- 已登记：`C68` SPDX 3.0.1、`C69` ISO/IEC 5962:2021。
- 本矩阵其余“候选”在 T063 按 `rules/03` 补齐 `owner`／`source`／`checked` 后写入 `rules/standards.json` 的 `cited` 层；`adopted` 层须等 T070 把条款写入 `rules/` 并有判定器后再加。
- 证据：`sep check standards` 4/4 通过；`sep check standards-table --check` `matches: true`；README 标准表由 `sep check standards-table --write` 生成。
- 不作认证声明：本文件不构成 ISO／GB 认证、等级保护测评或供应链安全认证。

## 4 与 070 任务的接口

| 任务 | 用到的标准条目 | 验收证据 |
| ---- | ---- | ---- |
| T064 | 25010（维护性）、5230、REUSE 3.3、Keep a Changelog、SemVer | 社区文件清单、REUSE lint、CHANGELOG |
| T065 | 5962／SPDX 3.0.1、SLSA v1.0、SSDF、5055、29119 | SBOM、provenance、checksums、测试计划、clippy 基线 |
| T066 | 25040:2024、25010（性能／可靠性） | 缓存分类表、命中率／体积／恢复时长报告 |
| T067 | 15289（记录）、15489／26162（记录管理） | 清理分类表、保留期、审计报告 |
| T068／T069 | 29119、5055、27001／27002（参考） | Rust 测试、CI 门禁、安全策略 |
| T070 | 全部 | 规则条款单一 owner、判定器、偏离登记 |
