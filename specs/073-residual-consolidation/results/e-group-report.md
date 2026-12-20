# 073-E 候选池分层执行报告（2026-12-05）

- 范围：073 E1–E5 全部；任务正本 `ren-wu-shu-073.md` §5，执行面 `plan.md` P9-E。
- 基线：HEAD `7308200b1`；池 `tasks/term-pool.json` SHA-256 `0fa2aac0…`（与 A0/I0 钉一致）；TBX `88e1138b…`；persons `74994496…`。
- 分层对账（实测）：L1 15,721＋L2 8,325＋L3 20,140＋L4 7,619＋L5 5,294＝57,099，闭合。
- 纪律：只读池与 TBX，未写库；机检为筛、人审为判（ADR-0070）；禁子代理（ADR-0034）。

## 1 产物与脚本

| 任务 | 脚本 | 产物 | 状态 |
| ---- | ---- | ---- | ---- |
| E1 | `bin/e1_l1.py` | `results/pool-l1.tsv`（14,054 行） | 机检建议档完成；人工复核待分批 |
| E2 | `bin/e2_l3.py` | `results/pool-l3.tsv`（20,140 行） | 机检分层完成；入册候选待译名 |
| E3 | `bin/e3_l4.py` | `results/pool-l4.tsv`（7,619 行）、`pool-l4-q.tsv`（22 行）、`pool-l4-manual.tsv` | 机检＋长片段人工复核完成 |
| E4 | `bin/e4_l5.py`、`bin/e_tbx.py` | `results/pool-l5.tsv`（5,294 行）、`l5-und.tsv`、`l5-und-review.tsv`（100 行） | 对账完成；补列/新登记待写库 |
| E5 | `bin/e5_pool.py` | `results/w5-summary.md` | dry-run 通过；写池待协调 |

## 2 各任务结果

### E1 L1 术语主战场

- 对象 15,721；入队 14,054（`termhood_ok` 由池 I1 守卫保证违例 0；freq≥5 或跨≥2 件）。
- 机检建议：B_check 4,348（unclear 2,249＋term_shape 2,099）、C_deferred 9,670（lowfreq_generic 8,560＋fragment 677＋generic 228＋verbal 108＋bib_frag 62＋struct 31＋trunc 4）、registered 15、person_like 16、work_like 5。
- 抽样复核：B 档含真术语（physical objects、Turing machine、propositional attitudes、definite descriptions）与泛搭配（small number、another context、well known）；C 档 generic 有误杀风险，已收窄为“泛修饰＋泛中心词”，并把 freq<50 且无术语形态者降为 `lowfreq_generic`（deferred，留池待复评），使 B 档压到任务书预期的 3,000–5,000 量级。
- 人工复核：3,006 条已逐条判（freq≥50 的 2,841 条＋term_shape freq≥40 的 165 条；`pool-l1-batch1`–`19.tsv`）：A_direct 547、B_check 492、C_deferred 1,876、I_person 51、W_work 35、registered 5；累积表 `pool-l1-final.tsv`。
- **未完成**：余 2,123 条（term_shape freq<40 的 1,631 条＋已判 B 待查证 492 条）继续分批；追加 `pool-l1-final.tsv`。（2026-12-20 补记：B_check 492 已核完并入 final，B_check 清零，余 1,631 条 term_shape，见 §7。）

### E2 L3 书名／刊名

- 对象 20,140；in_catalog 1,165（title_case 264＋single_cap 701＋latin_work 127＋mixed_title 56＋journal 17）、deferred 18,926、registered 49。
- 判据操作化：freq≥5 且形态合格（Title Case／拉丁书名模式／期刊名／单 token 大写非结构词）才入册候选；`person_like` 1,142 条（两词专名）转 I 组；缩写 457、结构词 13 留池。
- 入册候选均带 `first_source` 作正文用例；termonline 书目库配对未作为阻断条件（判据为“或”，形态＋正文用例已满足），留作可选补充。
- **未完成**：1,165 条入册候选的中文译名与登记。

### E3 L4 引文层

