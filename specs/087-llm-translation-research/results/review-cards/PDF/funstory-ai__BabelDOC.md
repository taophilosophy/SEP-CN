# funstory-ai/BabelDOC 源码研读卡

- 仓库：https://github.com/funstory-ai/BabelDOC @ `9db85baad07e55dfd896f7b55507f9099925c9dd`
- 元数据（2026-12-27 核验）：10,032 stars；主语言 Rust（Python 前端/编排）；AGPL-3.0；`pushed_at` 2026-12-21；未归档；默认分支 `main`
- 类别：C6 PDF（primary）；C14 格式存储、C10 原文—译文链接对应（cross）
- 精读级别：**精读级**

## 1 LLM 判据

`babeldoc/main.py:453-522` 提供 `--openai`、`--openai-model`、`--openai-base-url`、`--openai-term-extraction-model`、`--openai-reasoning`／`--openai-thinking` 等选项；`babeldoc/translator/translator.py:230-297` 直接构造 `openai.OpenAI` 客户端；**术语抽取使用独立模型**（`--openai-term-extraction-model`，L476-488），翻译与抽取分离。

## 2 结构

```text
babeldoc/glossary.py             术语表：CSV 读写、归一化、hyperscan 多模式匹配、自动抽取投票
babeldoc/translator/translator.py LLM 翻译器：prompt、缓存影响参数、公式/富文本占位符、重试
babeldoc/format/pdf/document_il/il_version_1.py  文档中间语言（IL）：页/段/字符/公式/样式对象
babeldoc/format/pdf/high_level.py PDF 解析→版面→段落→翻译→排版 编排
babeldoc/format/pdf/translation_config.py        共享上下文、用户/自动术语表合并
babeldoc/rust_*.py               Rust 服务桥（parser/layout/scan/translation/writer）
babeldoc/main.py                 CLI
```

**架构要点：Python 负责编排与 LLM 调用，Rust 负责 PDF 解析、版面、排版与写回**（`rust_layout_service.py`、`rust_parser_service.py`、`rust_translation_service.py`、`rust_writer_service.py`、`rust_scan_service.py`）。这正符合“重解析与保真用 Rust、模型调用在外层”的分层原则。

## 3 关键证据（源码行）

1. **术语表条目与归一化**：`glossary.py:15-20` `GlossaryEntry(source, target, target_language)`；`glossary.py:94-100` `normalize_source()` 小写＋空白折叠；`glossary.py:103-107` 按规范化源词去重。
2. **hyperscan 多模式匹配**：`glossary.py:110-160` 把全部术语编译为 hyperscan 数据库，按 20,000 条分块，`HS_FLAG_CASELESS | HS_FLAG_SINGLEMATCH`；`glossary.py:220-240` `get_active_entries_for_text()` 用 `Scratch` 扫描并回调收集命中。**这是目前读到的最工程化的术语命中实现**：可处理数万条术语、大小写不敏感、长词优先。
3. **CSV 术语表契约**：`glossary.py:162-199` `from_csv()` 要求 `source`／`target` 两列，可选 `tgt_lng` 并按目标语过滤；`glossary.py:202-218` `to_csv()` 导出同构 CSV。可直接映射为 SEP-CN TBX 的“导出 CSV 快照 → 注入提示词”链路。
4. **自动抽取术语投票**：`glossary.py:85-92` `from_auto_extracted_entries()` 按源词拼写票数选最频形式；`translation_config.py:113-141` `finalize_auto_extracted_glossary()` 对每个源词的目标译法做多数投票，并把每次抽取作为“源拼写票”保留；`translation_config.py:143-173` `get_glossaries_for_translation()` 合并用户术语表与自动表、按已登记术语去重。
5. **术语注入分模型**：`main.py:476-488` 术语抽取模型独立于翻译模型；`main.py:321-322` `--custom-system-prompt`；`main.py:338-341` `--glossary-files`；`main.py:354-358` `--no-auto-extract-glossary`；`main.py:384-387` `--save-auto-extracted-glossary`。
6. **默认翻译提示词极简**：`translator.py:285-297`：system 只有 “You are a professional,authentic machine translation engine.”；user 为 “;; Treat next line as plain text input… output translation ONLY… NO explanations. NO notes.”。**术语如何进 prompt 不在此函数**（由 Rust 侧注入，见第 7 条），但这也说明：提示词本身不承担术语与文风约束，必须靠结构化注入。
7. **缓存影响参数覆盖模型/提示/温度/推理**：`translator.py:237-260` `add_cache_impact_parameters("temperature"…)`、`"model"`、`"prompt"`、`"reasoning"`、`"thinking"`、`"enable_json_mode_if_requested"`；`translator.py:270-276` 对 `openai.RateLimitError` 指数退避重试最多 100 次。**这正是我们 JSONL 账本要记录的 `prompt_sha256/model/params` 集合**。
8. **公式占位符可逆**：`translator.py:366-368` `get_formular_placeholder(id)` 返回 `("{v<id>}", "{\\s*v\\s*<id>\\s*}")`——既给模型看 `{v1}`，又给回填一个允许空格的正则；`translator.py:370-376` 富文本用 `<style id='…'>` 包裹。比 PDFMathTranslate 的 `<b>` 标签更稳健。
9. **文档 IL（页/段/字符/公式对象）**：`document_il/il_version_1.py:627-736` `PdfCharacter` 带 `visual_bbox`（L646）、`pdf_character_id`（L682）、`formula_layout_id`（L715）；`il_version_1.py:1170-1262` `PdfParagraph` 带 `pdf_paragraph_composition`（L1189）、`debug_id`（L1235）、`layout_id`（L1247）；`il_version_1.py:1263-1370` `Page` 持 `pdf_paragraph[]`（L1309）；`il_version_1.py:1371` `Document`。**这是 ADR-0141 源映射的直接范本**：段/字符/公式各有稳定 id 与 bbox，可用于“译文段 → 源页/源字符”的双向定位。
10. **跨段上下文快照**：`translation_config.py:40-52` `first_paragraph`、`recent_title_paragraph` 保存标题上下文快照，供后续段翻译使用；`translation_config.py:51` 自动术语表引用。**解决“本节标题/上文语境”跨段一致性**，可与我们的 `heading_path` 字段对齐。
11. **扫描件检测与 OCR 模式**：`main.py:270-310` `--skip-scanned-detection`、`--ocr-mode auto/on/off`、`--no-remove-occluded-text`；`high_level.py:273` 前置门禁拒绝纯扫描；按需分类段落。**扫描 PDF 的失败显式化**值得写进 PDF 章节。
12. **中间产物账**：`high_level.py:1083-1084` 写出 `paragraph_finder.json`、`styles_and_formulas.json`；`high_level.py:1267-1271` 术语表 CSV 与 `mono/dual/glossary` 三产物；`high_level.py:1302-1303` 自动术语表路径回传。**产物可审计、可复算**，与 SEP-CN `specs` 证据链同构。

