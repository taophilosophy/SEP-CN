# 01 当前 LLM 翻译领域能力调研（主题综合）

* 核证日期：2026-12-28；范围：学术论文翻译、多格式翻译、多语与混语拼写检查、原文—译文链接对应、翻译哲学与方法论、整书与公版书翻译、参考文献、格式存储、公式与定理、图表处理、校对与质量评估、多语互译（含中译英）。
* 证据口径：项目数量、星数、许可证与 commit SHA 见 `llm-projects-catalog.md` 与 `repos-manifest.json`（GitHub API 实测）；源码级结论见 `review-cards/` 各卡（带 `仓库@commit:文件:行`）；标准版本号取自 `rules/standards.json`，只做条款级对标，不作认证声明。

## 1 总体判断

1. **LLM 翻译的工程重心已从“直接生成译文”转向“受约束的段落流水线”**：分段与身份（`source_en.lines`/`sha256`）、术语注入与冲突报告、占位符与标记守恒、回译核对、逐段写回与幂等复算，是 30 件综合翻译项目中反复出现的结构。典型证据：`andrewyng/translation-agent` 的 `MAX_TOKENS_PER_CHUNK=1000` 与四轴反思（`src/translation_agent/utils.py:16–19,117–124`）、`yihong0618/bilingual_book_maker` 的术语冲突只报告不裁决（`book_maker/glossary.py:67–75`）、`nextai-translator/bob-plugin-openai-translator` 的双提示词与结果标签抽取（`src/prompt.ts:9–12`、`src/translate.ts:27–34`）。
2. **质量保障分层明确**：确定性机检（标记守恒、格式、拼写、对齐）＋ LLM 产候选（语义、语体、错误跨度）＋ 人审终裁。神经评估已形成“分数型”（`google-research/bleurt`）与“跨度型”（`Unbabel/COMET` 的 xCOMET／MQM）两条线；二者均不能替代逐条人审放行。
3. **“去欧化汉语”是目标语侧空白**：`translation-agent` 的四轴（accuracy／fluency／style／terminology）与 MQM 七维都没有面向目标语类型学的反欧化轴；那帕（Pinkham）式的“去中式英语”与余光中／吕叔湘式的“去欧化汉语”必须由项目规则显式注入提示词与核对单，不能指望通用模型自动获得。
4. **多格式的关键不在模型而在中间表示（IR）与往返契约**：`docling-project/docling` 的统一 `InputDocument`／`ConversionResult`（`docling/datamodel/document.py:134,403,612`）与 `WeblateOrg/weblate` 的 `AsciiDocFormat`→PO→`AsciiDocTranslator`（`weblate/formats/convert.py:817–845`）证明：格式翻译必须先把结构、错误与去重上下文显式化，再让 LLM 处理文本单元。

## 2 学术论文翻译

* 代表项目：`PDFMathTranslate/PDFMathTranslate`（`pdf2zh/translator.py`、`cache.py`，保版式双语 PDF）、`funstory-ai/BabelDOC`（`babeldoc/glossary.py`、`format/pdf/document_il/il_version_1.py`，文档 IL＋术语上下文注入）、`binary-husky/gpt_academic`、`FeijiangHan/PaperForge`、`Future-House/paper-qa`、`stanford-oval/storm`。
* 能力要点：版面解析与双语回填、公式与参考文献占位保护、术语表动态注入、批缓存与增量翻译、引文核证（但 LLM 生成引文仍有幻觉风险，须回源校核）。
* 标准对标：ISO 17100:2015（译前—译中—译后过程）、ISO 5060:2024（语言质量与错误类型）、ISO 11669:2024（项目规格）；GB/T 19363.1-2022（翻译服务）；ISO 18587:2017（译后编辑）。均为条款级对标，不认证。
* 缺口：学术引文的“原文—译文—源文献”三方核证仍未由单一开源项目闭环；需要项目级回源校核与引文台账。

## 3 多格式翻译（EPUB / AsciiDoc / HTML / PDF / Markdown / PO）

