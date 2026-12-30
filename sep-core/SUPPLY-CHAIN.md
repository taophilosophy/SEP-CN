# sep-core 供应链契约

064 T184／EP-09。状态：**生效**（2026-12-03，T065；2026-12-31 ADR-0147 校正）。`.github/workflows/release.yml` 已建并钉版 Syft `v1.57.2`（`spdx-json@3.0` 编码器输出 SPDX 3.0.1），发布 ref 限定 SemVer tag。本文件不新增现行门禁。

## 1 SBOM

1. 每次 release 生成 crate 清单 SBOM，格式为 SPDX 3.0.1（Q6 裁 B；不用 CycloneDX），并在 release note 记录版本与生成器。生成器候选 `cargo-spdx`／`syft`，当前 release workflow 采用钉版 Syft `v1.57.2`，扫描源为 `file:Cargo.lock`（crate 依赖清单，不扫整仓语料）；若 `spdx-json@3.0`（输出 `specVersion 3.0.1`）不支持，失败即停，不静默降级到 SPDX 2.3。
2. 字段至少含：组件名、版本、许可证、来源（registry）、哈希；传递依赖全列。
3. SBOM 与二进制同归档；生成或校验失败即阻断发布（Python 面已清零，ADR-0126）。

## 2 构建出处（SLSA v1.0）

1. provenance 记录：源码 commit、`rustc -V`／`cargo -V`、host triple（Windows 为 `x86_64-pc-windows-gnullvm`，LLVM 原生；ADR-0134）、构建命令（`cargo build --release --locked`）、产物 sha256。
2. CI 上传 artifact 时附 provenance；本地构建只记录，不作为发布件。
3. 构建脚本变更须同步本文件与 `rust.yml`。

## 3 依赖准入

1. `cargo deny check` 为硬门：许可证白名单、禁 yanked、advisories、sources。
2. 新增依赖须在 PR 说明用途、许可证、替代方案与体积影响。
3. 不引入自动升级；升级走独立提交并复跑 `cargo test`＋黄金测试。
4. 2026-12-01 R5 抓取栈准入：`ureq 3.6.0`（默认 rustls＋aws-lc-rs；2026-12-31 按 `Cargo.lock` 校正）＋`webpki-roots`（Mozilla CA 根数据，CDLA-Permissive-2.0）；`deny.toml` 据此增列 CDLA 许可。理由与替代方案见 `rules/adr/0101-R5抓取依赖与CDLA许可准入.md`。

## 4 事件与回退

1. 依赖漏洞／撤回事件登记到 `rules/ai-governance.json` 的 `incident_handling` 节（方法论锚 ISO 31000／27005）。
2. 回退：撤销对应提交即可停用 SBOM／provenance 生成步骤；不影响 `sep` 源码。

## 5 边界

不引入 SCA 平台、不做自动修复、不承诺认证；SBOM／SLSA 只服务 Rust 发布件。
