# T013 M 组报告

- 会话：pc6-t013-lmno-20261201 ｜ 时间：2026-12-01T13:32:55Z ｜ 来源：`raw/M.json`
- 范围：139 件（M 组）；typo 候选 289 条
- 判定口径：`rules/11` §5.3 A–E＋ADR-0105；真缺陷只记录，不改勘误表／补丁池

## 1 总览

| 件数 | 候选 | 真缺陷 | 误报 | 待考 | 误报率（误报/(真+误)） |
| ----: | ----: | ----: | ----: | ----: | ----: |
| 139 | 289 | 37 | 252 | 0 | 87.2% |

## 2 按 kind

| kind | 候选 |
| ---- | ----: |
| word_digit_eq | 110 |
| doubled_word | 76 |
| punct_run | 45 |
| comma_no_space | 39 |
| digit_for_letter | 11 |
| pp_no_space | 8 |

## 3 真缺陷（37）

| # | slug | kind | token | 理由 |
| ----: | ---- | ---- | ---- | ---- |
| 1 | maimon | doubled_word | `Verlag Verlag` | 词语重复，疑衍字 |
| 2 | maritain | punct_run | `,,` | 双逗号，疑衍字 |
| 3 | maritain | punct_run | `..` | 句点重复，疑衍字 |
| 4 | markets | doubled_word | `one one` | 词语重复，疑衍字 |
| 5 | markets | pp_no_space | `pp.3` | pp. 后缺空格 |
| 6 | markets | punct_run | `,,` | 双逗号，疑衍字 |
| 7 | marriage | pp_no_space | `pp.2` | pp. 后缺空格 |
| 8 | marxism-analytical | punct_run | `,,` | 双逗号，疑衍字 |
| 9 | mary-shepherd | punct_run | `..` | 句点重复，疑衍字 |
| 10 | material-constitution | doubled_word | `more more` | 词语重复，疑衍字 |
| 11 | material-constitution | doubled_word | `are are` | 词语重复，疑衍字 |
| 12 | materialism-eliminative | doubled_word | `with with` | 词语重复，疑衍字 |
| 13 | mctaggart | pp_no_space | `pp.3` | pp. 后缺空格 |
| 14 | meaning-holism | pp_no_space | `pp.7` | pp. 后缺空格 |
| 15 | meaning-holism | pp_no_space | `pp.1` | pp. 后缺空格 |
| 16 | meaning-holism | pp_no_space | `pp.2` | pp. 后缺空格 |
| 17 | medicine | doubled_word | `outcome outcome` | 词语重复，疑衍字 |
| 18 | medicine | punct_run | `..` | 句点重复，疑衍字 |
| 19 | medieval-categories | doubled_word | `other other` | 词语重复，疑衍字 |
| 20 | memory | doubled_word | `and and` | 词语重复，疑衍字 |
| 21 | mental-imagery | punct_run | `..` | 句点重复，疑衍字 |
| 22 | metaepistemology | doubled_word | `have have` | 词语重复，疑衍字 |
| 23 | metaphor | doubled_word | `her her` | 词语重复，疑衍字 |
| 24 | mill-moral-political | doubled_word | `can can` | 词语重复，疑衍字 |
| 25 | model-organisms | pp_no_space | `pp.1` | pp. 后缺空格 |
| 26 | money-finance | punct_run | `..` | 句点重复，疑衍字 |
| 27 | monism | punct_run | `..` | 句点重复，疑衍字 |
| 28 | moore-moral | punct_run | `,,` | 双逗号，疑衍字 |
| 29 | moral-cognitivism | doubled_word | `they they` | 词语重复，疑衍字 |
| 30 | moral-cognitivism | punct_run | `..` | 句点重复，疑衍字 |
| 31 | moral-psych-emp | punct_run | `..` | 句点重复，疑衍字 |
| 32 | moral-relativism | doubled_word | `other other` | 词语重复，疑衍字 |
| 33 | moral-relativism | doubled_word | `more more` | 词语重复，疑衍字 |
| 34 | moral-responsibility-empirical | doubled_word | `This this` | 词语重复，疑衍字 |
| 35 | moral-sentimentalism | doubled_word | `something something` | 词语重复，疑衍字 |
| 36 | multiculturalism | pp_no_space | `pp.4` | pp. 后缺空格 |
| 37 | music | word_digit_eq | `to1800` | 词间缺空格：to1800 应为 to 1800 |

## 4 待考（0）

无。

## 5 其他告警（不计入噪声率）

| cls | 条数 |
| ---- | ----: |
| empty_paragraph | 1 |
| heading_skip | 60 |
| orphan_note | 3 |

## 6 hard 项（escalate，3）

| slug | class | msg |
| ---- | ---- | ---- |
| moral-epistemology | anchor_missing | 页内锚点无目标；href=#MorKnoSocEmbEmo |
| moral-epistemology | anchor_missing | 页内锚点无目标；href=#EpiExc |
| moral-epistemology | anchor_missing | 页内锚点无目标；href=#SixCluProAnyPro |
