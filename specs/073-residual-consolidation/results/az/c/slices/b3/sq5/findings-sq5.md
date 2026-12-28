# sq5 片裁定回执（073-I-c 恢复批 b3）

- 片名：sq5；输入 `state/ic-b3/slugs-5.txt` 32 件、`queue-5.tsv` 337 行。
- 输出：`state/ic-b3/sq5/`（`adjudication-sq5.tsv`、`concepts-sq5.tsv`、`persons-sq5.tsv`、`counts-sq5.tsv`、本文件）。
- 自检：`python specs/073-residual-consolidation/bin/azc_slice_validate.py --slices state/ic-b3 sq5` 结果 `TOTAL problems = 0`。
- 声明：未写 `baseline/`／`zh/`／`en/`／`html/`／`tasks/`／`journal/`／`specs/`；未调用 `sep termbase` 写命令；未跑 cargo／rustc；未提交；未再扇出子代理。

## 1 计数

| 项 | 数 |
| ---- | ---- |
| 件 | 32 |
| 队列行（`queue-5.tsv`） | 337 |
| 裁定行（TSV 全覆盖） | 337 |
| `counts.adjudicated`（实质裁定：入册＋待回源＋人名＋书名） | 95 |
| `counts.deferred`（留池：deferred＋reject_fragment＋reject_trunc） | 242 |
| registered（新入册） | 64（每件 ≤4，cap=4 未破） |
| 概念行 | 64（D1 53、D2 11） |
| person_line／work_line | 18／4（TSV 行数；人名表 17 行，因 von Neumann 两件同一人、Ann Margaret Sharp 系同一人截断形） |
| verify（待回源） | 9 |
| 达 cap=4 的件 | 7（category-mistakes、causation-backwards、causation-mani、civil-disobedience、climate-science、concept-evil、consciousness-neuroscience） |

闭合：每件 `adjudicated + deferred + missing_concept = queue`，`missing_concept` 全 0。

## 2 待回源（exit=verify，交主代理复核后定夺）

1. `category-mistakes | strong kleene`（B_check，强克林逻辑）与 `weak kleene`（弱克林逻辑）：Kleene 的中文音译有两种通行写法（克林／克莱尼），检索 2026-12-29 未见权威辞书精确配对；openlogicproject `thr.1` 与科学出版社《非经典数理逻辑与近似推理》目录均只出现符号 K3／Kw3。建议主代理在 `termonline` 界面精确匹配通道复核后定一形。
2. `computing-history | pilot model`（B_check，样机）：原文指 Pilot Model ACE；"Pilot Model" 的中译在中文计算机史文献里未见统一形，现按局部语义取“样机”，须回源定是否作“ACE 样机”。
3. `computing-history | electronic digital computer`（B_check，电子数字计算机）：直译可用，但须确认与文中 ENIAC／EDVAC 语境的既定语形一致。
4. `civil-disobedience | black lives matter`（C_deferred，待回源）：运动专名，是否入册（作社会运动名）交主代理，本片因 cap 已满未登记。
5. `climate-science | gcms esms`（C_deferred，待回源）：GCMs／ESMs 缩写并置，正式全称与中译须回源核定。
6. `contradiction | borderline contradictions`（C_deferred）：沿用 b2 sq4 的 verify 结论（边界矛盾），本片不重复裁定，仅计入本片行数。
7. `cosmological-argument | complete explanation`（完备解释）与 `absolute explanation`（绝对解释）：沿用 b2 sq4 的 verify 结论，本片不重复裁定。
8. `content-narrow | twin oscar`（孪生奥斯卡）：检索 2026-12-29 发现中文文献多保留英文原形（黄原《知觉表征论的难题》，《自然辩证法通讯》2019 年第 4 期，作 "Twin Oscar"）；本片按“孪生奥斯卡”入册并标 B_check，若主代理按 rules/03 “无法确定习惯译法保留英文原名”处理，须改登记形为 "Twin Oscar"。

## 3 类型纠偏（候选池 type 误标，已按术语处置）

候选池 `type=person` 共 70 行在本片；按实际所指分流：person_line 16、registered 术语 10、work_line 1、verify 3、deferred 22、reject_trunc 14、reject_fragment 4。误标而按术语入册的 10 行为：

| 键 | 译法 | 实际所指 |
| ---- | ---- | ---- |
| cellular-automata | finite nature | 有限自然假说 |
| cognition-animal | animal minds | 动物心灵 |
| computing-history | digital computer | 数字计算机 |
| consciousness-neuroscience | generic consciousness | 一般意识 |
| consciousness-neuroscience | specific consciousness | 特定意识 |
| consciousness-neuroscience | ventral stream | 腹侧通路 |
| content-narrow | twin oscar | 孪生奥斯卡 |
| content-narrow | mirror man | 镜像人 |
| conway | created nature | 被造本性 |
| curry-paradox | troubling claim | 棘手断言 |