| 子格式 | 已核证项目数 | 代表实现与关键机制 | 主要风险 |
| ------ | ------------ | ------------------ | -------- |
| EPUB | 7 | `bookfere/Ebook-Translator-Calibre-Plugin`（`engines/openai.py:73–83` 占位保护提示词、L186–295 Batch API）；`yihong0618/bilingual_book_maker`；`nguyenvanduocit/epubtrans` | XHTML 嵌套、NCX/导航、插图与脚注对应 |
| AsciiDoc | 5 | `WeblateOrg/weblate`（`weblate/formats/convert.py:817–845` AsciiDoc↔PO）；`docToolchain/docToolchain`；`mquinson/po4a`；`jgm/pandoc`；`asciidoctor/asciidoctor` | 属性替换、include 指令、交叉引用锚点；多数基座本身不原生调用 LLM，需外部集成 |
| HTML | 7 | `immersive-translate/immersive-translate`；`maboloshi/github-chinese`；`mengxi-ream/read-frog`；`nextai-translator/nextai-translator` | DOM 文本节点切分、脚本/样式隔离、动态渲染 |
| PDF | 8 | `PDFMathTranslate/PDFMathTranslate`；`funstory-ai/BabelDOC`；`pymupdf/pymupdf4llm`；`datalab-to/marker` | 扫描件 OCR、页界、双栏阅读序、公式与图表 |
| Markdown | 7 | `mochimochiki/mdait`（结构感知）；`daqing/gpt-translator`；`remarkjs/remark`；`jgm/pandoc`；`mdbook-i18n/mdbook-i18n-helpers` | 围栏代码、数学定界符、表格列结构与链接 |
| PO/gettext | 6 | `WeblateOrg/weblate`；`tolgee/tolgee-platform`；`mozilla/pontoon`；`vslavik/poedit`；`sphinx-doc/sphinx-intl`；`translate/translate` | `msgctxt` 去重、复数形式、fuzzy 状态与占位符（`%s`、`{var}`） |

* 共性契约：格式转换层负责“结构抽取＋占位＋写回”，LLM 只处理被保护的文本单元；写回必须是单入口且幂等。
* 标准对标：EPUB 3.3（W3C）与 EPUB Accessibility、AsciiDoc 官方规范、CommonMark/GFM、XLIFF 2.1（OASIS）、TMX、W3C ITS 2.0、Unicode UAX #15 与 UAX #29、CLDR 拼写数据。

## 4 不同语言与混合语言的拼写／语法检查

* 已核证 12 件：核心为 `shibing624/pycorrector`（`pycorrector/gpt/gpt_corrector.py` 的 LLM 纠正器与多语种检测器）、`Automattic/harper`（Rust）、`languagetool-org/languagetool`（多语规则）、`huacnlee/autocorrect`（CJK／英文混排）与若干 LLM 语法 LSP／Bot。
* 架构对比：规则型（LanguageTool、Harper）精确、可解释、可复算，适合标点与正字；统计型（pycorrector 的 KenLM/MacBERT 检测器）适合中文音近字；LLM 型（GPT 纠正器、语法 LSP）适合上下文与语体，但必须限为候选，禁止自动写回。
* 混语检查要点：按语言分段分检（避免中文词典误判英文词）、术语白名单屏蔽、代码块与引文隔离、双向文字（阿拉伯语／希伯来语）标点错位校验。
* 标准对标：GB/T 15834-2011（标点）、GB/T 15835-2011（数字用法）、CY/T 122/123/154/170/171/174/266（出版编校质量）、Unicode UAX #15/#29。

## 5 原文—译文链接与段落对应

* 两条工程路线：
  1. **内嵌槽位／双向映射**：Weblate 把 AsciiDoc/HTML 转 PO 并借 `msgctxt` 保留重复段上下文（`weblate/formats/convert.py:828–838`）；`neulab/awesome-align`、`thompsonb/vecalign`（`dp_utils.py:204–212` 的 (n,m) 对齐类型）、`cisnlp/simalign`（`simalign.py:141–192` 的畸变矩阵与迭代最大匹配）提供句／词级对齐算法。
  2. **旁路源映射**：译文正文保持纯净 Markdown，对应关系写入绑定双侧 SHA-256 的外部 JSONL／ source map。SEP-CN 因 ADR-0063 §4 用户裁定“不加跨语槽位键”采用此路线（ADR-0141）；魔法书则按本书契约用 `<!-- p.N -->` 与 `[^pgN]` 形成页锚对应（`rules/00-book-project.md` §4.2）。
* 标准对标：XLIFF 2.1、TEI P5（`linkGrp`／`corresp`／stand-off 对齐）、W3C ITS 2.0、ISO 24611（MAF，登记册现标待核）。
* 结论：对齐算法只能提供候选；正式交付须有“段落身份＋双侧哈希＋守恒校验”的可复算台账，且不可把来源不明对齐直接写回正文。

