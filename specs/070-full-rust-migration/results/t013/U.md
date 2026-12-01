# T013 U 组报告

- 会话：pc6-fork-uvwxyz-20261201 ｜ 时间：2026-12-01T12:45:18Z ｜ 来源：raw/U.json
- 范围：U 组 4 件
- 总览：4 件，候选 10，真缺陷 1／误报 9／待考 0；误报率 90.00%

## 按类型

| kind | 候选 |
| ---- | ----: |
| doubled_word | 2 |
| pp_no_space | 1 |
| punct_run | 2 |
| word_digit_eq | 5 |

非 typo 告警（不计入候选率）：标题层级跳档 h2→h4 1

## 逐条

| slug | kind | token | 判定 | 类 | 理由 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| umar-khayyam | doubled_word | `Khayyam Khayyam` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| umar-khayyam | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| umar-khayyam | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| understanding | word_digit_eq | `axy058` | 误报 | B | 学术缩写或文献标识（DOI／著作编号），非正文 typo |
| understanding | word_digit_eq | `sum2020` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| understanding | doubled_word | `Effect Effect` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| understanding | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| universals-medieval | word_digit_eq | `sum2014` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| universals-medieval | word_digit_eq | `win1999` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| universals-medieval | word_digit_eq | `spr2015` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
