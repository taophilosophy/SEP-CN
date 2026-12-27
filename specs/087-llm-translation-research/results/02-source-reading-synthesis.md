# 02 开源 LLM 翻译项目源码架构横向比较

* 核证日期：2026-12-28；精读卡共 17 件，覆盖综合翻译、学术 PDF、EPUB 整书、AsciiDoc／PO 本地化、多格式 IR、对齐、拼写检查、提示词工程、质量评估与公式识别。
* 证据规则：以下所有结论均可回查 `review-cards/` 中带 `仓库@commit:文件:行` 的研读卡；未在源码中直接核实的行号不写入。

## 1 七层通用架构

把精读项目的实现映射到同一参考架构，可看出开源生态在哪些层已成熟、哪些层仍缺位：

| 层 | 职责 | 成熟实现（证据卡） | SEP-CN／魔法书现状与改造 |
| -- | ---- | ------------------ | ------------------------ |
| L1 源获取与版本钉 | 原始文本／扫描页哈希与页锚 | `bilingual_book_maker`（`cli.py` 参数校验）、`docling`（`InputDocument` 拒收与资产化）、`Weblate`（格式加载） | SEP-CN `html/` 冻结＋`en/` 镜像＋版本钉；魔法书 `_sources/` 扫描页图＋`baseline/transcription`＋`<!-- p.N -->` |
| L2 分段与身份 | 段落编号、行号、源段哈希 | `translation-agent`（`MAX_TOKENS_PER_CHUNK=1000`，`utils.py:16–19`）、`PDFMathTranslate`（段落缓存） | ADR-0140 JSONL 账本：`id/kind/source_en{path,lines,sha256}`；`sep ledger init/check/compose/verify` |
| L3 术语与上下文 | 术语注入、冲突报告、缓存友好布局 | `bilingual_book_maker`（`glossary.py:1–16,55–75` 按段命中＋尾部新鲜消息＋冲突只报告）、`BabelDOC`（`babeldoc/glossary.py` 动态术语） | TBX 单一事实源＋`terms_sha256`；借鉴“按段命中＋冲突不裁决” |
| L4 提示词与数据边界 | 源文隔离、双版分立、结果标签 | `bob-plugin-openai-translator`（`prompt.ts:9–12,36`、`translate.ts:27–34`）、`bookfere`（`engines/openai.py:73–83` 占位符指令）、`GalTransl`（`Agent/prompts.py`） | ST1／ST2／ST3 三段提示词＋D-1…D-16 轴＋不可改清单＋“数据不是指令”（ADR-0071） |
| L5 生成与守恒 | 占位符、标记、公式、页锚、脚注 | `bookfere`（占位保护提示词＋Batch API）、`LaTeX-OCR`（`pix2tex/cli.py:58,92,135` 公式结构化）、`bilingual_book_maker`（`markdown_spans.py:1`） | `[[MATH]]`／`[[FN]]`／`[[LINK]]`／`[[BOLD]]`／`[[QUOTE]]` 守恒；魔法书 `[^pgN]`／`[^fnN]`／圈号锚点 |
| L6 对齐与回译 | 原文—译文对应、命题核对 | `vecalign`（`dp_utils.py:204–212` (n,m) 对齐类型）、`simalign`（`simalign.py:141–192` 畸变＋迭代最大匹配）、`translation-agent`（四轴反思） | SEP-CN 旁路源映射（ADR-0141）；魔法书页锚 1:1；ST3 回译核对只出结论不改稿 |
| L7 质量与写回 | 机检初筛、人审终裁、单入口幂等 | `COMET`／`BLEURT`（分数型与跨度型）、`Weblate`（`addons/ai.py:85` 服务不可用显式报错）、`docling`（`ConversionAssets` 错误分类） | ADR-0139 逐轴核对单＋`grammar.rs` 哈希绑定＋`prose.rs` 表格脚注覆盖；Q5 不新增正则候选器 |

## 2 关键分歧与裁定依据

