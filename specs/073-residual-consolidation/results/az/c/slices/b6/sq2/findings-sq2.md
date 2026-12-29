# 073-I-c 第四轮回扫（b6）sq2 片裁定记录

- 日期：2026-12-29　owner：sq2　契约：`state/b6/BRIEF-b6.md`
- 输入：`state/b6/queue-2.tsv`（283 数据行，单件 `carnap`）；`state/b6/slugs-2.txt`（`carnap`）
- 源文：`en/c/carnap.md`（1,477 行）与八个补充页 `carnap.aufbau`（142）、`carnap.carnap-quine`（81）、`carnap.inductive-logic`（141）、`carnap.methodology`（81）、`carnap.reconstruct-sci-theories`（374）、`carnap.semantics`（86）、`carnap.syntax`（77）、`carnap.tolerance-metaphysics`（213）；`html/carnap*` 仅作局部核对
- 写盘范围：仅 `state/b6/sq2/`；未写库、未提交、未跑 cargo／rustc、未调子代理

## 0 计数摘要

- 裁定行：283（`adjudication-sq2.tsv` 数据行＝`queue-2.tsv` 数据行，逐行同序；键集合无缺、无增，type／freq 与队列逐行一致）
- 入册（registered）：**0**。carnap 全波 `cap=4` 已由 sq1 独占四条（`formation rules`、`simple type theory`、`structural content`、`conceptual engineering`），按 BRIEF §2 本片遇同件即“本件 cap 已由 sq1 占满”，一律 `deferred`／`reject_fragment`／`reject_trunc`，不登记任何键
- 出口分布（合计 283）：`reject_fragment` 191、`deferred` 60、`reject_trunc` 32；`registered`／`verify`／`person_line`／`work_line`／`merge_request` 均为 0
- 档位分布：`C_deferred` 283（无 A_direct／B_check／I_person／W_work，因本片无入册、无人名行、无工作行）
- 概念行：`concepts-sq2.tsv` 仅表头（按 BRIEF §2.4“仅 registered 写”）
- 人名行：`persons-sq2.tsv` 仅表头（本片无人名分流；队列内人名类键如 `jeffrey carnap`、`kutz mossakowski` 等均为引注残片，按 `reject_fragment`）
- 件状态：`完成`（`queue=adjudicated=283`，`deferred` 列＝未入队余量 0）
- 去重：本片 283 键与 b3／b4／b5 三张 adjudication 表的 carnap 键（284 个）交集为空；与 `queue-1`／`queue-3`／`queue-4`／`queue-5` 无同 slug 同键重复（`queue-4` 的 `church / identity statements`、`queue-5` 的 `church / intuitive`、`church / now turn` 为异 slug 同形，非同件重复采集）

> 口径提示：`counts-sq2.tsv` 的 `deferred` 列按 BRIEF §3 取“未入队余量”＝`queue − adjudicated`＝0；出口层的 60 条 `deferred` 是**出口类型计数**，见 `adjudication-sq2.tsv` 的 `exit` 列，两者不同义。

## 1 本片判型概况（三类出口的判定口径）

1. **`reject_fragment`（191）**：三类。(a) 检索拼接残片——slug／篇题／人名与泛词并置（如 `part carnap`、`physics carnap`、`jeffrey carnap`、`novaes reck`、`dutilh novaes reck`、`kutz mossakowski`、`murzi hjortland`、`frege russell`、`kant peirce`、`leibniz kant peirce`）；(b) 句片——动宾／介宾／副词＋形容词（如 `enumerates various possible`、`disregarded particular fixed`、`explosive revolutionary force`、`overly restrictive`、`essentially equivalent`）；(c) 单字词——`choice`、`classes`、`constructed`、`elements`、`incorrect`、`intuitive`、`know`、`languages`、`logically`、`mathematical`、`meaningless`、`negative`、`need`、`overcome`、`epistemological`。三者 termhood 皆不足。
2. **`reject_trunc`（32）**：缺中心词或限定语的截断形，且补全后在册已有键或属篇题残片。典型：`certain confidence`（缺 level）、`constructed object`（缺 languages）、`der logische`（缺 Aufbau，德语书名前半）、`der sprache`（缺 Logische，德语书名后半）、`includes atomic`（缺 sentences）、`particular fixed`（缺 interpretation）、`paper empiricism`／`paper empiricism semantics`（论文名残片，工作行走 work 侧）。
3. **`deferred`（60）**：三类。(a) 在册变体——单复数、所有格、形容词变体，按变体并入不另立（`conceptual systems`、`meaning postulate`、`observational language`、`everyday language`、`carnapian meaning postulates`、`carnapian tolerance`、`categoricity question`、`elementarerlebnisse`、`degree-of-belief functions`、`empirical observation sentences`、`expression’s intension`、`hyperintensional semantics`、`logical vocabulary`）；(b) 普通技术词汇——`countably infinite`、`identity statements`、`individual variables`、`material equivalence`、`fixed interpretation`、`function symbol`、`higher-order quantification`、`mathematical laws`、`logical laws`、`metaphysical concepts`、`modern logic`、`existence questions`、`certain confidence level`、`confidence level`；(c) 概念称名可立但中译形未获双证、须回源者——见 §5 表列 23 条（`categorial concepts`、`factual content`、`physical axioms`、`perceptual space`、`phenomenalist language`、`physicalist constitution`、`extended qualities`、`informal explanations`、`indefinite language`、`interpreted languages`、`descriptive sentences`、`mutually exclusive bases`、`meaningful scientific sentences`、`partially interpreted`、`deductive structure`、`non-primitive terms`、`extensionality thesis`、`extensional semantics`、`finitely restricted`、`hyperintensional`、`language choice`、`derivability`、`d-terms`）。此组一律**未写“审定”**。

