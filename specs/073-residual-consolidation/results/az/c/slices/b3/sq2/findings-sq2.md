# sq2 只读裁定切片小结（073-I-c 恢复批 b3）

- 切片：sq2（b3 五片之二）；目录 `state/ic-b3/sq2/`；日期 2026-12-29。
- 件数：**27 件**（`state/ic-b3/slugs-2.txt` 全文，无遗漏）。
- 队列行：**300 行**（`state/ic-b3/queue-2.tsv` 全文，逐行落裁定）。
- 裁定行：**300 行**（`adjudication-sq2.tsv`，每队列键恰一行，无重复、无越队列新增）。
- 出口分布：registered 68｜deferred 185｜reject_fragment 26｜person_line 15｜work_line 6。
- 档位分布：A_direct 57｜B_check 11｜C_deferred 211｜I_person 15｜W_work 6。
- 概念行：**68 行**，与 registered 严格一一对应（validator `V4 概念 68 == 入册 68`）。
- 人数／作品：person_line 15 行（12 行 persons.tbx 已存在、3 行待核）＋work_line 6 行。
- 自检：`python specs/073-residual-consolidation/bin/azc_slice_validate.py --slices state/ic-b3 sq2` → **TOTAL problems = 0**。
- 声明：**未写库、未提交、未跑 `sep termbase audit`、未调子代理、未写 baseline/zh/en/html/tasks/journal/specs**。

## 1 逐件状态（counts 列口径）

`adjudicated` 列＝该件非 deferred 判定数（含 registered／person_line／work_line／reject_fragment），`deferred` 列＝显式 triage=deferred 行数；两列之和＋`missing_concept` 恒等于 `queue`（27/27 闭合）。

`status=完成` 5 件（该件候选池中合格项已全部过队）：change（4/4）、computability（5/5）、conceptual-art（6/6）、condillac（11/11）、crescas（10/10）。

`status=部分` 22 件：其队列（每件 freq 前 12）已 100% 裁定，但候选池中仍有合格项未入队（择要：chaos 余 324、consciousness-temporal 余 106、color 余 60、computational-complexity 余 59、causation-law 余 41；详见 `counts-sq2.tsv` 的 `evidence`）。按 BRIEF §3“队列行全裁”口径本片已交足，但按候选池口径仍属部分，交由主代理决定是否再开切片。

## 2 待回源（exit=verify 未使用，但下列项需主代理回源复核）

1. `argue priori`（clarke，quoted，freq 7）：源文实为 `argument a priori`（clarke:105、107），候选键被提取器截成 `argument priori`。本片按 `W_work／先验论证／work_line` 处置；**键形请主代理回源后定形**（建议登记键 `argument a priori`）。
2. `samuel clarke`（clarke，person，freq 7）：与 persons.tbx 既有 `Clarke, Samuel / Samuel Clarke` 同人；本片按 person_line 出，转录时须并键而非新建。
3. `gregory brown`（clarke）：persons.tbx 无键；2026-12-29 联网得其公开简历（Gregory S. Brown，1968 年生，UNLV／Voltaire Foundation，2023 年编 *The Leibniz-Caroline-Clarke Correspondence*），**译名“格雷戈里·布朗”与生卒属推定，须主代理复核后再落库**。
4. `rahel jaeggi`（critical-theory）：persons.tbx 无键；译名取《国外理论动态》2019（9）中译“拉埃尔·耶吉”，生年 1967（LC 权威档 1967-07-19 伯尔尼），**国籍“德国”系任教地，实际生于瑞士，须复核**。
5. `erich fromm`（critical-theory）：persons.tbx 无键；汉译“弗洛姆”（异形“艾里希·弗洛姆”），生卒 1900–1980（LC 权威档）；**籍属“德国／美国”须主代理按体例择一**。
6. `crescas` 件 `rabbi josef`（person，freq 6）：所指不明（或 Josef Albo，或 Josef Ibn Shem Tov，persons.tbx 另有 `Josef Ibn Shem Tov` 与 `Josef Ibn Haviva`），**本片留池未定，须回源核所指人物**。
7. `crescas` 件 `apostate abner`（phrase，freq 5）：实为 `Abner of Burgos`（persons.tbx 已收录“布尔戈斯的阿布内尔”），本片已改按 `I_person／person_line` 出（persons-sq2.tsv 内列明）；`rabbi nissim`（freq 8）所指未定，仍留池。
8. 词数：`c.tsv` 台账 `source_words` 与现 `en/` main 实计普遍相差 +25（computational-complexity −152、content-causal −7、connectives-logic +110、continuity +70、chaos +32 例外），本片 `counts` 取台账值并在 evidence 记差；**是否改取现值请主代理统一裁定**（全片 27 件同口径取台账）。

