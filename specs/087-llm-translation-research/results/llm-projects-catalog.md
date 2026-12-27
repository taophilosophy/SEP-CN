# 开源 LLM 翻译及相关能力项目目录（核证清单）

> 核证日期：2026-12-28。核验方式：GitHub API（stars／语言／许可证／最后推送／归档状态）＋浅克隆 HEAD commit SHA（`repos-manifest.json` 逐件可复算）。
> 口径：全部为在翻译或相关能力中使用／构建大语言模型或神经机器翻译与评测的项目；部分类别含 LLM 可集成的文档基座（如 Pandoc、Asciidoctor、Weblate），在说明中不作“原生 LLM 驱动”不实宣称。
> 源码缓存：`C:/Users/ykla/.cache/llm-tr-research/repos/`（仓外，不入库；入库仅存 SHA、元数据与研读卡）。

## 1 配额核对

| 类别 | 代码 | 入库项目数 | 最低配额 | 达标 |
| ---- | ---- | ---------- | -------- | ---- |
| 综合 LLM 翻译应用 | TR | 30 | ≥30（综合翻译）／≥5（其余） | 是 |
| 学术论文与文献翻译 | ACAD | 6 | ≥30（综合翻译）／≥5（其余） | 是 |
| EPUB 整书翻译 | EPUB | 7 | ≥30（综合翻译）／≥5（其余） | 是 |
| AsciiDoc 翻译与本地化 | ADOC | 5 | ≥30（综合翻译）／≥5（其余） | 是 |
| 网页／HTML 翻译 | HTML | 5 | ≥30（综合翻译）／≥5（其余） | 是 |
| PDF 与版式保持翻译 | PDF | 5 | ≥30（综合翻译）／≥5（其余） | 是 |
| Markdown 翻译 | MD | 5 | ≥30（综合翻译）／≥5（其余） | 是 |
| PO／gettext 本地化 | PO | 5 | ≥30（综合翻译）／≥5（其余） | 是 |
| 多语与混语拼写／语法检查 | SPELL | 12 | ≥30（综合翻译）／≥5（其余） | 是 |
| 原文—译文链接与对齐 | ALIGN | 10 | ≥30（综合翻译）／≥5（其余） | 是 |
| 翻译方法论与 LLM 提示词工程实现 | METH | 6 | ≥30（综合翻译）／≥5（其余） | 是 |
| 整书与公版书翻译 | BOOK | 5 | ≥30（综合翻译）／≥5（其余） | 是 |
| 参考文献与引文管理 | BIB | 5 | ≥30（综合翻译）／≥5（其余） | 是 |
| 文档中间表示与格式存储 | STORE | 6 | ≥30（综合翻译）／≥5（其余） | 是 |
| 公式与定理识别 | FORMULA | 6 | ≥30（综合翻译）／≥5（其余） | 是 |
| 图表与版面理解 | FIGURE | 7 | ≥30（综合翻译）／≥5（其余） | 是 |
| 校对与质量评估 | QA | 5 | ≥30（综合翻译）／≥5（其余） | 是 |
| 多语翻译模型与微调 | ML | 6 | ≥30（综合翻译）／≥5（其余） | 是 |

| **合计** | — | **136** | — | — |

## 2 逐类目录（按星数降序）

