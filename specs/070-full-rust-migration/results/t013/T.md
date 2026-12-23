# T013 T 组报告

- 会话：pc6-t013-pqrst-20261201 ｜ 时间：2026-12-01T12:57:39Z ｜ 来源：`raw/T.json`
- 范围：69 件（T 组）；typo 候选 186 条
- 判定口径：`rules/11` §5.3 A–E＋ADR-0105；真缺陷只记录，不改勘误表／补丁池

## 1 总览

| 件数 | 候选 | 真缺陷 | 误报 | 待考 | 误报率（误报/(真+误)） |
| ----: | ----: | ----: | ----: | ----: | ----: |
| 69 | 186 | 35 | 151 | 0 | 81.2% |

## 2 按 kind

| kind | 候选 | 真缺陷 | 误报 | 待考 |
| ---- | ----: | ----: | ----: | ----: |
| doubled_word | 63 | 12 | 51 | 0 |
| word_digit_eq | 52 | 3 | 49 | 0 |
| comma_no_space | 26 | 8 | 18 | 0 |
| punct_run | 20 | 7 | 13 | 0 |
| digit_for_letter | 20 | 0 | 20 | 0 |
| pp_no_space | 5 | 5 | 0 | 0 |

## 3 真缺陷（35）

| # | slug | kind | token | 理由 |
| ----: | ---- | ---- | ---- | ---- |
| 1 | telesio | punct_run | `..` | 句点重复（259–272..） |
| 2 | temporal-parts | comma_no_space | `l,a` | 逗号后缺空格 |
| 3 | temporal-parts | punct_run | `..` | 句点重复（117–137..） |
| 4 | tense-aspect | punct_run | `..` | 句点重复（etc..） |
| 5 | territorial-rights | comma_no_space | `p,i` | 逗号后缺空格 |
| 6 | territorial-rights | comma_no_space | `l,a` | 逗号后缺空格 |
| 7 | theology-aristotle | word_digit_eq | `Volume2` | 卷号与数字之间缺空格 |
| 8 | thomas-kuhn | punct_run | `..` | 句点重复（W.. 1992） |
| 9 | time-machine | doubled_word | `spacetime spacetime` | 词语重复，疑衍字 |
| 10 | time-travel-phys | punct_run | `..` | 句点重复（577–630..） |
| 11 | torture | comma_no_space | `n,s` | 逗号后缺空格 |
| 12 | touch | doubled_word | `for for` | 词语重复，疑衍字 |
| 13 | touch | doubled_word | `whether whether` | 词语重复，疑衍字 |
| 14 | truth-axiomatic | comma_no_space | `s,w` | 逗号后缺空格 |
| 15 | truth-primitivist | punct_run | `..` | 句点重复（146-158..） |
| 16 | truth-revision | doubled_word | `New new` | 词语重复，疑衍字 |
| 17 | truth-revision | doubled_word | `new new` | 词语重复，疑衍字 |
| 18 | truthlikeness | comma_no_space | `n,a` | 逗号后缺空格 |
| 19 | tsongkhapa | doubled_word | `Karmapa Karmapa` | 词语重复，疑衍字 |
| 20 | turing-test | doubled_word | `much much` | 词语重复，疑衍字 |
| 21 | twardowski | pp_no_space | `pp.1` | pp. 后缺空格 |
| 22 | twardowski | pp_no_space | `pp.1` | pp. 后缺空格 |
| 23 | twardowski | pp_no_space | `pp.3` | pp. 后缺空格 |
| 24 | twardowski | pp_no_space | `pp.1` | pp. 后缺空格 |
| 25 | two-dimensional-semantics | doubled_word | `actual actual` | 词语重复，疑衍字 |
| 26 | twotruths-india | doubled_word | `which which` | 词语重复，疑衍字 |
| 27 | twotruths-india | comma_no_space | `s,c` | 逗号后缺空格 |
| 28 | twotruths-tibet | doubled_word | `between between` | 词语重复，疑衍字 |
| 29 | twotruths-tibet | comma_no_space | `e,m` | 逗号后缺空格 |
| 30 | type-theory-church | word_digit_eq | `Andrews2002` | 作者与年份之间缺空格 |
| 31 | type-theory-church | word_digit_eq | `doi10` | doi 与编号之间缺冒号／空格 |
| 32 | type-theory-church | doubled_word | `type type` | 词语重复，疑衍字 |
| 33 | type-theory-church | doubled_word | `Logic Logic` | 词语重复，疑衍字 |
| 34 | type-theory-intuitionistic | pp_no_space | `pp.1` | pp. 后缺空格 |
| 35 | type-theory-intuitionistic | punct_run | `..` | 句点重复（Book Co..） |

## 4 hard 与其它告警

- hard：1 条

- `typelogical-grammar`：`math_delim` \( 4 处与 \) 2 处不配对

- 非 typo 告警（不计入候选）：heading_skip 32、orphan_note 1

## 5 误报分布（按类）

| 类 | 数量 |
| ---- | ----: |
| A | 88 |
| B | 38 |
| C | 12 |
| D | 13 |