## 3 类型纠偏（候选池 type 误标，本片已按术语处理）

| slug | key | 池内 type | 实际 | 处置 |
| --- | --- | --- | --- | --- |
| capability-approach | human development | person | 术语 | registered／人类发展 |
| chinese-translate-interpret | classical chinese | person | 术语 | registered／古汉语 |
| clinical-research | nuremberg code | person | 规范性文件 | work_line／《纽伦堡法典》 |
| collingwood | philosophical method | person | 术语 | registered／哲学方法 |
| color | realist primitivism | person | 术语 | registered／实在论原始主义 |
| color | naive realist | person | 术语（指人） | registered／朴素实在论者 |
| communitarianism | east asian | person | 地名 | deferred |
| conceptual-art | brillo boxes | person | 作品名 | work_line／《布里洛盒子》 |
| critical-theory | social research | person | 机构名 | work_line／社会研究所 |
| confucianism-modern | modern confucianism | person | 术语 | registered／现代儒学 |
| computational-complexity | invariance thesis | person | 术语 | registered／不变性论题 |
| causation-law | legal realists | person | 学派成员泛称 | deferred |
| causation-regularity | david lewis | person | 人名（池内标 person 无误） | person_line |

## 4 疑似撞形（只标“疑似”，本片不并键）

1. `relationalism`（color，ism，freq 7） vs 已登记 `relationalism (RQM) / Relationalism`（关系主义）、`relationalism(space and time) / Relationism`（关系论）、`color relationalism`（颜色关系主义）：三义并存，裸 -ism 键无法定域，**留池待 D3**。
2. `irrealism`（color，ism，freq 6） vs 已登记 `irrealism / non-realism`（非实在论）与 `color irrealism`（颜色非实在论）：同上。
3. `empty space`（change，freq 5） vs 已登记 `void`（虚空，crescas 语境）：义域不同（地学／物理学 vs 卡巴拉），**疑似撞形，未并键**。
4. `technology artifacts` 族：本片登 `technical artifacts`（技术人工物，computer-science:72）而其源文为“*technical artifacts*”；库内另有 `technological artifacts`＝技术人工物（键形不同）。二者中文同形，**属同形异键，请主代理裁定是否并键或加括注分行**。
5. `minimally sufficient`（本片登）与 `minimally necessary`（本片留池）：同族对照键，非同义重复，**不并键**；但 `minimally necessary` 若下批登记须与本条成对。
6. `personal corruption` / `corrupt action` / `institutional role` / `noble cause corruption`：米勒四键构成层级（制度性腐败为上位），与本片 `institutional corruption`（前批已登记）构成同一概念族；`corruption` 裸词未登记（本片未入册），**请主代理核是否应立上位键**。

## 5 并键申请（交由主代理执行，本片未写库）

1. `human development`（本片登）与库内 `capability approach`（可行能力进路）：非同义，**不申请并键**；仅记关系。
2. `affective connection`（本片登／感通）与库内 `gantong`（感通）：**同一概念、不同键形（英译 vs 汉语拼音）**，申请并键（或以 `gantong` 为主形、`affective connection` 作别名），本片两键并存待裁。
3. `colour sensations`（本片登／颜色感觉）与未来 `color sensations` 美式变体：键形差 -our/-or，**申请折叠**（fold2 已覆盖，登记时勿另立）。
4. `critical practices`（留池） vs 库内 `critical theory`／`critical theorists`：非同义，不并键。
5. `voting rights`（本片登）与库内 `social rights`（社会权利）：并列为公民身份三维权利，**不并键**。

## 6 低 freq 特批与阈值说明

- 全部入册键 freq 均 ≥ 6（`voting rights` 9、`colour sensations` 5 属例外：后者 freq 5 恰达阈值，且跨补充页未达 2 件，按 BRIEF §3 阈值 `freq≥5` 通过）。
- `conceptual-art`（6 行队列）与 `change`／`computability`（4–5 行队列）无合格新词者，按“已穷尽”记完成，未凑数。
- 达 cap=4 的件计 9 件（capability-approach、category-theory、causation-law、causation-regularity、chaos、citizenship、color、computer-science、corruption）；其余 18 件未达 cap，因队列本身不足（如 conceptual-art、computability）或可按条入册者不足，**均未凑数**。

## 7 未决

