# 学术翻译方法论

**版本**：3.4.0｜**状态**：稳定参考基线（Agent Skill 形态）｜**日期**：2027-01-01｜**许可**：BSD-2-Clause；引用标准条款须逐字照录并注明出处（降级办法见 [CONTRIBUTING.md](../CONTRIBUTING.md) 第 1 节）

本方法论是一套**可迁移的学术文档翻译方法论**：把 SEP-CN 项目在实践中形成的翻译哲学、流程、规范、质量监测与工程纪律，提炼为不依赖具体项目的参考基线。它面向的典型任务是：源文件为 PDF、AsciiDoc、PO/gettext 或其他结构化文本，最终交付中文 Markdown；文本类型为学术论文、专著章节、百科全书词条、研究报告与学术出版配套材料。

本方法论是**参考基线**，不是任何项目的约束性规则。项目采纳本方法论后，应把采纳范围、裁剪项与偏离写入该项目自己的翻译简报或项目规则；只有写入项目文件的部分才对项目成员具有约束力。Agent 入口见 [`SKILL.md`](../SKILL.md)，人类入口见 [`README.md`](../README.md)。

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

* 学术文本的翻译，包括论文、专著章节、百科词条、会议论文、研究报告、课程材料；默认目标语言为现代汉语学术书面语，其他目标语言（含中译英、日／德／法／俄／阿等）见 [04-standards/08-target-language-and-chinglish.md](04-standards/08-target-language-and-chinglish.md)。
* 源格式为 PDF（含扫描件）、AsciiDoc、PO/gettext、DOCX、HTML、EPUB、LaTeX 等。
* 交付格式为中文 Markdown（CommonMark＋必要的 GFM 扩展），可进一步进入 GitBook、Zola、MkDocs、Pandoc 等发布链。
* 单人或小团队项目，也适用于需要留下审计证据的机构项目。

### 2.2 非目标

* 不提供具体语种对的逐词对照表；术语与文体规则以目标语言（默认现代汉语）为准，其他语言对只给类型学高风险清单与验收要点。
* 不替代出版机构的编校制度、法律审读、版权审查与学科专家审稿。
* 不认证任何组织“符合 ISO 17100／ISO 5060”。本方法论只做**条款级对标**，不作认证声明。
* 不规定具体商业工具；工具是可替换手段，判据与证据才是目标。
* 不鼓励对源文本做“顺手修正”。源文本的错误应通过译注、勘误表或项目约定处理，不得静默改写。

## 3. 文件夹自身的结构标准

本方法论同时是一件“文档产品”，其结构遵循四条行业惯例：

1. **过程架构对齐 ISO 17100**：译前（项目规格、资源、准备）—译中（翻译、检查、修订、审阅、校对、最终验证）—译后（反馈、交付、维护）。
2. **质量架构对齐 ISO 5060／MQM Core**：术语、准确性、语言规范、风格、地区惯例、受众适切、设计与标记七维；错误分 Critical／Major／Minor。
3. **信息架构对齐 Diátaxis**：解释（为什么）、操作（怎么做）、参考（是什么）、模板（照着填）四类内容分开放置，避免把教程、规范和模板混写在同一文件。
4. **打包对齐 Agent Skills 开放规范**：根目录只放 `SKILL.md`、人类说明、治理文档、变更记录、引用元数据、审计台账与许可文件；方法论分册统一放 `references/`，可填写模板放 `assets/templates/`，版本化提示词模板放 `assets/prompts/`，词表放 `assets/lexicon/`，规则登记册放 `assets/rules/`。

   根目录现有 `README.md`、`CONTRIBUTING.md`、`RELEASING.md`、`SECURITY.md`、`CODE_OF_CONDUCT.md`、`CHANGELOG.md`、`CITATION.cff`、`REUSE.toml`、`AUDIT-*.md`、`LICENSE` 与 `LICENSES/`。

   `SKILL.md` 只做触发、方向声明、任务路由与质量门摘要，细节按需加载，避免一次占用全部上下文。

目录采用**数字前缀＋ASCII 短横线命名**，保证跨平台、可排序、可复制；正文一律中文。每个目录只承担一类职责，规则只在一处定义，其他文件引用而不复述。

## 4. 目录地图

