# b5 sq3 切片裁定纪要与未决事项

- 切片：`state/b5/slugs-3.txt` 五件（causation-mani／chaos／chimeras／continuum-hypothesis／counterfactuals）。
- 队列：`state/b5/queue-3.tsv` 88 行，逐行给出出口，无漏裁、无重复、type／freq 与队列逐条一致。
- 与 b3／b4 已裁键交集为空（`adjudication-b3.tsv`＋`adjudication-b4-2026-12-29.tsv` 该五件共 252 键，与队列 88 键零重叠），无重复登记。
- 本片只读：未写 `baseline/`／`zh/`／`en/`／`html/`／`tasks/`／`journal/`／`specs/`，未跑 cargo／rustc，未提交，未调子代理。

## 1 计数

| 项 | 值 |
| ---- | ---- |
| 裁定行 | 88 |
| registered | 11（chaos 4／chimeras 2／causation-mani 1／counterfactuals 4；continuum-hypothesis 0） |
| 概念行 | 11（与 registered 一一对应，D1 7／D2 4） |
| 出口分布 | deferred 33／reject_fragment 26／reject_trunc 12／registered 11／merge_request 3／verify 2／person_line 1 |
| 件状态 | 完成 3（causation-mani、chimeras、continuum-hypothesis）／部分 2（chaos 余量 284 行、counterfactuals 余量 2 行） |

每件入册上限 cap=4 均未突破：chaos 4、counterfactuals 4、chimeras 2、causation-mani 1、continuum-hypothesis 0。

## 2 入册键与核证凭证（B_check 项须复核）

| 键 | 件 | 档 | 译法 | 核证情况 |
| ---- | ---- | ---- | ---- | ---- |
| strong centering | causation-mani | B_check | 强居中 | 汉语逻辑学界未见辞书配对名；据库内 `centering principles`＝居中原则（其行内已写“弱居中／强居中”）与 strong／weak 对举定形。**存疑待核** |
| random matrices | chaos | A_direct | 随机矩阵 | 核证 2026-12-29：肖长明、罗久里〈广义谐振子模型与 NNS 分布〉（中国科学 B 辑 1998）、陆希成等〈3 维微波腔体本征频率的统计分析〉（强激光与粒子束 2011）均作“随机矩阵”“随机矩阵理论”；原文 chaos.quantum-chaos.md:63、71 语境核 |
| quantum chaos conjecture | chaos | B_check | 量子混沌猜想 | 原文 59–63 行黑体定义；汉语文献多称 BGS 猜想，未见该名固定辞书条目，按原文黑体名直译定形。**存疑待核** |
| topological transitivity | chaos | A_direct | 拓扑传递性 | 核证 2026-12-29：江、李〈Fréchet 空间上连续线性算子的混沌现象〉（中国科学：数学 2024）与廖公夫等《映射迭代与混沌动力系统》（科学出版社 2013）均作“拓扑传递”；台湾科普文作“拓朴传递性”（字形差异，非译名差异） |
| period doubling | chaos | A_direct | 倍周期分岔 | 核证 2026-12-29：王运祥等〈频率扫描法研究倍周期分岔与混沌现象〉（物理学报）、北师大《离散混沌电路实验》均作“倍周期分岔”；Teschl 中译本作“倍周期” |
| human non-human chimeras | chimeras | A_direct | 人类/非人类嵌合体 | 与 `zh/c/chimeras.md:1` 标题及 `zh/shu-yu-biao.md:1337` 记载的 SUMMARY 定名一致；键为归一后的无斜线形 |
| status-enhancing research | chimeras | B_check | 地位提升研究 | 原文自设范畴（chimeras.md:159、177、189、201）；汉语生命伦理学无辞书配对名，按 status enhancement 加 research 构形。**存疑待核** |
| premise set | counterfactuals | B_check | 前提集 | 核证 2026-12-29：邓敦民〈假设性思考与解释关系〉（欧美研究 2018）用“前提语意学”译 premise semantics；未见“前提集”的辞书条目，按同族定形。**存疑待核** |
| goodman’s problem | counterfactuals | B_check | 古德曼难题 | 核证 2026-12-29：付瑶〈论古德曼反事实条件句难题〉（2011）、陈晓平〈科学定律与反事实条件句〉（中山大学学报 2003）均以“难题”称之，故不取直译“问题” |
| interventionist semantics | counterfactuals | B_check | 干预主义语义学 | 无汉语术语表配对条目；据库内 `interventionist account`＝干预主义说明 与 `causal modeling`＝因果建模 同族定形。**存疑待核** |
| negation commutativity | counterfactuals | B_check | 否定交换律 | 无汉语逻辑文献固定译名；按“交换律”既有词形定形。**存疑待核** |

## 3 并键申请（merge_request 3 条，均须主代理核实目标键后执行；另 1 条原拟并键已改判留池）

| 本键 | 目标键（TBX 实存） | 依据 |
| ---- | ---- | ---- |
| （已撤销）chaos／random matrix | random matrices | 原拟并键，但复数目标键写库前尚不存在，按 b4“目标键不存在则改判留池”判例改判 deferred；写库后由主代理按新键归并 |
| counterfactuals／limit assumption well-foundedness | limit assumption | 原文 debates:208 以 well-foundedness 为 limit assumption 的括注，属同键合写 |
| counterfactuals／material conditional | material implication / material conditional | 库内并写键已含 material conditional，同指 |
| counterfactuals／future contingents | future contingent event / future contingents / future contingent | 库内并写键已含该形，同指 |

