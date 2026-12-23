# T013 K 组报告

- 组：070-T013-AZ / K；会话：pc6-t013ijk-20261201；时间：2026-12-01T13:11:43Z
- 来源：`specs/070-full-rust-migration/results/t013/raw/K.json`
- 范围：36 件；typo 候选 61（真缺陷 14／误报 47／待考 0）
- 非 typo 告警：16 条，单列 `hard` 并标 `escalate`，不计入候选率

## 1 按类型

| kind | 候选 | 真缺陷 | 误报 | 待考 |
| ---- | ----: | ----: | ----: | ----: |
| comma_no_space | 9 | 4 | 5 | 0 |
| digit_for_letter | 3 | 0 | 3 | 0 |
| doubled_word | 11 | 2 | 9 | 0 |
| pp_no_space | 1 | 1 | 0 | 0 |
| punct_run | 16 | 7 | 9 | 0 |
| word_digit_eq | 21 | 0 | 21 | 0 |

## 2 非 typo 告警（escalate）

| slug | cls | msg |
| ---- | ---- | ---- |
| kant | heading_skip | 标题层级跳档 h2→h4 |
| kant-development | heading_skip | 标题层级跳档 h2→h4 |
| kant-hume-causality | heading_skip | 标题层级跳档 h2→h4 |
| kant-hume-morality | heading_skip | 标题层级跳档 h2→h4 |
| kant-judgment | heading_skip | 标题层级跳档 h2→h4 |
| kant-mathematics | heading_skip | 标题层级跳档 h2→h4 |
| kant-metaphysics | heading_skip | 标题层级跳档 h2→h4 |
| kant-moral | heading_skip | 标题层级跳档 h2→h4 |
| kant-science | heading_skip | 标题层级跳档 h2→h4 |
| kant-transcendental-idealism | heading_skip | 标题层级跳档 h2→h4 |
| kaspi-joseph | heading_skip | 标题层级跳档 h2→h4 |
| kierkegaard | heading_skip | 标题层级跳档 h2→h4 |
| kilvington | heading_skip | 标题层级跳档 h2→h4 |
| kokugaku-school | heading_skip | 标题层级跳档 h2→h4 |
| korean-buddhism | heading_skip | 标题层级跳档 h2→h4 |
| kumaarila | heading_skip | 标题层级跳档 h2→h4 |

## 3 逐条台账

