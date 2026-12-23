# T013 O 组报告

- 会话：pc6-t013-lmno-20261201 ｜ 时间：2026-12-01T13:32:55Z ｜ 来源：`raw/O.json`
- 范围：21 件（O 组）；typo 候选 52 条
- 判定口径：`rules/11` §5.3 A–E＋ADR-0105；真缺陷只记录，不改勘误表／补丁池

## 1 总览

| 件数 | 候选 | 真缺陷 | 误报 | 待考 | 误报率（误报/(真+误)） |
| ----: | ----: | ----: | ----: | ----: | ----: |
| 21 | 52 | 9 | 43 | 0 | 82.7% |

## 2 按 kind

| kind | 候选 |
| ---- | ----: |
| word_digit_eq | 24 |
| doubled_word | 9 |
| comma_no_space | 7 |
| punct_run | 7 |
| digit_for_letter | 3 |
| pp_no_space | 2 |

## 3 真缺陷（9）

| # | slug | kind | token | 理由 |
| ----: | ---- | ---- | ---- | ---- |
| 1 | ontological-arguments | punct_run | `,,` | 双逗号，疑衍字 |
| 2 | ordinary-objects | doubled_word | `are are` | 词语重复，疑衍字 |
| 3 | ordinary-objects | pp_no_space | `pp.1` | pp. 后缺空格 |
| 4 | origen | punct_run | `..` | 句点重复，疑衍字 |
| 5 | original-position | pp_no_space | `pp.3` | pp. 后缺空格 |
| 6 | original-position | punct_run | `..` | 句点重复，疑衍字 |
| 7 | original-position | punct_run | `..` | 句点重复，疑衍字 |
| 8 | original-position | punct_run | `..` | 句点重复，疑衍字 |
| 9 | other-minds | doubled_word | `how how` | 词语重复，疑衍字 |

## 4 待考（0）

无。

## 5 其他告警（不计入噪声率）

| cls | 条数 |
| ---- | ----: |
| heading_skip | 12 |
| orphan_note | 1 |

## 6 hard 项（escalate，0）

无。
