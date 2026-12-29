# b5 sq5 切片裁定纪要与未决事项

- 切片：`state/b5/slugs-5.txt` 四件（causal-models／common-knowledge／computation-physicalsystems／computational-complexity）。
- 队列：`state/b5/queue-5.tsv` 87 行，逐行给出出口；adjudicated 合计 87，无漏裁。
- 与 b3／b4 已裁键交集为空（按 slug＋键逐条比对 `adjudication-b3.tsv` 与 `adjudication-b4-2026-12-29.tsv`，0 重叠），无重复登记。
- 本片只读：未写 `baseline/`／`zh/`／`en/`／`html/`／`tasks/`／`journal/`／`specs/`，未跑 cargo／rustc，未提交，未调子代理。

## 1 计数

| 项 | 值 |
| ---- | ---- |
| 裁定行 | 87 |
| registered | 11（common-knowledge 4／computation-physicalsystems 3／computational-complexity 3／causal-models 1） |
| 概念行 | 11（与 registered 一一对应；D1 8／D2 3） |
| 出口分布 | deferred 36／reject_fragment 29／reject_trunc 11／registered 11（无人名行、无书名行、无并键申请） |
| 件状态 | 完成 3（causal-models、computation-physicalsystems、computational-complexity）／部分 1（common-knowledge 余 22 行未入队） |

每件入册上限 cap=4 均未突破：common-knowledge 4、computation-physicalsystems 3、computational-complexity 3、causal-models 1。

## 2 入册键与核证凭证（B_check 项须复核）

| 键 | 件 | 档 | 译法 | 核证情况 |
| ---- | ---- | ---- | ---- | ---- |
| soft interventions | causal-models | B_check | 软干预 | 核证 2026-12-29：胡怀亮《干预的硬度：以伍德沃德和埃伯哈特的理论为范例》（2022 年第 6 期）摘要明用“软干预理论”，与“硬干预”对举；原文 628 行自设定义（不切断指向变量之箭头）。档位由 A_direct 降为 B_check：中文文献“软干预／参数干预”并用，未见辞书配对条目 |
| knowledge operator | common-knowledge | B_check | 知道算子 | 核证 2026-12-29：王景周、崔建英《基于动态认知逻辑的编辑言语策略》（《出版科学》2019 年第 4 期）：“K 和 C 分别是认知逻辑中的‘知道算子’和‘公共知识算子’”；王轶《汉语“知道”的逻辑刻画》（2015）同用“知道算子”。原文 105 行 K_i 处语境核 |
| rationalizable strategy | common-knowledge | B_check | 可理性化策略 | 核证 2026-12-29：黄嘉平《博弈论与信息经济学》课件（深圳大学 2023）作“可理性化策略（rationalizable strategies）”；刘岩《非合作博弈基础》讲义作“可理性化”。原文 470–504 行 Definition 3.3 定义核 |
| farmers’ dilemma | common-knowledge | B_check | 农夫困境 | 核证 2026-12-29：巴苏《共识、道德和策略》（《比较》2022 年第 4 期，财新网 2022-09-05 转载）：“囚徒困境、游客困境以及休谟（1740）的农夫困境”。原文 37–63 行休谟例语境核。注意亦见“农民困境”异形（徐志国 2012 述休谟合作秩序），本片取《比较》译形 |
| strict equilibrium | common-knowledge | B_check | 严格均衡 | 近证 2026-12-29：谢识予《经济博弈论》课件以“严格纳什均衡”对 strict Nash equilibrium；本键无 Nash 限定（Definition 3.5 的信念型均衡），按同族“严格”定名。存疑待核：汉语博弈论文献对不带 Nash 限定的 strict equilibrium 少见独立辞书条目 |
| counterfactual account | computation-physicalsystems | B_check | 反事实解释 | 按库内 semantic／syntactic／causal account＝语义论解释／句法论解释／因果论解释 的“×论解释”族定形（b3／b4 已登记三键同一体例）；原文 63 行“pure counterfactual account”语境核。存疑待核：汉语哲学文献未见该键辞书配对名（李䶮 2025 用“机制论计算实现理论”，未涉反事实支） |
| physically computable | computation-physicalsystems | B_check | 物理可计算 | 按库内 physical computation＝物理计算＋computable function＝可计算函数 同族组合；原文 11 行“Which functions are physically computable?”与 322 行 Modest CTT 表述语境核。存疑待核：中文计算哲学文献多用“物理可计算性”，本键为形容词形 |
| finite state automaton | computation-physicalsystems | B_check | 有限状态自动机 | 核证 2026-12-29：库内已有 finite automaton＝有限自动机；中文计算机科学教材“有限状态自动机／有限自动机”并用（李䶮 2025 作“有限自动状态机（FSA）”，属语序异形）。本键含 state 的全称形取“有限状态自动机”，与库内单形 finite automaton 分列不合并 |
| trial division | computational-complexity | B_check | 试除法 | 核证 2026-12-29：袁兰党、高印芝《初等数论教学中的辩证法》（《高等数学研究》2023 年第 1 期）作“试除法”；Rosen《初等数论及其应用》中译本（夏鸿刚译，机械工业出版社 2009）通篇作“试除法（Trial Division）” |
| hierarchy theorems | computational-complexity | B_check | 谱系定理 | 核证 2026-12-29：傅育熙《计算复杂性理论》（2023）目录作“时间谱系定理”“电路谱系定理”，与库内 polynomial hierarchy＝多项式层级 相呼应；另记异形“层次定理”（唐常杰译《计算理论导引》、杨雅君讲义均作“层次定理”）。择一待主代理裁定：若采“层次定理”则本键与 polynomial hierarchy 的“层级”用字脱钩 |
| logical omniscience | computational-complexity | B_check | 逻辑全能 | 核证 2026-12-29：陈晓华《认知逻辑研究述评》（《哲学动态》2008 年第 8 期）与黄玉兰、陈晓华《认知封闭原则与逻辑全能问题》（《湖南科技大学学报》2014）均作“逻辑全能”；陈波《KK 原则和强知识概念》（《社会科学战线》2022 年第 11 期）作“逻辑万能”，取前者主形 |

