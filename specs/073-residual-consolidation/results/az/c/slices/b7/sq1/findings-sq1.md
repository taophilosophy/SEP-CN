# sq1 findings（b7）

## 交件状态

- 队列 200 行**全部给出出口**；`adjudication` 与 `queue` 的 slug+key 集合**逐一相等**（200/200）。
- 出口分布：`registered` **46**／`reject_fragment` **144**／`work_line` 4／`person_line` 6。
- 术语率 **23.0%**（46/200）—— 队列含大量句段杂质，见下「判据缺口」。
- `registered` 每件最多 **4**（`carnap` 达 cap=4 后其余同件改判 reject）；无超限。
- 概念行 46 条，与 registered 一一对应；`D_grade` D1 **46**／D2 0；`subjectField` 全受控。
- `counts` 79 行（79 个件），`adjudicated` = `queue`，`deferred`（未入队余量）全 0，`missing_concept` 全 0。
- 自检：8／6／6／8 列契约、UTF-8 无 BOM、LF、无直角引号。`i_c_slice_check.js b7 sq1` 见运行记录。

## 判据缺口（重要，已在复核报告 §14 登记）

队列按 `termhood_ok 且 freq≥5` 入队，但 `term_hood::termhood_ok` 是**纯黑名单**判据，
不命中任一黑名单的组合一律通过；池记录亦不存 `termhood` 字段。故 `phrase` 型实质上全部入队，
导致大量句段杂质（如 `best known`／`published Fri`／`following way`／`nothing else`／`only`）。
本片按语义逐条剔除，比例约 3:1。

## 待回源／未决

1. `person_line` 六条均为**人物群称**（political philosophers／social scientists／
   logical positivists／modern philosophers／American philosophers）或**人名＋代词**
   （Aristotle himself）——**建议一律不入 persons.tbx**，交 I29 定夺。
2. `work_line` 四条：`Space Time`（德语著作名转写）、`collected works`（出版物通称）、
   `Kant’s Account`（论述名）、`Einstein’s theory`（理论名）。后两者是否属 work_line 口径
   待 E2 统一（现按既有做法放 work_line）。
3. `DA`（chinese-logic-language）判 `reject_fragment`：无上下文不可判，疑为缩写或人名截断；
   若后续该件重扫需回源确认。
4. `carnap` 达 cap=4（probability calculus／logical connectives／ontological questions 等），
   其余 carnap 候选中若仍属术语者按 BRIEF 规则降级为 reject——本片已如此处理。

## 疑似撞形

无新增。46 条 registered 与 `terms.tbx` 既有键无重名（V10 已核）。