## 6 翻译哲学与方法论（含工程实现）

* 理论谱系：施莱尔马赫／洪堡的语言观与异化—归化；本雅明《译者的任务》与纯语言；伽达默尔诠释学（视域融合、问答逻辑）；海德格尔语言本体论；韦努蒂《译者的隐身》与翻译政治；勒菲弗尔改写与操纵学派；巴斯内特文化转向；奈达动态对等与形式对等；贝尔曼／布罗代尔式分析；许渊冲“三美”与中文译学传统；吕叔湘、朱德熙《语法修辞讲话》与余光中对欧化汉语的批评。
* 方法论在工程中的落地形态（本类 6 件可机检实现）：`andrewyng/translation-agent` 的反思四轴、`bilingual_book_maker` 的术语锁定与冲突报告、`GalTransl/GalTransl` 的人格化提示词与校对工具、`WeblateOrg/weblate` 的翻译记忆与 fuzzy 状态、`Unbabel/COMET` 的 MQM 错误跨度、`andrewyng/translation-agent` 与 SEP-CN 的“机检为筛、人审为判”状态机。
* 核心判据：忠实度不等于字面对等；命题真值、量化辖域、模态与论元角色优先于句法形式；目标语类型学改写（英→中形合到意合、物称到人称、静态到动态、被动到主动）必须有回源证据，不得机械替换。
* 标准对标：ISO 704:2022（概念与术语）、ISO 1087:2019（术语学词汇）、ISO 30042:2019／GB/T 44227-2024（TBX）、ISO 5060:2024、ISO 17100:2015。

## 7 整书与公版书翻译

* 整书流水线 5 件核心：`yihong0618/bilingual_book_maker`、`GalTransl/GalTransl`、`jesselau76/ebook-GPT-translator`、`SakuraLLM/SakuraLLM`、`lukaszliniewicz/Pandrator`；另有 `SaberOnGo/public-domain-books-translation` 等公版书协作计划。
* 公版书版权地域性（须逐卷、逐法域核查，禁止用中国公版外推全球公版）：《伯尔尼公约》第 7／7bis 条以作者终生＋死后 50 年为一般保护期、摄影与实用作品有较短保护期；中国《著作权法》第 23 条；美国 17 U.S.C. §§302–305（1978 年法及续展/恢复规则按出版年分档）。魔法书项目 `RIGHTS.md` 载 Thorndike 卒于 1965 年，中国 2016 年进入公有领域；卷 III–VIII 出版于 1934／1941／1958 年，美国公版状态须逐卷按出版年与续展记录单列核查，本调研不作法律结论。
* 整书专有风险：前后卷术语一致性、页锚与插图表号连续、注释与索引回填、译名表跨卷版本钉；长篇上下文窗口与提示词前缀缓存（见 `bilingual_book_maker/glossary.py:1–16` 的尾部新鲜消息策略）。

## 8 参考文献、引文与格式存储

* 参考文献 5 件：`stanford-oval/storm`、`assafelovic/gpt-researcher`、`MuiseDestiny/zotero-gpt`、`54yyyu/zotero-mcp`、`TideDra/zotero-arxiv-daily`；Zotero 插件 `windingwind/zotero-pdf-translate`、`guaguastandup/zotero-pdf2zh` 把文献阅读与翻译衔接。
* 核心风险：LLM 生成不存在的文献（幻觉引文）；开源实践普遍采用“检索—落地—引用”而非“凭记忆生成”，但学术交付仍须逐条对 DOI／ISBN／URL 联网核证（本项目书目即按此执行，查不到标识不臆造）。
* 格式存储 6 件：`microsoft/markitdown`（转换器注册表与可选 LLM 图像描述）、`docling-project/docling`（统一 IR 与错误分类）、`Unstructured-IO/unstructured`（Element 元数据与父子关系）、`remarkjs/remark`（mdast AST）、`pymupdf/pymupdf4llm`、`datalab-to/marker`。
* 标准对标：ISO 690:2021／GB/T 7714-2025（书目著录）；ISO 24611／ISO 24617 系列（语言资源标注，登记册状态待核）；W3C ITS 2.0；TEI P5。

## 9 公式、定理与图表处理