## 3 并键申请

无。本片无 `merge_request` 出口；涉及的近形／同指一律走 `deferred`（库内已有键折叠）或 `reject_trunc`，见 §5。

## 4 verify（待回源）

无。本片 `verify` 出口 0 条；b4 遗留的并键申请（`turing machine model`、`descriptive complexity theory`、`edmonds thesis` 等）不在本片队列，未重复处理。

## 5 疑似撞形（只记，不自行并键）

1. **common-knowledge／`form games`**：与库内 `game forms`＝博弈形式 语序相反。原文 91 行指 extensive／strategic form games（扩展式／策略式博弈），与“博弈形式”（game forms，形式化博弈结构）非同指，不构成同键；本片判 reject_trunc（缺修饰），并记此撞形提示，避免下轮误并入。
2. **common-knowledge／`information system`**：原文 127 行是 private information system（私人信息系统）的截断；汉语“信息系统”在计算机科学另指 information system（管理信息系统），与 Aumann 式 private information system 非同一概念，疑似撞形，本片判 reject_trunc，下轮若立键须用全称形 `private information system`。
3. **computational-complexity／`prime factorization`**：库内已有 `factorization`＝因式分解（代数语境），本键为整数素因子分解语境。二者语义不同，不折叠；本件 cap 已满留池，下轮入册须核定“素因子分解”是否另立，避免与“因式分解”混形。
4. **computational-complexity／`polynomial time` 族**：`non-deterministic polynomial time`、`polynomial time algorithm`、`polynomially bounded` 三形与库内 `polynomial time`＝多项式时间、`non-deterministic`＝非确定的同族并存；本片全数留池，建议下轮先定 NP 类名的中文主形（“非确定型多项式时间”／“非确定性多项式时间”）再入册。
5. **common-knowledge／`strong links` 与未入队的 `weak links`**：Chwe 网络分析的成对概念；汉语社会学通行“强关系／弱关系”对应 ties 而非 links，译形未定，故 `strong links` 留池；同件池内 `weak links`（freq 5）本片未入队，下轮须成对处理，避免单边入册。

## 6 未决

