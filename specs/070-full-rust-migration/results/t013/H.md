# T013 H 组报告

- 会话：pc6-t013-h-20261201 ｜ 时间：2026-12-01T12:00:59Z ｜ 来源：`raw/H.json`
- 范围：61 件（H 组）；typo 候选 135 条
- 判定口径：`rules/11` §5.3 A–E＋ADR-0105；真缺陷只记录，不改勘误表／补丁池

## 1 总览

| 件数 | 候选 | 真缺陷 | 误报 | 待考 | 误报率（误报/(真+误)） |
| ----: | ----: | ----: | ----: | ----: | ----: |
| 61 | 135 | 19 | 116 | 0 | 85.9% |

## 2 按 kind

| kind | 候选 | 真缺陷 | 误报 | 待考 |
| ---- | ----: | ----: | ----: | ----: |
| comma_no_space | 7 | 1 | 6 | 0 |
| digit_for_letter | 11 | 0 | 11 | 0 |
| doubled_word | 32 | 5 | 27 | 0 |
| pp_no_space | 1 | 1 | 0 | 0 |
| punct_run | 30 | 11 | 19 | 0 |
| word_digit_eq | 54 | 1 | 53 | 0 |

## 3 真缺陷（19）

| # | slug | kind | token | 理由 |
| ----: | ---- | ---- | ---- | ---- |
| 5 | habermas | punct_run | `,,` | 逗号连串，应为单逗号 |
| 12 | halevi | doubled_word | `the  The` | 冠词 the/The 重复 |
| 13 | hamann | word_digit_eq | `im18` | 德语 im 18. 之间缺空格（im18.） |
| 17 | han-dynasty | punct_run | `..` | 缩写/句末句点重复或标点连串 |
| 21 | health-disease | comma_no_space | `s,t` | 逗号后缺空格（Nevertheless,they） |
| 24 | heaven-hell | punct_run | `,,` | 逗号连串，应为单逗号 |
| 30 | hegel | doubled_word | `concept  concept` | concept 重复，句法不通 |
| 31 | hegel | punct_run | `..` | 缩写/句末句点重复或标点连串 |
| 35 | heidegger | punct_run | `..` | 缩写/句末句点重复或标点连串 |
| 40 | hempel | doubled_word | `Probability⏎Probability` | 文题后重复 Probability |
| 51 | herder | punct_run | `..` | 缩写/句末句点重复或标点连串 |
| 78 | hilbert-program | punct_run | `,,` | 逗号连串，应为单逗号 |
| 79 | hilbert-program | punct_run | `,,` | 逗号连串，应为单逗号 |
| 89 | holbach | punct_run | `..` | 缩写/句末句点重复或标点连串 |
| 107 | hume-freewill | doubled_word | `sections sections` | sections 重复 |
| 111 | hume-freewill | punct_run | `..` | 缩写/句末句点重复或标点连串 |
| 120 | humor | doubled_word | `developed developed` | developed 重复 |
| 128 | hutcheson | punct_run | `..` | 缩写/句末句点重复或标点连串 |
| 131 | hyperintensionality | pp_no_space | `pp.1` | pp. 与页码之间缺空格 |

## 4 待考（0）

无。

## 5 误报（116）

