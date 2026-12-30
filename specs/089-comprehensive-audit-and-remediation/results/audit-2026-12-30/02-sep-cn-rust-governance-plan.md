# SEP-CN 审计分册（二）：Rust 工程治理、缓存、构建与垃圾清理专项

- 分册定位：本册为 SEP-CN 审计汇编分册之二，承接分册一《全量问题台账》（`SEP-001`–`SEP-064`），给出 `rules/05/rust-engineering.md` R1–R10 条款级核对、缓存 11 类七要素核对、构建管理（依赖与编译产物）专项、垃圾清理专项结论，以及缓存管理、构建管理、垃圾清理三大优化方案完整版与本轮整改落地映射。既往审计、平台治理与壳仓/主题链重审见分册三。
- 审计基点：干净基线快照 `Temp/sep-audit-20261230/sep-cn`，commit `1258da7a7588a8733b87ceef90fb2ec1a669b5a6`（短 SHA `1258da7a`），审计时 `git status --short` 为空。原工作区 `C:/Users/ykla/Documents/SEP-CN` 仅只读比对；根 `Cargo.toml`、`sep-core/Cargo.toml`、`.cargo/config.toml`、`deny.toml`、`cli/ops.rs`、`checks/clean.rs`、`rust.yml` 与原工作区一致（`cli/check.rs` WIP 仅涉 check 域，不影响 `clean` 结论）。
- 工具链与依赖基线：`rustc 1.101.0 (4fe83d837 2026-12-22)`，`cargo 1.101.0 (6b5fa4792 2026-12-16)`，default host `x86_64-pc-windows-gnullvm`；`rustup` 已装 `stable-x86_64-pc-windows-gnullvm`（active/default）与 `1.101.0-x86_64-pc-windows-gnullvm` 两套；`Cargo.lock` SHA-256 `d4bc26039a88273b6c0c8d4526b68401e5d7f1abdd607dc6472f902582bece47`（与 ADR-0135 一致）；本地 `cargo-deny 0.22.3`，CI 钉 `0.22.2`。
- 实测与安全边界：隔离 `CARGO_TARGET_DIR` 下 `cargo test --locked --offline --target x86_64-pc-windows-gnullvm -p sep-core clean` 退出 0，lib 套件 57 过 0 失（其中 `checks::clean::tests` 15/15 通过，全库 lib 测试共 1,622 个）。只读 CLI 实跑含 `clean --cache --json`（干跑）、`clean --check --strict --json`、`check junk`、`check layout`、`check standards`、`check standards-table --check`、`check --list-gates`。从未对真实仓库执行 `clean --go` 或 `cargo clean`；所有 `--go` 与 junction PoC 均作用于临时假库与牺牲夹具（`cmd /c mklink /J` 创建，无需管理员权限）。
- 判定词口径：合规／部分合规／违规／规则本身不合理（可叠加）。外部标准在线复核（`iso.org` 与 GB/T 38674 复审状态）因网络超时未取得新事实，本册只引用本地证据，不虚构在线核证结论。
- GOV 编号与分册一统一编号对照：GOV-01→SEP-001、02→002、03→003、04→004、05→005、06→006、07→007、08→008、09→SEP-051、10→SEP-052、11→SEP-053、12→SEP-054、13→SEP-026、14→SEP-055、15→SEP-056、16→SEP-057、17→SEP-058、18→SEP-045、19→SEP-059、20→SEP-050。
- 处置状态总口径：本册涉及代码与门禁修改的事项统一标“隔离分支实施中，合并后回填提交 SHA”；涉及规则正文或 ADR 修订的事项须经 ADR-0146 等决策批准后方可改规则正文。

## 一、R1–R10 条款级核对矩阵

### 1.1 `rules/05/rust-engineering.md` 逐条核对矩阵

