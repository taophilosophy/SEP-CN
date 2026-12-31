# SEP-CN 审计分册（一）：全量问题台账

- 分册定位：SEP-CN 项目正式审计分册之一，合并去重 `sep-cn-core-gates`（49 条：KC／GT／FS／CI／DG／WIP／JS）与 `sep-cn-rust-governance`（GOV-01–20）两份审计报告的全部发现，是本次审计的唯一问题总台账；Rust 工程治理方案见分册二，既往审计重审见分册三。
- 审计对象：`taophilosophy/SEP-CN`，干净基线 commit `1258da7a7588a8733b87ceef90fb2ec1a669b5a6`（短 SHA `1258da7a`，分支 main）。未特别标 `WIP` 的位置行号均以该 commit 为准；标 `WIP` 者位于只读原工作区 `C:/Users/ykla/Documents/SEP-CN` 的未提交改动。
- 合并口径：仅做资料整理、压缩与去重，不新增未经来源支持的事实，不改写源报告结论；与主代理裁定冲突处以分册三“主代理已裁定纠错”为准并标“已纠错”。同一缺陷在两名子代理报告中重复出现时合并为一条，原编号并列保留。
- 严重度归一：源报告“致命”保留为致命；源“中到高”“高到中”并入本台账“高”；源“低到中”“中到较低”并入“中”，并在字段中标注原判定。
- 处置状态口径（正文逐条填写，简写仅用于表格并在 §0.3 定义）：`整改中`＝整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）；`后置-WIP`＝设计裁定/后置（WIP 文件仅记录不改）；`后置-ADR`＝设计裁定/后置（涉 ADR 修订需另批）；`后置-合规`＝设计裁定/后置（合规核对记录，无待改项）。
- 最终处置状态（2026-12-31 全量复核）：逐条复核结果与证据见 `specs/090-comprehensive-audit-and-engineering/results/recheck-addendum-2026-12-31.md` §2；本分册原始“处置状态”字段保留审计时点记录，不回写证据字节。

## 〇、口径与映射

### 0.1 汇总统计表

<!--STATS-->

### 0.2 原编号 → 统一编号映射（防漏项核对）

| 原前缀 | 映射（原编号→统一编号；括号内为合并说明） |
| --- | --- |
| KC | KC-01→SEP-037；KC-02→SEP-038；KC-03→SEP-039；KC-04→SEP-005（与 GOV-05 合并） |
| GT | GT-01→SEP-009；GT-02→SEP-010；GT-03→SEP-011；GT-04→SEP-012；GT-05→SEP-013；GT-06→SEP-014；GT-07→SEP-015；GT-08→SEP-016；GT-09→SEP-017；GT-10→SEP-018；GT-11→SEP-019；GT-12→SEP-040；GT-13→SEP-041；GT-14→SEP-042；GT-15→SEP-043；GT-16→SEP-020；GT-17→SEP-021；GT-18→SEP-044 |
| FS | FS-01→SEP-022；FS-02→SEP-023；FS-03→SEP-024；FS-04→SEP-025 |
| CI | CI-01→SEP-026（与 GOV-13 合并）；CI-02→SEP-045（与 GOV-18 合并）；CI-03→SEP-027；CI-04→SEP-006（与 GOV-06 合并）；CI-05→SEP-046；CI-06→SEP-047；CI-07→SEP-048 |
| DG | DG-01→SEP-028；DG-02→SEP-049；DG-03→SEP-029；DG-04→SEP-050（与 GOV-20 合并）；DG-05→SEP-030；DG-06→SEP-063 |
| WIP | WIP-01→SEP-031；WIP-02→SEP-032；WIP-03→SEP-033；WIP-04→SEP-060；WIP-05→SEP-034；WIP-06→SEP-061；WIP-07→SEP-064 |
| JS | JS-01→SEP-035；JS-02→SEP-036；JS-03→SEP-062 |
| GOV | GOV-01→SEP-001；GOV-02→SEP-002；GOV-03→SEP-003；GOV-04→SEP-004；GOV-05→SEP-005；GOV-06→SEP-006；GOV-07→SEP-007；GOV-08→SEP-008；GOV-09→SEP-051；GOV-10→SEP-052；GOV-11→SEP-053；GOV-12→SEP-054；GOV-13→SEP-026；GOV-14→SEP-055；GOV-15→SEP-056；GOV-16→SEP-057；GOV-17→SEP-058；GOV-18→SEP-045；GOV-19→SEP-059；GOV-20→SEP-050 |

核对：49＋20＝69 条原始发现，合并 5 组（KC-04+GOV-05、CI-04+GOV-06、CI-01+GOV-13、CI-02+GOV-18、DG-04+GOV-20）后为 64 条统一台账，映射覆盖全部 69 个原编号。

### 0.3 表格简写与证据口径

- 处置状态简写：`整改中`＝整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）；`后置-WIP`＝设计裁定/后置（WIP 文件仅记录不改）；`后置-ADR`＝设计裁定/后置（涉 ADR 修订需另批）；`后置-合规`＝设计裁定/后置（合规核对记录，无待改项）。
- 高／致命项保留独立字段块；中／低／信息项以紧凑表逐条一行列出，列序固定为：统一编号（原编号）｜严重度｜位置｜证据摘要｜影响范围｜修复建议｜处置状态。
- 来源实测均在临时目录或隔离假库进行，未修改受控仓库；外部 CI 服务（GitHub 远端运行、Syft、SonarCloud、CodeQL 远端）未在本次触发，相关判断在源报告中已标静态推断，本台账沿用“实测／静态确认”措辞。

## 一、致命（1 条）

### SEP-001（GOV-01）清理器非 cache 模式经 junction／目录符号链接越界删除仓外文件
- 严重度：致命｜主题：工程治理与清理｜基线：1258da7a
- 位置：`sep-core/src/checks/clean.rs:144-166`（`scan_children` 用 `path.is_dir()` 跟随链接）、`:569`（`collect`）、`:183-191`（`delete` 无 canonicalize）、`:168-181`（`protected_issues` 只查字符串前缀）
- 证据摘要：隔离假库 PoC1：仓内建 `workspace-link` junction 指向仓外 `outside/`（含 `a.tmp`、`sub/b.log`）；`sep clean --check --strict` 退出 0、`ok:true`、`issues:[]`；`sep clean --go` 退出 0，`outside/a.tmp` 与 `outside/sub/b.log` 被实际删除（`poc-results.json` poc1）。
- 影响范围：一个本地 junction 或目录 symlink 即可让日常 `sep clean --go`／`--check --strict` 越界删除仓外任意 `.tmp/.log/.bak` 等匹配后缀文件，门禁绿灯反成背书；违反 R6.2、ADR-0104 §1。
- 修复建议：统一安全遍历器，逐层 `symlink_metadata`，链接或 Windows reparse 属性一律跳过或仅报 `reason=symlink`；进入目录与删除文件前 `canonicalize` 并断言 `starts_with(root_canon)` 且不在保护前缀内；`delete` 前二次校验防 TOCTOU；`--strict` 遇链接候选非 0；补 junction 回归测试。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

## 二、高（35 条）

