# 11 件 pilot 复跑记录（2026-11-28）

- 范围：`t175-pilot-plan.md` 的 11 件；全部内部边界
- 性质：**P3 双轮全量审校完成**——sg-01 全量初审 11/11（actor `glm-main`＝GLM-5.3-Flash）＋sg-02 全量复审 11/11（actor `deepseek-sg02`＝DeepSeek-V4.1-Flash，2026-11-28 用户模型切换后指定）；均按用户裁定"禁止抽审查，全量"执行
- 独立性如实记录：sg-02 与初译 `trae-main` 同底层模型（DeepSeek-V4.1-Flash）——名义 actor 两两不同满足 ADR-0093 机检，同源风险已在逐件记录披露
- 结论：双轮均**通过**（无 Critical／Major）；sg-02 纠正 sg-01 一处猜疑（Haugeland 标题经联网证伪）；P4 已 11/11 首算（按问题单，评估者同源风险披露），P5／P6 未执行。**G5 仍未通过，不得扩量。**

## 1 逐件状态（P3 双轮）

| 件 | P0 | P1 | P2 | P3 sg-01（全量） | P3 sg-02（全量） | P4 | P5 | P6 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| h/habermas | ✓ | ✓ | ✓ | **通过**（重做，抽审作废） | **通过** | 首算 98.56 | 未执行 | 未执行 |
| l/logic-preference | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 96.63 | 未执行 | 未执行 |
| e/environmental-aesthetics | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 97.00 | 未执行 | 未执行 |
| i/imprecise-probabilities | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 99.46 | 未执行 | 未执行 |
| a/action | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 99.83 | 未执行 | 未执行 |
| a/axiom-choice | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 100.00 | 未执行 | 未执行 |
| n/newton-principia | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 100.00 | 未执行 | 未执行 |
| l/logic-dynamic | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 98.45 | 未执行 | 未执行 |
| j/japanese-aesthetics | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 97.80 | 未执行 | 未执行 |
| k/kokugaku-school | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 98.39 | 未执行 | 未执行 |
| d/digital-art | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 100.00 | 未执行 | 未执行 |

## 2 sg-01 全量初审要点（复核见各 `sg01-<slug>.md`）

| 件 | 中文侧要点 | en 源候选 |
| ---- | ---- | ---- |
| habermas | Minor 9（"科学之王"queen 意象）；discourse principle 异译（商谈原则 vs 话语原则） | 8 |
| logic-preference | Minor 9（C8 公式内英文缺口） | 3（R3 ψ similar to ψ 等） |
| environmental-aesthetics | Minor 8（**Muir 篇名"远观"应"近观"**） | 12 |
| imprecise-probabilities | 术语异译 2（信态／信度状态；弹珠／球）；数学复算全对 | 0 |
| action | Minor 1（Rugen"杀死自己父亲"指派错） | 8（含 Libet 'action potentials' 概念性） |
| axiom-choice | 零发现；数学全对 | 2（Lindenbaum 正文 Mostowski vs 引用 Tarski） |
| newton-principia | 零发现 | 1 |
| logic-dynamic | Minor 1（"托尼·霍尔"增译） | 1 |
| japanese-aesthetics | Minor 5（Rickert 混排、市川崑、泼墨/破墨双名等） | 2（golden Tai-an 史实疑误） |
| kokugaku-school | **《神祇志》应《神祇式》**、汉心/汉意、mono no aware 跨件 | 2 |
| digital-art | 零发现（Ackermann 译注完整） | 2（Haugeland 标题、TeamLab 年份） |

## 3 sg-02 全量复审结果（复核见各 `sg02-<slug>.md`）

| 件 | sg-02 新发现 | 对 sg-01 移交项的关键复判 |
| ---- | ---- | ---- |
| habermas | N1 addressees 异译（受众／承受者）；N2 节号格式（§7.1 转写） | 采纳 8、部分 1、保留 1（T2 话语理论） |
| logic-preference | 无 | 采纳 6、部分 2、保留 1 |
| environmental-aesthetics | N1 "如上所述……含糊"语义微偏 | Muir 篇名等 7 项采纳 |
| imprecise-probabilities | N1 "之所以……之所以"句式重叠；N2 "对 H 信念"脱"的" | 信度状态统一等采纳 |
| action | 无 | Rugen 指派（优先）采纳；en 候选 8 确认移交 |
| axiom-choice | 无 | en 候选 2 确认移交；译注①②③在位 |
| newton-principia | 无 | en 候选 1 确认移交 |
| logic-dynamic | N1 "但一般而言，我们有"后**句法断裂**（分段）；N2 "非确定地确定"叠字 | 托尼·霍尔采纳 |
| japanese-aesthetics | N1 漏译英文功能词（archery 等 5 词） | 市川昆、Rickert、破墨统一等采纳；golden Tai-an 确认 en 史实疑误 |
| kokugaku-school | 无 | **《神祇式》采纳（联网三源凭证）**；汉心/汉意等确认移交 |
| digital-art | 无 | **E1 撤销**：Haugeland "Analog and Analog" 系作者故意标题（PDC DOI 页＋德语重印版作者自述＋Katz 2008 三源证伪 sg-01 猜疑）；E2 确认移交 |

## 4 证据

* 逐件记录：`results/pilot/<slug>.json`（P3.sg-01／sg-02 双条，scope=full）；汇总：`results/pilot/run-summary.json`。
* 详录：`results/pilot/sg01-<slug>.md`、`sg02-<slug>.md`（各 11 件）。
* steps／journal：各件 `tasks/<letter>/<slug>.json` 与 `journal/<letter>/<slug>.ndjson` 追加 glm-main（sg-01）与 deepseek-sg02（sg-02）条目。
* competence：11 件 `competences` 含 glm-main 与 deepseek-sg02（四字段齐，CLI 登记）。
* 联网凭证：神祇式（ja.wikipedia／デジタル延喜式／國學院大學）、Haugeland 标题（PDC DOI／d-nb.info 重印版／Katz 2008）。

## 5 阻塞与下一步

1. **P4 计分**：抽样计划已出；ISO 5060 人工评分需独立评估者（`rules/evaluator-registry.json` 双评制）。
2. **P5 编校**：八项编校需真实样本与 copyedit／proofs；当前无件级产物。
3. **P6 发布预演**：无 release sign-off 与件级归档。
4. **修正清单待执行**：sg-01／sg-02 两轮移交的中文侧 Minor（habermas discourse principle、Muir 篇名、Rugen 指派、神祇式、addressees 异译、logic-dynamic 句法断裂等）尚未动文——两轮均按 pilot 性质"只留痕不改文"；经用户授权后按 rv-01 处置。
5. G5 放行仍需 P4 计分／P5／P6 与基线测量；本轮不改变 G5 结论。
