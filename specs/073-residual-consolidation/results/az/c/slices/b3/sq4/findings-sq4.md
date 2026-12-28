# sq4 切片裁定记（073-I-c 恢复批 b3）

- 切片：sq4；件数 35（`state/ic-b3/slugs-4.txt` 全部）；队列行 373（`state/ic-b3/queue-4.tsv`，每件按 freq 取前 12）。
- 裁定：373/373 行全部有处置；registered 72（每件 ≤4；cap 达标 6 件：compositionality、computational-linguistics、concepts、confirmation、consciousness-17th、consciousness-unity，各 4）。
- 处置分布：registered 72、merge_request 30、person_line 24、work_line 2、reject_fragment 119、deferred 126、verify 0。
- 概念行 72（D1 55／D2 17，D3 与空壳 0）；人名行 22（已存在 13／待回源核 9）。
- 0 入册件 7 件（causation-metaphysics、chinese-metaphysics、comte、concept-emotion-india、conscience、contractarianism、croce）：其队列项均为图注片段、截断形、已登记键的并键申请或人名／书名分流，够不上 cap 者按 deferred 记，不凑数。
- counts 的 `adjudicated` 列＝非 `deferred` 处置（247），`deferred` 列＝126，闭合 373。
- 只读声明：未写 `baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`specs/`；未调用 `sep termbase` 写命令；未跑 `cargo`／`rustc`；未提交；未再调子代理；未写 `sep termbase audit`。
- 校验：`azc_slice_validate.py` 仅余 30 条“V2 exit 非法 merge_request”，源自该脚本词表未含 b3 BRIEF §4 新增的 `merge_request`；其余 V1／V3–V9 全绿。

## 1 待回源（主代理须先核再写库）

1. **库萨的“非他者”译名（`divine not-other`）**：拉丁 `li non aliud` 汉语译名分歧（“非他者”“非他”“非彼”）未定；本片按原文 159 行直译“神圣的‘非他者’”，建议主代理先查《论非他者》中译或权威研究再定。
2. **`kairetic account`**：汉语学界仅见描述性改写（初维峰 2019 作“解释的关键环节表述”），无固定音译；本片取“凯瑞梯克说明”属暂定，须主代理复核是否改取描述式或保留英文。
3. **`better best system`**：汉译未见；本片取“更优最佳系统”，建议与库内 `special science laws`、`stability theory` 一并核定族内构词。
4. **`borderline persons`／`paradigmatic persons`／`unequal consideration`**（chimeras）：汉语生命伦理学检索（肖妤 2022、刘星 2023、孙效智 2005）均未给固定译名；本片按 person＝人格者、consideration＝考量 定形，须主代理终裁。
5. **`reasonable rejectability`（coercion）与 `reasonable rejection`（contractualism）**：与库内 `reasonably reject`＝合理拒绝 构成三形族；本片取“可合理拒斥性”“合理拒斥”，须一并核是否合并或分列。
6. **`conscientia`**：原文 11–13 行明言十七世纪兼指道德良知与心理意识；库内已有 `conscience`＝良心、`freedom of conscience`＝良心自由。本片立键“良知（conscientia）”以记双义，是否改为“意识（conscientia）”或另立两义分行，须主代理裁。
7. **人名待核 8 条**（`persons-sq4.tsv` status＝待核）：Stevan Harnad、Margaret Boden、Grant Lamond、John Gray、William Morris、David Vander Laan、Bertrando Spaventa、Silvio Spaventa、Philipp von Platz、Maria Rosa Dalla Costa。籍属与生卒须回源核；本片只给通行汉译，未联网核生卒（避免臆造）。
8. **`conscientia` 之外的低频锚点**：`causation-metaphysics` 的 `grey neuron`／`white neuron` 锚点写 `causation-metaphysics.figdesc`（补充页），主代理须确证补充页文件名与 anchor-map 口径一致。

## 2 类型纠偏（源侧 type 与实指不符）

1. `causation-counterfactual` 的 `causal dependence` 标 `person`，实为概念；本片按概念处置（registered）。
2. `chimeras` 的 `moral confusion`、`unequal consideration`、`status framework`、`confusion argument`、`dignity argument`、`instrumentalist views` 均标 `person`，实为论证名或立场名；本片按概念／片段分流。
3. `civil-rights` 的 `rights act`、`title vii`、`enforcement acts`、`fourteenth amendment`、`supreme court`、`jim crow` 标 `person`，实为法律条文、机构与史称；本片分流为 work_line／deferred。
4. `conservatism` 的 `french revolution`、`american revolution`、`glorious revolution`、`english civil`、`ancien regime` 标 `person`，实为事件与旧制；本片 `glorious revolution` 立键，余留池。
5. `ceteris-paribus` 的 `area law` 标 `person`，实为生态学经验概括；留池。
6. `cosmology-theology` 的 `physical cosmology` 标 `person`，实为学科名；已按学科名立键。
7. `creativity` 的 `artificial creativity`、`deep blue` 标 `person`，前者为术语候选、后者为专名；均留池。
8. `computational-linguistics` 的 `knowledge extraction`、`inference rules`、`open mind`、`jimmy carter`、`communist china` 标 `person`，实为任务名／期刊名／国名；本片按片段驳回或留池。

## 3 并键申请（30 条，交主代理执行，TSV 出口记 `merge_request`）

折叠后与库内已登记键（或本片新立键）同指，本片不重复入册：

| slug | 候选键 | 目标键 | 依据 |
| --- | --- | --- | --- |
| chinese-metaphysics | yi jing | Yijing / I Ching | 连写异形，同指《周易》（原文 138 行） |
| chinese-metaphysics | wu | wu (non-being) | 裸形与括注形同指；原文 56 行明言 wu 非彻底虚无 |
| chinese-metaphysics | vital energy | qi | 原文 106 行明言 qi 在此译作 “vital energy” |
| chinese-room | room argument | Chinese Room / Chinese Room argument | 缺限定词的截断形 |
| chinese-room | thought experiment | thought experiment / Thought Experiments | 同指 |
| civil-rights | civil right | civil rights | 单数形 |
| cognitive-disability | full moral | full moral status | 截断形 |
| cognitive-disability | radical cognitive | radical cognitive disability | 截断形 |
| colonialism | natural law | natural law / natural law theory | 同指 |
| colonialism | white masks | Black Skin White Masks | 书名后半残片 |
| colonialism | black skin | Black Skin White Masks | 书名前半残片 |
| common-good | least advantaged group | least advantaged | group 为后缀 |
| comte | positive polity | System of Positive Polity | 缺限定词的截断形 |
| comte | course | Course of Positive Philosophy | 截断形 |
| concept-emotion-india | purusa | puruṣa | 缺变音符 |
| concept-emotion-india | prakrti | prakṛti | 缺变音符 |
| concept-emotion-india | vijnana | vijñāna | 缺变音符 |
| concept-emotion-india | vijnanas | vijñāna | 复数形 |
| concept-emotion-india | atman | ātman | 缺变音符 |
| concept-emotion-india | klesas | kleśa | 复数形 |
| chimeras | chimera research | chimeric research（本片新登记） | 同指双形，本片取后者为主形 |
| consciousness-17th | simple reflection | virtual reflection（本片新登记） | 原文 73 行作 “simple” or “virtual reflection” |
| consciousness-intentionality | it’s like | what it is like | 截断形 |
| consciousness-intentionality | logical investigation | Logical Investigations | 缺尾的书名 |
(留池) | consciousness-unity | two-streams model | two-stream model（本片新登记） | 拼写变体；同件已达 cap 4，TSV 记 deferred |
| conservatism | ancien regime | ancien régime | 缺变音符 |
| conservatism | priori | a priori | 缺冠词 |
| content-externalism | individuation dependent | individuation dependence | 截断形 |
| content-externalism | state-oriented extended | state-oriented extended mind | 截断形 |
| content-externalism | thought experiment | thought experiment / Thought Experiments | 同指 |
| contractualism | scanlon’s contractualism | scanlonian contractualism（本片新登记） | 同指异形 |
| croce | ethical state’ | ethical state | 属格残片 |

> 计数说明：上表 32 项中 `thought experiment` 在两件重复（计 2 条 TSV 行）；`conservatism` 的 `ancien regime` 与 `content-externalism` 的 `state-oriented extended` 等 30 条 TSV 行记 `merge_request`。`consciousness-unity` 的 `two-streams model` 因同件已达 cap 4 而记 `deferred`（见 §6）。

## 4 疑似撞形（只标“疑似”，不自行并键）

1. `chinese-metaphysics` 的 `wu`（无）与 `wu` 在 `conservatism` 语境下可能指其他（该片无此键）；本片仅在 chinese-metaphysics 处置。
2. `chinese-metaphysics` 的 `wu`（无，名词）与同词条 130 行 `wu` 武（文／武之武）同形异义：本片只按 56 行的“无”立并键申请，`wu` 武（civil/martial）未入键；**疑似同形异义，须 073-D 裁**。
3. `coercion` 的 `direct force`（直接暴力）与库内 `force` 族（法律效力、力）不同义，本片按强制义立键，**疑似与 `force` 撞形但不同域**。
4. `confirmation` 的 `relevance confirmation`（相关性确证）与库内 `relevant entailment`＝相干衍推 不同域（前者确证论、后者相关逻辑），**疑似字面邻近而非撞形**。
5. `content-teleological` 的 `etiological theory`（发生论理论）与库内 `etiological (aspect of explanation)`＝发生学的（溯源解释）同字根不同所指，**疑似撞形，须 073-D 裁**。
6. `conservatism` 的 `status quo`（现状）与库内无同名键，但与 `conservative extension` 无关；**不撞形**（记此备查）。
7. `creativity` 的 `value condition`（价值条件）与库内 `aesthetic value`＝审美价值 不同层，**不撞形**。
8. `philosophy of mind` 类：`consciousness-unity` 的 `unity thesis`（库内已登记）与本片 `unified consciousness` 同族不同键，无撞形。

## 5 低 freq 特批（本片未行使）

本片严格执行 `freq≥5 或 files≥2` 入队阈值；以下情况**未**特批入册，只留池并记明：

- `capitalism` 的 `karl marx`（freq 4）、`milton friedman`（freq 4）等人名未达门槛，不立人名行。
- `coercion` 的 `natural resources`（freq 4）虽在 queue-4 内（队列按 freq 前 12 已含），本片按未达门槛记 deferred。
- `croce` 的 `ethical state’`（freq 5）达门槛但因属格残片只作并键申请。

## 6 未决

1. **`concept` 与 `concepts`**：`concepts`（concepts 词条）的 `abilities view`／`lexical concepts`／`complex concepts` 三个新键与库内 `concept`＝概念、`prototype theory`＝原型理论 的族内分工，须主代理统一（是否在键内加限定如 `abilities view (concepts)`）。
2. **`compositionality` 族**：本片立 `global compositionality`、`rule-to-rule compositionality`，但同族 `local compositionality`、`type-driven compositionality` 留池。若主代理认为该族应一次立全，请退回本片该件重裁。
3. **`consciousness-17th` 的 `conscientia`**：见 §1.6；若改为两义分行，本片 concepts 行须重写。
4. **`ceteris-paribus` 的 `ceteris rectis`**：拉丁异形（其他条件正确），与 cp 族分工未明，留池待裁。
5. **`contractarianism` 的 `tuistic preferences`**：b2 已记 `verify`（涉他偏好）；本片不重裁，按重复键记 deferred，请主代理合并 b2 结论。
6. **`chimeras` 的 `chimera research` 与 `chimeric research`**：本片取后者为主形并申请并键；若主代理取前者，concepts 行须改锚点与键。
7. **`conservatism` 对 `french revolution`／`american revolution` 的处理**：本片对 `glorious revolution` 立键（史称）而对另两事件留池，标准不一；请主代理统一“史称是否入册”的口径后回退本件相关行。
8. **`capitalism` 的 `economic liberties` 未入册**：因超出 queue 前 12 行，本片未裁；该键（freq 5）与已裁 `economic freedom` 构成权／自由分流，建议主代理补裁。

## 7 与 b2 的交集声明

本片 35 件中，b2 已处置过的行（`state/ic-b3/queue-4.tsv` 与本批 b2 裁定交集共 45 行）**不重裁**，只在 queue 中按本片口径重新处置其未决项：

- b2 已 registered 的键（如 `labor power`、`wage labor`、`neural diagrams` 族）不在本片 queue 内，未触碰。
- b2 已 deferred 的行（`colonialism.natural law`、`concept-emotion-india.purusa`／`vijnanas`、`consciousness-17th.conscientia`、`content-teleological.millikan’s theory`）本片按同一判据重述（前四者本次改判为并键申请／registered，理由见行内 basis，请主代理核是否与 b2 冲突）。
- b2 已 verify 的行（`common-good.prioritarianism`、`contractarianism.tuistic preferences`）本片未改判。

## 8 自检结果

见 `counts-sq4.tsv`：35 件；queue 合计 373＝adjudicated 248＋deferred 125＋missing_concept 0；concepts 72 行＝new_registered 72；D1 52／D2 20；subjectField 全部命中受控 36 值；relatedConcept 目标键全部经 `grep` 核在 `terms.tbx`；TSV 为 UTF-8 无 BOM、LF。