### SEP-002（GOV-02）非 cache `sep clean --go` 绕过 `--include-target` 删除 `target`，junction 别名可穿透 `baseline/` 等保护目录
- 严重度：高｜主题：工程治理与清理｜基线：1258da7a
- 位置：`clean.rs:24-31`、`115-128`（`JUNK_DIRS` 含 `target`）、`:582-606`（非 cache `run`）、`:23`（`PROTECTED_PATHS` 缺 `.secrets`/`.env`）
- 证据摘要：PoC2：无 `--include-target` 跑 `sep clean --go` 直接删除 `sep-core/target`（含 `release/sep.exe`）；`junc-base` junction 指向库内 `baseline/` 时 `clean --check --strict` 仍 `ok:true`，`--go` 实际删掉 `baseline/scratch.tmp`（`under` 只认 `baseline/...` 前缀，被别名绕过）。
- 影响范围：`--include-target` 保护形同虚设；`baseline/`、`en/`、`html/`、`zh/` 的保护可被目录别名穿透；073-A4.4“保护件 0 误删”勾选口径被证伪（单测只测路径原名）。
- 修复建议：非 cache `run` 与 `run_cache` 合并候选模型；`target` 移出普通 junk，任何模式删除均走显式开关；保护校验改 canonical 前缀；`PROTECTED_PATHS` 补 `.secrets`、`.env`；`delete` 拒绝任何经 reparse point 的路径。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-003（GOV-03）`target` 保留策略两极失效（活跃删不动、闲置连 release 整删），cache 模式无 tracked 保护
- 严重度：高｜主题：工程治理与清理｜基线：1258da7a
- 位置：`clean.rs:36-55`、`453-492`、`511-535`
- 证据摘要：PoC3：刚编译的活跃 target（0 天）加 `--include-target --go` 仍 `eligible:false, reason:"retention"`；整树 7 天无新文件（40 天夹具）则连同 `release/sep.exe` 整目录 `remove_dir_all`，违反 ADR-0111 §5“release 二进制保留，debug/incremental 按天清”；`run_cache` 不调用 `tracked_set`／`git ls-files`。
- 影响范围：活跃大 target 清不动、闲置后误伤 release 产物；`state/`、`script/`、`public/mathjax/` 中被 `git add -f` 的跟踪文件在 cache 模式可被删（基线 tracked 数为 0，属防线缺失）。
- 修复建议：按子树／文件类别清理，`debug/`、`incremental` 按 mtime 清，默认保留 `release/`（另设 `--include-release`）；提供显式立即清理入口；`run_cache` 生成计划前查 `git ls-files`，含 tracked 报 `tracked-skipped`。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-004（GOV-04）无自动周净构 workflow；首周未清 CI 缓存且 `v2-checks` 瞬态红未闭环
- 严重度：高｜主题：工程治理与清理｜基线：1258da7a
- 位置：`.github/workflows/` 全部 `on:` 块；`specs/073-residual-consolidation/results/netbuild-2026-12-27.md` §1-5；`specs/073-residual-consolidation/tasks.md:58`
- 证据摘要：cron 仅有 catalog-drift、codeql、en-roundtrip、links、pins、scorecard，无净构 workflow；第 1 周报告只清本地 `CARGO_TARGET_DIR`，CI 面反以 `cache-hit: true` 运行；当轮 `sep check --all` 出现 `v2-checks` 红（29/30，疑 `check_archive` 对 `fs::read` 失败 `unwrap_or_default` 当哈希不符），重跑 3 次转绿即结案。
- 影响范围：周复验无法防“CI 缓存假绿”；手工 4 周计划易断档；IO 错误被静默兜底可能掩盖真实问题。
- 修复建议：新增 `netbuild-weekly.yml`（cron＋手动，独立 `CARGO_TARGET_DIR`，key 加 `-netbuild-<week>` 或不使用缓存，跑 fmt/clippy/test/doc/deny/golden 全门）；`check_archive` 读错显式报错；报告记录净构 run URL，4 周由机器校验。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-005（KC-04；GOV-05）release 二进制超 10 MB 预算约 50%，无 bloat 报告、裁剪方案或 CI 体积门
- 严重度：高（原判定：KC-04 中／GOV-05 高）｜主题：工程治理与清理｜基线：1258da7a
- 位置：`rules/05/rust-engineering.md:42`（R4.4 ≤10 MB）、`rules/adr/0111-*.md`、`specs/070-full-rust-migration/results/t065-bloat.md:25-26`、`netbuild-2026-12-27.md` §1、`Cargo.toml` `[profile.release]`、`.github/workflows/` 全部 13 文件
- 证据摘要：近 HEAD 预构建 `sep-core/target/release/sep.exe` 实测 15,671,808 B（14.95 MiB），`state/sep.exe` 15,666,688 B；12-27 净构报告自报 15,053,312 B（14.35 MiB，超 10 MB 约 50%）；唯一 `cargo bloat` 基线仍是 12-03 的 8,999,424 B；13 个工作流 grep `bloat`／`10 MB` 为 0 命中。干净基线 release 未在本次从头重链（已如实标注）。
- 影响范围：预算红线被静默突破，R4.4“超出应给 bloat 报告与裁剪方案、不静默放宽”未执行；release.yml 产出的 Linux 件预计同样超预算。
- 修复建议：钉版 `cargo-bloat` 重出 Top 30 基线定位主因；特性裁剪压回 ≤10 MB，或经 ADR-0111 正式调整预算并改全部引用；`rust.yml`／`release.yml` 增 `stat` 体积报告，先作告警跑一周再经 ADR 升硬。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-006（CI-04；GOV-06）Cargo 缓存键与缓存目录设计缺陷：缺 RUSTFLAGS／配置指纹、debug 与 release 混装、缺编译产物本体
- 严重度：高（原判定：CI-04 低到中／GOV-06 高）｜主题：CI 与工作流｜基线：1258da7a
- 位置：`.github/workflows/rust.yml:63-94`；`.github/workflows/checks.yml:28-46`；`catalog-drift.yml:45-48`、`en-roundtrip.yml:41-44`、`rust.yml:229-231`（termbase job）
- 证据摘要：键均含 OS＋rustc 版本＋lock 哈希，restore-keys 不跨工具链，未缓存整仓 target（R5.2 字面后半合规）；但键缺 `RUSTFLAGS` 与 `.cargo/config.toml` 哈希（违 R5.2／ADR-0109 §4）；`rust.yml` 键名 `cargo-release` 却同时缓存 `debug/.fingerprint`、`debug/build` 与 release 对应目录；`checks.yml` 的 version 仅 `1.101.0` 无 host triple；只缓存 `.fingerprint` 与 `build`、不缓存 `deps/*.rlib`，`build/` 还混入构建脚本 `out/`；“缓存摘要”步骤位于构建之前，`du` 输出无意义；三个每日构建 job 无缓存；CI 缓存 5 GB 预算无测量、无恢复耗时与命中率数据。
- 影响范围：改 RUSTFLAGS 不触发键切换；部分缓存恢复收益低甚至引入陈旧构建脚本输出；命中率与预算验收不可判定。
- 修复建议：改用钉 SHA 的 `Swatinem/rust-cache`（先走 R7 白名单 ADR），或收敛为只缓存 `~/.cargo/registry` 与 `~/.cargo/git/db`；若保留 target 子目录，键须含 os＋target triple＋profile＋`rustc -V`＋lock 哈希＋rustflags 哈希，restore-keys 只到 rustc 级；摘要移到构建后并累计耗时／归档体积；每日构建补 registry 缓存。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-007（GOV-07）`sep clean --cache --json` 载荷字段与 R6.3 不符、超预算无告警、统计失真
- 严重度：高｜主题：工程治理与清理｜基线：1258da7a
- 位置：`clean.rs:193-222`、`419-439`、`497-508`、`537-554`；`rules/05/rust-engineering.md:57`；任务书 §4.3
- 证据摘要：`CacheTarget` 实际序列化为 `budget_bytes`、`retention_days`，无 `budget`、`retention`；非 cache `Target` 仅 `{path, kind}`，8 个必报字段全缺；超预算时 `warnings` 为空、exit 0；`over_budget` 对 `outside-root`／`symlink` 目标因 bytes 写死 0 而漏报；顶层 `budget_bytes` 对不同类别预算简单求和；`never_deleted` 只是现存的 `.secrets`／`.env` 路径名列表。
- 影响范围：按 R6.3／任务书字段解析 JSON 的外部脚本取不到承诺字段；超预算没有可机检的告警信号。
- 修复建议：结构体补 `budget`（`budget_bytes` 作兼容别名保留）与 `retention`；超预算向 `envelope.warnings` 写 `W_CACHE_OVER_BUDGET`（保持 exit 0，符合只告警不自动删）；非 cache `Target` 补齐 8 字段；顶层 budget 改分类 map 或口径说明；`never_deleted` 增补结构化 `skipped:[{path,reason}]`。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-008（GOV-08）缓存分类纸面齐、实跑空：死路径占类，真实缓存（link_cache、harvest-cache 等）漏管且 `link_cache` 无 TTL
- 严重度：高｜主题：工程治理与清理｜基线：1258da7a
- 位置：`clean.rs:382-413`；`rules/05/rust-engineering.md:55`（R6.1）；`en_source.rs:581,598-620`；`termbase/harvest.rs:20`
- 证据摘要：干净基线 `sep clean --cache --json` 的 `targets: []`；候选含 6 个 Python 缓存（Python 已清零）、`.vitepress/*`、`node_modules/.cache`（ADR-0130 后已退役）、不存在的 `public/mathjax`、未采纳且不在仓内的 `.sccache`；真正存在或应管的未分类：`state/link_cache.json`（无 `--net-refresh` 时永久复用 status、不看 `checked_at`）、`specs/008-terminology-campaign/results/harvest-cache/`、`~/.cargo/registry`（墙外只读，5 GB 预算仅纸面）、根 `target/`（若 `CARGO_TARGET_DIR=target`）、`sep-core/target/llvm-cov-target` 与 `flycheck0`、`coverage.lcov`、CI 工件、`%TEMP%/sep-*` 残留。
- 影响范围：11 类表“纸面齐、实跑空”，无超预算与可观测性；失效期本应最长的 HTTP 状态缓存没有任何 TTL。
- 修复建议：经 ADR 修订 R6.1／ADR-0111 分类（Python／VitePress 标 legacy）；新增 `term-extract-cache`、`net-link-cache`（按 `checked_at` TTL 默认 7 天）、rust target 细分、CI 缓存报告项；`~/.cargo` 仅仓外只读报告；所有类干跑恒显式列出（含 `not-present`）。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-009（GT-01）`term-concepts` 本地 `--all` 判红、CI 矩阵恒绿（参数分叉实证）
- 严重度：高｜主题：门禁与检查器｜基线：1258da7a
- 位置：`sep-core/src/checks/all.rs:56-58`（`term_concepts::run(root, None, None, "2026-12-01", true)`）对 `all.rs:123-126`（`"state/sep check term-concepts"` 无 `--strict`）；`cli/check.rs:216-225`；`checks/term_concepts.rs:103-115`；`term_concepts.rs:13`（REG 仍为 `zh/shu-yu-biao.md`）
- 证据摘要：缺 1 条概念定义（`mind-body`）时 `sep check term-concepts --json` 返回 exit 0、`missing_count:1`、`warnings:1`；加 `--strict` 返回 exit 1；本地 `--all` 走 `strict=true`，CI `run` 字符串对应命令为 `strict=false`。
- 影响范围：直接违背 ADR-0135 与 `ci-workflows.md` L23“本地 `--all` 与 CI 同源”承诺；概念层缺口在 CI 矩阵永不判红。
- 修复建议：`gates()` 的 `run` 改 `state/sep check term-concepts --strict`；根治见 SEP-039，让 `--all` 与 `--list-gates` 共用同一份参数化 job 定义并加参数等价测试。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-010（GT-02）`fidelity --gate` 仅比对在盘文件哈希，缺 baseline、缺 `en/`、删 `en/` 文件、缺 `html/index.html` 全部判绿
- 严重度：高｜主题：门禁与检查器｜基线：1258da7a
- 位置：`checks/fidelity.rs:171-180`（`iter_entries` 只枚举磁盘现存文件）、`234-268`（`check_pins` 仅在 `relpath.exists()` 时比对）、`780-804`（`source-drift` 仅 `src_path.exists()` 时比 `html/<slug>/index.html`；`!deep` 直接 return）、`896-900`（`all_unverified` 仅全部 issue 为 no-baseline 才红，`blocking` 排除 no-baseline）；`all.rs:41-43`；`cli/check.rs:71-84`
- 证据摘要：四类反例在独立临时目录用干净二进制实测 `--gate` 均 `exit_code=0`：a1 有合法 baseline 哈希、a2 无 baseline 记录；整个 `en/` 目录移走；删除 `en/a/a2.md`；删除 `html/a1/index.html`。
- 影响范围：PR 删部分 `en/` 镜像、新增镜像漏登 baseline、误删 `html/` 原始页时本地 `--all` 与 CI `fidelity` 门均可能全绿；`rules/05/ci-workflows.md:7`、`AGENTS.md:71` 宣称的 I2/I3 重放并非该门内容。
- 修复建议：保留哈希快检为基础项，`--gate` 增 fail-closed 硬项：baseline 主件集合与 `iter_entries` 双向核对（缺失即 `en-missing`，受管集合为空且 baseline 非空返 3）；`no-baseline` 计入 `blocking`；缺 `html/<slug>/index.html` 为硬 issue；修正文档措辞；确需豁免者用显式登记清单过渡。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-011（GT-03）即便 `deep=true` 保真比对仍只是字母多重集（词袋），词序打乱照过；标称“软信号／审计档”项仍计入阻断
- 严重度：高（原判定：中到高）｜主题：门禁与检查器｜基线：1258da7a
- 位置：`checks/fidelity.rs:599-626`（`multiset_diff`）、`510-518`（`chars()` 仅保留 `is_alphabetic()`）、`814-840`（detail 写软信号／审计档）、`899`（`blocking` 只看 `rule != "no-baseline"`）
- 证据摘要：构造 `html/a1/index.html` 含 `Hello world of philosophy`，`en/a/a1.md` 调序为 `world Hello of philosophy` 并同步 baseline 哈希，`sep check fidelity --deep --gate` 实测 `exit_code=0, issues=[]`。
- 影响范围：深层验证只能发现字符种类／数量缺失，发现不了语序错乱、句子调换、表格列序颠倒；审计档标签误导维护者以为不阻断。
- 修复建议：保留字母袋作预筛，阻断判据换规范化词元／字符序列对齐或分块哈希序列比对（可复用 yuanwen 转换器的 I2/I3 比较函数）；软信号改入 `warnings`；未补齐前文档不得写“词元流等值”。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-012（GT-04）`--all` 的 `style` 键名不副实（实为 `pairs`）；真正的 `sep check style` 不进 CI，`curly-quotes` 四类实证误判／漏判
- 严重度：高｜主题：门禁与检查器｜基线：1258da7a
- 位置：`checks/all.rs:48`、`108`（key `style` 运行 `state/sep check pairs --gate --all`）；`cli/check.rs:85-89,480-482`；`.github/workflows/` 全部；`checks/style.rs:31-32`、`221-248`、`318-341`、`374-403`
- 证据摘要：`grep -rn "check style" .github/workflows/` 0 命中；golden 的 `check_style` 案例只回放固定 3 个文件。干净二进制 `sep check style t.md` 实测：跨行引号 `"…“第一行没有闭合\n第二行仍然在里面”。"` rc=1（两行各报不配对）；同种双引号嵌套 `"…“外层…“内层…”…外层”。"` rc=0 无 issue；`see ‘hello world` rc=0；`see 'hello world` rc=0；正常样例 rc=0。
- 影响范围：`rules/06` L71 把 `sep check style` 0 issue 列为 done 条件却无 CI 门；`curly-quotes` 既误伤合法跨行引文又漏放嵌套双引号与未闭合单引号。
- 修复建议：key 改名 `pairs` 并同步 `ci-workflows.md`；`style.rs` 配对状态跨行保持、同种引号嵌套用开闭栈、`mask_start_quote` 改等长遮蔽（不把 `‘`／`'` 一律替换成 `'A'`），各补反例单测；纳入 `--all` 前先清零存量并经 ADR。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-013（GT-05）`images --gate` 缺 `en/assets` 目录 fail-open、`html_only` 口径与 `rules/01` 漂移、`kind==link` 远端图片漏检
- 严重度：高｜主题：门禁与检查器｜基线：1258da7a
- 位置：`checks/images.rs:15`、`23-39`、`195-200`、`277-279`、`284-286`、`288-296`、`399-411`；`rules/01-repository-structure.md:122`
- 证据摘要：临时目录 `zh/a/x.md` 写 `![missing](../../en/assets/a/nonexistent.png)` 且不建 `en/assets`，`sep check images --gate` 实测 exit 0、`dangling=[]`、`mirror_skipped=true`；`html_only` 不入 `hard` 而 `rules/01` L122 写“图片集合一致、同名同字节”；`kind=="link"` 的远端或绝对路径引用直接 `continue`；`SKIP_DIRS` 按 basename 跳过任意子树中名为 `en`／`html` 的目录；`en/` 被 `walk_md` 跳过。
- 影响范围：`en/assets` 缺失时指向该目录的悬空引用全部被吞；文档与实现口径漂移；链接形式外链图片不入检查。
- 修复建议：`en/assets` 缺失时仍按普通路径判悬空；`mirror.skipped` 在无显式豁免旗标下 fail-closed；统一 `rules/01` L122 与实现表述；`kind=="link"` 的 REMOTE 图片计入 `remote`；`MD_IMG` 支持成对括号；补反例测试。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-014（GT-06）`images::run` 默认写／删 `state/image-report.md` 且忽略写错，与 `golden` 回放 `check_images` 并发争同一路径
- 严重度：高｜主题：数据写盘与并发｜基线：1258da7a
- 位置：`checks/images.rs:412-424`；`checks/all.rs:35`；`tools/golden/cases/check_images/meta.json`（活跃案例，`dynamic_fields` 含 `report`、`report_written`、`md_files`）
- 证据摘要：实测预置 `--out report.md` 内容后，门通过时该文件被删除（`custom_exists=False`）；`sep check --all` 实测新增 `state/image-report.md`；报告写失败只改 `report_written` 布尔，不改退出码也不进 `errors`；`images` 与 `golden` 在 rayon 并行同写／删同一绝对路径；`md_files` 被列为动态字段剔除。
- 影响范围：本地正在查看的报告被 golden 结果覆盖或删除；并发可产生半截报告；`md_files` 被剔除使扫描面退化不被发现。
- 修复建议：`images::run` 在回放时跳过 state 报告写／删（统一 REPLAYING 写抑制层）；改 pid＋序号临时文件后 rename 的原子写；`md_files` 移出 `dynamic_fields` 或改下限断言；`--out` 删除既有文件在 CLI 文档注明；`--out` 落盘失败升 `EXIT_DATA_ERROR`。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-015（GT-07）`golden` 回放不隔离工作树、可执行任意 `sep` 子命令（含写命令、潜在网络命令），`REPLAYING` 只有 1 个消费者
- 严重度：高｜主题：数据写盘与并发｜基线：1258da7a
- 位置：`golden.rs:14-28`、`406-416`、`418-423`
- 证据摘要：全库 grep `replaying()` 生产代码仅 `checks/terms.rs` 一处；干净 `check --all` 新增 `state/axis/qchain-latest.json`（活跃案例 `qchain` 写真实根）；构造 `compare_mode="shape"`、`shape_rules={}` 且 `sep_command=["check","gen-en-summary"]` 的案例，跑 `sep check golden` 后 exit 0 且仓库根实际创建 `en/SUMMARY-en.md`；`recursion_violation` 只拒 `Command::Golden`、`Check{all:true}`、`CheckCommand::Golden`。
- 影响范围：黄金门污染本地状态、可任意写受控文件，与并行门竞争写盘；未来误加网络型案例会使 `--all` 出现外网抖动；`run_cli` panic 时 thread_local 标志不复位。
- 修复建议：建立回放命令白名单（只允许只读判据子命令，拒 `--write`／`--sync-headers`／`--go`／`refresh`）；对需写报告的命令注入临时 state 目录或让 `qchain.rs`、`images.rs`、`gen_en_summary.rs` 接入 `replaying()` 并用 RAII guard 复位；写回类黄金案例改写为 `TempDir` 集成测试；`all.rs` 注释去掉无条件“没有网络等待”承诺。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-016（GT-08）`golden` 退役无理由即放行；回放只比 `data` 与 `exit_code` 不比告警；`shape` 路径 `[]` 只查首元素
- 严重度：高｜主题：门禁与检查器｜基线：1258da7a
- 位置：`golden.rs:156-168`、`152-153`、`357-387`、`435-445`；`rules/05/rust-engineering.md:41`（R4.3）
- 证据摘要：临时案例 `meta.json={"name":"retired-noreason","retired":true}`（无 `retire_reason`）加 1 个活跃案例，`sep golden --all` 实测 exit 0、`failed=0`、`retired` 列表含 `{"case":"retired-noreason","reason":"未登记退役理由"}`；53 例分布 canonical-json 52、shape 1（活跃 `term_grade`）；全空或全退役已有 `E_GOLDEN_EMPTY`（exit 2）防假绿。
- 影响范围：任何回归可给 `meta.json` 加一行 `"retired": true` 让 golden 与 `--all` 变绿；回放中告警变化在汇总输出不可见；多元素数组的 shape 求和口径可能漏算后续元素。
- 修复建议：`retired` 且 `retire_reason` 空白记为显式失败（`E_GOLDEN_RETIRE_REASON` 或违规）；顶层加 `W_GOLDEN_RETIRED` 告警；shape 数组路径支持全元素校验并核对现有案例是否使用 `[]`。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-017（GT-09）`term-anchor` 可被环境变量静默换表绕过、`--threshold 0` 被改成 2.0%、硬编码 `valid_parsed_not_penalized=true`
- 严重度：高｜主题：门禁与检查器｜基线：1258da7a
- 位置：`checks/term_anchor.rs:16-17,39-42`（`SEP_TERM_ANCHOR_NONE` 可覆写为仓内外任意路径）、`56-71`（只取第 1 行为表头、其余非空行直接计 zero）、`72`（`threshold_pct <= 0.0` 改 2.0）、`74-81`（硬编码 `true`）
- 证据摘要：构造 TBX 100 条、`baseline/termbase/anchor-none.tsv` 20 行，`sep check term-anchor` exit 1（`rate_pct:20.0`）；设 `SEP_TERM_ANCHOR_NONE=tiny-none.tsv`（1 行）重跑 exit 0、`zero_hit:1`、`rate_pct:1.0`，`data` 仍报 `valid_parsed_not_penalized:true`；`sep check term-anchor --threshold 0` 返回 `threshold_pct:2.0`。
- 影响范围：CI 环境变量污染或恶意 PR 设值可让锚点门禁假绿；维护者以为零容忍实际放行 2%；门禁自报字段未经计算。
- 修复建议：门禁路径（`--all` 与 CI）忽略该 env，仅显式调试旗标可覆写并输出 warning；仅负阈值拒绝，`0` 合法；解析 TSV 表头并校验零命中行格式，去掉硬编码 `true`。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-018（GT-10）`python-zero` 只查 `git ls-files`，漏未跟踪 `.py`、多数 `specs/**` 活跃文档、`python -c` 与 Windows `py` 启动器
- 严重度：高｜主题：门禁与检查器｜基线：1258da7a
- 位置：`checks/python_zero.rs:39-54`、`24-28`、`82-103`（`specs/` 白名单仅 `specs/001-sep-sync-pipeline/contracts/`）；`rules/05/rust-engineering.md:74`、`:67`
- 证据摘要：临时 git 目录实测：未跟踪 `tools/evil.py` 存在时 `sep check python-zero` 输出 `tools_py: []`；已跟踪 `specs/999-new/spec.md` 写 `运行 python tools/evil.py` 得 `active_ref_hits: []`；`rules/new-rule.md` 写 `python -c "import os; ..."` 得 `active_ref_hits: []`。
- 影响范围：本地未 `git add` 的新 `.py` 完全假绿；新规格目录的 spec/plan/tasks 执行手册写 Python 不触发防复发门；`python -c` 恰是 R7 判定器明令禁止形式却失效。
- 修复建议：`tools/`、`specs/**/*.py` 改 `git ls-files` ∪ 工作区遍历；`is_active_doc` 纳入 `specs/<NNN>-*/` 根下 spec/plan/tasks（排除 `results/`、`execution-log.md`）；正则支持 `python -c`／`--command` 组合旗标与 Windows `py` 启动器；补 4 个反例单测。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-019（GT-11）`doc-size` 豁免与阈值三类实证绕过，`SCAN_DIRS` 把 `zh/` 子目录错写为顶层目录
- 严重度：高（原判定：中到高）｜主题：门禁与检查器｜基线：1258da7a
- 位置：`checks/doc_size.rs:14-21`（`SCAN_DIRS` 含 `qian-yan`／`guan-yu`／`fang-fa-lun` 三个不存在的顶层名；`EXEMPT` 5 个文件名）、`55-73`、`75-88`（`limits_for` 仅 `rules/0[1-9]`）、`111-116`、`178`
- 证据摘要：临时目录 4 文件实测：`rules/SUMMARY.md`（2000 行、约 170 KB）因 basename 命中豁免未违规；`rules/10-foo.md`（400 行、42.8 KB）按普通 1000 行／100 KB 判未违规；`rules/nonl.md`（1001 逻辑行、仅 1000 个 `\n`）通过；只有 `rules/01-bar.md` 报违规（`violations` 长度 1）；另 `specs/008`、`specs/016` 两条额外豁免未登记进 `rules/01` L129。
- 影响范围：可靠命名 `SUMMARY.md` 或置于 `rules/10`、`rules/11`、`rules/05/` 绕过单体拆分门；`zh/qian-yan/` 等叙事页不在扫描范围（当前无现存超限漏报）。
- 修复建议：`is_exempt` 改精确相对路径，两条特例补登或删除；`limits_for` 用 `^\d{2}-` 并同步 `rules/01` L131；行数按末尾有无换行补 1；修正 `SCAN_DIRS`；修 SEP-039 的 `paths` 丢弃；单位写明 100 KB＝102400 B；补 4 个反例单测。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-020（GT-16）`tbx::parse` 是逐行刮削而非 XML 解析：字段内换行静默截断、缺闭合尾部仍通过、`x-id=` 冒充 `@id`、数字实体不解码
- 严重度：高｜主题：门禁与检查器｜基线：1258da7a
- 位置：`sep-core/src/termbase/tbx.rs:185-206`、`222-228`、`410-423`、`443-561`（L505 找不到 `</descrip>` 静默空串；L546-553 不检查 `</body>`/`</text>`/`</tbx>`）、`532-543`（多 `langSec` 后者覆盖）；`tests/proptest_termbase.rs:19-21`（`arb_text` 把控制字符替换为空格）
- 证据摘要：`sep termbase check --kind terms` 临时 TBX 实测：`<descrip type="definition">line1\nline2</descrip>` exit 0，解析结果只剩 `line1`；删掉文件末尾 `</body>\n</text>\n</tbx>` 仍 exit 0；`<conceptEntry x-id="wrong">` 被 `attr` 当 `@id` 读出 `wrong`；多行 `<term>` 报 `E_PARSE`；`unescape` 不解 `&#...;` 十进制／十六进制字符引用。
- 影响范围：TBX 为宪法 III 唯一机器载体，任何外部工具格式化换行即触发静默清空或整批失败；损坏文件可在自检通过后被继续写回；多语种原文条目被覆盖丢失。
- 修复建议：改用已有依赖 `roxmltree` 做 DOM 解析与转义（零新依赖、无 unsafe），校验根元素与闭合、属性名边界；迁移以 `terms.tbx`／`persons.tbx` 做 parse→serialize 字节 parity；`validate` 显式拒绝字段内控制字符；补 4 个反例单测。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-021（GT-17）TBX 与渲染 MD 的 parity 不在 `--all`／`--list-gates`，`rust.yml` 缺任一 TBX 即整组 skip 并绿，`terms` 默认读 MD
- 严重度：高（原判定：高到中）｜主题：门禁与检查器｜基线：1258da7a
- 位置：`cli/check.rs:278-279,629,814-822`（`TermbaseParity` 注释明说不在矩阵；缺 TBX 时 `skipped` 且 exit 0 有测试断言）；`.github/workflows/rust.yml:233-254`（`if: steps.tbx.outputs.present == 'true'`）；`checks/terms.rs:1107`；`rules/03-terminology.md:9-12`；宪法 III
- 证据摘要：`--list-gates` 31 项无 `check-md`，`checks.yml` 从不调用；`termbase` job 探测两个 TBX，任一缺 `present=false` 则“TBX 结构与幂等／两 MD parity／三件试金石”全跳过而 job 仍绿；`check terms` 读 `zh/shu-yu-biao.md` 而非 TBX。
- 影响范围：TBX 与两份禁手改渲染视图脱钩时 `--all` 检不出；删 TBX 反可绕过唯一拦截。
- 修复建议：`rust.yml` 两 TBX 缺失改 fail-closed；两库 `check-md` parity 纳入 `--all`（可并入 `terms` 门前置）；`local_parity` 在 `--all`／CI 不得因缺文件返回 skipped 绿；中长期 `terms` 主源支持直接读 TBX（保留 `--registry` 兼容）。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-022（FS-01）上游 `sep check` 默认非只读：`terms` 每次重写 8 个受控报告、`images`／`golden` 写 state；`rules/06` 警告的 `en-integrity-full.json` 已过期
- 严重度：高｜主题：数据写盘与并发｜基线：1258da7a
- 位置：`checks/terms.rs:839-849`（8 个 `TERM_PATHS`）、`856-887`（多文件无事务）、`run_opts` 写盘条件（仅 `!injected && !golden::replaying()`）；`checks/images.rs:412-423`；`qchain.rs:116-123`；`en_integrity.rs` 全文件无 `fs::write` 与 `en-integrity-full` 路径；`rules/06-governance.md:65`；`rules/05/tools.md:68`；`specs/001-sep-sync-pipeline/contracts/cli.md`
- 证据摘要：干净导出树执行 `sep --root . check --all --json`：exit 0、`passed=31, total=31`、`elapsed_ms=674532`（`fidelity` 646985 ms、`golden` 591863 ms、`en-integrity` 173462 ms）；24,949 个非 `.git` 文件前后 sha256 比对：0 改、0 删、新增 2 个 `state/` 文件（`image-report.md`、`axis/qchain-latest.json`）；`en-integrity-full.json` 未创建未修改；8 个报告路径经 `git ls-files --error-unmatch` 全部为已跟踪文件，本次内容恰好与 HEAD 一致。
- 影响范围：`sep check` 非默认只读，术语表或正文一变即改脏 8 个受控文件（写第 4 个失败前 3 个不回滚）；`rules/06` L65“提交前还原 `ran_at`”为过期错误提示，真正被改写文件毫无提示。
- 修复建议：长期默认只读、显式 `--emit-reports`／`--out` 才写；过渡期把 8 份报告迁 `state/terms-reports/` 或 results 派生目录并登记 ADR；立即修订 `rules/06` L65、`tools.md` L68、`contracts/cli.md` 如实披露现状。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-023（FS-02）多处事实源／台账／证据 JSON 用 `fs::write` 非原子直写，另有 `let _ = fs::write` 吞写失败
- 严重度：高｜主题：数据写盘与并发｜基线：1258da7a
- 位置：`checks/divergence.rs:230-240`（`save_divergences` 直写 `baseline/en-errata/divergences.json`，同文件 L208 已有 `write_atomic` 却未用；L233 无改动也刷新 `updated_at`）、`:631`、`:638`（回滚 `let _ = fs::write`）、`:591-593`（固定名三方合并临时文件吞错）；`citations_ledger.rs:335-340`（`baseline/citations/citations.json`）；`summary_sync.rs:563`；`termbase/analysis.rs:343,347,357,508`（`anchor-none.tsv` 为 `term-anchor` 直接输入）；`yuanwen/patches.rs:312`（`baseline/en-patches/INDEX.json`）；`tbx_export.rs:613,624`；`grade.rs:222,228`；`phase12.rs:386-394`；`xref.rs:1107,1461,1820,1853,2714`；吞错：`cite.rs:623`、`grammar.rs:200,383`、`logic.rs:532`、`en_source.rs:541`
- 证据摘要：以上均为非测试代码直接 `fs::write` 覆写（代码逐行确认；未做断电／kill 截断实验，崩溃语义确定成立）；`anchor-none.tsv` 若被写半截但行数仍 >0，可避开 0 行保护令 `term-anchor` 假绿；`--out` 写失败被忽略后仍返回成功，形成“报告成功落盘”的假凭证。
- 影响范围：崩溃、Ctrl-C、断电或并发覆盖可留半截 `divergences.json`、`citations.json`、`anchor-none.tsv`、`INDEX.json`，损坏事实源或让门禁假绿。
- 修复建议：提取 `write_atomic_durable`（同目录 `.<name>.<pid>-<seq>.tmp` → `write_all`＋`sync_all` → rename，失败不删正本并清 tmp）替换全部直写；消灭 `let _ = fs::write`，写失败返回 `EXIT_DATA_ERROR`＋`E_WRITE`；`updated_at` 仅内容实质变化时更新；加静态单测禁止非测试代码直写 `baseline/`。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-024（FS-03）固定无 pid／序号的 `.tmp` 文件名致跨进程写穿；`write_atomic`“先删正本再 rename”回退可在故障时丢失正本
- 严重度：高｜主题：数据写盘与并发｜基线：1258da7a
- 位置：固定 tmp：`task.rs:128-154`（`path.with_extension("json.tmp")`）、`fetch.rs:502,511`、`catalog_snapshot.rs:154`、`rebuild_catalog.rs:404`、`specs_index.rs:127`、`termbase/harvest.rs:609-617`（无回读校验）；先删再 rename：`checks/divergence.rs:217-222`、`campaign.rs:98-103`
- 证据摘要：两进程同写同一 slug 时，P2 `File::create(tmp)` 截断并写 P2 数据，P1 `rename` 把半成品或 P2 版本改成任务正本，随后 P1 回读校验失败但已不恢复旧内容；`harvest` 的 `.tmp` 连回读校验都没有；`divergence`／`campaign` 在首次 rename 失败后 `remove_file(正本)`，若删成功而二次 rename 再失败（或被信号中断）正本直接消失（代码路径与并发交错推演确认，未起双进程压测）。
- 影响范围：`tasks/`（宪法 III 事实源）、campaign 账本、catalog 基线在 `rules/06` 鼓励的多会话／双机并行下可写穿或丢失。
- 修复建议：统一复用 pid＋`AtomicU64` 序号的公共 `atomic_write`；删除“rename 失败即删正本”回退（只重试 rename 或报错保留正本）；任务读改写加文件锁或 revision CAS（`E_CONCURRENT_MODIFICATION`，exit 3）。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-025（FS-04）TBX 单写者锁租约到期不查持有者存活、`Drop` 无条件删锁可误删接管者锁、release abort 残锁不释放
- 严重度：高（原判定：中到高）｜主题：数据写盘与并发｜基线：1258da7a
- 位置：`sep-core/src/termbase/write.rs:67`（`LOCK_LEASE_SECS = 300`）、`121-195`（L159 `expired` 纯年龄判断）、`197-201`（`Drop` 无条件 `remove_file(&self.path)`）、`207-225`；`Cargo.toml` release `panic="abort"`
- 证据摘要：L151 读锁与 L162 `remove_file` 之间无 inode／内容复核，若原持有者刚好释放且新进程 C 已建新锁，B 删的是 C 的新锁后可再次 `create_new` 成功，B 与 C 同时持锁；锁无唯一 token，A 被接管后返回时 `Drop` 删掉 B 的锁；release `panic="abort"` 不执行 `Drop`，残锁阻塞写库最长 300 秒，锁拒绝返回 `EXIT_VIOLATION`(1)；以上为源码审查与标准库能力核实，未起多进程竞争实测。
- 影响范围：术语库写命令在超时回收、崩溃残留与多进程交错下存在双写窗口；长批量写库可能被误抢锁。
- 修复建议：优先改用标准库 `std::fs::File::try_lock()` 句柄锁（rustc 1.101 已稳定，进程死亡内核自动释放，零新依赖）；最小补丁为 `Drop` 只删内容匹配自身 token 的锁、回收前重读比对、`expired` 仅在 pid 非存活时生效，并对 `E_LOCKED` 语义补文档。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-026（CI-01；GOV-13）`release.yml` 手动触发可在分支名上误建 tag／Release、只产 Linux 件、缺 host triple；供应链文档多处失真
- 严重度：高｜主题：CI 与工作流｜基线：1258da7a
- 位置：`.github/workflows/release.yml:6-15,19-31,34,43-46,48-50,65-75`；`sep-core/SUPPLY-CHAIN.md`；`DEPENDENCIES.md` 审计工具表
- 证据摘要：`workflow_dispatch` 可从 `main` 触发，此时 `GITHUB_REF_NAME=main`，L71 `gh release create "${GITHUB_REF_NAME}"` 会以 `main` 为 tag 建 Release（`contents: write`）；不校验 `GITHUB_REF_NAME` 与 `Cargo.toml` 的 `0.1.0` 一致性；`ubuntu-latest` 不带 `--target` 构出 Linux GNU 二进制，不安装 llvm-mingw、不产 Windows gnullvm 件；note 仅有 `rustc -V`、`cargo -V`、lock SHA、SBOM，缺 host triple；`syft scan dir:.` 扫整仓 1.4 GB；`SUPPLY-CHAIN.md` 标题仍“草案”，写 Syft v1.18+／`spdx-json@3.0.1`（实际 v1.57.2／`spdx-json@3.0`），残留“Python 门禁”与“首跑待验证”，`incident` 键名实为 `incident_handling`；SBOM/provenance 未显式校验记录 rustc／cargo 版本。
- 影响范围：正式版本历史可混入伪 tag／Release；Windows 用户无发布件；供应链契约文档与实现失真，按 `incident` 键查找落空。
- 修复建议：release job 加 `if: github.ref_type == 'tag' && startsWith(github.ref_name,'v')` 与版本一致性断言；同发 `x86_64-pc-windows-gnullvm` 并命名 `<tag>-<target>`；note 补 host triple，SBOM／provenance 记录工具链版本；修正 `SUPPLY-CHAIN.md` 版本、键名、旧状态并撤下 CycloneDX 旧桩引用（`sbom.json` 作历史档案保留并加注）。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-027（CI-03）`format.yml` 手动 `--fix` 清单与路径断言漏排 `tools/golden/fixtures` 等冻结面，可重演 golden 红事故
- 严重度：高｜主题：CI 与工作流｜基线：1258da7a
- 位置：`.github/workflows/format.yml:46-63,53,96-128,118-126,131-168,170-180,142-143,183-188`；`.markdownlint-cli2.jsonc:67-118`；`translations/*/.markdownlint-cli2.jsonc`
- 证据摘要：`fix` 的 `files.txt` 由 `git ls-files` 生成，排除列表漏 `tools/golden/fixtures/**`、`baseline/en-patches/**`、`baseline/en-errata/**`，实测其中已跟踪 `.md` 分别 7、1、3 个会进入；markdownlint 因配置 `ignores` 不碰它们，但 `autocorrect` 与 `md-padding` 不读该配置会直改；路径断言 `forbidden` 同样无这三处，改动可由 `create-pull-request` 提进 PR；`translations/pt` 注释声明不适配 CJK 工具仍被施加；`--no-globs "en/**/*.md"` 经实测正确应保留；`.markdownlint-cli2.jsonc` 的 `false` 键 10 个与 `AGENTS.md` L70 完全一致；嵌套配置实测继承根配置（各 translations 目录另关 7 条）；`lint-pr` 逗号分隔对含逗号文件名脆弱，`continue-on-error: true` 吞错；`autocorrect` 未加引号 `$(cat ...)` 当前无实害。
- 影响范围：可精确重演 2026-12-25 golden 夹具被改写致 4 例红的事故（本次换成 autocorrect／md-padding）；`zh/mu-lu-s.md` 未在禁改区也可能被改。
- 修复建议：`files.txt` 收单一源（Rust `sep check lint-scope` 或统一过滤），把 fixtures／en-patches／en-errata／`translations/`／`zh/mu-lu-s.md` 同时加入 fix 排除与 forbidden 断言；`autocorrect` 改 `xargs -r -d '\n'`；`lint-pr` 改换行或 NUL 分隔；`lint-en` 加非空断言；`AGENTS.md` L70 补 translations 7 条豁免注。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-028（DG-01）术语／人名 SSOT 在 6 处核心文档与代码默认值中自相矛盾（TBX 对 `shu-yu-biao.md`）
- 严重度：高｜主题：文档与治理一致性｜基线：1258da7a
- 位置：仍写 MD 为登记源的一侧：`AGENTS.md:55-56`、`rules/06-governance.md:14-15`、`rules/README.md:162`、`GOVERNANCE.md:21`、`CONTRIBUTING.md:16`、`rules/03-terminology.md` L68-74／L95／L203／L210（同文件 L9-12 又说 MD 禁手改）；代码侧：`terms.rs:1107`、`term_concepts.rs:13`、`relations.rs:104`、`tbx.rs:65-66`（`source_desc` 固化 `zh/shu-yu-biao.md`）、`rules/05/tools.md:59`；正确侧：宪法 III、`rules/01:17-20`、`rules/03:9-12`、`format.yml:13-14`
- 证据摘要：逐文件 grep 与原文阅读确认两套“唯一登记源”指令并存；`check terms` 与 `term-concepts` 默认读 MD；`tbx.rs` 的 `Kind::source_desc()` 仍输出“zh/shu-yu-biao.md＋baseline/term-concepts.md”。
- 影响范围：代理与新贡献者按 `AGENTS.md` 硬约束表或 `rules/06` 操作会手改渲染产物，破坏宪法 III 禁手改与 TBX→MD parity；叠加 SEP-021 可本地全绿。
- 修复建议：以宪法 III／ADR-0106 为准集中同步 6 处表格与 `rules/03` 流程为“通过 `sep termbase add/set` 写 TBX 后 `render`”；代码默认源逐步切 TBX 并保留参数兼容；`source_desc` 变更会改 TBX 字节，单列任务与快照同步。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-029（DG-03）Python／Bun／VitePress／builder 退役命令与旧计数在 `CONTRIBUTING.md`、`tools/README.md`、`sep-core/README.md`、`ci-workflows.md` 等残留
- 严重度：高（原判定：中到高）｜主题：文档与治理一致性｜基线：1258da7a
- 位置：`CONTRIBUTING.md:18,24-33`；`GOVERNANCE.md:29,35`；`rules/06-governance.md:69`；`rules/05/ci-workflows.md:33-37`；`tools/README.md`；`sep-core/README.md:3,44,62,66,77,92,106`；`rules/01-repository-structure.md:26`；`rules/05/tools.md:123-125`
- 证据摘要：`CONTRIBUTING` 让在壳仓跑 `git submodule update --init && bun install`、`cargo run --manifest-path builder/Cargo.toml`、手跑 `zola build`／`pagefind`／`bun run serve`，而 `rules/05/site.md` 与 `ci-workflows.md:35` 明确壳仓已无 `package.json`／`bun.lock`、旧分步命令不再使用；`CONTRIBUTING:18` 称 `--all` 含单元测试（`all.rs` 已无 `unittest` 门）；`GOVERNANCE` 仍引用已删 `check_all`；`rules/06:69` 称 `--all` 含基线审计与分歧深核（实际无 `audit baseline`、`divergence` 为 `deep=false`）；`ci-workflows.md` L33 写 Python ≥3.15 与工具仅标准库（实测 `git ls-files 'tools/*.py'` 为 0 件）；`tools/README.md` 仍把 `yuanwen.py` 当现役、称 `tests/` 有 unittest（现只剩 `fixtures/`）；`sep-core/README.md` 写八门、黄金 31 例（实测 31 门、53 例）；`rules/01` L26 写 tools 为 Python。
- 影响范围：面向新贡献者直接给出跑不通的命令；门禁构成与规模描述失真。
- 修复建议：`CONTRIBUTING` 预览段改为指向 `rules/05/site.md` 的 `sepctl site build` ＋ `zola serve`；清理退役命令与写死计数（改“以 `--list-gates`／`sep golden --list` 为准”）；`ci-workflows.md` 运行时基线改为“无 Python 运行时（PDF 豁免除外），Node／Bun 仅见指定工具与历史战役脚本”。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-030（DG-05）许可叙述不一致：`README`／`CITATION` 称全项目 BSD-2-Clause，正文与译文实为 CC BY-NC-SA 4.0；`REUSE.toml` 把第三方外译本归为 ykla 的 BSD
- 严重度：高｜主题：文档与治理一致性｜基线：1258da7a
- 位置：`LICENSE`、`README.md:46`、`CITATION.cff`；对照 `GOVERNANCE.md:47`、`CONTRIBUTING.md:42`、`NOTICE:8-11`、`LICENSES/`；`REUSE.toml`
- 证据摘要：`README.md:46` 无例外说明写 BSD-2-Clause；`CITATION.cff` 为 `type: software`＋`license: BSD-2-Clause` 但 title／abstract 是整个翻译项目；`REUSE.toml` 第一条 `path="**"`（aggregate）给全部文件 ykla BSD-2-Clause，仅 `zh/**`、`en/**`、`html/**` 覆盖为 CC-BY-NC-SA-4.0，遗漏 `translations/**`（ja／pt／zh 第三方外译本）与 `public/` 第三方图标。
- 影响范围：访客与下游按 README 理解许可产生合规误解；REUSE 扫描对外译本出具错误版权人与许可元数据（署名与非商业要求涉及法律合规）。
- 修复建议：`README` 改双许可说明，`CITATION.cff` 注明软件与内容许可区分；`REUSE.toml` 为 `translations/**`、`public/` 第三方素材单列正确归属（先按 `translations/README.md` 与原刊许可核实，勿一律 BSD 或一律 CC）；以 reuse lint 或核对脚本验证覆盖关系。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

