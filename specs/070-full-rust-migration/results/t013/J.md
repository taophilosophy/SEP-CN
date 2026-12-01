# T013 J 组报告

- 组：070-T013-AZ / J；会话：pc6-t013ijk-20261201；时间：2026-12-01T12:57:29Z
- 来源：`specs/070-full-rust-migration/results/t013/raw/J.json`
- 范围：38 件；typo 候选 71（真缺陷 11／误报 60／待考 0）
- 非 typo 告警：19 条，单列 `hard` 并标 `escalate`，不计入候选率

## 1 按类型

| kind | 候选 | 真缺陷 | 误报 | 待考 |
| ---- | ----: | ----: | ----: | ----: |
| comma_no_space | 4 | 2 | 2 | 0 |
| doubled_word | 30 | 2 | 28 | 0 |
| pp_no_space | 4 | 4 | 0 | 0 |
| punct_run | 10 | 3 | 7 | 0 |
| word_digit_eq | 23 | 0 | 23 | 0 |

## 2 非 typo 告警（escalate）

| slug | cls | msg |
| ---- | ---- | ---- |
| jaina-philosophy | heading_skip | 标题层级跳档 h2→h4 |
| james | heading_skip | 标题层级跳档 h2→h4 |
| james-viterbo | heading_skip | 标题层级跳档 h2→h4 |
| james-ward | heading_skip | 标题层级跳档 h2→h4 |
| japanese-philosophy | heading_skip | 标题层级跳档 h2→h4 |
| japanese-pure-land | heading_skip | 标题层级跳档 h2→h4 |
| japanese-zen | heading_skip | 标题层级跳档 h2→h4 |
| jayaraasi | heading_skip | 标题层级跳档 h2→h4 |
| joane-petrizi | heading_skip | 标题层级跳档 h2→h4 |
| johann-sturm | heading_skip | 标题层级跳档 h2→h4 |
| john-salisbury | heading_skip | 标题层级跳档 h2→h4 |
| jury-theorems | heading_skip | 标题层级跳档 h2→h4 |
| justep-foundational | heading_skip | 标题层级跳档 h2→h4 |
| justice | heading_skip | 标题层级跳档 h2→h4 |
| justice-climate | heading_skip | 标题层级跳档 h2→h4 |
| justice-distributive | heading_skip | 标题层级跳档 h2→h4 |
| justice-global | heading_skip | 标题层级跳档 h2→h4 |
| justice-healthcareaccess | heading_skip | 标题层级跳档 h2→h4 |
| justus-lipsius | heading_skip | 标题层级跳档 h2→h4 |

## 3 逐条台账

