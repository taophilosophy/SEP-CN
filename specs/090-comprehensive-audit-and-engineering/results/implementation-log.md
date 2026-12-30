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
