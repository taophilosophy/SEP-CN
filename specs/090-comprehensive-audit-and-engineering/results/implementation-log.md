# 090 实施记录（2026-12-31）

- 工作树：隔离 `C:/Users/ykla/Documents/SEP-CN-wt090`（分支 `audit090`，基点 `origin/main`＝`7754b39c`）；原工作区并发 WIP 未改动。
- 工具链：`rustc 1.101.0 (4fe83d837 2026-12-22)`、`cargo 1.101.0 (6b5fa4792 2026-12-16)`、host `x86_64-pc-windows-gnullvm`、`cargo-deny 0.22.3`。

## 1 基线复算（改动前）

- `cargo build --release --locked`：成功，27m25s；`sep-core/target/release/sep.exe`＝15,686,656 B（14.96 MiB）。
- `sep check --all --json`：初次因把临时日志留在工作树根目录，`layout`／`junk`／`golden` 红；移出后 `sep golden --json` 49/49 通过（cases 53／active 49／retired 4）。

## 2 改动清单（按工作包）

- W1 清理／缓存：`rules/clean-policy.json`（新，schema `sep-cn-clean-policy/1`）、`sep-core/src/clean_policy.rs`（新，`include_str!` 单源）、`checks/clean.rs`（策略化、`--force`、`outside[]`、`envelope.warnings`、tracked fail-closed）、`checks/junk.rs`（根 white list 修复＋`.screenshots` 规则＋策略一致性单测）、`cli/mod.rs`／`cli/ops.rs`（`--force` 接线）。
- W2 CI／构建：`.github/workflows/rust.yml`、`checks.yml`（registry-only 缓存＋完整指纹、`--locked`、体积报告与 warning、artifact/TBX fail-closed）、`netbuild-weekly.yml`（新）、`release.yml`（tag 校验、SBOM 范围、notes host/build）、`format.yml`（冻结面排除＋xargs）、`Auto-Assign.yml`（权限与触发）、`Cargo.toml`／`sep-core/Cargo.toml`（`[profile.dev] debug = 1`、`proptest` 上移）。
- W3 门禁／写入 fail-closed：`checks/{terms,citation_overlap,divergence,doc_shape,term_concepts,collision_parity,layout,en_source,qchain}.rs`、`task` 状态机（新目录）、`ledger.rs`、`campaign.rs`、`merkle.rs`、`mech_audit.rs`、`phase12.rs`、`specs_index.rs`、`summary_sync.rs`、`sync_guard.rs`、`xref`（新目录）、`assembly/{article,layout_extract,article_ledger_extract}`、`termbase/{tbx,md,render,write}.rs`、`compare.rs`、`convert_extract.rs`、`detect_updates.rs`、`fetch.rs`、`backfill.rs`（测试夹具）。
- W4 文档／规则：`rules/adr/0147-全量审计整改二与构建缓存周净构.md`（新）、`rules/adr/README.md`、`rules/README.md`、`rules/05/rust-engineering.md`、`rules/05/ci-workflows.md`、`rules/pipeline.json`（check_terms 承载体路径）、`CHANGELOG.md`、`sep-core/{README,SUPPLY-CHAIN}.md`、`specs/README.md`（重生成）。
- W5 结构：六个 >2000 行模块拆分为目录（`xref/` 7 部分、`task/` 4 部分、`checks/terms/` 4 部分、`checks/stages/` 4 部分、`assembly/reassemble/` 7 部分、`assembly/article_ledger_extract/` 4 部分）；内部项与固有 impl 方法默认 `pub(crate)`，`XrefCommand` 保留 `pub` 以满足 CLI 字段可见性。
- 090 规格产物：`specs/090-comprehensive-audit-and-engineering/{spec.md,plan.md,tasks.md,results/{audit-2026-12-31.md,implementation-log.md,spec-index-scan.txt}}`。

## 3 回归证据

### 3.1 格式、静态检查、测试

- `cargo fmt --all -- --check`：通过。
- `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`：通过（exit 0）。
- `cargo test --locked`：全部通过——lib 1,649 passed／0 failed；集成测试（a_group_evidence、d7_closure、e1_l1～e5_pool、golden、i31_alias、i33_l2、p02_collision_parity、proptest_merkle、proptest_termbase、term_collision_notes）逐套件 0 failed（合计详见终端日志）。
- 首轮测试暴露的 11 项失败均为夹具与新增 fail-closed 判据的冲突（空注册表夹具、缺 quotations.tbx 夹具、空台账语义），已补有效数据行/空 quotations.tbx 或修正断言；拆分后一轮 `repo_pipeline_is_green` 因 `rules/pipeline.json` 仍指旧路径 `checks/terms.rs` 而红，已更新为 `checks/terms/mod.rs` 后通过。

### 3.2 发布构建与体积

- 推送前变基到最新 `origin/main`＝`109927d6`（并发会话 en 渲染残留修复），无冲突；随后在最终树重跑：`cargo test --locked` lib 1,649 passed／0 failed、集成套件全过；`cargo build --release --locked` 成功（增量 8m54s）；`sep-core/target/release/sep.exe`＝15,778,816 B（约 15.05 MiB），仍超 10 MiB 预算约 50%。CI 已增体积报告与 `::warning::`；`cargo bloat` 裁剪方案与预算裁定列入后续（台账 D06）。

