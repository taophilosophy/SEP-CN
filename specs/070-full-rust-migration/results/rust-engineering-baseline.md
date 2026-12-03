# Rust 工程基线（T063，2026-12-03）

- 任务：`specs/070-full-rust-migration/ren-wu-shu-rust-engineering.md` §3/T063
- 范围：`sep-core`、`.github/workflows`、`rules/05`、`rules/10`、`rules/standards.json`、缓存与清理实现；不含译文
- 口径：本文件只记实测值与差距，不把“业界惯例”当证据；未测项显式列缺口
- 独立复算：主代理复跑 `cargo fmt --check`、`cargo test --locked`、`cargo clippy`、`sep check --list-gates`；构建体积、`cargo deny`、目录占用由只读测量会话复算，T065 再复跑

## 1 基准钉

| 项 | 值 |
| ---- | ---- |
| commit | `26763022d5bc5b66caba4a854fc2f60883d60657` |
| 日期 | 2026-12-03 |
| rustc | `1.100.1 (20ddd0171 2026-11-25)` |
| cargo | `1.100.1 (3acc79c0c 2026-11-05)` |
| active toolchain | `1.100-x86_64-pc-windows-msvc`（由 `sep-core/rust-toolchain.toml` 的 `channel = "1.100"` 固定） |
| host triple | `x86_64-pc-windows-msvc` |
| `Cargo.lock` SHA-256 | `D9C610E122A200ED251AABE780343F19F21C61D9F7966075A8143F70B5C43169` |
| edition | 2024 |
| 直接依赖 | 11 |
| workspace | 无根 workspace；单 crate `sep-core 0.1.0`；单 bin `sep` |

## 2 现状实测

| 项 | 实测值 | 命令／证据 | 异常／差距 |
| ---- | ---- | ---- | ---- |
| crate 结构 | 单 crate；`src/main.rs` 1589 行；`Command` 76 个变体 | `wc -l`、`main.rs` 枚举计数 | 无 workspace；CLI 与实现同文件 |
| 工具链 | 钉 1.100；`rust-version = "1.100"` | `rust-toolchain.toml`、`Cargo.toml` | 与 Q5 C“滚动 latest stable、不承诺 MSRV”冲突 |
| 依赖 | 11 个直接依赖；`cargo tree -d` 无重复版本 | `Cargo.toml`、`cargo tree -d` | 无 `DEPENDENCIES.md`；`deny.toml` 的 `multiple-versions = "warn"` |
| 依赖门禁 | `cargo deny check` 通过；advisories／bans／licenses／sources 全 ok；2 条 `license-not-encountered` 提醒 | `cargo deny check`（v0.22.2） | 提醒非红；白名单 10 项 |
| 格式 | `cargo fmt --check` **失败**；56 个 `.rs` 文件有差异、396 个 diff 段 | 主代理复跑，`Diff in` 去重计数 | 无 `rustfmt.toml`；差异多为 import 排序与长行折叠 |
| 测试 | **212 通过／0 失败**（lib 208＋golden 4） | `cargo test --locked`，9.19s＋0.19s | 无失败；测试数与任务书一致 |
| Clippy | **通过**；`-D warnings -D unsafe_code` 零告警 | `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` | 无 |
| rustdoc | 普通 `cargo doc --no-deps` exit 0、0 warning；`RUSTDOCFLAGS=-D warnings` **exit 101**，至少 8 处 lint（`<slug>`／`<letter>` 未闭合 HTML、broken footnote） | 独立 `target-doc` 净跑；严格模式实跑 | 普通文档不阻断；严格门未开；T065 逐条修后再入 CI |
| release 二进制 | `sep.exe` **8,999,424 B（8.58 MiB）** | 冷构建独立 target 实测 | 在 10 MB 预算内；无 `cargo bloat` 基线 |
| 冷构建 | **249.4 s**；冷构二进制 8,999,424 B | 独立 `CARGO_TARGET_DIR=target-cold`，`cargo build --release --locked`；完成后 `cargo clean` | 已测；热构建 1.2 s（缓存命中） |
| `sep-core/target` | **4,200.5 MB**（debug 4,021.1／release 495.0／doc 7.4） | 递归求和 | 超 4 GB 预算（Q7 C）；debug 占 95.7% |
| `script/` | **2,077.7 MB** | 递归求和 | 超 1 GB 预算；T067 清理对象 |
| `state/` | **695.1 MB** | 递归求和 | 在 1 GB 预算内；30 天保留待落地 |
| `.mimosa` | **494.0 MB** | 递归求和 | 在 1 GB 预算内 |
| `.vitepress` | **796.3 MB** | 递归求和 | 站点缓存预算 1 GB；`dist-*` 分片未入 `clean` |
| `node_modules` | **220.3 MB** | 递归求和 | 站点缓存，可清 |
| `public/mathjax` | **1.8 MB** | 递归求和 | 可再生产物，T067 纳入分类 |
| Python 存量 | `tools/*.py` **196**；`specs/**/bin/*.py` **404**；全仓 `*.py` **600** | `git ls-files` | T068／T069 主体工作量 |
| 门禁清单 | **25 门**：24 门 Rust、1 门 Python `unittest` | `sep check --list-gates` | 清单 JSON 只有 key／name／run，无 type 字段 |
| `sep check --all` | 仓库根：9/9 通过；`sep-core/` 下：2/9（路径错） | `sep check --all` | `--all` 只覆盖 9 门，不等于 25 门 |
| CI 工作流 | 10 个；含 `setup-python` 4 个（checks／catalog-drift／create-pdf／en-roundtrip）；codeql 语言矩阵含 python；sonar 有 `pip install coverage` | `.github/workflows` 只读盘点 | `create-pdf` 按 2026-12-03 裁定豁免；其余待 T069 |
| CI 工具链 | `checks.yml` 安装 1.100；`rust.yml` 安装 1.100 | 工作流读取 | 与 Q5 C 冲突；缓存键缺工具链／profile／target |
| CI 运行时长（基线） | Rust 211 s；checks 矩阵 277 s；CodeQL 422 s；sonar 179 s（run 47035658502 等同批，2026-12-03） | `gh run list` createdAt→updatedAt | 仅单次样本；T069 以多次运行中位数复测；Rust 作业当次因 yanked `pin-project-lite 0.2.18` 红，已升级 0.2.19 |