## 2 值得主代理留意的漏登候选（本片 exit 仍不写 registered）

以下四条系本片在逐行裁定中发现的**概念称名可立、但 sq1 未登记、亦不在 b3／b4／b5 已裁 284 键内**者。本片按 BRIEF §2 的 cap 规则不予登记，仅列此供主代理裁定：或于 b6 收口时按“重大术语漏登”提请增补（须另开名额与凭证核证），或确认本波不做、留待后续波次。

| # | key | 类型／freq | 拟译 | 分量依据（含首见） | 为何值得单列 |
| --- | --- | --- | --- | --- | --- |
| 1 | `logic of science` | phrase／2（队列）；全篇字面 11 处、5 文件 | 科学逻辑 | 卡尔纳普纲领名（德文 *Wissenschaftslogik*）：《科学逻辑的任务》（1934c，英译篇题 *The Task of the Logic of Science*）与《语言的逻辑句法》§1 均以此为纲领名；本片联网核过德文原词、英文篇题、以及日本学界“科学論理”的对应（科学論理学会即由此得名）；首见 `carnap.syntax.md:73`（另见 `carnap.tolerance-metaphysics.md:119`、`125`、`127`，`carnap.reconstruct-sci-theories.md:9`、`11`） | 该名是卡尔纳普“哲学＝科学语言的逻辑句法”纲领的**总名**，分量高于本片其余全部候选；库内 `logical syntax`＝逻辑句法 只覆盖其技术层，缺纲领名 |
| 2 | `inductive method` | phrase／2（队列）；全篇字面 15 处、2 文件 | 归纳方法 | 卡尔纳普归纳逻辑的核心称名，1952 年专著 *The Continuum of Inductive Methods*（λ 连续统）即以此为题；本片联网核过原书摘要与 λ 系统的语义（λ 为逻辑因素相对经验因素的权重）；首见 `carnap.inductive-logic.md:103`（另见 `:105`、`:107`、`:109`、`:121`、`:123`，`carnap.md:303`） | 与在册 `inductive logic`＝归纳逻辑 属不同层级（逻辑 vs 具体方法），且 λ 连续统、vindication 论证全篇均围绕此词；库内无对应键 |
| 3 | `extensional semantics` | phrase／2；全篇 2 处、2 文件 | 外延语义学 | 塔斯基式语义学的通行称名，原文两处均与卡尔纳普“新造内涵语义学”对举（`carnap.md:247`、`carnap.semantics.md:15`）；本片联网核过中文文献：陈波《语言和意义的社会建构论》明言“形式语义学……包括外延语义学和内涵语义学”；朱水林《论蒙太古语义学》述“塔斯基……为外延逻辑语义奠定了理论基础”；首见 `carnap.semantics.md:15` | 库内只收 `intensional semantics`＝内涵语义学，**缺其对称键**，而本条正文正是以该对举立论；属结构性缺口 |
| 4 | `logical rule` | phrase／2；全篇 6 处、4 文件 | 逻辑规则 | 原文指构成语言框架的演绎规则（logical rules，与 physical rules／P-rules 对举）；《可检验性与意义》原文（Carnap 1936，本片联网核过 phil.cmu.edu 卡尔纳普项目 PDF）明确：“logical rules or L-rules … physical rules or P-rules”；首见 `carnap.inductive-logic.md:11`（另见 `carnap.reconstruct-sci-theories.md`、`carnap.semantics.md`、`carnap.tolerance-metaphysics.md`） | 在册有 `semantic rules`＝语义规则（对称键），缺 L 规则一侧；且它与本片 `physical axioms`（物理公理）构成同一对举，二者宜一并裁定 |

