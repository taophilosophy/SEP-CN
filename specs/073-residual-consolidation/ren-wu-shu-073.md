# 073 任务书：070 剩余与 071 合并收口

- 出单：2026-12-04（用户指令）
- 状态：**任务书 rev 48（2026-12-28 K3 收口：C-18 按用户裁定“改义重建 D3/D7”——`relations` ① 改中文译名主形口径、265 组判例重建并落 TBX（`source_ref` 写库 249 次）、D7 门禁同步为 265 组；K1 206／206 全部 FIXED，K3 完成、K 组 3／3；计数 124 单元／82 完成／42 剩余；rev 47 同日第三批 low 69 收口；rev 46 同日第二批 medium 103；rev 45 同日第一批 33；rev 44 同日 E4 收口；rev 43 K1 完成；rev 41 复核补遗）；原 074 并入 I 组、原 075 并入 H 组，两号销号。**执行面**：085 已完全移交 073（`results/085-handover-2026-12-25.md`）；083 并入 073 执行（`tasks.md` J 组为指针，不计入 124 单元）。写库、删 Python、改 CI、改结构均属破坏性或高影响动作，须先干跑再执行。
以下只留最近 3 条（rev 48／47／46）：

- rev 48（2026-12-28 K3 收口／C-18 重建）：用户裁定“改义重建 D3/D7”：`termbase/relations.rs` ① 改取译法列并跳过 META 占位形（265 组）；原 27 组原文形判例归档 `results/d3-{cases,collisions}-source-form.md/tsv` 等；新 `d3-cases.md`／`d3-collisions.tsv` 265 行（豁免 158／处置 106／改定 1；D5 沿用 238＋既有 11＋新增 14＋特殊 2），逐组规范句落 TBX `source_ref`（249 次 set；既有 11 沿用）；`rules/03` 指针同步；`d7_closure.rs` D3_EXPECTED=265／当前 265 组；`term_collision_notes.rs` 基线 579 行（豁免 383／改定 44／处置 134／残余并键 18）、未留痕 0；`cargo test --locked` 1,651 通过，fmt／clippy／deny 通过；K1 `FIXED` 206／206、`CONFIRMED_DEFECT` 0，K3 完成、K 组 3／3，合计 **124 单元／82 完成／42 剩余**（剩余 42＝A4.3 1＋G2 1＋H1 1＋I 31＋Z 8）；证据 `results/d3-rebuild-2026-12-28.md`、`results/k3-fixes.md` §8。

- rev 47（2026-12-28 K3 第三批）：7 个文件所有权切片处理 low 69 条全部关闭（68 fixed＋B-08 已由第二批修复）；主代理收口 A-15／fetch_audit 黄金基准更新、D-30 fetch referenced_assets 改用 parser、D-28 en_integrity 消费 PatchPool.errors、A-23 divergence 安全截断、A-25 同步、E-16／E-20／E-23 文档与 cargo-llvm-cov=0.9.4 登记；新增 90 个回归测试（三批 290；`cargo test --locked` 1,650 通过），fmt／clippy／deny 通过；`results/k1-findings.tsv` FIXED 205／CONFIRMED_DEFECT 1（C-18 待裁）／ACCEPTED_RISK 8／FALSE_POSITIVE 5；`results/k3-fixes.md` §7、`results/k3-b3/` 归档；K3 未收口，计数保持 **124 单元／81 完成／43 剩余**（剩余 43＝A4.3 1＋G2 1＋H1 1＋I 31＋K3 1＋Z 8）。


- rev 46（2026-12-28 K3 第二批）：7 个文件所有权切片处理 medium 104 条，修复 103 条（B-61／E-15／E-14 三条 blocked 由主代理跨文件收口），C-18 因与 D7 判例表 27 组（原文列口径）冲突、改译法列会使重名组 25→265 并使 `d7_closure` 失败，已回退待裁；新增 144 个回归测试（两批累计 200；`cargo test --locked` 1,560 通过），fmt／clippy／deny 通过；同轮完成用户批准的 B-63 manifest 回填（`prescreen-2026-12-28.json` 11,267 键，`sep check term-pool` i1／i2 均 0，831 历史分类差异存档）、C-01 历史 384 事件复算（errata-apply 0，无需重开）、A-05 `state/axis` 迁移（12 份 5,729 句、1,254 判定保留、467 陈旧置 pending）、A-09 嵌套 `.mimosa` 候选；`results/k1-findings.tsv` 状态 FIXED 136／CONFIRMED_DEFECT 70（medium 1＝C-18／low 69），`results/k3-fixes.md` §6 与 `results/k3-b2/` 归档；K3 未收口，计数保持 **124 单元／81 完成／43 剩余**（剩余 43＝A4.3 1＋G2 1＋H1 1＋I 31＋K3 1＋Z 8）。








- rev 40（2026-12-27 K2 收口）：行覆盖本地 77.30%→**80.67%**（71,202 行／未覆盖 13,760）、CI **80.48%**，`08affbda`（run `52114625350`）与 `e0feee24`（run `52118648580`）连续两次 CI 绿后按 `specs/080` §4 上调 `.github/workflows/rust.yml` 的 `--fail-under-lines` 70→80（注释记实测与运行号）；K2 完成，K 组 1／3，合计 **124 单元／78 完成／46 剩余**（剩余 46＝A4.3 1＋E2／E4 2＋G2 1＋H1 1＋I 31＋K1／K3 2＋Z 8）；证据 `results/k2-coverage.md`。
- rev 38（2026-12-27 用户裁定 I 组执行模式）：复核实测 I 组仅 `c` 波开工、自 2026-12-10 起零推进（`c` 波完成 23／171、全库 1.2%；已裁定 1,287 行，队列自估 7,389 行），用户在四项请批中选定“常设授权并行只读裁定”：073-I 的只读裁定切片可由主代理滚动子代理，写库仍由主代理单线程并逐条核对，073 关闭即失效（ADR-0136；`i-az-sweep.md` §10.2 改写、`rules/06` §子代理禁用增常设例外、`AGENTS.md` 硬约束行同步）。同轮裁定：A4.3 本周启动首份净构记录；CI 连红防线与 `sep check golden` 入门禁矩阵（ADR-0135，`sep check --all` 自 30 门）。**不改任务定义、验收判据与计数**（121／77／44 不变）。
- rev 37（2026-12-26 归一化）：① **计数核定**——`tasks.md` A 节实有 47 条勾选，原 §11 只承认 45 条，差 2 条为 `A2.3c`（HTML 纯度 113 处修复）与 `A2.3e`（英文页源文定界符补遗），均为实际完成的独立单元，按事实入册：**A 组 43→45、A2 12→14、合计 119→121、完成 75→77，剩余 44 不变**；勾选数 77 与完成数 77 自此一致。② **J 组改指针**——083 的 195 项清单不再拷入 073，J 组只记指针与册分布统计（41 册／191 条／53,872 段），避免双账。③ **rev 历史外迁**——头部 30+ 条 rev 迁入 `rev-log.md`，头部只留状态行＋最近 3 条；补 rev 33 缺号登记。④ **085 待裁项结清**——三条原待裁项均已落定（退役已提交、重排已还原、冻结面已入 ADR-0133），按用户指令删除原第 1 条。⑤ **跨文档同步**——`spec.md` §9 补 J 组与 085 移交；`plan.md` 补 J 组批次；`specs/README.md` 的 083／085 行状态更新。

- 正本关系：本文件是 073 的**任务正文**；`spec.md` 管方向、映射与开放项；`tasks.md` 只存勾选摘要；`plan.md` 管顺序与回退；`i-az-sweep.md` 是 I 组执行面；`specs/076-073-supplement/` 是补遗四件套。冲突时以本文件任务定义为准，计数以 `tasks.md` 与实测为准。
- 取代：070 未完成部分、071 未完成部分、原 074 全部 35 个执行单元、原 075 的 B1–B3 与收口。070／071／074／075 转历史正本，不再单独执行。
- 外交付：原 074 的 27 波／W2／W4／T052 见 `i-az-sweep.md` 与 I 组；原 075 的 484 条分诊证据见 `bin/p11_triage.py` 与 `results/p11-*`；H 组承接其 B1–B3。
- 上位：宪法、`rules/`、ADR-0034、ADR-0039、ADR-0062、ADR-0102、ADR-0106、ADR-0112、ADR-0113。

## 0 使用规则

### 0.1 状态词

| 词 | 含义 |
| ---- | ---- |
| 待执行 | 尚未开工；有明确输入与验收 |
| 部分完成 | 已有代码／清单／证据，但验收未全过；必须列剩余项 |
| 待裁 | 依赖用户裁定；未裁前只做只读准备，不写库 |
| 留项 | 经 ADR 显式保留，不计完成；写明复评条件 |
| 完成 | 验收全部通过＋证据可复核；不以“已运行”“已提交”代替 |

### 0.2 证据规则

- 每个任务完成时必须在 `results/` 留：命令、输出摘要、文件路径、日期；代码类另留 `cargo test`／`clippy`／`deny` 结果；内容类另留清单／TSV／diff。
- 数字必须给口径：`git ls-files`、`sep check --list-gates`、`cargo test`、`tool-inventory.json` 等；不引用旧报告数字。
- 自报完成须独立复算（ADR-0039 §11）；Z7 负责全卡复算。
- 不得手改装配产物（`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`、`baseline/term-concepts.md`）；只改 TBX 源，再 render。
- 写库单线程；并行只到 manifest；同树串行提交；子代理依 ADR-0034、ADR-0136、ADR-0138、ADR-0153（常设例外只读切片；草稿只写 `state/`；个数不限、资源自适应调度；校验与边界审计见 `rules/05/subagent-slice-contract.md`）。

### 0.3 分组与依赖

| 组 | 名称 | 任务 | 依赖 |
| ---- | ---- | ---- | ---- |
| A | 必要前提与 I 组交付门 | A0.0–A5 | 无；A0 是 I 组硬门；A0.0 是对件删除前置 |
| B | 069 TBX 收口 | B1–B5 | A2.7、A5.6 可并行；写 TBX 单线程 |
| C | 064 残项 | C1–C3 | A2.6、A3.4 |
| D | 关系处置 | D1–D7 | A1.1–A1.4、A2.7 |
| E | 候选池分层 | E1–E5 | A1、A2.7；E3→F |
| F | 非英文引文 | F1–F3 | A1.9、E3、DC-1／DC-2 |
| G | 补充材料重评 | G1–G2 | A5；G2 等 I |
| H | P11 别名行清理（原 075） | H0–H4 | A3.4；H0 已完成 |
| I | AZ 遍历（原 074） | I0–I34 | A0 签门；写 TBX 单线程 |
| Z | 收尾：全量复核与结束补遗 | Z1–Z8 | A–I 全部、I 回传 |

## 1 A 组：必要前提与 I 组交付门

### 073-A0.0 存量 Python 替换差异复核（删除前置；A 组第一项）

- **状态**：完成（2026-12-11 首轮；2026-12-15 A0.0b 刷新为历史快照）。不占源任务号，单列计数。
- **目标**：凡“Rust 替换件已存在、Python 原件仍在”的件，逐件以**当前工作树 Python** 为 oracle 重跑差异复核；Python 在移植后可能继续改动，移植时的 parity 报告只能作线索，不能作删除依据。
- **任务**：
  1. 建全量清单：`git ls-files '*.py'` ∩ 替换台账（`tool-inventory.json`、A2／B1 parity 记录），分三类：已替换未删（本件对象）／无替换件（留 A3.2 或留项）／豁免（`create-pdf.yml` 的 PDF 链按 ADR-0107 §5 保留，不在删除面）。
  2. 逐件复核**当前** Python 与 Rust 的差异：Python 当前 SHA-256 对移植基线 SHA；重跑该件既定 parity（逐字节／逐字段／语义），禁抽样、禁引用旧报告；Python 自移植后的任何改动均登记为差异并回源解释。
  3. 消费者核查：每件列出 Python 侧残余消费者（测试、脚本、CI、文档命令）；仍有消费者的，删除随该消费者迁移完成，登记依赖；无消费者的，方可进入对件删除。
  4. 差异处置三选一并留证：Rust 跟随修正（修后重跑）／Python 改动无效（回退或登记）／判不了则挂起，该件不得删除。
  5. 产出 `results/a0-0-python-rust-diff.tsv`＋`results/a0-0-report.md`：逐件列路径、Python 当前 SHA、移植基线 SHA、差异、当前 parity 结果、消费者、删除时点结论、日期。
- **验收**：“已替换未删”件 0 未复核；每件有当前 parity 证据与差异结论；每件有消费者清单与删除时点结论；未复核件不得进入“替换确认即删”流程；清单与 `git ls-files '*.py'` 可对账；不把旧 parity 报告当当前证据。
- **证据**：`results/a0-0-*`、`git ls-files` 前后、逐件 parity 输出。
- **依赖**：无（A 组开工先做本件）；其结论是对件删除的唯一放行依据；不阻塞 I 组（A0）与不涉及删除的只读工作。输出是 A2／A3.1／B3 对件删除的前置。

### 073-A0.0b 台账与证据刷新（2026-12-15 补遗草案；单列计数）

