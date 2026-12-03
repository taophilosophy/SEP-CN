# 070 任务清单（rev 3）

> **2026-12-02 三组全量复核（用户批准）**：070-1（T006／T010–T012／T014／T019）、070-4（T028／T051／T053）、070-5（T040–T042／T060–T062）经独立复算全部坐实——已勾项证据无谎报，未勾项（070-5 及其前置 T013／T031–T039）依赖未满足、状态真实。复算含：069 计数、pilot 11 件 214,140 字与分数区间、EP-05 环境核验独立复跑、schema 字段、q1/q6 落点、11 件译文未改、doc-shape gate 25 项、rust.yml 缓存策略、`tools/*.py` 仍 196 个。订正 4 处低危文档瑕疵：T010 §6“统计一致性”措辞、T014 carrier/form 字段名、T019 勘误表行号 731→732、T051/T053 actions/cache 版本追记。详见各 results 文件。
>
> **2026-12-02 后续**：T013／T013-0 已收口（26 组 done）；T040 的 Rust 黄金回放器 `sep golden` 落地并 31/31 全绿（`results/070-5/t040-golden-runner.md`），余 `tools/tests` 随 070-3 端口迁移；T041／T042／T060–T062 仍等 070-2／070-3。
>
> **2026-12-03 三项裁定（已登记，070 暂不执行）**：① T022／T028 的 G9 前提按 extract 语义对账**放行**，T028 解冻；② `create-pdf.yml` **豁免** T055 的“工作流无 `setup-python`”判据（PDF 链保留 Python，ADR-0107 §5）；③ **补 T056**：`specs/053-en-template-audit/bin/reassemble.py`／`page_assemble.py` 迁 Rust，T042 的 CI 面随之复核。证据 `results/rulings-2026-12-03.md`；本轮只登记，不动代码、不删文件、不切 CI。
>
> **2026-12-03 新增 W6（用户批准开工）**：用户指令——Rust 项目结构与工程管理全面优化（缓存／构建／依赖／产物／清理／开源治理／标准对标），本地长期脚本与 CI 全面 Rust 化（CI 必要第三方工具除外）。任务正本 `ren-wu-shu-rust-engineering.md`；T063–T070 为摘要与勾选。Q1–Q8 已裁（2026-12-03）；用户 2026-12-03 批准开工，T063 已完成，T064–T070 进行中；如需变更按任务书 §11 重新裁定。

> 合并来源：`specs/064-flow-spec-audit` 未执行 T179–T181、2026-12-01 全量复核残留 G13／G14／G26／G28／G29／G31／G32／G33／形态门／状态同步（见 `results/064-recheck-2026-12-01.md`）；`specs/069-tbx-standardization` 全部 74 项（T001–T105，其中 74 个编号有效）。069 子任务文本仍以其 tasks.md 为正本；本卡以 WP 粒度跟踪并在完成时两处同步。
> 用户 2026-12-01 新增：所有 `tools/*.py` 长期程序与 1.1／1.2／1.3 全链 Python 按 Rust 重写（ADR-0102）；全项目双审豁免（ADR-0103）；缓存治理并立刻执行（ADR-0104）。
> 2026-12-01 并行分组：070-1～070-4 与 070-T013-AZ 可同时起；070-5 为串行收口。T013 的 `1` 组并入 A，前置与汇总为 T013-0。

## 并行任务组（2026-12-01 用户裁定）

| 组 | 名称 | 任务 | 组间依赖 | 组内顺序 |
| ---- | ---- | ---- | ---- | ---- |
| 070-1 | 064 治理与质量评估 | T006、T010–T012、T014、T019 | 无 | 任务间无依赖 |
| 070-2 | 069 TBX | T020–T026 | 无 | T020→T021→T022→T023→T024→T025→T026 |
| 070-3 | Rust 移植（1.1–1.3＋工具族） | T016、T017、T018、T031–T039 | 无 | T039 先行→T031–T038 分族；T032 为主线；T016／T017／T018 可先起 |
| 070-4 | CI、缓存与形态门 | T028、T051、T053、T054 | 无 | 四项独立；T051／T053／T054 已完成 |
| 070-5 | 测试、删除与收口 | T040–T042、T060–T062 | 070-1～4、T013 | T040→T041→T042→T060→T061→T062 |
| 070-T013-AZ | T013 全量普查 | T013、T013-0 | 无 | T013-0 前置→A–Z 26 组认领→T013-0 汇总 |

- 070-1～070-4 与 070-T013-AZ 是五个可并行的独立组；070-5 等全部组完成后执行。
- **070-1 于 2026-12-01 完成**：T006／T010–T012／T014／T019；证据 `results/t006-069-sync-checklist.md`、`t010-ep04-scorecard.md`、`t011-ep05-qe-blocked.md`、`t012-ep06-pe-ledger.md`、`t014-g26-citation-forms.md`、`t019-g33-bibliographic-errata.md`。
- 同树写仍串行提交；组间只经 `origin/main` 同步，不调用子代理（ADR-0034）。
- **2026-12-03 补立 T056**（归 070-3；组表待 070 开工时一并同步）：CI 直接调用的 `specs/053` 两脚本不在 `tools/*.py` 清单内，另立端口任务。

## W0 合并与治理

