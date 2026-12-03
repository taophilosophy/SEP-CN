# T065 可复现构建与体积基线（2026-12-03）

- 基准：commit `2eeed818b` 之后、rustc stable 1.100.1、host `x86_64-pc-windows-msvc`
- 口径：同一 `rustc` 版本内两次净构字节一致；跨版本不承诺（Q5 裁 C）
- 工具链：根 `rust-toolchain.toml` 为 `channel = "stable"`；`Cargo.toml` 不再声明 `rust-version`

## 1 两次净构

命令（仓库根）：

```powershell
$env:RUSTFLAGS='--remap-path-prefix=C:\Users\ykla\Documents\SEP-CN=. -C link-arg=/Brepro'
$env:SOURCE_DATE_EPOCH='0'
$env:CARGO_TARGET_DIR='target-repro5'
cargo build --release --locked
Get-FileHash target-repro5/release/sep.exe -Algorithm SHA256
cargo clean --target-dir target-repro5
# 第二次：CARGO_TARGET_DIR=target-repro6，重复构建与哈希
```

结果：

| 次 | 耗时 | SHA-256 |
| ---- | ----: | ---- |
| 1 | 327.1 s | `122ACC344EA7FB660B13AB12CF03AE7E96B736C3C4C42BC1C514FBED624A1A88` |
| 2 | 318.6 s | `122ACC344EA7FB660B13AB12CF03AE7E96B736C3C4C42BC1C514FBED624A1A88` |

结论：**match=True**（同一 rustc／同一源码／同一 target triple）。

## 2 关键条件

1. `--remap-path-prefix`：把仓库绝对路径映射为 `.`，去掉源码路径差异。
2. `SOURCE_DATE_EPOCH=0`：固定时间来源。
3. MSVC `/Brepro`：去掉 PE 头时间戳；已写入 `.cargo/config.toml` 的 `[target.x86_64-pc-windows-msvc] rustflags`。
4. 同一 `rustc -V`；跨版本不承诺。

## 3 体积基线

| 项 | 值 |
| ---- | ---- |
| release `sep.exe` | 8,999,424 B（8.58 MiB） |
| 冷构建（无缓存） | 249.4 s（T063 首次）／283.8 s／285.5 s（T065 复测，含磁盘波动） |
| 热构建（缓存命中） | 约 1.2 s |
| 预算 | 二进制 ≤10 MB；target ≤4 GB（Q7 裁 C） |

## 4 未决

- `cargo bloat` 基线未生成；工具未安装，T065 后续批次补。
- Linux runner 的两次净构未在本机复测；CI 以同一 workflow 复跑为准。
- 未使用 `cargo auditable` 与 SBOM 生成器；见 `SUPPLY-CHAIN.md` 与 T065 发布链。