- **状态**：完成（2026-12-15；2026-12-19 补全 8 条早期删除历史路径，完整历史台账 205 条、0 在盘）；证据 `results/a0-0b-deadrefs.tsv`、`tool-inventory.json` 刷新 diff、`results/a0-0b-report.md`。不占源任务号，单列计数。
- **目标**：把删除台账、A0.0 复核报告与当前树对齐，消除“旧报告当当前证据”；活跃文档死引用逐条有去向。
- **任务**：
  1. 按当前树重建 `tool-inventory.json`：195 条中 66 条已不在盘（标注删除批次与日期）、2 条台账外入账（`tests/contained_io.py`、`tests/test_check_summary_counts.py`）；现状 131 件＝69 非测试非 golden＋2 golden＋60 测试；ported 48／partial 4／missing 6（2 golden＋术语在线 4）／retire 13。
  2. `results/a0-0-report.md` 标注“历史快照（2026-12-11）”或回写：4 件真实缺口已由 rev 14 清零、golden 已 53/53、门禁已 27/27（2026-12-19 现行 28/28）；不得再以旧报告作当前证据。
  3. 活跃文档死引用清单（至少含 `check_all`、`check_mulu_s`、`check_junk`、`clean`、`journal_view`、`check_term_concepts`、`roundtrip_drift`）入 `results/a0-0b-deadrefs.tsv`，逐条给去向（A3.5 改写／ADR 历史豁免／删除引用行）。
  4. `rules/05/tools.md` 的 85／9／5／13 计数改为与台账实测一致。
- **验收**：`git ls-files 'tools/*.py'` 与台账逐件 0 差异；a0-0-report 不再被当作当前证据；死引用 0 未登记；`tools.md` 计数与实测一致。
- **证据**：`results/a0-0b-*.tsv`、台账 diff、报告标注。
- **依赖**：无；A3.5 之前完成。

### 073-A0 I 组开工门（交付门）

- **状态**：完成（2026-12-05）：条件 1–7 全绿；用户签“可开工”并批准 I 组写库批次；证据 `results/handoff-gate-074.md`。不占源任务号，是 073-I 的硬门。
- **目标**：用二值证据回答“AZ 遍历能不能开工”，避免把未迁完的工具、未修的路径、未定的口径带进 27 波。
- **前置条件（全部满足才签）**：
  1. **A1 完成**：T001–T008、T010 的 term-anchor 分项与 A1.10 受控域表完成；回归用例绿。
  2. **A2.7 完成**：`term_harvest` 五路提取引擎与缓存迁完，`termhood_ok` 守卫保持；≥3 件试金石 parity。
  3. **A5.2–A5.4、A5.7 完成**：`catalog.bundle`、包内全量发现、点号文件保真、抽取扩源与 `from_supplement` 落地。
  4. **命令面可用**：`sep check terms`、`sep check term-concepts --strict`、`sep termbase relations --all`、`sep termbase coverage`、`sep termbase flow --dry-run`、`sep termbase render --check` 在当树可跑；硬错误 0 或逐条登记。
  5. **基准钉**：HEAD、`terms.tbx` SHA-256、`persons.tbx` SHA-256、`term-pool.json` SHA-256、`en/` 与 `html/` 快照标识、`rustc -V`、日期；写入 `results/handoff-gate-074.md`（文件名保留历史）。
  6. **写冲突清零**：无并行会话在写 `baseline/termbase/`、`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`、任务账；写锁／写队列为空。
  7. **用户批准**：I 组的写库批次已获批准；未批准只可只读试跑。
- **验收**：`results/handoff-gate-074.md` 逐条列“条件／命令／输出／结论／日期”；7 条全绿；用户签“可开工”。
- **证据**：上述文件＋命令输出＋SHA-256＋签注。
- **注意**：A0 不要求 T041 已删 Python；只要求 I 组使用的命令已由 Rust 承担。若 Python 仍在，I 组不得调用 Python 入口，只能把它当 oracle 对照并留痕。

### 073-A0b 壳站 CI 全绿（2026-12-08 用户指令新增）

- **状态**：完成（2026-12-08；2026-12-19 修复验证通过：壳仓 deploy run `50439295205`（commit `f428721`，success；zh 硬门 G29 与 linkcheck broken=0）、quality run `50439295170` success）；证据 `results/shell-ci-anchor-fix.md`。不占源任务号，单列计数。
- **目标**：壳仓 `quality` 与“站点部署”两条红工作流全绿；修法只落壳仓构建层，`en/` 与 `html/` 零改动。
- **任务**：① builder 单测 hermetic 化（不依赖调用方 cwd 的 `../docs`）；② 站点转换层继承上游标题 id（上游短 id／旧式 `<a name>`），与按标题文字重算的 slug 并行；③ 上游自身死锚（`recursive-functions#1.6`）走壳仓显式豁免＋勘误表登记。
- **验收**：builder 27＋6 测试绿（移走 `docs` 软链亦绿）；`bun run build` 成功；`bun run check` 三关全过（`linkcheck broken=0 ignored=1`）；`test:quality` 9/9。
- **证据**：`results/shell-ci-anchor-fix.md`、壳仓工作流运行记录。

### 073-A0c 部署触发链改造（2026-12-09 用户指令新增）

- **状态**：完成（2026-12-09）；证据 `results/trigger-chain-test.md`。不占源任务号，单列计数。
- **目标**：上游主题仓／内容仓任一变动可被发现并构建部署；用户裁定只靠定时轮询、不引跨仓 token。
- **任务**：低频 cron 开窗（`17 0,6,12,18`）＋窗口内每 5 分钟 `ls-remote` 轮询；`sync` 独立并发组；子模块指针留 `main`；push 与手动两档保留。
- **验收**：push 档 CI 连跑两次全绿；手动同步档两次全绿；本地窗口实测抓到双指针变化；探针清理。
- **证据**：`results/trigger-chain-test.md`、壳仓 `deploy.yml` diff、运行记录。

### 073-A1 071 W0 前置（源 071-T001–T010）

- **状态**：完成（2026-12-05）；T009 与 T010 的 citation-overlap 分项移 F 组，不阻塞 A0。
- **目标**：把关系审计、锚点、域、门禁、波次台账的底座修好，供 D／E／F 与 073-I 使用。
- **任务**：

| ID | 源 | 任务 | 验收 |
| ---- | ---- | ---- | ---- |
| A1.1 | T001 | 修 `nonstub_docs()` 路径（`[a-z1]`→`zh/[0-9a-z]`）与 `load_tables()` 表头过滤（首列等于表头名或含 `----`）；Rust 主实现 `termbase relations`／`coverage` 同步；Python 若仍在只作 oracle | 路径漂移、表头污染、别名链三个回归例绿；28 组重名不再含表头污染 |
| A1.2 | T002 | `termbase relations` 增 `--all`：1,889 件全跑（含存根），输出分节 TSV | 1,889 件全覆盖；不再被“>10 非空行”阈值滤掉 |
| A1.3 | T003 | 依据档位复算：按依据列首段归档 9,244 行，产出 `results/basis-tier-2026-12-02.tsv` | 四档求和 9,244；与 `specs/058` 1,446 行差异逐条对账 |
| A1.4 | T004 | 审定采信率复算：1,622 条首段审定行跑配对分类，分强配对／形近不采／无条目 | 采信率与批 53 的 18.6% 比较；口径写明“首段自称审定” |
| A1.5 | T005 | 锚点重建：3,290 条无锚点术语按 `en/` 反查（词边界＋变音符折叠＋多词弹性空白）；1,626 条剥壳 | `results/anchor-map.tsv`＋`anchor-none.tsv`；5 条已知样本全命中；零命中不猜 |
| A1.6 | T006 | 域聚类：以主锚点词条题名＋节标题＋`zh/mu-lu-s.md` 36 个二级分区赋初域 | `results/domain-draft.tsv`；标“候选不是结论”；不把 `mulu-map.json` 当域源 |
| A1.7 | T007 | 强制门实战：10 条新登记→写 TBX→`check term-concepts --strict`；先造 1 条缺概念行反例 | 反例退出码 1；10 条全过；凭证落 `results/t007-gate-live.md` |
| A1.8 | T008 | 波次台账骨架：`results/az/` 27 个 TSV，字段 slug／标题／源侧词数／候选数／新登记／缺概念／from_supplement／状态／凭证 | 27 文件建齐；每文件一行一 slug 的模板可用；空表不等于完成 |
| A1.9 | T010a | `check_all` 增 `term-anchor` 门；阈值由 T005 实测确定 | 门可红可绿；阈值与命中数写报告；不误伤既有 3,760 有效锚点 |
| A1.10 | 071 §12 开放项 | `subjectField` 受控表：以 `zh/mu-lu-s.md` 36 个二级分区建 `tools/data/subject-fields.json`（一级域＋允许的二级域＋分隔符 `.`）；新增二级域须先入表 | 36 个二级分区全覆盖；表可机检；I 组只允许取表内值；自由文本 0 |

- **依赖**：无；A1.1–A1.4 先行，A1.5→A1.6；A1.8 可在 A1.5 前建骨架。
- **证据**：`results/a1-*`、TSV、门禁输出、回归用例。

### 073-A2 Rust 工具迁移残项（源 070-T031–T039）

- **状态**：完成（A2.8 按 ADR-0126 冻结退役关闭，非迁移完成）；T056 已完成，不在本组重复（其 6 个 Tier C 依赖随 A3.2 退役）。
- **目标**：把 073-I 与 D／E／F 需要的 Rust 入口补齐，关闭 9 个 partial 与 5 个 missing 中的可迁项；T037 按 ADR-0113 留项。
- **任务**：

| ID | 源 | 任务 | 验收 |
| ---- | ---- | ---- | ---- |
| A2.1 | T039 | 共享库四 partial：`axis_lib`／`common`／`naming_lib`／`register_lib`；调用方全切 Rust；仅测试消费的 API 列清单 | 无 Python import；两库 partial 关闭或转“仅测试 API 待删”；`cargo test` 绿 |
| A2.2 | T031 | `fetch`／`fetch_all` partial 收口；apply-add 实跑验收；drift `--assembly`；A0.0 复核通过后对件即删；notes 按 en 折叠：只登记 `files[].kind = "notes"`，不建独立任务／`SUMMARY`／`mu-lu-s` 行 | 最新快照四方重建与钉存全等；G1–G5；A0.0 该件结论＋本件验收全等即 `git rm`（rev 3）；无独立 notes 条目 |
| A2.2b | 2026-12-10 新增；2026-12-13 口径修正 | 1.1 lint 门：**写 `en/` 的命令面＝`apply-add`**（经 `entry_slug` 产主件＋补充件）；重建后跑只读 markdownlint＋Related Entries 本地链接检查（ADR-0121／0122）。`rebuild_catalog` 只写 `baseline/catalog-skeleton.json`／`catalog-residual.json`，summary 其余子命令不写 `en/`，均不属门面（Python 原版文件头即注明“不写回 en/_catalog/”） | 受影响件 0 issue；本地链接无缺失或逐条入报告；默认只报告、`--en-lint-gate` 红退 1；不改 `en/` 正文 |
| A2.3 | T032 | 转换链残项：`baseline/entries.json` 更新；A0.0 复核通过后对件即删；notes 并入主词条 `## Notes（原文脚注）`（中文 `## 脚注`），不产独立 notes 文件 | 全库 1,873＋545 全等（第四次全库已有基线）；entries 更新可复算；无 Python 调用；A0.0 该件结论＋验收全等即删（rev 3）；`en/`／`zh/` 无独立 notes 文件 |
| A2.3b | 2026-12-10 新增 | 1.2 lint 门：转换器输出过共同规则面＋最小转义／HTML 纯度＋Related Entries 本地链接；golden 覆盖 MD004／MD022／MD049／MD060 与相对／绝对／归档链接；锚点判据与壳仓 `anchor_key` 同口径（剥标签／实体、只留 ASCII 字母数字小写、顺序游标）；`notes.html#note-N` 按 §6.1 折叠后目标落在主词条 notes 节 | 216 处／52 件裸尖括号（`results/en-md-purity-violations.tsv`）清零或逐条登记；13 处跨页标题锚点与 60 处 notes 锚点判据不误报；golden 全绿 |
| A2.3e | 2026-12-23 新增（用户指令；不计入 119 计数） | 英文页源文定界符补遗（5 页暴露的两类缺陷：`[^key]` 落 `$…$`／`$$…$$` 内，或 `$ …$` 前导空格致 `wrap_math` 配对错位）：修 Rust 转换器 `link_citations` 数学跨度感知（组止于数学内移到跨度后，整组在数学内跳过）＋行内 `$…$` 首尾空白归一（保留 TeX 控制空格 `\ `；`inline`／`table`／跨块同口径） | 全库 en 无 `[^key]` 落数学跨度、无行内 `$` 边界空白错位；受影响 en 重生成且 `html/`、`zh/` 零改动；`convert check-all --normalize` 全等；回归测试＋门禁绿；证据 `results/a2-3e-report.md` |
| A2.4 | T033 | 辅助链残项：确认 divergence／patch pool／roundtrip 全迁；A0.0 复核通过后对件即删 | 逐项 parity 报告；A0.0 该件结论＋验收全等即 `git rm`（rev 3） |
| A2.5 | T034 | `task_ops` 残项：create 覆盖 flags、find_zh_doc 三级、term `--docs` 定点、错误码映射；notes 变更随主词条重译，补充材料随主任务 `scope_files` 交割 | `task_plan` 决策逐条一致；二次序列化字节一致；错误码与 Python 对齐；notes 不新建任务 |
| A2.5b | 2026-12-10 新增 | 1.3 lint 门：`compare`／`detect-updates`／`reopen` 触发 `en/` 变更后跑只读 markdownlint＋本地链接检查，缺失目标入报告（ADR-0121／0122） | 三条命令各有用例；报告含缺失目标；门可红可绿 |
| A2.6 | T035 | `check_all` 9→25 编排（2026-12-19 现行 28 门）：每门带必要参数；`sep check --all` 覆盖现行全部门 | 以 `sep check --list-gates` 为准（现行 28 门）；与 `--list-gates` 键集合一致；红项可归因 |
| A2.7 | T036 | `term_harvest` 五路提取引擎＋缓存；`termhood_ok` 守卫保持；`mandatory_backfill` 依赖的 `check terms --docs` 定点先迁 | ≥3 件试金石；全库抽取 parity；I 组可调用；`mandatory_backfill` 解除阻塞或标留项 |
| A2.8 | T037 | 术语在线四件：`termonline_token`／`tl_crawler`／`tl_browser_batch`／`tl_jwt_crawl`；ADR-0113 留项 | 不新增 DPAPI 依赖；恢复有效会话后三条查询试金石；原口径“未恢复则保持留项，不计完成”已由 2026-12-16 用户裁定取代：按 ADR-0126 冻结退役关闭（非迁移完成） |
| A2.9 | T038 | `mandatory_backfill`、`indep_review` 等生成器／运维残项；retire 项清单交 A3.2 统一退役 | 幂等＋产物字节全等；retire 清单完整移交 A3.2；`rules/05/tools.md` 同步 |

