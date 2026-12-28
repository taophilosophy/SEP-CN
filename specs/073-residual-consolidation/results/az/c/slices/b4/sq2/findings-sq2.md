# sq2 第二轮回扫（b4）只读裁定切片小结

- 切片：sq2（b4 五片之二）；目录 `state/ic-b4/sq2/`；日期 2026-12-29。
- 件数：**17 件**（`state/ic-b4/slugs-2.txt` 全文，无遗漏）。
- 队列行：**367 行**（`state/ic-b4/queue-2.tsv` 全文，逐行落裁定）。
- 裁定行：**367 行**（`adjudication-sq2.tsv`，每队列键恰一行；与队列键集差集为空）。
- 出口分布：registered 40｜deferred 207｜reject_fragment 81｜reject_trunc 32｜person_line 7｜verify 0｜work_line 0｜merge_request 0。
- 达 cap=4 的件 7 件（chaos、causal-models、conservatism、continuum-hypothesis、cohen、computer-science、content-teleological）；其余 10 件因合格项不足未凑数（入册 0–3 条）。
- 档位分布：A_direct 16｜B_check 24｜C_deferred 320｜I_person 7｜W_work 0。
- 概念行：**40 行**，与 registered 严格一一对应。
- 人名行：7 行（persons.tbx 已存在 5 行、待核 2 行）。
- 自检：`python specs/073-residual-consolidation/bin/azc_slice_validate.py --slices state/ic-b4 sq2` → **TOTAL problems = 0**（V1–V9 全过）。
- 声明：**未写库、未提交、未跑 cargo／rustc、未调子代理、未写 baseline/zh/en/html/tasks/journal/specs/state/ic-b3**。

## 1 逐件状态（counts 口径）

`adjudicated` 列＝该件非 deferred 判定数（registered＋person_line＋reject_fragment＋reject_trunc），`deferred` 列＝显式 triage=deferred；两列之和＋`missing_concept` 恒等于 `queue`（17/17 闭合）。

- `status=完成` 13 件：causation-backwards、civil-disobedience、cognitive-disability、cohen、communitarianism、computer-science、confucian-gender、consciousness-animal、conservatism、content-teleological、creativity、critical-theory、culture。
- `status=部分` 4 件：chaos、counterfactuals、causal-models、continuum-hypothesis——本片队列已 100% 裁尽，但件内候选池仍有余量未入队（见 §6）。

## 2 已裁键回避（already_adjudicated）

沿用 BRIEF §4：b3 已裁键（含跨件同键）不重复裁定，本片判 `deferred` 并在 basis 标 `already_adjudicated`，共 **19 行**：

`initial state`（chaos）、`infinite number`（chaos）、`good deal`（causal-models）、`direct cause`（causal-models）、`separation sub`／`sub separation`（causal-models）、`coin toss`（counterfactuals）、`mencius`／`analects`（confucian-gender）、`human knowledge`／`philosophical method`（cohen）、`conscious mental`／`experimental work`／`phenomenally conscious`／`something it’s`／`relevant notion`（consciousness-animal、content-teleological）、`computer program`（computer-science）、`democratic states`／`public culture`（culture）。

其中 `direct cause`（b3 causation-mani 已登记＝直接原因）、`philosophical method`（b3 collingwood 已登记＝哲学方法）为**库内已有键**，本片不得重登；`phenomenally conscious`（b3 判 verify）亦按已裁处置。以上均为同键跨件，无重复入册。

另：`mencius`／`analects` 在术语库另有 `Mencius / Mengzi`、`Analects / Lun yu / Lunyu` 两条既有键（工作行与书名词条），本片按“不重复”留池，**并键申请见 §4**。

## 3 待回源（verify=0，但下列须主代理落库前复核）

1. `critical-theory` / `rainer forst`：persons.tbx 无键。译名“莱纳·福斯特”按德语姓氏通行音译，生年 1964（en.wikipedia 条目“Rainer Forst”，威斯巴登，2026-12-29 查），**汉译名与生卒须主代理复核后再落库**。
2. `critical-theory` / `herbert marcuse`：persons.tbx 无键。汉译“赫伯特·马尔库塞”有 zh.wikipedia 与刘继译《单向度的人》（上海译文 2008）为凭，生卒 1898–1979 已核；**persons.tbx 落库时补生卒**。
3. `creative` 件 `henri poincare`：persons.tbx 已有主形“昂利·庞加莱”（非“庞加莱”）；本片已按库内主形对齐，主代理勿另立“庞加莱”主形。
4. `continuum-hypothesis` 二轮余量 41 行、本片队列 40 行，**差 1 行未入本片队列**（主代理切分时落在片外）；按 BRIEF §4 未裁者不得伪造成已判，请主代理核明该行归属。
5. `chaos`／`counterfactuals`／`causal-models` 件内余量（284／42／10）在本轮窗口外，按 deferred 口径处理；若波闭合要求“入队者 0 未判”，这三件仍需下一轮回扫。
6. 数条 `B_check` 的译形在本片检索中**只见近似用法、未见与英文键一一对应的固定汉译**（见 §5），落库前宜由主代理二次核证；凡未核证者本片一律未写“审定”。

