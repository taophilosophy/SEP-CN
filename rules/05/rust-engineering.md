# Rust 工程治理（070 W6）

- 状态：accepted（2026-12-03）
- 上位：宪法、`rules/`、ADR-0102（全量 Rust）、0104／0111（缓存与产物）、0107（CI 全 Rust）、0108–0111、0146（清理与原子写治理）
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
**R2.3** 可复现口径应限定为同一 `rustc` 版本内两次净构字节一致；跨版本不承诺。Windows LLVM 原生（gnullvm）应使用 `-Wl,/Brepro` 去掉 PE 头时间戳；构建宜使用路径剥离与 `SOURCE_DATE_EPOCH`。落地约定（ADR-0161／SEP-054）：release profile 启用 `trim-paths = "all"`（Cargo 稳定特性，剥离工作区与依赖嵌入路径，替代硬编码绝对路径的 remap）；`.cargo/config.toml` `[env]` 默认 `SOURCE_DATE_EPOCH`（`force=false` 可覆盖）传给 rustc 与 C build script；`--remap-path-prefix` 显式设在 Linux 净构／发布工作流 `RUSTFLAGS`（Windows 不覆写 `RUSTFLAGS` 以免丢失 `/Brepro`）。
**R2.4** stable 升级导致构建失败时，应按“工具链漂移”事件登记：升级前后 `rustc -V`、失败命令、最小复现、处置；不应静默回退。事件存续期间可按登记临时安装一个回退工具链，事件关闭（修复并升级）后应卸载，不留常驻旧版。
**R2.5** Windows 构建一律使用 **LLVM 原生工具链**：目标 `x86_64-pc-windows-gnullvm`，rustup host `stable-x86_64-pc-windows-gnullvm`，链接器与 C／C++ 编译器用 llvm-mingw 的 `x86_64-w64-mingw32-clang`（clang 驱动 + lld）。**不应使用 MSVC 工具链**（不装／不依赖 MSVC BuildTools，不用 `x86_64-pc-windows-msvc` 目标）；**不应引入 GNU 工具**（不装 gcc／binutils／MSYS2；llvm-mingw 的 gcc／ar 等名字是 LLVM 工具别名）。本机 rustup 默认 host 应为 `x86_64-pc-windows-gnullvm`；除 R2.4 登记存续期的回退工具链外，仅保留滚动 `stable` 工具链（旧版与 msvc 工具链应卸载）；`llvm-mingw\bin` 应在 PATH 中。
**R2.6** `.cargo/config.toml` 应固定 `[target.x86_64-pc-windows-gnullvm]` 的 `linker = "x86_64-w64-mingw32-clang"` 与 `-C link-arg=-Wl,/Brepro`，并在 `[env]` 固定 `CC_x86_64_pc_windows_gnullvm`／`CXX_...`／`AR_...`；`deny.toml` 的 targets 应列 `x86_64-pc-windows-gnullvm` 而非 msvc；CI 的 Windows 腿应先 `rustup set default-host x86_64-pc-windows-gnullvm` 再安装 stable，并安装钉版（含 SHA-256）的 llvm-mingw。目标防漂移（ADR-0161／SEP-054）：共享 `.cargo/config.toml` 不写死 `build.target`（跨 OS 会迫使 Linux 交叉编译 Windows 且移动产物目录），改由 CI 各腿 `rustc -vV` host 硬断言＋测试期 `target_abi="llvm"`／非 msvc 断言兜底。本铁律经 ADR-0134 立，违反即红。
- owner：§2；判定器：`rustc -V`（宿主三元组）、两次净构 SHA-256、`results/t065-reproducibility.md`、`rustup show`、`where cl` 为空、链接器解析到 `x86_64-w64-mingw32-clang`（`where link` 必命中 Git coreutils 的 `link.exe`，不作判定依据，见 ADR-0146 背景核查）、`.cargo/config.toml` 与 `deny.toml` 的 gnullvm 配置；偏离出口：漂移事件记录或 ADR。

## 3 依赖与供应链