## 4 verify（待回源 2 条）

| 键 | 件 | 事由 |
| ---- | ---- | ---- |
| chaos／mathematical model | chaos | 库内仅复数形 `mathematical models`＝数学模型；单数形申请并键至该键，本片不重复入册（沿 b3 `inner model` 判例以 verify 出口） |
| chaos／nonlinear model | chaos | 库内仅复数形 `nonlinear models`＝非线性模型；同上，申请并键 |

另：continuum-hypothesis／`zfc sub` 判 reject_fragment（原文 380 行 `ZFC ⊧<sub>Ω</sub>` 的 token 残片），非术语，不申请并键。

## 5 疑似撞形（只记，不自行并键）

1. **chaos**：`interacting quantum systems`（原文并称 open quantum systems）与 `isolated systems` 在量子混沌语境下成对，两者本片均留池；若下轮入册，须先核定中文名（“相互作用量子系统”／“开放量子系统”何者为主形）再定，否则易与 `quantum chaos` 族混形。
2. **counterfactuals**：`strict semantics` 与库内 `strict analysis`＝严格分析、`strict conditional`＝严格条件句 三形并存（debates:411 原文“Neither the strict semantics nor the ordering semantics”与 4.2 节 strict analysis 分指），属同族近形而非同义；本片留池，建议入册前先做域／译法二证。
3. **chimeras**：`chimera(生物医学语境)`（嵌合体）与 `chimera`（客迈拉，神话义）为库内既有分列，本片新增 `human non-human chimeras` 归生物医学义之下，**不构成撞形**；仅提示 `status-enhancing research` 中的 status 与 `moral standing`＝道德地位（非 moral status）用词不同，正文须统一为“道德地位”。

## 6 未决

1. **chaos 余量 284 行**：本片仅裁 40 行，尚余 244 行未入队；其中 `quantum potential`（玻姆力学量子势，chaos.quantum-chaos.md:153、157）、`semi-classical limit`、`quantum billiards`、`classical billiards` 四条释义已成立，仅因 cap=4 留池，建议下轮优先。玻姆“量子势”汉语核证可用：王一鹏〈引力场中标量粒子波方程的玻姆量子势描述〉（物理学报）、Bohm–Hiley 中译〈从微观到宏观水平的完整量子实在论〉（1988）。
2. **counterfactuals 余量 2 行**：`b5-queue.json` 记该件余量 42 行，本片裁 40，余 2 行未入队。
3. **causation-mani `strong centering` 译名**：库内 `centering principles` 行已写“弱居中／强居中”，本片取“强居中”与之自洽；但未见中文文献固定配对，属 B_check 存疑，写库前请主代理复核（若采“强中心”则须同步改 `centering principles` 行，属跨行改动）。
4. **`human non-human chimeras` 键形**：SUMMARY 定名为“人类/非人类嵌合体”（含斜线），TBX 键须为源语形故键取 `human non-human chimeras`；写库时译名列写带斜线的定名，勿改键。
5. **人名 1 条**：`vander laan` 判 I_person，persons.tbx 已收录 `David Vander Laan`／戴维·范德兰（暂拟汉译，life 为 `—`）；本片不新增人名行，只在 persons-sq3.tsv 记已有条目状态。
6. **类型纠偏**：队列把 `interventionist semantics`、`limited sda`、`negation commutativity` 等键标为 `type=person`，属池内 type 字段误标（实为 phrase／principle）；本片按队列原值照录 `type`，建议回写池字段（本批未改池）。
7. **`limited sda`**：原文 debates:302 为加粗原则名（Limited SDA，受限的析取前件简化），非残片；键形为缩写，入册前须先核正形与汉语译名，本件 cap 已满故留池。
8. **`quantum chaos conjecture` 档位**：由 A_direct 降为 B_check——汉语文献多以 Bohigas-Giannoni-Schmit／BGS 猜想称之，未见“量子混沌猜想”的固定辞书条目；本键按原文黑体名直译，写库前请主代理复核是否改采“BGS 猜想”为主形。

## 7 自检与工具差异（请主代理知悉）

- 本片按 `BRIEF-b5.md` §3 的 **8 列** counts 契约（`slug／queue／adjudicated／new_registered／deferred／missing_concept／status／evidence`）落盘；`bin/azc_slice_validate.py` 仍冻结在 b2／b4 的 12 列 counts 契约（含 `title／source_words／candidates／from_supplement`），故对其跑会报 6 条 V1 列不符／行短，属**契约版本差异而非本片缺陷**。按 b5 契约自建的等效检查（列名与顺序、grade／exit 词表、subjectField 受控、concepts 与 registered 一一对应、定义 12–80 字与禁式、relatedConcept 目标键实存、counts 闭合 `adjudicated+deferred+missing_concept==queue`、V8 撞键、UTF-8 无 BOM＋LF）全部通过，PROBLEMS=0。
- `deferred` 列按 b4 报告口径取 `max(0, queue − adjudicated)`（即该件未判余量，本片五件均为 0），各 exit 明细写在 `evidence` 内，避免与 exit 词表混读。
