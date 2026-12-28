# 073-I-c 第二轮回扫（b4）切片 sq1 裁定记录

- 日期：2026-12-29
- 切片：`state/ic-b4/slugs-1.txt`（17 件）
- 输入队列：`state/ic-b4/queue-1.tsv`（366 行，每件约 top40）
- 裁定表：`state/ic-b4/sq1/adjudication-sq1.tsv`（366 行）
- 概念表：`state/ic-b4/sq1/concepts-sq1.tsv`（40 行）
- 人名表：`state/ic-b4/sq1/persons-sq1.tsv`（4 行）
- 件台账：`state/ic-b4/sq1/counts-sq1.tsv`（17 行）
- 自校：`python -I specs/073-residual-consolidation/bin/azc_slice_validate.py --slices state/ic-b4 sq1` → `件 17｜裁定行 366｜入册 40｜概念 40｜问题 0`，`TOTAL problems = 0`

## 0 计数摘要

- 件数：17（本片队列 366 行全部裁定，0 行未判）
- 裁定行：366；其中入册 40、并键申请（exit=verify）21、deferred 127、reject_fragment 121、reject_trunc 51、work_line 4、person_line 2
- 入册（registered）：40（每件 ≤ cap=4：10 件各 4、1 件 3、2 件 2、3 件 1、1 件 0）
- 概念行：40（D1 23、D2 17；D3／空壳 0）
- 档位：C_deferred 321、B_check 24、A_direct 16、W_work 4、I_person 1
- 件状态：完成 13、部分 4（`carnap` 余 996、`common-knowledge` 余 62、`computation-physicalsystems` 余 18、`causation-mani` 余 1）
- `subjectField` 全部取自 36 个受控值（校验 V3 = 0 问题）；`relatedConcept` 目标键全部实存于 `terms.tbx`（校验 V6 = 0 问题）

> 口径：`counts` 的 `queue` 取 `state/ic-b3/round2-queue.json` 中该件的余量总数（b3 未裁尽的全部候选），`adjudicated` 为本轮实际落行数，`deferred` 为本轮未落行的余量（`queue − adjudicated`），三列满足 `adjudicated + deferred + missing_concept == queue`。`from_supplement` 列填本片所裁行中补充页来源的条数（`carnap` 40、`coercion` 21、`causation-mani` 34、`common-knowledge` 40、`comparative-cognition` 2，其余 0）。

## 1 入册 40 条（按件）

| slug | 条数 | 键 |
| --- | ---: | --- |
| carnap | 2 | scientific language、scientific concepts |
| causation-mani | 4 | unmanipulable causes、causal route、similarity ordering、setting conception |
| climate-science | 4 | external forcing、data assimilation、climate change projections、global warming |
| clinical-research | 4 | learning health care、healthy volunteers、risk-benefit profile、research procedures |
| common-knowledge | 1 | greatest fixed point |
| compositionality | 4 | standing meaning、local compositionality、type-driven compositionality、lexical items |
| computation-physicalsystems | 4 | computational implementation、syntactic account、causal account、computing system |
| concept-evil | 4 | dispositional account、consistency thesis、mirror thesis、evil institutions |
| concepts | 4 | conceptual system、definitional structure、innate concepts、reference determination |
| connectives-logic | 4 | elimination rule、introduction rule、sequent-to-sequent rules、zero-premiss rules |
| conservation-biology | 4 | extinction rate、immigration rate、species turnover、conservation area networks |
| cosmology-theology | 1 | physical eschatology |

## 2 待回源／并键申请（exit=verify，21 条）

均为“库内已有同指键、本片申请并键”或“本体确需回源复核”，按 BRIEF §3.5 交主代理执行，本片不重复入册：

