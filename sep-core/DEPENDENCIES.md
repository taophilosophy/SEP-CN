# 直接依赖清单

本文件覆盖 `sep-core` 的直接依赖，落位为 `sep-core/DEPENDENCIES.md`（ADR-0110 §1 原裁定；2027-01-01 自仓库根迁入，ADR-0161）。传递依赖以 `Cargo.lock` 为准；许可证白名单与漏洞检查由 `cargo deny check` 执行。新增依赖必须同提交更新本文件。

| crate | 版本 | 用途 | 许可证 | 替代方案 | 备注 |
| ----- | ---- | ---- | ------ | -------- | ---- |
| `clap` | 4.6 | CLI 解析与子命令 | MIT OR Apache-2.0 | `argh`／手写解析 | 生态成熟；derive 减少样板 |
| `base64` | =0.23.1 | Base64 编解码（JWT 载荷／编码工具） | MIT OR Apache-2.0 | `base64-simd`／手写 | 精确钉版；与 Python 标准库行为一致 |
| `fancy-regex` | =0.22.0 | 回溯／lookaround 正则兼容 | MIT | `regex`（不支持 lookaround） | 精确钉版；仅用于 Python 语义兼容 |
| `flate2` | 1.1 | gzip 读写（审定配对索引 `.json.gz`） | MIT OR Apache-2.0 | `zlib-rs` | 已在 `ureq` 传递树中（1.1.11），不新增 crate |
| `tokio` | 1.55 | 异步运行时与并发 I/O | MIT | `async-std`／`smol` | features：`rt-multi-thread`、`macros`、`time`、`fs`、`process`、`io-util` |
| `rayon` | 1.12 | 数据并行 | MIT OR Apache-2.0 | 手写线程池 | 保持输出顺序 |
| `regex` | 1.13 | 线性正则 | MIT OR Apache-2.0 | `fancy-regex` | 热路径优先 |
| `roxmltree` | =0.21.3 | 只读 XML 解析（TBX 校验／往返） | MIT OR Apache-2.0 | 手写子集解析器／`quick-xml` | 精确钉版；无 unsafe、无传递依赖；仅 `termbase tbx` 使用 |
| `serde` | 1.0 | 序列化 derive | MIT OR Apache-2.0 | 手写序列化 | 统一 JSON 输出 |
| `serde_json` | 1.0 | JSON 读写 | MIT OR Apache-2.0 | `simd-json` | `preserve_order` 保证字段顺序 |
| `sha1` | =0.11.0 | SHA-1 内容指纹（B3 装配 parity；非安全用途） | MIT OR Apache-2.0 | `sha1_smol`／手写 | 精确钉版；仅作内容指纹，Sonar S4790 已按文件豁免 |
| `sha2` | 0.11.3 | SHA-256 | MIT OR Apache-2.0 | `ring` | 证据与钉校验 |
| `unicode-normalization` | 0.1 | Unicode 归一化 | MIT OR Apache-2.0 | 自研表 | 术语与文本比较 |
| `unicode-casefold` | 0.2 | Unicode case folding | MIT OR Apache-2.0 | `unicode-normalization` | 术语大小写归一 |
| `ureq` | =3.6.0 | 同步 HTTP 抓取 | MIT OR Apache-2.0 | `reqwest` | 精确钉版；`Cargo.lock` 实测走 `rustls 0.23.49`＋`aws-lc-rs 1.20.0`／`aws-lc-sys 0.48.0`（C/CMake 编译，冷构开销大，Windows 依赖 llvm-mingw C 工具链；`ring` 仅在锁文件出现当前未启用）；根证书 `webpki-roots 1.0.12` 为 CDLA-Permissive-2.0，见 ADR-0101 |
| `pyipaddress-rs` | =0.1.0 | IP 公网分类（SSRF 护栏） | MIT | 手写 IANA 特殊地址表／`ipnet` | CPython `ipaddress` 移植；`is_global` 与 Python 同表；仅 `net_guard` 使用 |

开发依赖（dev-dependency，不进入发布二进制）：

| crate | 版本 | 用途 | 许可证 | 替代方案 | 备注 |
| ----- | ---- | ---- | ------ | -------- | ---- |
| `proptest` | 1 | 属性测试（Merkle／TBX 收敛与确定性） | MIT OR Apache-2.0 | `quickcheck` | 仅测试构建 |

## 审计工具（非运行时依赖）

| 工具 | 用途 | 进入门禁 | 替代／备注 |
| ---- | ---- | -------- | ---------- |
| `cargo-deny` | 许可证、advisory、来源、重复版本 | 是（`cargo deny check`） | CI 钉版 `cargo-deny@0.22.3`（`taiki-e/install-action` 安装，直跑不经 action 包装）；本机与 CI 统一钉 0.22.3（升级须本机与 CI 同提交，ADR-0161） |
| `cargo-bloat` | 二进制体积分析 | 否（报告） | 未钉版（候选辅助工具，仅本地人工）；对照 10 MB 预算 |
| `cargo-machete`／`cargo-shear` | 未用依赖候选 | 否（人工裁定） | 未钉版（候选辅助工具，仅本地人工）；只产候选 |
| `cargo-semver-checks` | 公共 API 兼容 | 否（lib 化后） | 未钉版（候选辅助工具）；基线前不阻断 |
| `cargo-spdx`／`syft` | SPDX 3.0.1 SBOM | 否（发布链） | `release.yml` 钉版 Syft `v1.57.2`（`anchore/sbom-action/download-syft` 安装），执行 `syft scan dir:. -o spdx-json@3.0`；`cargo-spdx` 未钉版未接入 |
| `sccache` | 编译缓存 | 否（本地可选） | 未钉版（本地可选）；不替代 registry 缓存 |
| `cargo-nextest` | 测试运行器 | 否（本地可选） | 未钉版（本地可选）；与 `cargo test` 同 pass／fail |
| `cargo-llvm-cov` | 行覆盖率报告与 CI 80% 硬门 | 是（CI coverage job） | 钉版 `0.9.4`（CI `taiki-e/install-action` 装 `cargo-llvm-cov@0.9.4`，与 `specs/080` 实测一致）；替代 `cargo-tarpaulin`；升级须单独提交并回归 coverage job |

> **Q8 钉版状态（2026-12-30 对照 `Cargo.lock` 与 CI 工作流核实）**：CI 已钉版者——`cargo-deny`（`0.22.3`）、`cargo-llvm-cov`（`0.9.4`）、`syft`（`v1.57.2`）；尚未钉版、仅作本地人工辅助者——`cargo-bloat`、`cargo-machete`／`cargo-shear`、`cargo-semver-checks`、`sccache`、`cargo-nextest`、`cargo-spdx`。未钉版工具按 Q8 不得进入 CI 门禁承载判据；钉版并补 ≥3 试金石证据后方可升级其使用范围。

## 升级策略

* `Cargo.lock` 入库；CI 一律 `--locked`；锁文件升级独立提交。
* 升级后复跑 `cargo test`、`cargo clippy`、`cargo deny check`、`sep golden --all`。
* yanked／advisory 由 `cargo deny check` 拦截；修复提交须记录原因与影响面。
