# 学术翻译方法论

**版本**：1.0.0｜**状态**：稳定参考基线｜**日期**：2026-12-10｜**许可**：随本仓库许可；引用标准不复制标准原文

本目录是一套**可迁移的学术文档翻译方法论**：把 SEP-CN 项目在实践中形成的翻译哲学、流程、规范、质量监测与工程纪律，提炼为不依赖具体项目的参考基线。它面向的典型任务是：源文件为 PDF、AsciiDoc、PO/gettext 或其他结构化文本，最终交付中文 Markdown；文本类型为学术论文、专著章节、百科全书词条、研究报告与学术出版配套材料。

本目录是**参考方法论**，不是本仓库的约束性规则。项目采纳本方法论后，应把采纳范围、裁剪项与偏离写入该项目自己的翻译简报或项目规则；只有写入项目文件的部分才对项目成员具有约束力。

## 1. 这套方法论解决什么问题

学术翻译的失败通常不是“某个词不会译”，而是以下五类系统性问题：

1. **方向错**：没有先确认读者、用途、忠实度与验收判据，直接进入逐句翻译。
2. **源不可信**：把既有译文、机器输出、 OCR 残片或二手摘要当作底稿，错误沿袭。
3. **概念漂移**：同一概念前后异译，或把日常义套进术语义，造成正反误用。
4. **结构丢失**：漏段、漏注、漏图表、漏交叉引用，或 Markdown 结构在转换中塌陷。
5. **质量不可复算**：自报“已校对”，但没有版本钉、样本、错误分类、阈值与可复核凭证。

本方法论按“先定方向，再定标准，再走流程，最后用证据验收”的顺序组织，逐项对治上述问题。

## 2. 适用范围与非目标

### 2.1 适用

* 学术文本的**中文翻译**，包括论文、专著章节、百科词条、会议论文、研究报告、课程材料。
* 源格式为 PDF（含扫描件）、AsciiDoc、PO/gettext、DOCX、HTML、EPUB、LaTeX 等。
* 交付格式为中文 Markdown（CommonMark＋必要的 GFM 扩展），可进一步进入 GitBook、Zola、MkDocs、Pandoc 等发布链。
* 单人或小团队项目，也适用于需要留下审计证据的机构项目。

### 2.2 非目标

* 不提供具体语种对的逐词对照表；术语与文体规则以目标语言（默认现代汉语）为准。
* 不替代出版机构的编校制度、法律审读、版权审查与学科专家审稿。
* 不认证任何组织“符合 ISO 17100／ISO 5060”。本方法论只做**条款级对标**，不作认证声明。
* 不规定具体商业工具；工具是可替换手段，判据与证据才是目标。
* 不鼓励对源文本做“顺手修正”。源文本的错误应通过译注、勘误表或项目约定处理，不得静默改写。

## 3. 文件夹自身的结构标准

本目录同时是一件“文档产品”，其结构遵循三条行业惯例：

1. **过程架构对齐 ISO 17100**：译前（项目规格、资源、准备）—译中（翻译、检查、修订、审阅、校对、最终验证）—译后（反馈、交付、维护）。
2. **质量架构对齐 ISO 5060／MQM Core**：术语、准确性、语言规范、风格、地区惯例、受众适切、设计与标记七维；错误分 Critical／Major／Minor。
3. **信息架构对齐 Diátaxis**：解释（为什么）、操作（怎么做）、参考（是什么）、模板（照着填）四类内容分开放置，避免把教程、规范和模板混写在同一文件。

目录采用**数字前缀＋ASCII 短横线命名**，保证跨平台、可排序、可复制；正文一律中文。每个目录只承担一类职责，规则只在一处定义，其他文件引用而不复述。

## 4. 目录地图

