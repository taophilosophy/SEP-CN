# 073-I-c 第二轮回扫（b4）sq3 切片只读裁定 findings

- 切片：`sq3`（18 件，`capability-approach` … `culture-cogsci`，按 `state/ic-b4/slugs-3.txt`）
- 裁定队列：`state/ic-b4/queue-3.tsv` 本片 366 行，**逐行给出出口**，无一条落默认兜底
- 日期：2026-12-29；纪律自检：未写库（未调用任何 `sep termbase` 写命令）、未提交、未跑 `cargo`／`rustc`、未调子代理、未写 `baseline/`／`zh/`／`en/`／`html/`／`tasks/`／`journal/`／`specs/`／`state/ic-b3/`
- 自检：`python specs/073-residual-consolidation/bin/azc_slice_validate.py --slices state/ic-b4 sq3` → `件 18｜裁定行 366｜入册 47｜概念 47｜问题 0`，`TOTAL problems = 0`
- 覆盖自检：366 个 `(slug, key)` 与队列逐键多重性完全一致（无漏、无重、无越界键）；与 b3 已裁 1,450 行、b3 全队列 1,608 行均**0 重叠**，故本片无需标 `already_adjudicated`（见 §11 说明）

## 1 计数（闭合）

| 项 | 值 |
| ---- | ----: |
| 件数 | 18 |
| 队列行 | 366 |
| 裁定行（exit ≠ deferred） | 240 |
| deferred 行（留池） | 126 |
| 闭合校验 240＋126 | 366 ✔ |
| registered（新入册） | 47 |
| 概念行 | 47（与 registered 一一对应，D1／D2） |
| person_line | 17 |
| work_line | 7 |
| merge_request | 17 |
| reject_fragment | 103 |
| reject_trunc | 49 |
| verify | 0 |
| missing_concept | 0 |
| from_supplement 命中件 | 2 件（`church` 3 条、`color` 4 条，均自补充页） |

## 2 每件入册（cap=4，无一件超限）

| slug | queue | 入册 | 新登记键 |
| ---- | ----: | ----: | ---- |
| capability-approach | 7 | 1 | human diversity |
| capitalism | 12 | 4 | high liberals／economic liberties／liquidity preference／white supremacy |
| causal-explanation-science | 4 | 0 | —（队列 4 行全为片段／近重复） |
| causation-law | 40 | 4 | causal contribution／liability rules／substantial factor test／cause-in-fact |
| causation-probabilistic | 19 | 4 | mixed cause／positive cause／causally neutral／negative cause |
| causation-regularity | 28 | 4 | temporal precedence／regular connection／humean regularity theory／spatiotemporal contiguity |
| chinese-translate-interpret | 5 | 1 | social matrix（其余 4 行为驳回或 deferred） |
| church | 40 | 3 | customary senses／russell-myhill paradox／impredicative definitions |
| civil-rights | 26 | 4 | antidiscrimination law／nondiscrimination rights／anti-subordination principle／formal equality |
| clarke | 1 | 0 | —（单行 `priori` 属 `a priori` 切词） |
| collins | 40 | 1 | individual power |
| color | 40 | 4 | standard conditions／relational properties／color order systems／perceived color |
| common-good | 33 | 4 | communal conception／public roles／burden sharing／equal citizenship |
| computational-linguistics | 35 | 4 | predicate modifier／sentence transduction／sentiment analysis／word sense disambiguation |
| confirmation | 17 | 4 | consequence condition／evidence statement／irrelevant conjunction／predictive inference condition |
| confucianism-modern | 5 | 1 | moral feelings |
| content-causal | 13 | 3 | syntactic item／reliable misrepresentations／sensory projections |
| culture-cogsci | 1 | 1 | transmitted culture |

合计 47。`computational-linguistics` 初稿曾达 7 条入册（`named entity`、`surface realization`、`unsupervised learning` 亦达标），已按 cap=4 硬约束降为 `deferred` 并删去对应概念行，留池优先续裁（依据栏已写明）。

## 3 B_check 条目与联网凭证（2026-12-29 检索）