| 目录 | 职责 | 主要读者 | 对应 Diátaxis |
| ---- | ---- | -------- | ------------- |
| `references/00-guide/` | 阅读路径、适用范围、规范层级、快速起步、工作区与清理 | 所有人 | 教程／解释 |
| `references/01-principles/` | 翻译哲学、指导原则、伦理与学术诚信 | 所有人，尤其项目负责人 | 解释 |
| `references/02-project/` | 项目规格、角色、能力、风险 | 项目经理、项目负责人 | 操作／参考 |
| `references/03-process/` | 端到端流程、接稿、准备、初译、审校、质评、定稿与维护 | 译者、审校者、项目经理 | 操作 |
| `references/04-standards/` | 中文学术语体、语法句法、去欧化十六轴、多语互译、术语、人名、引文、标点数字、Markdown、交换格式 | 译者、审校者、编辑 | 参考 |
| `references/05-source-formats/` | 源格式保真总则与 PDF／AsciiDoc／PO 专章 | 译者、工程师 | 参考／操作 |
| `references/06-quality/` | 质量模型、错误分类、度量阈值、一致性、稳定性、完备性、统计与 MQM、LLM 评判与 QE | 审校者、QA、项目经理 | 参考／操作 |
| `references/07-tooling/` | 工具链、AI／机器翻译、检查与门禁、LLM 工程治理、威胁模型、AI 味检测规格 | 工程师、译者 | 操作／参考 |
| `references/09-appendix/` | 术语表、检查清单、标准登记册、判例库、许可证矩阵、证据登记册、标准条款照录、规则登记册 | 所有人 | 参考 |
| `assets/templates/` | 翻译简报、询问记录、术语条目、风格决策、审校报告、评分卡、缺陷日志、签收单、任务书、四件套、去欧化核对单、JSONL 账本、交换导出记录 | 所有人 | 模板 |
| `assets/prompts/` | 6 件版本化提示词模板：前置调研、step1 忠实初译、step2 语言优化、review 锚定核对、QA 检查、评判错误跨度 | 译者、工程师 | 模板 |
| `assets/lexicon/` | 中文 AI 味词表与去欧化模式词表（TSV） | 译者、审校者 | 参考 |
| `assets/rules/` | 规则登记册 JSON（单一事实源） | 译者、工程师 | 数据 |
| `scripts/` | 只读检查脚本与检查器参考：错误码、级别、退出码、JSON 结构、参数 | 工具维护者、工程师 | 参考 |

### 4.1 文件索引

以下路径相对本文件所在的 `references/` 目录；模板、提示词与词表以 `../assets/`、脚本以 `../scripts/` 的相对形式给出。

**总览与指南**

* [00-guide/00-reading-paths.md](00-guide/00-reading-paths.md)：按角色与任务给出阅读顺序。
* [00-guide/01-scope-and-tailoring.md](00-guide/01-scope-and-tailoring.md)：如何裁剪、如何登记偏离。
* [00-guide/02-normative-hierarchy.md](00-guide/02-normative-hierarchy.md)：冲突时谁说了算。
* [00-guide/03-quickstart.md](00-guide/03-quickstart.md)：用一个小样本跑通全流程。
* [00-guide/04-workspace-and-cleanup.md](00-guide/04-workspace-and-cleanup.md)：临时工作区、进度标记、完成判定与清理。

**原则**

* [01-principles/00-translation-philosophy.md](01-principles/00-translation-philosophy.md)：翻译哲学与忠实度模型。
* [01-principles/01-guiding-principles.md](01-principles/01-guiding-principles.md)：十二项指导原则。
* [01-principles/02-ethics-and-integrity.md](01-principles/02-ethics-and-integrity.md)：伦理、版权与学术诚信。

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
* [04-standards/07-deeuropeanization-axis.md](04-standards/07-deeuropeanization-axis.md)：去欧化汉语 D-1…D-16 十六轴判据、例证、核对单、提示词接入与试金石治理。
* [04-standards/08-target-language-and-chinglish.md](04-standards/08-target-language-and-chinglish.md)：目标语言参数化、中译英去中式英语清单、日／德／法／俄／阿等语言对要点、转写与混语检查。
* [04-standards/09-exchange-formats.md](04-standards/09-exchange-formats.md)：TBX／XLIFF／TMX 的导出、校验、回写与 round-trip。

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
* [06-quality/06-statistics-and-mqm.md](06-quality/06-statistics-and-mqm.md)：抽样置信区间、样本量、评分者间信度与 MQM 公式对齐。
* [06-quality/07-llm-judge-and-qe.md](06-quality/07-llm-judge-and-qe.md)：LLM 评判与 QE（质量估计）的使用规范。