- **依赖**：A2.1→A2.2／A2.5；A2.7 是 A0 硬条件；A2.9 等 A2.7 的 `--docs`。
- **证据**：`results/a2-*`、逐件 parity、`git ls-files` 前后、`cargo test`。
- **注意**：T056 已完成（阶段 C／D、两脚本已删、`en-roundtrip.yml` 无 Python）；6 个 Tier C 依赖脚本在 A3.2 统一退役，不重开 T056。

### 073-A3 测试迁移、删 Python 与 CI 零 Python（源 070-T040–T042、T055、T068、T069）

- **状态**：完成（2026-12-18；A3.0–A3.8 全收口，2026-12-18 复核整改完善证据）；本组是 070 的“红线组”，不完成则 070 不能关闭。
- **目标**：把 81 个 Python 测试文件与 195 个 `tools/*.py` 清零，28 门全 Rust（现行），CI 白名单外无 Python。
- **任务**：

| ID | 源 | 任务 | 验收 |
| ---- | ---- | ---- | ---- |
| A3.0 | T068 | 伞任务：Tier A＋B 本地长期脚本全 Rust；`rules/05/tools.md` 同步；文档无 `python tools/` | Tier A＋B Python 计数 0；登记表与 `sep` 命令一一对应；T041 后复核 |
| A3.1 | T040 | 测试与 golden 迁移：按当树实测 60 件测试（58 `test_*`＋2 辅助）分三批（单引用件→共享库→oracle 型＋辅助，即 A3.1b）；golden 53 案例中 31 件 python-oracle 换轨（A3.1c）；以当前 Python 测试为 oracle 逐文件对拍，迁一件、验一件、删一件（A0.0 同规） | 每个 Python 测试文件删除前有当前对拍等价证据；`cargo test` 全绿且总数不低于 525；`sep golden --all` 53/53 且 python 命令 0 条；无 Python 测试门 |
| A3.2 | T041 | 残项收口与终验：13 retire（含 `tools/__init__.py`）＋6 个 T056 Tier C＋`pyproject.toml`／`uv.lock`／`uv-shadow.yml` 链路；核对 A2／A3.1 是否已按“A0.0 复核＋替换确认即删”删净（85 ported／9 partial／81 测试不在本任务重复删除） | `git ls-files 'tools/*.py'` 为空；`uv` 链路删除；未删净件逐件列原因；删除用 `git rm`，禁 `git add -f` |
| A3.3 | T042 | 零 Python 门禁：`sep check`／`fetch`／`audit`／`termbase` 覆盖全部原命令；CI 绿 | `git ls-files 'tools/*.py'` 为空；`sep --help` 覆盖登记表；CI 实际运行绿 |
| A3.4 | T055／T069 | CI 收口：移除 `unittest` 门；CodeQL 去 `python` 语言；白名单外无 `setup-python`／`python tools/`／内联 Python；红项演练（补遗验收：`sonar.yml` 去 3 个 python 规则键；`create-pdf.yml` 豁免单独登记） | 28 门全 `sep`（现行）；工作流 grep 0；红→绿演练日志；CI 时长 ≤ 基线＋20% |
| A3.5 | 2026-12-15 补遗 | 文档与契约命令清零：`rules/**`、`AGENTS.md`、`tasks/README.md`、`tools/README.md`、`tools/golden/README.md`、`specs/001` contracts、`journal/README.md`、`baseline/term-concepts.md`、`.github/pull_request_template.md` 中 `python tools/…` 换 `sep` 等价；ADR 与历史 `results/` 豁免不改写；死引用随之清零 | 白名单外 `rg 'python tools/'` 0；命令抽样 ≥3 件可跑；死引用 0 未登记；证据 `results/a3-5-*` |
| A3.6 | 2026-12-15 补遗 | specs 活跃证据脚本退役：059 `recheck`、073 `p11_triage`／`p11_reclass`／`d7_check`／`citations_ledger`、060 `nonlatin_scan`、058 `term_collision_notes`、044 `b0_scan_all`、039 `migrate_en_patches`、013 `gnd_triage`、078 `audit`、062 `phase12`、070 `t013_check` 逐件三选一（迁 `sep` 子命令／改 Rust 测试／转结果快照）；035 `entry_pdf` 随 PDF 豁免 | 活跃引用 0 或逐条豁免登记；清单与 `git ls-files 'specs/**/*.py'` 对账；证据 `results/a3-6-close-report.md`、`results/a3-6-final-disposition.tsv`（`results/a3-6-specs-scripts.tsv` 为分析快照）；已披露边界：`sep phase12 --rebuild-b3` B 族账本生成未迁（`W_B3_LEDGER`）、`sep audit citations build` 扫描较正本多 2 条候选已于 2026-12-19 定性为 waived（`art-ethical-value`→english、`japanese-confucian`→book） |
| A3.7 | 2026-12-15 补遗（用户裁定） | 历史 specs .py 冻结登记：约 446 件一次性脚本（058 178／021 46 等）不迁 Rust、不进删除面；建 `results/py-history-manifest.tsv`（路径／sha256／所属规格／用途／最后引用日期）；口径写入 `rules/05/tools.md` | 0 漏登；manifest 与 `git ls-files` 可对账；历史脚本不得再被当活跃证据引用 |
| A3.8 | 2026-12-15 补遗 | 零 Python 防复发门：新增 `sep check python-zero`（判据：`tools/*.py`＝0；`specs/**/*.py` ⊆ 冻结清单；活跃文档 python 引用 0；白名单：ADR／历史 results／`create-pdf`）；计入 `--list-gates`；规则写明禁止新增 .py | 门可红可绿＋3 反例；`--list-gates` 与实现一致；CI 矩阵自动纳入；证据 `results/a3-8-*` |

- **依赖**：A3.1→A3.2→A3.3；A3.4 等 A3.1（unittest 门最后移除）；`create-pdf.yml` 按 2026-12-03 裁定豁免。
- **证据**：`results/a3-*`、`git ls-files`、CI 运行记录、红项演练日志。
- **注意**：先补后删（ADR-0107）不变；删的时点按 2026-12-10 用户裁定改为“A0.0 复核＋替换确认即删”——每件 Python 先经 A0.0 以当前 Python 重跑差异复核，再由该件 Rust 替换通过本件验收（parity 全等／测试等价／CI 同面实跑绿）后同批 `git rm`，不再归拢 A3.2；仍有 Python 消费者的，随该消费者迁移完成即删并登记依赖；T037 留项单独列明。禁在替换未验收或 A0.0 未复核前删除，禁为清零降判据。
- **补遗口径（rev 4 草案，2026-12-15）**：A3.1 原“77 测试”为旧口径，实测 60 件（58 `test_*`＋2 辅助），按 `results/a3-1-import-map.tsv` 分三批（单引用件→共享库→oracle 型＋辅助），即 A3.1b；golden 53 案例中 31 件以 Python 为 oracle（其中 5 例所指工具已删），换轨归 A3.1c，验收为 `golden --all` 53/53 且 `meta.json` 中 python 命令 0 条。A3.4 补遗验收见其行注。

### 073-A4 Rust 工程治理残项（源 070-T064–T067）

- **状态**：部分完成（A4.1／A4.2／A4.4 完成；A4.3 待执行，等日历 4 周，0／4）。
- **目标**：把 W6 六项 partial 中的四项收口，使工程面可交付；T066 的 4 周复验按日历滚动。
- **任务**：

| ID | 源 | 任务 | 验收 |
| ---- | ---- | ---- | ---- |
| A4.1 | T064 | `cli/*` 域拆分：`src/cli/{check,fetch,term,catalog,journal,ops}.rs`；`lib.rs` 只留库入口；命令语义不变 | `src/lib.rs` 显著下降；`cargo test` 309＋全绿；`sep golden --all` 31/31；`cargo clippy -D warnings -D unsafe_code` 绿 |
| A4.2 | T065 | release 首跑：`release.yml` 手动触发；SPDX 3.0.1 SBOM＋attestation＋SHA256SUMS；release note 记 `rustc -V` 与锁文件哈希 | 首跑成功；附件齐全；SPDX 校验通过；无“声称 ISO 编号”；对外发布须用户批准 |
| A4.3 | T066 | 连续 4 周净构复验：每周清 `target`＋CI 缓存跑全门，记录 `results/netbuild-YYYY-MM-DD.md` | 4 份记录连续通过；缓存命中率／体积／恢复时长有报告；未满 4 周只能标“进行中” |
| A4.4 | T067 | `sep clean --cache` 按 mtime 保留期筛选；默认干跑；保护件与越界拒绝；测试 | 干跑报告含 age／retention／eligible；`--go` 幂等；保护件 0 误删；`check junk`＋`clean --check --strict` 双绿 |

- **依赖**：A4.1 可与 A4.2 并行；A4.2 对外发布前须用户确认；A4.3 跨 4 周，H 组验收记录。
- **证据**：`results/a4-*`、release 附件、周报、清理报告。

### 073-A5 supplement 工具与账目（源 071-T063–T069）

- **状态**：完成（2026-12-05；T062 已完成；2026-12-18 复核整改补齐 A5.1／A5.2／A5.6 收口）。
- **目标**：把“词条原子＝主文＋全部次级页”的工具与账目做齐，供 073-I 按原子全量抽取。
- **任务**：

| ID | 源 | 任务 | 验收 |
| ---- | ---- | ---- | ---- |
| A5.1 | T063 | 账外 77 件补登：逐件定性（闭包补抓／上游残留／脚本误判），补 `files[]` 或 `orphan_retained` | `results/supplement-ledger-gap.tsv`；77 件 0 未判；不动 `html/` |
| A5.2 | T064 | `baseline/catalog.json` 增 `bundle` 为唯一正本（ADR-0112 决策 5）；自动生成 `baseline/bundles.json` 只读投影；1.1.1 落账；1.1.2 三向差集 | ≥3 件试金石（单 supplement／多 supplement／shared）；G1–G5 对账；正本与投影一致（可重生成、空 diff） |
| A5.3 | T065 | 1.2.1 发现口径改包内全量：`index` 直链 ∪ `notes` 引用 ∪ 包内已有 ∪ 闭包；补抓回登 `files[]` | `axiom-choice/choice-and-type-theory.html`、`logic-preference/figdesc.html` 两件试金石；chain／cross／shared 不漏 |
| A5.4 | T066 | 1.2.3 保真扩面：点号文件纳入 `check_yuanwen_fidelity`，映射 `html/<slug>/<base>.html → en/<letter>/<slug>.<base>.md` | I2／I3 沿用；≥3 回归（body／chain／shared）；1 件失配反例会红 |
| A5.5 | T067 | 1.3.1 `compare` 增 `supplement-changed`：主件 sha 未变时按 `bundle` 次级页 sha 判定；shared 只由归属包建账（`goedel/incompleteness-hilbert.html`→`goedel`；`set-theory/basic-set-theory.html`→`set-theory`） | ≥3 例（主文变＋补充变／仅补充变／仅共享件变）；`results/supplement-compare-cases.md` |
| A5.6 | T068 | 任务账扩 `zh_docs`／`scope_files`：先兼容层（旧任务可读、`zh_doc` 保留），全量回填 1,873 件，验证后移除 `zh_doc`；主文在首，`scope_files` 为原子内 en 清单 | 兼容层先行；全量回填无缺；`task_ops` 与 `specs/001` CLI 分步切换；回归绿；旧字段可回退 |
| A5.7 | T069 | 抽取扩源：`term_harvest`／人名抽取输入扩为原子全量（含点号）；波次 TSV 增 `from_supplement`；首现锚点支持任意 `<slug>.<base>`；主文优先、补充副锚 | 主文与 supplement 并见时锚点正确；`check_terms` 泛化＋单测；不改变既有终态 |

- **依赖**：A5.2→A5.3→A5.5→A5.6；A5.4 与 A5.3 可并行；A5.7 是 I 组硬条件；A5.1 先出清单再分批写。
- **证据**：`results/a5-*`、`results/supplement-ledger-gap.tsv`、`results/supplement-compare-cases.md`、回归日志。
- **注意**：`bundle` 落点已裁 C（`baseline/catalog.json` 正本＋`baseline/bundles.json` 投影）；shared 2 件已裁 A（归属包含包）；不得手改 `html/`。

## 2 B 组：069 TBX 收口

### 073-B1 069 WP-03 残项（源 070-T022）

- **状态**：完成（2026-12-19 复核：T022–T027、T029 已完成，T028 已于 2026-12-03 解冻并随 069 tasks.md 勾选收口；证据 `results/b1-baseline-2026-12-05.md`、`results/b-group-audit-2026-12-19.md`）。
- **目标**：完成 MD 模板、render、字节 parity、幂等、头注入、check-md、删 Python 与 WP 验收。
- **任务**：按 069 T022–T029 执行；重点 T028（G9 按 extract 语义对账放行后的 render parity）。
- **验收**：`sep termbase render --check` 字节一致；二次 render 空 diff；生成头正确；`check-md` 绿；WP 验收签字。
- **证据**：`results/b1-*`、render diff、`sep termbase check --idempotent`。
- **依赖**：A2.1（termbase 共享库）；B1 的 Python 版已于 2026-12-05 删除（证据 `results/b1-baseline-2026-12-05.md`），不在 A0.0 删除面；后续 B3 涉及的新件按 A0.0 规则。

