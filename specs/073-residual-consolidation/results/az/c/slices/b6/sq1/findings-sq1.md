# 073-I-c 第四轮回扫（b6）sq1 片裁定发现与未决项

- 日期：2026-12-29　owner：sq1　契约：`state/b6/BRIEF-b6.md`
- 输入：`state/b6/queue-1.tsv`（单件 `carnap`，283 行，全件共享 cap=4）；源文 `en/c/carnap.md`（1,477 行）与 8 个补充页（`carnap.aufbau`／`carnap.carnap-quine`／`carnap.inductive-logic`／`carnap.methodology`／`carnap.reconstruct-sci-theories`／`carnap.semantics`／`carnap.syntax`／`carnap.tolerance-metaphysics`）。
- 口径：283 行全部逐行出口（无留空）；`adjudicated=283`、`deferred` 列（未入队余量）＝0，status=完成。
- 出口分布：registered 4／verify 10／deferred 65／reject_fragment 163／reject_trunc 35／person_line 3／work_line 2／merge_request 1。概念行 4，人名行 5（3 条 existing＋1 条 proposed_new，另含条目本人）。
- 落盘节奏：按 BRIEF §4 每约 40 行增量写入 `adjudication-sq1.tsv`（五次追加：79→138→182→221→261→283）。
- 核验：文件 UTF-8 无 BOM、LF、8 列齐整；键序与 `queue-1.tsv` 逐行比对零错位；无重复键；`relatedConcept` 目标键均经 `terms.tbx` 11191 条 conceptEntry 逐条核存在，未臆造。

## 1 已入册（cap=4，本片占满；sq2／sq3 遇本件只可 deferred／reject_*）

| key | 译名 | 档 | 锚点 | 依据（理由＋首见＋凭证类型） |
| --- | --- | --- | --- | --- |
| intensional isomorphism | 内涵同构 | B_check | carnap | 概念为《意义与必然性》§15 立名、用以解释同义性强于 L-等价者；译形双证：李大强《分析悖论的分析》（《哲学研究》2006 年第 6 期）明写卡尔纳普“内涵同构（Intensional Isomorphism）”，另《当代内涵逻辑的理论发展》同译；首见 carnap.md:263，另 carnap.semantics.md:86；凭据类型：中文文献双证＋原文语境核 |
| statistical probability | 统计概率 | B_check | carnap.inductive-logic | 概念为概率₂（长期相对频率），carnap.inductive-logic.md:9 有定义句；译形佐证：江天骥《二十世纪的归纳逻辑》明言“客观概率、统计概率或物理概率，大致相当于卡尔纳普的概率2”，潘沁《鲁道夫·卡尔纳普概率确证理论及其方法论意义》以统计描述对举逻辑概率；凭据类型：中文文献核＋原文语境核 |
| physicalist language | 物理语言 | B_check | carnap.reconstruct-sci-theories | 概念为卡尔纳普 1930 年代用以取代现象主义语言的统一科学通用语，carnap.reconstruct-sci-theories.md:52–54 三处语境；译形双证：刘永谋《论纽拉特的技治主义思想》（《人民论坛·学术前沿》2022 年 3 月）通篇作“物理语言／物理主义语言”，吴肃然《论操作化》（《社会》2013 年第 5 期）作“物理语言”；凭据类型：中文文献双证＋原文语境核 |
| semantic systems | 语义系统 | B_check | carnap | 概念为《意义与必然性》中给语言配指称规则与内涵算子的整体框架，carnap.md:243 与 carnap.semantics.md 两处；译形双证：马亮《卡尔纳普意义理论》（社科文献出版社 2006）以“语义系统”对应 Meaning and Necessity 之 semantic systems，《论卡尔纳普的意义理论》博士论文同译；凭据类型：中文文献双证＋原文语境核 |

四条均取 `B_check`：四者皆非在册术语库既有条目（本片已以 11,191 条 conceptEntry 全量比对，零命中），译形依据来自中译本／中文期刊双证而非审定名词库直接命中。**本片未对任何条目写“审定”**。

## 2 cap 占用与后续片约束

