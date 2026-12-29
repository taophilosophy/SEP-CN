# 073-I-c 第四轮回扫（b6）sq4 切片只读裁定 findings

- 切片：`sq4`，2 件（chaos 尾段 151 行／church 132 行），共 283 行，与 `state/b6/queue-4.tsv` 逐行同序、键集合无缺无增。
- 日期：2026-12-29。裁定口径照 `state/b6/BRIEF-b6.md` §2。
- 只读边界：未写 `baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`specs/`、`state/ic-b*`、`state/b5`；未跑 cargo／rustc；未提交。

## 1 裁定与出口

| 项 | 值 |
| ---- | ---- |
| 裁定行 | 283（queue 283 ＝ adjudicated 283，gap 0，两件均“完成”） |
| registered | 4（全部落在 church：`co-designating names`／`indirect sense`／`propositional concepts`／`semantical predicate`）；chaos 0 |
| chaos 出口分布 | deferred 54／reject_fragment 72／reject_trunc 25（合计 151） |
| church 出口分布 | registered 4／deferred 33／reject_fragment 81／reject_trunc 13／merge_request 1（合计 132） |
| 概念行 | 4（均 D1，anchor 均为 `church`） |
| 人名行 | 3（均在册，status=`existing`；其中 `Myhill, John` 未开新行，仅记池侧误标） |

cap 归属核：chaos 名额已于 sq3 首片用满（exponential growth／nonlinear models／model assumption／parameter values），本片 chaos 151 行一律 `deferred`／`reject_*`，零 register。church 本片是首片（sq5 另有 church），4 个名额在本片用尽。

重复核：本片 283 键与 b3／b4／b5 三表逐键 grep 比对，零重复；b5 已登 4 条（`turing’s analysis`／`complex name`／`informal meta-language`／`church’s type theory`）无一复登。

## 2 待回源与核证（registered 4 条，均 B_check，未标审定）

1. `indirect sense`＝间接涵义。凭证：张燕京、李颖新〈论弗雷格关于从句的涵义和意谓的理论〉（《湖南科技大学学报（社会科学版）》2009 年第 1 期，哲学中国网转载）通篇以“间接涵义”与“间接意谓”对举，并述“在间接引语中，语词有其间接的意谓，而间接意谓与其通常的涵义是一致的”；另有黄敏〈弗雷格的“涵义”：认知解释与逻辑解释〉（哲学中国网 2014）用“通常的涵义／间接指称”一系。与在册 `customary senses`＝通行涵义（b5 登）构成对举，术语族一致性成立。仍属 B 档：汉语无辞书配对条目，写库前建议再核一次“间接涵义”是否为通行首选（台译作“间接意思”）。
2. `co-designating names`＝共指称名称。凭证：黄敏同文述“共指称词项的替换”“信念语境内的共指称替换”；王健平〈论词语类型语境与引语同一替换〉（《学术研究》2013 年第 12 期）述“具有同一对象指称的语词……替换”。汉语文献“共指称”与“同指称”并用，本片取“共指称”以与在册 `complex name`（复合名称）同为 co-/com- 前缀族；该词形选择属多译择一，未标审定。
3. `propositional concepts`＝命题概念。凭证：SEP `Intensional Logic` §2.2 明述 “There is a type ο₁ of concepts of members of ο₀, which are called propositional concepts”，与在册 `individual concepts`＝个体概念（b3 登）严格平行；汉语逻辑文献未见辞书配对条目，属按 `individual concepts` 构词法拟译（个体概念：命题概念）。写库前须核汉语是否另有“命题性概念”形。
4. `semantical predicate`＝语义谓词。凭证：高贝贝〈极小主义视域下的真谓词〉（《逻辑学研究》2022 年第 4 期）明用“作为一个特殊的语义谓词，‘真的’……”，术语形成立；与在册 `truth predicate`＝真谓词（zh/shu-yu-biao.md）为上下位关系。丘奇语境特指对象语言内的 `Val`／`D(v,F)` 谓词，释义已写入概念行。

## 3 并键申请（1 条）

- `church / recursively enumerable`：库内已有 `computably enumerable`＝可计算枚举（亦作“递归可枚举”），本键为同指异名形。b5 已就 chance-randomness 同键提交并键申请（`adjudication-b5-2026-12-29.tsv`），本片复核一致，按 BRIEF §2.2 不重复提交、只记 `merge_request` 出口，交主代理与 b5 那条合并处理。

## 4 疑似撞形（只记不并）

1. `co-denoting names`（church.md:277，原文 (A) Co-denoting names or definite descriptions are interchangeable）与已登记键 `co-designating names` 同指异形，判 `deferred` 按变体并入，不另立。
2. `myhill paradox`（池标 `type=person`）实指 `Russell-Myhill paradox`，库内已有 `russell-myhill paradox`（terms.tbx 键，未定汉译，b4 已以“罗素—迈希尔悖论”登 church 条）；本键为省去前缀的截短形，判 `reject_trunc`。
3. `unsolvable problem`（池标 `type=person`）实为丘奇 1936a 篇名 `An Unsolvable Problem of Elementary Number Theory` 的中段截短形，判 `reject_trunc`；篇名汉译见 §6。
4. `designata` 为在册键 `designatum` 的复数形；`free variable`／`finite automata`／`impredicative definition` 分属在册 `free variables`／`finite automaton`／`impredicative definitions` 的单复数变体；`higher order logic` 为在册 `higher-order logic` 的拆写变体；`well-formed expressions` 为在册 `well-formed`＋`wellformed formula` 的组合形。以上一律 `deferred`（按变体并入，不另立、不占 cap）。
5. `ontological commitment` 为在册同名键（`ontological commitment / ontological commitments`＝本体论承诺（亦作“存在论承诺”）），本条不作新登记。
6. `data assimilation`（chaos.md:215）为 b4 已在 climate-science 件登入的键（terms.tbx 实存），本条沿用、不另立。
7. `intensional contexts`：b5 已就 carnap 同键裁 `deferred`（cap 满），本片按同一口径复核一致，留池待专片定名；汉语通行形“内涵语境”已于 b5 记证（王健平、荣立武文）。

## 5 池侧类型误标（建议回写池 `type` 字段）

| 键 | 池标 | 实况 |
| ---- | ---- | ---- |
| `chaos / von neumann` | phrase | 人名（persons.tbx `Neumann, John von`，b3 已在两件判 person_line） |
| `church / myhill paradox` | person | 悖论名省称（在册 `russell-myhill paradox`） |
| `church / unsolvable problem` | person | 篇名截短形（丘奇 1936a） |
| `church / since church` | person | 从属连词+人名片段 |

## 6 工作行（未入术语，仅记）

- 丘奇 1936a 篇名 `An Unsolvable Problem of Elementary Number Theory`：汉译未见权威出版译本；检索到 c2j《图灵奖演讲集》中译项目（github.com/c2j/ACM-Turing-Award-Lectures，papers-cn/1936-church-初等数论的一个不可解问题.md）作《初等数论的一个不可解问题》（2026-12-29 检索，个人译作、未标审定）。本片未开 work_line（键为截短形，不成独立工作行），全名登记与否留主代理裁。

## 7 未决

- church 件 33 条 `deferred` 中，与本片 4 个名额争位而落选的高价值候选依次为：`human computor`（人类计算者，图灵分析核心术语，汉语可计算性文献已见）、`identity statements`（同一性陈述）、`customary contexts`／`customary designatum`（通行语境／通行所指，与在册 `customary senses` 配套）、`denotation predicate`（指称谓词）、`class concepts`（类概念）、`propositional identity`（命题同一性）、`notational conventions`（记法约定）、`level indicators`（层级指示符）、`semantical antinomies`／`semantical paradoxes`（语义悖论族）。sq5 还有 church 行，建议主代理按此序补位；若仍不足，须另立专片。
- `mates’ problem`（梅茨问题）、`automated reasoning`（自动推理）、`definability result`（可定义性结果）、`logistic theory`（逻辑斯蒂理论）、`axiomatic theory`（公理理论）、`possible thoughts`（可能思想）、`alphabetic changes`（字母换名／α-转换）七条属具名概念但本片名额已尽，留池。
- chaos 尾段 54 条 `deferred` 中多数为泛称组合（如 `forecasting scenario`、`standard approaches`、`chaotic properties`），另有数条实术语（`bridge laws` 桥接定律、`Kolmogorov entropy` 柯尔莫哥洛夫熵、`space average` 空间平均、`measure preserving`（保测变换）、`dense periodic orbits` 稠密周期轨道、`shift map` 移位映射、`Born-Oppenheimer procedure`）因 cap 已满留池；下一轮 chaos 若开新名额，建议按此序优先。
- 本片 19 行记 `anchor-none`（chaos 4／church 15），全为池侧切词或拼形噪声（跨词拼接、文件名残片、同形异拼并置），源文无该连续串；建议池侧修抽取器而非在词表层处理。

## 8 自检

- `adjudication-sq4.tsv` 284 行（表头 1＋数据 283），8 列，UTF-8 无 BOM、LF。
- 逐行与 `queue-4.tsv` 比对 slug／key／type／freq 四列，零不符（脚本核）。
- 每行 basis 均含“首见 `en/c/<file>:<line>`”或“首见 anchor-none”；无空 basis。
- `concepts-sq4.tsv` 4 行，定义 32–36 字（均在 12–80 区间）、不含键译名、无“指…的术语／即…／又称”式；`relatedConcept` 目标键经 terms.tbx（11,191 键）逐项 grep 实存；`subjectField` 取自 36 个受控值。
- `counts-sq4.tsv` 两行（chaos／church），queue 合计 283、adjudicated 合计 283，`deferred` 列（未入队余量）两行均为 0，`status` 两行均为“完成”。