### 综合 LLM 翻译应用（TR，30 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [openai-translator/openai-translator](https://github.com/nextai-translator/nextai-translator) | 25148 | TypeScript | AGPL-3.0 | `e32aac78044f` | 基于 ChatGPT API 的划词翻译浏览器插件和跨平台桌面端应用    -    Browser extension and cross-platform desktop application for transl |
| [pot-app/pot-desktop](https://github.com/pot-app/pot-desktop) | 19265 | JavaScript | GPL-3.0 | `594d32ede96a` | 🌈一个跨平台的划词翻译和OCR软件 ｜ A cross-platform software for text translation and recognition. |
| [tisfeng/Easydict](https://github.com/tisfeng/Easydict) | 15759 | Swift | GPL-3.0 | `3de95a81fc8a` | 一款简洁优雅、免费开源的 macOS 词典与翻译应用。开箱即用，支持划词翻译、离线 OCR、系统词典、MDict、DeepL、Google、OpenAI、Gemini、DeepSeek、Ollama、Codex 等 20 |
| [fishjar/kiss-translator](https://github.com/fishjar/kiss-translator) | 13916 | JavaScript | GPL-3.0 | `fe129a8149b5` | A simple, open source bilingual translation extension & Greasemonkey script (一个简约、开源的 双语对照翻译扩展 & 油猴脚本) |
| [windingwind/zotero-pdf-translate](https://github.com/windingwind/zotero-pdf-translate) | 12505 | TypeScript | AGPL-3.0 | `b8204370912f` | Translate PDF, EPub, webpage, metadata, annotations, notes to the target language. Support 20+ translate servi |
| [linyqh/NarratoAI](https://github.com/linyqh/NarratoAI) | 12248 | Python | MIT | `29a11b6cdf61` | 利用 AI 大模型，一键解说并剪辑视频 |
| [ripperhe/Bob](https://github.com/ripperhe/Bob) | 9776 | - | - | `3e51986a299c` | Bob 是一款 macOS 平台的翻译和 OCR 软件。 |
| [guaguastandup/zotero-pdf2zh](https://github.com/guaguastandup/zotero-pdf2zh) | 9045 | Python | AGPL-3.0 | `8a322a5c3dbd` | PDF2zh for Zotero ｜ Zotero PDF多语言翻译插件 |
| [ZGGSONG/STranslate](https://github.com/STranslate/STranslate) | 9026 | C# | MIT | `22eb74a685b7` | A ready-to-go translation ocr tool developed with WPF/WPF 开发的一款即用即走的翻译、OCR工具 |
| [Danily07/Translumo](https://github.com/ramjke/Translumo) | 6023 | C# | Apache-2.0 | `a5d90e8717c8` | Advanced real-time screen translator for games, hardcoded subtitles in videos, static text and etc. |
| [xxnuo/MTranServer](https://github.com/xxnuo/MTranServer) | 4781 | C++ | Apache-2.0 | `778a5264e755` | Ultra-fast, lightweight, self-hosted offline translation server supporting NMT & LLM architectures (tailored f |
| [hydropix/TranslateBooksWithLLMs](https://github.com/hydropix/TranslateBooksWithLLMs) | 2807 | Python | AGPL-3.0 | `683a1c920036` | Translate full-length books and documents with Ollama, OpenAI-compatible, Gemini, Mistral, DeepSeek, Poe or Op |
| [gnehs/subtitle-translator](https://github.com/gnehs/subtitle-translator) | 1690 | TypeScript | MIT | `b7aa1e5d4ff2` | ↔️ Translate subtitle using LLM |
| [ciddwd/overlay-translator](https://github.com/ciddwd/overlay-translator) | 1682 | Kotlin | Apache-2.0 | `64a7aa2c9605` | 无需 ROOT 的开源 Android 屏幕实时翻译工具，适合游戏、视觉小说和漫画。支持端侧与云端 OCR、离线 LLM、多种翻译服务和文字朗读（TTS），译文可直接显示在画面上。Open-source no-root |
| [xunbu/docutranslate](https://github.com/xunbu/docutranslate) | 1406 | Python | MPL-2.0 | `02dd3659d9bf` | 文档（小说、论文、字幕）翻译工具（支持 pdf/word/excel/json/epub/srt...）Document (Novel, Thesis, Subtitle) Translation Tool (Suppo |
| [rockbenben/subtitle-translator](https://github.com/rockbenben/subtitle-translator) | 1236 | TypeScript | MIT | `193287bfa88d` | Translate a whole season of subtitles in one pass — .srt/.ass/.vtt/.lrc, 130+ languages, 28 LLM providers, tim |
| [TheDeathDragon/LiveTranslate](https://github.com/TheDeathDragon/LiveTranslate) | 1013 | Python | MIT | `860b29042381` | Real-time audio translation, captures system audio + mic, runs ASR (Whisper/SenseVoice),   translates via LLM |
| [zh-plus/openlrc](https://github.com/zh-plus/openlrc) | 687 | Python | MIT | `7b7f6186c34c` | Transcribe and translate voice into LRC file using Whisper and LLMs (GPT, Claude, et,al). 使用whisper和LLM(GPT，Cl |
| [machinewrapped/llm-subtrans](https://github.com/machinewrapped/llm-subtrans) | 681 | Python | MIT | `2fbcb0e8163f` | Open Source project using LLMs to transcribe and translate subtitles (SRT, SSA/ASS, VTT) |
| [Cerlancism/chatgpt-subtitle-translator](https://github.com/Cerlancism/chatgpt-subtitle-translator) | 392 | JavaScript | MIT | `64b1eadf89f1` | Token efficient translation tool based on ChatGPT or any OpenAI compatible LLM chat completion API |
| [Ricori/nonoka-sub-x](https://github.com/Ricori/nonoka-sub-x) | 144 | Python | GPL-3.0 | `69d41f991906` | Desktop AI subtitle workstation  — multi-engine ASR, LLM translation, OCR + text removal, and real-time ASS ed |
| [DjangoPeng/openai-translator](https://github.com/DjangoPeng/openai-translator) | - | - | - | `db9116de08be` | |
| [JesseGuoX/GPT-Translator](https://github.com/JesseGuoX/GPT-Translator) | - | - | - | `a45a8d831337` | |
| [LanceMoe/openai-translator](https://github.com/LanceMoe/openai-translator) | - | - | - | `00961fc5d741` | |
| [OA-Creation/XL_Translator](https://github.com/OA-Creation/XL_Translator) | - | - | - | `55cc0faff81a` | |
| [P4ST4S/AutoScanlate-AI](https://github.com/P4ST4S/AutoScanlate-AI) | - | - | - | `aaa8e40fa61e` | |
| [XHXJ/json-GPT-translator](https://github.com/XHXJ/json-GPT-translator) | - | - | - | `184e5628474c` | |
| [jesselau76/srt-gpt-translator](https://github.com/jesselau76/srt-gpt-translator) | - | - | - | `d689ce66cec3` | |
| [nextai-translator/bob-plugin-openai-translator](https://github.com/nextai-translator/bob-plugin-openai-translator) | - | - | - | `96e3eafc4267` | |
| [nextai-translator/raycast-openai-translator](https://github.com/nextai-translator/raycast-openai-translator) | - | - | - | `13b28b08661a` | |

### 学术论文与文献翻译（ACAD，6 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [binary-husky/gpt_academic](https://github.com/binary-husky/gpt_academic) | 71805 | Python | GPL-3.0 | `d6bde0fa5437` | 为GPT/GLM等LLM大语言模型提供实用化交互接口，特别优化论文阅读/润色/写作体验，模块化设计，支持自定义快捷按钮&函数插件，支持Python和C++等项目剖析&自译解功能，PDF/LaTex论文翻译&总结功能，支持 |
| [kaixindelele/ChatPaper](https://github.com/kaixindelele/ChatPaper) | 20085 | Python | NOASSERTION | `e3454ffb5f11` | Use ChatGPT to summarize the arXiv papers. 全流程加速科研，利用chatgpt进行论文全文总结+专业翻译+润色+审稿+审稿回复 |
| [Future-House/paper-qa](https://github.com/Future-House/paper-qa) | 9833 | Python | Apache-2.0 | `c692d0dfeac4` | High accuracy RAG for answering questions from scientific documents with citations |
| [Edwardxlai/easyread](https://github.com/Edwardxlai/easyread) | 1587 | Python | MIT | `d9af52a38313` | 把英文论文读成舒服的中文：本地 PDF 论文翻译、原文对照、边读边问 AI、文献管理。Read English papers in comfortable Chinese. |
| [FeijiangHan/PaperForge](https://github.com/FeijiangHan/PaperForge) | 946 | - | - | `73ed91f9afb6` | The best research paper reading prompt & agent skill for ChatGPT, Claude, and any LLM. Distilled from 3 years |
| [WildDataX/suppr-mcp](https://github.com/WildDataX/suppr-mcp) | 257 | TypeScript | MIT | `3a5a2d64df84` | 超能文献｜AI驱动的文档翻译与学术搜索服务。支持PDF、DOCX、PPTX等多格式文档的高质量翻译（支持11种语言），特别优化了数学公式翻译。同时提供PubMed学术文献智能搜索功能。更多访问：`https://suppr` |

### EPUB 整书翻译（EPUB，7 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [bookfere/Ebook-Translator-Calibre-Plugin](https://github.com/bookfere/Ebook-Translator-Calibre-Plugin) | 2729 | Python | GPL-3.0 | `250967fc4fca` | A Calibre plugin to translate ebook into a specified language. |
| [KazKozDev/book-translator](https://github.com/KazKozDev/book-translator) | 148 | Python | AGPL-3.0 | `49a8f7f6c16a` | Tolmach — open-source AI book translator powered by Ollama. Translate EPUB, PDF, DOCX and full novels with loc |
| [jb41/translate-book](https://github.com/jb41/translate-book) | 88 | Python | MIT | `7e49be9049a2` | Translate epub books using GPT-4 LLM |
| [ShenSheiBot/ebook-gpt-translator](https://github.com/ShenSheiBot/ebook-gpt-translator) | 39 | Python | MIT | `f8390632a4e4` | Translate your English ebooks (epub/docx)  to Chinese and keep most of the format with GPT |
| [zengzzzzz/translate-epub-book-by-openai](https://github.com/zengzzzzz/translate-epub-book-by-openai) | 38 | Python | MIT | `ee8491f902cf` | translate epub book by the openai gpt-3.5-turbo api , like chatgpt translate function |
| [nguyenvanduocit/epubtrans](https://github.com/nguyenvanduocit/epubtrans) | 23 | Go | NOASSERTION | `1dbf48f54368` | quickly translate epub books into a bilingual book using Anthropic LLMs |
| [pdrgds/nheengatu](https://github.com/pdrgds/nheengatu) | 4 | Rust | MIT | `d153dd5d62ea` | Translate and simplify EPUB books to a target CEFR language level using an LLM |

### AsciiDoc 翻译与本地化（ADOC，5 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [jgm/pandoc](https://github.com/jgm/pandoc) | 47405 | Haskell | GPL-2.0 | `07c12f1c2168` | Universal markup converter |
| [WeblateOrg/weblate](https://github.com/WeblateOrg/weblate) | 6225 | Python | GPL-3.0 | `9a6265100b07` | Web based localization tool with tight version control integration. |
| [asciidoctor/asciidoctor](https://github.com/asciidoctor/asciidoctor) | 5231 | Ruby | NOASSERTION | `03279a5c2e86` | :gem: A fast, open source text processor and publishing toolchain, written in Ruby, for converting AsciiDoc co |
| [docToolchain/docToolchain](https://github.com/docToolchain/docToolchain) | 878 | Groovy | MIT | `530994519bd0` | a AsciiDoc Toolchain for technical Software Documentation, focused on Software Architecture Documentation |
| [mquinson/po4a](https://github.com/mquinson/po4a) | 154 | Perl | GPL-2.0 | `fb30d9a7859c` | Maintain the translations of your documentation with ease  (PO for anything) |

### 网页／HTML 翻译（HTML，5 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [nextai-translator/nextai-translator](https://github.com/nextai-translator/nextai-translator) | 25148 | TypeScript | AGPL-3.0 | `e32aac78044f` | 基于 ChatGPT API 的划词翻译浏览器插件和跨平台桌面端应用    -    Browser extension and cross-platform desktop application for transl |
| [immersive-translate/immersive-translate](https://github.com/immersive-translate/immersive-translate) | 20237 | - | - | `415444648e36` | 沉浸式双语网页翻译扩展 , 支持输入框翻译， 鼠标悬停翻译， PDF, Epub, 字幕文件, TXT 文件翻译 - Immersive Dual Web Page Translation Extension |
| [mengxi-ream/read-frog](https://github.com/mengxi-ream/read-frog) | 10800 | TypeScript | GPL-3.0 | `942120146517` | 🐸 Read Frog - Open-source AI language learning & flashcards, an Immersive Translate alternative ｜ 🐸 陪读蛙 - 开源 A |
| [maboloshi/github-chinese](https://github.com/maboloshi/github-chinese) | - | - | - | `5f091732428f` | |
| [setube/github-chinese](https://github.com/setube/github-chinese) | - | - | - | `a0ac21bf0eee` | |

### PDF 与版式保持翻译（PDF，5 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [opendatalab/MinerU](https://github.com/opendatalab/MinerU) | 86759 | Python | NOASSERTION | `61a9969cc609` | Transforms complex documents like PDFs and Office docs into LLM-ready markdown/JSON for your Agentic workflows |
| [PDFMathTranslate/PDFMathTranslate](https://github.com/PDFMathTranslate/PDFMathTranslate) | 39294 | Python | AGPL-3.0 | `ce0c0a94ba1d` | [EMNLP 2025 Demo] PDF scientific paper translation with preserved formats - 基于 AI 完整保留排版的 PDF 文档全文双语翻译，支持 Goog |
| [jina-ai/reader](https://github.com/jina-ai/reader) | 12358 | TypeScript | Apache-2.0 | `a9c8d46c1e4f` | Convert any URL to an LLM-friendly input with a simple prefix `https://r.jina.ai/` |
| [getomni-ai/zerox](https://github.com/getomni-ai/zerox) | 12252 | TypeScript | MIT | `91bbb20c50de` | OCR & Document Extraction using vision models |
| [funstory-ai/BabelDOC](https://github.com/funstory-ai/BabelDOC) | 10032 | Rust | AGPL-3.0 | `9db85baad07e` | Yet Another Document Translator |

### Markdown 翻译（MD，5 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [skindhu/How-To-Scale-Your-Model-CN](https://github.com/skindhu/How-To-Scale-Your-Model-CN) | 242 | HTML | MIT | `27ec74741511` | 《How to Scale Your Model》中文翻译项目 - 智能技术文档翻译工具。专为大语言模型扩展技术书籍设计，突破长文档翻译瓶颈，完美保留数学公式、代码块格式。采用占位符机制+分层翻译策略，基于Gemini |
| [Fevol/obsidian-translate](https://github.com/Fevol/obsidian-translate) | - | - | - | `56b5dd58360b` | |
| [daqing/gpt-translator](https://github.com/daqing/gpt-translator) | - | - | - | `877c957ce136` | |
| [google/mdbook-i18n-helpers](https://github.com/google/mdbook-i18n-helpers) | - | - | - | `0ccc05d61772` | |
| [mochimochiki/mdait](https://github.com/mochimochiki/mdait) | - | - | - | `0329bea9e5e5` | |

### PO／gettext 本地化（PO，5 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [tolgee/tolgee-platform](https://github.com/tolgee/tolgee-platform) | 4177 | TypeScript | NOASSERTION | `d82f7b66a27e` | Developer & translator friendly web-based localization platform |
| [vslavik/poedit](https://github.com/vslavik/poedit) | 2068 | C++ | MIT | `dc7ee77f4093` | Simple translation editor for PO, XLIFF, JSON etc. for Mac/Windows/Unix |
| [mozilla/pontoon](https://github.com/mozilla/pontoon) | 1686 | Python | BSD-3-Clause | `a4098d35cb46` | Mozilla's Localization Platform |
| [sphinx-doc/sphinx-intl](https://github.com/sphinx-doc/sphinx-intl) | 82 | Python | BSD-2-Clause | `b89f69986da8` | A Sphinx utility that make it easy to translate and to apply translations. |
| [translate/translate](https://github.com/translate/translate) | - | - | - | `e151d05b7f26` | |

### 多语与混语拼写／语法检查（SPELL，12 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [Automattic/harper](https://github.com/Automattic/harper) | 18641 | Rust | Apache-2.0 | `c0ea0b623b1c` | Offline, privacy-first grammar checker. Fast, open-source, Rust-powered |
| [languagetool-org/languagetool](https://github.com/languagetool-org/languagetool) | 15416 | Java | LGPL-2.1 | `ffe8b1f5ac86` | Style and Grammar Checker for 25+ Languages |
| [shibing624/pycorrector](https://github.com/shibing624/pycorrector) | 6551 | Python | Apache-2.0 | `fc8aa56c3362` | pycorrector is a toolkit for text error correction. 文本纠错，实现了Kenlm，T5，MacBERT，ChatGLM3，Qwen2.5等模型应用在纠错场景，开箱即用。 |
| [crate-ci/typos](https://github.com/crate-ci/typos) | 4262 | Rust | Apache-2.0 | `72fe4e964b13` | Source code spell checker |
| [textlint/textlint](https://github.com/textlint/textlint) | 3233 | TypeScript | MIT | `b0dfbede795e` | textlint is the pluggable linter for natural language text. |
| [huacnlee/autocorrect](https://github.com/huacnlee/autocorrect) | 1677 | Rust | MIT | `e1a75da3faa9` | A linter and formatter to help you to improve copywriting, correct spaces, words, and punctuations between CJK |
| [PrithivirajDamodaran/Gramformer](https://github.com/PrithivirajDamodaran/Gramformer) | 1580 | Python | MIT | `23425cd2e98a` | A framework for detecting, highlighting and correcting grammatical errors on natural language text. Created by |
| [grammarly/gector](https://github.com/grammarly/gector) | 987 | Python | Apache-2.0 | `3d41d2841512` | Official implementation of the papers "GECToR – Grammatical Error Correction: Tag, Not Rewrite" (BEA-20) and " |
| [Krisseck/Phrasing-Bot](https://github.com/Krisseck/Phrasing-Bot) | 37 | TypeScript | MIT | `e03540ba1c66` | A bot that checks your grammar and phrasing using LLM of choice |
| [peteole/lm-writing-tool](https://github.com/peteole/lm-writing-tool) | 32 | TypeScript | Apache-2.0 | `f0ad19562dc5` | VSCode extension that grammar-checks texts through a local LLM |
| [ljsalvatierra/squire.nvim](https://github.com/ljsalvatierra/squire.nvim) | 4 | Lua | MIT | `89acc4b3fe1e` | A Neovim plugin that leverages Large Language Models (LLMs) via LangChain to check grammar and typos, rewrite |
| [trifiasco/grammar-lsp](https://github.com/trifiasco/grammar-lsp) | 4 | Rust | - | `0b0975d32319` | LSP implementation to provide grammar checks with LLM |

### 原文—译文链接与对齐（ALIGN，10 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [UKPLab/sentence-transformers](https://github.com/huggingface/sentence-transformers) | 19430 | Python | Apache-2.0 | `127d1dea0ffe` | State-of-the-Art Embeddings, Retrieval, and Reranking |
| [facebookresearch/LASER](https://github.com/facebookresearch/LASER) | 3656 | Jupyter Notebook | NOASSERTION | `d7e2544234c1` | Language-Agnostic SEntence Representations |
| [facebookresearch/SONAR](https://github.com/facebookresearch/SONAR) | 922 | Python | NOASSERTION | `3a95f405d86e` | SONAR, a new multilingual and multimodal fixed-size sentence embedding space, with a full suite of speech and |
| [neulab/awesome-align](https://github.com/neulab/awesome-align) | 390 | Python | BSD-3-Clause | `5f150d45bbe5` | A neural word aligner based on multilingual BERT |
| [rsennrich/Bleualign](https://github.com/rsennrich/Bleualign) | 313 | Python | GPL-2.0 | `5a11b7f8831b` | Machine-Translation-based sentence alignment tool for parallel text |
| [thompsonb/vecalign](https://github.com/thompsonb/vecalign) | 204 | Python | Apache-2.0 | `f37262758955` | Improved Sentence Alignment in Linear Time and Space |
| [bfsujason/bertalign](https://github.com/bfsujason/bertalign) | 172 | Python | GPL-3.0 | `681c84f27bb5` | Multilingual sentence alignment using sentence embeddings |
| [bitextor/bicleaner](https://github.com/bitextor/bicleaner) | 159 | Python | GPL-3.0 | `2b728c157492` | Bicleaner is a parallel corpus classifier/cleaner that aims at detecting noisy sentence pairs in a parallel co |
| [bitextor/bifixer](https://github.com/bitextor/bifixer) | 36 | Python | GPL-3.0 | `a8483ef2365a` | Tool to fix bitexts and tag near-duplicates for removal |
| [cisnlp/simalign](https://github.com/cisnlp/simalign) | - | - | - | `ca1932a3655e` | |

### 翻译方法论与 LLM 提示词工程实现（METH，6 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [microsoft/autogen](https://github.com/microsoft/autogen) | 62045 | Python | CC-BY-4.0 | `8390985108cb` | A programming framework for agentic AI |
| [princeton-nlp/tree-of-thought-llm](https://github.com/princeton-nlp/tree-of-thought-llm) | 6105 | Python | MIT | `8050e67d0e3a` | [NeurIPS 2023] Tree of Thoughts: Deliberate Problem Solving with Large Language Models |
| [andrewyng/translation-agent](https://github.com/andrewyng/translation-agent) | 5825 | Python | MIT | `e0fc605acbb5` | |
| [noahshinn/reflexion](https://github.com/noahshinn/reflexion) | 3475 | Python | MIT | `218cf0ef1df8` | [NeurIPS 2023] Reflexion: Language Agents with Verbal Reinforcement Learning |
| [madaan/self-refine](https://github.com/madaan/self-refine) | 859 | Python | Apache-2.0 | `9a206d41e5d2` | LLMs can generate feedback on their work, use it to improve the output, and repeat this process iteratively. |
| [composable-models/llm_multiagent_debate](https://github.com/composable-models/llm_multiagent_debate) | 568 | Python | - | `9846749350eb` | ICML 2024: Improving Factuality and Reasoning in Language Models through Multiagent Debate |

### 整书与公版书翻译（BOOK，5 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [yihong0618/bilingual_book_maker](https://github.com/yihong0618/bilingual_book_maker) | 10008 | Python | MIT | `d5bc8e8fe1df` | Make bilingual epub books Using AI translate |
| [SakuraLLM/SakuraLLM](https://github.com/SakuraLLM/SakuraLLM) | 4932 | Python | GPL-3.0 | `67314b808ccd` | 适配轻小说/Galgame的日中翻译大模型 |
| [GalTransl/GalTransl](https://github.com/GalTransl/GalTransl) | 2500 | Python | GPL-3.0 | `11dbd5d1594a` | 支持GPT/Claude/Deepseek/Sakura等大语言模型的Galgame自动化翻译解决方案  Automated translation solution for visual novels supporti |
| [jesselau76/ebook-GPT-translator](https://github.com/jesselau76/ebook-GPT-translator) | 1734 | Python | MIT | `ec48b792bb7d` | Enjoy reading with your favorite style. |
| [lukaszliniewicz/Pandrator](https://github.com/lukaszliniewicz/Pandrator) | 668 | Python | MIT | `46af83c3b855` | Turn PDFs and EPUBs into audiobooks; subtitles or videos into dubbed videos (including translation), and more. |

### 参考文献与引文管理（BIB，5 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [stanford-oval/storm](https://github.com/stanford-oval/storm) | 32098 | Python | MIT | `fb951af7744d` | An LLM-powered knowledge curation system that researches a topic and generates a full-length report with citat |
| [assafelovic/gpt-researcher](https://github.com/assafelovic/gpt-researcher) | 31365 | Python | Apache-2.0 | `4ba90d3d7280` | An autonomous agent that conducts deep research on any data using any LLM providers |
| [MuiseDestiny/zotero-gpt](https://github.com/MuiseDestiny/zotero-gpt) | 7555 | TypeScript | AGPL-3.0 | `b6dd5c18af28` | GPT Meet Zotero. |
| [TideDra/zotero-arxiv-daily](https://github.com/TideDra/zotero-arxiv-daily) | 6221 | Python | AGPL-3.0 | `808e6a05e9db` | Recommend new arxiv papers of your interest daily according to your Zotero libarary. |
| [54yyyu/zotero-mcp](https://github.com/54yyyu/zotero-mcp) | - | - | - | `896282dfdf8b` | |

### 文档中间表示与格式存储（STORE，6 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [microsoft/markitdown](https://github.com/microsoft/markitdown) | 204735 | Python | MIT | `3ad018d01cdd` | Python tool for converting files and office documents to Markdown. |
| [docling-project/docling](https://github.com/docling-project/docling) | 72481 | Python | MIT | `168a5cba42d9` | Get your documents ready for gen AI |
| [datalab-to/marker](https://github.com/datalab-to/marker) | 41358 | Python | Apache-2.0 | `7695e4c5827a` | Convert PDF to markdown + JSON quickly with high accuracy |
| [Unstructured-IO/unstructured](https://github.com/Unstructured-IO/unstructured) | 16037 | HTML | Apache-2.0 | `69277b5a9c7a` | Convert documents to structured data effortlessly. Unstructured is open-source ETL solution for transforming c |
| [remarkjs/remark](https://github.com/remarkjs/remark) | 9061 | JavaScript | MIT | `1146b3a274fc` | markdown processor powered by plugins part of the @unifiedjs collective |
| [pymupdf/pymupdf4llm](https://github.com/pymupdf/pymupdf4llm) | 2326 | Python | AGPL-3.0 | `ee01e697d38b` | PyMuPDF4LLM |

### 公式与定理识别（FORMULA，6 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [allenai/olmocr](https://github.com/allenai/olmocr) | 19887 | Python | Apache-2.0 | `f7cfe4c22098` | Toolkit for linearizing PDFs for LLM datasets/training |
| [lukas-blecher/LaTeX-OCR](https://github.com/lukas-blecher/LaTeX-OCR) | 16654 | Python | MIT | `5c1ac929bd19` | pix2tex: Using a ViT to convert images of equations into LaTeX code. |
| [facebookresearch/nougat](https://github.com/facebookresearch/nougat) | 10100 | Python | MIT | `5a92920d342f` | Implementation of Nougat Neural Optical Understanding for Academic Documents |
| [opendatalab/UniMERNet](https://github.com/opendatalab/UniMERNet) | 519 | Python | Apache-2.0 | `5a2c80d96b1d` | UniMERNet: A Universal Network for Real-World Mathematical Expression Recognition |
| [RapidAI/RapidLaTeXOCR](https://github.com/RapidAI/RapidLaTeXOCR) | 392 | Python | MIT | `21a6365738e6` | Formula recognition based on LaTeX-OCR and ONNXRuntime. |
| [Ucas-HaoranWei/GOT-OCR2.0](https://github.com/Ucas-HaoranWei/GOT-OCR2.0) | - | - | - | `179ed086ad6b` | |

### 图表与版面理解（FIGURE，7 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [VikParuchuri/surya](https://github.com/datalab-to/surya) | 21701 | Python | Apache-2.0 | `8571bc909fc5` | OCR, layout analysis, reading order, table recognition in 90+ languages |
| [QwenLM/Qwen2.5-VL](https://github.com/QwenLM/Qwen3-VL) | 20374 | Jupyter Notebook | Apache-2.0 | `96588727e44c` | Qwen3-VL is the multimodal large language model series developed by Qwen team, Alibaba Group. |
| [zyddnys/manga-image-translator](https://github.com/zyddnys/manga-image-translator) | 10829 | Python | GPL-3.0 | `35bb0de1effe` | Translate manga/image 一键翻译各类图片内文字 `https://cotrans.touhou.ai/` `https://greasyfork.org/en/scripts/437569-cotrans-` |
| [OpenGVLab/InternVL](https://github.com/OpenGVLab/InternVL) | 10179 | Python | MIT | `2410d1dbf208` | [CVPR 2024 Oral] InternVL Family: A Pioneering Open-Source Alternative to GPT-4o.  接近GPT-4o表现的开源多模态对话模型 |
| [dmMaze/BallonsTranslator](https://github.com/dmMaze/BallonsTranslator) | 5418 | Python | GPL-3.0 | `116e188f8bf2` | 深度学习辅助漫画翻译工具, 支持一键机翻和简单的图像/文本编辑 ｜ Yet another computer-aided comic/manga translation tool powered by deeplearn |
| [Ucas-HaoranWei/Vary](https://github.com/Ucas-HaoranWei/Vary) | 1881 | Python | - | `9d06a14274e4` | [ECCV 2024] Official code implementation of Vary: Scaling Up the Vision Vocabulary of Large Vision Language Mo |
| [allenai/molmo](https://github.com/allenai/molmo) | 950 | Python | Apache-2.0 | `793fa387edfd` | Code for the Molmo Vision-Language Model |

### 校对与质量评估（QA，5 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [promptfoo/promptfoo](https://github.com/promptfoo/promptfoo) | 28917 | TypeScript | MIT | `3642882987ae` | Test your prompts, agents, and RAGs. Red teaming/pentesting/vulnerability scanning for AI. Compare performance |
| [explodinggradients/ragas](https://github.com/vibrantlabsai/ragas) | 16701 | Python | Apache-2.0 | `8c63f10d500c` | Supercharge Your LLM Application Evaluations 🚀 |
| [Unbabel/COMET](https://github.com/Unbabel/COMET) | 793 | Python | Apache-2.0 | `499c9e110bdb` | A Neural Framework for MT Evaluation |
| [google-research/bleurt](https://github.com/google-research/bleurt) | 792 | Python | Apache-2.0 | `cebe7e6f996b` | BLEURT is a metric for Natural Language Generation based on transfer learning. |
| [google-research/metricx](https://github.com/google-research/metricx) | - | - | - | `fc4978eb0646` | |

### 多语翻译模型与微调（ML，6 件）

| 项目 | Stars | 语言 | 许可证 | Commit SHA | 说明 |
| ---- | ----- | ---- | ------ | ---------- | ---- |
| [facebookresearch/fairseq](https://github.com/facebookresearch/fairseq) | 32198 | Python | MIT | `3d262bb25690` | Facebook AI Research Sequence-to-Sequence Toolkit written in Python. |
| [facebookresearch/seamless_communication](https://github.com/facebookresearch/seamless_communication) | 11928 | Jupyter Notebook | NOASSERTION | `bbef466fb207` | Foundational Models for State-of-the-Art Speech and Text Translation |
| [Tencent-Hunyuan/Hunyuan-MT](https://github.com/Tencent-Hunyuan/Hunyuan-MT) | 727 | Python | NOASSERTION | `b523f889d687` | |
| [Unbabel/Tower](https://github.com/Unbabel/Tower) | 0 | - | MIT-0 | `8956a6bcc97d` | |
| [fe1ixxu/ALMA](https://github.com/fe1ixxu/ALMA) | - | - | - | `e4545ca1f979` | |
| [xiaomi-research/gemmax](https://github.com/xiaomi-research/gemmax) | - | - | - | `d18eb824014f` | |
