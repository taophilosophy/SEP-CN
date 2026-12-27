# microsoft/markitdown 源码研读卡

- 仓库：https://github.com/microsoft/markitdown @ `3ad018d01cdd2227f8e0942c18b199df547503b5`
- 元数据（2026-12-27 核验）：204,735 stars；Python；MIT；`pushed_at` 2026-12-14；未归档；默认分支 `main`
- 类别：C14 格式存储（primary）；C3 EPUB、C5 HTML、C6 PDF、C7 Markdown（cross）
- 精读级别：**精读级**

## 1 LLM 判据

`README.md:9` 定位为“convert various files to Markdown for use with LLMs”；`packages/markitdown/src/markitdown/converters/_image_converter.py:16-75` 在配置 `llm_client`／`llm_model` 时调用多模态 LLM 生成图片描述；`packages/markitdown-ocr` 插件用 LLM Vision 做嵌入图 OCR（`README.md:133`）。核心转换不依赖 LLM，但它是 LLM 文档管线的事实标准“前置 IR 层”。

## 2 结构

```text
packages/markitdown/src/markitdown/
  _markitdown.py            转换器注册与调度（优先级栈）
  converters/               每格式一个 DocumentConverter
    _pdf_converter.py       PDF（含可选 OCR/版面）
    _docx_converter.py      DOCX（mammoth → HTML → Markdown）
    _xlsx_converter.py      XLSX（表格）
    _pptx_converter.py      PPTX
    _epub_converter.py      EPUB（解包 OPF → HTML 转换）
    _html_converter.py      HTML → Markdown（markdownify）
    _image_converter.py     图片元数据＋LLM 描述
    _zip_converter.py       递归遍历压缩包
    _llm_caption.py         LLM 图片描述适配
  _base_converter.py        DocumentConverter 协议
  _stream_info.py           MIME/扩展名/字符集识别
```

## 3 关键证据（源码行）

1. **转换器注册栈与优先级**：`_markitdown.py:246-270` 先注册通用转换器（PlainText／Zip／Html，`PRIORITY_GENERIC_FILE_FORMAT`），再注册具体格式（Docx、Xlsx、Xls、Pptx、Audio、Image、Ipynb、Pdf、OutlookMsg、Epub、Csv）；注释明确“后注册者优先尝试”（L243-245）。这是**格式路由的单一入口**，可借鉴到 SEP-CN 源格式分派（PDF／HTML／EPUB／DOCX）。
2. **EPUB 走 HTML 转换器**：`converters/_epub_converter.py:29-36` `EpubConverter(HtmlConverter)`，`convert()` 解包 `META-INF/container.xml`、读 `content.opf` 元数据（title／authors／language／publisher／date／description／cover，L56-75），再逐 spine 文档交给 HTML 转换器。**EPUB 不是独立解析器，而是“容器＋HTML”组合**——这与我们 skill 里 EPUB 章节的设计一致。
3. **HTML 转换器**：`converters/_html_converter.py:21-110` `HtmlConverter`，`convert()` 与 `convert_string()` 两个入口；基于 `markdownify` 保留标题／列表／表格／链接（`README.md:9-10` 声明）。
4. **PDF 转换器**：`converters/_pdf_converter.py:519-575` `PdfConverter`，`convert()` 进入 `pdf_context(pdf_limits)` 并调 `_convert_pdf`；依赖缺失时抛 `MissingDependencyException`（L556-563）而不是静默失败——符合“抓取／解析失败显式化”。
5. **图片 LLM 描述**：`converters/_image_converter.py:39-78`：先 `exiftool` 元数据（ImageSize／Title／Caption／Description／Keywords／Artist／Author／DateTimeOriginal／CreateDate／GPSPosition），再在 `llm_client`＋`llm_model` 均存在时调 `_get_llm_description(...)`，把结果写成 `# Description:` 段（L66-77）。**LLM 只用于增强，不改变主转换路径**，是可插拔设计。
6. **文件类型判定**：`_stream_info.py` 由 MIME、扩展名、字符集共同判定；`accepts()` 在 EPUB 转换器里同时接受扩展名与 MIME 前缀（`_epub_converter.py:39-53`），避免仅靠扩展名误判。
7. **插件化 OCR**：`packages/markitdown-ocr`（独立包）为 PDF／DOCX／PPTX／XLSX 提供 OCR，复用同一 `llm_client`／`llm_model` 模式（`README.md:133`）；主包不硬依赖 OCR/LLM。
8. **无翻译与无对齐**：全仓没有翻译提示词、没有术语表、没有源映射；它的价值是“把任意格式变成结构化 Markdown”，为后续 LLM 翻译提供稳定输入。**这正是 SEP-CN `en/` 镜像与魔法书 `en/` 转写所扮演的角色**，但 MarkItDown 不做保真校验，转换即丢结构细节的风险需由我们自己的 `fidelity`／`en-integrity` 门禁补。

## 4 对齐与链接机制

无。`DocumentConverterResult` 只返回 Markdown 字符串；不保留源文件页码、段落号或坐标。因此**不能作为源映射工具**，只能作为“前置 IR 生成器”；若要实现 ADR-0141 的旁路源映射，需要在我们自己的转换层额外记录段 ID 与源位置（或使用 BabelDOC／Docling 的坐标信息）。

## 5 术语与一致性机制

无。术语治理完全在上游（翻译前注入），MarkItDown 不介入。

## 6 可借鉴点

- **“容器＋内容格式”组合转换**（EPUB＝ZIP＋OPF＋HTML；DOCX＝ZIP＋XML→HTML）可直接借鉴到 skill 的多格式章节，避免为每格式写一套解析器。
- **转换器优先级栈**与 `accepts()` 双重判定（MIME＋扩展名）是格式路由的稳健做法。
- **LLM 仅作可选增强**（图片描述／OCR），主路径离线可跑；这与 SEP-CN “机检离线、LLM 不入门禁裁判”边界一致。
- **依赖缺失显式异常**（`MissingDependencyException`）与 `pdf_limits` 预算参数值得写进我们的源审计章。

## 7 风险与局限

- Markdown 输出为“可读优先”，不保证版式、脚注、公式、表格跨页等学术要素无损；**不能替代 SEP-CN 的 `html/→en/` 保真转换与 `sep check fidelity`**。
- 无页码／段落 ID／坐标，无法做译文—原文逐段对应。
- 图片描述依赖外部 LLM 服务，涉及保密与数据出境边界；项目规则要求默认不上传未公开材料。
- MIT 许可，可参考；但它是“输入侧工具”，不是“翻译质量工具”，不应计入翻译配额的核心能力评分。
