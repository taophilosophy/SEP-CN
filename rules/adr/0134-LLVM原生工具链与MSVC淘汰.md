# 0134. LLVM 原生工具链与 MSVC 淘汰

accepted | 2026-12-26

## 背景

Windows 侧此前使用 `x86_64-pc-windows-msvc` 目标，依赖 MSVC 生成工具（cl.exe／link.exe）与 MSVC CRT／Windows SDK 库。用户 2026-12-26 要求：三个项目（SEP-CN、zola-sep、taophilosophy.github.io）涉及的 Rust 工具链与依赖升级到最新版本；**不引入 GNU 工具，尽量 LLVM 原生**（加入铁律）；卸载旧版本，全面淘汰 MSVC 工具链，转 LLVM 原生；修订文档、复核后推送。

现状：本机 rustup 同时装有 1.100／1.100.1（msvc 与 gnullvm，其中 gnullvm 为中断安装的残缺工具链）与 stable（msvc）；`.cargo/config.toml` 的 `[target.x86_64-pc-windows-msvc]` 用 `/Brepro`；`deny.toml` targets 含 msvc；CI 的 Windows 腿安装默认 stable（msvc）。本机另有 `.llvm-shim/link.exe` 临时 shim 与系统 LLVM 23.1.7；`C:\Users\ykla\llvm-mingw` 已装 llvm-mingw 20261104（junction 到 `llvm-toolcache`）。

## 决策

1. **Windows Rust 目标统一为 `x86_64-pc-windows-gnullvm`**（LLVM 原生）：rustup 使用 `stable-x86_64-pc-windows-gnullvm` host 工具链；链接器用 llvm-mingw 的 `x86_64-w64-mingw32-clang`（clang 驱动 + lld）；C／C++ 依赖（如 `aws-lc-sys`）用 llvm-mingw 的 clang 与 sysroot 头／库。**不安装、不依赖 MSVC 工具链**（MSVC BuildTools 卸载，不再使用 `x86_64-pc-windows-msvc` 目标），**不引入 GNU 工具**（不装 gcc／binutils／MSYS2；llvm-mingw 的 `gcc.exe`／`ar.exe` 等名字经实测均为 LLVM 工具别名，版本输出为 clang／LLVM）。
2. **本机 rustup 清理与默认值**：`rustup set default-host x86_64-pc-windows-gnullvm`；卸载 `1.100-x86_64-pc-windows-msvc`、`1.100.0-x86_64-pc-windows-gnullvm`、`1.100.1-x86_64-pc-windows-gnullvm`、`1.100.1-x86_64-pc-windows-msvc`、`stable-x86_64-pc-windows-msvc`、`1.101.0-x86_64-pc-windows-gnullvm`；仅保留 `stable-x86_64-pc-windows-gnullvm`（1.101.0，含 rustfmt／clippy／llvm-tools／rust-src／rust-mingw）；移除 `.llvm-shim` 及用户 PATH 中的旧 shim 路径，用户 PATH 前置 `C:\Users\ykla\llvm-mingw\bin`。滚动 stable 与不承诺 MSRV 的口径（ADR-0109）不变。
3. **项目配置**：SEP-CN `.cargo/config.toml` 增 `[target.x86_64-pc-windows-gnullvm]`（`linker = "x86_64-w64-mingw32-clang"`、`rustflags = ["-C", "link-arg=-Wl,/Brepro"]`）与 `[env]` 的 `CC_x86_64_pc_windows_gnullvm`／`CXX_...`／`AR_...`；`deny.toml` targets 的 msvc 三元组改为 gnullvm；`rust-toolchain.toml` 组件增 `llvm-tools`、`rust-src`。zola-sep `tools/Cargo.toml` 升 edition 2024、resolver 3，移除 `rust-version`（滚动 stable 不承诺 MSRV），新增 `.cargo/config.toml` 同口径配置。
4. **CI**：SEP-CN `rust.yml` 的 Windows 腿在安装 Rust 前 `rustup set default-host x86_64-pc-windows-gnullvm`，并安装 llvm-mingw（钉版本 `20261104` 与 SHA-256 `552191b5754c49a5a20723276a6fc56541ea1922c4c50b7b669022333fc1b40f`，解压后入 `GITHUB_PATH`）；缓存键含 rustc 版本与 host triple。zola-sep `gates.yml` 的 Windows 腿同口径。
5. **依赖与工具链升级到最新**：SEP-CN 直接依赖 `fancy-regex` 0.21.0→0.22.0、`tokio` 1.54→1.55、`sha2` 0.11→0.11.3，`Cargo.lock` 传递依赖同步（cc／libc／proc-macro2／rustix／toml_edit／zlib-rs 等）；zola-sep `similar` 3.2.1→3.3.0、`tokio` 1.54.2→1.55.0、`sha2` 0.11.0→0.11.3、`walkdir` 3.1.0→3.1.1，其余传递依赖同步。zola 0.23.6、rustup 1.29.4、Rust 1.101.0 经核验已是最新；llvm-mingw 本机为 20261104（20261215 因网络不可达未升级，留待后续）。
6. **铁律落点**：`rules/05/rust-engineering.md` §2 增 R2.5／R2.6（LLVM 原生、禁 MSVC、禁 GNU 工具），`AGENTS.md` 硬约束速览增“LLVM 原生工具链”行。R2.3 的 MSVC `/Brepro` 表述改为 gnullvm＋`-Wl,/Brepro`。

