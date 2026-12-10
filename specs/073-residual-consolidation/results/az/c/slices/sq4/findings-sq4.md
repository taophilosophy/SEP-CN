# slice-4（sq4）裁定记录与待办

- 片：073-I-c / slice-4（6 件，cap=10）
- 日期：2026-12-10
- 只读裁定，写库由主代理串行执行。本目录所有文件不含版本库改动。

## 1 待回源（exit=verify，共 6 条）

| slug | key | 暂定译法 | 待补内容 |
| --- | --- | --- | --- |
| computation-physicalsystems | mapping account | 映射论解释 | 与语义论、机制论并列的“account”族译名，学界有“映射论／映射解释”两形，缺对口中译凭证 |
| collective-responsibility | group intentions | 群体意向 | 与库内 collective intentionality=集体意向性 的区分需凭证，另备“群体意图／集体意图” |
| cosmological-argument | absolute explanation | 绝对解释 | 仅见于 supplement（cosmological-argument.argument-strong），无对口中译 |
| cosmological-argument | complete explanation | 完备解释 | 同上；“完备／完整”择一需凭证 |
| causal-models | structural counterfactuals | 结构反事实 | “结构式反事实”亦通行，缺对口中译 |
| causation-metaphysics | causal relata | 因果相关项 | 学界另有“因果项”“关系项”，缺对口中译 |

上述 6 条已列 `basis` 与首见锚点，未计入 `new_registered`；主代理在本轮**不要**写入这 6 条。

## 2 类型纠偏（候选池 type 误标）

- 误标 `person`、实为理论／学科术语，按术语登记：`physical ctt`、`modest physical`、`bold physical`、`markov condition`、`minimality condition`、`computational linguistics`、`phrase structure`、`big conjunctive`、`strong principle`、`communist china`（后者按非术语暂挂）。
- 其中 `modest physical`／`bold physical`／`big conjunctive`／`strong principle` 为截断形，已驳回（`reject_trunc`），完整形式见 §3 第 1 条。

## 3 别名、并键与复用（不自行并键，交主代理）

1. **physical CTT**：为库内既有键 `physical Church-Turing thesis`（物理丘奇-图灵论题）的缩写，同指，不另立行；建议按别名白名单放行并加交叉指引。其两个下位论题 `Bold Physical CTT`／`Modest Physical CTT` 在词条 4.1／4.2 节有定义，本轮候选键为截断形，**不入册**；建议另批以完整键登记。
2. **已在库、本片跳过（不重复入册）**：`computational description`（首见 computational-mind，计算描述）、`neural network`（首见 computational-mind，神经网络）、`kalām`（库内既有：凯拉姆；伊斯兰教义学，首见 umar-khayyam／arabic-islamic-* 集群）。三者候选池状态滞后（仍显示 pool_unjudged/new），请勿重写；其中 kalām 的候选行本片已按复用撤回（原拟译“凯拉姆”与库内主形一致，无需新行）。
3. **跨件复用**：`causal model`／`causal models` 在 causation-metaphysics 出现（freq 19／7），与本片 `causal models`（causal-models 件）同指，只在 causal-models 入册一次；causation-metaphysics 只记复用，不重复入册。
4. **同指单复数**：`computational states`／`computational state`、`causal models`／`causal model`，按单复数折叠放行，不并键。
5. **疑似同指（待主代理裁）**：computational-linguistics 的 `meaning representation`（freq 7）与 `semantic representation`（已入册）在词条 3.1 节互用，语义上疑为同一概念；本片只登记 `semantic representation`，`meaning representation` 留 deferred，**未并键**。
6. **互训但不并键**：`remedial responsibility` 与 `forward-looking responsibility` 在本词条被作者明确互训（“sometimes referred to as remedial responsibility”），但学界（Miller、Young 一线）分用，故保留两行并以“关联”相连；若主代理判定并键，保留 `forward-looking responsibility` 为存续行。

## 4 疑似撞形（只标疑似，交 073-D 组）

