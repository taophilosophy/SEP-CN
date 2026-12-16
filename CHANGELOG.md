# 变更日志

本文件记录 `sep` 工程与仓库工程治理变更，不替代词条内容变更记录。格式遵循 Keep a Changelog 1.1.0；版本遵循 SemVer 2.0.0。

## [Unreleased]

### Added

- 070 W6：根 workspace、`sep-core` lib＋bin 结构、统一 profiles／lints／dependencies（ADR-0108）。
- 070 W6：标准登记册新增软件工程与供应链安全域；登记 SPDX 3.0.1 与 ISO/IEC 5962:2021（C68／C69）。
- 070 W6：结构、工具链、依赖与供应链、缓存与产物治理 4 份 ADR（0108–0111）。
- 开源治理文件：GOVERNANCE、CODEOWNERS、issue／PR 模板、CITATION、LICENSES、NOTICE、DEPENDENCIES。
- CI 覆盖率作业：`cargo llvm-cov` 生成 lcov 报告并上传产物；行覆盖最低门按 `specs/080` 逐级上调：46%（2026-12-14 初值；CI Linux 实测 46.13%）→52%（2026-12-15 实测 61.70% 后上调）→56%→60%（2026-12-16，各级连续两次 CI 绿后上调）。
- `specs/080` 覆盖率补测第一波：新增约 130 例单测（覆盖 checks、termbase、assembly、merkle、patch_pool、summary_sync、campaign、catalog_snapshot 等模块），本地行覆盖 51.75%→73.60%。
- 080 补遗（2026-12-16）：`termbase/harvest` 10 例、`fetch/all` 4 例、`assembly/cli` 8 例、`yuanwen` 7 例、`assembly/reassemble` 2 例；并补 B3.1 判官对齐回归。
- `sep clean --cache`：`state`（运行报告）与 `script`（会话草稿）改为逐文件保留期清理（删过期、留新、回收空目录），报告新增 `eligible_files`／`eligible_bytes`。

### Changed

- `cargo fmt` 统一为 edition 2024／max_width 120；补齐 `.editorconfig`、`.gitattributes`、`clippy.toml`、`rustfmt.toml`。
- `check_academic` 跳过任意 `target/` 目录，避免构建产物中的第三方许可证 `.md` 被计为非词条文档。
- 升级 Cargo 锁文件中的补丁级依赖 25 项（tokio 1.54.2、rustls 0.23.49 等），并复跑测试／clippy／deny／门禁。
- `deny.toml` 精确豁免旧版 `windows-sys 0.61`／`windows-link 0.2`（anstream 1.0 与 tokio 的传递依赖分裂；新版仍受检，上游统一后删除）；允许集加 `unused-allowed-license = "allow"`，消除“允许但未遇到”告警。
- README／CONTRIBUTING 的旧 Python 命令更新为现行 `sep` 子命令。
- `cli/` 按域拆分（`check/fetch/term/catalog/journal/ops`）后补四域分发测试，含 `wrong_domain` 兜底。

### Fixed

- 升级 `pin-project-lite` 0.2.18 → 0.2.19，修复 yanked 依赖导致的 CI `cargo deny` 红。
- `sep-core/src/yuanwen/inline.rs` 的 rustfmt 红项（超长行折行，无语义变化）。
- `checks::catalog_network::find_zh_doc` 精确匹配分支切片错误（原返回链接文字残段而非路径，与 Python `re.search(...).group(1)` 不符）；已改为取路径段并补三级匹配测试。
- `sep clean --cache --go` 对已被逐文件清理回收的目标（如 `script/__pycache__`）不再报错，保持幂等。
- `sep assemble roundtrip`（B3.1 判官）与现行转换链对齐：补 `normalize_markdown`、链接文字等值（ADR-0121/0122）与特殊表格渲染开关；比较范围仍为全文，非弱化。
- B3.1 判官 `notes.html` 路径由 `en/<slug>/notes.html` 改为上游包 `html/<slug>/notes.html`（原路径不存在，导致全库 1,310 件假红的主因）。
- reassembler 补归一器引入的字面 `\_`／`` \` `` 转义还原（原样透传会出现 `\\_` 计数漂移）。
- `yuanwen::render` 的 table 分支补回开标签属性（`class`/`id`）：原按 inner 重建 `<table>` 丢失属性，特殊表往返不等。

## [0.1.0] - 2026-12-01

### Added

- `sep` Rust 内核：判据检查、抓取、术语、目录、journal、任务与黄金回放。
- `sep clean --cache`：默认干跑、白名单、`.mimosa`／`target` 显式开关。
- 1.1／1.2／1.3 链的 Rust 迁移与 Python parity 证据。

[Unreleased]: https://github.com/taophilosophy/SEP-CN/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/taophilosophy/SEP-CN/releases/tag/v0.1.0
