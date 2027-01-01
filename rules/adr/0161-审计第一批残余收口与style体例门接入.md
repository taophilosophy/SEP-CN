# 0161. 审计第一批残余收口与 style 体例门接入（SEP-037／004／051／054／055／012）

accepted | 2027-01-01

## 背景

089／090 全面审计经多轮续修后，用户批准继续收口第一批 6 项影响检查器或构建可靠性的残余：SEP-037（退出码裸字面与 `errors` 契约）、SEP-004（`check_archive` 读错吞没与周净构 4 周机检）、SEP-051（`clean` 扫描 IO 静默）、SEP-054（可复现构建与 `build.target`／路径剥离）、SEP-055（`cargo-deny` 版本、`DEPENDENCIES.md` 落位、`cargo tree -d` 判据）、SEP-012（`sep check style` 未进 `--all`／CI）。

SEP-012 原裁定口径（089 修复建议）要求“纳入 `--all` 前先清零存量并经 ADR”；ADR-0110／ADR-0149 的路径与渐进替换安排亦需以追加小节衔接。本 ADR 为上述收口的裁定与验收边界。

标准对标参照（已登记于 `rules/standards.json`，条款级对标不认证）：ISO/IEC 25010:2023（可靠性／容错，工具质量域）、ISO/IEC 5055:2021（输入与错误处理健壮性）、SLSA v1.0（构建可复现与出处）、SPDX 3.0.1（供应链清单）。

## 决策