**工具**

* [07-tooling/00-toolchain.md](07-tooling/00-toolchain.md)：工具链分层与选型判据。
* [07-tooling/01-ai-and-machine-translation.md](07-tooling/01-ai-and-machine-translation.md)：AI／MT 使用边界与译后编辑。
* [07-tooling/02-checks-and-gates.md](07-tooling/02-checks-and-gates.md)：检查器、门禁与判定权。
* [07-tooling/03-llm-engineering.md](07-tooling/03-llm-engineering.md)：内容寻址账本、重试与幂等、令牌／成本预算、上下文注入预算。
* [07-tooling/04-threat-model.md](07-tooling/04-threat-model.md)：提示注入、数据外泄、路径穿越、供应链与过度代理。
* [07-tooling/05-ai-flavor-detection-spec.md](07-tooling/05-ai-flavor-detection-spec.md)：独立 AI 味检测规格（结构指标＋语义判读＋校准词表三层，与密度硬门解耦）。

**模板**

* [../assets/templates/00-translation-brief.md](../assets/templates/00-translation-brief.md)
* [../assets/templates/01-terminology-record.md](../assets/templates/01-terminology-record.md)
* [../assets/templates/02-style-decision.md](../assets/templates/02-style-decision.md)
* [../assets/templates/03-review-report.md](../assets/templates/03-review-report.md)
* [../assets/templates/04-quality-scorecard.md](../assets/templates/04-quality-scorecard.md)
* [../assets/templates/05-defect-log.md](../assets/templates/05-defect-log.md)
* [../assets/templates/06-delivery-signoff.md](../assets/templates/06-delivery-signoff.md)：交付签收与完成报告。
* [../assets/templates/07-task-book.md](../assets/templates/07-task-book.md)：可执行任务书（范围、角色、里程碑、验收、进度标记）。
* [../assets/templates/08-four-piece-set.md](../assets/templates/08-four-piece-set.md)：四件套合并填报表（源审计、术语风格、审校 QA、签收）。
* [../assets/templates/09-deeuropeanization-checklist.md](../assets/templates/09-deeuropeanization-checklist.md)：去欧化 D-1…D-16 逐轴核对单（verdict／reviewer／evidence 与试金石记录）。
* [../assets/templates/10-llm-jsonl-ledger.md](../assets/templates/10-llm-jsonl-ledger.md)：LLM 初译 JSONL 分治账本字段、内容寻址、守恒校验与提示词装配要求。
* [../assets/templates/11-inquiry-record.md](../assets/templates/11-inquiry-record.md)：第 0 步开工询问记录。
* [../assets/templates/12-exchange-export.md](../assets/templates/12-exchange-export.md)：TBX／XLIFF／TMX 导出、校验与回写记录。

**提示词与词表**（版本化，随方法论一同维护）

* [../assets/prompts/01-pre-research.md](../assets/prompts/01-pre-research.md)：前置调研提示词。
* [../assets/prompts/02-step1-faithful-draft.md](../assets/prompts/02-step1-faithful-draft.md)：step1 忠实初译提示词。
* [../assets/prompts/03-step2-language-optimization.md](../assets/prompts/03-step2-language-optimization.md)：step2 语言优化提示词。
* [../assets/prompts/04-review-anchored-check.md](../assets/prompts/04-review-anchored-check.md)：review 锚定核对提示词。
* [../assets/prompts/05-qa-check.md](../assets/prompts/05-qa-check.md)：QA 检查提示词。
* [../assets/prompts/06-judge-error-spans.md](../assets/prompts/06-judge-error-spans.md)：评判错误跨度提示词。
* [../assets/lexicon/ai-flavor-zh.tsv](../assets/lexicon/ai-flavor-zh.tsv)：中文 AI 味词表（TSV）。
* [../assets/lexicon/deeuro-patterns-zh.tsv](../assets/lexicon/deeuro-patterns-zh.tsv)：中文去欧化模式词表（TSV）。
* [../assets/rules/rule-registry.json](../assets/rules/rule-registry.json)：规则登记册（JSON 单一事实源）。