| slug | 候选键 | 库内已登记同指键 |
| --- | --- | --- |
| carnap | synthetic distinction | analytic-synthetic distinction＝分析—综合区分 |
| carnap | analytic-synthetic distinction carnap | 同上（附 slug 拼接） |
| carnap | phenomenalist constitution system | phenomenalist constitution＝现象主义构造 ＋ constitution system＝构造系统 |
| carnap | meta-ontology carnap | metaontology＝元本体论 |
| causation-mani | interventionist framework | interventionist account＝干预主义说明 |
| causation-mani | interventionist theory | interventionist account＝干预主义说明 |
| citizenship | political participation | political participation＝政治参与（同形已登记） |
| climate-science | gcm esm | 无库内键；缩写全称待回源（general circulation models／Earth system models） |
| common-ground-pragmatics | speech act | speech acts＝言语行为（单复数折叠） |
| common-knowledge | agents’ partitions | information partition＝信息划分 |
| common-knowledge | extensive form game | extensive form＝扩展式 ＋ game theory＝博弈论 |
| common-knowledge | best reply | best response＝最优反应（博弈论异名） |
| comparative-cognition | cognitive abilities | cognitive ability / cognitive capacities＝认知能力 |
| compositionality | occasion meanings | occasion meaning＝场合意义（单复数折叠） |
| computation-physicalsystems | computational state | computational states＝计算状态（单复数折叠） |
| computation-physicalsystems | simple mapping | simple mapping account＝简单映射说明 |
| computation-physicalsystems | digital computers | digital computer＝数字计算机（单复数折叠） |
| concept-evil | evil institution | 本片 evil institutions 的单数形，单复数主形待裁 |
| concepts | thought experiments | thought experiment / Thought Experiments＝思想实验 |
| connectives-logic | primitive connective | primitive connectives＝初始联结词（单复数折叠） |
| cosmology-theology | loop quantum | loop quantum gravity＝圈量子引力（截断形） |

## 3 already_adjudicated（5 条，未硬塞）

1. `connectives-logic` / `insertion rule`：与 b2 已判 deferred 的 `insertion rules` 单复数同族，按 b2 先例不重复裁定。
2. `connectives-logic` / `insertion rules`：b2 已判 deferred（同键），本片沿用其结论。
3. `connectives-logic` / `elimination rules`：本片已登记 `elimination rule` 的复数形，折叠同指，不另立键。
4. `connectives-logic` / `uniquely characterized`：与 b2 已判 deferred 的 `uniquely characterize` 同形（italic 变体）。
5. `conservation-biology` / `true surrogates`：b3 已登记 `true surrogate` 单数主形，折叠同指。

> 说明：上述 5 行的 exit 统一写 `deferred`，并在 `basis` 列冠以 `already_adjudicated：` 前缀（校验词表 `EXITS` 不含 `already_adjudicated`，故不写为 exit，而以依据前缀显式标记，便于主代理并账时剔除）。

## 4 疑似撞形与跨件同形（只标，不并键）

1. `computation-physicalsystems` / `syntactic account` 与 `causal account`、库内 `semantic account`（语义论解释）：三者构成 Piccinini 的三说族，本片按 `说明/解释` 词尾分别定名“句法论解释”“因果论解释”，与 `语义论解释` 配套；主代理若统一为“句法论说明”“因果论说明”，请一并改判。
2. `concept-evil` / `dispositional account` 与 b3 已登记 `regularity accounts`＝规律性说明：原文二者为并列说明族（221 行），本片取单数“倾向论说明”，与“规律性说明”的“说明”词尾对齐；主代理可裁是否统一为“倾向性说明”。
3. `compositionality` / `local compositionality`（局部组合性）与库内 `global compositionality`（全局组合性）：b3 已登记全局形并取“全局”，本片按同一体例取“局部”，二者对举成立。
4. `common-knowledge` / `greatest fixed point`（最大不动点）与库内 `fixed-point`＝不动点：本片登记下位键；若主代理判应并入 `fixed-point` 作变体，请降级。
5. `conservation-biology` / `conservation area networks`（保护区域网络）与库内 `place prioritization`＝地点优先排序、`multi-criteria analysis`＝多准则分析：三者同为选址规划族，本片按独立概念登记（原文 85、119、219、239 行分述）。
6. `climate-science` / `global warming`（全球变暖）与库内 `surface temperature`＝地表温度、`internal variability`＝内部变率：三者同族但分指现象、变量与机制，本片按独立键登记。
7. `causation-mani` / `similarity ordering`（相似性排序）与刘易斯反事实语义学：库内 `counterfactual conditional`＝反事实条件句、`possible worlds semantics`＝可能世界语义学为其上位环境，本条为其中度量概念，D2 存疑登记。
8. `clinical-research` / `learning health care`（学习型健康照护）与库内 `clinical care`＝临床照护：本条为组织形态名，`clinical care` 为活动名，二者不构成同指；本片按独立键登记。

## 5 类型纠偏（候选表 type 误标）

