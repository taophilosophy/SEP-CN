# T013 P 组报告

- 组：070-T013-AZ / P；原判定会话：pc6-t013-pqrst-20261201；接手复核：pc6-t013ijk-20261201；时间：2026-12-01T14:10:33Z
- 来源：`specs/070-full-rust-migration/results/t013/raw/P.json`
- 范围：164 件；typo 候选 467（真缺陷 72／误报 394／待考 1）
- 非 typo 告警：79 条，单列 `hard` 并标 `escalate`，不计入候选率

## 1 按类型

| kind | 候选 | 真缺陷 | 误报 | 待考 |
| ---- | ----: | ----: | ----: | ----: |
| comma_no_space | 42 | 6 | 36 | 0 |
| digit_for_letter | 38 | 0 | 38 | 0 |
| doubled_word | 136 | 35 | 101 | 0 |
| pp_no_space | 8 | 8 | 0 | 0 |
| punct_run | 69 | 19 | 50 | 0 |
| word_digit_eq | 174 | 4 | 169 | 1 |

## 2 非 typo 告警（escalate）

| slug | cls | msg |
| ---- | ---- | ---- |
| paine | heading_skip | 标题层级跳档 h2→h4 |
| pantheism | heading_skip | 标题层级跳档 h2→h4 |
| paradox-of-tragedy | heading_skip | 标题层级跳档 h2→h4 |
| paradox-skolem | heading_skip | 标题层级跳档 h2→h4 |
| paradox-skolem | orphan_note | 无引用的 note/fn 定义 |
| paradox-stpetersburg | heading_skip | 标题层级跳档 h2→h4 |
| parmenides | heading_skip | 标题层级跳档 h2→h4 |
| pascal | heading_skip | 标题层级跳档 h2→h4 |
| paternalism | heading_skip | 标题层级跳档 h2→h4 |
| patrizi | heading_skip | 标题层级跳档 h2→h4 |
| paul-venice | heading_skip | 标题层级跳档 h2→h4 |
| peirce | heading_skip | 标题层级跳档 h2→h4 |
| peirce-benjamin | heading_skip | 标题层级跳档 h2→h4 |
| peirce-logic | heading_skip | 标题层级跳档 h2→h4 |
| peirce-semiotics | heading_skip | 标题层级跳档 h2→h4 |
| perception-contents | heading_skip | 标题层级跳档 h2→h4 |
| perception-contents | orphan_note | 无引用的 note/fn 定义 |
| perception-india | heading_skip | 标题层级跳档 h2→h4 |
| personalism | heading_skip | 标题层级跳档 h2→h4 |
| personhood-india | heading_skip | 标题层级跳档 h2→h4 |
| persons-means | heading_skip | 标题层级跳档 h2→h4 |
| peter-damian | heading_skip | 标题层级跳档 h2→h4 |
| peter-spain | heading_skip | 标题层级跳档 h2→h4 |
| phenomenology | heading_skip | 标题层级跳档 h2→h4 |
| phenomenology-mg | heading_skip | 标题层级跳档 h2→h4 |
| phil-bio-latin-america | heading_skip | 标题层级跳档 h2→h4 |
| phil-bio-latin-america | math_delim | \( 0 处与 \) 1 处不配对 |
| phil-science-latin-america | heading_skip | 标题层级跳档 h2→h4 |
| philanthropy | heading_skip | 标题层级跳档 h2→h4 |
| philip-chancellor | heading_skip | 标题层级跳档 h2→h4 |
| philo-larissa | heading_skip | 标题层级跳档 h2→h4 |
| philolaus | heading_skip | 标题层级跳档 h2→h4 |
| philoponus | heading_skip | 标题层级跳档 h2→h4 |
| physics-interrelate | heading_skip | 标题层级跳档 h2→h4 |
| pico-della-mirandola | heading_skip | 标题层级跳档 h2→h4 |
| plato-cratylus | heading_skip | 标题层级跳档 h2→h4 |
| plato-ethics | heading_skip | 标题层级跳档 h2→h4 |
| plato-ethics-shorter | heading_skip | 标题层级跳档 h2→h4 |
| plato-friendship | heading_skip | 标题层级跳档 h2→h4 |
| plato-metaphysics | heading_skip | 标题层级跳档 h2→h4 |
| plato-metaphysics | orphan_note | 无引用的 note/fn 定义 |
| plato-parmenides | heading_skip | 标题层级跳档 h2→h4 |
| plato-timaeus | heading_skip | 标题层级跳档 h2→h4 |
| platonism | heading_skip | 标题层级跳档 h2→h4 |
| plotinus | heading_skip | 标题层级跳档 h2→h4 |
| plutarch | heading_skip | 标题层级跳档 h2→h4 |
| political-obligation | heading_skip | 标题层级跳档 h2→h4 |
| polqar | heading_skip | 标题层级跳档 h2→h4 |
| pomponazzi | heading_skip | 标题层级跳档 h2→h4 |
| population-genetics | heading_skip | 标题层级跳档 h2→h4 |
| pornography-censorship | heading_skip | 标题层级跳档 h2→h4 |
| port-royal-logic | heading_skip | 标题层级跳档 h2→h4 |
| possible-objects | heading_skip | 标题层级跳档 h2→h4 |
| possible-worlds | orphan_note | 无引用的 note/fn 定义 |
| postmodernism | heading_skip | 标题层级跳档 h2→h4 |
| pragmatic-belief-god | heading_skip | 标题层级跳档 h2→h4 |
| prediction-accommodation | heading_skip | 标题层级跳档 h2→h4 |
| presentism | heading_skip | 标题层级跳档 h2→h4 |
| presocratics | heading_skip | 标题层级跳档 h2→h4 |
| prichard | heading_skip | 标题层级跳档 h2→h4 |
| principia-mathematica | heading_skip | 标题层级跳档 h3→h5 |
| principia-mathematica | heading_skip | 标题层级跳档 h3→h5 |
| principia-mathematica | heading_skip | 标题层级跳档 h3→h5 |
| principia-mathematica | heading_skip | 标题层级跳档 h3→h5 |
| principia-mathematica | heading_skip | 标题层级跳档 h3→h5 |
| principia-mathematica | heading_skip | 标题层级跳档 h3→h5 |
| prioritarianism | heading_skip | 标题层级跳档 h2→h4 |
| private-language | heading_skip | 标题层级跳档 h2→h4 |
| promises | heading_skip | 标题层级跳档 h2→h4 |
| proof-theory-development | heading_skip | 标题层级跳档 h2→h4 |
| prophecy | heading_skip | 标题层级跳档 h2→h4 |
| protagoras | heading_skip | 标题层级跳档 h2→h4 |
| providence-divine | heading_skip | 标题层级跳档 h2→h4 |
| psychiatry | heading_skip | 标题层级跳档 h2→h4 |
| psychology-normative-cognition | heading_skip | 标题层级跳档 h2→h4 |
| public-goods | heading_skip | 标题层级跳档 h2→h4 |
| pyrrho | heading_skip | 标题层级跳档 h2→h4 |
| pythagoras | heading_skip | 标题层级跳档 h2→h4 |
| pythagoreanism | heading_skip | 标题层级跳档 h2→h4 |