### 073-B2 069 WP-04（源 070-T023，069 T031–T037）

- **状态**：完成（2026-12-19 复核整改：T031–T037 7 项已执行；T035 站点部署 run `50439295205`（2026-12-19T03:44:24Z，commit `f428721`，success；zh 硬门 G29 与 linkcheck broken=0）补证，另 quality run `50439295170` success；local 实跑已验；证据 `069 results/m4/wp04.md`、`results/b-group-audit-2026-12-19.md`）。
- **目标**：写入器清零、读取器清点／回归、站点验证、零新增 Python、WP 验收。
- **任务**：按 069 tasks.md T031–T037 逐项执行；文本正本为 069 tasks.md，本卡只跟踪 WP 级。
- **验收**：7 项逐项勾选；写入器无 Python；读取器回归绿；站点验证通过；零新增 Python；WP 验收。
- **证据**：`results/b2-*`、069 勾选同步、站点验证记录。
- **依赖**：B1；A2.7；写 TBX 单线程。

### 073-B3 069 WP-05（源 070-T024，069 T041–T050）

- **状态**：完成（2026-12-19 B3 收口：T041–T047、T049 前轮完成；本轮关闭 T048 Rust 本地 optional parity `sep check termbase-parity`（6 项 ok、不入 `--list-gates`／CI 矩阵、缺 TBX 显式 skipped）、T050 真实 CI 红→绿演练（红 run `50494477067` `termbase` `E_MD` exit 1；绿 run `50495969643` 全 job success、checks `50495969690` success）、T091 现行 TBX lxml 复跑（terms 10,030／persons 4,935；`consistent_all=true`）；证据 `069 results/m7/wp05.md`、`069 results/m8/t091-rng-report.md`、`results/b-group-audit-2026-12-19.md` §7）。
- **目标**：切换 ADR、三次 parity、回退演练、文档同步、WP 验收。
- **任务**：按 069 T041–T050 执行；切换前三次 parity；回退演练必须真跑；文档同步 `rules/` 与 `specs/`。
- **验收**：10 项逐项勾选；三次 parity 记录；回退演练成功；文档同步；WP 验收。
- **证据**：`results/b3-*`、parity 记录、回退日志。
- **依赖**：B2；对件删除随 A0.0 复核＋切换 parity 确认即删；A3.2 终验前完成 parity。

### 073-B4 069 WP-07（源 070-T025，069 T081–T105）

- **状态**：完成（2026-12-19 复核整改：25 项＝23 完成／2 不适用（T086／T105 条件任务）；补 ADR-0129、标准 baseline v2（A19／E0）、b4 证据校正；T091 历史快照注记（V22 lxml 2 正 3 反）已于 2026-12-19 按现行表复跑（`consistent_all=true`，见 `069 results/m8/t091-rng-report.md` §4）；证据 `069 results/m8/b4-report.md`、`rules/adr/0129-术语指纹算法与profile版本规则.md`、`results/b-group-audit-2026-12-19.md`）。
- **目标**：标准基线、追溯矩阵、TBD 裁决、并发一致性、零 unsafe、DCA、profile 版本化、repair／rebuild、proptest、RNG、采购、观察表、Merkle、无库验证、报告层、Merkle 实现／测试、数量控制、分卷预案。
- **任务**：按 069 tasks.md T081–T105 逐项执行；TBD-01–08 逐项裁定或标阻塞；不代裁。
- **验收**：25 项逐项勾选；零 unsafe；并发一致性测试绿；Merkle 实现与测试通过；TBD 全部有裁定或阻塞记录。
- **证据**：`results/b4-*`、069 勾选同步、proptest／Merkle 日志。
- **依赖**：B3；`rules/05/rust-engineering.md` 零 unsafe；标准核证按 `rules/03`。

### 073-B5 069 收口（源 070-T026，069 T051–T053）

- **状态**：完成（2026-12-19 复核整改：T051–T053 已执行；现行 `sep check --all` 28/28 门、`sep check --list-gates` 28 项；证据 `069 results/m9/wp06.md`、`results/b5-close-2026-12-10.md`、`results/b-group-audit-2026-12-19.md`）。
- **目标**：执行前复核、执行后复跑、结果归档。
- **任务**：T051 执行前复核；T052 执行后复跑；T053 结果归档。
- **验收**：3 项逐项勾选；前后复跑一致；归档可查；069 tasks.md 与 073 同步。
- **证据**：`results/b5-*`、归档目录。
- **依赖**：B1–B4。

## 3 C 组：064 残项

### 073-C1 G29 渲染残留扫描接线（源 070-T016）

- **状态**：完成（2026-12-19 复核整改：壳仓 `deploy.yml` build job 已接 zh 硬门与 en 镜像报告；G29 根级页面扫描修复（`--exclude en --exclude zh` 覆盖根级 `index.html`／`404.html` 与字母目录）；run `50439295205`（commit `f428721`）zh 硬门 0 残留、linkcheck broken=0；证据 `results/c1-render-artifacts.md`、`results/c-group-audit-2026-12-19.md`）。
- **目标**：壳仓 `deploy.yml` 部署前或主仓构建后自动跑 Rust 版渲染残留扫描；原 `render-artifact-audit.yml` 已按 ADR-0107 废除，不得恢复。
- **任务**：`sep check render-artifacts --dir <dist>` 接入构建后／部署前；一次实跑工件；`rules/05` 同步；失败即红。
- **验收**：工作流接线；一次实跑工件；`rules/05` 有登记；不恢复已删工作流。
- **证据**：工作流 diff、实跑工件、`rules/05` diff。
- **依赖**：A3.4（CI 面）。

### 073-C2 G31 机检误报词表（源 070-T017）

- **状态**：完成（2026-12-19 复核整改：现行词表 v3（6 条）；证据 JSON `results/c2-false-positives-v3-2026-12-19.json`（suppressed logic 78／register 19／measure 1／punct 4）；`false_positive_list.errors` 非空判红（`E_FALSE_POSITIVES`）；四例 golden 同步 v3；证据 `results/c2-false-positives.md` §7、`results/c-group-audit-2026-12-19.md`）。
- **目标**：建版本化误报词表（logic／register／measure／punct 四器），逐件 rv 记录引用同一清单。
- **任务**：词表文件＋四器读取＋回归用例；不得只写“已知误报”散记；词表变更留日期与理由。
- **验收**：四器共用词表；回归用例绿；`results/c2-*` 有词表版本与命中数。
- **证据**：词表文件、四器 diff、回归日志。
- **依赖**：A2.6。

### 073-C3 G32 术语生命周期（源 070-T018）

- **状态**：完成（2026-12-19 复核整改：并键语义（`from` 键＋`from.alias` 去重保序、`alias_added`／`skipped_aliases`）＋审计 fail-closed（`E_AUDIT`、`tbx_written`）＋4 新回归测试；证据 `results/c3-flow-lifecycle.md` §7、`results/c-group-audit-2026-12-19.md`）。
- **目标**：`term_flow` 补“未用撤回”“并键”子命令与审计日志；Rust 术语工具等价层同步实现。
- **任务**：子命令＋审计日志＋测试；与 `sep termbase flow` 现有 rowspec 流水线兼容；并键须 `formerId`。
- **验收**：两子命令可用；审计日志可查；测试绿；T036 迁移不丢失。
- **证据**：`results/c3-*`、CLI help、测试。
- **依赖**：A2.7。

## 4 D 组：关系处置（源 071-T040–T046）

> 基线为当前 9,244 条术语。I 组新增条目若产生新撞形／多义，由 073-Z4 复跑 `termbase relations --all` 并回补 D 组；D 组不因 I 组未回传而停工，但 D7 的“0 未判”以 Z4 复跑为准。

### 073-D1 多义行逐条定性（现行 49 行；历史 50；源 T040；旧记 52 含 2 行代码围栏示例，2026-12-19 口径更正）

- **状态**：完成（历史快照 2026-12-05／06：50 并键；2026-12-20 Z4 复算：`radical evil` 原文列置 `—` 后现行 **49** 行全并键，`pool-d1.tsv` 行号刷新、`relations --all` 多义 49 一致；证据 `results/pool-d1.tsv`、`results/d1-report.md`、`results/d-group-audit-2026-12-19.md` §3）。
- **目标**：真多义（分行）／译法变体（并键）／登记冗余（删行）三选一；判据三证：语境、域、译法分化。
- **任务**：50 行逐条给结论与证据（口径更正注记：旧记 52 含 2 行代码围栏示例）；产出 `results/pool-d1.tsv`；缺一证不判。
- **验收**：50 行 0 未判；三证逐行可见；分行／并键／删行计数闭合。
- **证据**：TSV、规范句、`termbase relations` 复跑。
- **依赖**：A1.1–A1.4。

### 073-D2 分行键格式统一（源 T041）

- **状态**：完成（历史快照：半角键＋`formerId`，4 个全角键归一；2026-12-19 复核无新缺口；证据 `results/d2-format.md`、`results/d-group-audit-2026-12-19.md`）。
- **目标**：`键（限定语）`，限定语 2–8 字，取学科域或义项特征；`formerId` 记旧 id。
- **任务**：格式规范＋批量检查＋逐条落地；不与既有括注冲突。
- **验收**：新键格式 100% 合规；`formerId` 可追；TBX check 绿。
- **证据**：`results/d2-*`、TBX diff。
- **依赖**：D1。

### 073-D3 真撞形逐组处置（源 T042；2026-12-28 重建 265 组）

- **状态**：完成（历史快照：原文形 27 组，豁免 8／处置 17／残余并键 2；**2026-12-28 按用户裁定重建为中文译名主形 265 组**〔豁免 158／处置 106／改定 1〕，原 27 组归档 `results/d3-cases-source-form.md`；证据 `results/d3-cases.md`、`results/d3-collisions.tsv`、`results/d3-rebuild-2026-12-28.md`）。
- **目标**：每组留规范句 `撞形{豁免|改定|处置|残余并键} YYYY-MM-DD：理由（对象），不合并`；回填 `rules/03` 判例表。
- **任务**：27 组逐组裁定；不得“统一成同一个词”；并键须 `formerId`。
- **验收**：27 组 0 未判；规范句齐全；`rules/03` 判例表同步。
- **证据**：`results/d3-*`、判例表 diff。
- **依赖**：D4（先修表头污染）。

### 073-D4 表头污染修复与 ① 项重跑（源 T043）

- **状态**：完成（历史快照：表头污染修复后 ① 项 28→27；2026-12-19 复核保留历史记录；证据 `results/d4-header-fix.md`、`results/d-group-audit-2026-12-19.md`）。
- **目标**：修 `load_tables()` 表头过滤后重跑 ① 项，确认 28→27。
- **任务**：修复＋重跑＋留痕；Rust `termbase relations` 同步。
- **验收**：① 项 27 组；表头污染 0；报告首行词条数不再为 0。
- **证据**：`results/d4-*`、前后对照。
- **依赖**：A1.1。

### 073-D5 译法变体层撞形检测（源 T044）

- **状态**：完成（2026-12-20 Z4 复算：解析器跳过“删亦作”历史注记后 13 个误报形退出；现行 **289** 形 0 未判（豁免 166／处置 106／既有 12／改定 1／误报 4；`专家知识` 回源 R→C）；历史 251 快照保留；证据 `results/d5-report.md` §6、`results/d-residuals-2026-12-20.md`、`results/d5-variants.tsv`、`results/d-group-audit-2026-12-19.md` §3）。
- **目标**：主形＋亦作形并集撞形（当前只比主形），产出新增候选，人工筛。
- **任务**：扩展检测＋候选清单＋人工筛；不自动并键。
- **验收**：新增候选逐条有结论；误报可登记；不改变既有 27 组。
- **证据**：`results/d5-*`。
- **依赖**：D3。

### 073-D6 术语别名补齐（源 T045）

- **状态**：完成（历史快照 2026-12-06：真实归并行 510 中 336 行判不补；2026-12-19 补两原文列 `vijñaptimātra`／`aspect`；2026-12-20 Z4 复算：两条补正后现行 **334** 行全判不补，`d6-alias.tsv`／`d6-judgments.tsv` 行号刷新；证据 `results/d6-report.md`、`results/d-group-audit-2026-12-19.md` §3）。
- **目标**：510 行归并行中 `→ —`（无中文主形）逐条判是否补别名，产出清单（旧记 511 含 1 行代码围栏示例，2026-12-19 口径更正）。
- **任务**：逐条判定＋清单＋落地；不把“同名不同人”并进来。
- **验收**：510 行 0 未判；补别名者 TBX check 绿；不补者有理由。
- **证据**：`results/d6-*`、TBX diff。
- **依赖**：D3。

### 073-D7 W3 收口（源 T046）

- **状态**：完成（2026-12-20 Z4 复算 D1 49／D5 289／D6 334；**2026-12-28 C-18 重建后 D3 265 判例与现行① 265 组双向一致，`d7_closure` 常数 D3 265／D1 49／D5 289／D6 334 且 `real_repo_d7_closure` 通过**；证据 `results/d3-rebuild-2026-12-28.md`、`results/w3-summary.md`）。
- **目标**：多义／撞形／别名三份清单与 `rules/03` 判例表双向核对；产出 `results/w3-summary.md`；复跑 `termbase relations --all` 确认 ①②③ 0 未判。
- **验收**：清单每条在判例表有对应规范句；判例表无清单外新增；①②③ 0 未判。
- **证据**：`results/w3-summary.md`、双向核对表、复跑输出。
- **依赖**：D1–D6。

## 5 E 组：候选池分层（源 071-T051、T053–T055；T052 移 I33）

