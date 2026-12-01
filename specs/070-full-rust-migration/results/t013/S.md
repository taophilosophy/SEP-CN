# T013 S 组报告

- 会话：pc6-t013-pqrst-20261201 ｜ 时间：2026-12-01T14:13:56Z ｜ 来源：`raw/S.json`
- 范围：160 件（S 组）；typo 候选 663 条
- 判定口径：`rules/11` §5.3 A–E＋ADR-0105；真缺陷只记录，不改勘误表／补丁池

## 1 总览

| 件数 | 候选 | 真缺陷 | 误报 | 待考 | 误报率（误报/(真+误)） |
| ----: | ----: | ----: | ----: | ----: | ----: |
| 160 | 663 | 91 | 572 | 0 | 86.3% |

## 2 按 kind

| kind | 候选 | 真缺陷 | 误报 | 待考 |
| ---- | ----: | ----: | ----: | ----: |
| word_digit_eq | 306 | 7 | 299 | 0 |
| doubled_word | 129 | 30 | 99 | 0 |
| comma_no_space | 120 | 8 | 112 | 0 |
| punct_run | 56 | 30 | 26 | 0 |
| digit_for_letter | 36 | 0 | 36 | 0 |
| pp_no_space | 16 | 16 | 0 | 0 |

## 3 真缺陷（91）

