# 073 任务清单（勾选摘要，rev 112）

> 本文件只存勾选与计数，不复制任务正文；任务定义、验收与证据以 `ren-wu-shu-073.md` 为准；I 组执行面见 `i-az-sweep.md`；补遗分析见 `specs/076-073-supplement/`。
> 状态词：待执行／部分／待裁／留项／完成。
> **rev 注记已迁出**：rev 2–rev 103 的全部历史注记见 `rev-log.md` 末节「自 tasks.md 迁入的 rev 注记」（2026-12-29 迁入；迁出原因是本文件曾仅余 38 字节即触及 100 KB 单文件上限）。rev 104–108 见 `rev-log.md` 头部。
> **rev 108（2026-12-29 复核补遗）**：全量复核 12 项通过、9 项缺口登记（`results/073-review-2026-12-29.md`）；已执行补遗：`execution-log/2026-12-29.md` 补登 14 提交、`i-az-sweep.md` §12 扩至 b6、`checkpoint.json` 计数口径定义并重算（registered_total 791→**809**、concept_rows 791→**1974**）、`HEADER_WORDS` 静默丢行缺陷修复（整行表头判据＋回归测试，`registry_rows` 应回 11210）、`spec.md` 口径页指针化、083 日文重复行去重（未完成 **190**）＋早批 66 条补列、b3 writeplan 补齐并与 write-apply 逐条对账（322/322 零差错）、BRIEF 跨片降级规则与校验器白名单、b6 报告 concepts 列注记。**计数不变 124／82／42。**

> **rev 109（2026-12-29 I-c b7 首轮）**：b7 七片 1,400 行由主代理直裁（子代理链路本日三次失效：两次宿主 OOM、一次 8.6 分钟零产出）；registered 185，写库后撞形复核发现**系统性裁定缺陷**——把既有键的单复数形与同义异译各自登记，致撞形组 285→342。三轮并键 77 条（TBX 11,395→**11,318**，净增 108），判例表 285→342 并同步 `D3_EXPECTED`，`d7_closure` 六测绿；概念层滚动补写 156＋8 条至 `missing=0`；`sep check --all` **30／30**。计数不变 124／82／42（I-c 仍 1 个未勾单元）。教训：写库前须做**译法同形检查**（不只查键名相同）。证据 `results/az/c/i-c-b7-report-2026-12-29.md`、`results/073-review-2026-12-29.md` §14。

> **rev 110（2026-12-30 用户指令交付 L 组）**：壳仓修正 en 扫描策略（zh 硬门／en 报告不阻断，`757943e`）后，全部 en 文本错误交付 073 执行，立 L 组 L1（关联任务，不计入 124 单元；计数仍 124／82／42）；全量清单与验收 `results/en-render-artifacts-handover-2026-12-30.md`，任务定义任务书 §15。

> **rev 111（2026-12-31 子代理治理修订，ADR-0153）**：用户批准全部修订建议并解除子代理个数限制；规则单源化为 `rules/06-governance.md` §子代理禁用，新增切片契约 `rules/05/subagent-slice-contract.md`、门禁 `sep check subagent-policy` 与工具 `sep slice verify-az|verify-xref|snapshot|audit`；两处常设例外仍有效至 073 关闭，草稿只写 `state/`。计数不变 124／82／42。

> **rev 112（2026-12-31 方法论补遗后续移交）**：用户指令“后续任务全部移交 073 任务书”；立 M 组（关联任务，不计入 124 单元）：M1 `variant` 14 条统一主形、M2 `title-punctuation` 10 条书名标点、M3 `polysemy` 4 条语境分流；定义见任务书 §16，裁定表 `results/az/c/p13-adjudication-2026-12-31.tsv`。计数 124／82／42 不变。

## 首个待办：壳站 CI 全绿（2026-12-08）

- [x] **A0b 壳站 CI 全绿**：`quality` 与“站点部署”两条红工作流根因定位并修复——① builder 单测非 hermetic（`../docs` 依赖调用方 cwd，CI 不检出 docs 即红）；② 17 处 en 锚点不存在（上游 HTML 标题自带短 id／旧式 `<a name>`，`en/` 镜像按标题文字重算 slug 致断）。修法：**只在壳仓 builder 转换层继承上游标题 id**，`en/` 与 `html/` 零改动，`yuanwen.py` 未改；余 1 处上游自身死锚（`recursive-functions#1.6`，目标二义）走站点层显式豁免＋勘误表 §二十五 登记。验证：builder 27＋6 测试绿（移走 docs 软链亦绿）、`bun run build` 成功、`bun run check` 三关全过、`test:quality` 9/9、`linkcheck broken=0 ignored=1`（修前 17）。证据 `results/shell-ci-anchor-fix.md`；**2026-12-19 复核**：修复验证通过，壳仓 deploy run `50439295205`（commit `f428721`，success；zh 硬门 G29 与 linkcheck broken=0）与 quality run `50439295170` success
- [x] **A0c 部署触发链改造**：实测确认两个缺口——① 主题仓／内容仓 push **不触发**壳仓（壳仓只监听自身 push/schedule）；② 高频 cron 被实质降频（`7,37` 的 59 次运行中位间隔 8.37 小时，达成率约 6%；对照组 3 次/天的低频 cron 达成率也仅 61%，即降频为账号级普遍现象）。用户裁定“只靠定时轮询、不引跨仓 token”。改造：`cron: "17 0,6,12,18 * * *"` 低频开窗 ＋ `tools/poll-upstream.sh` 窗口内每 5 分钟 `ls-remote` 轮询（320 分钟窗口，受 6 小时作业上限约束），有变立即更新子模块并构建；`sync` 放独立并发组 `poll-upstream`（否则长跑会把 push 构建堵在 `pages` 组外最长 5 小时）；子模块更新后按用户要求留在 `main`（`merge-base --is-ancestor` 判真领先，避免误报）。验证：push 档两条 CI 连跑两次全绿、手动同步档两次全绿、本地窗口实测抓到双指针变化、探针已清理。证据 `results/trigger-chain-test.md`

## A 必要前提与 I 组交付门（43；A0.0／A0.0b 单列）

