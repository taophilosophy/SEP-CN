# 快速起步：用一个小样本跑通全流程

**定位**：本文件是一篇教程，不是生产规范。它用一份不到 100 词的 AsciiDoc 样本，带你走完“简报—源审计—术语—初译—修订—放行”的最小闭环。生产项目的完整要求以 [03-process/](../03-process/) 与 [06-quality/](../06-quality/) 为准。

## 1. 准备

新建一个练习目录：

```text
practice/
  .work/
    source/
    brief/
    terms/
    drafts/
    decisions/
    reviews/
    qa/
  output/
```

把下面的样本保存为 `.work/source/evidence.adoc`：

```asciidoc
= On Evidence
Ada Example
:toc:

== The Problem

Evidence is often conceived as a relation between a proposition and a body of information.

NOTE: This is a toy example, not a philosophical argument.

== Two Questions

What counts as evidence? And when does evidence justify belief?
```

再复制三张表到对应目录：

* [翻译简报](../../assets/templates/00-translation-brief.md) → `.work/brief/`
* [术语条目](../../assets/templates/01-terminology-record.md) → `.work/terms/`
* [审校报告](../../assets/templates/03-review-report.md) → `.work/reviews/`

## 2. 第一步：写一张最小简报

实际项目中，先完成第 0 步询问：向委托方逐项确认核心 6 项（读者与用途、范围与对应程度、质量等级与验收判据、语域与风格、许可／保密／AI／署名、审校配置与独立性，定义见 SKILL.md 第 0 步），并按任务类型追问术语与专名、引文与译注、交付格式等项，写询问记录。下面假设委托方已对教学样本作出回答。

不需要填满全部参数，先填核心 6 项：

| 字段 | 本例填写 |
| ---- | -------- |
| 读者与用途 | 中文哲学专业本科生；课堂阅读材料，不出版 |
| 范围与对应程度 | 全文两节，含一个提示块；全译 |
| 质量等级与验收判据 | Q-B（内部级）；无漏段、术语一致、Markdown 可渲染、无 Critical |
| 语域与风格 | R2 学术；现代汉语学术书面语 |
| 许可、保密、AI、署名 | 作者已授权翻译；无敏感信息；未使用 AI；译者署名 |
| 审校配置与独立性 | 译者初译＋同人冷置后单语审阅（非独立审校） |

把这张表贴进简报模板，存为 `.work/brief/brief.md`。注意最后一行：单人练习不得声称“独立双审”。

## 3. 第二步：源审计

逐项确认：

1. **真实性**：标题、作者、节结构是否完整？本例有标题、作者、两个二级节，完整。
2. **编码**：文件是否为 UTF-8、LF？用编辑器确认。
3. **结构**：`NOTE:` 是 AsciiDoc 提示块；`==` 是二级节；没有表格、脚注、图片、交叉引用。
4. **内容嫌疑**：本例是玩具文本，无参考文献、无引文、无年份；不需要外部核对。
5. **版本记录**：计算 SHA-256，写入 `.work/brief/source-record.md`：

```text
.work/source/evidence.adoc
sha256: <哈希>
retrieved: 2026-12-10
format: AsciiDoc
notes: 教学样本，作者与内容均为虚构
```

源审计的完整要求见 [03-process/01-intake-and-source-audit.md](../03-process/01-intake-and-source-audit.md)；AsciiDoc 专项见 [05-source-formats/02-asciidoc.md](../05-source-formats/02-asciidoc.md)。

## 4. 第三步：术语与风格

本例只有三个需要定译的概念：

| 源词 | 定译 | 理由 | 备注 |
| ---- | ---- | ---- | ---- |
| evidence | 证据 | 认识论通行译法 | 全文统一 |
| proposition | 命题 | 逻辑学通行译法 | 全文统一 |
| justify | 证成 | 认识论语境；不译“辩护” | 与 justification 同族 |

再写一条风格决策：

```text
SD-001：本节“evidence”统一译“证据”，不作“明证”“证据材料”等变体。
理由：认识论文本中 evidence 是技术术语，需与日常“证据”区分时用括注原文。
范围：全文。
```

术语治理的完整要求见 [04-standards/02-terminology.md](../04-standards/02-terminology.md)。

## 5. 第四步：初译

