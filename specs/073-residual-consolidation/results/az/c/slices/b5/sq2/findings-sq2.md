# 073-I-c 第三轮回扫（b5）切片 sq2 裁定记录

- 日期：2026-12-29
- 切片：`state/b5/slugs-2.txt`（5 件：causation-law、causation-metaphysics、chance-randomness、computational-mind、consciousness-temporal）
- 队列：`state/b5/queue-2.tsv`（88 数据行）
- 裁定表：`state/b5/sq2/adjudication-sq2.tsv`（88 行）
- 概念表：`state/b5/sq2/concepts-sq2.tsv`（8 行）
- 人名表：`state/b5/sq2/persons-sq2.tsv`（3 行）
- 件台账：`state/b5/sq2/counts-sq2.tsv`（5 行）
- 只读裁定，未写库、未提交、未跑 cargo／rustc、未调子代理；写盘范围仅 `state/b5/sq2/`。

## 0 计数摘要

- 裁定行：88（`adjudication-sq2.tsv` 数据行＝`queue-2.tsv` 数据行，逐行同序；键集合无缺、无增）
- 入册（registered）：8（与概念行 8 一一对应）
- 另转作品行：2（`pluralistic universe`、`scientific thought`）
- 出口分布：registered 8、deferred 31、reject_fragment 34、reject_trunc 6、merge_request 7、work_line 2（合计 88）
- 档位分布：A_direct 2、B_check 6、C_deferred 76、W_work 2（I_person 0）
- 概念行：8（D1 2 条：algorithmic randomness、temporal illusions；D2 6 条；D3／空壳 0）
- 件状态：完成 3（causation-law、causation-metaphysics、computational-mind）、部分 2（chance-randomness、consciousness-temporal）
- `subjectField` 全部取自 36 受控值；`relatedConcept` 目标键均以 grep 核过实存于 `baseline/termbase/terms.tbx`（0 miss）

> 计数口径说明：`counts` 的 `deferred` 列按本轮指令取 `queue − adjudicated`（本片队列行全部落行，故为 0）；**池余量**（该件未入队候选）另记于 `evidence` 列，以免与队列内 deferred 出口混淆。

## 1 待回源（B_check 入册，交主代理核证后定稿）

| 件 | 键 | 拟译 | 待核事项与凭证 |
| --- | --- | --- | --- |
| causation-law | superseding cause | 替代原因 | 两译形并存：王军〈侵权法上的因果关系〉（对外经贸大学法学院讲稿）作“替代的原因”并引《第二次侵权法重述》第440条；《中国侵权责任法研究》作“替代原因”；天驰君泰律所美国侵权法系列作“替代因素”。本片取“替代原因”。**未标审定**；首见 causation-law:71 |
| chance-randomness | product randomness | 产物随机性 | Eagle 自设对举术语（product／process randomness），汉语未见定译；按 product＝产物直译，与“过程随机性”配套。**未标审定**；首见 chance-randomness:80 |
| chance-randomness | process randomness | 过程随机性 | 同上；§6.2 标题 Process Randomness: Epistemic Theories。**未标审定**；首见 chance-randomness:78 |
| chance-randomness | martin-lof-chaitin thesis | 马丁-洛夫-柴廷论题 | 具名论题（Delahaye 1993）；“柴廷”承杨睿之《可计算性理论》讲义（复旦大学哲学学院 2024，作“柴廷数”）；“蔡廷”为 zh.wikipedia 异形。拟取“柴廷”。**未标审定**；源文实见 chance-randomness:262（队列键去变音符，字面 0 命中，见 §4） |
| consciousness-temporal | sensorial present | 感官现在 | Montemayor 自设区分（sensorial present／phenomenal present），汉语未见定译；取 sensorial＝感官直译，与库内 phenomenal present 未立键相配套（见 §3 撞形）。**未标审定**；首见 consciousness-temporal:553 |
| consciousness-temporal | extended contents | 延展内容 | Broad 混合模型的术语对（extended contents／momentary acts），§6.1 标题；库内 temporal extension 译作“时间延展”，本键取“延展内容”以分流。**未标审定**；首见 consciousness-temporal.figdesc:33 |

另有 2 条 A_direct 入册，凭证已足、不列待回源：`algorithmic randomness`（算法随机性：北京大学哲学系逻辑中心方楠报告 2014 明言“算法随机性是……数理逻辑分支领域”；李熙〈从 AIT 看不完全〉设“3 算法随机性”一节）、`temporal illusions`（时间错觉：李宝林、黄希庭等〈时距知觉的扭曲：新异刺激效应〉《心理科学进展》2013, 21(6):1086 用“时间错觉”；库内 illusion＝错觉 相配套）。

## 2 并键申请（merge_request，7 条，交主代理执行）

| 件 | 本片候选键 | 库内已有目标键 | 理由 |
| --- | --- | --- | --- |
| causation-metaphysics | type causal relations | type causation（类型因果）＋ causal relation（因果关系） | 组合描述形（复数），二者均已登记 |
| chance-randomness | kolmogorov random sequences | kolmogorov randomness（柯尔莫哥洛夫随机性）＋ ml-random sequence | 序列类的复数组合形，与主形同指 |
| chance-randomness | recursively enumerable | computably enumerable（可计算枚举，亦作“递归可枚举”） | 同义异名，库内已并记“递归可枚举” |
| chance-randomness | chaitin thesis | 本片新立 martin-lof-chaitin thesis（马丁-洛夫-柴廷论题） | 源文实为 Martin-Löf-Chaitin Thesis 的截断异名 |
| consciousness-temporal | duree | duration（绵延） | 源形 durée 去变音符形；柏格森核心概念，库内 duration 已作“绵延” |
| consciousness-temporal | growing block model | growing block（增长块） | model 形与库内理论名同指（原文作 The Growing Block Model） |
| consciousness-temporal | moving spotlight model | Moving Spotlight Theory（移动聚光灯理论） | model 形与理论名同指（图注 The Moving Spotlight Model） |