## 后果

- 正面：Windows 构建不再依赖 MSVC 生成工具与 MSVC CRT／SDK 库；工具链收敛到 LLVM（rustc 自带 rust-lld／llvm-tools + llvm-mingw clang／lld）；同一 rustc 内两次净构一致（`/Brepro` 仍生效）；三仓配置与 CI 同口径。
- 负面：Windows 本机与 CI 必须装 llvm-mingw 并保证其 `bin` 在 PATH；gnullvm 产物依赖系统 `msvcrt.dll` 等组件；C 依赖（aws-lc-sys）需要 llvm-mingw sysroot；llvm-mingw 20261215 未能在本机下载（网络限速），版本钉在 20261104。
- 回退：切回 msvc 需恢复 MSVC BuildTools 并把 `.cargo/config.toml`、`deny.toml`、CI 与规则改回，按“工具链漂移”事件登记；不静默回退。

## 验证

- 本机：`rustup show` 仅 `stable-x86_64-pc-windows-gnullvm`（host `x86_64-pc-windows-gnullvm`，rustc 1.101.0）；`vswhere` 无 MSVC 实例、`where cl/link` 无结果（MSVC 生成工具 2026 已由 winget 卸载）；`cargo build --locked`、`cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo fmt --all -- --check`、`cargo deny --config ../deny.toml check` 全绿。
- 门禁与黄金：`sep check --all` 28／29（`quotes` 红来自工作树中未提交的 `rules/adr/0133-*.md` 改动，非本次引入）；`sep golden --all` 47／49（`check_academic` 与 `check_academic_strict` 的 `stats.nonentry` 期望 0 实测 257，来自工作树中未提交的 `translations/` 新增目录，非本次引入）。干净树结果以 CI（ubuntu）与提交后复核为准。
- zola-sep：`cargo build/test/fmt/clippy`（含 edition 2024 与 clippy `--fix` 的 18 处 let-chains 折叠）通过；`taophilosophy.github.io` 文档与子模块指针同步。
- CI：`rust.yml` 双平台腿（ubuntu-latest + windows-latest gnullvm）与 `gates.yml` windows 腿实跑绿。

## 复核（2026-12-31，089 SEP-053 遗留）

- 决策 2 的“卸载 `1.101.0-x86_64-pc-windows-gnullvm`”与 `rules/05/rust-engineering.md` R2.4 的工具链回退保留条款冲突；按 R2.5“除 R2.4 登记存续期的回退工具链外”口径，本机保留该工具链作为**回退保留项**，不再要求卸载（机器上 `rustup toolchain list` 仍见 `stable-…` 与 `1.101.0-…` 两项）。
- 本机 `PATH` 仍含已删除的 `C:\Users\ykla\.llvm-shim`（死项，不影响构建，属本机环境清理项，需用户手动从用户环境变量移除）。
- R2.5 判定不应依赖 `where link`（本机必命中 `C:\Program Files\Git\usr\bin\link.exe` coreutils）；判定口径改为：`where cl` 为空 ＋ `rustc -vV | grep host` 为 `x86_64-pc-windows-gnullvm` ＋ `.cargo/config.toml` 的 `linker` 指向 `x86_64-w64-mingw32-clang`。