> 基线为当前 `term-pool.json`（new 57,099）。I 组的裁定会 publish 部分池项；E 组按开工时池快照分层，E5 收口在 I 组回传后按最新池复算一次，差异逐条解释；不得把 I 组的新增／publish 重复计入本组。

### 073-E1 L1 术语主战场（源 T051）

- **状态**：完成（2026-12-05 机检分层完成：15,721 条中入队 14,054；2026-12-21 人工复核完成并随 E5 写池收口：**B_check 4,348 全清零、term_shape 剩余 0**；`pool-l1-final.tsv` 4,637 条＝A_direct 1,784／C_deferred 2,516／I_person 100／W_work 111／R_registered 126；batch20–38 明细见 `e1-bcheck-report.md`、`e1-term-shape-report.md`；池 layer／triage 已写，见 `w5-summary.md`）。
- **目标**：`phrase`＋`ism`＋`topic` 15,721 条；过 `termhood_ok` 且（freq≥5 或跨≥2 件）者入裁定队列；逐条 A／B／C 与译法。
- **任务**：产出 `results/pool-l1.tsv`（键／类型／频次／跨件数／档／出口）；预计真候选 3,000–5,000，其余 `triage=deferred`。
- **验收**：15,721 条全有 layer 标记；入队者 0 未判；不清零、不伪造进度。
- **证据**：TSV、池 meta、抽样复核。
- **依赖**：A1.4、A2.7。

### 073-E2 L3 书名／刊名（源 T053）

- **状态**：**完成（2026-12-28）**。2026-12-20 产出验收通过（`pool-l3.tsv` 20,140 行；原 in_catalog 1,165／deferred 18,926／registered 49）；2026-12-28 经 b1–b14 完成 1,165 条逐条回源裁定与写库：new 187（新写 TBX）／existing 147（归并既有或同批新建条目）／deferred 831（留池并记理由）；TBX 10,030→10,217（概念层 +188 行）；`pool-l3.tsv` in_catalog 0／deferred 19,757／registered 383；`term-pool.json` new 55,934（L3 18,975／queued 2,768）；`sep-core/tests/e2_l3.rs` 通过；证据 `results/e2-l3-write-report.md`、`results/e2-adjudication.tsv`、`results/e2-l3-report.md`、`tasks/manifests/2026-12-28-e2-b1.json`–`b14.json`。
- **目标**：`italic` 20,140 条；只登记“本库正文将用到”的（首字母大写且含冠词／介词，或与术语在线书目库配对）。
- **任务**：产出 `results/pool-l3.tsv`（键／配对结果／是否入册）；其余留池。
- **验收**：入册者有配对或正文用例；其余 `deferred`；不把整句当书名。
- **证据**：TSV、配对记录。
- **依赖**：A1.4。

### 073-E3 L4 引文层（源 T054）

- **状态**：完成（2026-12-20 复核收口：`pool-l4.tsv` 7,619 条 0 未分——转 Q 22／留池 7,597；判据 pure_fragment 7,227／verb_review 376／sentence_like 16；`pool-l4-q.tsv` 与 `pool-l4-manual.tsv` 22 行一致；`sep-core/tests/e3_l4.rs` 通过；证据 `results/e3-l4-report.md`）。
- **目标**：`quoted` 7,619 条按 §3.1 判据分流：含限定动词或句末标点者转 Q 层；纯引号片段留池。
- **任务**：产出 `results/pool-l4.tsv`（片段／判据／去向）；交 F 组；**不裁为术语**。
- **验收**：7,619 条 0 未分；转 Q 清单与 F 可对账；退留池者有判据。
- **证据**：TSV、分流统计。
- **依赖**：A1.4；E3→F1。

### 073-E4 L5 原文层（源 T055）

- **状态**：**完成（2026-12-28）**。2026-12-20 产出验收通过（`pool-l5.tsv` 5,294 行五态 0 未分）；2026-12-21 68 条补原文列已写 TBX、20 条变体匹配既有 TBX 归 registered；2026-12-28 经 12 个只读切片子代理逐条判定、主代理归一／去重与写库：2,748 条 new_candidate → new 376（新写 TBX）／existing 340（归并既有或同批新建）／person 516（交 I 组）／work 398（交 E2）／pool 234／reject 884（非术语留池）；TBX 10,217→10,593（概念层 +376 行）；`pool-l5.tsv` 终态 registered 900／person_like 744／work_like 562／pool 3,088／new_candidate 0；`term-pool.json` new 53,166（L5 2,526；queued 0）；`sep-core/tests/e4_l5.rs` 通过；证据 `results/e4-l5-write-report.md`、`results/e4-l5-report.md`、`tasks/manifests/2026-12-28-e4-1.json`–`e4-12.json`。
- **目标**：`foreign`＋`arabic`＋`greek`＋`cjk`＋`devanagari`＋`hebrew`＋`cyrillic` 5,294 条；与 TBX 现有键对账，分“补原文列／新登记／留池”三态。
- **任务**：补列按 ADR-0087（查无留“—”为终态）；新登记走 W1 同批判定；产出 `results/pool-l5.tsv`。
- **验收**：5,294 条 0 未分；补列可复核；新登记有 owner／日期。
- **证据**：TSV、TBX diff。
- **依赖**：A1.4；A2.7。

### 073-E5 W5 收口（新增，源 §9 分层对账）

- **状态**：完成（2026-12-05 dry-run：57,099 分层闭合、`w5-summary.md` 产出；2026-12-20 I33 复核 `pool-l2.tsv` 8,325 与 L2 一致；**2026-12-21 已执行 `--write` 写池**：57,099 条 layer／triage 全量落盘，写后池 SHA `bbed9841ec62bfc185ff409a29acb06f85ffb7d45163e355d0408d8ee332febc`；triage deferred 42,070／done 1,784／person_line 8,663／queued 3,933／registered 349／work_line 278／q_layer 22；`sep-core/tests/e5_pool.rs` 通过）。
- **目标**：57,099 条分层求和闭合；池 meta 记 `layer=Ln; triage=deferred`；产出 `results/w5-summary.md`。
- **验收**：L1 15,721＋L2 8,325（I33）＋L3 20,140＋L4 7,619＋L5 5,294＝57,099；0 层未归；未裁者不被伪造成“已裁”。
- **证据**：`results/w5-summary.md`、池 meta 统计。
- **依赖**：E1–E4；I33 回传 L2 计数。

## 6 F 组：非英文引文（源 071-T056–T058）

### 073-F1 Q 层台账（源 T056）

- **状态**：完成（2026-12-20 B3 收口：正本 316＝314 历史＋2 waived 新；Q 层 75 全 pass；24 条原 `editorial` 逐条核、原待核项清零（22 保留本库转译并按 q1-cite C-4 保留 `to_verify` 标记、2 改 published、2 译文修订）；060 镜像 `ledger_sha=7084a5ce2efa32f5`（复核补正），`sep audit citations check` 绿；证据 `results/f1-report.md` §7–8、`results/f-group-audit-2026-12-19.md` §7）。
- **目标**：从 `cite_audit` 的 314 条非英文片段导入；逐条补 `origin_lang`／可得性／承载形态；正本落 `baseline/citations/`，自动生成 `specs/060` q1-cite 只读镜像。
- **任务**：建 schema（id／slug／原文／语种／origin_lang／可得性／承载形态／译文／凭证日期）；导入 314 条历史（2026-12-19 正本 316＝314 历史＋2 waived 新）；写生成器产出 060 镜像；与 `check_quotes`／`cite_audit` 同 hash。
- **验收**：正本 0 未判；正本与镜像一致（镜像可重生成、空 diff）；台账与引文审计可对账；不建第二套真相。
- **证据**：`baseline/citations/`、`specs/060` 镜像、导入日志。
- **依赖**：DC-2（已裁）；E3。

### 073-F2 Q-T 层判定（源 T057）

- **状态**：完成（2026-12-19 复核整改：ADR-0118／profile v2／`quotations.tbx` 入册 1 条；文档数据勘误——候选表 48 行＝36 `q_layer`＋12 `pool:italic`，入册 1 条、留候 2 条；证据 `results/f2-report.md`、`results/f-group-audit-2026-12-19.md`）。
- **目标**：按 §3.2 七条硬约束筛 ≤200 条候选，逐条审定；扩 `profileVersion=2` 新增 `quotation` 类型，另立 ADR；词数阈值 12。
- **任务**：候选筛选（≤12 词／权威工具书独立条目／本库 ≥2 件同形引用）＋逐条审定＋profile v2＋schema／序列化／检查器同步＋`check_terms` 跳过 `quotation` 括注核验。
- **验收**：ADR accepted；≤200 条；每条有 definition／subjectField／context／status=candidate；12 词阈值；不进入正文首现括注规则。
- **证据**：`results/f2-*`、TBX profile v2、ADR。
- **依赖**：DC-1／DC-3；F1。

### 073-F3 交叠检查与 citation-overlap 门（源 T058＋T010b）

- **状态**：完成（2026-12-19 复核整改：`citation-overlap` 门已入 28 门方案；`hash` 改取 F1 canonical、新增 `norm_hash`；历史报告加 2026-12-06 快照横幅；`tbx_entries=14966`／`q_layer=75`／`hits=0`；证据 `results/f3-report.md`、`results/f-group-audit-2026-12-19.md`）。
- **目标**：确认 TBX 与 Q 台账无同一片段双登记；`check_all` 增 `citation-overlap` 门，0 命中。
- **任务**：交叠检测＋门禁接线＋回归用例；同一片段同一 hash。
- **验收**：0 双登记；门可红可绿；`check_all` 28 门方案（含 `citation-overlap` 与 `toc-titles`；清单以 `sep check --list-gates` 为准）。
- **证据**：`results/f3-*`、门禁输出。
- **依赖**：F1、F2。

## 7 G 组：补充材料重评（源 071-T070–T071）

### 073-G1 11 件既有译件重评（源 T070）

- **状态**：完成（11 件 0 未判：4 件处置／7 件“无 supplement”；证据 `results/supplement-recheck.md`）。
- **目标**：11 件逐件出结论：4 件按原子补齐（`japanese-aesthetics` 6 件成篇签完成、`imprecise-probabilities` 2 件占位待译、`axiom-choice` 缺 1 件、`logic-preference` 的 `figdesc` 定性），7 件确认无次级页并签“无 supplement”。
- **任务**：逐件核包内清单；`figdesc` 二选一并留理由；产出 `results/supplement-recheck.md`；不以“没看见”代确认。
- **验收**：11 件 0 未判；4 件处置明确；7 件有“无 supplement”签注；`figdesc` 有裁定。
- **证据**：`results/supplement-recheck.md`、包内清单。
- **依赖**：A5.3、A5.4。

### 073-G2 W8 全量回归与收口（源 T071）

- **状态**：未开始；部分依赖 073-I。
- **目标**：`check_all` 全绿；`check_yuanwen_fidelity`（含点号）0 issue；`compare` 三分支用例通过；77 件账外清零或全部登记缺省；产出 `results/w8-summary.md`。
- **验收**：上述四项全过；原子数／覆盖／缺口／重评结论／未决项齐全；不把 073-I 未回传的项写成完成。
- **证据**：`results/w8-summary.md`、门禁日志、compare 用例。
- **依赖**：A5、G1；全量收口可等 073-I。

## 8 H 组：P11 别名行清理（原 075 并入）

> H0 已完成（2026-12-04）：484 条三源分诊、五类闭合、L257 修复；证据迁入 `bin/p11_triage.py` 与 `results/p11-*`。本组只承接 B1–B3 与收口，不重开 H0。

### 073-H1 P11 判据改判与 ADR（源 075-B1）

- **状态**：部分完成（2026-12-19 复核整改：硬门 P11a／P11b＝0、legacy 373；影子观察期至 2027-01-04，从严 2027-01-15，未到期；见 `results/h1-status-2026-12-19.md`）。
- **目标**：旧谓词把“左段＝条目标题”套在“左段＝索引词”的现行形态上，属判据与语料形态错配；新谓词为“左段 ∈ 上游索引项 ∪ baseline 标题；右段 ∈ baseline 标题 ∪ 上游目标；二者皆不满足 → 残段”。
- **任务**：出 ADR 草案（含旧 484 条逐条 class 归属、为何不是 484 行数据同时出错）；经用户批准后改 `sep check toc-titles`（原 `recheck.py`，已迁 Rust）P11 为 `P11a_upstream_or_title`（0 命中）＋`P11b_orphan_left`（残段，0 命中）；旧 P11 保留一个发布周期（至下一 release tag 且 ≥30 天）作非阻断影子报告，确认无新残段后撤除；保留 `check_summary.alias_fragments` 功能词首尾判据；不得机械替换。
- **验收**：ADR accepted；新谓词全库 0 命中；旧谓词 484 条逐条有 class；影子报告一周期无新增残段（观察期最早 2027-01-04、从严 2027-01-15，未到期前不得撤除）；`sep check toc-titles` 可按 ADR-0116 回退；无“把告警改没”的批量替换。
- **证据**：ADR、`results/h1-*`、`results/h1-status-2026-12-19.md`、旧新谓词对拍、影子报告。
- **依赖**：H0 证据；A3.4（CI 面）。

### 073-H2 E 类 20 条（源 075-B2）

- **状态**：完成（2026-12-19 复核整改：20 条全 retain：A7／B12／E1；按现行 `zh/SUMMARY.md` 四字段内容全匹配，仅行号漂移；`toc_titles.rs` P11a／P11b 独立计数器修复样本上限截断并新增 12 条命中单测；证据 `results/h2-p11-e-class.tsv`、`results/h-group-audit-2026-12-19.md`）。
- **目标**：20 条递归自指别名逐条核是否该在 `SUMMARY.md` 保留（ADR-0060 只处理 `mu-lu-s`）。
- **验收**：20 条 0 未判；保留／删除各有依据；不批量删行。
- **证据**：`results/h2-p11-e-class.tsv`。
- **依赖**：H1（判据口径）。