**R3.1** 直接依赖应逐项登记在 `sep-core/DEPENDENCIES.md`（ADR-0110 落点，ADR-0161 自根迁入）：用途、许可证、替代方案、体积／编译影响；新增依赖同提交更新。
**R3.2** `cargo deny --locked check` 应为硬门（`--locked` 在 `check` 前，cargo-deny 0.22.x 实测语法）；`multiple-versions` 应为 `deny`（例外须白名单与理由）；`wildcards`、`unknown-registry`、`unknown-git` 应为 `deny`。重复版本判据统一以 `cargo deny --locked check bans` 为准，**禁止**以裸 `cargo tree -d` 非空作判据（dev 依赖传递重复使其恒非空）；`cargo tree -d --edges normal,build` 仅作人工查看辅助（ADR-0161／SEP-055）。CI 与本机 `cargo-deny` 版本应一致（当前 `0.22.3`），升级同提交。
**R3.3** `Cargo.lock` 应入库；CI 应一律 `--locked`；锁文件升级应独立提交，并复跑测试、黄金、clippy、deny。
**R3.4** release 应生成 SPDX 3.0.1 SBOM、GitHub attestation provenance 与 SHA-256 checksums；不应使用 CycloneDX 或 cosign。
**R3.5** 不应声称 SPDX 3.0.x 已获 ISO 编号；ISO/IEC 5962:2021 对应 SPDX 2.2.1，Ed.2（SPDX 3.0）发布后另评。
**R3.6** CI 覆盖率工具应钉版：`cargo-llvm-cov=0.9.4`（与 `specs/080` 实测一致；替代 `cargo-tarpaulin`）；升级须单独提交并回归 coverage job 的 80% 行覆盖硬门。
- owner：§3；判定器：`cargo deny --locked check`（重复版本以 `bans` 子检查为硬判据，见 R3.2）、release 附件、`rules/standards.json` C68／C69；`cargo tree -d` 不作字面判据（ADR-0161）；偏离出口：ADR。

## 4 构建与测试门

**R4.1** CI 应跑 `cargo fmt --all -- --check`、`cargo build --release --locked`、`cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo doc --no-deps --locked`（`RUSTDOCFLAGS=-D warnings`）。
**R4.2** `unsafe` 应一律禁止；crate 级 `#![forbid(unsafe_code)]`、`[workspace.lints.rust] unsafe_code = "forbid"` 与 CI 的 `-D unsafe_code` 应同时存在。
**R4.3** 行为变更应先有黄金／差分／性质测试；`sep golden --all` 应全绿（活档全过，退役逐项登记 `retire_reason`），自 2026-12-27 起并入门禁 `sep check golden`（门禁项与顺序以 `--list-gates` 实时输出为准，不在条文写死序号，ADR-0135）；回放只读隔离，不得经回放命令写入工作树；新增根级目录或迁移冻结面时，应逐个核对检查器的遍历排除表。
**R4.4** release 二进制预算 ≤10 MB（10 MiB＝10,485,760 字节）；超出应以 `cargo bloat` 报告并给出裁剪方案，不应静默放宽预算（超标过渡期内 CI 先输出实测字节与告警报告并跟踪裁剪，未达标或未立 ADR 前不伪造达标结论，ADR-0146／0147）。当前过渡态：`rust.yml` 已增体积报告并在超标时输出 `::warning::`（不阻断），裁剪或调预算的裁定待落（见 `specs/090` 台账）。
- owner：§4；判定器：Rust CI、`sep golden --all`、`results/t065-bloat.md`；偏离出口：ADR。

## 5 缓存

**R5.1** 缓存应按 ADR-0111 表 1 分类；每类应有路径、所有者、默认动作、预算、保留期、保护级、失效条件。
**R5.2** CI 缓存只缓存 cargo registry（`~/.cargo/registry/index|cache`、`~/.cargo/git/db`），不应缓存 `target` 子目录或整仓 `target`（ADR-0147）；缓存键应含 OS＋`rustc -V`（版本＋host triple）＋`Cargo.lock` 哈希＋`Cargo.toml`／`sep-core/Cargo.toml`／`.cargo/config.toml` 指纹（覆盖 `RUSTFLAGS`／linker／CC）；`restore-keys` 不应跨工具链误命中。
**R5.3** 应每周做一次净构复验（在 CI `schedule` 作业中不恢复缓存全新构建并跑测试，登记于 `rules/05/ci-workflows.md`）；连续 4 周无“缓存假绿”才可宣称稳定。机检由 `sep check netbuild` 承担（ADR-0161／SEP-004）：按 UTC 周一分周、每周取最新完成 run 计算连续绿周，`failing`／`stale` 即非零，累积期报告模式告警而 `--strict` 认证模式须 `stable_4w=true`；不得仅凭主观判断或不足 4 周运行宣称稳定。
**R5.4** 超预算应只告警并写报告（`over_budget: true`，`data.warnings` 与 `envelope.warnings` 均非空，告警码 `W_CACHE_OVER_BUDGET`）；不应自动删除；`--go` 应显式。仓外缓存（如 `~/.cargo/registry`）只在报告 `outside[]` 中测量并告警（`W_CACHE_OUTSIDE_OVER_BUDGET`），不纳入删除。
- owner：§5；判定器：`sep clean --cache --json`、CI job summary、`results/cache-policy.md`；偏离出口：ADR-0111／ADR-0146。

