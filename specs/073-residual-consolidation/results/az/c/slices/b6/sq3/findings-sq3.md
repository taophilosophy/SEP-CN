# 073-I-c 第四轮回扫（b6）sq3 裁定记录：findings

- 片号：sq3；队列 `state/b6/queue-3.tsv` 283 行（carnap 190／chaos 93），全部给出出口（合计 283 条，无空缺）。
- 源文：`en/c/carnap.md` 及 8 个补充页；`en/c/chaos.md` 及 4 个补充页。
- 只读裁定；未写库、未跑 cargo／rustc、未提交。

## 1 待回源（verify 侧）

本片无 `verify` 出口。下列条目虽判 `deferred`（留池），但回源点已记明，供下一轮取件即可开审：

| 键 | 回源点 | 说明 |
| --- | --- | --- |
| primitive recursive arithmetic | en/c/carnap.md:217、carnap.syntax.md:17 | 数理逻辑标准术语，汉译“原始递归算术”为通行形，尚未取得辞书级凭证 |
| ramsification | en/c/carnap.md:965、1227 | 汉语文献通行作“拉姆齐化”，与在册 ramsey sentence＝拉姆齐语句 同族 |
| quasianalysis | en/c/carnap.md:119、121 | 陈启伟译《世界的逻辑构造》（商务印书馆 2022）通篇作“准分析”，见樊释聪《哲学进展》2025 综述亦同 |
| semantic probability | en/c/carnap.inductive-logic.md:9、11 | 原文以 probability₂ 命名，汉译尚未见固定辞条 |
| unique determination 一族 | en/c/carnap.inductive-logic.md:23 | 原文附录所给纯句法定义，译形“确证度”仅取字面 |

## 2 并键申请（merge_request，共 9 项）

已在本片以 `merge_request` 出口登记，均指向库内实存键，主代理写库时按下列目标归并：

1. `protocol sentence` → `protocol sentences`（库内＝记录语句；单数变体）
2. `so-called protocol sentence` → `protocol sentences`（加限定语的单数形）
3. `so-called elementary experiences` → `elementary experiences`（库内＝基本经验）
4. `state-description` → `state descriptions`（库内＝状态描述；单数引号形）
5. `tolerance` → `principle of tolerance`（库内＝宽容原则；零限定简形）
6. `subjective probability measure` → `subjective probability`（库内＝主观概率）
7. `subjective probability measures` → `subjective probability`（同一目标，复数形）
8. `chaos hierarchy` → `chaotic hierarchy`（b4 已入册＝混沌层级；本键为同指争形，`en/c/chaos.chaotic-hierarchy.md:28` 系行文用“a chaos hierarchy”，专名在 :7 标题）
9. `topologically transitive` → `topological transitivity`（b5 已入册＝拓扑传递性；本键为形容词形）

## 3 疑似撞形／同指争形（只记 findings，未并键）

1. **chaos hierarchy／chaotic hierarchy**：同指而词形不同。原文 `chaos.chaotic-hierarchy.md:7` 标题用 The Chaotic Hierarchy（专名），`:28` 行文用“a chaos hierarchy”。b4 已按专名入册；本片按“同指争形”申请并键（上表第 8 项），不定形、不另立。
2. **pitchfork bifurcation 的汉语变体**：名词委《物理学名词》1996 年版修订初稿本作“叉式分岔”，汉语期刊另有“叉形分岔”（郑健康等，《力学学报》2019, 51(2)）与“音叉分岔”（杨柠玮，《四川大学学报（自然科学版）》2020, 57(5)）。本片取名词委稿形“叉式分岔”，期刊变体不入库、记此备查；若后续统一到“叉形分岔”，需主代理裁定后回改并留痕。
3. **weak mixing 的汉语变体**：叶向东等《遍历理论及其应用》与金成桴《动力系统引论》均作“弱混合”；《物理学名词》1996 年版修订初稿本作“弱混［合］性”（方括号表示可省）。本片取“弱混合”，与库内 strong mixing＝强混合 保持构词一致。
4. **Justus 撞形**：库内已有 `Justus Buchler`（贾斯特斯·布克勒，哲学家），与本片 `Justus, James`（科学哲学家，卡尔纳普阐释研究）不同人。persons 侧已标注，建议补登时加限定以免撞形。
5. **chaos 主题词**：`chaos` 本键在 b4 已判 deferred（语义由 chaos theory＝混沌理论、classical chaos＝经典混沌 覆盖），本片队列不含该键，复核无冲突。

## 4 未决／留给主代理

1. **carnap cap 归属复核**：任务给定“carnap 全波共享 cap=4，名额由 sq1 占用”。本片 grep `state/b6/sq1/` 与 `sq2/` 均为空目录（本轮切片尚未落盘），主代理复核后订正：本轮 sq1 实登 4 条（intensional isomorphism／statistical probability／physicalist language／semantic systems），此前所引 general syntax 等四条是 b3 轮登记，非本轮。结论不变（carnap 本片全部非 register）。
2. **chaos 名额已用尽**：本片 4 名用于 horocyclic flows、nonlinear dynamics、pitchfork bifurcation、weak mixing。`state/b6/queue-4.tsv` 另有 chaos 151 行（sq4），其中 `aperiodic horocyclic flows`、`dense periodic orbits` 等与本片留池键同族；sq4 应按“本件 cap 已由 sq3 占满”处理或由主代理另行裁定是否跨片追加名额。
3. **chaos 留池中的高价值项**（下一轮优先序建议，按概念负载）：`self-similar structure`、`semi-classical mechanics`、`classical observables`、`integrable systems`、`hamiltonian chaos`、`finite-time exponents`、`nearby trajectories`、`stability condition`、`quantum operators`、`tunneling rates`、`wave packets`、`evolution equations`、`on-average exponential growth`、`infinitesimal uncertainties`、`kam-type systems`、`linear systems`、`classical chaotic system(s)`。
4. **carnap 留池中的高价值项**：`quasianalysis`、`structural concepts`、`structure-preserving mappings`、`semantic truth`、`tarski’s semantics`、`tarski’s extensional semantics`、`syntactical rules`、`syntactic method`、`standard logical connectives`、`second-order quantifier`、`sentential operator`、`statistical probabilities`、`symbolic language`、`spacetime points`、`sense modalities`、`scientific sentence`、`scientific confirmation`、`semantic probability`、`primitive recursive arithmetic`、`ramsification`、`unrestricted universal quantifiers`、`zermelo-frankel set theory`。
5. **`type` 误标**：`chaos definition`、`philosophical issues` 两条在队列中 type=person，实际均为泛称短语；已在 basis 内注明，未改队列文件（只读边界）。
6. **`work_line` 侧未出片**：`truth and confirmation`（Carnap 1935 Wahrheit und Bewährung 英译题名）、`implies chaos`（Li & Yorke 1975 题名后半）按 BRIEF §2.7 应走 work_line，但本片按队列出口词表只可给 `work_line`；两条已判 reject 类而非 work_line，理由记于 basis。若主代理要求补出作品行，请据此二条另建。
