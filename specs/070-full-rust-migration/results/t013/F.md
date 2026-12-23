# T013 F 组报告

- 组：070-T013-AZ / F（96 件）
- 会话：pc6-fork-t013f-20261201 ｜ 生成：2026-12-01T12:12:55Z
- 来源：`specs/070-full-rust-migration/results/t013/raw/F.json`
- 口径：只统计 `cls=typo_candidate`；`heading_skip` 单列，不计入误报率

## 总览

| 项 | 数量 |
| ---- | ----: |
| 件数 | 96 |
| typo 候选 | 206 |
| 真缺陷 | 33 |
| 误报 | 173 |
| 待考 | 0 |

按 kind：

| kind | 数量 |
| ---- | ----: |
| comma_no_space | 23 |
| digit_for_letter | 15 |
| doubled_word | 71 |
| pp_no_space | 5 |
| punct_run | 30 |
| word_digit_eq | 62 |

## 真缺陷（33）

| slug | kind | token | 理由 | 证据 |
| ---- | ---- | ---- | ---- | ---- |
| facts | doubled_word | `been been` | 重复动词 been | `html/facts/index.html` |
| fechner | doubled_word | `can can` | 重复情态词 can | `html/fechner/index.html` |
| fechner | doubled_word | `are are` | 重复系动词 are | `html/fechner/index.html` |
| feigl | word_digit_eq | `July1927` | 日期或作者-年份引用缺空格 | `html/feigl/index.html` |
| feigl | word_digit_eq | `Feigl1981` | 日期或作者-年份引用缺空格 | `html/feigl/index.html` |
| feigl | pp_no_space | `pp.1` | pp. 与页码之间缺空格（格式层） | `html/feigl/index.html` |
| femapproach-continental | punct_run | `..` | 缩写句点、页码范围或省略号后多一个句点 | `html/femapproach-continental/index.html` |
| feminism-disability | punct_run | `..` | 缩写句点、页码范围或省略号后多一个句点 | `html/feminism-disability/index.html` |
| feminism-femhist | doubled_word | `the The` | The New Narratives 前多一个 the | `html/feminism-femhist/index.html` |
| feminism-liberal | punct_run | `,,` | 引用或姓名后多一个逗号 | `html/feminism-liberal/index.html` |
| feminism-metaphysics | word_digit_eq | `Beauvoir1949` | 日期或作者-年份引用缺空格 | `html/feminism-metaphysics/index.html` |
| feminism-metaphysics | doubled_word | `social social` | 重复形容词 social | `html/feminism-metaphysics/index.html` |
| feminism-metaphysics | doubled_word | `other other` | 重复形容词 other | `html/feminism-metaphysics/index.html` |
| feminism-metaphysics | pp_no_space | `pp.5` | pp. 与页码之间缺空格（格式层） | `html/feminism-metaphysics/index.html` |
| feminist-power | punct_run | `..` | 缩写句点、页码范围或省略号后多一个句点 | `html/feminist-power/index.html` |
| feminist-power | punct_run | `..` | 缩写句点、页码范围或省略号后多一个句点 | `html/feminist-power/index.html` |
| feminist-religion | punct_run | `,,` | 引用或姓名后多一个逗号 | `html/feminist-religion/index.html` |
| feyerabend | pp_no_space | `pp.4` | pp. 与页码之间缺空格（格式层） | `html/feyerabend/index.html` |
| ficino | pp_no_space | `pp.3` | pp. 与页码之间缺空格（格式层） | `html/ficino/index.html` |
| fiction-emotion-response | word_digit_eq | `April2021` | 日期或作者-年份引用缺空格 | `html/fiction-emotion-response/index.html` |
| fictionalism-modal | doubled_word | `can can` | 重复情态词 can | `html/fictionalism-modal/index.html` |
| fine-tuning | doubled_word | `about about` | 重复副词 about | `html/fine-tuning/index.html` |
| fine-tuning | doubled_word | `and and` | 重复连词 and | `html/fine-tuning/index.html` |
| fine-tuning | pp_no_space | `pp.2` | pp. 与页码之间缺空格（格式层） | `html/fine-tuning/index.html` |
| fitch-paradox | comma_no_space | `i,c` | 逗号后缺空格 | `html/fitch-paradox/index.html` |
| forgiveness | punct_run | `,,` | 引用或姓名后多一个逗号 | `html/forgiveness/index.html` |
| formal-belief | doubled_word | `Section Section` | 重复 Section | `html/formal-belief/index.html` |
| formalism-mathematics | comma_no_space | `d,p` | 逗号后缺空格 | `html/formalism-mathematics/index.html` |
| francisco-sanches | punct_run | `,,` | 引用或姓名后多一个逗号 | `html/francisco-sanches/index.html` |
| frege-theorem | doubled_word | `and and` | 重复连词 and | `html/frege-theorem/index.html` |
| friedrich-jacobi | punct_run | `,,` | 引用或姓名后多一个逗号 | `html/friedrich-jacobi/index.html` |
| functionalism | comma_no_space | `s,r` | 逗号后缺空格 | `html/functionalism/index.html` |
| future-contingents | doubled_word | `earlier earlier` | 重复副词 earlier | `html/future-contingents/index.html` |