- [x] A0.0 存量 Python 替换差异复核（**完成首轮**：`tools/*.py` 195→175，20 件 `git rm`；缓删 `check_summary.py`（Rust 缺 `--sync-headers`）；Rust 跟随修正转换器 12-10/12-11 三项＋format-closure 12-11＋catalog-network G2；发现 4 件真实缺口 `logic/punct/register audit`＋`check_terms`；全库 format-closure 2,424 件 0/0、catalog-network G1–G5 全绿、pair-index 四部深等、term_relations 逐字节相等；golden 6 例重录；证据 `results/a0-0-report.md`、`a0-0-python-rust-diff.tsv`）
- [x] A0.0b 台账与死引用刷新（**完成（2026-12-15）**：tool-inventory 195→131 逐件对账（66 条已删标日期／提交、2 条台账外入账，盘上＝ported 48／partial 4／missing 4／retire 13＋golden 2＋tests 60）；a0-0-report 标历史快照；死引用 35 条／18 文件入 `results/a0-0b-deadrefs.tsv`（34 待 A3.5、1 历史注记）；`rules/05/tools.md` 计数同步）；**2026-12-19 复核**：历史路径补全至 **205** 条（0 在盘／205 已删；`results/a0-0b-report.md`）
- [x] A0 I 组开工门（7 条全绿＋用户签“可开工”并批准写库；证据 `results/handoff-gate-074.md`）
- [x] A1.1 T001 路径与表头修复（Rust 主＋Python oracle；3 回归；证据 `results/a1-1-1-2-report.md`）
- [x] A1.2 T002 `--all` 模式（1,889 件；分节 TSV；`results/a1-relations-all.tsv`）
- [x] A1.3 T003 依据档位复算（9,244 行；对账 1,446；`results/a1-3-4-report.md`）
- [x] A1.4 T004 审定采信率复算（1,622 行；三态；比 18.6%；`results/a1-adoption-2026-12-04.tsv`）
- [x] A1.5 T005 锚点重建（3,593 反查＋1,828 剥壳；`results/anchor-map.tsv`／`anchor-none.tsv`；`a1-5-6-report.md`）
- [x] A1.6 T006 域聚类（36 个二级分区；`results/domain-draft.tsv`；`a1-5-6-report.md`）
- [x] A1.7 T007 强制门实战（10 条＋1 反例退出 1；`results/a1-7-gate-live.md`）
- [x] A1.8 T008 波次台账骨架（27 个 TSV；完成时 1,873 行→2026-12-09 上游重钉 1,875 行（`de9616392`）→2026-12-27 再次重钉 1,877 行（`pseudo-scotus`、`ibn-arabi-school` 两件 intake；`results/az/p0-preflight-2026-12-27.md`）；`results/a1-8-wave-ledger.md`）
- [x] A1.9 T010a `term-anchor` 门接线（阈值 2.0%；`results/a1-9-report.md`）
- [x] A1.10 `subjectField` 受控表（36 个二级分区；`tools/data/subject-fields.json`；`results/a1-10-subject-fields.md`）
- [x] A2.1 T039 共享库四 partial（四库转 ported；仅测试 API 清单；`results/a2-1-report.md`）
- [x] A2.2 T031 fetch／fetch_all 残项＋apply-add＋drift `--assembly`（parity 已完成：dry-run／resume 与 drift 全等、apply-add 演练 6/6；**rev 7 重开**：对件删除待 A0.0 复核＋消费者核查；`results/a2-2-report.md`）
- [x] A2.3 T032 entries.json 更新（parity 已完成：全库 1873＋545 全等、--write 免抖动字节相同；**rev 7 重开**：对件删除待 A0.0 复核＋消费者核查；`results/a2-3-report.md`）
- [x] A2.4 T033 辅助链 parity 汇总（parity 已完成：9 ported＋2 retire、三门绿；**rev 7 重开**：对件删除待 A0.0 复核＋消费者核查；`results/a2-4-report.md`）
- [x] A2.5 T034 task_ops 残项（spec flags／三级匹配／--docs 定点／错误码 1-2-3；e2e 7/7；`results/a2-5-report.md`）
- [x] A2.2b 1.1 lint 门：**写 `en/` 命令面＝`apply-add`**（经 `entry_slug` 产主件＋补充件）；重建后跑只读 markdownlint＋Related Entries 本地链接检查（ADR-0121/0122）——**完成（2026-12-13）**：首增量（2026-12-12）共享 `en_lint` 模块与 `sep check en-lint` 落地、`entry_slug` 内存复检；修 `apply-add` 归一开关与有序列表编号缺陷（归一全库主件全等 917→1195）；补遗（2026-12-12）MD060、跨页／notes 锚点解析、已知缺失基线（`results/a2-lint-supplement-report.md`）；**收口（2026-12-13）**：`apply-add` 挂 `en_gate`（现盘主件＋补充件复检），默认只报告、`--en-lint-gate` 红退 1；e2e 12/12（`bin/a2_2b_e2e.py`）；**口径修正**：`rebuild_catalog` 只写 baseline 两账、summary 其余子命令不写 `en/`（Python 原版文件头即注“不写回 en/_catalog/”），均不属门面；余 113 处 HTML 纯度待 ADR（与 A2.3b 同留项）、`rules/pipeline.json` markdownlint 登记待 ADR
- [x] A2.3c HTML 纯度 113 处修复（用户 2026-12-13 裁定：弃行内代码，改**反斜杠转义**）——**完成（2026-12-13）**：上游 `&lt;…&gt;` 实体解码后成 CommonMark 标签形态，Zola／pandoc 实测渲染**丢字**；转换器文本层 `unescape` 后对非白名单标签形态两端加 `\`（`\<…\>`），判据与 `en_lint::literal_tag_spans` 同源（转换器所修即判据所判）；Rust＋Python 双改；45 件重生成（写前前置门：归一后仅本次规则＋既有修正）；**html-purity 113→0、真实 markdownlint 全库 0、en_lint 全库 0**；重生成暴露两处回归均在转换器层修复（MD029 列表全 `1.`、MD051 notes 链接转脚注引用）；判据分叉修复三类（MD060 尾管道不计、`\` 计宽、MD049 掩码）；reassemble parity 判据收窄（oracle 不重录）；`cargo test` 499 passed；证据 `results/a2-3c-report.md`、`bin/a2_3c_precheck.py`、`bin/a2_3c_regen.py`；**2026-12-19 复核**：全 en 单反斜杠转义 `\<` 197／`\>` 197 覆盖 47 件（旧 189／43 为 12-13 快照），notes 相对残留 0；见 `results/a2-3c-report.md`
- [x] A2.3e 英文页源文定界符补遗（用户 2026-12-23 指令；**不计入 119 计数**）——**完成（2026-12-23）**：主题侧报告 5 个英文页 `[^key]` 落 `$…$`／`$$…$$` 或 `$ …$` 前导空格致 `wrap_math` 配对错位；根因在 Rust 转换器：`link_citations` 无数学跨度感知（引用组横跨／落入公式时把标记写进公式内），行内 `$…$` 发射保留上游数学体首尾空白。修 `yuanwen::citations::link_citations`（数学跨度扫描；组止于数学内移到跨度后、整组在数学内跳过）、`inline::restore_math_value`（行内边界裁白，保留 TeX 控制空格 `\ `；`table`／`restore_cross_block_math` 同口径），补回归测试（citations 3＋inline 1＋table 1）；全库重生成 en 镜像与 `baseline/entries.json`（`html/`、`zh/` 零改动）；证据 `results/a2-3e-report.md`
- [x] A2.3b 1.2 lint 门：转换器输出过共同规则面＋最小转义／HTML 纯度＋Related Entries 本地链接（ADR-0121/0122）——**主体完成（2026-12-13）**：`sep check en-lint`（MD004／MD022／MD049／MD060／HTML 纯度／本地链接／锚点）；判据与真实 markdownlint 对拍一致（MD060 94/94）；en 全库 markdownlint **0 issue**；MD060 255→0、MD049 53→0、锚点缺失 5→0、缺失链接 30 全在基线；新增 `sep convert normalize` 与 6 例 golden（en_lint_clean／md004／md022／md049／md060／links）；**HTML 纯度 113 处留项**：须先立 ADR 定表示层口径（回转义破坏 I2/I3）；证据 `results/a2-lint-supplement-report.md`
- [x] A2.5b 1.3 lint 门：`compare`／`detect-updates`／`reopen` 触发 `en/` 变更后跑只读 markdownlint＋本地链接检查，缺失目标入报告（ADR-0121/0122）——**完成（2026-12-12）**：三命令接共享 `en_lint`（compare 取变更 slug、detect-updates 取队列、reopen 仅 `--upstream-sync`）；默认只报告，`--en-lint-gate` 硬红（compare 3／detect-updates 1／reopen 3）；已知缺失基线只对新增判红；e2e 9/9；证据 `results/a2-5b-report.md`、`bin/a2_5b_e2e.py`

> **notes 归属（2026-12-09 用户裁定：按 en 做，详见 `spec.md` §6.1）**：1.1 只登记 `files[].kind = "notes"` 资产，不建独立任务／`SUMMARY`／`mu-lu-s` 行；1.2 并入主词条 `## Notes（原文脚注）`（中文 `## 脚注`），不产独立 notes 文件；1.3 notes 变更随主词条重译，不新建 notes 任务；补充材料仍为点号独立页并随主任务 `scope_files` 交割。判据：`en/`／`zh/` 无独立 notes 文件。