**脚本**（全部只读、离线）

* `scripts/README.md`：检查器参考：错误码、级别、退出码、JSON 结构、参数。
* `scripts/validate_skill.py`：只读校验 skill 结构、frontmatter、链接闭包、版本一致性与卫生。
* `scripts/check_output.py`：只读检查交付物 Markdown 的编码、标题、脚注、表格、围栏、链接与引号。
* `scripts/check_ledger.py`：只读校验 LLM 账本与去欧化核对单。

**附录**

* [09-appendix/00-glossary.md](09-appendix/00-glossary.md)：本方法论使用的术语。
* [09-appendix/01-checklists.md](09-appendix/01-checklists.md)：各阶段检查清单。
* [09-appendix/02-standards-register.md](09-appendix/02-standards-register.md)：外部标准登记与版本状态。
* [09-appendix/03-casebook.md](09-appendix/03-casebook.md)：常见失败模式与判例。
* [09-appendix/04-license-matrix.md](09-appendix/04-license-matrix.md)：工具与模型许可证矩阵、交付合规。
* [09-appendix/05-evidence-register.md](09-appendix/05-evidence-register.md)：证据登记册。
* [09-appendix/07-rule-registry.md](09-appendix/07-rule-registry.md)：规则登记册（编号、级别、阈值与归一化条例）。

## 5. 如何采用

### 5.1 最小采用（单篇论文或短文档）

1. 先向委托方逐项询问读者、用途、范围、质量等级、语域、许可、保密、AI、署名、术语与专名、引文与译注、交付格式、审校配置、验收判据，并写询问记录；未答项标 `[待确认]`，不得默认。
2. 复制 `../assets/templates/00-translation-brief.md`，按询问记录填写读者、用途、范围、验收判据、质量等级。
3. 读 `00-guide/03-quickstart.md`，按其中的步骤跑一遍。
4. 至少执行：源审计、初译自检、双语修订、P8 放行（可简化评分）、Markdown 检查、交付签收。
5. 一切中间产物放 `.work/`，按 [00-guide/04-workspace-and-cleanup.md](00-guide/04-workspace-and-cleanup.md) 管理；完成后清理，只保留最终中文 Markdown 与可选的完成报告。

### 5.2 完整采用（专著、词条库、长期项目）

1. 先向委托方逐项询问并记录回答；未答项阻塞立项。
2. 建立临时工作区：`.work/`（一切中间产物，未跟踪）、`output/`（最终中文 Markdown）。布局与清理见 [00-guide/04-workspace-and-cleanup.md](00-guide/04-workspace-and-cleanup.md)。
3. 按 `02-project/00-project-specification.md` 填写全部适用参数；缺项不得开工。
4. 按 `05-source-formats/` 对应章节建立源映射与保真校验。
5. 按 `03-process/00-workflow.md` 建立状态机；每一步留证据，证据放 `.work/`。
6. 按 `06-quality/02-metrics-and-thresholds.md` 设定质量等级与阈值；未设阈值不得声称“达标”。
7. 按 `../assets/templates/` 产出可复核记录；按 `09-appendix/01-checklists.md` 收口。
8. 按任务书与四件套判定完成，标记进度，清理 `.work/` 与一切非交付物；只有最终 Markdown（及可选的完成报告）留在 `output/`。

### 5.3 中间产物与入库边界

本 skill 根目录的 `.gitignore` 已排除 `.work/`、源文件副本、提取物、分段表、草稿、审校记录、日志与缓存。规则正文见 [00-guide/04-workspace-and-cleanup.md](00-guide/04-workspace-and-cleanup.md)。核心口径：

* 中间产物只进 `.work/`，不进 Git；不得 `git add -f`。
* 完成后按任务书与四件套判定，在进度板标记 12 态之一：交付签收后为 `delivered`；删除 `.work/` 与一切非交付物，进入维护后为 `maintained`。
* 默认只保留 `output/` 中的最终中文 Markdown；需要审计时保留一页 `COMPLETION.md`。
* 法律、许可、合同、作者确认等文件存项目档案，不存 `.work/`，也不随临时区删除。