## 逐条定性（206）

| # | slug | kind | token | 判定 | 类 | 理由 |
| ----: | ---- | ---- | ---- | ---- | ---- | ---- |
| 1 | facts | word_digit_eq | `Co1` | false_positive | B | 编号标签、脚注号、增刊或版本缩写，规范用法 |
| 2 | facts | word_digit_eq | `Co3` | false_positive | B | 编号标签、脚注号、增刊或版本缩写，规范用法 |
| 3 | facts | word_digit_eq | `Co4` | false_positive | B | 编号标签、脚注号、增刊或版本缩写，规范用法 |
| 4 | facts | doubled_word | `been been` | true_defect | — | 重复动词 been |
| 5 | facts | doubled_word | `and and` | false_positive | C | 公式变量或示例在文本抽取后相邻，非重复词 |
| 6 | facts | doubled_word | `and and` | false_positive | C | 公式变量或示例在文本抽取后相邻，非重复词 |
| 7 | facts | doubled_word | `Grounding Grounding` | false_positive | C | 术语或标题中的有意重复 |
| 8 | facts | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 9 | faith | doubled_word | `faith faith` | false_positive | C | 强调标记抽离后相邻，非重复词 |
| 10 | faith | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 11 | faith | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 12 | fallacies | doubled_word | `Biases Biases` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 13 | fechner | doubled_word | `can can` | true_defect | — | 重复情态词 can |
| 14 | fechner | doubled_word | `are are` | true_defect | — | 重复系动词 are |
| 15 | fechner | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 16 | feigl | word_digit_eq | `July1927` | true_defect | — | 日期或作者-年份引用缺空格 |
| 17 | feigl | word_digit_eq | `Feigl1981` | true_defect | — | 日期或作者-年份引用缺空格 |
| 18 | feigl | pp_no_space | `pp.1` | true_defect | — | pp. 与页码之间缺空格（格式层） |
| 19 | femapproach-analy-cont | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 20 | femapproach-analytic | word_digit_eq | `spr2020` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 21 | femapproach-analytic | word_digit_eq | `fall2018` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 22 | femapproach-continental | word_digit_eq | `win2018` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 23 | femapproach-continental | word_digit_eq | `fall2018` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 24 | femapproach-continental | word_digit_eq | `fall2019` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 25 | femapproach-continental | word_digit_eq | `sum2011` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 26 | femapproach-continental | word_digit_eq | `fall2020` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 27 | femapproach-continental | digit_for_letter | `90s` | false_positive | B | 年代或数量等规范数字用法 |
| 28 | femapproach-continental | punct_run | `..` | true_defect | — | 缩写句点、页码范围或省略号后多一个句点 |
| 29 | femapproach-pragmatism | digit_for_letter | `30s` | false_positive | B | 年代或数量等规范数字用法 |
| 30 | feminism-aesthetics | digit_for_letter | `80s` | false_positive | B | 年代或数量等规范数字用法 |
| 31 | feminism-aesthetics | digit_for_letter | `80s` | false_positive | B | 年代或数量等规范数字用法 |
| 32 | feminism-argumentation | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 33 | feminism-autonomy | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 34 | feminism-autonomy | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 35 | feminism-class | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 36 | feminism-class | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 37 | feminism-disability | doubled_word | `Disability Disability` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 38 | feminism-disability | doubled_word | `Bioethics Bioethics` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 39 | feminism-disability | punct_run | `..` | true_defect | — | 缩写句点、页码范围或省略号后多一个句点 |
| 40 | feminism-ethics | word_digit_eq | `spr2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 41 | feminism-ethics | word_digit_eq | `sum2018` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 42 | feminism-ethics | word_digit_eq | `spr2018` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 43 | feminism-ethics | word_digit_eq | `spr2017` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 44 | feminism-ethics | word_digit_eq | `sum2015` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 45 | feminism-ethics | word_digit_eq | `spr2016` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 46 | feminism-ethics | word_digit_eq | `win2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 47 | feminism-ethics | word_digit_eq | `fall2016` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 48 | feminism-ethics | word_digit_eq | `win2017` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 49 | feminism-ethics | word_digit_eq | `spr2019` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 50 | feminism-femhist | doubled_word | `the The` | true_defect | — | The New Narratives 前多一个 the |
| 51 | feminism-gender | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 52 | feminism-globalization | doubled_word | `Migration Migration` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 53 | feminism-language | word_digit_eq | `pqae079` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 54 | feminism-language | word_digit_eq | `fzad074` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 55 | feminism-language | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 56 | feminism-language | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 57 | feminism-language | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 58 | feminism-language | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 59 | feminism-latin-america | doubled_word | `Autonomy Autonomy` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 60 | feminism-latin-america | digit_for_letter | `60s` | false_positive | B | 年代或数量等规范数字用法 |
| 61 | feminism-latin-america | digit_for_letter | `70s` | false_positive | B | 年代或数量等规范数字用法 |
| 62 | feminism-latin-america | digit_for_letter | `90s` | false_positive | B | 年代或数量等规范数字用法 |
| 63 | feminism-latin-america | digit_for_letter | `80s` | false_positive | B | 年代或数量等规范数字用法 |
| 64 | feminism-latin-america | digit_for_letter | `90s` | false_positive | B | 年代或数量等规范数字用法 |
| 65 | feminism-law | word_digit_eq | `win2024` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 66 | feminism-law | doubled_word | `Rape Rape` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 67 | feminism-liberal | word_digit_eq | `fn38` | false_positive | B | 编号标签、脚注号、增刊或版本缩写，规范用法 |
| 68 | feminism-liberal | word_digit_eq | `spr2018` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 69 | feminism-liberal | word_digit_eq | `sup1` | false_positive | B | 编号标签、脚注号、增刊或版本缩写，规范用法 |
| 70 | feminism-liberal | punct_run | `,,` | true_defect | — | 引用或姓名后多一个逗号 |
| 71 | feminism-metaphysics | word_digit_eq | `Beauvoir1949` | true_defect | — | 日期或作者-年份引用缺空格 |
| 72 | feminism-metaphysics | word_digit_eq | `spr2004` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 73 | feminism-metaphysics | word_digit_eq | `spr2016` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 74 | feminism-metaphysics | word_digit_eq | `win2016` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 75 | feminism-metaphysics | doubled_word | `social social` | true_defect | — | 重复形容词 social |
| 76 | feminism-metaphysics | doubled_word | `other other` | true_defect | — | 重复形容词 other |
| 77 | feminism-metaphysics | pp_no_space | `pp.5` | true_defect | — | pp. 与页码之间缺空格（格式层） |
| 78 | feminism-metaphysics | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 79 | feminism-metaphysics | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 80 | feminism-metaphysics | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 81 | feminism-metaphysics | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 82 | feminism-metaphysics | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 83 | feminism-moralpsych | word_digit_eq | `fall2019` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 84 | feminism-political | word_digit_eq | `win2005` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 85 | feminism-political | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 86 | feminism-rape | doubled_word | `rape Rape` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 87 | feminism-self | word_digit_eq | `sup1` | false_positive | B | 编号标签、脚注号、增刊或版本缩写，规范用法 |
| 88 | feminist-bioethics | word_digit_eq | `sum2023` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 89 | feminist-body | digit_for_letter | `80s` | false_positive | B | 年代或数量等规范数字用法 |
| 90 | feminist-body | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 91 | feminist-philosophy | word_digit_eq | `spr2017` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 92 | feminist-philosophy | doubled_word | `Resources Resources` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 93 | feminist-philosophy | doubled_word | `Society Society` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 94 | feminist-philosophy | doubled_word | `Women Women` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 95 | feminist-philosophy-biology | digit_for_letter | `90s` | false_positive | B | 年代或数量等规范数字用法 |
| 96 | feminist-power | punct_run | `..` | true_defect | — | 缩写句点、页码范围或省略号后多一个句点 |
| 97 | feminist-power | punct_run | `..` | true_defect | — | 缩写句点、页码范围或省略号后多一个句点 |
| 98 | feminist-religion | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 99 | feminist-religion | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 100 | feminist-religion | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 101 | feminist-religion | punct_run | `,,` | true_defect | — | 引用或姓名后多一个逗号 |
| 102 | feminist-science | word_digit_eq | `spr2018` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 103 | feminist-science | word_digit_eq | `spr2010` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 104 | feminist-science | digit_for_letter | `90s` | false_positive | B | 年代或数量等规范数字用法 |
| 105 | feminist-sex-markets | word_digit_eq | `win2022` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 106 | feminist-sex-markets | word_digit_eq | `sum2026` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 107 | feminist-social-epistemology | word_digit_eq | `sum2012` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 108 | feminist-social-epistemology | word_digit_eq | `spr2001` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 109 | feyerabend | word_digit_eq | `sum2024` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 110 | feyerabend | digit_for_letter | `60s` | false_positive | B | 年代或数量等规范数字用法 |
| 111 | feyerabend | pp_no_space | `pp.4` | true_defect | — | pp. 与页码之间缺空格（格式层） |
| 112 | ficino | pp_no_space | `pp.3` | true_defect | — | pp. 与页码之间缺空格（格式层） |
| 113 | fiction | word_digit_eq | `fall2009` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 114 | fiction | doubled_word | `possible possible` | false_positive | C | 术语或标题中的有意重复 |
| 115 | fiction-emotion-response | word_digit_eq | `April2021` | true_defect | — | 日期或作者-年份引用缺空格 |
| 116 | fiction-emotion-response | word_digit_eq | `sum2020` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 117 | fiction-emotion-response | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 118 | fictional-entities | word_digit_eq | `fall2013` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 119 | fictional-entities | doubled_word | `Against Against` | false_positive | C | 术语或标题中的有意重复 |
| 120 | fictional-entities | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 121 | fictional-entities | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 122 | fictional-entities | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 123 | fictional-entities | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 124 | fictionalism-mathematics | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 125 | fictionalism-modal | doubled_word | `can can` | true_defect | — | 重复情态词 can |
| 126 | findlay | doubled_word | `past past` | false_positive | C | 术语或标题中的有意重复 |
| 127 | findlay | doubled_word | `past past` | false_positive | C | 术语或标题中的有意重复 |
| 128 | findlay | doubled_word | `past past` | false_positive | C | 术语或标题中的有意重复 |
| 129 | findlay | doubled_word | `not not` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 130 | fine-tuning | doubled_word | `about about` | true_defect | — | 重复副词 about |
| 131 | fine-tuning | doubled_word | `and and` | true_defect | — | 重复连词 and |
| 132 | fine-tuning | pp_no_space | `pp.2` | true_defect | — | pp. 与页码之间缺空格（格式层） |
| 133 | fitch-paradox | word_digit_eq | `fzy045` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 134 | fitch-paradox | comma_no_space | `i,c` | true_defect | — | 逗号后缺空格 |
| 135 | fitting-attitude-theories | word_digit_eq | `spr2011` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 136 | fitting-attitude-theories | word_digit_eq | `win2022` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 137 | fitzralph | word_digit_eq | `resourceid=http` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 138 | folkpsych-simulation | word_digit_eq | `Mec1` | false_positive | B | 编号标签、脚注号、增刊或版本缩写，规范用法 |
| 139 | folkpsych-simulation | word_digit_eq | `Mec2` | false_positive | B | 编号标签、脚注号、增刊或版本缩写，规范用法 |
| 140 | folkpsych-theory | doubled_word | `theory theory` | false_positive | C | 术语或标题中的有意重复 |
| 141 | folkpsych-theory | doubled_word | `theory theory` | false_positive | C | 术语或标题中的有意重复 |
| 142 | folkpsych-theory | doubled_word | `theory theory` | false_positive | C | 术语或标题中的有意重复 |
| 143 | folkpsych-theory | doubled_word | `theory theory` | false_positive | C | 术语或标题中的有意重复 |
| 144 | folkpsych-theory | doubled_word | `theory theory` | false_positive | C | 术语或标题中的有意重复 |
| 145 | folkpsych-theory | doubled_word | `theory theory` | false_positive | C | 术语或标题中的有意重复 |
| 146 | folkpsych-theory | doubled_word | `theory theory` | false_positive | C | 术语或标题中的有意重复 |
| 147 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 148 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 149 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 150 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 151 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 152 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 153 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 154 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 155 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 156 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 157 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 158 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 159 | folkpsych-theory | doubled_word | `Mindshaping Mindshaping` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 160 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 161 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 162 | folkpsych-theory | doubled_word | `Theory Theory` | false_positive | C | 术语或标题中的有意重复 |
| 163 | forgiveness | doubled_word | `Forgiveness Forgiveness` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 164 | forgiveness | punct_run | `,,` | true_defect | — | 引用或姓名后多一个逗号 |
| 165 | formal-belief | doubled_word | `Conditionalization Conditionalization` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 166 | formal-belief | doubled_word | `Section Section` | true_defect | — | 重复 Section |
| 167 | formal-belief | doubled_word | `let Let` | false_positive | C | 公式变量或示例在文本抽取后相邻，非重复词 |
| 168 | formal-epistemology | doubled_word | `and and` | false_positive | C | 公式变量或示例在文本抽取后相邻，非重复词 |
| 169 | formal-epistemology | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 170 | formal-epistemology | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 171 | formalism-mathematics | comma_no_space | `d,p` | true_defect | — | 逗号后缺空格 |
| 172 | foucault | doubled_word | `Foucault Foucault` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 173 | frame-problem | doubled_word | `theory theory` | false_positive | C | 术语或标题中的有意重复 |
| 174 | francis-bacon | word_digit_eq | `fall2025` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 175 | francis-marchia | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 176 | francis-marchia | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 177 | francisco-sanches | punct_run | `,,` | true_defect | — | 引用或姓名后多一个逗号 |
| 178 | francois-barre | word_digit_eq | `fall2019` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 179 | free-rider | word_digit_eq | `sum2025` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 180 | freedom-speech | word_digit_eq | `win2022` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 181 | freedom-speech | word_digit_eq | `win2023` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 182 | frege | doubled_word | `and and` | false_positive | C | 公式变量或示例在文本抽取后相邻，非重复词 |
| 183 | frege | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 184 | frege-hilbert | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 185 | frege-logic | word_digit_eq | `By72` | false_positive | B | 编号标签、脚注号、增刊或版本缩写，规范用法 |
| 186 | frege-logic | word_digit_eq | `Be97` | false_positive | B | 编号标签、脚注号、增刊或版本缩写，规范用法 |
| 187 | frege-logic | doubled_word | `and and` | false_positive | C | 公式变量或示例在文本抽取后相邻，非重复词 |
| 188 | frege-theorem | doubled_word | `concept concept` | false_positive | C | 强调标记抽离后相邻，非重复词 |
| 189 | frege-theorem | doubled_word | `and and` | true_defect | — | 重复连词 and |
| 190 | friedrich-jacobi | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 191 | friedrich-jacobi | punct_run | `,,` | true_defect | — | 引用或姓名后多一个逗号 |
| 192 | friedrich-lange | doubled_word | `two two` | false_positive | C | 数量词与复合形容词相邻，非重复词 |
| 193 | friendship | doubled_word | `Friendship Friendship` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 194 | friendship | doubled_word | `Friendship Friendship` | false_positive | C | 标题、小标题、列表或感叹强调与正文相邻，非重复词 |
| 195 | functionalism | digit_for_letter | `60s` | false_positive | B | 年代或数量等规范数字用法 |
| 196 | functionalism | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 197 | functionalism | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 198 | functionalism | comma_no_space | `c,d` | false_positive | B | 作者-年份后缀（如 1967a,b）的规范写法 |
| 199 | functionalism | comma_no_space | `s,r` | true_defect | — | 逗号后缺空格 |
| 200 | fundamentality | word_digit_eq | `phc3` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 201 | fundamentality | doubled_word | `Grounding Grounding` | false_positive | C | 术语或标题中的有意重复 |
| 202 | future-contingents | doubled_word | `time time` | false_positive | C | 公式变量或示例在文本抽取后相邻，非重复词 |
| 203 | future-contingents | doubled_word | `earlier earlier` | true_defect | — | 重复副词 earlier |
| 204 | future-contingents | doubled_word | `iff iff` | false_positive | C | 公式变量或示例在文本抽取后相邻，非重复词 |
| 205 | future-contingents | doubled_word | `iff iff` | false_positive | C | 公式变量或示例在文本抽取后相邻，非重复词 |
| 206 | future-contingents | digit_for_letter | `30s` | false_positive | B | 年代或数量等规范数字用法 |