1. **SEP-012：`style` 体例门接入 `--all` 与 CI 门禁矩阵**
   - `pairs` 门保持 `state/sep check pairs --gate --all` 不变；新增独立门键 `style`，名称“译文体例”，CI 运行串 `state/sep check style --all`。
   - `sep check style --all` 的作用域为 **词条文件集合**：`zh/<单字符小写字母或数字>/**` 下的 `.md`（复用 `pairs::collect_all`，目录读取／目录项 IO 错误 fail-closed 归 `EXIT_DATA_ERROR`(3)，空集拒绝判绿）。该作用域天然排除 `zh/SUMMARY.md`、`zh/PROGRESS.md`、术语表渲染件 `zh/shu-yu-biao.md`／`zh/ren-ming-biao.md` 及 `zh/guan-yu/`、`zh/qian-yan/`、`zh/fang-fa-lun/` 等非词条说明／日志／退役目录。
   - 存量实测：词条集合初测仅 `zh/d/digital-art.md` 第 19 行 1 处 `no-text-fence`（上游 ASCII 兔子图 ` ```text ` 照录）。依 `rules/02`“禁止 `text` 作为语言标注、无语言标注 ` ``` ` 兜底”改为无语言标注 ` ``` `（与任务账本 `step2` 一致，代码内容不动，属单点体例修正，非批量机械改写）。
   - 非词条说明页与根级生成物的存量体例问题（`ren-ming-biao`／`shu-yu-biao` 的表格间距、`guan-yu`／`qian-yan` 说明页等）不纳入本硬门，避免为入门禁批量改写生成物或说明页；后续如需治理另行立项。
   - `--connector-scan` 保持告警级预检（warnings 不计退出码），不随 `--all` 开启。显式路径用法 `sep check style <路径>...` 行为保持兼容；`--all` 与显式路径互斥（clap `conflicts_with`）。
2. **SEP-037：退出码常量化与 `errors` 契约补全**
   - `sep-core/src` 内全部 **46** 处 `Envelope::new` 数字退出码字面量（含 `2`／`3` 及少量 `0`／`1`）统一改为 `crate::EXIT_*` 常量，数值不变，因此不影响 golden 期望与既有外部脚本。
   - 补齐非零 envelope 的 `errors`（ADR-0149 §5）：`citations_ledger` 的 `run_mirror`（缺正本）与 `run_check`（有问题项）补 `Diagnostic`（保持既有测试锁定的 `EXIT_VIOLATION` 退出码与 `data` 形状不变）；`v2::run` 与 `v2::score_file` 判据未过时亦写 `errors`。
   - 缺输入退出码统一：`roundtrip-drift` 文件不存在（`NotFound`）归 `EXIT_INPUT_MISSING`(2)＋`E_INPUT`，与 `summary` 缺 `zh/SUMMARY.md` 返回 2 对齐；文件存在但 JSON 非法归 `EXIT_DATA_ERROR`(3)＋`E_PARSE`，读写失败归 3＋`E_IO`（原先一律 3＋`E_INPUT` 且把 divergence 解析失败混作漂移已一并更正）。`style` 文件 `E_READ` 由 2 更正为 `EXIT_DATA_ERROR`(3)（`E_INPUT_MISSING` 仍为 2）。
   - ADR-0149 §4 的“渐进替换”在 089 SEP-037 残余收口授权下提前完成：新增集成测试 `sep-core/tests/exit_code_contract.rs` 静态扫描 `sep-core/src/**`（支持跨行调用、剥离注释），发现任何纯数字 `Envelope::new` 第二参数即测试失败，防止回潮。
3. **SEP-004：归档 IO fail-closed 与周净构 4 周机检**
   - `v2.rs::check_archive` 不再 `std::fs::read(...).unwrap_or_default()`：读取失败（如路径为目录、权限或句柄 IO 错）直接报 `{typ} 读取文件失败…` 错误项，即使清单 `sha256` 恰为空字节摘要也绝不判绿。
   - 新增独立子命令 `sep check netbuild`（`sep-core/src/checks/netbuild.rs`，不进门禁矩阵，免联网／CI 依赖阻塞本地 `--all`）：
     - 数据源：默认读 GitHub REST API `repos/<repo>/actions/workflows/netbuild-weekly.yml/runs?branch=main&status=completed&per_page=100`（令牌取 `GITHUB_TOKEN`／`GH_TOKEN` 环境变量，不回显令牌；URL host 固定 `api.github.com`，`--repo` 白名单字符校验防注入）；或 `--runs-file <JSON>` 离线读取（支持 API 对象或数组；对象缺 `workflow_runs` 数组报 `E_PARSE` exit 3，不当 0 次运行处理）。
     - 统计范围：`head_branch == "main"`、`status == "completed"`、`event ∈ {schedule, workflow_dispatch}`；按 UTC 周一锚点分周，每周取 `(run_started_at/created_at, id)` 最大的最新 run 为准（重跑变红不算绿周）。
     - 连续绿周 `consecutive_green_weeks` 从最近一个有完成 run 的周往回逐周（周起始日差恰 7 天）累计，缺周或失败周即断。
     - 判定与退出码（`weeks` 默认 4）：
       * `failing`（最近活跃周最新 run 非 success）或 `stale`（距最近完成 run 超过 8 天）：报告模式与 `--strict` 均 exit 1；
       * `accumulating`（`0 < streak < weeks`）或 `no-runs`：报告模式 exit 0 并附 `W_NETBUILD_*` 告警（`stable_4w=false`），`--strict` exit 1；
       * `stable`（`streak >= weeks`）：两种模式均 exit 0，`stable_4w=true`。
   - `netbuild-weekly.yml` 接入：权限补 `actions: read`；在第二次净构后运行 `sep check netbuild --weeks 4`（报告模式）写入 step summary 并按其 rc 退出；工作流文件注释明确禁加 `actions/cache`。
   - 修正 `netbuild-weekly.yml` 实测潜在脚本缺陷：首次与第二次净构原以相对路径 `sha256sum target-netbuild/release/sep` 取哈希，而第二次步骤 `cd sep-core` 后该相对路径不存在（在 `bash -e` 下必失败）；统一改用绝对路径 `"$CARGO_TARGET_DIR/release/sep"`。
   - 口径边界：机检载体就位不等于已达“连续 4 周稳定”；4 周须由真实定时／手动周净构逐周积累，`--strict` 供达标认证。
4. **SEP-051：清理器扫描 IO 错误显式化**
   - 非缓存清理 `scan_children`／`handle_dir`／`collect`：`read_dir`、目录项、`symlink_metadata` 错误全部收集到扫描错误列表（去除 `.flatten()` 静默丢弃），并入 `clean` 的 `issues`，`clean` 有扫描 IO 错误时返回 `EXIT_DATA_ERROR`(3)＋`E_READ`（无 IO 错误时退出码与 `data` 字段完全不变，兼容 `clean_check` golden）。
   - 缓存清理 `expired_files` 改为返回（文件列表，错误明细）：`read_dir`、目录项、`symlink_metadata`、`modified()` 错误均显式收集。干跑统计阶段计入 `CacheTarget.scan_errors`（并入 `W_CACHE_SCAN_ERRORS` 告警，并新增前 20 条错误明细告警，按 ADR-0147 保持扫描告警不阻断退出码）；`prune_expired`（`--go` 实际删除）把扫描错误并入 `failures`，返回非零。
   - 缓存预扫描（`.vitepress`、`nested_mimosa_dirs`、根 `canonicalize`）同样收集 IO 错误进告警；候选目标 `symlink_metadata` 非 `NotFound` 错误、`canonicalize` 失败（标 `canonicalize-failed` 不清理）、rust-target 子目录 `dir_usage` 错误全部显式计入扫描错误。
   - 空目录回收提取 `remove_empty_dir`：**仅豁免 `ErrorKind::DirectoryNotEmpty`**（并发写入的新文件须保留），其余 `remove_dir` 错误一律写入 `failures` 并报告非零。
5. **SEP-054：可复现构建参数与 target 三元组防漂移**
   - 根 `Cargo.toml` `[profile.release]` 启用 `trim-paths = "all"`（Cargo 1.101 实测支持；自动剥离工作区及依赖嵌入路径，无需硬编码机器绝对路径）。
   - `.cargo/config.toml` `[env]` 增加 `SOURCE_DATE_EPOCH = { value = "1767225600", force = false }`：由 Cargo 传给 rustc 与 build script／C 依赖编译，本地与全部 CI 默认生效，调用方可覆盖；`netbuild-weekly.yml` 原有显式设置保持一致。
   - 显式 `--remap-path-prefix` 落在 `netbuild-weekly.yml`（全步骤经 `$GITHUB_ENV` 写入 `RUSTFLAGS`）与 `release.yml` 的 Linux 构建（工作区映射为 `/sep-src`、cargo home 映射为 `/cargo-home`）。Windows 腿不覆写 `RUSTFLAGS`，以免覆盖 `.cargo/config.toml` 中 `target.x86_64-pc-windows-gnullvm.rustflags` 的 `-Wl,/Brepro`（Windows 已由 `trim-paths`＋`/Brepro` 覆盖路径与时间戳）。
   - **不在共享 `.cargo/config.toml` 设 `build.target`**：实测 `CARGO_BUILD_TARGET`／`build.target` 会使产物落入 `target/<triple>/release/`，破坏现有全部脚本与本地约定的 `sep-core/target/release/sep` 路径；且跨平台共享配置固定 gnullvm 会使 Linux CI 交叉编译 Windows 目标。替代硬约束：
     1. CI 各构建腿显式断言 `rustc -vV` 的 `host` 等于该 OS 预期三元组（Windows `x86_64-pc-windows-gnullvm`、Linux `x86_64-unknown-linux-gnu`），不符即失败（覆盖 `rust.yml`、`checks.yml` plan、`release.yml` build、`netbuild-weekly.yml`）；
     2. `exit_code_contract.rs` 编译期测试断言在 `target_os = "windows"` 下 `target_abi == "llvm"` 且 `target_env != "msvc"`（同时拦截 msvc 与 GNU gcc 目标）；
     3. `.cargo/config.toml` 注释说明不设 `build.target` 的理由，R2.5 本机默认 host 为 gnullvm 的规则不变。
6. **SEP-055：`cargo-deny` 版本、`DEPENDENCIES.md` 落位与重复版本判据**
   - `cargo-deny` CI 安装统一钉 `0.22.3`（`rust.yml`、`netbuild-weekly.yml`），与本机 `cargo-deny 0.22.3` 一致（2027-01-01 经 GitHub API 核实 `0.22.3` 为当前最新 release，发布于 2026-12-03）。`DEPENDENCIES.md` 删除“本地版本可不同”表述，约定升级须本机与 CI 同提交。
   - `DEPENDENCIES.md` 按 ADR-0110 §1 原文迁入 `sep-core/DEPENDENCIES.md`（修正实现自根目录落位造成的偏差）：同步 `rules/01` 根职责表与 `sep-core/` 行说明、`rules/layout.json`（`path=sep-core/DEPENDENCIES.md`、`index=sep-core/README.md`）、`REUSE.toml`（根路径移除，由既有 `sep-core/**` 覆盖）、`python_zero.rs` 的活跃文档清单（改列 `sep-core/DEPENDENCIES.md`）、`rust.yml` 注释与 R3.1 路径。`academic.rs` 的 `EXCLUDE_FILES` 按文件名匹配，无需改。
   - 废止裸 `cargo tree -d` 判据（其 dev 依赖如 proptest 的 `bit-set`／`bit-vec` 恒非空）：重复版本硬判据统一为 `cargo deny --locked check bans`（`deny.toml` 已 `multiple-versions = "deny"` 并配 `skip` 白名单）；`cargo tree -d --edges normal,build` 仅作人工排查辅助。同步更新 R3 判定器与 ADR-0110 追加小节。

## 后果

- 正面：`--all` 与 CI 新增真正的 `style` 体例门（门数以 `--list-gates` 实时输出为准），`style` 键名不再名不副实；退出码裸字面归零且有机检防回潮；归档读错与清理扫描 IO 错误 fail-closed；周净构具备可运行的 4 周机检载体并修正了原脚本必失败路径；可复现构建在路径剥离与时间戳上有统一默认；`cargo-deny` 本机／CI 同版，`DEPENDENCIES.md` 与 ADR-0110 一致。
- 成本与兼容：CI 矩阵增 1 个并行门禁作业（`style --all` 实测秒级完成）；release 二进制因 `trim-paths` 与 remap 哈希可能变化（须复测 ≤10 MiB 预算与 golden）；`clean` 正常无 IO 错误路径输出与退出码不变；`termbase-parity`／`golden` 行为不变。
- 未完成边界：周净构“连续 4 周”须等真实日历周积累后 `--strict` 认证；`zh` 非词条说明页与生成表的体例清理不在本批范围；Pillow 13.1.0 Dependabot 外部依赖跟踪与 089/090 第二、三批非本批条目继续按台账跟踪。

## 实跑补正（2027-01-02）

`netbuild-weekly.yml` 首次手动实跑（run `53169705323`／`53178024729`／`53185526051`）依次暴露三处落地缺陷，均已修正并留证：

1. **独立 target 目录须在检出树之外**：原 `CARGO_TARGET_DIR: ${{ github.workspace }}/target-netbuild` 在仓库根生成未登记目录（且未被 `.gitignore` 忽略），被 `junk` 门同时计入 tracked 与 read_dir 两路 `root_hits`（0→2），使黄金案例 `check_junk` 在周净构内红。已改为 `${{ github.workspace }}/../target-netbuild`（检出树外，`ab3979af`），并同步 `rules/05/ci-workflows.md`。
2. **历史稳定性判定不得反向锁死本 run**：在跑 run 自身 `in_progress` 不被 API 的 `status=completed` 计入，若历史判定 rc=1 直接使步骤失败，则任一次历史失败都会令此后每周 run 永远被判红（自锁）。修正为：工作流中该步骤对判定 rc=1（`failing`／`stale`／累积期）只写 step summary 与 `::warning::`、不以历史否决本 run；仅 `rc=3` 工具／数据故障或输出非法 JSON 才使步骤失败（fail-closed）。`sep check netbuild` 命令自身退出码语义与 `--strict` 认证模式不变（`ADR-0161` §3 仍以 `stable_4w` 作为宣称稳定的唯一机检口径，认证在独立调用中执行）。
3. **二次净构哈希绝对路径与权限**：见 §3（`$CARGO_TARGET_DIR/release/sep`、`contents: read`＋`actions: read`）；首次实跑已确认 fmt／clippy／release 构建／全量测试／golden／rustdoc／cargo-deny 0.22.3／第二次净构均通过。