## 4 并键申请与同形异键（交主代理执行，本片未写库）

1. `mencius`（本片 deferred）与库内 `Mencius / Mengzi`（孟子，书名词条）：**同一所指、键形大小写不同**，申请并键或加别名，勿另立。
2. `analects`（本片 deferred）与库内 `Analects / Lun yu / Lunyu`（《论语》）：同上，申请折叠。
3. `confucian values`（communitarianism，deferred）与 citizenship 片口径：b3 sq2 曾因“同键跨件相冲”主动撤出该键；本片维持不登，**两片口径须主代理统一**。
4. `status quo` 在 conservatism（italic）与 critical-theory（phrase）两件同键、两处均留池：**同形异域**（政治现状 vs 批判理论现状），不并键；若日后登记须以 `status quo (politics)` 类括注分列。
5. `functional level`／`structural level`（本片登）互指，但不构成同义：二者在 Turner 层级本体论中互为功能／结构角色，**不并键**，概念行 relations 已改指库内已有键（correctness criteria、program、algorithm），避免自指不存在键。
6. `chaotic hierarchy`（本片登＝混沌层级）与库内 `ergodic hierarchy`（遍历层级）：**上下位关系**，不并键；概念行已记上位。
7. `episodic memory`（本片登＝情景记忆）与库内无键的 `mental time travel`：**不同概念**（前者为记忆系统，后者为能力），不并键。

## 5 B_check 凭证清单（24 条，检索日期均为 2026-12-29）

| slug | key | 译法 | 凭证（来源名＋要点） |
| --- | --- | --- | --- |
| chaos | chaotic hierarchy | 混沌层级 | 中文混沌研究未见该专名固定汉译；参照朱照宣〈非线性动力学中的浑沌〉（《力学进展》1984）、苗东升／刘华杰《浑沌学纵横论》（1993）用语 |
| causal-models | post-intervention probabilities | 干预后概率 | 库内 intervention 族（干预变量／干预主义）定形；参照 Pearl 2009 do 演算表述 |
| counterfactuals | centering principles | 居中原则 | 王文方〈虚拟条件句理论述评〉（《台大哲学论评》2007）、李烜〈隐含时态化条件句的形式语义学〉（《西南大学学报》2016）用语；该中译未见固定 |
| counterfactuals | total preorder | 全前序 | 数学中文以“预序／前序”译 preorder，加“全”定形；条件句文献未定中译 |
| counterfactuals | conditional excluded middle | 条件排中律 | 库内 law of excluded middle＝排中律；中文文献多保留 CEM 原文（王文方 2007、李烜 2016） |
| continuum-hypothesis | multiverse conception | 多宇宙观 | 杨睿之〈多宇宙观幻觉〉（复旦大学）、李娜／叶发扬《自然辩证法研究》2022（12）“集合论多宇宙观” |
| continuum-hypothesis | inner model theory | 内模型理论 | 杨睿之文用“内模型”；郝兆宽 2012 报告用“内模型规划” |
| continuum-hypothesis | definable determinacy | 可定义确定性 | 库内 Determinacy＝决定性、projective determinacy＝投影确定性；郝兆宽 2012 报告语境 |
| continuum-hypothesis | third-order arithmetic | 三阶算术 | 按 second-order arithmetic＝二阶算术 类推；郝兆宽报告用“三阶算数” |
| cognitive-disability | range concept | 范围概念 | 罗尔斯术语；李亚明〈斯坎伦对于人类道德地位平等性的论证〉用“门槛式的道德地位观念” |
| cohen | methodological rationalism | 方法论理性主义 | 库内 rationalism＝理性主义；姚云帆〈从起源逻辑到起源—历史〉（《人文杂志》2021） |
| cohen | pure knowledge | 纯粹认识 | 姚云帆文用《纯粹认识逻辑》书名译形 |
| cohen | ethical monotheism | 伦理一神论 | 库内 monotheism＝一神论；高山奎〈试论赫尔曼·柯亨的“耶-雅和解”及其限度〉（《宗教学研究》2016） |
| consciousness-animal | complex active body | 复杂活动身体 | 直译定形；中文动物意识文献未见固定汉译 |
| consciousness-animal | episodic memory | 情景记忆 | 李广政／王丽娟〈意识是情景记忆加工的必要条件？〉（《心理科学》2014） |
| consciousness-animal | facilitation hypothesis | 促进假说 | 直译定形；参照 Birch 2022 原文语境 |
| computer-science | functional level | 功能层级 | Turner 2018 functional／structural 对举直译 |
| computer-science | implementation relation | 实现关系 | 参照 Rapaport 1999（en 原文表述）直译 |
| computer-science | structural level | 结构层级 | 同上 |
| computer-science | state transition systems | 状态转移系统 | 库内 state transition＝状态转移、labeled transition system＝标记转移系统 同族 |
| content-teleological | sensory-perceptual representation | 感知表征 | 库内 sensory perception＝感知觉、mental representation＝心理表征 |
| content-teleological | functional norms | 功能规范 | 库内 etiological theory／teleosemantics 语境直译 |
| content-teleological | distal feature | 远端特征 | 库内 distal content＝远端内容 同族 |
| content-teleological | exploitable relations | 可利用关系 | 参照 Shea 2018（en 原文）直译 |