## 其他告警（不计入 T013）

`heading_skip` 44 件；属结构告警，不在 typo 噪声口径内：

| slug | 告警 |
| ---- | ---- |
| falaquera | 标题层级跳档 h2→h4 |
| feigl | 标题层级跳档 h2→h4 |
| femapproach-analy-cont | 标题层级跳档 h2→h4 |
| femapproach-analytic | 标题层级跳档 h2→h4 |
| femapproach-prag-cont | 标题层级跳档 h2→h4 |
| femapproach-pragmatism | 标题层级跳档 h2→h4 |
| feminism-aesthetics | 标题层级跳档 h2→h4 |
| feminism-argumentation | 标题层级跳档 h2→h4 |
| feminism-disability | 标题层级跳档 h2→h4 |
| feminism-family | 标题层级跳档 h2→h4 |
| feminism-globalization | 标题层级跳档 h2→h4 |
| feminism-liberal | 标题层级跳档 h2→h4 |
| feminism-moralpsych | 标题层级跳档 h2→h4 |
| feminism-objectification | 标题层级跳档 h2→h4 |
| feminism-psychoanalysis | 标题层级跳档 h2→h4 |
| feminism-trans | 标题层级跳档 h2→h4 |
| feminist-body | 标题层级跳档 h2→h4 |
| feminist-philosophy-biology | 标题层级跳档 h2→h4 |
| feminist-power | 标题层级跳档 h2→h4 |
| feminist-religion | 标题层级跳档 h2→h4 |
| feminist-science | 标题层级跳档 h2→h4 |
| feyerabend | 标题层级跳档 h2→h4 |
| ficino | 标题层级跳档 h2→h4 |
| fictionalism | 标题层级跳档 h2→h4 |
| fictionalism-mathematics | 标题层级跳档 h2→h4 |
| fictionalism-modal | 标题层级跳档 h2→h4 |
| findlay | 标题层级跳档 h2→h4 |
| fitch-paradox | 标题层级跳档 h2→h4 |
| fitting-attitude-theories | 标题层级跳档 h2→h4 |
| fitzralph | 标题层级跳档 h2→h4 |
| folkpsych-theory | 标题层级跳档 h2→h4 |
| forgiveness | 标题层级跳档 h2→h4 |
| form-matter | 标题层级跳档 h2→h4 |
| formalism-mathematics | 标题层级跳档 h2→h4 |
| frame-problem | 标题层级跳档 h2→h4 |
| francis-marchia | 标题层级跳档 h2→h4 |
| francisco-sanches | 标题层级跳档 h2→h4 |
| frederick-douglass | 标题层级跳档 h2→h4 |
| free-rider | 标题层级跳档 h2→h4 |
| free-will-foreknowledge | 标题层级跳档 h2→h4 |
| frege-logic | 标题层级跳档 h2→h4 |
| friendship | 标题层级跳档 h2→h4 |
| fuller-margaret | 标题层级跳档 h2→h4 |
| functionalism | 标题层级跳档 h2→h4 |

## hard（转主会话）

本组无 hard。

