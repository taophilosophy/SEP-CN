# T184／EP-09 交换格式与供应链观察

- 日期：2026-11-29
- 性质：**观察线＋WP-R1 契约候选**；不新增现行门禁、不改管线
- 来源：`results/exploration-2026-11-27.md` F25–F26；OASIS XLIFF 2.1／2.2、ISO 21720:2024、TMX 1.4b、SRX 2.0、SPDX 3.0、CycloneDX 1.7、SLSA v1.0

## 1 交换格式差异登记

| 格式 | 状态 | 用途 | 与本项目关系 | 处置 |
| ---- | ---- | ---- | ---- | ---- |
| **XLIFF 2.1** | ISO 21720:2024 | 翻译交换（Core／Extended） | 当前无 CAT 工具；md 为事实源 | 观察；若引入 CAT，以 XLIFF 2.x 为交换契约 |
| **XLIFF 2.2** | OASIS CS 2025-03，多部（Core／Extended） | 同上，扩展模块化 | 同上 | 观察；不迁移 |
| **TMX 1.4b** | 长期稳定（LISA） | 翻译记忆交换 | 无 TM 库 | 观察；不建 TM |
| **SRX 2.0** | 长期稳定（LISA） | 分段规则交换 | 分段由 markdown／账本承担 | 观察；不迁移 |
| **TBX** | ISO 30042 | 术语交换 | 已用（`baseline/termbase-sample.tbx`） | 保留 |

**结论**：当前管线（md＋账本＋JSON）不引入 CAT 交换格式；若未来接入 CAT／TM，XLIFF 2.x 为唯一候选，TMX／SRX 只作配套，不反向改写 md。

## 2 供应链契约候选（sep-core）

| 项 | 候选标准 | 契约条款草案 | 落点 |
| ---- | ---- | ---- | ---- |
| SBOM 格式 | SPDX 3.0／CycloneDX 1.7 | `sep-core` 发布时生成 crate 清单 SBOM（名称、版本、许可证、哈希）；两格式择一，记录选择理由 | `sep-core/SUPPLY-CHAIN.md` |
| 构建出处 | SLSA v1.0 | 构建 provenance 记录：源码 commit、toolchain 1.100、构建命令、产物 sha256；CI 上传 artifact 时附 provenance | `rust.yml` |
| 依赖准入 | cargo-deny（T043） | 许可证白名单、禁 yanked、advisories；新增依赖须过 `cargo deny check` | `sep-core/deny.toml` |
| 供应链事件 | ISO 31000／27005 方法论 | 依赖漏洞／撤回事件登记与回归；不设自动升级 | `rules/ai-governance.json` 事件节 |

## 3 契约草案（sep-core/SUPPLY-CHAIN.md 摘要）

1. **SBOM**：每次 release 生成 `sep-core/target/sbom.spdx.json`（或 CycloneDX），列全部直接／传递依赖；CI 归档。
2. **Provenance**：CI 记录 `commit`、`rustc 1.100`、`cargo build --release --locked`、`sep` 二进制 sha256；与 artifact 同存。
3. **准入**：`cargo deny check` 为硬门；新增依赖须在 PR 说明用途、许可证、替代方案。
4. **回退**：SBOM／provenance 缺失不阻断现行 Python 门禁；仅阻断 Rust 发布件。
5. **边界**：不引入 SCA 平台、不做自动升级、不承诺认证。

## 4 验证

- `sep-core/README.md` 与 `deny.toml` 已存在；本文件为契约草案，实际 SBOM 生成器待 WP-R1 后续批次实施。
- 不新增 `check_all` 门禁；`cargo deny check` 已由 `rust.yml` 执行。
