# 073 I 组以外全量复核（2026-12-20）

- 范围：073 的 A（含单列 A0.0／A0.0b／A0b／A0c）、B、C、D、E、F、G、H、Z；**不推进 I 组**。
- 依据：`tasks.md`、`ren-wu-shu-073.md`、`spec.md`、各组报告与 result 文件；以现行工作树实跑复核。
- 复核命令（均退出 0）：`sep check --all`（28/28）、`sep golden --all`（53/53）、`cargo test --locked`（全 suite）、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings -D unsafe_code`、`cargo deny check`、`cargo doc --no-deps`、`sep audit citations scan`（2,422 件／316 行）、`sep audit citations check`（正本 316／镜像 SHA 一致）、`sep check termbase-parity`（6/6）、`termbase check --kind terms|persons --idempotent`（10,030／4,935，真）、`termbase render --check`（两表 up_to_date）、`sep termbase relations --all`（rows 14,965；① 25／② 510／③ 49）。

## 1 分组结论

| 组 | 状态核对 | 复核结论／发现 |
| ---- | ---- | ---- |
| A | A 42／43，A4.3 等日历（0／4 netbuild 记录）；单列 4／4 | 计数与任务清单一致；A4.3 确未到期，不伪造记录；余项挂日历 |
| B | 5／5 | B3 本地 optional parity 6/6、CI 红绿 run 与 T091 复跑已实跑复核；`069 tasks` T048／T050／T091 行尾仍留旧“待收口”文字，**已补收口注记**；B1／B2／B4／B5 证据在位 |
| C | 3／3 | C2 报告顶部原无历史横幅（§1–§6 v1/v2，§7 v3），**已补历史快照提示**；C3 代码／测试随全 suite 通过；C1 run 证据在案 |
| D | 7／7 | D1 49／D3 27 判例／D5 289（H 166／C 106／D3 12／R 1／F 4）／D6 334，与现行 `relations` 25／510／49 一致；`d7_closure` 全 6 例通过；D6 四条“非英语查无”**已补为 ADR-0087 终态记录**；D5 剩余 1 条改定候选（《宗义摩尼鬘》）内容问题**待用户裁定** |
| E | E2／E3／E4 完成，E1／E5 部分完成 | E3 L4 7,619 条 0 未分、E2 L3 20,140 三态、E4 L5 5,294 五态及 100 条 und 复核均通过对应测试（`e2_l3`／`e3_l4`／`e4_l5`）；**E2／E4 仅完成产出验收，1,165 条书名汉译／登记、68 条补列与 2,768 条新登记实际写 TBX 未执行**（需用户确认验收口径，见 §3）；E1 余 2,123 条人工复核（term_shape 1,631＋B_check 492）；E5 已 dry-run 但池 `layer/triage` 未写 |
| F | 3／3 | F1 B3 复核发现 22 条 `editorial` 按 q1-cite C-4 必标 `to_verify`，此前被清除，**已补回并在 note 记账**；镜像 SHA 由 `faef6af02b7c4559` 更新为 `7084a5ce2efa32f5`，`citations check` 绿；F2／F3 证据与代码通过 |
| G | G1 完成；G2 等 I 回传 | G2 依赖 I 组回传，保持未开始，不假闭 |
| H | H1 部分（影子至 2027-01-04／从严 2027-01-15）；H2–H4 完成 | `toc-titles` 28 门内通过；H1 状态记录“待主代理”文字已于 2026-12-20 回填核实；观察期未满，不提前关闭 |
| Z | Z1–Z8 未开始 | Z1 依赖 E 完成（E1／E5 未闭），Z4／Z5 等 I，Z6 依赖 Z5／H1；均不可提前勾选，Z 计数 0／8 保持 |

## 2 本轮修正（已在工作树，待提交）

1. **F1 规范校正**：22 条 `editorial`（`english_source=editorial`，无通行英译）按 `specs/060` q1-cite C-4 恢复 `to_verify` 标记；`citations.json` note 记“B3 已核…editorial，to_verify”；`sep audit citations mirror` 重建，`ledger_sha=7084a5ce2efa32f5`；同步 `README.md`、`f1-report.md`、`f-group-audit`、`tasks.md`、`ren-wu-shu`、`spec.md`、执行日志、`CHANGELOG.md`。原“B3 已逐条核”结论保持（原待核项 0），非重新打开 B3。
2. **状态与历史口径同步**：
   - `spec.md` T056–T058 W6 行由“部分完成（F1 部分）”改“完成（F1／F2／F3）”。
   - `069 tasks.md` T048／T050／T091 行尾补 2026-12-19 收口事实（Rust parity 6/6、CI 红绿 run、T091 现行复跑）。
   - `ren-wu` A3.6 边界中“2 条候选待 B3 定性”改为已定性 waived；I 组表 I32／I33 状态由“未开始”改“已完成”。
   - E1／E5 状态由“未开始”改“部分完成”（实有 2026-12-05 机检分层／dry-run 产物）。
   - D6 四条“非英语查无”按 ADR-0087 记为 `—` 终态并落 `d6-report.md`。
   - C2 报告补历史快照横幅；H1 状态记录标注 tasks／任务书／spec 已回填。
3. **测试**：E2／E3／E4 三个验收测试、全 Rust suite、D7 六例、全部 28 门与 golden 全绿；未改 TBX、未写池、未动 I 组产物。

## 3 待用户裁定的问题

1. **E2／E4 验收口径**：本轮按任务书“产出清单验收”关闭（E2 三态、E4 五态，`e2_l3`／`e4_l5` 测试绿），但实际写库未做：E2 1,165 条 `in_catalog` 书名汉译与登记、E4 68 条补原文列与 2,768 条 `new_candidate` 新登记写 TBX。**建议**：维持 E2／E4 分层产出验收关闭，实际写库留待写队列另行批准（不在当前 E 组只读层越权写库）；若要求“实际写 TBX 才算完成”，则 E2／E4 应重开为部分完成并列待写项。
2. **D 组书名《宗义摩尼鬘》**：`Nyāyasiddhāntamañjarī` 不能与 `muktāvalī` 共用“摩尼鬘”，但未检得权威汉译；建议按 `rules/03` 保留梵文原题 `Nyāyasiddhāntamañjarī`（不臆造译名），或批准拟译《正理宗义花鬘》。需用户二选一后写 TBX 并同步 D5／D7 现行计数。
3. **E1 人工复核与 E5 写池**：E1 余 2,123 条须逐条回源／联网（非机械替换可代）；是否按小批继续（先做 B_check 492 条，再做 term_shape 1,631 条）？E5 的池 `layer/triage` 写入须待 E1 完成且经写队列批准。

## 4 用户裁定与回填（2026-12-20）

- **E2／E4**：用户选 2——在 I 组后置基础上**重开并补写库**；E2／E4 改部分完成（E 组 1／5，合计 119／73／46）。待办：E2 1,165 条书名汉译与登记写 TBX；E4 68 条补原文列＋2,768 条新登记写 TBX。
- **《宗义摩尼鬘》**：用户指示继续联网查论文；已检索 Exa（中文论文／书目）与 Bing：中文可见的《正理之花》系 Jayanta 的 Nyāyamañjarī（另一书），未检得 `Nyāyasiddhāntamañjarī` 权威汉译；仍待进一步检索或用户定名，不写 TBX。
- **E1**：用户选择先核 B_check 492 条（随后再 term_shape 1,631）；E5 写池仍待。

## 5 后续补记（2026-12-20）

- E1 B_check 492 已核证并入 `pool-l1-final.tsv`：batch20 100 条（A 91／C 9）、batch21 392 条（A 383／C 9），B_check 清零；final 3,006 条＝A 1,021／C 1,894／I 51／W 35／R 5；E1 余 **1,631** 条 term_shape；证据 `e1-bcheck-report.md`、`e-group-report.md` §7、`sep-core/tests/e1_l1.rs`。计数不变 119／73／46。