- [x] A2.6 T035 check_all 26 门编排（`--all` 与 `--list-gates` 逐键相等；26/26 绿；`results/a2-6-report.md`）
- [x] A2.7 T036 term_harvest 五路引擎＋缓存（I 组硬条件；全库 parity 2,420/2,420；`results/a2-7-report.md`）
- [x] A2.8 T037 术语在线四件（**经 ADR-0126 冻结退役**：四件＋依赖已删，2026-12-17；非迁移完成）
- [x] A2.9 T038 mandatory_backfill 迁 `sep task backfill`（幂等＋indent=1 单测；retire 清单归 A3.2；`results/a2-9-report.md`）
- [x] A3.0 T068 伞任务：Tier A＋B Python 计数 0＋tools.md 同步（**完成 2026-12-18**：`tools/*.py` 0、台账 total=0／已删 197、`rules/05/tools.md` 同步；证据 `results/a3-0-report.md`）
- [x] A3.1 T040 测试与 golden 迁 Rust（**补遗口径**：实测 60 件测试＝58 `test_*`＋2 辅助，任务书“77”为旧口径；测试分三批见 A3.1b，golden 53 案例中 31 件 python-oracle 换轨见 A3.1c；迁一件、验一件、删一件；A0.0 同规）——**收口 2026-12-18**：`cargo test --locked` 1179 passed／0 failed、`golden --all` 53/53、golden meta python 命令 0、`tools/tests` 无 `.py`；证据 `results/a3-1-close-report.md`（原 `a3-1-report.md` 保留为首批快照）
- [x] A3.2 T041 残项收口与终验：13 retire（含 `tools/__init__.py`）＋6 Tier C＋uv 链路；85 ported／9 partial／81 测试已随对件删除，不重复；终验 `git ls-files 'tools/*.py'` 为空——**完成 2026-12-18**：`pyproject.toml`／`uv.lock`／`.venv`／`uv-shadow.yml` 均退役，13 retire＋6 Tier C 全删、0 未删净；证据 `results/a3-2-report.md`
- [x] A3.3 T042 `git ls-files 'tools/*.py'` 为空＋CI 绿——**完成 2026-12-18**：27 门全 `state/sep`、`sep check --all` 27/27、`golden --all` 53/53；证据 `results/a3-3-report.md`
- [x] A3.4 T055／T069 unittest 门移除＋CI 去 Python＋红项演练（**补遗验收**：CodeQL 去 `python` 语言、`sonar.yml` 去 3 个 python 规则键、`checks.yml` 去 setup-python；`create-pdf.yml` 豁免单独登记）——**完成 2026-12-18**：`checks.yml` 无 setup-python／unittest，`codeql.yml` 无 python，`sonar.yml` 4 条 python 键清零，`create-pdf.yml` 豁免；红→绿见 `results/a3-4-report.md`、`results/a3-8-redgreen.md`；证据 `results/a3-4-report.md`
- [x] A3.5 文档与契约命令清零（**补遗**：`rules/**`、`AGENTS.md`、`tasks/README.md`、`tools/README.md`、`tools/golden/README.md`、`specs/001` contracts 等 `python tools/…` 换 `sep` 等价；ADR 与历史 results 豁免；验收白名单外 `rg 'python tools/'` 0）
- [x] A3.6 specs 活跃证据脚本退役（**补遗**：14 件逐件迁 `sep` 子命令／Rust 测试／结果快照；035 `entry_pdf` 随 PDF 豁免；验收活跃引用 0 或逐条豁免）——**完成 2026-12-18**：4 `migrate-sep`（en-patches --refresh／toc-titles／phase12／audit citations）＋2 `rust-test`（term_collision_notes／d7_closure）＋7 快照＋1 PDF 豁免；manifest history 462／active 0／exempt 1；证据 `results/a3-6-close-report.md`、`a3-6-final-disposition.tsv`
- [x] A3.7 历史 specs .py 冻结登记（**补遗**：约 446 件一次性脚本建 `results/py-history-manifest.tsv`，不迁 Rust、不进删除面；与 `git ls-files` 对账 0 漏登）
- [x] A3.8 零 Python 防复发门（**补遗**：`sep check python-zero`；`tools/*.py`=0、`specs/**/*.py` ⊆ 冻结清单、活跃文档引用 0；新增即红）——**完成 2026-12-18**：门入 `--list-gates` 27 门／`--all`，5 单测＋红→绿演练，真库绿；证据 `results/a3-8-report.md`、`a3-8-redgreen.md`
- [x] A4.1 T064 `cli/*` 域拆分（lib.rs 减负；语义不变）
- [x] A4.2 T065 release 首跑（SPDX 3.0.1＋attestation＋SHA256SUMS）
- [ ] A4.3 T066 连续 4 周净构复验（4 份记录）——**进行中（1／4，2026-12-27）**：第 1 份 `results/netbuild-2026-12-27.md`（空 target 冷构建 32m29s、两次净构 SHA 一致、测试 1,309 passed、clippy／doc／deny 0、30 门复核 3 次全绿、CI 缓存 hit）；第 2–4 周待 2027-01；未满 4 周不勾选
- [x] A4.4 T067 `sep clean` mtime 保留期筛选（age／retention／eligible；--go 幂等；保护件 0 误删；`results/a4-4-report.md`）
- [x] A5.1 T063 账外 77 件补登（77／77 已在 `files[]`、sha 一致；闭包 72／上游残留 5；0 未判；2026-12-18 复核恢复 TSV 定性列并加防回归测试；`results/a5-1-report.md`）
- [x] A5.2 T064 catalog `bundle` 正本＋`baseline/bundles.json` 投影（≥3 试金石；G1–G5；2026-12-18 复核重建：1,876／1,876 项含 bundle、`catalog bundle --check` changed=[]；`results/a5-2-report.md`）
- [x] A5.3 T065 包内全量发现（axiom-choice／logic-preference 试金石；`results/a5-3-report.md`）
- [x] A5.4 T066 点号文件保真扩面（I2／I3；1 反例；`results/a5-4-report.md`）
- [x] A5.5 T067 compare `supplement-changed`（3 用例＋shared 反例；`--bundle` 按 files[].kind=supplement sha 判定；`results/supplement-compare-cases.md`）
- [x] A5.6 T068 任务账 `zh_docs`／`scope_files`（兼容层＋1,873 回填＋幂等；2026-12-18 Rust `sep task backfill-fields --go --drop-legacy` 覆盖 1,876 件、`zh_doc` 0 残留、scope_files 全量；`results/a5-6-report.md`）
- [x] A5.7 T069 抽取扩源＋`from_supplement`＋任意 `<slug>.<base>`（I 组硬条件；`results/a5-7-report.md`）