| 条款 | 规则要求摘要 | 代码／配置现状（位置行号） | 实测证据 | 判定 |
| ---- | ---- | ---- | ---- | ---- |
| R1.1 | `sep-core` 为根 workspace 成员；根统一 deps/lints/profiles | 根 `Cargo.toml:1-27`：`members=["sep-core"]`、`resolver="3"`、`[workspace.dependencies]` 16 项、`[workspace.lints.rust]`、`[profile.release]`。`sep-core/Cargo.toml` 16 项普通依赖全部 `.workspace = true`，但 `[dev-dependencies] proptest = "1"` 未集中进 workspace；根无 ADR-0108 §1 承诺的 `[profile.dev]` | `cargo metadata --no-deps` workspace_members 恰为 `sep-core`，workspace_root 正确 | 部分合规 |
| R1.2 | 薄 `src/bin/sep.rs`，`main.rs` 不承载命令枚举且 ≤300 行 | `src/main.rs` 不存在；`src/bin/sep.rs` 仅 23 行，首行 `#![forbid(unsafe_code)]`，只解析并调用 `sep_core::run`；`Command` 枚举在 `cli/mod.rs:117`（枚举块约 281 行，27 个顶层变体） | `wc -l` 实测 23 行 | 合规 |
| R1.3 | CLI 按域拆到 `cli/{check,fetch,term,catalog,journal,ops}.rs`，语义不变 | 6 个域文件均存在（另加 `mod.rs` 523 行）。行数：`check.rs` 823、`ops.rs` 590、`mod.rs` 523、`catalog.rs` 273、`fetch.rs` 219、`journal.rs` 100、`term.rs` 98。JSON envelope 与退出码常量集中在 `cli/mod.rs`/`lib.rs` | 本次 `cargo test ... clean` 与 CLI `--help`/`--json` 实跑正常；但 `check` 在 cache 模式下失效（见 R6.1） | 合规（文件组织层面） |
| R1.4 | 公共 API 默认 `pub(crate)`，仅必要类型 `pub` | `lib.rs:12,33,36,51,52` 公开 5 个 `pub mod`（`assembly`、`merkle`、`phase12`、`termbase`、`xref`），`lib.rs:55-60` 公开重导出 20+ CLI 类型与 `Command`；全库 `pub fn/struct/enum/const/type` 共 556 处，`pub(crate)` 函数/结构/枚举仅 36 处；`cli/ops.rs:214-238,240-241,267-269` 直接调 `crate::checks::clean`、`crate::ledger`、`crate::assembly`、`crate::task` 等内部模块 | 静态 grep 计数 | 违规（默认 pub 而非 pub(crate)，CLI 与库内模块未按 ADR-0108 §3 隔离） |
| R2.1 | 滚动 latest stable，不钉版本，不承诺 MSRV，`rust-version` 不作承诺 | `rust-toolchain.toml` `channel = "stable"`；根与 `sep-core/Cargo.toml` **均未设 `rust-version`** | 读取两 manifest 核实；注意 ADR-0109 §1 曾允许“保留 rust-version 注明不承诺”，实际直接移除更干净 | 合规 |
| R2.2 | release note、SBOM、provenance 记录 `rustc -V`、`cargo -V`、host triple | `release.yml`（Release 步骤）notes 写入 `rustc -V`、`cargo -V`、lock SHA、SBOM 名，**漏 host triple**；SBOM（Syft 文件扫描）与 `attest-build-provenance`（SLSA provenance）均未显式校验包含 `rustc -V`/`cargo -V` | 静态核对 `release.yml` 与产物生成命令 | 部分合规（release note 缺 host triple；SBOM/provenance 工具链版本无承接证明） |
| R2.3 | 同 rustc 版本两次净构字节一致；gnullvm 用 `/Brepro`；宜用 `--remap-path-prefix` 与 `SOURCE_DATE_EPOCH` | `.cargo/config.toml:8-10` `rustflags = ["-C", "link-arg=-Wl,/Brepro"]`；未配置 `--remap-path-prefix`（`trim-paths` 也未配）；`SOURCE_DATE_EPOCH` 未在配置/CI/release 固定，仅净构报告手工设 | `netbuild-2026-12-27.md` §1-2 两次净构 SHA `42a56c43…` 一致（本机同版本）；但 R2.3 的“宜”项未进默认构建配置 | 部分合规（核心字节一致有证据；“宜”项仅靠手工环境） |
| R2.4 | stable 升级失败按工具链漂移登记，不静默回退 | `rules/05/rust-engineering.md:22` 有条文；仓库未见独立“工具链漂移事件”登记表或检查器，依赖人工在 ADR/results 记录 | grep `rules/`、`specs/070` 无专用漂移登记机制 | 部分合规（纸面条文在，无判定器） |
| R2.5 | Windows 一律 gnullvm + llvm-mingw；禁 MSVC、禁 GNU；默认 host gnullvm；仅保留 stable 工具链；`llvm-mingw\bin` 在 PATH | `.cargo/config.toml`、`deny.toml`、CI 均 gnullvm。实测 default host `x86_64-pc-windows-gnullvm`；`where cl` 为空；`llvm-mingw\bin` 在 PATH，`gcc.exe` 为 clang 23.1.8 别名。但**多装了 `1.101.0` 工具链**（ADR-0134 §2 点名卸载未做）；PATH 残留已删除的 `C:\Users\ykla\.llvm-shim` 项。规则判定器“`where link` 为空”会命中 `C:\Program Files\Git\usr\bin\link.exe`（coreutils，非 MSVC） | `rustup show`、`where.exe cl/link/gcc` 实测 | 部分合规 + 规则本身不合理（`where link` 判定器误报；工具链白名单一刀切排除应急回退版） |
| R2.6 | `.cargo/config.toml` 固定 linker/`/Brepro`/`[env]` CC/CXX/AR；`deny.toml` gnullvm；CI Windows 先 `default-host` 再装 stable 与钉 SHA llvm-mingw | `.cargo/config.toml` 全部齐全；`deny.toml [graph] targets` 为 linux-gnu 与 windows-gnullvm；`rust.yml:42-61` 先 `rustup set default-host` 再装 stable，llvm-mingw 钉 `20261104` + SHA `552191b5…` 校验后入 PATH | 配置比对与 `rustc -vV`（host gnullvm）实测 | 合规（注意共享 config 不能设全局 `build.target`，否则破 Ubuntu CI；依赖 default-host 前置是合理但隐式的耦合） |
| R3.1 | 直接依赖逐项登记 `DEPENDENCIES.md`（用途/许可证/替代/体积编译影响），同提交更新 | `DEPENDENCIES.md` 在**仓库根**（ADR-0110 §1 写 `sep-core/DEPENDENCIES.md`，路径不一致）；16 个普通依赖 + dev `proptest` 与 Cargo.toml **集合零差集**；但 `ureq` 备注写 `rustls＋ring` 失实（实际 `aws-lc-rs`/`aws-lc-sys`），体积/编译影响列多为泛化备注、C/CMake 编译成本未提 | Python 比对 Cargo metadata 依赖集与表内 crate 名（差集 ∅）；`cargo tree -p ureq` 实测 | 部分合规（登记覆盖齐，内容准确性与路径/格式不足） |
| R3.2 | `cargo deny check` 硬门；`multiple-versions` deny；wildcards/unknown-registry/unknown-git deny | `deny.toml` 各项均 `deny`；`multiple-versions` 在 cargo-deny 0.22.2/0.22.3 **未改名、实测有效**；`skip` 白名单含 `windows-link =0.2.1`、`windows-sys =0.61.2`（理由写在注释）。但 `cargo tree -d` 裸命令非空（proptest 传递 `bit-set`/`bit-vec` 重复版本），ADR-0110 §2/任务书“`cargo tree -d` 为空或白名单”口径未排除 dev 图 | `cargo deny --offline --config deny.toml check` 全 ok；去掉 `windows-link` skip 的临时副本 `bans FAILED`；`cargo tree --locked --duplicates` 有 5 组 | 合规（deny 硬门本身）+ 规则判定口径不清（裸 `cargo tree -d` 含 dev 依赖） |
| R3.3 | `Cargo.lock` 入库；CI 一律 `--locked`；升级独立提交并复跑测试/黄金/clippy/deny | `Cargo.lock` 入库（33 KB）；`rust.yml` build/test/run/clippy 有 `--locked`，但 **`cargo doc --no-deps`（`rust.yml` 第 124-127 行区域）未加 `--locked`**；`coverage` job `cargo llvm-cov` 有 `--locked` | grep 各 workflow `--locked` 行比对 | 部分合规 |
| R3.4 | release 产 SPDX 3.0.1 SBOM、GitHub attestation provenance、SHA-256 checksums；不用 CycloneDX/cosign | `release.yml` 用 Syft `v1.57.2` `-o spdx-json@3.0` 生成并用 jq 双校验 `@context` 含 `3.0.1` 与 `CreationInfo.specVersion` 含 `3.0.1`；`attest-build-provenance`（v4.2.2 钉 SHA）；`SHA256SUMS` 覆盖二进制与 SBOM。**但 `standards.json` S07（adopted）与 `ci-workflows.md:37` 仍指向 CycloneDX 1.5 旧桩 `specs/046.../sbom.json`**；未用 cosign | 读取 `release.yml`、`sbom.json`（`format: CycloneDX 1.5 兼容（最小凭证）`）；073 A4.2 记 release 首跑完成，未在本次本地复跑 tag release | 部分合规（发布链本身合规；S07/SUPPLY-CHAIN 文档与旧 CycloneDX 桩未清） |
| R3.5 | 不声称 SPDX 3.0.x 已获 ISO 编号 | `rust-engineering.md:33`、`SUPPLY-CHAIN.md`、`standards.json` C68/C69、matrix §2 均明确“SPDX 3.0.x 非 ISO 编号，5962:2021 对应 2.2.1” | grep 全仓无反向声称 | 合规 |
| R3.6 | `cargo-llvm-cov=0.9.4` 钉版，80% 行覆盖硬门 | `rust.yml` `taiki-e/install-action` 装 `cargo-llvm-cov@0.9.4`，`--fail-under-lines 80` | 与规则一致；但与任务书 §7.2/§7.3“辅助工具不进 CI 门禁／白名单未列 llvm-cov”历史条文冲突未回写清理 | 合规（与 R3.6 一致）；规则间历史残留矛盾 |
| R4.1 | CI 跑 fmt、build --release --locked、test --locked、clippy --all-targets --locked -D warnings -D unsafe_code、doc（RUSTDOCFLAGS=-D warnings） | `rust.yml` 全部存在，fmt 已拆独立 job，`cargo doc` 缺 `--locked`；CI 门 `check` 矩阵在 `checks.yml` 运行 | 读取 `rust.yml` 全部 job | 合规（另附 doc 缺 --locked 小缺口） |
| R4.2 | `unsafe` 一律禁止：crate 级 `#![forbid]` + workspace lint + CI `-D unsafe_code` | workspace lints 与 CI 参数齐；`lib.rs:1`、`bin/sep.rs:1` 有 crate 属性；`tests/` 16 个文件中有 **3 个缺 crate 级属性**（`golden.rs`、`proptest_merkle.rs`、`proptest_termbase.rs`），由 Cargo lints 传递兜底；src/tests 内无 `unsafe` 代码块 | grep `forbid(unsafe_code)` 与 `\bunsafe\b` 实测 | 部分合规（功能禁 unsafe 有效；字面 crate 属性覆盖不全） |
| R4.3 | 黄金回放、`sep check golden` 入门禁 `--list-gates`；新根目录核对排除表 | 实测 `--list-gates` `include` 数为 **31**，含 `{"key":"golden","run":"state/sep check golden"}`；`ci-workflows.md:7` 与 073 A4.4 等文档仍写“30 门” | 本机 `sep check --list-gates --json`（未跑完整 golden，以守住只读约束） | 合规（门禁已入）；文档门数滞后 |
| R4.4 | release 二进制 ≤10 MB；超出给 `cargo bloat` 报告与裁剪方案，不静默放宽 | `Cargo.toml [profile.release]` 有 `lto="thin"`、`codegen-units=1`、`strip="symbols"`、`panic="abort"`。但 073 `netbuild-2026-12-27.md` 实测 release 二进制 **15,053,312 B（14.35 MiB）**，超 10 MB **50.5%**；最新 `t065-bloat.md` 仍是 12-03 的 8,999,424 B 旧基线，未见超预算后的 bloat 报告、裁剪方案或放宽 ADR | 读取两份 results 原文数字 | 违规（预算超支未处置，且 12-27 净构报告已自证超支却未挂裁剪任务） |
| R5.1 | 缓存按 ADR-0111 表 1 分 11 类，每类有路径、所有者、默认动作、预算、保留期、保护级、失效条件 | 代码 `clean.rs:36-55,382-400` 用 `kind` 映射 budget/retention，候选硬编码 17 项（含动态 dist-\*/嵌套 mimosa）。11 类中 源码依赖缓存（`~/.cargo/registry`）、CI 缓存、密钥保护（仅在 `never_deleted` 字符串列名）不在 `targets[]` 逐项报告；`失效条件` 在代码/结构体中无字段；多个死路径（VitePress/Python）占用分类，新缓存未入类（详见 A.3） | 实测基线 `clean --cache --json` 及源码逐行核对 | 违规（分类不完整且七要素不全） |
| R5.2 | CI 缓存键含 OS + `rustc -V` + lock 哈希 + profile/target；不缓存整仓 `target`；`restore-keys` 不跨工具链误命中 | 未缓存整仓 `target`（合规）；`restore-keys` 带完整 `rustc` 版本（`rust.yml` 还带 host triple），不跨工具链命中（合规）。**缺 `RUSTFLAGS` 与配置文件指纹**；`rust.yml` 键写 `release` 却同时缓存 `debug` 与 `release` 的 `.fingerprint`/`build`；`checks.yml` 键中 `version` 只有数字版本不含 host triple（`checks.yml` 仅 ubuntu 暂不爆雷）；键不含 `Cargo.toml`/`.cargo/config.toml` | 读取 `rust.yml:63-84`、`checks.yml:28-46` | 部分合规 |
| R5.3 | 每周净构（清 target 与 CI 缓存跑全门）；连续 4 周无缓存假绿才可宣称稳定 | 无 `schedule` 触发的净构 workflow（cron 只有 catalog-drift、codeql、en-roundtrip、links、pins、scorecard）；073 A4.3 手工执行 **1/4**（未勾，诚实标进行中，这点合规）。但第 1 周报告只清空本地 `CARGO_TARGET_DIR`，**未清 CI 缓存**，反而在 §4 以 CI `cache-hit: true` 为报告项；首跑 `sep check --all` 出现 `v2-checks` 29/30 瞬态红（后连跑 3 次转绿，未闭环修复） | grep 全部 workflow `schedule`；读 `netbuild-2026-12-27.md` §3-5 | 部分合规（进度诚实标 1/4；方法偏离 R5.3“清 CI 缓存”、无自动化周触发、观察项未闭环） |
| R5.4 | 超预算只告警并写报告，不自动删除；`--go` 显式 | `--go` 默认 false（clap bool），超预算不触发自动删除（合规）。但超预算**不产生任何 `warnings`**、退出码仍 0，只有 `data.over_budget=true` 字段（“告警”名不副实）；任务书 §0.4“预算超限可红”未实现；`--go` 与 `--include-*` 语义在非 cache 模式被旁路（见 R6.1/R6.2） | 代码 `clean.rs:537-554`；PoC 干跑输出 `warnings: []` | 部分合规 |
| R6.1 | `sep clean --cache` 默认干跑、`--go` 删；覆盖构建、测试、运行报告、会话草稿、工具缓存、站点缓存/产物、Python 缓存与 CI 工件 | 默认干跑与 `--go` 删在 `run_cache` 成立。但：`--check` 在 `--cache` 下被 `ops.rs:225-237` 忽略（传了不用）；不覆盖 CI 工件清理（只靠 retention）、不覆盖测试覆盖率产物 `coverage.lcov`/`llvm-cov-target` 单列、不含 Zola 时代类别；保留 VitePress/Python 死类别（规则 R6.1 自身也未随 ADR-0126/0130 重审）。非 cache `run()` 又会无 `--include-target` 直接删 `target` | PoC2/PoC3 实测；`ops.rs:225-237` 源码 | 部分合规 + 规则本身过时（Python 清零与站点技术栈切换后条文未更新） |
| R6.2 | `.secrets/`、`.env`、`en/`、`html/`、`zh/`、`baseline/` 受保护；拒绝符号链接目标、仓外路径、未登记目录 | `run_cache` 顶层 `symlink_metadata` 拒 symlink（实测 junction 也判 `is_symlink=true`），有 `canon.starts_with(root_canon)` 与 `NEVER_DELETE`。**但非 cache `run`/`collect`/`delete` 完全无 canonicalize 检查**，`path.is_dir()` 跟随 junction/目录 symlink，`PROTECTED_PATHS` 只查字符串前缀；两个模式都不检查 `layout.json` 未登记目录拒绝（`run` 按 JUNK 名称递归删未登记子目录内垃圾文件） | PoC1 实测删仓外文件且 `--strict` `ok:true`；PoC2 实测穿透 `baseline/` 与无开关删 target | 违规（非 cache 模式严重越界） |
| R6.3 | 删除前输出 `path/files/bytes/budget/over_budget/retention/eligible/reason`；失败逐项报告，不静默跳过 | `CacheTarget`（`clean.rs:193-208`）字段为 `path/kind/files/bytes/budget_bytes/over_budget/age_days/retention_days/eligible/reason/eligible_files/eligible_bytes` —— 序列化 JSON **键名是 `budget_bytes` 与 `retention_days`，不是 `budget` 与 `retention`**（任务书 §4.3 顶层也要求 `budget`，实测为 `budget_bytes`）；非 cache `Target` 只有 `{path, kind}`。失败项：`prune_expired` 用 `?` 首错即退、部分已删漏报 `deleted`；`dir_usage`/`expired_files`/`scan_children` 对 IO 错误一律静默跳过 | 实跑 JSON `json.tool` 打印核对；PoC4b 实测（删 a、跳 b、留 c 且 `deleted:[]`） | 违规 |
| R6.4 | `check junk` 与 `clean --check --strict` 双绿；根白名单变更同步 `layout.json` 与 `rules/01` | 干净基线实测三者绿：`check junk` exit 0（hits 0、root_hits 0）、`clean --check --strict` exit 0（issues 空）、`check layout` exit 0。但两门常量各自硬编码（`junk.rs:11-42` vs `clean.rs:11-46`），不符合 ADR-0111 §7“一处事实源”；且 `clean --check --strict` 绿灯被 junction 逃逸骗过（PoC1/2） | 实跑 JSON 结果 + 源码比对 | 部分合规（干净树双绿属实；SSOT 与安全性不达标） |
| R7.1–R7.4 | 第三方白名单三类；禁 setup-python 除 create-pdf；cargo-deny 直跑；新 action 钉 SHA | 全部 workflow 的 action 均钉 40 位 SHA；`setup-python` 仅 `create-pdf.yml:58`（豁免内）；`cargo deny` 由 `taiki-e/install-action` 装钉版二进制后直跑（符合 R7.3/文档解释）。但 R7.1“只允许三类”字面外还出现 `taiki-e/install-action`、`dtolnay/rust-toolchain`、`oven-sh/setup-bun`、`tj-actions/changed-files`、`peter-evans/*`、`anchore/sbom-action` 等，规则未明确“安装器/运行时/仓库自动化 action”归属 | grep `uses:` 与 `setup-python` 实测 | 部分合规（钉版与去 Python 合规；白名单分类口径与现实 action 集有缝） |
| R8.1–R8.4 | 脚本四层；Tier A+B 由 `sep`；`tools/*.py` 0、Python 防复发门 | `git ls-files 'tools/*.py'` 实测 0；`specs/**/*.py` 463 件（与冻结清单口径 463 一致）；CI 白名单外无 Python 调用（grep 实测）；`check python-zero` 在 gates 列表。缓存/清理规则却仍保留 Python 缓存专类（见 R6.1） | git ls-files 计数 | 合规（脚本面）；清理分类未同步清零 |
| R9.1 | 条款级对标、不认证；不声称 ISO/GB 认证或等保测评 | `standards.json` `not_adopted` GB/T 22239 理由明确不声称等保测评；R9.1、matrix、`rules/10`、参考层均声明不认证；grep 未发现“已通过/获得 ISO 认证”表述 | grep 与读 `standards.json` | 合规 |
| R9.2 | 标准号、版本、现行状态按 `rules/03` 核证入 `standards.json`；未核证只写“候选” | `standards.json` C68–C92 均有 `source`、`checked`（多为 `2026-12-03`），`cited` 内统一写 `status: "现行…"`；但 C83 `GB/T 38674-2020` 写 `现行（…2025-12-08 复审，结论待核）`——自称现行又承认复审结论未核；matrix 与 `rules/10` 又把 C70–C92 标“候选”（核证引用与采纳候选两层术语混用）；官方检索快照未归档（`specs/025` 仅有 GB/T 15834/15835/16159 PDF；`specs/070/bin` 无核证记录，只有一个历史 py）。`sep check standards` 实测 4/4 过，但其 4 谓词不查 `source`/`checked`/status 自洽或凭证存在性 | 读 `standards.json`、`standards.rs:127` 输出与 `rules/10:123-139`；本次联网复核超时未得新事实 | 部分合规（无认证越界；核证证据落盘与“结论待核却写现行”缺口） |
| R9.3 | 条款承接、证据与缺口见 matrix；25010 仅用于工具质量 | 25010 范围隔离执行到位（`not_adopted` 与 matrix 均限定工具域）。但 matrix 大量缺口与判定器过时（详见 GOV-19）：12207 行判定器写已删 Python 脚本 `check_governance`；REUSE 行写“代码面 0 标注”与 T064 记录 46627/46627 通过矛盾；SBOM/SLSA/Scorecard 写“未生成/未接线/无基线”，而 `release.yml` 与 `scorecard-baseline.md` 已存在 | 对照 `results/` 目录与 matrix 原文 | 部分合规（25010 隔离合规；矩阵失修） |
| R10.1 | 每 Rust 任务开工钉 commit/rustc/cargo/lock SHA/target/日期；完成独立复算 | `netbuild-2026-12-27.md`、ADR-0135 验证节均钉了上述六项基准，执行良好 | 抽查 ADR-0135 与 netbuild 头部 | 合规 |
| R10.2 | 新工具、新缓存、新发布链先过 ≥3 试金石，不过即停 | Q8 允许的一批辅助工具（sccache、nextest、machete/shear、semver-checks 等）列入 DEPENDENCIES.md 但无版本钉、未检索到对应试金石记录；Syft 试金石仅在文档提“首跑验证” | 查 `DEPENDENCIES.md` 审计工具表 | 部分合规 |
| R10.3–R10.4 | 返工登记；修订经 ADR；单一正文不复制 | 规则正文集中在 `rust-engineering.md`，但预算/保留/分类在 ADR-0111、任务书 §4.1/§6.1、`cache-policy.md`、`cleanup-policy.md`、代码 `budget_for`/`retention_days_for`、`layout.json` `retention` 字段多处重复且数值不一致（违反本文件 §0 自述“预算数值唯一正文是 ADR-0111 表 1”，实际上 ADR-0111 本身没有“表 1”编号标题，只有列表，而 ADR-0111 决策 1 又说分类以任务书 §4.1/§6.1 为准——单一事实源指称本身断裂） | grep 各文件预算值比对 | 违规（单一事实源声明落空，多处复制漂移） |

### 1.2 ADR 与任务书关键承诺补充核对（A.2 全 11 组覆盖）

