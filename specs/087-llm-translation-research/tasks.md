# 087 任务清单

> 计数与勾选以本文件为准；每批完成即勾选并在提交信息引用批次号。配额数字与 manifest 实测同步更新，不在 spec 复述计数（ADR-0015）。

## R1 检索与核验

- [ ] T-01 主检索（98 组）与补检索（55 组）结果归档，`search/manifest*.tsv` 失败项清零或登记。
- [ ] T-02 候选逐条 `gh api` 核验（存在性、stars、license、pushed_at、archived、language），产出 `results/repos-manifest.jsonl`。
- [ ] T-03 人工复核 LLM 判据，剔除误入项；`results/repos-quota.md` 逐类计数 ≥ 下限。
- [ ] T-04 纠正失效仓库名（vecalign→thompsonb/vecalign 等），并在失败台账登记。

## R2 精读级（30 项目）

- [ ] T-05 翻译主干：translation-agent、PDFMathTranslate、BabelDOC、bilingual_book_maker、GalTransl、immersive-translate、markitdown、docling、manga-image-translator、BallonsTranslator。
- [ ] T-06 格式与存储：marker、MinerU、PyMuPDF4LLM、Unstructured、llama_index、remark、pandoc。
- [ ] T-07 对齐与质量：vecalign、simalign、awesome-align、LASER、SONAR、COMET（含 xCOMET 分支）、BLEURT、promptfoo。
- [ ] T-08 模型与多语：Hunyuan-MT、Seed-X、Tower、ALMA、SeamlessM4T。
- [ ] T-09 公式图表：LaTeX-OCR、UniMERNet、Nougat、GOT-OCR2、olmOCR、InternVL、Qwen-VL、molmo、Vary。
- [ ] T-10 拼写与书目：pycorrector、Harper、LanguageTool、typos、autocorrect、paper-qa、STORM、gpt-researcher、zotero-gpt。

## R3 结构审读级（其余配额项）

- [ ] T-11 C1 综合翻译补足 30 primary（含字幕/屏幕/桌面端/服务器），每项 ≥3 证据。
- [ ] T-12 C3／C4／C7／C8 多格式子项各 ≥5，缺口的生态说明写入报告。
- [ ] T-13 C2／C12／C13／C14／C15／C16／C17／C18 各 ≥5 primary 卡。
- [ ] T-14 配额总表复核：primary 去重、cross 引用不计配额、失败项剔除。

## R4 主题分册

- [ ] T-15 00 总览与选型矩阵（按“格式保真、术语一致性、对齐可追溯、成本、许可证”五维）。
- [ ] T-16 01 学术文献；02 EPUB；03 AsciiDoc；04 HTML；05 PDF；06 Markdown；07 PO。
- [ ] T-17 08 多语与混语拼写；09 原文—译文链接对应；10 翻译哲学与方法论；11 整书与公版书（含版权地域性）。
- [ ] T-18 12 参考文献与格式存储；13 公式与图表；14 校对与质量评估；15 多语互译与中译英。
- [ ] T-19 全册链接与引文核对，`sep check doc-size` 与 markdownlint 通过。

## R5 建议书目

- [ ] T-20 核心精读 30–50 种（标注具体章节与阅读目的）。
- [ ] T-21 专题深读与工具标准册；GB/T 7714-2025 著录。
- [ ] T-22 逐条核证（ISBN/DOI/URL/commit/标准号＋检索日），失败项显式登记。
- [ ] T-23 书目总索引与分层建议（必读／专题／标准／源码）。

## R6 收口

- [ ] T-24 `sep check doc-size`／markdownlint／链接检查全绿。
- [ ] T-25 结论摘要移交 `specs/088` 与 `translation-methodology` skill；提交推送并核对远端 CI。