## B 069 TBX 收口（5）

- [x] B1 T022 WP-03 残项（T028；render 字节／幂等／check-md；2026-12-05 删 Python 版，证据 `results/b1-baseline-2026-12-05.md`）
- [x] B2 T023 WP-04（069 T031–T037，7 项；写入器清零／站点验证；证据 `069 results/m4/wp04.md`）——**2026-12-19 补证**：T035 由壳仓站点部署 run `50439295205`（2026-12-19T03:44:24Z，commit `f428721`，success；zh 硬门 G29 与 linkcheck broken=0）补证（另 quality run `50439295170` success；local 实跑已验；见 `results/b-group-audit-2026-12-19.md`）
- [x] B3 T024 WP-05（069 T041–T050，10 项；三次 parity／回退演练／CI termbase 作业；证据 `069 results/m7/wp05.md`、ADR-0117）——**完成（2026-12-19 B3 收口）**：T041–T047、T049 前轮完成；本轮关闭 T048 Rust 本地 optional parity（`sep check termbase-parity`：现行实跑 `status=ok`、6 项全绿，不入 `--list-gates`／CI 矩阵，缺 TBX 显式 skipped；单测通过）、T050 真实 CI 红→绿演练（红 run `50494477067`：`termbase` 作业 `error[E_MD]` exit 1；revert 绿 run `50495969643` 全 job success，checks `50495969690` success）、T091 现行 TBX lxml 6.2.1 复跑（terms 10,030／persons 4,935；两正例 true，3 反例 false 且 Rust exit 1，`consistent_all=true`）；见 `results/b-group-audit-2026-12-19.md` §7。
- [x] B4 T025 WP-07（069 T081–T105，25 项；标准／追溯／并发／零 unsafe／Merkle）——**23 完成／2 不适用（T086／T105 条件任务）**；T098 已裁分支合并（ADR-0119）；T091 V22 已对账（lxml 2 正 3 反全一致）；见 `069 results/m8/b4-report.md`、`t090-t103-report.md`、`t091-rng-report.md`；**2026-12-19 补**：ADR-0129、标准 baseline v2（A19／E0）、b4 证据校正（T091 历史快照注记；见 `results/b-group-audit-2026-12-19.md`）
- [x] B5 T026 069 收口（T051–T053，3 项）——**3 项已执行**（`069 results/m9/wp06.md`）；2026-12-10 复核关闭：`check stages` 红项 0（原记 ST5 红已消），`sep check --all` 27 门 26 绿，唯一红 `unittest` 归 golden 陈旧（A3.1／Z1 前置），非 B5 遗留；证据 `results/b5-close-2026-12-10.md`；**2026-12-19 现行口径**：`sep check --all` 28/28 门（`sep check --list-gates` 28 项；`results/b-group-audit-2026-12-19.md`）