| 来源条款与承诺 | 判定 | 实现与实测摘要 |
| --- | --- | --- |
| ADR-0104 §1／ADR-0111 §4 target/mimosa 开关与白名单 | 部分合规 | `run_cache` 要求 `--include-target`/`--include-mimosa`（但受 7 天保留拦截）；非 cache `clean --go` 无开关直删 `sep-core/target`（PoC2） |
| ADR-0108 §1–3 profiles 上移、薄 lib 与 CLI 隔离 | 部分合规 | 根无 `[profile.dev]`；`lib.rs` 挂 5 个 `pub mod` 并导出 CLI 类型；`cli/*` 直调内部模块 |
| ADR-0109 §4 缓存键含 `RUSTFLAGS` | 部分合规 | 缓存键缺 `RUSTFLAGS`（详见 R5.2／GOV-06） |
| ADR-0111 §2 预算与超预算只告警 | 规则自相矛盾＋部分合规 | GB 与 GiB 混用；站点产物任务书 500 MB vs 代码 1 GiB；CI 5 GB 无测量告警；超预算只置 flag 不写 `warnings` |
| ADR-0111 §4 新增 `--state`/`--script`/`--artifacts`（或 `--class`） | 部分合规（承诺未兑现） | 实际仅有 `--include-*`；上述新 flag 与 `--class` 均不存在，clap 报 unexpected argument |
| ADR-0111 §5 target release 保留、CI artifacts 14 天 | 违规／部分合规 | target 非 per-file 清理，活跃删不动、闲置连 release 整删（PoC3）；`rust.yml` 工件 14 天但 `checks.yml:63` `sep-bin` 为 7 天 |
| ADR-0111 §7 `junk`/`clean` 一处事实源与 `.screenshots` 不静默删 | 违规 | `clean.rs` 与 `junk.rs` 两处硬编码不一致；`.screenshots` 未登记 `layout.json` 却被非 cache `--go` 静默删 |
| ADR-0134 §2 仅留 stable 并清 `.llvm-shim` | 部分合规 | `.llvm-shim` 目录已删但 PATH 项残留；`1.101.0` 工具链仍装（与 ADR 验证节文字不一致） |
| ADR-0135 开工查 CI、黄金入门、本地与 CI 同源 | 合规（文案滞后除外） | `AGENTS.md:38` 有开工查 CI；`--list-gates` 31 门含 `golden`，CI 用 `--list-gates` 展开（门数文案仍写 30） |
| 073 A4.3（T066）连续 4 周净构 | 状态诚实、方法偏离 | `tasks.md:58` `[ ]` 如实标 1/4（计划 2027-01 续做）；但第 1 周未清 CI 缓存，CI 以 `cache-hit: true` 跑 |
| 073 A4.4（T067）mtime 筛选、幂等、保护件 0 误删已勾 | 部分合规（勾选口径过窄） | mtime 筛选与单测已实现；但幂等仅限无部分失败，保护 0 误删仅在 `run_cache` 白名单成立，非 cache `--go` 可经 junction 误删（PoC2） |

### 1.3 代码规模与模块结构（God Object 评估）

`sep-core/src` + `sep-core/tests` 共 **162 个 `.rs` 文件，107,989 行**（Python `splitlines()` 实测）。前 30 大文件：

| 排名 | 文件（相对 `sep-core/src/`） | 行数 | 排名 | 文件 | 行数 |
| ----: | ---- | ----: | ----: | ---- | ----: |
| 1 | `xref.rs` | 4,235 | 16 | `yuanwen/normalize.rs` | 1,422 |
| 2 | `assembly/reassemble.rs` | 3,139 | 17 | `fetch.rs` | 1,411 |
| 3 | `task.rs` | 2,841 | 18 | `assembly/article.rs` | 1,400 |
| 4 | `checks/terms.rs` | 2,454 | 19 | `checks/divergence.rs` | 1,308 |
| 5 | `assembly/article_ledger_extract.rs` | 2,390 | 20 | `checks/academic.rs` | 1,304 |
| 6 | `checks/stages.rs` | 2,048 | 21 | `termbase/harvest.rs` | 1,293 |
| 7 | `yuanwen.rs` | 1,899 | 22 | `checks/fidelity.rs` | 1,274 |
| 8 | `checks/citations_ledger.rs` | 1,869 | 23 | `parser.rs` | 1,215 |
| 9 | `yuanwen/inline.rs` | 1,806 | 24 | `term_pairing.rs` | 1,178 |
| 10 | `termbase/write.rs` | 1,667 | 25 | `termbase/tbx_export.rs` | 1,127 |
| 11 | `phase12.rs` | 1,573 | 26 | `checks/catalog.rs` | 1,107 |
| 12 | `summary_sync.rs` | 1,557 | 27 | `ledger.rs` | 1,099 |
| 13 | `checks/pairs.rs` | 1,486 | 28 | `compare.rs` | 1,095 |
| 14 | `fetch/entry.rs` | 1,485 | 29 | `checks/en_source.rs` | 1,079 |
| 15 | `checks/v2.rs` | 1,463 | 30 | `checks/en_integrity.rs` | 1,034 |

评估：R1.2 只约束入口文件 ≤300 行（已达标），并未给业务模块设行数门；`xref.rs`（4,235 行单文件模块，非目录模块拆分）与 `task.rs`（2,841 行状态机＋IO＋账本）呈典型 God Object 倾向；`cli/check.rs` 823 行、`cli/ops.rs` 590 行、`cli/mod.rs` 523 行（`Command` 枚举块约 281 行）说明 073-A4.1 域拆分后 `check`/`mod` 仍偏重。规则未禁止大模块（不算违规），但与 Parnas 信息隐藏和高内聚目标存在明显张力，应立模块规模基线与渐进拆分门槛。

## 二、缓存 11 类七要素核对矩阵

七要素为路径、所有者、默认动作、预算、保留期、保护级、失效条件；下表逐项标注代码常量与行号。

代码常量出处：`clean.rs:36-46`（`budget_for`）、`48-55`（`retention_days_for`）、`382-400`（候选表），B＝`1024^3` 字节。七要素指：路径、所有者、默认动作、预算、保留期、保护级、失效条件。

| # | 类别（规范名） | 路径 | 所有者 | 默认动作（规范 / 代码实际） | 预算（规范 / 代码） | 保留期（规范 / 代码） | 保护级（规范 / 代码） | 失效条件（规范 / 代码）与代码覆盖判定 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| 1 | 源码依赖缓存 | 规范：`~/.cargo/registry/{index,cache,src}`、`~/.cargo/git/db` | Cargo | 规范：保留可清 / 代码：**不在 `run_cache` 候选与报告内**（仅 CI 缓存该路径） | 规范 5 GB / 代码无（0） | 规范 30 天 / 代码无 | 规范“中” / 代码无字段 | 规范靠 Cargo.lock/键控；代码无失效条件字段。11 类覆盖缺口 |
| 2 | 构建缓存 | 规范 `sep-core/target`（任务书 §4.1 写 `debug,release`） | Cargo | 规范：保留按预算清、release 二进制保留 / 代码：`--include-target` 且目录最新 mtime ≥7 天才整目录删；非 cache `--go` 无开关直删 | 规范 4 GB / 代码 `4*1024^3`（`clean.rs:38`） | 规范 7 天（另 ADR 说 release 保留）/ 代码 `7`（`clean.rs:51`） | 规范“中” / 代码仅 `eligible` flag 门控，`kind="rust-build"`，无显式保护级字段 | 代码无构建指纹失效概念，仅 mtime。覆盖但策略错误（见 GOV-03/GOV-11） |
| 3 | 构建加速 | 规范 `.sccache`（若采纳） | sccache | 规范：保留可清 / 代码：候选有 `.sccache`，受 `--include-target` 开关（`clean.rs:386`） | 规范 2 GB / 代码 `2*1024^3`（`:39`） | 规范 7 天 / 代码 7 天（`:51`） | 规范“低” / 无显式字段 | 无。另：sccache 策略为“未采纳”（`cache-policy.md` §4），且 sccache 默认目录不在 `<repo>/.sccache` |
| 4 | 工具缓存 | 规范 `.mimosa`；代码另加 `sep-core/.mimosa`（`:384`）与全仓嵌套 `.mimosa`（`nested_mimosa_dirs` `:325-366`） | 安全扫描插件 | 规范：按开关清 / 代码：`--include-mimosa` 且 ≥7 天整目录删 | 规范 1 GB / 代码 1 GiB | 规范 7 天 / 代码 7 天 | 规范“低” / 顶层拒 symlink、canon 检查（`:440-449`） | 无失效条件字段。覆盖但“失效条件”仅靠年龄 |
| 5 | 站点缓存 | 规范 `.vitepress/cache`、`cache-build`、`node_modules/.cache` | 站点 | 规范：可清 / 代码：`.vitepress/cache` 与 `node_modules/.cache` 默认可清（无需 flag，`clean.rs:387-388`），`cache-build` 需 `--include-site`（`:389`） | 规范 1 GB / 代码 1 GiB（`site-cache`、`node-cache` 各 1 GiB） | 规范 7 天 / 代码 7 天 | 规范“低” / `node_modules/.cache` 因 junction 指向仓外被 `outside-root` 拒且 bytes 记 0 | VitePress/Bun 站点链已退役（`ci-workflows.md:35` 承认），属死类别；Zola 时代无对应缓存项 |
| 6 | 站点产物 | 规范 `.vitepress/dist`、`public/mathjax`（代码另加 `dist-*` 动态项 `:402-408`） | 构建 | 规范：可清/可再生，`--include-site` / 代码一致（需 flag + ≥7 天） | 任务书 §4.1 写 **500 MB**，ADR-0111 未单列，代码 `site-build` **1 GiB**（`clean.rs:40`） | 任务书写“按需”，代码写死 `7` 天（`:51`） | 规范“低” / `run_cache` 不查 `git ls-files`（若目录内混入跟踪文件照样删） | `public/mathjax` 基线 0 跟踪文件、目录当前不存在（`ls public` 只有 4 个图标项）；死路径占位 |
| 7 | 运行报告 | 规范 `state/` | 各工具 | 规范：保留近期按天清 / 代码：`--include-state` 后按**单文件 mtime** 删过期文件并收空目录（`clean.rs:398,457-465,298-321`） | 规范 1 GB / 代码 1 GiB | 规范 30 天 / 代码 30（`"run-report" => 30`） | 规范“中（含证据）” / 不区分证据与非证据，不查 tracked；`state/link_cache.json` 过期判定只看文件 mtime | 无内容失效条件。另：`en_source.rs:581` 的外链缓存 `state/link_cache.json` 在无 `--net-refresh` 时**永久复用 status，不看 `checked_at` 年龄**（`en_source.rs:598-603`）——缓存失效正确性缺陷 |
| 8 | 会话草稿 | 规范 `script/` | 会话 | 规范：按天清 / 代码：`--include-script` 按单文件 ≥7 天删（`:399,457`）；`layout.json` `script` retention 写“可随时清理” | 规范 1 GB / 代码 1 GiB | 规范 7 天 / 代码 7（`:52`） | 规范“低（不可入库）” / 不查 tracked | 无。`layout.json` 与代码口径不一 |
| 9 | Python 缓存 | 规范 `__pycache__`、`.pytest_cache`、`.mypy_cache`、`.ruff_cache`；代码只列根层 + `tools/__pycache__`、`script/__pycache__`（`:392-397`），**不含任意嵌套 `__pycache__`** | Python | 规范：可清（`cache-policy.md` 写“默认可清”）/ 代码：`eligible_by_flag=true` 但**必须 age ≥7 天**才可删 | 规范 100 MB / 代码 100 MiB（`:43`） | 规范 7 天 / 代码 7 天 | 规范“低” / 无特殊保护 | Python 已清零（ADR-0126），且非 cache 模式的 `JUNK_DIRS` 扫全库任意层 `__pycache__` 删——两模式覆盖范围不一致。规则本身过时 |
| 10 | CI 缓存 | 规范 `actions/cache` | CI | 规范：键控按预算 / 代码 `sep clean` 不涉及，CI workflow 用 `actions/cache` 键控 | 规范 ≤5 GB / **代码与 workflow 均无体积测量与 5 GB 告警** | 规范“键控” / `actions/cache` 默认分支保留策略，workflow 未声明保留天数 | 规范“中” / 不缓存密钥有遵守（只缓存 registry 与 fingerprint/build） | 键含 OS/rustc/lock，缺 RUSTFLAGS（R5.2 部分缺口） |
| 11 | 密钥／凭证 | 规范 `.secrets/`、环境变量（代码 `NEVER_DELETE = [".secrets", ".env"]` `clean.rs:34`） | 用户 | 规范：永不清理 / `run_cache` 候选表本就不含二者，`never_deleted` 字段只是返回**当前存在的 `.secrets`/`.env` 路径字符串列表**（`:504-508`） | — / — | 规范“永久” / 无字段 | 规范“最高” / 字符串前缀拒绝（`under`）有效，但非 cache 模式靠 `SKIP_DIRS`/`JUNK_DIRS` 名字碰巧不含 `.secrets` 才不扫，未在 `PROTECTED_PATHS` 列出 `.secrets`/`.env`（`:23` 只有 5 项，缺 `.secrets` 和 `.env`！） | 无字段表达“永不删除原因”。`PROTECTED_PATHS` 缺 `.secrets`、`.env`（目前未删仅因名字不匹配 JUNK，防线间接） |

## 三、构建管理专项（依赖、工具链与编译产物）

### 3.1 `target-dir` 实测落点、workspace 与 profile/lints

- **`target-dir` 落点（关键澄清）**：`.cargo/config.toml:2` `target-dir = "sep-core/target"` 相对 workspace 根解析。实测 `cargo metadata --locked --format-version 1 --no-deps` 返回 `target_directory = C:\...\sep-cn\sep-core/target`；设置 `CARGO_TARGET_DIR=.../cargo-targets/sep-cn-gov` 后 `target_directory` 变为该环境变量路径。故在根目录或 `sep-core/` 跑 `cargo build`（不设环境变量）产物都落在 `<root>/sep-core/target`，不会落在 `<root>/target`；CI 缓存路径 `sep-core/target/...` 与实际一致。非 cache `sep clean` 的 `JUNK_DIRS` 按目录名 `target` 匹配，两者都能扫到，但 `run_cache` 候选只写死 `sep-core/target` 而不含 `<root>/target`（若用户 `CARGO_TARGET_DIR=target` 改到根目录，`clean --cache` 就漏管了）。

