# 073-I-c 恢复批（b3）sq3 切片只读裁定 findings

- 切片：`sq3`（29 件，`carneades` … `culture`，按 `state/ic-b3/slugs-3.txt`）
- 裁定队列：`state/ic-b3/queue-3.tsv` 本片 322 行，**逐行给出出口**，无一条落在默认兜底
- 日期：2026-12-29；纪律自检：未写库（未调用任何 `sep termbase` 写命令）、未提交、未跑 `cargo`/`rustc`、未调子代理、未写 baseline/zh/en/html/tasks/journal/specs
- 自检：`python specs/073-residual-consolidation/bin/azc_slice_validate.py --slices state/ic-b3 sq3` → `件 29｜裁定行 322｜入册 76｜概念 76｜问题 0`，`TOTAL problems = 0`

## 1 计数（闭合）

| 项 | 值 |
| ---- | ----: |
| 件数 | 29 |
| 队列行 | 322 |
| 裁定行（exit ≠ deferred） | 194 |
| deferred 行（留池） | 128 |
| 闭合校验 194＋128 | 322 ✔ |
| registered（新入册） | 76 |
| 概念行 | 76（与 registered 一一对应，D1／D2） |
| person_line | 3（Dutilh Novaes、Stephen Langton、Peter Vanderschraaf） |
| work_line | 7（Das Erkenntnisproblem、Opera Theologica、Expositio Physicorum、General Cytology、Defensio Cartesiana、Quaestiones disputatae、Dewey Lectures） |
| verify（待回源） | 2（`chinese-mind/zhi`、`closure-epistemic/dretske cases`） |
| reject_fragment／reject_trunc | 106（64＋42） |
| missing_concept | 0 |
| from_supplement 命中件 | 4 件（`consciousness-animal` 2、`counterfactuals` 2；后两键 `infinite agglomeration` 只在补充页 `counterfactuals.debates.md` 出现） |

## 2 每件入册（cap=4，无一件超限）

| slug | 入册 | 新登记键 |
| ---- | ----: | ---- |
| carneades | 1 | natural advantages |
| cassirer | 4 | genetic conception／modern philosophical idealism／symbolic meaning／philosophical empiricism |
| categories | 4 | category systems／category distinctions／identity conditions／fundamental categories |
| causal-models | 2 | error variables／directed path |
| causation-medieval | 0 | —（队列 6 行全为书名／泛称） |
| causation-probabilistic | 2 | probabilistic theories／double-headed arrows |
| cell-biology | 3 | cell biology／electron microscopy／cell components |
| chance-randomness | 0 | —（见 §4 待回源第 1 条） |
| chinese-mind | 4 | duan／tian dao／correct naming／deliberate effort |
| chisholm | 2 | epistemic principles／sufficient causal condition |
| civic-education | 3 | democratic character／representative government／conscious social reproduction |
| clauberg | 2 | aliquid／secondary matter |
| closure-epistemic | 4 | nearby world／nearest world／transmissivism／closure failure |
| cohen | 4 | ethical laws／infinitesimal method／mathematical natural science／pure will |
| common-ground-pragmatics | 4 | mutual commitment／container view／unbounded common ground／mentalist view |
| common-knowledge | 0 | —（见 §4 待回源第 1 条） |
| computational-mind | 2 | biologically plausible／internal neurophysiology |
| conditionals | 4 | suppositional theory／conditional judgements／bare conditional／conditional proof |
| conscience-medieval | 0 | —（队列 9 行全为别名／书名／人名） |
| consciousness-animal | 4 | phenomenological question／nonhuman animals／cephalopod mollusks／consciousness science |
| consciousness-representational | 2 | wil properties／higher-order representation |
| consequence-medieval | 2 | topical framework／enthymematic consequences |
| consequentialism-rule | 3 | full rule-consequentialism／act-consequentialist criterion／expected good |
| constructivism-political | 4 | political morality／harmless injustice／moral constructivism／social unity |
| contextualism-epistemology | 2 | properly ignored／knowledge claims |
| contract-law | 4 | contract law／promissory morality／contractual obligations／standard forms |
| convention | 3 | lewisian convention／expected payoff／equilibrium selection |
| counterfactuals | 3 | counterfactual principles／infinite agglomeration／background facts |
| culture | 4 | societal culture／cultural claims／indigenous communities／cultural preservation rights |

