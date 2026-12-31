# 阅读路径

**定位**：本文件回答“我应该先读什么、后读什么”。它不承载要求；要求分布在各卷正文。

## 1. 三条总原则

1. **先读原则，再读流程，最后读规范**。不知道“为什么”就直接背规则，遇到规则未覆盖的情形会失去判断力。
2. **先读与当前任务相关的部分，不线性通读**。本方法论是一套参考体系，不是一部必须从头读到尾的教材。
3. **读完后必须落到一个动作**：填写简报、建立术语表、跑一次检查、写一条决策记录。只读不落，等于没读。

## 2. 按角色的最短路径

### 2.1 项目负责人／项目经理

1. [README](../README.md) 第 1–6 节：这套方法论解决什么问题、如何采用、如何声明符合。
2. [01-scope-and-tailoring.md](01-scope-and-tailoring.md)：裁剪与偏离。
3. [02-normative-hierarchy.md](02-normative-hierarchy.md)：冲突裁决。
4. [02-project/00-project-specification.md](../02-project/00-project-specification.md)：翻译简报。
5. [02-project/01-roles-and-risk.md](../02-project/01-roles-and-risk.md)：角色与风险。
6. [06-quality/02-metrics-and-thresholds.md](../06-quality/02-metrics-and-thresholds.md)：质量等级与放行线。
7. [assets/templates/00-translation-brief.md](../../assets/templates/00-translation-brief.md)、[assets/templates/06-delivery-signoff.md](../../assets/templates/06-delivery-signoff.md)：首先必填的两张表（其余三项见 [01-scope-and-tailoring.md](01-scope-and-tailoring.md) §6）。

### 2.2 译者

1. [01-principles/00-translation-philosophy.md](../01-principles/00-translation-philosophy.md)：忠实度模型。
2. [01-principles/01-guiding-principles.md](../01-principles/01-guiding-principles.md)：十二原则。
3. [03-process/00-workflow.md](../03-process/00-workflow.md)：自己在流程中的位置。
4. [03-process/01-intake-and-source-audit.md](../03-process/01-intake-and-source-audit.md) 与 [03-process/02-preparation.md](../03-process/02-preparation.md)：开工前必须做的事。
5. [03-process/03-drafting.md](../03-process/03-drafting.md)：初译与自检。
6. [04-standards/00-register.md](../04-standards/00-register.md) 至 [04-standards/09-exchange-formats.md](../04-standards/09-exchange-formats.md)：写作、去欧化与交付规范（目标语非汉语时重点读 08）。
7. [05-source-formats/](../05-source-formats/) 中与源格式对应的那一章。
8. [09-appendix/01-checklists.md](../09-appendix/01-checklists.md)：初译自检清单。

### 2.3 审校者

1. [01-principles/00-translation-philosophy.md](../01-principles/00-translation-philosophy.md)：先统一“什么叫忠实”。
2. [06-quality/00-quality-model.md](../06-quality/00-quality-model.md) 与 [06-quality/01-error-typology.md](../06-quality/01-error-typology.md)：错误怎么分类、怎么定级。
3. [03-process/04-review.md](../03-process/04-review.md)：修订、审阅、校对各自做什么。
4. [03-process/05-quality-evaluation.md](../03-process/05-quality-evaluation.md)：评分与抽样。
5. [04-standards/01-grammar-and-syntax.md](../04-standards/01-grammar-and-syntax.md)：语言问题的判定依据。
6. [assets/templates/03-review-report.md](../../assets/templates/03-review-report.md)、[assets/templates/04-quality-scorecard.md](../../assets/templates/04-quality-scorecard.md)。

### 2.4 工具／工程人员

1. [05-source-formats/00-general-and-fidelity.md](../05-source-formats/00-general-and-fidelity.md)：八条保真不变量。
2. [05-source-formats/](../05-source-formats/) 对应源格式章：提取、转换、校验。
3. [06-quality/03-consistency-control.md](../06-quality/03-consistency-control.md)、[06-quality/04-stability-and-reproducibility.md](../06-quality/04-stability-and-reproducibility.md)、[06-quality/05-completeness-and-closure.md](../06-quality/05-completeness-and-closure.md)：一致性、稳定性、完备性。
4. [07-tooling/00-toolchain.md](../07-tooling/00-toolchain.md)、[07-tooling/02-checks-and-gates.md](../07-tooling/02-checks-and-gates.md)：工具链与门禁。
5. [07-tooling/01-ai-and-machine-translation.md](../07-tooling/01-ai-and-machine-translation.md)：AI 使用的工程边界。