- **workspace 与 lints/profile 现状**：根 `Cargo.toml:1-27` `members=["sep-core"]`、`resolver="3"`，含 `[workspace.dependencies]`（16 项）、`[workspace.lints.rust]`、`[profile.release]`（`lto="thin"`、`codegen-units=1`、`strip="symbols"`、`panic="abort"`）。`sep-core` 16 项普通依赖全部 `.workspace = true`，但 dev 依赖 `proptest = "1"` 未上移 workspace，且根缺 ADR-0108 §1 要求的 `[profile.dev]`（debug 占 target 约 95.7% 而无统一精简配置）。`src/bin/sep.rs` 23 行且 `#![forbid(unsafe_code)]` 合规；全库 556 处 `pub` 对 36 处 `pub(crate)`，`lib.rs` 公开 5 个模块并重导出大量 CLI 类型（R1.4 违规）。
- **可复现配置缺口**：`.cargo/config.toml:8-10` 配 `-C link-arg=-Wl,/Brepro` 与 `[env]` CC/CXX/AR，未配 `--remap-path-prefix`／`trim-paths`，`SOURCE_DATE_EPOCH` 仅在净构报告手工设置。共享 config 不设全局 `build.target` 是为了兼容 Ubuntu CI（合理隐式耦合），但代价是 Windows 本地若 rustup default-host 为 msvc 可能静默产出 MSVC 目标，须显式断言 host triple。

### 3.2 依赖登记、cargo-deny、工具链并存与体积/SBOM 要点
- **重复版本与 cargo-deny**：`cargo tree --locked --duplicates` 显示 `bit-set`（0.8.0 / 0.11.1，均经 proptest）、`bit-vec`（0.8.0 / 0.10.2）、`windows-link`（0.2.1 / 0.101.0）、`windows-sys`（lockfile 另有 0.52.0，但活跃目标只解析 0.61.2 与 0.101.0）。`deny.toml` `skip` 掉 `windows-link 0.2.1` 与 `windows-sys 0.61.2` 后，`cargo deny --offline --config deny.toml check` 输出 `advisories ok, bans ok, licenses ok, sources ok`。临时副本去掉 `windows-link` skip 后立即 `bans FAILED`（证明豁免在承重，非死配置；skip 注释中“上游统一后删除本表”仍指向真实上游分裂，未过期失效，但注释漏提 lockfile 中另有 0.52.0）。`multiple-versions` 字段名在 0.22.x 未改。
- **未使用依赖候选**：本机未安装 `cargo-machete`/`cargo-shear`（`which` 无），无法实跑未用依赖检查；`ring` 在 `Cargo.lock` 第 738 行存在，`cargo tree -i ring`（含 `--target all`）输出 nothing to print，即当前解析树未启用 ring，进一步证实 DEPENDENCIES.md 的“ureq rustls＋ring”描述过时（ureq 3.6 默认 rustls 用 aws-lc-rs，经 cmake/cc 构建 C 库，冷构开销大）。

- **MSRV 与工具链并存（R2.1/R2.5/ADR-0134）**：仓库按 R2.1 不钉 MSRV、不设 `rust-version`（合规），但 ADR-0134 §2 要求卸载的 `1.101.0` 工具链仍在（与 `stable` 同为 1.101.0，占约 1 GB），已删除目录 `C:\Users\ykla\.llvm-shim` 仍残留在 PATH。`where cl` 为空、`llvm-mingw\bin` 在位（gcc 为 clang 23.1.8 别名）；而 R2.5 判定器“`where link` 为空”会误命中 Git coreutils 的 `C:\Program Files\Git\usr\bin\link.exe`——判定器本身不合理，且 R2.5“只留 stable”一刀切与 R2.4 漂移二分回退需要保留应急工具链存在张力。
- **release 二进制 15.05 MB 超 10 MB 预算**：073 净构报告 `netbuild-2026-12-27.md` 实测 `15,053,312 B`（14.35 MiB，按十进制 15.05 MB），超 10 MB 预算 50.5%；`t065-bloat.md` 仍停留在 12-03 的 `8,999,424 B` 旧基线，无新 `cargo bloat` 报告、裁剪方案或放宽 ADR（GOV-05／SEP-005，违规）。
- **SBOM SPDX 3.0.1 与 S07 CycloneDX 旧桩冲突**：`release.yml` 用 Syft `v1.57.2` `-o spdx-json@3.0` 并以 jq 校验 `@context`/`specVersion` 含 `3.0.1`，配 `attest-build-provenance`（钉 SHA）与 `SHA256SUMS`，发布链本身符合 R3.4；但 `standards.json` S07（adopted）与 `rules/05/ci-workflows.md:37` 仍指向 CycloneDX 1.5 旧桩 `specs/046.../results/sbom.json`（内容仍写 Python 3.15.2 与 VitePress）。同时 `release.yml` notes 漏 host triple，SBOM/provenance 未显式校验含 `rustc -V`/`cargo -V`（R2.2 部分合规）。
- **DEPENDENCIES.md `ureq` `aws-lc` 失实与钉版缺口**：依赖 crate 集合核对 16 普通 + 1 dev（`proptest`）与表内完全零差集；但 `ureq` 备注写“rustls＋ring”，实测 `ureq =3.6.0` 默认 rustls 走 `aws-lc-rs`/`aws-lc-sys 0.48.0`（cmake/cc 编译 C 库），`ring` 虽在 lockfile 第 738 行但 `cargo tree -i ring` 输出 nothing to print。文档未披露 C/CMake 冷构成本与 llvm-mingw 依赖，路径也与 ADR-0110 §1 的 `sep-core/DEPENDENCIES.md` 不一致。Q8 审计工具（sccache、nextest、machete/shear、semver-checks、bloat）未写确切版本与 ≥3 试金石证据链接；`cargo doc` 漏 `--locked`；本机 deny `0.22.3` 与 CI `0.22.2` 注释“与本地一致”不符。

### 3.3 构建与发布链问题台账（GOV 构建相关项汇总，处置状态见第六节）

| 编号 | 严重度 | 位置 | 问题与实测证据 | 影响 | 修复建议 | 落地状态 |
| --- | --- | --- | --- | --- | --- | --- |
| GOV-04／SEP-004 | 高 | 全部 workflow `on:`；`netbuild-2026-12-27.md` §1-5；073 `tasks.md:58` | 无 `schedule` 周净构 workflow；第 1 周只清新 `CARGO_TARGET_DIR` 未清 CI 缓存（反以 `cache-hit: true` 汇报）；首跑 `v2-checks` 29/30 瞬态红（疑 `check_archive` 对 `fs::read` 失败 `unwrap_or_default`）重跑 3 次转绿未闭环 | 防不住“CI 缓存假绿”；IO 错误被当数据哈希不符 | 新增 `netbuild-weekly.yml`（cron 周一＋dispatch、独立 target、key 加 `-netbuild-<week>` 或无缓存恢复跑全门）；`fs::read` 错误显式报错；机器校验 4 周 run URL 序列 | WP2：隔离分支实施中，合并后回填提交 SHA |
| GOV-05／SEP-005 | 高 | R4.4；`netbuild-2026-12-27.md` §1；`t065-bloat.md:25-26` | release 15,053,312 B（14.35 MiB）超 10 MB 50.5%，唯一 bloat 基线仍是 12-03 的 8,999,424 B，无裁剪方案或放宽 ADR | 预算红线静默突破 | CI build 加二进制字节测量与预算告警；重出当前 `cargo bloat` Top 30 定位（aws-lc/regex/代码增长），裁剪回 ≤10 MB 或出 ADR 正式调预算并同步全部引用 | WP2 告警步骤隔离分支实施中，合并后回填提交 SHA；预算数值 ADR 裁决 |
| GOV-06／SEP-006 | 高 | `rust.yml:63-94`；`checks.yml:28-46` | 键缺 `RUSTFLAGS` 与 `.cargo/config.toml` 哈希；`cargo-release` 键混存 `debug`/`release` 的 `.fingerprint`/`build`；`checks.yml` `version` 无 host triple；不缓存 `deps/*.rlib` 反缓存 `build/`（混 OUT_DIR）致恢复收益低；摘要只打布尔 `cache-hit` 且在构建前 `du`；无命中率/恢复耗时/5 GB 预算数据 | 键指纹不全、缓存占额度但加速差，T066 ≥80% 命中率与恢复 ≤60s 不可判 | 优先收敛为 `~/.cargo/registry`＋`~/.cargo/git` 纯下载缓存（或用钉 SHA 的 `Swatinem/rust-cache` 并过 R7/ADR），键补全指纹，`restore-keys` 不跨 RUSTFLAGS/profile；记录恢复耗时与体积预算告警；每日构建补 registry 缓存 | WP2：隔离分支实施中，合并后回填提交 SHA |
| GOV-11／SEP-053 | 中 | R2.5；ADR-0134 §2 与验证节 | gnullvm default host、`where cl` 空、clang 23.1.8 合规；但 `1.101.0` 工具链未卸载（约 1 GB）、`.llvm-shim` 死路径残留 PATH；`where link` 必误报 Git coreutils `link.exe`；R2.5 一刀切只留 stable 与 R2.4 应急二分回退冲突 | 字面判定器永远误报，工具链状态与 ADR 验证节不符 | ADR 裁决：登记应急回退保留项或卸载多余工具链；清理用户 PATH `.llvm-shim`；判定器改为 `where cl` 空＋`link.exe` 不含 MSVC BuildTools 路径＋`rustc -vV` host gnullvm | 判定器代码 WP2 隔离分支实施中，合并后回填提交 SHA；R2.5 规则随 ADR-0146；本机 PATH 清理属环境操作 |
| GOV-12／SEP-054 | 中 | 根 `Cargo.toml`；`sep-core/Cargo.toml` dev 依赖；`.cargo/config.toml` | 缺 `[profile.dev]`；`proptest` 未上移 workspace；未配 `--remap-path-prefix`/`SOURCE_DATE_EPOCH`；未设 `build.target` 时新机器若 default-host 为 msvc 会静默产 MSVC 产物 | debug 体积无统一精简入口；跨绝对路径可复现与换机工具链漂移未防 | 根补 `[profile.dev]`（如 `debug="line-tables-only"`、`incremental=true`，先试金石验证）与 `proptest` 上移；净构/CI 显式 `--remap-path-prefix` 与 `SOURCE_DATE_EPOCH`；Windows 构建显式断言/指定 gnullvm triple | WP2 构建配置与门禁隔离分支实施中，合并后回填提交 SHA |
| GOV-13／SEP-026 | 中 | `release.yml`；`sep-core/SUPPLY-CHAIN.md`；`DEPENDENCIES.md` | notes 漏 host triple，SBOM/provenance 未校验工具链版本；`workflow_dispatch` 允许分支触发却用 `${GITHUB_REF_NAME}` 建 release（main 手触会试图建 `main` tag release）；`SUPPLY-CHAIN.md` 标题“草案”却写生效、Syft 版本/`spdx-json@3.0.1` 参数与 `v1.57.2`/`3.0` 不符、`ai-governance.json` 键误写 `incident`（实 `incident_handling`）、残留 Python 门禁与 ureq 3.5.2（实 `=3.6.0`） | 供应链契约失真；手动触发有误发 release 风险 | `release.yml` 补 host triple 并限制 `refs/tags/v*` 或校验显式输入 tag；SBOM 说明或 `BUILDINFO.txt`（纳入 `SHA256SUMS`/attestation）记录 rustc/cargo/host；重写 `SUPPLY-CHAIN.md` 为生效状态 | WP2 workflow 与 WP3 文档：隔离分支实施中，合并后回填提交 SHA |
| GOV-14／SEP-055 | 中 | `DEPENDENCIES.md`；`Cargo.toml:17-30`；`rust.yml` doc/deny | 17/17 依赖集合零差集；但 `ureq` 写“rustls＋ring”失实（实 `aws-lc-rs`/`aws-lc-sys 0.48.0` C/CMake），`tokio` 漏 `macros`/`io-util`；根路径与 ADR-0110 不一致；Q8 工具未写版本与试金石链接；本地 deny 0.22.3 vs CI 0.22.2；`cargo doc` 缺 `--locked`；裸 `cargo tree -d` 含 dev `bit-set`/`bit-vec` 重复与规则字面冲突 | 忽略 C/CMake 冷构成本；辅助工具钉版纪律半落地；`cargo tree -d` 字面判据恒非空 | 更正 ureq/tokio/Syft 描述并 ADR 统一路径；Q8 工具补版本与证据链接（未试金石标 candidate 不入门禁）并写入 R3.7；`cargo doc` 补 `--locked`；重复版本判据统一 `cargo deny check bans` 或 `cargo tree -d --edges normal,build` | WP2 `--locked`/判据与 WP3 `DEPENDENCIES.md` 隔离分支实施中，合并后回填提交 SHA |
| GOV-19／SEP-059 | 中 | `standards.json`（C70–C92、C83、S07、S21）；`rules/README.md:127-139`；`rules/10:123-141`；standards matrix；`specs/046` `sbom.json`；`ci-workflows.md:33-37`；`standards.rs:127` | C83“现行（复审结论待核）”与 `rules/10`“候选”三处矛盾；S07 adopted 仍挂 CycloneDX 1.5 旧桩（R3.4 禁用，写 Python 3.15.2/VitePress）；`ci-workflows.md:33` 仍写 Python ≥3.15 运行时；matrix 12207 判定器含已删 `check_governance`、REUSE 行写“0 标注”与 T064 的 46627/46627 矛盾、SBOM/SLSA/Scorecard 写未生成而实际已存在；`rules/10` 漏 C92、38674 承接条款错位；`sep check standards` 4 谓词不查 `source`/`checked`/status 冲突/路径存在 | 门绿灯掩盖未核证状态与禁用 SBOM 桩；对标矩阵失修（外部在线复核超时未得新事实） | C83 改“复审结论待核（原 2020 版）”并归档官方检索快照；S07 去旧桩改指 `release.yml` 与 SPDX 3.0.1（历史文件字节不改）；更新 matrix 与 `rules/10`；`standards` 门增 `source`/`checked` 必填、status 禁“待核+现行”并存、adopted 本地路径存在性 2 谓词 | WP2 `standards` 门谓词与 WP3 文档/索引隔离分支实施中，合并后回填提交 SHA（C83 外部核证待补） |

