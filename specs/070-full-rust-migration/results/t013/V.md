# T013 V 组报告

- 会话：pc6-fork-uvwxyz-20261201 ｜ 时间：2026-12-01T12:45:18Z ｜ 来源：raw/V.json
- 范围：V 组 15 件
- 总览：15 件，候选 62，真缺陷 8／误报 54／待考 0；误报率 87.10%

## 按类型

| kind | 候选 |
| ---- | ----: |
| comma_no_space | 3 |
| digit_for_letter | 5 |
| doubled_word | 15 |
| pp_no_space | 4 |
| punct_run | 19 |
| word_digit_eq | 16 |

非 typo 告警（不计入候选率）：标题层级跳档 h2→h4 9

## 逐条

| slug | kind | token | 判定 | 类 | 理由 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| vagueness | doubled_word | `borderline borderline` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| vagueness | doubled_word | `borderline borderline` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| vagueness | doubled_word | `borderline borderline` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| vagueness | doubled_word | `Vagueness Vagueness` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| vagueness | doubled_word | `into into` | 真缺陷 | — | 重复词：fall into into inconsistency（正文排印缺陷） |
| vagueness | doubled_word | `Resources Resources` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| value-pluralism | doubled_word | `individuals individuals` | 误报 | C | 有意重复（what makes individuals individuals），非 typo |
| value-pluralism | comma_no_space | `s,r` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| value-theory | doubled_word | `For For` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| vasubandhu | doubled_word | `experiences experiences` | 误报 | C | 有意重复（perceives perceptions, experiences experiences），非 typo |
| vegetarianism | word_digit_eq | `sum2024` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| vegetarianism | word_digit_eq | `spr2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| vegetarianism | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vegetarianism | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vegetarianism | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vegetarianism | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vegetarianism | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vico | pp_no_space | `pp.6` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| vico | pp_no_space | `pp.6` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| vico | pp_no_space | `pp.4` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| vico | pp_no_space | `pp.4` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| vico | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vico | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vico | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vico | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vico | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vico | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vico | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vico | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vico | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vico | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vico | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vico | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| vienna-circle | digit_for_letter | `50s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| vienna-circle | digit_for_letter | `60s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| vienna-circle | digit_for_letter | `40s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| vienna-circle | digit_for_letter | `30s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| voltaire | digit_for_letter | `40s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| voltaire | comma_no_space | `r,a` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| voltaire | comma_no_space | `l,t` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| voting | word_digit_eq | `fall2006` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| voting | word_digit_eq | `spr2005` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| voting | word_digit_eq | `win2013` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| voting | word_digit_eq | `fall2011` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| voting | word_digit_eq | `fall2013` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| voting | doubled_word | `Voting Voting` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| voting-methods | word_digit_eq | `win2016` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| voting-methods | word_digit_eq | `fall2008` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| voting-methods | word_digit_eq | `win2014` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| voting-methods | word_digit_eq | `sum2017` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| voting-methods | word_digit_eq | `spr2009` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| voting-methods | word_digit_eq | `win2013` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| voting-methods | word_digit_eq | `fall2009` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| voting-methods | word_digit_eq | `sum2019` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| voting-methods | word_digit_eq | `abstract=2488763` | 误报 | A | SSRN URL 中的摘要编号，非正文文字（rules/11 §5.3 A） |
| voting-methods | doubled_word | `versus versus` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| voting-methods | doubled_word | `versus versus` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| voting-methods | doubled_word | `above above` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| voting-methods | doubled_word | `yes yes` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| voting-methods | doubled_word | `yes yes` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| voting-methods | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| voting-methods | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
