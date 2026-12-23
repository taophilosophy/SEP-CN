# 11 件 pilot 复跑记录（2026-11-28）

- 范围：`t175-pilot-plan.md` 的 11 件；全部内部边界
- 性质：**P3 双轮全量审校完成**——sg-01 全量初审 11/11（actor `glm-main`＝GLM-5.3-Flash）＋sg-02 全量复审 11/11（actor `deepseek-sg02`＝DeepSeek-V4.1-Flash，2026-11-28 用户模型切换后指定）；均按用户裁定"禁止抽审查，全量"执行
- 独立性如实记录：sg-02 与初译 `trae-main` 同底层模型（DeepSeek-V4.1-Flash）——名义 actor 两两不同满足 ADR-0093 机检，同源风险已在逐件记录披露
- 结论：双轮均**通过**（无 Critical／Major）；sg-02 纠正 sg-01 一处猜疑（Haugeland 标题经联网证伪）；P4 已 11/11 首算；P3 于 2026-11-30 完成修正后 sg-03 重签；P5 编校／P6 内部发布预演 11/11；基线 `pilot_measured`。**G5 通过（内部 pilot）；扩量须另行补测工时指标。**

## 1 逐件状态（P3 双轮）

| 件 | P0 | P1 | P2 | P3 sg-01（全量） | P3 sg-02（全量） | P4 | P5 | P6 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| h/habermas | ✓ | ✓ | ✓ | **通过**（重做，抽审作废） | **通过** | 首算 98.56 | pass | pass |
| l/logic-preference | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 96.63 | pass | pass |
| e/environmental-aesthetics | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 97.00 | pass | pass |
| i/imprecise-probabilities | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 99.46 | pass | pass |
| a/action | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 99.83 | pass | pass |
| a/axiom-choice | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 100.00 | pass | pass |
| n/newton-principia | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 100.00 | pass | pass |
| l/logic-dynamic | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 98.45 | pass | pass |
| j/japanese-aesthetics | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 97.80 | pass | pass |
| k/kokugaku-school | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 98.39 | pass | pass |
| d/digital-art | ✓ | ✓ | ✓ | **通过** | **通过** | 首算 100.00 | pass | pass |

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

## 5 本轮收口与限制

1. **P3 重签**：用户 2026-11-30 授权；11 件 sg-03 以 `user` 重签，覆盖 45 项修正后文本；记录 `sg03-resign-2026-11-30.md`。
2. **P4 计分**：11/11 首算；评估者与初译同底层模型，同源风险已披露（`score-*.json`）。
3. **P5 编校**：11 件八项记录（`editing-*.json`、`p5-2026-11-30.md`）；proofs／index 在内部 pilot 为 n/a；newton 3 图 alt 已补。
4. **P6 预演**：11 件 release sign-off＋八类归档 manifest；`check_governance --archive` 11/11 `ok:true`（`p6-2026-11-30.md`）。
5. **基线**：`rules/metrics-baseline.json` → `pilot_measured`；5/8 有值；`pe_hours`／`cycle_cost` 无工时记录留 null，扩量前补测；不设阈值。

**限制**：G5 结论只覆盖内部 pilot；P6 不是公开发布；Minor 未独立双评，`reviewer_consistency` 仅按 Critical／Major 层记录。扩量须用户另行裁定。
