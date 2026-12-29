# 073-I-c 第五轮（b7）sq3 只读裁定切片：findings

- 片号：sq3；队列 `state/b7/queue-3.tsv` 200 行，涉及 87 件。
- 源文：`en/c/<slug>.md`（87 件全部存在）及同目录补充页 `en/c/<slug>.<base>.md`。
- 只读裁定；未写 baseline／zh／en／html／tasks／journal／specs／其它片目录；未跑 cargo／rustc／sep；未 git 提交；未再调子代理。
- 承接关系：本片前半（约 40 行）为前两次中断运行的产出，后半由续写补足；本轮**不重判已落盘行**，只修正与硬规则冲突处（见第 7 节）。

## 1 交件状态

| 项 | 数 |
| --- | --- |
| 队列行 | 200 |
| 已裁行（slug＋key 与队列一一对应） | 200 |
| registered | 24 |
| 出口：reject_fragment | 141 |
| 出口：deferred | 16 |
| 出口：merge_request | 9 |
| 出口：reject_trunc | 5 |
| 出口：person_line | 2 |
| 出口：work_line | 2 |
| 出口：verify | 1 |
| 概念行（与 registered 一一对应） | 24 |
| D1／D2 | 22／2 |
| 人名行 | 2（均 existing，persons.tbx 已收） |
| counts 行（件） | 87；queue 合计 200＝adjudicated 合计 200；new_registered 合计 24；deferred／missing_concept 全 0 |

- 档位：B_check 22／C_deferred 172／A_direct 2／I_person 2／W_work 2。B_check 均记检索日期 2026-12-29 与来源；无一处写“审定”。
- 每件 registered 最多 2 条（capitalism 2、continuum-hypothesis 2，其余 ≤1），本片无一件触及 cap=4，故无“本件 cap 已占满”注记（carnap 的 cap 已由 sq1／sq2 占满一事见第 8 节）。

## 2 并键申请（merge_request，9 项）

均指向库内实存主形（`baseline/termbase/terms.tbx`），主代理写库时按目标归并、不另立新键：

| 本片键 | 目标键 | 关系 | 首见 |
| --- | --- | --- | --- |
| contingent beings | contingent being | 复数／单数（在册＝偶然存在者） | cosmological-argument:66 |
| causal power | causal powers | 单数／复数（在册＝因果力） | causal-models:679 |
| bodily sensations | bodily sensation | 复数／单数（在册＝身体感觉） | consciousness-representational:63 |
| computable functions | computable function | 复数／单数（在册＝可计算函数） | chance-randomness:138 |
| speaker meaning | speaker's meaning | 脱撇号形（在册＝说话者意义） | chinese-translate-interpret:148 |
| ontological category | ontological categories | 单数／复数（在册＝本体论范畴） | computer-science:25 |
| deductive reasoning | deductive inference | 同指异译（在册＝演绎推理） | chinese-logic-language:143 |
| mental disorders | mental disorder | 复数／单数（在册＝精神障碍） | cognitive-science:227 |
| functional roles | functional role | 复数／单数（在册＝功能角色） | cellular-automata:567 |

## 3 待回源（verify，1 条）

- `reason alone`（christiantheology-philosophy:41）：自然神学中 reason alone 与 revelation 对举，概念近立；但键为状语短语，中译“仅凭理性”未见辞书级双证，留 `verify` 待下一轮取件开审。

## 4 作品行（work_line，2 条）

- `PH`（carneades:49）：Sextus Empiricus 的 *Pyrrhoneae hypotyposes* 缩写，原文括注 henceforward *PH*；还原书名《皮浪主义纲要》。
- `Plato’s Timaeus`（cudworth:23）：原文 Plato’s *Timaeus*（书名标记断开导致整键检索零命中），实为柏拉图《蒂迈欧篇》；库内已有 `Timaeus`＝《蒂迈欧篇》，写库时并账即可。

## 5 人名行（person_line，2 条，均 existing）

- `van Benthem` → `van Benthem, Johan`（荷兰，1949–），汉名约翰·范本特姆（库内亦作“范本瑟姆”）；首见 chinese-logic-language:141，注文 :457 列全名；凭 GND 124543286。
- `Van Norden` → `van Norden, B.W.`（美国），汉名万百安；首见 chinese-epistemology:127，注文 :520 列全名；生卒库内未载，未臆补。