按节翻译，保留结构。建议先在 `.work/drafts/draft.md` 写，不要直接写 `output/`。一个可接受的初译：

```markdown
# 论证据

## 问题

证据通常被理解为命题与一组信息之间的关系。

> **注意**：这是一个玩具示例，不是哲学论证。

## 两个问题

什么算作证据？证据又在何时证成信念？
```

初译时做三件事：

1. **逐段对应**：源文两节，译文两节；源文一个提示块，译文一个提示块。
2. **术语落地**：evidence→证据，proposition→命题，justify→证成。
3. **标记检查**：源文 `NOTE:` 转为引用块＋加粗“注意”；没有额外加粗、没有多余标题。

初译的完整要求见 [03-process/03-drafting.md](../03-process/03-drafting.md)。

## 6. 第五步：自检与修订

### 6.1 自检

逐项打勾：

* [ ] 段落数：源文 7 个内容块（标题、作者、两个节标题、两段正文、提示块），译文对应齐全。
* [ ] 节标题：两节都在，层级为 `##`，没有跳级。
* [ ] 术语：evidence、proposition、justify 三词全文一致。
* [ ] 提示块：保留为引用块，语义未变。
* [ ] 没有增译：译文没有添加源文没有的“值得注意的是”“综上所述”。
* [ ] 没有漏译：两节正文与提示块都在。
* [ ] 中文可读：没有“被……所”“进行……”“作为一个……”等翻译腔。

### 6.2 冷置后单语审阅

隔一段时间，只读中文，不看英文，问：

* 第一句“证据通常被理解为命题与一组信息之间的关系”是否自然？可改为“证据通常被理解为命题与一组信息之间的一种关系”，但“一种”不是必需；保持克制。
* “什么算作证据”是否比“什么构成证据”更自然？两者都可；按风格决策锁定一种。
* “证据又在何时证成信念”是否清楚？若读者不懂“证成”，可在首现括注 `（justify）`，但本文是 Q-B 内部材料，可不加。

把发现写入 `.work/reviews/review.md`，按 [06-quality/01-error-typology.md](../06-quality/01-error-typology.md) 分类；本例没有 Critical 或 Major 问题。

## 7. 第六步：格式检查与放行

### 7.1 格式检查

确认：

* 文件为 UTF-8、LF、末尾有换行。
* 只有一个 H1；`##` 层级正确；标题前后有空行。
* 引用块前后有空行；`**注意**` 的星号内侧没有空格。
* 中文使用弯引号；本例没有引号。
* 没有 HTML、没有 AsciiDoc 残留（`NOTE:` 已转换）。

完整规范见 [04-standards/06-markdown-output.md](../04-standards/06-markdown-output.md)。

### 7.2 放行

在 `.work/brief/signoff.md` 写：

```text
交付物：output/evidence.md
质量等级：Q-B
检查：结构完整、术语一致、Markdown 可渲染
残余风险：单人审阅，非独立审校；样本为教学文本，未做外部事实核对
结论：可按 Q-B 内部使用；不得作为 Q-A 出版或引用
签收：<姓名> 2026-12-10
```

放行规则见 [03-process/05-quality-evaluation.md](../03-process/05-quality-evaluation.md) 与 [06-quality/02-metrics-and-thresholds.md](../06-quality/02-metrics-and-thresholds.md)。

## 8. 你刚刚做对了什么

* 你先写简报，再动笔；用途决定了质量等级与审校配置。
* 你先审计源文件，再翻译；没有把“看起来没问题”当证据。
* 你先定术语，再使用；没有边译边造词。
* 你保留了结构；提示块没有丢，标题层级没有乱。
* 你如实登记了“单人审阅”；没有冒充独立双审。
* 你留下了源哈希、简报、审校记录与签收；别人可以复算。

## 9. 从练习到生产还差什么

练习省略了生产项目的关键环节：

* 完整的源格式保真校验（PDF 版面、AsciiDoc include、PO 占位符）。
* 术语库、翻译记忆、风格表与决策记录。
* 独立双语修订、领域审阅、编辑校对。
* 抽样方案、评分卡、缺陷日志、纠正措施。
* 版本更新与回归。

下一步按 [03-process/00-workflow.md](../03-process/00-workflow.md) 建立完整状态机，按 [06-quality/](../06-quality/) 建立质量体系。