误标 person 而实为书名者 1 行：`cardano | somniorum synesiorum` → work_line（《辛奈修斯之梦四书》）。反向误标（type 为 phrase 而实为人名）2 行：`causation-mani | von wright`、`criminal-law | von hirsch`，均裁 person_line。其余 person 误标（机构名、截断、思想实验角色）分别落 reject_trunc／reject_fragment／deferred，逐行见 adjudication。

## 4 并键申请（交主代理执行，本片不自行并键）

1. `causation-mani | causal relationships` → 已登记 `causal relation`（因果关系，关系义），仅复数词形差异。
2. `chinese-change | changes` → 已登记 `Book of Changes`（《易经》），原文明言 "hereafter *Changes*"。
3. `chinese-change | zhou changes` → 同上，`Zhouyi` 周易为同一经典异名。
4. `content-narrow | mapping conception` → 已登记 `mapping account`（映射解释）；本片已按 B_check 暂定“映射观”并入册，若主代理裁定为同指，须并键并撤回该行。
5. `cosmological-argument | kalam` → 已登记 `kalām`（كلام），仅变音符缺失。
6. `curry-paradox | curry’s paradox` → 已登记 `Curry's paradox`（柯里悖论），仅撇号形态差异。
7. `causation-physics | causal concepts` → 与同件已入册 `causal notions`（因果概念）重叠，须先理清分工。
8. `christiantheology-philosophy | analytic philosophical theology` → 与已登记 `analytic theology`（分析神学）重叠，分工未定。
9. `cellular-automata | class rules` 与 `time step`：`time step` 已入册，`class rules` 待 Wolfram 四类规则的中译定形后另裁。
10. `collective-responsibility | group members`／`individual members` 等：泛称，不入册，无并键问题。

## 5 疑似撞形（只标“疑似”，不自行并键）

1. `chinese-epistemology | zhi`（知／知道）：与库内既有 `zhi (intention)` 志、`zhi (pointing)` 指、`zhi (uprightness)` 直、`zhizhi`、`zhenzhi` 等同罗马化不同汉字并存。本片按 B_check 暂记“知”并入册，并在概念行限定为“知道、识知活动”。是否须改为分行键 `zhi（知道）` 交 073-D 裁定。
2. `christiantheology-philosophy | qua`：拉丁虚词，中文写作多保留原形（“qua 哲学家”），与任何键均不撞形，但易被误作术语，故不入册。
3. `constitutionalism | fixed view`：与 Solum 的“固定命题（fixation thesis）”术语接近但不等同；本片按字面“固定观”入册，若主代理认为须改为“固定命题观”，应走改定而非并键。
4. `causation-backwards | positive energy`（正能量）：物理学义与日常汉语“正能量”同形异义，属同形但不同域，本片取物理义入册；正文落地须按语境锁定，不得与日常义互串。
5. `causation-mani | causal effect` 与库内 `causal relation`（因果关系，关系义）、同件 `direct cause`：三键共享“因果”前缀但分工清楚（效应／关系／直接原因），须在 073-D 复核分组。

## 6 低 freq 特批

无。本片全部入册键 freq 均 ≥5 且来自 queue 阈值内（`freq≥5 或 files≥2`），未特批任何低于阈值者。

## 7 未决

1. `chemistry`、`children`、`collective-responsibility`、`compatibilism`、`cosmological-argument`、`cardano`、`contradiction`、`cordemoy` 八件本片 registered=0：前者五件为队列余项全属泛称／截断／已登记键同指，后三件（cardano、contradiction、cordemoy）队列本身仅 10／4／1 行且已穷尽。是否需要在下一轮下调阈值补扫交主代理。
2. `constitutionalism | living constitutionalism` 与 `fixed view`：本片检索到“活宪法主义／活的宪法论”两形并行（邹奕 2021 用“活的宪法论”，刘晗 2021 与丁晓东 2015 用“活宪法主义”）；本片取“活宪法主义”，若主代理统一裁定为另一形，须走改定。
3. `curry-paradox | weakly contraction-free`：张顺、张建军 2019 用“非收缩”，本片取“弱无收缩”以与 `strongly contraction-free` 对称；该件 `strongly contraction-free`、`weakly detachment-free` 因 cap 已满留池，下一轮须同族一并定形，避免混形。
4. `consciousness-neuroscience | generic consciousness`／`specific consciousness`：本文自造术语，无中文定译，本片按字面“一般意识／特定意识”入册并标 B_check；若审定为不可直译，须回源改译。
5. `cellular-automata | finite nature`：检索 2026-12-29 只得到 Fredkin 英文原文（Finite Nature、Digital Mechanics 稿），无中文定译；“有限自然假说”为字面译，须主代理确认是否补“有限自然（假说）”。