### 073-H3 D 类 122 条（源 075-B3）

- **状态**：完成（2026-12-19 复核整改：122 条全 retain：A55／B65／D2；0 条补全；按现行 `zh/SUMMARY.md` 四字段内容全匹配，仅行号漂移；`toc-titles` 纳入 28 门矩阵（`jobs()`／`gates()`＋测试）；证据 `results/h3-p11-d-class.tsv`、`results/h-group-audit-2026-12-19.md`）。
- **目标**：122 条本地变体对照上游快照确认短写是否可接受；不可接受者补全。
- **验收**：122 条 0 未判；补全者 `check_summary` 硬 0；不补者有上游对照理由。
- **证据**：`results/h3-p11-d-class.tsv`、上游对照。
- **依赖**：H1。

### 073-H4 P11 收口（源 075-收口）

- **状态**：完成（2026-12-19 复核整改：H2 20 条／H3 122 条按四字段内容全匹配（仅 `SUMMARY.md` 2790 导致行号漂移）、历史 TSV 保留；075 无目录与跟踪文件，`specs/README.md` 并入历史说明为例外；输入钉方案与验收口径见 `results/h-group-audit-2026-12-19.md` §5）。
- **目标**：证据迁入 073、075 销号、索引更新、`triage --check` 复算。
- **任务**：`python -I specs/073-residual-consolidation/bin/p11_triage.py --check` 输出 `p11_hits=484` 且五类和为 484（历史冻结复算）；`p11_reclass.py --check` 新谓词硬门 `P11a=0`／`P11b=0`；现行 `sep check toc-titles`（Rust）P11a／P11b 均 0，已入 28 门方案；`sep check summary` 硬错误 0；`results/p11-*` 与 `bin/p11_triage.py` 入库；`specs/075` 已删；`specs/README.md` 不再有活跃 075（并入历史说明为例外保留）。
- **验收**：上述全过；无 075 目录／跟踪文件（`specs/README.md` 历史说明例外）；历史 H1／H2／H3 TSV 保留不改；H2 20 条与 H3 122 条按四字段内容对账一致（仅行号漂移）；证据复跑记录输入钉（日期、`N_lines_SUMMARY`、`zh/SUMMARY.md`／`baseline/entries.json`／`baseline/p11-variants.tsv`／上游快照 SHA-256）；旧 P11 影子 373 按 H1 单独跟踪，不纳入 H4 收口。
- **证据**：命令输出、`git ls-files`、索引、`results/h-group-audit-2026-12-19.md` §5、输入钉记录。
- **依赖**：H1–H3。

## 9 I 组：AZ 遍历（原 074 并入）

> 详细执行面见 `i-az-sweep.md`；本组共 35 个执行单元。原 074 的 P0／27 波／W2／W4／回传全部保留，编号改为 073-I。

### 073-I 前置任务清单（2026-12-04 刷新）

I 组不是“拿到就能跑”；前置分四层，**硬门是 A0，A0 的硬条件是 A1 全部、A2.7、A5.2–A5.4、A5.7**。

| 层 | 前置任务 | 作用 | 当前状态 |
| ---- | ---- | ---- | ---- |
| 硬门 | **073-A0** | 7 条二值签门；未签 I 组不得开工 | 完成（2026-12-05 签门） |
| A0-1 | **A1.1–A1.10** | 路径／表头修复、`--all`、依据档、配对率、锚点重建、域聚类、强制门、27 TSV 骨架、term-anchor 门、`subjectField` 受控表 | 完成（2026-12-05） |
| A0-2 | **A2.7** | `term_harvest` 五路提取引擎＋缓存；I 组抽取主入口 | 完成 |
| A0-3 | **A5.2** | `catalog.bundle`（包内文件名＋sha256 有序清单） | 完成 |
| A0-4 | **A5.3** | 1.2.1 包内全量发现（index ∪ notes ∪ 包内 ∪ 闭包） | 完成 |
| A0-5 | **A5.4** | 点号文件保真扩面（I2／I3） | 完成 |
| A0-6 | **A5.7** | 抽取扩源＋`from_supplement`＋任意 `<slug>.<base>` 锚点 | 完成 |
| 传递依赖 | A5.2→A5.3→A5.7；A5.2→A5.4→A5.7 | A5.7 必须等 A5.2、A5.3、A5.4；A5.3 与 A5.4 可并行 | — |
| 运行条件 | A0 条件 4–7 | 命令面可用、基准钉、写锁／写队列空、用户批准写库批次 | 已满足（2026-12-05 签门） |
| 组内顺序 | I0 → I1–I27 → I28／I29–I33 → I34 | I0 前置核验；27 波串行；I28 与 W4 在波后；I34 回传 | 进行中（I0 完成；I-c 进行中） |
| 可提前 | **I33**（L2 差集）已在 A0 后完成（2026-12-20）；**I32**（T050 已裁 B）已完成（2026-12-20） | 不等 27 波；只读／profile 例外 | I33、I32 完成（I31 亦完成） |

**不是 I 组硬前置**（不要误列）：

- A5.1（77 件账外补登）：与 I 组无直接写依赖；A5.2 的 `bundle` 不要求先补完 77 件。
- A5.5（`compare` 补充分支）／A5.6（任务账 `zh_docs`）：属 1.3 交割面，不是 27 波抽取的前置。
- A3（测试／删 Python／CI）：I 组只要求 Rust 命令可用，不要求 T041 已删 Python；A0 明确不要求 T041。
- A2.1／A2.2–A2.6／A2.9：是工程收口项，不是 I 组硬门；A2.7 单独列出。

> 若执行中发现 `term_harvest` 实际复用 A2.1 的共享库，按“实现依赖”处理：先完成 A2.1 再签 A0；此项须在 A0 证据中逐条说明，不默认为硬前置。

### 073-I0 前置核验（源 074-P0）

- **状态**：完成（2026-12-05）；依赖 073-A0 七条（已签）。证据 `results/az/p0-preflight.md`。
- **任务**：读 A0 证据；重钉 HEAD／TBX SHA／persons SHA／池 SHA／en／html 快照／`rustc -V`；抽 1 件含 supplement 的样本只读试跑（抽取→三源→1 条概念行→四跑）；写 `results/az/p0-preflight.md`。
- **验收**：A0 七条全绿；基准钉与 A0 一致或差异有解释；样本四跑可跑；写队列空；用户批准写库批次。
- **证据**：`results/az/p0-preflight.md`、SHA、试跑日志。
- **红则**：缺一条即停，回 073-A。

### 073-I1…I27 27 波（源 074-W1）

- **状态**：待执行；按 `i-az-sweep.md` §4 的顺序与件数执行。
- **任务**：每波六步：源侧抽取（原子全量、`from_supplement`）→三源对账（四态）→逐条裁定（A／B／C、依据、出口）→概念行（D1／D2；`subjectField` 只取受控表）→入库（manifest＋单线程写＋`check --idempotent`＋`render --check`）→四跑门禁。
- **验收**：本节件数 100% 有 TSV 行；四态闭合；概念 D3／空壳 0；manifest 可回溯；四跑绿或逐条登记。
- **证据**：`results/az/<节>.tsv`、`adjudication.tsv`、`concepts.tsv`、`persons.tsv`、`gates.log`、`checkpoint.json`、`tasks/manifests/<日期>-az<节>.json`。
- **依赖**：I0；写库单线程；波内可按 slug 段子批次。

### 073-I28 W2 概念层收口（源 074-W2）

- **状态**：待执行；27 波后。
- **任务**：9,244 条覆盖复算（有锚点／无锚点两口径）；三项机检（禁同义反复／循环／空壳）；每节抽 3 条共 81 条人读；D3 回炉清单。
- **验收**：有锚点者 100% D1／D2；无锚点者 100% 入 `anchor-none.tsv` 并注明；D3／空壳 0；81 条有记录。
- **证据**：`results/w2-concept-coverage.md`、机检输出、抽样表。
- **依赖**：I1–I27。

### 073-I29…I33 W4 人名收口（源 074-W4）

- **I29 新增人名登记（源 T047）**：折叠键差集；A／B／C；籍属／生卒“填／终态”；禁 GND 批量；终态 ≥767。
- **I30 13 族混指拆键（源 T048）**：Leland／Cosimo／Crates／Nicholas V／Philip II／Pythodorus／Radcliff／Sotion／Vacca／Wimsatt／Sherman／Hippolytus／Marcella；逐族消歧备注；不并条。
- **I31 别名归并复核（源 T049）**：多值 `；` 与术语别名链交叉核；防同名不同人误并。**2026-12-20 完成**：persons 多值 alias 5 条，逐值与两表 key／alias（含剥括注简形）零冲突；`sep-core/tests/i31_alias.rs` 通过；证据 `results/i31-alias-review.md`。
- **I32 人名占位串治理（源 T050）**：**已裁 B（记例外），2026-12-20 关闭**：人名条目无概念层，profile 显式登记（`subjectField=人名`、`definition=人名条目`）；4,935 条占位串不改，检查器按 profile 通过；不写伪概念定义。证据 `baseline/termbase/tbx-person-profile.md`、`results/d-residuals-2026-12-20.md` §4。
- **I33 L2 人名差集（源 T052）**：8,325 条与 persons 折叠键求差；`results/pool-l2.tsv`；不建行、不动终态。**2026-12-20 完成**：8,325 行（`recorded=yes` 1＝Henry VIII／`no` 8,324，0 未分），`sep-core/tests/i33_l2.rs` 逐行复算通过；证据 `results/pool-l2-report.md`、`results/pool-l2.tsv`。
- **验收**：I29 新增全登记、终态不降；I30 13 族逐族结论；I31 多值 alias 0 未判；I32 有裁定或阻塞记录；I33 8,325 条 0 未分。
- **依赖**：I1–I27（I33 可先做）。

### 073-I34 回传（源 074-回传）

- **状态**：待执行。
- **任务**：写 `results/az-handback.md`：27 波计数／1,873 行／9,244 概念覆盖／5,484 锚点／545 原子／人名／未决项／manifest 与门禁索引／token 记录。
- **验收**：八项齐全；073-Z7 可按回传包独立复算；无“已完成”空话。
- **证据**：`results/az-handback.md`。
- **依赖**：I1–I33。

## 10 Z 组：收尾、全量复核与结束补遗

### 073-Z1 070 全量验证（源 070-T060）

- **状态**：未开始。
- **目标**：`cargo test`／`cargo clippy -D warnings -D unsafe_code`／`cargo deny check`／`cargo fmt --check`／`cargo doc`／`sep check --all`（门数以 `sep check --list-gates` 为准；2026-12-25 实测 29 门）／`sep golden --all` 53/53／parity 全绿。
- **验收**：全部退出 0；`sep check --list-gates` 全部门全 Rust（2026-12-25 实测 29 门）；`git ls-files 'tools/*.py'` 为空；无 Python 门；证据落 `results/z1-*`。
- **证据**：命令输出、CI 运行记录。
- **依赖**：A3、A4、B、C、D、E、F、G、H。

### 073-Z2 文档同步（源 070-T061）

- **状态**：未开始。
- **目标**：`specs/README.md`、`sep-core/README.md`、`rules/03`／`04`／`05`／`10`、`zh/PROGRESS.md` 生成；任务头注与计数一致。
- **验收**：索引生成无 diff；文档无 `python tools/`（Tier A／B 面）；计数与实测一致；链接检查绿。
- **证据**：`results/z2-*`、diff、链接报告。
- **依赖**：Z1。

### 073-Z3 070 收口（源 070-T062）

- **状态**：未开始。
- **目标**：064／069 剩余清零或标注阻塞（G13／G14／G26／G28／G29／G31／G32／G33、形态门、状态同步）；070 未完成项逐条列原因；TBD-00 已销项（2026-12-04 用户确认无此需求）；EP-05／EP-06 已注销（2026-12-04 用户决定不再执行，保留历史记录）；提交推送，工作树干净。
- **验收**：064／069／070／074／075 无未解释残留；`git log origin/main..main` 为空；工作树干净。
- **证据**：`results/z3-*`、`git status`、`git log`。
- **依赖**：Z1、Z2；B（069）、C（064）、H（075）。

### 073-Z4 071 全量回归（源 071-T059）

- **状态**：未开始；等 I 组。
- **目标**：`check_all` 全绿；四项专项（anchor／concept／relation／citation）落报告。
- **验收**：四项报告齐全；锚点 5,484 落账；有锚点术语 100% D1／D2，无锚点者入 `anchor-none.tsv` 并注明，空壳 0；关系 ①②③ 0 未判；引文 0 双登记。9,244 覆盖比例按“有锚点／无锚点”两口径报告，不把 `anchor-none` 算作完成。
- **证据**：`results/z4-*`、四项报告。
- **依赖**：D、E、F、I。

### 073-Z5 27 波台账汇总（源 071-T060）

- **状态**：未开始；等 I 组。
- **目标**：`results/az-summary.md`：每节抽取数／新增数／概念行数／缺口数／未判数；1,873 行总账。
- **验收**：27 节全；1,873 行；与 I 组的 TSV／manifest 对账；0 未判或逐条列明。
- **证据**：`results/az-summary.md`、对账表。
- **依赖**：I34 回传。

### 073-Z6 071 changelog 与 ADR（源 071-T061）

- **状态**：未开始。
- **目标**：若 DC-1 采纳，立新 ADR 登记 TBX 扩 `quotation` 类型；H1 的 P11 判据 ADR 同步；全过程记 `execution-log.md`；`CHANGELOG` 记工程／内容变更。
- **验收**：ADR 编号不冲突（0112 之后取号）；changelog 有条目；执行记录完整。
- **证据**：ADR 文件、`execution-log.md`、CHANGELOG diff。
- **依赖**：F2、H1；Z5。