## C 064 残项（3）

- [x] C1 T016 G29 渲染残留扫描接线（不恢复已删工作流；壳仓 `deploy.yml` build job＋本地红／绿实跑；`results/c1-render-artifacts.md`）——**2026-12-19 复核**：G29 根级页面扫描修复（`--exclude en --exclude zh` 覆盖根级 `index.html`／`404.html` 与字母目录），壳仓 deploy run `50439295205`（commit `f428721`）zh 硬门 0 残留、linkcheck broken=0；见 `results/c-group-audit-2026-12-19.md`
- [x] C2 T017 G31 机检误报词表（四器共用；`tools/data/inspection-false-positives.json` v1；`results/c2-false-positives.md`）——**2026-12-19 复核**：现行词表 v3（6 条）／证据 JSON `results/c2-false-positives-v3-2026-12-19.json`（suppressed logic 78／register 19／measure 1／punct 4）／`false_positive_list.errors` 非空判红（`E_FALSE_POSITIVES`）／四例 golden 同步 v3；见 `results/c2-false-positives.md` §7、`results/c-group-audit-2026-12-19.md`
- [x] C3 T018 G32 术语生命周期（未用撤回／并键＋审计日志；`results/c3-flow-lifecycle.md`）——**2026-12-19 复核**：并键语义（`from` 键＋`from.alias` 去重保序、输出 `skipped_aliases`）＋审计 fail-closed（`E_AUDIT`、`tbx_written`）＋4 新回归测试；见 `results/c3-flow-lifecycle.md` §7、`results/c-group-audit-2026-12-19.md`

## D 关系处置（7）

- [x] D1 T040 多义行定性（真实登记 50 条；旧记 52 含 2 行代码围栏示例；50 并键／0 分行／0 删行；`results/pool-d1.tsv`、`d1-report.md`）——**2026-12-20 Z4 复算**：`radical evil` 原文列置 `—` 后现行 **49** 行（49 并键），`relations --all` 多义 49 一致
- [x] D2 T041 分行键格式统一（半角 `键(限定语)`＋`formerId`；4 个全角键归一；`results/d2-format.md`）
- [x] D3 T042 27 组真撞形逐组规范句（豁免 8／处置 17／残余并键 2；`results/d3-cases.md`、`d3-report.md`）
- [x] D4 T043 表头污染修复＋① 项 28→27（并修 `term` 键误杀；2026-12-06 再修代码围栏示例计入；`results/d4-header-fix.md`）
- [x] D5 T044 译法变体层撞形检测（251 形 0 未判，3 改定候选；`results/d5-report.md`）——**完成（2026-12-20 Z4 复算）**：解析器跳过“删亦作”历史注记，13 个误报形退出；现行 **289** 形 0 未判（豁免 166／处置 106／既有组 12／改定候选 1／误报 4；`专家知识` 回源 R→C），历史 251 保留于报告与 git 历史；证据 `results/d5-report.md` §6、`results/d-residuals-2026-12-20.md`、`results/d-group-audit-2026-12-19.md` §3
- [x] D6 T045 别名补齐判定（真实归并行 510 中 336 行判不补／补 0；旧记 511 含 1 行示例；`results/d6-report.md`）——**2026-12-19 复核**：补两原文列 `vijñaptimātra`／`aspect`（撤回“查无”结论；`radical evil` 按体例置 `—`）；**2026-12-20 Z4 复算**：两条补正后现行判定对象 **334** 行（334 不补）；4 条非英语“查无”仍无权威显式配对，按 ADR-0087 留 `—` 终态；见 `results/d6-report.md`、`results/d-group-audit-2026-12-19.md`
- [x] D7 T046 W3 收口（双向核对＋`w3-summary.md`；`bin/d7_check.py`；2026-12-06 第二轮复核 `results/d-group-review-2.md`）——**完成（2026-12-20 Z4 复算）**：D1 49／D5 289／D6 334 现行三清单 0 未判；D3 27 判例与现行① 25 组双向核对通过；`d7_closure` 常数同步通过；证据 `results/w3-summary.md`、`results/d-group-audit-2026-12-19.md` §3

## E 候选池分层（5）

- [x] E1 T051 L1 术语主战场 15,721——**完成（2026-12-21 E5 写池后收口）**：入队 14,054；`pool-l1-final.tsv` 4,637 条（A_direct 1,784／C_deferred 2,516／I_person 100／W_work 111／R_registered 126；B_check=0、term_shape 余 0）；`pool-l1-batch20.tsv`（100）／`batch21.tsv`（392）／`batch22.tsv`–`batch37.tsv`（各 100）／`batch38.tsv`（31）；`sep-core/tests/e1_l1.rs` 通过；证据 `results/e1-bcheck-report.md`、`results/e1-term-shape-report.md`、`e-group-report.md`
- [x] E2 T053 L3 书名／刊名 20,140——**完成（2026-12-28）**：产出 `pool-l3.tsv` 20,140 行；b1–b14 对原 in_catalog 1,165 条逐条回源裁定并落库——new 187（新写 TBX）／existing 147（归并既有或同批新建条目）／deferred 831（留池并记理由）；`pool-l3.tsv` 终态 in_catalog 0／deferred 19,757／registered 383；TBX 10,030→10,217（概念层 +188 行）；`term-pool.json` new 55,934（L3 18,975／queued 2,768）；`sep-core/tests/e2_l3.rs`、`e5_pool.rs` 通过；逐批记录 `results/e2-adjudication.tsv`、`results/e2-l3-write-report.md`、`tasks/manifests/2026-12-28-e2-b1.json`–`b14.json`；证据 `results/e2-l3-report.md`。
- [x] E3 T054 L4 引文 7,619（转 Q，不裁为术语）——**完成（2026-12-20）**：`results/pool-l4.tsv` 7,619 行 0 未分（转 Q 22／留池 7,597；判据 pure_fragment 7,227／verb_review 376／sentence_like 16）；`results/pool-l4-q.tsv` 与 `pool-l4-manual.tsv` 22 行一致；`sep-core/tests/e3_l4.rs` 通过；证据 `results/e3-l4-report.md`
- [x] E4 T055 L5 原文 5,294（补列／新登记／留池）——**完成（2026-12-28）**：`pool-l5.tsv` 5,294 行；2,748 条 new_candidate 经 12 个只读切片子代理初判、主代理归一／去重与写库：new 376（新写 TBX）／existing 340（归并既有或同批新建）／person 516（交 I 组）／work 398（交 E2）／pool 234／reject 884（非术语留池）；`pool-l5.tsv` 终态 registered 900／person_like 744／work_like 562／pool 3,088／new_candidate 0；TBX 10,217→10,593（概念层 +376 行）；`term-pool.json` new 53,166（L5 2,526／queued 0）；`sep-core/tests/e4_l5.rs`、`e5_pool.rs` 通过；逐批记录 `tasks/manifests/2026-12-28-e4-1.json`–`e4-12.json`；证据 `results/e4-l5-report.md`、`results/e4-l5-write-report.md`
- [x] E5 W5 收口（57,099 分层闭合；`w5-summary.md`；I33 回传后复算）——**完成（2026-12-21 写池）**：57,099 闭合（L1 15,721／L2 8,325／L3 20,140／L4 7,619／L5 5,294）；`--write` 落盘 layer／triage（deferred 42,070／done 1,784／person_line 8,663／queued 3,933／registered 349／work_line 278／q_layer 22），写后池 SHA `bbed9841ec62bfc185ff409a29acb06f85ffb7d45163e355d0408d8ee332febc`；I33 L2 8,325 已核；`sep-core/tests/e5_pool.rs` 通过；证据 `results/w5-summary.md`

