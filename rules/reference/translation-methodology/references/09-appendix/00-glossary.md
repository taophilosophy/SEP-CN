# 术语表

**定位**：本文件定义本方法论使用的核心术语。术语按中文拼音或英文原名排序；括号内为英文，便于跨语言使用。具体学科术语不在此列，见项目术语表。

## A

**AI 辅助翻译（AI-assisted translation）**：使用生成式 AI 或大语言模型参与翻译过程，包括初译、润色、术语候选、检查建议。AI 是工具，不是作者；责任在人。

**B**

**保真（fidelity）**：译文与源文在命题、概念、结构、引文、语用、形式六个维度的对应程度。见 [01-principles/00-translation-philosophy.md](../01-principles/00-translation-philosophy.md) §2。

**保守性（conservatism）**：在没有充分依据时，保留源文形式或原文，不擅自改写、补全、推测。

**C**

**参考译文（reference translation）**：用于对照的既有译文；只能作参考，不能作权威底稿。

**抽样（sampling）**：从全部翻译单元中选取部分进行审校或评分。抽样应分层、可复算；任一样本出现 Critical 即转全量。

**D**

**单语审阅（monolingual review）**：只读译文、不对照源文，检查可读性、连贯、语域、受众适切。

**地区惯例（locale conventions）**：数字、日期、单位、货币、地址等符合目标地区习惯的格式。

**E**

**二次校验（secondary check）**：在初译或修订后进行的独立检查，用于发现遗漏与漂移。

**F**

**翻译单元（translation unit）**：翻译、审校、计数的最小单位，通常为段落、标题、列表项、表格单元格、脚注、图注或公式块。

**翻译记忆（translation memory, TM）**：存储源文与译文片段的工具；只能作候选，不能作权威底稿。

**翻译简报（translation brief）**：项目级文件，规定读者、用途、范围、质量等级、验收判据、角色、许可、保密等。见 [02-project/00-project-specification.md](../02-project/00-project-specification.md)。

**G**

**稿（draft）**：初译或修订阶段的译文，不是最终交付物。

**H**

**合规（compliance）**：符合法律、合同、许可、保密、伦理要求。合规优先于翻译偏好。

**J**

**机检（machine check）**：用脚本或工具自动检查结构、格式、术语、占位符等；只产候选，不作最终裁判。

**加权错误密度（weighted error density, D）**：按维度权重与严重度乘数计算的每千单位扣分。见 [06-quality/02-metrics-and-thresholds.md](../06-quality/02-metrics-and-thresholds.md) §4。

**校对（proofreading）**：终稿的机械与格式检查，不承担内容重写。

**交付物（deliverable）**：最终交给客户或发布的目标语 Markdown（默认中文）；默认只含译文与可选完成报告。

**交换格式（exchange format）**：TBX、XLIFF、TMX 等用于术语、双语稿与翻译记忆互操作的格式；见 [04-standards/09-exchange-formats.md](../04-standards/09-exchange-formats.md)。

**K**

**可复现（reproducible）**：同一输入、同一配置、同一工具版本，产生同一输出。

**可追溯（traceable）**：交付物能回溯到源版本、转换版本、术语版本、审校记录与责任人。

**L**

**零信任（zero trust）**：不默认任何源材料、既有译文、机器输出可信；使用前核验。

**领域审阅（domain review）**：由学科专家检查概念、论证、事实与学科惯例；不替代语言审校。

**M**

**MQM（Multidimensional Quality Metrics）**：行业质量评估框架，提供七维错误分类与评分模型；与 ISO 5060 兼容／参照，不称“符合 ISO 5060”。

**目标文本（target text）**：翻译产生的文本。

**内容寻址（content addressing）**：用输入内容的哈希作为缓存键与账本主键，保证同输入同结果、可复算；见 [07-tooling/03-llm-engineering.md](../07-tooling/03-llm-engineering.md)。

**Q**

**去欧化（de-Europeanization）**：在语法正确的前提下，改写照搬源语句法、搭配与信息结构的汉语，使译文符合现代汉语学术书面语；以 D-1…D-16 十六轴为判据，不改命题。

