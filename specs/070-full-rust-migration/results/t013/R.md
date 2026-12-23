# T013 R 组报告

- 会话：pc6-t013-pqrst-20261201 ｜ 时间：2026-12-01T13:21:33Z ｜ 来源：`raw/R.json`
- 范围：85 件（R 组）；typo 候选 234 条
- 判定口径：`rules/11` §5.3 A–E＋ADR-0105；真缺陷只记录，不改勘误表／补丁池

## 1 总览

| 件数 | 候选 | 真缺陷 | 误报 | 待考 | 误报率（误报/(真+误)） |
| ----: | ----: | ----: | ----: | ----: | ----: |
| 85 | 234 | 23 | 211 | 0 | 90.2% |

## 2 按 kind

| kind | 候选 | 真缺陷 | 误报 | 待考 |
| ---- | ----: | ----: | ----: | ----: |
| doubled_word | 66 | 6 | 60 | 0 |
| comma_no_space | 55 | 3 | 52 | 0 |
| word_digit_eq | 51 | 1 | 50 | 0 |
| punct_run | 47 | 9 | 38 | 0 |
| digit_for_letter | 12 | 1 | 11 | 0 |
| pp_no_space | 3 | 3 | 0 | 0 |

## 3 真缺陷（23）

| # | slug | kind | token | 理由 |
| ----: | ---- | ---- | ---- | ---- |
| 1 | ramsey | word_digit_eq | `Volume3` | 卷号与数字之间缺空格 |
| 2 | rationality-normative-nonutility | punct_run | `..` | 句点重复（Inc..） |
| 3 | rationality-normative-utility | doubled_word | `society society` | 词语重复，疑衍字 |
| 4 | real-essence | punct_run | `..` | 句点重复（etc..） |
| 5 | realism | pp_no_space | `pp.1` | pp. 后缺空格 |
| 6 | realism | comma_no_space | `e,c` | 逗号后缺空格 |
| 7 | realism | comma_no_space | `l,s` | 逗号后缺空格 |
| 8 | realism-theory-change | doubled_word | `available available` | 词语重复，疑衍字 |
| 9 | reasoning-automated | pp_no_space | `pp.2` | pp. 后缺空格 |
| 10 | reasoning-defeasible | doubled_word | `has has` | 词语重复，疑衍字 |
| 11 | reasoning-defeasible | punct_run | `..` | 句点重复（N..） |
| 12 | recursive-functions | doubled_word | `and and` | 词语重复，疑衍字 |
| 13 | reichenbach | punct_run | `..` | 句点重复（U.S..） |
| 14 | reism | punct_run | `..` | 句点重复（etc..） |
| 15 | religion-epistemology | comma_no_space | `r,a` | 逗号后缺空格 |
| 16 | religious-experience | digit_for_letter | `3s` | 数字 3 误作字母 a（应为 as） |
| 17 | respect | punct_run | `,,` | 双逗号（,,） |
| 18 | rights | doubled_word | `the The` | 词语重复，疑衍字 |
| 19 | robert-kilwardby | pp_no_space | `pp.6` | pp. 后缺空格 |
| 20 | roger-bacon | punct_run | `..` | 句点重复（Sherwood..） |
| 21 | roger-bacon | punct_run | `..` | 句点重复（117–136..） |
| 22 | rosenstock-huessy | doubled_word | `with with` | 词语重复，疑衍字 |
| 23 | rule-of-law | punct_run | `..` | 句点重复（Co..） |

## 4 hard 与其它告警

- hard：2 条

- `ramsey`：`math_delim` \( 431 处与 \) 433 处不配对
- `rationality-normative-utility`：`anchor_missing` 页内锚点无目标

- 非 typo 告警（不计入候选）：heading_skip 31、orphan_note 2

## 5 误报分布（按类）

| 类 | 数量 |
| ---- | ----: |
| A | 117 |
| B | 33 |
| C | 23 |
| D | 38 |
