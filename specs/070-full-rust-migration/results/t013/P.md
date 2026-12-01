# T013 P 组报告

- 会话：pc6-t013-pqrst-20261201 ｜ 时间：2026-12-01T13:55:47Z ｜ 来源：`raw/P.json`
- 范围：164 件（P 组）；typo 候选 467 条
- 判定口径：`rules/11` §5.3 A–E＋ADR-0105；真缺陷只记录，不改勘误表／补丁池

## 1 总览

| 件数 | 候选 | 真缺陷 | 误报 | 待考 | 误报率（误报/(真+误)） |
| ----: | ----: | ----: | ----: | ----: | ----: |
| 164 | 467 | 72 | 394 | 1 | 84.5% |

## 2 按 kind

| kind | 候选 | 真缺陷 | 误报 | 待考 |
| ---- | ----: | ----: | ----: | ----: |
| word_digit_eq | 174 | 4 | 169 | 1 |
| doubled_word | 136 | 35 | 101 | 0 |
| punct_run | 69 | 19 | 50 | 0 |
| comma_no_space | 42 | 6 | 36 | 0 |
| digit_for_letter | 38 | 0 | 38 | 0 |
| pp_no_space | 8 | 8 | 0 | 0 |

## 3 真缺陷（72）

| # | slug | kind | token | 理由 |
| ----: | ---- | ---- | ---- | ---- |
| 1 | panpsychism | pp_no_space | `pp.1` | pp. 后缺空格 |
| 2 | paradox-simpson | comma_no_space | `s,p` | 逗号后缺空格 |
| 3 | paradox-skolem | doubled_word | `come come` | 词语重复，疑衍字 |
| 4 | paradoxes-contemporary-logic | punct_run | `..` | 句点重复（type theory )..） |
| 5 | paradoxes-contemporary-logic | punct_run | `..` | 句点重复（etc..） |
| 6 | paradoxes-contemporary-logic | punct_run | `..` | 句点重复（92–100..） |
| 7 | paradoxes-contemporary-logic | punct_run | `,,` | 双逗号（,,） |
| 8 | paternalism | doubled_word | `what what` | 词语重复，疑衍字 |
| 9 | patriotism | doubled_word | `and and` | 词语重复，疑衍字 |
| 10 | perception-contents | doubled_word | `contents contents` | 词语重复，疑衍字 |
| 11 | perception-india | comma_no_space | `s,t` | 逗号后缺空格 |
| 12 | personal-autonomy | punct_run | `..` | 句点重复（32–55..） |
| 13 | personal-relationship-goods | doubled_word | `duties duties` | 词语重复，疑衍字 |
| 14 | personal-relationship-goods | doubled_word | `biological biological` | 词语重复，疑衍字 |
| 15 | philo | doubled_word | `see see` | 词语重复，疑衍字 |
| 16 | philoponus | pp_no_space | `pp.4` | pp. 后缺空格 |
| 17 | phylogenetic-inference | doubled_word | `than than` | 词语重复，疑衍字 |
| 18 | phylogenetic-inference | doubled_word | `than than` | 词语重复，疑衍字 |
| 19 | physicalism | doubled_word | `one one` | 词语重复，疑衍字 |
| 20 | physics-Rpcc | doubled_word | `time time` | 词语重复，疑衍字 |
| 21 | plato-ethics-politics | doubled_word | `just just` | 词语重复，疑衍字 |
| 22 | plato-metaphysics | word_digit_eq | `ll5` | 页码 115 误作 ll5（字母 l 代数字 1） |
| 23 | plato-sophstate | comma_no_space | `s,m` | 逗号后缺空格 |
| 24 | pleasure | doubled_word | `from from` | 词语重复，疑衍字 |
| 25 | pleasure | punct_run | `..` | 句点重复（66ff..） |
| 26 | plutarch | doubled_word | `for for` | 词语重复，疑衍字 |
| 27 | plutarch | punct_run | `,,` | 双逗号（,,） |
| 28 | pm-notation | doubled_word | `than than` | 词语重复，疑衍字 |
| 29 | political-obligation | pp_no_space | `pp.2` | pp. 后缺空格 |
| 30 | political-obligation | pp_no_space | `pp.1` | pp. 后缺空格 |
| 31 | possible-objects | word_digit_eq | `und1Psychologie` | 书名中混入数字 1 |
| 32 | practical-reason-action | doubled_word | `the the` | 词语重复，疑衍字 |
| 33 | pragmatism | punct_run | `..` | 句点重复（Burks, A..） |
| 34 | prediction-accommodation | pp_no_space | `pp.5` | pp. 后缺空格 |
| 35 | preferences | punct_run | `..` | 句点重复（Inc..） |
| 36 | presocratics | doubled_word | `from from` | 词语重复，疑衍字 |
| 37 | presocratics | doubled_word | `from from` | 词语重复，疑衍字 |
| 38 | principia-mathematica | doubled_word | `what what` | 词语重复，疑衍字 |
| 39 | principle-beneficence | punct_run | `..` | 句点重复（357–83..） |
| 40 | prisoner-dilemma | word_digit_eq | `pp3` | pp. 后缺句点与空格 |
| 41 | prisoner-dilemma | doubled_word | `rather rather` | 词语重复，疑衍字 |
| 42 | prisoner-dilemma | doubled_word | `from from` | 词语重复，疑衍字 |
| 43 | prisoner-dilemma | doubled_word | `Miser Miser` | 词语重复，疑衍字 |
| 44 | privacy-health | doubled_word | `for for` | 词语重复，疑衍字 |
| 45 | probability-interpret | punct_run | `..` | 句点重复（A. A..） |
| 46 | probability-interpret | punct_run | `..` | 句点重复（Online ..） |
| 47 | probability-medieval-renaissance | doubled_word | `century century` | 词语重复，疑衍字 |
| 48 | process-philosophy | pp_no_space | `pp.4` | pp. 后缺空格 |
| 49 | process-philosophy | comma_no_space | `s,a` | 逗号后缺空格 |
| 50 | process-philosophy | comma_no_space | `s,a` | 逗号后缺空格 |
| 51 | promises | pp_no_space | `pp.5` | pp. 后缺空格 |
| 52 | proof-theoretic-semantics | doubled_word | `Springer Springer` | 词语重复，疑衍字 |
| 53 | proof-theory | doubled_word | `are are` | 词语重复，疑衍字 |
| 54 | proof-theory | doubled_word | `and and` | 词语重复，疑衍字 |
| 55 | proof-theory | punct_run | `..` | 句点重复（Wiksell..） |
| 56 | prop-attitude-reports | punct_run | `..` | 句点重复（etc..） |
| 57 | prop-attitude-reports | punct_run | `..` | 句点重复（etc..） |
| 58 | propositional-function | doubled_word | `section section` | 词语重复，疑衍字 |
| 59 | propositions-singular | punct_run | `..` | 句点重复（etc..） |
| 60 | propositions-singular | punct_run | `..` | 句点重复（etc..） |
| 61 | propositions-singular | punct_run | `..` | 句点重复（197–231..） |
| 62 | protagoras | doubled_word | `Protagoras Protagoras` | 词语重复，疑衍字 |
| 63 | pseudo-science | doubled_word | `can can` | 词语重复，疑衍字 |
| 64 | psychiatry | doubled_word | `have have` | 词语重复，疑衍字 |
| 65 | psychiatry | punct_run | `..` | 句点重复（631–639..） |
| 66 | psychotherapy | doubled_word | `common common` | 词语重复，疑衍字 |
| 67 | psychotherapy | doubled_word | `the the` | 词语重复，疑衍字 |
| 68 | publichealth-ethics | pp_no_space | `pp.1` | pp. 后缺空格 |
| 69 | pufendorf | doubled_word | `the the` | 词语重复，疑衍字 |
| 70 | pythagoreanism | word_digit_eq | `Sachs1917` | 作者与年份之间缺空格 |
| 71 | pythagoreanism | doubled_word | `than than` | 词语重复，疑衍字 |
| 72 | pythagoreanism | comma_no_space | `r,a` | 逗号后缺空格 |

## 4 hard 与其它告警

- hard：1 条

- `phil-bio-latin-america`：`math_delim` \( 0 处与 \) 1 处不配对

- 非 typo 告警（不计入候选）：heading_skip 74、orphan_note 4

## 5 误报分布（按类）

| 类 | 数量 |
| ---- | ----: |
| A | 228 |
| B | 74 |
| C | 42 |
| D | 50 |