### 3.3 门禁与清理实测

- `sep check --all --json`（最终树）：`ok=true`、`exit_code=0`、`total=31`、`passed=31`、`failed=0`。
- `sep golden --all --json`：`cases=53`、`active=49`、`passed=49`、`failed=0`。
- `sep clean --cache --json`（干跑）：exit 0；`targets=2`（`sep-core/target`：4,808,349,345 B，超 4 GiB 预算，`over_budget=true`，`reason=flag-required`；`state`：flag-required）；`outside=[{name: cargo-registry, exists: true, bytes: 2,455,748,492, budget_bytes: 5,368,709,120, over_budget: false}]`；`envelope.warnings` 收到 `W_CACHE_OVER_BUDGET`。
- `sep clean --check --strict --json`：exit 0、`ok=true`、`targets=[]`、`issues=[]`。
- 工作流 YAML：PyYAML 14/14 解析成功（含新 `netbuild-weekly.yml`）。
- `cargo deny --locked --config ../deny.toml check`：advisories／bans／licenses／sources 全 ok。

## 4 提交、推送与远端 CI

- 提交：`a3489400`（整改主体）＋`8e9e4652`（证据回填），已 fast-forward 推送 `origin/main`（基点 `109927d6`）。
- 首轮 CI（提交 `8e9e4652`）：仓库一致性矩阵、Markdown、CodeQL、sonar、Scorecard 全 success；Rust 内核失败于 Rustdoc（拆分后 `assembly::reassemble` 模块文档仍用方括号内链引用已收窄为 `pub(crate)` 的 `Reassembler`／`reassemble_article`，`-D warnings` 报 private_intra_doc_links）。修复：文档改为纯代码格式（不加内链），本地 `RUSTDOCFLAGS=-D warnings cargo doc --no-deps --locked` 与 clippy 全过。
- 修复提交 `499c121f` 的 CI：Rust 内核（run 52834566201）、一致性矩阵（52834566263）、Markdown（52834566258）、Scorecard（52834566227）、sonar（52834566206）全 success；CodeQL（52834566129）因并发会话随后推送新提交 `2c036172` 被 concurrency 取消（非失败）。
- 最新 main `2c036172`（含本系列全部提交）CI 六项全 success：Rust 内核 52835175721、仓库一致性矩阵 52835175659、Markdown 52835175694、CodeQL 52835175719、OpenSSF Scorecard 52835175744、sonar 52835175613。本实施记录补充提交推送后的 HEAD CI 见 GitHub Actions main 最新结论。

## 5 089 中危 26 条逐条复核与 S2 第二轮整改（2026-12-31）

- 工作树：隔离 `C:/Users/ykla/Documents/SEP-CN-wt2`（分支 `wp/sep2-s2-fixes`，基点 `origin/main`＝`b8c4a900`；推送前变基到上游新提交 `dfe61069`，冲突仅 `catalog-drift.yml`／`rules/adr/README.md`，已按“保留上游顺序门取消＋保留本批 fail-closed”合并；退出码 ADR 因 0148 已被上游巡检 ADR 占用而改用 **0149**）；原工作区并发 WIP 未触碰；主体提交 `ad8da5e9`。
- 口径：089 01 分册中危共 **26 条**（标“整改中”23 条：SEP-037～050、051、052、054～059、062；设计裁定/后置 3 条：SEP-053、060、061）；“S2 类 21 条”属误记，已在 089 §6 与 `audit-2026-12-31.md` §3 更正。
- 复核方法：以 `origin/main` 代码与文档逐条对照 089 判据（只读静态＋实跑门禁）；下表“首轮”指 090 整改后状态，“本轮”指本次 S2 整改结果；残余如实记录。

