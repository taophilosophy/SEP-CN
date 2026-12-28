# Rust 工程治理（070 W6）

- 状态：accepted（2026-12-03）
- 上位：宪法、`rules/`、ADR-0102（全量 Rust）、0104／0111（缓存与产物）、0107（CI 全 Rust）、0108–0111
- 适用：`sep-core`、根 `Cargo.toml`／`Cargo.lock`／`rust-toolchain.toml`／`deny.toml`、`.github/workflows`、本地长期脚本与发布链
- 单一 owner：本文件是 Rust 工程约束的**唯一正文**；其他文件只引用，不复制条文。预算数值的唯一正文是 ADR-0111 表 1；标准登记的唯一正文是 `rules/standards.json`。
- 助动词：应／不应＝要求；宜／不宜＝推荐，偏离须留痕；可＝允许。

## 1 结构

**R1.1** `sep-core` 应是根 workspace 成员；根 `Cargo.toml` 统一 `[workspace.dependencies]`、`[workspace.lints]`、`[profile.*]`。
**R1.2** 可执行入口应是薄 `src/bin/sep.rs`；判据与可测 API 应在 `src/lib.rs`；`main.rs` 不应承载命令枚举，行数应 ≤300。
**R1.3** CLI 命令宜按域拆到 `src/cli/{check,fetch,term,catalog,journal,ops}.rs`；命令名、参数、退出码与 JSON envelope 在拆分前后应保持不变。
**R1.4** 公共 API 默认 `pub(crate)`；只有测试、黄金回放与外部调用需要的类型用 `pub`。
- owner：`rules/05/rust-engineering.md` §1；判定器：`cargo metadata --no-deps`、`rg 'pub enum Command'`、`wc -l`；偏离出口：ADR。

## 2 工具链与可复现

**R2.1** 工具链应滚动 latest stable；不应钉具体版本，不应承诺 MSRV。`rust-version` 不应作为兼容承诺。
**R2.2** release note、SBOM 与 provenance 应记录 `rustc -V`、`cargo -V`、host triple。
**R2.3** 可复现口径应限定为同一 `rustc` 版本内两次净构字节一致；跨版本不承诺。Windows LLVM 原生（gnullvm）应使用 `-Wl,/Brepro` 去掉 PE 头时间戳；构建宜使用 `--remap-path-prefix` 与 `SOURCE_DATE_EPOCH`。
**R2.4** stable 升级导致构建失败时，应按“工具链漂移”事件登记：升级前后 `rustc -V`、失败命令、最小复现、处置；不应静默回退。
**R2.5** Windows 构建一律使用 **LLVM 原生工具链**：目标 `x86_64-pc-windows-gnullvm`，rustup host `stable-x86_64-pc-windows-gnullvm`，链接器与 C／C++ 编译器用 llvm-mingw 的 `x86_64-w64-mingw32-clang`（clang 驱动 + lld）。**不应使用 MSVC 工具链**（不装／不依赖 MSVC BuildTools，不用 `x86_64-pc-windows-msvc` 目标）；**不应引入 GNU 工具**（不装 gcc／binutils／MSYS2；llvm-mingw 的 gcc／ar 等名字是 LLVM 工具别名）。本机 rustup 默认 host 应为 `x86_64-pc-windows-gnullvm`，仅保留滚动 `stable` 工具链（旧版与 msvc 工具链应卸载）；`llvm-mingw\bin` 应在 PATH 中。
**R2.6** `.cargo/config.toml` 应固定 `[target.x86_64-pc-windows-gnullvm]` 的 `linker = "x86_64-w64-mingw32-clang"` 与 `-C link-arg=-Wl,/Brepro`，并在 `[env]` 固定 `CC_x86_64_pc_windows_gnullvm`／`CXX_...`／`AR_...`；`deny.toml` 的 targets 应列 `x86_64-pc-windows-gnullvm` 而非 msvc；CI 的 Windows 腿应先 `rustup set default-host x86_64-pc-windows-gnullvm` 再安装 stable，并安装钉版（含 SHA-256）的 llvm-mingw。本铁律经 ADR-0134 立，违反即红。
- owner：§2；判定器：`rustc -V`、两次净构 SHA-256、`results/t065-reproducibility.md`、`rustup show`、`where cl`／`where link` 为空、`.cargo/config.toml` 与 `deny.toml` 的 gnullvm 配置；偏离出口：漂移事件记录或 ADR。