## 3 差距与优先级

| 优先级 | 差距 | 承接任务 | 首步 |
| ---- | ---- | ---- | ---- |
| P0 | 工具链钉 1.100，与 Q5 C 冲突 | T065 | 改 `rust-toolchain.toml` 为 stable；CI 安装 stable；release 记录 `rustc -V` |
| P0 | `cargo fmt --check` 56 文件红 | T064／T065 | 先落 `rustfmt.toml`，再一次性格式化并复跑 212 测试＋黄金 |
| P0 | 无根 workspace；`main.rs` 1589 行 | T064 C1／C2 | C1 建根 `Cargo.toml`；C2 拆 `lib.rs`＋`bin/sep.rs`＋`cli/*` |
| P1 | rustdoc 13 warnings，不能开 `-D warnings` | T065 | 逐条修链接与 HTML 转义，再入 CI |
| P1 | 无 `DEPENDENCIES.md`／SBOM／provenance／checksums | T065 | 先写依赖理由表；SBOM 过 ≥3 件试金石后定生成器 |
| P1 | CI 缓存键缺四要素；无命中率／体积／恢复时长 | T066 | 键改为 OS＋`rustc -V`＋`Cargo.lock`＋profile／target；job summary 输出 |
| P1 | `sep clean --cache` 只命中 3 类；缺 `script/`／`state/`／站点产物／预算 | T067 | 扩分类表、预算字段、默认干跑与保护件 |
| P2 | `check --all` 只覆盖 9 门 | T055／T069 | `checks.yml` 改读 25 门清单；逐步去 Python |
| P2 | 196 个 `tools/*.py`、404 个 `specs/**/bin/*.py` | T068／T069 | 按 Q1 A：Tier A＋B 全迁，Tier C 分类留档，Tier D 清理 |
| P2 | 开源治理文件缺 CHANGELOG／GOVERNANCE／CODEOWNERS／issue／PR／CITATION／LICENSES | T064 | 逐件建；REUSE 代码／配置／规则面 |
| P3 | 标准矩阵未建，候选标准未入 register | T063 | 本文件配套 `engineering-standards-matrix.md`；按 `rules/03` 核证后登记 |

## 4 未测项与复算计划

1. **冷构建耗时**：已用独立 `CARGO_TARGET_DIR=target-cold` 实测 249.4 s；T065 复测双次取中位数，并记录 CI runner 差异。
2. **rustdoc 严格门**：普通 `cargo doc` 0 warning；`RUSTDOCFLAGS=-D warnings` exit 101，至少 8 处 lint（`unclosed HTML tag` 与 `broken-footnote`）。T065 逐条修后再把 `cargo doc -D warnings` 入 CI。
3. **`sep check --all` 全 25 门耗时**：`--all` 只跑 9 门；其余 16 门需逐门单跑，T055／T060 记录。
4. **CI 实跑时长与 Ubuntu 行为**：本地无法复现 GitHub runner；T069 以 CI 运行记录为准。
5. **`.vitepress` 未整体 gitignore 的成因**：T067 分类时核对，避免误删站点源。
6. **`sep clean --check --strict` 预算判定**：当前实现未含预算字段，T067 落地后复测。

## 5 结论

基线可复核：结构、工具链、依赖、测试、格式、体积、Python 存量、门禁与 CI 均有实测值。T063 的四份 ADR 以本文件为事实底稿；T064–T070 不得绕过本文件的差距表自行降级验收。