### 073-Z7 073 全量复核与结束补遗（新增）

- **状态**：未开始。
- **目标**：对 073 自己的主张做独立复算与补遗，防止“合并卡自己假绿”。
- **任务**：
  1. 复算 `results/baseline-2026-12-04.md` 的全部数字；偏差逐条解释。
  2. 复核 070／071／074／075→073 映射 100%，无孤儿任务、无双账、无重复计数。
  3. 复跑 A–I 各组验收命令；红项列原因；不得以“已勾选”代验收。
  4. 复核 I 组回传包：27／27 波、1,873 行、9,244 概念、5,484 锚点、545 原子、77 账外、人名终态不降；复核 H 组 P11 484 与五类。
  5. 结束补遗：把执行中发现的缺口、未决项、返工归因（R1–R5）写入 `results/073-final-audit.md`；同缺口二发升级防线。
- **验收**：`results/073-final-audit.md` 含“逐项复算表＋偏差＋补遗＋未决”；无未解释红项；Z7 签字后 Z8 才可提交。
- **证据**：复算命令、diff、审计表。
- **依赖**：Z1–Z6、I34、H4。

### 073-Z8 最终提交与推送

- **状态**：未开始。
- **目标**：只提交本次相关文件；中文一行信息；提交即推；收工 `git log origin/main..main` 为空；不留半成品。
- **验收**：`git status` 干净；`git log origin/main..main` 为空；CI 绿；站点按 ADR-0064 拉取制更新。
- **证据**：提交记录、CI 运行、`git status`。
- **依赖**：Z7。

## 11 计数与批次

| 组 | 执行单元 | 已完成 | 剩余 | 说明 |
| ---- | ----: | ----: | ----: | ---- |
| A | 45 | 44 | 1 | A0 1＋A1 10＋A2 14（含 A2.2b／A2.3b／A2.5b 三 lint 门，**并含 A2.3c 与 A2.3e**——2026-12-26 归一化核定，二者为实际完成的独立单元，原 §11 “A2 12” 漏计）＋A3 9（原 5＋A3.5–A3.8 补遗）＋A4 4＋A5 7；余 A4.3 等日历 |
| A0.0 | 1 | 1 | 0 | 存量 Python 替换差异复核（2026-12-10 用户指令；单列，不计入 A 组 43） |
| A0.0b | 1 | 1 | 0 | 台账与证据刷新（2026-12-15 补遗草案；单列，不计入 A 组 43；2026-12-19 补全 205 条） |
| A0b | 1 | 1 | 0 | 壳站 CI 全绿（2026-12-08 用户指令；单列，不计入 A 组 43；2026-12-19 修复验证通过） |
| A0c | 1 | 1 | 0 | 部署触发链改造（2026-12-09 用户指令；单列，不计入 A 组 43） |
| B | 5 | 5 | 0 | B1–B5 |
| C | 3 | 3 | 0 | C1–C3 |
| D | 7 | 7 | 0 | D1–D7 |
| E | 5 | 5 | 0 | E1–E5 全部完成（E4 于 2026-12-28 完成） |
| F | 3 | 3 | 0 | F1–F3 |
| G | 2 | 1 | 1 | G1–G2；余 G2（等 I 回传） |
| H | 4 | 3 | 1 | H1–H4（H0 已完成，不计）；余 H1（影子观察期未满） |
| I | 35 | 4 | 31 | I0＋27 波＋I28＋I29–I33＋I34（I31／I32／I33 完成） |
| Z | 8 | 0 | 8 | Z1–Z8 |
| K | 3 | 3 | 0 | K1–K3（085 全量审计加固承接；2026-12-27 用户裁定入册，见 §14；K1／K2／K3 全部完成；K3 收口含 C-18 D3/D7 重建） |
| **合计** | **124** | **82** | **42** | 116＋A3.5–A3.8 四单元＋A0.0b 单列＋A2.3c／A2.3e 两单元＋K 三单元；T068 为伞任务，与 A2／A3 重叠计数；剩余 42＝A4.3 1＋G2 1＋H1 1＋I 31＋Z 8；J 组（083）不计入，实余 191 |

- 当前计数（2026-12-28 rev 48；K3 收口，C-18 D3/D7 重建）：**124 单元／82 完成／42 剩余**（剩余 42＝A4.3 1＋G2 1＋H1 1＋I 31＋Z 8）。K3 完成使 K 组 3／3、完成 81→82、剩余 43→42；此前口径 124／81／43（rev 47／46／45）、124／80／44（rev 43）、124／79／45（rev 42）、124／78／46（rev 40／41）、124／77／47（rev 39 入册）。
- 上一口径（2026-12-26 归一化核定；再上一口径 2026-12-24 rev 35 为 119／75／44）：**121 单元／77 完成／44 剩余**。**变更说明**：2026-12-26 归一化发现 `tasks.md` 的 A 节实有 47 条勾选项，而 §11 原按“A 组 43＋单列 A0.0／A0.0b”只承认 45 条，差 2 条为 **A2.3c**（HTML 纯度 113 处修复，2026-12-13 用户裁定后完成）与 **A2.3e**（英文页源文定界符补遗，2026-12-23 用户指令完成）；两条均为实际完成的工作，故按事实入册：A 组 43→45、A2 12→14、合计 119→121、完成 75→77，**剩余 44 不变**（两项本已完成，不影响剩余构成）。分组见上表；证据见 `results/a-group-audit-2026-12-18.md`、`b-group-audit-2026-12-19.md`、`c-group-audit-2026-12-19.md`、`d-group-audit-2026-12-19.md`、`f-group-audit-2026-12-19.md`、`h-group-audit-2026-12-19.md`、`h1-status-2026-12-19.md`、`pool-l2-report.md`、`i31-alias-review.md`、`e3-l4-report.md`、`e2-l3-report.md`、`e4-l5-report.md`、`e1-term-shape-report.md`、`w5-summary.md`、`non-i-full-review-2026-12-20.md`、`results/073-review-2026-12-25.md`。
- 源任务映射：070 未完成 30 项＋071 未完成 36 项＋原 074 35 单元＋原 075 3 批次＝104 项；另设 A0／A1.10／E5／H4／Z7 等收口单元，合计 108；再计入 A0.0／A0b／A0c 与 A2.2b／A2.3b／A2.5b 三 lint 门，合计 114（T068 伞任务只计一次）。rev 4 草案（2026-12-15）再增 A0.0b 与 A3.5–A3.8，合计 119；A0.0／A0.0b 单列，A 组为 43。**2026-12-26 归一化**追加 A2.3c／A2.3e 两单元（原漏计），合计 119→**121**，A 组 43→**45**（A2 12→14）；A0.0／A0.0b 仍单列不计入 A 组。
- 批次：A 组按 A0.0→A1→A2→A5→A3→A4 分 6 批（A0.0 为删除前置）；B 组 5 批；C／D／E／F／G／H 各按任务分批；I 组按 8 批（P0＋6 大节＋8 中节＋8 小节＋W2＋W4＋回传）；Z 组 1 批＋Z7 复算 1 批。具体批次在 `plan.md`。A3.2 只作残项收口与终验，不再承担批量删除。
- 检查点：A0.0、A0、A2.7、A3.2、A5.7、B1／B3／B5、D7、E5、F3、G2、H4、I34、Z3、Z7。

## 12 变更控制

- 本任务书修订须经用户批准；任务号、验收判据、批次、留项的任何变更记入 `tasks.md` 头注与 `execution-log.md`。
- 新增标准、放宽依赖白名单、删除工作流、改变结构、删除 Python、写 TBX 均属不可逆或高影响动作，须先出 ADR／任务书修订，再执行。
- 2026-12-10 裁定：对件删除按“A0.0 复核＋替换确认即删”执行，属 rev 3 已批口径，不再逐件另立批次；退役项与 uv 链路仍归 A3.2 统一收口。
- 执行中发现范围扩大、验收不可达或与既有规则冲突，立即停手，向用户提问并按 §11／§12 登记裁定，不得自行降级验收。
- 2026-12-19 复核整改修订摘要（rev 5）：按 2026-12-19 复核结果回填 §2–§8 任务状态与 §11 计数（119／65／54）；B1／B2／B4／B5／C1–C3／D1–D4／D6／F2／F3／G1／H2–H4 完成，B3／D5／D7／F1／H1 记部分完成并保留剩余项（B3 T048／T050；D5 现行 302 形含 51 新候选待 Z4、D7 现行待 Z4、`d7_closure` 增纠正测试；F1 正本 316、B3 23 条 `editorial` 待核；H1 影子观察至 2027-01-04、从严 2027-01-15）；B3 范围改 T041–T050，D1 52→50、D6 511→510（口径更正注记），现行门禁口径改 28 门（`sep check --list-gates` 28 项）；历史变更控制段落保留不动。证据：`results/b-group-audit-2026-12-19.md`、`c-group-audit-2026-12-19.md`、`d-group-audit-2026-12-19.md`、`f-group-audit-2026-12-19.md`、`h-group-audit-2026-12-19.md`、`h1-status-2026-12-19.md`。
- 2026-12-19 B3 收口修订摘要（rev 6）：T048 本地 optional parity（`sep check termbase-parity`，6 项全绿、不入矩阵）、T050 真实 CI 红→绿演练（红 run `50494477067`／绿 run `50495969643`）、T091 现行表 lxml 复跑（`consistent_all=true`）关闭；B3 10 项全闭合，B 组 5／5，计数 119／66／53。证据：`069 results/m7/wp05.md`、`069 results/m8/t091-rng-report.md`、`results/b-group-audit-2026-12-19.md` §7。
- 2026-12-20 D5／D7 收口修订摘要（rev 7）：D5 修“删亦作”解析后现行 289 形 0 未判（13 个误报形退出、51 新形补齐结论）；D1 49／D6 334（因 2026-12-19 原文列补正）；D3 判例 27 与现行 25 组一致；`d7_closure` 通过，现行三清单 0 未判，D 组 7／7，计数 119／68／51。证据：`results/d5-report.md` §6、`results/w3-summary.md`、`results/d-group-audit-2026-12-19.md` §3。
- 2026-12-20 F1 B3 收口修订摘要（rev 8）：24 条原 `editorial` 逐条核（22 保留本库转译并按 q1-cite C-4 保留 `to_verify` 标记、2 改 published＝Carlyle 1824／Boethius Loeb 1918；修订 Francis-Marchia 与 Richard-Sophister 译文）；原待核项 0，Q 层 75 分布 41／8／4／22，镜像 `ledger_sha=7084a5ce2efa32f5`（复核补正），check 绿；F 组 3／3，计数 119／69／50。证据：`results/f1-report.md` §7–8、`results/f-group-audit-2026-12-19.md` §7。
- 2026-12-20 内容留项复核与 I32 收口修订摘要（rev 9）：D5 `专家知识` 经文献回源由 R 改判 C（289 形分布豁免 166／处置 106／既有 12／改定 1／误报 4）；`stare decisis` 无现行 `subjectField`（首现锚点正确）；《宗义摩尼鬘》书名误置待批准；I32 按 profile 例外与 4,935 条实查关闭，I 组 2／35，计数 119／70／49。证据：`results/d-residuals-2026-12-20.md`。
- 2026-12-20 I33 收口修订摘要（rev 10）：`pool-l2.tsv` 8,325 行（命中 1＝Henry VIII、未命中 8,324、0 未分），`i33_l2` 逐行复算通过；I 组 3／35，计数 119／71／48。证据：`results/pool-l2-report.md`、`results/pool-l2.tsv`。
- 2026-12-20 I31 收口修订摘要（rev 11）：persons 多值 alias 5 条与两表 key／alias（含剥括注简形）交叉核零冲突；`i31_alias` 测试通过；I 组 4／35，计数 119／72／47。证据：`results/i31-alias-review.md`。
- 2026-12-20 E3 收口修订摘要（rev 12，暂停 I 组）：L4 7,619 条 0 未分（转 Q 22／留池 7,597），人工复核 22 行与 Q 清单一致，`e3_l4` 测试通过；E 组 1／5，计数 119／73／46。证据：`results/e3-l4-report.md`。
- 2026-12-20 E2／E4 验收收口修订摘要（rev 13，暂停 I 组）：E2 20,140 条三态、入册候选正文用例与整句排除达标；E4 5,294 条五态、new_candidate owner/date、100 条 und 复核 68／32 达标；均不写 TBX（写库归后续写队列）；E 组 3／5，计数 119／75／44。证据：`results/e2-l3-report.md`、`results/e4-l5-report.md`。
- 2026-12-20 用户裁定（rev 15）：E2／E4 选 2“重开并补写库”；两项改部分完成，待补 1,165 条书名汉译／登记与 68 条补列＋2,768 条新登记写 TBX；E 组 1／5，计数 119／73／46；E1 下一步先核 B_check 492；《宗义摩尼鬘》按用户指示继续联网查论文后再定。
- 2026-12-23 用户指令新增 A2.3e（英文页源文定界符补遗，不计入 119 计数）：修 Rust 转换器 `link_citations` 数学跨度感知与行内 `$…$` 边界空白归一（保留 TeX 控制空格 `\ `；table／跨块同口径）；全库重生成受影响 en 镜像（`html/`、`zh/` 零改动，`baseline/entries.json` 随转）；补回归测试并跑门禁；证据 `results/a2-3e-report.md`。
- 2026-12-24 补遗校正修订摘要（rev 35）：§11 计数表合计行与“当前计数”行由 73／46 更正为 75／44（E 组 3／5：E1／E5 收口；剩余 44＝A4.3 1＋E2／E4 2＋G2 1＋H1 1＋I 31＋Z 8），与 `tasks.md` rev 78–81 及 E 组收口证据一致；不改任何任务定义与验收判据。
- 2026-12-25 复核补遗修订摘要（rev 36）：独立复算 119／75／44 与剩余构成一致；基线钉零漂移（terms 10,030／persons 4,935／池 57,099）；`sep check --all` 29／29 绿；I-c 恢复点复核 `b2-complete`（791 条／概念行 791；171 件＝23 完成／16 待补／132 部分；b2 队列 6,939／裁定 501／新登记实写 421（裁定 425，4 条写库前去重剔除））；补 `gates.log` 缺 sq／b2 写后门禁记录（复跑并追加）；更新头部状态行与 Z1 门数表述为以 `--list-gates` 为准；不改任务定义与验收判据。证据 `results/073-review-2026-12-25.md`、`execution-log/2026-12-25.md`。
- 本任务书不替代 073 `spec.md`／`plan.md`／`tasks.md`；冲突时以用户最新裁定为准，其次本任务书，其次 `spec.md`。