## F 非英文引文（3）

- [x] F1 T056 Q 层台账 314（DC-2=C：`baseline/citations/` 正本＋060 镜像；B0 定性 Q 75＋B1 english 全补、editorial 23 待核；`results/f1-report.md`）——**完成（2026-12-20 B3 收口）**：正本 316＝314 历史＋2 waived 新；Q 层 75 全 pass；24 条原 editorial 逐条核、原待核项清零（22 保留本库转译并按 C-4 保留 `to_verify` 标记、2 改 published、2 译文修订）；镜像 `ledger_sha=7084a5ce2efa32f5`，`sep audit citations check` 绿；证据 `results/f1-report.md` §7–8、`results/f-group-audit-2026-12-19.md` §7
- [x] F2 T057 Q-T 层 ≤200（DC-1=A：ADR-0118／profile v2／`quotations.tbx` 入册 1；`results/f2-report.md`）——**2026-12-19 复核**：文档数据勘误（候选表 48 行＝36 `q_layer`＋12 `pool:italic`；入册 1 条、留候 2 条；ADR-0118 追加勘误注记）；见 `results/f-group-audit-2026-12-19.md`
- [x] F3 T058 交叠检查＋`citation-overlap` 门（第 27 门；绿 0／红 1；`results/f3-report.md`）——**2026-12-19 复核**：`hash` 改取 F1 canonical＋新增 `norm_hash`；历史报告加 2026-12-06 快照横幅；`tbx_entries=14966`／`q_layer=75`／`hits=0`；见 `results/f-group-audit-2026-12-19.md`

## G 补充材料重评（2）

- [x] G1 T070 11 件既有译件重评（4 件处置＋7 件“无 supplement”；`results/supplement-recheck.md`）
- [ ] G2 T071 W8 全量回归与收口（等 I 回传）

## H P11 别名行清理（原 075，4）

> H0 已完成：484 条分诊、五类闭合、L257 修复；证据 `results/p11-*`、`bin/p11_triage.py`。H0 不计入本组待执行数。

- [ ] H1 B1 P11 判据改判＋ADR（ADR-0116 accepted；P11a／P11b 硬门 0；旧影子 373＝H0 原口径 484 修正解析缺陷后；影子观察期进行中，转 Z7）——**部分完成（2026-12-19 复核整改）**：硬门 P11a／P11b＝0、legacy 373；影子观察期至 2027-01-04，从严 2027-01-15，未到期（见 `results/h1-status-2026-12-19.md`）
- [x] H2 B2 E 类 20 条逐条核（20 条全 retain：A7／B12／E1；`results/h2-p11-e-class.tsv`）——**2026-12-19 复核**：`toc_titles.rs` P11a／P11b 独立计数器修复样本上限截断（新增 12 条命中单测）；20 条按四字段与现行 `SUMMARY.md` 全匹配、仅行号漂移；见 `results/h-group-audit-2026-12-19.md`
- [x] H3 B3 D 类 122 条对照上游（122 条全 retain：A55／B65／D2；0 条补全；`results/h3-p11-d-class.tsv`）——**2026-12-19 复核**：`toc-titles` 纳入 28 门矩阵（`jobs()`／`gates()`＋测试）；122 条按四字段全匹配、仅行号漂移；见 `results/h-group-audit-2026-12-19.md`
- [x] H4 P11 收口（`triage --check` 484 五类和 484；`check_summary` 硬 0；075 无残留；索引更新）——**2026-12-19 复核**：H2 20 条／H3 122 条四字段全匹配（仅行号漂移）、历史 TSV 保留；输入钉方案（SUMMARY／entries／p11-variants／快照 sha256）与 H4 验收口径见 `results/h-group-audit-2026-12-19.md` §5

## I AZ 遍历（原 074，35）

> 执行面见 `i-az-sweep.md`；每波六步＋四跑；写库单线程。
> 执行模式（2026-12-27 用户裁定，ADR-0136）：只读裁定切片常设并行授权，子代理只出裁定草稿；主代理逐条核对后单线程写库；073 关闭即失效。详见 `i-az-sweep.md` §10.2。
> 前置硬门：A0；A0 的硬条件＝A1.1–A1.10＋A2.7＋A5.2–A5.4＋A5.7。A5.7 依赖 A5.2→A5.3 与 A5.2→A5.4。A5.1／A5.5／A5.6／A3 不是 I 组硬前置。

