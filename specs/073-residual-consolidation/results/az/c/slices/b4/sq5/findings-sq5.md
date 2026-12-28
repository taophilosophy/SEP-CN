# sq5 片裁定回执（073-I-c 第二轮回扫 b4）

- 片名：sq5；输入 `state/ic-b4/slugs-5.txt` 18 件、`state/ic-b4/queue-5.tsv` 366 行。
- 输出：`state/ic-b4/sq5/`（`adjudication-sq5.tsv`、`concepts-sq5.tsv`、`persons-sq5.tsv`、`counts-sq5.tsv`、本文件）。
- 声明：未写 `baseline/`／`zh/`／`en/`／`html/`／`tasks/`／`journal/`／`specs/`／`state/ic-b3/`；未调用 `sep termbase` 写命令；未跑 cargo／rustc；未提交；未再扇出子代理。

## 1 计数

| 项 | 数 |
| ---- | ---- |
| 件 | 18 |
| 队列行（`queue-5.tsv`） | 366 |
| 裁定行（TSV 全覆盖） | 366 |
| `counts.adjudicated`（实质裁定：registered＋verify＋person_line＋work_line） | 56 |
| `counts.deferred`（留池：deferred＋reject_fragment＋reject_trunc＋merge_request） | 310 |
| registered（新入册） | 53（每件 ≤4，cap=4 未破） |
| 概念行 | 53（D1 30、D2 23） |
| person_line | 3（Van Gulick、Galen Strawson、Diogenes Laertius，均 persons.tbx 已收） |
| work_line | 0 |
| verify | 0 |
| merge_request | 18 |
| 达 cap=4 的件 | 11 |

闭合：每件 `adjudicated + deferred + missing_concept = queue`，`missing_concept` 全 0。

`status`：11 件记“部分”（registered 达 cap=4 且仍有术语性合格项留池待裁），7 件记“完成”（队列裁尽或余项全属泛称／截断／同指）。

## 2 待回源（exit=verify）

本片无 `verify` 行（本轮无新登记键以 verify 出口）。以下三条虽按 A_direct／B_check 入册，但依据链仍短，建议主代理写库时复核：

1. `category-mistakes | complex sentences`（复合句）：GB/T 15834─2011 的术语是“复句”，逻辑学教材作“复合命题／复合句”；本片取“复合句”以与汉语语法学“复句”分流，须主代理确认分流口径。
2. `consciousness-intentionality | relationalism`（关系论）：汉语文献并行“关系论”与“关系主义”；检索 2026-12-29 未见审定配对，须复核。
3. `consciousness-neuroscience | no-report paradigms`（无报告范式）与 `response criterion`（反应标准）：均为本片按字面定形，汉语文献定译稀少。

## 3 并键申请（交主代理执行，本片不自行并键）

1. `causation-counterfactual | equations framework` → 库内 `structural equations framework`（结构方程框架），仅简称差异。
2. `causation-counterfactual | counterfactual approach` → 与库内反事实分析族（`counterfactual dependence` 等）重叠，分工待定。
3. `causation-counterfactual | probabilistic causation` → 库内 `probabilistic causality`（概率因果性），同族异名。
4. `chimeras | paradigmatic persons` → 本片已入册 `paradigmatic person`（单数），复数形同指。
5. `chimeras | unequal consideration model` → b3 已登记 `unequal consideration`（不等考量），模型全形同族。
6. `consciousness-higher | higher-order representations` → 库内 `higher-order representation`（单数）。
7. `consciousness-higher | purely recognitional concepts` → 库内 `recognitional concepts`（识别性概念），purely 为修饰语。
8. `consciousness-neuroscience | neural representations` → 本片已入册 `neural representation`；但两者最终都建议并入库内同族，须一并处置。
9. `consciousness-neuroscience | visual areas` → 本片未入册 `visual area`（留池），复数形与库内 `visual system`／`visual perception` 分工待定。
10. `consciousness-neuroscience | workspace theory` → 库内 `global workspace theory`（全局工作空间理论），简写形。
11. `consciousness-representational | sensory qualities themselves` → 库内（b3）`sensory quality`（感觉性质），强调式同键。
12. `consciousness-temporal | extensional approach` → 库内 `extensional model`（延展模型）＋本片 `extensional view`（延展观），三键分工待定。
13. `consciousness-temporal | retentional approaches` → 本片 `retentional approach`（单数）；两形须择一。
14. `consciousness-unity | two-streams model` → 库内（b3）`two-stream model`（双流模型），仅复数形差异。
15. `contractualism | scanlon’s contractualism` → 本片 `scanlonian contractualism`（斯坎伦式契约论），同指。
16. `corruption | institutional process` → b3 已登记 `institutional role`；`institutional process(es)` 与制度性角色分工待定。
17. `corruption | integrity system` → 本片 `integrity systems`（廉政体系）已入册，单数形同指。
18. `corruption | institutional actor` → 本片未入册（deferred），`institutional actors` 与 b3 `institutional role` 分工待定。

