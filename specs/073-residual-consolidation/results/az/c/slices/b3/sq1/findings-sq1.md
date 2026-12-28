# 073-I-c 恢复批（b3）切片 sq1 裁定记录

- 日期：2026-12-29
- 切片：`state/ic-b3/slugs-1.txt`（25 件）
- 裁定表：`state/ic-b3/sq1/adjudication-sq1.tsv`（118 行）
- 概念表：`state/ic-b3/sq1/concepts-sq1.tsv`（46 行）
- 人名表：`state/ic-b3/sq1/persons-sq1.tsv`（9 行）
- 件台账：`state/ic-b3/sq1/counts-sq1.tsv`（25 行）
- 自校：`python -I specs/073-residual-consolidation/bin/azc_slice_validate.py --slices state/ic-b3 sq1` → `件 25｜裁定行 118｜入册 46｜概念 46｜问题 0`，`TOTAL problems = 0`

## 0 计数摘要

- 件数：25
- 裁定行：118（每件入册上限 ≤ 4；其中入册 46，其余为非入册出口）
- 入册（registered）：46（与概念行 46 一一对应）
- 概念行：46（D1 42、D2 4；D3／空壳 0）
- 出口分布：registered 46、verify 13、deferred 28、reject_fragment 24、work_line 6、person_line 1（合计 118）
- 档位分布：A_direct 32、B_check 16、C_deferred 64、I_person 1、W_work 5（合计 118）
- 件状态：完成 14、部分 11、待补 0
- `subjectField` 自由文本 0；`relatedConcept` 目标键全部在 `baseline/termbase/terms.tbx`（脚本校验 0 miss）

> 注：`counts` 的闭合口径沿用 b2——`adjudicated + deferred + missing_concept == queue`，其中 `queue` 为本片“合格未登记候选”的真实总数（非 `slice-1.tsv` 的四态 `new+pool_unjudged`），`deferred` 列写剩余未逐条落行的候选数。b2 各片（如 `chaos` queue 345、`common-knowledge` 112）即按此口径。故本片 `adjudicated` 列是“实际落行的裁定数”，`deferred` 列是“队列内剩余未落行候选数”。

## 1 待回源（exit=verify，13 条）

全部为“库内已有同指键、本片申请并键”的候选，按 BRIEF §3.5“缺一即并键申请交主代理执行”，本片不重复入册：

| slug | 候选键 | 库内已登记同指键 |
| --- | --- | --- |
| chinese-phil-medicine | daode jing | Daodejing / Tao Te Ching＝《道德经》 |
| chinese-phil-medicine | materia medica | bencao＝本草（materia medica） |
| chinese-social-political | superior people | junzi / superior man |
| chinese-social-political | mencius | Mencius / Mengzi＝《孟子》 |
| collins | emergent property | emergent properties＝涌现属性 |
| computation-physicalsystems | physical ctt | physical Church-Turing thesis＝物理丘奇-图灵论题 |
| confucian-gender | nujie | Nüjie＝《女诫》 |
| confucian-gender | lienu | Lienü Zhuan＝《列女传》 |
| confucian-gender | gender | xingbie＝性别（撞形，见 §4） |
| continuum-hypothesis | inner model | inner models＝内模型 |
| cyrenaics | pathe | pathê＝感受 |
| critical-phil-race | metissage | 与 b2 已判 verify 的 métissage 同指（变音符异写） |
| consciousness-higher | phenomenally conscious | phenomenal consciousness＝现象意识，仅形容词形（折叠同指） |

另：`carnap`/`observational terms` 的同指并键已在 b2 提出（b2 判 verify），本片未再落行，故不计入本片 13 条。

## 2 类型纠偏（候选表 type 误标）

