# PDFMathTranslate 源码研读卡

- 仓库：https://github.com/PDFMathTranslate/PDFMathTranslate @ `ce0c0a94ba1d46b7f4b84eff1f1f86eb38e62b09`
- 元数据（2026-12-27 核验）：39,294 stars；Python；AGPL-3.0；`pushed_at` 2026-12-27；未归档；默认分支 `main`
- 类别：C6 PDF（primary）；C1 综合翻译、C14 格式存储（cross）
- 精读级别：**精读级**

## 1 LLM 判据

`pdf2zh/translator.py:10-13` 直接导入 `deepl`／`ollama`／`openai`；`translator.py` 内有大量 `do_translate` 实现（L176、211、245、272、318、361、463、534、608、736、780、821、854、1093、1173），覆盖 OpenAI／Ollama／Azure／腾讯等。默认 Google 只是兜底服务，LLM 服务为一级支持。

## 2 结构

```text
pdf2zh/pdf2zh.py        CLI 入口（--prompt、--babeldoc、--ignore-cache 等）
pdf2zh/high_level.py    translate / translate_stream / translate_patch 编排
pdf2zh/converter.py     版式解析、段落切分、公式占位、并行翻译、回填排版
pdf2zh/translator.py    多引擎翻译器基类＋各服务实现＋缓存键
pdf2zh/cache.py         SQLite 翻译缓存（peewee）
pdf2zh/kernel/          新一代 kernel（legacy／precise／v2_bridge／v2_worker）
pdf2zh/ocr.py           扫描页 OCR
pdf2zh/doclayout.py     版面检测
```

## 3 关键证据（源码行）

1. **翻译缓存以“引擎＋参数＋原文”为唯一键**：`pdf2zh/cache.py:14-27` 定义 `UNIQUE(translate_engine, translate_engine_params, original_text) ON CONFLICT REPLACE`；`cache.py:31-70` 实现递归参数排序与 JSON 序列化，保证同参同文命中；`translator.py:83-89` 提供 `add_cache_impact_parameters`，把影响质量的参数纳入键。**这是本项目最值得移植的机制之一**：等价于“段级 memoization”，可作为 `sep ledger` 的段缓存与幂等 compose 基础。
2. **默认提示词**：`translator.py:115-158`。默认 user prompt 为 “You are a professional, authentic machine translation engine… Translate the following markdown source text to {lang_out}. Keep the formula notation {v*} unchanged…”；自定义模板用 `string.Template.safe_substitute(lang_in, lang_out, text)`（L119-130）。**提示词可定制但仍无术语表／文档上下文／目标语篇法**。
3. **公式占位符**：`translator.py:157-172` 定义 `get_rich_text_left_placeholder(id) = "<b{id}>"`、`get_formular_placeholder(id) = "<b{id}></b{id}>"`；`converter.py:330-345` 把公式字符栈合成为 `{v<id>}` 占位（`sstk[-1] += f"{{v{len(var)}}}"`）；`converter.py:355-359` 的 `worker` 对 `^{v\d+}$` 直接跳过翻译、空白也跳过。**先占位、后回填、公式不译**是格式保真的关键路径，值得 SEP-CN 公式保护借鉴（但本仓库用 `{v*}` 而非 HTML 标签，避免污染 Markdown）。
4. **段落级并行翻译**：`converter.py:347-380` 用 `ThreadPoolExecutor(max_workers=self.thread)` 提交 `worker(s)`，逐段调用 `self.translator.translate(s)`（L359）；失败重试 `@retry(wait=wait_fixed(1))`（L348）。**按段并行**而非按页并行，利于缓存命中与顺序回填。
5. **双语输出**：`high_level.py:556-670` `translate()` 调 `translate_stream` 得 `s_mono, s_dual`，落盘 `{filename}-mono.pdf` 与 `{filename}-dual.pdf`（L653-663）；`pdf2zh.py:189-206` 提供 `--babeldoc` 与 `--ignore-cache` 开关。**双语对照是产物级需求**，与我们“译文—原文链接对应”目标同向。
6. **BabelDOC 作为实验后端**：`pdf2zh.py:360` 与 `pdf2zh.py:405-408` 导入 `babeldoc.high_level.async_translate`、`babeldoc.translation_config.TranslationConfig`，说明作者把“文档结构解析＋翻译＋重排”拆成独立后端（见 BabelDOC 卡）。
7. **版式与公式保护声明**：`README.md:53-55` “Preserve formulas, charts, table of contents, and annotations”；`README.md:266-269` OCR 段落在版面区域内重组、检测到的图／表／独立公式保持不动；`README.md:299-301` 列出 `layout_extract → layout_mask → paragraph_parse → translation → typesetting` 的计时阶段。**这条流水线分层可作为我们 PDF／扫描件处理章的骨架**。
8. **无源映射字段**：全仓未出现把译文段 ID 写回源 PDF 坐标或源行号的持久化结构；双语 PDF 靠页面坐标并排，**文本层不可机检对应关系**。ADR-0141 的旁路源映射可补此缺。

## 4 对齐与链接机制

- 页面级：双语 PDF 以坐标重排实现视觉对照；无文本级锚点。
- 段落级：段落由 `doclayout`＋文本聚类得到，未持久化段落 ID 与源坐标的映射；缓存键以原文文本为身份（`cache.py:14-27`），可反推“原文→译文”，但**不可反推译文在源 PDF 的位置**。
- 结论：格式保真强、可追溯弱；适合“成品双语 PDF”，不适合“逐段审校”。

## 5 术语与一致性机制

- 支持自定义 prompt（`pdf2zh.py:130-132`、`translator.py:115-130`），可人工把术语表塞进模板；**无结构化术语注入、无一致性校验、无术语命中统计**。
- 缓存可保证同文同译（相同原文在相同参数下复用），属于被动的“重复一致”，不是概念级术语治理。

## 6 可借鉴点

- **SQLite 缓存键设计**（引擎＋参数＋原文）可移植为 `sep ledger` 的段级缓存与 compose 幂等判据。
- **公式占位符方案**（`{v<id>}` 文本占位，而非 HTML 标签）与 SEP-CN “公式定界符原样保留、`check math-zh` 硬门”可互补：前者用于 PDF 文本流，后者用于 Markdown。
- **按段并行＋顺序回填**可直接借鉴到 LLM 初译批处理（与 `rules/05` 并发纪律、`sep ledger` 段 ID 对齐）。
- **BabelDOC 后端拆分**提示我们：格式解析／翻译／重排应分层，不要把提示词与 PDF 版面逻辑耦合。

## 7 风险与局限

- AGPL-3.0：参考实现与思想可以，直接复制代码进入 BSD-2-Clause 项目有许可冲突风险（本卡只做研读，不复制代码）。
- 段落切分依赖版面模型与 OCR，扫描件质量差时段落边界不稳；源映射缺失使其难以做逐段审校。
- 默认提示词无目标语篇法，中文欧化风险与通用 LLM 翻译相同；需要 SEP-CN 的 D-1…D-16 提示词与核对单来补。
- 缓存以原文全文为键，长段落重复率高时命中好，但**术语或提示词变化**只能靠 `add_cache_impact_parameters` 手工登记，易漏。