## 3 依赖与供应链

**R3.1** 直接依赖应逐项登记在 `DEPENDENCIES.md`：用途、许可证、替代方案、体积／编译影响；新增依赖同提交更新。
**R3.2** `cargo deny check` 应为硬门；`multiple-versions` 应为 `deny`（例外须白名单与理由）；`wildcards`、`unknown-registry`、`unknown-git` 应为 `deny`。
**R3.3** `Cargo.lock` 应入库；CI 应一律 `--locked`；锁文件升级应独立提交，并复跑测试、黄金、clippy、deny。
**R3.4** release 应生成 SPDX 3.0.1 SBOM、GitHub attestation provenance 与 SHA-256 checksums；不应使用 CycloneDX 或 cosign。
**R3.5** 不应声称 SPDX 3.0.x 已获 ISO 编号；ISO/IEC 5962:2021 对应 SPDX 2.2.1，Ed.2（SPDX 3.0）发布后另评。
**R3.6** CI 覆盖率工具应钉版：`cargo-llvm-cov=0.9.4`（与 `specs/080` 实测一致；替代 `cargo-tarpaulin`）；升级须单独提交并回归 coverage job 的 80% 行覆盖硬门。
- owner：§3；判定器：`cargo deny check`、`cargo tree -d`、release 附件、`rules/standards.json` C68／C69；偏离出口：ADR。

## 4 构建与测试门

**R4.1** CI 应跑 `cargo fmt --all -- --check`、`cargo build --release --locked`、`cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo doc --no-deps`（`RUSTDOCFLAGS=-D warnings`）。
**R4.2** `unsafe` 应一律禁止；crate 级 `#![forbid(unsafe_code)]`、`[workspace.lints.rust] unsafe_code = "forbid"` 与 CI 的 `-D unsafe_code` 应同时存在。
**R4.3** 行为变更应先有黄金／差分／性质测试；`sep golden --all` 应全绿（活档全过，退役逐项登记理由），自 2026-12-27 起并入门禁 `sep check golden`（`--list-gates` 第 30 项，ADR-0135）；新增根级目录或迁移冻结面时，应逐个核对检查器的遍历排除表。
**R4.4** release 二进制应 ≤10 MB；超出应以 `cargo bloat` 报告并给出裁剪方案，不应静默放宽预算。
- owner：§4；判定器：Rust CI、`sep golden --all`、`results/t065-bloat.md`；偏离出口：ADR。

## 5 缓存

**R5.1** 缓存应按 ADR-0111 表 1 分类；每类应有路径、所有者、默认动作、预算、保留期、保护级、失效条件。
**R5.2** CI 缓存键应含 OS＋`rustc -V`＋`Cargo.lock` 哈希＋profile／target；不应缓存整仓 `target`；`restore-keys` 不应跨工具链误命中。
**R5.3** 应每周做一次净构复验（清 `target` 与 CI 缓存跑全门）；连续 4 周无“缓存假绿”才可宣称稳定。
**R5.4** 超预算应只告警并写报告；不应自动删除；`--go` 应显式。
- owner：§5；判定器：`sep clean --cache --json`、CI job summary、`results/cache-policy.md`；偏离出口：ADR-0111。

## 6 清理

**R6.1** `sep clean --cache` 应默认干跑；`--go` 才删除；应覆盖构建、测试、运行报告、会话草稿、工具缓存、站点缓存／产物、Python 缓存与 CI 工件。
**R6.2** `.secrets/`、`.env`、`en/`、`html/`、`zh/`、`baseline/` 应受保护；符号链接目标、仓外路径、未登记目录应拒绝。
**R6.3** 删除前应输出 path／files／bytes／budget／over_budget／retention／eligible／reason；失败应逐项报告，不应静默跳过。
**R6.4** `check junk` 与 `sep clean --check --strict` 应双绿；根目录白名单变更应同提交更新 `rules/layout.json` 与 `rules/01` 表。
- owner：§6；判定器：`sep clean --cache --json`、`sep clean --check --strict`、`sep check junk`、`results/cleanup-policy.md`；偏离出口：ADR-0111。

