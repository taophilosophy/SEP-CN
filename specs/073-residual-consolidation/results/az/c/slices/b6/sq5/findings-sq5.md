# 073-I-c 第四轮回扫（b6）sq5 片裁定发现与未决项

- 日期：2026-12-29　owner：sq5　契约：`state/b6/BRIEF-b6.md`
- 输入：`state/b6/queue-5.tsv`（281 行，5 件：`church` 75／`chance-randomness` 156／`consciousness-temporal` 26／`common-knowledge` 22／`counterfactuals` 2）
- 源文：`en/c/church.md` 与 supplementA–F；`en/c/chance-randomness.md` 与 algorithmic-randomness／basic-chance／initial-conditions／proofs；`en/c/consciousness-temporal.md` 与 figdesc／specious-present；`en/c/common-knowledge.md` 与 example2-1、proof2-04/05/08/11/15/16/17/18、proof3-01/04/07/11/12、rubinsteinsproof；`en/c/counterfactuals.md` 与 debates
- 口径：本片 281 行逐条出口；`cap=4` 只限入册条数。church 的 4 个名额已在 sq4 用掉，本片 church 行一律 `deferred`／`reject_*`／`merge_request`，无一 `registered`。
- 只读裁定：未写库、未提交、未跑 cargo／rustc、未调子代理；写盘仅 `state/b6/sq5/`。

## 0 计数摘要

| 件 | 队列 | 裁定 | 入册 | 出口分布 |
| ---- | ---- | ---- | ---- | ---- |
| church | 75 | 75 | 0 | reject_fragment 47／deferred 14／reject_trunc 13／merge_request 1 |
| chance-randomness | 156 | 156 | 4 | reject_fragment 69／deferred 47／reject_trunc 26／merge_request 10／registered 4 |
| consciousness-temporal | 26 | 26 | 2 | reject_fragment 14／deferred 6／registered 2／reject_trunc 2／merge_request 2 |
| common-knowledge | 22 | 22 | 1 | reject_fragment 14／reject_trunc 4／registered 1／verify 1／deferred 1／merge_request 1 |
| counterfactuals | 2 | 2 | 0 | reject_fragment 1／merge_request 1 |
| 合计 | 281 | 281 | 7 | registered 7／verify 1／merge_request 15／deferred 68／reject_trunc 45／reject_fragment 145 |

## 1 已入册（各片 cap 内，未凑数）

| 件 | key | 译名 | 档 | 锚点 | 定形依据 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| chance-randomness | computable sequence | 可计算序列 | B_check | chance-randomness:172 | 非循环图灵机逐位输出的无限序列；陈光还《可计算函数》（高教社 2013）第三章第 2 节日录“可计算函数的可计算序列”，杨睿之《可计算性理论》讲义（复旦 2021）通篇用“可计算”；2026-12-29 检索，未标审定 |
| chance-randomness | admissible subsequence | 容许子序列 | B_check | chance-randomness:180 | 与在册 admissible place selection＝容许位置选择 同族同取“容许”；张鸿林、葛显良《英汉数学词汇》（第 3 版，清华 2018）admissible sequence＝容许序列、subsequence＝子序列 合形；2026-12-29 检索，未标审定 |
| chance-randomness | statistical test | 统计检验 | B_check | chance-randomness:223 | Martin-Löf 框架的技术用语；中国科大《概率论与数理统计》讲义 7.1.1“检查的方法与过程称为（统计）检验”、国家统计局〈什么是假设检验〉（2023）、贾俊平《统计学》第 8 章；队列原标 `italic`，按 phrase 处置 |
| chance-randomness | pseudorandom sequences | 伪随机序列 | B_check | chance-randomness:365 | 万哲先《代数和编码》（第 3 版）第三章“伪随机序列介绍”、杨鸿文《通信原理》（第 5 版）10.2、清华《流密码》3.1 三源同形；2026-12-29 检索，未标审定 |
| consciousness-temporal | time perception | 时间知觉 | B_check | consciousness-temporal:567 | 陈群志〈詹姆士的时间哲学及其现象学效应〉（《学术月刊》2016 年第 4 期）将 *the perception of time* 作“时间知觉”，何亭〈时间知觉的研究综述〉（《心理学进展》2019）同 |
| consciousness-temporal | temporal spread | 时间铺展 | B_check | consciousness-temporal:57 | Dainton 时间意识模型枢纽语（specious-present:49 “a temporal spread of content”）；汉语未见定译，取 spread＝铺展 直译；赵猛〈时间性与触发现象学〉（《哲学研究》2023 年第 10 期）以“时间延展”述延展模型，属近族非本键 |
| common-knowledge | weak links | 弱连接 | B_check | common-knowledge:660 | Chwe 集体行动分析用语；与原文 link（非 Granovetter 的 tie）对形取“连接”；张敏、朱明星（《信息资源管理学报》2015 年第 3 期）、张胜兵〈弱连接对不同类型在线社交网络信息传播范围的影响研究〉（2015）均作“弱连接” |