**前编辑（pre-editing）**：翻译前对源文做格式、分段、术语标注等处理，不改变语义。

**R**

**人工审校（human review）**：由人对照源文或读者视角检查译文；是最终裁判。

**回译（back-translation）**：从译文回译到源语，仅用于核对命题，不替代审校。

**S**

**审阅（review）**：从读者、领域、受众角度检查译文是否成立；不同于对照源文的修订。

**试金石（touchstone）**：引入或修订规则、检查器、提示词前，用不少于三件代表性样本试跑并记录误报、漏报与成本；见 [04-standards/07-deeuropeanization-axis.md](../04-standards/07-deeuropeanization-axis.md) §8。

**术语（term）**：在特定领域中表示概念的语言符号；一个术语对应一个概念，不等于普通词。

**术语表（termbase）**：登记概念、源词、定译、定义、依据、状态的唯一事实源。

**术语一致性（terminology consistency）**：同一概念在同一文本、同一项目内使用同一译名；不同概念可分列。

**十六轴（sixteen axes, D-1…D-16）**：去欧化汉语的十六个判断轴；编号与判据以 [04-standards/07-deeuropeanization-axis.md](../04-standards/07-deeuropeanization-axis.md) 为唯一权威。

**四件套（four-piece set）**：本方法论的完成判据：源审计与版本钉、术语与风格基线、审校与质量评估、交付签收。见 [00-guide/04-workspace-and-cleanup.md](../00-guide/04-workspace-and-cleanup.md) §5。

**同人复核（self-review）**：译者本人复核；只能称“同人复核”，不得称“独立审校”；须声明限制并采取补偿措施。

**T**

**体例（style conventions）**：标点、空格、数字、单位、标题、表格、脚注、引用等格式规则。

**W**

**完备性（completeness）**：源文所有内容有明确去向；无漏段、漏注、漏图、漏引用。

**X**

**询问记录（inquiry record）**：开工前向委托方逐项询问读者、用途、范围、质量等级、语域、术语与专名、引文与译注、交付格式、审校配置、验收判据等问题的回答记录；是翻译简报必填字段的来源，未答项阻塞开工。

**修订（revision）**：对照源文检查准确性、术语、漏译、增译、结构；也称双语修订。

**Y**

**一致性（consistency）**：同一概念同一译名、同一对象同一名称、同一体例同一形态。

**译后编辑（post-editing, PE）**：对机器翻译输出进行人工编辑。分 full PE（达到人工翻译质量）与 light PE（仅可理解）。

**译注（translator's note）**：译者添加的说明，用于解释背景、取舍、存疑；不得表达译者学术观点。

**源审计（source audit）**：翻译前对源文真实性、完整性、结构、内容、资源的核查。

**源文本（source text）**：被翻译的原始文本。

**Z**

**质量等级（quality level）**：Q-A 出版级、Q-B 内部级、Q-C 理解级；不同等级对应不同审校与阈值。

**质量门（quality gate）**：进入下一阶段的最低条件；不是最终评分。

**中间产物（intermediate artifact）**：源文件副本、提取物、分段表、账本、草稿、审校记录、评分卡、日志、缓存等；只放 `.work/`，不入 Git，完成后清理。

**状态机（state machine）**：用状态与转移描述翻译流程；阶段不得跳步，回退留记录。

**准确性（accuracy）**：译文是否准确对应源文命题内容；包括误译、漏译、增译、数字／归属错误、伪引文。

## 缩略语

| 缩略语 | 全称 | 中文 |
| ------ | ---- | ---- |
| CAT | Computer-Assisted Translation | 计算机辅助翻译 |
| GFM | GitHub Flavored Markdown | GitHub 风格 Markdown |
| ISO | International Organization for Standardization | 国际标准化组织 |
| MQM | Multidimensional Quality Metrics | 多维质量指标 |
| MT | Machine Translation | 机器翻译 |
| PE | Post-Editing | 译后编辑 |
| QA | Quality Assurance | 质量保证 |
| TBX | TermBase eXchange | 术语库交换格式 |
| TM | Translation Memory | 翻译记忆 |