### 2.5 单人项目（一人兼任全部角色）

1. 先读 2.1 与 2.2 的路径。
2. 必读 [02-project/01-roles-and-risk.md](../02-project/01-roles-and-risk.md) 第 4 节“审校独立性”（单人项目的补偿见同节）。
3. 必读 [03-process/04-review.md](../03-process/04-review.md) 第 6 节“同人复核的限制”。
4. 在简报中如实登记“单人项目”，不得在交付物中声称“独立双审”。

## 3. 按任务的路径

| 任务 | 先读 | 再读 |
| ---- | ---- | ---- |
| 第一次使用本方法论 | [03-quickstart.md](03-quickstart.md) | [README](../README.md) 第 4–5 节 |
| 接一个新项目 | [02-project/00-project-specification.md](../02-project/00-project-specification.md) | [02-project/01-roles-and-risk.md](../02-project/01-roles-and-risk.md) |
| 源文件是 PDF | [05-source-formats/01-pdf.md](../05-source-formats/01-pdf.md) | [05-source-formats/00-general-and-fidelity.md](../05-source-formats/00-general-and-fidelity.md) |
| 源文件是 AsciiDoc | [05-source-formats/02-asciidoc.md](../05-source-formats/02-asciidoc.md) | 同上 |
| 源文件是 PO | [05-source-formats/03-po-gettext.md](../05-source-formats/03-po-gettext.md) | 同上 |
| 术语争议 | [04-standards/02-terminology.md](../04-standards/02-terminology.md) | [04-standards/03-names-and-proper-nouns.md](../04-standards/03-names-and-proper-nouns.md) |
| 引文与参考文献 | [04-standards/04-citations-references-notes.md](../04-standards/04-citations-references-notes.md) | [09-appendix/02-standards-register.md](../09-appendix/02-standards-register.md) |
| 中文读起来像翻译腔 | [04-standards/01-grammar-and-syntax.md](../04-standards/01-grammar-and-syntax.md) | [04-standards/07-deeuropeanization-axis.md](../04-standards/07-deeuropeanization-axis.md)、[04-standards/00-register.md](../04-standards/00-register.md) |
| 目标语不是汉语／中译英 | [04-standards/08-target-language-and-chinglish.md](../04-standards/08-target-language-and-chinglish.md) | [04-standards/03-names-and-proper-nouns.md](../04-standards/03-names-and-proper-nouns.md) |
| 与 CAT／TMS 交换术语或双语稿 | [04-standards/09-exchange-formats.md](../04-standards/09-exchange-formats.md) | [04-standards/02-terminology.md](../04-standards/02-terminology.md) |
| LLM 账本、重试、成本预算 | [07-tooling/03-llm-engineering.md](../07-tooling/03-llm-engineering.md) | [assets/templates/10-llm-jsonl-ledger.md](../../assets/templates/10-llm-jsonl-ledger.md) |
| 抽样置信区间与 MQM 对齐 | [06-quality/06-statistics-and-mqm.md](../06-quality/06-statistics-and-mqm.md) | [06-quality/02-metrics-and-thresholds.md](../06-quality/02-metrics-and-thresholds.md) |
| 许可证与供应链合规 | [09-appendix/04-license-matrix.md](../09-appendix/04-license-matrix.md) | [07-tooling/04-threat-model.md](../07-tooling/04-threat-model.md) |
| Markdown 格式问题 | [04-standards/06-markdown-output.md](../04-standards/06-markdown-output.md) | [07-tooling/02-checks-and-gates.md](../07-tooling/02-checks-and-gates.md) |
| 质量评估与放行 | [06-quality/02-metrics-and-thresholds.md](../06-quality/02-metrics-and-thresholds.md) | [03-process/05-quality-evaluation.md](../03-process/05-quality-evaluation.md) |
| 用 AI 辅助翻译 | [07-tooling/01-ai-and-machine-translation.md](../07-tooling/01-ai-and-machine-translation.md) | [01-principles/02-ethics-and-integrity.md](../01-principles/02-ethics-and-integrity.md) |
| 交付后被指出错误 | [06-finalization-and-maintenance.md](../03-process/06-finalization-and-maintenance.md) | [09-appendix/03-casebook.md](../09-appendix/03-casebook.md) |

