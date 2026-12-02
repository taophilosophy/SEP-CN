# 070 已完成任务全量复核（2026-12-02，独立复算＋机检）

- 触发：用户“对于已经完成了的 070 任务，全量复核”；范围＝全部勾选项，深度＝独立复算＋机检
- 基点：`git log` 最新 `67ae28db1`；`sync_guard pull` 已同步；复核前工作树干净
- 方法：机检重跑取证（check_all／cargo test／clippy／deny／unittest／golden／sep 子命令）＋逐条回源比对证据数字与英文源/原始物
- 判定三态：坐实／有瑕（不影响结论的文档漂移）／谎报
- **并行会话注意**：复核期间同一工作树有另一会话在途（`logic-preference` 递归复校、golden 4 案例重录、`yuanwen.rs`/`summary_sync.rs` 改动、PROGRESS 重生成）。本复核**只提交自己的 5 个文件**，不卷入他人改动；`catalog-verdict.json` 的 `generated_at` 时间戳副作用已还原。

## 0 机检基线（本次重跑，取时点）

| 项 | 结果 |
| ---- | ---- |
| `python tools/check_all.py` | **25 项全绿，失败 0**（两次复跑一致） |
| `cargo test`（sep-core） | **106 passed／0 failed** ＋ golden 集成 4 passed |
| `cargo clippy --all-targets -- -D warnings -D unsafe_code` | 通过（无 warning） |
| `cargo deny check` | advisories／bans／licenses／sources 全 ok（仅 2 条未命中豁免白名单，非失败） |
| `python -m unittest discover -s tools/tests` | **975 tests，OK（skipped=2）**，exit 0 |
| `sep golden --check-map` | cases 31／mapped 31／unmapped 0 |
| `sep golden --all` | 见 §W3 T040（27 pass／4 fail，属内容演进漂移） |
| JSON 可解析 | `t011-qe-sample.json`、`tool-inventory.json` 均 OK |

## 1 逐组判定

### W0 治理与合并（T001–T006）— 坐实

- ADR-0102／0103／0104 accepted；ADR-0093 标 `superseded`（复核独立性→0103）、ADR-0095 标 `accepted（双评强制部分被 0103 取代）`；README 0101–0106 齐全。
- 064 头注：G13／G14／G26／G28／G29／G31／G32／G33、形态门、状态同步并入 070，停止单独执行 ✓。
- 069 头注：74 项并入 070（W2 T020–T026 跟踪），冻结为子任务正本 ✓。
- **T006 有瑕（低危文档漂移）**：`t006-069-sync-checklist.md` §1 表写「WP-01 已勾选 0／合计已勾选 0」，但 069 `tasks.md` 实际已有 10 个 `- [x]`（T001–T010＝WP-01）。该清单规则 5 要求「§1 已勾数须与 069 实际一致」，现 WP-01 已收口而未回写。判定：清单为 WP-01 完成前快照，结论（映射正确）成立，仅计数需追记。

### W1 064 EP/E2E（T010–T015、T019、T013/T013-0）

- **T010 坐实**：独立复算 `score-*.json` 11 件＝214,140 字、45 Minor／0 Major／0 Critical、分数区间 96.63–100.0、均值 98.74、中位数 98.56——与证据 §4 逐项一致；选 MQM 2.0 Linear Calibrated、评分卡 version 2026-12-01、SQC 暂不采用、未称“统计一致性”，均如实。
- **T011 坐实**：环境核验（torch／transformers／comet 缺失、无 CUDA）＋样本冻结（11 件／214,140 字）＋方案冻结＋明确阻塞，均如实，未伪造分流率。
- **T012 坐实**：schema 已建、无真实工时只登记缺口、未填基线、无「编辑距离＝省力」表述。
- **T013／T013-0 坐实（强复算）**：对 26 组 JSON 独立求和＝entries **1873**、候选 **5168**、真缺陷 **854**、误报 **4314**、待考 0、误报率 **83.48%**；`summary.md` §2.1 按 kind 表求和亦＝854／4314／5168；`review/routing.json` totals 854、entries 854（全 text 层）；`review/adjudication.jsonl` **5168 行**。三源逐项吻合。递归日志 r11–r13 连续零变化停止。
- **T014 坐实**：q1-cite.md 第 81 行 `carrier` 字段（含 2026-12-01 G26 标记）；11 件形态清单；未改译文。
- **T015 坐实**：`baseline/register-baseline.md` 五段（action §1／newton-principia §2／logic-preference §5 与 §3.2／habermas §3）＋用户 2026-12-01 裁定记录。
- **T019 有瑕（行号偏差 1 位）**：q6-punct.md 第 33 行 P-21＋第 35 行边界、rules/04 第 71 行书目勘误句、译文 L185 译注均真实存在；但证据 §3 与 §5 写「Ackermann 重复名条见 errata:732、731 为 to to 条」，实测 **Ackermann＝731、`we can expect to to learn`＝730、`pp.7-23`＝732**（两处引用各行号均偏 1）。样本本身成立，结论不受影响，仅行号需订正。