## 6 清理

**R6.1** 清理／垃圾类别、预算（MiB）、保留期、保护名单与垃圾后缀的唯一机器事实源是 `rules/clean-policy.json`（ADR-0147）；`sep clean` 与 `sep check junk` 共用之，不应在代码或文档另立第二份常量表。`sep clean`（含 `--cache`）默认干跑，显式 `--go` 才删除；覆盖构建产物、测试与运行报告、会话草稿、本地工具与站点缓存、术语提取与站点缓存；已退役的 Python／VitePress 缓存仅作兼容探测（不存在不报错、不占预算告警名额）。仓外缓存（如 Cargo registry）只报告大小与状态，不纳入自动删除。构建目录 `target` 仅在显式 `--include-target` 时纳入，且始终保留 `release/` 下可执行二进制（只清 debug／incremental／llvm-cov-target；`--force` 可无视保留期立即清理这三子树，仍不触碰 release）；超预算只告警（`W_CACHE_OVER_BUDGET`），不改退出码，`--cache --check/--strict` 仅因待清理项（eligible）失败。
**R6.2** `.secrets/`、`.env`、`en/`、`zh/`、`baseline/`、`rules/`、`tasks/` 及布局中存在的 `html/` 应受保护（存在的受保护目录禁止删除；仓库布局本就不存在的目录不报“保护件缺失”假红）；保护判定按路径组件匹配，不做裸字符串前缀匹配；git 跟踪文件一律保护不删；符号链接与 Windows junction／reparse point 目录子树一律跳过不穿透（报告注明跳过原因），仓外路径与未登记目录拒绝删除；删除前校验父目录 `canonicalize` 在允许根内。
**R6.3** 删除前报告输出 path／files／bytes／budget／over_budget／retention／eligible／reason（JSON 同时输出历史兼容键 `budget_bytes`／`retention_days`，不删旧键）；cache 模式 `tracked_set`（git ls-files）失败即 `E_GIT`／exit 3，不得以空集继续（R6.2 保护不可失效）；逐项捕获删除结果并继续尝试后续项，`deleted` 只列实际已删除项、失败项进错误列表，有删除失败时返回非零退出码，不应静默跳过或首错早退漏报；`--cache` 模式下 `--check`／`--strict` 参数同样生效。
**R6.4** `check junk` 与 `sep clean --check --strict` 在干净合规仓库应双绿；根目录白名单变更应同提交更新 `rules/layout.json` 与 `rules/01` 表（`letter_dirs` 的字母规则属内容子目录规则，不得混入根白名单）。
**R6.5** 事实源、台账与清理状态写入统一经 `sep_core::atomic_file`：同目录 `create_new` 唯一临时名（pid＋原子计数＋时间戳）→ 写入并 `sync_all` → `fs::rename` 直接原子替换（禁止先删目标再 rename）→ 失败清理临时文件并返回错误；目标已是符号链接／reparse 时拒绝跟随写入；并发写同一目标不得产生混拼文件。
- owner：§6；判定器：`sep clean --cache --json`、`sep clean --check --strict`、`sep check junk`、`cargo test --locked -p sep-core clean`、`results/cleanup-policy.md`；偏离出口：ADR-0111／ADR-0146。

## 7 CI 第三方白名单