| # | slug | kind | token | 理由 |
| ----: | ---- | ---- | ---- | ---- |
| 1 | sartre | punct_run | `..` | 句点重复（forthcoming..） |
| 2 | scheler | punct_run | `..` | 句点重复（same..） |
| 3 | schiller | doubled_word | `self self` | 词语重复，疑衍字 |
| 4 | schlegel-aw | doubled_word | `the the` | 词语重复，疑衍字 |
| 5 | schlick | comma_no_space | `l,s` | 逗号后缺空格 |
| 6 | school-names | doubled_word | `Names names` | 词语重复，疑衍字 |
| 7 | schutz | doubled_word | `into into` | 词语重复，疑衍字 |
| 8 | schutz | punct_run | `..` | 句点重复（Co..） |
| 9 | science-mechanisms | word_digit_eq | `Kim1992` | 作者与年份之间缺空格 |
| 10 | science-mechanisms | word_digit_eq | `Mind1` | 标题中混入数字 1 |
| 11 | science-theory-observation | doubled_word | `all all` | 词语重复，疑衍字 |
| 12 | scientific-knowledge-social | doubled_word | `does does` | 词语重复，疑衍字 |
| 13 | scientific-method | punct_run | `,,` | 双逗号（,,） |
| 14 | scientific-method | punct_run | `..` | 句点重复（Co..） |
| 15 | scientific-objectivity | doubled_word | `and and` | 词语重复，疑衍字 |
| 16 | scientific-progress | doubled_word | `such such` | 词语重复，疑衍字 |
| 17 | scientific-progress | comma_no_space | `i,e` | 逗号后缺空格 |
| 18 | scientific-progress | comma_no_space | `n,a` | 逗号后缺空格 |
| 19 | scientific-reproducibility | comma_no_space | `l,a` | 逗号后缺空格 |
| 20 | scientific-reproducibility | punct_run | `,,` | 双逗号（,,） |
| 21 | scientific-reproducibility | punct_run | `,,` | 双逗号（,,） |
| 22 | scientific-reproducibility | punct_run | `,,` | 双逗号（,,） |
| 23 | scientific-revolutions | doubled_word | `position position` | 词语重复，疑衍字 |
| 24 | scottish-19th | comma_no_space | `y,b` | 逗号后缺空格 |
| 25 | scottus-eriugena | doubled_word | `Oxford Oxford` | 词语重复，疑衍字 |
| 26 | secession | doubled_word | `the the` | 词语重复，疑衍字 |
| 27 | selection-units | comma_no_space | `f,e` | 逗号后缺空格 |
| 28 | selection-units | punct_run | `..` | 句点重复（Co..） |
| 29 | self-knowledge-externalism | doubled_word | `the the` | 词语重复，疑衍字 |
| 30 | self-reference | doubled_word | `defined defined` | 词语重复，疑衍字 |
| 31 | self-reference | doubled_word | `predicates predicates` | 词语重复，疑衍字 |
| 32 | sellars | pp_no_space | `pp.1` | pp. 后缺空格 |
| 33 | seneca | word_digit_eq | `Volume358` | 卷号与数字之间缺空格 |
| 34 | set-theory-constructive | doubled_word | `large large` | 词语重复，疑衍字 |
| 35 | sex-sexuality | pp_no_space | `pp.6` | pp. 后缺空格 |
| 36 | sex-sexuality | pp_no_space | `pp.3` | pp. 后缺空格 |
| 37 | sex-sexuality | pp_no_space | `pp.3` | pp. 后缺空格 |
| 38 | sextus-empiricus | doubled_word | `things things` | 词语重复，疑衍字 |
| 39 | shaftesbury | doubled_word | `the the` | 词语重复，疑衍字 |
| 40 | sidgwick | doubled_word | `with with` | 词语重复，疑衍字 |
| 41 | sidgwick | punct_run | `..` | 句点重复（etc..） |
| 42 | sidgwick | punct_run | `..` | 句点重复（beliefs..） |
| 43 | sidgwick | punct_run | `..` | 句点重复（conclusions..） |
| 44 | sidney-hook | doubled_word | `why why` | 词语重复，疑衍字 |
| 45 | sign-language-semantics | doubled_word | `the the` | 词语重复，疑衍字 |
| 46 | sin-christian | punct_run | `..` | 句点重复（S.. Kneeland） |
| 47 | singular-terms-medieval | pp_no_space | `pp.7` | pp. 后缺空格 |
| 48 | skepticism-ancient | pp_no_space | `pp.1` | pp. 后缺空格 |
| 49 | skepticism-content-externalism | doubled_word | `his his` | 词语重复，疑衍字 |
| 50 | skepticism-content-externalism | punct_run | `,,` | 双逗号（,,） |
| 51 | skepticism-latin-america | punct_run | `..` | 句点重复（L.E..） |
| 52 | skepticism-medieval | punct_run | `..` | 句点重复（ed..） |
| 53 | skepticism-moral-responsibility | pp_no_space | `pp.3` | pp. 后缺空格 |
| 54 | skepticism-moral-responsibility | pp_no_space | `pp.6` | pp. 后缺空格 |
| 55 | skepticism-moral-responsibility | comma_no_space | `a,b` | 双逗号 |
| 56 | skepticism-moral-responsibility | comma_no_space | `a,b` | 双逗号 |
| 57 | skepticism-moral-responsibility | punct_run | `,,` | 双逗号（,,） |
| 58 | social-minimum | punct_run | `..` | 句点重复（etc..） |
| 59 | solidarity | word_digit_eq | `the1960s` | the 与年份之间缺空格 |
| 60 | sophie-de-grouchy | doubled_word | `her her` | 词语重复，疑衍字 |
| 61 | sophismata | doubled_word | `some some` | 词语重复，疑衍字 |
| 62 | sorites-paradox | pp_no_space | `pp.7` | pp. 后缺空格 |
| 63 | sortals | doubled_word | `such such` | 词语重复，疑衍字 |
| 64 | spacetime-holearg | punct_run | `..` | 句点重复（etc..） |
| 65 | spacetime-singularities | punct_run | `,,` | 双逗号（,,） |
| 66 | spacetime-theories | doubled_word | `and and` | 词语重复，疑衍字 |
| 67 | spacetime-theories-classical | pp_no_space | `pp.4` | pp. 后缺空格 |
| 68 | spacetime-theories-classical | pp_no_space | `pp.5` | pp. 后缺空格 |
| 69 | spacetime-theories-classical | pp_no_space | `pp.6` | pp. 后缺空格 |
| 70 | spacetime-theories-classical | pp_no_space | `pp.8` | pp. 后缺空格 |
| 71 | spacetime-theories-classical | pp_no_space | `pp.2` | pp. 后缺空格 |
| 72 | spinoza | punct_run | `..` | 句点重复（e.V..） |
| 73 | spinoza-physics | doubled_word | `for for` | 词语重复，疑衍字 |
| 74 | spinoza-physics | punct_run | `..` | 句点重复（etc..） |
| 75 | spinoza-psychological | pp_no_space | `pp.1` | pp. 后缺空格 |
| 76 | sport | doubled_word | `theory theory` | 词语重复，疑衍字 |
| 77 | sport | doubled_word | `and and` | 词语重复，疑衍字 |
| 78 | sriharsa | word_digit_eq | `pages164` | pages 与数字之间缺空格 |
| 79 | statphys-Boltzmann | punct_run | `..` | 句点重复（W.A..） |
| 80 | statphys-Boltzmann | punct_run | `..` | 句点重复（W.A..） |
| 81 | statphys-statmech | doubled_word | `equilibrium equilibrium` | 词语重复，疑衍字 |
| 82 | statphys-statmech | punct_run | `..` | 句点重复（233..） |
| 83 | statphys-statmech | punct_run | `..` | 句点重复（forthcoming..） |
| 84 | structural-realism | punct_run | `..` | 句点重复（176..） |
| 85 | stumpf | pp_no_space | `pp.1` | pp. 后缺空格 |
| 86 | suarez | word_digit_eq | `Fennica15` | Fennica 与 15 之间缺空格 |
| 87 | suarez | punct_run | `,,` | 双逗号（,,） |
| 88 | suicide | punct_run | `..` | 句点重复（ed..） |
| 89 | supererogation | doubled_word | `and and` | 词语重复，疑衍字 |
| 90 | supervenience-ethics | word_digit_eq | `Fine2002` | 作者与年份之间缺空格 |
| 91 | sylvan-routley | punct_run | `,,` | 双逗号（,,） |

## 4 hard 与其它告警

- hard：0 条


- 非 typo 告警（不计入候选）：heading_skip 77、orphan_note 3

## 5 误报分布（按类）

| 类 | 数量 |
| ---- | ----: |
| A | 361 |
| B | 148 |
| C | 37 |
| D | 26 |
