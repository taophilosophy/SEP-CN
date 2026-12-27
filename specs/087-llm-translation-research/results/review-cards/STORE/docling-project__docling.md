# 源码研读卡：docling-project/docling（统一文档中间表示与格式存储）

* 类别：STORE｜Stars 72,481｜主语言 Python｜许可证 MIT（GitHub API 实测，2026-12-28）
* commit：`168a5cba42d953604ff1c2fd7c6fe6e848e0efcb`（2026-12-27 浅克隆）
* 源码：`C:/Users/ykla/.cache/llm-tr-research/repos/STORE/docling-project__docling/`

## 整体构造

统一文档转换与结构化 IR：多格式后端（`docling/backend/asciidoc_backend.py`、`epub_backend.py`、`html_backend.py`、`md_backend.py`、`latex_backend.py`、`msexcel_backend.py` 等）→ 数据模型（`docling/datamodel/document.py`）→ 分块与序列化。为 LLM 下游提供带版面与结构信息的文档对象，而非纯平面文本。

## 关键源码证据

* `docling/datamodel/document.py:134` `InputDocument(BaseModel)`，L162 初始化、L299 `_reject_filesize`、L309 `_init_doc`、L345 `release`：输入文档生命周期与显式拒收（超限／不可解析）建模。
* `docling/datamodel/document.py:403` `DocumentFormat(str, Enum)`：格式枚举作为 IR 边界；L419 `ConversionAssets`、L433–456 `has_errors`／`has_timeout_errors`／`has_inference_errors`／`has_parse_errors`／`save`，L529 `load`，L612 `ConversionResult`：把错误按类显式化并落盘为可复算资产，而非静默跳过。
* `docling/datamodel/document.py:634–649` `_DummyBackend` 实现 `is_valid`、`supported_formats`、`supports_pagination`、`unload`：后端契约的最小示例，说明格式适配是插件式接口。
* `docling/backend/` 下同时有 `asciidoc_backend.py`、`epub_backend.py`、`html_backend.py`、`md_backend.py`、`latex_backend.py`：覆盖本项目调研的多数源格式。

## 对本项目的可借鉴点

1. **错误分类显式化**：`has_parse_errors`／`has_inference_errors`／`has_timeout_errors` 与 SEP-CN“抓取失败显式化”“判官崩溃不得读成被判对象失败”（ADR-0075）同构；SEP-CN 的 `sep ledger check` 报告宜把“解析失败、模型失败、守恒失败”分列，不合并成单一退出码。
2. **统一 IR 与多后端契约**：SEP-CN 的 `en/`↔`html/` 转换与魔法书扫描转写→`en/` 各有独立链，但可共享“段落身份＋标记＋页锚”的 IR 字段；`ConversionAssets.save/load` 的资产化思路适用于旁路源映射（ADR-0141）。
3. **格式覆盖横向印证**：AsciiDoc／EPUB／HTML／Markdown／LaTeX 共用一个数据模型，说明“多格式翻译”的工程关键不在提示词，而在转换后能否保住结构与错误状态。

## 局限

本身不是翻译器，LLM 能力在下游装配；转换为结构化 IR 时仍可能丢失扫描件的原书页界与手写批注，需与魔法书 `baseline/transcription` 与页锚台账配合使用。