### SEP-031（WIP-01）WIP `rust_live.rs` 把 `cargo test` 塞进门禁与 CI 矩阵；注释称无 cargo 跳过告警，代码直接 exit 3
- 严重度：高｜主题：脚本与 WIP｜基线：WIP（`C:/Users/ykla/Documents/SEP-CN`）
- 位置（WIP）：`sep-core/src/checks/rust_live.rs:3-16,24,26-80`；接线 `checks/all.rs`、`cli/check.rs`、`checks/mod.rs`；对照 `checks.yml:75-101`（矩阵 job 不装 Rust 工具链、无缓存）
- 证据摘要：注释 L14-16 承诺无 cargo 跳过并告警，代码 L56-61 对 `Err` 返回 `EXIT_DATA_ERROR`(3)；`SUITES=["d7_closure","p02_collision_parity","term_collision_notes"]`，`Command::output()` 无超时，`current_dir(root/sep-core)` 经根 `.cargo/config.toml` 写真实 `sep-core/target` 并与外部 cargo 抢文件锁；失败只截 `stderr` 尾 400 行，libtest 失败详情在 stdout；提交后门数 31→32，该 job 冷编 debus 本机 19m49s、免费 runner 预计 15–40 分钟，3 门失败诊断最多 1200 行塞进单 JSON 字符串。
- 影响范围：本地 `--all` 从纯检查器变为会编译、可无限挂起、会与他人抢锁的混合体；CI 矩阵连红或超时；与 `rust.yml` 全量 `cargo test` 重复。
- 修复建议：撤回 `all.rs` `jobs()`／`gates()` 的 `rust-live` 接线；如需一键跑这三支测试，放 `tools/hooks/pre-push` 或 `rust.yml` 步骤，或保留 `sep check rust-live` 独立子命令（不进 `--all`）；若保留则改注释与 fail-closed 一致、加超时、合并 stdout／stderr、尊重 `CARGO_TARGET_DIR`。
- 处置状态：设计裁定/后置（WIP 文件仅记录不改）

