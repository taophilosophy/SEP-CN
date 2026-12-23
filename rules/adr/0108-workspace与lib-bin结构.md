# 0108. workspace 与 lib＋bin 结构

**状态**：accepted | **日期**：2026-12-03

## 背景

`sep-core` 当前是单 crate：`src/main.rs` 1589 行，承载 76 个 `Command` 变体、CLI 解析、路由与全部命令注册；实现模块虽已分文件，但 CLI 与库边界未分离，单测、集成测试与外部调用只能经二进制入口。070 W6 Q4 已裁定采用 **C——workspace＋lib＋bin**，分 C1（workspace）与 C2（lib＋bin）两步。T063 需要把该裁定落成可回退的结构 ADR。

候选：

- A：保持单 crate，只拆模块。改动最小，但 CLI 仍与实现耦合，`main.rs` 难以降到 300 行，公共 API 不可测。
- B：workspace＋单 crate。统一 profiles／lints／dependencies，但 `main.rs` 单点问题仍在。
- C：workspace＋lib＋bin。C1 建根 workspace；C2 拆 `src/lib.rs`、`src/bin/sep.rs` 与 `cli/*` 域。

## 决策

1. **C1（workspace）**：新增根 `Cargo.toml` 虚拟 workspace，成员为 `sep-core`；把 `[workspace.dependencies]`、`[workspace.lints]`、`[profile.release]`、`[profile.dev]` 上移到根；`sep-core/Cargo.toml` 只保留包元数据、`[[bin]]` 与成员依赖。根 `Cargo.toml` 同步登记进 `rules/layout.json` 的根白名单；未登记前 `check junk`／`layout` 会红，故 C1 与白名单登记同一提交。
2. **C2（lib＋bin）**：新增 `sep-core/src/lib.rs`，暴露判据、抓取、术语、目录、journal、任务等可测 API；新增 `sep-core/src/bin/sep.rs`，只做 clap 解析、`--root`/`--json` 与路由；`main.rs` 的 76 个命令按域拆到 `src/cli/{check,fetch,term,catalog,journal,ops}.rs`。`main.rs` 最终 ≤300 行，且不再持有命令枚举。
3. **API 边界**：默认 `pub(crate)`；只有 `lib.rs` 顶层重导出与测试／黄金回放需要的类型用 `pub`。CLI 域模块只依赖 lib 的公开入口，不直接抓取内部实现。
4. **语义不变**：C2 完成前不改命令名、参数、退出码、JSON envelope 与告警语义。硬门为 `cargo test --locked` 212 通过（lib 208＋golden 4）、`sep golden --all` 31/31、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 通过；任一红即停并回退。
5. **回退**：C1 可保留根 workspace、把配置移回 `sep-core/Cargo.toml`；C2 可按提交回退到单 `main.rs`，保留拆分前的 `main.rs` 备份提交。

## 后果

- 正面：CLI 与实现解耦；单测可直接调 lib；`main.rs` 可读性提升；后续 T068／T069 的脚本与 CI 迁移有稳定 API 面。
- 负面：一次性大改，`crate::{Diagnostic, Envelope, EXIT_*}` 的导入路径需随库迁移；`main.rs` 尾部单测需改指 lib；`tests/golden.rs` 仍以 `CARGO_BIN_EXE_sep` 驱动，不受影响但需回归。
- 风险：`Command` 枚举过大（已有 `large_enum_variant` 允许），拆分时若按域复制枚举，可能造成 CLI 与 lib 双份定义；本 ADR 要求命令枚举只留 `bin/sep.rs` 或 `cli/mod.rs` 一处。
- 跟进：C1 完成后先跑 `cargo metadata --no-deps` 与 `sep check junk`；C2 每拆一个域跑一次 212 测试与黄金；T064 完成后再开 T065 的工具链改动，避免共享面冲突。
