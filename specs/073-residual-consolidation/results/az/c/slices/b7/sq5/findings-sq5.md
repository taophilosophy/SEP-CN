# sq5 findings（b7 第五片）

## 一 交件状态

- 队列 200 行**逐行给出出口**，`adjudication-sq5.tsv` 与 `queue-5.tsv` 的 slug+key 集合逐一相等（200/200，无缺无多）。
- 出口分布：`deferred` 70／`reject_fragment` 69／`merge_request` 28／`reject_trunc` 16／`registered` 13／`work_line` 4；`verify`、`person_line` 0 行。
- `registered` 13 条，逐件最多 3 条（chinese-logic-language 3；categories 2；余 8 件各 1），**均未触 cap=4**，无需记“本件 cap 已占满”。
- 概念行 13 ＝ `registered` 13，一一对应；`D_grade` D1 4／D2 9；`subjectField` 全取 36 受控值；`relatedConcept` 目标键全部实存于 `terms.tbx`（大小写按库内字形，如 `Set Theory`、`phrase structure`）。
- `counts-sq5.tsv` 89 行（89 件），`adjudicated`＝`queue`、`deferred`（未入队余量）全 0、`missing_concept` 全 0，`status` 全为“完成”。
- 自检：8／6／6／8 列契约正确；UTF-8 无 BOM；LF；无直角引号（一律弯引号）。`node script/i_c_slice_check.js b7 sq5` → **ALL OK**。

## 二 本轮补裁与自行订正（留痕）

本片前 159 行由前序只读切片产出（宿主两次崩溃后保留），逐行未动。余 41 行（queue 第 160–200 位）本轮续裁。续裁中查出并订正以下问题，逐条登记：

1. **已在册键被重复判 registered（5 条）**：`mental images`（库内 `mental imagery`＝心理意象）、`constitutive rules`（`constitutive rule`＝构成性规则）、`non-existent objects`（`nonexistent object`＝不存在对象）、`human right`（`human rights`＝人权）、`structural equations`（`structural equation`＝结构方程）。依 BRIEF §2 与既有“单复数／大小写变体申请并键、不另立”惯例，一律改判 `merge_request`（译形列仍填在册译名，供并键核对）。
2. **同指在册键被另立（1 条）**：`genuine knowledge` 即库内 `zhenzhi`＝真知（`zh/shu-yu-biao.md:11324`，原文正以 genuine knowledge 括注王阳明用语），改判 `merge_request`。
3. **`work_line` 误用（1 条）**：`Newton’s theory` 为理论名而非书名，判 `work_line` 不合规；改 `deferred`（与在册 `Newtonian mechanics`＝牛顿力学 分工未定）。此项同时消除 grade／exit 错配（C_deferred＋work_line）。
4. **人名截断误判 person_line（1 条）**：`Abraham Ibn` 实为 `Abraham Ibn-Dahoud`（:21）与 `Abraham Ibn Ezra`（:224）的截断首名，非完整人名，改判 `reject_trunc`，定指交 I29；故本片 `persons-sq5.tsv` 仅表头（0 行）。
5. **`person_line` 误用于群称（1 条）**：`moral skeptics` 为群体称名（与 `moral philosophers` 同例），非个人，改判 `deferred`。
6. **依据不合规（41 条）**：续裁行原仅写“首见 <slug>”（缺行号）且无凭据类型；逐条补齐 `首见 <slug>.md:<行号>` 与 `凭据类型：…`。
7. **A_direct 缺译形依据（3 条）**：`valid inference`、`noun phrases`、`mental concepts` 原判 A_direct 但无库内译形用例，改 `B_check` 并补 2026-12-29 联网检索来源（见 §五）。
8. **复数键填了单数译名（5 条）**：`mental images`、`constitutive rules`、`non-existent objects`、`human right`、`structural equations` 的译形列按在册单数键字形填，避免写库时误建复数新条目。

## 三 并键申请（28 条 merge_request）

全部为“库内已有单数／大小写变体、本键不另立”的并键申请，写库时按在册键并案：