| 编号 | 首轮复核 | 本轮处置与证据（残余） |
| ---- | ---- | ---- |
| SEP-037 | 未修 | **部分修**：新增 ADR-0149 退出码契约（0／1／2／3 语义、`E_PARSE` 归 3、禁新增裸字面）；`termbase/extract.rs`／`render.rs`／`write.rs` 的 TBX `E_PARSE` 改 `EXIT_DATA_ERROR`(3) 并改单测；残余：存量裸字面 2／3 与其它检查器字面量待逐个替换（ADR-0149 §4 记为渐进项） |
| SEP-038 | 未修 | **已修**：`bin/sep.rs` 改 `Cli::try_parse_from`：帮助／版本照常 exit 0；非法参数在 `--json` 下输出标准 envelope（`command=cli`、`E_USAGE`、exit 2），非 JSON 保持 clap 文本；线程启动失败与 panic 映射 exit 3；新增 `sep-core/tests/cli_usage.rs` 3 例 |
| SEP-039 | 未修 | **部分修**：`doc_size` 增 `run_with_paths`（显式路径不存在 exit 2、只扫指定文件）＋单测；`StandardsTable` `--check/--write` 冲突报 `E_CONFLICT`，删 `let _ = check`；残余：`jobs_match_gates_exactly` 仍只比键集（参数等价测试未补） |
| SEP-040 | 部分修 | **部分修**：首轮已修根白名单（`entries[].path` ＋ `letter_dirs` 仅单字符目录）；本轮 `rules/01` 根白名单表述改指 `rules/layout.json`（删 `ROOT_ALLOW`）；残余：`junk::PATTERNS` 仍只扫 tracked（未跟踪 `.log/.tmp` 依赖 `clean`／根白名单）、`layout` 读根失败仍返违例字符串而非 exit 3 |
| SEP-041 | 未修 | **部分修**：`quotes` 扫描改为已跟踪 ∪ 未忽略未跟踪 `.md`、冲突标记 `trim_start` 识别缩进、`ALLOW_FILES` 删除不存在的 `j/…`；`style` 引号配对深度跨行保持（合法跨行引文不再逐行误报，EOF 时收口报错）＋2 单测；残余：`sep check style` 仍未进 CI／`--all`（需先清零存量，另案） |
| SEP-042 | 未修 | **已修（主要）**：`split_link` 括号配对解析（含 `foo(1).md`）、`resolve` 限仓根（`../../`／反斜杠／绝对路径拒绝）、`norm_rel` 规范化键、`bad_names` 补 `..`／反斜杠／Windows 保留名／尾随点、`mu-lu-s-dedupe` 原子写并保留尾换行＋单测；存量实测 orphans=549、frontmatter=1、near_empty=1866，维持报告项不入 `hard`（已注代码与本节） |
| SEP-043 | 未修 | **已修**：`all.rs` `gates()` 注释改写为 `state/sep` CI 布局说明，移除 `tools/check_all.py` 与 `./sep` 旧述 |
| SEP-044 | 未修 | **已修**：`relations --out` 改 `atomic_file::write_atomic_str`（自动建父目录），写失败返回 `E_WRITE`／exit 3 不再假成功；＋2 断言单测 |
| SEP-045 | 已修 | 无需再动（R7.1 已扩四类） |
| SEP-046 | 部分修 | **已修**：`checks.yml` 的 `--unshallow` 仅在 `.git/shallow` 存在时执行；`ci-workflows.md` L7 门数表述首轮已改 |
| SEP-047 | 未修 | **已修**：`scorecard.yml` 补 `workflow_dispatch`＋`upload-sarif`（钉 `536ab0cf…` v4.39.7，category `scorecard`）；`sonar.yml` 删 `state/sonar-project.properties` 同步声明、job `continue-on-error: true`、PR 分支／基底经 `tr` 白名单后传参、S4790 排除更新到拆分后文件（`reassemble/{mod,part_1,part_2}.rs`、`article_ledger_extract/part_1.rs`）；`codeql-config.yml` 删 Python autobuild 旧注释 |
| SEP-048 | 部分修 | **已修**：`pins.yml` 未知标签改 FAIL；`catalog-drift.yml` 去 `fetch drift` 的 `|| true`（失败即红并触发 broken issue）与 `detect-updates` 的 `continue-on-error`；`en-roundtrip.yml` fidelity 保留真实退出码（`PIPESTATUS[0]`）；`SECURITY.md` Python 告警处置表标为历史快照并补现役 Rust 威胁模型；Auto-Assign 首轮已修 |
| SEP-049 | 部分修 | **已修**：`rules/06`／`CONTRIBUTING` 首轮已改；本轮修订宪法 v1.5（`.specify/memory/constitution.md` H1 表述改为本地 `--sync-headers`、CI 只校验，ADR-0024；Version 1.5.0／Last Amended 2026-12-31） |
| SEP-050 | 部分修 | **部分修**：R4.3 已去固定序号（首轮）；本轮 `CHANGELOG.md` 覆盖率门补记 →70%→80%（073-K2）、`.gitignore` 清退役 Node/Bower/Grunt/Next/Gatsby 模板并清空注释节；残余：`rules/05/rust-engineering.md` 等文档旧计数据抽核后未再发现 |
| SEP-051 | 部分修 | 残余（未改）：`expired_files`／`scan_children` 对 IO 错静默 `continue`、`prune_expired` 的 `let _ = fs::remove_dir`（主缺陷 `deleted` 与失败明细首轮已修） |
| SEP-052 | 部分修 | 残余（未改）：`--state`／`--script`／`--artifacts`／`--class` 别名未加（现行为 `--include-state`／`--include-script`／`--include-site`，已在 ADR-0111 表 1 注记） |
| SEP-053 | 后置 | **记录**：ADR-0134 增 2026-12-31 复核注记（1.101.0 工具链按 R2.4 回退保留、`PATH` 的 `.llvm-shim` 死项待用户本机清理、R2.5 判定口径改为 `where cl`＋`rustc -vV` host＋config linker）；不改本机环境 |
| SEP-054 | 部分修 | 残余（未改）：`.cargo/config.toml` 无 `--remap-path-prefix`、`SOURCE_DATE_EPOCH` 仅 `netbuild-weekly.yml` 固定、未设 `build.target` |
| SEP-055 | 大部分修 | 残余（未改）：CI `cargo-deny@0.22.2` 与本机 0.22.3 不一致；`DEPENDENCIES.md` 仍在仓库根（ADR-0110 写 `sep-core/`） |
| SEP-056 | 部分修 | **补修**：`golden.rs`／`proptest_merkle.rs`／`proptest_termbase.rs` 补 `#![forbid(unsafe_code)]`（现 14／14 集成测试齐全）；大模块拆分与 `lib.rs` 导出收窄首轮已做 |
| SEP-057 | 部分修 | **补修**：`rules/layout.json` entries 增 `target` 且 `rules/01` 目录职责表同步；`tools.md` 删写死的“10 单测”；`.screenshots` 首轮已入 clean-policy 与 junk |
| SEP-058 | 部分修 | **补修**：ADR-0111 增带编号“表 1”（kind／路径／预算 MiB／保留期／方式／开关）并注明 `clean-policy.json` 为机器单源；`clean.rs` 直接持 `ClassPolicy` 的预算与保留期，删未知 kind 的 1 MiB／7 天兜底（`require_class` 缺类即报），clean-policy 单测断言未知 kind 无兜底 |
| SEP-059 | 未修 | **已修**：外部核证 GB/T 38674-2020：全国标准信息平台显示 2025-12-08 复审结论“继续有效”，快照 `results/c83-samr-snapshot-2026-12-31.md`；`standards.json` C83 更新状态与 checked、C29/C31/C38 状态改纯“现行”并把待核移入 `note`、S07 改指 `release.yml` SPDX 3.0.1（旧 CycloneDX 桩仅存档）、`rules/10`／`rules/README.md`／`engineering-standards-matrix.md`／`ci-workflows.md` 同步；`standards` 门增 V6（cited `source/checked` 必填）、V7（status 不得同时含待核与现行/废止）、V8（adopted 本地路径存在，逐段前缀匹配）＋反例单测 |
| SEP-060 | 后置 | 维持只读（WIP `i_c_writeplan.js` 未入库） |
| SEP-061 | 后置 | 维持只读（p13 JS 未跟踪） |
| SEP-062 | 未修 | **部分修**：`rules/05/rust-engineering.md` 增 R8.5（禁新增 JS/MJS/CJS；JS 冻结清单＋sha256；活跃文档禁 `node`／`bun run` 跑 JS；`bunx markdownlint-cli2` 不误伤；R7 白名单不构成脚本语言许可）；生成 `results/js-history-manifest.tsv`（35 件，path／sha256／category）；`python_zero` 扩展 `tools_js`／`specs_js_outside_frozen`／`js_sha_mismatch`／活跃文档 JS 调用扫描＋2 单测；残余：门禁键名仍为 `python-zero`（向后兼容，未另立 `script-policy`） |

