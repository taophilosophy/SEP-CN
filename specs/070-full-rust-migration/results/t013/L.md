# T013 L 组报告

- 会话：pc6-t013-lmno-20261201 ｜ 时间：2026-12-01T13:32:55Z ｜ 来源：`raw/L.json`
- 范围：144 件（L 组）；typo 候选 438 条
- 判定口径：`rules/11` §5.3 A–E＋ADR-0105；真缺陷只记录，不改勘误表／补丁池

## 1 总览

| 件数 | 候选 | 真缺陷 | 误报 | 待考 | 误报率（误报/(真+误)） |
| ----: | ----: | ----: | ----: | ----: | ----: |
| 144 | 438 | 56 | 382 | 0 | 87.2% |

## 2 按 kind

| kind | 候选 |
| ---- | ----: |
| doubled_word | 171 |
| word_digit_eq | 134 |
| comma_no_space | 46 |
| punct_run | 43 |
| digit_for_letter | 31 |
| pp_no_space | 13 |

## 3 真缺陷（56）

| # | slug | kind | token | 理由 |
| ----: | ---- | ---- | ---- | ---- |
| 1 | lambda-calculus | doubled_word | `all all` | 词语重复，疑衍字 |
| 2 | lambda-calculus | doubled_word | `other other` | 词语重复，疑衍字 |
| 3 | landmann-kalischer | doubled_word | `Nassar Nassar` | 作者名误植：Nassar Nassar 应为 Dalia Nassar（Exa：Oxford Academic 编辑页／DOI 10.1093/oxfordhb/9780190066239.002.0006） |
| 4 | latin-american-metaphilosophy | doubled_word | `method method` | 词语重复，疑衍字 |
| 5 | law-limits | doubled_word | `his his` | 词语重复，疑衍字 |
| 6 | laws-of-nature | doubled_word | `about about` | 词语重复，疑衍字 |
| 7 | learning-formal | doubled_word | `are are` | 词语重复，疑衍字 |
| 8 | learning-formal | doubled_word | `every every` | 词语重复，疑衍字 |
| 9 | legal-probabilism | doubled_word | `naked naked` | 词语重复，疑衍字 |
| 10 | legal-probabilism | doubled_word | `follows follows` | 词语重复，疑衍字 |
| 11 | legal-probabilism | doubled_word | `other other` | 词语重复，疑衍字 |
| 12 | legal-reas-interpret | doubled_word | `with with` | 词语重复，疑衍字 |
| 13 | legitimacy | pp_no_space | `pp.4` | pp. 后缺空格 |
| 14 | leibniz-mind | punct_run | `..` | 句点重复，疑衍字 |
| 15 | levinas | punct_run | `,,` | 双逗号，疑衍字 |
| 16 | levinas | punct_run | `,,` | 双逗号，疑衍字 |
| 17 | lewis-ci | punct_run | `..` | 句点重复，疑衍字 |
| 18 | liberation | punct_run | `..` | 句点重复，疑衍字 |
| 19 | libertarianism | pp_no_space | `pp.4` | pp. 后缺空格 |
| 20 | libertarianism | punct_run | `,,` | 双逗号，疑衍字 |
| 21 | life | pp_no_space | `pp.3` | pp. 后缺空格 |
| 22 | life | punct_run | `..` | 句点重复，疑衍字 |
| 23 | locke-philosophy-science | pp_no_space | `pp.5` | pp. 后缺空格 |
| 24 | locke-philosophy-science | pp_no_space | `pp.5` | pp. 后缺空格 |
| 25 | logic-ai | punct_run | `,,` | 双逗号，疑衍字 |
| 26 | logic-ai | punct_run | `,,` | 双逗号，疑衍字 |
| 27 | logic-classical | pp_no_space | `pp.2` | pp. 后缺空格 |
| 28 | logic-dependence | pp_no_space | `pp.3` | pp. 后缺空格 |
| 29 | logic-dependence | pp_no_space | `pp.2` | pp. 后缺空格 |
| 30 | logic-free | doubled_word | `with with` | 词语重复，疑衍字 |
| 31 | logic-inductive | doubled_word | `the the` | 词语重复，疑衍字 |
| 32 | logic-inductive | punct_run | `..` | 句点重复，疑衍字 |
| 33 | logic-inductive | punct_run | `..` | 句点重复，疑衍字 |
| 34 | logic-inductive | punct_run | `..` | 句点重复，疑衍字 |
| 35 | logic-inductive | punct_run | `..` | 句点重复，疑衍字 |
| 36 | logic-justification | punct_run | `..` | 句点重复，疑衍字 |
| 37 | logic-modal | doubled_word | `there there` | 词语重复，疑衍字 |
| 38 | logic-nonmonotonic | pp_no_space | `pp.2` | pp. 后缺空格 |
| 39 | logic-nonmonotonic | pp_no_space | `pp.4` | pp. 后缺空格 |
| 40 | logic-ontology | punct_run | `..` | 句点重复，疑衍字 |
| 41 | logic-paraconsistent | doubled_word | `Arnon Arnon` | 作者名误植：Arnon Arnon 应为 Arnon Avron（Crossref 作者 A. Avron） |
| 42 | logic-provability | word_digit_eq | `Cambridh=ge` | 出版地拼写错误：Cambridh=ge 应为 Cambridge |
| 43 | logic-provability | pp_no_space | `pp.6` | pp. 后缺空格 |
| 44 | logic-provability | pp_no_space | `pp.1` | pp. 后缺空格 |
| 45 | logic-relevance | doubled_word | `true true` | 词语重复，疑衍字 |
| 46 | logic-relevance | doubled_word | `relevant relevant` | 词语重复，疑衍字 |
| 47 | logical-atomism | pp_no_space | `pp.1` | pp. 后缺空格 |
| 48 | logical-construction | doubled_word | `when when` | 词语重复，疑衍字 |
| 49 | logical-pluralism | doubled_word | `from from` | 词语重复，疑衍字 |
| 50 | logics-for-games | doubled_word | `there there` | 词语重复，疑衍字 |
| 51 | logics-for-games | doubled_word | `between between` | 词语重复，疑衍字 |
| 52 | logics-for-games | punct_run | `,,` | 双逗号，疑衍字 |
| 53 | lucrezia-marinella | doubled_word | `which which` | 词语重复，疑衍字 |
| 54 | lying-definition | doubled_word | `you you` | 词语重复，疑衍字 |
| 55 | lying-definition | doubled_word | `then then` | 词语重复，疑衍字 |
| 56 | lyotard | doubled_word | `and and` | 词语重复，疑衍字 |

## 4 待考（0）

无。

## 5 其他告警（不计入噪声率）

| cls | 条数 |
| ---- | ----: |
| heading_skip | 56 |
| orphan_note | 8 |

## 6 hard 项（escalate，2）

| slug | class | msg |
| ---- | ---- | ---- |
| logic-propositional | math_brace | TeX 花括号不平衡: \(\begin{prooftree} \AxiomC{\(\rA\supset\rB\) |
| logic-propositional | math_brace | TeX 花括号不平衡: \(\begin{prooftree} \AxiomC{\(\rA\) |