## 6 疑似撞形／同指争形（只记，未并键）

1. **ZFC／Zermelo-Fraenkel／Set Theory**：库内 `Zermelo-Fraenkel`＝策梅洛-弗兰克尔、`Set Theory`＝集合论 两键并存；本片登记 `ZFC`（缩写形，库内无）与 `Zermelo-Fraenkel set theory`（组合形）。二者语义层级为“缩写—全称”，建议主代理统一口径：若认 ZFC 为别名则该并键，否则保持两行并以前置 `上位：Set Theory` 建立层级。
2. **divine power／divine omnipotence／omnipotence**：库内 `omnipotence`＝全能；本片新增 `divine power`＝神圣能力（potentia Dei，与 absolute／ordained power 对举）与 `divine omnipotence`＝神的全能（属性义）。三者层级不同，未并键；若主代理认为 omnipotence 已覆盖后二者，可按上位归并。
3. **lyapunov exponent 的复数形**：本片登记 `Lyapunov exponents`＝李雅普诺夫指数，库内已有 `lyapunov exponent`＝李雅普诺夫指数（同一译名）。**同名两键、仅差大小写与单复数**，属本片登记的撞形风险最高项；建议写库时并入 `lyapunov exponent`，本片概念行随并（见第 8 节第 1 项）。
4. **per accidens 汉译变体**：汉语有“偶性”与“依偶性”两形（哲学中国网《论存在者与本质》译文，原载《世界哲学》2007 年第 1 期；中国社会科学网尹智鹤《亚里士多德偶性概念及司各脱的解释》2026-07-31）。本片取“偶性（per accidens）”，括注拉丁原形以避与 `accidents`（偶性）混形。
5. **human person 汉译变体**：汉语有“人（人格意义上的人）”（张春美《人类胚胎的道德地位》，《伦理学研究》2007 年第 5 期）、“位格人”（许志伟；赖品超《位格与理性》）、“人格个体”（李瑞全《生命神圣、敬畏生命与尊重生命》，《科学与社会》2017 年第 4 期）三形。本片取第一形并括注，属多译择一，未标审定。
6. **divine power 汉译变体**：汉语“神圣能力”“神的权能”“上帝的权能”并行（苏宇《权力概念的变迁与反思》，《北大法律评论》第 19 卷第 1 辑，述 potentia 系；蔡少琪《加尔文和“绝对能力”的传统定义》，《建道学刊》第 15 期，述 potentia absoluta／ordinata）。本片取“神圣能力”，未标审定；若主代理统一到“神的权能”需回改并留痕。
7. **round square**：库内无键；汉语通行“圆的方”（孙婧一《迈农对象理论在当代的新进展》，《哲学动态》2013 年第 10 期；宋荣与高新民《不可回避的非存在问题》，《科学技术哲学研究》2009 年第 5 期）。与 `vagueness`／`paradox` 相邻但不并键。

## 7 本轮订正（相对中断前的落盘状态）

1. **已在册键的变形被登为 registered（8 条）**：`contingent beings`、`causal power`、`bodily sensations`、`computable functions`、`speaker meaning`、`ontological category`、`mental disorders`、`functional roles` 均为库内已收键的复数／撇号／单数变体，原落盘判 registered 会与 TBX 撞键；已改 `merge_request`（表见第 2 节）并同步 `translation` 为主形译名。
2. **学派／人物群称被登为 person_line（5 条）**：`logical empiricists`、`Ancient philosophers`、`ancient Greeks`、`identity theorist`、`computer scientists` 均非人名（b6 sq3 对同类键 `subjective bayesians` 已判 C_deferred），已改 `deferred` 并在 basis 注明“不入人名表”。person_line 由 7 降至 2（仅两条真实人名）。
3. **非书名被登为 work_line（2 条）**：`summa`（原文 Ockham’s *Summa Logicae*，键缺限定词）改 `reject_trunc`；`Women’s Rights`（原文 catharine-macaulay:57 为小写普通名词短语 women’s rights，非书名）改 `reject_fragment`。work_line 由 4 降至 2。
4. **type／freq 与队列不符（19 条）**：原落盘把 italic／quoted 键记作 `phrase`。已全部按 `queue-3.tsv` 回填（italic 14、quoted 4，另 `cassirer world around` freq 99→100）。
5. **basis 缺首见行号（约 140 条）**：原落盘多为“首见 <slug>；”无行号。已逐条按 `en/c/<slug>*.md` 实测首行补全（`<slug>:行号`）；三条并合键（`others like`／`Now let`／`sex gender`）原文实为逗号分隔的相邻词（chinese-epistemology:29、causation-backwards:286、civil-rights:71），已在 basis 记明为键形异常。
6. **`categories round square` 缺凭据类型、`chinese-epistemology pure` 缺首见**：已补（categories:81；chinese-epistemology:111）。

