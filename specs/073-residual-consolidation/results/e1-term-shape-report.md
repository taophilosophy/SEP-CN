# E1 L1 term_shape 复核（batch22–38，2026-12-20/21）

- 对象：`pool-l1.tsv` 中 `suggest=B_check`、`reason=term_shape` 且尚未进入 `pool-l1-final.tsv` 的 1,631 条，按频率降序批量复核至清零。
- 产物：`results/pool-l1-batch22.tsv` 至 `pool-l1-batch38.tsv`（batch22–37 各 100 行，batch38 31 行）；`pool-l1-final.tsv` 追加至 4,637 条。
- 判定口径：稳定哲学术语／学界通行译名者 `A_direct` 并填译法；泛搭配、残句、专名短语、语境不定者 `C_deferred`；人名交 `I_person`；书名／篇名交 `W_work`；TBX 已有条目、异形并键或单复数条目已登记、已知别名者 `R_registered`。本轮不写 TBX。

## 结果

| 批次 | 条数 | A_direct | C_deferred | I_person | W_work | R_registered |
| ---- | ----: | ----: | ----: | ----: | ----: | ----: |
| batch22 | 100 | 39 | 51 | 3 | 3 | 4 |
| batch23 | 100 | 38 | 40 | 1 | 10 | 11 |
| batch24 | 100 | 39 | 43 | 4 | 6 | 8 |
| batch25 | 100 | 45 | 44 | 3 | 6 | 2 |
| batch26 | 100 | 35 | 45 | 5 | 4 | 11 |
| batch27 | 100 | 33 | 53 | 2 | 11 | 1 |
| batch28 | 100 | 38 | 48 | 6 | 5 | 3 |
| batch29 | 100 | 42 | 45 | 3 | 4 | 6 |
| batch30 | 100 | 33 | 48 | 6 | 6 | 7 |
| batch31 | 100 | 35 | 51 | 3 | 7 | 4 |
| batch32 | 100 | 25 | 50 | 9 | 12 | 4 |
| batch33 | 100 | 75 | 15 | 0 | 0 | 10 |
| batch34 | 100 | 80 | 6 | 0 | 0 | 14 |
| batch35 | 100 | 70 | 17 | 0 | 1 | 12 |
| batch36 | 100 | 68 | 26 | 1 | 0 | 5 |
| batch37 | 100 | 53 | 39 | 2 | 1 | 5 |
| batch38 | 31 | 15 | 1 | 1 | 0 | 14 |
| `pool-l1-final.tsv` 累计 | 4,637 | 1,784 | 2,516 | 100 | 111 | 126 |