- [x] T001 建立 070 卡与合并映射；064／069 头部标注“剩余并入 070，停止单独执行”；保留历史复选框不动。（2026-12-01 完成；`spec.md` §1 映射表；064／069 头注已改）
- [x] T002 立 ADR-0102（全量 Python→Rust，含转换器；取代 064 LPR-3 的禁迁与 §12 范围限制）。（2026-12-01 完成；`rules/adr/0102-全量Python程序Rust化.md`）
- [x] T003 立 ADR-0103（全项目双审豁免；取代 ADR-0093 独立性硬门与 ADR-0095 双评强制部分）。（2026-12-01 完成；`rules/adr/0103-全项目双审豁免.md`；ADR-0093 标 superseded、0095 标注部分取代）
- [x] T004 立 ADR-0104（缓存与构建体积治理；`sep clean --cache` 语义）。（2026-12-01 完成；`rules/adr/0104-缓存与构建体积治理.md`）
- [x] T005 规则同步：`rules/04` 复核独立性、`rules/10` 评估者/双评、`rules/README` 偏离表、ADR-0093／0095 状态标注。（2026-12-01 完成；`rules/04` §复核独立性、`rules/10` §10.4、`rules/README` 偏离⑥、`rules/standards.json` V06）
- [x] T006 069 74 项逐项映射到 T020–T026；建立“069 勾选 ↔ 070 勾选”同步检查清单。（2026-12-01 完成：`results/t006-069-sync-checklist.md`；74 项逐项、WP 汇总与 5 条同步规则）
- [x] T007 064 T179–T181 迁入 T010–T012；064 头注改“R0–R7 完成，剩余并入 070”。（2026-12-01 完成；`specs/064-flow-spec-audit/tasks.md` 头注）
- [x] T008 登记 TBD-00（用户“另外加1”待明确），不猜内容。（2026-12-01 完成；`spec.md` §6、本文件“开放项”）

## W1 064 剩余（EP＋E2E 残留）

- [x] T010 EP-04 评分卡与校准：MQM 2.0（Linear Calibrated／Multi-Range）二选一并记录理由；ISO 5060 评分卡版本化；抽样方案；按 ADR-0103 做单评校准并记录方法/局限；SQC 候选评估。验收：评分卡版本化＋校准记录＋不称“统计一致性”。（2026-12-01 完成：选 Linear Calibrated；scorecard version 2026-12-01；单评 11 件；SQC 暂不采用；`results/t010-ep04-scorecard.md`）
- [x] T011 EP-05 QE 分流试点：CometKiwi／XCOMET 环境核验；可用则在试金石件产分流候选并与人工结论对照，出误分流率与成本；不可用则冻结方案与样本并标阻塞。验收：对照报告或明确阻塞记录；LLM-judge 只产候选。（2026-12-01 完成：环境不可用，阻塞记录与样本冻结；`results/t011-ep05-qe-blocked.md`、`t011-qe-sample.json`）
- [x] T012 EP-06 PE 工时度量：定义“错误类型×方向”字段与计时台账；有真实工时时出分层基线；无工时时只登记缺口。验收：分层基线表或缺口记录；无“编辑距离＝省力”表述。（2026-12-01 完成：字段与 schema；无实际工时，缺口记录；`results/t012-ep06-pe-ledger.md`、`t012-pe-ledger.schema.json`）
- [x] T013 G14 检测器噪声全量普查（用户 2026-12-01 裁定：全量，不抽样）：对 1873 件全部 `en_source_audit` typo 候选逐条人工定性（真缺陷／误报／待考），按字头分批，台账登记每件候选数与定性；产出全库误报率、每件平均人工时与调规则建议；不得用单件外推。验收：1873 件全覆盖（缺件列明原因）＋逐条台账＋全库统计；不填估计值。（并行执行：26 组 A–Z，数字开头 1 件并入 A；协议 `results/t013/protocol.md`，组清单 `results/t013/groups.json`，认领 `results/t013/claims/<组>.json`。**2026-12-02 完成**：26 组全 done，覆盖 1873/1873，候选 5168，真缺陷 854／误报 4314／待考 0，误报率 83.48%（递归复核 r11–r13 零变化收束，以 `summary.md`／`T013-0.md`／`review/routing.json` 三源为准）；`summary.md` 全库汇总）
- [x] T013-0 T013 前置与收口（070-T013-AZ 的 0 组）：核验 `en_source_audit` 离线可跑并记录版本／commit；核验 `rules/11` §5.3＋ADR-0105；核验 `groups.json` 1873 件／26 组／A 161；用一件样本试跑并校验台账 schema；A–Z 收齐后汇总误报率、按 kind 分布与人工时，路由真缺陷，更新 `summary.md` 并勾选 T013。验收：`results/t013/T013-0.md` 前置清单＋收口汇总；26 组 claim 全 done。（前置 2026-12-01 通过；**收口 2026-12-02 完成**：`t013_check.py --all` 全绿，2 条 pending 改判误报＋逐条回原文纠正 3 条误判，854 文字层真缺陷路由清单 `review/routing.json`，236 hard 项处置见 §10；证据 `results/t013/T013-0.md` §9–§11）
- [x] T014 G26 引块承载形态：核对 q1 §6 规范形与 11 件实做，二选一——登记“双语段／中文段＋清单英文”两合法形态，或统一回炉；不得两形并存而无登记。验收：q1 判据表或 `rules/04` 有落点＋11 件形态清单。（2026-12-01 完成：q1 §4 carrier＋§6 B1/B2；11 件清单；`results/t014-g26-citation-forms.md`）
- [x] T015 G28 语域样章基准：按 060 T-17，请用户裁定 3–5 段（分析哲学／哲学史／逻辑各一），建 `baseline/register-baseline.md`；建前 R-g 记“未比对”。验收：基准文件＋用户裁定记录；未裁定则标阻塞，不以自选段冒充。（2026-12-01 完成：用户裁定“五段扩展集”；五段来源 action §1、newton-principia §2、logic-preference §5 与 §3.2、habermas §3；060 T-17 同步 done）
- [ ] T016 G29 渲染层标点扫描：壳仓 `deploy.yml` 部署前或主仓构建后自动跑 Rust 版渲染残留扫描；原 `render-artifact-audit.yml` 已按 ADR-0107 废除（从未运行），不得恢复。验收：工作流接线＋一次实跑工件＋`rules/05` 同步。
- [ ] T017 G31 机检误报词表：建版本化误报词表（logic／register／measure／punct 四器），逐件 rv 记录引用同一清单。验收：词表文件＋四器读取＋回归用例；不得只写“已知误报”散记。
- [ ] T018 G32 术语生命周期：`term_flow` 补“未用撤回”“并键”子命令与审计日志；Rust 术语工具等价层须同步实现，T036 迁移时不得丢失。验收：子命令＋审计日志＋测试。
- [x] T019 G33 书目类勘误承载：在 q6／rv-01 判据单列“书目／脚注定义类勘误”承载（句内译注或书目脚注，不强制圈号），消除与 ADR-0063 照录区的边界冲突。验收：判据表落点＋一件样本。（2026-12-01 完成：q6 P-21＋rules/04；digital-art Ackermann 样本；`results/t019-g33-bibliographic-errata.md`）