## 4 疑似撞形（只标“疑似”，不自行并键）

1. `category-mistakes | literal meaning`（字面意义）：库内 `ẓāhir`（ظاهر）亦作“字面意义”，属跨域同形（伊斯兰哲学 vs 语言哲学），入册须在 073-D 复核分组，正文落地按语境锁定。
2. `consciousness-temporal | diachronic unity`：与库内既有 `diachronic unity`（历时统一性，2026-12-10）完全同形；本键 b3 同件曾以 quoted 记 deferred，本轮不重判，只留池计数。
3. `consciousness-higher | mental-state consciousness`（心理状态意识）与本片 `higher-order theory`（高阶理论）在“状态意识／意识状态”的中文措辞上易混，写库时概念行须锁定“心理状态本身的意识性”。
4. `consciousness-neuroscience | response criterion`（反应标准）与统计学术语“显著性水平／判定标准”同域相邻，须避免与“标准”泛称互串。
5. `corruption | corrupt character`（腐败品格）：与库内 `moral character`（道德品格）、“personal corruption（个人腐败）”三者易混，概念行已限定为“被侵蚀而可追责的品格状态”。

## 5 类型纠偏（候选池 type 误标）

本片候选池 `type=person` 共 27 行，按实际所指分流：registered 2、person_line 3、deferred 8、reject_fragment 6、reject_trunc 8。误标 person 而按术语入册者 2 行（temporal asymmetry、forfeiture view），其余按截断／泛称／机构名留池，逐行如下：

| 件 | 键 | 译法 | 实际所指 |
| ---- | ---- | ---- | ---- |
| causation-counterfactual | temporal asymmetry | 时间不对称性 | 因果方向的时间不对称（已入册） |
| chimeras | dignity argument | 尊严论证 | 截断，已留池（Human Dignity Argument 截断） |
| chimeras | instrumentalist views | 工具主义诸观点 | 立场泛称，已留池 |
| chimeras | unequal interests | — | 词干，已留池 |
| consciousness-neuroscience | signal detection | 信号检测 | 截断，已留池（库内 signal detection theory） |
| consciousness-neuroscience | processing theory | — | 截断，已留池 |
| consciousness-neuroscience | single neuron | — | 泛称，已留池 |
| consciousness-neuroscience | figure legend | 图注 | 图例文字，已留池 |
| chimeras | moral baseline | — | 说明成分，已留池 |
| chimeras | patent office | 专利局 | 机构名，已留池 |
| chimeras | personhood argument | — | 截断，已留池 |
| consciousness-temporal | block model | — | 截断，已留池 |
| consciousness-temporal | spotlight model | — | 截断，已留池 |
| contractualism | following parfit | — | 介词短语，已留池 |
| contractualism | forfeiture view | 丧失观 | 斯坎伦论证的对照项（已入册） |


反向误标（type 为 phrase／italic 而实为人名）：无。`consciousness-higher | van gulick` 确为人名（候选标 person 正确），裁 person_line。

