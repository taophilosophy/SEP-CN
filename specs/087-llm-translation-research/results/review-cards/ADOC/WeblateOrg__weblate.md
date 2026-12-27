# 源码研读卡：WeblateOrg/weblate（AsciiDoc／PO 本地化与 AI 插件）

* 类别：ADOC／PO｜Stars 6,225｜主语言 Python｜许可证 GPL-3.0（GitHub API 实测，2026-12-28）
* commit：`9a6265100b07e2fa1131e6ea8d76666dcbd7784c`（blobless 部分克隆，2026-12-28）
* 源码：`C:/Users/ykla/.cache/llm-tr-research/repos/ADOC/WeblateOrg__weblate/`

## 整体构造

Web 本地化平台：文件格式适配层（`weblate/formats/convert.py` 等）把 AsciiDoc／Markdown／HTML 等转成 PO 单元 → 翻译记忆与机器翻译层（`weblate/memory/machine.py`、`weblate/machinery/*.py`）→ AI 辅助插件（`weblate/addons/ai.py`）→ 写回原格式。

## 关键源码证据

* `weblate/formats/convert.py:817–845`：`AsciiDocFormat[S, U, T](ConvertFormat)`，声明 `name = "AsciiDoc file"`、`autoload = ("*.ad", "*.adoc", "*.asciidoc")`、`format_id = "asciidoc"`、`check_flags = ("safe-html", "strict-same", "asciidoc-text")`；`convertfile()` 用 `translate.storage.asciidoc.AsciiDocFile` 解析并以 `convert_to_po()` 转成 PO（`msgctxt` 或 `merge` 去重，L828–838）；`save_content()` 用 `AsciiDocTranslator` 写回（L842–845）。
* `weblate/machinery/base.py:90–108`：`MachineTranslationError`、`MachineryRateLimitError`、`UnsupportedLanguageError`、`GlossaryAlreadyExistsError`：机器翻译服务的错误类型显式分层。
* `weblate/examples/mt_service.py:20` 与 `weblate/machinery/{aws,baidu,modernmt,apertium}.py`：术语感知（`GlossaryMachineTranslationMixin`）与可插拔服务接口。
* `weblate/addons/ai.py:85`：`EvaluationServiceUnavailableError(MachineTranslationError)`：AI 质量评估服务不可用时显式报错，不静默放行。

## 对本项目的可借鉴点

1. **结构化文档 ↔ PO 的往返契约**：AsciiDoc 用 `msgctxt` 保留重复段上下文，写回走专用 `AsciiDocTranslator`；这与 SEP-CN 的“禁止手改派生物、唯一写回入口”及魔法书页锚 `[^pgN]` 占位展开同构。
2. **服务错误不可吞**：`EvaluationServiceUnavailableError`／`MachineryRateLimitError` 对应 ADR-0075 与“抓取失败显式化”，可作为 `sep ledger` 与 `sep audit grammar --gate` 的错误分类参照。
3. **术语感知 MT 接口**：`GlossaryMachineTranslationMixin` 与 SEP-CN 术语先登记后使用一致；但本项目坚持 TBX 单一事实源、禁用数据库，不采纳 Weblate 的在线存储层。

## 局限

Weblate 以 PO 单元与在线协作为中心，非整书／百科自由 Markdown 的逐段哈希账本；其机器翻译与 AI 插件多为外部服务，不能证明模型输出的语言学质量；本仓采用 blobless 部分克隆，研读限于已检出文件。