| slug | kind | token | 判定 | 类 | 理由 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| james | word_digit_eq | `spr2017` | false_positive | A | 存档/URL 片段，非正文文字 |
| james | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| james-viterbo | pp_no_space | `pp.1` | true_defect | — | pp. 后缺空格，格式层缺陷 |
| james-viterbo | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| japanese-philosophy | doubled_word | `Allocation ⏎⏎ ⏎Allocation` | false_positive | C | 相邻期刊名（Comparative and Continental Philosophy / Philosophy East and West），非重复 |
| japanese-philosophy | doubled_word | `Relegation ⏎⏎ ⏎Relegation` | false_positive | C | 相邻期刊名（Comparative and Continental Philosophy / Philosophy East and West），非重复 |
| japanese-philosophy | doubled_word | `Hybridization ⏎⏎ ⏎Hybridization` | false_positive | C | 相邻期刊名（Comparative and Continental Philosophy / Philosophy East and West），非重复 |
| japanese-philosophy | doubled_word | `Confucianism ⏎⏎ ⏎Confucianism` | false_positive | C | 相邻期刊名（Comparative and Continental Philosophy / Philosophy East and West），非重复 |
| japanese-philosophy | doubled_word | `Philosophy Philosophy` | false_positive | C | 相邻期刊名（Comparative and Continental Philosophy / Philosophy East and West），非重复 |
| japanese-zen | pp_no_space | `pp.4` | true_defect | — | pp. 后缺空格，格式层缺陷 |
| jayaraasi | doubled_word | `and and` | true_defect | — | 同词连续重复，判为原文重复 |
| jefferson | word_digit_eq | `win2012` | false_positive | A | 存档/URL 片段，非正文文字 |
| johann-herbart | doubled_word | `will⏎will` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| john-norris | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| jury-theorems | word_digit_eq | `spr2020` | false_positive | A | 存档/URL 片段，非正文文字 |
| jury-theorems | word_digit_eq | `win2013` | false_positive | A | 存档/URL 片段，非正文文字 |
| jury-theorems | word_digit_eq | `win2016` | false_positive | A | 存档/URL 片段，非正文文字 |
| justep-intext | word_digit_eq | `sup1` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| justep-intext | word_digit_eq | `fall2025` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice | doubled_word | `Justice ⏎⏎ ⏎Justice` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice | doubled_word | `Gauthier ⏎⏎ ⏎Gauthier` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice | doubled_word | `Scanlon ⏎⏎ ⏎Scanlon` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-bad-luck | word_digit_eq | `win2019` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-bad-luck | doubled_word | `Luck ⏎⏎ ⏎Luck` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-bad-luck | doubled_word | `Low ⏎   Low` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-bad-luck | doubled_word | `High ⏎   High` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-bad-luck | doubled_word | `Low ⏎   Low` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-bad-luck | doubled_word | `High ⏎   High` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-bad-luck | doubled_word | `High ⏎   High` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-bad-luck | doubled_word | `Low ⏎   Low` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-bad-luck | doubled_word | `High ⏎   High` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-bad-luck | doubled_word | `Low ⏎   Low` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-bad-luck | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| justice-bad-luck | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| justice-distributive | pp_no_space | `pp.1` | true_defect | — | pp. 后缺空格，格式层缺陷 |
| justice-distributive | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| justice-distributive | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| justice-distributive | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| justice-distributive | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| justice-global | word_digit_eq | `win2013` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-global | word_digit_eq | `fall2013` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-global | word_digit_eq | `fall2012` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-global | word_digit_eq | `sum2021` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-global | word_digit_eq | `sum2010` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-global | word_digit_eq | `spr2014` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-global | word_digit_eq | `fall2008` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-global | word_digit_eq | `spr2018` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-global | word_digit_eq | `sum2018` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-healthcareaccess | doubled_word | `any any` | true_defect | — | 同词连续重复，判为原文重复 |
| justice-inequality-health | word_digit_eq | `eaay0214` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| justice-intergenerational | word_digit_eq | `mqaf023` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| justice-intergenerational | pp_no_space | `pp.1` | true_defect | — | pp. 后缺空格，格式层缺陷 |
| justice-moral-psych | word_digit_eq | `fall2014` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-retributive | word_digit_eq | `sum2013` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-retributive | word_digit_eq | `spr2024` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-retributive | doubled_word | `Retributivism ⏎⏎ ⏎Retributivism` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-retributive | doubled_word | `Desert ⏎⏎ ⏎Desert` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-retributive | doubled_word | `Proportionality ⏎⏎ ⏎Proportionality` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-transitional | doubled_word | `Lustration  ⏎⏎ Lustration` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justice-transitional | comma_no_space | `n,t` | true_defect | — | 逗号后缺空格，格式层缺陷 |
| justice-virtue | word_digit_eq | `fall2023` | false_positive | A | 存档/URL 片段，非正文文字 |
| justice-virtue | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| justice-virtue | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| justice-virtue | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| justification-public | doubled_word | `Shareability ⏎⏎ ⏎Shareability` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justification-public | doubled_word | `Discursive ⏎⏎ ⏎Discursive` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justification-public | doubled_word | `Universalizing ⏎⏎ ⏎Universalizing` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justification-public | doubled_word | `Bargaining ⏎⏎ ⏎Bargaining` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justification-public | doubled_word | `Evolutionary ⏎⏎ ⏎Evolutionary` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justification-public | doubled_word | `Stability  ⏎⏎ ⏎Stability` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| justus-lipsius | comma_no_space | `n,h` | true_defect | — | 逗号后缺空格，格式层缺陷 |

## 4 结论

- J 组 38 件全覆盖；候选 71，真缺陷 11，误报 60，待考 0；误报率（误报/已定性）＝84.51%。
- 真缺陷只登记，不改勘误表／补丁池；由主会话按文字层／格式层统一路由。