### SEP-032（WIP-02）WIP `relations.rs` 多义新判据在真实全库恒为 0（连 D1 已审定 49 条也 0 命中），单测用生产非法的重复键掩盖
- 严重度：高｜主题：脚本与 WIP｜基线：WIP
- 位置（WIP）：`sep-core/src/termbase/relations.rs` ③ 多义段（`key_parallel` 排除含 `/`／`／`／`&`／`;`／`；` 的键，`multi_row` 要求同键≥2 行且译法不全同）；新增 `true-poly` 重复键单测
- 证据摘要：用 Python 按 WIP 规则在干净 HEAD 两表 MD 复算：16,342 行、distinct 组 16,341（全库仅 1 个同表多行键且未过筛选），`new_poly=0` 行（旧口径约 147 行）；D1 正本 `pool-d1.tsv` 49 行多义大量是带 `/` 并列键，恰被 `key_parallel` 排除，命中 D1＝0；TBX `validate` 强制 `rec.key` 唯一，同键多行是生产禁止结构；`key_parallel` 括号内 `/` 分支在首个 `if` 后永不触发；注释行数算术错误。
- 影响范围：`sep termbase relations --all` 多义报告退化为恒 0，失去发现能力；`relations` 不在 `--all`，退化不会被现有测试拦住。
- 修复建议：多义发现器改为基于真实形态（单条 `target` 译法串内并列概念、规范化英文源对应多个不同登记键等）并保留人工审候选召回；删除重复键假测试，改真实形态反例；修注释并顺手修 SEP-044。
- 处置状态：设计裁定/后置（WIP 文件仅记录不改）

