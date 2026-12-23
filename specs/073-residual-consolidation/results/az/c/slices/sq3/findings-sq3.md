# sq3 片 findings（片 3：church／critical-thinking／counterfactuals／chinese-change／church-turing／consequentializing）

- 波次：073-I-c；片：3；日期：2026-12-10；owner：sq3。
- 只读裁定，未写库、未提交。所有 `basis` 中的“核证”均为 2026-12-10 当日 WebSearch 实检；未用“审定”字样，未引 GB／术语在线配对。

## 1 并键申请（不自行并键，交主代理执行，formerId 留痕）

| slug | key | 目标键 | 原因 |
| --- | --- | --- | --- |
| church | church’s thesis | Church's thesis（丘奇论题，库内 current） | 弯撇号 U+2019 与直撇号差异，折叠后同键同指；候选池 state 仍为 pool_unjudged 属漏判 |
| church | church’s theorem | Church's theorem（丘奇定理，2026-11-23 登记） | 同上，仅撇号形差异 |
| church-turing | church’s thesis | Church's thesis（丘奇论题） | 同上；与 church 件为同一申请，勿重复并 |

> 三行均记 `exit=verify`、不计入 `new_registered`；并键后应为 1 条既有条目，不新增译法。

## 2 类型纠偏（候选池 type 误标，按术语／工作行重定）

- `person` 误标而实为术语：counterfactuals／antecedent strengthening、disjunctive antecedents；consequentializing／best outcome、footian procedure；chinese-change／tuan zhuan（实为篇名）。
- `person` 误标而实为篇名：chinese-change／zhou changes（《周易》）、changes（《易经》，freq 79，队列首位）——均应转工作行，与库内 Book of Changes＝《易经》同指，不重复登记，见 §3。
- 截断片段（原文为 second-order logic／higher-order logic 的一部分，不宜成词）：church／order logic、higher order；church-turing／universal turing、type machine、computable numbers。
- 结构标题与导航噪声：church／supplement church、church supplementD／E、supplement church supplementD／E、main text、church remarks；critical-thinking／california critical、cornell critical、collegiate learning（机构名截断）。
- 例句专名与例句通用词（非术语，不登记）：church／hesperus、waverley、attorney、lawyer、male sibling、fourteen days、planet visible；critical-thinking／suction pump、rash、transit（杜威三例的例名）。

## 3 疑似撞形（只标疑似，交 073-D，不并键）

- consequentializing／counterpart theory（freq 25）：本篇指 Portmore 的“对应理论”（与目标学说同出道义判断的行为后果论理论），与刘易斯模态实在论的 counterpart theory（对应体理论，见 PKU 郭永盛 2004 文）同形异义。库内无该键，登记任一方都会占位，故本片未登记，记 deferred。
- church／sir walter scott 与 walter scott：同一人物的两种写法（freq 8／7），且属弗雷格语义学例句中的小说家，非本库人物表对象；不登记，记 deferred。
- chinese-change／changes（79）、zhou changes（13）：与库内 Book of Changes＝《易经》同指，三种称名并存；建议并入既有条目，本片未重复登记。

## 4 译名不一致（提请统一，不在本片改）

- 库内与 `zh/c/church-turing.md` 题名用“邱奇-图灵论题”，而库内 Church's thesis 译“丘奇论题”。同一人物两形并存（邱奇／丘奇），建议按库内主形统一，勿在本片擅改。

## 5 待回源（0 条）

- 本片无 `exit=verify` 属“待回源”者：3 条 verify 均系库内同指条目的并键申请，非证据不足。
- 两条 B_check 为“存疑后定”并已在 `basis` 留检索日期与来源名：consequentializing／footian procedure、right-making feature。建议下一轮以《哲学大辞典》或权威译本复核 Foot 人名形与 right-making 定译。

## 6 deferred 分类与口径

| slug | deferred | 主要构成 |
| --- | ---: | --- |
| church | 295 | 结构标题与补充页噪声（supplement*／main text）＋人名与书名（Sir Walter Scott／Waverley）＋例句词＋截断片段＋低于阈者 |
| critical-thinking | 210 | 机构名与测验名截断、教育行政泛称（educational goal／high school）、分析式短语（thinking process／critical thinking process）、低于阈者 |
| counterfactuals | 97 | 例句片段（it’s raining／bet heads／nuclear war）、人名（David Lewis／Robert Stalnaker／von Fintel／Edgar Hoover，本片 cap 已满，未入 persons）、低于阈者 |
| chinese-change | 80 | 爻辞引语片段（hidden dragon／arising dragon 等）、书名同指（changes／zhou changes）、汉学通称（Han commentators／Wang Bi’s）、低于阈者 |
| church-turing | 80 | 人名（von Neumann／Hilbert Ackermann／Copeland Shagrir）、短语片段（finite number／essential features）、低于阈者 |
| consequentializing | 74 | 疑似撞形 1 条（counterpart theory）、分析式短语与片段（morally better／outcome outranks／every plausible）、低于阈者 |

- 低 freq 特批：无（入选各行 freq≥7）。
- 人名表：本片 0 条新增（persons-sq3.tsv 仅表头）。人名候选均属例句专名或未达“稳定身份＋可区分”且 cap 已满者，按 deferred 处理，未入 persons。

## 7 收工自检

1. queue 闭合（`adjudicated + deferred + missing_concept = queue`）：
   - church 10＋295＋0＝305；critical-thinking 10＋210＋0＝220；counterfactuals 10＋97＋0＝107；
   - chinese-change 10＋80＋0＝90；church-turing 10＋80＋0＝90；consequentializing 10＋74＋0＝84。六件全部闭合。
   - 四态（registered／pool_unjudged／pool_rejected／new）明细未随片下发（仅给队列与状态列），缺两态计数，故不给“四态求和＝candidates”等式，记未决；不影响上列闭合。
2. `concepts-sq3.tsv` 行数 55 ＝ `new_registered` 合计 55（8＋10＋10＋8＋9＋10）；`D_grade` 全为 D1（49）／D2（6），无 D3。
3. `subjectField` 逐条比对 `tools/data/subject-fields.json`：55 行全部命中 canonical 值，自由文本 0。
4. `grade` 只取 A_direct（44）／B_check（14）／W_work（2）；`exit` 只取 registered（55）／verify（3）／work_line（2）；无越界值。
5. 本片：件数 6；入册 55（其中工作行 2、并键申请 3）；deferred 836（295＋210＋97＋80＋80＋74）；待回源 0。**未写库、未提交**：未调用 `sep termbase set|add|merge|render|import|export`，未改 baseline／zh／en／html／tasks，无 git add／commit／push。