1. `carnap`：`david lewis` 标 person 实为人名（本片未入册，另见 §6）；`synthetic distinction`、`basic system`、`similarity relation` 标 person 实为术语音段。
2. `chinese-phil-medicine`：`han dynasty`、`warring states`、`materia medica`、`outer chapters`、`pulling book`、`recipe masters` 标 person，实为时代名／书名／职业名。
3. `chinese-social-political`：`warring states`、`northern song`、`lord shang` 标 person，实为时代名与书名截断。
4. `computation-physicalsystems`：`physical ctt`、`modest physical`、`bold physical`、`mathematical ctt` 标 person，实为论题名（其中 modest/bold 已由 b2 以 ctt 全称登记）。
5. `cosmology`：`structure formation`、`dark energy` 标 person，实为物理过程名与物质名。
6. `creationism`：`genesis flood`、`scopes trial`、`supreme court` 标 person，实为书名、案件名与机构名。
7. `cudworth`：`intellectual system` 标 person，实为书名（b2 已判 work_line）。
8. `content-nonconceptual`：`autonomy thesis` 标 person，实为论题名（b2 已判 deferred）。
9. `collective-intentionality`：`taj mahal` 标 person 实为建筑名；`individual ownership`、`collective intentions` 标 person 实为术语短语。
10. `cyrenaics`：`pathe` 标 foreign（该标注正确，但变音符号在键形中丢失，见 §4）。

## 3 并键申请（交主代理执行，本片未并）

1. `daode jing` → `Daodejing / Tao Te Ching`（chinese-phil-medicine）
2. `materia medica` → `bencao`（chinese-phil-medicine）
3. `superior people` → `superior man`（chinese-social-political）
4. `mencius` → `Mencius / Mengzi`（chinese-social-political）
5. `emergent property` → `emergent properties`（collins）
6. `physical ctt` → `physical Church-Turing thesis`（computation-physicalsystems）
7. `nujie` → `Nüjie`（confucian-gender）
8. `lienu` → `Lienü Zhuan`（confucian-gender）
9. `inner model` → `inner models`（continuum-hypothesis）
10. `pathe` → `pathê`（cyrenaics）
11. `metissage` → `métissage`（critical-phil-race；同时收口 b2 待回源）
13. `phenomenally conscious` → `phenomenal consciousness`（consciousness-higher；形容词形折叠，沿用 b2 对 logically true 的处置先例）
14. `gender` → 不并键，仅提请撞形裁定（见 §4.1）

另：`observational terms` → `observation terms` 由 b2 提出（本片不重复落行）。

## 4 疑似撞形（只标疑似，不自行并键）

1. `confucian-gender` / `gender`：与库内 `xingbie`（性别）及 `gender identity`、`gender equality` 族同形域叠；原文用引号强调 gender 作为分析范畴，与 `xingbie`（自然差异）／`shehui xingbie`（社会性别）三元对举。按 BRIEF §3.5 交主代理裁定是否另立 `gender` 条，本片记 verify 不并键。
2. `content-nonconceptual` / `perceptual states` 与 `consciousness-higher` / `perceptual states`：跨件同形，同一英文键在两件中语义同指（泛称“知觉状态”）。本片对两件均记 deferred，并申请主代理做**跨件同形归一裁定**（是否需要单条 `perceptual state(s)` 或维持留池）。
3. `cosmology` / `dark matter`、`dark energy`：属物理学名词表既有条目（`_自动化` 与天文学名词均不属哲学语汇），与 `physical computation` 一类不同域；本片不入册，建议由主代理确认是否走“非本库范围”登记。
4. `collins` / `human liberty`：与 TBX `free will`、`liberty of indifference` 族邻近，原文特指柯林斯 1717 书名语境（A Philosophical Enquiry Concerning Human Liberty），非一般自由概念；本片 deferred，标记为疑似撞形供核。
5. `continuum-hypothesis` / `set forcing`：TBX 已有 `forcing`（力迫）为上位键，`set forcing` 为子类；本片以独立键登记，若主代理判定应并入 `forcing` 则降为 variant。

## 5 低 freq 特批（freq < 5 但 files ≥ 2，按 BRIEF §3.1 入队）

1. `church` / `slingshot argument`（freq 2、files 2）→ B_check，联网核证 2026-12-29
2. `church` / `translation argument`（freq 2、files 2）→ A_direct
3. `church` / `ramified type theory`（freq 3、files 3）→ B_check，联网核证 2026-12-29