### SEP-033（WIP-03）WIP 多义新定义与同批未跟踪 JS 互相矛盾，且分类器直接读旧口径快照 `state/relations-full.tsv`
- 严重度：高｜主题：脚本与 WIP｜基线：WIP
- 位置（WIP／未跟踪）：`relations.rs` 新注释（单行 `；` 多译名定性为异名并记、非一词多义）；`specs/073-residual-consolidation/bin/p13_classify_polysemy.js:4-11,30`；`p13_review_sheet.js:15-18,22-23`；`d137_recheck.js:3-8,62`
- 证据摘要：`state/relations-full.tsv` 时间戳 12-30 10:32 早于 `relations.rs` 修改，是旧口径 147 行快照；`p13_classify_polysemy.js` 不重新生成也不校验新鲜度，直接读它分类出 128/147 条；新 `relations.rs` 算得 polysemy 0 行；D1 账本 49 条并键；`d137_recheck.js` 头注与块内 note 自相矛盾。
- 影响范围：Rust、JS 分类器、D1 账本三套数字无法对齐，人审将基于与当前规则无关的陈旧快照作出错误裁定。
- 修复建议：先统一多义语义裁定（与 SEP-032 一并）；分类器并入 Rust 或纯函数，直接读当次 `relations --tsv` 输出；离线输入显式 `--input` 并记录 sha256；删除 JS 与 Rust 双份规则。
- 处置状态：设计裁定/后置（WIP 文件仅记录不改）

### SEP-034（WIP-05）未跟踪 `d137_recheck.js` 硬编码旧 `state/sep.exe`、`note` 写死“验收成立”、失败也 exit 0
- 严重度：高｜主题：脚本与 WIP｜基线：WIP
- 位置（WIP 未跟踪）：`specs/073-residual-consolidation/bin/d137_recheck.js:32`（`state/sep.exe`）、`50-65`、`67-81`、`103-108`（无 `--json` 解析 `data`；正则统计报告第③段缩进行）、`117-123`、`125`
- 证据摘要：`state/sep.exe` 时间戳 12-30 05:28 早于 `relations.rs` 修改，实测跑的是旧口径二进制；D1／D3 的 `note` 是无条件写死的“验收成立……”字符串，`rows_without_sentence` 用全部行而非 `active` 行；`relations` 报告第③段 `take(25)` 最多打印 25 条致 `polysemy_lines` 封顶；`cargo test` 失败只写字符串；全程无 `process.exitCode=1`。
- 影响范围：号称“按验收判据逐项实测”的工具结论不可信、不会失败，且依赖与源码不同步的二进制。
- 修复建议：不提交该 JS；改写为 `sep-core/tests/` Rust 集成测试（`CARGO_BIN_EXE_sep` 保证源码与二进制同步），以断言比较数值，结论文案由布尔条件生成。
- 处置状态：设计裁定/后置（WIP 文件仅记录不改）

### SEP-035（JS-01）规则盲区：R7 不管 `specs/**/bin` 脚本语言、R8.4 只禁 Python；`i_c_writeplan.js` 已构成 R8.2 Tier C 应升 Tier B 的实质偏离
- 严重度：高｜主题：脚本与 WIP｜基线：1258da7a
- 位置：`rules/05/rust-engineering.md:61-67`（R7）、`:71-75`（R8）；`python_zero.rs:22-28,127-141`；`rules/05/ci-workflows.md:34`；引用方：ADR-0145、`specs/073-residual-consolidation/i-az-sweep.md`、`tests/p02_collision_parity.rs`
- 证据摘要：`git ls-files` 统计 `specs/**/bin/*` 已跟踪 `.py` 463（冻结）、`.mjs` 16、`.js` 12（`073/bin` 11 个 `.js`），全库 tracked `.js` 478 中约 450 个为 `html/*/local.js` 上游冻结；R7 无一条约束战役脚本语言，R8.4 未提 `.js`／`.mjs`／`node` 且无 JS 冻结清单；`python-zero` 不扫 JS；`i_c_writeplan.js` 被现行 ADR-0145 与 073 操作手册当作机检前置门引用，按 R8.2“Tier C 仍被文档调用者升 Tier B、Tier A＋B 全由 sep 承担”属实质偏离，WIP 仍在为其补丁延长生命周期。
- 影响范围：治理规则真空被活跃写库工具占用，非 Rust 脚本可源源新增修改而不触任何门禁。
- 修复建议：R8 增补禁止在 `tools/`、`specs/**/bin` 新增 `.py`／`.js`／`.mjs`／`.cjs` Tier A/B 脚本，为现有 28 个 JS／MJS 建含 sha256 的冻结清单；`python-zero` 泛化为 Rust `script-policy`；`i_c_writeplan.js` 逻辑迁 Rust；并写明 R7 白名单只约束 CI action、不构成战役脚本语言许可。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA；规则修订随 ADR）

