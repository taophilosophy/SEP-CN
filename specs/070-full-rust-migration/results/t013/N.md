# T013 N 组报告

- 会话：pc6-t013-lmno-20261201 ｜ 时间：2026-12-01T13:07:24Z ｜ 来源：`raw/N.json`
- 范围：50 件（N 组）；typo 候选 123 条
- 判定口径：`rules/11` §5.3 A–E＋ADR-0105；真缺陷只记录，不改勘误表／补丁池

## 1 总览

| 件数 | 候选 | 真缺陷 | 误报 | 待考 | 误报率（误报/(真+误)） |
| ----: | ----: | ----: | ----: | ----: | ----: |
| 50 | 123 | 12 | 111 | 0 | 90.2% |

## 2 按 kind

| kind | 候选 |
| ---- | ----: |
| word_digit_eq | 63 |
| doubled_word | 31 |
| comma_no_space | 14 |
| punct_run | 10 |
| digit_for_letter | 3 |
| pp_no_space | 2 |

## 3 真缺陷（12）

| # | slug | kind | token | 理由 |
| ----: | ---- | ---- | ---- | ---- |
| 1 | natural-deduction | doubled_word | `and and` | 词语重复，疑衍字 |
| 2 | natural-language-ontology | doubled_word | `touches touches` | 词语重复，疑衍字 |
| 3 | natural-properties | doubled_word | `any any` | 词语重复，疑衍字 |
| 4 | naturalism-moral | doubled_word | `like like` | 词语重复，疑衍字 |
| 5 | negation | punct_run | `,,` | 双逗号，疑衍字 |
| 6 | neo-kantianism | pp_no_space | `pp.3` | pp. 后缺空格 |
| 7 | neo-kantianism | pp_no_space | `pp.7` | pp. 后缺空格 |
| 8 | neuroethics | punct_run | `,,` | 双逗号，疑衍字 |
| 9 | newton-principia | punct_run | `..` | 句点重复，疑衍字 |
| 10 | nietzsche-life-works | punct_run | `..` | 句点重复，疑衍字 |
| 11 | nietzsche-moral-political | punct_run | `,,` | 双逗号，疑衍字 |
| 12 | nozick-political | doubled_word | `the the` | 词语重复，疑衍字 |

## 4 待考（0）

无。

## 5 其他告警（不计入噪声率）

| cls | 条数 |
| ---- | ----: |
| heading_skip | 26 |
| orphan_note | 3 |

## 6 hard 项（escalate，0）

无。