- 本片已登记 4 条，`carnap` 本件全波 cap（4）**已由 sq1 占满**。sq2、sq3 遇 `carnap` 行一律只能 `deferred`／`reject_*`，并须注明“本件 cap 已由 sq1 占满”。
- 本片因 cap 而 `deferred` 的高价值候选（按价值排序，供主代理在放宽 cap 时优先复核）：
  1. `confirmation function`（确证函数，c-函数，LFP 首章立名；carnap.inductive-logic.md 4 处）——本片判 `verify`（译形仅单一硕士论文口径）。
  2. `quasi-syntactical sentences`（拟句法语句，《句法的逻辑句法》§63–64；carnap.semantics.md:62 有完整定义）——本片判 `verify`（中译“拟句法／准句法／伪句法”三说并行）。
  3. `absolute confirmation`（绝对确证；carnap.methodology.md:33 有阈值定义句）与 `incremental confirmation`（增量确证，同段对举）——前者本片判 `verify`。
  4. `unrestricted quantification`（无限制量化，语言 II 特征；carnap.syntax.md:25、carnap.tolerance-metaphysics.md:25）。
  5. `semantic turn`（语义学转向；carnap.md:243“took the semantic turn”）。
  6. `phenomenal similarity`（现象相似性，准分析的二元关系 Ae；carnap.methodology.md:67 定义）。
  7. `c-terms`（c-词项，《句法的逻辑句法》§47–48 与 d-terms 对举；carnap.syntax.md:61）。
  8. `scientific object language`、`epistemic interpretation`、`formal learning theory`（均为单一语境、定义句明确者）。

## 3 待回源（10 条 verify，与 §2 名单一致，此处只记缺口）

| key | freq | 缺口 |
| --- | --- | --- |
| scientific object language | 4 | 中译形未获双证；“科学对象语言”属直译，需中译本或期刊核对 |
| semantic turn | 3 | “语义学转向”为通行说法，未见权威文献定名 |
| unrestricted quantification | 3 | 中译有“无限制量化／不受限量化”两说，需定一 |
| absolute confirmation | 3 | 中译形未见可核文献（另见 incremental confirmation 未被本片入队） |
| confirmation function | 3 | “确证函数”仅见单一硕士论文口径；与在册 confirmation measures＝确证测度 需区分 |
| epistemic interpretation | 3 | 原文引号内命名，中译形未见可核文献 |
| formal learning theory | 3 | “形式学习理论”为直译，未见权威文献 |
| phenomenal similarity | 3 | 中译形未见双证；且与在册 similarity＝相似性、similarity circles＝相似圈 同梯级，需防重叠 |
| quasi-syntactical sentences | 3 | “拟句法／准句法／伪句法”三说并行，须以中译本定一 |
| c-terms | 2 | “c-词项”为直译；与 d-terms 成对，宜成对处理 |

## 4 并键申请（交主代理执行；本片未并任何键）

1. `carnap / carnap’s internal-external distinction` → 在册已有 `internal questions`（内部问题）与 `external questions`（外部问题），本键为二者合称的所有格复合形；建议并入该二键之并置关系、不另立。原文 carnap.inductive-logic.md:109 语境核；首见同处。**本片已标 exit=merge_request**，未登记。
2. 大批“人名／限定语＋在册键”的复合形（本片判 `deferred` 或 `reject_fragment`）建议由主代理在别名白名单一次折叠，逐条不立键：`carnapian frameworks`、`carnapian intensions`、`carnap’s extensionalism`、`carnap’s radical reductionism`、`carnap’s rational reconstruction`、`carnap’s logical syntax`、`semantic framework`、`scientific theoretical terms`、`abstract semantic entities`、`underlying framework`、`framework construction`、`logical reconstructions`。
3. 单复数／连字符变体（本片守前判、`deferred`）：`semantic rule`（对在册 semantic rules）、`scientific concept`（对 b4 入册 scientific concepts）、`external question`（对在册 external questions）、`analytic synthetic distinction`（连字符脱落的在册 analytic-synthetic distinction）、`atomic sentence`（对 b5 判 deferred 的 atomic sentences）、`axiom system`（对在册 axiomatic system）、`classical propositional logic`（对在册 propositional logic）、`two-dimensional visual field`（对在册 visual field）、`standard explicit definitions`、`priori`（对在册 a priori）。

## 5 疑似撞形（只记疑似，不改键不并键）