## 7 CI 第三方白名单

**R7.1** 白名单只允许三类：格式（markdownlint-cli2／autocorrect／md-padding）、分析（lychee／CodeQL／Sonar／Scorecard）、PDF（weasyprint／mdconv）。每项应在 `rules/05/ci-workflows.md` 注明理由与替代方案。
**R7.2** 白名单外不应出现 `setup-python`、以 `python` 直接调用 `tools/` 下脚本或内联 Python；`create-pdf.yml` 按 2026-12-03 裁定豁免。
**R7.3** `Auto-Assign` 与 GitHub 平台 action 不占白名单名额，但不应承载门禁判据；`cargo-deny-action` 应改直跑 `cargo deny` 或显式钉版并说明。
**R7.4** 新增第三方 action 应钉 SHA；分析类只产报告，不阻断，除非另立 ADR。
- owner：§7；判定器：`rg 'setup-python|python\s+tools/|python3 -c' .github/workflows`、工作流 diff；偏离出口：ADR。

## 8 脚本分层

**R8.1** 脚本分四层：Tier A＝`rules/05/tools.md` 登记的非废弃长期工具；Tier B＝CI 直接调用脚本；Tier C＝`specs/**/bin` 一次性战役脚本；Tier D＝`script/` 本地草稿。
**R8.2** Tier A＋B 应全部由 `sep` 承担；Tier C 应分类留档，仍被文档调用者升 Tier B；Tier D 不应迁移，按清理策略处置。
**R8.3** 每件迁移应以 Python 为 oracle 做逐字节／逐字段 parity，过 ≥3 件试金石，补 Rust 单测，删 Python，更新 `rules/05/tools.md` 与 `tool-inventory.json`。
**R8.4** 目标态 `git ls-files 'tools/*.py'` 应为空；原 `unittest` 子进程门不应作为门禁（已随 ADR-0126 移除，代以 `sep check python-zero`）；禁止新增 Python 脚本——`tools/**/*.py` 出现即红、`specs/**/*.py` 必须 ⊆ 冻结清单、活跃文档不得出现 Python 调用；冻结清单生成／校验由 Rust `sep audit py-manifest [--write]` 承担；`pyproject.toml`／`uv.lock`／`tools/__init__.py` 应退役（前二者已删）。
- owner：§8；判定器：`git ls-files 'tools/*.py'`、`sep check --list-gates`、`results/tool-inventory.json`；偏离出口：ADR。

## 9 标准对标

**R9.1** 标准采用“条款级对标，不认证”（Q3 裁 A）；不应声称 ISO／GB 认证或等级保护测评。
**R9.2** 标准号、版本、现行状态应按 `rules/03` 核证后写入 `rules/standards.json`；未核证只写“候选”。
**R9.3** 软件工程与供应链标准的条款承接、证据与缺口见 `specs/070-full-rust-migration/results/engineering-standards-matrix.md`；ISO/IEC 25010 仅用于 `sep-core` 工具质量，不用于译文质量。
- owner：§9；判定器：`sep check standards`、`sep check standards-table --check`；偏离出口：`rules/standards.json` 的 `deviations`／`not_adopted`。

## 10 证据与偏离

**R10.1** 每个 Rust 任务开工应钉 commit、`rustc -V`、`cargo -V`、`Cargo.lock` SHA-256、target triple、日期；完成应独立复算。
**R10.2** 新工具、新缓存、新发布链应先过 ≥3 件试金石；样本不过即停，记录替代方案。
**R10.3** 返工应按 R1 验收缺口／R2 手段先行／R3 基准漂移／R4 写入路径脱核／R5 证据推演登记；同一成因二次发案应升级防线。
**R10.4** 本文件的修订应经 ADR；新增 `rules/12` 须 ADR；不应在多个文件复制同一约束正文。
- owner：§10；判定器：`results/<task>-baseline.md`、ADR、独立复算记录；偏离出口：ADR。