1. `computational-complexity`：队列前 5 行（`class smaller`／`class smaller nbsp`／`colspan class`／`colspan class smaller`／`smaller nbsp`）系 HTML 表格标记残渣，本片一律 `reject_fragment`；该件另有 8 行同族残渣（`table class`、`cellpad-med-dense wide` 等）未入队，**建议主代理在 harvest 侧修表标记清洗**。
2. `consciousness-temporal`：`re`（italic，freq 11）、`figure`、`principles`、`long horizontal`、`arrow pointing` 均图注／残片；`good deal`、`neural processes` 属泛称。该件合格项余 106，**若再开切片须先修图注剥离**。
3. `category-theory`：队列中 6 行为引文作者串（`eilenberg mac lane`、`mac lane moerdijk`、`makkai reyes`、`lane moerdijk` 等），属提取器把“作者对”当候选；**建议记入 harvest 缺陷账**。
4. `content-causal`：`means dog`、`mean dog`、`dogs cause`、`foxes cause`、`satisfied since`、`thereby break` 均思想实验句子残片；同族未入队者尚有 `best test`／`dependency theory` 以外的项。
5. `corruption`：`ceva ferretti`（作者串）、`cause corruption`（截断）为残片；`institutional purposes`（freq 11）与 `role occupants`（freq 13）本片达 cap 未入册，**留待下批**。
6. `computability` 件 4 个候选（`strictly contained`、`functions computable`、`input eventually`、`input eventually halts`）均为截断／谓词短语，本片全判 deferred，**该件按“无合格项”记完成**，但若主代理认为“横跨 2 件”条件可放宽，则须重裁。
7. `citizenship` 件 `political participation`（freq 6）：与并片 sq5 已登 `political participation`（政治参与，civil-disobedience）**同键**，本片按 deferred 避重；`confucian values`（freq 5）与 `descriptive complexity`（freq 10）同理（与队列口径外的键相冲），已从本片撤出，**不入册、不出现在 concepts**。

## 8 凭证清单（B_check 11 条）

| key | 译法 | 来源（检索日期 2026-12-29） |
| --- | --- | --- |
| well-being freedom | 福祉自由 | 秦子忠〈以可行能力看待不正义〉（“良态自由”）；葛四友译森〈能力与福利〉（“福利自由”）；本库 well-being＝福祉 |
| higher-dimensional categories | 高阶范畴 | 中文维基“高阶范畴”条；返朴〈等价、不变性与高阶范畴〉；simpopedia“高阶范畴论”（亦见“高维范畴”） |
| harm-within-the-risk test | 风险范围内的损害检验 | 《侵权法重述（第三次）》风险标准中译“风险范围内的损害”；克默雷尔《私法中的因果关系问题》徐建刚译“在其风险之内” |
| net risks | 净风险 | 《涉及人的健康相关研究国际伦理准则》（CIOMS 2016 中文本）“净风险测试”；陆麒〈医学研究的风险与获益评估〉“净风险评估法” |
| technical artifacts | 技术人工物 | 潘恩荣〈技术哲学的两种经验转向及其问题〉（《哲学研究》2012 年第 1 期）引 Kroes |
| invariance thesis | 不变性论题 | 本库 -thesis 族（Church-Turing thesis＝丘奇—图灵论题）类推；未找到独立中译，**属类推择一，已在行内说明** |
| dynamism | 动态论 | SEP《Time》§8 “The Dynamic and the Static Theory”（Dynamic Theory 中译“动态论”） |
| unaided veridical perception | 无辅助的真实知觉 | 北师大价值与文化研究中心 2019 年工作简报（veridical perception 作“真实知觉”） |
| creative subject | 创造主体 | 浙大哲学学院 2025-10-10 讲座报道（“创造性主体”）；学界亦作“创造主体” |
| noble cause corruption | 正当目的腐败 | 徐婧硕士论文（西南政法大学，2015）“正当目的引发的腐败”“崇高目标的腐败”；CUP 文章“崇高志向的腐败” |
| minimally sufficient | 极小充分条件 | 费多益〈倾向：因果观念重建〉（《中国社会科学》2023 年第 9 期）“最低充分条件”；冉奎／万小龙 INUS 诸文 |

## 9 与并片的一致性

- 并片 sq5 已登 `political participation`（政治参与）；本片 `citizenship` 同键已剔除，未重复入册。
- 并片 sq1 已登 `democratic citizenship`／`differentiated citizenship`／`social rights`（citizenship）；本片续登 `legal status`／`political agency`／`political culture`／`voting rights`，四键与 sq1 三键互补不重叠。
- 并片 sq2（b2）已登 `color experience`（留池）、`color primitives` 族；本片 `color experience` 判 deferred，未重复。