### 汇总（本轮结束后）

- 中危 26 条本轮结束状态（逐条见上表，不再以粗分组自报“21 条”）：**已修 13**（SEP-038、042、043、044、045、046、047、048、049、056、057、058、059）；**部分修 8**（SEP-037、039、040、041、050、054、055、062）；**残余／环境记录／后置只读 5**（SEP-051、052 残余；SEP-053 环境记录；SEP-060、061 后置只读）。13＋8＋5＝26。（2026-12-31 全量复核更正：SEP-045 因 `ci-workflows.md` 缺逐 action 理由表改记部分修，最终为已修 12／部分修 11／环境记录与后置 3，见 `recheck-addendum-2026-12-31.md` §1.1。）
- 回归证据（2026-12-31，隔离树 `wp/sep2-s2-fixes`）：`cargo fmt --all -- --check` 通过；`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 通过；`cargo test --locked` 全过（lib **1658 passed／0 failed**，集成套件 golden 5／proptest_merkle 1／proptest_termbase 4／cli_usage 3／term_collision_notes 6 等全部 0 failed）；`cargo build --release --locked` 成功；`sep golden --all --json` 结果 `cases=53／active=49／passed=49／failed=0`（rc=0）；release 二进制快跑门禁 `check summary`／`layout`／`junk`／`standards`／`standards-table --check`／`python-zero`／`quotes`／`doc-size`／`doc-shape`／`v2`／`stages`／`mulu`／`en-patches --strict`／`divergence`／`citation-overlap`／`collision-parity`／`term-anchor` 全部 rc=0，`sep clean --check --strict` rc=0；实测 `sep check --nonexistent-flag --json` rc=2 且 stdout 为 `E_USAGE` envelope、`sep check doc-size README-does-not-exist.md` rc=2、`sep check standards-table --write` 重生成 `rules/README.md` 后 `--check` rc=0。**变基到 `dfe61069` 后复跑**：`cargo test --locked` lib 1658 passed／0 failed，集成套件全过；`sep golden --all --json` 49／49（rc=0）；快速门禁（summary／layout／junk／standards／standards-table／python-zero／quotes／doc-size／doc-shape／v2／stages／mulu／clean --check --strict）全部 rc=0。
- 主体提交 `ad8da5e9`（已推送 `origin/main`，记录提交 `4e64d703`）。
- 远端 CI（2026-12-31，main `4e64d703`）六项全 success：Rust 内核（sep-core）run `52892963326`（12m56s）、仓库一致性门禁（矩阵）run `52892963551`（7m13s）、CodeQL run `52892963390`（6m18s）、sonar run `52892963396`（2m40s）、Markdown 格式 run `52892963627`（3m34s）、OpenSSF Scorecard run `52892963640`（2m42s）。

## 6 全量复核补遗（2026-12-31）

- 基点：`origin/main`＝`7dd5e171`（隔离工作树 `SEP-CN-wt3`）；对照 089 64 条与 090 85 条逐条复核当前代码／规则／工作流，并在隔离树复跑 `cargo test --locked`（库 1658 通过、0 失败，集成套件全过）。
- 产物：`results/recheck-addendum-2026-12-31.md`（总账、089 逐条最终状态、090 状态勘误、补遗新增发现 N0–N4、待批准事项）。N0：`7dd5e171` 新增 `rules/reference/translation-methodology/` 后 `sep check python-zero` 命中 14 处 Python 调用，本地 rc=1、远端矩阵 run `52903206942` 的“零 Python 防复发”作业失败，main 当前红。N4：`release.yml` 的 ref／tag 校验步骤排在 Checkout 之前，无 `.git` 时 `git ls-remote` 必失败，会阻断全部 tag 发布（D01 回归）。两项均需先修。
- 结论：089 已修 15／部分修 30／开放 10／设计裁定·环境·合规记录 9；090 已修 28／部分修 23／开放 31／记录 2／完成 1。090 台账 A11、B03、B06、B19、C14、D01、D11、D12、D13、D15、E01 状态已按补遗 §3.1 勘误；实施记录 §5 的中危汇总已加更正注（SEP-045 改部分修，12／11／3）。

## 7 补遗批准项落地（2026-12-31，用户“复核后全部批准”）

- 工作树：隔离 `C:/Users/ykla/Documents/SEP-CN-wt3`（分支 `wp/audit-full-fix`）；上游并行会话在期间持续推进 `origin/main`（`c658a38f`、`33e7f870`、`81226c75`、`c54bfc21`、`8b7c7707` 等），每批推送前 `fetch/rebase`；原工作区未触碰。
- 提交序列（均已推送 `origin/main`，当前 HEAD 见 git log）：
  * `54c727d0`：N0（`python-zero` 豁免第三方 `rules/reference/**`，补规则例外与回归测试）与 N4（`release.yml` 校验步骤移到 Checkout 之后，恢复 tag 发布链）；落盘 `recheck-addendum-2026-12-31.md`、090 状态勘误与 089 指针说明。
  * `426609ed`：一批检查器——SEP-016 golden 退役缺理由判失败／回放比对 warnings／shape 数组路径全元素；SEP-017 term-anchor 忽略环境变量、阈值 0 合法仅拒负值、有效解析数实算；SEP-019/040 doc-size 扫描目录与精确豁免／rules 编号阈值；junk 覆盖未跟踪；layout IO 失败 exit 3；citation/divergence/phase12/style 崩溃与 fail-closed 修补；SEP-009/039 term-concepts `--strict`、style 键改名 pairs 与参数等价测试。
  * `3ce46dfd`：二批——images 报告与 golden 回放隔离／写错、golden 回放命令白名单与 RAII、python-zero 未跟踪扫描、terms 显式 `--write-reports`、`termbase-parity` 入门禁、TBX 写库改 `File::try_lock` OS 句柄锁。
  * `608d2351`：SEP-010/011 fidelity——baseline↔en 双向缺失阻断、html 源缺失硬阻断、正文词元序列比对（脚注/参考文献按词元多重集，兼容转换搬移）、数学不对称转软告警；同步 `check_fidelity_deep` 金样。`cargo test --locked --lib` 1668 passed。
  * `2b3313b2`：SEP-022/023 与 N3——`images`／`qchain` 默认只读（仅显式 `--out` 落盘）、divergence carry 冲突件/快照/回滚全原子写并显式 `E_WRITE`/`E_ROLLBACK`；规则文档同步。
  * `618d865f`：SEP-018/062——`python-zero` 活跃面纳入 `specs/<NNN>-*/{spec,plan,tasks}.md`、支持 `python -c` 与 Windows `py` 启动器、新增历史规格冻结清单 `results/legacy-spec-python-docs.tsv`（36 件，未登记新规格不豁免）；R8.4 同步。
  * `761c338d`：SEP-030／D15／SEP-036——停用归档 `p02_apply_blank.js`（执行即退出 2，禁止写库；JS 冻结清单 sha256 同步）；`CITATION.cff` 改多许可数组、`REUSE.toml` 拆分 `public/symbols/**` 第三方图标、新增 `LICENSES/LicenseRef-ThirdParty-Icons.txt` 与 NOTICE/README 归属说明。
  * `a861c2f0`：090 B04/B07/B14/B15——空 SUMMARY／mulu／空候选池拒绿（数据错误）、`adopted` 缺 id 判失败、doc_shape 目录读取错误入硬问题。
  * `7d92d6dd`：090 C01——`termbase::write::save` 写后自检失败自动回滚原快照（失败并入 `E_ROLLBACK`）；SEP-028 文档侧将术语登记流程统一为 TBX 唯一机器载体＋`sep termbase render` 视图。
  * `e313d971`：090 D12——`pins.yml` 增 `with.ref` 40 位小写 hex 校验；`rules/05/ci-workflows.md` 登记校验口径；090 实施记录同步。
  * `b37fe89b`：B10 `check roundtrip-drift` 在 `changed=true` 时返回 `EXIT_VIOLATION`＋`E_DRIFT`，新增 `--report-only`（`en-roundtrip.yml` 报告模式）；C08 TBX 解析拒绝重复/多 source 语言；C21 `validate` 覆盖全部字符串字段 XML 字符检查；C07/C09/C15 `analysis`／`extract`／`journal_migrate` 读错显式失败、报告原子写与目录失败显式报错；A16 assembly thread-local 状态 RAII 守卫与全 skipped／空输入拒绿；B17 `catalog-network` G5 读错/空快照/缺基线显式失败；C13 provenance `script` 改为 `sep termbase grade`／`prescreen`；同步相关金样与单测。
  * `eacba624`：A18 `journal::append_event` 用标准库 `File::lock` 跨进程文件锁包住读—算—追加—读回校验；A15 article-ledger DL 匹配失败回退不污染 used；A08 layout skeleton 写入后清理未在本次写入的旧 `.html`；B04（续）summary `walk_orphans` 读取错误阻断（`EXIT_DATA_ERROR`）；A12 task 回滚失败并入错误信息。
  * `e8e7901e`：CI 运行器统一钉 `ubuntu-26.04` 并补齐 job 级 `timeout-minutes`（全部 workflow、`gates.rs` 映射、`rules/05/ci-workflows.md` 基线、ADR-0134 与变更日志）。
  * `8150d6d4`：B11／SEP-013（部分）——images 检查补引用式／快捷引用图片与 HTML `<img|source srcset>` 解析、`norm_ref_label`、两条回归测试；缺 `en/assets` 不再静默 skip。
  * 2027-01-01（本批）：D09 收口——`rules/05/ci-workflows.md` 增“Action 白名单逐项理由与替代”表，覆盖全部 18 个 action 仓库／20 个钉版 action 规格（初记 20／21 已按实际调用复核校正；使用面、理由、替代表与裁定）；`rules/05/rust-engineering.md` R7.1 补 `download-artifact` 与 `github/codeql-action` 子项，指向逐项表；`audit-2026-12-31.md` D09／D12／D15 状态改为已修。
  * 2027-01-01（复核续修三）：B12 缺 `zh_docs` 文档类任务硬失败（`daily-check` 仅非文档 kind 豁免，`glossary-maintenance` 兼容旧 `zh_doc`）；B19 layout 顶层/子目录 `read_dir` 与条目读取错误入硬 issue；B16 `en-integrity --all` 目标并集含未登记 html 目录（排除 `assets`／`_catalog`）、目录与页面读错硬报；A19 `fetch::entry::upsert` 用 `baseline/entries.json.lock` 独占锁并锁内重载账本（`.gitignore` 忽略锁文件）；A20 `sync status` fetch 失败返回 `EXIT_GIT`/`E_SYNC`；C05/C11 harvest 缓存记 `source_sha256`＋`corpus` 并校验、`--docs` 限 corpus、子集 freq 取 max、登记册解析/空表显式失败；A06 `ledger migrate` 保留 `review`/`model`/`prompt_sha256`/`terms_sha256` 与 `params.model`、记录原 YAML SHA-256、已存在 JSONL 须 `--force`，ledger 原子写委托 `atomic_file`；A17 xref `dim_edition_traceability` 非法版次不给分且全子项无源返回 `absent`；C20 遗留 TBX 导出补 profile/encodingDesc/key 与属性转义，主 `tbx::parse` 可接受并全部原子写；SEP-028 `source_desc` 与 `term-concepts`/`relations` 默认源切 TBX（保留显式 MD／旧夹具兼容），重写 `terms.tbx`／`persons.tbx` 头并同步 `tbx-profile.md`；images sha 读取失败不再 `None==None` 放行；B09 `collision-parity` 改用 `tbx::parse`（校验 profile）并按中文主形排除 META_TRANS 聚合当前撞形组，与 D3「现行」双向核对（新增 `E_PARITY_TBX_COLLISION_UNDECLARED`／`E_PARITY_D3_STALE_CURRENT`），单测补宿主优先级与撞形聚合。
  * 2027-01-01（复核续修五）：A10 `atomic_file` 抽出 `stage_atomic`／`commit_staged`（唯一临时名＋`create_new`＋fsync＋拒绝链接目标），task clear／回滚与 assembly codec 写盘统一委托并保留多文件回滚与读回自检；B05 `check --all` 的 academic 改 `strict=true`，文档读失败、目录遍历失败、任务目录缺失、任务 JSON 不可读／损坏、baseline 未命中或 pubinfo 不可解析全部升硬错误（新增 2 单测）；B01 pairs gate 仅 `ex-04/tr-02/tr-03/tr-04` 明示在途态降告警，`GATE_STATES` 扩至 rv-01..rv-09＋sg-01..sg-03＋done，其余状态与任务 JSON 缺失／不可读／损坏一律 fail-closed 计硬拦（`unverifiable_task`），`--all` 在各单字符目录下递归收集并传播目录错误；A04 `xref align` 按英文节号写入 `zh_heading` 且 `paragraph-count` 改用真实中文段数；A09 `src_fetch` NOPARAS 先 `retain` 去重、manifest 写失败回滚本轮分片新旧内容；A13 en／zh 读失败显式入 `failed`，`read_jsonl_strict`／`parse_jsonl_label` 使 align／quality／manifest／score 语料坏行即报错且拒绝写回（新增 2 单测）；A02 `summary_sync` 增 `FileTxn` 多步事务：`apply_remove`／`apply_add`／`apply_rename` 记录原文件快照，任一步失败恢复旧内容或删除新文件，`apply_rename` 另回滚 `git mv`（新增事务单测）；C03 `termbase flow` 非干跑实写拒绝（`E_LEGACY_WRITE`，引用 `sep termbase add/edit`＋`render`），`--dry-run` 保留只读；`registry azsort` 拒绝对 canonical 登记册视图直写，非 canonical 写入改 `atomic_file::write_atomic_str`（新增拒绝测试）。
  * 2027-01-01（复核续修六）：D02／D04／D06／D16／D18／D19——`release.yml` 重构为 validate／build／publish 三阶段并完成 Linux x86_64＋Windows x86_64-pc-windows-gnullvm 双平台发布（各传构建信息与 SHA-256，共用 SHA256SUMS／SPDX 3.0.1 SBOM／attestation，拒绝超 10 MiB 产物）；三个每日工作流补 cargo registry 缓存及全指纹键；release profile 改 `opt-level="z"`＋fat LTO，实测发布件 8,375,808 B＝7.99 MiB，CI／release 超限硬失败；`format.yml` 改 `.github/lint-tools`（Bun 1.5.0＋`bun.lock`，`--frozen-lockfile --ignore-scripts`），`create-pdf.yml` 改 `.github/requirements-pdf.txt` 哈希锁＋`--require-hashes`，`install-action` 显式 `checksum: true`／`fallback: none`，Syft 改官方包 SHA-256 校验直装；`rust.yml`／`checks.yml` 增 PR 触发；README／CI 规则／CHANGELOG 与 090 台账同步，action 计数校正为 18 仓库／20 钉版规格。
  * 2027-01-01（复核续修七）：SEP-013／B11 收口——`checks/images.rs` 的 `kind=="link"` 远端／绝对图片路径不再跳过（远端计 `remote` 硬拦、绝对计 `absolute` 报告），`html_only` 纳入 `hard` 与计数，缺 `en/assets`／`html` 保持 fail-closed；链接图片识别改按 URL 去片段后的资源路径判定，`https://…/Page#/media/File:X.jpg` 这类页面链接不再误判；补 4 条回归测试（远端／绝对、`html_only` 硬门、缺 `en/assets` 仍报悬空、片段页面链接），真实仓 `sep check images --gate` rc=0、`golden check_images` 通过；同步 `rules/01`、CHANGELOG 与 090 B11 状态。
- 本批新增/修正后的关键判定：089 SEP-009、010、011、014、015、016、017、018、019、021、022、023、025、030、036、040、045（D09 补齐后）、062 与 SEP-012 部分、SEP-013 部分、SEP-020 部分、SEP-028 已切换代码默认源与 `source_desc`；090 A02、A04、A08、A09、A10、A12、A13、A15、A16、A18、B01、B03、B04、B05、B06、B07、B09、B10、B11、B13、B14、B15、B17、B19、C01、C03、C07、C08、C09、C12、C13、C14、C21、D02、D04、D06、D09、D12、D15、D16、D18、D19 已有落地或部分落地，其余按残余清单继续。
- 残余（未在本轮完成，保留为开放/部分修）：089 SEP-013 已收口（引用式图片／srcset、link 远端／绝对、`html_only` 硬判与缺 `en/assets` fail-closed）；SEP-005 预算条目随 D06 体积达标关闭；090 其余 A/B/C/D 开放项。
- 回归（2027-01-01 复核续修七，隔离树当前 HEAD）：`cargo test --locked` 全过（lib 1721 passed／0 failed，集成套件 18 组 0 failed）；`sep golden --all --json` `cases=53／active=49／passed=49／failed=0`（rc=0，含 `check_images` 与 `check_fidelity`）；`sep check --all --json` `total=33／passed=33／failed=0`（rc=0，golden 门 274.5s）；`sep check images --gate` rc=0、`sep check python-zero`／`layout`／`junk`／`quotes`／`doc-size`／`doc-shape`／`standards` 全部 rc=0；workflow YAML 15/15 解析通过。
- 回归：全量 `cargo test --locked` 最新 1698 passed／0 failed（集成套件全过）；`sep golden --all --json` 49／49（rc=0，cases 53／active 49）；`sep termbase check --kind terms|persons --idempotent`、`termbase check-md` 两件、`check term-concepts --strict`、`check taskfile --strict`、`check layout`、`check academic`、`check en-integrity --all` 全部 rc=0；`sep check doc-shape` 与 `sep check doc-size` rc=0；pre-push `cargo fmt --check`／`clippy -D warnings -D unsafe_code` 通过；Python 环境仅用于作者本机查询，不进入仓内工具链。

## 8 审计第一批残余收口（2027-01-02，ADR-0161）

用户批准的第一批 6 项（SEP-037／004／051／054／055／012）在 `fb724ff8` 落地并推送；其后工作流实跑暴露的落地缺陷由 `ab3979af`／`abc23b58` 修正，远端 CI 与周净构实跑均已通过。

### 8.1 提交序列（均已推送 `origin/main`）

- `fb724ff8`：第一批主体（53 件）——`style` 门（`sep check style --all`，键 `style`）进 `--all`／`--list-gates`／CI 矩阵；`zh/d/digital-art.md` `no-text-fence` 单点改无语言标注围栏；`sep check netbuild` 4 周机检子命令接入 `netbuild-weekly.yml`；`v2::check_archive` 读错显式失败；`sep-core/src` 46 处数字退出码改 `crate::EXIT_*` 并补 `citations_ledger`／`v2` 的 `errors`、`roundtrip-drift` 缺输入 2／解析错 3、`style` `E_READ` 归 3，新增 `sep-core/tests/exit_code_contract.rs`；`clean.rs` 扫描 IO 错误显式化与空目录回收仅豁免 `DirectoryNotEmpty`；`trim-paths`／`SOURCE_DATE_EPOCH`／remap／host 断言；`cargo-deny` 0.22.3、`DEPENDENCIES.md` 迁 `sep-core/`、重复版本判据改 `cargo deny --locked check bans`；ADR-0161 与规则／契约文档同步。
- `944c78fc`（连带修复）：补偿并行会话 `41e349c7` 改 `d3-collisions.tsv` 未同步 `d3-cases.md` 所致 Rust CI 红（补“彼得·金”第 345 行并同步表头计数；`d7_closure` 6/6）。同期另修 `95b142a0` 引入的 `Négritude` 撞形注判红（`03efcfb3`，措辞改“译法区分”）。
- `ab3979af`：`netbuild-weekly.yml` 独立 `CARGO_TARGET_DIR` 由 `${{ github.workspace }}/target-netbuild` 改为 `${{ github.workspace }}/../target-netbuild`（检出树外），修黄金 `check_junk` `root_hits` 0→2 红；同步 `rules/05/ci-workflows.md`。
- `abc23b58`：周净构 4 周机检步骤改“历史判定仅写 step summary 与告警、仅工具／数据故障（rc=3）或非法 JSON 失败”，消除历史失败自锁；ADR-0161 追加实跑补正。

### 8.2 周净构实跑证据（R5.3）

- 失败样本：run `53169705323`（`fb724ff8` 时点 `d7_closure` 活数据红）、`53178024729`（`check_junk` golden `root_hits` 0→2）、`53185526051`（历史判定先于本 run 完成形成自锁）；三次失败分别驱动上述三处修正。
- 成功样本：run `53189458514`（`abc23b58` 修复后首次全程通过，历史判定告警未否决本 run）、`53190778847`（第二次运行；在线判定 `accumulating`、`consecutive_green_weeks=1`、`stable_4w=false`）。
- 两次净构可执行文件 SHA-256 一致（`77faa5a9…efd44`）且跨 run 复现一致。
- 口径：`stable_4w=true` 须真实日历周积累满 4 周后以 `sep check netbuild --strict` 认证；本轮报告模式成功不等于已达 4 周稳定。

### 8.3 回归与验收（2027-01-02 实测）

- `cargo fmt --all -- --check` 通过；`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 零告警；`cargo test --locked` lib 1736 passed／0 failed，集成套件全过（含新 `exit_code_contract`）。
- 按 HEAD 重建 release：`sep-core/target/release/sep.exe` 8,404,992 B（8.02 MiB ≤ 10 MiB 预算）。
- 新二进制：`sep check --all --json` `total=35／passed=35／failed=0`（含新增 `style` 门与 `golden` 门，rc=0）；`sep golden --all --json` `cases=53／active=49／passed=49／failed=0`（rc=0）；`sep check style --all`、`layout`、`python-zero` 与在线 `sep check netbuild --weeks 4` 均 rc=0。
- 远端 CI（`944c78fc`／`ab3979af`／`abc23b58`）：`Rust 内核（sep-core）`、`仓库一致性门禁（矩阵，含 style 门）`、`Markdown 格式`、`CodeQL`、`sonar`、`OpenSSF Scorecard` 六项全 `success`。

### 8.4 边界与残留

- 周净构 4 周认证待日历积累（非代码项）；`zh` 非词条说明页与生成表的体例存量未纳入 `style` 硬门范围，后续如需治理另立。
- 089／090 第二批（文档类、兼容别名类）与 Pillow 13.1.0 Dependabot 外部依赖跟踪维持原台账状态，不在本批。
- 本批期间并行会话（095／097–099）提交的 ADR 已让号重编为 0162–0166，`0161` 唯一归属本批。
