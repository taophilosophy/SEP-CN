# T013 Q 组报告

- 会话：pc6-t013-pqrst-20261201 ｜ 时间：2026-12-01T12:32:43Z ｜ 来源：`raw/Q.json`
- 范围：33 件（Q 组）；typo 候选 114 条
- 判定口径：`rules/11` §5.3 A–E＋ADR-0105；真缺陷只记录，不改勘误表／补丁池

## 1 总览

| 件数 | 候选 | 真缺陷 | 误报 | 待考 | 误报率（误报/(真+误)） |
| ----: | ----: | ----: | ----: | ----: | ----: |
| 33 | 114 | 26 | 88 | 0 | 77.2% |

## 2 按 kind

| kind | 候选 | 真缺陷 | 误报 | 待考 |
| ---- | ----: | ----: | ----: | ----: |
| word_digit_eq | 46 | 0 | 46 | 0 |
| doubled_word | 34 | 14 | 20 | 0 |
| comma_no_space | 15 | 3 | 12 | 0 |
| punct_run | 12 | 4 | 8 | 0 |
| pp_no_space | 5 | 5 | 0 | 0 |
| digit_for_letter | 2 | 0 | 2 | 0 |

## 3 真缺陷（26）

| # | slug | kind | token | 理由 |
| ----: | ---- | ---- | ---- | ---- |
| 1 | qm-bohm | doubled_word | `much much` | 词语重复，疑衍字 |
| 2 | qm-collapse | comma_no_space | `s,t` | 逗号后缺空格 |
| 3 | qm-copenhagen | doubled_word | `and and` | 词语重复，疑衍字 |
| 4 | qm-everett | doubled_word | `finds finds` | 词语重复，疑衍字 |
| 5 | qm-everett | doubled_word | `with with` | 词语重复，疑衍字 |
| 6 | qm-everett | doubled_word | `this this` | 词语重复，疑衍字 |
| 7 | qm-manyworlds | pp_no_space | `pp.1` | pp. 后缺空格 |
| 8 | qm-modal | pp_no_space | `pp.1` | pp. 后缺空格 |
| 9 | qm-relational | doubled_word | `between between` | 词语重复，疑衍字 |
| 10 | qm-retrocausality | punct_run | `,,` | 双逗号（,,） |
| 11 | qt-consciousness | comma_no_space | `y,a` | 逗号后缺空格 |
| 12 | qt-issues | doubled_word | `are are` | 词语重复，疑衍字 |
| 13 | qt-nvd | doubled_word | `known known` | 词语重复，疑衍字 |
| 14 | qt-quantlog | doubled_word | `have have` | 词语重复，疑衍字 |
| 15 | qt-quantlog | doubled_word | `every every` | 词语重复，疑衍字 |
| 16 | qt-quantlog | punct_run | `..` | 句点重复（Grundlagen ..） |
| 17 | qualia-inverted | punct_run | `..` | 句点重复（37–48..） |
| 18 | qualities-prim-sec | comma_no_space | `s,i` | 逗号后缺空格 |
| 19 | quantification | doubled_word | `has has` | 词语重复，疑衍字 |
| 20 | quantum-field-theory | punct_run | `,,` | 双逗号（,,） |
| 21 | quantum-gravity | doubled_word | `such such` | 词语重复，疑衍字 |
| 22 | quotation | doubled_word | `explicitly explicitly` | 词语重复，疑衍字 |
| 23 | quotation | doubled_word | `one one` | 词语重复，疑衍字 |
| 24 | quotation | pp_no_space | `pp.7` | pp. 后缺空格 |
| 25 | quotation | pp_no_space | `pp.9` | pp. 后缺空格 |
| 26 | quotation | pp_no_space | `pp.3` | pp. 后缺空格 |

## 4 hard 与其它告警

- hard：0 条


- 非 typo 告警（不计入候选）：heading_skip 12

## 5 误报分布（按类）

| 类 | 数量 |
| ---- | ----: |
| A | 58 |
| B | 14 |
| C | 8 |
| D | 8 |