## 3 疑似撞形（只记，不裁）

1. **superseding cause／intervening cause**：库内无 `intervening cause` 键；两者在普通法中分属上位与下位（介入原因是总类，替代原因是切断链条者）。本片仅入册 superseding cause，建议主代理核是否另立 intervening cause＝介入原因（王军讲稿作“介入力”、天驰君泰作“介入因素”、龙海涛文作“介入原因”，三形并存，须择一并记异形）。
2. **product randomness／process randomness 与 chance process**：库内 chance process 已登记（中文缺，source 记“多译形择一（机会过程／机遇过程），取‘机会过程’”）。process randomness 与 chance process 义域相邻而非同指，本片按对举立键，不入 chance process 名下；若主代理认为应折叠，请回退 process randomness。
3. **sensorial present／specious present**：二者都指“当下时段”，但 Montemayor 的 sensorial present 仅具取用意识地位、并明确与 phenomenal present 对举，与 specious present（显似现在）现象学义不同。库内无 phenomenal present 键，本片未立（该键不在队列），提请主代理留意成对缺键。
4. **extended contents／temporal extension**：库内 temporal extension 中文缺（source 记“temporal extension”），本片 extended contents 取“延展内容”并在 relatedConcept 指向 temporal extension，避免与“时间延展”混同。
5. **temporal illusions／illusion**：库内 illusion＝错觉（source 记“撞形改定 2026-11-21：审定 illusion＝错觉；幻象归 phantasia”）。本片 temporal illusions 取“时间错觉”，属 illusion 的下位复合，非撞形冲突；已在 relatedConcept 记关联。
6. **duree／duration**：见 §2 并键；另注意 durée 在源文出现于正文（consciousness-temporal:83、205、207），队列键为去变音符工程形，属键形规范化问题（见 §4）。

## 4 键形／频次复核（工程面，非裁定）

1. **`martin-lof-chaitin thesis` 字面 0 命中**：源文实作 `Martin-Löf-Chaitin Thesis`（含变音符与连字符），队列键去变音符且以空格替连字符。裁定按源文实见处理，未写 anchor-none；建议主代理在队列生成侧统一变音符／连字符归一，否则同类具名键会持续误判零命中。
2. **`duree` 字面 0 命中**：源文作 durée（含变音符），同上。
3. **`labelled time`、`experience philosophers` 字面 0 命中**：确为采集噪声（图注无“labelled time”连写；正文无“experience philosophers”连写），按 anchor-none 判 reject_fragment。
4. **`hadn’t fired` 复核频次**：队列记 freq=5／files=1，逐行实核 3 处（causation-metaphysics:180、186、198）。判定不受影响（均为虚拟语气片段），但提示队列 freq 系词形归并后的计数，非字面计数。
5. **`extended phenomena` 与 `temporally extended phenomena`**：二者字面各 6 处且完全重叠（前者恒为后者截断），已按截断驳回。

## 5 未决

1. **chance-randomness 池余量 156 行未入队**：本片配额 40 行已裁尽，池内仍余 156 行（`state/b5-queue.json` 记该件总量 196 行）。其中未入册的优质候选（按源文语境判）至少含：`baker’s transformation`（确定性宏观随机性范例，具名模型）、`gambling system`（冯·米泽斯理论核心概念）、`prefix-free encoding`（信息论定型术语，杨睿之讲义作“无前束”）、`basic chance principle`（BCP，具名原则）、`identically distributed`（同分布）、`prefix-free kolmogorov random`（与已立“无前束柯尔莫哥洛夫随机性”同指）。本轮 cap=4 已满，均为 `deferred`，须下轮续裁——**若下一轮仍按 cap=4，该件需约 39 轮方可清空，建议主代理评估是否对该件放宽 cap 或改为分批入册**。
2. **consciousness-temporal 池余量 26 行未入队**：本片配额 40 行已裁尽。`cinematic theorist`（与库内 cinematic model／cinematic view 同族）、`temporally extended phenomena`（与已登记 temporally extended 同族）、`direct awareness`（与 awareness／acquaintance 同族）、`resulting experience`、`husserl’s time diagram` 留池。
3. **causation-metaphysics 本片 6 行 0 入册**：该件 b3／b4 已入册 8 条（含 type influence、两类抢先式阻止、short circuit），剩余候选已退化为例证构件与图注碎片；本件池已清零（总量 6 行），判 `完成`。若主代理认为 `would-be cause`（抢先结构的核心描述语）应立键，需回源核汉译（暂未见定译）。
4. **persons 待落库 2 人**：`Gregory Chaitin`（persons.tbx 无键，译名两形“柴廷／蔡廷”须择一，本片取“柴廷”）、`Carlos Montemayor`（无键，籍属与生卒 NOSOURCE，按 ADR-0091 留空）。`Per Martin-Löf`、`C. D. Broad`、`William James` 均已在册，不新增。
5. **作品行 2 条无正本可核**：`Scientific Thought`（Broad 1923）经查未见整部中译本，题名《科学思想》取通行译法，属**未核证题名**；`A Pluralistic Universe` 有吴棠译本《多元的宇宙》（商务印书馆 1999，ISBN 9787100024310），可作正本。