另有两条**边缘候选**，分量不足以单列，仅备录：`philosophical metalanguage`（哲学元语言，在册 `metalanguage`＝元语言 为上位，属组合形）、`physicalist constitution`（物理主义构造，与在册 `phenomenalist constitution`／`constitution system` 构成对举，仅一处语境）。

## 3 首见锚点分布（供主代理并账时核对）

按裁定表逐行的 `basis` 首见件统计（283 行）：

统计口径：逐行取 `adjudication-sq2.tsv` 的 `basis` 列末尾“首见 <件>:<行号>”锚点（每条 basis 只留一个锚点，且为字面首见或本文所述“字面仅一处”的件）。

| 首见件 | 行数 | 代表键 |
| --- | --- | --- |
| `carnap.md`（主条） | 159 | `categorial concepts`、`categoricity question`、`perceptual space`、`phenomenalist language`、`mutually exclusive bases` |
| `carnap.aufbau.md` | 44 | `constructed`、`dark blue`、`extended qualities`、`physicalist constitution`、`function symbol`、`non-primitive terms` |
| `carnap.carnap-quine.md` | 22 | `carnapian meaning postulates`、`descriptive sentences`、`factual content`、`derivability`、`logical laws` |
| `carnap.inductive-logic.md` | 21 | `inductive method`、`confidence level`、`logical rule`、`identity statements`、`pairwise isomorphic` |
| `carnap.reconstruct-sci-theories.md` | 14 | `deductive structure`、`material equivalence`、`partially interpreted`、`physical axioms`、`higher-order quantification` |
| `carnap.methodology.md` | 10 | `certain cases`、`degrees centigrade`、`numerical confirmation`、`inexact concept`、`everyday language` |
| `carnap.semantics.md` | 6 | `contemporary terminology`、`extensional semantics`、`extensionality thesis`、`formally constructed system` |
| `carnap.syntax.md` | 4 | `d-terms`、`including higher-order`、`logic of science`、`mathematical languages` |
| `carnap.tolerance-metaphysics.md` | 3 | `indefinite language`、`meaningful scientific sentences`、`meaningful scientific` |

合计 283。部分键在多文件出现（如 `factual content` 另见 `carnap.reconstruct-sci-theories.md:124`、`logic of science` 另见五个文件共 11 处），上表按本片所判**字面首见**归件；并账时以 `basis` 列为准。

## 4 撞形与并键观察（不并键，仅记录）

1. **`d-terms` / `c-terms` 族**：`en/c/carnap.md:217` 与 `carnap.syntax.md:61` 同述《语言的逻辑句法》§47–48 的成对分类。队列把枚举串切成了 14 个残片键（`consequence valid`、`valid contravalid`、`determinate incompatible content`、`derivable proof demonstrable` 等），本片一律判 `reject_fragment`；真正的概念单位只有 `d-terms` 与 `c-terms` 两条，前者本片判 `deferred`（中译形待回源），`c-terms` 落在 sq1 队列（`state/b6/queue-1.tsv`），**两键宜由主代理一并处置**，否则会出现一侧入册、一侧无键的裂口。
2. **`derivability` 与在册 `derivability conditions`**：本条为《句法》§47 的 d 词项之一（`derivable`／`derivability`），在册 `derivability conditions`＝可导出性条件 指哥德尔可导出性条件，**同形不同义**，本片未并键、按 `deferred` 留池。
3. **`categoricity question` 与在册 `categoricity problem`**：前者为原文变体（`this novel type of categoricity question`），在册后者＝范畴性问题 且 `firstOccurrence` 记 `logical-consequence`（非 carnap），本片按变体并入、不并键。
4. **`conceptual system` 已在册**：在册 `conceptual system`＝概念系统（`firstOccurrence` 记 `concepts`，非 carnap），队列中 `conceptual system`（exact）与 `conceptual systems`（复数）两条均为重复采集，本片判 `deferred` 并未登记，避免与在册键撞形。
5. **`everyday language` 与在册 `ordinary language`**：原文两处（`carnap.methodology.md:25`、`carnap.syntax.md`）均指阐释的 explicandum 可属日常语言；库内 `ordinary language`＝日常语言 已收，本键按变体并入，不另立。
6. **`human control` 类跨件同形**不在本片（见 b5 记录），此处仅记本片内未见跨件同形冲突。

## 5 待回源清单（`deferred` 中 basis 标“待回源”者，共 23 条）

以下键概念可立、首见语境清楚，但中文译形本片只取得单一来源或未见可核文献，故按 BRIEF §2.3“未核证不得写审定”留池，供主代理在后续波次回源核译（本片未登记，不影响 cap）：