## W1b 064 治理与状态收口

- [x] T027 G13 豁免清单治理：为 `rules/11` §5.3 A–E 补 ADR 或登记为规则条款，记录二选一理由。验收：ADR 索引或规则登记＋064 spec G13 状态同步。（2026-12-01 完成：用户裁定补立 ADR-0105；`rules/11` §5.3 引 0105；ADR README 补 0101–0105；064 spec G13 已闭合）
- [x] T028 形态门接线：补 `specs/069-tbx-standardization/plan.md`、`specs/070-full-rust-migration/plan.md`；`check_doc_shape` 入 `check_all`（门禁 24→25）并进 CI 矩阵。验收：`check_doc_shape` 0 issue、`--list-gates` 含 doc-shape、CI 实跑绿。（2026-12-01 完成：两份 plan.md；`GATES` 增 `doc-shape`，`--list-gates` 25 项；`check_doc_shape` 0 issue；`rules/05` 三表同步；CI `34a6c74b` 门禁矩阵含“文档形态三件套”success 且全绿）
- [x] T029 064 状态同步：`results/pilot/habermas.json` 与 `run-summary.json` 改 `done`；064 spec §0／§18 改“11-30 P3 重签后 11 件全部 done”；§2.7／§2.9 的 G1／G11／G19／G24／G25 改已闭合，G13／G14／G26–G33 指向 070；§8／§20 标历史；G5／G16 残留归属登记。验收：四源复算一致、全库无“待 sg-03 重签”残留。（2026-12-01 完成；四源复算一致；G5／G16 归 061/063 文档层；证据 `results/064-recheck-2026-12-01.md`）

## W2 069 TBX（74 项，正本见 069 tasks.md）

- [x] T020 执行 069 WP-01（T001–T010，10 项）：TBX 唯一载体、profile、extract、折叠等价、id、抽取对账、序列化确定性、封存、验收。（2026-12-01 完成：ADR-0106；`baseline/termbase/{terms,persons}.tbx` 与 profile；`sep termbase extract/check`；260 例折叠对账；cargo test 43、clippy、deny、check_all 24/24；证据 `specs/069-tbx-standardization/results/m1/`。**2026-12-02 WP-02 回修**：`md::parse` 原不跳过围栏代码块，误将人名表 `## 登记格式说明` 的 43 行示例抽为记录；已修并重抽，persons 4978→4935，独立行数对账 9244／4935 相等，见 `results/m2/wp02.md` §2）
- [x] T021 执行 069 WP-02（T011–T021，11 项）：add／set／deprecate／rename／check／query、并发原子、拒绝路径、G1–G9、WP 验收。（2026-12-02 完成：T011–T019、T021 完成，write 模块 10 单测、cargo test 119＋4 全绿；T020 G9 经主代理全权裁定改为 **extract 语义对账**——MD 数据行 9244／4935 与 TBX 逐条相等已完成，旧 Python render 旧 profile 字节一致不再作为验收项，render parity 归 T024 归一后 SHA-256 全等；证据 `specs/069-tbx-standardization/results/m2/wp02.md` §2／§4、`results/m3/wp03.md` §3）
- [ ] T022 执行 069 WP-03（T022–T029，8 项）：MD 模板、render、字节 parity、幂等、头注入、check-md、删 Python、WP 验收。（进展 2026-12-02：T022–T027、T029 完成——模板冻结、`sep termbase render/check-md`、归一后 SHA-256 全等、幂等、生成头；`results/m3/wp03.md`；2026-12-03 用户裁定：G9 按 extract 语义对账放行，T028 解冻，待 070 开工执行）
- [ ] T023 执行 069 WP-04（T031–T037，7 项）：写入器清零、读取器清点/回归、站点验证、零新增 Python、WP 验收。
- [ ] T024 执行 069 WP-05（T041–T045，10 项）：切换 ADR、三次 parity、回退演练、文档同步、WP 验收。
- [ ] T025 执行 069 WP-07（T081–T105，25 项）：标准基线、追溯矩阵、TBD 裁决、并发一致性、零 unsafe、DCA、profile 版本化、repair/rebuild、proptest、RNG、采购、观察表、Merkle、无库验证、报告层、Merkle 实现/测试、数量控制、分卷预案。
- [ ] T026 执行 069 收口（T051–T053，3 项）：执行前复核、执行后复跑、结果归档。