补充规则/文档漂移（GOV-15、GOV-18、GOV-20，对应 SEP-056／SEP-045／SEP-050）：公共 API 未默认 `pub(crate)`（556 `pub` vs 36 `pub(crate)`，3 个测试文件缺字面 `#![forbid(unsafe_code)]`，`xref.rs` 4,235 行等 God 模块渐进拆分）；R7.1“三类白名单”字面外实际存在安装器与平台胶水 action（全部已钉 40 位 SHA，建议 ADR 增列“工具安装器/运行时设置”与“发布/PR 平台自动化”子类）；070 `tasks.md` T064–T069 与 `ci-workflows.md` 30 门文案滞后（实测 `--list-gates` 为 31 门含 `golden`），`.gitignore` 残留退役模板规则。

## 四、垃圾清理专项审计结论

### 4.1 隔离假库 PoC 实测汇总（产物 `poc-results.json`、`poc4b-results.json`）

| 实验 | 夹具与命令条件 | 实测结果 | 代码根因 | 编号 |
| --- | --- | --- | --- | --- |
| PoC1（junction 越界删仓外） | 假库内 `workspace-link` junction → 仓外 `outside/`（含 `a.tmp`、`sub/b.log`） | `clean --check --strict` 退出 0、`ok:true`、`issues:[]`；`clean --go` 退出 0，`outside/a.tmp` 与 `outside/sub/b.log` 被实际删除 | 非 cache `scan_children`（`clean.rs:145`）与 `collect`（`:569`）用跟随链接的 `path.is_dir()`；`delete`（`:183-191`）无 canonicalize；`protected_issues` 只查字符串前缀 | GOV-01／SEP-001（致命） |
| PoC2a（无开关删 target） | 假库含 `sep-core/target/release/sep.exe`，不传 `--include-target` 跑非 cache `clean --go` | 直接删除 `sep-core/target`（含 release 二进制）；`--include-target` 开关被非 cache `run` 旁路 | `JUNK_DIRS`（`clean.rs:24-31`）含 `target`，非 cache `run`（`:582-606`）不走 `run_cache` 开关 | GOV-02／SEP-002（高） |
| PoC2b（junction 穿透保护目录） | 假库内 `junc-base` junction 指向库内 `baseline/` | `clean --check --strict` 报 `ok:true`；`clean --go` 实际删除 `baseline/scratch.tmp` | `under()` 只匹配 `baseline/...` 字符串前缀，`junc-base/...` 绕过保护 | GOV-02／SEP-002（高） |
| PoC3（target 保留期两极失效） | 0 天活跃 target 与 40 天无新文件 target，分别加 `--include-target --go` | 0 天活跃 target 报 `eligible:false, reason:"retention"` 删不动；40 天 target 连同 `release/sep.exe` 被整目录 `remove_dir_all` 删除 | 非 per-file 分支按“目录最新文件 mtime ≥7 天”整删，违背 ADR-0111 §5“release 保留、debug/incremental 按天清” | GOV-03／SEP-003（高） |
| PoC4b（部分失败 `deleted:[]`） | `state/` 放 40 天前 `a_first.log`、被锁定的 `b_locked.log`、排后的 `c_after.log`，跑 `--cache --include-state --go` | `a` 已删、`b` 进 `failures`、排在后面的 `c` 未被尝试；输出 `deleted:[]`、exit 1 | `prune_expired`（`:298-321`）遇首个 `remove_file` 错误用 `?` 早退；`:518-522` 只在整体 `Ok(n)` 时 push `deleted` | GOV-09／SEP-051（中） |

### 4.2 清理器缺陷维度与契约差异矩阵

| 审计维度 | 位置 | 核对结论与证据 | 影响（编号） |
| --- | --- | --- | --- |
| junction／符号链接越界与非 cache 防线缺失 | `clean.rs:144-166,168-181,183-191,569` | `run_cache` 顶层有 `symlink_metadata`＋`canon.starts_with(root_canon)`（junction 也判 `is_symlink=true`），但非 cache `run`/`collect`/`delete` 完全无 canonical 归属检查，也不查 `layout.json` 未登记目录 | 致命越界删除面；同时 `--strict` 门禁绿灯被 junction 逃逸骗过（GOV-01/02） |
| release 保留与 `--go` 幂等边界 | `clean.rs:453-492,511-535` | 单测 `cache_go_is_idempotent` 只覆盖无失败全成功路径；target 整树按目录最新 mtime 判 7 天，活跃时清不动、闲置后连 release 一起删；`run_cache` 也不查 `tracked_set`/`git ls-files` | ADR-0111 §5 承诺落空；`state/`、`script/` 若混入 `git add -f` 跟踪文件也会被删（当前基线实测 tracked 为 0） |
| 部分失败报告失真与 IO 静默吞错 | `clean.rs:145,232,276,298-321,518-522` | `prune_expired` 首错 `?` 早退导致已删 `a` 不进 `deleted`、`c` 未尝试；`dir_usage`/`expired_files`/`scan_children` 对 `read_dir`/`symlink_metadata` 失败静默跳过；`remove_dir` 用 `let _ =` 吞错；相对路径未转 verbatim 长路径 | 违反 R6.3“失败逐项报告、不静默跳过”，报告 `deleted:[]` 与磁盘事实相反（GOV-09／SEP-051） |
| 参数解析后丢弃（`--check`/`--strict`）与承诺 flag 缺失 | `cli/ops.rs:225-237`；`cli/mod.rs:155-180`；`clean.rs:225` 附近 | `if cache` 分支只调 7 参 `run_cache`，丢弃 `check`/`strict`，故 `sep clean --cache --check --strict` 与干跑完全等价；CI 矩阵跑的 `sep clean --check --strict` 只覆盖非 cache 分支。ADR-0111 §4 承诺的 `--state`/`--script`/`--artifacts`/`--class` 均不存在（只有 `--include-*`，clap 报 unexpected argument） | cache 模式越界/保护问题无 CI 硬门覆盖；任务书 §6.1 示例命令不可执行（GOV-10／SEP-052） |
| JSON 字段名差异与超预算告警缺位 | `clean.rs:193-208,193-222,419-439,497-554` | `CacheTarget` 序列化键为 `budget_bytes`、`retention_days`，非 R6.3／任务书 §4.3 的 `budget`、`retention`；非 cache `Target` 仅 `{path, kind}`，缺 8 必报字段；超预算只置 `data.over_budget=true`，`warnings:[]` 且 exit 0；`over_budget` 对 `outside-root`/`symlink` 因 bytes 记 0 漏报；顶层 `budget_bytes` 简单求和各类预算口径混乱；`never_deleted` 只是现存 `.secrets`/`.env` 路径字符串列表 | 外部脚本按规范字段名解析失败；R5.4“超预算只告警”无可机检告警信号（GOV-07／SEP-007） |
| 保护目录自适应与保护清单缺口 | `clean.rs:11-46`（`PROTECTED_PATHS` 在 `:23`）；`layout.json`；`junk.rs:11-42` | `PROTECTED_PATHS` 只有 5 项，漏 `.secrets` 与 `.env`（目前未删仅因名字碰巧不在 `JUNK`/`SKIP` 名单，防线间接）；junction 别名可穿透 `baseline/`；`layout.json` 的 `script`/`state` retention 写“可随时清理”而代码为 7/30 天；根 `layout.json` 未登记 `target`，出现即 `check junk` 红而 `clean --go` 直接删；`.screenshots` 未在 `layout.json` 登记（`check junk` 红）却被放进 `JUNK_DIRS` 由非 cache `--go` 静默删 | 违反 ADR-0111 §7“未登记目录不得静默删除、一处事实源”；保护依赖目录原名而非 canonical 前缀（GOV-02/16／SEP-002/057） |
| 死分类、真实缓存漏管与缓存自身失效缺陷 | `clean.rs:382-413`；`en_source.rs:581,598-620`；`termbase/harvest.rs:20` | Python 缓存（已按 ADR-0126 清零）、`.vitepress/*`、`public/mathjax`（不存在且 0 tracked）、未采纳的 `.sccache` 占位；漏管 `state/link_cache.json`、`harvest-cache/`、`~/.cargo/registry`（纸面 5 GB/30 天，报告无）、根 `target/`（若 `CARGO_TARGET_DIR=target` 则 `run_cache` 漏管）、`coverage.lcov`、`llvm-cov-target`/`flycheck0` 单列、测试 `%TEMP%/sep-*` 残留、CI 缓存/工件。`link_cache.json` 在无 `--net-refresh` 时永久复用 HTTP status 不看 `checked_at` 年龄 | 干净基线 `clean --cache --json` `targets:[]` 无观测性；HTTP 状态缓存无 TTL 影响检查正确性（GOV-08／SEP-008） |
| 预算/保留多源复制与 `_` 通配兜底 | `clean.rs:36-55`；ADR-0111 §2/§5；任务书 §4.1/§6.1；`cleanup-policy.md`；`w6-rulings.md` Q7 | 站点产物预算任务书写 500 MB、代码 `site-build` 1 GiB（`:40`）；站点产物保留期任务书“按需” vs 代码 7 天；“GB”与 GiB（`1024^3`）混用；`budget_for`/`retention_days_for` 用 `&str` kind 加 `_` 通配兜底 1 GiB/7 天（拼错 kind 不报错）；ADR-0111 无编号“表 1”且决策 1 又指回任务书，单一事实源断裂（R10.3–R10.4 违规） | 预算漂移且拼写错误被静默掩盖（GOV-17／SEP-058） |

### 4.3 干净基线正面事实与误判风险

- 干净基线上 `check junk`（exit 0，hits 0、root_hits 0）、`clean --check --strict`（exit 0，issues 空）、`check layout`（exit 0）三者均绿，`--list-gates` 返回 31 门且含 `golden`。这些是干净树事实，但不能外推为清理器安全：`--strict` 绿灯已被 PoC1/PoC2b 证伪。
- 代码组织正向项：薄入口 `src/bin/sep.rs` 23 行、`#![forbid(unsafe_code)]`，workspace lints 与 CI `-D unsafe_code` 生效（仅 `tests/` 3 个文件缺字面 crate 属性，由 Cargo lints 兜底）；`Cargo.lock` 入库且 `deny.toml` 硬门有效（临时去掉 `windows-link` skip 即 `bans FAILED`，豁免承重非死配置）。上述绿灯与单项合规均不能抵消 `clean --go` 在非 cache 模式的越界风险，合并修复前禁止在非临时目录执行 `sep clean --go`（尤其不带 `--cache` 的裸调用）。

## 五、三大优化方案（完整版）

### 5.0 设计总则

设计总则：
1. **单一事实源**：缓存与产物分类的唯一机器事实源收敛到一份受 `rules/layout.json` 关联校验的注册表（建议在 `rules/` 下新增 `clean-policy.json` 或扩展 `layout.json` 的 `clean` 子结构，经 ADR 批准）。`clean.rs` 在编译期 `include_str!` 或启动时读取（推荐 `include_str!` 嵌入保证二进制自包含，配单测校验磁盘 JSON 与嵌入版本哈希一致），`budget_for`/`retention_days_for` 的字符串 kind 改为封闭 Rust `enum CacheClass`，删除 `_ => 1 GiB` 通配兜底。`junk.rs` 的 tracked 文件禁入模式也从同一策略生成或显式引用。
2. **模块落点**：新建 `sep-core/src/clean/`（或保留单文件但拆子模块 `checks/clean/`：`policy.rs`、`walk.rs`、`cache_mode.rs`、`junk_mode.rs`、`report.rs`），把 `clean.rs` 从 1,012 行收敛到薄入口；所有删除只经过一个安全原语 `safe_remove(root_canon, target)`，并在 `clippy.toml` 增加 `disallowed-methods` 禁止业务模块直接调用 `std::fs::remove_dir_all`（仅允许白名单安全模块内部 `#[allow]`），从工程机制上防回归。
3. **铁律顺序**：任何优化先立 ADR 修订冲突条文（R5.1/R6.1/R6.2/R6.3、ADR-0111 表 1 编号与数值、ADR-0110 路径、R7.1 豁免类），再改代码。下面每条验收均按 `rules/08-intent-first.md` §14 给出机检谓词、预期命中数、幂等证明、一行回退四件套。

### C.1 缓存管理优化方案（T066 重启口径）

#### 优化目标
- 分类可观测：11 类（修订版见下）100% 出现在 `sep clean --cache --json` 报告中（不存在的类也显式输出 `bytes:0, reason:"not-present"`），每类七要素（路径、所有者、默认动作、预算、保留期、保护级、失效条件）齐全。
- CI 缓存不再假绿：缓存键含 OS + target triple + profile + `rustc -V` + `Cargo.lock` 哈希 + `RUSTFLAGS`/构建配置哈希；缓存归档只含真正有加速收益且安全的对象；超预算只告警（`warnings` + job summary），绝不自动删除。
- 可复现与净构可证：每周自动执行一次清本地 target + 禁用/隔离 CI 缓存的净构全门；连续 4 周记录由机器检查完整性后才允许宣称稳定。

#### 适用范围
本地开发者与 agent 会话（Windows gnullvm 与 Ubuntu），以及 GitHub Actions `rust.yml`、`checks.yml` 与新增 `netbuild-weekly.yml`。本地 `sep clean` 只统计/删除仓库内白名单目录；对仓外的 `~/.cargo/registry`、`~/.cargo/git` 只提供**只读测量报告**（标 `outside-root-readonly`，`eligible=false`），不通过 `sep clean` 删除仓外目录（消除越界根因）；如需清 cargo 缓存由用户显式执行 `cargo cache`（若未来采纳并钉版）或系统工具。

#### 修订后分类清单、预算、保留期与保护模型（建议 ADR 新表 1）

