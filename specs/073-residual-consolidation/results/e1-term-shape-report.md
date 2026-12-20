# E1 L1 term_shape 首批复核（batch22，2026-12-20）

- 对象：`pool-l1.tsv` 中 `suggest=B_check`、`reason=term_shape` 且尚未进入 `pool-l1-final.tsv` 的 1,631 条，按频率降序取前 100 条。
- 产物：`results/pool-l1-batch22.tsv`（100 行）；`pool-l1-final.tsv` 追加至 3,106 条。
- 判定口径：稳定哲学术语／学界通行译名者 `A_direct` 并填译法；泛搭配、残句、专名短语、语境不定者 `C_deferred`；人名交 `I_person`；书名／篇名交 `W_work`；TBX 已有条目或单数条目已登记、仅复数／异形者 `R_registered`。本轮不写 TBX。

## 结果

| 批次 | 条数 | A_direct | C_deferred | I_person | W_work | R_registered |
| ---- | ----: | ----: | ----: | ----: | ----: | ----: |
| batch22 | 100 | 39 | 51 | 3 | 3 | 4 |
| `pool-l1-final.tsv` 累计 | 3,106 | 1,060 | 1,945 | 54 | 38 | 9 |

- `R_registered`：`Carnap sentence`（TBX 有 `carnap sentence`）、`behaviourism`（TBX 有 `behaviorism / behaviourism` 并键行）、`isomorphisms`（单数 `isomorphism` 已登记）、`Large Language Models`（单数 `large language model` 已登记）。
- `I_person`：`Martini Bonadeo`、`Barcan Marcus`、`Wilhelm Leibniz`。
- `W_work`：`Black Skin White`、`Plato’s Parmenides`、`Aristotle Metaphysics`。
- 译名核对：回查 `zh/shu-yu-biao.md` 相关登记条目（如 `fictionalism`＝虚构主义、`nativism`＝先天论、`evolution`＝进化、`well-being`＝福祉、`categorical imperative`＝定言命令、`public announcement`＝公共宣告），并用联网检索复核 `公开宣告逻辑`、`洛克式论题`、`语言先天论` 等学界用法；`Modal fictionalists` 作“模态虚构主义者”，`Darwinian evolution` 作“达尔文进化”，`linguistic nativism` 作“语言先天论”。
- E1 剩余降为 **1,531 条**（均为 `B_check/term_shape`，尚未进 final）；`sep-core/tests/e1_l1.rs` 已更新为 3,106 条、batch20／21／22 并入与五类终态校验。
- E1 仍为部分完成；E 组计数不变（1／5，合计 119／73／46）。
