# sq2 findings（b7）

## 交件状态

- 队列 200 行**全部给出出口**；slug+key 与队列逐一相等（无重复键）。
- 出口分布：`reject_fragment` **161**／`registered` **26**／`reject_trunc` 7／`work_line` 4／`person_line` 1／`merge_request` 1。
- 术语率 **13.0%**（26/200）。
- `registered` 每件最多 **2**，无 cap 超限。
- 概念行 26 条与 registered 一一对应；D1 全数；`subjectField` 全受控。
- `counts` 75 行；`deferred`（未入队余量）全 0，`missing_concept` 全 0。

## 产出方式

本片子代理链路三次失效（两次宿主 OOM、一次跑 8.6 分钟 67 万 token 零文件产出），
**200 行全部由主代理直裁**（ADR-0034 常态）。

## 待回源／未决

1. `Intrinsic properties` 首字母大写系句中强调，已按常规小写语义登记为 `内禀性质`；键形是否统一为小写待撞形口径。
2. `reject_trunc` 七条均为形容词片段截断（`classical first-order`／`first-order predicate`／
   `Kant’s Transcendental`／`Zermelo-Fraenkel set`／`norms governing`／`non-actual possible`／`Kant’s Moral`）——
   前三条若恢复完整形（first-order logic／transcendental deduction／Zermelo-Fraenkel set theory）可另立键，
   其中 `Zermelo-Fraenkel set theory` 本库已收，故 `Zermelo-Fraenkel set` 判 trunc 正确。
3. `merge_request` 1 条：`target systems` 复数形，本库已收 `target system` 单数，同义不另立。
4. `person_line` 1 条：`young children` 人物群称，建议不入 persons.tbx。
5. `work_line` 四条：`Aristotle’s works`／`Kant’s Views`／`Kant’s conception`／`Aristotle’s view`——
   均为所有格论述名，归 work_line 存疑，建议 E2 统一口径。

## 疑似撞形

无新增。26 条 registered 与 TBX 既有键无重名（V10 已核）。