## 3 B_check 条目与联网凭证（2026-12-29 检索）

1. `cassirer/genetic conception`＝发生学概念：汉语学界以“发生学”对译 genetic（苏畅《从先验逻辑到符号形式：卡西尔的认识论转向》，吉首大学学报（社会科学版）2020 年第 5 期，DOI 10.13438/j.cnki.jdxb.2020.05.018）。多译并存（生成论），取“发生学”。
2. `closure-epistemic/transmissivism`＝传递主义：依 Wright《Closure and Transmission Again》（Routledge 2022）闭合与传递之二分；汉语对照章晟《单一来源闭合原则与简单知识问题》（《哲学动态》2015 年第 7 期，哲学中国网转载，2026-12-29 检索）作“传递／认知闭合”。取“传递主义”，未标审定。
3. `contextualism-epistemology/properly ignored`＝正当忽略：Lewis《Elusive Knowledge》注意力规则用语；汉语文献多作“恰当忽略／正当地忽略”，无权威定形。2026-12-29 检索（philarchive 高洁《默认假定、枢轴承诺与闭合原则》，《自然辩证法通讯》2020 年第 5 期，相关替代项族语境）。取“正当忽略”，属多译择一。
4. `culture/societal culture`＝社会性文化：金里卡用语；台大林火旺《自由主义与文化权利》作“社会性文化”，张正瑞（《山西师大学报》2013）作“社会文化”，中央民族大学译本《多元文化的公民身份》语境通用“社会性文化”。2026-12-29 检索。取“社会性文化”，属多译择一。
5. `conditionals/suppositional theory`＝假设论：Edgington 篇内用语；汉译无权威对口中译（2026-12-29 检索 Edgington 原文与 Carter《A Suppositional Theory of Conditionals》Mind 2020）。取短式“假设论”，亦作“假设理论”，属多译择一，**未标审定**。
6. `carneades/natural advantages`＝自然优势：西塞罗《论至善和至恶》（石敏敏译，中国社会科学出版社 2005）与希腊化伦理 τὰ κατὰ φύσιν 语境；汉语另作“自然之利”。2026-12-29 检索。取“自然优势”，属多译择一，**未标审定**。

以上六条依据栏均未写“审定”，符合 ADR-0088／0090（审定／GB 引用须配对、库名如实）。

## 4 待回源（exit=verify）

1. `chinese-mind/zhi`：源文同形两指——`*zhi* 知`（chinese-mind:7“knowing *zhi* 知”）与 `*zhi* 志`（同句“intention *zhi* 志”），语境／域／译法三证中“译法”未定（知／志分属认知与意欲两域，中文形不同但英文折叠同形）。按多义三证缺一即不自行分行，留 verify 交主代理裁：若分行为 `zhi（知）` 与 `zhi（志）` 两键，须先核库内是否已有 zhi 族登记。
2. `closure-epistemic/dretske cases`：Dretske 人名汉译未定形（德雷茨基／德雷斯基／崔斯基三形并存，台译“崔斯基”），且属专名式案例集，须先定人名译法再定键形；留 verify。

## 5 并键申请（交主代理执行，本片不并键）

1. `categories/category differences` ↔ `categories/category distinctions`：源文两处语义重叠（categories:11“Work on category differences”与 categories:225“natural language category distinctions”），本片已将前者登记、后者判 deferred 并在依据栏写明近重复。**申请并键**：若主代理裁定同指，请将 `category differences` 并入 `category distinctions`（本片登记的键保留为 `category distinctions`），formerId 留痕。
2. `conditionals/nearest world` ↔ `closure-epistemic/nearest world`：本片按首见件 `closure-epistemic` 入册一次，`conditionals/nearest world`（freq 16）判 deferred 并在依据栏写明跨件同指，不重复登记。
3. `causation-probabilistic/directed path` ↔ `causal-models/directed path`：同上，按首见件 `causal-models` 入册一次。
4. `cassirer/martin heidegger`、`conditionals/david lewis`、`contextualism-epistemology/keith derose`、`contextualism-epistemology/john hawthorne`、`convention/nelson goodman`、`counterfactuals/david lewis`、`counterfactuals/robert stalnaker`、`counterfactuals/von fintel`、`chance-randomness/von mises`：persons.tbx 均已收录，本片判 deferred／I_person，**不重复入人名表**。