| slug | kind | token | 判定 | 类 | 理由 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| kant-aesthetics | word_digit_eq | `Feelings1` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| kant-aesthetics | word_digit_eq | `win2018` | false_positive | A | 存档/URL 片段，非正文文字 |
| kant-aesthetics | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| kant-aesthetics | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| kant-aesthetics | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| kant-conceptualism | word_digit_eq | `win2021` | false_positive | A | 存档/URL 片段，非正文文字 |
| kant-conceptualism | word_digit_eq | `Idealismus=International` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| kant-conceptualism | word_digit_eq | `spr2014` | false_positive | A | 存档/URL 片段，非正文文字 |
| kant-conceptualism | word_digit_eq | `spr2019` | false_positive | A | 存档/URL 片段，非正文文字 |
| kant-conceptualism | word_digit_eq | `fall2013` | false_positive | A | 存档/URL 片段，非正文文字 |
| kant-conceptualism | word_digit_eq | `fall2010` | false_positive | A | 存档/URL 片段，非正文文字 |
| kant-conceptualism | word_digit_eq | `spr2016` | false_positive | A | 存档/URL 片段，非正文文字 |
| kant-conceptualism | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| kant-conceptualism | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| kant-conceptualism | punct_run | `;;` | true_defect | — | 连续分号，标点重复 |
| kant-conceptualism | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| kant-conceptualism | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| kant-development | doubled_word | `day day` | true_defect | — | 同词连续重复，判为原文重复 |
| kant-hume-morality | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| kant-judgment | word_digit_eq | `fall2015` | false_positive | A | 存档/URL 片段，非正文文字 |
| kant-judgment | doubled_word | `Frege Frege` | true_defect | — | 同词连续重复，判为原文重复 |
| kant-judgment | comma_no_space | `e,e` | true_defect | — | 逗号后缺空格，格式层缺陷 |
| kant-leibniz | word_digit_eq | `sum2015` | false_positive | A | 存档/URL 片段，非正文文字 |
| kant-leibniz | comma_no_space | `e,i` | true_defect | — | 逗号后缺空格，格式层缺陷 |
| kant-leibniz | comma_no_space | `o,t` | true_defect | — | 逗号后缺空格，格式层缺陷 |
| kant-leibniz | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| kant-metaphysics | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| kant-mind | word_digit_eq | `sum2001` | false_positive | A | 存档/URL 片段，非正文文字 |
| kant-mind | doubled_word | `Understanding Understanding` | false_positive | C | 专名/术语/有意重复，非 typo |
| kant-mind | pp_no_space | `pp.5` | true_defect | — | pp. 后缺空格，格式层缺陷 |
| kant-mind | punct_run | `..` | false_positive | D | 空格分隔的省略号写法，非多余句点 |
| kant-religion | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| kant-religion | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| kant-science | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| kant-transcendental-idealism | word_digit_eq | `Id3` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| kant-transcendental-idealism | doubled_word | `Phenomenalism ⏎⏎ ⏎Phenomenalism` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| kant-transcendental-idealism | doubled_word | `Identity  ⏎    Identity` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| kant-transcendental-idealism | doubled_word | `Identity   ⏎    Identity` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| karl-reinhold | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| karl-reinhold | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| kepler | doubled_word | `Realism  ⏎⏎ ⏎Realism` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| kepler | doubled_word | `and   and` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| kierkegaard | word_digit_eq | `spr2023` | false_positive | A | 存档/URL 片段，非正文文字 |
| kierkegaard | doubled_word | `Faith ⏎⏎ ⏎Faith` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| knowledge-acquaindescrip | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| knowledge-analysis | word_digit_eq | `win2021` | false_positive | A | 存档/URL 片段，非正文文字 |
| knowledge-analysis | word_digit_eq | `sum2021` | false_positive | A | 存档/URL 片段，非正文文字 |
| knowledge-analysis | word_digit_eq | `spr2023` | false_positive | A | 存档/URL 片段，非正文文字 |
| knowledge-analysis | word_digit_eq | `win2023` | false_positive | A | 存档/URL 片段，非正文文字 |
| knowledge-how | word_digit_eq | `spr2021` | false_positive | A | 存档/URL 片段，非正文文字 |
| knowledge-how | comma_no_space | `y,a` | true_defect | — | 逗号后缺空格，格式层缺陷 |
| knowledge-how | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| knowledge-value | doubled_word | `Understanding Understanding` | false_positive | C | 专名/术语/有意重复，非 typo |
| kochen-specker | digit_for_letter | `80s` | false_positive | B | 年代、世纪或数词复数，规范用法 |
| kokugaku-school | word_digit_eq | `fall2018` | false_positive | A | 存档/URL 片段，非正文文字 |
| korean-buddhism | word_digit_eq | `idxno=335` | false_positive | A | 存档/URL 片段，非正文文字 |
| korean-buddhism | doubled_word | `Karma ⏎⏎ ⏎Karma` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| korean-buddhism | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| korean-philosophy | digit_for_letter | `60s` | false_positive | B | 年代、世纪或数词复数，规范用法 |
| korean-philosophy | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| kukai | digit_for_letter | `820s` | false_positive | B | 年代、世纪或数词复数，规范用法 |

## 4 结论

- K 组 36 件全覆盖；候选 61，真缺陷 14，误报 47，待考 0；误报率（误报/已定性）＝77.05%。
- 真缺陷只登记，不改勘误表／补丁池；由主会话按文字层／格式层统一路由。