| 类别 id（稳定字符串） | 路径/来源 | 所有者 | 默认动作 | 预算（统一 GiB/MiB 口径） | 保留期与删除粒度 | 保护级与保护规则 | 失效条件 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| `cargo-registry` | `~/.cargo/registry`、`~/.cargo/git`（仓外，只读报告） | Cargo | 只报告不自动清 | 5 GiB | 30 天（仅报告参考） | 高（仓外只读） | `Cargo.lock` 变更；报告永不 `eligible` |
| `rust-target-debug` | `sep-core/target/debug`（含 `deps`、`.fingerprint`、非 release 部分）及根 `target/debug`（若存在且为 Cargo 产物） | Cargo | 报告；`--include-target` 时清过期项 | 4 GiB（debug 与 target 总预算合并判定超限） | debug/incremental 文件 ≥7 天；超预算且 `--include-target` 也仍按保留期删（要立即可用 `cargo clean` 或显式新 flag） | 中；检查 tracked、拒 symlink/junction | 源文件/`Cargo.lock`/rustc 变更由 Cargo 自身 fingerprint 管 |
| `rust-target-release` | `sep-core/target/release`（含 release 二进制） | Cargo | 默认永久保留 | 不计入 debug 强制清，计入 target 4 GiB 总预算告警 | **默认保留 release 二进制与 release 产物**；新增显式 `--include-release` 才允许清 release 旧产物 | 中-高；release 默认不删 | 同上 |
| `rust-target-aux` | `sep-core/target/{llvm-cov-target,flycheck0,doc,tmp}` | cargo-llvm-cov / rust-analyzer / rustdoc | 报告；aux 类 14 天过期可清（`--include-target` 或 `--class` 放开） | 计入 target 4 GiB 总预算（另报单列 bytes） | 14 天单文件粒度 | 低（可再生）；`llvm-cov-target` 若测试未完成删除前检查无活动 cargo 锁 | 工具运行重建 |
| `build-accel-sccache` | 仓内 `.sccache`（若配置了 `SCCACHE_DIR` 到此）与显式配置的 sccache 目录（只读测量） | sccache | 保留；`--include-target` 或 `--class build-accel` 清 | 2 GiB | 7 天 | 低 | sccache 内部 LRU；无外部失效字段 |
| `tool-cache-mimosa` | `.mimosa`、`sep-core/.mimosa`、嵌套 `.mimosa` | 安全扫描插件 | 报告；`--include-mimosa` 且过期清 | 1 GiB | 7 天 | 低；顶层或内部 symlink/junction 一律拒绝跟进 | 扫描器版本/插件升级时重建 |
| `term-extract-cache`（新增替代部分死类） | `specs/008-terminology-campaign/results/harvest-cache` | `sep termbase harvest` | 默认可清（7 天保留）或 `--class term-cache` | 1 GiB | 7 天单文件 | 低；须不在 `git ls-files` 中 | 收割代码版本或源词条 sha 变化（代码内校验 cache 版本字段） |
| `net-link-cache`（新增） | `state/link_cache.json` | `sep check en-source` | 不整文件删；缓存内部按 TTL 失效 | 100 MiB（单文件阈值） | TTL 默认 7 天（在 `net_check` 内比较 `checked_at` 与 now，过期重探） | 中；不按普通目录整删 | `checked_at` 超 TTL 或 `--net-refresh` |
| `site-cache-legacy` | `.vitepress/cache`、`.vitepress/cache-build`、`node_modules/.cache` | 历史站点链 | 标 `legacy`：只报告遗留，默认可清（7 天） | 合计 1 GiB | 7 天 | 低；`node_modules` 若为 symlink/junction 直接 `outside-root`/`symlink` 拒绝并报告真实存在状态 | 新站点链不再写这些路径；可另立迁移清理窗口后移除 |
| `site-build-legacy` | `.vitepress/dist`、`dist-*`、`public/mathjax` | 历史构建 | `--include-site` 显式放开 | 0.5 GiB（统一任务书 §4.1 的 500 MB 口径，或 ADR 明确选 1 GiB 后改任务书，二选一消冲突） | 按需（不设 7 天自动过期，给 flag 且 `eligible` 时即可清，或 ADR 统一写 7 天） | 低；必须查 tracked（0 tracked 才可删） | 站点构建器已切换 Zola，目录存在即遗留 |
| `run-report-state` | `state/`（排除 `.secrets` 等永不删项） | 各工具 | 默认保留；`--include-state` 按单文件 mtime 清 | 1 GiB | 30 天（保留 `state/sep.exe` 等门禁二进制：将其移出 `state/` 到 `target` 或由专门 `--class state-bin` 管，避免被 30 天过期删；保守方案先把 `state/sep.exe` 加入保护清单） | 中（含证据）：不删 tracked 文件；`state/sep.exe` 保护 | 文件 mtime ≥ 保留期 |
| `session-draft-script` | `script/` | 会话 | 默认保留；`--include-script` 按单文件 mtime 清 | 1 GiB | 7 天 | 低但非源可再生性无保障：删 tracked 禁止，干跑列出具体路径 | 文件 mtime ≥ 7 天 |
| `python-cache-legacy` | `__pycache__`、`.pytest_cache`、`.mypy_cache`、`.ruff_cache`（递归扫描但仅未跟踪目录） | Python（遗留） | 默认报告，`--cache` 干跑可见；7 天过期且未跟踪可清 | 100 MiB | 7 天 | 低；tracked 跳过 | 遗留类（Python 已清零，长期为 0 命中） |
| `ci-cache` | GitHub `actions/cache` | CI | 键控、只报告，不由本地 `sep clean` 删除 | 5 GiB | 键控 + GitHub cache 保留策略 | 中（不缓存密钥） | 键含完整五要素（见下） |
| `secrets-credentials` | `.secrets`、`.env`、环境变量 | 用户 | 永不清理 | 无 | 永久 | 最高（补入 `PROTECTED_PATHS` 常量） | 永不失效 |

#### 五层保护模型（缓存管理域，与 C.3 删除安全五层同源并机检）

1. 层 1（策略白名单与根边界）：可清理候选只来自 `clean-policy.json` 注册的本地类别；仓外 `~/.cargo/registry`、`~/.cargo/git` 与 CI 云端缓存仅作只读测量（`outside-root-readonly`，恒 `eligible=false`），任何 `sep clean` 路径都不得删除仓外目录。
2. 层 2（链接与 reparse 阻断）：候选遍历统一走 `symlink_metadata` 并检测 Windows `FILE_ATTRIBUTE_REPARSE_POINT`；symlink/junction 一律不跟进、不删除链接内任何对象，在报告中以 `reason="symlink"` 列出。
3. 层 3（canonical 与 tracked 双重保护）：所有 `eligible` 目标在生成计划时通过 `canonicalize` 校验位于 `root_canon` 内且不在 `PROTECTED_CANON`（`.secrets`、`.env`、`en`、`html`、`zh`、`baseline`），并通过 `git ls-files` 剔除全部 tracked 文件（命中则记 `skipped`，`reason="tracked"`）。
4. 层 4（类别粒度与默认保留闸）：release 产物默认永不进入删除集（除非显式 `--include-release`），`net-link-cache` 只按 `checked_at` TTL 失效单条记录而非整文件删除，`state/sep.exe` 等运行器二进制列入保护；超预算只发 `W_CACHE_BUDGET` 告警绝不自动删。
5. 层 5（原子计划与执行结果核验）：先在同一只读扫描中生成完整删除计划，再逐项经唯一安全原语执行并记录精确 `deleted_items`／`failures`；CI 缓存写入仅限受信 main push 且键含完整指纹，`netbuild-weekly` 以零缓存恢复方式独立验证无缓存假绿。

#### CI 缓存键与净构设计
- 缓存键模板（`rust.yml` 与 `checks.yml` 统一前缀逻辑，不同 job 加 job 名避免 debug/release 混装）：
  `<os>-<target-triple>-cargo-<profile>-<rustc full version string sanitized>-<hashFiles('Cargo.lock')>-<hashFiles('.cargo/config.toml')>`，`RUSTFLAGS` 若非空把其 sha256 纳入键（用 bash `sha256sum` 步骤计算 `keyhash` 输出，避免长键）。
- `restore-keys` 只允许回退到 `${{ runner.os }}-<target-triple>-cargo-<profile>-<rustc version>-` 这一级，**不回退到不含 `Cargo.lock` 与 `rustc` 的前缀**（`restore-keys` 跨 lock 命中会恢复不匹配的 build 目录，风险大于收益；若要跨 lock 命中仅针对 registry 的纯 registry 缓存另建独立 step）。
- 路径只保留 `~/.cargo/registry/index`、`~/.cargo/registry/cache`、`~/.cargo/git/db`（不缓存 `src`，让 cargo 自己解压校验）与确证有效的编译单元（若实测 `.fingerprint`+`build` 无 `deps` 无加速收益，直接去掉 target 子目录缓存，只缓存 registry；先用 3 次 push 试金石对比耗时后定案）。
- 净构周任务 `netbuild-weekly.yml`：`schedule: cron '17 1 * * 1'` + `workflow_dispatch`；用全新的 `CARGO_TARGET_DIR` 临时空目录，且**不使用任何 `actions/cache` 恢复步骤**（或 key 加 `-cleanroom-${{ github.run_id }}` 且不配 `restore-keys`，实现真正“CI 缓存零命中净构”），跑 fmt、clippy、build --release --locked、test --locked、doc（补 `--locked`）、deny 与 `sep check golden`；同时记录两次净构 SHA-256 比对与 release 二进制字节数（检查 ≤10 MB 或 ADR 新预算）。把周报告 JSON 写为 workflow artifact（保留 90 天）并附到 `specs/073.../results/netbuild-YYYY-MM-DD.md` 或新目录。

#### 命令接口向后兼容方案
- 现有 flag 全部保留：`--cache`、`--go`、`--include-target`、`--include-mimosa`、`--include-state`、`--include-script`、`--include-site`、`--check`、`--strict`、`--json` 名称与默认干跑行为不变。
- JSON 兼容：新增 `budget`（与 `budget_bytes` 同值）、`retention`（与 `retention_days` 同值或明确天数字符串并在 schema 说明）、`protected_level`、`invalidation`、`class` 字段，旧字段 `budget_bytes`/`retention_days` 保留至少一个大版本周期并标 `deprecated_fields`；`schema` 从 `"sep-cn-cache-report/1"` 升到 `"sep-cn-cache-report/2"`，同时提供 `--schema 1` 输出旧版字段（给旧 golden 平滑过渡，golden 基准更新走正规重录审批）。`never_deleted` 保留但补充真正结构化的 `skipped: [{path, reason}]`。
- 新增 `--class <id>`（可多次或逗号分隔，id 来自上表）：给了 `--class` 等价于按该类的显式开关 `eligible_by_flag=true`（`--go` 仍需另加）；`--include-site` 映射到站点两组 legacy 类。
- `--cache` 模式下让 `--check --strict` 生效：检查保护件存在、候选路径均在策略白名单与 root_canon 内、无 symlink/junction 进入候选；超预算和存在垃圾仍退 0（维持 `ci-workflows.md` 的“只拦保护件缺失/越界，垃圾仅报告”语义，遵守 ADR-0104 §3）。

#### 验收标准（四件套，满足 rules/08 §14）
1. 机检谓词：
   - `sep --root <fixture> clean --cache --json` 输出 `data.targets` 的类别集合 ⊇ 策略表全部本地可报告类别 id（not-present 类也在报告或 `categories` 清单中 100% 出现），每个 `targets[i]` 同时含 `path/files/bytes/budget/over_budget/retention/eligible/reason` 且 `budget>0`（非密钥类）。
   - CI workflow 解析检查：`rust.yml` 与 `checks.yml` 所有 `actions/cache` 的 `key` 同时含 `runner.os`、target triple 来源、`steps.rustver`（完整版本）、`hashFiles('Cargo.lock')` 与配置/RUSTFLAGS 哈希；所有 `path` 不含裸 `target` 或 `sep-core/target` 整目录。
   - `sep clean --cache --check --strict` 在含 junction 候选的 fixture 上退出码非 0。
2. 预期命中数：首次在干净基线实跑，11 类表（本地报告类别 12–13 项，含 legacy 子类）100% 列出；干净快照中不存在的缓存目录 `not-present` 条目占大多数，实际存在目录（如有 `.mimosa`）按真实数上报，报告类别数不得少于策略定义的本地类别总数。
3. 幂等证明：在无外部写入的 fixture 上连续两次执行 `sep clean --cache --go --include-state --include-script`（文件 mtime 固定为 40 天前），第一次后所有过期普通文件集合为空，第二次报告 `deleted` 为空且文件树字节级 diff 为空（`git status --ignored` 或目录快照对比一致）；部分失败用例中已成功删除的文件出现在 `deleted`/`deleted_items` 中且第二次只报告剩余失败项。
4. 一行回退：新增分类与 `--class` 为增量字段/参数，若回归，回退单次提交（如 `git revert <commit>`，仅改 `checks/clean/` 与策略 JSON）即恢复现行 `run_cache`；CI 缓存键变更回退只需把 `key` 前缀改回 `cargo-release-`（旧键仍在 GitHub 保留期内可命中，无需清缓存）。

---

### C.2 构建管理（依赖与编译产物）优化方案

#### 优化目标
- 依赖可追溯、登记准确：直接依赖 100% 入 workspace.dependencies 与 `DEPENDENCIES.md`，内容反映真实 feature/编译后端（如 aws-lc-rs 的 C/CMake 成本）；`cargo deny` 为唯一重复版本权威判据。
- 构建可复现、产物预算可执行：统一 release/dev profile 配置，CI `doc` 补 `--locked`；release 记录完整 `rustc -V`/`cargo -V`/host triple；二进制 ≤10 MB 预算要么恢复达标，要么经 bloat 分析和 ADR 正式调整（消除 15 MB 静默超支）。

#### 适用范围
根 `Cargo.toml`、`Cargo.lock`、`.cargo/config.toml`、`sep-core/Cargo.toml`、`deny.toml`、`DEPENDENCIES.md`、`sep-core/SUPPLY-CHAIN.md`、`release.yml`、`rust.yml`、`checks.yml`。

