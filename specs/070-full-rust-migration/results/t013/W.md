# T013 W 组报告

- 会话：pc6-fork-uvwxyz-20261201 ｜ 时间：2026-12-01T12:45:18Z ｜ 来源：raw/W.json
- 范围：W 组 36 件
- 总览：36 件，候选 47，真缺陷 10／误报 37／待考 0；误报率 78.72%

## 按类型

| kind | 候选 |
| ---- | ----: |
| comma_no_space | 13 |
| digit_for_letter | 5 |
| doubled_word | 5 |
| pp_no_space | 1 |
| punct_run | 7 |
| word_digit_eq | 16 |

非 typo 告警（不计入候选率）：标题层级跳档 h2→h4 17

## 逐条

| slug | kind | token | 判定 | 类 | 理由 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| walter-chatton | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| war | word_digit_eq | `spr2016` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| war | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| weakness-will | word_digit_eq | `fall2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| weber | word_digit_eq | `fall2018` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| weighing-reasons | doubled_word | `Atomism Atomism` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| wesley-salmon | word_digit_eq | `win2016` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| wesley-salmon | word_digit_eq | `fall2017` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| wesley-salmon | word_digit_eq | `win2012` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| wesley-salmon | word_digit_eq | `spr2020` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| wesley-salmon | word_digit_eq | `spr2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| wesley-salmon | word_digit_eq | `spr2014` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| wesley-salmon | word_digit_eq | `sum2018` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| weyl | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| weyl | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| weyl | comma_no_space | `b,c` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| weyl | comma_no_space | `c,d` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| weyl | comma_no_space | `b,c` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| weyl | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| weyl | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| weyl | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| wilhelm-humboldt | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| william-champeaux | comma_no_space | `s,i` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| william-david-ross | doubled_word | `Ross Ross` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| william-jevons | comma_no_space | `a,b` | 误报 | C | 数学变量列表，非正文排印缺陷 |
| williams-dc | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| wilson | word_digit_eq | `IIp49s` | 误报 | B | 学术缩写或文献标识（DOI／著作编号），非正文 typo |
| wisdom-analytic | word_digit_eq | `spr2023` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| wittgenstein | word_digit_eq | `McGinn1984` | 真缺陷 | — | 作者—年份引用缺空格：McGinn1984 应为 McGinn 1984 |
| wittgenstein-aesthetics | doubled_word | `one one` | 真缺陷 | — | 重复词：one one-thousandths（正文排印缺陷） |
| wittgenstein-mathematics | doubled_word | `PIC PIC` | 误报 | C | 公式 PIC ∨ ¬PIC 被抽取为相邻 PIC，非重复词 |
| wittgenstein-mathematics | digit_for_letter | `3s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| wittgenstein-mathematics | digit_for_letter | `7s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| wittgenstein-mathematics | digit_for_letter | `7s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| wittgenstein-mathematics | digit_for_letter | `7s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| wittgenstein-mathematics | punct_run | `,,` | 真缺陷 | — | 重复逗号 |
| word-meaning | doubled_word | `Semantics Semantics` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| word-meaning | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| word-meaning | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| word-meaning | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| world-government | word_digit_eq | `fall2006` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| world-government | word_digit_eq | `fall2017` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| world-government | word_digit_eq | `win2018` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| wright | digit_for_letter | `70s` | 误报 | B | 年代／世纪或数字复数缩写，规范用法 |
| wyclif | pp_no_space | `pp.7` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| wyclif | comma_no_space | `e,i` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| wyclif | comma_no_space | `y,u` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