| # | slug | kind | token | 类 | 理由 |
| ----: | ---- | ---- | ---- | ---- | ---- |
| 1 | habermas | word_digit_eq | `sum2023` | A | 存档 URL 片段（archives/<season><year>） |
| 2 | habermas | doubled_word | `Discourse ⏎⏎ ⏎Discourse` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 3 | habermas | digit_for_letter | `80s` | B | 年代/数字序列缩写，非 typo |
| 4 | habermas | digit_for_letter | `90s` | B | 年代/数字序列缩写，非 typo |
| 6 | haecceitism | doubled_word | `Haecceitism  ⏎⏎ ⏎Haecceitism` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 7 | haecceitism | doubled_word | `Haecceitism  ⏎⏎ ⏎Haecceitism` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 8 | haecceitism | doubled_word | `Quidditism  ⏎⏎ ⏎Quidditism` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 9 | halevi | word_digit_eq | `sum2022` | A | 存档 URL 片段（archives/<season><year>） |
| 10 | halevi | word_digit_eq | `win2022` | A | 存档 URL 片段（archives/<season><year>） |
| 11 | halevi | word_digit_eq | `sum2026` | A | 存档 URL 片段（archives/<season><year>） |
| 14 | hamann | doubled_word | `Language ⏎⏎ ⏎Language` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 15 | hamann | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 16 | han-dynasty | doubled_word | `Cao Cao` | C | 人名 Cao Cao，非重复抄写 |
| 18 | harriet-mill | doubled_word | `Mill ⏎⏎ ⏎⏎ Mill` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 19 | hartshorne | doubled_word | `good good` | C | 引号内 good good 为冗余示例，非抄写错误 |
| 20 | health-disease | doubled_word | `Constructivism ⏎⏎ ⏎Constructivism` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 22 | heaven-hell | word_digit_eq | `win2012` | A | 存档 URL 片段（archives/<season><year>） |
| 23 | heaven-hell | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 25 | hedonism | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 26 | hedonism | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 27 | hedonism | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 28 | hedonism | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 29 | hedonism | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 32 | hegel | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 33 | heidegger | word_digit_eq | `sum2023` | A | 存档 URL 片段（archives/<season><year>） |
| 34 | heidegger | word_digit_eq | `win2024` | A | 存档 URL 片段（archives/<season><year>） |
| 36 | hempel | word_digit_eq | `win2020` | A | 存档 URL 片段（archives/<season><year>） |
| 37 | hempel | word_digit_eq | `fall2019` | A | 存档 URL 片段（archives/<season><year>） |
| 38 | hempel | word_digit_eq | `win2019` | A | 存档 URL 片段（archives/<season><year>） |
| 39 | hempel | word_digit_eq | `win2025` | A | 存档 URL 片段（archives/<season><year>） |
| 41 | hempel | digit_for_letter | `40s` | B | 年代/数字序列缩写，非 typo |
| 42 | hempel | digit_for_letter | `60s` | B | 年代/数字序列缩写，非 typo |
| 43 | hempel | comma_no_space | `a,b` | B | 引文年份后缀（如 2001a,b），非 typo |
| 44 | hempel | comma_no_space | `a,b` | B | 引文年份后缀（如 2001a,b），非 typo |
| 45 | henry-more | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 46 | henry-more | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 47 | heraclitus | doubled_word | `greater greater` | C | 译文有意重复 greater，对应希腊文 mezones/mezonas 修辞 |
| 48 | herder | doubled_word | `Philosophy  ⏎	  Philosophy` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 49 | herder | doubled_word | `Philosophy  ⏎	  Philosophy` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 50 | herder | doubled_word | `Philosophy  ⏎	  Philosophy` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 52 | heritability | digit_for_letter | `70s` | B | 年代/数字序列缩写，非 typo |
| 53 | heritability | digit_for_letter | `90s` | B | 年代/数字序列缩写，非 typo |
| 54 | hermann-helmholtz | digit_for_letter | `50s` | B | 年代/数字序列缩写，非 typo |
| 55 | hermann-lotze | doubled_word | `Panpsychism  ⏎⏎ ⏎Panpsychism` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 56 | hermann-lotze | doubled_word | `matter matter` | C | call matter matter 为合法表述 |
| 57 | hermeneutics | word_digit_eq | `fall2019` | A | 存档 URL 片段（archives/<season><year>） |
| 58 | hermeneutics | word_digit_eq | `fall2020` | A | 存档 URL 片段（archives/<season><year>） |
| 59 | hermeneutics | word_digit_eq | `sum2019` | A | 存档 URL 片段（archives/<season><year>） |
| 60 | hermeneutics | word_digit_eq | `proxy1` | A | URL/DOI/标识符片段 |
| 61 | hermeneutics | word_digit_eq | `rskey=6BvQhT` | A | URL/DOI/标识符片段 |
| 62 | hermeneutics | word_digit_eq | `result=1` | A | URL/DOI/标识符片段 |
| 63 | hermeneutics | word_digit_eq | `isAdvanced=false` | A | URL/DOI/标识符片段 |
| 64 | hermeneutics | word_digit_eq | `sum2024` | A | 存档 URL 片段（archives/<season><year>） |
| 65 | heytesbury | word_digit_eq | `tb01159` | A | URL/DOI/标识符片段 |
| 66 | heytesbury | word_digit_eq | `fall2016` | A | 存档 URL 片段（archives/<season><year>） |
| 67 | heytesbury | word_digit_eq | `studneoar202118310` | A | URL/DOI/标识符片段 |
| 68 | heytesbury | word_digit_eq | `NoctuaIX13` | A | URL/DOI/标识符片段 |
| 69 | heytesbury | word_digit_eq | `studneoar202421311` | A | URL/DOI/标识符片段 |
| 70 | heytesbury | word_digit_eq | `studneoar20252224` | A | URL/DOI/标识符片段 |
| 71 | heytesbury | word_digit_eq | `win2016` | A | 存档 URL 片段（archives/<season><year>） |
| 72 | heytesbury | word_digit_eq | `spr2023` | A | 存档 URL 片段（archives/<season><year>） |
| 73 | heytesbury | word_digit_eq | `fall2013` | A | 存档 URL 片段（archives/<season><year>） |
| 74 | heytesbury | word_digit_eq | `win2014` | A | 存档 URL 片段（archives/<season><year>） |
| 75 | heytesbury | word_digit_eq | `win2017` | A | 存档 URL 片段（archives/<season><year>） |
| 76 | higher-order-evidence | word_digit_eq | `win2017` | A | 存档 URL 片段（archives/<season><year>） |
| 77 | higher-order-evidence | doubled_word | `Evidence Evidence` | C | 文题 Higher-Order Evidence Evidence? 为原文修辞 |
| 80 | history | word_digit_eq | `win2023` | A | 存档 URL 片段（archives/<season><year>） |
| 81 | history | word_digit_eq | `fall2026` | A | 存档 URL 片段（archives/<season><year>） |
| 82 | history | doubled_word | `Narrative ⏎⏎ ⏎Narrative` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 83 | history | doubled_word | `Representation ⏎⏎ ⏎Representation` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 84 | history | doubled_word | `Postnarrativism ⏎⏎ ⏎Postnarrativism` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 85 | history | doubled_word | `historiography ⏎⏎ ⏎Historiography` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 86 | history | doubled_word | `History  ⏎   History` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 87 | hobbes-moral | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 88 | holbach | word_digit_eq | `IIIp9` | B | 基因组版本/古典引用/脚注编号等规范写法 |
| 90 | homosexuality | doubled_word | `sex sex` | C | 复合词 opposite-sex sex acts，非重复抄写 |
| 91 | homosexuality | digit_for_letter | `20s` | B | 年代/数字序列缩写，非 typo |
| 92 | homosexuality | digit_for_letter | `30s` | B | 年代/数字序列缩写，非 typo |
| 93 | hope | word_digit_eq | `spr2012` | A | 存档 URL 片段（archives/<season><year>） |
| 94 | hope | word_digit_eq | `win2016` | A | 存档 URL 片段（archives/<season><year>） |
| 95 | horkheimer | word_digit_eq | `fall2008` | A | 存档 URL 片段（archives/<season><year>） |
| 96 | horkheimer | digit_for_letter | `40s` | B | 年代/数字序列缩写，非 typo |
| 97 | horkheimer | digit_for_letter | `30s` | B | 年代/数字序列缩写，非 typo |
| 98 | human-genome | word_digit_eq | `GRCh38` | B | 基因组版本/古典引用/脚注编号等规范写法 |
| 99 | human-genome | word_digit_eq | `nrg2360` | A | URL/DOI/标识符片段 |
| 100 | human-genome | word_digit_eq | `nature04072` | A | URL/DOI/标识符片段 |
| 101 | humanism-civic | word_digit_eq | `win2018` | A | 存档 URL 片段（archives/<season><year>） |
| 102 | humanism-civic | doubled_word | `Machiavelli ⏎⏎ ⏎Machiavelli` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 103 | hume | word_digit_eq | `spr2026` | A | 存档 URL 片段（archives/<season><year>） |
| 104 | hume-aesthetics | doubled_word | `Works  ⏎ ⏎   Works` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 105 | hume-freewill | word_digit_eq | `sum2004` | A | 存档 URL 片段（archives/<season><year>） |
| 106 | hume-freewill | word_digit_eq | `sum2017` | A | 存档 URL 片段（archives/<season><year>） |
| 108 | hume-freewill | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 109 | hume-freewill | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 110 | hume-freewill | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 112 | hume-moral | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 113 | hume-moral | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 114 | hume-moral | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 115 | hume-moral | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 116 | hume-moral | punct_run | `..` | D | 引号内省略号或省略号标点，非 typo |
| 117 | hume-newton | word_digit_eq | `fn76` | B | 基因组版本/古典引用/脚注编号等规范写法 |
| 118 | hume-religion | word_digit_eq | `win2012` | A | 存档 URL 片段（archives/<season><year>） |
| 119 | hume-religion | doubled_word | `Miracles  ⏎⏎ ⏎Miracles` | C | 标题/表格/目录结构重复，经回原文确认非抄写错误 |
| 121 | humor | doubled_word | `Ahh ahh` | C | 笑声 Ahh ahh ahh 的重复，非抄写错误 |
| 122 | humor | doubled_word | `ahh ahh` | C | 笑声 ahh ahh ahh 的重复，非抄写错误 |
| 123 | husserl | word_digit_eq | `win2020` | A | 存档 URL 片段（archives/<season><year>） |
| 124 | husserl | word_digit_eq | `artID=151` | A | URL/DOI/标识符片段 |
| 125 | husserl | word_digit_eq | `sum2025` | A | 存档 URL 片段（archives/<season><year>） |
| 126 | hutcheson | word_digit_eq | `win2016` | A | 存档 URL 片段（archives/<season><year>） |
| 127 | hutcheson | word_digit_eq | `LD7Hutcheson` | A | URL/DOI/标识符片段 |
| 129 | hyperintensionality | word_digit_eq | `spr2020` | A | 存档 URL 片段（archives/<season><year>） |
| 130 | hyperintensionality | word_digit_eq | `phc3` | A | URL/DOI/标识符片段 |
| 132 | hyperintensionality | comma_no_space | `a,b` | B | 引文年份后缀（如 2001a,b），非 typo |
| 133 | hyperintensionality | comma_no_space | `a,b` | B | 引文年份后缀（如 2001a,b），非 typo |
| 134 | hyperintensionality | comma_no_space | `a,b` | B | 引文年份后缀（如 2001a,b），非 typo |
| 135 | hyperintensionality | comma_no_space | `a,b` | B | 引文年份后缀（如 2001a,b），非 typo |