仅此 3 条属特批；其余入册行均满足 `freq ≥ 5` 或本键同形已登记（不重复入册）。

## 6 未决与交主代理事项

1. **b2 重叠行的处理**：本片 13 条队列行在 b2 已判过（`observational terms`、`huang di neijing`、`analects`、`van gulick`、`conscious`、`priori`、`depend upon`、`hot theory`、`autonomy thesis`、`intelligent design theory`、`tisu`、`teim`、`intellectual system`）。本片对其中多数沿用 b2 结论并注明“不重复”，未重复入册；主代理并账时请按 b2 优先、本片行作重复标记剔除。
2. **`counts` 闭合口径**：本片按 b2 口径（`queue` = 合格未登记候选真实数）填列，`adjudicated` 为实际落行数、`deferred` 为剩余未落行数。主代理若统一改用 `slice-1.tsv` 的 `new+pool_unjudged` 口径，需整批重算（本片已给出每件 `queue` 真值于 `_qmap.txt`，但该文件为工作稿，可删）。
3. **`persons` 表**：`persons-sq1.tsv` 仅列 9 条，全部为 persons.tbx 已存在条目（状态列标“已存在”）或本词条传主（`Anthony Collins` 待核）。按 BRIEF §3.9“禁 GND／Wikidata 批量、仅出现一次不入表”，本片未做批量新增；`Anthony Collins` 生卒（1676–1729）须主代理回源核后定。
4. **待核人名**：`Anthony Collins` 译名“安东尼·柯林斯”与库内 `Collins` 姓氏惯例一致，但生卒未核；`Jacopo Agnesina`（柯林斯研究著者，正文一处 + 注释一处）已按“仅出现两次、非传主”原则**不单独立条**。
5. **`religio` 处理**：本片按 italic 词条登记并译名保留拉丁原形（“religio”），依据记“西塞罗语料、汉语学界音义并示”。若主代理判定该键应走 `foreign` 而不入术语（与 `pathe`/`metissage` 同类），请一并改判。
6. **`war slavery` 定名**：本片取“战俘奴役制”（描述性直译，B 档存疑），汉语无审定名；主代理如需与 `penal slavery`（惩罚性奴役）、`natural slavery`（自然奴隶制）统一构词，可改为“战争奴役制”。
7. **`equilibrium model` 定名**：全国名词委《自动化科学技术名词》第二版 03.0208 的“均衡模型”属他域同形（英文同形、学科不同），本片取生态学通行“平衡模型”（与 `island biogeography` 平衡说一致），依据已注明他域同形、不构成审定凭证（遵 ADR-0088／0090）。
8. **`generic multiverse` 定名**：汉语集合论文献以“多宇宙观”译 multiverse conception、“力迫”译 forcing（裘江杰《集合论多宇宙观与形式主义》逻辑学研究 2020；李娜、叶发扬《哈姆金的集合论多宇宙观及其辩护策略》自然辩证法研究 2022），故 generic multiverse 取直译“通用多宇宙”；若主代理认为应按“多宇宙观”族统一为“通用多宇宙观”，请改判。
9. **`religio` 的 `subjectField`**：初稿误填“哲学传统.拉丁美洲哲学”，已在收工前更正为“形而上学与认识论.宗教哲学”，`concepts-sq1.tsv` 现为更正后版本（校验已过）。
10. **cudworth 四行**：`intellectual system`／`tisu`／`teim`／`fw` 均沿用 b2 结论（work_line／reject_fragment），本片未新判；计数上计为 adjudicated，若主代理要求“不重复计数”，请把这 4 行从 adjudicated 中扣除并把 queue 相应调为 0（该件 status 记“完成”）。

## 7 自检声明

- 未写 `baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`specs/`；只写 `state/ic-b3/sq1/`。
- 未调用任何 `sep termbase` 写命令；未跑 `cargo`／`rustc`；未提交；未再调子代理。
- `en/c/<slug>.md` 只读局部（`grep -n` 与逐行定位），未整库载入。
- TSV 全部 UTF-8 无 BOM、LF；无制表符／换行／竖线污染（写盘前逐格断言）。
- 中文引号一律用“”，未用直角引号。
