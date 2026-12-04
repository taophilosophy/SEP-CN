# 073 任务清单（勾选摘要）

> 本文件只存勾选与计数，不复制任务正文；任务定义、验收与证据以 `ren-wu-shu-073.md` 为准。状态词：待执行／部分／待裁／留项／完成。
> 基线：2026-12-04 实测，见 `results/baseline-2026-12-04.md`。070 任务级 60 项完成 30，071 编号任务 42 项完成 1（T062）；本卡承接 070 未完成 30 项与 071 未完成 36 项（另 5 项＋27 波交 074）。

## A 必要前提与 074 交付门（36）

- [ ] A0 074 开工门（7 条全绿＋用户签“可开工”；证据 `results/handoff-gate-074.md`）
- [ ] A1.1 T001 路径与表头修复（Rust 主＋Python oracle；3 回归）
- [ ] A1.2 T002 `--all` 模式（1,889 件；分节 TSV）
- [ ] A1.3 T003 依据档位复算（9,244 行；对账 1,446）
- [ ] A1.4 T004 审定采信率复算（1,622 行；三态；比 18.6%）
- [ ] A1.5 T005 锚点重建（3,290 反查＋1,626 剥壳；`anchor-map.tsv`／`anchor-none.tsv`）
- [ ] A1.6 T006 域聚类（36 个二级分区；`domain-draft.tsv`）
- [ ] A1.7 T007 强制门实战（10 条＋1 反例退出 1）
- [ ] A1.8 T008 波次台账骨架（27 个 TSV）
- [ ] A1.9 T010a `term-anchor` 门接线（阈值实测）
- [ ] A1.10 `subjectField` 受控表（36 个二级分区；`tools/data/subject-fields.json`；074 只取表内值）
- [ ] A2.1 T039 共享库四 partial（axis／common／naming／register）
- [ ] A2.2 T031 fetch／fetch_all 残项＋apply-add＋drift `--assembly`＋删 Python
- [ ] A2.3 T032 entries.json 更新＋删 Python
- [ ] A2.4 T033 辅助链删 Python（parity 先行）
- [ ] A2.5 T034 task_ops 残项（create flags／find_zh_doc／term `--docs`／错误码）
- [ ] A2.6 T035 check_all 9→25
- [ ] A2.7 T036 term_harvest 五路引擎＋缓存（074 硬条件）
- [ ] A2.8 T037 术语在线四件（ADR-0113 留项，不计完成）
- [ ] A2.9 T038 mandatory_backfill／indep_review 等残项
- [ ] A3.0 T068 伞任务：Tier A＋B Python 计数 0＋tools.md 同步
- [ ] A3.1 T040 77 测试文件＋2 golden runner 迁 Rust
- [ ] A3.2 T041 删除 13 retire＋85 ported＋9 partial＋81 测试＋6 Tier C＋uv 链路
- [ ] A3.3 T042 `git ls-files 'tools/*.py'` 为空＋CI 绿
- [ ] A3.4 T055／T069 unittest 门移除＋CodeQL 去 Python＋红项演练
- [ ] A4.1 T064 `cli/*` 域拆分（lib.rs 减负；语义不变）
- [ ] A4.2 T065 release 首跑（SPDX 3.0.1＋attestation＋SHA256SUMS）
- [ ] A4.3 T066 连续 4 周净构复验（4 份记录）
- [ ] A4.4 T067 `sep clean` mtime 保留期筛选
- [ ] A5.1 T063 账外 77 件补登（0 未判；不动 `html/`）
- [ ] A5.2 T064 catalog `bundle`（≥3 试金石；G1–G5）
- [ ] A5.3 T065 包内全量发现（axiom-choice／logic-preference 试金石）
- [ ] A5.4 T066 点号文件保真扩面（I2／I3；1 反例）
- [ ] A5.5 T067 compare `supplement-changed`（3 用例；shared 归属）
- [ ] A5.6 T068 任务账 `zh_docs`／`scope_files`（兼容层先行）
- [ ] A5.7 T069 抽取扩源＋`from_supplement`＋任意 `<slug>.<base>`（074 硬条件）