七条全取 `B_check`：均在库内无既有键，译形依据为中文学界／教材／期刊的双证或多证，而非审定名词库直接命中，故本片不写“审定”。

## 2 待回源（1 条 `verify`）

| 件 | key | freq | 缺口 |
| ---- | ---- | ---- | ---- |
| common-knowledge | reflexive indicator | 2（files 2） | Definition 2.10 界定 reflexive common indicator（RCI1–RCI4），Prop 2.11 用 common reflexive indicator，属技术项；indicator 汉语通行“指示词”，但“自反指示（词）”未见文献配对，译形待回源核。原件 cap 已由本片 1 条登记占 1 个名额，未满，下一轮可优先回源后入册 |

## 3 并键申请（交主代理执行；本片未并任何键）

1. `church / intuitively computable functions` → 在册 `intuitively computable`＝直观可计算 的复数名词化形，同指一物；申请并入或作别名（church.md:20、supplementA:60）。
2. `chance-randomness / initial credence`、`initial credence function` → 在册 `credence function`＝信念度函数 的限定复合形（Lewis 初始信念度函数），同指；两条一并申请并入（chance-randomness:41、basic-chance:15）。
3. `chance-randomness / prefix-free complexity` → 在册 `prefix-free kolmogorov complexity`＝无前缀柯尔莫哥洛夫复杂度 的简写形，同指；申请并入或作别名（chance-randomness:233）。
4. `chance-randomness / possible outcome` → 在册 `possible outcomes`＝可能后果 的单数变体（chance-randomness:301）。
5. `chance-randomness / chance` → 通名；在册 `objective chance`＝客观机遇、`chance process`＝机会过程 已分担，申请并入 `objective chance` 或按白名单别名折叠（全文 213 处）。
6. `chance-randomness / thermodynamic asymmetry` → 在册 `thermodynamic time asymmetry`＝热力学时间非对称性 的简写形（chance-randomness:428）。
7. `chance-randomness / effectively computable functions` → 在册 `effectively computable`＋`computable function`＝能行可计算／可计算函数 的复合复数形（chance-randomness:136）。
8. `chance-randomness / natural classes` → 在册 `natural kind`＝自然种类（亦作“自然类”）的复数形（algorithmic-randomness:37、basic-chance:87）。
9. `chance-randomness / schnorr’s notion` → 指 Schnorr 随机性概念，在册 `schnorr randomness`＝Schnorr 随机性 为正面键（chance-randomness:266）。
10. `chance-randomness / von mises randomness` → 性质侧异名；在册 `vm-random sequences`＝冯·米塞斯随机序列 为序列侧主键，建议并入或按分行原则在译名注中说明两侧（chance-randomness:172）。
11. `consciousness-temporal / single specious present` → 在册 `specious present`＝显似现在 的限定复合形（“单一显似现在”），同指单个时段（consciousness-temporal:423、specious-present:18、49）。
12. `consciousness-temporal / temporally extended experience` → 在册 `temporally extended`＝时间上延展的 与 `temporal experience`＝时间经验 的复合形（consciousness-temporal:325）。
13. `common-knowledge / objective aumann correlated` → 在册 `aumann correlated equilibrium`＝奥曼相关均衡 的限定变体（命题 3.11 的“客观”限定语境），建议并入或在译名注中说明（proof3-11:11）。

## 4 疑似撞形（只记疑似，不改键不并键）