## 8 未决／留给主代理

1. **`Lyapunov exponents` 与库内 `lyapunov exponent` 同译名**：本片按“复数形另登”处理，但两键译名完全相同（李雅普诺夫指数），写库后将出现同名两行。建议并键，本片 concepts 行随之删除；若保留，请指定区分字段。
2. **`social goods` 判 registered（社会善品）**：本键在 en/c 仅 7 处命中，5 处为 `primary social goods`（在册＝基本善）子串，余 2 处为泛称（capitalism:91、chinese-mind:97）；汉语“社会善品”见常春雨《基本善品还是能力？》（《国外理论动态》2014 年第 12 期）回译语境，但该文主形为“基本善品”。术语地位偏弱，建议主代理复核是否降为 deferred。
3. **`greatest happiness` 判 registered（最大幸福）**：原文仅 consequentialism:13 一处，且作 “the greatest happiness for the greatest number” 的截取形；汉语通行“最大幸福原则”（吴文和硕士论文，政治大学 2016；龚群《对以边沁、密尔为代表的功利主义的分析批判》，《伦理学研究》2003 年第 4 期作“最大幸福原理”）。若按截断形从严，应改 reject_trunc 并只留 `principle of utility` 一族。
4. **`logical notions` 判 registered（逻辑概念）**：Tarski 原文题名 What Are Logical Notions?，汉语译本（哲学中国网，译者未署名）作“逻辑概念”；库内另有 `logical constants`＝逻辑常项。两键相邻但不同指（notion 为概念全域、constant 为符号类），本片未并键，D1 依据为译本定形。
5. **`Zermelo-Fraenkel set theory` 与 `ZFC` 双登**：见第 6 节第 1 项。若并键，本片 registered 由 24 降至 23、概念行同步。
6. **`evil demon` 与库内 `evil genius`**：库内 `evil genius` source 明记“与 demon 恶魔按原文分列”，本片按笛卡尔 malin génie 同指另登 `evil demon`＝恶魔（恶灵）。若主代理维持分列，本行保留；若认同指，应改 merge_request 并入 evil genius。
7. **carnap 的 cap**：carnap 在 sq1 已登 4 条、sq2 再登 2 条（合计 6，已超 cap=4）；本片 carnap 6 行全为非 registered（5 reject_fragment／1 reject_fragment），未新增。此与 BRIEF §2.2 的“名额归最早落片”不符（sq2 已超限），请主代理复核 b7 的 cap 计法。
8. **`social goods`／`basic income` 的 cap 分配**：capitalism 本片登 2 条（minimal state、basic income），未触顶；同件 sq1／sq2 已各登 1 条，合计 4，恰满。

## 9 自检

- `adjudication-sq3.tsv`：8 列 × 201 行（含表头）；slug＋key 与 `queue-3.tsv` 逐一相等（200/200，无缺无多无重）；每行 exit 均在词表内；每行 basis 均含“首见 <位置>”与“凭据类型”。
- `concepts-sq3.tsv`：6 列 × 25 行（含表头）；24 行与 registered 一一对应；definition 均 12–80 字、属＋种差、不以“指／即／又称”开头、不含本键译名核心词；subjectField 全部命中受控 36 值；relatedConcept 目标键全部实存于 `terms.tbx` 且字形一致；≤5 项。
- `persons-sq3.tsv`：6 列 × 3 行（含表头）。
- `counts-sq3.tsv`：8 列 × 88 行（含表头）；queue 合计 200＝adjudicated 合计 200；new_registered 合计 24＝registered 数；deferred／missing_concept 全 0；87 件全覆盖。
- 编码：四个 TSV 与本文均 UTF-8 无 BOM、LF、无 CR、无直角引号（引号一律弯引号）。
