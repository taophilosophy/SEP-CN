# T013 E 组报告

- 会话：pc6-t013-e-20261201 ｜ 时间：2026-12-01T11:33:46Z ｜ 来源：`raw/E.json`
- 范围：99 件（E 组）；typo 候选 290 条
- 判定口径：`rules/11` §5.3 A–E＋ADR-0105；真缺陷只记录，不改勘误表／补丁池

## 1 总览

| 件数 | 候选 | 真缺陷 | 误报 | 待考 | 误报率（误报/(真+误)） |
| ----: | ----: | ----: | ----: | ----: | ----: |
| 99 | 290 | 57 | 233 | 0 | 80.3% |

## 2 按 kind

| kind | 候选 | 真缺陷 | 误报 | 待考 |
| ---- | ----: | ----: | ----: | ----: |
| word_digit_eq | 109 | 0 | 109 | 0 |
| doubled_word | 99 | 27 | 72 | 0 |
| punct_run | 33 | 14 | 19 | 0 |
| comma_no_space | 27 | 2 | 25 | 0 |
| pp_no_space | 14 | 14 | 0 | 0 |
| digit_for_letter | 8 | 0 | 8 | 0 |

## 3 真缺陷（57）

| # | slug | kind | token | 理由 |
| ----: | ---- | ---- | ---- | ---- |
| 1 | economics | doubled_word | `Press Press` | 词语重复，疑衍字 |
| 2 | economics | punct_run | `..` | 句点重复（1891..） |
| 3 | economics | punct_run | `,,` | 双逗号（,,） |
| 4 | economics | punct_run | `,,` | 双逗号（,,） |
| 5 | economics | punct_run | `,,` | 双逗号（,,） |
| 6 | edwards | doubled_word | `Theology Theology` | 词语重复，疑衍字 |
| 7 | einstein-philscience | punct_run | `,,` | 双逗号（,,） |
| 8 | embodied-cognition | doubled_word | `see see` | 词语重复，疑衍字 |
| 9 | embodied-cognition | doubled_word | `the the` | 词语重复，疑衍字 |
| 10 | emilie-du-chatelet | doubled_word | `essay essay` | 词语重复，疑衍字 |
| 11 | emotions-17th18th | punct_run | `,,` | 双逗号（,,） |
| 12 | empathy | pp_no_space | `pp.1` | pp. 后缺空格 |
| 13 | empathy | pp_no_space | `pp.2` | pp. 后缺空格 |
| 14 | empathy | comma_no_space | `t,s` | 逗号后缺空格 |
| 15 | empiricism-ancient-medieval | doubled_word | `with with` | 词语重复，疑衍字 |
| 16 | empiricism-ancient-medieval | doubled_word | `with with` | 词语重复，疑衍字 |
| 17 | enhancement | pp_no_space | `pp.2` | pp. 后缺空格 |
| 18 | enhancement | pp_no_space | `pp.2` | pp. 后缺空格 |
| 19 | enhancement | pp_no_space | `pp.2` | pp. 后缺空格 |
| 20 | enhancement | pp_no_space | `pp.2` | pp. 后缺空格 |
| 21 | envy | doubled_word | `how how` | 词语重复，疑衍字 |
| 22 | episteme-techne | doubled_word | `between between` | 词语重复，疑衍字 |
| 23 | epistemic-game | doubled_word | `the the` | 词语重复，疑衍字 |
| 24 | epistemic-game | doubled_word | `called called` | 词语重复，疑衍字 |
| 25 | epistemic-game | pp_no_space | `pp.9` | pp. 后缺空格 |
| 26 | epistemic-utility | doubled_word | `there there` | 词语重复，疑衍字 |
| 27 | epistemology | doubled_word | `Epistemology Epistemology` | 词语重复，疑衍字 |
| 28 | epistemology | punct_run | `,,` | 双逗号（,,） |
| 29 | epistemology-virtue | doubled_word | `who who` | 词语重复，疑衍字 |
| 30 | epistemology-virtue | pp_no_space | `pp.5` | pp. 后缺空格 |
| 31 | epistemology-virtue | punct_run | `,,` | 双逗号（,,） |
| 32 | equality | pp_no_space | `pp.1` | pp. 后缺空格 |
| 33 | equality | pp_no_space | `pp.1` | pp. 后缺空格 |
| 34 | equality | pp_no_space | `pp.1` | pp. 后缺空格 |
| 35 | equality | punct_run | `..` | 句点重复（)..） |
| 36 | ergodic-hierarchy | pp_no_space | `pp.2` | pp. 后缺空格 |
| 37 | essential-accidental | doubled_word | `Press Press` | 词语重复，疑衍字 |
| 38 | essential-accidental | doubled_word | `Press Press` | 词语重复，疑衍字 |
| 39 | essential-accidental | doubled_word | `Press Press` | 词语重复，疑衍字 |
| 40 | essential-accidental | doubled_word | `Press Press` | 词语重复，疑衍字 |
| 41 | ethics-ai | punct_run | `..` | 句点重复（1607..） |
| 42 | ethics-chinese | doubled_word | `are are` | 词语重复，疑衍字 |
| 43 | ethics-chinese | doubled_word | `what what` | 词语重复，疑衍字 |
| 44 | ethics-chinese | comma_no_space | `y,e` | 逗号后缺空格 |
| 45 | ethics-cultural-heritage | doubled_word | `the the` | 词语重复，疑衍字 |
| 46 | ethics-environmental | pp_no_space | `pp.1` | pp. 后缺空格 |
| 47 | ethics-internet-research | doubled_word | `data data` | 词语重复，疑衍字 |
| 48 | ethics-pregnancy | doubled_word | `risks risks` | 词语重复，疑衍字 |
| 49 | ethics-search | doubled_word | `search search` | 词语重复，疑衍字 |
| 50 | ethics-search | doubled_word | `users users` | 词语重复，疑衍字 |
| 51 | ethics-virtue | doubled_word | `are are` | 词语重复，疑衍字 |
| 52 | euthanasia-voluntary | doubled_word | `for for` | 词语重复，疑衍字 |
| 53 | evil-kinds-origins | punct_run | `..` | 句点重复（Co..） |
| 54 | evolution-before-darwin | pp_no_space | `pp.1` | pp. 后缺空格 |
| 55 | existence | punct_run | `..` | 句点重复（etc..） |
| 56 | existence | punct_run | `,,` | 双逗号（,,） |
| 57 | experimental-moral | punct_run | `,,` | 双逗号（,,） |

## 4 hard 与其它告警

- hard：3 条

- `emily-elizabeth-constance-jones`：`asset_missing` 包内链接目标缺失: https://plato.stanford.edu/entries/feminist-history-of-philosophy
- `epistemic-game`：`math_brace` TeX 花括号不平衡: \(X\succeq_i Y\text{ if, and
only if, \(x\succeq_i y\)
- `epistemic-game`：`math_brace` TeX 花括号不平衡: \(\Rat_i = \{w \mid \mbox{ \(i\)

- 非 typo 告警（不计入候选）：heading_skip 35、orphan_note 2

## 5 误报分布（按类）

| 类 | 数量 |
| ---- | ----: |
| A | 146 |
| B | 36 |
| C | 32 |
| D | 19 |
