# 089 全量审计与整改：五对象、Zola 生态与 Rust 工程治理

**状态**：已完成（2026-12-30；22 册审计分册与实施记录落盘，SEP-CN／Thorndike／zola-sep／壳仓整改已推送并回归，主题 `v3.2.0` 发布、`v3` 快进；证据见 `results/audit-2026-12-30/10-implementation-log.md`）

- 编号：`specs/089-comprehensive-audit-and-remediation`；立项日期：2026-12-30
- 承办：主代理（用户 2026-12-30 当轮显式批准使用子代理；子代理只读调研或在隔离 worktree/临时目录起草，主代理逐条复核证据并单线程负责原工作区写入、提交与推送）
- 上位：宪法（零信任、可追溯、单一事实源、流程先行、体例即契约、知难行易）；`rules/08-intent-first.md`；`rules/06-governance.md`；`rules/05/rust-engineering.md`；ADR-0104/0111/0123/0134/0135/0144
- 审计产物目录：`specs/089-comprehensive-audit-and-remediation/results/audit-2026-12-30/`

## 0 方向声明（`rules/08` §1）

### 0.1 意图复述

用户原话要点：对当前 SEP-CN 项目、`thorndike-history-of-magic` 项目、SEP 主题项目 `zola-sep` 及其 1 个部署网站（`taophilosophy.github.io`）与 1 个演示网站（`taophilosophy.github.io/zola-sep/`）进行全面、逐项、可复核的深入审计，覆盖代码与全部相关文档并交叉验证；研读 Zola 主分支与生产钉版源码/文档（配置合并、Sass、Tera、feed、多语言、Markdown、资源 URL 等），并联网审计至少 10 款主流主题源码；盘点主题全部实现点并逐项判定为复用内建能力、最佳实践或 hack，实证关键假设后据结论去 hack、按最佳实践改进并保持向后兼容；主题与部署站点不得硬编码站点事实，可由主题提供的能力一律解耦为主题选项；充分研读 Vercel 官方文档以保障部署正确合理（随后用户澄清记错并回退：无 Vercel，仅 GitHub Pages 部署，Vercel 研读只作专题参考与最佳实践转化）；按开源规范、行业规范、软件工程理论与国家/国际标准优化 Rust 项目结构、缓存管理、构建管理与垃圾清理机制；实施后跑构建与回归、提交推送并验证 Pages 部署；对既往全部相关结论重审。

### 0.2 目标与非目标

**目标**：

1. 五对象全量审计：逐文件静态核查＋实测复现＋跨仓交叉验证；每条问题含位置（commit＋文件＋行号）、证据、严重程度、影响范围、修复建议、处置状态。
2. 既往结论重审：纠正错误根因（如 `.well-known` 404）、假修复、账目失真、误报与过时假设。
3. Zola 生态研读：`master`（`9e243b4e`）与 `v0.23.6`（`1969d846`）双版本源码＋官方文档＋二进制夹具实证；16 款主流主题源码级审计（含用户点名 tabi、adidoks、duckquill、anemone、even）。
4. 主题去 hack 与解耦：站点事实硬编码清除、配置/词典/数据路径统一、确定性 bug 修复、向后兼容保持；全部实现点三分法台账。
5. 部署链修正：GitHub Pages 部署正确、可验证；`security.txt` 符合 RFC 9116 且归属正确；点文件上传安全边界；质量门不重复、缓存不跨信任边界。
6. Rust 工程治理：三处工作区（`zola-sep/tools`、`SEP-CN/sep-core`、`thorndike` 的 `thorndike-core` 与 fork `sep-core` 非 WIP 文件）安全、缓存、构建、清理机制落地，明确目标、适用范围与验收标准。
7. 回归与发布：本地全量门禁与干净快照复算通过；推送相关提交；主题 `v3.2.0` 发布并快进 `v3`；验证 Pages 部署线上结果。

**非目标**：

- 不改 `html/` 原始抓取冻结面；不手改 `en/` 镜像；不重译或批量改写 `zh/` 译文、TBX 词条数据与 Thorndike 转写/勘误内容数据。
- 不碰其他会话未提交 WIP 文件；不代提交、不清理、不 stash、不 reset 他人改动。
- 不引入 `unsafe`、MSVC/GNU 工具链、构建期 Node/Bun 依赖；不启用 Vercel 部署、不新增 Vercel 配置文件。
- 不删除 1.x/2.x 兼容路径；不改变既有公开配置键、TOC JSON 契约、CLI 正常调用语义、URL 结构与公开 DOM 钩子的兼容性。

### 0.3 验收判据（可执行二值）