## W3 全量 Python→Rust（ADR-0102）

- [x] T030 全量清单：枚举 `tools/*.py`、`tools/tests`、被调用脚本；逐文件登记用途、1.1/1.2/1.3 归属、现有 Rust 覆盖、外部依赖（playwright/cryptography）、迁移批次；产出 `results/tool-inventory.md`＋JSON。（2026-12-01 完成：196 件＝非测试 112＋golden 2＋tests 82；建清单时 ported 26／partial 8／missing 73／retire 5，后经 T031／T032 迁移推进，`tool-inventory.json` 2026-12-02 回写为 ported 56／partial 7／missing 38／retire 11（非测试 112 件口径；回写依据见 `results/t030-inventory-refresh.md`），2026-12-03 再回写为 ported 58／partial 7／missing 36／retire 11（compare 漏记修正＋mech_audit 迁移），以 JSON 为准；无第三方 import；`results/tool-inventory.md`、`tool-inventory.json`）
- [ ] T031 1.1 目录链：`fetch_catalog`／`fetch_entry`／`rebuild_catalog`／`summary_sync`／`sync_official_snapshot`／`catalog_drift`／`check_catalog_network`／`spec_index` 全部 Rust 化；已有部分补齐；验收：最新快照四方重建与钉存全等、G1–G5、删对应 Python。（进展 2026-12-02：`spec_index`／`catalog snapshot`／`fetch_*`／`drift`／`check catalog` 已迁；`rebuild_catalog`→`sep catalog rebuild`，check／build／build-account 逐字节全等；`summary_sync`→`sep catalog summary-*`，report／migrate-plan／dedupe 全等，remove／rename dry-run 计划全等；`check_catalog_network`→`sep check catalog-network --gate` 已迁，2026-12-02 五门与 Python 对账 G1／G3／G4／G5 逐字段全等、G2 仅 `detail` 文案不同而 `ok` 相同；余 apply-add 实跑验收、drift `--assembly` 与删 Python）
- [ ] T032 1.2 转换器链：`yuanwen`／`parser`／`extract_text` Rust 化；I2 字节＋I3 词元流全库重放；含公式、脚注、书目、表格样本；验收：全库 en 与钉全等、转换前后 HTML SHA-256 全等、删 Python。（进展 2026-12-02：全链 `convert_entry` 已迁；第四次全库 **1873 主 md／545 补充材料全部全等、0 错误**；assets 1830 全等、`en/SUMMARY.md` 与 Python 一致；余 baseline `entries.json` 更新与删 Python，待 T031／T041）
- [ ] T033 1.2 辅助链：`en_patch_lib`／`check_en_patches`／`divergence`／`roundtrip_drift`／`rebuild_dir`／`gen_en_summary`／`check_render_artifacts` Rust 化；补丁池、勘误、往返重建全等；验收：逐项黄金＋删 Python。（进展 2026-12-02：`check_render_artifacts`→`sep check render-artifacts` 已迁，四类残留计数与 Python 同逻辑、`code`／`pre`／`script`／`style` 排除与实体反解一致，`results/t033-render-artifacts.md`；divergence verify 已迁（`sep check divergence`，17 单测，浅/深对拍 4847 全等，`results/t033-divergence.md`）；`drift_scan`→`sep drift-scan` 已迁（`action` 联网对拍全等，2 单测，`results/t033-drift-scan.md`）；`en_patch_lib` 由 `patch_pool`／`yuanwen::patches` 完整覆盖（parse／admission／load／apply），登记 ported；`rebuild_dir` 经实测 `check` 口径已坏（3772 假断链，路径未拼 `zh/`）且其余子命令为遗留/一次性，处置=retire（`results/t033-rebuild-dir-retire.md`）；`patch_pack` 仅被 `specs/053` 装配审计与测试引用、无生产调用，列式打包为体积派生，处置=retire（`results/t033-patch-pack-retire.md`）；divergence 的 list／register／unregister 已迁（list 对拍全等，19 单测，`results/t033-divergence-subcommands.md`）；`carry`→`sep check divergence carry` 已迁（临时 git 仓库端到端：合并／快照／钉前移／账目历史全通过，23 单测，`results/t033-divergence-carry.md`）；`patch` 原实现 `lineterm=""` 拼接损坏，处置 retire（`results/t033-divergence-patch-retire.md`）；divergence 功能面收口，删 Python 待 T041）
- [ ] T034 1.3 交割链：`compare`／`detect_updates`／`task_ops`／`journal_lib`／`journal_migrate`／`journal_view`／`repair_loop`／`replay_state`／`migrate_exec`／`progress`／`stage_of` Rust 化；验收：`task_plan` 决策逐条一致＋二次序列化字节一致、journal 只追加、删 Python。（进展 2026-12-02：`stage_of`→`sep stage` 已迁，`--all` 1873 件 JSON 整对象全等、单件/节点抽样一致、7 单测，`results/t034-stage-of.md`；`journal` 原语与 `journal_view`→`sep journal view` 已迁（1873 件 total／core_done 11／mandatory_ok 11／saturate 0／node_count 全等，7 单测，`results/t034-journal.md`）；`replay_state`→`sep journal replay` 已迁（1873 行逐行 0 差异，5 单测，`results/t034-replay-state.md`）；`progress`→`sep progress` 已迁（生成物 91 行逐行全等，仅生成器标识与时间戳两行有意不同，3 单测，`results/t034-progress.md`）；`journal_migrate`→`sep journal migrate` 已迁（干跑报告 tasks 1873／events 3747／done 11／synthetic 1873 全等，5 单测；默认干跑，`--go` 才写，`results/t034-journal-migrate.md`）；`detect_updates`→`sep detect-updates` 已迁（离线夹具全字段全等：from_web 1／synced_skipped 78／queue 1，4 单测，`results/t034-detect-updates.md`）；`repair_loop`／`migrate_exec` 经 `rules/05` 与 ADR-0008/0066 判定为一次性／废弃留档，处置=retire（T041 删除），不迁（`results/t034-retire-legacy.md`）；`compare`→`sep compare` 已迁（`action` 端到端 changes 逐项全等，4 单测，`results/t034-compare.md`）；`task_ops` 核心已迁（9 子命令；`task_plan` ORDER 19／STEPS 56／expected_prev 56 全等，真实任务落盘 12698 字节与 Python 序列化全等，6 单测，`results/t034-task-ops-core.md`；残项：create 的 spec 覆盖 flags、find_zh_doc 三级、term `--docs` 定点、错误码映射，T041 删除前收口）
- [ ] T035 其余检查/审计：`check_images`／`check_layout`／`check_math`／`check_mulu_s`／`check_tables_images`／`check_format_closure`／`check_governance`／`check_model_registry`／`check_qa_scorecard`／`check_risk_matrix`／`check_standard_monitor`／`check_t175`／`check_term_concepts`／`check_tbx_quality`／`check_term_pool`／`check_v2` 等；验收：逐项黄金／集合 parity＋删 Python。（进展 2026-12-02：`layout`／`mulu`／`doc-shape`／`divergence`／`images`／`standards`／`standards-table`／`term-concepts` 已迁 Rust 并与 Python 输出对账全等；`v2-checks` 聚合的六个子检查器（TBX 样例／风险矩阵／模型登记／QA 评分卡／治理／T175）亦已 Rust 化、全部子项与 Python 一致；`sep check --list-gates` 的 25 门中只剩 `unittest`（T040）仍为 Python）
- [ ] T036 术语/登记工具：`term_audit`／`term_pairing`／`term_flow`／`term_coverage`／`term_grade`／`term_harvest`／`term_prescreen`／`term_relations`／`term_tbx`／`termonline_token`／`cnki_query` 等；验收：台账与登记册只读对拍＋删 Python。
- [ ] T037 抓取/浏览器：`tl_crawler`／`tl_browser_batch`／`tl_jwt_crawl`／`net_guard` 等；先做 Rust CDP／HTTP 方案试金石（≥3 件），不可行则显式留项并经 ADR，不静默保留 Python。
- [ ] T038 生成器/运维：`standards_table`／`registry_azsort`／`mandatory_backfill`／`mech_audit`／`sync_guard`／`drift_scan`／`qa_sample`／`qchain`／`indep_review`／`wipe_history`／`wipe_translations`／`compose_from_ledger` 等；验收：幂等＋产物字节全等＋删 Python。（进展 2026-12-03：`standards_table`／`drift_scan`／`qa_sample` 已迁；`qa_sample` 在 `action` 上 total 539／target 54／sections 15／selected 54 逐项全等，2 单测，`results/t038-qa-sample.md`；`wipe_history`／`wipe_translations` 为 2026-11-25 已执行的一次性破坏性工具（ADR-0081/0082），处置=retire（`results/t038-wipe-retire.md`）；`qchain`→`sep qchain` 已迁（六轴汇总全等、工单字节全等，3 单测，`results/t038-qchain.md`）；`mech_audit`→`sep mech-audit` 已迁（4 件词条逐字节全等，pure 16／conn 159／susp 17；zh/ 优先修正、autojunk=True、13 单测，`results/t038-mech-audit.md`）；余 `registry_azsort`／`mandatory_backfill`／`sync_guard`／`indep_review` 等）
- [ ] T039 共享库：`common`／`naming_lib`／`register_lib`／`en_patch_lib`／`term_pairing`／`patch_codec`／`journal_lib` 的 Rust 等价层；验收：调用方全部切换、无 Python import。
- [ ] T056 1.2 辅助链补口（2026-12-03 用户裁定补立）：`specs/053-en-template-audit/bin/reassemble.py`／`page_assemble.py` 迁 Rust；二者为 `en-roundtrip.yml` ③／③′ 的 Python 依赖，不在 T030 的 `tools/*.py` 清单内。验收：`sep` 等价子命令、全库往返与页面判定逐字节／逐字段 parity、工作流切 Rust、删两脚本；先做 ≥3 件试金石（ADR-0039）；归 070-3。（进展 2026-12-03：阶段 A 基础模块 `strutil`／`difflib`／`page_layout`／`patch_codec`／`assembly_pool` 已迁并单测；阶段 B `article_build`＋表块扫描已迁，4 件试金石正文装配与 Python 逐字节相等；修 `reassemble.py` 的 S16 前路径（B3.1 此前全库静默跳过），修复后实测 1185／688，正文账需先同步；余阶段 C／D）
- [ ] T040 测试支撑：`tools/tests` 与 unittest 发现迁 Rust（`cargo test`／黄金 runner）；最终 `python -m unittest` 不再作为门禁。（进展 2026-12-02：Rust 黄金回放器 `sep golden` 落地，31/31 全绿，`cargo test --test golden` 4 件；映射写入各案例 `meta.sep_command`，`--check-map` 强制覆盖；首批 6 件 Python 测试已迁 Rust（doc_size／quotes／clean／junk／cite／en_source，六模块 35 passed，新增 25，黄金 6 例复绿，`results/070-5/t040-test-migration.md`）；余 `tools/tests` 74 件随 070-3 端口迁移；`test_mech_audit.py` 13 单测已随 T038 迁）
- [ ] T041 删除与退役：逐批删除对应 `tools/*.py`；最终删 `tools/__init__.py`、`pyproject.toml`／`uv.lock`／`uv-shadow.yml` Python 工具链（若不再需要），CI Python 作业移除或改 Rust。
- [ ] T042 零 Python 门禁：`git ls-files 'tools/*.py'` 为空；`sep check`／`sep fetch`／`sep audit`／`sep termbase` 覆盖全部原命令；CI 绿。（2026-12-03 补：CI 实际调用面另含 T056 的两脚本；本地判据仍为 `tools/*.py` 为空，CI 面以“工作流无 python 调用”复核）

