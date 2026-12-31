# 工具与模型许可证矩阵

**定位**：本文件登记翻译项目常用工具、模型与数据的许可证风险，供选型与交付合规使用。它不是法律意见；具体项目以合同、许可全文与法务意见为准。
**相关**：[伦理与学术诚信](../01-principles/02-ethics-and-integrity.md)、[工具链](../07-tooling/00-toolchain.md)、[标准登记册](02-standards-register.md)。

## 1. 许可证分层

| 层级 | 对象 | 典型许可证 | 风险 |
| ---- | ---- | ---------- | ---- |
| 源文本 | 被译作品 | 版权／CC／合同授权 | 无翻译权不得开工；CC BY-NC 不得商用 |
| 译文 | 交付物 | 合同约定／项目许可 | 署名、改编声明、传播范围 |
| 工具 | 转换器、检查器、CAT | MIT／Apache-2.0／GPL／AGPL／LGPL | 分发与网络服务义务 |
| 模型 | MT／LLM／嵌入模型 | Apache-2.0／MIT／CC-BY-NC／OpenRAIL／自定义 | 商用限制、输出归属、训练数据条款 |
| 数据 | 术语库、TM、语料 | CC／项目内部／第三方 | 许可不明不得入库或复用 |
| 依赖 | 库、字体、图标 | SPDX 标识 | 许可证兼容性、SBOM |

## 2. 工具许可证速查

| 工具 | 许可证 | 分发／网络义务 | 备注 |
| ---- | ------ | -------------- | ---- |
| LanguageTool | LGPL-2.1+ | 修改库须开源；动态链接可用 | Java；HTTP API 需评估 |
| Harper | Apache-2.0 | 保留声明 | Rust；离线语法检查 |
| Vale | MIT | 保留声明 | Go；散文 linter |
| textlint | MIT | 保留声明 | Node；无内置规则 |
| proselint | BSD-3-Clause | 保留声明 | Python |
| RedPen | Apache-2.0 | 保留声明 | Java |
| alex／write-good／cspell | MIT | 保留声明 | Node |
| typos | MIT／Apache-2.0 | 保留声明 | Rust |
| autocorrect | MIT | 保留声明 | Rust；CJK 空格与标点；**含 1 处 unsafe（halfwidth.rs），未声明 forbid(unsafe_code)** |
| OmegaT | GPL-3.0 | 分发衍生作品须 GPL | CAT；TMX／XLIFF／TBX |
| Weblate | GPL-3.0 | 分发衍生作品须 GPL | 自托管平台 |
| Translate Toolkit | GPL-2.0-or-later | 分发衍生作品须 GPL | 格式转换 |
| Okapi Framework | Apache-2.0（文档 CC-BY-SA） | 保留声明 | XLIFF／TMX |
| LibreTranslate | AGPL-3.0 | 网络服务也触发开源义务 | 自托管 MT |
| Argos Translate | MIT 或 CC0 | 保留声明 | 离线 MT |
| CTranslate2 | MIT | 保留声明 | 推理引擎 |
| BabelDOC／PDFMathTranslate | AGPL-3.0 | 网络服务触发开源义务 | PDF 翻译；BabelDOC 主语言已为 Rust；只宜作独立外部进程 |
| Docling | MIT | 保留声明 | 文档解析 |
| MinerU | Apache-2.0＋附加条款 | 超规模商用需单独许可 | 注意附加条款 |
| Marker | 代码 Apache-2.0；权重 OpenRAIL-M | 模型许可单独评估 | 权重限制 |
| COMET | 代码 Apache-2.0；wmt22-comet-da 权重 Apache-2.0；CometKiwi／XCOMET 权重 CC-BY-NC-SA-4.0 | 非商业权重不得商用；XCOMET 商用须联系 Unbabel 授权 | 评估指标；不作发布门 |
| MetricX-24 | 代码 Apache-2.0；权重模型卡标注 Apache-2.0 | 保留声明 | 评估指标 |
| sacreBLEU | Apache-2.0 | 保留声明 | 评估；含显著性检验 |
| GEMBA | CC-BY-SA-4.0 | 保留声明；需 API | LLM 评判 |
| OpenXLIFF | EPL-1.0 | 保留声明 | XLIFF 1.2／2.0／2.1／2.2 校验 |
| Weblate／Translate Toolkit | GPL-3.0 | 分发衍生作品须 GPL | QA 检查项与 pofilter 规则可借鉴 |

> 以上为常见项目的公开许可证概览，检索日 2027-01-01；使用前须核对具体版本与 LICENSE 文件。

## 3. 模型许可证风险

| 类型 | 示例 | 风险 | 处置 |
| ---- | ---- | ---- | ---- |
| 宽松开源 | Apache-2.0／MIT | 低；保留声明 | 登记版本与许可证 |
| 非商业 | CC-BY-NC | 不得商用、不得用于付费出版 | 仅内部研究；或换模型 |
| OpenRAIL | 带使用限制 | 用途限制、下游义务 | 逐条核对允许用途 |
| 自定义／研究许可 | 仅研究、仅非商业 | 高风险 | 法务确认；默认不用 |
| 地域与月活限制 | Hunyuan-MT（Tencent Hunyuan Community License）；Hy-MT（TENCENT HY COMMUNITY LICENSE，须分别登记） | 排除欧盟、英国、韩国；月活超 1 亿须另行许可；输出不得用于训练其他模型 | 逐项登记；不得混用两仓条款 |
| 商业 API | 服务条款 | 数据保留、训练使用、输出归属 | 评估 DPA；保密材料不上传 |

## 4. 交付合规

* 交付物保留源文许可声明、作者署名、出处；不得移除 `reprinted with permission` 等说明。
* 译文许可按合同；无约定时在交付说明写明使用限制。
* 工具与模型的许可证声明放入项目档案；需要时随交付附第三方声明。
* 生成 SBOM（CycloneDX 或 SPDX）记录依赖与许可证；发布物附 provenance（如适用）。
* 许可证不明的数据、术语库、TM 条目不得入库、不得复用；先查证再登记。

## 5. 检查清单

* [ ] 源文本翻译权、出版权、传播权、图片许可已确认。
* [ ] 工具许可证与分发／网络义务已评估；AGPL／GPL 已登记。
* [ ] 模型许可证已核验；非商业／研究许可未用于出版。
* [ ] 数据与术语库许可可追溯；不明者未入库。
* [ ] 交付物保留署名、许可与出处。
* [ ] 第三方声明与 SBOM（如适用）已生成。
* [ ] 许可证结论有凭证（许可全文、检索日期、法务意见）。

## 6. 许可证警示表

| 警示 | 对象 | 规则 |
| ---- | ---- | ---- |
| 网络服务触发开源义务 | AGPL 工具（BabelDOC、PDFMathTranslate、LibreTranslate） | 只作独立外部进程调用，不链接、不改写；评估商用影响 |
| 非商业权重 | COMET 的 CometKiwi／XCOMET 权重（CC-BY-NC-SA-4.0） | 学术非商用；商用前取得授权或换权重；wmt22-comet-da 为 Apache-2.0 |
| 地域与月活限制 | Hunyuan-MT 与 Hy-MT（两份不同的自定义许可） | 分别登记；确认使用地域与规模；输出不得训练其他模型 |
| 含 unsafe 的 Rust 工具 | autocorrect（MIT，含 1 处 unsafe） | 只作外部 CLI 调用；若宿主项目禁用 unsafe，不得直接链接其 crate |
| 无许可证文件 | immersive-translate/prompts、LTAC-Global/TBX-Basic_dialect | 只可参考做法，不得复制代码或数据 |