**R7.1** 白名单允许以下类别：格式（markdownlint-cli2／autocorrect／md-padding）、分析（lychee／CodeQL／Sonar／Scorecard）、PDF（weasyprint／mdconv）、工具安装器与运行时设置（taiki-e/install-action、dtolnay/rust-toolchain、oven-sh/setup-bun）、发布与 PR 自动化（peter-evans/create-pull-request、peter-evans/create-issue-from-file、tj-actions/changed-files、Auto-Assign 两件）、SBOM 与 provenance（anchore/sbom-action/download-syft、actions/attest-build-provenance）与平台标准 action（actions/checkout、actions/cache、actions/upload-artifact、actions/download-artifact、github/codeql-action〔init／analyze／upload-sarif〕）。每项应在 `rules/05/ci-workflows.md` 的“Action 白名单逐项理由与替代”表注明理由与替代方案（含 `setup-python` 的 PDF 豁免项）；全部应钉 40 位 SHA，工具安装器不应承载门禁判据。
**R7.2** 白名单外不应出现 `setup-python`、以 `python` 直接调用 `tools/` 下脚本或内联 Python；`create-pdf.yml` 按 2026-12-03 裁定豁免。
**R7.3** `Auto-Assign` 与 GitHub 平台 action 不占白名单名额，但不应承载门禁判据；`cargo-deny-action` 应改直跑 `cargo deny` 或显式钉版并说明。
**R7.4** 新增第三方 action 应钉 SHA；分析类只产报告，不阻断，除非另立 ADR。
- owner：§7；判定器：`rg 'setup-python|python\s+tools/|python3 -c' .github/workflows`、工作流 diff；偏离出口：ADR。

## 8 脚本分层

**R8.1** 脚本分四层：Tier A＝`rules/05/tools.md` 登记的非废弃长期工具；Tier B＝CI 直接调用脚本；Tier C＝`specs/**/bin` 一次性战役脚本；Tier D＝`script/` 本地草稿。
**R8.2** Tier A＋B 应全部由 `sep` 承担；Tier C 应分类留档，仍被文档调用者升 Tier B；Tier D 不应迁移，按清理策略处置。
**R8.3** 每件迁移应以 Python 为 oracle 做逐字节／逐字段 parity，过 ≥3 件试金石，补 Rust 单测，删 Python，更新 `rules/05/tools.md` 与 `tool-inventory.json`。
**R8.4** 目标态 `git ls-files 'tools/*.py'` 应为空；原 `unittest` 子进程门不应作为门禁（已随 ADR-0126 移除，代以 `sep check python-zero`）；禁止新增 Python 脚本——`tools/**/*.py` 出现即红、`specs/**/*.py` 必须 ⊆ 冻结清单、活跃文档不得出现 Python 调用（含 `python -c` 与 Windows `py` 启动器）；活跃面覆盖 `specs/<NNN>-*/` 根下 `spec.md`／`plan.md`／`tasks.md`，其中历史规格的既有命令按 `specs/090-comprehensive-audit-and-engineering/results/legacy-spec-python-docs.tsv` 冻结豁免（新规格不豁免）；脚本扫描取 `git ls-files --cached --others --exclude-standard`，未跟踪的 `tools/**/*.py` 同样即红；第三方参考副本 `rules/reference/**` 不改写、不属项目工具链，从活跃文档扫描面排除；冻结清单生成／校验由 Rust `sep audit py-manifest [--write]` 承担；`pyproject.toml`／`uv.lock`／`tools/__init__.py` 应退役（前二者已删）。
**R8.5** 同 R8.4 的口径扩展到 JS／MJS／CJS（089 SEP-062）：`tools/**/*.{js,mjs,cjs}` 出现即红；`specs/**/*.{js,mjs,cjs}` 必须 ⊆ 冻结清单 `specs/090-comprehensive-audit-and-engineering/results/js-history-manifest.tsv` 且内容 sha256 与清单一致（历史冻结、不改写）；活跃文档不得出现 `node … .js`／`bun run … .js` 调用（`bunx markdownlint-cli2` 等工具链调用不命中）。判定器并入 `sep check python-zero`（键名向后兼容；输出新增 `tools_js`／`specs_js_outside_frozen`／`js_sha_mismatch` 字段）；R7 白名单只管 CI action，不构成战役脚本语言许可。
- owner：§8；判定器：`git ls-files 'tools/*.py'`、`sep check python-zero`、`sep check --list-gates`、`results/tool-inventory.json`；偏离出口：ADR。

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