- `right hand`（church.md:241“right hand disjunct”／chance-randomness.md:295“right hand side”）↔ 日常用语“右手”。同一英文词在多件中出现、所指皆为行文方位，不构术语；两件同形键各自 reject_fragment，不并键。
- `uniqueness (linearity)`（counterfactuals.md:416、debates:110 的世界排序约束“无并列最近世界”）↔ 在册 `Uniqueness`＝唯一性（限定摹状语境的唯一性，terms.tbx 记“审定作独创性”为著作权义不采）。**同形不同义**：本条为反事实相似性排序的技术约束，与摹状词唯一性分属两域，按同形不同义分行原则申请另起一行（counterfactuals 义，译名宜作“唯一性（线性）”并在注中区分），不并键。
- `schnorr’s theorem`（chance-randomness:244 §2.3 标题）↔ 中文可计算性讲义多径称“Schnorr 定理”，人名音译形“施诺尔”与“肖尔”并存；本片判 deferred 留池，未立译名，避免凭单一语境定形。
- `weak links`（本片入册“弱连接”）↔ 社会学界更常用的“弱关系”（Granovetter 的 tie 语境，边燕杰、邱泽奇等）。两形分属 link／tie 两个英文词：本键与原文 link 对形取“连接”，若后续词条出现 ties 语境，应另立“弱关系”而非复用本键。
- `temporal spread`（本片入册“时间铺展”）↔ `temporal extension`＝时间延展（在册）。二者近而不等：前者指“一段内容在时间上的宽度分布形态”，后者指“经验或对象在时间上的延展性质”；译文须按语境区分，勿混用。
- `statistical test`（本片入册“统计检验”）↔ `significance test`／`hypothesis testing`／`statistical hypothesis testing`（本片均留池）。四者近义成族，若以后逐一入册，须先在译名注中划清 Martin-Löf 检验、显著性检验、假设检验三层，防止四处译名互串。

## 5 类型纠偏（键形／type 与正文术语不符）

| 件 | key | 队列 type | 正文实况 | 本片处置 |
| ---- | ---- | ---- | ---- | ---- |
| church | intuitive／mentioned／seem | italic | 原文斜体标举的单词，非术语 | reject_fragment |
| chance-randomness | statistical test | italic | Martin-Löf 框架技术词，正文斜体标举 | registered（按 phrase 处置，见 §1） |
| chance-randomness | chance／computable／typical | italic | 形容词／通名，原文斜体标举 | deferred／deferred／deferred |
| chance-randomness | chance principle | person | 具名原则（BCP），非人名 | reject_trunc（截断形；全形 b3 留池） |
| chance-randomness | mises randomness | person | 人名限定术语（von Mises randomness），非人名本身 | reject_trunc |
| consciousness-temporal | stills | italic | 电影模型类比用语（静帧），原文斜体 | deferred |
| common-knowledge | proof of lemma | topic | 节标题泛称（Proof of Lemma 2.15） | reject_fragment |

另：queue `type=person` 仅 2 行（`chance principle`、`mises randomness`），皆非人名，未产生 `person_line`；本片无 `persons-sq5.tsv` 数据行（表头照 BRIEF 保留）。

## 6 未决

