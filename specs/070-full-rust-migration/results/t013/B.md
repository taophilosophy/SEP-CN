# T013 B 组报告

- 会话：pc6-t013-b-20261201 ｜ 时间：2026-12-01T10:55:17Z ｜ 来源：`raw/B.json`
- 范围：63 件（B 组）；typo 候选 158 条
- 判定口径：`rules/11` §5.3 A–E＋ADR-0105；真缺陷只记录，不改勘误表／补丁池

## 1 总览

| 件数 | 候选 | 真缺陷 | 误报 | 待考 | 误报率（误报/(真+误)） |
| ----: | ----: | ----: | ----: | ----: | ----: |
| 63 | 158 | 42 | 115 | 1 | 73.2% |

## 2 按 kind

| kind | 候选 | 真缺陷 | 误报 | 待考 |
| ---- | ----: | ----: | ----: | ----: |
| comma_no_space | 15 | 4 | 11 | 0 |
| digit_for_letter | 18 | 0 | 18 | 0 |
| doubled_word | 53 | 13 | 39 | 1 |
| pp_no_space | 4 | 4 | 0 | 0 |
| punct_run | 38 | 19 | 19 | 0 |
| word_digit_eq | 30 | 2 | 28 | 0 |

## 3 真缺陷（42）

| # | slug | kind | token | 理由 |
| ----: | ---- | ---- | ---- | ---- |
| 5 | bayle | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 10 | behaviorism | comma_no_space | `t,c` | 逗号后缺空格 |
| 12 | belief | doubled_word | `stored stored` | stored 重复，疑衍字 |
| 26 | bell-theorem | word_digit_eq | `duel1istes` | 数字 1 误作字母 l（duellistes） |
| 28 | bell-theorem | doubled_word | `inequality inequality` | inequality 重复，疑衍字 |
| 32 | bell-theorem | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 33 | bell-theorem | punct_run | `..` | 省略号后多余句点，标点错位 |
| 34 | bell-theorem | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 36 | benjamin | doubled_word | `Review Review` | 期刊名后重复 Review |
| 37 | bergson | comma_no_space | `d,w` | 逗号后缺空格 |
| 39 | berlin | doubled_word | `when when` | when 重复 |
| 40 | berlin | doubled_word | `the⏎  The` | 冠词 the/The 重复 |
| 46 | biodiversity | doubled_word | `available available` | available 重复 |
| 61 | biology-individual | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 67 | biomedicine | pp_no_space | `pp.1` | pp. 与页码之间缺空格 |
| 69 | biomedicine | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 70 | biomedicine | punct_run | `,,` | 逗号连串，应为单逗号 |
| 71 | biomedicine | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 72 | black-reparations | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 73 | black-reparations | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 74 | black-reparations | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 75 | black-reparations | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 76 | black-reparations | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 77 | bodin | punct_run | `,,` | 逗号连串，应为单逗号 |
| 85 | boole | pp_no_space | `pp.6` | pp. 与页码之间缺空格 |
| 93 | bosanquet | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 94 | bosanquet | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 95 | bosanquet | punct_run | `..` | 缩写/句末句点重复，标点连串 |
| 96 | boundary | doubled_word | `the The` | Proceedings of the The… 冠词重复 |
| 111 | bradley-moral | word_digit_eq | `Volume11` | 卷号 Volume 与 11 之间缺空格 |
| 112 | bradley-moral | doubled_word | `moral moral` | moral 重复 |
| 115 | bradley-regress | punct_run | `,,` | 逗号连串，应为单逗号 |
| 121 | brentano | doubled_word | `like like` | like 重复 |
| 129 | brentano-judgement | doubled_word | `mental mental` | mental 重复 |
| 131 | brouwer | pp_no_space | `pp.3` | pp. 与页码之间缺空格 |
| 132 | brouwer | pp_no_space | `pp.4` | pp. 与页码之间缺空格 |
| 136 | bruno | doubled_word | `about about` | about 重复 |
| 152 | buddhism-tiantai | comma_no_space | `e,g` | 拉丁缩写误写（应为 e.g./i.e.） |
| 153 | buddhism-tiantai | comma_no_space | `i,e` | 拉丁缩写误写（应为 e.g./i.e.） |
| 154 | buridan | doubled_word | `not not` | 否定词 not 重复，语义矛盾 |
| 155 | buridan | doubled_word | `showing⏎showing` | showing 重复 |
| 158 | byzantine-philosophy | punct_run | `..` | 缩写/句末句点重复，标点连串 |

## 4 待考（1）