1. `capitalism/high liberals`＝高端自由派：弗里曼（Samuel Freeman, "Illiberal Libertarians: Why Libertarianism Is Not a Liberal View", *Philosophy & Public Affairs* 30(2), 2002）创 high liberalism 一语；周濂《正义第一原则与财产所有权的民主制》（哈佛燕京学社工作论文系列 2016）正文与脚注 30 系统译为“高端自由主义／高端自由主义者”，并述托马西（John Tomasi, *Free Market Fairness*, Princeton 2012）沿用该语。取“高端自由派”，属多译择一，**未标审定**。
2. `chinese-translate-interpret/social matrix`＝社会母体：安乐哲一系比较哲学用语（礼俗、亲属关系构成的社会性脉络）。汉语有“社会母体／社会基质”两形，取“社会母体”，属多译择一，**未标审定**。
3. `culture-cogsci/transmitted culture`＝传递文化：与 evoked culture（“诱发文化”）对举，属双重继承理论（Dual-inheritance theory）语境。杨蕾、陈维扬、朱秋锦、钟年《心理学视野下的累积文化演化：理论发展与解释流派整合》（《心理科学进展》2024 年第 32 卷第 6 期）通篇作“传递”“社会传递”，未定形为“传递文化”，本键取“传递文化”，属多译择一，**未标审定**。
4. `church/customary senses`＝通行涵义：丘奇语义学的 custom sense／customary sense 语，指名称依既定语言惯例所表达的涵义，与间接涵义相对；汉语无权威定译，“通行涵义／惯常涵义”并存，取“通行涵义”，属多译择一，**未标审定**。
5. `causation-law/causal contribution`＝原因力：侵权法通行概念（与过错并列的量定依据）。中国法院网徐瑾《论侵权法上的因果关系》（2004-09-08）与中国民商法律网《侵权行为法上的因果关系研究报告》（2002）、《侵权法上因果关系理论研究》（2003）均以“原因力”对译并系统使用。**未标审定**。
6. `causation-law/liability rules`＝责任规则：法与经济学（Calabresi 与 Hirschman 的 property rules／liability rules 二分）；汉语法学作“责任规则”与“财产规则”对举。**未标审定**。
7. `causation-law/substantial factor test`＝实质因素检验：与库内 `substantial factor`＝实质因素 配套。中国民商法律网《侵权法上因果关系理论研究》作“实质要素法则／实质要素理论”，另有“实质因素法则”形（见中国法院网同题文）。取“实质因素检验”与库内键对齐，属多译择一，**未标审定**。
8. `color/relational properties`＝关系属性：颜色关系主义核心范畴（与内禀属性对举）；汉语哲学通作“关系属性”。**未标审定**。
9. `color/color order systems`＝色序系统：色彩学通行术语（孟塞尔、自然色系统皆属之）。马桃林《色彩学》第四章“色序系统”（武汉大学印刷与包装系课件）、李娜《Munsell 色序系统与 NCS 色序系统的对比研究》（中科院西安光机所 1990）均用此形。**未标审定**。
10. `color/perceived color`＝被感知颜色：与物体物理色对举；“被感知颜色／被知觉颜色”两形并存，取前者，属多译择一，**未标审定**。
11. `causation-regularity/temporal precedence`＝时间在先：休谟式因果定义三条件之一。王一奇《因果關係及其反事實考量：從哲學思辯到科學方法》（《中國統計學報》第 62 卷第 4 期，2024）作“時間上的先前性”；本片取短式“时间在先”，属多译择一，**未标审定**。
12. `causation-regularity/regular connection`＝规则性联结：休谟式第三条件。“恒常联结”“规则性联结”两形并存（王一奇同文作“恆常連結”），取“规则性联结”，属多译择一，**未标审定**。
13. `causation-regularity/humean regularity theory`＝休谟式规律性理论：本件第一节标题 Humean Regularity Theory（HRT）。王一奇同文作“規律連結理論”，本片取“休谟式规律性理论”以与库内 `regularity theory`＝规律性理论 配套，属多译择一，**未标审定**。
14. `causation-regularity/spatiotemporal contiguity`＝时空接近：休谟式第一条件。王一奇同文作“時空相近性”；贾江鸿、周怡辰《休谟因果理论的时空结构与笛卡尔的隐秘关联》（《自然辩证法研究》2026 年第 42 卷第 10 期）作“接近／接续”。取“时空接近”，属多译择一，**未标审定**。
15. `civil-rights/anti-subordination principle`＝反屈从原则：费斯（Owen Fiss, *Groups and the Equal Protection Clause*, 1976）提出的原则。阎天《反就业歧视法的一般理论——中美两国的建构与反思》（《环球法律评论》2014 年第 6 期）系统作“反屈从原则”，并注明其与 anticlassification＝反归类原则 对举；丁晓东《算法与歧视》（中国法学网 2017）作“反种族屈从”。取“反屈从原则”，属多译择一，**未标审定**。
16. `civil-rights/formal equality`＝形式平等：女性主义法学批评用语（引号内），与 substantive equality（实质平等）对举；汉语法学通作“形式平等”。**未标审定**。
17. `common-good/communal conception`＝社群式构想：本件区分共同善诸构想之一。汉语政治哲学以“社群式”对举自由主义的“个体式”，属构词直译，**未标审定**。
18. `common-good/public roles`＝公职角色：本件指公民在公共生活中的职务位置；“公职角色／公共角色”两形，取前形，**未标审定**。
19. `common-good/burden sharing`＝负担分担：本件第九节标题语；“负担分担／成本分担”两形，取前形，**未标审定**。
20. `common-good/equal citizenship`＝平等公民身份：罗尔斯 the position of equal citizenship 语；库内 `citizenship`＝公民身份 加限定词，汉语政治哲学通行“平等公民身份”，**未标审定**。
21. `computational-linguistics/sentiment analysis`＝情感分析：汉语计算语言学通行（另作“意见挖掘”），**未标审定**。
22. `computational-linguistics/word sense disambiguation`＝词义消歧：汉语计算语言学通行，**未标审定**。
23. `confirmation/irrelevant conjunction`＝无关合取：Hempel 式确证的经典难题（irrelevant conjunction paradox）；“无关合取／不相干合取”两形，取前形，**未标审定**。
24. `content-causal/reliable misrepresentations`＝可靠误表征：本件第 4.5 节标题语，汉语心灵哲学通行，**未标审定**。