- [x] I0 前置核验（A0 七条＋重钉基准＋样本试读＋写队列；`results/az/p0-preflight.md`；2026-12-09 重钉 `results/az/p0-preflight-2026-12-09.md`）
- [ ] I-c（171，第 1；`b7-done`；切片口径 171 件全完成、b3–b6 裁定 5,285 行写库 617 条；**b7 首轮**裁 1,400 行、写库 185 条后经撞形复核并键 77 条，净增 108（TBX 11,210→**11,318**），撞形判例 285→342、`d7_closure` 六测绿、`sep check --all` **30／30**；**波仍未闭合**：余 11,444 行（b8–b16）待裁、池 new 待 triage；证据 `results/az/c/i-c-b7-report-2026-12-29.md`、`results/073-review-2026-12-29.md`）
- [ ] I-p（164，第 2）
- [ ] I-a（161，第 3）
- [ ] I-s（160，第 4）
- [ ] I-l（144，第 5）
- [ ] I-m（139，第 6）
- [ ] I-f（96，第 7）
- [ ] I-d（92，第 8）
- [ ] I-r（85，第 9）
- [ ] I-i（76，第 10）
- [ ] I-t（70，第 11）
- [ ] I-b（63，第 12）
- [ ] I-h（61，第 13）
- [ ] I-n（50，第 14）
- [ ] I-e（99，第 15）
- [ ] I-g（49，第 16）
- [ ] I-j（38，第 17）
- [ ] I-k（36，第 18）
- [ ] I-w（36，第 19）
- [ ] I-q（33，第 20）
- [ ] I-o（21，第 21）
- [ ] I-v（15，第 22）
- [ ] I-z（6，第 23；并入邻波）
- [ ] I-u（4，第 24；并入邻波）
- [ ] I-x（3，第 25；并入邻波）
- [ ] I-y（2，第 26；并入邻波）
- [ ] I-1（1，第 27；并入 A 组收尾）
- [ ] I28 W2 概念层收口（覆盖＋三项机检＋81 抽样）
- [ ] I29 T047 新增人名登记（终态 ≥767；禁 GND 批量）
- [ ] I30 T048 13 族混指拆键
- [x] I31 T049 别名归并复核——**完成（2026-12-20）**：`persons.tbx` 多值 alias 5 条逐条与两表 key／alias（含剥括注简形）交叉核，零跨名冲突；`sep-core/tests/i31_alias.rs` 通过；证据 `results/i31-alias-review.md`
- [x] I32 T050 人名占位串治理（已裁 B：记例外；profile 登记；4,935 条不改）——**完成（2026-12-20 复核）**：`baseline/termbase/tbx-person-profile.md` 固定 `subjectField=人名`／`definition=人名条目`，4,935 条全符合、无 `relatedConcept`；`termbase check --kind persons --idempotent` 绿；证据 `results/d-residuals-2026-12-20.md` §4
- [x] I33 T052 L2 人名差集（8,325 条；不建行）——**完成（2026-12-20）**：`results/pool-l2.tsv` 8,325 行（`recorded=yes` 1＝Henry VIII／`no` 8,324，0 未分）；`sep-core/tests/i33_l2.rs` 从当前池与 `persons.tbx` 重算逐行校验通过；证据 `results/pool-l2-report.md`、`results/pool-l2.tsv`
- [ ] I34 回传 `results/az-handback.md`（八项）

## Z 收尾（8）

- [ ] Z1 070-T060 全量验证（cargo 四件＋门禁全量〔以 `sep check --list-gates` 为准；2026-12-25 实测 29 门〕＋黄金 53/53）
- [ ] Z2 070-T061 文档同步（specs／README／rules／PROGRESS）
- [ ] Z3 070-T062 070 收口（064／069／070 清零或标阻塞；074／075 无残留）
- [ ] Z4 071-T059 全量回归（anchor／concept／relation／citation 四专项；等 I）
- [ ] Z5 071-T060 27 波台账汇总（`az-summary.md`；等 I）
- [ ] Z6 071-T061 changelog／ADR（DC-1 已裁 A；P11 ADR 同步）
- [ ] Z7 073 全量复核与结束补遗（独立复算；`073-final-audit.md`）
- [ ] Z8 最终提交推送（`git log origin/main..main` 为空）

## J 083 多语种译本对照归档（并入执行；不计入 121 单元）

> **权威清单在 083 侧**：`specs/083-multilingual-xref-archive/tasks.md`（§2“未完成：葡文通读（190 条，按语义册分组）”
> ＋尾段条目）。本组**只记指针与统计，不复制条目**——同一清单不入两处，避免双账与重复勾选（2026-12-26 归一化裁定）。
> **执行授权（2026-12-27 用户裁定，ADR-0138）**：J 组只读通读切片获常设并行授权（子代理逐篇全篇通读，主代理逐条核对后单线程并账；与 ADR-0136 并列，073 关闭即失效）。

| 项 | 值 |
| ---- | ---- |
| 未完成合计 | **191**（原 195；2026-12-27 校正：4 条葡文已于 2026-12-25 完成〔全段通读、349 条 issues 已并入 `ref-errata.tsv`〕而清单未勾）＝ 葡文 186 ＋ 日文 1 ＋ P17 完整评价 1 ＋ 逐批合并 issues 1 ＋ 其余 2 |
| 权威状态源 | `baseline/xref/eval/read-through.jsonl`（逐条 `paras_read`／`paras_total`） |
| 完整清单 | `specs/083-multilingual-xref-archive/tasks.md`（§2 分册 + 尾段） |
| 正本与沿革 | `specs/083-multilingual-xref-archive/spec.md`（状态：**并入 073 执行**） |
| 计入口径 | **不计入 073 的 121 单元**（沿用原“关联子任务”地位） |
| 完成判定 | 每条须 `paras_read=paras_total`、写 issues TSV 并进 `ref-errata.tsv` |

### J 组册分布（41 册／187 条／53,518 段；2026-12-27 按 `read-through.jsonl` 与 083 `tasks.md` 集合差校正，原 191 条／53,872 段）