| 目录 | 职责 | 主要读者 | 对应 Diátaxis |
| ---- | ---- | -------- | ------------- |
| `00-guide/` | 阅读路径、适用范围、规范层级、快速起步 | 所有人 | 教程／解释 |
| `01-principles/` | 翻译哲学、指导原则、伦理与学术诚信 | 所有人，尤其项目负责人 | 解释 |
| `02-project/` | 项目规格、角色、能力、风险 | 项目经理、项目负责人 | 操作／参考 |
| `03-process/` | 端到端流程、接稿、准备、初译、审校、质评、定稿与维护 | 译者、审校者、项目经理 | 操作 |
| `04-standards/` | 中文学术语体、语法句法、术语、人名、引文、标点数字、Markdown | 译者、审校者、编辑 | 参考 |
| `05-source-formats/` | 源格式保真总则与 PDF／AsciiDoc／PO 专章 | 译者、工程师 | 参考／操作 |
| `06-quality/` | 质量模型、错误分类、度量阈值、一致性、稳定性、完备性 | 审校者、QA、项目经理 | 参考／操作 |
| `07-tooling/` | 工具链、AI／机器翻译、检查与门禁 | 工程师、译者 | 操作／参考 |
| `08-templates/` | 翻译简报、术语条目、风格决策、审校报告、评分卡、缺陷日志、签收单 | 所有人 | 模板 |
| `09-appendix/` | 术语表、检查清单、标准登记册、判例库 | 所有人 | 参考 |

### 4.1 文件索引

**总览与指南**

* [00-guide/00-reading-paths.md](00-guide/00-reading-paths.md)：按角色与任务给出阅读顺序。
* [00-guide/01-scope-and-tailoring.md](00-guide/01-scope-and-tailoring.md)：如何裁剪、如何登记偏离。
* [00-guide/02-normative-hierarchy.md](00-guide/02-normative-hierarchy.md)：冲突时谁说了算。
* [00-guide/03-quickstart.md](00-guide/03-quickstart.md)：用一个小样本跑通全流程。
* [00-guide/04-workspace-and-cleanup.md](00-guide/04-workspace-and-cleanup.md)：临时工作区、进度标记、完成判定与清理。

**原则**

* [01-principles/00-translation-philosophy.md](01-principles/00-translation-philosophy.md)：翻译哲学与忠实度模型。
* [01-principles/01-guiding-principles.md](01-principles/01-guiding-principles.md)：十二项指导原则。
* [01-principles/02-ethics-and-integrity.md](01-principles/02-ethics-and-integrity.md)：伦理、版权、AI 披露与学术诚信。

**项目**

* [02-project/00-project-specification.md](02-project/00-project-specification.md)：翻译简报的内容／过程／其他参数。
* [02-project/01-roles-and-risk.md](02-project/01-roles-and-risk.md)：角色、能力、独立性与风险分级。

**流程**

* [03-process/00-workflow.md](03-process/00-workflow.md)：端到端流程与状态机。
* [03-process/01-intake-and-source-audit.md](03-process/01-intake-and-source-audit.md)：接稿、源获取与源审计。
* [03-process/02-preparation.md](03-process/02-preparation.md)：术语、风格表、翻译记忆与预加工。
* [03-process/03-drafting.md](03-process/03-drafting.md)：初译与自检。
* [03-process/04-review.md](03-process/04-review.md)：双语修订、单语审阅、领域审阅与校对。
* [03-process/05-quality-evaluation.md](03-process/05-quality-evaluation.md)：质量评估与放行。
* [03-process/06-finalization-and-maintenance.md](03-process/06-finalization-and-maintenance.md)：定稿、交付、清理、更新。

**规范**

* [04-standards/00-register.md](04-standards/00-register.md)：语体总则与语域五档。
* [04-standards/01-grammar-and-syntax.md](04-standards/01-grammar-and-syntax.md)：语法、句法、反欧化与语气。
* [04-standards/02-terminology.md](04-standards/02-terminology.md)：术语治理与概念一致性。
* [04-standards/03-names-and-proper-nouns.md](04-standards/03-names-and-proper-nouns.md)：人名、地名、著作名、机构名。
* [04-standards/04-citations-references-notes.md](04-standards/04-citations-references-notes.md)：引文、参考文献、脚注与译注。
* [04-standards/05-punctuation-numbers-units.md](04-standards/05-punctuation-numbers-units.md)：标点、数字、计量、中西文混排。
* [04-standards/06-markdown-output.md](04-standards/06-markdown-output.md)：中文 Markdown 交付规范。

**源格式**