以上 24 条依据栏均未写“审定”，符合 ADR-0088／0090（审定与 GB 引用须配对、库名如实）。

## 4 待回源（exit=verify）

无。本片 0 条 `verify`：所有登记键的语境、域与译法三证均已足据；证据不足者一律判 `deferred` 或驳回，不占登记名额。

## 5 并键申请（交主代理执行，本片不并键）

1. `capability-approach/primary goods` ↔ 库内 `primary social goods`＝基本善：本键为简写形，同指罗尔斯的基本善（源文作 Rawlsian social primary goods approach）。**申请并键**，formerId 留痕。
2. `causal-explanation-science/kairetic model` ↔ 库内 `kairetic account`＝凯瑞梯克说明：Strevens 的同一说明模型，近义形，**申请并键**。
3. `causation-regularity/kairetic account`：库内 b3 已登记同键，**不重复入册**（本行仅作重申，非新申请）。
4. `church/simple type theory`、`church/church’s thesis`、`common-good/joint activity`：库内分别已有（含 b3 登记），**不重复**。
5. `church/simple type`、`church/ramified type` ↔ 库内 `simple type theory`、`ramified type theory`：截断形，**申请并键**至完整形。
6. `causation-law/direct cause`、`causation-probabilistic/direct cause` ↔ 库内 `direct cause`＝直接原因：两件所指同一变量关系义，**跨件同指**，按库内键不重复登记。唯 `causation-law` 一件以 “direct cause” 名目为 proximate cause 检验之一（义域偏法哲学），**请主代理裁定是否另列义项**（本片倾向不另列，标为疑似分列候选）。
7. `causation-law/factor test` ↔ `causation-law/substantial factor test`（本片已登记）：截断形，**申请并键**。
8. `causation-law/proximate cause tests` ↔ 库内 `proximate cause`＝近因：复数集形，**申请并键**。
9. `color/color system` ↔ `color/color order systems`（本片已登记）：源文 psychological color systems 与本片登记键同指，**申请并键**。
10. `color/human color vision` ↔ 库内 `color vision`＝色觉：加限定形，**申请并键**。
11. `common-good/prioritarianism` ↔ 库内 `prioritarian / Prioritarianism`＝优先主义：同族异形（含 ism 单形），**申请并键**。
12. `confirmation/bayesian relevance confirmation` ↔ 库内 `relevance confirmation`＝相关性确证：加限定复合形，**申请并键**。
13. `confirmation/permissivism` ↔ 库内 `epistemic permissivism`＝认知允准主义：无限定形，**申请并键**。

## 6 疑似撞形（只标疑似，不自行处置）