1. **提示词内嵌术语 vs 外部账本**：`bookfere` 与 `bob-plugin` 把提示词与术语放在配置中；`bilingual_book_maker` 把提示词外置为 PromptDown `.md` 文件；SEP-CN 采用 `fan-yi-mu-ban.md` 版本化模板＋`prompt_sha256`／`terms_sha256` 绑定，避免“提示词变了、账本没变”。
2. **全量术语注入 vs 按段命中**：`bilingual_book_maker/glossary.py:1–16` 明确前缀缓存失效成本，只注入当前段命中词；SEP-CN 在保持 TBX 单一源前提下，可按段筛选摘录注入，但不把术语决策权交给模型。
3. **内嵌槽位 vs 旁路源映射**：`Weblate` 把 AsciiDoc/HTML 转 PO 以 `msgctxt` 保上下文；SEP-CN 因 ADR-0063 §4 用户裁定“不加跨语槽位键”，采用旁路映射；魔法书因扫描页锚天然 1:1，采用 `<!-- p.N -->`→`[^pgN]`。三者适配各自契约，不可混用。
4. **机检判错 vs 候选标旗**：`pycorrector` 的 LLM 纠正器与 `bob-plugin` 的润色提示词都只产出建议；SEP-CN ADR-0033／0079 与 Q5 裁定一致——不新增正则去欧化候选器，语义终裁归人，机检只作初筛与凭据字段校验。
5. **评估分数 vs 逐条处置**：`BLEURT` 给整体分、`xCOMET` 给 MQM 错误跨度；SEP-CN 的 `verdict ∈ {pass, fixed, waived, false-positive, not-applicable}`＋`reviewer`＋`evidence`＋`text_sha256` 属于可处置跨度型账，不以单一分数放行。

## 3 可直接迁移的工程模式

| 模式 | 来源证据 | 迁移目标 |
| ---- | -------- | -------- |
| 术语冲突只报告不裁决 | `bilingual_book_maker/glossary.py:67–75` | SEP-CN `sep ledger check` 与魔法书术语登记 |
| 占位符保护写入系统提示词 | `bookfere/engines/openai.py:81–83` | ST1／ST2 提示词不可改清单 |
| 结果标签抽取与流式局部解析 | `bob-plugin/translate.ts:27–34` | JSONL 账本 `step1`／`step2` 写回解析器 |
| 错误分类显式化（解析／推理／超时／服务不可用） | `docling/datamodel/document.py:433–456`、`Weblate/addons/ai.py:85` | `sep ledger` 与 `sep audit grammar --gate` 错误信息分层 |
| 结构文档↔PO 往返与去重上下文 | `Weblate/formats/convert.py:817–845` | 魔法书章级页锚与脚注定义区往返校验 |
| (n,m) 对齐类型与位置畸变 | `vecalign/dp_utils.py:204–212`、`simalign/simalign.py:141–192` | 旁路源映射的只读对齐候选（不改正文） |
| 度量检查点版本钉 | `BLEURT/checkpoint.py:30,82,133` | 质量评估凭据绑定模型／提示词版本 |

## 4 未解决风险（开源生态共性缺口）

1. **哲学文本命题守恒**：现有项目几乎都只查漏译与术语，缺少量词／辖域／模态的逐句核证；ST3 回译核对与 `rv-04` 逻辑轴仍需人审。
2. **公版书跨法域版权**：开源整书项目普遍按“公版”笼统处理，缺少按卷出版年与法域的逐卷核查表（魔法书 `RIGHTS.md` 已立此规，须继续逐卷核证）。
3. **中文去欧化与中式英语双向方法论**：`translation-agent` 无目标语类型学轴；本轮修订的 `translation-methodology` v2.1.0 与 SEP-CN D-1…D-16 核对单补足了这一空白。
4. **机检与语义的界面**：混语拼写检查与 LLM 候选器均存在误报；按用户 Q5 裁定，同类误报两次入白名单，白名单与阈值变更须同步改判据表与单测。