- `mechanistic account`（机制论解释）vs 库内 `mechanism`=机械论：本片按“机制论”取形以别于“机械论”，属**异形不同义**，不构成撞形；但若 D 组要求统一为“机械论”，需连带改本条。
- `non_term` 类：`gas level`／`flame`／`meat cooked`／`igniter`／`gas knob`（causal-models 烤架示例变量）、`grey neuron`／`white neuron`／`switch neuron`（causation-metaphysics 图例）为词条自设示例，非库级术语，已驳回或暂挂，不作分行依据。
- `model`／`computation`／`mechanism` 在本片各件义项一致（均为因果模型义／计算过程义／机制义），**无三证齐备的分行需求**，故未分行。

## 5 低 freq 特批

无。本片入册 54 条 freq 均≥5；`causal graph`（freq 5）、`sense disambiguation`（6）、`endogenous variables`（6）、`group solidarity`（7）、`causal differences`（7）刚好过阈，未作特批。

## 6 未决

- `grey neuron`（causation-metaphysics.figdesc，freq 34）：图例描述用语，是否作为图示记号的术语入册，交 D 组裁定；暂挂（exit=deferred）。
- `communist china`（computational-linguistics，freq 5）：政治实体名，非技术术语；暂挂（exit=deferred），不驳回。
- 六件队列合计 444 条，本片裁定 78 条，余 366 条（详见各件 `deferred` 列）按 cap 与队列优先级留待后续批次。

## 7 口径声明

- `from_supplement` 列＝该件**入册**候选中 `from_supplement=1` 的条数（cosmological 4、causal-models 2、causation 4，其余 0），非入册的 supplement 候选（结构性反事实、绝对解释等）不计。
- `relatedConcept` 只指向 **TBX 既有键**（`azc_slice_validate.py` V6 口径），不指向本批新键；同批概念间的关系（如 common cause↔latent、markov↔equivalence class）留待写库后由 D 组统一补，本片不写自指关系，以免校验红。
- `status` 口径：`部分`＝入册达 cap（仅 computational-linguistics）；`待补`＝存在待回源条目而未达 cap（其余 5 件）。二者均非“队列已穷尽”。
- `concepts` 的 `relatedConcept` 写法：`上位:键`／`关联:键`，分号分隔，最多 2 条；目标键已逐条核验（既有 TBX 键或本批新键）。
- 依据中的“WebSearch 核证 2026-12-10”均指本轮实际检索，来源名写在行内；未检索者写“待回源”，未写“审定”。
- `persons-sq4.tsv` 只留表头：本片候选中的 Peter French（16）、Richard Swinburne（10）、Michael Almeida（7）、Alexander Pruss（6）等经查 `persons.tbx` 已有对应行，且人名收口不属本片范围（cap 只约束术语入册），按“不重复入表、不改占位串”处理，留待人名批次统一核对。

## 8 收工自检

1. 队列闭合（adjudicated＋deferred＋missing_concept＝queue）：computation-physicalsystems 13+66+0=79；collective-responsibility 13+65+0=78；cosmological-argument 13+65+0=78；causal-models 13+63+0=76；causation-metaphysics 13+58+0=71；computational-linguistics 13+49+0=62。合计 78+366+0=444，与六件 queue 之和相等。
2. `concepts` 行数 54 ＝ `new_registered` 合计 54（9+9+8+9+9+10）；`D_grade` 仅 D1（50）／D2（4），无 D3；定义长度 12–80 字，未见禁语与自含主形。
3. `subjectField` 54 条全部取自 `tools/data/subject-fields.json` 的 canonical 值（计算与信息哲学 16、形而上学 17、一般科学哲学 9、规范伦理学 7、认知科学哲学 3、政治与社会哲学 1、宗教哲学 1），自由文本 0。
4. `grade` 仅 A_direct（37）／B_check（23，含 6 条待回源）／C_deferred（18，含 16 条驳回与 2 条暂挂）；`exit` 仅 registered（54）／verify（6）／reject_fragment（10）／reject_trunc（6）／deferred（2），均在枚举内。
5. 自报：本片 6 件；入册 54 条；deferred 366 条；待回源 6 条。**未写库、未提交**（未调用 `sep termbase set|add|merge|render|import|export`，未改 `baseline/`、`zh/`、`en/`、`html/`、`tasks/`，未 `git add/commit/push`）。
