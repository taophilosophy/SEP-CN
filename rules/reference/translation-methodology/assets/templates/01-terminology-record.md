# 术语条目模板

**说明**：术语条目用于登记概念、译名、依据与状态。规则见 [04-standards/02-terminology.md](../../references/04-standards/02-terminology.md)。执行期间放 `.work/terms/`，**不入 Git**；长期复用请迁入受控术语库。

## 1. 单条术语

```yaml
concept_id: TERM-0001
source_term: "evidence"
source_lang: en
target_term: "证据"
status: preferred          # preferred / admitted / deprecated / forbidden
definition: "在认识论中，支持或反对某一信念／假设的信息或理由。"
domain: "认识论"
pos: noun
gender: n/a
number: n/a
synonyms:
  - "证据材料"             # 若为 admitted，注明
antonyms: []
variants:
  - "明证"                 # 旧译／异体，注明 deprecated
contexts:
  - "legal evidence → 法律证据"
  - "evidence for a belief → 支持信念的证据"
collocations:
  - "empirical evidence → 经验证据"
  - "anecdotal evidence → 轶事证据"
related_concepts:
  - "justification"
  - "warrant"
sources:
  - type: "published_translation"
    citation: "《XXX》，XXX 译，XX 出版社，20XX，第 XX 页"
    date: "2026-12-10"
    note: "通行译法"
  - type: "term_database"
    citation: "术语在线，条目 XXX，检索日期 2026-12-10"
    note: "配对核验"
owner: "<姓名>"
date: "2026-12-10"
notes: "同形异义：argument 另有‘论证’义；此处不适用。"
```

## 2. 字段要求

字段必填／宜填的划分与 [04-standards/02-terminology.md](../../references/04-standards/02-terminology.md) §2.1 一致。

### 2.1 必填字段

| 字段 | 说明 |
| ---- | ---- |
| `concept_id` | 稳定 ID；不随译名变化 |
| `source_term` | 源语言书写形式 |
| `source_lang` | 源语言代码 |
| `target_term` | 主形 |
| `status` | preferred／admitted／deprecated／forbidden |
| `target_lang` | 目标语言代码（多语项目必填） |
| `sources` | 依据与日期 |
| `owner` | 负责人 |
| `date` | 定稿日期 |

### 2.2 宜填字段

| 字段 | 说明 |
| ---- | ---- |
| `definition` | 概念定义；无定义至少写语境 |
| `domain` | 学科分支 |

## 3. 状态说明

* `preferred`：项目默认使用。
* `admitted`：可接受，但不作主形；同一文本不混用。
* `deprecated`：旧译名；保留追溯，不得新用。
* `forbidden`：明确错误或造成误解；禁止使用。

## 4. 同形异义分列

同一源词指不同概念时，建多条，`concept_id` 不同，`notes` 互相指引：

```yaml
concept_id: TERM-0101
source_term: "state"
target_term: "状态"
domain: "形而上学"
notes: "state of affairs → 事态；与政治哲学 state（国家）分列，见 TERM-0102。"

concept_id: TERM-0102
source_term: "state"
target_term: "国家"
domain: "政治哲学"
notes: "the State → 国家；与 state（状态）分列，见 TERM-0101。"
```

## 5. 变体与旧译

```yaml
variants:
  - term: "明证"
    status: deprecated
    reason: "旧译；易与‘明证性’混淆"
    replaced_by: "证据"
    date: "2026-12-10"
```

旧行不删除；新行注明“已废弃，见新行”。

## 6. 依据类型

| 类型 | 说明 | 示例 |
| ---- | ---- | ---- |
| `published_translation` | 正式出版译本 | 书名、译者、出版社、年份、页码 |
| `academic_convention` | 学界通行译法 | 期刊、专著、学科手册 |
| `term_database` | 术语库／标准 | 库名、条目、检索日期 |
| `dictionary` | 专业词典 | 词典名、条目、页码 |
| `expert_judgment` | 领域专家裁定 | 专家、日期、理由 |

禁止把大众百科、机器翻译、未出版网帖作为唯一依据。

## 7. 查证记录

```text
查证对象：<source_term>，义项 <n>，语境 <...>
来源：<书名＋条目＋页码／URL／库名＋检索日期>
来源给出的译名：<原文照录>
结论：采用／不采用／存疑
查证人：<姓名>
日期：<YYYY-MM-DD>
```

查无时：

```text
结论：查无（2026-12-10）
处理：保留原文；如需中文，暂译“XXX”，加译注说明。
```

## 8. 术语表汇总

```markdown
| 概念 ID | 源词 | 定译 | 状态 | 领域 | 依据 | 日期 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| TERM-0001 | evidence | 证据 | preferred | 认识论 | 《XXX》XX 页 | 2026-12-10 |
```

## 9. 检查

* [ ] `concept_id` 唯一、稳定。
* [ ] 必填字段（概念 ID、源词、定译、状态、依据、负责人、日期）齐全；定义、领域为宜填，缺定义至少写语境。
* [ ] 同形异义已分列，互相指引。
* [ ] 旧译保留，未删除。
* [ ] 依据可复核；查无有记录。
* [ ] 正文与术语表一致。
* [ ] 文件在 `.work/terms/`，未入库。