## W4 缓存与构建体积（ADR-0104，立即执行）

- [x] T050 实现 `sep clean --cache`：白名单、干跑默认、`--go`、`--include-mimosa`、`--include-target`、符号链接/越界拒绝、失败逐项报告；单元测试。（2026-12-01 完成；`sep-core/src/checks/clean.rs::run_cache`、`main.rs` CLI；3 项缓存单元测试通过）
- [x] T051 首轮清理：干跑报告（路径/文件数/字节）→ 清理 Python/VitePress/node 缓存；`.mimosa`／`target` 按确认执行；报告落 `results/cache-2026-12-01.md`。（2026-12-01 完成：安全缓存删 23.8 MB；用户裁定只删 `.mimosa`，实删 962,995 文件／8.66 GB，failures 0；`target` 按裁定保留；复核时 `.mimosa` 已被并行扫描重建至 585 MB，属预期；证据 `results/cache-2026-12-01.md` §2）
- [x] T052 Rust 构建体积：测量 release 二进制与 target 体积；评估 `panic="abort"`、LTO/strip；记录基线与预算，不牺牲测试/CI。（2026-12-01 完成；`panic="abort"` 采纳，二进制 9,267,200 → 6,396,416 B，−31.0%；`results/cache-2026-12-01.md` §3）
- [x] T053 CI 缓存策略：只缓存 `~/.cargo/registry` 与必要 target 子目录；禁止整仓 target；文档同步 `rules/05/ci-workflows.md`。（2026-12-01 完成：`rust.yml` 增 `actions/cache@0057852b`，只保 registry＋debug/release 的 `.fingerprint`／`build`；键含 OS＋Cargo.lock 哈希；`rules/05` 与 `results/cache-2026-12-01.md` §4 同步；YAML 校验通过）
- [x] T054 二进制与垃圾入库门禁：`.gitignore` 补 `/sep-core/target/`、`*.exe`／`*.pdb`／`*.dll`／`*.rlib`／`*.rmeta`／`*.dSYM/`；`check_junk.py` 增“Rust 构建目录／二进制”规则；`rust.yml` 增 `git ls-files` 断言；`rules/05` 同步。验收：跟踪清单无二进制；`git add -f` 样例被判红。（2026-12-01 完成：`ee0bc6f68`；`.gitignore` 7 模式、`check_junk.py` 3 规则、`rust.yml` `git ls-files` 断言、`rules/05/ci-workflows.md` 同步；§4 验收：跟踪清单 0 命中、正常树退出 0、`git add -f fake.exe` 命中退出 1；`results/t054-binary-gate.md`）
- [ ] T055 CI 去重与全 Rust 门禁矩阵（ADR-0107）：已删 `uv-shadow.yml`（与 `checks.yml` 重复）与 `render-artifact-audit.yml`（从未运行）；后续 `checks.yml` 的 `plan` 改 `sep check --list-gates`、矩阵作业改 `sep check <gate>`；`en-roundtrip.yml` 与 `checks.yml` 同名门合并；`catalog-drift.yml` 五门与 `catalog-net` 合并。验收：工作流中无 `python tools/`／`setup-python`；Rust 门与 Python 对账记录齐全；门禁数量不减少。（进展 2026-12-02：`sep check --list-gates` 落地，25 门 key 集合与顺序与 Python `check_all --list-gates` 全等；`checks.yml` 改为 plan 构建 `sep`＋上传 artifact、矩阵作业下载 `state/sep` 并执行 Rust 清单；202dce407／743d00fd3／523d4a7e4 实跑矩阵全绿；24 门已走 `sep`，仅 `unittest`（T040）暂留 Python；`catalog-network` 五门与 Python 对账 G1／G3／G4／G5 逐字段全等、G2 仅 `detail` 文案不同；2026-12-03 用户裁定：`create-pdf.yml` 豁免“无 setup-python”判据，其余工作流仍全域适用；T056 完成前 `en-roundtrip.yml` 不得宣称无 Python）