- 对象 7,619；`quoted` 均为 1–4 词短片段，句末标点 0 条。
- 机检＋人工：102 条 ≥3 词长片段全核、30 条短片段抽样；转 Q 22 条（整句例句，清单 `pool-l4-q.tsv`），留池 7,597；0 未分。
- 口径：含主谓结构的整句转 Q；格言/祈使/残句（如 innocent until proven guilty、ought' implies can'）留池，属 Q-T 边界，不裁为术语。
- 22 条为英文整句，F1 的 314 条为非英文引文台账，两者不混；清单留 E3 证据供 F 组对账。

### E4 L5 原文层

- 对象 5,294；registered 164、new_candidate 2,768（cjk 1,111＋foreign 1,468＋arabic 112＋greek 72＋其他 5）、person_like 228、work_like 164、pool 1,970。
- TBX und 源语 100 条逐条人工判：**68 条补 langSec**（德语 30、法语 12、藏语 10、梵语 4、阿拉伯语 4、希腊语 2、韩语 2、拉丁语 1、西班牙语 1、意大利语 1、旁遮普语 1）、**32 条留“—”**（英语短语或语言无显式配对，ADR-0087 终态）。判定表 `l5-und-review.tsv`。
- **未完成**：补列与 new_candidate 实际写 TBX。写库单线程，须与 I 组写队列协调；当前 I 组未启动 27 波写库，TBX SHA 未漂移。

### E5 W5 收口

- dry-run：L1 15,721／L2 8,325／L3 20,140／L4 7,619／L5 5,294＝57,099 闭合。
- triage：deferred 41,430、queued 6,056、person_line 8,614、registered 228、work_line 202、q_layer 22、done 547。
- 池写入未执行：`e5_pool.py --write` 会先校验池 SHA 等于基线，不符即停；待 I 组回传与用户/写队列协调后执行。I33 回传 L2 实数后须按最新池复算一次。

## 3 写库排队（跨组约束）

| 写面 | 内容 | 前置 |
| ---- | ---- | ---- |
| `baseline/termbase/terms.tbx` | E4 补列 68 条；new_candidate 2,768 条经人工判定后登记 | 单线程写；I 组 27 波期间不得并行；写前重钉 |
| `tasks/term-pool.json` | 57,099 条 `layer`／`triage` | 单线程写；写前 SHA 校验；I 组三源对账也写池 |
| `zh/shu-yu-biao.md` | TBX 渲染产物 | 随 TBX 写后 render |

## 4 验收对照（E 组）

| 验收 | 状态 |
| ---- | ---- |
| E1 15,721 全有 layer 标记 | 机检可给出；待 E5 写池 |
| E1 入队者 0 未判 | **部分**：2,841 条（freq≥50）已判；B 档余 2,264 条待人工逐条 |
| E2 入册者有配对或正文用例 | 达（`first_source`）；译名待补 |
| E2 其余 deferred | 达（18,926） |
| E3 7,619 条 0 未分 | 达（22 Q／7,597 pool） |
| E3 转 Q 清单可与 F 对账 | 达（`pool-l4-q.tsv`） |
| E4 5,294 条 0 未分 | 达（五态全有 decision） |
| E4 补列可复核 | 达（`l5-und-review.tsv`，68 条有依据） |
| E4 新登记有 owner／日期 | 清单有 owner／date；实际登记排队 |
| E5 57,099 闭合 | dry-run 达；写池待执行 |

## 5 剩余工作

1. E1 人工裁定余 2,264 条（term_shape 与低频 unclear；分批）：`final`＋`translation` 追加到 `pool-l1-final.tsv`，C 档降 deferred。（2026-12-20 补记：其中 B_check 492 已核完；余 term_shape 1,631 条。）
2. E2 入册候选 1,165 条译名；可选用 termonline 书目库抽样配对。
3. E4 new_candidate 2,768 条人工判定；68 条补列与判定后的新登记写 TBX。
4. E5 写池（layer／triage）与 I33 回传后复算。
5. E 组收口时更新 `tasks.md` 与 `execution-log.md`。

## 6 2026-12-20 验收复核追加

