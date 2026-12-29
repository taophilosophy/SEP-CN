# sq7 findings（b7）

## 交件状态

- 队列 200 行**全部给出出口**；slug+key 与队列逐一相等。
- 出口分布：`reject_fragment` **169**／`registered` **15**／`person_line` 6／`reject_trunc` 5／`work_line` 3／`merge_request` 2。
- 术语率 **7.5%**（15/200）——本片为 b7 中术语密度最低之一。
- 概念行 15 条与 registered 一一对应；`subjectField` 全受控。
- `counts` 77 行；`deferred`（未入队余量）全 0，`missing_concept` 全 0。

## 跨片同键降级记录

`infinite set`（causation-physics）原判 registered，核对发现 **sq5 已登记 `infinite sets`＝无限集**
（首见 computational-complexity），二者同概念单复数形。按 BRIEF §2 跨片同键降级规则，本片改判
`merge_request`，并在 basis 注明归属 sq5。**已记入本 findings**，`i_c_slice_check` V7 白名单据此放行。

## 待回源／未决

1. `person_line` 六条：`natural philosophers`／`fictional characters`／`clauberg natural philosopher`（单数人物泛称）／
   `Zhu Xi’s`（人名所有格片段）／`Cook Wilson’s`／`young man`——均为群称或片段，建议不入 persons.tbx。
2. `work_line` 三条：`Aristotle’s Metaphysics`／`Political Writings`／`Enquiry concerning`（后者为截断形，
   应为 Enquiry concerning Human Understanding 等全名）。
3. `reject_trunc` 五条：`every possible`（world 截断）／`set theoretic`（缺中心词）／`question concerning`／
   `know priori`（脱冠词）／`world including`。
4. `complex numbers` 译“复数”与数学“复数”同名，易与“复杂”混淆；建议在登记册加括注（复数（complex number））。

## 疑似撞形

`infinite set` ↔ `infinite sets`（sq5）：已按跨片降级处置，未并键（无双登记）。
其余 15 条与 TBX 既有键无重名。
