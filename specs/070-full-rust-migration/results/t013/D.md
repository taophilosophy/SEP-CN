# T013 D 组报告

- 组：070-T013-AZ / D（92 件）
- 会话：pc6-fork-t013d-20261201 ｜ 生成：2026-12-01T11:08:51Z
- 来源：`specs/070-full-rust-migration/results/t013/raw/D.json`
- 口径：只统计 `cls=typo_candidate`；`heading_skip` 与 hard 单列，不计入误报率

## 总览

| 项 | 数量 |
| ---- | ----: |
| 件数 | 92 |
| typo 候选 | 234 |
| 真缺陷 | 37 |
| 误报 | 197 |
| 待考 | 0 |

按 kind：

| kind | 数量 |
| ---- | ----: |
| comma_no_space | 37 |
| digit_for_letter | 12 |
| doubled_word | 74 |
| pp_no_space | 7 |
| punct_run | 26 |
| word_digit_eq | 78 |

## 真缺陷（37）

| slug | kind | token | 理由 | 证据 |
| ---- | ---- | ---- | ---- | ---- |
| dance | punct_run | `..` | 缩写句点或页码范围后多一个句点 | `html/dance/index.html` |
| daoism-religion | doubled_word | `Kong Kong` | Hong Kong 误作 Kong Kong | `html/daoism-religion/index.html` |
| davidson | doubled_word | `Press Press` | The MIT Press 后多一个 Press | `html/davidson/index.html` |
| davidson | pp_no_space | `pp.8` | pp. 与页码之间缺空格（格式层） | `html/davidson/index.html` |
| dedekind-foundations | doubled_word | `the the` | 重复冠词 the | `html/dedekind-foundations/index.html` |
| defaults-semantics-pragmatics | comma_no_space | `g,u` | 逗号后缺空格 | `html/defaults-semantics-pragmatics/index.html` |
| dehumanization | word_digit_eq | `Games1` | 书目章节标题末尾多出脚注编号 1（上游 HTML 未见上标标记） | `html/dehumanization/index.html` |
| della-porta | punct_run | `..` | 缩写句点或页码范围后多一个句点 | `html/della-porta/index.html` |
| democracy | word_digit_eq | `Mansbridge2003` | 作者-年份引用缺空格（应为 Mansbridge 2003） | `html/democracy/index.html` |
| demonstration-medieval | pp_no_space | `pp.1` | pp. 与页码之间缺空格（格式层） | `html/demonstration-medieval/index.html` |
| demonstration-medieval | comma_no_space | `s,i` | 逗号后缺空格 | `html/demonstration-medieval/index.html` |
| derrida | pp_no_space | `pp.4` | pp. 与页码之间缺空格（格式层） | `html/derrida/index.html` |
| descartes-ideas | punct_run | `..` | 缩写句点或页码范围后多一个句点 | `html/descartes-ideas/index.html` |
| descartes-method | punct_run | `..` | 缩写句点或页码范围后多一个句点 | `html/descartes-method/index.html` |
| descartes-modal | doubled_word | `exist exist` | 重复动词 exist | `html/descartes-modal/index.html` |
| descartes-modal | doubled_word | `might might` | 重复情态词 might | `html/descartes-modal/index.html` |
| determinism-causal | doubled_word | `state state` | 重复名词 state | `html/determinism-causal/index.html` |
| dharmakiirti | punct_run | `,,` | i.e. 后多一个逗号 | `html/dharmakiirti/index.html` |
| dialectical-school | punct_run | `..` | 缩写句点或页码范围后多一个句点 | `html/dialectical-school/index.html` |
| diderot | punct_run | `..` | 缩写句点或页码范围后多一个句点 | `html/diderot/index.html` |
| digital-art | pp_no_space | `pp.7` | pp. 与页码之间缺空格（格式层） | `html/digital-art/index.html` |
| disability-critical | comma_no_space | `r,a` | 逗号后缺空格 | `html/disability-critical/index.html` |
| discourse-representation-theory | doubled_word | `common common` | 重复形容词 common | `html/discourse-representation-theory/index.html` |
| disjunction | pp_no_space | `pp.1` | pp. 与页码之间缺空格（格式层） | `html/disjunction/index.html` |
| divine-hiddenness | word_digit_eq | `URL=https` | 参考文献 URL 写法缺空格与尖括号（URL=https://…） | `html/divine-hiddenness/index.html` |
| doing-allowing | doubled_word | `Oxford Oxford` | Oxford University Press 前多一个 Oxford | `html/doing-allowing/index.html` |
| doxography-ancient | doubled_word | `from from` | 重复介词 from | `html/doxography-ancient/index.html` |
| dualism | doubled_word | `the the` | 重复冠词 the | `html/dualism/index.html` |
| dualism | comma_no_space | `e,l` | 逗号后缺空格 | `html/dualism/index.html` |
| dualism | punct_run | `..` | 缩写句点或页码范围后多一个句点 | `html/dualism/index.html` |
| dubois | pp_no_space | `pp.9` | pp. 与页码之间缺空格（格式层） | `html/dubois/index.html` |
| dubois | pp_no_space | `pp.1` | pp. 与页码之间缺空格（格式层） | `html/dubois/index.html` |
| dubois | punct_run | `..` | 缩写句点或页码范围后多一个句点 | `html/dubois/index.html` |
| dynamic-epistemic | doubled_word | `can can` | 重复情态词 can | `html/dynamic-epistemic/index.html` |
| dynamic-epistemic | doubled_word | `because because` | 重复连词 because | `html/dynamic-epistemic/index.html` |
| dynamic-epistemic | doubled_word | `for for` | 重复介词 for | `html/dynamic-epistemic/index.html` |
| dynamic-epistemic | doubled_word | `for for` | 重复介词 for | `html/dynamic-epistemic/index.html` |