## 13 关联子任务：083 多语种译本对照与段落级校对（2026-12-23 用户裁定；2026-12-25 并入执行）

- **2026-12-25 用户指令“083任务也合入073”**：083 保留原目录与正本（`specs/083-multilingual-xref-archive/` 的 spec／plan／tasks／results／execution-log 均不迁移），状态改“并入 073 执行”，承办方改 073 会话；其 **195 项未完成清单原样拷入 `tasks.md` 的 J 组**作为统一视图。**J 组不计入 073 的 119 单元**（沿用原“关联子任务”地位），勾选进度仍在 083 侧维护以避免双账。原 2026-12-23 起因由与边界继续有效。

- 用户指令（2026-12-23）：原文链接非必要，有公众号名即可；083 并入整体校对流程，坚持 0 信任；先以段落为单位确定底本；中文译本先查自身质量，再与 `en/` 交叉校对；结果独立结构化存储；并把术语／人名／目录提取复用到 073 的术语表、人名表。
- 归属：083 是 073 的**子任务**，由 `specs/083-multilingual-xref-archive/spec.md` §11 定义流程与数据格式；**不计入 073 的 119 单元**，不改变 073 的六道验收与判定权。
- 输入：`baseline/xref/catalog.jsonl` 中 `lang=zh-Hans` 的 admitted 条目（当前 30 条）；`en/<letter>/<slug>.md` 为唯一底本。
- 输出（只读候选，不写库）：
  - `baseline/xref/align/align.jsonl`：段落级对齐（节标题＋段，`mapping=merged` 表中文合并多段）。
  - `baseline/xref/align/quality.jsonl`：🔴🟡⚪ 质量问题标记（漏译、整节缺失、衍文、未译长串、段数不符）。
  - `baseline/xref/align/lex.jsonl`：term／person／toc 候选，与 `terms.tbx`、`persons.tbx` 的冲突交由本任务书写队列裁定。
- 边界：083 不手改 `zh/`、`zh/SUMMARY.md`、`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`，不写 TBX；非中文译本不翻译，只作结构与术语参照。
- 验收：首批 3 条（moral-dilemmas、concepts、legitimacy）产出可复算 JSONL 与 `results/p6-align-pilot-2026-12-23.md`；`sep check xref` 仍 0 违规。
- 2026-12-23 全量（rev 8）：35 条中文 admitted 已全部对齐（4,611 行）、1,066 条质量标记＋1,066 条复核结论（需人工 465）、3,306 条词条候选、3,306 条两表比对；冲突清单 `results/p6-lex-tbx-conflicts-2026-12-23.tsv`（47 行，其中高置信度 18 条、人工复看真冲突 11 条）待本任务书写队列裁定。报告 `specs/083-multilingual-xref-archive/results/p6-align-full-2026-12-23.md`。
- 083 复核另修 10 条正文结构缺陷（段落被压平／引文碎片），重算 `norm_sha256`，不改 `zh/` 与本任务书两表。
- 2026-12-23 用户新增 7 条指令（rev 33，083 §12–§18）：同译者同译文去重（仅留一份，其余 `superseded` 删正文留证据）；合格译文按所据版次取 SEP 归档原文，清洗归一化为 `baseline/xref/src/<edition>/<slug>.jsonl` 并删未清洗原文，与 `en/` 逐句比较，差异句对应的外译本译文 `proofread_scope=excluded` 不参与校对；不合格译文仅留元数据并 `refetch_policy=deny`；仅中文译本参与术语／人名／目录与本任务书 `terms.tbx`、`persons.tbx`、`zh/SUMMARY.md` 交叉复核（结论仍只交写队列，083 不写 TBX、不改两表）；非中文不翻译、不参与三表比较；全量译文按七维客观口径评分并分 `ex/sss/ss/s/a/b/c/d/e/f` 十级，产出 `results/评价书.pdf`。
- 083 新增交付（均为只读，不改本任务书判定权）：`baseline/xref/src/`（版次原文标准化）、`src/manifest.jsonl`（原始哈希与来源）、`diff/items/<slug>.jsonl`＋`diff/manifest.jsonl`（版次差异句，按文章分片）、`align/scope.jsonl`（排除校对的句）、`align/toc-crosswalk.jsonl`（目录对勘）、`eval/score.jsonl`＋`eval/source-score.jsonl`（评分与依据）。
- 2026-12-23 22:00 追加裁定 Q14–Q20（083 §18）：非中文 222 篇**全篇人工通读**（与中文同标准）；非中文完整性按语种分档阈值；第三方译文内容缺陷**归档不改**，汇总 `baseline/xref/eval/ref-errata.tsv` 交本任务书勘误体系（35 行内容层、16 行结构待修、1 行转 `en-errata`）；评价书**严格一版到位**；非中文逐段判据；§16 澄清——非中文排除的只是三表交叉，句子差异照做；评价范围按去重后 **257 篇**（中 35／葡 221／日 1）计。
- 2026-12-23 23:40：083 交付 `baseline/xref/diff/items/`（245 片、164,492 句对，254／257）与 `align/scope.jsonl`（501 段标 `proofread_scope=excluded`，段落级）；3 条无法比对（2 缺 src、1 缺 en 基准）显式登记于 `results/p10-sentence-diff-2026-12-23.md`。
- 已裁：083 §18 Q8–Q11 全部落定（Q8 版次推定、Q9 去重保留、Q10 原文证据尺度、Q11 评价范围），Q12–Q20 见 083 §18；本任务书不再挂待裁项。

## 14 K 组：085 全量审计加固承接（2026-12-25 移交，2026-12-27 用户裁定入册）

- 来源：`specs/085-full-audit-quality-hardening/spec.md`（2026-12-25 用户指令“把085任务完全移交给073”，状态“已移交 073”）。移交前已完成：CI 拆 fmt 独立 job、golden 回放入 CI、golden `retired` 机制与 4 例显式退役、测试密封化（`results/085-handover-2026-12-25.md`）。本组只承接移交时未动的三块；2026-12-27 复核发现这三块在 073 无任务单元，用户裁定立组并计入执行单元。
- 边界：不改 `html/`（ADR-0062）；`en/` 千文件级重转须另批（ADR-0120）；不改 `zh/` 译文正文；不重审主题仓 `zola-sep` 与壳仓内部实现，只核对本仓构建接口边界；规则改动走 ADR，不手改旧 ADR。

| 单元 | 来源 | 任务 | 验收 | 证据 |
| ---- | ---- | ---- | ---- | ---- |
| K1 | 085 目标 2 | 全量审计 findings 清单：`sep-core` 全部源码与 CI 工作流、供应链配置、规则与机器事实源一致性 | 每条 finding 可回源到 `file:line`，逐条定性为 `CONFIRMED_DEFECT`／`ACCEPTED_RISK`／`FALSE_POSITIVE`／`FIXED`；无“只报数量不给出处”的条目 | `results/k1-findings.tsv`、`results/k1-report.md` |
| K2 | 085 目标 5 | 行覆盖升门：本地与 CI 均 ≥80%，再上调 `.github/workflows/rust.yml` 的 `--fail-under-lines`（现 70，2026-12-25 由 60 上调） | `cargo llvm-cov` 本地与 CI 实测均 ≥80%；按 `specs/080` §4 连续两次 CI 绿后升门；新增测试须有效断言、不密封即红 | `results/k2-coverage.md`、CI 运行号 |
| K3 | 085 目标 3、4 | 剩余缺陷修复：K1 确认的功能、安全与原生工程缺陷（含可触达 `panic`／`unwrap`、静默兜底、硬编码、路径穿越、SSRF、非原子写盘、资源无上限） | 每处行为修复附“修前红、修后绿”回归测试；K1 的 `CONFIRMED_DEFECT` 全部转 `FIXED`，或经用户裁定转 `ACCEPTED_RISK` | `results/k3-fixes.md`、回归测试清单 |

- **依赖**：K3 依赖 K1；K2 独立，可与 K1 并行；K2 的升门受 CI 连续两次绿约束。
- **回退**：新增测试与修复按单批提交回退；覆盖率门只升不降，升门后连续两次红按 `specs/080` §4 回退一级并登记。
- **完成记录（2026-12-27）**：K2 已完成并勾选——本地行覆盖 80.67%（71,202 行／未覆盖 13,760）、CI 80.48%（`08affbda` run `52114625350`、`e0feee24` run `52118648580`，两次连续绿），`--fail-under-lines` 由 70 上调为 80；证据 `results/k2-coverage.md`。
- **完成记录（2026-12-28）**：K1 已完成并勾选——全量审计 findings 219 条（high 19／medium 116／low 84；CONFIRMED_DEFECT 206／ACCEPTED_RISK 8／FALSE_POSITIVE 5），覆盖 `sep-core/src/**`、CI 工作流与供应链／规则配置，逐条 file:line；证据 `results/k1-findings.tsv`、`results/k1-report.md`。K3 已完成于 2026-12-28：三批修复 206／206 条（high 19 全清／medium 115／low 72；新增 291 个回归测试；`results/k3-fixes.md`、`results/k3-b2/`、`results/k3-b3/`）；C-18 按用户裁定“改义重建 D3/D7”，relations ① 改中文译名主形口径、265 组判例重建并落 TBX、D7 门禁同步（`results/d3-rebuild-2026-12-28.md`）；K 组 3／3，合计 124 单元／82 完成／42 剩余。

## 15 L 组：en 渲染残留清理（2026-12-30 用户指令交付；关联任务，不计入 124 单元）

- 来源：2026-12-30 用户指令“把所有 en 文本错误交付给 SEP CN 的 073 任务执行”。交付方为壳仓部署链修正：`757943e` 明确 zh 硬门、en 为不阻断报告并写明上游残留依据；此前 `7514869` 实测 en 目录 89 页残留（部署 run `52758869696` 失败）。
- 定义：修 SEP-CN `en/` 源文及其转换／补丁／勘误链，使部署产物 `public/en` 的 `sep-core check render-artifacts` 清零；不改 `html/`（ADR-0062），不改壳仓门禁口径。
- 基线（证据采集时）：壳仓 `7514869`、主题 `8e04ec7`、`docs`（SEP-CN）`1258da7a`；全量清单 `results/en-render-artifacts-handover-2026-12-30.md`（2,452 页中 89 页命中：`literal**` 72 页／216 处、`raw[^` 13 页／93 处、`md-link](` 5 页／30 处、`sentinel@@M` 0；`kant-transcendental-idealism` 同时命中两类）。
- 任务（L1）：逐页修复上述 89 页的渲染残留并重生成／校验关联合规；保留 0 信任与转换链约束（`en/` 行使 ADR-0045／0062／0120 等；批量写回另行遵守写前门与记录）。
- 验收：新部署的 `public/en` 上 `cargo run --locked -q -p sep-core -- check render-artifacts --dir public/en` 退出 0（`pages_with_artifacts = 0`）；证据落 `results/`；壳仓已把 en 设为硬门（`7763bee`），L1 清零前部署保持阻断，清零后部署恢复成功。
- 计数：L 组为关联任务，不计入 073 的 124 单元（同 J 组口径）；状态词按 §0.1。

## 16 M 组：方法论 v3.0.0 补遗后续（2026-12-31 用户指令全部移交 073）

- 来源：2026-12-31 多义发现器复核（ADR-0152；裁定表 `results/az/c/p13-adjudication-2026-12-31.tsv`）与 `state/p13-classification.tsv`（`pending=0`；`variant=14`／`title-punctuation=10`／`polysemy=4`／`collision=6`）。
- 边界：只改术语／译名与书名标点；不机械批量替换（ADR-0048）；写 TBX 走 `sep termbase set|rename|merge` 并重渲染两表；不手改 `zh/` 译文正文；规则与 ADR 只追加。
- 单元：
  - **M1 `variant` 14 条统一主形**：按 ADR-0048 差异五分类与回源证据逐条裁定，更新 TBX 与 D1／判例表；验收：14 条 0 未裁，`sep termbase check --kind terms --idempotent`、`render --kind terms --check`、`check-md --kind terms` 全绿。
  - **M2 `title-punctuation` 10 条**：书名分列 `；` 按中文书名体例改为 `、`／`：`／`，`，更新 TBX `target` 及相关登记；验收：10 条 0 残留，重渲染与 `check-md` 绿。
  - **M3 `polysemy` 4 条**（`Constitution`／`development`／`disability`／`empirical`）：按语境分流登记（TBX／D1／判例表），每条附语境证与结论；验收：4 条均有结论，`sep termbase check` 与相关门禁绿。
- 证据：`results/az/c/p13-adjudication-2026-12-31.tsv`、`state/p13-classification.tsv`、`results/az/c/date-correction-b8-2026-12-31.md`。
- 计数：M 组为关联任务，不计入 073 的 124 单元（同 J／L 组口径）；状态词按 §0.1。
