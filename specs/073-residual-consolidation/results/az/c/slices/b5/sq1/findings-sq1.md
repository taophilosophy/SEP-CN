# 073-I-c 第三轮回扫（b5）sq1 片裁定发现与未决项

- 日期：2026-12-29　owner：sq1　契约：`state/b5/BRIEF-b5.md`
- 输入：`state/b5/queue-1.tsv`（单件 `carnap`，240 行）；源文 `en/c/carnap.md`（1,477 行）与 8 个补充页（`carnap.aufbau`／`carnap.carnap-quine`／`carnap.inductive-logic`／`carnap.methodology`／`carnap.reconstruct-sci-theories`／`carnap.semantics`／`carnap.syntax`／`carnap.tolerance-metaphysics`）。
- 口径：本片只裁 240 行，`cap=4` 仅限入册数（裁定行数仍为 240）。`counts-sq1.tsv` 的 `queue=240`、`adjudicated=240`、`status=部分`（该件全池 1085 行，本片为配额切片，余量并入下一轮）。
- 全局统计：registered 4／person_line 12／work_line 1／verify 14／deferred 91／reject_fragment 91／reject_trunc 27。

## 1 已入册（cap=4，未凑数）

| key | 译名 | 档 | 锚点 | 层级依据 |
| --- | --- | --- | --- | --- |
| general syntax | 一般句法 | B_check | carnap | 《语言的逻辑句法》第四编编题，夏年喜／梅剑华译本目录作“一般句法”（商务印书馆 2022）；原文 carnap.md:217 有此名 |
| sense class | 官觉类 | B_check | carnap.aufbau | 陈启伟译本第 85／115 节作“官觉类”（商务印书馆 2022）；补全“相似圈→性质类→官觉类”构造梯级 |
| quality classes | 性质类 | B_check | carnap.aufbau | 陈启伟译本第 81／112 节作“性质类”；同一构造梯级的中间环节 |
| canberra plan | 堪培拉计划 | B_check | carnap | 梅剑华《奠基物理主义》（《学术月刊》2017 转载）通篇作“堪培拉计划”；原文引号内命名 |

四条均取 `B_check` 而非 `A_direct`：四者皆非在册术语库既有条目，且译形依据来自中译本目录与中文期刊用语双证，而非审定名词库直接命中。本片未对任何条目写“审定”。

## 2 待回源（14 条 `verify`，中译形未获双证或仅单一语境）

| key | freq | 缺口 |
| --- | --- | --- |
| primary world | 12 | 1922 年草稿阶段的成对术语（对 secondary worlds），未入 1928 年刊本正文；陈启伟译本目录无“原初世界”条，中译形不可核 |
| secondary worlds | 8 | 与 primary world 同一草稿阶段，中译形同样不可核 |
| similarity relation | 10 | 概念可立（准分析所用二元关系），本片 cap 让位给同一梯级的“性质类／官觉类”，故留待下一轮 |
| inductive systematization | 9 | 概念称名见 Niiniluoto 1972 论文题与 carnap.reconstruct-sci-theories.md:284，全篇仅此一处语境 |
| disparity conception | 8 | 赖兴巴赫“分歧观”，仅 carnap.md:295、301 两处；中译形未见可核文献 |
| fund | 7 | 卡尔纳普自造原初词项，引号内单字，词形未定（carnap.aufbau.md:96 与第 154 节） |
| canonical language | 6 | 1932 年前追索的“唯一标准语言”，仅 carnap.md:189 一处 |
| higher-order epsilon terms | 6 | 高阶 ε 算子所成词项，属重构技术细节，仅 carnap.reconstruct-sci-theories.md:232 一处 |
| realistic language | 6 | 《构造》表达层之一，陈启伟译本第 98／127 节作“实在论语言”，但仅 carnap.md:169 一处语境；本片 cap 已满 |
| chaos | 5 | 原文引号内指概念构造之前的无结构知觉流，与自然科学 chaos 易撞形（见 §4） |
| designation rules | 5 | 三组语义规则之一，中译“指称规则”见《卡尔纳普意义理论》与薛平 1992 文，但仅 2 处语境；本片 cap 已满 |
| logical value | 5 | 陈启伟译本第 100 节作“逻辑值”，仅 carnap.md:169 一处 |
| general axiomatics | 4 | 1920 年代公理化纲领，仅 carnap.md:137 一处 |
| internal-external distinction | 4 | 组合形，两侧已由在册 internal questions／external questions 承担（见 §3） |

## 3 并键申请（交主代理执行；本片未并任何键）

1. `carnap / internal-external distinction` → 在册已有 `internal questions`（内部问题）与 `external questions`（外部问题），本键为二者合称的连字符复合形，建议并入该二键之并置关系、不另立；原文 carnap.inductive-logic.md:109 与 carnap.tolerance-metaphysics.md:125 语境核。
2. `carnap / artificial linguistic frameworks` → 在册 `linguistic framework`（语言框架）为上位，`carnapian framework`、`carnap’s phenomenalist constitution`、`carnap’s intensional semantics`、`carnap’s inductive logic` 同为“人名／限定语＋在册键”的复合形，建议统一按白名单别名折叠，不逐条立键。
3. `carnap / analytic postulates` → 原文 carnap.reconstruct-sci-theories.md:156 明言 A-postulates 即 meaning postulates，与在册 `meaning postulates`（意义公设）同指；建议并入、formerId 留痕。
4. `carnap / logical reconstruction` → 与在册 `rational reconstruction`（理性重构）在原文中并行使用（carnap.reconstruct-sci-theories.md:9 作 rational reconstruction of scientific theories），建议并入该键或作别名。
5. `carnap / constitutional system` → 原文 carnap.md:171 系构词变体，与在册 `constitution system`（构造系统）同指；建议按别名并入（注意与宪法学义“constitutional”撞形，见 §4）。