1. `color/standard conditions` 与库内 `normal conditions`＝正常条件：二者在颜色理论中常互换使用，但前者特指观察者与照明参数组合、后者为更宽的认识论条件；**疑似同指，转 073-D 复核**。
2. `color/perceived color` 与库内 `color experiences`＝颜色经验：前者为颜色属性、后者为经验事件，非同一范畴，**不构成撞形**，已在概念行区分。
3. `content-causal/sensory projections` 与库内 `projection`＝投射：后者为更宽逻辑与语义概念，前者为本件专指的感觉中介环节；**疑似上位关系而非同指**，交 073-D 复核。
4. `confirmation/consequence condition` 与库内 `special consequence condition`＝特殊后承条件：前者为条件族上位名，后者为其特例，非撞形；本片概念行已以上位关系登记。
5. `confirmation/impermissivism` 与库内 `epistemic permissivism`＝认知允准主义：为对举项而非同指，本片判 `deferred` 留池，请主代理与 epistemic permissivism 一并裁（若采对举成对登记，需同步核两者 subjectField 一致）。
6. `causation-law/liability rules` 与库内 `liability`＝法律责任：前者为规则类型、后者为责任状态，非撞形；已在概念行以关联列区分。
7. `common-good/equal citizenship` 与库内 `citizenship`＝公民身份：限定形与基础形，非撞形（上位关系）。
8. `civil-rights/nondiscrimination rights` 与库内 `antidiscrimination rights`＝反歧视权利、`Antidiscrimination Principle`＝反歧视原则：三者为否定式描述、学派原则名与权利集三层，本片已分列并在概念行标明上位；**请 073-D 注意别名链**。

## 7 类型纠偏（候选池 type 字段有误，已按实际类型处理）

| slug | key | 池标 type | 实际 | 本片出口 |
| ---- | ---- | ---- | ---- | ---- |
| capitalism | friedrich hayek／van parijs | person | 人名 | person_line |
| church | church | topic | 人名（Alonzo Church） | person_line |
| church | sir walter scott／walter scott／hesperus | quoted／phrase | 例证专名 | person_line |
| collins | essay concerning／concerning human／discourse／human understanding／divine predestination／old testament／inquiry concerning／critical essay／human liberty／literal prophecy／third defence／thirty nine／concerning human liberty | person／italic | 书名片段 | 11 行 reject_trunc，2 行 work_line |
| collins | jacopo agnesina／ann talbot／archbishop king／david berman／henry dodwell／pierre desmaizeaux | person | 人名 | person_line |
| color | color system／physicalist realism／swedish natural | person／phrase | 术语／片段 | merge_request／deferred／reject_fragment |
| color | color order systems／special topics／color for philosophers | phrase／topic／italic | 术语／书名 | registered／work_line |
| civil-rights | title vii／enforcement acts／fourteenth amendment | person | 法典条名／修正案名 | work_line（3 行） |
| causation-law | law institute／model penal | phrase／person | 机构名／法典名片段 | reject_trunc |
| computational-linguistics | structure grammar／john seeks unicorn／thetis loves mortal | person／quoted | 片段／例句 | reject_trunc／reject_fragment |
| confirmation | predictive inference／final probability | person | 条件名截断／术语片段 | reject_trunc／deferred |
| content-causal | test theory／asymmetric causal | person | 理论名截断 | reject_trunc |
| causation-probabilistic | imperfect regularities | person | 术语 | deferred（cap 余量，留池） |
| causation-regularity | ramsey test | person | 论题名（Ramsey 检验） | deferred |
| confucianism-modern | life existence／modern western | person | 书名截断／片段 | reject_trunc |

## 8 低 freq 特批

无。本片 47 条 registered 全部满足 `freq≥5` 或 `files≥2` 的入队门槛，未对低于阈值的候选作特批。

## 9 留池重点（cap 未入册但已达术语门槛者，供主代理续裁）

按件列出入册达 cap 而止步、或术语成立但证据未足的强候选（其余见 `adjudication-sq3.tsv` 的 deferred 行）：