### 5.4 采用后的版本管理

* 复制本 skill 时保留 `SKILL.md`、`README.md` 与版本号；项目内修改写入项目自己的 `.work/decisions/`，不要静默改方法论文本。
* 项目简报应写明“采用本方法论 vX.Y，裁剪项与偏离项见简报第 7 节”。
* 方法论升级时，项目按 `06-quality/04-stability-and-reproducibility.md` 做影响分析，不自动追随最新版。

## 6. 规范用语与“符合”的含义

本方法论使用 GB/T 1.1-2020 的助动词分级：

* **应／不应**：要求。不满足即不构成本方法论意义上的“符合”。
* **宜／不宜**：推荐。有理由可偏离，但应在项目简报登记理由、范围与补偿措施。
* **可**：允许。选择自由，不构成要求。
* **禁止**：仅用于法律、伦理、安全与不可逆损害的底线条款。

“符合本方法论”指：所有适用的“应”条款均已满足，所有偏离均已登记并可复核，且交付物通过了项目简报设定的验收判据。它**不**表示通过任何外部认证，也不表示标准制定机构对本项目作出认可。

## 7. 版本与变更

本方法论采用语义化版本（SemVer 2.0.0）。升版条件以根目录 [CONTRIBUTING.md](../CONTRIBUTING.md) 第 2 节第 4 条为准，要点：主版本对应方法论结构或对译者硬性要求的不兼容变更；次版本对应新增章节、模板、指标、工具能力，以及工具契约的向后不兼容变更（须写明迁移办法）；修订号对应文字澄清、链接修复与判例补充。

变更记录见 skill 根目录的 [CHANGELOG.md](../CHANGELOG.md)；本文件不再复制变更表，避免两处漂移。

当前版本为 3.4.0（2027-01-01）。主要变更：规则登记册新增 `lang.plural-men`、`lang.existential-sentence`、`lang.successfully-adverb` 三条语义告警规则（共 78 条）；`AI-033`～`AI-038` 高基线连接词移出词表并转背景说明；独立 AI 味检测规格见 [05-ai-flavor-detection-spec](07-tooling/05-ai-flavor-detection-spec.md)。

此前版本新增 LLM 评判与 QE 规范、证据登记册、标准条款照录、六件提示词模板与两份词表；检查器扩展（体例硬判、守恒、双语、术语、密度、词表）；退出码与 JSON 对齐；账本升级 v3 与校验器；错误分类与指标扩充（M-34…M-42）；全部 AI 披露与登记条款移除。

变更控制遵循 `00-guide/02-normative-hierarchy.md`：影响要求的修改应留下决策记录；仅文字修订可直接提交，但须在提交信息中说明。

## 8. 维护责任

* **方法论维护者**：负责版本、结构、跨文件一致性与标准登记册更新。
* **项目负责人**：负责项目简报、裁剪、偏离登记与资源。
* **译者／审校者**：负责按流程执行、留证据、报告缺陷。
* **工具维护者**：负责检查器、转换器、门禁与可复现性。

维护者应至少每年复核一次：外部标准是否修订、判例是否仍成立、阈值是否有数据支撑、模板字段是否仍够用。复核结论写入项目或方法论的变更记录，不以“没有发现问题”代替复核。

## 9. 与 SEP-CN 项目规则的关系

本方法论从 SEP-CN 的 `rules/`、`specs/` 与 ADR 中提炼，但**不复述**其项目特有条款。SEP-CN 的约束性规则仍以该仓库 `rules/` 与宪法为准；本方法论与 SEP-CN 规则冲突时，在 SEP-CN 仓库内以 SEP-CN 规则为准，在其他项目中以本项目简报与本方法论为准。

本方法论在 SEP-CN 仓库内位于 `rules/reference/translation-methodology/`，作为参考方法论存在；改造为 Agent Skill 只改变加载与分发形态，不改变其非约束性定位。

本方法论不引用 SEP-CN 的内部任务号、词条 slug、登记册路径或工具命令；需要示例时使用通用化判例，见 `09-appendix/03-casebook.md`。