* [05-source-formats/00-general-and-fidelity.md](05-source-formats/00-general-and-fidelity.md)：源格式总则与八条保真不变量。
* [05-source-formats/01-pdf.md](05-source-formats/01-pdf.md)：PDF／扫描件处理。
* [05-source-formats/02-asciidoc.md](05-source-formats/02-asciidoc.md)：AsciiDoc 结构与转换。
* [05-source-formats/03-po-gettext.md](05-source-formats/03-po-gettext.md)：PO/gettext 目录处理。

**质量**

* [06-quality/00-quality-model.md](06-quality/00-quality-model.md)：产品质量与过程质量的总模型。
* [06-quality/01-error-typology.md](06-quality/01-error-typology.md)：七维错误分类与三级严重度。
* [06-quality/02-metrics-and-thresholds.md](06-quality/02-metrics-and-thresholds.md)：指标、公式、阈值与放行线。
* [06-quality/03-consistency-control.md](06-quality/03-consistency-control.md)：一致性控制。
* [06-quality/04-stability-and-reproducibility.md](06-quality/04-stability-and-reproducibility.md)：稳定性与可复现。
* [06-quality/05-completeness-and-closure.md](06-quality/05-completeness-and-closure.md)：完备性与闭合。

**工具**

* [07-tooling/00-toolchain.md](07-tooling/00-toolchain.md)：工具链分层与选型判据。
* [07-tooling/01-ai-and-machine-translation.md](07-tooling/01-ai-and-machine-translation.md)：AI／MT 使用边界与译后编辑。
* [07-tooling/02-checks-and-gates.md](07-tooling/02-checks-and-gates.md)：检查器、门禁与判定权。

**模板**

* [08-templates/00-translation-brief.md](08-templates/00-translation-brief.md)
* [08-templates/01-terminology-record.md](08-templates/01-terminology-record.md)
* [08-templates/02-style-decision.md](08-templates/02-style-decision.md)
* [08-templates/03-review-report.md](08-templates/03-review-report.md)
* [08-templates/04-quality-scorecard.md](08-templates/04-quality-scorecard.md)
* [08-templates/05-defect-log.md](08-templates/05-defect-log.md)
* [08-templates/06-delivery-signoff.md](08-templates/06-delivery-signoff.md)：交付签收与完成报告。
* [08-templates/07-task-book.md](08-templates/07-task-book.md)：可执行任务书（范围、角色、里程碑、验收、进度标记）。
* [08-templates/08-four-piece-set.md](08-templates/08-four-piece-set.md)：四件套合并填报表（源审计、术语风格、审校 QA、签收）。

**附录**

* [09-appendix/00-glossary.md](09-appendix/00-glossary.md)：本方法论使用的术语。
* [09-appendix/01-checklists.md](09-appendix/01-checklists.md)：各阶段检查清单。
* [09-appendix/02-standards-register.md](09-appendix/02-standards-register.md)：外部标准登记与版本状态。
* [09-appendix/03-casebook.md](09-appendix/03-casebook.md)：常见失败模式与判例。

## 5. 如何采用

### 5.1 最小采用（单篇论文或短文档）

1. 复制 `08-templates/00-translation-brief.md`，填写读者、用途、范围、验收判据、质量等级。
2. 读 `00-guide/03-quickstart.md`，按其中的步骤跑一遍。
3. 至少执行：源审计、初译自检、双语修订、Markdown 检查、交付签收。
4. 一切中间产物放 `.work/`，按 [00-guide/04-workspace-and-cleanup.md](00-guide/04-workspace-and-cleanup.md) 管理；完成后清理，只保留最终中文 Markdown 与可选的完成报告。

### 5.2 完整采用（专著、词条库、长期项目）

1. 建立临时工作区：`.work/`（一切中间产物，未跟踪）、`output/`（最终中文 Markdown）。布局与清理见 [00-guide/04-workspace-and-cleanup.md](00-guide/04-workspace-and-cleanup.md)。
2. 按 `02-project/00-project-specification.md` 填写全部适用参数；缺项不得开工。
3. 按 `05-source-formats/` 对应章节建立源映射与保真校验。
4. 按 `03-process/00-workflow.md` 建立状态机；每一步留证据，证据放 `.work/`。
5. 按 `06-quality/02-metrics-and-thresholds.md` 设定质量等级与阈值；未设阈值不得声称“达标”。
6. 按 `08-templates/` 产出可复核记录；按 `09-appendix/01-checklists.md` 收口。
7. 按任务书与四件套判定完成，标记进度，清理 `.work/` 与一切非交付物；只有最终 Markdown（及可选的完成报告）留在 `output/`。