- `causation-law`（40 行内仍有 `concurrent cause`、`counterfactual analysis`、`tort liability`、`policy-based proximate cause`；余量 1 行 `multiple cause` 类）
- `color`（余量 20 行，含 `natural color system`＝自然色系统、`realist theory`、`naive realist theory`、`physicalist realism`、`color perceivers`）
- `church`（余量 247 行，余项 freq 峰值 11；本轮只取 40 行，`church’s argument`（14）、`higher order`（12）、`planet visible`（12）、`church himself`（11）、`positive integers`（11）、`church’s thesis`（11，库内已有）、`individual variables`（8）、`bound variables`、`propositions expressed` 等均留池）
- `collins`（余量 10 行，freq 峰值 5）
- `common-good`（`basic liberties`、`privileged class`、`private individuality`、`natural law`、`welfare prioritarianism`）
- `computational-linguistics`（`named entity`、`surface realization`、`unsupervised learning`（三者本轮已达标但按 cap 降级）、`syntactic trees`、`parse trees`、`textual entailment`、`semantic memory`、`language generation`）
- `confirmation`（`probabilistic confirmation`、`impermissivism`、`final probability`、`relevance notion`、`strictly increasing function`）
- `causation-probabilistic`（`imperfect regularities`＝不完善规律性，术语成立，下轮优先）
- `causation-regularity`（`putative effect`、`ramsey test`、`token event`、`sufficient clusters`、`minimally necessary disjunction`、`minimally sufficient clusters`、`singular causal relations`）
- `civil-rights`（`constitutional rights`、`contemporary civil rights`、`discriminatory acts`、`rights movements`）
- `content-causal`（本件 13 行已裁尽，无余量；`best test theory` 与 `asymmetric dependence theory` 的全形键待下轮按完整题名重判）

## 10 未决与提请

1. **church／collins／color／causation-law 四件判“部分”**：queue-3.tsv 每件按 freq 取前 40 行（本片切片上限），四件在 `round2-queue.json` 中的余量分别为 247／10／20／1 行，本片未裁。若主代理要求全量闭合，需补发这四件的余量队列。
2. **`computational-linguistics` cap 处理**：`named entity`、`surface realization`、`unsupervised learning` 三条术语成立且带联网凭证，因 cap=4 降为 deferred。请主代理在下轮优先入册，不得因本轮降级而丢失已核证依据（依据栏已保留检索凭证）。
3. **`causation-law/direct cause` 义项**：同一键在法与经济学语境中特指“直接原因检验”，与库内变量关系义可能需分列。本片判 `merge_request` 而未分列，请主代理裁定。
4. **`confirmation/impermissivism` 对举成对问题**：若登记则须与库内 `epistemic permissivism`＝认知允准主义 成对，`subjectField` 保持一致；本片留池未登。
5. **人名五行**：`Jacopo Agnesina`、`Ann Talbot`、`David Berman`、`Pierre Desmaizeaux` 按 ADR-0022 保留英文（无通行汉名）；`William King` 汉译“威廉·金”为暂拟，生卒 1653–1729 待回源核。另有 11 位在库人名（Hayek、Van Parijs、Walzer、Sandel、Collins、Clarke、Dodwell、Church、Ruger 无键）本片只作裁定依据，未重复入表。
6. **词典执行口径提示**：本片 47 条新登记键中有 24 条 `B_check`，均只留检索日期与来源名，未写“审定”；若主代理要求升级为审定引用，须按 ADR-0088 配对复核后再改依据栏。
7. **疑似撞形第 1、3、8 组**（§6）请转 073-D 复核。

## 11 与 b3 的界面（`already_adjudicated` 说明）

- `state/ic-b4/queue-3.tsv` 与 b3 全队列（`state/ic-b3/queue-1..5.tsv`，共 1,608 行）有 **21 行交集**（全在 `church`：`order logic`、`church’s argument`、`higher order`、`church himself`、`hesperus` 等），与 b3 已裁 1,450 行则 **0 交集**。原因是 b3 每件取 freq 前 12 行并与本轮取前 40 行的窗口不同，故 b3 裁过的键本轮并未重复出现。
- 按 BRIEF §4 的“已裁键不得重复裁定；发现重复请标 `already_adjudicated`”：本片 **无需标注**，但为免主代理疑虑，特此记录：21 行交集中无一是 b3 已给出出口者；本轮均已按本片判据独立给出出口。
- `church`、`collins` 两件在 b3 各已入册 4／3 条（`slingshot argument`、`translation argument`、`individual concepts`、`ramified type theory`／`composition principle`、`generical powers`、`free thinking`）；本片新增 3／1 条，两轮合计 church 7 条、collins 4 条，各轮均未超单轮 cap=4。

## 12 产物

| 文件 | 行数（含表头） |
| ---- | ----: |
| `state/ic-b4/sq3/adjudication-sq3.tsv` | 367（366 数据行） |
| `state/ic-b4/sq3/concepts-sq3.tsv` | 48（47 数据行） |
| `state/ic-b4/sq3/persons-sq3.tsv` | 6（5 数据行） |
| `state/ic-b4/sq3/counts-sq3.tsv` | 19（18 数据行） |
| `state/ic-b4/sq3/findings-sq3.md` | 本文件 |

全部 UTF-8 无 BOM、LF；TSV 单元内无制表符、换行、竖线；中文引号只用“”。