## W5 验证与收口

- [ ] T060 全量验证：`cargo test`／`cargo clippy -D warnings -D unsafe_code`／`cargo deny check`／`python tools/check_all.py`（迁移期）／黄金＋parity 全绿。
- [ ] T061 文档同步：`specs/README.md`、`sep-core/README.md`、`rules/03`／`04`／`05`／`10`、`zh/PROGRESS.md` 生成；任务头注与计数一致。
- [ ] T062 收口：064／069 剩余清零或标注阻塞（含 064 G13／G14／G26／G28／G29／G31／G32／G33、形态门与状态同步）；070 未完成项逐条列明原因；提交推送，工作树干净。

## W6 Rust 工程治理与标准化（2026-12-03 新增，暂不执行）

> 任务正本：`ren-wu-shu-rust-engineering.md`。以下为摘要与勾选，目标／范围／验收以任务书 §3 为准；Q1–Q8 已裁；开工待批准。

- [x] T063 工程基线与标准适用性裁定（任务书 §3/T063；Q3 已裁 A：条款级对标，不认证）：复算现状；产 `results/rust-engineering-baseline.md`＋`engineering-standards-matrix.md`；候选标准按 `rules/03` 核证后入 `rules/standards.json`；出结构／工具链／依赖／缓存 4 份 ADR。验收：基线 100% 实测；标准矩阵 100% 含 status／applicability／owner／evidence／gap；`sep check standards`＋`standards-table --check` 绿；4 ADR accepted；无“未核证即符合”。（2026-12-03 完成：基线含冷构建 249.4 s、212 测试、56 文件 fmt 差异、target 4.2 GB、89 cited／10 not_adopted；矩阵 29 行；C68 SPDX 3.0.1＋C69 ISO/IEC 5962:2021 及软件工程／供应链安全候选入册；ADR-0108–0111 accepted；`sep check standards` 4/4、`standards-table --check` matches；证据 `results/rust-engineering-baseline.md`、`results/engineering-standards-matrix.md`、`rules/adr/0108–0111`）
- [ ] T064 项目结构与开源治理（任务书 §3/T064；Q4 已裁 C：workspace＋lib＋bin，分 C1／C2）：C1 建 workspace、统一 profiles／lints／dependencies；C2 拆 `lib.rs`＋`bin/sep.rs`＋`cli/*` 域；社区文件（CHANGELOG／GOVERNANCE／CODEOWNERS／issue／PR／CITATION）；REUSE／SPDX（代码／配置／规则面）；`rustfmt.toml`／`clippy.toml`／`.editorconfig`／`.gitattributes`。验收：`cargo metadata` 显示 workspace；`cargo build/test/clippy/fmt --check/doc` 全绿；`main.rs` ≤300 行；社区清单 100%；REUSE 代码面 0 未标注；黄金 31/31。（进展 2026-12-03：C1 根 workspace、C2 `lib.rs`＋`bin/sep.rs` 完成，`main.rs` 已删除；212 测试＋黄金 31/31、clippy、fmt、doc 绿；社区文件与 LICENSES／NOTICE／DEPENDENCIES 已建；REUSE lint 46627/46627 通过；Scorecard 首跑 success（BranchProtection 0 告警，待仓库设置）。余：`cli/*` 域拆分）
- [ ] T065 构建、依赖与发布治理（任务书 §3/T065；Q5 已裁 C：滚动 latest stable，不钉版本；Q6 已裁 B：SPDX 3.0.1）：工具链／edition／profile／workspace lints；`DEPENDENCIES.md`；`cargo deny` 收紧；`fmt`／`doc` 入 CI；同一 rustc 版本内两次净构可复现；SPDX 3.0.1 SBOM＋provenance＋checksum；`cargo bloat` 与体积预算。验收：`fmt`／`clippy`／`test`／`deny`／`doc` 全绿；`cargo tree -d` 空或白名单；release 附件齐全；同版本两次净构一致；二进制 ≤10 MB（Q7 裁 C：4 GB／10 MB）。（进展 2026-12-03：stable、fmt／clippy／test／deny／doc 绿；两次净构 SHA-256 一致（`results/t065-reproducibility.md`）；`DEPENDENCIES.md`；二进制 8,999,424 B；`cargo bloat` 基线 `results/t065-bloat.md`；rustdoc `-D warnings` 绿并接入 CI；`release.yml` 已建（Syft SPDX 3.0.1＋attestation＋SHA256SUMS，首跑待 tag 验证）。余：release 首跑验证）
- [ ] T066 缓存治理二期（任务书 §3/T066＋§4）：缓存分类表；CI 键含 OS＋工具链＋`Cargo.lock`＋profile／target；命中率／体积／恢复时长报告；每周净构复验；本地／CI 预算。验收：分类 100%；键四要素齐备；命中率 ≥80%；`target` ≤4 GB、CI 缓存 ≤5 GB（Q7 裁 C）；连续 4 周净构通过；禁整仓 target。（进展 2026-12-03：CI 键四要素已落地；`clean --cache` 输出 budget／over_budget／retention；`results/cache-policy.md`；干跑 target 4.2 GB 超预算、script 2.1 GB 超预算；job summary 已输出 cache-hit／rustc／lock／target。余：连续 4 周净构复验）
- [ ] T067 编译产物与垃圾清理二期（任务书 §3/T067＋§6）：产物／垃圾分类与保留期；扩展 `sep clean --cache` 覆盖 `script/`／`state/`／站点产物；预算与超限；保护件／符号链接／越界拒绝；与 `check junk` 对齐。验收：报告覆盖 100%；默认干跑；`--go` 幂等；0 误删；各分类不超预算（target 4 GB／script 1 GB／state 1 GB／.mimosa 1 GB，Q7 裁 C）；`check junk`＋`clean --check --strict` 双绿。（进展 2026-12-03：`clean --cache` 扩 state／script／site／mimosa；预算与 `never_deleted` 保护；`results/cleanup-policy.md`；`check junk` 与 `clean --check --strict` 双绿。余：按 mtime 的保留期筛选（当前为策略字段，删除仍按显式开关整类执行））
- [ ] T068 本地长期脚本全面 Rust 化（任务书 §3/T068＋§7.1；Q1 已裁 A）：Tier A（登记表）＋Tier B（CI 调用）全迁；Tier C（`specs/**/bin` 一次性）分类留档；Tier D（`script/`）清理；含 T039／T031／T034／T056／T040；删 `pyproject.toml`／`uv.lock`／`tools/__init__.py`。验收：Tier A＋B Python 计数 0；`git ls-files 'tools/*.py'` 为空；25 门全 Rust；文档无 `python tools/`（Tier A／B 面）。（进展 2026-12-03：`sync_guard`→`sep sync pull|status` 已迁，9 单测；`check_standard_monitor`→`sep check standard-monitor`、`check_format_closure`→`sep check format-closure`、`baseline_audit`→`sep audit baseline`、`check_math`→`sep check math`、`net_guard`→`sep check net-guard`（`--fetch` 逐跳复核重定向）＋`sep check en-source --net`（外链活体检查）已迁并加 SSRF 夹具；Tier A 逐件清单与删除批次已审计；余 Tier A／B 全量迁移）
- [ ] T069 CI 全面 Rust 化（任务书 §3/T069＋§7.2；Q2 已裁 B：白名单仅格式／分析／PDF）：工作流逐项盘点；第三方白名单；`checks.yml` plan 改 `sep check --list-gates --matrix`；`catalog-drift`／`en-roundtrip` 全 `sep`；除 `create-pdf` 外移除 `setup-python`；红项演练。验收：白名单外无 `setup-python`／`python tools/`／内联 Python；25 门全 `sep`；无重复工作流；CI 时长 ≤基线＋20%。（进展 2026-12-03：`checks.yml` 矩阵生成改 `jq` 读 `sep check --list-gates`，`setup-python` 仅 `unittest` 门；`catalog-drift.yml` 四步全切 `sep`（`fetch catalog --snapshot-only`／`fetch drift --json-out --md`／`check catalog-network --gate`／`detect-updates`），`fetch drift` 补 `--json-out`／`--md`，全局 `--quiet` 落地；2026-12-04：`en-roundtrip` 已随 T056 全切 `sep`；`rust.yml` 去 `cargo-deny-action` 改直跑 `cargo deny`（install-action 仅装二进制，钉 0.22.2）；`sonar.yml` 删 coverage.py 步骤与 `sonar.python.*`，`rust:S4790` 对 B3 装配三文件定向排除；`assembly/article.rs` 正则分组显式化（修 Sonar BUG）；工作流盘点与 CI 时长中位数复测见 `results/ci-rustification.md`；余 `unittest` 门（T040/T068 测试迁完移除）、CodeQL 去 `python` 语言、红项演练）
- [x] T070 Rust 规则合入既有规则与软件工程理论（任务书 §3/T070）：盘点 ADR-0102／0104／0107、`rules/05`、`sep-core/README.md`、`SUPPLY-CHAIN.md`、任务书中的 Rust 约束；优先改既有规则，确需新文件用 `rules/05/rust-engineering.md`；新增 `rules/reference/engineering-doctrine/11-rust-engineering.md`（参考层）；同步 `rules/README.md`、`rules/10`、`rules/standards.json`（与 T063）、`AGENTS.md`。验收：每条 Rust 约束单一 owner；无重复／冲突条款；`AGENTS.md` 链接 100% 有效且与任务书一致；`check_all` 与 `sep check standards` 绿；无“未核证即符合”。（2026-12-03 完成：`rules/05/rust-engineering.md` 为唯一正文；`rules/05/index.md`、`rules/README.md`、`rules/06`、`rules/09`、`rules/10` §10.9、`rules/05/tools.md`、`AGENTS.md`、`SUPPLY-CHAIN.md` 同步；参考层 `11-rust-engineering.md`；ADR-0111 声明取代 0104 预算口径；`check_all` 25/25 全绿；`sep check standards` 4/4、`standards-table --check` matches；无“未核证即符合”表述）

## 开放项

- TBD-00：用户“另外加1”内容待明确。
- EP-05 模型、EP-06 工时、069 TBD-01—08 与标准采购仍待外部输入。
- 064 残留：G14 已裁定全量普查（不抽样，1873 件全部候选），排期执行；G28 已建五段基准；G13 已立 ADR-0105。