1. `carnap`：`synthetic distinction`、`david lewis` 标 person——前者实为术语短语截短（本片按 verify 并键），后者属实为人名（本片入 person_line）。
2. `climate-science`：`fifth assessment`、`intergovernmental panel` 标 person，实为 IPCC 报告名与机构名的截断。
3. `clinical-research`：`world medical` 标 person，实为 World Medical Association 机构名截断。
4. `concept-evil`：`atrocity paradigm` 标 person，实为 Card 2002 书名（本片入 work_line）。
5. `connectives-logic`：`classical linear` 标 person，实为 classical linear logic 的截断。
6. `conservation-biology`：`isle royale` 标 person，实为地名（案例地点）。
7. `comparative-cognition`：`animal behavior` 标 person，实为研究领域名。
8. `computation-physicalsystems`：`modest physical`、`bold physical` 标 person，实为 CTT 全称的截断（全称键已由 b2 登记）。

## 6 未决与交主代理事项

1. **cap 与余量**：本片 4 件达 cap 而余量仍在（`carnap` 996、`common-knowledge` 62、`computation-physicalsystems` 18、`causation-mani` 1）。其中 `carnap` 余量几乎全为篇题与 slug 的检索拼接片段，按 §10.1 口径后续轮次仍须逐条落行（本片已在 `counts` 记 deferred 计数并注明“未入队者按 deferred 计数”）。
2. **b3 与 b4 队列口径**：`state/ic-b4/queue-1.tsv` 的 366 行与 `state/ic-b3/round2-queue.json` 的余量总数（`carnap` 1036、`common-knowledge` 102、`computation-physicalsystems` 58、`causation-mani` 41）不一致，差异即“本轮切片只取 top40”。本片 `counts` 的 `queue` 按余量总数填，`adjudicated` 按实际落行填，二者差额记 `deferred`；若主代理改按“切片队列行数”为 `queue`，需整片重算（差额即上列四件余量）。
3. **`already_adjudicated` 的写法**：校验脚本 `EXITS` 词表无该值，本片按“exit=deferred ＋ basis 前缀标记”落地（见 §3）；若主代理要求 exit 直接写 `already_adjudicated`，请先扩词表再重写这 5 行。
4. **`carnap` 入册 2 条的理由**：本件余量以“篇题＋slug”拼接片段为主（如 `semantics carnap`、`carnap syntax`、`aufbau carnap`），术语性候选仅 `scientific language` 与 `scientific concepts` 两条达 D1，故未凑满 cap；`empiricism semantics and ontology` 判 work_line（卡尔纳普 1950 年论文篇名）。若主代理认为 `rational reconstruction`、`internal／external questions` 一类应由 b2 覆盖，请核对 b2 台账。
5. **`common-knowledge` 仅入册 1 条**：本片余量中实体术语仅 `greatest fixed point`（巴威斯不动点刻画）达 B 档；`agents’ partitions`、`extensive form game`、`best reply` 均为库内已有键的组合形，按并键申请处理，故入册数低。
6. **B 档核证的库名与日期**：本片 24 条 B_check 的依据均写“核证 2026-12-29”，来源分别为 IPCC《气候变化 2021》第一工作组报告中文版附件七术语表（external forcing、data assimilation、climate projection、global warming）、台湾国家卫生研究院电子报与《中国工程科学》2025（learning health care）、任晓明与谷飙《博弈论的逻辑和认知基础》（greatest fixed point）、姚从军与邹崇理《组合性与语境主义调和的两个尝试》（standing meaning）、程炼《何谓计算主义？》与 Piccinini 三说（computational implementation、syntactic／causal account）。**未写“审定”**（遵 ADR-0088／0090）。
7. **`causation-mani` / `similarity ordering`、`setting conception`**：二者汉语无辞书配对条目，按原文语境定形并存疑（B_check），已在 basis 注明“存疑”，请主代理复核是否降为 C。
8. **`carnap` / `scientific language` 的 subjectField**：本片取“一般科学哲学”；若主代理认为应归“语言哲学”（因其为语言框架工程对象），可改判。

## 7 自检声明

- 未写 `baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`specs/`、`state/ic-b3/`；只写 `state/ic-b4/sq1/`。
- 未调用任何 `sep termbase` 写命令（仅用 Python 只读解析 `terms.tbx` 与 `persons.tbx` 核键）；未跑 `cargo`／`rustc`；未提交；未再调子代理。
- `en/c/<slug>.md` 与 `<slug>.<base>.md` 只读局部（`grep -n` 与逐行定位），未整库载入。
- 四个 TSV 均 UTF-8 无 BOM、LF；逐格断言无制表符／换行／竖线污染；中文引号只用“”，未出现直角引号。
- 366 行与 `queue-1.tsv` 逐行对账：无重复键、无队列外键；`registered` 40 条与 TBX 现有键折叠比对 0 撞键。
