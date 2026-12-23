# T013 I 组报告

- 组：070-T013-AZ / I；会话：pc6-t013ijk-20261201；时间：2026-12-01T12:36:23Z
- 来源：`specs/070-full-rust-migration/results/t013/raw/I.json`
- 范围：76 件；typo 候选 231（真缺陷 38／误报 193／待考 0）
- 非 typo 告警：29 条，单列 `hard` 并标 `escalate`，不计入候选率

## 1 按类型

| kind | 候选 | 真缺陷 | 误报 | 待考 |
| ---- | ----: | ----: | ----: | ----: |
| comma_no_space | 31 | 3 | 28 | 0 |
| digit_for_letter | 7 | 0 | 7 | 0 |
| doubled_word | 87 | 17 | 70 | 0 |
| pp_no_space | 6 | 6 | 0 | 0 |
| punct_run | 21 | 9 | 12 | 0 |
| word_digit_eq | 79 | 3 | 76 | 0 |

## 2 非 typo 告警（escalate）

| slug | cls | msg |
| ---- | ---- | ---- |
| ibn-arabi | heading_skip | 标题层级跳档 h2→h4 |
| ibn-gabirol | heading_skip | 标题层级跳档 h2→h4 |
| ibn-gabirol | orphan_note | 无引用的 note/fn 定义 |
| ibn-sina | heading_skip | 标题层级跳档 h2→h4 |
| ibn-sina-logic | heading_skip | 标题层级跳档 h2→h5 |
| ibn-sina-logic | heading_skip | 标题层级跳档 h2→h4 |
| ibn-sina-natural | heading_skip | 标题层级跳档 h2→h4 |
| ibn-taymiyya | heading_skip | 标题层级跳档 h2→h4 |
| identity-indiscernible | heading_skip | 标题层级跳档 h2→h4 |
| identity-transworld | heading_skip | 标题层级跳档 h2→h4 |
| idiolects | heading_skip | 标题层级跳档 h2→h4 |
| ikhwan-al-safa | heading_skip | 标题层级跳档 h2→h4 |
| imaginative-resistance | heading_skip | 标题层级跳档 h2→h4 |
| immigration | heading_skip | 标题层级跳档 h2→h4 |
| immunology | heading_skip | 标题层级跳档 h2→h4 |
| immutability | heading_skip | 标题层级跳档 h2→h4 |
| implicature | heading_skip | 标题层级跳档 h2→h4 |
| incompatibilism-arguments | heading_skip | 标题层级跳档 h2→h4 |
| independence-large-cardinals | heading_skip | 标题层级跳档 h2→h4 |
| independence-large-cardinals | orphan_note | 无引用的 note/fn 定义 |
| information-biological | heading_skip | 标题层级跳档 h2→h4 |
| information-semantic | heading_skip | 标题层级跳档 h2→h4 |
| innateness-history | heading_skip | 标题层级跳档 h2→h4 |
| insolubles | heading_skip | 标题层级跳档 h2→h4 |
| integrity | heading_skip | 标题层级跳档 h2→h4 |
| intellectual-property | heading_skip | 标题层级跳档 h2→h4 |
| intensional-trans-verbs | heading_skip | 标题层级跳档 h2→h4 |
| intentionality-ancient | heading_skip | 标题层级跳档 h2→h4 |
| introspection | heading_skip | 标题层级跳档 h2→h4 |

## 3 逐条台账

