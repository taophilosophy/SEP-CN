# E1 L1 term_shape 复核（batch22–25，2026-12-20/21）

- 对象：`pool-l1.tsv` 中 `suggest=B_check`、`reason=term_shape` 且尚未进入 `pool-l1-final.tsv` 的 1,631 条，按频率降序每批取 100 条。
- 产物：`results/pool-l1-batch22.tsv`、`pool-l1-batch23.tsv`、`pool-l1-batch24.tsv`、`pool-l1-batch25.tsv`（各 100 行）；`pool-l1-final.tsv` 追加至 3,406 条。
- 判定口径：稳定哲学术语／学界通行译名者 `A_direct` 并填译法；泛搭配、残句、专名短语、语境不定者 `C_deferred`；人名交 `I_person`；书名／篇名交 `W_work`；TBX 已有条目、异形并键或单复数条目已登记、已知别名者 `R_registered`。本轮不写 TBX。

## 结果

| 批次 | 条数 | A_direct | C_deferred | I_person | W_work | R_registered |
| ---- | ----: | ----: | ----: | ----: | ----: | ----: |
| batch22 | 100 | 39 | 51 | 3 | 3 | 4 |
| batch23 | 100 | 38 | 40 | 1 | 10 | 11 |
| batch24 | 100 | 40 | 43 | 4 | 6 | 7 |
| batch25 | 100 | 45 | 44 | 3 | 6 | 2 |
| `pool-l1-final.tsv` 累计 | 3,406 | 1,183 | 2,072 | 62 | 60 | 29 |

- batch22 `R_registered`：`Carnap sentence`、`behaviourism`（TBX 并键行）、`isomorphisms`（单数已登记）、`Large Language Models`（单数已登记）。
- batch23 `R_registered`：TBX 精确条目 `Causal modeling`、`exclusive cp-laws`、`agent-based modeling`、`mereological essentialism`、`species membership`；异形／单复数 `Turing’s thesis`、`polymorphisms`、`self-locating belief`、`Hilbert spaces`、`neo-Platonism`、`part-whole relations`。
- batch24 `R_registered`：TBX 精确条目 `Quantum chaology`、`Scientific Image`、`Antisemitism`、`Lebesgue measure`、`Lyapunov exponent`；已知概念条目 `God’s providence`（`providence`／`divine providence` 已登记，锁定“神意”）、`Yale shooting`（`Yale shooting problem` 已登记）。
- batch25 `R_registered`：`Ergodic Hierarchy`（TBX 精确条目）、`non-conceptualism`（TBX `nonconceptualism`＝非概念主义，异形）。
- 人名交 `I_person`：batch22 `Martini Bonadeo`、`Barcan Marcus`、`Wilhelm Leibniz`；batch23 `Hermann von Helmholtz`；batch24 `Luther King`、`Martin Luther King`、`Meyers Diana Tietjens`、`Boyd Richerson`。
- 书名／篇名交 `W_work`：batch22 `Black Skin White`、`Plato’s Parmenides`、`Aristotle Metaphysics`；batch23 `Aristotle’s Nicomachean`、`Aristotle’s Topics`、`Diogenes Laertius VIII`、`German Ideology`、`Aristotle’s Nicomachean Ethics`、`Aristotle’s writings`、`Avicenna’s Metaphysics`、`Hume’s Treatise`、`Religion within`、`Royal Logic`；batch24 `Aristotle’s Posterior`、`Aristotle’s Posterior Analytics`、`Aristotle’s Prior`、`Lombard’s Sentences`、`Plato’s works`、`Aristotle’s Prior Analytics`。
- 译名核对：回查 `zh/shu-yu-biao.md` 相关登记条目（如 `fictionalism`＝虚构主义、`nativism`＝先天论、`evolution`＝进化、`well-being`＝福祉、`categorical imperative`＝定言命令、`epistemic justification`＝认知证成、`sense data`＝感觉材料、`part-whole relation`＝部分—整体关系、`grace`＝恩典、`providence`＝神意、`natural deduction`＝自然演绎），并联网检索复核 `公开宣告逻辑`、`洛克式论题`、`语言先天论` 等用法；`Modal fictionalists` 作“模态虚构主义者”，`Darwinian evolution` 作“达尔文进化”，`linguistic nativism` 作“语言先天论”。
- E1 剩余降为 **1,231 条**（均为 `B_check/term_shape`，尚未进 final）；`sep-core/tests/e1_l1.rs` 已更新为 3,406 条、batch20–25 并入与五类终态校验。
- E1 仍为部分完成；E 组计数不变（1／5，合计 119／73／46）。