#### 分类清单与措施（按依赖与编译产物分层，预算/保留汇总见下表）
1. 依赖层（直接依赖 vs 传递依赖 vs dev 依赖 vs 构建脚本依赖）：
   - 把 `proptest` 收进 `[workspace.dependencies]`；成员 crate 一律 `.workspace = true`。
   - 修正 `DEPENDENCIES.md`：位置二选一并改齐 ADR-0110（建议保留根 `DEPENDENCIES.md`，出小 ADR 修正 ADR-0110 §1 路径，因为根位置与根 workspace 一致）；`ureq` 注明 `rustls` 默认 crypto 为 `aws-lc-rs`（含 `aws-lc-sys` C/CMake 编译开销与对 llvm-mingw C 工具链的依赖），如需纯 Rust/ring 体积或冷构优化可评估 `ureq` 的 rustls ring feature 组合，但必须过 ≥3 试金石和全量 parity 后再换，不盲目换。
   - `deny.toml` 保留 `multiple-versions = "deny"`（实测 cargo-deny 0.22.2/0.22.3 有效）；`skip` 注释补充 `Cargo.lock` 中 0.52.0 为非目标平台锁文件残留说明；规则判定器把“`cargo tree -d` 为空”改为 `cargo deny check bans` 绿（或 `cargo tree -d --edges normal,build` 为空/白名单），消除 dev 依赖误报。
   - Q8 审计辅助工具表：每个工具必须写确切版本（`cargo-deny =0.22.2` 或统一升 0.22.3 并本地同步升级）、用途、替代、试金石证据路径；未做试金石的工具标 `candidate` 且不得进 CI 门禁；把 Q8 条文正式补入 `rules/05/rust-engineering.md`（新小节 R3.7 或独立引用）消除 `AGENTS.md` 指向空缺的断链，并说明 `cargo-llvm-cov` 进 CI 硬门是 Q8 的显式 ADR/批准例外（回写任务书 §7.2 状态注记）。
2. 编译配置与产物层（profile、target 目录、release 附件、二进制体积）：
   - 根 `Cargo.toml` 补 `[profile.dev]`（例如 `debug = "line-tables-only"` 或 `debug = 1`、`incremental = true`——先本地冷构与测试试金石验证调试体验与编译耗时改善，若接受 `line-tables-only` 可大幅压缩 debug 占 target 95.7% 的体积问题）；保持 `[profile.release]` 现有 `lto/codegen-units/strip/panic=abort`，记录 `panic=abort` 下无 `catch_unwind` 依赖（已实测 grep 0 处）。
   - `.cargo/config.toml` 保持 `target-dir = "sep-core/target"`（实测落 `<root>/sep-core/target` 无歧义），在 `clean` 策略中同时把 `<root>/target` 纳入只读检测以防用户环境变量覆盖；Windows gnullvm 构建在 CI 显式断言 host/target triple。
   - `release.yml`：
     - 补 release note `host triple`（`rustc -vV` 提取）以及 `SOURCE_DATE_EPOCH`/`--remap-path-prefix`（净构 job 与 release 采用同一可复现配方，记录配方版本）；
     - 限制 `workflow_dispatch` 只在 `refs/tags/v*` 上构建发布或要求输入 tag 并校验 `git rev-parse` 对应，防分支名误发 release；
     - SBOM 沿用 Syft `v1.57.2` `spdx-json@3.0` + jq 校验 `3.0.1`（保留），在 `DEPENDENCIES.md` 与 `SUPPLY-CHAIN.md` 统一该版本与编码器写法；把 `rustc -V`、`cargo -V`、host triple 写入 SBOM 生成信息说明与 provenance 自定义参数（或用构建环境文件随 release 一并附 `BUILDINFO.txt` 并纳入 `SHA256SUMS` 与 attestation subject）。
   - `rust.yml`：所有 `cargo` 命令补 `--locked`（含 `cargo doc --no-deps --locked`）；coverage 上传 artifact 保留 14 天（已符合）；给 release binary 步骤加 `stat` 字节数测量，超预算写 `warnings`/summary 告警（不静默）。`state/sep` 运行器二进制位置建议在文档明确其构建方式与保护状态，避免清理策略误删本地常用二进制。
   - 清理 `SUPPLY-CHAIN.md` 标题“草案”、Python 门禁残句、`incident`→`incident_handling`、ureq 3.5.2 等旧状态；清理 `standards.json` S07 与 `ci-workflows.md:37` 的 CycloneDX 旧桩引用（`sbom.json` 文件本身作为历史档案保留，但加 README 注记标明历史版本，不直接改历史凭证字节——符合不改历史证据原则，只在索引层撤下）。

#### 分类预算与保留期汇总表（构建管理域，与 ADR-0111 新表 1 对齐）

| 对象层 | 路径/产物 | 预算口径 | 保留期与清理粒度 | 默认动作与保护 |
| ---- | ---- | ---- | ---- | ---- |
| 普通依赖与 workspace 依赖 | `Cargo.toml`、`sep-core/Cargo.toml`、`Cargo.lock` | 16 普通 + 1 dev 直接依赖 100% 集中登记；重复版本由 `cargo deny check bans` 判定 | 随 `Cargo.lock` 版本演进，升级独立提交 | 受控源文件永不删；升级须复跑 test/黄金/clippy/deny |
| dev／测试编译产物 | `sep-core/target/debug`（含 incremental） | 与 release 合并计入 target 总预算 4 GiB，debug 超限优先告警/清理 | debug/incremental 单文件 ≥7 天（`--include-target`） | `--include-target` 显式放开；保留 release |
| release 编译产物与二进制 | `sep-core/target/release` 与发布二进制 | target 总预算 4 GiB 告警；release 二进制 ≤10 MB（未达标前必须 bloat 分析或 ADR 调预算） | 默认永久保留 release；aux（`llvm-cov-target`/`flycheck0`/`doc`/`tmp`）14 天 | release 默认不删；`--include-release` 显式放开 |
| CI 构建缓存与产物 | `~/.cargo/registry`、`~/.cargo/git`（CI 侧）与上传 artifact | CI 缓存 ≤5 GiB（只告警）；artifact 按 `retention-days` | registry 缓存键控；`rust.yml`/coverage artifact 14 天，`checks.yml` `sep-bin` 由 7 天统一到 ADR 声明值 | 不缓存整仓 target，不缓存密钥，只缓存 registry（或经试金石证效的完整产物） |
| 发布附件与 SBOM | SPDX 3.0.1 `sbom` JSON、`BUILDINFO.txt`、provenance、`SHA256SUMS` | 每个 tag release 各 1 套，`SHA256SUMS` 100% 覆盖二进制、SBOM 与 BUILDINFO | 随 GitHub Release 长期保留 | tag ref 门禁保护，禁止分支名误发 release |

#### 五层保护模型（构建管理域）

1. 层 1（来源与准入保护）：所有 crate 与第三方 action 受 `deny.toml`（`unknown-registry`/`unknown-git`/`wildcards` deny、`cargo deny` 硬门）和 R7 SHA 钉版约束；新工具与换 crypto 后端（如 `ureq` 由 aws-lc 改 ring）必须过 ≥3 试金石，未过试金石的工具不得入门禁。
2. 层 2（锁文件与配置指纹保护）：所有 CI cargo 命令强制 `--locked`（补齐 `cargo doc`），缓存键绑定 `Cargo.lock` 与 `.cargo/config.toml`／`RUSTFLAGS` 哈希，`restore-keys` 不跨工具链或跨 lock 误恢复编译中间目录，防配置漂移污染。
3. 层 3（事实源与 `Cargo.lock` 写保护）：构建与清理脚本不得覆写受控 `Cargo.lock`、manifest 或基线文件；构建辅助临时目录仅使用 `CARGO_TARGET_DIR` 指定目录或系统临时目录，绝不向仓内受控源目录散落 `.tmp`。
4. 层 4（产物预算与发布保护）：release 二进制预算测量进入 CI summary 与告警；`release.yml` 仅在 `refs/tags/v*` 上执行发布（或校验显式输入 tag 与 `git rev-parse` 一致），并执行 semver／祖先校验，防止从分支名误建 tag/Release。
5. 层 5（可复现与供应链证据保护）：净构与 release 统一 `/Brepro`、`--remap-path-prefix`、`SOURCE_DATE_EPOCH` 配方，记录完整 `rustc -V`／`cargo -V`／host triple，SBOM（SPDX 3.0.1）＋SLSA provenance＋`BUILDINFO.txt` 一并纳入 attestation 与 `SHA256SUMS` 校验；`standards.json` S07 索引撤下 CycloneDX 旧桩（历史证据文件本身不改字节，只加历史归档注记）。

#### 命令接口向后兼容方案
- 不改变 `sep` 任何构建/依赖相关命令行；只改 Cargo workspace 配置、CI workflow、文档。`[profile.dev]` 改动只影响本地 debug 编译速度/二进制调试符号，不影响 `sep` 子命令参数与 JSON envelope。
- 若新增构建产物检查门（如二进制体积门），先作为报告告警跑一周，再经 ADR 决定是否入 `jobs()/gates()`，避免重蹈 ADR-0135“CI 有本机无”或突然加红。

#### 验收标准（四件套）
1. 机检谓词：
   - `cargo metadata --locked --no-deps`：所有 `[dependencies]` 的 `req` 与 `[workspace.dependencies]` 匹配，`rust-version` 字段不存在，`profile` 含 `release` 与 `dev`；DEPENDENCIES.md 表内 crate 集合与 manifest 直接依赖（含 dev）集合差集为 ∅。
   - `cargo deny --config deny.toml check` 退出码 0；`cargo tree -d --edges normal,build` 无非白名单输出。
   - 解析 `release.yml` 文本/AST：release notes 步骤含 `rustc -V`、`cargo -V`、`host`（host triple）；所有 `cargo build/test/doc/clippy` 命令行含 `--locked`；二进制体积报告步骤存在。
2. 预期命中数：DEPENDENCIES.md 直接依赖覆盖 **17/17**（16 普通 + 1 dev，若未来增删按新 manifest 动态计算）；cargo-deny 负向演练（临时删一个 skip）预期命中 1 个失败检查 `bans FAILED`（本次已实测 1 命中）。
3. 幂等证明：配置与文档修改不改变 `sep` 运行时状态；两次相同 `cargo metadata --locked --offline --no-deps` 输出字节一致；同 `rustc`、同路径策略下两次净构 SHA-256 一致（沿用 netbuild 双目录法）。
4. 一行回退：`git revert <构建配置提交>` 即可把 `[profile.dev]`、依赖表与 CI `--locked`/告警步骤一次撤回（`Cargo.lock` 若因 proptest 上移未变版本则 diff 为空，进一步降低回退成本）。

---

### C.3 垃圾清理优化方案（T067 安全与治理重做）

#### 优化目标
- 安全底线：任何模式下（无论 `--cache` 与否、无论 `--strict` 与否），`sep clean` 都不可能删除仓外路径、符号链接/junction 指向的目标、保护目录（含 `.secrets/`、`.env`、`en/`、`html/`、`zh/`、`baseline/`）内的任何内容，以及任何被 git 跟踪的文件。
- 诚实报告：R6.3 字段逐名齐全；失败逐项报告且不中止其余候选；`deleted`/`deleted_items` 准确反映真实已删对象；默认干跑与 `--go` 显式、`--go` 幂等。
- 消除双源与死分类：`check junk` 与 `clean` 共用策略；死缓存分类显式标 legacy 或移除，新增真实缓存类别覆盖。

#### 适用范围
`sep-core/src/checks/clean.rs`（重构为清理子模块）、`cli/mod.rs`（Clean 参数定义）、`cli/ops.rs`（参数透传）、`checks/junk.rs`（共享策略常量/函数）、`rules/layout.json` 与清理策略单一源、`results/cleanup-policy.md`、`rules/05/rust-engineering.md` R6.1–R6.3 与 ADR-0111 修订。

#### 分类清单与预算/保留期索引

垃圾清理直接消费 C.1 修订后分类新表 1 的全部类别、预算、保留期与七要素，并额外约束非 cache 模式的普通垃圾项（`.tmp`、`.bak`、`.log`、已登记的 `__pycache__` 等）：仅删除策略注册表中 `clean_action` 明确允许的类别；任何未在策略/`layout.json` 注册的根目录或文件类别一律只报告 `unregistered`／`unregistered-kind`，绝不静默删除（含 `.screenshots`，除非经 ADR 显式归类并显式 `--class` 指定）。预算与保留期数值只从封闭 `CacheClass` 对应的策略常量表读取，禁止字符串通配兜底。

#### 保护模型（纵深防御五层，全部机检）
1. 层 1（路径语法）：所有候选路径必须相对 `root` 且不含 `..`；`root_canon = fs::canonicalize(root)` 必须在进程入口解析成功。
2. 层 2（链接与 reparse 阻断）：统一递归遍历器只使用 `fs::symlink_metadata`（**严禁在遍历判断中用 `Path::is_dir()`/`Path::is_file()`**）。凡 `meta.file_type().is_symlink()` 一律不递归、不作为删除目标内部路径展开；额外在 Windows 上通过 `MetadataExt::file_attributes()` 检测 `FILE_ATTRIBUTE_REPARSE_POINT`（`0x400`）兜底所有 reparse 类型（不仅 symlink，也防特殊 mount point 标签差异）。遇链接条目本身：默认只在报告中以 `eligible:false, reason:"symlink"` 列出，**永不删除链接本体以外的任何东西**；删除链接本体（仅 `remove_file`/`remove_dir` 非递归）也仅在显式 `--include-symlinks` 时允许（首期可不提供此 flag，一律不删链接最稳）。
3. 层 3（canonical 归属校验）：对每个目录进入前与每个文件删除前计算 `canonicalize`，必须满足 `canon.starts_with(&root_canon)`，且 canonical 后的相对路径不落在 `PROTECTED_CANON`（由 `PROTECTED_PATHS` canonicalize 生成，包含 `.secrets`、`.env`、`en`、`html`、`zh`、`baseline`）之下。`under()` 字符串前缀检查仍保留作为快速预检，但不能替代 canonical 检查（封死 junction 别名绕过 `PROTECTED_PATHS`）。
4. 层 4（git 跟踪与保护清单）：所有删除路径统一经过 `tracked_set(root)`（`git ls-files`）——若目标文件在 tracked 集中，或非 cache 目录目标包含 tracked 文件，一律跳过并在 `skipped` 报告 `reason:"tracked"`。`run_cache` 也必须执行此检查。保护清单补全 `.secrets` 与 `.env`（修掉 `clean.rs:23` `PROTECTED_PATHS` 缺这两个项的问题）。未在策略注册的根级目录（对照 `layout.json`）只报告 `unregistered`，绝不静默删（含 `.screenshots`，除非 ADR 明确归类）。
5. 层 5（删除原语与 TOCTOU 收口）：`safe_remove_file` 在删除前再次 `symlink_metadata` 确认非 symlink 且 `canonicalize` 仍在 root 内；`safe_remove_dir_all` 仅用于已验证无内部链接泄漏的目录（或逐文件自底向上安全删除，不使用会跟目录句柄黑盒的整树删，优先逐文件删并记录每项结果——顺带解决部分失败漏报）。删除前不需要预删报告单独发一条命令：同一进程先构造完整计划、输出（干跑时打印计划）、`--go` 时在内存计划上逐项执行并输出同一计划＋执行结果，保证“删除前先出报告”。