| 领域 | 判据 |
| ---- | ---- |
| 审计交付 | 各分册落盘各仓白名单目录，单文件 <1000 行且 <100KB；每条发现含七要素；既往重审表逐项给出纠正结论与证据 |
| Zola 研读 | `master` 与 `v0.23.6` 关键机制均有源码行号＋官方文档＋实测三重证据；关键假设表逐项判定成立/证伪 |
| 主题资产 | `zola-sep` 的 `cargo fmt --check`、`cargo test --workspace`（含新增 `test` 门禁）、`clippy --workspace --all-targets --features sepctl/browser -- -D warnings -D unsafe_code`、`cargo doc` 全绿；`.github` 工作流全过 `actionlint`；`reuse lint` 通过；`v3.2.0` Release 与 `v3` 快进真实成功 |
| 壳仓部署 | push `main` 触发 `deploy.yml` 的 `quality_gate`＋`build`＋`deploy`＋线上探针全绿；线上 `/.well-known/security.txt` 200 且 Contact/Policy/Canonical 归属本仓、`/security.txt` 200、`build-info.json` 与推送 SHA 一致；主题演示站 `e65d68d` 线上正常 |
| SEP-CN Rust | 非 WIP 代码改动在干净快照通过 `cargo fmt --check`、`cargo test --locked`、`cargo clippy --all-targets -- -D warnings -D unsafe_code`；`sep clean --check --strict` 本仓干净态 exit 0 且 junction 逃逸负控被拦；TBX 新解析器对真实文件零数据漂移且门禁全绿；既有 31 门本地全量在隔离树不误红 |
| Thorndike Rust | 非 WIP 改动通过 `cargo test --locked` / `clippy -D warnings -D unsafe_code` / `check toolchain` / `check pages` / `summary build --check` / `sep clean --check --strict`；`wm` 输出覆盖输入被拒且原文件零变化；`links.yml` 真实 lychee 正控 exit 0、负控非零 |
| 平台与治理 | SEP-CN 启用 push protection 与 `main-protection`（仅 deletion＋non_fast_forward）；主题 `semver-tag-protection`（`refs/tags/v*.*.*`，deletion＋non_fast_forward，不挡新 tag）；代码扫描告警优先真修复，残余静态误报书面 dismiss 须逐条留证 |

### 0.4 作废条件

- 混入其他会话 WIP、覆盖原工作区并发文件、提交夹带非己方文件。
- 引入 `unsafe`、MSVC/GNU 工具链或构建期 Node 依赖。
- 破坏向后兼容（删除兼容键/路径导致既有站点构建失败，且未获批准）。
- 门禁假绿：判据放宽、负控失效、测试未真实运行或仅凭自报。
- 改动 `html/`、`en/` 镜像或 `zh/` 译文数据（工具生成物在契约内重生成除外）。

### 0.5 约束与代价

- 用户确认 D1–D9：原工作区直改＋逐文件 `--only` 提交（不碰他人 WIP）；仅 GitHub Pages 部署；禁站点事实硬编码＋严格向后兼容；三处 Rust 全覆盖（仅非 WIP）；主题发 `v3.2.0` 并快进 `v3`；平台最小安全设置变更＋残余静态误报凭证据书面 dismiss。
- 防误红阀：门禁收紧先在干净全量数据实测；若揭露大规模存量差异，只加精确度量与显式 strict 开关，不擅改语料或把主干推红。
- 理论基础与标准：ISO/IEC/IEEE 12207:2026、29148:2018、15289:2019、26514:2022、29119 系列、ISO/IEC 25010:2023、5055:2021、27001/27002、SLSA 1.0、REUSE 3.3、SemVer 2.0.0、Keep a Changelog 1.1.0、SPDX 3.0.1（与 ISO/IEC 5962:2021 关系如实表述）、WCAG 2.2 AA、CSP Level 3、SRI、RFC 9116、RFC 4287、RFC 3339、Zola 0.23.6、Cargo/Rust 1.101；条款级对标，不声称认证。

## 1 决策记录（用户逐题确认）

| 编号 | 议题 | 裁定 |
| ---- | ---- | ---- |
| D1 | 并发工作树与推送隔离 | 原工作区直接改并逐文件提交；`git commit --only -- <显式路径>`；不 stash/reset/force；WIP 仅只读审计 |
| D2 | Vercel 定位 | 用户澄清记错并回退：无 Vercel，仅 GitHub Pages 部署；Vercel 文档研读作为专题参考与最佳实践转化，不新增 Vercel 配置 |
| D3 | 站点拓扑 | 部署网站＝`taophilosophy.github.io`（SEP-CN 阅读站）；演示网站＝`taophilosophy.github.io/zola-sep/`；Pages 继续完整发布 |
| D4 | 硬编码边界 | 禁止站点/项目特定事实硬编码；允许通用机制默认值作为可覆盖主题选项；严格向后兼容现有键/CLI/URL/契约 |
| D5 | Rust 修复范围 | 三处工作区全覆盖，仅改非 WIP 文件；含缓存/构建/清理、数据损坏修复、门禁假绿修复与文档 SSOT/许可更正 |
| D6 | 主题发版 | 修复 `release.yml` 后发布 `v3.2.0` 并快进 `v3`（不 force）；真实发版验证 S-05 闭环 |
| D7 | 平台与告警 | 最小安全设置：SEP-CN push protection＋基础 ruleset；主题 semver tag ruleset；告警优先真修复，残余静态误报凭证据书面 dismiss |

## 2 实施工作包

见 `plan.md` 与 `tasks.md`；每包在隔离分支 worktree 起草并验证，主代理逐文件复核且确认原工作区目标无 WIP 后应用、提交、推送，再以干净快照复算全量门禁。
