# T013 A 组报告

- 会话：pc6-t013a-20261201 ｜ 时间：2026-12-01T11:11:18Z ｜ 来源：raw/A.json
- 范围：A 组 161 件（含数字开头 18thGerman-preKant）
- 总览：161 件，候选 349，真缺陷 92／误报 257／待考 0；误报率 73.64%

## 按类型

| kind | 候选 |
| ---- | ----: |
| comma_no_space | 33 |
| digit_for_letter | 24 |
| doubled_word | 112 |
| pp_no_space | 34 |
| punct_run | 33 |
| word_digit_eq | 113 |

非 typo 告警（不计入候选率）：heading_skip 78、orphan_note 6

## 逐条

| slug | kind | token | 判定 | 类 | 理由 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| abduction | word_digit_eq | `win2009` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| abduction | doubled_word | `abduction Abduction` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| abilities | doubled_word | `abilities Abilities` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| abilities | comma_no_space | `n,a` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| abner-burgos | comma_no_space | `s,w` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| abortion | word_digit_eq | `sum2024` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| abraham-daud | doubled_word | `Prophecy Prophecy` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| academic-freedom | digit_for_letter | `70s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| academic-freedom | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| academic-freedom | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| action | word_digit_eq | `KpV9` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| action | word_digit_eq | `win2017` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| action | word_digit_eq | `sup2` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| action | word_digit_eq | `spr2020` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| action | word_digit_eq | `sum2019` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| action | word_digit_eq | `win2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| action | word_digit_eq | `sum2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| action | word_digit_eq | `sum2017` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| action | word_digit_eq | `fall2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| action | word_digit_eq | `fall2020` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| action | word_digit_eq | `win2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| action | doubled_word | `Wai Wai` | 误报 | C | 人名，非重复词 |
| action | pp_no_space | `pp.4` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| action | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| action | pp_no_space | `pp.3` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| action | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| action | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| action | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| action | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| action-perception | word_digit_eq | `hV4` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| action-perception | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| action-perception | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| actualism-possibilism-ethics | word_digit_eq | `Utilitarianism1` | 真缺陷 | — | 文献标题末尾多出脚注数字 1，应为 “A Discussion Note on Utilitarianism” |
| actualism-possibilism-ethics | doubled_word | `Possibilism Possibilism` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| actualism-possibilism-ethics | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| actualism-possibilism-ethics | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| adaptationism | word_digit_eq | `fall2008` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| adaptationism | word_digit_eq | `Hsp90` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| adaptationism | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| addams-jane | doubled_word | `Meliorism Meliorism` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| adorno | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| adorno | punct_run | `,,` | 真缺陷 | — | 重复逗号 |
| adorno | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| aesthetic-concept | word_digit_eq | `section1` | 真缺陷 | — | 缺空格：section1.1 应为 section 1.1 |
| aesthetic-concept | word_digit_eq | `Stecker1997c` | 真缺陷 | — | 作者—年份引用缺空格：Stecker1997c 应为 Stecker 1997c |
| aesthetic-concept | word_digit_eq | `nn13` | 真缺陷 | — | 注释缩写缺句点与空格：nn13 应为 nn. 13（同句 nn13, 16） |
| aesthetic-concept | word_digit_eq | `fall2020` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| aesthetic-concept | doubled_word | `are are` | 真缺陷 | — | 重复词：are are（正文多写一词） |
| aesthetic-concept | doubled_word | `value value` | 误报 | C | 并列设问 aesthetic value aesthetic? / aesthetic value value? 属作者修辞 |
| aesthetic-experience | word_digit_eq | `fall2020` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| aesthetic-experience | doubled_word | `Projection Projection` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aesthetic-experience | doubled_word | `Emotion Emotion` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aesthetic-judgment | word_digit_eq | `win2017` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| aesthetic-judgment | punct_run | `,,` | 真缺陷 | — | 重复逗号 |
| aesthetic-testimony | word_digit_eq | `Ch1` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| aesthetic-testimony | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| aesthetics-18th-british | doubled_word | `Shaftesbury Shaftesbury` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aesthetics-18th-british | doubled_word | `Hume Hume` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aesthetics-18th-british | doubled_word | `merely merely` | 真缺陷 | — | 重复词：merely merely（正文多写一词） |
| aesthetics-18th-french | comma_no_space | `n,v` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| aesthetics-18th-german | doubled_word | `Baumgarten Baumgarten` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aesthetics-18th-german | doubled_word | `with with` | 真缺陷 | — | 重复词：with with（正文多写一词） |
| aesthetics-18th-german | comma_no_space | `d,w` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| aesthetics-18th-german | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| aesthetics-19th-romantic | doubled_word | `Bildung Bildung` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aesthetics-cogsci | word_digit_eq | `eabd4648` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| aesthetics-cogsci | word_digit_eq | `sum2020` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| aesthetics-cogsci | word_digit_eq | `win2020` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| aesthetics-cogsci | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| aesthetics-cogsci | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| aesthetics-critical-theory | doubled_word | `Marcuse Marcuse` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aesthetics-of-everyday | doubled_word | `journal Journal` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aesthetics-of-everyday | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| aesthetics-race | word_digit_eq | `kpaf016` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| aesthetics-race | comma_no_space | `y,a` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| aesthetics-race | comma_no_space | `y,i` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| affirmative-action | pp_no_space | `pp.5` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| african-ethics | comma_no_space | `y,v` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| africana | word_digit_eq | `the1970s` | 真缺陷 | — | 缺空格：the1970s 应为 the 1970s |
| africana-contemporary | word_digit_eq | `sum2017` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| agency | digit_for_letter | `60s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| agent-modeling-philscience | word_digit_eq | `Player1` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| agent-modeling-philscience | word_digit_eq | `Player2` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| agent-modeling-philscience | digit_for_letter | `80s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| agent-modeling-philscience | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| agrippa-nettesheim | word_digit_eq | `win2016` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| agrippa-nettesheim | doubled_word | `and and` | 真缺陷 | — | 重复词：and and（正文多写一词） |
| al-baghdadi | doubled_word | `ibn Ibn` | 真缺陷 | — | 重复词：ibn Ibn（正文多写一词） |
| al-baghdadi | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| al-din-al-razi | doubled_word | `hiya hiya` | 误报 | C | 阿拉伯语转写 min ḥaythu hiya hiya，非重复词 |
| al-din-al-razi | doubled_word | `hiya hiya` | 误报 | C | 阿拉伯语转写 min ḥaythu hiya hiya，非重复词 |
| al-farabi | doubled_word | `Metaphysics Metaphysics` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| al-farabi-logic | word_digit_eq | `spr2018` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| al-farabi-logic | word_digit_eq | `spr2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| al-farabi-logic | word_digit_eq | `win2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| al-farabi-logic | word_digit_eq | `sum2020` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| al-farabi-logic | word_digit_eq | `win2017` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| al-farabi-logic | word_digit_eq | `win20228` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| al-farabi-logic | word_digit_eq | `spr2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| al-farabi-logic | word_digit_eq | `fall2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| al-farabi-logic | doubled_word | `not not` | 误报 | C | 逻辑双重否定 not not-P，非重复词 |
| al-farabi-metaphysics | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| al-farabi-metaphysics | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| al-farabi-metaphysics | pp_no_space | `pp.5` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| al-farabi-metaphysics | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| al-khunaji | word_digit_eq | `fall2018` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| al-khunaji | word_digit_eq | `sum2023` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| al-kindi | digit_for_letter | `870s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| al-qudat | word_digit_eq | `fall2023` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| al-qudat | word_digit_eq | `fall2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| alain-locke | doubled_word | `Transvaluation Transvaluation` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| alain-locke | doubled_word | `Relativism Relativism` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| albalag | doubled_word | `the the` | 真缺陷 | — | 重复词：the the（正文多写一词） |
| alberic-paris | word_digit_eq | `fall2023` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| alberic-paris | word_digit_eq | `win2024` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| albert-great | word_digit_eq | `fall2025` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| albert-great | doubled_word | `Logic Logic` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| albert-great | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| albert-great | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| albert-great | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| albert-great | pp_no_space | `pp.7` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| albert-great | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| albert-great | pp_no_space | `pp.3` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| albert-great | pp_no_space | `pp.4` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| alexander | word_digit_eq | `spr2018` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| alexander | word_digit_eq | `spr2012` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| alexander | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| alexander | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| alexander | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| alexander | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| alexander-aphrodisias | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| alexander-humboldt | word_digit_eq | `sp1` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| alexander-humboldt | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| algebra | doubled_word | `Laws Laws` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| algebra | doubled_word | `two two` | 误报 | C | 语法为 the two two-dimensional algebras（两个二维代数），非重复词 |
| algebra | doubled_word | `and and` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| algebra-logic-tradition | digit_for_letter | `0s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| algebra-logic-tradition | digit_for_letter | `1s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| algorithmic-fairness | doubled_word | `data Data` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| alternative-possibilities | doubled_word | `this this` | 真缺陷 | — | 重复词：this this（正文多写一词） |
| alternative-possibilities | pp_no_space | `pp.3` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| alternative-possibilities | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| altruism-biological | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| altruism-empirical | word_digit_eq | `tb00227` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| altruism-empirical | doubled_word | `High High` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| altruism-empirical | doubled_word | `Low Low` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| altruism-empirical | doubled_word | `High High` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| altruism-empirical | doubled_word | `Low Low` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| altruism-empirical | doubled_word | `High High` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| altruism-empirical | doubled_word | `Low Low` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| altruism-empirical | doubled_word | `High High` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| altruism-empirical | doubled_word | `High High` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| alyngton | word_digit_eq | `the13th` | 真缺陷 | — | 缺空格：the13th 应为 the 13th |
| alyngton | doubled_word | `and and` | 真缺陷 | — | 重复词：and and（正文多写一词） |
| ambiguity | doubled_word | `like like` | 真缺陷 | — | 重复词：like like（正文多写一词） |
| ambiguity | doubled_word | `there there` | 真缺陷 | — | 重复词：there there（正文多写一词） |
| ambiguity | doubled_word | `ambiguous ambiguous` | 真缺陷 | — | 重复词：ambiguous ambiguous（正文多写一词） |
| ambiguity | doubled_word | `Ambiguity Ambiguity` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| ambiguity | doubled_word | `Ellipsis Ellipsis` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| ammonius | doubled_word | `happen happen` | 误报 | C | 关系从句后接主句谓语，语法正确，非重复词 |
| ammonius | digit_for_letter | `480s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| analytic-synthetic | word_digit_eq | `fall2013` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| analytic-synthetic | doubled_word | `Frege Frege` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| analytic-synthetic | doubled_word | `are are` | 真缺陷 | — | 重复词：are are（正文多写一词） |
| analytic-synthetic | doubled_word | `about about` | 真缺陷 | — | 重复词：about about（正文多写一词） |
| analytic-synthetic | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| analytic-synthetic | pp_no_space | `pp.2` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| analytic-synthetic | punct_run | `,,` | 真缺陷 | — | 重复逗号 |
| anaphora | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| anaphora | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| anaphora | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| anarchism | word_digit_eq | `sum2017` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| anarchism | doubled_word | `Anarchism Anarchism` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| anarchism | digit_for_letter | `70s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| ancient-political | digit_for_letter | `260s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| ancient-political | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| ancient-political | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| ancient-political | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| animal-communication | word_digit_eq | `spr2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-communication | doubled_word | `Semantics Semantics` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| animal-normativity | word_digit_eq | `spr2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-normativity | word_digit_eq | `win2023` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-normativity | word_digit_eq | `win2024` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-normativity | word_digit_eq | `spr2025` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-normativity | word_digit_eq | `fall2024` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-normativity | word_digit_eq | `eabd1306` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| animal-normativity | word_digit_eq | `sum2025` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-normativity | word_digit_eq | `sum2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-normativity | word_digit_eq | `fall2019` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-normativity | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| animal-social-cognition | word_digit_eq | `spr2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-social-cognition | word_digit_eq | `sum2017` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-social-cognition | word_digit_eq | `fall2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-social-cognition | word_digit_eq | `eabe6514` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| animal-social-cognition | doubled_word | `Imitation Imitation` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| animal-thought | word_digit_eq | `spr2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-thought | word_digit_eq | `sum2024` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animal-thought | doubled_word | `Gorilla gorilla` | 误报 | C | 拉丁学名，非重复词 |
| animal-thought | doubled_word | `Gorilla gorilla` | 误报 | C | 拉丁学名，非重复词 |
| animal-thought | doubled_word | `troglodytes troglodytes` | 误报 | C | 拉丁学名，非重复词 |
| animal-thought | doubled_word | `Pica pica` | 误报 | C | 拉丁学名，非重复词 |
| animalism | word_digit_eq | `fall2013` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| animalism | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| animalism | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| animalism | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| antonio-rosmini | doubled_word | `Ontology Ontology` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| antonio-rosmini | doubled_word | `References References` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| antonio-rosmini | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| antonio-rosmini | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| apriori | doubled_word | `not not` | 误报 | C | 逻辑双重否定 not not-P，非重复词 |
| apriori | doubled_word | `not not` | 误报 | C | 逻辑双重否定 not not-P，非重复词 |
| apriori | doubled_word | `Problem problem` | 误报 | C | 文献标题修辞 “Gettier Problem problem”，非重复词 |
| aquinas | word_digit_eq | `fall2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| aquinas-moral-political | word_digit_eq | `win2003` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| aquinas-moral-political | word_digit_eq | `spr2005` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| aquinas-moral-political | doubled_word | `Conscience Conscience` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aquinas-moral-political | doubled_word | `marriage Marriage` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aquinas-moral-political | doubled_word | `Justice Justice` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aquinas-moral-political | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| aquinas-moral-political | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| arabic-islamic-causation | doubled_word | `Avicenna Avicenna` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| arabic-islamic-essence | doubled_word | `hiya hiya` | 误报 | C | 阿拉伯语转写 min ḥaythu hiya hiya，非重复词 |
| arabic-islamic-essence | doubled_word | `four four` | 真缺陷 | — | 重复词：four four（正文多写一词） |
| arabic-islamic-greek | comma_no_space | `s,t` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| arabic-islamic-greek | punct_run | `,,` | 真缺陷 | — | 重复逗号 |
| arabic-islamic-judaic | word_digit_eq | `sum2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| arabic-islamic-judaic | word_digit_eq | `sum2023` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| arabic-islamic-judaic | word_digit_eq | `sum2007` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| arabic-islamic-judaic | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| arabic-islamic-language | digit_for_letter | `830s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| arabic-islamic-language | digit_for_letter | `850s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| arabic-islamic-language | digit_for_letter | `900s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| arabic-islamic-liar | word_digit_eq | `onT2` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| arabic-islamic-liar | word_digit_eq | `sum2025` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| arabic-islamic-liar | word_digit_eq | `win2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| arabic-islamic-liar | word_digit_eq | `sum2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| arabic-islamic-metaphysics | doubled_word | `the the` | 真缺陷 | — | 重复词：the the（正文多写一词） |
| arabic-islamic-metaphysics | doubled_word | `the The` | 误报 | C | 冠词 the ＋书名 The Science of Divine Things，非重复词 |
| arabic-islamic-mind | doubled_word | `Avicenna Avicenna` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| arabic-islamic-mind | doubled_word | `Averroes Averroes` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| arabic-islamic-natural | word_digit_eq | `imk7amacr` | 真缺陷 | — | HTML 实体残缺：imk7amacr;n 应为 imkān（&amacr; 的 & 被写成 7） |
| arabic-islamic-natural | doubled_word | `existing existing` | 真缺陷 | — | 重复词：existing existing（正文多写一词） |
| arabic-islamic-natural | doubled_word | `motion motion` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| arabic-islamic-phil-math | word_digit_eq | `Ph1` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| arabic-islamic-phil-math | word_digit_eq | `Ph2` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| arcesilaus | word_digit_eq | `fall2008` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| architecture | word_digit_eq | `spr2014` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| architecture | word_digit_eq | `sum2013` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| architecture | doubled_word | `Knowledge Knowledge` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| architecture | doubled_word | `Architecture Architecture` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| argument | word_digit_eq | `books978` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| argument | doubled_word | `Arguments Arguments` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| argument | doubled_word | `Persuasion Persuasion` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aristotelianism-renaissance | word_digit_eq | `spr2024` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| aristotelianism-renaissance | punct_run | `,,` | 真缺陷 | — | 重复逗号 |
| aristotle | doubled_word | `present present` | 真缺陷 | — | 重复词：present present（正文多写一词） |
| aristotle-biology | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| aristotle-categories | word_digit_eq | `la20ff` | 真缺陷 | — | 贝克尔页码 1a20ff 被写作 la20ff（字母 l 代数字 1） |
| aristotle-causality | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| aristotle-commentators | digit_for_letter | `90s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| aristotle-commentators | digit_for_letter | `60s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| aristotle-de-motu | doubled_word | `voluntary voluntary` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aristotle-logic | doubled_word | `Premise Premise` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aristotle-logic | doubled_word | `exists exists` | 误报 | C | 关系从句后接主句谓语，语法正确，非重复词 |
| aristotle-logic | doubled_word | `Substance substance` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aristotle-mathematics | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| aristotle-metaphysics | word_digit_eq | `la20ff` | 真缺陷 | — | 贝克尔页码 1a20ff 被写作 la20ff（字母 l 代数字 1） |
| aristotle-noncontradiction | doubled_word | `Aristotle Aristotle` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aristotle-noncontradiction | doubled_word | `not not` | 误报 | C | 逻辑双重否定 not not-P，非重复词 |
| aristotle-noncontradiction | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| aristotle-politics | pp_no_space | `pp.7` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| aristotle-politics | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| aristotle-rhetoric | doubled_word | `Rhetoric rhetoric` | 真缺陷 | — | 书名 Rhetoric 后缺逗号，形成 Rhetoric rhetoric 相邻 |
| aristotle-rhetoric | doubled_word | `for For` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| aristotle-rhetoric | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| aristotle-text | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| arrows-theorem | doubled_word | `and and` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| arrows-theorem | doubled_word | `ABC ABC` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| arrows-theorem | doubled_word | `BACD BACD` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| arrows-theorem | doubled_word | `BACD BACD` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| art-definition | doubled_word | `Definitions Definitions` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| art-definition | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| artifact | word_digit_eq | `fall2018` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| artifact | word_digit_eq | `win2011` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| artifact | word_digit_eq | `spr2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| artifact | word_digit_eq | `sum2018` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| artifact | doubled_word | `Artifacts Artifacts` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| artificial-intelligence | word_digit_eq | `AIMA2e` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| artificial-intelligence | word_digit_eq | `eq1` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| artificial-intelligence | word_digit_eq | `AIMA3e` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| artificial-intelligence | doubled_word | `and and` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| artificial-intelligence | doubled_word | `and and` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| artificial-intelligence | digit_for_letter | `70s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| artificial-intelligence | digit_for_letter | `80s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| assertion | word_digit_eq | `fall2020` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| assertion | word_digit_eq | `win2020` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| associationist-thought | doubled_word | `Associationism Associationism` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| associationist-thought | pp_no_space | `pp.8` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| associationist-thought | pp_no_space | `pp.3` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| atomism-ancient | word_digit_eq | `win2017` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| atomism-ancient | word_digit_eq | `sum2019` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| atomism-ancient | doubled_word | `Atomism Atomism` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| atonement | word_digit_eq | `fall2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| atonement | doubled_word | `Reconciliation Reconciliation` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| atonement | doubled_word | `Forgiveness Forgiveness` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| atonement | doubled_word | `Atonement Atonement` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| atonement | digit_for_letter | `400s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| atonement | digit_for_letter | `300s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| atonement | digit_for_letter | `400s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| attention | doubled_word | `happen happen` | 误报 | C | 关系从句后接主句谓语，语法正确，非重复词 |
| attention | doubled_word | `many many` | 误报 | C | 引用术语 many many problem（Wu），非重复词 |
| attention | doubled_word | `Fang Fang` | 误报 | C | 人名，非重复词 |
| attention | doubled_word | `Fei Fei` | 误报 | C | 人名，非重复词 |
| august-rehberg | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| augustine | word_digit_eq | `fall2019` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| augustine | doubled_word | `Love Love` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| augustine | doubled_word | `English English` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| augustine | digit_for_letter | `390s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| augustine | digit_for_letter | `390s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| augustine | digit_for_letter | `420s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| augustine | digit_for_letter | `390s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| auriol | word_digit_eq | `spr2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| auriol | word_digit_eq | `win2018` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| austin-jl | word_digit_eq | `fn2` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| austin-jl | word_digit_eq | `sum2010` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| austin-jl | word_digit_eq | `spr2010` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| austin-jl | word_digit_eq | `win2010` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| austin-jl | doubled_word | `Knowing Knowing` | 误报 | C | 文章标题 “Knowing Knowing (that Such and Such)”，非重复 |
| austin-jl | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| austin-jl | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| austin-jl | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| austin-jl | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| austin-jl | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| austin-john | word_digit_eq | `fall2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| authenticity | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| authority | word_digit_eq | `Arneson1993` | 真缺陷 | — | 作者—年份引用缺空格：Arneson1993 应为 Arneson 1993 |
| autonomy-moral | doubled_word | `Liberalism Liberalism` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| autonomy-moral | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| autonomy-moral | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| autonomy-moral | pp_no_space | `pp.3` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| autrecourt | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| axiom-choice | doubled_word | `and and` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| axiom-choice | doubled_word | `DAC DAC` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| ayer | doubled_word | `sources sources` | 真缺陷 | — | 重复词：sources sources（正文多写一词） |
| ayn-rand | digit_for_letter | `50s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| ayn-rand | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| ayn-rand | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| ayn-rand | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| ayn-rand | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |

真缺陷只登记，未改全局勘误表与补丁池；由主会话统一路由。