## 6 疑似撞形（只标疑似，不自行处置）

1. `causal-models/directed path` 与 `causation-probabilistic/directed path`：同形同指（同一 DAG 术语），非撞形，属跨件同指（见 §5-3）。
2. `closure-epistemic/nearest world` 与 `conditionals/nearest world`：同形同指，同上。
3. `categories/identity conditions` 与库内 `Identity`＝同一性：非同指（前者为个体化条件，后者为同一性概念），本片按上位关系登记，不构成撞形。
4. `consciousness-representational/wil properties` 与库内 `sensory qualities`＝感性性质、`qualia`＝感质：三者相邻而不同指（WIL＝ways it looks），已在概念行关系栏区分，**疑似撞形交 073-D 复核**。
5. `common-ground-pragmatics/mentalist view` 与库内 `mentalism` 族（未登记）：仅提示，不处置。
6. `consequentialism-rule/expected good` 与库内 `expected utility`＝期望效用：非同指（善 vs 效用），不构成撞形。
7. `culture/cultural preservation rights` 与库内 `preservation`＝保存、`cultural rights`＝文化权利：后者为上位，无撞形。
8. `conscience-medieval/conscientia`（拉丁）、`syneidesis`（希腊）与库内 `conscience`＝良心、`synderesis`＝良知：四形同族异语，本片全部判 deferred，**不并键**，提示 073-D 注意别名链。

## 7 类型纠偏（候选池 type 字段有误，已按实际类型处理）

| slug | key | 池标 type | 实际 | 本片出口 |
| ---- | ---- | ---- | ---- | ---- |
| causation-medieval | opera theologica | person | 书名 | work_line |
| causation-medieval | expositio physicorum | person | 书名 | work_line |
| cell-biology | cell biology | person | 学科名 | registered（术语） |
| cell-biology | general cytology | person | 书名 | work_line |
| cell-biology | philosophical analysis | person | 泛称 | deferred |
| clauberg | defensio cartesiana | person | 书名 | work_line |
| clauberg | port royal | person | 地名／学派名 | deferred |
| conscience-medieval | summa theologica | italic | 书名 | work_line（b2 已判） |
| consequence-medieval | summa logicae | person | 书名 | deferred（库内已登记） |
| constructivism-political | dewey lectures | person | 书名 | work_line（b2 同形） |
| cohen | infinitesimal method | person | 术语 | registered |
| cohen | pure will／pure feeling | person | 术语 | registered／deferred |
| conditionals | conditional proof | person | 逻辑规则 | registered |
| conditionals | suppositional procedure | person | 术语（程序义） | deferred（cap） |
| chisholm | loch ness／los angeles | person | 地名／传说名 | reject_fragment |
| computational-mind | emmanuel macron／john loves | person | 人名／示例句 | deferred／reject_fragment |
| civic-education | representative government | person | 政体名 | registered |
| consciousness-animal | animal sentience／cephalopod mollusks | person | 术语／类群名 | deferred（b2 已裁重叠）／registered |
| culture | （无） | — | — | — |

## 8 低 freq 特批

无。本片所有 registered 键均为 `freq≥5` 或 `files≥2` 的入队键，未对低于阈值的候选作特批。

## 9 留池重点（cap 未入册但已达术语门槛者，供主代理续裁）

按件列出 cap 达四而止步的强候选（其余见 `adjudication-sq3.tsv` 的 deferred 行）：