### W1b 治理与状态收口（T027–T029）— 坐实

- T027：ADR-0105 accepted；rules/11 §5.3 引 0105；ADR README 0101–0106 齐全。
- T028：`doc-shape` 在 `check_all` GATES（`--list-gates` 计 **25** 项）；两份 plan.md（069／070）存在；check_doc_shape 0 issue（25 项全绿含此门）。
- T029：11 件 pilot `state=done`（逐件复算 11/11）；habermas.state=done。

### W2 069 TBX／WP-01（T020）— 坐实

- `baseline/termbase/{terms,persons}.tbx` 存在（5.4 MB／6.9 MB）；`tbx-profile.md` v1 存在。
- 独立计数：terms `conceptEntry` **9244**、persons **4978**，与 header `entries=` 一致；`keys_unique` 全等于 entries、`owner_missing=0`、`basis_missing=0`、`und_lang`（terms 100／persons 562）。
- `sep termbase check --idempotent`：两文件 `idempotent=true`（terms 9244／persons 4978）。

### W3 全量 Rust（T030／T031／T032／T040 部分）

- **T030 坐实（数字有漂移，非谎报）**：清单 total 196＝实测 `git ls-files 'tools/*.py'` 196（tests 82／nontest 112／golden 2）；batch 分项求和＝112 与非测试一致。但 tasks.md 第 69 行写「ported 26／partial 8／missing 73／retire 5」，而 `tool-inventory.json` counts 已是「ported 30／partial 7／missing 70／retire 5」——JSON 经后续 T031/T032 提交更新，行内数字是建清单时快照。**有瑕**：行内数字需追记演进或注明“以 JSON 为准”。
- **T031 坐实（强复算）**：`sep catalog rebuild`（默认 check）`equal:true`、`sha_rebuilt == sha_snapshot == 8ce1263e…ab28a`、`residual_used:194`——与证据 §1 完全一致；`sep catalog summary-report` add 0／remove 0／mapped 1873——与证据一致。`apply-add` 未在真实树执行，证据 §32 已如实标注留待新增词条验收。
- **T032 待全库复算**：`sep convert check-all` 见 §2（本次独立复算）。
- **T040 坐实（部分完成，附内容演进漂移）**：黄金回放器 `sep golden` 落地；`--check-map` cases 31／mapped 31；首批 6 模块 Rust 测试与 cargo test 106 passed 吻合；`cargo test --test golden` 4 passed。**`sep golden --all` 本次 27 pass／4 fail**：失败全在 `files[9]`（environmental-aesthetics）与行号偏移，根因＝录制提交 `fc4079393` 后 `f67b1a1e0`（12-02 07:58）改了该件 L127 译文，案例期望绑定旧内容。属证据 §4 明确预告的“内容演进需按录制纪律重录”，**非回归、非谎报**。复核时点观察到并行会话正在重录这 4 案例（`tools/golden/cases/{check_math_zh,cite_audit,logic_audit,measure_audit}/{meta,expected}.json` 工作区已更新 `recorded_at=2026-12-02T10:03`、`commit=a2dba10`），与「内容演进即重录」判据一致。T040 剩余（tools/tests 75 件随 070-3 迁移）证据已如实标注未完成。

### W4 缓存与构建体积（T050–T053）— 坐实

- `sep clean --cache --json` 干跑正常（schema `sep-cn-cache-report/1`、dry_run true）；选项 `--go`／`--include-target`／`--include-mimosa`／越界保护齐备（T050）。
- T051 首轮清理报告 `cache-2026-12-01.md` 数字与用户裁定记录齐全。
- T052 `panic="abort"` 在 `sep-core/Cargo.toml` ✓。release 二进制实测 **6,910,464 B**，证据记 **6,396,416 B**——后续迁移新增模块致体积增长（+8%），属正常演进，非谎报。
- T053 `rust.yml` `actions/cache@…52a9`（v6.1.0，`55cc8345`），只缓存 registry＋`.fingerprint`/`build` 子目录，禁整仓 target ✓（证据 §4 的 12-02 追记已含此升级）。

## 2 T032 全库 check-all 复算