- `statistical probability`（本片入册，概率₂）↔ 概率论教科书的“概率的统计定义”：后者是任意随机事件的概率定义，前者是卡尔纳普对 probability₂ 的专门称名。若在后继条目中作普通统计用语出现，须以“卡尔纳普概率₂”语境限定，不可径引本键。
- `physicalist language`（本片入册）↔ 纽拉特的“物理主义语言”：两者所指不完全同（纽拉特取宽泛时空述语，卡尔纳普取可还原为物理学述语的人工语言）。若在纽拉特本条目立键，宜另立或加限定，不与本键并。
- `intensional isomorphism`（本片入册）↔ Church 的 “intensionally isomorphic” 与 Davidson 的 “quasi-intensionally isomorphic”：后二者是丘奇在卡尔纳普定义上所作的简化与变体（见 Church 1954、Davidson 1963），非同一概念，不可折叠。
- `semantic systems`（本片入册）↔ 一般语言哲学用语“语义系统”（如 Montague 语义学的 semantic system）：本键专指《意义与必然性》之 “semantic systems”，若在蒙塔古语境出现须加限定。
- `carnap’s mind`、`carnap’s terms`、`carnap’s papers` 一类所有格泛称：本片一律 `reject_fragment`，但此类检索片段数量大（163 条 reject_fragment 中约九成为“人名／限定语＋泛称”形），提示队列生成器对“人名所有格＋抽象名词”未设过滤。

## 6 未决（提请主代理裁定）

1. **`basic relation` 的口径冲突（本片未反转前判）**：陈启伟译本目录第 61／75／108 节明作“基本关系（Er）”，译形凭证其实齐备；但 b5 已就复形 `basic relations`（freq 5）判 `deferred`，理由是在册 `primitive (relation)`＝原始的（关系）分担其负载。同件同概念在两片出现相反结论的基础，本片守“不反转前判”只判 `deferred`，请主代理定夺：若认为“基本关系”应立，b5 前判须一并改判（涉及 b5 已结片的 counts 与 concepts）。
2. **`similarity relations` 同型问题**：b5 就单形 `similarity relation` 判 `verify`（理由为 cap 让位），本片复形判 `deferred`（理由为在册 similarity／similarity circles 分担）。同一键的两种处置理由不一致，请统一。
3. **`bei inhaltlicher` 的 type**：队列标 `phrase`，实为德语短语（原文方括号内 `bei inhaltlicher Deutung`）。本片按队列列值填 `phrase`、在 basis 内注明实为德语词；若主代理要求 type 列如实反映键形，可改 `foreign`（同片 `spielraume` 即按 foreign 出）。
4. **`pierre wagner` 的人名登记**：persons.tbx 未收；其人身份经 IdRef 057580448、fr.wikipedia、巴黎一大个人页三源核对（法国，1963–，巴黎一大逻辑学教授、IHPST 所长 2018–2023）。本片在 `persons-sq1.tsv` 标 `proposed_new`，未写库；请主代理决定是否入册（注意与作曲家 Wagner, Richard 及 F.W.H. Wagener 均异人，撞形已在 persons 表内有过裁定）。
5. **`modalities and quantification`、`theoretical concepts in science` 走 work_line**：二者均为卡尔纳普论文篇名（1946 JSL、1959a 讲稿），非书名。BRIEF §2.7 只写“书名→work_line”，与 b5 片 `wittgenstein’s picture theory`（学说名走 work_line）的先例合看，本片按“著作/篇名一律 work_line”执行；若主代理认为论文篇名应另设出口值，请一并修订出口词表。
6. **`scientific object` 与 `scientific object language` 的关系**：前者本片判 `deferred`（泛称，负载由在册 object language／scientific language 分担），后者判 `verify`（概念可立但 cap 已满）。若主代理后续立 `scientific object language`，须同时确认 `scientific object` 是否随之立键，以免上位缺失。
7. **`object level` 与在册 `object language`／`metalanguage` 的层级关系**：本片判 `deferred`（认为负载已由二键分担）。若主代理认为“对象层次／元层次”这对层级用语本身即为独立术语（原文 carnap.md:191 有 “object-level sentence” 用法），可改判立键。
8. **跨片口径提示（只读观察，本片未改任何他片文件）**：`state/b6/sq2/counts-sq2.tsv` 的 evidence 记“carnap 全波 cap=4 已由 sq1 独占四条（formation rules、simple type theory、structural content、conceptual engineering）”。该四键实为 **b3 轮回**入册者（见 `specs/073-residual-consolidation/results/az/c/adjudication-b3.tsv`），非本轮回 b6／sq1 所登；本轮 sq1 实登四条为 `intensional isomorphism`／`statistical probability`／`physicalist language`／`semantic systems`。sq2 因此得出的 `new_registered=0` 结论在效果上与“cap 已被 sq1 占满”一致，惟所引四键不对。请主代理并账时以本片 `concepts-sq1.tsv` 的四行为本轮 sq1 的 cap 占用凭证，并复核 sq2 的 evidence 表述。