### SEP-036（JS-02）HEAD 已跟踪的 `p02_apply_blank.js` 绕过 Rust 写库器：写后自检不存在、跨记录锚点串位、不做 XML 转义、无锁无原子
- 严重度：高｜主题：脚本与 WIP｜基线：1258da7a
- 位置：`specs/073-residual-consolidation/bin/p02_apply_blank.js:8,100-122,129-132`（共 147 行）；同类：`i_c_pool_writeback.js:164`（直写 `tasks/term-pool.json`）、`p14_remake_table.js`
- 证据摘要：头注 L8 承诺写后自检（`termbase check --idempotent`、`render --check`、`sep check terms`），全文无任何 `exec` 调用；L105 从目标 key 位置向后找下一个 `<descrip type="source">`，不校验是否在当前 `conceptEntry` 内，而 Rust `tbx::descrip_lines` 对空 `source_ref` 省略元素，可把规范句追加到下一记录并致区间重叠损坏；`addition='；'+p.sentence` 直接拼接不做 XML 转义；`fs.writeFileSync` 循环直写 `terms.tbx`、`persons.tbx`，无锁、无 `snapshot_raw` CAS、无原子替换、不 render 视图。
- 影响范围：这是已入库并承担过真实写库的脚本，存在实际数据损坏与 lost update 通道。
- 修复建议：停止其写模式；逻辑在 `sep termbase` 下用 Rust 正式子命令实现（`Lock`→`validate`→按 `Record.id` 匹配→`serialize` 自带转义→CAS→`write_atomic`→`render`→自检）；旧 JS 标“停用归档”，禁止再从 `specs/**/bin` 根位置复制执行。
- 处置状态：整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA）

## 三、中（26 条，紧凑表逐条一行）

### 3.1 门禁与检查器（7 条）

| 统一编号（原编号） | 严重度 | 位置 | 证据摘要 | 影响范围 | 修复建议 | 处置状态 |
| --- | --- | --- | --- | --- | --- | --- |
| SEP-037（KC-01） | 中 | 1258da7a；`lib.rs:8`、`cli/mod.rs:25-28`；`termbase/extract.rs:557`、`render.rs:233`、`write.rs:62`；`term_anchor.rs:28`；`citations_ledger.rs:1193`；`terms.rs:1389,1398`；`cli/check.rs:621-622,443-446`；`en_integrity.rs:583`；`academic.rs:957` | 畸形 TBX 使 `sep termbase check` 返 exit=1、`code=E_PARSE`，同一 `tbx::parse` 失败在 `term-anchor` 走 exit=3；缺 `zh/SUMMARY.md` 返 2 而 `roundtrip-drift` 同类输入返 3；多处硬编码字面 2／3；`citations_ledger` 缺正本只写 `data.error` 不进 `errors` | 外部脚本按退出码区分“修输入（2／3）”与“修判据违例（1）”会误归类，如 `en-roundtrip` 仅允 rc 0／1 | 先以 ADR 或修订 `cli/mod.rs` 注释统一映射表（用法／缺输入=2、数据损坏=3、判据违例=1）；`E_PARSE` 统一归 3 并更新受影响 golden 的 `expected.exit_code`；禁裸字面 2／3；错误同时写 `errors` | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-038（KC-02） | 中 | 1258da7a；`sep-core/src/bin/sep.rs:7-22`；`Cargo.toml` `[profile.release]` `panic="abort"`；`lib.rs:8-10`；`cli/mod.rs:436-457` | `sep ... check --nonexistent-flag --json` 实测进程码 2、stdout 0 字节、stderr 纯文本；线程 spawn 失败直接 panic，join 失败仅映射为 1；release abort 下该捕获分支不生效；非测试 `.unwrap()` 951、`.expect(` 56、`unreachable!` 1（合计 1008）；非 JSON 模式 `print_envelope` 只打印 `data` | `--json` envelope 契约在非法参数与 panic 时失效；靠 jq 解析 stdout 的步骤只能落入不可解析 | `try_parse` 捕获 clap `Error` 并输出标准 envelope（`code=E_USAGE`，退出码 2）；join 失败改映射 3；经 ADR 评估 `panic="abort"` 并减少输入驱动路径裸 unwrap（解析器与 `article_ledger_extract` 改 `?` 返 3） | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-039（KC-03） | 中（原低到中） | 1258da7a；`cli/check.rs:13-15,448`、`28-33,456-459`；`checks/all.rs:205,239-253` | 实测 `sep check doc-size README-does-not-exist.md --json` 不返 2 且仍扫全部 5 个文档（`paths` 被丢弃）；`StandardsTable` 的 `check` 被 `let _ = check` 丢弃；`Envelope.command` 命名混杂（`check all`／`check.summary`／`audit --axis`）；`jobs_match_gates_exactly` 只比排序后键集合，不验闭包实参与 `run` 参数 | 用户以为只检指定文件实际扫全仓；`--list-gates` 与 `--all` 实参漂移（如 SEP-009）无任何测试拦截 | `doc_size::run` 支持可选路径过滤，不存在返 2；`jobs()` 由 `gates()` 参数化定义派生或进程内 dispatch；`Envelope.command` 统一点式名；补逐门参数等价测试 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-040（GT-12） | 中 | 1258da7a；`checks/junk.rs:64-86,105-148,174-190`；`checks/layout.rs:24-33,84-95,158-160`；`rules/layout.json`；`rules/01:65,69` | `letter_dirs.match="abcdefghijklmnopqrstuvwxyz1"` 被逐字符塞进根 `allow`；临时根建 `a/` 与文件 `1`：`sep check junk` exit 0、`root_hits:[]`，`sep check layout` exit 1、`L1_undeclared:["1","a"]`；`PATTERNS` 不查未跟踪 `.log/.tmp/__pycache__`；`layout` 的 `read_dir` 失败返回空；`rules/01` L69 仍写已不存在的 `ROOT_ALLOW` 常量 | 根垃圾逃过 junk；两门在同一工作树直接矛盾，违背 R6.4 单一源；IO 错误 fail-open | `root_allow` 只取 `entries[].path` 顶层段，与 `layout::declared_paths` 共用 `root_declared_names()`，删 `letter_dirs` 污染循环；`PATTERNS` 纳入未跟踪文件；`read_dir` 失败映射 `EXIT_DATA_ERROR`；更新 `rules/01` L69 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-041（GT-13） | 中 | 1258da7a；`checks/quotes.rs:11-21,42-57,121-175`；`checks/style.rs`；`checks/pairs.rs` | 临时目录 `zh/a/u.md` 含 U+300C 但未 `git add`，`sep check quotes` 实测 exit 0、`files:0, violations:0`；`label` 只匹配 U+300C/300D/300E/300F 与顶格冲突标记；弯引号配对在 `style.rs` 且不在 CI（抽检 `pairs.rs` 无配对检查）；`specs/` 整目录豁免；缩进冲突标记不命中；`ALLOW_FILES` 含已不存在的旧根路径 | `specs/**` 与未跟踪 `.md` 成免检区；用户易误以为 `quotes` 门已管弯引号 | 文档写明 `quotes` 仅查直角引号与冲突标记；修 `style.rs` 后并入 `pairs` 或独立 CI 项；对 `zh/`、`rules/` 未跟踪 `.md` 补扫或明示只查已跟踪；清 `ALLOW_FILES` 死路径 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-042（GT-14） | 中 | 1258da7a；`checks/summary.rs:97-103,328-330,436-449,451-474,477-485,525-531`；`summary_sync.rs:551-567` | 含圆括号文件名 `foo(1).md` 被 `path_re` 截成 `foo(1.md` 致 orphan／missing；`ref_set`、`counts` 用原始字符串键，等价路径不同写法可致 orphan 或漏报 duplicates；`orphans`、`frontmatter`、`near_empty` 不进 `hard`；`bad_names` 不查 `..`、反斜杠、Windows 保留名、尾随点；`resolve` 对 `../../outside.md` 可拼到仓外（`rewrite_h1` 有 canonicalize 检查属好实践）；`mu-lu-s-dedupe` 非原子 `fs::write` 覆写 `zh/mu-lu-s.md` 且不保留末尾换行 | SUMMARY 门漏报／误报；存在性检查可越界；受控目录文件非原子覆写 | 改行内 Markdown 小状态解析（平衡括号、`\]`）并做规范化路径键；`resolve` 限制在 `root` 与白名单内；`bad_names` 补规则；孤儿是否硬门先查 HEAD 存量再定；`mu-lu-s-dedupe` 改用 `write_atomic` | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-043（GT-15） | 中（原低到中） | 1258da7a；`checks/all.rs:7-8,75-76,153,318`；`AGENTS.md:40` | 注释仍写 `tools/check_all.py` 与“未迁门暂留 Python”，该文件已删除；注释称 `run` 用 `./sep`，实际 31 项 `run` 全为 `state/sep ...`（单测强制）；普通本地 clone 无 `state/sep`，照 `run` 执行会找不到命令 | 自动化误用 `--list-gates` 的 `run` 字段；新人被已删 Python 误导 | 更新模块注释；保留 `run` 不动，`list_gates` 增 `local_run` 字段或文档注明 `run` 仅适配 CI `state/` 布局 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |

### 3.2 数据写盘与并发（1 条）

| 统一编号（原编号） | 严重度 | 位置 | 证据摘要 | 影响范围 | 修复建议 | 处置状态 |
| --- | --- | --- | --- | --- | --- | --- |
| SEP-044（GT-18） | 中 | 1258da7a；`sep-core/src/termbase/relations.rs:355-373` | `if let Some(p)=out` 内 `fs::write` 失败只把 `data.out` 置 null，随后无条件 `Envelope::new("termbase.relations", EXIT_OK)`；非原子直写，父目录不存在必失败；WIP 同文件其他函数已改而此处未修 | 用户以为已产出 `--out` 文件，实际退出 0、`ok:true`，自动化会读取旧文件或报不存在 | 写失败返回 `EXIT_DATA_ERROR` 并附 `E_WRITE` 诊断，改原子写，父目录策略显式化（要么建目录要么明示须先建） | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |

### 3.3 工程治理与清理（8 条）

