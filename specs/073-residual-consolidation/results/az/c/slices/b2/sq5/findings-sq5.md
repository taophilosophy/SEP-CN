# sq5 片 findings（片 5：b2 第二批 27 件）

- 波次：073-I-c-b2；片：5；日期：2026-12-10；owner：sq5。
- 只读裁定：未调用 `sep termbase set|add|merge|render|import|export`，未改 `baseline/`／`zh/`／`en/`／`html/`／`tasks/`，未 `git add/commit/push`，未跑 `sep termbase audit`，未调用子代理。
- `basis` 中的“核证”均为 2026-12-10 当日 WebSearch 实检并留来源名；未核证者一律记 `A_direct`（直译）并说明篇内语境，未用“审定”字样。
- 自跑 `azc_slice_validate.py --slices …/b2 sq5`：`TOTAL problems = 0`。

## 1 并键申请（不自行并键，交主代理执行）

| slug | key | 目标键 | 原因 |
| --- | --- | --- | --- |
| church-turing | church’s thesis | Church's thesis（丘奇论题，库内 current） | 弯撇号 U+2019 与直撇号差异，折叠后同指；候选池 state 仍为 pool_unjudged，属漏判 |
| chinese-legalism | fajia | Legalism（法家，库内 current） | 篇中明言“in Chinese *fajia* 法家”，与库内条目同指；异形（拼音 vs 英译）两存会占双位 |

> 两行均记 `exit=verify`、不计入 `new_registered`；并键后各保留 1 条既有条目，不新增译法。

## 2 类型纠偏（候选池 type 误标）

- `person` 误标而实为术语：convention／payoff matrix；causation-regularity／regularity theory；civil-disobedience／last resort；consciousness-representational／inverted earth；condemnation／parisian articles；conway／middle nature；chinese-phil-science／five agents、jixia academy；computational-mind／neural engineering（未入册）。
- `person` 误标而实为书名：chinese-logic-language／mohist canons（《墨经》），转工作行。
- `italic`／`quoted` 误标无碍术语登记（computational-mind／multiply realizable、computational level；cosmology／physics horizon；confucian-gender／nei-wai、shehui xingbie）。
- 截断片段（不宜成词）：critical-thinking／california critical、cornell critical、collegiate learning、thinking test、thinking appraisal、thinking tests；church-turing／universal turing、type machine、computable numbers、finite number、discrete deterministic、ordinary turing；computation-physicalsystems／physical ctt、modest physical、bold physical（均为全称的截断，全称已按 ctt 形登记）、every physical；cognitive-disability／full moral（库内已有 full moral status）、radical cognitive、equal moral、significant cognitive；cloning／embryonic stem、human reproductive；convention／coarse correlated（全称已登记）。
- 例句专名与通用词语（非术语）：computational-mind／emmanuel macron、john loves、twin visua；collective-intentionality／taj mahal、mahal together、taj mahal together；convention／restaurant rendezvous（刘易斯例名）；cosmology／et al；cell-biology／figure。

## 3 疑似撞形（只标疑似，交 073-D）

- chinese-legalism／fa（freq 97）：篇中自注 *fa* 兼指“standards／norms／models”，**不必然**等于 law；与库内 Legalism（法家，学派）一为概念一为学派，本片取“法”字原形登记并保留其多义。若后续另立 law 义项，须走多义分行（三证齐）。
- causation-backwards／backward causation 与库内 Retrocausality：近义而术语来源不同（前者为时间方向议题的通用名，后者为物理哲学专用名），本片不并键，仅以 `关联` 相连。
- comparphil-chiwes／analects、mencius、daodejing 与库内 Analects / Lun yu / Lunyu、Mencius / Mengzi、Daodejing / Tao Te Ching 同指；chinese-phil-science／nurturing life 与库内 yang sheng、huang di neijing 与库内 Huang Di neijing / Huangdi Neijing 同指；confucian-gender／nujie 与库内既有键同形。以上均未重复登记。
- church-turing／physical ctt（freq 55）与库内 physical Church-Turing thesis 为缩写—全称关系，不重复登记。

## 4 译名不一致（提请统一，不在本片改）

- 人名：Copeland 文中 Deutsch／Wolfram 汉译有“多伊奇／沃夫拉姆”（李建会等）与“多伊奇／沃尔弗拉姆”两形；本片按前者定形，建议全库统一后再动。
- 邱奇／丘奇：库内与 `zh/c/church-turing.md` 题名用“邱奇-图灵论题”，库内 Church's thesis 译“丘奇论题”（sq3 已提请，本片照旧不擅改）。

## 5 待回源（0 条）

- `exit=verify` 的 2 行均系库内同指条目的并键申请，非证据不足。
- 3 条 `A_direct` 属“译形待复核”，已在 `basis` 留痕：concept-evil／evil-making properties、evil personhood、intolerable harm（卡德术语汉译未定，现按构词直译）。

## 6 低 freq 特批（19 条 freq≤6）

- freq=5（10 条）：认知障碍、雇佣劳动、内质网、高尔基体、稷下学宫、位势、体细胞、匀速圆周运动、不欺骗的上帝、对话体。
- freq=6（9 条）：计算层次、神经网络模型、社会性别、粗相关均衡、强表征主义、双重继承、心理确定性、第三类实体、被造实体。
- 理由：均为域内标准术语或篇内核心范畴（细胞器名、博弈解概念、康威三分序列、笛卡尔用语等），非分析式短语、非截断片段；本批队列尾段 freq 普遍降至 4–6，若一律以 freq≥7 为门槛，片内 27 件中有 9 件将整件零入册。

## 7 未决

- 四态（registered／pool_unjudged／pool_rejected／new）明细未随片下发，仅给 queue 与 state 列，故只给 `adjudicated + deferred = queue` 闭合，不列“四态求和 = candidates”。
- 人名表 0 条新增（`persons-sq5.tsv` 仅表头）。chinese-legalism（han fei 81／shang yang 60／shen dao 26／shen buhai 16）、confucian-gender（ban zhao 39／guan zhong 12）、concept-evil（claudia card 13／eve garrard 11／luke russell 10）等均为稳定身份，但本批 cap 已满且人名需另核生卒与国籍，建议下一轮设人名专片，勿在本片批量塞入。

## 8 收工自检

1. 27 件全部闭合（adj + deferred = queue）：210+…+4 逐件相符，见 `counts-sq5.tsv`；`missing_concept` 全为 0。
2. 裁定行 72 ＝ 入册 67 ＋ 并键申请 2 ＋ 工作行 3（《墨经》《小取》《要释》）；`concepts-sq5.tsv` 67 行 ＝ `new_registered` 合计 67；`D_grade` 仅 D1（45）／D2（22）。
3. `subjectField` 67 行全部命中 `tools/data/subject-fields.json` canonical 值；`grade` 仅 A_direct（59）／B_check（10）／W_work（3）；`exit` 仅 registered（67）／verify（2）／work_line（3）。
4. `TOTAL problems = 0`。
5. 件数 27；入册 67；deferred 878（合计）；待回源 0。未写库、未提交、未跑 audit。