| slug | key | 在册目标键 | 异写类型 |
| --- | --- | --- | --- |
| ceteris-paribus | moral obligations | moral obligation | 复数变体 |
| callicles-thrasymachus | moral norms | moral norm | 复数变体 |
| cardano | substantial forms | substantial form | 复数变体 |
| clarke | God’s knowledge | divine knowledge | 所有格异写 |
| chinese-metaphysics | dharmas | dharma / dharmas | 在册双形组成形 |
| chemistry | primary qualities | primary quality | 复数变体 |
| categories | objects | object | 复数变体 |
| causation-counterfactual | possible world semantics | possible worlds semantics | 单数变体 |
| contractarianism-contemporary | utility functions | utility function | 复数变体 |
| color | physical property | physical properties | 单数变体 |
| category-theory | mathematical structures | mathematical structure | 复数变体 |
| causation-medieval | efficient causes | efficient cause | 复数变体 |
| consciousness-animal | conscious experiences | conscious experience | 复数变体 |
| chinese-mind | moral standards | moral standard | 复数变体 |
| corruption | intellectual virtues | intellectual virtue | 复数变体 |
| computer-science | intentional actions | intentional action | 复数变体 |
| church | declarative sentences | declarative sentence | 复数变体 |
| clauberg | created substances | created substance | 复数变体 |
| causation-probabilistic | Simpson’s paradox | Simpson’s Paradox | 大小写变体 |
| causal-explanation-science | Mechanistic explanations | mechanistic explanation | 复数＋大小写变体 |
| cellular-automata | differential equations | differential equation | 复数变体 |
| category-theory | existential quantifiers | existential quantifier | 复数变体 |
| carnap | mental images | mental imagery | 复数＋词形变体 |
| convention | constitutive rules | constitutive rule | 复数变体 |
| consciousness-intentionality | non-existent objects | nonexistent object | 复数＋连字符变体 |
| chinese-epistemology | genuine knowledge | zhenzhi（真知） | 同指异语形 |
| citizenship | human right | human rights | 单数变体 |
| causal-models | structural equations | structural equation | 复数变体 |

## 四 未核证不登记：留池者（附检索凭证）

1. **`conscience` / `epistemic role`**：概念可立（良心在知识获得与辩护中的功能），但 `zh/` 语料“认知作用”“认知角色”“认识论作用”**零命中**；2026-12-29 联网检索（Exa）所见为良知／认知意涵、道德认知功能等近题文献，无 epistemic role 的对译术语。按 BRIEF §2.3“未核证不得登记”，判 `deferred` 留池待译形核定。
2. **`constructive-empiricism` / `Newton’s theory`**：理论名归口未定（work_line 是否收理论名），按 E2 既有做法不再放行，留 `deferred` 待统一口径。
3. **`culture-cogsci` / `moral skeptics`**：群称是否入 persons.tbx 待 I29 判定；本片按“群称不入表”给 `deferred`。

## 五 本轮 registered 13 条的译形依据