## 3 逐条台账

| slug | kind | token | 判定 | 类 | 理由 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| pacifism | doubled_word | `Pacifism ⏎⏎ ⏎Pacifism` | false_positive | C | 标题／图注接正文，非衍字 |
| pain | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| pain | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| pain | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| panentheism | word_digit_eq | `win2011` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| panentheism | word_digit_eq | `spr2014` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| panpsychism | pp_no_space | `pp.1` | true_defect | — | pp. 后缺空格 |
| panpsychism | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| panpsychism | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| panpsychism | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| pantheism | word_digit_eq | `sum2012` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| pantheism | doubled_word | `religion ⏎⏎ ⏎Religion` | false_positive | C | 标题／图注接正文，非衍字 |
| paradox-of-tragedy | word_digit_eq | `anq076` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| paradox-simpson | doubled_word | `Subpopulation   ⏎   Subpopulation` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| paradox-simpson | doubled_word | `and⏎  and` | false_positive | A | 公式内词语并列，非衍字 |
| paradox-simpson | doubled_word | `yes ⏎   yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| paradox-simpson | doubled_word | `yes ⏎   yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| paradox-simpson | doubled_word | `yes ⏎   yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| paradox-simpson | doubled_word | `yes ⏎   yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| paradox-simpson | doubled_word | `yes ⏎   yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| paradox-simpson | doubled_word | `and   and` | false_positive | A | 公式内词语并列，非衍字 |
| paradox-simpson | doubled_word | `and  ⏎ ⏎⏎ ⏎and` | false_positive | A | 公式内词语并列，非衍字 |
| paradox-simpson | comma_no_space | `s,p` | true_defect | — | 逗号后缺空格 |
| paradox-skolem | doubled_word | `come come` | true_defect | — | 词语重复，疑衍字 |
| paradox-stpetersburg | doubled_word | `billion billion` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| paradox-stpetersburg | doubled_word | `billion billion` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| paradox-zeno | doubled_word | `are are` | false_positive | A | 公式内词语并列，非衍字 |
| paradox-zeno | doubled_word | `are are` | false_positive | A | 公式内词语并列，非衍字 |
| paradox-zeno | digit_for_letter | `2s` | false_positive | B | 年代数字缩写，规范用法 |
| paradox-zeno | digit_for_letter | `4s` | false_positive | B | 年代数字缩写，规范用法 |
| paradox-zeno | digit_for_letter | `8s` | false_positive | B | 年代数字缩写，规范用法 |
| paradox-zeno | digit_for_letter | `2s` | false_positive | B | 年代数字缩写，规范用法 |
| paradox-zeno | digit_for_letter | `2s` | false_positive | B | 年代数字缩写，规范用法 |
| paradox-zeno | digit_for_letter | `4s` | false_positive | B | 年代数字缩写，规范用法 |
| paradox-zeno | digit_for_letter | `4s` | false_positive | B | 年代数字缩写，规范用法 |
| paradox-zeno | digit_for_letter | `8s` | false_positive | B | 年代数字缩写，规范用法 |
| paradox-zeno | digit_for_letter | `2s` | false_positive | B | 年代数字缩写，规范用法 |
| paradox-zeno | digit_for_letter | `4s` | false_positive | B | 年代数字缩写，规范用法 |
| paradox-zeno | digit_for_letter | `2s` | false_positive | B | 年代数字缩写，规范用法 |
| paradox-zeno | digit_for_letter | `4s` | false_positive | B | 年代数字缩写，规范用法 |
| paradox-zeno | digit_for_letter | `8s` | false_positive | B | 年代数字缩写，规范用法 |
| paradox-zeno | digit_for_letter | `1s` | false_positive | B | 二进制位序列，非年代缩写 |
| paradox-zeno | digit_for_letter | `0s` | false_positive | B | 二进制位序列，非年代缩写 |
| paradox-zeno | digit_for_letter | `0s` | false_positive | B | 二进制位序列，非年代缩写 |
| paradoxes-contemporary-logic | doubled_word | `Zermelo ⏎⏎ ⏎Zermelo` | false_positive | C | 标题／图注接正文，非衍字 |
| paradoxes-contemporary-logic | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| paradoxes-contemporary-logic | punct_run | `..` | true_defect | — | 句点重复（type theory )..） |
| paradoxes-contemporary-logic | punct_run | `..` | true_defect | — | 句点重复（etc..） |
| paradoxes-contemporary-logic | punct_run | `..` | true_defect | — | 句点重复（92–100..） |
| paradoxes-contemporary-logic | punct_run | `,,` | true_defect | — | 双逗号（,,） |
| parenthood | word_digit_eq | `Cas9` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| parenthood | word_digit_eq | `fall2008` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| parmenides | doubled_word | `not not` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| parmenides | doubled_word | `not not` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| paternalism | doubled_word | `what what` | true_defect | — | 词语重复，疑衍字 |
| patriotism | doubled_word | `and and` | true_defect | — | 词语重复，疑衍字 |
| peirce-logic | word_digit_eq | `fall2010` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| perception-auditory | word_digit_eq | `spr2009` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| perception-auditory | word_digit_eq | `spr2016` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| perception-auditory | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| perception-contents | word_digit_eq | `red29` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-contents | doubled_word | `contents contents` | true_defect | — | 词语重复，疑衍字 |
| perception-episprob | word_digit_eq | `fall2016` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| perception-episprob | doubled_word | `Foundationalism ⏎⏎ ⏎Foundationalism` | false_positive | C | 标题／图注接正文，非衍字 |
| perception-india | comma_no_space | `s,t` | true_defect | — | 逗号后缺空格 |
| perception-justification | word_digit_eq | `Epistemology1` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-justification | word_digit_eq | `Link3` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-justification | word_digit_eq | `Link4` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-justification | word_digit_eq | `Link5` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-justification | word_digit_eq | `Epistemology2` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-justification | word_digit_eq | `Link6` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-justification | word_digit_eq | `Mind3` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-justification | word_digit_eq | `Epistemology3` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-justification | word_digit_eq | `Link7` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-justification | word_digit_eq | `Link8` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-justification | word_digit_eq | `Link9` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-justification | word_digit_eq | `Link10` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-justification | word_digit_eq | `Mind4` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| perception-problem | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| perception-problem | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| perception-problem | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| perception-problem | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| perceptual-learning | word_digit_eq | `win2016` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| perceptual-learning | word_digit_eq | `fall2009` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| perceptual-learning | word_digit_eq | `sum2015` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| perceptual-learning | word_digit_eq | `fall2008` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| perceptual-learning | word_digit_eq | `spr2016` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| perceptual-learning | doubled_word | `Unitization ⏎⏎ ⏎Unitization` | false_positive | C | 标题／图注接正文，非衍字 |
| personal-autonomy | word_digit_eq | `fall2008` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| personal-autonomy | word_digit_eq | `win2010` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| personal-autonomy | punct_run | `..` | true_defect | — | 句点重复（32–55..） |
| personal-relationship-goods | doubled_word | `duties⏎duties` | true_defect | — | 词语重复，疑衍字 |
| personal-relationship-goods | doubled_word | `biological biological` | true_defect | — | 词语重复，疑衍字 |
| personal-relationship-goods | doubled_word | `Children ⏎⏎ ⏎Children` | false_positive | C | 标题／图注接正文，非衍字 |
| petitionary-prayer | word_digit_eq | `sum2010` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| petitionary-prayer | word_digit_eq | `spr2010` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| petitionary-prayer | word_digit_eq | `sum2011` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| petitionary-prayer | word_digit_eq | `sum2020` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| petitionary-prayer | word_digit_eq | `win2010` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| petitionary-prayer | word_digit_eq | `fall2011` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phenomenal-intentionality | doubled_word | `Dogs dogs` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| phenomenal-intentionality | doubled_word | `dog dog` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| phenomenal-intentionality | doubled_word | `PIT ⏎⏎ ⏎PIT` | false_positive | C | 标题／图注接正文，非衍字 |
| phenomenal-intentionality | doubled_word | `Thoughts ⏎⏎ ⏎Thoughts` | false_positive | C | 标题／图注接正文，非衍字 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenal-intentionality | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phenomenology | doubled_word | `Phenomenology ⏎⏎ ⏎⏎Phenomenology` | false_positive | C | 标题／图注接正文，非衍字 |
| phenomenology-mg | word_digit_eq | `spr2020` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-bio-latin-america | word_digit_eq | `win2016` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-bio-latin-america | word_digit_eq | `sum2018` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-bio-latin-america | word_digit_eq | `spr2018` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-bio-latin-america | word_digit_eq | `spr2022` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-bio-latin-america | word_digit_eq | `spr2020` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-bio-latin-america | word_digit_eq | `sum2020` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-bio-latin-america | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phil-bio-latin-america | comma_no_space | `b,c` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| phil-multimodallogic | word_digit_eq | `win2016` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-multimodallogic | word_digit_eq | `spr2018` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-multimodallogic | word_digit_eq | `fall2018` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-multimodallogic | word_digit_eq | `sum2018` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-multimodallogic | word_digit_eq | `sum2017` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-multimodallogic | word_digit_eq | `spr2019` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-multimodallogic | doubled_word | `and   ⏎ ⏎ ⏎⏎ ⏎and` | false_positive | A | 公式内词语并列，非衍字 |
| phil-science-latin-america | word_digit_eq | `win2016` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-science-latin-america | word_digit_eq | `arg2017` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| phil-science-latin-america | word_digit_eq | `em1982` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| phil-science-latin-america | word_digit_eq | `bf00183068` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| phil-science-latin-america | word_digit_eq | `spr2019` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phil-science-latin-america | word_digit_eq | `fall2023` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| philanthropy | word_digit_eq | `fall2023` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| philo | doubled_word | `see see` | true_defect | — | 词语重复，疑衍字 |
| philo-larissa | word_digit_eq | `fall2020` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| philo-larissa | word_digit_eq | `fall2008` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| philo-larissa | digit_for_letter | `90s` | false_positive | B | 年代数字缩写，规范用法 |
| philo-larissa | digit_for_letter | `90s` | false_positive | B | 年代数字缩写，规范用法 |
| philo-larissa | digit_for_letter | `130s` | false_positive | B | 年代数字缩写，规范用法 |
| philo-larissa | digit_for_letter | `130s` | false_positive | B | 年代数字缩写，规范用法 |
| philo-larissa | digit_for_letter | `90s` | false_positive | B | 年代数字缩写，规范用法 |
| philo-larissa | digit_for_letter | `90s` | false_positive | B | 年代数字缩写，规范用法 |
| philo-larissa | digit_for_letter | `80s` | false_positive | B | 年代数字缩写，规范用法 |
| philodemus | digit_for_letter | `70s` | false_positive | B | 年代数字缩写，规范用法 |
| philodemus | digit_for_letter | `90s` | false_positive | B | 年代数字缩写，规范用法 |
| philodemus | digit_for_letter | `30s` | false_positive | B | 年代数字缩写，规范用法 |
| philolaus | digit_for_letter | `380s` | false_positive | B | 年代数字缩写，规范用法 |
| philolaus | digit_for_letter | `400s` | false_positive | B | 年代数字缩写，规范用法 |
| philolaus | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| philoponus | digit_for_letter | `530s` | false_positive | B | 年代数字缩写，规范用法 |
| philoponus | digit_for_letter | `530s` | false_positive | B | 年代数字缩写，规范用法 |
| philoponus | digit_for_letter | `530s` | false_positive | B | 年代数字缩写，规范用法 |
| philoponus | pp_no_space | `pp.4` | true_defect | — | pp. 后缺空格 |
| philosophy-chile | doubled_word | `Acknowledgments ⏎⏎ ⏎Acknowledgments` | false_positive | C | 标题／图注接正文，非衍字 |
| philosophy-mathematics | doubled_word | `Intuitionism  ⏎⏎ ⏎Intuitionism` | false_positive | C | 标题／图注接正文，非衍字 |
| philosophy-religion | doubled_word | `arguments ⏎⏎ ⏎Arguments` | false_positive | C | 标题／图注接正文，非衍字 |
| phylogenetic-inference | word_digit_eq | `sum2019` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| phylogenetic-inference | doubled_word | `than⏎than` | true_defect | — | 词语重复，疑衍字 |
| phylogenetic-inference | doubled_word | `Parsimony ⏎⏎ ⏎Parsimony` | false_positive | C | 标题／图注接正文，非衍字 |
| phylogenetic-inference | doubled_word | `than than` | true_defect | — | 词语重复，疑衍字 |
| phylogenetic-inference | doubled_word | `PhyloCode  ⏎⏎ ⏎  PhyloCode` | false_positive | C | 标题／图注接正文，非衍字 |
| phylogenetic-inference | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| physicalism | word_digit_eq | `physical1` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| physicalism | doubled_word | `one one` | true_defect | — | 词语重复，疑衍字 |
| physics-Rpcc | word_digit_eq | `fall2010` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| physics-Rpcc | doubled_word | `time time` | true_defect | — | 词语重复，疑衍字 |
| physics-Rpcc | doubled_word | `and   and` | false_positive | A | 公式内词语并列，非衍字 |
| physics-Rpcc | doubled_word | `common  common` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| physics-Rpcc | doubled_word | `Common Common` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| physics-Rpcc | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| physics-Rpcc | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| physics-interrelate | word_digit_eq | `win2023` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| physics-structuralism | word_digit_eq | `action=reaction` | false_positive | A | URL 查询串／引文公式，非 typo |
| plato | digit_for_letter | `420s` | false_positive | B | 年代数字缩写，规范用法 |
| plato-cratylus | word_digit_eq | `spr2023` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| plato-ethics | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| plato-ethics | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| plato-ethics | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| plato-ethics-politics | doubled_word | `just just` | true_defect | — | 词语重复，疑衍字 |
| plato-laws | word_digit_eq | `spr2019` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| plato-metaphysics | word_digit_eq | `ll5` | true_defect | — | 页码 115 误作 ll5（字母 l 代数字 1） |
| plato-metaphysics | doubled_word | `not⏎not` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| plato-metaphysics | doubled_word | `not⏎not` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| plato-metaphysics | doubled_word | `Epistemology  ⏎⏎ ⏎⏎Epistemology` | false_positive | C | 标题／图注接正文，非衍字 |
| plato-parmenides | word_digit_eq | `AppA1C` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA2C1` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA2C2` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA3C1` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA3C2` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA3C3` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA3C4` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA3C5` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA3C6` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA3C7` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA3C8` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA3C9` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA4C` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA5C1` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA5C2` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA5C3` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA5C4` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA5` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `AppA1` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plato-parmenides | word_digit_eq | `Man=The` | pending | — | 标题中等号是否为原文待查 |
| plato-parmenides | doubled_word | `are are` | false_positive | A | 公式内词语并列，非衍字 |
| plato-parmenides | doubled_word | `are are` | false_positive | A | 公式内词语并列，非衍字 |
| plato-parmenides | doubled_word | `are⏎are` | false_positive | A | 公式内词语并列，非衍字 |
| plato-parmenides | doubled_word | `are are` | false_positive | A | 公式内词语并列，非衍字 |
| plato-rhetoric | doubled_word | `Ion   ⏎⏎ ⏎Ion` | false_positive | C | 标题／图注接正文，非衍字 |
| plato-sophstate | comma_no_space | `s,m` | true_defect | — | 逗号后缺空格 |
| platonism | doubled_word | `Platonism ⏎⏎ ⏎ Platonism` | false_positive | C | 标题／图注接正文，非衍字 |
| platonism | doubled_word | `Conceptualism ⏎⏎ ⏎ Conceptualism` | false_positive | C | 标题／图注接正文，非衍字 |
| platonism | doubled_word | `Nominalism ⏎⏎ ⏎ Nominalism` | false_positive | C | 标题／图注接正文，非衍字 |
| platonism | doubled_word | `one⏎one` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| platonism-mathematics | doubled_word | `Truth ⏎⏎ ⏎ Truth` | false_positive | C | 标题／图注接正文，非衍字 |
| pleasure | word_digit_eq | `spr2013` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| pleasure | word_digit_eq | `win2003` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| pleasure | word_digit_eq | `fall2014` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| pleasure | word_digit_eq | `win2014` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| pleasure | word_digit_eq | `spr2015` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| pleasure | word_digit_eq | `fall2011` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| pleasure | doubled_word | `from from` | true_defect | — | 词语重复，疑衍字 |
| pleasure | punct_run | `..` | true_defect | — | 句点重复（66ff..） |
| plotinus | word_digit_eq | `fall2024` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| plural-quant | word_digit_eq | `ex2prime` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plural-quant | word_digit_eq | `ex3pprime` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| plutarch | word_digit_eq | `spr2014` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| plutarch | doubled_word | `for for` | true_defect | — | 词语重复，疑衍字 |
| plutarch | punct_run | `,,` | true_defect | — | 双逗号（,,） |
| pm-notation | doubled_word | `than than` | true_defect | — | 词语重复，疑衍字 |
| pm-notation | doubled_word | `and   and` | false_positive | A | 公式内词语并列，非衍字 |
| pm-notation | digit_for_letter | `0s` | false_positive | B | 二进制位序列，非年代缩写 |
| pm-notation | digit_for_letter | `1s` | false_positive | B | 二进制位序列，非年代缩写 |
| poincare | word_digit_eq | `win2012` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| poincare | word_digit_eq | `sum2009` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| poincare | word_digit_eq | `sum2011` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| poincare | word_digit_eq | `win2009` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| poincare | doubled_word | `two two` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| political-obligation | pp_no_space | `pp.2` | true_defect | — | pp. 后缺空格 |
| political-obligation | pp_no_space | `pp.1` | true_defect | — | pp. 后缺空格 |
| political-representation | word_digit_eq | `fall2024` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| political-representation | doubled_word | `Debates ⏎⏎ ⏎Debates` | false_positive | C | 标题／图注接正文，非衍字 |
| political-representation | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| polqar | word_digit_eq | `id=23604` | false_positive | A | URL 查询串／引文公式，非 typo |
| pomponazzi | word_digit_eq | `fall2017` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| population-genetics | word_digit_eq | `fall2021` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| population-genetics | word_digit_eq | `sum2009` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| population-genetics | word_digit_eq | `spr2022` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| population-genetics | word_digit_eq | `fall2022` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| population-genetics | word_digit_eq | `fall2019` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| population-genetics | word_digit_eq | `spr2005` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| population-genetics | doubled_word | `Migration  ⏎⏎ ⏎Migration` | false_positive | C | 标题／图注接正文，非衍字 |
| population-genetics | doubled_word | `and   and` | false_positive | A | 公式内词语并列，非衍字 |
| population-genetics | digit_for_letter | `30s` | false_positive | B | 年代数字缩写，规范用法 |
| porphyry | word_digit_eq | `fall2026` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| porphyry | digit_for_letter | `240s` | false_positive | B | 年代数字缩写，规范用法 |
| possibilism-actualism | word_digit_eq | `Id1` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| possibilism-actualism | word_digit_eq | `Id2` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| possibilism-actualism | word_digit_eq | `spr2018` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| possibilism-actualism | word_digit_eq | `spr2022` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| possibilism-actualism | word_digit_eq | `win2017` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| possible-objects | word_digit_eq | `und1Psychologie` | true_defect | — | 书名中混入数字 1 |
| possible-objects | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | doubled_word | `the  ⏎the` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| possible-worlds | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| postmodernism | doubled_word | `Hyperreality  ⏎⏎  Hyperreality` | false_positive | C | 标题／图注接正文，非衍字 |
| postmodernism | doubled_word | `Hermeneutics  ⏎⏎  Hermeneutics` | false_positive | C | 标题／图注接正文，非衍字 |
| practical-reason-action | doubled_word | `the the` | true_defect | — | 词语重复，疑衍字 |
| practical-reason-action | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| practical-reason-action | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| practical-reason-med | word_digit_eq | `spr2021` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| pragmatism | doubled_word | `Pragmatism  ⏎⏎ ⏎Pragmatism` | false_positive | C | 标题／图注接正文，非衍字 |
| pragmatism | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| pragmatism | punct_run | `..` | true_defect | — | 句点重复（Burks, A..） |
| prediction-accommodation | pp_no_space | `pp.5` | true_defect | — | pp. 后缺空格 |
| prediction-accommodation | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| preferences | doubled_word | `for   for` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| preferences | punct_run | `..` | true_defect | — | 句点重复（Inc..） |
| presocratics | word_digit_eq | `DkA39` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| presocratics | word_digit_eq | `DKB49a` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| presocratics | word_digit_eq | `LMD65a` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| presocratics | word_digit_eq | `DKB91a` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| presocratics | word_digit_eq | `LM20D13a` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| presocratics | word_digit_eq | `LM20D12a` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| presocratics | word_digit_eq | `LM25DD29b` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| presocratics | word_digit_eq | `DK59B21a` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| presocratics | word_digit_eq | `LM44D58a` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| presocratics | doubled_word | `from from` | true_defect | — | 词语重复，疑衍字 |
| presocratics | doubled_word | `from from` | true_defect | — | 词语重复，疑衍字 |
| presocratics | doubled_word | `are are` | false_positive | A | 公式内词语并列，非衍字 |
| presupposition | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| presupposition | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| presupposition | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| price | word_digit_eq | `sum2015` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| price | word_digit_eq | `win2017` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| principia-mathematica | doubled_word | `what what` | true_defect | — | 词语重复，疑衍字 |
| principia-mathematica | doubled_word | `Exponentiation ⏎⏎ ⏎Exponentiation` | false_positive | C | 标题／图注接正文，非衍字 |
| principia-mathematica | doubled_word | `Measurement ⏎⏎ ⏎Measurement` | false_positive | C | 标题／图注接正文，非衍字 |
| principle-beneficence | word_digit_eq | `win2017` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| principle-beneficence | word_digit_eq | `fall2017` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| principle-beneficence | word_digit_eq | `vol3` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| principle-beneficence | word_digit_eq | `iss1` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| principle-beneficence | doubled_word | `Paternalism ⏎ ⏎⏎Paternalism` | false_positive | C | 标题／图注接正文，非衍字 |
| principle-beneficence | punct_run | `..` | true_defect | — | 句点重复（357–83..） |
| prior | doubled_word | `present   present` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prior | doubled_word | `future   future` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prior | doubled_word | `present   present` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prior | doubled_word | `Kripke ⏎ ⏎⏎Kripke` | false_positive | C | 标题／图注接正文，非衍字 |
| prior | doubled_word | `Prior Prior` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prioritarianism | word_digit_eq | `win2023` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| prioritarianism | doubled_word | `Yes ⏎   Yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prioritarianism | doubled_word | `Yes ⏎   Yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prioritarianism | doubled_word | `Yes ⏎   Yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prioritarianism | doubled_word | `Yes ⏎   Yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prioritarianism | doubled_word | `Outcome    ⏎  Outcome` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prioritarianism | doubled_word | `Outcome    ⏎  Outcome` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prioritarianism | doubled_word | `Yes ⏎   Yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prioritarianism | doubled_word | `Yes ⏎   Yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prioritarianism | doubled_word | `Yes ⏎   Yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prioritarianism | doubled_word | `Yes ⏎   Yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prioritarianism | doubled_word | `Yes ⏎   Yes` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| prisoner-dilemma | word_digit_eq | `PD3a` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| prisoner-dilemma | word_digit_eq | `PD3b` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| prisoner-dilemma | word_digit_eq | `PD3c` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| prisoner-dilemma | word_digit_eq | `pp3` | true_defect | — | pp. 后缺句点与空格 |
| prisoner-dilemma | doubled_word | `rather rather` | true_defect | — | 词语重复，疑衍字 |
| prisoner-dilemma | doubled_word | `and   and` | false_positive | A | 公式内词语并列，非衍字 |
| prisoner-dilemma | doubled_word | `and  ⏎and` | false_positive | A | 公式内词语并列，非衍字 |
| prisoner-dilemma | doubled_word | `and   and` | false_positive | A | 公式内词语并列，非衍字 |
| prisoner-dilemma | doubled_word | `from from` | true_defect | — | 词语重复，疑衍字 |
| prisoner-dilemma | doubled_word | `and   and` | false_positive | A | 公式内词语并列，非衍字 |
| prisoner-dilemma | doubled_word | `Miser Miser` | true_defect | — | 词语重复，疑衍字 |
| privacy-health | word_digit_eq | `lsae028` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| privacy-health | word_digit_eq | `zrad063` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| privacy-health | word_digit_eq | `fall2026` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| privacy-health | doubled_word | `for for` | true_defect | — | 词语重复，疑衍字 |
| privacy-health | doubled_word | `Solitude ⏎⏎ ⏎Solitude` | false_positive | C | 标题／图注接正文，非衍字 |
| privacy-health | doubled_word | `Privacy ⏎⏎ ⏎Privacy` | false_positive | C | 标题／图注接正文，非衍字 |
| probability-interpret | doubled_word | `utilities ⏎⏎ ⏎Utilities` | false_positive | C | 标题／图注接正文，非衍字 |
| probability-interpret | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| probability-interpret | punct_run | `..` | true_defect | — | 句点重复（A. A..） |
| probability-interpret | punct_run | `..` | true_defect | — | 句点重复（Online ..） |
| probability-medieval-renaissance | word_digit_eq | `win2012` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| probability-medieval-renaissance | word_digit_eq | `spr2016` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| probability-medieval-renaissance | doubled_word | `Probabilis   ⏎⏎ ⏎ Probabilis` | false_positive | C | 标题／图注接正文，非衍字 |
| probability-medieval-renaissance | doubled_word | `century century` | true_defect | — | 词语重复，疑衍字 |
| problem-of-many | word_digit_eq | `win2013` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| problem-of-many | doubled_word | `Many Many` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| process-philosophy | word_digit_eq | `sum2012` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| process-philosophy | pp_no_space | `pp.4` | true_defect | — | pp. 后缺空格 |
| process-philosophy | comma_no_space | `s,a` | true_defect | — | 逗号后缺空格 |
| process-philosophy | comma_no_space | `s,a` | true_defect | — | 逗号后缺空格 |
| promises | word_digit_eq | `pqw041` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| promises | doubled_word | `Conventionalism ⏎⏎ ⏎Conventionalism` | false_positive | C | 标题／图注接正文，非衍字 |
| promises | doubled_word | `Assurance ⏎⏎ ⏎Assurance` | false_positive | C | 标题／图注接正文，非衍字 |
| promises | doubled_word | `Consequentialism ⏎⏎ ⏎Consequentialism` | false_positive | C | 标题／图注接正文，非衍字 |
| promises | doubled_word | `Game Game` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| promises | pp_no_space | `pp.5` | true_defect | — | pp. 后缺空格 |
| proof-theoretic-semantics | doubled_word | `Springer Springer` | true_defect | — | 词语重复，疑衍字 |
| proof-theoretic-semantics | doubled_word | `General General` | false_positive | A | 非正文重复（公式／列表／转写），非衍字 |
| proof-theory | word_digit_eq | `Id2` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| proof-theory | word_digit_eq | `Id1` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| proof-theory | word_digit_eq | `fall2007` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| proof-theory | doubled_word | `and   and` | false_positive | A | 公式内词语并列，非衍字 |
| proof-theory | doubled_word | `are are` | true_defect | — | 词语重复，疑衍字 |
| proof-theory | doubled_word | `and and` | true_defect | — | 词语重复，疑衍字 |
| proof-theory | punct_run | `..` | true_defect | — | 句点重复（Wiksell..） |
| proof-theory-development | doubled_word | `proof  ⏎    ⏎ ⏎⏎Proof` | false_positive | C | 标题／图注接正文，非衍字 |
| prop-attitude-reports | word_digit_eq | `fall2005` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| prop-attitude-reports | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| prop-attitude-reports | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| prop-attitude-reports | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| prop-attitude-reports | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| prop-attitude-reports | punct_run | `..` | true_defect | — | 句点重复（etc..） |
| prop-attitude-reports | punct_run | `..` | true_defect | — | 句点重复（etc..） |
| prop-attitude-reports | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| properties | doubled_word | `Properties ⏎⏎ ⏎Properties` | false_positive | C | 标题／图注接正文，非衍字 |
| properties | doubled_word | `Properties ⏎⏎ ⏎Properties` | false_positive | C | 标题／图注接正文，非衍字 |
| properties | doubled_word | `and    and` | false_positive | A | 公式内词语并列，非衍字 |
| properties | doubled_word | `and   and` | false_positive | A | 公式内词语并列，非衍字 |
| properties | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| properties-emergent | word_digit_eq | `sum2020` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| properties-emergent | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| properties-emergent | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| propositional-function | doubled_word | `section⏎  section` | true_defect | — | 词语重复，疑衍字 |
| propositions | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| propositions-singular | word_digit_eq | `sum2005` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| propositions-singular | punct_run | `..` | true_defect | — | 句点重复（etc..） |
| propositions-singular | punct_run | `..` | true_defect | — | 句点重复（etc..） |
| propositions-singular | punct_run | `..` | true_defect | — | 句点重复（197–231..） |
| protagoras | doubled_word | `Protagoras  Protagoras` | true_defect | — | 词语重复，疑衍字 |
| protagoras | digit_for_letter | `490s` | false_positive | B | 年代数字缩写，规范用法 |
| pseudo-science | doubled_word | `can can` | true_defect | — | 词语重复，疑衍字 |
| psychiatry | doubled_word | `have have` | true_defect | — | 词语重复，疑衍字 |
| psychiatry | punct_run | `..` | true_defect | — | 句点重复（631–639..） |
| psychology-normative-cognition | word_digit_eq | `win2018` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| psychology-normative-cognition | word_digit_eq | `win2023` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| psychology-normative-cognition | word_digit_eq | `spr2020` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| psychology-normative-cognition | word_digit_eq | `eabg5902` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| psychology-normative-cognition | word_digit_eq | `sum2022` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| psychology-normative-cognition | word_digit_eq | `sum2024` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| psychology-normative-cognition | word_digit_eq | `eaau5141` | false_positive | A | DOI／文章编号／URL 片段，非正文 typo |
| psychology-normative-cognition | comma_no_space | `a,b` | false_positive | B | 引用年份复数（如 2023a,b），非缺空格 |
| psychotherapy | doubled_word | `common common` | true_defect | — | 词语重复，疑衍字 |
| psychotherapy | doubled_word | `the the` | true_defect | — | 词语重复，疑衍字 |
| public-goods | doubled_word | `Externalities ⏎⏎ ⏎Externalities` | false_positive | C | 标题／图注接正文，非衍字 |
| public-reason | word_digit_eq | `fall2021` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | word_digit_eq | `spr2016` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | word_digit_eq | `spr2015` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | word_digit_eq | `spr2017` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | word_digit_eq | `spr2013` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | word_digit_eq | `fall2018` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | word_digit_eq | `win2005` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | word_digit_eq | `spr2018` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | word_digit_eq | `sum2018` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | word_digit_eq | `fall2017` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | word_digit_eq | `sum2019` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | word_digit_eq | `sum2017` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | word_digit_eq | `win2016` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | word_digit_eq | `win2018` | false_positive | A | 存档 URL 片段（archives/<season><year>） |
| publichealth-ethics | pp_no_space | `pp.1` | true_defect | — | pp. 后缺空格 |
| pufendorf | doubled_word | `the the` | true_defect | — | 词语重复，疑衍字 |
| pythagoras | punct_run | `..` | false_positive | D | 省略号／引文省略，非 typo |
| pythagoreanism | word_digit_eq | `Sachs1917` | true_defect | — | 作者与年份之间缺空格 |
| pythagoreanism | doubled_word | `Women  ⏎⏎ ⏎Women` | false_positive | C | 标题／图注接正文，非衍字 |
| pythagoreanism | doubled_word | `Neopythagoreanism  ⏎⏎ ⏎Neopythagoreanism` | false_positive | C | 标题／图注接正文，非衍字 |
| pythagoreanism | doubled_word | `than than` | true_defect | — | 词语重复，疑衍字 |
| pythagoreanism | digit_for_letter | `70s` | false_positive | B | 年代数字缩写，规范用法 |
| pythagoreanism | comma_no_space | `r,a` | true_defect | — | 逗号后缺空格 |

## 4 结论

- P 组 164 件全覆盖；候选 467，真缺陷 72，误报 394，待考 1；误报率（误报/已定性）＝84.55%。
- 真缺陷只登记，不改勘误表／补丁池；由主会话按文字层／格式层统一路由。