## 逐条定性（234）

| # | slug | kind | token | 判定 | 类 | 理由 |
| ----: | ---- | ---- | ---- | ---- | ---- | ---- |
| 1 | dance | punct_run | `..` | true_defect | — | 缩写句点或页码范围后多一个句点 |
| 2 | daoism | word_digit_eq | `spr2025` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 3 | daoism-religion | word_digit_eq | `spr2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 4 | daoism-religion | word_digit_eq | `win2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 5 | daoism-religion | doubled_word | `Zhuangzi Zhuangzi` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 6 | daoism-religion | doubled_word | `Kong Kong` | true_defect | — | Hong Kong 误作 Kong Kong |
| 7 | darwinism | digit_for_letter | `70s` | false_positive | B | 年代、二进制或数量等规范数字用法 |
| 8 | david-lewis | word_digit_eq | `spr2009` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 9 | david-lewis | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 10 | davidson | doubled_word | `Press Press` | true_defect | — | The MIT Press 后多一个 Press |
| 11 | davidson | pp_no_space | `pp.8` | true_defect | — | pp. 与页码之间缺空格（格式层） |
| 12 | death | word_digit_eq | `bcl2` | false_positive | B | 基因符号 bcl2，规范写法 |
| 13 | death-definition | digit_for_letter | `90s` | false_positive | B | 年代、二进制或数量等规范数字用法 |
| 14 | decision-capacity | doubled_word | `Choice Choice` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 15 | decision-capacity | doubled_word | `Emotions Emotions` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 16 | decision-capacity | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 17 | decision-capacity | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 18 | decision-capacity | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 19 | decision-capacity | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 20 | decision-capacity | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 21 | decision-capacity | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 22 | decision-theory | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 23 | decision-theory | doubled_word | `rain rain` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 24 | decision-theory | doubled_word | `stroll stroll` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 25 | decision-theory | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 26 | decision-theory | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 27 | decision-theory | comma_no_space | `b,c` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 28 | decision-theory | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 29 | decision-theory | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 30 | decision-theory-descriptive | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 31 | decision-theory-descriptive | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 32 | decision-theory-descriptive | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 33 | decision-theory-descriptive | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 34 | decision-theory-descriptive | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 35 | decision-theory-descriptive | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 36 | decision-theory-descriptive | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 37 | decision-theory-descriptive | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 38 | dedekind-foundations | word_digit_eq | `fall2016` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 39 | dedekind-foundations | word_digit_eq | `spr2025` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 40 | dedekind-foundations | doubled_word | `the the` | true_defect | — | 重复冠词 the |
| 41 | deductivism-mathematics | doubled_word | `Russell Russell` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 42 | defaults-semantics-pragmatics | word_digit_eq | `slp3` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 43 | defaults-semantics-pragmatics | comma_no_space | `g,u` | true_defect | — | 逗号后缺空格 |
| 44 | defaults-semantics-pragmatics | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 45 | dehumanization | word_digit_eq | `Games1` | true_defect | — | 书目章节标题末尾多出脚注编号 1（上游 HTML 未见上标标记） |
| 46 | deleuze | doubled_word | `ratara ratara` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 47 | deleuze | doubled_word | `Otara otara` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 48 | deleuze | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 49 | della-porta | doubled_word | `Physiognomonics Physiognomonics` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 50 | della-porta | doubled_word | `Distillation Distillation` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 51 | della-porta | punct_run | `..` | true_defect | — | 缩写句点或页码范围后多一个句点 |
| 52 | delmedigo | word_digit_eq | `win2018` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 53 | democracy | word_digit_eq | `win2013` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 54 | democracy | word_digit_eq | `Mansbridge2003` | true_defect | — | 作者-年份引用缺空格（应为 Mansbridge 2003） |
| 55 | democracy | doubled_word | `Representation Representation` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 56 | democracy | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 57 | demonstration-medieval | pp_no_space | `pp.1` | true_defect | — | pp. 与页码之间缺空格（格式层） |
| 58 | demonstration-medieval | comma_no_space | `s,i` | true_defect | — | 逗号后缺空格 |
| 59 | demonstration-medieval | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 60 | dependence-ontological | word_digit_eq | `spr2010` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 61 | depiction | word_digit_eq | `ayy031` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 62 | depiction | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 63 | depiction | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 64 | depiction | comma_no_space | `b,c` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 65 | derrida | digit_for_letter | `60s` | false_positive | B | 年代、二进制或数量等规范数字用法 |
| 66 | derrida | pp_no_space | `pp.4` | true_defect | — | pp. 与页码之间缺空格（格式层） |
| 67 | derrida | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 68 | descartes | word_digit_eq | `fall2022` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 69 | descartes | word_digit_eq | `spr2020` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 70 | descartes | word_digit_eq | `fall2020` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 71 | descartes | word_digit_eq | `spr2019` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 72 | descartes | word_digit_eq | `spr2021` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 73 | descartes | word_digit_eq | `win2021` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 74 | descartes-epistemology | word_digit_eq | `AT8a` | false_positive | B | 标准版本缩写（AT／Ep／LW），非 typo |
| 75 | descartes-epistemology | word_digit_eq | `fall2017` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 76 | descartes-epistemology | doubled_word | `Meditations Meditations` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 77 | descartes-epistemology | doubled_word | `Fallacy Fallacy` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 78 | descartes-ethics | word_digit_eq | `spr2026` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 79 | descartes-ideas | word_digit_eq | `fall2008` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 80 | descartes-ideas | punct_run | `..` | true_defect | — | 缩写句点或页码范围后多一个句点 |
| 81 | descartes-mathematics | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 82 | descartes-mathematics | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 83 | descartes-method | word_digit_eq | `btv1b86069594` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 84 | descartes-method | punct_run | `..` | true_defect | — | 缩写句点或页码范围后多一个句点 |
| 85 | descartes-modal | doubled_word | `exist exist` | true_defect | — | 重复动词 exist |
| 86 | descartes-modal | doubled_word | `might might` | true_defect | — | 重复情态词 might |
| 87 | descartes-modal | doubled_word | `happens happens` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 88 | descartes-modal | doubled_word | `happens happens` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 89 | descartes-modal | doubled_word | `Fallacy Fallacy` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 90 | desert | word_digit_eq | `win2013` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 91 | desgabets | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 92 | desgabets | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 93 | desgabets | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 94 | desire | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 95 | determinate-determinables | word_digit_eq | `Ep36` | false_positive | B | 标准版本缩写（AT／Ep／LW），非 typo |
| 96 | determinate-determinables | word_digit_eq | `fall2005` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 97 | determinate-determinables | word_digit_eq | `win2020` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 98 | determinate-determinables | word_digit_eq | `win2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 99 | determinate-determinables | word_digit_eq | `win2016` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 100 | determinate-determinables | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 101 | determinate-determinables | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 102 | determinate-determinables | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 103 | determinate-determinables | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 104 | determinate-determinables | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 105 | determinate-determinables | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 106 | determinism-causal | doubled_word | `state state` | true_defect | — | 重复名词 state |
| 107 | determinism-causal | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 108 | dewey | word_digit_eq | `LW9ff` | false_positive | B | 标准版本缩写（AT／Ep／LW），非 typo |
| 109 | dewey | word_digit_eq | `fall2018` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 110 | dewey | word_digit_eq | `sum2018` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 111 | dewey | word_digit_eq | `win2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 112 | dewey | word_digit_eq | `fall2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 113 | dewey | word_digit_eq | `win2016` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 114 | dewey | word_digit_eq | `spr2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 115 | dewey | word_digit_eq | `win2015` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 116 | dewey | word_digit_eq | `fall2017` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 117 | dewey | word_digit_eq | `fall2013` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 118 | dewey | doubled_word | `Dewey Dewey` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 119 | dewey-aesthetics | word_digit_eq | `win2017` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 120 | dharmakiirti | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 121 | dharmakiirti | punct_run | `,,` | true_defect | — | i.e. 后多一个逗号 |
| 122 | dialectical-school | punct_run | `..` | true_defect | — | 缩写句点或页码范围后多一个句点 |
| 123 | dialetheism | doubled_word | `Dialetheism Dialetheism` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 124 | diderot | word_digit_eq | `rbjh20` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 125 | diderot | digit_for_letter | `40s` | false_positive | B | 年代、二进制或数量等规范数字用法 |
| 126 | diderot | punct_run | `..` | true_defect | — | 缩写句点或页码范围后多一个句点 |
| 127 | dietrich-freiberg | doubled_word | `Metaphysics Metaphysics` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 128 | digital-art | digit_for_letter | `1s` | false_positive | B | 年代、二进制或数量等规范数字用法 |
| 129 | digital-art | digit_for_letter | `0s` | false_positive | B | 年代、二进制或数量等规范数字用法 |
| 130 | digital-art | digit_for_letter | `1s` | false_positive | B | 年代、二进制或数量等规范数字用法 |
| 131 | digital-art | digit_for_letter | `0s` | false_positive | B | 年代、二进制或数量等规范数字用法 |
| 132 | digital-art | digit_for_letter | `1s` | false_positive | B | 年代、二进制或数量等规范数字用法 |
| 133 | digital-art | digit_for_letter | `0s` | false_positive | B | 年代、二进制或数量等规范数字用法 |
| 134 | digital-art | pp_no_space | `pp.7` | true_defect | — | pp. 与页码之间缺空格（格式层） |
| 135 | dignity | word_digit_eq | `fall2010` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 136 | dilthey | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 137 | diodorus-cronus | word_digit_eq | `spr2024` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 138 | diodorus-cronus | doubled_word | `not not` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 139 | diodorus-cronus | digit_for_letter | `310s` | false_positive | B | 年代、二进制或数量等规范数字用法 |
| 140 | diodorus-cronus | digit_for_letter | `280s` | false_positive | B | 年代、二进制或数量等规范数字用法 |
| 141 | disability-critical | comma_no_space | `r,a` | true_defect | — | 逗号后缺空格 |
| 142 | disability-justice | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 143 | disability-justice | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 144 | disability-justice | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 145 | disability-justice | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 146 | disability-justice | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 147 | disability-justice | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 148 | disability-well-being | word_digit_eq | `lsaa066` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 149 | disability-well-being | word_digit_eq | `lsaa044` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 150 | disagreement | word_digit_eq | `fall2022` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 151 | disagreement | doubled_word | `Defeat Defeat` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 152 | disagreement | doubled_word | `Evidence Evidence` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 153 | disagreement-moral | word_digit_eq | `spr2020` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 154 | disagreement-moral | word_digit_eq | `spr2021` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 155 | disagreement-moral | word_digit_eq | `win2019` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 156 | disagreement-moral | word_digit_eq | `spr2018` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 157 | disagreement-moral | word_digit_eq | `fall2018` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 158 | disagreement-moral | word_digit_eq | `spr2015` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 159 | discourse-representation-theory | doubled_word | `common common` | true_defect | — | 重复形容词 common |
| 160 | discourse-representation-theory | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 161 | discourse-representation-theory | doubled_word | `Accessibility Accessibility` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 162 | discourse-representation-theory | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 163 | discourse-representation-theory | doubled_word | `verifies verifies` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 164 | discourse-representation-theory | doubled_word | `verifies verifies` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 165 | discourse-representation-theory | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 166 | discrimination | word_digit_eq | `spr2026` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 167 | disjunction | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 168 | disjunction | doubled_word | `may may` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 169 | disjunction | pp_no_space | `pp.1` | true_defect | — | pp. 与页码之间缺空格（格式层） |
| 170 | divine-freedom | word_digit_eq | `spr2025` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 171 | divine-hiddenness | word_digit_eq | `URL=https` | true_defect | — | 参考文献 URL 写法缺空格与尖括号（URL=https://…） |
| 172 | divine-hiddenness | word_digit_eq | `spr2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 173 | divine-hiddenness | word_digit_eq | `phc3` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 174 | divine-revelation | doubled_word | `Revelation Revelation` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 175 | divine-simplicity | doubled_word | `good good` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 176 | divine-simplicity | doubled_word | `bad bad` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 177 | doing-allowing | word_digit_eq | `sum2002` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 178 | doing-allowing | doubled_word | `Oxford Oxford` | true_defect | — | Oxford University Press 前多一个 Oxford |
| 179 | doing-allowing | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 180 | doing-allowing | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 181 | doing-allowing | punct_run | `..` | false_positive | D | 省略号 … 的正常连点，非重复标点 |
| 182 | domination | word_digit_eq | `pqae140` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 183 | double-consciousness | doubled_word | `race race` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 184 | double-effect | doubled_word | `Effect Effect` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 185 | double-effect | doubled_word | `Effect Effect` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 186 | double-effect | doubled_word | `Effect Effect` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 187 | double-effect | doubled_word | `Effect Effect` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 188 | doxastic-voluntarism | doubled_word | `Compatibilism Compatibilism` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 189 | doxography-ancient | doubled_word | `from from` | true_defect | — | 重复介词 from |
| 190 | dreams-dreaming | word_digit_eq | `fall2021` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 191 | dreams-dreaming | word_digit_eq | `sum2024` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 192 | dreams-dreaming | word_digit_eq | `sum2020` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 193 | dreams-dreaming | word_digit_eq | `win2023` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 194 | dreams-dreaming | word_digit_eq | `nix001` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 195 | dreams-dreaming | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 196 | dreams-dreaming | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 197 | dreams-dreaming | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 198 | dualism | word_digit_eq | `Jones2` | false_positive | B | 正文有意使用的编号标签 Jones2 |
| 199 | dualism | doubled_word | `the the` | true_defect | — | 重复冠词 the |
| 200 | dualism | doubled_word | `Interactionism Interactionism` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 201 | dualism | doubled_word | `Epiphenomenalism Epiphenomenalism` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 202 | dualism | doubled_word | `was was` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 203 | dualism | doubled_word | `what what` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 204 | dualism | comma_no_space | `e,l` | true_defect | — | 逗号后缺空格 |
| 205 | dualism | punct_run | `..` | true_defect | — | 缩写句点或页码范围后多一个句点 |
| 206 | dubois | word_digit_eq | `win2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 207 | dubois | word_digit_eq | `sum2016` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 208 | dubois | word_digit_eq | `sum2011` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 209 | dubois | pp_no_space | `pp.9` | true_defect | — | pp. 与页码之间缺空格（格式层） |
| 210 | dubois | pp_no_space | `pp.1` | true_defect | — | pp. 与页码之间缺空格（格式层） |
| 211 | dubois | punct_run | `..` | true_defect | — | 缩写句点或页码范围后多一个句点 |
| 212 | duns-scotus | doubled_word | `metaphysics Metaphysics` | false_positive | C | 标题／小标题与正文首词相邻，非重复词 |
| 213 | dutch-book | word_digit_eq | `win2019` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 214 | dutch-book | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 215 | dynamic-epistemic | word_digit_eq | `fall2012` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 216 | dynamic-epistemic | word_digit_eq | `win2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 217 | dynamic-epistemic | word_digit_eq | `win2013` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 218 | dynamic-epistemic | word_digit_eq | `fall2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 219 | dynamic-epistemic | word_digit_eq | `sum2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 220 | dynamic-epistemic | word_digit_eq | `fall2015` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 221 | dynamic-epistemic | word_digit_eq | `spr2014` | false_positive | A | 存档 URL 季号或 DOI／文献编号片段，非正文文字 |
| 222 | dynamic-epistemic | doubled_word | `Dynamic Dynamic` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 223 | dynamic-epistemic | doubled_word | `Dynamic Dynamic` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 224 | dynamic-epistemic | doubled_word | `can can` | true_defect | — | 重复情态词 can |
| 225 | dynamic-epistemic | doubled_word | `because because` | true_defect | — | 重复连词 because |
| 226 | dynamic-epistemic | doubled_word | `for for` | true_defect | — | 重复介词 for |
| 227 | dynamic-epistemic | doubled_word | `for for` | true_defect | — | 重复介词 for |
| 228 | dynamic-epistemic | doubled_word | `dynamic dynamic` | false_positive | C | 术语、标题、引文或语法结构中的有意重复 |
| 229 | dynamic-epistemic | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 230 | dynamic-epistemic | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 231 | dynamic-semantics | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 232 | dynamic-semantics | doubled_word | `and and` | false_positive | C | 公式变量、表格单元格或示例在文本抽取后相邻，非重复词 |
| 233 | dynamic-semantics | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |
| 234 | dynamic-semantics | comma_no_space | `a,b` | false_positive | B | 作者-年份后缀（如 1988a,b）或丛书卷次后缀的规范写法 |

## 其他告警（不计入 T013）

`heading_skip` 28 件；属结构告警，不在 typo 噪声口径内：

| slug | 告警 |
| ---- | ---- |
| dai-zhen | 标题层级跳档 h2→h4 |
| daoism | 标题层级跳档 h2→h4 |
| darwinism | 标题层级跳档 h2→h4 |
| davidson | 标题层级跳档 h2→h4 |
| dehumanization | 标题层级跳档 h2→h4 |
| deleuze | 标题层级跳档 h2→h4 |
| delmedigo | 标题层级跳档 h2→h4 |
| demonstration-medieval | 标题层级跳档 h2→h4 |
| dependence-ontological | 标题层级跳档 h2→h4 |
| depiction | 标题层级跳档 h2→h4 |
| descartes-mathematics | 标题层级跳档 h2→h4 |
| descartes-method | 标题层级跳档 h2→h4 |
| descartes-ontological | 标题层级跳档 h2→h4 |
| descartes-physics | 标题层级跳档 h2→h4 |
| desire | 标题层级跳档 h2→h4 |
| dewey-political | 标题层级跳档 h2→h4 |
| dilthey | 标题层级跳档 h2→h4 |
| disability-care-rationing | 标题层级跳档 h2→h4 |
| disability-critical | 标题层级跳档 h2→h4 |
| disability-well-being | 标题层级跳档 h2→h4 |
| divine-revelation | 标题层级跳档 h2→h4 |
| divine-simplicity | 标题层级跳档 h2→h4 |
| double-effect | 标题层级跳档 h2→h4 |
| doxography-ancient | 标题层级跳档 h2→h4 |
| du-bos | 标题层级跳档 h2→h4 |
| dubois | 标题层级跳档 h2→h4 |
| duns-scotus | 标题层级跳档 h2→h4 |
| dynamic-semantics | 标题层级跳档 h2→h4 |

## hard（转主会话）

| slug | 项 | 说明 |
| ---- | ---- | ---- |
| discourse-representation-theory | math_delim | \( 310 处与 \) 311 处不配对 |