| slug | kind | token | 判定 | 类 | 理由 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| iamblichus | word_digit_eq | `sum2019` | false_positive | A | 存档/URL 片段，非正文文字 |
| ibn-arabi | doubled_word | `Imagination  ⏎⏎ ⏎Imagination` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| ibn-arabi | doubled_word | `Texts ⏎⏎ Texts` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| ibn-arabi | pp_no_space | `pp.1` | true_defect | — | pp. 后缺空格，格式层缺陷 |
| ibn-bajja | word_digit_eq | `taaliq2` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| ibn-bajja | doubled_word | `and and` | true_defect | — | 同词连续重复，判为原文重复 |
| ibn-bajja | doubled_word | `original original` | true_defect | — | 同词连续重复，判为原文重复 |
| ibn-bajja | doubled_word | `Salim Salim` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| ibn-bajja | pp_no_space | `pp.1` | true_defect | — | pp. 后缺空格，格式层缺陷 |
| ibn-ezra | doubled_word | `Temple temple` | true_defect | — | 同词连续重复，判为原文重复 |
| ibn-gabirol | word_digit_eq | `sum2010` | false_positive | A | 存档/URL 片段，非正文文字 |
| ibn-gabirol | word_digit_eq | `fall2005` | false_positive | A | 存档/URL 片段，非正文文字 |
| ibn-kammuna | doubled_word | `adds adds` | true_defect | — | 同词连续重复，判为原文重复 |
| ibn-kammuna | comma_no_space | `s,v` | true_defect | — | 逗号后缺空格，格式层缺陷 |
| ibn-rushd | punct_run | `,,` | true_defect | — | 连续逗号，标点重复 |
| ibn-rushd-natural | word_digit_eq | `Schmieja8` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| ibn-rushd-natural | word_digit_eq | `Schmieja7` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| ibn-rushd-natural | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| ibn-sina | digit_for_letter | `70s` | false_positive | B | 年代、世纪或数词复数，规范用法 |
| ibn-sina | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| ibn-sina-logic | word_digit_eq | `win2013` | false_positive | A | 存档/URL 片段，非正文文字 |
| ibn-sina-logic | doubled_word | `with   ⏎⏎    with` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| ibn-sina-logic | doubled_word | `proposition proposition` | true_defect | — | 同词连续重复，判为原文重复 |
| ibn-sina-logic | doubled_word | `mumkin⏎mumkin` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| ibn-taymiyya | doubled_word | `Mohamed Mohamed` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| ibn-taymiyya | doubled_word | `and and` | true_defect | — | 同词连续重复，判为原文重复 |
| idealism | doubled_word | `Understanding⏎Understanding` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| idealism | pp_no_space | `pp.1` | true_defect | — | pp. 后缺空格，格式层缺陷 |
| idealism | comma_no_space | `d,o` | true_defect | — | 逗号后缺空格，格式层缺陷 |
| idealism | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| idealism | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| identity-ethics | word_digit_eq | `spr2025` | false_positive | A | 存档/URL 片段，非正文文字 |
| identity-indiscernible | word_digit_eq | `spr2023` | false_positive | A | 存档/URL 片段，非正文文字 |
| identity-indiscernible | word_digit_eq | `sum2022` | false_positive | A | 存档/URL 片段，非正文文字 |
| identity-indiscernible | doubled_word | `with   with` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| identity-indiscernible | doubled_word | `two two` | true_defect | — | 同词连续重复，判为原文重复 |
| identity-politics | word_digit_eq | `spr2014` | false_positive | A | 存档/URL 片段，非正文文字 |
| identity-politics | doubled_word | `identity identity` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| identity-politics | doubled_word | `identity identity` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| identity-politics | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| identity-relative | doubled_word | `and   and` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| identity-relative | doubled_word | `and   and` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| identity-relative | doubled_word | `Constitution ⏎⏎ ⏎Constitution` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| identity-relative | doubled_word | `and   and` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| identity-time | doubled_word | `Constitution ⏎⏎ ⏎Constitution` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| identity-time | doubled_word | `and and` | true_defect | — | 同词连续重复，判为原文重复 |
| identity-time | doubled_word | `Simpliciter Simpliciter` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| ideology | word_digit_eq | `fall2022` | false_positive | A | 存档/URL 片段，非正文文字 |
| idiolects | doubled_word | `epithet  ⏎    epithet` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| idiolects | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| ikhwan-al-safa | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| ikhwan-al-safa | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| ikhwan-al-safa | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| illumination | pp_no_space | `pp.6` | true_defect | — | pp. 后缺空格，格式层缺陷 |
| imagination | doubled_word | `Mindreading ⏎⏎ ⏎ Mindreading` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| imagination | doubled_word | `Theory theory` | false_positive | C | 专名/术语/有意重复，非 typo |
| imagination | doubled_word | `theory theory` | false_positive | C | 专名/术语/有意重复，非 typo |
| imaginative-resistance | word_digit_eq | `fall2018` | false_positive | A | 存档/URL 片段，非正文文字 |
| imaginative-resistance | doubled_word | `knock knock` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| immunology | word_digit_eq | `Foxp3` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| immunology | word_digit_eq | `eadr8536` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| immunology | word_digit_eq | `aag0479` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| impartiality | word_digit_eq | `of33` | true_defect | — | 脚注号误粘：forms of33 应为 forms of 33 |
| impartiality | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| implicature | word_digit_eq | `win2014` | false_positive | A | 存档/URL 片段，非正文文字 |
| implicature | word_digit_eq | `phc3` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| implicature | word_digit_eq | `fall2021` | false_positive | A | 存档/URL 片段，非正文文字 |
| implicature | word_digit_eq | `jphil2017114726` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| implicature | word_digit_eq | `sum2019` | false_positive | A | 存档/URL 片段，非正文文字 |
| implicature | word_digit_eq | `pqac043` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| implicature | word_digit_eq | `philtopics201745216` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| implicature | word_digit_eq | `anac037` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| implicature-optimality-games | doubled_word | `and   and` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| implicit-bias | word_digit_eq | `spr2013` | false_positive | A | 存档/URL 片段，非正文文字 |
| implicit-bias | word_digit_eq | `sup1` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| implicit-bias | word_digit_eq | `win2010` | false_positive | A | 存档/URL 片段，非正文文字 |
| implicit-bias | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| implicit-bias | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| implicit-bias | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| implicit-bias | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| impossible-worlds | doubled_word | `are are` | true_defect | — | 同词连续重复，判为原文重复 |
| impossible-worlds | doubled_word | `Compositionality  ⏎⏎ ⏎ Compositionality` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| impossible-worlds | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| impossible-worlds | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| impossible-worlds | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| impossible-worlds | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| impossible-worlds | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| imprecise-probabilities | word_digit_eq | `isipta15` | false_positive | A | 存档/URL 片段，非正文文字 |
| imprecise-probabilities | word_digit_eq | `fall2014` | false_positive | A | 存档/URL 片段，非正文文字 |
| imprecise-probabilities | word_digit_eq | `win2012` | false_positive | A | 存档/URL 片段，非正文文字 |
| imprecise-probabilities | word_digit_eq | `spr2014` | false_positive | A | 存档/URL 片段，非正文文字 |
| imprecise-probabilities | word_digit_eq | `win2011` | false_positive | A | 存档/URL 片段，非正文文字 |
| imprecise-probabilities | word_digit_eq | `win2013` | false_positive | A | 存档/URL 片段，非正文文字 |
| imprecise-probabilities | word_digit_eq | `fall2013` | false_positive | A | 存档/URL 片段，非正文文字 |
| imprecise-probabilities | doubled_word | `and   and` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| imprecise-probabilities | doubled_word | `evidence  ⏎⏎ Evidence` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| imprecise-probabilities | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| incommensurability | word_digit_eq | `Einstein1949b` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| incompatibilism-arguments | word_digit_eq | `phc3` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| incompatibilism-arguments | word_digit_eq | `anx052` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| incompatibilism-arguments | word_digit_eq | `spr2016` | false_positive | A | 存档/URL 片段，非正文文字 |
| incompatibilism-arguments | word_digit_eq | `fzaa105` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| incompatibilism-arguments | word_digit_eq | `win2016` | false_positive | A | 存档/URL 片段，非正文文字 |
| incompatibilism-arguments | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| incompatibilism-arguments | punct_run | `,,` | true_defect | — | 连续逗号，标点重复 |
| induction-problem | word_digit_eq | `fall2016` | false_positive | A | 存档/URL 片段，非正文文字 |
| induction-problem | word_digit_eq | `win2013` | false_positive | A | 存档/URL 片段，非正文文字 |
| induction-problem | word_digit_eq | `win2012` | false_positive | A | 存档/URL 片段，非正文文字 |
| induction-problem | word_digit_eq | `spr2017` | false_positive | A | 存档/URL 片段，非正文文字 |
| induction-problem | word_digit_eq | `spr2018` | false_positive | A | 存档/URL 片段，非正文文字 |
| induction-problem | doubled_word | `section⏎  section` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| induction-problem | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| induction-problem | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| induction-problem | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| infinite-regress | word_digit_eq | `spr2017` | false_positive | A | 存档/URL 片段，非正文文字 |
| infinite-regress | doubled_word | `past past` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `future future` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `past past` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `future future` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `future future` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `past past` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `past past` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `future future` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `past past` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `future future` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `past past` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `future future` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `past past` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `future future` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinite-regress | doubled_word | `Grounding Grounding` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| infinity | word_digit_eq | `fall2019` | false_positive | A | 存档/URL 片段，非正文文字 |
| infinity | word_digit_eq | `win2016` | false_positive | A | 存档/URL 片段，非正文文字 |
| infinity | doubled_word | `Probability ⏎⏎ ⏎Probability` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| infinity | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| infinity | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| information | doubled_word | `Addition  Addition` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| information | doubled_word | `for for` | true_defect | — | 同词连续重复，判为原文重复 |
| information | doubled_word | `Yes ⏎   Yes` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| information | doubled_word | `Yes ⏎   Yes` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| information | doubled_word | `Yes ⏎   Yes` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| information | doubled_word | `Yes ⏎   Yes` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| information | doubled_word | `Yes ⏎   Yes` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| information | doubled_word | `Yes ⏎   Yes` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| information | doubled_word | `Yes ⏎   Yes` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| information | doubled_word | `Yes ⏎   Yes` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| information | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| information | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| information | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| information | comma_no_space | `c,d` | false_positive | B | 古典文献定位（191c,d），非缺空格 |
| information | comma_no_space | `c,d` | false_positive | B | 古典文献定位（191c,d），非缺空格 |
| information | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| information | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| information | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| information-biological | word_digit_eq | `sum2021` | false_positive | A | 存档/URL 片段，非正文文字 |
| information-biological | word_digit_eq | `fall2023` | false_positive | A | 存档/URL 片段，非正文文字 |
| information-biological | word_digit_eq | `sum2024` | false_positive | A | 存档/URL 片段，非正文文字 |
| information-biological | digit_for_letter | `60s` | false_positive | B | 年代、世纪或数词复数，规范用法 |
| information-biological | digit_for_letter | `70s` | false_positive | B | 年代、世纪或数词复数，规范用法 |
| information-biological | digit_for_letter | `80s` | false_positive | B | 年代、世纪或数词复数，规范用法 |
| informed-consent | word_digit_eq | `Sl6` | true_defect | — | 页码 Sl6 疑为 S16 的 OCR 误识 |
| informed-consent | comma_no_space | `s,w` | true_defect | — | 逗号后缺空格，格式层缺陷 |
| inheritance-systems | word_digit_eq | `lsad034` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| inheritance-systems | doubled_word | `the the` | true_defect | — | 同词连续重复，判为原文重复 |
| inheritance-systems | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| innate-acquired | digit_for_letter | `50s` | false_positive | B | 年代、世纪或数词复数，规范用法 |
| innateness-cognition | word_digit_eq | `sum2026` | false_positive | A | 存档/URL 片段，非正文文字 |
| innateness-cognition | doubled_word | `theory theory` | false_positive | C | 专名/术语/有意重复，非 typo |
| innateness-cognition | doubled_word | `theory theory` | false_positive | C | 专名/术语/有意重复，非 typo |
| innateness-cognition | doubled_word | `theory theory` | false_positive | C | 专名/术语/有意重复，非 typo |
| innateness-cognition | doubled_word | `theory⏎theory` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| innateness-cognition | doubled_word | `Theory Theory` | false_positive | C | 专名/术语/有意重复，非 typo |
| innateness-cognition | doubled_word | `Theory Theory` | false_positive | C | 专名/术语/有意重复，非 typo |
| innateness-language | word_digit_eq | `sum2024` | false_positive | A | 存档/URL 片段，非正文文字 |
| innateness-language | word_digit_eq | `spr2023` | false_positive | A | 存档/URL 片段，非正文文字 |
| innateness-language | word_digit_eq | `fall2025` | false_positive | A | 存档/URL 片段，非正文文字 |
| innateness-language | word_digit_eq | `sum2006` | false_positive | A | 存档/URL 片段，非正文文字 |
| innateness-language | doubled_word | `Morphology ⏎⏎ ⏎Morphology` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| innateness-language | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| inner-speech | word_digit_eq | `Phenomenology1` | true_defect | — | 标题末尾 1 为脚注号误粘 |
| inner-speech | word_digit_eq | `win2019` | false_positive | A | 存档/URL 片段，非正文文字 |
| inner-speech | word_digit_eq | `fall2021` | false_positive | A | 存档/URL 片段，非正文文字 |
| inner-speech | punct_run | `,,` | true_defect | — | 连续逗号，标点重复 |
| inquiry | word_digit_eq | `xap0000571` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| inquiry | word_digit_eq | `jphil202510213` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| inquiry | word_digit_eq | `fall2024` | false_positive | A | 存档/URL 片段，非正文文字 |
| inquiry | doubled_word | `Inquiry ⏎⏎ ⏎Inquiry` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| inquiry | doubled_word | `question question` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| inquiry | punct_run | `,,` | true_defect | — | 连续逗号，标点重复 |
| insolubles | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| insolubles | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| insolubles | punct_run | `..` | false_positive | D | 省略号的一部分，非多余句点 |
| integrity | word_digit_eq | `win2011` | false_positive | A | 存档/URL 片段，非正文文字 |
| intellectual-property | doubled_word | `Locke ⏎⏎ ⏎Locke` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| intensional-trans-verbs | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| intensional-trans-verbs | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| intention | doubled_word | `and and` | true_defect | — | 同词连续重复，判为原文重复 |
| intentionality | doubled_word | `consciousness consciousness` | true_defect | — | 同词连续重复，判为原文重复 |
| intentionality | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| intentionality | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| international-justice | doubled_word | `Lea Lea` | false_positive | C | 专名、术语或标题有意重复，非 typo |
| international-justice | comma_no_space | `a,b` | false_positive | B | 作者—年份后缀（1964a,b），非缺空格 |
| international-law | word_digit_eq | `win2012` | false_positive | A | 存档/URL 片段，非正文文字 |
| international-law | word_digit_eq | `spr2020` | false_positive | A | 存档/URL 片段，非正文文字 |
| international-law | word_digit_eq | `sum2019` | false_positive | A | 存档/URL 片段，非正文文字 |
| international-law | word_digit_eq | `fall2016` | false_positive | A | 存档/URL 片段，非正文文字 |
| international-law | word_digit_eq | `sum2021` | false_positive | A | 存档/URL 片段，非正文文字 |
| international-law | doubled_word | `General General` | true_defect | — | 同词连续重复，判为原文重复 |
| international-law | pp_no_space | `pp.9` | true_defect | — | pp. 后缺空格，格式层缺陷 |
| international-law | punct_run | `..` | true_defect | — | 多余句点（双句号） |
| intrinsic-extrinsic | doubled_word | `has   has` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| intrinsic-extrinsic | doubled_word | `has   has` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| introspection | doubled_word | `theory⏎theory` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| introspection | doubled_word | `Theory Theory` | false_positive | C | 专名/术语/有意重复，非 typo |
| introspection | doubled_word | `accounts accounts` | true_defect | — | 同词连续重复，判为原文重复 |
| introspection | doubled_word | `failures failures` | true_defect | — | 同词连续重复，判为原文重复 |
| introspection | doubled_word | `Brown Brown` | true_defect | — | 同词连续重复，判为原文重复 |
| intuition | doubled_word | `many⏎many` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| intuitionism-ethics | word_digit_eq | `sum2026` | false_positive | A | 存档/URL 片段，非正文文字 |
| intuitionistic-logic-development | word_digit_eq | `GlivAxiom8` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| intuitionistic-logic-development | word_digit_eq | `HeytingAxiom10` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| intuitionistic-logic-development | word_digit_eq | `HeytingAxiom5` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| intuitionistic-logic-development | word_digit_eq | `exu049` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| intuitionistic-logic-development | word_digit_eq | `win2007` | false_positive | A | 存档/URL 片段，非正文文字 |
| intuitionistic-logic-development | word_digit_eq | `spr2007` | false_positive | A | 存档/URL 片段，非正文文字 |
| israeli | pp_no_space | `pp.1` | true_defect | — | pp. 后缺空格，格式层缺陷 |
| it-moral-values | word_digit_eq | `syn1` | false_positive | B | 文献标识、编号或专名，非正文 typo |
| it-moral-values | doubled_word | `Information  ⏎⏎ ⏎Information` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| it-moral-values | digit_for_letter | `60s` | false_positive | B | 年代、世纪或数词复数，规范用法 |
| it-privacy | doubled_word | `Government  ⏎⏎ ⏎Government` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| it-privacy | doubled_word | `Cryptography  ⏎⏎ ⏎Cryptography` | false_positive | C | 标题接正文或数学变量占位，按 C 类误报 |
| it-privacy | digit_for_letter | `70s` | false_positive | B | 年代、世纪或数词复数，规范用法 |

## 4 结论

- I 组 76 件全覆盖；候选 231，真缺陷 38，误报 193，待考 0；误报率（误报/已定性）＝83.55%。
- 真缺陷只登记，不改勘误表／补丁池；由主会话按文字层／格式层统一路由。
