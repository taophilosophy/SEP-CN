# 0109. 工具链滚动 stable 与可复现口径

**状态**：accepted | **日期**：2026-12-03

## 背景

当前 `sep-core/rust-toolchain.toml` 固定 `channel = "1.100"`，`Cargo.toml` 的 `rust-version = "1.100"` 构成事实上的 MSRV 承诺；`.github/workflows/rust.yml` 与 `checks.yml` 也安装 1.100。070 W6 Q5 已裁定 **C——滚动最新 stable，不钉版本，不承诺 MSRV**。T063 需要明确工具链、可复现与漂移处置，避免“钉版一致”与“滚动 stable”两套口径并存。

候选：

- A：保持 1.100。可复现性最强，但安全与编译器修复滞后，且与 Q5 冲突。
- B：降到 edition 2024 最低 1.85。扩大兼容面，但仍钉版，且需大量回归。
- C：滚动 latest stable，不承诺 MSRV；同一 `rustc` 版本内两次净构一致。

## 决策

1. `rust-toolchain.toml` 改为 `channel = "stable"`（或移除固定 channel，由 CI／本地 rustup 默认 stable 决定）；`Cargo.toml` 的 `rust-version` 移除，或仅保留为信息字段并注明“不构成 MSRV 承诺”。
2. CI 安装 latest stable，不写死 1.100；release note 与 SBOM 必须记录 `rustc -V`、`cargo -V`、host triple。
3. 可复现口径限定为 **同一 `rustc` 版本内**：两次净构（清 `target` 与 CI 缓存）产物 SHA-256 一致；跨版本不承诺字节一致，差异逐项登记。
4. CI 缓存键必须含 `rustc -V`（或工具链文件哈希）＋`Cargo.lock` 哈希＋OS＋profile／target／`RUSTFLAGS`；滚动 stable 下工具链变化必须使缓存失效。
5. 构建失败若由 stable 升级引入，按“工具链漂移”事件登记：记录升级前后 `rustc -V`、失败命令、最小复现与处置（修代码／临时回退／等上游修复），不静默回退、不静默忽略。
6. 文档同步：`sep-core/README.md`、`SUPPLY-CHAIN.md`、`rules/05/ci-workflows.md` 删除“钉 1.100”表述；Q4 结构拆分与 Q5 工具链改动分提交，避免同时动 `Cargo.toml`。

## 后果

- 正面：持续获得编译器与标准库修复；不再维护 MSRV 矩阵；CI 与本地一致。
- 负面：stable 升级可能引入新 lint／行为变化，需要“漂移事件”流程；跨版本可复现不再承诺。
- 风险：`cargo fmt` 与 clippy 规则随 stable 变化，可能使既有绿门变红；本 ADR 要求升级后先跑 `cargo fmt --check`、clippy、212 测试与黄金，再合入。
- 回退：可临时在 `rust-toolchain.toml` 写回具体版本并登记漂移事件；回退提交须单独一条，便于审计。