## 4. 三种时间预算的读法

### 4.1 三十分钟：只求能开工

* 读 [README](../README.md) 第 1、2、5 节。
* 读 [03-quickstart.md](03-quickstart.md)。
* 填一张最小翻译简报（[assets/templates/00-translation-brief.md](../../assets/templates/00-translation-brief.md)）。
* 读 [09-appendix/01-checklists.md](../09-appendix/01-checklists.md) 的“开工前”与“10. 交付与清理”两节。

### 4.2 两小时：能独立完成一篇短文档

* 三十分钟路径的全部内容。
* 读 [01-principles/00-translation-philosophy.md](../01-principles/00-translation-philosophy.md) 与 [01-principles/01-guiding-principles.md](../01-principles/01-guiding-principles.md)。
* 读 [03-process/00-workflow.md](../03-process/00-workflow.md) 至 [03-process/04-review.md](../03-process/04-review.md)。
* 读 [04-standards/01-grammar-and-syntax.md](../04-standards/01-grammar-and-syntax.md) 与 [04-standards/06-markdown-output.md](../04-standards/06-markdown-output.md)。
* 跑一遍 [03-quickstart.md](03-quickstart.md) 的步骤。

### 4.3 两天：能主持一个长期项目

* 两小时路径的全部内容。
* 读 [02-project/](../02-project/)、[06-quality/](../06-quality/)、[07-tooling/](../07-tooling/) 全部。
* 读 [05-source-formats/](../05-source-formats/) 中项目涉及的格式章。
* 读 [09-appendix/02-standards-register.md](../09-appendix/02-standards-register.md)，确认标准版本与引用边界。
* 用一个小样本完成“简报—术语—初译—修订—评分—签收”全链，并留下记录。

## 5. 不必先读的内容

以下内容可以等到需要时再查，不必在开工前通读：

* [09-appendix/03-casebook.md](../09-appendix/03-casebook.md)：判例库，遇到具体问题时查。
* [06-quality/04-stability-and-reproducibility.md](../06-quality/04-stability-and-reproducibility.md)：只有做批量或长期维护时才需要。
* [07-tooling/00-toolchain.md](../07-tooling/00-toolchain.md)：工具选型时再读。
* [04-standards/07-deeuropeanization-axis.md](../04-standards/07-deeuropeanization-axis.md) 与 [04-standards/08-target-language-and-chinglish.md](../04-standards/08-target-language-and-chinglish.md)：做去欧化审校或目标语非汉语时再逐轴读。
* 涉及交换格式、LLM 工程、统计推断、许可证或安全威胁时再读：[04-standards/09-exchange-formats.md](../04-standards/09-exchange-formats.md)、[07-tooling/03-llm-engineering.md](../07-tooling/03-llm-engineering.md)。
* 同上，按需再读：[06-quality/06-statistics-and-mqm.md](../06-quality/06-statistics-and-mqm.md)、[09-appendix/04-license-matrix.md](../09-appendix/04-license-matrix.md)、[07-tooling/04-threat-model.md](../07-tooling/04-threat-model.md)。
* [09-appendix/02-standards-register.md](../09-appendix/02-standards-register.md)：写项目规则或对外声明时再逐条核对。

## 6. 读完之后的自检

读完一条路径后，问自己三个问题：

1. 我能不能用一句话说出这个项目的读者、用途与验收判据？
2. 我能不能指出本项目适用的源格式、质量等级与审校配置？
3. 我能不能说出至少三个“出现就必须停手”的红线？

答不出，回到对应章节补读；不要带着模糊理解进入翻译。