1. **church 件级状态**：本片 75 行为尾段，件级余量 132 行属 sq4 片；`counts` 记 `status=部分`、`deferred=0`（按 BRIEF §3“deferred＝未入队余量＝queue − adjudicated”）。若主代理按件级闭合口径统计，church 全件尚未裁尽，须以 sq4 片台账合计判断。
2. **church 下一轮优先键**：`structured propositions`（结构化命题，supplementE:227、supplementF:147 两文件语境，语言哲学核心词）、`turing computable`（图灵可计算的，church.md:64/113、supplementA:68 三处）、`semantical predicates`（语义谓词，塔斯基层级用语）、`structure principle`（罗素结构原则）、`type restrictions`（类型限制）、`logistic theories`（逻辑理论）六条术语性成立，本片因 cap 已满仅判 `deferred`，建议主代理列为 church 件下一轮 cap 候选。
3. **chance-randomness 留池技术词**：本片 `deferred` 47 条中术语性成立的有 `schnorr’s theorem`、`computable randomness`、`duplicate trials`、`deferred` 的 `biased subsequence`、`decompression function`、`digit frequency`、`effective open sets`、`effective tests`、`finite binary sequences`、`individual sequence`、`initial substring`、`limit relative frequencies`、`normal sequence`、`possible outcome sequences`、`probabilistic laws`、`recursive significance tests`、`sequential test`、`statistical hypothesis`、`statistical hypothesis testing`、`chance distribution`、`uniform measure`、`universal function`、`ville’s result`、`time-reversal invariant` 等。这批成族（Martin-Löf 检验族／压缩族／测度族），单条登记会割裂族谱，建议下一轮按“族”一次裁定，先定 `statistical test` 为族首、诸派生形随族定形。
4. **`temporal spread` 与已入册 `extended contents`／`temporally extended` 的分工**：b5 已入 `extended contents`＝延展内容（Broad 混合模型）、`temporally extended`＝时间上延展的。本片 `temporal spread` 取“铺展”而非“延展”，三键构成“内容—性质—分布形态”三层；若主代理认为两形过近，可将 `temporal spread` 改判 `deferred` 并把名额让给 `time diagram`（后者本片判术语性不足）。此为本片唯一需主代理复核的译法抉择。
5. **`weak links` 译名路线**：本片取“弱连接”（link 对形、网络科学通行），与社会学界“弱关系”（tie 语境）分列。若主代理判定 common-knowledge 整件宜统一用社会学“关系”系列（与在册 `collective action`、`common knowledge` 的社会科学哲学归属一致），可改判“弱关系”，并同步处理 b5 已留池的 `strong links`。此决定影响后续 tie 族全部译名，建议一次定调。
6. **`objective aumann correlated` 的 D4 与并键之争**：proof3-11:11 的“客观奥曼相关均衡”在原文是与非客观（主观）相对的限定语，不纯是词形变体；本片按 BRIEF §2.6“不自造键”判 `merge_request`，若主代理认为应作 D4 分行（客观／主观两义），须回源核 §3.3 命题 3.11 的 objective 用法后再定。
7. **church `independent names` 与在册 `individual concepts` 的层级**：原文 church.md:423 将“infinity of independent names”与“primitive and independent concepts”并举，二者是表达式与概念两侧而非上下位；本片判 `deferred` 而非 `merge_request`，如后续立键须与 `individual concepts` 并列而非隶属。
8. **b6 片次编号**：本片输出置于 `state/b6/sq5/`（BRIEF §3 指定），而 b3／b4／b5 的历史切片产物在 `specs/073-residual-consolidation/results/az/c/slices/b<N>/sq<N>/`。b6 目前 `specs/.../slices/b6/` 下只有 sq1–sq3，sq4／sq5 未见落盘（sq4 church 40 行 4 条登记由何片承载需主代理核对）。本片按指令只写 `state/b6/sq5/`，未向 specs 目录复制。

## 7 自检

1. 队列 281 行＝adjudication 281 行，slug／key 集合与 `queue-5.tsv` 逐行一致（脚本比对通过）。
2. `concepts` 7 行＝`new_registered` 7 行；`D_grade` 为 D1（5）／D2（2），无 D3。
3. `subjectField` 7 条全取 `state/ic-b3/subject-fields.txt` 的 36 个受控值，自由文本 0。
4. `grade` 仅取 C_deferred／B_check（本片无 A_direct／I_person／W_work）；`exit` 仅取 registered／verify／deferred／reject_fragment／reject_trunc／merge_request。
5. `relatedConcept` 全部目标键经 terms.tbx grep 核验实存；单条 ≤4 项。
6. 三个表（b3／b4／b5）对本片 281 键的已裁记录逐键比对：唯一交集为 `lands heads`——b5 曾以 `counterfactuals` 件语境裁为 `reject_fragment`，本片 `chance-randomness` 件同形键按本件语境另裁为 `reject_fragment`，未重复登记任何已裁键；队列内 `right hand` 跨两件各现一次（slug 不同，非重复键）。
7. 引号统一用弯引号“”，无直角引号；UTF-8 无 BOM、LF。
8. 声明：未写库、未提交、未跑 cargo／rustc、未调子代理。