## 4 对齐与链接机制

- 级：`PdfCharacter` 有 bbox 与字符 id；`PdfParagraph` 有 `layout_id` 与 `debug_id`；翻译后的段落仍可回指源 IL 对象。
- 文本级：翻译请求按段发送，术语命中由 hyperscan 在段内完成；段落与源 PDF 的绑定关系保存在 IL 与中间 JSON 中。
- **结论**：BabelDOC 是目前读到“源映射能力最强”的开源 PDF 翻译项目；它的 IL 设计可直接为 ADR-0141 提供字段清单参考（段 id、bbox、字符 id、公式 id、上下文快照）。

## 5 术语与一致性机制

- 双术语表：用户 CSV＋自动抽取；自动抽取多模型投票；术语命中用 hyperscan；术语注入按目标语过滤（`tgt_lng`）。
- 目标语过滤与翻译模型分离，避免“术语抽取模型＝翻译模型”的耦合。
- 缺陷：自动术语表以源词拼写投票选形，未做概念级消歧；同一源词多义时可能合并；无 SEP-CN TBX 的 concept id／状态机。

## 6 可借鉴点（对 SEP-CN／魔法书）

- **TBX→CSV 快照→hyperscan 命中→按段注入** 的链路可直接移植到 `sep ledger` 的 `terms_sha256` 与提示词注入。
- **IL 对象模型**（页/段/字符/公式/bbox/debug_id）是 ADR-0141 源映射字段的直接参考；魔法书 `<!-- p.N -->`＋`[^pgN]` 可视为“页级 IL”。
- **缓存影响参数**（model/prompt/temperature/reasoning）应成为 JSONL 账本的强制字段，任何变更即缓存失效。
- **术语抽取与翻译分模型**：SEP-CN 可用小模型做 TBX 候选抽取，主模型只翻正文，降低术语幻觉。
- **重试策略**（RateLimit 指数退避最多 100 次）与“扫描件前置拒绝”可写入 `rules/05` 的 LLM 调用纪律。

## 7 风险与局限

- AGPL-3.0：代码不可直接并入 BSD-2-Clause 仓库，只能借鉴设计与接口。
- Python 编排层与 Rust 服务跨进程通信，部署与调试复杂；小项目不必照搬。
- 自动术语抽取的投票机制在低资源语言/专业术语稀疏时可能放大错误；需人工复核（与 SEP-CN “先登记后使用”一致）。
- 默认提示词不携带文风与反欧化规则；若直接用，中文质量仍取决于模型默认行为。