| 册（source_id） | 条数 | 段数 |
| ---- | ----: | ----: |
| `15540515` | 9 | 2,255 |
| `15454063` | 8 | 2,406 |
| `15717640` | 8 | 1,994 |
| `15514493` | 7 | 1,740 |
| `15540464` | 7 | 2,114 |
| `15547183` | 7 | 1,581 |
| `15453820` | 6 | 1,794 |
| `15514438` | 6 | 1,301 |
| `15547043` | 6 | 1,185 |
| `15571579` | 4 | 479 |
| `15701043` | 6 | 2,581 |
| `15514381` | 5 | 976 |
| `15521822` | 5 | 2,340 |
| `15522084` | 5 | 1,112 |
| `15616742` | 5 | 1,664 |
| `15717723` | 5 | 1,160 |
| `17420071` | 5 | 1,230 |
| `17420157` | 5 | 1,773 |
| `15514535` | 5 | 693 |
| `15467771` | 4 | 1,186 |
| `15514299` | 4 | 1,250 |
| `15521691` | 4 | 1,597 |
| `15571624` | 4 | 1,363 |
| `15616323` | 4 | 1,334 |
| `15616460` | 4 | 1,050 |
| `15700879` | 4 | 1,297 |
| `15700972` | 4 | 1,830 |
| `15701142` | 4 | 1,168 |
| `15717680` | 3 | 488 |
| `15717786` | 4 | 1,972 |
| `18776708` | 4 | 953 |
| `19637924` | 4 | 1,006 |
| `15539871` | 3 | 481 |
| `15540335` | 3 | 486 |
| `15547312` | 3 | 834 |
| `15616889` | 2 | 511 |
| `15616939` | 3 | 351 |
| `15701797` | 3 | 751 |
| `15717818` | 3 | 599 |
| `2000639` | 1 | 1,960 |
| `15522402` | 1 | 673 |
| **合计** | **187** | **53,518** |

## K 085 全量审计加固承接（2026-12-25 移交；2026-12-27 入册）

> 来源：`specs/085-full-audit-quality-hardening/spec.md`（状态“已移交 073”）。移交前已完成：CI 拆 fmt 独立 job、golden 回放入 CI、golden `retired` 机制与 4 例显式退役、测试密封化（`results/085-handover-2026-12-25.md`）。本组只承接移交时未动的三块；任务定义与验收以任务书 §14 为准。

- [x] K1 全量审计 findings 清单：`sep-core` 全部源码与 CI 工作流、供应链配置、规则与机器事实源一致性；逐条可回源到 `file:line` 并定性（`CONFIRMED_DEFECT`／`ACCEPTED_RISK`／`FALSE_POSITIVE`／`FIXED`）——**完成（2026-12-28）**：多子代理 5 切片只读初审＋主代理合并校验；219 条（high 19／medium 116／low 84；CONFIRMED_DEFECT 206／ACCEPTED_RISK 8／FALSE_POSITIVE 5）；证据 `results/k1-findings.tsv`、`results/k1-report.md`
- [x] K2 行覆盖升门：本地与 CI 均 ≥80%，再按 `specs/080` §4 连续两次 CI 绿后上调 `.github/workflows/rust.yml` 的 `--fail-under-lines`（现 70，2026-12-25 由 60 上调）——**完成**（2026-12-27）：本地 80.67%（71,202 行／未覆盖 13,760）、CI 80.48%（run `52114625350`／`52118648580` 两次连续绿），门限 70→80（证据 `results/k2-coverage.md`）
- [x] K3 剩余缺陷修复：K1 确认的功能、安全与原生工程缺陷逐处“修前红、修后绿”回归测试（含可触达 `panic`／`unwrap`、静默兜底、硬编码、路径穿越、SSRF、非原子写盘、资源无上限）——**完成（2026-12-28）**：三批 206／206 CONFIRMED_DEFECT 全部 FIXED（high 19 全清／medium 115／low 72；新增 291 个回归测试；`cargo test --locked` 1,651 通过）；C-18 按用户裁定“改义重建 D3/D7”：relations ① 改中文译名主形口径、265 组判例重建并落 TBX、D7 门禁同步（`results/d3-rebuild-2026-12-28.md`）；证据 `results/k3-fixes.md`、`results/k3-b2/`、`results/k3-b3/`

## L en 渲染残留清理（关联任务，不计入执行单元）

> 2026-12-30 用户指令交付；任务定义见任务书 §15，全量清单与验收见 `results/en-render-artifacts-handover-2026-12-30.md`。不计入 124 单元（同 J 组口径）。

- [ ] L1 en 渲染残留清零（89 页：`literal**` 72／`raw[^` 13／`md-link](` 5，`kant-transcendental-idealism` 重叠 1）；验收：`public/en` 扫描退出 0（`pages_with_artifacts = 0`）

## M 组：方法论 v3.0.0 补遗后续（2026-12-31 移交；关联任务，不计入 124 单元）

- [ ] M1 `variant` 14 条统一主形（逐条按 ADR-0048 定性并更新 TBX／D1／判例；验收：0 未裁，`termbase check/render/check-md` 绿）
- [ ] M2 `title-punctuation` 10 条书名标点（`；` 改 `、`／`：`／`，`；验收：0 残留，重渲染与 `check-md` 绿）
- [ ] M3 `polysemy` 4 条语境分流（`Constitution`／`development`／`disability`／`empirical`；每条附语境证与结论）

## 计数

| 组 | 单元 | 已完成 | 剩余 |
| ---- | ----: | ----: | ----: |
| A0.0 存量 Python 复核 | 1 | 1 | 0 |
| A0.0b 台账与死引用刷新 | 1 | 1 | 0 |
| A0b 壳站 CI | 1 | 1 | 0 |
| A0c 触发链 | 1 | 1 | 0 |
| A | 45 | 44 | 1 |
| B | 5 | 5 | 0 |
| C | 3 | 3 | 0 |
| D | 7 | 7 | 0 |
| E | 5 | 5 | 0 |
| F | 3 | 3 | 0 |
| G | 2 | 1 | 1 |
| H | 4 | 3 | 1 |
| I | 35 | 4 | 31 |
| Z | 8 | 0 | 8 |
| K | 3 | 3 | 0 |
| 合计（含 K） | 124 | 82 | 42 |
| J（083 并入执行；不计入执行单元） | 195 | 4 | 191 |
| M（方法论补遗后续；不计入执行单元） | 3 | 0 | 3 |

>

> H0（原 075-B0）与 070 已完成项、071-T062、070-T056 只记在基线，不重复勾选。I 组进度见 `i-az-sweep.md` 与原 074 回传；销号后以 073 为准。