## 6 候选池类型纠偏（池内 type 误标，本片按实际处置）

| slug | key | 池内 type | 实际 | 处置 |
| --- | --- | --- | --- | --- |
| counterfactuals | centering principles | person | 术语（原则族） | registered／居中原则 |
| counterfactuals | uniformity principles | person | 术语（原则族） | deferred（cap 满） |
| counterfactuals | equivalent antecedents | person | 术语（REA 原则） | deferred |
| counterfactuals | conditional excluded | person | 术语截断 | reject_trunc |
| cohen | pure knowledge | person | 术语（书名核心词） | registered／纯粹认识 |
| continuum-hypothesis | assume zfc | person | 谓词片段 | reject_fragment |
| continuum-hypothesis | truth constraint | person | 术语（原则名） | deferred（cap 满） |
| consciousness-animal | decapod crustaceans | person | 动物类群名 | deferred |
| consciousness-animal | evolutionary big | person | 截断 | reject_trunc |
| consciousness-animal | european union | person | 政治实体名 | reject_fragment |
| consciousness-animal | including octopuses | person | 节标题括注 | reject_fragment |
| consciousness-animal | unlimited associative | person | 术语截断（UAL） | reject_trunc |
| confucian-gender | exemplary women | person | 术语（列女英译） | deferred（库内 lienü） |
| conservatism | revolutionary jacobinism | person | 术语（政治路线） | registered／革命雅各宾主义 |

## 7 疑似撞形（只标“疑似”，不并键）

1. `chaotic hierarchy`（本片登）与 `ergodic hierarchy`（库内）：上下位，非同义。
2. `functional level`／`structural level`（本片登）在概念行互指，但键不存在于 TBX；关系已改指已有键。
3. `state transition systems`（本片登，复数）与库内 `state transition`＝状态转移（单数动作名）：**疑似同族异形**，请主代理裁定是否以单数为主形折叠。
4. `tory`（本片登＝托利党人）与库内 `jacobinism`、`conservatism`：同属英国／法国政治派别族，**非撞形**，仅记关联。
5. `genius`（本片登＝天才）与库内 `evil genius`＝恶魔（笛卡尔 evil genius）：**同形不同义**（前者为禀赋类型，后者为思想实验角色），标注疑似，勿并键。
6. `participation rights`（本片登＝参与权）与库内 `political participation`＝政治参与、`civil disobedients`＝公民不服从者：同族三层（权／活动／人），不并键。
7. `range concept`（本片登＝范围概念）与库内 `full moral status`／`equal moral status`：罗尔斯“范围概念＋阈值概念”与道德地位三分法相连，非同义。

## 8 未决

1. `chaos` 队列含大量 HTML／公式残片（`sup sub`、`sub max`、`structure sub`、`theories sub`）以及作者串（`berkovitz frigg`、`chirikov standard`）；本片一律拒片／截断。**建议 harvest 侧加公式与作者串清洗**，否则下一轮 284 行仍以残片为主。
2. `counterfactuals` 队列 40 行中 20 行为原则名变体与示例句残片（`left switch`、`right switch`、`coin lands` 等）；余量 42 行预计同类，**下一轮宜先按原则族（CEM／SDA／REA／Uniformity）归并再裁**。
3. `causal-models` 余量 10 行（`gas grill` 族外）尚未入队；`inference rules`（库内已有单数键）与 `exogenous variable`（库内已有复数键）属**单复数折叠**，已在 basis 注明。
4. `confucian-gender` 人物串（`guan zhong`、`song ruoxin`、`song ruozhao`、`empress renxiaowen`、`woman liu`）均因 cap 与 persons.tbx 无键留池；若下一轮续裁，须先核所指（尤其 `woman liu`）。
5. `culture` 与 `communitarianism` 本片入册 0：余项全为泛称或与库内已有键（`cultural rights`、`minority group model`、`societal culture`）重叠；**并非漏判**，但两件按“无合格新词”记完成，与前片口径一致。
6. `critical-theory` 与 `confucian-gender` 入册 0 但人名行 5＋1：两件实际产出集中在人名分流，术语面在 b3 已基本裁尽；**波闭合时不应以 registered=0 视作未裁**。
7. `continuum-hypothesis` 余量差 1 行（§3.4）为唯一计数悬项，其余 16 件余量已归零。

## 9 与并片的一致性

- 并片 sq1／sq3／sq4／sq5 的队列与本片无交集（5 片队列键集两两差集为 0 交集，全并集 1,831 行）；本片未登任何他片已登键。
- 本片 `conservatism` 四键（伯克式保守主义者、看不见的手、革命雅各宾主义、托利党人）与库内 `burkean conservatism`、`jacobinism`、`conservatism` 构成上下位链，不与他片重叠。
- 本片 `critical-theory` 五人均在 persons.tbx 或待核名单内，未与 sq2（b3）已列人名重复（b3 已列 Fraser、Benjamin、Jaeggi、Fromm）。