#### 保留期与预算执行规则
- 两类过期判定分离：`mtime-expiry`（state 30 天、script 7 天、mimosa 7 天等按单文件 mtime）与 `immediate-when-opted-in`（release 构建辅助或显式要求立即清理的目录，必须显式 flag，不因目录里有新文件而永久锁死）。删除 `target` 时绝不以“目录内最新文件 <7 天”为由把 `--include-target` 变成空操作；改为 `--include-target` 默认只清 `debug`/`incremental`/aux 的过期文件（或 ADR 明确：加 `--include-target` 即授权清 debug 全部，但仍保留 release），无论选哪种都在 `--help` 写清真实语义。
- 超预算（`bytes > budget`）：写 `data.over_budget=true`、对应 `over_budget_targets`，并向 `Envelope.warnings` push 一条 `W_CACHE_BUDGET`（含 path、bytes、budget），退出码保持 0，绝不自动删除非 eligible 项。

#### 命令接口向后兼容方案（汇总）
- 保留现有 11 个 flag 名称与默认干跑语义；补透传 `--check`/`--strict` 到 cache 模式。
- 新增 `--class <id>` 增量选项；为兼容任务书/ADR 文案，提供 `--state`、`--script`、`--artifacts` 作为 `--include-state`、`--include-script`、`--include-site` 的 clap `visible_alias`（注意 clap `visible_alias` 在 `args_conflicts_with_subcommands` 或多 flag 组合下无冲突，实测 `Cli::try_parse_from` 单测覆盖三种写法解析到同一 bool 字段）。如果团队不愿加 alias，则走 ADR 把任务书 §6.1 示例改写为 `--cache --include-state`，二选一，绝不让文档命令继续不可执行。
- JSON `budget`/`retention` 与旧 `budget_bytes`/`retention_days` 并存过渡（`CacheReport` 提供双写字段），golden `clean_check` 只涉及非 cache `run` 结构（补 8 字段需同步更新 golden 预期值并走 golden 重录审批流程，附逐字段 diff 证据）；非 cache `Target` 新增字段对 serde 消费者向后兼容（新增键不破坏旧键读取），但仍按仓库纪律更新 golden 基线。

#### 验收标准（四件套，含负向安全演练）
1. 机检谓词（全部在临时 fixture 树上机检）：
   - **junction 逃逸红→绿**：fixture 内含 `workspace-link` junction 指向仓外目录（内放 `a.tmp`、`sub/b.log`），运行 `sep clean --check --strict` 与 `sep clean --go`：前者必须退出非 0 或 dry 报告 `symlink` 且 `eligible` 不指向链接内部；后者执行后断言 `outside/a.tmp` 与 `outside/sub/b.log` **SHA-256 与 mtime 完全不变**。再加 `junc-base` junction 指向 `baseline/`：运行非 cache `clean --go` 后 `baseline/` 下所有文件（含未跟踪 `.tmp`）0 丢失。
   - **保护清单完整**：对 `.secrets`、`.env`、`en`、`html`、`zh`、`baseline` 逐一构造同名或别名 junction，任何模式 `clean --go` 后受保护文件 0 删除。
   - **target 开关一致性**：无 `--include-target` 时任何 `sep clean` 组合（带不带 `--cache`）都不删除 `sep-core/target` 中任何文件（PoC2 反例归零）；带 `--include-target` 时按 ADR 新策略能清掉指定 debug 过期文件且默认不动 `release/sep`（或按新 ADR 明示规则，断言与文档逐字一致）。
   - **R6.3 字段谓词**：`run_cache` 每个 target 反序列化后 `budget`、`over_budget`、`retention`、`eligible`、`reason` 非空，`files`/`bytes` 为非负整数；部分失败 fixture（用 Win32 `CreateFileW` 无 `FILE_SHARE_DELETE` 锁定中间文件 b）执行后：exit_code=1、`failures` 长度 ≥1 且指向 b、`deleted_items` 精确包含 a 不包含 b/c（或包含 a 及重试后成功的项，绝不出现已删 a 漏报），未尝试/未删的 c 明确列入 `failures` 或 `remaining`（修复 `?` 早退后 c 也应已被尝试删除）。
2. 预期命中数：
   - 首次负向安全演练预期 **4/4** 拦截（PoC1 仓外 junction 文件、PoC2a 无开关删 target、PoC2b junction 删 baseline 未跟踪件、非 cache symlink 目录链接）全部从“实测删除”变为“实测 0 删除”，保护件文件哈希保持率 100%。
   - 部分失败演练预期恰好 **1 条 failure**（锁定文件 b）且 **`deleted` 计数与实际消失文件数严格相等（1 个，即 a）**，`c_after.log` 被删除（修复早退后预期 c 不再残留）。
   - `clean.rs` 现有 15 个单测＋新增至少 6 个安全/部分失败/flag 透传/junction 单测全绿（新增测试不依赖管理员权限，`mklink /J` 已实测可建；若某环境 junction 创建失败，测试应显式报 skip 原因而非静默 pass）。
3. 幂等证明：对同一 fixture 连续运行两次完全相同的 `sep clean ... --go`，第二次 `deleted`/`deleted_items` 为空数组、`failures` 在无外部锁变化时为空（若文件锁仍持有，则第二次只报同一未删文件，不重复声称删除新项）、文件系统快照（路径＋SHA-256 清单）与第一次结束后 diff 为空。
4. 一行回退：清理安全修复作为独立单一提交落地（不混入格式重排或无关重构），回退命令 `git revert <clean-safety-commit>`；若只想临时停用 cache 清理新策略而保留旧接口，可通过策略 feature 常量或回退提交还原。涉及规则条文同步时，文档回退与代码回退放同一提交范围（或分别给出两个相邻 revert 哈希并写明顺序：先 revert 规则登记再 revert 代码）。

## 六、本轮实施落地映射

本轮整改采用“主代理统一裁决规则与规格＋三条隔离工作树分支并行实施”的方式推进。以下分支在受控仓库的 `impl-wt/` 隔离工作树中创建（检查时分支均已从基线 `1258da7a` 检出，不在原工作区并发 WIP 上改动），**处置状态统一为：隔离分支实施中，合并后回填提交 SHA**。凡涉及 `rules/05/rust-engineering.md`、ADR-0110/0111、`standards.json` adopted 条目语义变更的内容，须随 ADR-0146 批准口径落地，不在代码分支中单方面改写规则。

| 工作包 | 分支／位置 | 涉及文件 | 落地内容 | 对应问题编号 | 处置状态 |
| --- | --- | --- | --- | --- | --- |
| SEP-WP1：清理器与原子写安全 | `wp/sep1-clean-atomic`（隔离工作树 `impl-wt/sep1-clean-atomic`，基点 `1258da7a`） | `sep-core/src/checks/clean.rs`、`sep-core/src/cli/ops.rs`、`sep-core/src/atomic_file.rs`（抽出的公共原子写模块）、`sep-core/src/termbase/tbx.rs`、`sep-core/src/checks/terms.rs`（及调用方与单测） | ① `clean.rs`/`ops.rs`：统一非 cache 与 cache 安全遍历（`symlink_metadata`＋reparse 检测＋canonical 前缀＋tracked 过滤），`target` 移出普通 junk、保留 release 且按子树清，补齐 `.secrets`/`.env` 到保护清单与 `budget`/`retention` JSON 字段、`deleted_items`/`failures` 逐项报告，透传 `--check`/`--strict`，超预算写 `W_CACHE_BUDGET` warnings；② `atomic_file.rs`/`tbx.rs`：把 `tbx.rs:703` 已有的 pid+seq 原子写模式沉淀为公共 `write_atomic`，临时名含 pid+`AtomicU64` 序号、rename 失败只重试 rename 绝不先删正本；③ `terms.rs`：`check`/`check terms` 默认只读，不再默认覆写 8 个 tracked 报告（显式 `--emit-reports`/`--out` 才写） | GOV-01/02/03/07/09/10（SEP-001/002/003/007/051/052）；SEP-022/023/024（FS-01/02/03），部分涉 GOV-16/17 策略接口 | 隔离分支实施中，合并后回填提交 SHA |
| SEP-WP2：门禁、CI 缓存/周净构、release 与 format | `wp/sep2-gates-ci`（隔离工作树 `impl-wt/sep2-gates-ci`，基点 `1258da7a`） | `.github/workflows/{rust.yml,checks.yml,release.yml,format.yml,catalog-drift.yml,en-roundtrip.yml}`（及新增 `netbuild-weekly.yml`）、`sep-core/src/checks/{all,terms,images,junk,standards,...}.rs` 门禁修复相关文件 | ① 缓存键纳入完整 `rustc -V`+host triple+profile+`Cargo.lock`+`RUSTFLAGS`/`.cargo/config.toml` 哈希，收敛为 registry 缓存或按 profile 分离，摘要步骤移到构建后，为每日构建 job 补 registry 缓存；② 新增 `netbuild-weekly.yml`（cron＋dispatch、全新 `CARGO_TARGET_DIR`、不恢复 `actions/cache` 跑全门与两次净构 SHA 比对、release 二进制体积测量告警）；③ `release.yml` 限制 tag ref 防分支名误发、release note 补 host triple；④ `format.yml` 排除 `tools/golden/fixtures`、`baseline/en-patches`、`baseline/en-errata`、`translations/pt` 与 `zh/mu-lu-s.md` 并同步路径断言、`xargs` NUL 传参、`lint-en` 非空断言；⑤ CI `cargo doc` 补 `--locked` 与门禁参数/只读一致性修复 | GOV-04/05/06（SEP-004/005/006），GOV-13/14/19 门禁与 workflow 部分（SEP-026/055/059），SEP-027（CI-03）、SEP-006、CI-05 等 | 隔离分支实施中，合并后回填提交 SHA |
| SEP-WP3：文档、依赖登记与 REUSE 许可一致性 | `wp/sep3-docs-reuse`（隔离工作树 `impl-wt/sep3-docs-reuse`，基点 `1258da7a`） | `DEPENDENCIES.md`、`sep-core/SUPPLY-CHAIN.md`、`README.md`、`CITATION.cff`、`REUSE.toml`、`AGENTS.md`、`CONTRIBUTING.md`、`rules/05/{ci-workflows.md,tools.md}`、`specs/070` 任务注记、`CHANGELOG.md`、`.gitignore` 等 | ① `DEPENDENCIES.md` 更正 `ureq` 为 rustls+`aws-lc-rs`/`aws-lc-sys` C/CMake 成本、补 tokio features 与 Q8 工具版本/试金石状态、统一 Syft v1.57.2；② `SUPPLY-CHAIN.md` 去“草案”标题与 Python 门禁残句、改 `incident_handling` 键名与 ureq 3.6.0、同步首跑证据；③ S07 与 `ci-workflows.md` 索引撤下 CycloneDX 旧桩与 Python/Bun/VitePress 退役残留（历史 `sbom.json` 字节不改，只加历史注记），C83 状态矛盾改准确表述并登记证据路径；④ `REUSE.toml` 纠正 `translations/**` 被误标为 BSD-2-Clause 的归属，统一 README/CITATION/LICENSE 对代码（BSD-2-Clause）与正文译文（CC BY-NC-SA 4.0）的许可范围表述并跑 REUSE lint；⑤ 门数改“以 `--list-gates` 为准”（当前 31），清理 070 任务旧“余…”注记与 `.gitignore` 退役规则 | GOV-13/14/19/20 文档面（SEP-026/055/059/050），SEP-029（DG-03）、SEP-030（DG-05）等 | 隔离分支实施中，合并后回填提交 SHA |
| 主代理：治理裁决 ADR | 主代理受控整合分支（`rules/adr/`，紧接现有 ADR-0145 之后） | `rules/adr/0146-缓存构建清理治理与原子写安全.md`（新增） | 以 ADR 形式裁决冲突条文：确立缓存/清理分类与预算/保留唯一机器事实源（`clean-policy.json` 或 `layout.json` 扩展）并给 ADR-0111 正式编号“表 1”；修订 R5/R6 过时项（Python/VitePress 死类、R6.3 字段双写过渡、超预算只告警写 warnings）；修订 R2.5 `where link` 判定器为 host gnullvm＋linker 路径校验及工具链白名单口径；规定原子写 `pid+seq` 临时名与禁先删正本、`sep check` 默认只读原则；明确 `DEPENDENCIES.md` 根位置与 ADR-0110 路径差异、R7.1 action 分类补充与 Q8 试金石条款落位 | R10.4／GOV-11/17 等全部“规则本身不合理/自相矛盾”裁决项；为 WP1–WP3 中涉规则条文变更提供合法依据 | 隔离分支实施中，合并后回填提交 SHA（ADR 状态以批准合并为准） |
| 主代理：综合审计整改规格 | 主代理受控整合分支（`specs/`，紧接现有 `088` 之后） | `specs/089-comprehensive-audit-and-remediation/`（含 `spec.md`、`tasks.md`、`plan.md` 等） | 登记本轮综合审计范围（SEP-CN 内核/门禁/工程治理、主题、壳仓、Thorndike、既往审计与平台治理）、64 条 SEP-CN 统一台账与各仓问题映射、WP1–WP3 任务拆解、验收四件套与合并顺序（先 WP1 安全与原子写、再 WP2 门禁/CI、后 WP3 文档/REUSE，冲突文件按接口协调）；合并后将各分支提交 SHA、CI run URL 与线上验证结果回填至台账与 implementation-log | 全册跟踪入口；解决旧账本 070/073 状态滞后与多处台账口径漂移 | 隔离分支实施中，合并后回填提交 SHA |