### 5.3 中间产物与入库边界

本目录的 `.gitignore` 已排除 `.work/`、源文件副本、提取物、分段表、草稿、审校记录、日志与缓存。规则正文见 [00-guide/04-workspace-and-cleanup.md](00-guide/04-workspace-and-cleanup.md)。核心口径：

* 中间产物只进 `.work/`，不进 Git；不得 `git add -f`。
* 完成后按任务书与四件套判定，标记 `done`，删除 `.work/` 与一切非交付物。
* 默认只保留 `output/` 中的最终中文 Markdown；需要审计时保留一页 `COMPLETION.md`。
* 法律、许可、合同、作者确认等文件存项目档案，不存 `.work/`，也不随临时区删除。

### 5.4 采用后的版本管理

* 复制本目录时保留 `README.md` 与版本号；项目内修改写入项目自己的 `.work/decisions/`，不要静默改方法论文本。
* 项目简报应写明“采用本方法论 vX.Y，裁剪项见附录 A，偏离项见附录 B”。
* 方法论升级时，项目按 `06-quality/04-stability-and-reproducibility.md` 做影响分析，不自动追随最新版。

## 6. 规范用语与“符合”的含义

本方法论使用 GB/T 1.1-2020 的助动词分级：

* **应／不应**：要求。不满足即不构成本方法论意义上的“符合”。
* **宜／不宜**：推荐。有理由可偏离，但应在项目简报登记理由、范围与补偿措施。
* **可**：允许。选择自由，不构成要求。
* **禁止**：仅用于法律、伦理、安全与不可逆损害的底线条款。

“符合本方法论”指：所有适用的“应”条款均已满足，所有偏离均已登记并可复核，且交付物通过了项目简报设定的验收判据。它**不**表示通过任何外部认证，也不表示标准制定机构对本项目作出认可。

## 7. 版本与变更

本目录采用语义化版本：

* **主版本**：规范层级、错误分类、质量模型或放行规则发生不兼容变更。
* **次版本**：新增章节、模板字段或指标，向后兼容。
* **修订号**：文字澄清、链接修复、判例补充，不改变要求。

变更记录：

| 版本 | 日期 | 变更 |
| ---- | ---- | ---- |
| 1.0.0 | 2026-12-10 | 首版：九层结构、十二原则、ISO 17100／5060 对齐流程、PDF／AsciiDoc／PO 专章、七维错误分类、模板与附录 |

变更控制遵循 `00-guide/02-normative-hierarchy.md`：影响要求的修改应留下决策记录；仅文字修订可直接提交，但须在提交信息中说明。

## 8. 维护责任

* **方法论维护者**：负责版本、结构、跨文件一致性与标准登记册更新。
* **项目负责人**：负责项目简报、裁剪、偏离登记与资源。
* **译者／审校者**：负责按流程执行、留证据、报告缺陷。
* **工具维护者**：负责检查器、转换器、门禁与可复现性。

维护者应至少每年复核一次：外部标准是否修订、判例是否仍成立、阈值是否有数据支撑、模板字段是否仍够用。复核结论写入项目或方法论的变更记录，不以“没有发现问题”代替复核。

## 9. 与 SEP-CN 项目规则的关系

本目录从 SEP-CN 的 `rules/`、`specs/` 与 ADR 中提炼，但**不复述**其项目特有条款。SEP-CN 的约束性规则仍以该仓库 `rules/` 与宪法为准；本目录与 SEP-CN 规则冲突时，在 SEP-CN 仓库内以 SEP-CN 规则为准，在其他项目中以本项目简报与本方法论为准。

本目录不引用 SEP-CN 的内部任务号、词条 slug、登记册路径或工具命令；需要示例时使用通用化判例，见 `09-appendix/03-casebook.md`。