1. **common-knowledge 余 22 行**：round2 池 102 行＝b4 裁 40＋本片 40＋余 22。余下多为 freq=2／files=2 的 gobbet 片段（`game common`、`immediately follows`、`joanna’s best`、`let denote`、`lizzi sends`、`since lizzi knows`、`proposition bicchieri` 等），按 BRIEF §2.1（freq≥5 或 files≥2）其中 files=2 者技术上仍合格，但内容均为句段拼接；另有 `thead tbody`（HTML 残片，freq 5）、`weak links`（freq 5，见 §5.5）、`reflexive indicator`（freq 2，篇内局部术语 common reflexive indicator 的截短形）、`objective aumann correlated`（freq 2，Aumann 相关均衡限定形）。建议下轮只处理 `weak links` 与 `reflexive indicator` 两条，其余按片段驳回。因 BRIEF-b5 记该件配额 40 行，本片按配额裁尽，余量记“部分”。
2. **`hierarchy theorems` 译形择一**：本片取“谱系定理”（与库内 polynomial hierarchy＝多项式层级 呼应），另记“层次定理”。二者均通行，须主代理择一后统一，否则与既有 `polynomial hierarchy` 行用字不谐。
3. **`strict equilibrium` 与库内 `Nash equilibrium` 的关系**：原文 Definition 3.5 的 strict equilibrium 是“信念型”严格均衡（恰一个纯策略组合满足最优反应），与 strict Nash equilibrium 近义但不完全等同。本片按同族定名“严格均衡”，若主代理认为宜并入 `strict nash equilibrium` 另键，则本键应改判 merge_request。
4. **`counterfactual account` 档位**：库内三键（semantic／syntactic／causal account）均 D2 且 B_check；本键同属解释进路族、汉语无辞书配对，维持 B_check。写库时请与三键的 subjectField（科学、逻辑与数学.计算与信息哲学）保持一致。
5. **`finite state automaton` 与 `finite automaton` 分列**：库内 `finite automaton`＝有限自动机（b3 登记）；本键含 state，原文 188、192 行专指 Putnam 论证的无输入输出自动机。二者为同族全称／简称关系，本片按“全称形可另立”处理并各自给概念行；若主代理采“折叠同指”，应改判 deferred（参照 b4 `computational state` 折 `computational states` 的判例）。
6. **类型纠偏（池字段未改）**：队列把 `hierarchy theorems`（computational-complexity）与 `universal tms`（computation-physicalsystems）标为 `type=person`，`department store`（common-knowledge）亦标 person，均属池内 type 字段误标（实为 phrase／缩写复数形／场景名）。本片按队列原值照录 `type`，建议回写池字段。
7. **`universal tms` 缩写形**：库内 `universal turing machine`＝通用图灵机 已登记，本键为缩写复数（TMs），折叠同指，本片判 deferred；若主代理要求键形规范化，可加一条 merge 记录。
8. **`double-headed arrows` 与 `real number`**：库内均已存在（双头箭头、实数），本片判 deferred 不重复入册；`real number` 与 `real numbers` 库内两形并存，写库时勿再增第三形。

## 7 自检与工具差异（请主代理知悉）

- 本片按 `BRIEF-b5.md` §3 的 8 列 counts 契约（`slug／queue／adjudicated／new_registered／deferred／missing_concept／status／evidence`）落盘；`bin/azc_slice_validate.py` 仍冻结在 b2／b4 的 12 列 counts 契约（含 `title／source_words／candidates／from_supplement`），对其跑会报 4 条 V1 列不符／行短，属契约版本差异而非本片缺陷（与 sq3 findings §7 所记一致）。
- 按 b5 契约自建的等效检查已全过（PROBLEMS=0）：列名与顺序、grade／exit 词表（本片仅用 B_check／C_deferred 与 registered／deferred／reject_fragment／reject_trunc）、subjectField ∈ 36 受控值、concepts 11 行与 registered 11 行一一对应、定义 36–45 字（12–80 内）无禁式、定义不含该键译名、relatedConcept 前缀只取上位／关联且目标键 11 条全部实存于 `terms.tbx`、counts 闭合 `adjudicated+deferred+missing_concept==queue`（4 件全过）、V8 撞键 0（11 键均已折叠比对不在 TBX）、UTF-8 无 BOM＋LF。
- `deferred` 列按 b4／sq3 口径取 `max(0, queue − adjudicated)`（本片四件均为 0，即本片队列无未判行）；各 exit 明细写在 `evidence` 内，避免与 exit 词表混读。
- 逐行 `type`／`freq` 与队列原值逐条一致；`freq` 取队列值，未按原文复核频次（频次采集属候选池职责，不在本片裁定范围）。