| key | 译形 | 档位 | 依据 |
| --- | --- | --- | --- |
| infinite sets | 无限集 | A_direct | 原文语境核＋库内译形核：`zh/a/axiom-choice.md:151`、`zh/l/logic-preference.md:570` 同用“无限集”（前序行） |
| celestial bodies | 天体 | A_direct | 原文语境核＋库内译形核：`zh/e/environmental-aesthetics.md`、`zh/n/newton-principia.md` 同用“天体”（前序行） |
| sexual difference | 性别差异 | B_check | 伊利格瑞《性差异的伦理学》（张念译，南京大学出版社 2022）＋聂康妮、马林刚文（青岛大学学报 2025）；2026-12-29 Exa（前序行） |
| moral discourse | 道德话语 | A_direct | 库内译形核：`zh/h/habermas.md` 4 处“道德话语”（前序行） |
| singular proposition | 单称命题 | A_direct | 库内译形核：`zh/p/propositions-singular.md` 篇题与正文 4 处（前序行） |
| modal knowledge | 模态知识 | B_check | 王文方文（《哲学与文化》2020）＋段玲玲、翟玉章文（《河南师范大学学报》2022）；2026-12-29 Exa（前序行） |
| normative concepts | 规范性概念 | B_check | 陈康文（《中国社会科学院大学学报》2025）＋江畅文（《山东社会科学》2013）；2026-12-29 Exa（前序行） |
| mere means | 单纯手段 | B_check | 康德人性公式（李秋零译《康德著作全集》第 4 卷，2005，437 页）＋俞吾金文（《哲学动态》2011）；2026-12-29 Exa（前序行） |
| individual substances | 个体实体 | B_check | 田书峰文（《世界哲学》2018）＋吕纯山《亚里士多德的实体理论》（中国社会科学出版社 2016）；2026-12-29 Exa（前序行） |
| valid inference | 有效推理 | B_check | 《逻辑学（第二版）》（高等教育出版社 2018，ISBN 978-7-04-050089-9）第四章第四节“有效公式与有效推理”；陈波《逻辑哲学研究》；2026-12-29 Exa（本轮） |
| abstract ideas | 抽象观念 | B_check | 洛克《人类理解论》关文运译（商务印书馆 1983）；贾克防《重新解释洛克的抽象学说》（《山西大学学报（哲社版）》2015, 38(2): 7–12）；2026-12-29 Exa（本轮） |
| mental concepts | 心理概念 | B_check | 赵东阁《从形而上学实体到语言分析》（《哲学进展》2026, 15(5): 218–223）通篇作“心理概念”；刘建荣译赖尔《心的概念》（上海译文出版社 1988）；2026-12-29 Exa（本轮） |
| noun phrases | 名词短语 | B_check | 人民教育出版社中学语文室《中学教学语法系统提要（试用）》（1984）3.1 节立“名词短语”；2026-12-29 Exa（本轮） |

## 六 疑似撞形（只记不并键）

1. **“智者”撞形（`carneades` / `wise person`，前序第 47 位）**：希腊化伦理学 *ho sophos* 的固定称法与智者学派 *sophist* 在中文同为“智者”，库内“智者”已用于非洲贤哲语境；本片不立，留 `deferred`（见该行 basis）。
2. **“真知”多义**：库内 `zhenzhi`＝真知（genuine knowledge）为王阳明用语专条（`zh/shu-yu-biao.md:11324`）；柏拉图 *episteme* 语境另有“真知”（`zh/h/habermas.md:491`）。同形不同义，本片 `genuine knowledge` 并键指向王阳明专条，不新建柏拉图义项，风险记此备查。
3. **`dharma / dharmas` 在册键含斜杠双形**：`chinese-metaphysics` / `dharmas` 作复数并键申请时须按库内双形键，不可拆建新键。
4. **`human right` / `human rights`**：库内单数形未单列，复数键字形为 `human rights`；并键时按复数键，正文单数语境不改登记字形。

## 七 未决（交后续环节）

- `Abraham Ibn`（crescas）截断人名定指：候选为 Ibn-Dahoud（亚伯拉罕·伊本·达乌德，`zh/ren-ming-biao.md:25` 已在册）与 Abraham Ibn Ezra（`zh/ren-ming-biao.md:3235` 仅有 Moses Ibn Ezra 同族行）。源文两处并存，本片不猜，交 I29 回源定指后再建 person 行。
- 三字面零命中键（`draws distinction`／`within certain`／`correct interpretation`）以大小写不敏感与近形（`draws a distinction`／`within a certain interval`／`the (correct) interpretation`）定首见，均判非术语；basis 已记近形行号，便于回源复核。
- `Newton’s theory` 的 work_line 口径（理论名是否收）待 E2 统一；届时本片 `deferred` 可据以改判。

## 八 自检结论

| 项 | 结果 |
| --- | --- |
| 列数 | adjudication 8／concepts 6／persons 6／counts 8 ✔ |
| CRLF | 无 ✔ |
| BOM | 无 ✔ |
| 直角引号 | 无（全文弯引号）✔ |
| counts 闭合 | 89 件逐件 `queue`＝`adjudicated`，`deferred`／`missing_concept`＝0 ✔ |
| 覆盖 200 行 | slug+key 集合与队列逐一相等 ✔ |
| `i_c_slice_check.js b7 sq5` | ALL OK ✔ |