| 统一编号（原编号） | 严重度 | 位置 | 证据摘要 | 影响范围 | 修复建议 | 处置状态 |
| --- | --- | --- | --- | --- | --- | --- |
| SEP-051（GOV-09） | 中 | 1258da7a；`clean.rs:145,232,276,298-321,518-522` | PoC4b：`state/` 放 40 天前 `a_first.log`、被独占锁定的 `b_locked.log`、`c_after.log`，`--cache --include-state --go` 后 a 被删、b 进 `failures`、c 未被尝试，而 `deleted:[]`、exit 1；`dir_usage`／`expired_files`／`scan_children` 对 IO 错静默 continue；`remove_dir` 用 `let _ =` 吞错 | 违 R6.3“失败逐项报告、不静默跳过”；报告 `deleted:[]` 与事实不符，事后无法凭报告审计 | 删除循环逐项收集 failures、成功项写入 `deleted_items` 不早退；IO 错进 `errors` 并报告；长路径用 verbatim 前缀；`remove_dir` 仅忽略非空错误 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-052（GOV-10） | 中 | 1258da7a；`cli/mod.rs:155-180`；`cli/ops.rs:214-237`；`clean.rs:11-34`；`checks/junk.rs:11-42`；ADR-0111 §4 | `ops.rs:225` `if cache` 直接调 `run_cache`（7 参无 check／strict），`sep clean --cache --check --strict` 与 `--cache` 等价；`--state`／`--script`／`--artifacts`／`--class` 不存在（clap 报 unexpected argument）；`clean.rs` 与 `junk.rs` 垃圾模式各自硬编码（`~` 后缀、`dist`、`coverage`、`.screenshots` 口径不一） | cache 候选越界与超预算永不被 CI 的 `clean --check --strict` 覆盖；按 ADR 写 `sep clean --state` 直接不可用 | `ops.rs` 透传 `check`／`strict` 到 `run_cache`；保留现有 flag，新增 `--class` 及 `--state`／`--script`／`--artifacts` 别名（或经 ADR 改文档）；抽共享 `clean_policy` 供 `clean.rs`、`junk.rs` 共用 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-053（GOV-11） | 中 | 1258da7a；`rules/05/rust-engineering.md:23,25`；`rules/adr/0134-*.md` §2 与验证节；本机环境 | 实测 default host 已 `x86_64-pc-windows-gnullvm`、`where cl` 为空、llvm-mingw clang 23.1.8 在位；但额外装有 `1.101.0-x86_64-pc-windows-gnullvm`（ADR-0134 §2 点名卸载未做，约 1 GB）；PATH 仍含已删的 `C:\Users\ykla\.llvm-shim`；`where link` 必命中 `C:\Program Files\Git\usr\bin\link.exe`（coreutils）致规则判定器恒误报；R2.5 禁非 stable 与 R2.4 回退需求冲突 | 按字面跑 R2.5 判定器永远误报；多工具链状态与 ADR 验证节文字不符 | 经 ADR 修订 R2.5：把 1.101.0 登记为“工具链漂移二分回退保留项”或卸装；清理 PATH 死项；判定器改为 `where cl` 为空＋`rustc -vV` host 断言＋config linker 检查 | 设计裁定/后置（涉 ADR-0134 修订需另批；PATH 清理属本机环境项） |
| SEP-054（GOV-12） | 中 | 1258da7a；根 `Cargo.toml`（27 行）；`sep-core/Cargo.toml` `[dev-dependencies]`；`.cargo/config.toml` | 根无 ADR-0108 §1 要求的 `[profile.dev]`；`proptest = "1"` 未上移 `workspace.dependencies`（16 个普通依赖已全集中）；config 无 `--remap-path-prefix`、`SOURCE_DATE_EPOCH` 未固定；未设 `build.target`，新机若 default-host 为 msvc 会静默产 MSVC 产物；实测 `target-dir` 落 `<root>/sep-core/target` 无歧义 | dev 预算与增量策略无统一入口；跨路径可复现与换机 target 漂移风险 | 根补 `[profile.dev]`（如 `debug="line-tables-only"`、`incremental=true`，先试金石）；`proptest` 上移；净构 job 显式 remap 与 `SOURCE_DATE_EPOCH`；CI 断言 `rustc -vV` host 为 gnullvm | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-055（GOV-14） | 中 | 1258da7a；`DEPENDENCIES.md`；`Cargo.toml:17-30`；`rust.yml` doc／deny job；`deny.toml`；`SUPPLY-CHAIN.md` §3.4 | 16 普通依赖＋proptest 与 `DEPENDENCIES.md` 集合零差集（合规）；但 `ureq` 行写“rustls＋ring”失实（实际 rustls 0.23.49→aws-lc-rs→aws-lc-sys 0.48.0，需 C／CMake；`cargo tree -i ring` 无输出），`SUPPLY-CHAIN.md` 写 ureq 3.5.2（实际 `=3.6.0`）；tokio features 备注漏 `macros`、`io-util`；`DEPENDENCIES.md` 在根而 ADR-0110 写 `sep-core/`；Q8 辅助工具（sccache、nextest、machete／shear、semver-checks、bloat）无版本与试金石证据；本机 cargo-deny 0.22.3 对 CI 0.22.2；`cargo doc --no-deps` 漏 `--locked`；裸 `cargo tree -d` 因 proptest 的 bit-set／bit-vec 非空 | 依赖理由与编译成本认知失真；辅助工具钉版／试金石纪律半执行；`cargo tree -d` 判定字面永不空 | 更正 ureq／tokio／版本行并统一路径；Q8 表逐项补版本、用途、试金石证据链接，未过者标候选且不进 CI 门；`cargo doc` 加 `--locked`；deny 版本对齐；重复版本判据改 `cargo deny check bans` 或 `cargo tree -d --edges normal,build` | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-056（GOV-15） | 中 | 1258da7a；`sep-core/src/lib.rs:12-60`；`cli/ops.rs:212-241`；`tests/{golden,proptest_merkle,proptest_termbase}.rs`；大文件清单（`xref.rs` 4,235 行、`reassemble.rs` 3,139、`task.rs` 2,841 等） | 全库 `pub` 556 处、`pub(crate)` 仅 36 处；`lib.rs` 5 个 `pub mod` 并重导出 `CheckCommand`、`TaskCommand` 等；`cli/ops.rs` 直接调 `crate::task`、`crate::assembly`、`crate::backfill` 等内部模块；3 个测试 crate 缺 `#![forbid(unsafe_code)]`（workspace lints 兜底，无实际 unsafe）；073 A4.1 已勾 cli 拆分而 070 T064 仍写“余 cli/* 域拆分” | 公共 API 面膨胀、内部实现难改；God 文件维护成本高；两本账本不一致 | 收窄 `lib.rs` 重导出到外部实际消费符号；内部 `pub` 渐改 `pub(crate)`；测试补 forbid；为 >2000 行模块立“只降不升”基线并给拆分方向；同步两账本 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-057（GOV-16） | 中 | 1258da7a；`rules/layout.json`（script／state／target entries）；`checks/clean.rs:23-34`；`specs/073-residual-consolidation/results/cleanup-policy.md` §3／§5；`rules/05/tools.md:85` | `layout.json` 根 entries 无 `target`，但 `check junk` 见根 `target` 会红而 `clean --go` 却删它；`layout.json` 写 script“可随时清理”、state“可随时清理”，代码分别 7 天／30 天；`.screenshots` 未登记但 `clean.rs:30` 放在 `JUNK_DIRS`，非 cache `--go` 静默删除（违 ADR-0111 §7）；`cleanup-policy.md` §5 仍写保留期筛选未实现；`tools.md:85` 写 10 单测（实测 15） | 布局门、清理器、文档三处对同一目录给出不同处置 | `layout.json` 扩展 `clean_class`／`budget_bytes`／`retention_days` 或新建 `clean-policy.json` 供三方共用；未登记根目录只在报告中列 `unregistered` 不静默删；同步两处文档 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-058（GOV-17） | 中 | 1258da7a；`clean.rs:36-55`；`rules/adr/0111` §2／§5；任务书 §4.1／§6.1；`w6-rulings.md` Q7 | 站点产物预算任务书 §4.1 为 500 MB、代码 `site-build` 为 1 GiB；保留期任务书“按需”、代码 7 天；`budget_for`／`retention_days_for` 用 `_` 通配给未知 kind 1 GiB／7 天（拼错不报错）；单位 GB 与 GiB 混用；`cleanup-policy.md` §1 与 ADR-0111 §5 对 target 保留描述矛盾；各文件称“唯一正文 ADR-0111 表 1”，而 ADR-0111 正文无编号“表 1” | 预算单一正文名存实亡；未来新增 kind 拼错被静默兜底 | ADR-0111 正式出带编号表 1 收拢全部数值；代码改封闭 `enum CacheClass` 去掉 `_` 兜底（编译期拒绝未知 kind）；同步任务书或声明被表 1 取代；统一 MiB／GiB | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |

### 3.4 CI 与工作流（4 条）

| 统一编号（原编号） | 严重度 | 位置 | 证据摘要 | 影响范围 | 修复建议 | 处置状态 |
| --- | --- | --- | --- | --- | --- | --- |
| SEP-045（CI-02；GOV-18） | 中 | 1258da7a；`rules/05/rust-engineering.md:63-67`；实际 uses：`format.yml:41,66,90,113,183`、`links.yml:75`、`rust.yml:166,196`、`release.yml:34` | 全部第三方 `uses` 钉 40 位 SHA、`setup-python` 仅 `create-pdf.yml`、cargo deny 直跑、`checkout` 全程 `persist-credentials:false`（R7.2–7.4 合规）；但 R7.1 字面只列格式／分析／PDF 三类，`tj-actions/changed-files`、`oven-sh/setup-bun`、`peter-evans/create-pull-request`、`create-issue-from-file`、`taiki-e/install-action`、`anchore/sbom-action/download-syft` 不在其中，ADR 检索 0 命中（setup-bun 仅见 ADR-0014 包管理决策） | 规则白名单与现实脱节，按条文审计必误判或习惯性忽略 | 经 ADR 修订 R7.1，增列工具安装器／运行时设置、发布与 PR 平台自动化、SBOM 下载等子类并写明“钉 SHA、不承载门禁判据”，逐项在 `ci-workflows.md` 记理由与替代；现有钉版工作流不动 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA；规则修订随 ADR） |
| SEP-046（CI-05） | 中 | 1258da7a；`.github/workflows/checks.yml:15-115,80-84,100-101`；`rules/05/ci-workflows.md:7,24-25` | `ci-workflows.md` L7 散文只列 20 门命令且写“30 门”，漏 `stages`、`en-integrity`、`pairs(style)`、`ledger`、`standards`、`standards-table`、`v2`、`term-concepts`、`term-anchor`、`collision-parity`、`citation-overlap` 共 11 门；本地 `--all` 单进程与 CI 31 个独立 job 在参数严格度（SEP-009）与写盘隔离（SEP-014／015）上不等价；`git fetch --unshallow` 在完整仓会报错 | 文档与矩阵失真，“同源”承诺名不副实；未来改 `fetch-depth:0` 会使 `python-zero` 在步骤前就红 | L7 改为矩阵机制说明＋“门数以 `--list-gates` 为准”，只举少量示例；修 `term-concepts --strict`；`--unshallow` 加 `[ -f .git/shallow ]` 守卫；修正“同源”措辞 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-047（CI-06） | 中（原中到较低） | 1258da7a；`scorecard.yml:4-9,20-22,35,37-42`；`sonar.yml:2,32-45,58`；`codeql.yml:48-54,78`；`codeql-config.yml:6`；`ci-workflows.md:9-10,18` | `scorecard.yml` 无 `workflow_dispatch` 而文档“触发列”写手动；给 `security-events: write` 却只 `upload-artifact`、无 `upload-sarif`；`sonar.yml` 与文档称与 `state/sonar-project.properties` 同步但该文件不存在；`sonar.yml` 无 `continue-on-error`，fork PR 或 secret 缺时 job 红；`head_ref` 经 env 拼进 `with.args` 有参数注入面（未验证 action 内部）；`codeql.yml` 的 rust 在 `rs_count>0` 时恒入矩阵、`build-mode: none` 合理；`codeql-config.yml` 残留 Python autobuild 旧注释 | 文档漂移、权限冗余、潜在 PR 红与未复现的注入面 | `scorecard` 补 `workflow_dispatch` 或改文档，收权限或加钉 SHA 的 `upload-sarif`；删 sonar properties 同步声明并对 `PR_BRANCH` 做字符白名单；裁定 sonar 失败语义是否阻断合并；删旧注释 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-048（CI-07） | 中（原低到中） | 1258da7a；`pins.yml:85-87`；`Auto-Assign.yml:14,27`；`create-pdf.yml:58`；`catalog-drift.yml:65-71,80-91,192`；`en-roundtrip.yml:83-91,139,230`；`links.yml:36-46`；`.github/dependabot.yml`；`.github/SECURITY.md` | `pins.yml` 只校验 `v*`／`stable` 标签，其它标签或无注释行只 note 跳过；`Auto-Assign` 手动触发时两 job 同跑而 payload 无 issue／PR 对象；`create-pdf` 的 pip 未 `--require-hashes`（豁免链可接受）；`catalog-drift` 对 `sep fetch drift` 加 `\|\| true`，`updates` 步 `continue-on-error` 后 `failure()` 可能为 false，检测失败既不开 issue 也不红，且无 `steps.updates.outcome` 检查；`en-roundtrip` 把 `fidelity` 的 2／3 一律改写为 1；`links` issue 正文代码围栏可被外链 URL 提前闭合；`SECURITY.md` 大段历史 Python 告警处置易误读为现役攻击面 | 多处门禁静默或误分类（尤其 catalog-drift 检测失败表面全绿） | `pins` 未知标签纳入警告或失败；`Auto-Assign` 加 `target` 输入分流；`catalog-drift` 显式捕获 rc 与 `steps.updates.outcome` 并纳入失败条件；`en-roundtrip` 保留真实 rc；`SECURITY.md` 标注历史快照段并补当前 Rust 威胁模型 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |

### 3.5 文档与治理一致性（3 条）

| 统一编号（原编号） | 严重度 | 位置 | 证据摘要 | 影响范围 | 修复建议 | 处置状态 |
| --- | --- | --- | --- | --- | --- | --- |
| SEP-049（DG-02） | 中 | 1258da7a；`.specify/memory/constitution.md` 宪法 III；`rules/06-governance.md:11`；`CONTRIBUTING.md:17`；对照 `rules/01:81,117`、`checks.yml` | 宪法、`rules/06`、`CONTRIBUTING` 仍写“H1 由 CI 同步／不手改”，而 ADR-0024 已改为 CI 只校验不写回（`checks.yml` 仅 `state/sep check summary`、权限 `contents: read`）；本地 `sep check summary --sync-headers` 才是写回工具 | 贡献者只改 SUMMARY 不跑本地同步即提交，`summary` H1 门必红 | 修订三处表述为“本地 `--sync-headers` 同步、CI 只校验不写回（ADR-0024）”；宪法修订按 `rules/06` L24 注明“修订宪法 vX.Y”与理由 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA；宪法条文修订另需用户批准） |
| SEP-050（DG-04；GOV-20） | 中（原低到中） | 1258da7a；`AGENTS.md:52,71`；`rules/05/rust-engineering.md:41,75`；`CHANGELOG.md:7,14`；`rules/05/ci-workflows.md:7`；`specs/070-full-rust-migration/tasks.md:115-120`；`.gitignore`；`rules/01:69` | R4.3 写 `golden` 为 `--list-gates` 第 30 项，实测第 31 项（末位）；`CHANGELOG` 写 30 项且覆盖率 60%（`rust.yml` 已 `--fail-under-lines 80`）；`AGENTS` L71 仍写 `yuanwen/` 与 I2／I3 重放；070 tasks T064–T069 全未勾且“余…”注记与 073 已勾 A4.1／A4.2／A4.4 冲突；`.gitignore` 保留 Bower／Grunt／Nyc／Next／Gatsby 等退役模板与空注释节；R8 判定器 `tool-inventory.json` 为裸相对路径；另 AGENTS 引用路径逐一存在性检查全部通过、L70 十个例外与 jsonc 完全一致 | 读旧账本易把已完成项重做；硬编码门数与序号持续漂移 | 删除门数与固定序号硬编码，统一“以 `sep check --list-gates` 为准”；`CHANGELOG` 补 80% 条目或清 Unreleased 旧流水；070 tasks 加“后续状态以 073 A4.x 为准”；清 `.gitignore` 退役规则；补全 `tool-inventory.json` 完整路径 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA） |
| SEP-059（GOV-19） | 中 | 1258da7a；`rules/standards.json`（C70–C92、C83、S07、S21）；`rules/README.md:127-139`；`rules/10:123-141`；`specs/070/results/engineering-standards-matrix.md`；`specs/046/results/sbom.json`；`ci-workflows.md:33-37`；`checks/standards.rs:127` 附近 | C83 `GB/T 38674-2020` 写“现行（2025-12-08 复审，结论待核）”，README 同、`rules/10:138` 又标候选；S07（adopted）仍指 CycloneDX 1.5 旧桩 `specs/046.../sbom.json`（R3.4 明文禁 CycloneDX，内容仍写 Python 3.15.2 与 VitePress）；`ci-workflows.md` L33 仍写 Python ≥3.15、L34 称 Node 仅历史；matrix 12207 行判定器含已删 `check_governance`、REUSE 行称 0 标注与 T064 的 46627／46627 通过矛盾、SBOM／SLSA／Scorecard 行称未生成而 `release.yml` 与 `scorecard-baseline.md` 已存在；`rules/10` 表头漏 C92；`sep check standards` 实测 4/4 绿但只查 owner＋tool 非空、id 唯一、五类非空、规则正文标准号可解析 | 机器门绿灯掩盖未核证状态与旧 CycloneDX 桩仍挂 adopted；matrix 与现实脱节 | C83 改“复审结论待核（原 2020 版）”并归档检索快照；S07 去旧桩改指 `release.yml` 与 SPDX 3.0.1，`ci-workflows.md` 同步；重生成 matrix 缺口列与判定器；修 `rules/10` C 编号范围；`standards` 门增 `source`／`checked` 必填、status 不得“待核”与“现行”并存、adopted 引用本地路径必须存在 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA；C83 外部核证结论待补） |

### 3.6 脚本与 WIP（3 条）

| 统一编号（原编号） | 严重度 | 位置 | 证据摘要 | 影响范围 | 修复建议 | 处置状态 |
| --- | --- | --- | --- | --- | --- | --- |
| SEP-060（WIP-04） | 中 | WIP；`specs/073-residual-consolidation/bin/i_c_writeplan.js:40-53,85-98,122-132,148-155,238-252` | 正向：`DATE` 改必须显式、`foldTrans` 剥括注修复“自尊（amour-propre）”漏配、H3 剥括注孪生检查；新缺陷：`DATE` 只识别空格分隔 `--date`，`--date=YYYY` 被底部过滤吃掉但顶部找不到致 exit 2；残留：`hasNote` 仍用 `/撞形(?:豁免\|改定\|处置\|残余并键)/` 匹配切片第 7 列而未查 `d3-collisions.tsv` 判例表；XML 正则刮取不解 `&amp;` 等实体，含 `&` 的键与 TSV 比较恒不等；H3 在全部 `ents` 上 O(N×M) | 参数解析自相矛盾；判例表豁免可被描述性文字绕过；含 `&` 键漏判 | 整体迁入 Rust `sep termbase writeplan-check`（`tbx::parse` 自带解码，直查判例表）；过渡期统一参数解析、补 XML unescape、`hasNote` 改读判例表键集 | 设计裁定/后置（WIP 文件仅记录不改） |
| SEP-061（WIP-06） | 中 | WIP 未跟踪；`p13_classify_polysemy.js:30-34,110`；`p13_review_sheet.js:22-26,92` | 两者有 `path.resolve` 的 ROOT 前缀检查、声明只读不改 TBX（正向）；但读无 sha／时间戳校验的 `state/relations-full.tsv` 旧快照，口径与 WIP `relations.rs` 冲突；`readTsv` 按 `split('\t')` 映射不校验列数，尾缺列 `?? ''` 补空掩盖错位，不处理 BOM | 人审材料与当次计算不同源，上游列错位静默传播 | 并入 Rust 只读子命令（`relations` 加 `--classify-polysemy --out-dir`）复用同次 `poly` 计算与 D1／D3 行同源产出；一次性草稿按 Tier C 留档，不入长期门禁 | 设计裁定/后置（WIP 文件仅记录不改） |
| SEP-062（JS-03） | 中 | 1258da7a；`rules/05/rust-engineering.md` R8；`checks/python_zero.rs`；`ci-workflows.md:34`；`codeql.yml` | 方案：R8 增补禁止新增非 Rust 可执行脚本语言（`.py`／`.js`／`.mjs`／`.cjs`）作 Tier A／B；为现有 28 个 JS／MJS 建冻结清单（path、sha256、category）；`python-zero` 泛化 Rust `script-policy`（遍历∪`ls-files`、冻结 sha 校验、活跃文档扫 `node`／`bun run *.js` 且不误伤 `bunx markdownlint-cli2`）；`ci-workflows.md` L34 修正 Node 用途；写明 R7 白名单只管 CI action、不构成战役脚本语言许可 | 规则盲区持续，非 Rust 脚本持续新增无门禁 | 按上述逐项以 ADR 落地，保留 `python-zero` key 向后兼容 | 整改中（分支 wp/sep1..3，待合并后按 implementation-log 回填 SHA；规则修订随 ADR） |

## 四、低（1 条）

| 统一编号（原编号） | 严重度 | 位置 | 证据摘要 | 影响范围 | 修复建议 | 处置状态 |
| --- | --- | --- | --- | --- | --- | --- |
| SEP-063（DG-06） | 低 | 1258da7a；`CITATION.cff`；`NOTICE`；`LICENSES/`；`DEPENDENCIES.md`；`tools/hooks/{install.sh,pre-push}`；`.gitbook.yaml`；`.editorconfig`；`.gitattributes` | 核对结论：`CITATION.cff` 结构完整（许可范围见 SEP-030）；`NOTICE` 4 条清晰、`LICENSES/` 含两许可；`DEPENDENCIES.md` 16 依赖＋proptest 名称全部出现；`tools/hooks` 为纯 bash，`pre-push` 跑 `cargo fmt --check` 与 `clippy -D warnings -D unsafe_code`、注释写 31 门，`install.sh` 需手动运行才生效；`.gitbook.yaml` 与 ADR-0056 一致且 `en/.gitbook.yaml`、`en/SUMMARY-en.md` 已入库；`.editorconfig` 与 MD009 `br_spaces` 协调；`.gitattributes` 强制 LF，两个 SVG 设 `-text` 保钉哈希，`*.py` 保留 `eol=lf` 为冻结 463 件 | 核对为合规，仅记录；单点小项随 SEP-030 处理 | 无需改动；`CITATION.cff` 许可表述随 SEP-030 处理 | 设计裁定/后置（合规核对记录，无待改项） |

## 五、信息（1 条）

| 统一编号（原编号） | 严重度 | 位置 | 证据摘要 | 影响范围 | 修复建议 | 处置状态 |
| --- | --- | --- | --- | --- | --- | --- |
| SEP-064（WIP-07） | 信息 | WIP 五文件与未跟踪文件；`.github/workflows/checks.yml`；`rules/06:28`；`ci-workflows.md:24,29` | 综合评估：WIP 接线形式上通过 `jobs_match_gates_exactly` 键集测试；新增 `rust-live` 使门数 31→32 且 CI 矩阵无工具链冷编、无缓存；`python-zero` 不查 `.js` 故 3 个新 JS 不会令其变红；`relations` 退化为 0 不被现有 `cargo test` 断言拦住；加门未同步 `ci-workflows.md`、`rust-engineering.md` R4 说明与 `CHANGELOG.md`；WIP 预构建 `state/sep.exe`（Dec 30 05:28）早于 `relations.rs` 修改，不能代表新源码 | 作为 WIP 综合影响与排期参考 | 处置顺序：① WIP 先备份到安全分支或补丁（由主会话决定）；② 多义规则回炉并顺手修 SEP-044；③ H1–H4 预检迁 Rust，3 个未跟踪 JS 不提交入库（或仅留 `script/` 一次性草稿）；④ `rust-live` 不进门禁矩阵，放 `tools/hooks/pre-push` 或 `rust.yml` | 设计裁定/后置（WIP 文件仅记录不改） |

## 六、台账使用说明

- 本台账 64 条统一编号覆盖两名子代理 69 条原始发现；`SEP-001`–`SEP-064` 不跳号。高／致命 36 条（含 1 条致命）为分册二方案与整改优先级的主要输入；中 26 条、低 1 条、信息 1 条可按主题批量整改。
- 与主代理裁定纠错的关系：本台账只收录 SEP-CN 仓内 `sep-core`、CI 与工程治理发现，不重复分册三的壳仓、主题仓与平台侧条目；凡分册三“主代理已裁定纠错”涉及的结论（如 `.well-known/security.txt` 根因、`poll-upstream.sh` 窗口设计、主题模板机制、无 Vercel 部署、平台设置已执行），以分册三为准。
- 处置状态复核：所有“整改中”条目在分支合并后按 implementation-log 回填提交短 SHA；“设计裁定/后置”条目再次触发时按对应依据（WIP 仅记录、ADR-0134／ADR 修订另批、合规核对）重新排期。