- `chance-randomness`：`undermining futures`（侵蚀性未来）、`product randomness`、`chance setup`、`gambling system`、`van lambalgen`、`schnorr random`、`initial subsequence`、`computable measure`、`repeated trials`、`recursively enumerable`、`significance tests`
- `common-knowledge`：`rationalizable strategy`、`common truism`、`knowledge operator`、`backwards induction`、`fixed point`、`common reason`、`greatest fixed point`
- `conscience-medieval`：`syneidesis`（希腊原词，与库内 synderesis 同族）
- `causation-probabilistic`：`positive cause`、`negative cause`、`mixed cause`、`causally neutral`、`imperfect regularities`、`causally depends upon`
- `causal-models`：`atomic propositions`、`direct cause`、`soft interventions`、`structural equation model`（库内已有复数形）、`independent conditional`
- `cell-biology`：`protoplasm theory`、`feedforward loop`、`light microscopy`、`cell structure`
- `cohen`：`pure feeling`、`pure jurisprudence`、`pure knowledge`、`methodological rationalism`、`anti-psychologism`
- `conscience-medieval`／`causation-medieval`：队列已穷尽，无余量
- `conditionals`：`suppositional procedure`、`conditional commands`、`conditional beliefs`、`potential world`
- `counterfactuals`：`variably strict analysis`（单数形）、`uniformity principles`、`centering principles`、`equivalent antecedents`
- `convention`：`signaling games`、`solution concept`、`coarse correlated`、`conventional stipulation`
- `computational-mind`：`triviality arguments`、`abstract computational`、`turing-style models`、`classical computationalists`
- `consequence-medieval`：`imperfect inferences`、`modal sentences`、`latin medieval`
- `closure-epistemic`：`red barn`、`safety theorist`、`closure denial`、`ordinary knowledge`、`moorean inference`
- `contract-law`：`contractual exchange`、`economic approach`、`contract relation`、`legal rules`
- `culture`：`cultural practices`、`essentialist challenge`、`minority communities`、`religious freedom`
- `chinese-mind`：`zhi`（待分行）、`analects`／`daodejing`／`mengzi`（库内书名形均已登记，仅词形差异）

**说明**：`queue-3.tsv` 每件只取 freq 前 12 行，`cand-3.tsv` 里超过前 12 名的合格候选（如 `chance-randomness` 全件合格 248 行、`common-knowledge` 114 行）未进本片队列，本片未裁定，主代理续裁时请以 `cand-3.tsv` 为准。

## 10 未决与提请

1. **队列截断**：29 件中 25 件在本片队列止于前 12 行（`slice-3.tsv` 显示其中 13 件 freq≥5 的候选远多于 12），本片 `counts` 的 `status` 已按“队列截断”记 `部分`。若主代理要求全量闭合，需为本片补发全量候选队列（`cand-3.tsv` 已现成）。
2. **`chance-randomness`／`common-knowledge`／`conscience-medieval`／`causation-medieval` 四件入册为 0**：前两件是队列截断所致（前 12 行被示例变量名与公式残片占满），后两件是队列已穷尽且项项为书名／别名／泛称。四件的强候选清单见 §9，请主代理在补队列时优先处理。
3. **`chinese-mind/zhi` 分行**：需主代理先核库内 zhi 族（含 `changzhi`、`dayan zhi shu` 等复合键）后裁定，本片不敢自行分行（BRIEF §3-5）。
4. **人名三行**：`Peter Vanderschraaf`／`Stephen Langton` 为 persons.tbx 无键者，译法与生卒均标“待核”，请主代理核对后写库；`Dutilh Novaes` 已在库，作对照行。另有 10 位在库人名（Heidegger、Lewis、Stalnaker、DeRose、Hawthorne、Goodman、von Fintel、von Mises、Cohen、Cassirer）本片只作裁定依据，未重复入表。
5. **疑似撞形 8 组**（§6）中第 4 组（WIL 性质／感性性质／感质）与第 8 组（良心／良知／conscientia／syneidesis）请转 073-D 复核。
6. **B_check 六条**（§3）均只留检索日期与来源名，未写“审定”；如主代理要求升级为审定引用，须按 ADR-0088 配对复核后再改依据栏。

## 11 产物

| 文件 | 行数（含表头） |
| ---- | ----: |
| `state/ic-b3/sq3/adjudication-sq3.tsv` | 323（322 数据行） |
| `state/ic-b3/sq3/concepts-sq3.tsv` | 77（76 数据行） |
| `state/ic-b3/sq3/persons-sq3.tsv` | 14（13 数据行） |
| `state/ic-b3/sq3/counts-sq3.tsv` | 30（29 数据行） |
| `state/ic-b3/sq3/findings-sq3.md` | 本文件 |

全部 UTF-8 无 BOM、LF；TSV 单元内无制表符、换行、竖线；中文引号只用“”。
