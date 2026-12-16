# A4.2 release 首跑报告（2026-12-16）

- 任务：073-A4.2（源 070-T065）`release.yml` 首跑：SPDX 3.0.1 SBOM＋attestation＋SHA256SUMS；对外发布经用户 2026-12-16 批准。
- 结论：**完成**。`v0.1.0` 发布成功，三件附件齐全，SPDX 为 3.0.1（`specVersion`／`@context` 均 3.0.1），校验和相符，说明无 ISO 编号声称。

## 1 首跑失败与修法

首次触发（tag `v0.1.0` → run `49736114182`，2026-12-16T06:35Z）在「生成 SPDX 3.0.1 SBOM」步骤失败：

```text
syft 1.18.0: unsupported output format "spdx-json@3.0.1",
supported formats: ... spdx-json @ 2.2, 2.3 ...
```

按任务验收「若生成器不支持，失败即停，不静默降级到 SPDX 2.3」停手，未降级。联网核查上游（anchore/syft）：

- SPDX 3 支持由 PR #4269（commit `9c321691d4`，2026-06-22）引入，首个含该提交的发布为 **v1.46.0**（2026-06-26）；当前最新为 **v1.57.2**（2026-11-16）。
- syft 的格式版本标识为 **`spdx-json@3.0`**（`syft/format/internal/spdxutil/versions.go`: `V3_0 = "3.0"`）；其编码器 `tools-golang v0.6.0-rc4` 的 `v3_0` 包实际输出 SPDX **3.0.1**（`specVersion: "3.0.1"`、`@context: https://spdx.org/rdf/3.0.1/spdx-context.jsonld`）。

修法（提交 `54fab9f0a`）：`syft-version: v1.57.2`；`syft scan dir:. -o spdx-json@3.0 > sep-core.spdx.json`；新增 jq 两道校验（`@context` 含 `3.0.1`、`@graph` 的 `CreationInfo.specVersion == 3.0.1`）。`rules/05/ci-workflows.md` 的 release 行同步。删旧 tag 后在新提交重打 `v0.1.0`（首跑未产生 Release）。

## 2 成功运行

- run `49741454391`（tag `v0.1.0` → `54fab9f0a`）：成功，耗时约 4m3s（Release job）。
- Release：<https://github.com/taophilosophy/SEP-CN/releases/tag/v0.1.0>
- 附件（3 件）：
  - `sep`：12,917,280 字节，sha256 `4a437018c9967db61c59929d8f53dfbbc93a9a3d15218da6a68495c8d0c983a6`
  - `sep-core.spdx.json`：881,064 字节，sha256 `642a297e402fb5ba56ea22076351ed8b9f4baa69e04521e5cd1e20868edbbe5a`
  - `SHA256SUMS`：179 字节（上两值；下载复核 `sha256sum` 逐项相符）
- release note：`rustc 1.100.1 (20ddd0171 2026-11-25)`／`cargo 1.100.1 (3acc79c0c 2026-11-05)`／`lock: 08ccb91049dfe498aaa47c3b9caeb4d6ffcd4a1329f318232ddc7a4d251dfd08`／`SBOM: sep-core.spdx.json（SPDX 3.0.1）`。
- SPDX 复核：`specVersion` 3.0.1（CreationInfo 1 处）、`@context` `https://spdx.org/rdf/3.0.1/spdx-context.jsonld`；`ISO/IEC` 命中 0（无号称认证）。
- attestation：工作流 `actions/attest-build-provenance@4d101475d8b20a2381f78447822ac1eab6504dd8` 对 `sep`／SBOM／SHA256SUMS 三件签发 SLSA provenance（run 成功即已执行）。

## 3 复核命令

```sh
gh run view 49741454391 -R taophilosophy/SEP-CN
gh release view v0.1.0 -R taophilosophy/SEP-CN --json tagName,body,assets
gh release download v0.1.0 -R taophilosophy/SEP-CN -D <dir>
sha256sum <dir>/sep <dir>/sep-core.spdx.json   # 与 SHA256SUMS 比对
grep -o '"specVersion":"[^"]*"' <dir>/sep-core.spdx.json   # 3.0.1
grep -o '"@context":"[^"]*"' <dir>/sep-core.spdx.json      # .../3.0.1/spdx-context.jsonld
grep -ci "ISO/IEC" <dir>/sep-core.spdx.json                # 0
```