* 公式 6 件：`lukas-blecher/LaTeX-OCR`（`pix2tex/cli.py:58,92,135` 图像→token→LaTeX）、`Ucas-HaoranWei/GOT-OCR2.0`、`allenai/olmocr`、`opendatalab/UniMERNet`、`facebookresearch/nougat`、`RapidAI/RapidLaTeXOCR`。
* 图表与版面 7 件：`VikParuchuri/surya`（多语 OCR／版面／阅读序）、`QwenLM/Qwen2.5-VL`、`OpenGVLab/InternVL`、`Ucas-HaoranWei/Vary`、`allenai/molmo`、`zyddnys/manga-image-translator`、`dmMaze/BallonsTranslator`。
* 工程原则：**识别与翻译解耦**；公式以结构化 LaTeX 进入账本并作 `[[MATH]]` 占位与守恒校验，禁止模型在翻译阶段改公式；定理陈述中的自然语言条件须回源核对量词与辖域；图表文字与表头按表格单元格译文纳入去欧化扫描范围（SEP-CN ADR-0139 已覆盖）。
* 风险：OCR 识别错误会被下游当成“原文”，必须在源审计阶段人工复核并留改订 diff。

## 10 校对、质量评估与译后编辑

* 5 件核心 QA：`Unbabel/COMET`（xCOMET／MQM 跨度）、`google-research/bleurt`（参考式分数）、`google-research/metricx`、`explodinggradients/ragas`、`promptfoo/promptfoo`；另有 `google/wmt-mqm-human-evaluation` 人工评估方法论。
* 三层分工：确定性守恒（标记、脚注、公式、页锚、段落身份）→ 机器／LLM 候选（语体、术语、误译、错误跨度）→ 人审终裁（fixed／waived／false-positive＋回源证据）。
* 标准对标：ISO 5060:2024（质量评价）、ISO 18587:2017（译后编辑）、ISO 17100:2015（修订与审阅）、CY/T 266-2023（编校差错计错）、GB/T 19682-2005（译文质量评价）。
* 关键结论：分数型度量（BLEURT／COMET 分）只能看批次趋势；放行必须有可定位、可处置、可复算的逐条凭据与正文哈希绑定。

## 11 多语互译（含中译英）与语言对类型学

* 多语模型 6 件：`Tencent-Hunyuan/Hunyuan-MT`、`Unbabel/Tower`（专攻翻译的 LLM）、`xiaomi-research/gemmax`、`fe1ixxu/ALMA`、`facebookresearch/seamless_communication`、`facebookresearch/fairseq`（含 NLLB 研究基座）；对齐 10 件（LASER／SONAR／simalign／vecalign／Bleualign／BERTAlign／Bifixer／Bicleaner 等）。
* 中译英的核心不是“欧化”而是“中式英语”：冗余范畴词、冠词与数、介词搭配、流水句、悬垂修饰、主题—评论直译、语域与搭配查证。哲学／学术英译还须遵守通行译本优先与首次括注原文。
* 其他语言对：日（同形异义与敬体）、德（格性数、框型结构）、法（性数配合与冠词缩合）、俄（体与格支配）、阿（性数格与 idafa、双向排版）、古典语言（引文校勘与新造术语说明）；转写须先定标准（ISO 9／233／259／843／3602／7098／15919、ALA-LC、BGN/PCGN），全项目不混用。
* 标准对标：ISO 24229:2022 与上述 ISO 转写标准；ISO 30042:2019／GB/T 44227-2024（TBX 多语术语数据）。

## 12 对 SEP-CN 与魔法书项目的总建议

1. 坚持“提示词＋逐轴结构化核对单＋哈希绑定门禁”落地去欧化（用户 Q5／Q7 裁定），不新增正则候选器；表格与脚注译文纳入扫描范围。
2. 采用 `sep ledger` JSONL 分治账本：机械段直通、正文段 ST1／ST2／ST3 三段，`compose` 单入口写回且二次空 diff；`tr-02` 与 `rv-05` 硬校验账本与核对单。
3. 原文—译文对应走旁路源映射（SEP-CN，ADR-0141）与页锚 `[^pgN]`（魔法书，本书契约）两路，不混用；对齐算法仅作只读候选。
4. 术语以 TBX 单一事实源为准，借鉴 `bilingual_book_maker` 的“按段命中注入＋冲突只报告不裁决”，严禁机械替换。
5. 公式／图表／OCR 与翻译解耦，源审计阶段人工复核识别结果；公版书版权按法域与卷次单独核证，不作跨国推断。
