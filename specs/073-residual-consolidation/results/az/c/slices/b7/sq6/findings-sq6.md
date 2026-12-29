# sq6 findings（b7）

## 交件状态

- 队列 200 行**全部给出出口**；slug+key 与队列逐一相等。
- 出口分布：`reject_fragment` **135**／`registered` **29**／`reject_trunc` 14／`person_line` 9／`merge_request` 9／`work_line` 4。
- 术语率 **14.5%**（29/200）。
- `registered` 每件最多 **3**（capitalism），无 cap 超限。
- 概念行 29 条与 registered 一一对应；`subjectField` 全受控。
- `counts` 82 行；`deferred`（未入队余量）全 0，`missing_concept` 全 0。

## 复核中发现并修正的重复登记（8 条）

本片初判把以下**复数形**误作新术语，与库内已收单数形同义，已全部改判 `merge_request`：

| 复数形（原判） | 库内已收单数形 | 中文 |
| --- | --- | --- |
| moral facts | moral fact | 道德事实 |
| modal logics | modal logic | 模态逻辑 |
| perceptual experiences | perceptual experience | 知觉经验 |
| propositional functions | propositional function | 命题函项 |
| moral intuitions | moral intuition | 道德直觉 |
| counterfactual conditionals | counterfactual conditional | 反事实条件句 |
| truth tables | truth table | 真值表 |
| prime numbers | prime number（本片同批登记） | 素数 |

这 8 条若不改判，会在写库时与既有键/同批键撞形（`i_c_slice_check` V10 会判红）。

## 待回源／未决

1. `person_line` 九条：`feminist philosophers`／`Stuart Mill`（应为 John Stuart Mill）／
   `direct realist`／`collings Plato Aristotle`（人名并列键形异常）／`van Dalen`／`Kant himself`／
   `modern scholars`／`moral realists`／`ordinary speakers`——多数为群称或残缺人名，建议一律交 I29。
2. `work_line` 四条：`Kant’s View`／`Political Regime`／`Plato’s Republic`／`Porphyry’s Isagoge`。
3. `reject_trunc` 十四条多为形容词片段截断（`classical first-order` 类），若恢复完整形可另立键。
4. `simpliciter` 与 `absolute`／`per se` 的关系待 073-D 撞形口径（经院哲学术语族）。

## 疑似撞形

除上述 8 条复数变体（已改判）外，其余 29 条与 TBX 既有键无重名。
