# T013 G 组报告

- 会话：pc6-t013g-20261201 ｜ 时间：2026-12-01T11:59:40Z ｜ 来源：raw/G.json
- 范围：G 组 49 件
- 总览：49 件，候选 126，真缺陷 21／误报 105／待考 0；误报率 83.33%
- 硬问题：2 条（goedel TeX 花括号不平衡），未计入候选率，需主会话处置

## 按类型

| kind | 候选 |
| ---- | ----: |
| comma_no_space | 10 |
| digit_for_letter | 16 |
| doubled_word | 35 |
| pp_no_space | 6 |
| punct_run | 10 |
| word_digit_eq | 49 |

非 typo 告警（不计入候选率）：heading_skip 20

## 逐条

| slug | kind | token | 判定 | 类 | 理由 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| galen | doubled_word | `their their` | 真缺陷 | — | 重复词：their their（正文/标题多写一词） |
| galen | doubled_word | `Mental Mental` | 真缺陷 | — | 重复词：Mental Mental（正文/标题多写一词） |
| galen | digit_for_letter | `160s` | 误报 | B | 年代／世纪缩写，规范用法 |
| galen | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| galen | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| galileo | word_digit_eq | `win2025` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| galileo | word_digit_eq | `win2023` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| game-ethics | word_digit_eq | `fall2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| game-evolutionary | doubled_word | `can can` | 真缺陷 | — | 重复词：can can（正文/标题多写一词） |
| game-evolutionary | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| game-theory | comma_no_space | `k,s` | 真缺陷 | — | 逗号后缺空格，正文排印缺陷 |
| games-abstraction | word_digit_eq | `fall2013` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| games-abstraction | word_digit_eq | `spr2016` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| games-abstraction | doubled_word | `Compositionality Compositionality` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| games-abstraction | doubled_word | `PCF PCF` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| gametes-donation-sale | word_digit_eq | `supp2` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| gametes-donation-sale | doubled_word | `Committee Committee` | 真缺陷 | — | 重复词：Committee Committee（正文/标题多写一词） |
| gangesa | doubled_word | `more more` | 真缺陷 | — | 重复词：more more（正文/标题多写一词） |
| gauge-theories | doubled_word | `and and` | 误报 | C | 公式布局造成的相邻重复，非正文重复词 |
| gauge-theories | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| gauge-theories | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| gene | word_digit_eq | `sum2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| gene | digit_for_letter | `30s` | 误报 | B | 年代／世纪缩写，规范用法 |
| gene | digit_for_letter | `80s` | 误报 | B | 年代／世纪缩写，规范用法 |
| gene | digit_for_letter | `70s` | 误报 | B | 年代／世纪缩写，规范用法 |
| gene | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| generalized-quantifiers | word_digit_eq | `qlist3` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| generalized-quantifiers | word_digit_eq | `qlist1` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| generalized-quantifiers | word_digit_eq | `qlist2` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| generalized-quantifiers | word_digit_eq | `qlist4` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| generalized-quantifiers | word_digit_eq | `sum2017` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| generalized-quantifiers | doubled_word | `Aristotle Aristotle` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| generalized-quantifiers | doubled_word | `and and` | 误报 | C | 公式布局造成的相邻重复，非正文重复词 |
| generalized-quantifiers | doubled_word | `Pat Pat` | 误报 | C | 表格单元相邻，非正文重复词 |
| generalized-quantifiers | digit_for_letter | `50s` | 误报 | B | 年代／世纪缩写，规范用法 |
| generalized-quantifiers | digit_for_letter | `60s` | 误报 | B | 年代／世纪缩写，规范用法 |
| generalized-quantifiers | digit_for_letter | `60s` | 误报 | B | 年代／世纪缩写，规范用法 |
| generalized-quantifiers | digit_for_letter | `80s` | 误报 | B | 年代／世纪缩写，规范用法 |
| genetic-drift | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| genetics | word_digit_eq | `Cas9` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| genetics | doubled_word | `Genetics Genetics` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| genomics | word_digit_eq | `aad6933` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| genomics | doubled_word | `Metagenomics Metagenomics` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| genomics | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| genotype-phenotype | word_digit_eq | `win2024` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `win2025` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `fall2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `sum2025` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `sum2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `fall2025` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `win2016` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `spr2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `sum2024` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `spr2025` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `fall2024` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `sum2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `fall2018` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `spr2024` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `fall2026` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | word_digit_eq | `spr2017` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| genotype-phenotype | doubled_word | `the the` | 真缺陷 | — | 重复词：the the（正文/标题多写一词） |
| genotype-phenotype | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| genrel-early | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| genrel-early | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| genrel-early | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| geometry-finitism | doubled_word | `Logicians Logicians` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| geometry-finitism | doubled_word | `and and` | 误报 | C | 公式布局造成的相邻重复，非正文重复词 |
| geometry-finitism | digit_for_letter | `40s` | 误报 | B | 年代／世纪缩写，规范用法 |
| geometry-finitism | digit_for_letter | `50s` | 误报 | B | 年代／世纪缩写，规范用法 |
| geometry-finitism | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| geometry-finitism | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| george-eliot | word_digit_eq | `IVp18s` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| george-eliot | word_digit_eq | `Vp23s` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| george-eliot | word_digit_eq | `IIp18` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| george-eliot | word_digit_eq | `win2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| george-eliot | digit_for_letter | `50s` | 误报 | B | 年代／世纪缩写，规范用法 |
| george-eliot | digit_for_letter | `60s` | 误报 | B | 年代／世纪缩写，规范用法 |
| george-eliot | digit_for_letter | `60s` | 误报 | B | 年代／世纪缩写，规范用法 |
| george-eliot | digit_for_letter | `80s` | 误报 | B | 年代／世纪缩写，规范用法 |
| george-eliot | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| global-democracy | word_digit_eq | `sqae105` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| global-democracy | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| god-ultimates | word_digit_eq | `Kung1945` | 真缺陷 | — | 作者—年份引用缺空格：Ho-Shang-Kung1945 应为 Ho-Shang-Kung 1945 |
| god-ultimates | word_digit_eq | `spr2020` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| god-ultimates | word_digit_eq | `sum2019` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| god-ultimates | word_digit_eq | `spr2019` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| god-ultimates | word_digit_eq | `fall2020` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| god-ultimates | doubled_word | `things things` | 误报 | C | 道家术语的刻意重复（生生／物物／生死），非笔误 |
| god-ultimates | doubled_word | `sheng sheng` | 误报 | C | 道家术语的刻意重复（生生／物物／生死），非笔误 |
| god-ultimates | doubled_word | `life life` | 误报 | C | 道家术语的刻意重复（生生／物物／生死），非笔误 |
| god-ultimates | doubled_word | `generating generating` | 误报 | C | 道家术语的刻意重复（生生／物物／生死），非笔误 |
| god-ultimates | doubled_word | `generating generating` | 误报 | C | 道家术语的刻意重复（生生／物物／生死），非笔误 |
| god-ultimates | doubled_word | `life life` | 误报 | C | 道家术语的刻意重复（生生／物物／生死），非笔误 |
| god-ultimates | doubled_word | `death death` | 误报 | C | 道家术语的刻意重复（生生／物物／生死），非笔误 |
| god-ultimates | doubled_word | `life life` | 误报 | C | 道家术语的刻意重复（生生／物物／生死），非笔误 |
| god-ultimates | doubled_word | `Sheng Sheng` | 误报 | C | 篇名／术语 Sheng Sheng（生生），非笔误 |
| godfrey | doubled_word | `Beatitude Beatitude` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| godfrey | doubled_word | `Godfrey Godfrey` | 误报 | C | 书目分节标题 Works by Godfrey ＋正文 Godfrey，非重复词 |
| goedel | word_digit_eq | `fall2003` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| goedel | word_digit_eq | `win2004` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| goedel | word_digit_eq | `fall2005` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| goedel | word_digit_eq | `spr2014` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| goedel | word_digit_eq | `win2005` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| goedel | doubled_word | `the the` | 真缺陷 | — | 重复词：the the（正文/标题多写一词） |
| goedel | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| goedel-incompleteness | doubled_word | `understanding understanding` | 误报 | C | 文章标题 “On understanding understanding”，非笔误 |
| gomez-pereira | punct_run | `..` | 真缺陷 | — | 重复句点（句末／条目末多一个句点） |
| goodman-aesthetics | doubled_word | `Series series` | 误报 | C | 书名 Selected Series ＋类别词 series，非重复词 |
| gorampa | word_digit_eq | `fall2026` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| gramsci | doubled_word | `Intellectuals Intellectuals` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| gramsci | digit_for_letter | `70s` | 误报 | B | 年代／世纪缩写，规范用法 |
| green | word_digit_eq | `iii2` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| green | word_digit_eq | `win2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| green | doubled_word | `Freedom Freedom` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| gregory-rimini | doubled_word | `Predestination Predestination` | 误报 | C | 标题／表格／公式布局造成的相邻重复，非正文重复词 |
| gregory-rimini | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| gregory-rimini | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| grice | doubled_word | `another another` | 真缺陷 | — | 重复词：another another（正文/标题多写一词） |
| grice | digit_for_letter | `70s` | 误报 | B | 年代／世纪缩写，规范用法 |
| grotius | word_digit_eq | `art1` | 误报 | B | 学术缩写或文献标识（作者年份、版本、DOI、图表编号等），非正文 typo |
| grotius | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| grounding | doubled_word | `Grounding Grounding` | 误报 | C | 文章标题 “Well Founding Grounding Grounding”，非笔误 |
| grounds-moral-status | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| grounds-moral-status | pp_no_space | `pp.1` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| grounds-moral-status | pp_no_space | `pp.9` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
| grounds-moral-status | pp_no_space | `pp.3` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |

真缺陷只登记，未改全局勘误表与补丁池；goedel 硬问题交主会话处置。