| key | 拟译 | 缺口 |
| --- | --- | --- |
| `categorial concepts` | 范畴概念 | 三处语境皆原文引号内纲领用语，汉语文献未见定译 |
| `d-terms` | d 词项 | 叶峰中译前言只述“后承”，未及 §47 的 d／c 分名 |
| `deductive structure` | 演绎结构 | 仅重构纲领的概述句，汉语文献未见定译 |
| `derivability` | 可导出性 | 与在册 `derivability conditions` 同形不同义，需先避撞形再定 |
| `descriptive sentences` | 描述语句 | 《句法》§50 对举，仅一处字面命中；叶峰前言未及 |
| `extended qualities` | 延展性质 | 陈启伟译本目录无此条 |
| `extensional semantics` | 外延语义学 | 中文有通行用法（陈波、朱水林），但未见审定名词库命中 |
| `extensionality thesis` | 外延性论题 | 与《构造》§43／§45 的 Thesis of Extensionality 易混，须分清**自然语言**版与《构造》版 |
| `factual content` | 事实内容 | 三处语境，《可检验性与意义》时期用语，汉语文献未见定译 |
| `finitely restricted` | 有穷受限 | “molecular” language 的界定用语，无中译可核 |
| `hyperintensional` | 超内涵的 | 汉语哲学文献有“超内涵”用法，但未见权威译形，且与在册 `intension`＝内涵 的构词关系需核定 |
| `indefinite language` | 不定语言 | 与 `definite` 对举，在册 `indefinite`＝不定的 仅为词根 |
| `informal explanations` | 非正式说明 | 《构造》§75–81 的 K 记法体例用语，无中译可核 |
| `interpreted languages` | 解释语言 | 仅一处字面命中，与 `formal` 对举的用法需与“解释”通译分流 |
| `language choice` | 语言选择 | 与在册 `principle of tolerance` 相邻但非同一概念 |
| `meaningful scientific sentences` | 有科学意义语句 | 仅一处字面命中 |
| `mutually exclusive bases` | 互斥基础 | 原文引号内 TM1 §16 表述，汉语文献未见定译 |
| `non-primitive terms` | 非初始词项 | 与在册 `primitive (relation)`＝原始的（关系）为对称键，译形须与之配套 |
| `partially interpreted` | 部分解释的 | 与在册 `theoretical language`／`empirical adequacy` 同族，译形待核 |
| `perceptual space` | 知觉空间 | 陈启伟译本目录无此条；与《构造》构造梯级绑定，须回源 |
| `phenomenalist language` | 现象主义语言 | 在册 `phenomenalist constitution`＝现象主义构造 为上位，本键为语言层，译形待核 |
| `physical axioms` | 物理公理 | P 规则所设的物理初始句，汉语文献未见定译；宜与 `logical rule` 一并裁定 |
| `physicalist constitution` | 物理主义构造 | 与在册 `phenomenalist constitution`／`constitution system` 构成对举，仅一处语境 |

须知：本片另有 5 条 `deferred` 属“在册比对核／普通技术词汇判定”而非“待回源”，其译形取自在册既成译名，不需回源：`formal theories`（形式理论）、`mathematical languages`（数学语言，由在册 `formal language` 族分担）、`model-theoretic notion`（模型论式概念，由在册 `model-theoretic truth`／`empirical adequacy` 分担）、`onto structure-preserving mappings`（满射且结构保持的映射，在册 `isomorphism`＝同构 已收该概念）、`fixed interpretation`（固定解释，普通技术词汇）。另有 `logic of science` 见 §2 第 1 条，按“概念称名可立、cap 受限”处理，其译形已核（德文 *Wissenschaftslogik*、英译篇题 *The Task of the Logic of Science*，中译取“科学逻辑”）。

## 6 未决

1. 本片无 `merge_request`：所有与在册键的对应关系均按“变体并入”处理（`deferred`），未提出并键申请。若主代理认为 `d-terms`／`c-terms`、`derivability`／`derivability conditions`、`logic of science`／`logical syntax` 三组应按并键处理，请在本片之外另立裁定，本片不追改。
2. §2 四条漏登候选的处置（增补／留待）需主代理明示；本片按 BRIEF 约束不写 `registered`，`counts` 的 `new_registered` 保持 0。
3. 队列 `freq` 一律为 2，而全篇字面命中数显著更高（如 `inductive method` 15、`logic of science` 11）；本片按 BRIEF §2.1 以队列 `freq` 为准填表，实际分量记于 `basis`，两者差异属候选池生成口径问题，非本片可改。