## B 069 TBX 收口（5）

- [ ] B1 T022 WP-03 残项（T028；render 字节／幂等／check-md）
- [ ] B2 T023 WP-04（069 T031–T037，7 项；写入器清零／站点验证）
- [ ] B3 T024 WP-05（069 T041–T045，10 项；三次 parity／回退演练）
- [ ] B4 T025 WP-07（069 T081–T105，25 项；标准／追溯／并发／零 unsafe／Merkle）
- [ ] B5 T026 069 收口（T051–T053，3 项）

## C 064 残项（3）

- [ ] C1 T016 G29 渲染残留扫描接线（不恢复已删工作流）
- [ ] C2 T017 G31 机检误报词表（四器共用）
- [ ] C3 T018 G32 术语生命周期（未用撤回／并键＋审计日志）

## D 关系处置（7）

- [ ] D1 T040 52 条多义行定性（三证）
- [ ] D2 T041 分行键格式统一（`键（限定语）`＋`formerId`）
- [ ] D3 T042 27 组真撞形逐组规范句
- [ ] D4 T043 表头污染修复＋① 项 28→27
- [ ] D5 T044 译法变体层撞形检测
- [ ] D6 T045 511 行别名补齐判定
- [ ] D7 T046 W3 收口（双向核对＋`w3-summary.md`）

## E 候选池分层（5）

- [ ] E1 T051 L1 术语主战场 15,721
- [ ] E2 T053 L3 书名／刊名 20,140
- [ ] E3 T054 L4 引文 7,619（转 Q，不裁为术语）
- [ ] E4 T055 L5 原文 5,294（补列／新登记／留池）
- [ ] E5 W5 收口（57,099 分层闭合；`w5-summary.md`）

## F 非英文引文（3）

- [ ] F1 T056 Q 层台账 314（待 DC-2）
- [ ] F2 T057 Q-T 层 ≤200（待 DC-1／DC-3；扩 profile 另立 ADR）
- [ ] F3 T058 交叠检查＋`citation-overlap` 门

## G 补充材料重评（2）

- [ ] G1 T070 11 件既有译件重评（4 件处置＋7 件“无 supplement”）
- [ ] G2 T071 W8 全量回归与收口

## H 收尾（8）

- [ ] H1 070-T060 全量验证（cargo 四件＋25 门＋黄金 31/31）
- [ ] H2 070-T061 文档同步（specs／README／rules／PROGRESS）
- [ ] H3 070-T062 070 收口（064／069／070 清零或标阻塞）
- [ ] H4 071-T059 全量回归（anchor／concept／relation／citation 四专项）
- [ ] H5 071-T060 27 波台账汇总（`az-summary.md`；等 074）
- [ ] H6 071-T061 changelog／ADR（DC-1 若采纳）
- [ ] H7 073 全量复核与结束补遗（独立复算；`073-final-audit.md`）
- [ ] H8 最终提交推送（`git log origin/main..main` 为空）

## 计数

| 组 | 单元 | 已完成 | 剩余 |
| ---- | ----: | ----: | ----: |
| A | 36 | 0 | 36 |
| B | 5 | 0 | 5 |
| C | 3 | 0 | 3 |
| D | 7 | 0 | 7 |
| E | 5 | 0 | 5 |
| F | 3 | 0 | 3 |
| G | 2 | 0 | 2 |
| H | 8 | 0 | 8 |
| 合计 | 69 | 0 | 69 |

> 本卡发布时全部未开工；已完成项只记在基线（070 的 30 项、071 的 T062、T056 等），不重复勾选。
> 074 的执行单元（27 波＋W2＋5 项人名任务）不在本表；其进度见 `specs/074-az-sweep-execution/tasks.md`。