| # | slug | kind | token | 待查事项 |
| ----: | ---- | ---- | ---- | ---- |
| 35 | benjamin | doubled_word | `mysticism mysticism` | 引文内重复，需核 Brecht《Workbook》德文原文/英译底本；暂不判 |

## 5 误报（115）

| # | slug | kind | token | 类 | 理由 |
| ----: | ---- | ---- | ---- | ---- | ---- |
| 1 | baudrillard | digit_for_letter | `60s` | B | 年代/数字序列缩写，非 typo |
| 2 | bayes-theorem | word_digit_eq | `sum2003` | A | 存档 URL 片段（archives/<season><year>） |
| 3 | bayes-theorem | word_digit_eq | `fall2001` | A | 存档 URL 片段（archives/<season><year>） |
| 4 | bayes-theorem | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 6 | beardsley-aesthetics | doubled_word | `are are` | C | 存在句 What there are are 为合法结构 |
| 7 | beauty | digit_for_letter | `90s` | B | 年代/数字序列缩写，非 typo |
| 8 | beauvoir | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 9 | behaviorism | doubled_word | `Behaviorism ⏎⏎ ⏎Behaviorism` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 11 | belief | doubled_word | `Interpretationism ⏎⏎ ⏎Interpretationism` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 13 | belief-merging | word_digit_eq | `sum2010` | A | 存档 URL 片段（archives/<season><year>） |
| 14 | belief-merging | word_digit_eq | `fall2011` | A | 存档 URL 片段（archives/<season><year>） |
| 15 | belief-merging | word_digit_eq | `win2013` | A | 存档 URL 片段（archives/<season><year>） |
| 16 | belief-merging | word_digit_eq | `win2014` | A | 存档 URL 片段（archives/<season><year>） |
| 17 | belief-merging | word_digit_eq | `spr2011` | A | 存档 URL 片段（archives/<season><year>） |
| 18 | belief-merging | doubled_word | `True  ⏎   True` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 19 | belief-merging | doubled_word | `False  ⏎   False` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 20 | belief-merging | doubled_word | `True  ⏎    True` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 21 | belief-merging | doubled_word | `and⏎  and` | C | 数学变量占位，非重复抄写 |
| 22 | belief-merging | doubled_word | `and⏎  and` | C | 数学变量占位，非重复抄写 |
| 23 | belief-merging | digit_for_letter | `65s` | B | 年代/数字序列缩写，非 typo |
| 24 | belief-merging | digit_for_letter | `65s` | B | 年代/数字序列缩写，非 typo |
| 25 | belief-merging | digit_for_letter | `65s` | B | 年代/数字序列缩写，非 typo |
| 27 | bell-theorem | doubled_word | `and⏎  and` | C | 数学变量占位，非重复抄写 |
| 29 | bell-theorem | doubled_word | `common⏎common` | C | 标题 Common-causes… common common-causes 为原文修辞 |
| 30 | bell-theorem | comma_no_space | `a,b` | B | 引文年份后缀（如 1984a,b），非 typo |
| 31 | bell-theorem | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 38 | berlin | doubled_word | `Berlin ⏎⏎ ⏎Berlin` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 41 | biodiversity | word_digit_eq | `win2016` | A | 存档 URL 片段（archives/<season><year>） |
| 42 | biodiversity | word_digit_eq | `art40` | B | 期刊文章号/基因名等规范写法 |
| 43 | biodiversity | word_digit_eq | `sup1` | B | 期刊文章号/基因名等规范写法 |
| 44 | biodiversity | word_digit_eq | `fall2019` | A | 存档 URL 片段（archives/<season><year>） |
| 45 | biodiversity | word_digit_eq | `art39` | B | 期刊文章号/基因名等规范写法 |
| 47 | biodiversity | comma_no_space | `b,c` | B | 引文年份后缀（如 1984a,b），非 typo |
| 48 | bioethics-latin-america | doubled_word | `Cabrera Cabrera` | C | 西班牙语双姓，非重复抄写 |
| 49 | bioethics-latin-america | doubled_word | `Cabrera Cabrera` | C | 西班牙语双姓，非重复抄写 |
| 50 | bioethics-latin-america | digit_for_letter | `70s` | B | 年代/数字序列缩写，非 typo |
| 51 | bioethics-latin-america | digit_for_letter | `90s` | B | 年代/数字序列缩写，非 typo |
| 52 | bioethics-moral-reasoning | word_digit_eq | `phab027` | A | URL/DOI/标识符片段 |
| 53 | bioethics-moral-reasoning | word_digit_eq | `fall2020` | A | 存档 URL 片段（archives/<season><year>） |
| 54 | biology-developmental | word_digit_eq | `Nkx2` | B | 期刊文章号/基因名等规范写法 |
| 55 | biology-developmental | word_digit_eq | `dev196519` | B | 期刊文章号/基因名等规范写法 |
| 56 | biology-developmental | word_digit_eq | `dev175448` | B | 期刊文章号/基因名等规范写法 |
| 57 | biology-developmental | word_digit_eq | `dev204605` | B | 期刊文章号/基因名等规范写法 |
| 58 | biology-developmental | word_digit_eq | `id=10` | A | URL/DOI/标识符片段 |
| 59 | biology-developmental | doubled_word | `aka Aka` | C | 作者用户名 aka Aka |
| 60 | biology-experiment | digit_for_letter | `40s` | B | 年代/数字序列缩写，非 typo |
| 62 | biology-philosophy | doubled_word | `Online  ⏎  ⏎⏎   Online` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 63 | biomedicine | word_digit_eq | `win2025` | A | 存档 URL 片段（archives/<season><year>） |
| 64 | biomedicine | doubled_word | `biomedicine ⏎⏎ ⏎Biomedicine` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 65 | biomedicine | doubled_word | `Biomedicine ⏎⏎ ⏎Biomedicine` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 66 | biomedicine | doubled_word | `biomedicine ⏎⏎ ⏎Biomedicine` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 68 | biomedicine | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 78 | bolzano | doubled_word | `has⏎  has` | C | 数学结构 [[A has b] has non-truth]，非重复抄写 |
| 79 | bolzano | doubled_word | `Judgments  ⏎⏎ ⏎Judgments` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 80 | boolalg-math | doubled_word | `and   and` | C | 数学变量占位，非重复抄写 |
| 81 | boole | digit_for_letter | `0s` | B | 年代/数字序列缩写，非 typo |
| 82 | boole | digit_for_letter | `1s` | B | 年代/数字序列缩写，非 typo |
| 83 | boole | digit_for_letter | `0s` | B | 年代/数字序列缩写，非 typo |
| 84 | boole | digit_for_letter | `1s` | B | 年代/数字序列缩写，非 typo |
| 86 | boole | comma_no_space | `x,y` | C | 数学变量列表，非 typo |
| 87 | boole | comma_no_space | `a,b` | C | 数学变量列表，非 typo |
| 88 | boole | comma_no_space | `c,d` | C | 数学变量列表，非 typo |
| 89 | boole | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 90 | bosanquet | digit_for_letter | `60s` | B | 年代/数字序列缩写，非 typo |
| 91 | bosanquet | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 92 | bosanquet | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 97 | boundary | comma_no_space | `a,b` | B | 引文年份后缀（如 1984a,b），非 typo |
| 98 | boundary | comma_no_space | `a,b` | B | 引文年份后缀（如 1984a,b），非 typo |
| 99 | boundary | comma_no_space | `a,b` | B | 引文年份后缀（如 1984a,b），非 typo |
| 100 | bounded-rationality | word_digit_eq | `spr2014` | A | 存档 URL 片段（archives/<season><year>） |
| 101 | bounded-rationality | word_digit_eq | `ab0850` | A | URL/DOI/标识符片段 |
| 102 | bounded-rationality | doubled_word | `Satisficing ⏎⏎ ⏎Satisficing` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 103 | bounded-rationality | doubled_word | `Heuristics ⏎⏎ ⏎Heuristics` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 104 | boyle | doubled_word | `and   and` | C | 数学变量占位，非重复抄写 |
| 105 | boyle | doubled_word | `Miracles ⏎⏎ ⏎Miracles` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 106 | boyle | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 107 | bradley | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 108 | bradley | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 109 | bradley | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 110 | bradley | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 113 | bradley-regress | word_digit_eq | `spr2017` | A | 存档 URL 片段（archives/<season><year>） |
| 114 | bradley-regress | word_digit_eq | `win2016` | A | 存档 URL 片段（archives/<season><year>） |
| 116 | branching-time | doubled_word | `and   and` | C | 数学变量占位，非重复抄写 |
| 117 | branching-time | doubled_word | `and   and` | C | 数学变量占位，非重复抄写 |
| 118 | branching-time | comma_no_space | `a,b` | B | 引文年份后缀（如 1984a,b），非 typo |
| 119 | branching-time | comma_no_space | `a,b` | B | 引文年份后缀（如 1984a,b），非 typo |
| 120 | branching-time | comma_no_space | `a,b` | B | 引文年份后缀（如 1984a,b），非 typo |
| 122 | brentano | doubled_word | `Brentano  ⏎⏎ ⏎Brentano` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 123 | brentano | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 124 | brentano | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 125 | brentano | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 126 | brentano | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 127 | brentano | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 128 | brentano-judgement | word_digit_eq | `sum2017` | A | 存档 URL 片段（archives/<season><year>） |
| 130 | brouwer | doubled_word | `Brouwer ⏎⏎ Brouwer` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 133 | brouwer | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 134 | bruno | word_digit_eq | `rAw8thcZsgU` | A | URL/DOI/标识符片段 |
| 135 | bruno | doubled_word | `Mind ⏎   Mind` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 137 | bruno | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 138 | buber | word_digit_eq | `ctvbj7kb3` | A | URL/DOI/标识符片段 |
| 139 | buber | digit_for_letter | `60s` | B | 年代/数字序列缩写，非 typo |
| 140 | buber | digit_for_letter | `60s` | B | 年代/数字序列缩写，非 typo |
| 141 | buddhism-chan | doubled_word | `Chan  ⏎⏎ ⏎Chan` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 142 | buddhism-huayan | doubled_word | `Huayan ⏎⏎ ⏎Huayan` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 143 | buddhism-huayan | digit_for_letter | `640s` | B | 年代/数字序列缩写，非 typo |
| 144 | buddhism-tiantai | word_digit_eq | `Worlds=3000` | B | 表格数值表达式，非 typo |
| 145 | buddhism-tiantai | doubled_word | `facts facts` | C | Time makes facts facts 为有意哲学重复 |
| 146 | buddhism-tiantai | doubled_word | `Buddhahood ⏎   Buddhahood` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 147 | buddhism-tiantai | doubled_word | `Bodhisattva ⏎   Bodhisattva` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 148 | buddhism-tiantai | doubled_word | `Gods ⏎   Gods` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 149 | buddhism-tiantai | doubled_word | `Humans ⏎   Humans` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 150 | buddhism-tiantai | doubled_word | `Animals ⏎   Animals` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 151 | buddhism-tiantai | doubled_word | `Purgatories ⏎   Purgatories` | C | 标题/表格结构重复，经回原文确认非抄写错误 |
| 156 | byzantine-philosophy | digit_for_letter | `850s` | B | 年代/数字序列缩写，非 typo |
| 157 | byzantine-philosophy | digit_for_letter | `860s` | B | 年代/数字序列缩写，非 typo |