- E2：按任务书验收口径复核通过（20,140 行三态；in_catalog 1,165 全有 `first_source`／owner／date 且无整句；deferred 18,926 有判据；registered 49）；证据 `e2-l3-report.md`、`tests/e2_l3.rs`。1,165 条候选汉译与 TBX 登记不属 E2 产出验收，归后续写队列。
- E3：已完成复核（7,619 条 0 未分；转 Q 22／留池 7,597；`e3-l4-report.md`、`tests/e3_l4.rs`）。
- E4：按任务书验收口径复核通过（5,294 条五态 0 未分；new_candidate 2,768 均有 owner/date；`l5-und-review.tsv` 100 条 68 补列／32 留—）；证据 `e4-l5-report.md`、`tests/e4_l5.rs`。实际 TBX 写入归后续写队列。
- 其余 E1（人工裁定）与 E5（写池收口）待办；本文件 §5 历史待办保留不改写。
- **2026-12-20 用户裁定（E2／E4 选 2）**：撤销“仅验收产出关闭”，E2／E4 改部分完成；待补 E2 1,165 条书名汉译与登记、E4 68 条补原文列＋2,768 条新登记写 TBX。E 组 1／5，计数 119／73／46。E1 下一步先核 B_check 492。

## 7 2026-12-20 E1 B_check 492 收口

- `pool-l1-batch20.tsv` 100 条（A_direct 91／C_deferred 9）、`pool-l1-batch21.tsv` 392 条（A_direct 383／C_deferred 9）已并入 `pool-l1-final.tsv`；B_check 清零。
- `pool-l1-final.tsv` 3,006 条：A_direct 1,021／C_deferred 1,894／I_person 51／W_work 35／R_registered 5；A 行译法 0 空。
- E1 剩余降为 **1,631 条**（term_shape 低频候选尚未进 final）；`sep-core/tests/e1_l1.rs` 通过；报告 `results/e1-bcheck-report.md`。E 组计数不变（1／5，119／73／46）。

## 8 2026-12-20/21 E1 term_shape batch22–33

- `pool-l1-batch22.tsv` 100 条（A_direct 39／C_deferred 51／I_person 3／W_work 3／R_registered 4）；`pool-l1-batch23.tsv` 100 条（A_direct 38／C_deferred 40／I_person 1／W_work 10／R_registered 11）；`pool-l1-batch24.tsv` 100 条（A_direct 39／C_deferred 43／I_person 4／W_work 6／R_registered 8）；`pool-l1-batch25.tsv` 100 条（A_direct 45／C_deferred 44／I_person 3／W_work 6／R_registered 2）；`pool-l1-batch26.tsv` 100 条（A_direct 35／C_deferred 45／I_person 5／W_work 4／R_registered 11）；`pool-l1-batch27.tsv` 100 条（A_direct 33／C_deferred 53／I_person 2／W_work 11／R_registered 1）；`pool-l1-batch28.tsv` 100 条（A_direct 38／C_deferred 48／I_person 6／W_work 5／R_registered 3）；`pool-l1-batch29.tsv` 100 条（A_direct 42／C_deferred 45／I_person 3／W_work 4／R_registered 6）；`pool-l1-batch30.tsv` 100 条（A_direct 33／C_deferred 48／I_person 6／W_work 6／R_registered 7）；`pool-l1-batch31.tsv` 100 条（A_direct 35／C_deferred 51／I_person 3／W_work 7／R_registered 4）；`pool-l1-batch32.tsv` 100 条（A_direct 25／C_deferred 50／I_person 9／W_work 12／R_registered 4）；`pool-l1-batch33.tsv` 100 条（A_direct 75／C_deferred 15／I_person 0／W_work 0／R_registered 10）并入 `pool-l1-final.tsv`。
- `pool-l1-final.tsv` 4,206 条：A_direct 1,498／C_deferred 2,427／I_person 96／W_work 109／R_registered 76；A 行译法 0 空。
- E1 剩余降为 **431 条**（term_shape 低频候选）；`sep-core/tests/e1_l1.rs` 更新通过；报告 `results/e1-term-shape-report.md`。E 组计数不变（1／5，119／73／46）。