- batch22 `R_registered`：`Carnap sentence`、`behaviourism`（TBX 并键行）、`isomorphisms`（单数已登记）、`Large Language Models`（单数已登记）。
- batch23 `R_registered`：TBX 精确条目 `Causal modeling`、`exclusive cp-laws`、`agent-based modeling`、`mereological essentialism`、`species membership`；异形／单复数 `Turing’s thesis`、`polymorphisms`、`self-locating belief`、`Hilbert spaces`、`neo-Platonism`、`part-whole relations`。
- batch24 `R_registered`：TBX 精确条目 `Quantum chaology`、`Scientific Image`、`Antisemitism`、`Lebesgue measure`、`Lyapunov exponent`；已登记概念／单数条目 `God’s providence`（`providence`／`divine providence` 已登记，锁定“神意”）、`Yale shooting`（`Yale shooting problem` 已登记）；复核补正 `Identity relations`（单数 `identity relation`＝同一关系已登记）。
- batch25 `R_registered`：`Ergodic Hierarchy`（TBX 精确条目）、`non-conceptualism`（TBX `nonconceptualism`＝非概念主义，异形）。
- batch26 `R_registered`：TBX 精确条目 `democratic citizenship`、`dignity-grounding capacities`、`Planck’s constant`；已登记条目的异形／单复数／同概念 `Skolem functions`、`no-go theorems`、`non-classical logic`、`Bayes’ rule`、`Condorcet’s jury theorem`、`Boole’s algebra`；复核补正 `Regress Arguments`（`regress argument`＝倒退论证）、`microorganisms`（`microorganism`＝微生物）。
- batch27 `R_registered`：`Brentano’s thesis`（TBX 精确条目）。
- batch28 `R_registered`：`causal asymmetry`、`first-order desires`、`necessary truth-preservation`（均 TBX 精确条目）。
- batch29 `R_registered`：TBX 精确条目 `Classic utilitarianism`、`act-consequentialist counterpart theory`、`anti-black racism`；单复数已登记 `Gestalt qualities`（`Gestalt quality`）、`Kripke frames`（`Kripke frame`）、`feminist epistemologies`（`feminist epistemology`）。
- batch30 `R_registered`：TBX 精确条目 `Stage theory`、`explanatory pluralism`、`Bayesian confirmation`、`FLRW models`；单复数已登记 `Vector spaces`（`vector space`）、`automorphisms`（`automorphism`）；并键异形 `four-dimensionalism`（`Four Dimensionalism / four-dimensionalism`）。
- batch31 `R_registered`：`Bayesian rationality`（TBX 精确条目）；单复数已登记 `Secondary intelligibles`（`secondary intelligible`）、`multi-agent systems`（`multi-agent system`）；并键异形 `non-realism`（`irrealism / non-realism`＝非实在论）。
- batch32 `R_registered`：`Fitch’s Paradox`（TBX `Fitch's Paradox`＝菲奇悖论）；异形／单复数已登记 `Buddha nature`（`buddha-nature`）、`Gettier case`（`Gettier cases`）、`Real propositions`（`real proposition`）。
- batch33 `R_registered`：TBX 精确条目 `higher-order perception`、`literalism`、`perceptual psychology`、`second-order desires`、`resourcism`、`immoralism`；单复数已登记 `idealisms`（`idealism`）、`naturalisms`（`naturalism`）；已知异形／同概念 `neo-logicism`（`Neologicism`）、`Peripateticism`（`Peripatetic / Peripatetics`＝逍遥学派）。
- batch34 `R_registered`：`Jacobinism`、`Malapropisms`、`materialisms`、`moral-sentimentalism`、`mutualisms`、`nominalisms`、`panentheisms`、`pluralisms`、`rule-utilitarianism`、`skepticisms`、`structuralisms`、`symbolisms`；复核补正 `neo-liberalism`（`Neoliberalism`＝新自由主义）、`post-modernism`（`Postmodernism`＝后现代主义）。
- batch35 `R_registered`：`anthropomorphisms`、`content-externalism`、`despotisms`、`diffeomorphisms`、`essentialisms`、`luck-egalitarianism`、`nationalisms`、`pantheisms`、`platonisms`、`retentionalism`、`settler-colonialism`；复核补正 `Neo-colonialism`（`neocolonialism`＝新殖民主义）。
- batch36 `R_registered`：`origin-essentialism`、`parallelisms`、`endomorphisms`、`fictionalisms`、`nihilisms`。
- batch37 `R_registered`：`Non-singular terms`、`Peripatetism`、`barbarisms`、`consequentialisms`、`determinisms`。
- batch38 `R_registered`：`eudemonism`、`euphemisms`、`humanisms`、`intentionalisms`、`logical-atomism`、`micro-organisms`、`middle-Platonism`、`monotheisms`、`mysticisms`、`neutral-monism`、`pan-psychism`、`physicalisms`、`socialisms`、`universalisms`。
- 人名交 `I_person`：batch22 `Martini Bonadeo`、`Barcan Marcus`、`Wilhelm Leibniz`；batch23 `Hermann von Helmholtz`；batch24 `Luther King`、`Martin Luther King`、`Meyers Diana Tietjens`、`Boyd Richerson`。
- 书名／篇名交 `W_work`：batch22 `Black Skin White`、`Plato’s Parmenides`、`Aristotle Metaphysics`；batch23 `Aristotle’s Nicomachean`、`Aristotle’s Topics`、`Diogenes Laertius VIII`、`German Ideology`、`Aristotle’s Nicomachean Ethics`、`Aristotle’s writings`、`Avicenna’s Metaphysics`、`Hume’s Treatise`、`Religion within`、`Royal Logic`；batch24 `Aristotle’s Posterior`、`Aristotle’s Posterior Analytics`、`Aristotle’s Prior`、`Lombard’s Sentences`、`Plato’s works`、`Aristotle’s Prior Analytics`。
- 译名核对：回查 `zh/shu-yu-biao.md` 相关登记条目（如 `fictionalism`＝虚构主义、`nativism`＝先天论、`evolution`＝进化、`well-being`＝福祉、`categorical imperative`＝定言命令、`epistemic justification`＝认知证成、`sense data`＝感觉材料、`part-whole relation`＝部分—整体关系、`grace`＝恩典、`providence`＝神意、`natural deduction`＝自然演绎），并联网检索复核 `公开宣告逻辑`、`洛克式论题`、`语言先天论` 等用法；`Modal fictionalists` 作“模态虚构主义者”，`Darwinian evolution` 作“达尔文进化”，`linguistic nativism` 作“语言先天论”。
- E1 term_shape 剩余 **0 条**；`pool-l1.tsv` 中 `suggest=B_check` 的 4,348 条已全部进入 `pool-l1-final.tsv` 并判定；`sep-core/tests/e1_l1.rs` 已更新为 4,637 条、batch20–38 并入与五类终态校验。
- **复核补遗（2026-12-21）**：对 batch22–26 非 `R_registered` 行做单复数／所有格／连字符变体比对，补正 3 条既有 TBX 单数条目命中（`Identity relations`、`Regress Arguments`、`microorganisms`）为 `R_registered`；另发现 9 组同概念异形（`intimate relationship(s)`、`post-structuralism`／`poststructuralism`、`sense-datum theory`／`theories`、`Latin American Feminism(s)`、`Newton's theory`／`Newtonian theory`、`American Feminism(s)`、`Husserlian phenomenology`／`Husserl’s phenomenology`、`self-evident proposition(s)`、`Hegelian dialectic`／`Hegel’s Dialectics`），均保持 `A_direct` 同译名，写库时按同概念归并，不重复登记。
- E1 人工复核阶段完成（B_check 4,348 全清零，term_shape 全部入 final），并随 E5 写池收口；E 组 3／5，合计 119／75／44（2026-12-21）。