## 4 疑似撞形（只记疑似，不改键不并键）

- `carnap / chaos`（引号内“混沌”，指概念构造前的无结构知觉流）↔ 自然科学语境的 chaos（混沌）。同一英文词在两种语境所指不同，若后继入册须以语境限定（如“知觉混沌”）处置，不可径用“混沌”。
- `carnap / constitutional system` ↔ 宪法学 constitutional system（宪制）。原文 carnap.md:171 实为 constitution system 的构词变体。
- `carnap / objective knowledge` ↔ 波普尔《客观知识》（Objective Knowledge）书名。原文 carnap.md:47 指卡尔纳普的“客观知识”理念，非该书。
- `carnap / physical world`（《构造》中间等级对象域）↔ 一般形而上学用语“物理世界”。在册已有 `sensible world`，本键若入册须以构造系统语境限定。
- `carnap / picture theory` 族（`picture theory`、`wittgenstein’s picture`）↔ 维特根斯坦图像说。本片已将完整形 `wittgenstein’s picture theory` 判为 work_line（见 §5），两条截断形按 reject_trunc 处置，不另立以免与在册 `Tractatus`／《逻辑哲学论》条目重复。

## 5 类型纠偏（键形／type 与正文术语不符，建议主代理复审）

| key | 队列 type | 正文实况 | 本片处置 |
| --- | --- | --- | --- |
| youth movement | person | 历史社会运动名（德国青年运动），非人名 | reject_fragment |
| basic system | person | 书名 *A Basic System of Inductive Logic, Part I/II*（Carnap 1971a／1980）截断 | reject_trunc |
| philosophical foundations | person | 泛称组合 | reject_fragment |
| der raum | person | 康德著作 *Der Raum*（德文书名） | reject_trunc |
| general syntax | person | 《语言的逻辑句法》第四编编题 | registered（type 纠正为 phrase） |
| similarity relation | person | 准分析所用二元关系 | verify（type 纠正为 phrase） |
| verification theory | person | 截断形，完整形为 verification theory of meaning | reject_trunc |
| inductive methods | person | 书名 *The Continuum of Inductive Methods* 的截断语境 | reject_fragment |
| physikalische begriffsbildung | person | 德文书名 *Physikalische Begriffsbildung*（Carnap 1926） | reject_trunc |
| since carnap | person | 介词＋人名拼接残片 | reject_fragment |
| constitutional system | person | 在册 constitution system 的构词变体 | deferred |
| extensional metalanguage | person | 逻辑学技术词（外延元语言） | deferred |
| mathematics syntax | person | 篇题 *Is Mathematics Syntax of Language?* 的拼接残片 | reject_trunc |
| wittgenstein’s picture theory | phrase | 指维特根斯坦图像说（学说名，非书名） | work_line（依 BRIEF §2.7 书名分流，本片按 work_line 记录；见 §6 未决 1） |

另有 26 行队列 `type=person` 中，实为人名者 12 行全部走 person_line；其余 14 行均为 type 误标，已按上表或 reject 处置。

## 6 未决

1. `wittgenstein’s picture theory` 我判为 `work_line`（出口词表中与书名同档的唯一可用值），但严格说它是**学说名**而非书名，与 §2.7“书名 exit=work_line”的口径有偏差。若主代理认为应立 concept 行（译名如“图像说”），本片可改判；现按 BRIEF 字面执行、留此记录。同理，`der raum`、`physikalische begriffsbildung` 为书名但键形截断，我判 `reject_trunc` 而非 `work_line`，请主代理复核口径。
2. `tractatus` 与 `wittgenstein’s picture theory` 的关系：在册已有 `Tractatus`／《逻辑哲学论》书名条目，图像说是其内容而非其名；若后续确需入册，`relatedConcept` 应指 `Tractatus` 而非 `logical syntax`。
3. 本片 4 条入册键的 `subjectField` 中，`general syntax` 取“科学、逻辑与数学.逻辑学与逻辑哲学”，`canberra plan` 取“形而上学与认识论.形而上学”，`sense class` 与 `quality classes` 取“西方哲学史.现代哲学”（与 b3 的 `structural content` 取“一般科学哲学”不同口径）。若主代理要求同族键字段统一，`sense class`／`quality classes` 可改取“形而上学与认识论.认识论”；本片按“《构造》属现代哲学早期代表作”判，留此备改。
4. `deferred` 91 行中，约 40 行为在册键的单复数／所有格／限定语变体（如 `language framework(s)`、`similarity circle`、`material mode of speech`、`individual constant`、`scientific languages`、`elementary experience`），建议由主代理在别名白名单里一次折叠，不必逐条并键。