## 6 低 freq 特批

无。本片全部入册键均在 `freq≥5 或 files≥2` 阈值内；`category-theory` 与 `consciousness-higher`、`consciousness-intentionality`、`consciousness-temporal` 的 `files≥2` 键多为文献姓氏连写或跨件同现，未据此特批。

## 7 未决

1. `category-theory` 的 28 行文献作者连写（Blass–Ščedrov 至 Rodabaugh–Klement）与 `van der`／`der hoeven` 片段全部按 `reject_fragment`／`reject_trunc` 处置：这些“跨件 files≥2”实为同一文献括注重现，而非术语复用。是否应在抽取层滤掉文献括注，交主代理裁定。
2. `causation-counterfactual` 本轮 registered 仅 1（temporal asymmetry），其余合格项（perfect match、small miracle、symmetric overdetermination）因定形未定留池；该件 `queue=24` 已穷尽，下一轮须同族定形后一次裁尽，避免混形。
3. `consequence-medieval`、`concept-emotion-india`、`consciousness-representational` 三件 registered=0：`consequence-medieval` 余 4 行全属泛称／截断，`concept-emotion-india` 仅 1 行且为泛称，`consciousness-representational` 仅 1 行且与 b3 已登记键同指（并键申请第 11 条）。
4. `consciousness-intentionality` 的 `adam pautz`、`alex byrne` 两名为真实人名（persons.tbx 无键），本片按 `deferred` 留池未立人物行：是否补入 persons 交主代理（须先核生卒与籍属）。
5. `category-mistakes | kleene treatment`：其定形依赖 b3 已记 verify 的 `strong kleene`／`weak kleene`（克林／克莱尼两形未定），本轮不重判，留池。
6. `cell-biology | light microscopy`：与已登记 `electron microscopy`（电子显微术）对称，但避免与 `light microscope` 同族重复，留池；下一轮须一并定“显微术／显微镜”的成词规则。
7. `chimeras | yuck factor`：Kass 用语，汉语无定译（“厌恶因素”“恶心因素”“呃逆因素”并存），须主代理联网定形。
8. `consciousness-neuroscience | no-report paradigms`：本片以“无报告范式”入册，若主代理按 `rules/03` “无习惯译法保留英文”，须改登记形。

## 8 收工自检

1. 闭合：18 件逐件 `adjudicated + deferred + missing_concept = queue` 全部成立（`missing_concept` 全 0），366 = 56 + 310 + 0。
2. `concepts` 行数 53 == `new_registered` 53；`D_grade` 全为 D1／D2（D1 30、D2 23）。
3. `subjectField` 全部取自 `state/ic-b3/subject-fields.txt` 的 36 个受控值，自由文本 0。
4. `grade` 只取 `A_direct|B_check|C_deferred|I_person|W_work`；`exit` 只取 `registered|verify|deferred|person_line|work_line|reject_fragment|reject_trunc|merge_request`；`merge_request` 行一律 `C_deferred`。
5. `relatedConcept` 全部目标键已在 `baseline/termbase/terms.tbx` 键集中核到，无自指、无本轮新键作目标。
6. `azc_slice_validate.py --slices state/ic-b4 sq5` 结果：V1／V3–V9 全绿；仅余 18 条“V2 exit 非法 merge_request”，源自该校验脚本词表未含 BRIEF-b4 §3 的 `merge_request`（b3 sq4 同一问题已在 findings-sq4.md 第 10 行登记），属脚本滞后而非本片瑕疵。
7. `counts-sq5.tsv` 按 BRIEF-b4 §3 采用 8 列布局（`slug`／`queue`／`adjudicated`／`new_registered`／`deferred`／`missing_concept`／`status`／`evidence`）；`candidates`／`source_words`／`from_supplement` 三项因 BRIEF-b4 未列该列，已并入 `evidence` 文本，避免采用 b3 的 12 列口径。
6. 自报：本片 18 件、入册 53 条、deferred 310 条、待回源 0 条；未写库、未提交。