## 6 其他告警（非 typo 候选，不纳入噪声率，共 24 条）

| slug | 类 | 说明 |
| ---- | ---- | ---- |
| han-dynasty | heading_skip | 标题层级跳档 h2→h4 |
| hartley | heading_skip | 标题层级跳档 h2→h4 |
| hartshorne | heading_skip | 标题层级跳档 h2→h4 |
| hate-speech | heading_skip | 标题层级跳档 h2→h4 |
| heaven-hell | heading_skip | 标题层级跳档 h2→h4 |
| hegel-aesthetics | heading_skip | 标题层级跳档 h2→h4 |
| hegel-social-political | heading_skip | 标题层级跳档 h2→h4 |
| heidegger | heading_skip | 标题层级跳档 h2→h4 |
| hempel | heading_skip | 标题层级跳档 h2→h4 |
| henry-more | heading_skip | 标题层级跳档 h2→h4 |
| heraclitus | heading_skip | 标题层级跳档 h2→h4 |
| herder | heading_skip | 标题层级跳档 h2→h4 |
| hermann-lotze | heading_skip | 标题层级跳档 h2→h4 |
| hilbert-program | heading_skip | 标题层级跳档 h2→h4 |
| histfem-condorcet | heading_skip | 标题层级跳档 h2→h4 |
| hobbes | heading_skip | 标题层级跳档 h2→h4 |
| hobbes-moral | heading_skip | 标题层级跳档 h2→h4 |
| hobbes-science | heading_skip | 标题层级跳档 h2→h4 |
| holbach | heading_skip | 标题层级跳档 h2→h4 |
| holes | heading_skip | 标题层级跳档 h2→h4 |
| homosexuality | heading_skip | 标题层级跳档 h2→h4 |
| hume-aesthetics | heading_skip | 标题层级跳档 h2→h4 |
| humor | heading_skip | 标题层级跳档 h2→h4 |
| husserl | heading_skip | 标题层级跳档 h2→h4 |

## 7 证据

- 原始输出：`specs/070-full-rust-migration/results/t013/raw/H.json`
- 定性台账：`specs/070-full-rust-migration/results/t013/H.json`
- 源文件：`html/<slug>/index.html`（逐条证据见台账 `evidence` 字段）
- 规则：`rules/11` §5.3、`rules/adr/0105-源审计候选定性豁免清单与变更程序.md`