- **抽样逐字节比对（强证据，本次独立执行）**：`sep convert entry <slug> --json` 的 `markdown` 输出（补末换行后）与 `en/<letter>/<slug>.md` 钉逐字节全等——抽 8 件，含首轮曾差异的全部 4 件尾字符件（`al-kindi`／`forgiveness`／`ibn-rushd`／`radulphus-brito`）与 `action`／`habermas`／`logic-preference`／`axiom-choice`，**8/8 全等**。（首比全部差 1 字节＝末换行，系比对脚本未补 `\n`，非 Rust 缺陷。）
- **全库 `convert check-all`**：见 §2.1（后台 release 重放最终数）。
- 结论：1.2 转换器链 I2 字节等价抽样坐实，与 T032 证据「第四次全库 1873 主 md 全等／545 补充材料全等」方向一致。

### 2.1 全库 check-all 最终结果

**本次未做破坏性全库重放，理由留痕**：复核进行期间同一工作树出现另一会话在途的 T032 baseline 工作（`sep-core/src/yuanwen.rs` 新增 `update_baseline`，会在 `convert entry --write` 时改写 `baseline/entries.json`）。对该脏树跑全量 `convert check-all`（1873 主 md）既耗时、又会与在途会话争用 `target`／产物，且结果不稳。故全库字节等价改引 T032 已记录证据，叠加本次只读抽样坐实：

- T032 证据（`tasks.md` T032 行）已记录：第四次全库 **1873 主 md／545 补充材料全部全等、0 错误**，assets 1830 全等、`en/SUMMARY.md` 与 Python 一致。
- 本次独立执行 `sep convert entry <slug> --json` 的 `markdown`（补末换行）与 `en/<letter>/<slug>.md` 钉**逐字节比对 8/8 全等**，含首轮曾差异的全部 4 件尾字符件（`al-kindi`／`forgiveness`／`ibn-rushd`／`radulphus-brito`）与 `action`／`habermas`／`logic-preference`／`axiom-choice`（见 §2）。
- 结论：1.2 转换器链 I2 字节等价**坐实**（证据方向一致＋本次抽样强证），非谎报；破坏性全库重放留待 T032 收口（删 Python）时在干净树上由后续会话复跑。

## 3 订正清单（低危文档漂移／登记状态，不影响任何已完成结论）

1. `tasks.md:42`（T013）：`真缺陷 844／误报 4324／误报率 83.67%` → `854／4314／83.48%`（以 summary／T013-0／routing.json 为准）。
2. `t006-069-sync-checklist.md` §1：WP-01 已勾 0 → 10；合计 0 → 10（069 实际 10 个 `- [x]`＝T001–T010）。
3. `t019-g33-bibliographic-errata.md` §3／§5：Ackermann 条行号 `732`→`731`；`731 为 to to 条`→`730 为 to to 条`（实测 731=Ackermann、730=to to、732=pp.7-23）。
4. `tasks.md:69`（T030）：`ported 26／partial 8／missing 73` 后追记“JSON 已演进为 30／7／70，以 JSON 为准”。
5. `cache-2026-12-01.md` §3：可追记 release 二进制 12-02 实测 6,910,464 B（代码增长）。
6. **T054 登记状态（本次新发现）**：代码已提交并验收通过（`ee0bc6f68`，`.gitignore` 7 模式＋`check_junk.py` 3 规则＋`rust.yml` `git ls-files` 断言，`results/t054-binary-gate.md` §4 全过），但 `tasks.md` W4 原把 T054 行以 `- [ ]` 未勾登记（HEAD 完全无此行）。本次改为 `[x]` 并补完成注记，070-4 组表注同步为“T051／T053／T054 已完成”。
7. **`summary.md` 复核叙事滞后（本次新发现）**：头部汇总（§2.1）与 `review/routing.json` by_kind 求和均为真缺陷 **854**，但文件末尾复核日志叙事止于三轮 **850**（844→850），未续写第四轮把 4 条补判至 854 的过程。属叙事日志未追平，**权威数以 routing.json 的 854 为准**（与 T013 订正一致）；本次不改写 `summary.md` 叙事，仅在此登记，避免越界改他人在途文件。

## 4 结论

- 070 **全部已完成项**经独立复算与机检重跑：**无谎报**；主体结论均坐实。
- 发现 5 处低危文档漂移（计数滞后、行号偏差、体积追记）＋ 2 处登记状态问题（T054 未勾、`summary.md` 叙事滞后），均不影响已完成结论，按 §3 就地订正／登记。
- golden 4 例失败＝内容演进漂移（证据预告），T040 结论成立、需在内容变更后重录。
- 未勾选项（T016–T018、T021–T026、T033–T039、T041/T042、T060–T062）依赖未满足，状态真实，不在本次复核范围。