## 6 其他告警（非 typo 候选，不纳入噪声率，共 25 条）

| slug | 类 | 说明 |
| ---- | ---- | ---- |
| basing-epistemic | heading_skip | 标题层级跳档 h2→h4 |
| bauer | heading_skip | 标题层级跳档 h2→h4 |
| bayes-theorem | orphan_note | 无引用的 note/fn 定义 |
| beauvoir | heading_skip | 标题层级跳档 h2→h4 |
| belief | heading_skip | 标题层级跳档 h2→h4 |
| bergson | heading_skip | 标题层级跳档 h2→h4 |
| binarium | heading_skip | 标题层级跳档 h2→h4 |
| binarium | orphan_note | 无引用的 note/fn 定义 |
| biology-developmental | img_no_alt | img 缺 alt |
| biology-developmental | img_no_alt | img 缺 alt |
| bloch | heading_skip | 标题层级跳档 h2→h4 |
| boethius-dacia | heading_skip | 标题层级跳档 h2→h4 |
| bohr-correspondence | heading_skip | 标题层级跳档 h2→h4 |
| boolalg-math | heading_skip | 标题层级跳档 h2→h4 |
| boyle | heading_skip | 标题层级跳档 h2→h4 |
| bradley | heading_skip | 标题层级跳档 h2→h4 |
| bradley-moral | heading_skip | 标题层级跳档 h2→h4 |
| bradley-regress | heading_skip | 标题层级跳档 h2→h4 |
| brentano | heading_skip | 标题层级跳档 h2→h4 |
| bruno | heading_skip | 标题层级跳档 h2→h4 |
| buddhism-chan | heading_skip | 标题层级跳档 h2→h4 |
| buddhism-huayan | heading_skip | 标题层级跳档 h2→h4 |
| burke | heading_skip | 标题层级跳档 h2→h4 |
| burley | heading_skip | 标题层级跳档 h2→h4 |
| byzantine-philosophy | heading_skip | 标题层级跳档 h2→h4 |

## 7 证据

- 原始输出：`specs/070-full-rust-migration/results/t013/raw/B.json`
- 定性台账：`specs/070-full-rust-migration/results/t013/B.json`
- 源文件：`html/<slug>/index.html`（逐条证据见台账 `evidence` 字段）
- 规则：`rules/11` §5.3、`rules/adr/0105-源审计候选定性豁免清单与变更程序.md`
