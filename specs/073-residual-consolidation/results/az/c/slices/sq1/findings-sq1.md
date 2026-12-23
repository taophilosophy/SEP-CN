# I-c 片 1（sq1）裁定发现与未决项

- 日期：2026-12-10　owner：sq1　契约：`slices/BRIEF.md`
- 输入：`slices/slice-1.tsv`（6 件）、`slices/slice-1-candidates.tsv`（每件按 freq 降序前 40 行，共 240 行）
- 口径：本片只裁定摘表内的 40 行／件；切片清单 `queue` 列（全池队列）为未入本片的余量，逐件计入 `counts-sq1.tsv` 的 `deferred`。cap=10，六件均未触顶，未凑数。

## 1 待回源

| slug | key | 原因 | 出口 |
| --- | --- | --- | --- |
| consciousness-temporal | apparent motion | 心理学通行译形「似动现象」已被在册 `phi phenomenon`（phi phenomenon→似动现象）占用；正文所述现象疑与 phi phenomenon 同指，属**疑似撞形**而非译法存疑。按 BRIEF §3.5 只标疑似、不自行并键，交 D 组复核后再定是否并键或分语境立键 | verify |

## 2 类型纠偏（键形／类型与正文术语不符，建议主代理复审）

| slug | 候选键 | 正文实际术语 | 处置 |
| --- | --- | --- | --- |
| chaos | random matrices | 正文恒作 *random matrix theory* / *random matrix model*（chaos.quantum-chaos） | 键为截断片段，本片不登记；建议改键 `random matrix theory`（随机矩阵理论） |
| consciousness-temporal | simultaneous awareness | 正文恒作 *Principle of Simultaneous Awareness*（PSA） | 本片不登记；建议改键 `principle of simultaneous awareness`（同时觉知原则） |
| consciousness-temporal | extended phenomena | 正文恒作 *temporally extended phenomena* | 本片不登记；建议并入在册 `temporal extension`（时间延展）之表述族 |
| carnap | logically true | 名词形 *logical truth*（逻辑真） | 谓词形不入册；若后续登记应取名词形 |
| carnap | observational terms | 正文多为副词性搭配（*in observational terms*），名词形为 *observation terms* | 本片登记 `observation terms`（观察词项），该形容词形按变体并入 |
| compatibilism | classical incompatibilist | 全篇无独立名词用法，仅见于 *Classical Incompatibilist Argument* 内部 | 驳为片段（reject_fragment）；不因在册有「古典相容论者」而对称补立 |
| compatibilism | john martin | 实为 *John Martin Fischer* 之人名截断，persons.tbx 已收 | 不另立人名行 |

## 3 并键申请（交主代理执行，本片未并任何键）

1. `carnap / phenomenalist constitution system` → 疑与在册 `constitution system`（构造系统）＋`phenomenalist constitution`（现象主义构造）同指，复合形不另立；建议并入 `constitution system`，`formerId` 留痕。
2. `chance-randomness / large numbers` → 在册 `property of large numbers`（大数性质）为本形，片段并入该键。
3. `common-knowledge / backwards induction solution`、`carnap / constitution systems`、`chaos / lyapunov exponents` 等 30 余行单复数／属格变体：已在 `adjudication-sq1.tsv` 逐行标 `deferred`，折叠同键，按白名单别名处置即可，不必并键。

## 4 疑似撞形（只标疑似，不并键）

- `consciousness-temporal / apparent motion`（表观运动）↔ 在册 `phi phenomenon`（似动现象）。
- `carnap / theoretical language`（理论语言）与在册 `observation language`（观察语言）为对举概念，非撞形，已在概念行以「关联」表达，勿误并。

## 5 低 freq 特批

- 无。本片入册 25 条 freq 均 ≥5（最低为 `pure coordination` 8、`temporal structure` 7、`common prior` 6、`best response` 6、`payoff structure` 7）。

## 6 未决

- 无阻塞项。人名侧：本轮候选涉及人名 4 条（David Lewis、Richard von Mises、John Martin Fischer 片段、"von Mises’"属格残片），**全部已在 `persons.tbx`**，故 `persons-sq1.tsv` 只留表头，新增 0；未做 GND／Wikidata 批量。
- 书名 3 条（Tractatus、《多元宇宙》、《科学思想》）按 `W_work` 走 `work_line`，本片不产出工作行文件，列此备查。

## 7 收工自检

1. 逐件闭合（`adjudicated + deferred + missing_concept = queue`）
   - carnap：40 + 1045 + 0 = 1085 ✓
   - chaos：40 + 326 + 0 = 366 ✓
   - chance-randomness：40 + 247 + 0 = 287 ✓
   - compatibilism：40 + 124 + 0 = 164 ✓
   - consciousness-temporal：40 + 96 + 0 = 136 ✓
   - common-knowledge：40 + 92 + 0 = 132 ✓
   - 四态（registered／pool_unjudged／pool_rejected／new）求和＝`candidates` 未在本片复算（三源对账为上游产物，`slice-1.tsv` 未给分项），故不给等式。
2. `concepts-sq1.tsv` 25 行 = `new_registered` 25 行；`D_grade` 为 D1 24 行、D2 1 行（objective duration），无 D3。
3. `subjectField` 25 行逐条比对 `tools/data/subject-fields.json` 的 `flat` 键，全部命中，自由文本 0。
4. `grade` 取值：A_direct 13、B_check 12、C_deferred 210、I_person 2、W_work 3（后二类只走 `person_line`／`work_line`，不入册）。`exit` 取值：registered 25、deferred 135、reject_fragment 74、person_line 2、work_line 3、verify 1，均在允许枚举内。
5. 自报：本片 6 件；入册 25 条；本片已裁未入册 215 条（carnap 37／chaos 37／chance-randomness 37／compatibilism 32／consciousness-temporal 37／common-knowledge 35，逐行见 `adjudication-sq1.tsv`）；`counts` 的 `deferred` 合计 1930 为全队列未入本片裁定之余量，两个数字勿混用；待回源 1 条（`apparent motion`）。
6. 声明：**未写库、未提交**（未动 `baseline/`、`zh/`、`en/`、`html/`、`tasks/`；未跑任何 `termbase set|add|merge|render|import|export`；未 `git add/commit/push`）。
