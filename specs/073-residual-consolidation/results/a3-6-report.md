# 073-A3.6 specs 活跃证据脚本退役分析报告

> **2026-12-18 收口注记**：本报告为 2026-12-16 分析与推荐快照；最终处置见 `results/a3-6-close-report.md` 与 `results/a3-6-final-disposition.tsv`。已披露边界：`sep phase12 --rebuild-b3` 的 B 族账本生成未迁（`W_B3_LEDGER` 显式告警），`sep audit citations build` 扫描比正本多 2 条候选待 B3 人工定性。

- 日期：2026-12-16
- 任务：073-A3.6（specs 活跃证据脚本退役；只读分析与处置草案）
- 状态：分析完成，未修改／删除任何现有脚本、文档或源码；未执行 git add／commit／push／stash／checkout／reset。仅新建本报告与 `results/a3-6-specs-scripts.tsv`。
- 交付物：
  - `specs/073-residual-consolidation/results/a3-6-specs-scripts.tsv`（表头 1 行＋数据 14 行，UTF-8／LF，sha256 `54de64ba0c3d22e691eeca6d746b447b352777fc5ada3c63611b48f2309c2c05`）
  - 本报告 `specs/073-residual-consolidation/results/a3-6-report.md`
- 依据：任务书 A3.6／A3.5／A3.7／A3.8 行；`results/a3-7-report.md`；`results/py-history-manifest.tsv`；13 个 `active-a3-6` 脚本本体；`specs/035-entry-pdf/bin/entry_pdf.py`；全仓相关文档、规则、Rust 源码与 `sep --help`（未运行任何 Python 脚本、cargo 测试或 sep 业务命令）。

## 1 清点口径与总数对账

- `git ls-files 'specs/**/*.py'`（本工作树，2026-12-16）：**460 件**。
- `results/py-history-manifest.tsv`：表头＋460 数据行，分类为 `active-a3-6` 13、`exempt-pdf` 1、`history` 446。
- 本表 14 行＝13 个活跃脚本＋1 个 PDF 豁免脚本；13 个脚本路径与 manifest 的 `active-a3-6` 逐行 `diff` **0 差异**，`git ls-files` 与 manifest 的 460 行对账 **0 差异**（manifest 生成器 `bin/a3_7_manifest.py` 自身未跟踪，按 A3.7 口径排除）。
- 任务书与 `tasks.md` 写“14 件”，实为 **13 个活跃脚本＋035 `entry_pdf`（随 PDF 豁免）＝14 件特殊对象**；没有第 14 个活跃 `.py` 路径。A3.7 报告已提示此口径差，建议主会话后续统一表述。
- 分类核对：`active-a3-6` 13 个、`exempt-pdf` 1 个；其余 446 件（058 的 177 件等）为历史冻结件，不在本任务处置范围。

## 2 推荐分布（一页结论）

### 2.1 13 个活跃脚本

| 推荐 | 件数 | 脚本 |
| ---- | ----: | ---- |
| `migrate-sep`（迁 `sep` 子命令） | 4 | 039 `migrate_en_patches`、059 `recheck`、062 `phase12`、073 `citations_ledger` |
| `rust-test`（改 Rust 测试） | 2 | 058 `term_collision_notes`、073 `d7_check` |
| `snapshot`（转结果快照） | 7 | 013 `gnd_triage`、044 `b0_scan_all`、060 `nonlatin_scan`、070 `t013_check`、073 `p11_reclass`、073 `p11_triage`、078 `audit` |
| 合计 | **13** | — |

### 2.2 PDF 豁免件

| 推荐 | 件数 | 脚本 |
| ---- | ----: | ---- |
| `exempt-pdf` | 1 | 035 `entry_pdf` |

### 2.3 分布特征

- **必须保留可执行能力（4 件）**：`migrate_en_patches`（补丁池 INDEX 再生，规则与 Rust 报错均指向它，Rust 缺 `--refresh`）；`recheck`（`rules/01` 活跃机检命令，Rust 缺标题层谓词）；`phase12`（062 SOP 活跃月度编排，且脚本依赖已被 A3.1 删除，当前不可跑）；`citations_ledger`（baseline/citations 活跃正本，Rust 只有消费门禁）。
- **适合收敛为 Rust 测试（2 件）**：`term_collision_notes`（活跃模板仍宣称机检，但脚本路径已失效且无落盘结果；Rust 已有撞形组计算可复用）；`d7_check`（只核对静态快照与当前 relations，`rules/03:104` 仍引用，转测试可去 Python 依赖）。
- **一次性证据、可冻结快照（7 件）**：结果已在 `results/`，无活跃操作需求；其中 `b0_scan_all` 与 `phase12` 已因依赖删除而不可运行，`audit` 与 078 验收“可独立复跑”存在表面冲突，`term_collision_notes` 无落盘结果因此未选 snapshot。
- **PDF 链豁免（1 件）**：按 ADR-0107 §5 与 A3.4 裁定保留，不迁、不删、不改引用。

## 3 逐件要点与活跃引用语境

以下每件均列出“活跃引用”（已计入 TSV 的 `active_refs`）与“历史记录”（不计入，按 A3.5 不改写或仅登记豁免）。行号取自当前工作树（存在并行 A3.5 未提交改动）。

### 3.1 013 `gnd_triage.py`

- 路径／规格：`specs/013-person-attribution/bin/gnd_triage.py`／013-person-attribution
- 用途：GND 候选池判定线（specs/013 两档收口，2026-11-26）。
- 活跃引用：
  - `.github/SECURITY.md:30`：CodeQL `py/clear-text-storage-sensitive-data` 误报登记，写明脚本 `specs/013-person-attribution/bin/gnd_triage.py`；语境为历史误报说明，不是执行命令，但路径仍在活跃安全文档。
- 历史记录：
  - `specs/013-person-attribution/execution-log.md:270`（2026-11-26 分诊结果记录）
  - `specs/013-person-attribution/results/two-tier-plan-2026-11-26.md:33,63`（方案记录）
  - `specs/013-person-attribution/bin/gnd_batch_candidates.py:8`（同 spec 历史脚本 docstring）
  - 结果快照已存在：`results/gnd-triage-2026-11-26.tsv`、`results/gnd-auto-ledger-2026-11-26.tsv`、`results/gnd-review-short-2026-11-26.tsv`。
- Rust 侧：无分诊规则实现；`sep check terms` 通过 `sep-core/src/checks/terms.rs:592` 的 `latest_ledger(root, "specs/013-person-attribution/results", "gnd-triage-", ".tsv")` 消费既有台账（测试 `latest_ledger_picks_latest_by_date_suffix` 等），不重跑分诊。
- 推荐：**snapshot**。理由：一次性 2026-11-26 两档分诊，输出已冻结；Rust 只读消费台账，无重跑需求；唯一活跃文档引用是说明性 CodeQL 记录，可改写为历史冻结脚本／结果快照而不改变误报结论。
- 后续动作：manifest 类别 `active-a3-6`→`history`；更新 `.github/SECURITY.md:30` 的措辞并保留误报结论；无需新 `sep` 子命令或 Rust 测试。

### 3.2 039 `migrate_en_patches.py`

- 路径／规格：`specs/039-md-standardization/bin/migrate_en_patches.py`／039-md-standardization
- 用途：补丁池目录正本：迁移与再生（ADR-0062/0063，2026-11-16 用户裁定）。
- 活跃引用：
  - `rules/05/patches.md:22`：“INDEX 由 `specs/039 bin/migrate_en_patches.py --refresh` 再生（保留 `created` 与 `origin`）”，规格正文的活跃命令。
  - `sep-core/src/yuanwen/patches.rs:199`：Rust `INDEX.json` 缺失错误提示“生成物：跑 specs/039 bin/migrate_en_patches.py --refresh”；同文件 `:239` 另提示“跑 --refresh 再生”（未写路径但指向同一缺失能力）。
  - `tools/en_patch_lib.py:43`（文档说明 `--refresh` 再生 INDEX）与 `:168`（缺池错误提示跑该脚本）；该工具当前仍在树，按 A3.1/A3.2 后续处理。
- 历史记录：
  - `specs/039-md-standardization/execution-log.md:65`（迁移脚本使用记录）
  - 078 安全审计 findings/disposition、066 扫描结果等仅为扫描器清单引用。
- Rust 侧等价：`yuanwen::patches` 已实现 patch 解析、准入谓词、加载（目录正本）、INDEX 一致性与 `check`（`sep check en-patches`）；单测 20 例（`real_pool_passes_admission`、`check_real_repo_is_green`、`index_issues_consistency_and_tamper`、`real_pool_reverses_to_identity`、`load_malformed_patch_hard_fails` 等）。**缺口：无 INDEX 再生／patch 规范化写回命令**。
- 当前状态：`baseline/en-patches/` 有 4 条 `*.patch`＋`INDEX.json`＋`schema.md`；旧 `baseline/en-patches.json` 已不存在。
- 推荐：**migrate-sep**。理由：补丁池工作流仍活跃，规则与 Rust 错误文案要求 `--refresh`；Rust 校验能力已有但缺再生；一次性旧 JSON 迁移可退役，只保留再生能力即可。
- 后续动作：在 Rust 实现再生（建议 `sep check en-patches --refresh` 或新 `sep patch refresh`）：解析 `*.patch`、规范化 patch 文本、保留 `created`／`origin` 等字段、重写 `INDEX.json`（schema／时间戳／sha256），幂等；以当前 4 条 patch 与 Python 对拍（INDEX 除时间戳逐字节）；更新 `rules/05/patches.md:22`、`patches.rs:199` 与 `:239`、`tools/en_patch_lib.py:43/168`（若工具仍在）；补 Rust 测试（刷新幂等、坏 patch 拒收、INDEX 篡改检红）；对拍后 Python 脚本按迁移口径降历史／退役。`sep check en-patches --strict` 应保持绿。

### 3.3 044 `b0_scan_all.py`

- 路径／规格：`specs/044-b0b1-baseline/bin/b0_scan_all.py`／044-b0b1-baseline
- 用途：B0 全库遍历（specs/044 落地，ADR-0072 决策 1）：对全部词条求 B0 十谓词，产出疏漏清单。
- 活跃引用：
  - `baseline/en-template/template-contract.md:51`：规范契约 §7 标题“B0 十谓词（模板一致性判据，判官 `specs/044-b0b1-baseline/bin/b0_scan_all.py`）”。这是规范性文档对判官的指称，需主会话裁定改写或豁免。
  - `specs/044-b0b1-baseline/spec.md:110`：证据／交付物清单列 `b0_scan_all.py` 为 B0 单面全库遍历。
- 历史记录：
  - `baseline/en-errata/en-errata.md:565`（2026-11-18 B0 全库遍历新发现一节，历史账目）
  - `rules/adr/0072-最佳建议立项与不进行全量翻译边界.md:11,30`（ADR，按 A3.5 历史豁免不改写）
  - `specs/044-b0b1-baseline/results/b0-scan-all.json`、`b0b1-scan-all.json`、`b0b1-scan-triage.md` 等结果在库。
- 当前状态：`b0_scan_all.py` 导入 `verify_b0b1`，而后者依赖已删的 `tools/en_source_audit.py` 与 `tools/check_yuanwen_fidelity.py`；当前不可运行；同批 `b0b1_scan_all.py` 亦为历史件。
- Rust 侧等价：无 B0 十谓词实现或测试；相关但不等价的能力有 `sep convert all --write`、`sep check en-integrity --all`（`checks/en_integrity.rs`）、`sep check fidelity --gate`（`checks/fidelity.rs`）。
- 推荐：**snapshot**。理由：一次性 2026-11-18 全库审计已完成并留结果；脚本不可运行；无活跃重跑需求，Rust 无现成等价；转为结果快照最小且符合“历史冻结”。
- 后续动作：manifest→`history`；保留结果快照；改写或登记豁免 `baseline/en-template/template-contract.md:51`（建议改为指向冻结结果快照并注明 B0 判据历史）与 `specs/044-b0b1-baseline/spec.md:110`；ADR-0072／en-errata 引用按历史豁免不改写。**需用户裁定**：若模板契约要求 B0 判官继续可执行，则需另评估把 B0 十谓词移植为 Rust 测试／检查，而非 snapshot。

### 3.4 058 `term_collision_notes.py`

- 路径／规格：`specs/058-term-full-reextraction/bin/term_collision_notes.py`／058-term-full-reextraction
- 用途：撞形记录机检（P1-10，2026-11-26）：把两登记册的“撞形”留痕与同译法多键组对上。
- 活跃引用：
  - `baseline/termbase/terms.tpl.md:11`：TBX 渲染模板头部“撞形记录体例”段末“机检：`specs/058-term-full-reextraction/bin/term_collision_notes.py`”。
  - `zh/shu-yu-biao.md:11`：当前渲染出的术语表含同一句“机检：…”（模板与渲染登记册须同步）。
- 历史记录：
  - `specs/069-tbx-standardization/results/m4/writers.tsv:121` 已将该脚本标为 `specs-historical`。
  - 未发现该脚本输出 JSON／报告的落盘文件；结果面仅有 058 撞形线历史报告（`results/zh-collision-2026-11-25.md` 等，非本脚本专用快照）。
  - 脚本读取根层 `shu-yu-biao.md`／`ren-ming-biao.md`；现登记册在 `zh/` 下，根层文件不存在，脚本当前不可运行。
- Rust 侧：`sep-core/src/termbase/relations.rs` 的 `run`（`sep termbase relations`）统计重名／撞形组，有 8 个测试（`main_forms_split`、`slash_and_also_detection`、`alias_row_keeps_all_forms`、`fenced_format_examples_are_not_rows` 等）；`termbase::tbx` 解析有测试；**无撞形记录体例／未留痕组机检**。
- 推荐：**rust-test**。理由：数据正本已迁 TBX，模板与登记册仍宣称机检；脚本已失效且无结果快照。把 P1-10 判据（撞形记录句式、受控理由词、同主译法多键组无留痕）移植为 Rust 测试，可复用 `termbase::relations` 的撞形组计算，避免保留失效 Python 或新增只为一次性检查的 CLI 子命令。
- 后续动作：新增 Rust 测试（建议置于 `termbase/relations.rs` 或 `sep-core/tests/`），读取 `baseline/termbase/*.tbx` 或渲染 MD，断言撞形记录符合受控句式／理由词（兼容历史变体），并对同主译法多键组检查留痕；用 fixture 覆盖正反例；更新 `baseline/termbase/terms.tpl.md:11` 并重渲染 `zh/shu-yu-biao.md:11`（保持 `sep termbase render --check` 绿）；manifest→`history`。若用户决定不保留该机检，则退 snapshot＋豁免并删除模板机检宣称。

### 3.5 059 `recheck.py`

- 路径／规格：`specs/059-toc-title-normalize/bin/recheck.py`／059-toc-title-normalize
- 用途：specs/059 独立复算器（J6）：不复用 apply.py 的替换表，按原则谓词全量复扫。
- 活跃引用：
  - `rules/01-repository-structure.md:106`：条目行／标题体例节“机检：`python -I specs/059-toc-title-normalize/bin/recheck.py`（P1–P8 与 P11a/P11b 谓词全 0 命中为 PASS…）”——最关键的活跃规范命令。
  - `specs/059-toc-title-normalize/spec.md:31`（行数基线 recheck.py 实测）、`:45`（J6 全量复扫命令与验收）、`:59`（落地清单：apply＋recheck）
  - `specs/055-mulu-frontier-recategorize/spec.md:75`（复核谓词用 recheck.py 的 N_lines／N_entries／N_alias／N_group）
  - `specs/073-residual-consolidation/spec.md:234`（共享写面把 `specs/059/recheck.py` 与 zh/SUMMARY.md 列为 H 写锁）
  - `specs/073-residual-consolidation/plan.md:41`（并行安全线同一写面表述）、`:103`（P11 判据改错的一行回退方案）
  - `specs/076-073-supplement/spec.md:80`（并行宽度中 recheck.py 写面一条）、`:110`（并行安全线：SUMMARY／recheck.py 写锁一条）
- 历史记录：
  - `rules/adr/0078-目录条目标题体例判据.md:21`、`rules/adr/0116-P11别名行判据改判.md:27,47,55`（ADR，按 A3.5 历史豁免不改写）
  - `specs/073-residual-consolidation/ren-wu-shu-073.md:460-462`（H1 任务书正文，任务已勾选完成，历史规划记录）
  - `specs/073-residual-consolidation/execution-log/2026-12-04.md:102,112`、`specs/059.../results/*`、`specs/076.../results/*`、`zh/qian-yan/ri-zhi-yu-bian-ji-gui-hua-3.md:160`（已发布前言中的事后复核历史记录）等；粗略 grep 到约 38 个文件／180 行历史提及（含本 spec 结果／任务书）。
- Rust 侧等价：`checks::summary::run`（`sep check summary`；`Report.alias_fragments`、标题／结构／H1 检查，14 个测试，含 `alias_fragment_gate_catches_truncation`、`alias_fragment_gate_passes_complete_title`、`counts_three_way_account`、`sync_rewrites_h1_idempotently`）；`checks::mulu::run`（`sep check mulu`，4 个测试，含 `run_flags_broken_not_in_summary_title_diff_and_empty_section`）。**缺口：未实现 P1–P8、P11a/P11b、P13、P14 谓词**。
- 推荐：**migrate-sep**。理由：`rules/01:106` 是活跃规范命令，不能仅转快照；Rust 已有相邻 check 面可扩展，迁入后仍可作 CLI 门禁并保持规则可照抄。ADR-0078/0116 历史引用按豁免保留。
- 后续动作：将 P1–P8、P11a/P11b（旧 P11 谓词保留一发布周期作非阻断影子）、P13、P14 移植 Rust（扩展现有 `sep check summary`／`mulu` 或新增 `sep check toc-titles`），保持 JSON 字段、退出码与 `zero_keys` 语义；以当前两文件全 0 命中做 parity，补 Rust 单测（负例、P11 变体、P13 作者栏、P14 根层残留）；更新 `rules/01:106` 等活跃引用为 `sep` 命令或登记历史豁免；完成后 manifest→`history`／删除 Python 并按 ADR-0116 保留影子降级路径。注意 073／076 的写面引用是已完成规划文档，建议按历史记录豁免或同步注记。

### 3.6 060 `nonlatin_scan.py`

- 路径／规格：`specs/060-six-axis-quality-gates/bin/nonlatin_scan.py`／060-six-axis-quality-gates
- 用途：非英文引文摸底扫描（只读，specs/060 T0 凭证）。
- 活跃引用：
  - `specs/060-six-axis-quality-gates/spec.md:324`：证据清单“引文构成摸底（扫描脚本与结果）：`bin/nonlatin_scan.py`、`results/nonlatin-scan.json`”。
  - `specs/060-six-axis-quality-gates/checklists/q1-cite.md:8`：“§0 事实基线（2026-11-25 全量扫描，`bin/nonlatin_scan.py`）”。
  - `baseline/citations/README.md:14`：说明 314 条基线口径复刻该脚本 2026-11-25 07:17 之前 `lang_of`，并指出现行脚本按出现次数累计会出 2,284 条、不可混读。
- 历史记录：
  - `specs/073-residual-consolidation/execution-log/2026-12-04.md:196`（两口径差异定性）
  - `specs/060.../results/nonlatin-scan.json`、`q1-cite-ledger.md`、078 扫描结果清单等；粗略约 16 个文件／16 行。
- Rust 侧等价：无该语种启发式扫描；`checks::cite`（`sep audit cite`）是译文 q1 引文锁定器，`checks::citation_overlap` 只校验 Q 台账；073-F1 `citations_ledger` 已单独锁定 314 条口径。
- 推荐：**snapshot**。理由：一次性 T0 证据扫描且结果在库；后续口径已由 citations_ledger 单独定义；无活跃重跑需求，Rust 无等价扫描器。
- 后续动作：manifest→`history`；保留 `results/nonlatin-scan.json`；将 `specs/060 spec.md:324`、`checklists/q1-cite.md:8` 改为历史证据／结果快照指针；`baseline/citations/README.md:14` 改为历史冻结脚本口径说明（不当作可运行生成器）；不新增 `sep` 命令／测试。

### 3.7 062 `phase12.py`

- 路径／规格：`specs/062-phase12-recheck/bin/phase12.py`／062-phase12-recheck
- 用途：阶段 1.2 编排器：HTML 重抓·基线更新·补丁复核·转换进度（specs/062 SOP §1.2）。
- 活跃引用：
  - `specs/062-phase12-recheck/spec.md:62`（执行方式命令行）、`:110`（“保持本地 `bin/phase12.py --fetch`”的活跃运行约定）
  - `specs/062-phase12-recheck/sop.md:40,41`（SOP 一键命令两档）
  - `specs/063-stage-naming/spec.md:203`（编号序≠执行序，称 `phase12.py` 实际执行顺序）、`:319`（不改 1.2 子节编址、不改 `phase12.py` 执行步骤）
- 历史记录：
  - `specs/062-phase12-recheck/results/phase12-run.json`、`phase12-report.md`、`phase12-analysis.md`、`phase12-review.md`、`phase12-progress-2026-11-27.md` 等
  - `specs/053-en-template-audit/execution-log/2026-11-25.md:42` 等历史日志；粗略 18 文件／98 行（含 062 结果与历史日志）
  - `rules/naming.json:136` 只在命名规则中举脚本名 `phase11／phase12` 为例（非路径引用）。
- 当前状态（阻塞证据）：脚本调用已删除的 `tools/fetch_all.py`、`tools/check_en_patches.py`、`tools/check_yuanwen_fidelity.py`，以及 `specs/053-en-template-audit/bin/reassemble.py`、`page_assemble.py`（现 053/bin 仅有 article_build／article_ledger／assembly_pool／gap_probe／page_layout／patch_codec）；`sep-core/src` 无阶段 1.2 编排模块。
- Rust 侧等价：无单一等价命令；组成能力已在：`sep fetch --all --config A`（含 `--only/--limit/--no-convert/--dry-run`）、`sep convert all --write`、`sep check en-patches --strict`、`sep check fidelity --gate`、`sep check en-integrity --all`、`sep assemble roundtrip --all`、`sep assemble page --all --build`、`sep progress`。
- 推荐：**migrate-sep**。理由：062 SOP 仍把阶段 1.2 列为周期性本地工序（月一次或上游批量修订后），转快照会丢失 SOP 可复跑承诺；但当前无单一 `sep` 编排，需在 Rust 新增编排子命令或改写 SOP 为命令链＋报告生成。
- 后续动作：建议新增／扩展 Rust 编排（如把阶段 1.2 收进 `sep` 子命令或 `sep stage` 编排面），复用上述 `sep` 命令，支持 `--fetch/--no-fetch`、`--config`、`--limit`、`--only`、`--no-convert`、补转重试、B3 重建走 `sep assemble`、输出 `phase12-run.json`／`phase12-report.md`；补 dry-run／幂等测试；更新 `specs/062` spec／sop 与 `specs/063` 引用。**此项涉及活跃 SOP 与新增 CLI 面，须主会话／用户先裁定方案（新增子命令 vs 改 SOP 命令链 vs 退役阶段 1.2）。**

### 3.8 070 `t013_check.py`

- 路径／规格：`specs/070-full-rust-migration/bin/t013_check.py`／070-full-rust-migration
- 用途：T013 单组台账校验（spec-local，随 070 收口删除；不属 tools/ 长期工具链）。
- 活跃引用：**0**。
- 历史记录：
  - `specs/070-full-rust-migration/tasks.md:50`：T013-0 完成记录中“`t013_check.py --all` 全绿”（已完成任务的历史记录，不是活跃命令）
  - `specs/070-full-rust-migration/results/t013/A–Z.json`、`summary.md`、`T013-0.md`、`protocol.md`、`claims/` 等；粗略 10 文件／20 行历史提及
  - `results/t013` 下 26 组台账及 groups.json 已落盘。
- Rust 侧等价：无 T013 台账 schema 校验实现；T013 已于 2026-12-02 收口，无持续消费者。
- 推荐：**snapshot**。理由：一次性 spec-local 校验，结果已冻结，docstring 自述随 070 收口删除；不值得迁 `sep` 或写 Rust 测试。
- 后续动作：manifest→`history`（A3.7 冻结面保留；如 070 收口按计划清理目录，由主会话单独裁定）；保留 `results/t013` 快照；无需改规则／CI／文档命令；A3.8 须把该路径视为 history。

### 3.9 073 `citations_ledger.py`

- 路径／规格：`specs/073-residual-consolidation/bin/citations_ledger.py`／073-residual-consolidation
- 用途：073-F1 Q 层引文台账生成器（正本 baseline/citations/，060 镜像自动生成）。
- 活跃引用：
  - `baseline/citations/README.md:5`：生成器路径及 scan／build／mirror／check 子命令说明（baseline 正本说明，活跃）。
  - `baseline/citations/citations.json:3`：生成物元数据 `"generated_by": "specs/073-residual-consolidation/bin/citations_ledger.py"`。
  - `specs/060-six-axis-quality-gates/results/q1-cite-ledger.md:3`：生成镜像头部“生成器：…citations_ledger.py mirror”。
- 历史记录：
  - `specs/073-residual-consolidation/execution-log/2026-12-04.md:197,253`（F1 正本与 B1 补入记录）
  - `specs/073-residual-consolidation/results/f1-report.md`、`f-group-review.md`、`f1-disposition.tsv`（历史证据）
  - `specs/073-residual-consolidation/bin/f2_candidates.py:99`（历史脚本 `from citations_ledger import lang_of`，非活跃但构成代码依赖）
  - baseline/citations/README.md:14 提及的是 nonlatin_scan.py，不是本脚本；粗略 11 文件／18 行历史提及。
- Rust 侧等价：`checks::citation_overlap::run`（`sep check citation-overlap`，4 例单测：`run_reports_missing_citations_or_tbx`、`run_passes_without_overlap`、`run_flags_overlap_with_key_or_source` 等）消费 `baseline/citations/citations.json` 的 Q 层；`checks::cite::run`（`sep audit cite`，6 例单测，含 `gap_cases_clean_inline_block_unicode`、`quote_level_and_scan_unicode`）是译文引文锁定，不是 Q 台账管理。**无 scan／build／mirror／check 台账生成与校验实现**。
- 推荐：**migrate-sep**。理由：Q 层台账是活跃正本（README 记录 B3 尚有 editorial 23 待核；073-F3 `citation-overlap` 与 ADR-0118 依赖），Rust 目前只有只读消费／引文锁定，缺生成、镜像与字段／hash 校验；脚本仅标准库可直接运行，迁 `sep` 保留维护能力。
- 后续动作：新增 Rust `sep` 子命令（建议 `sep audit citations` 或独立 `sep citations`，含 scan／build／mirror／check），移植 314 基线口径（2026-11-25 07:17 前 `lang_of` 每提示词去重计 1）、自动字段刷新不覆盖人工字段、hash／schema 校验、060 镜像生成；与当前 `citations.json`（314 条，Q 75）及镜像对拍；更新 `baseline/citations/README.md:5`、`citations.json` 的 `generated_by`、镜像头（重新 mirror）；保持 `sep check citation-overlap` 绿。注意 `f2_candidates.py`（history）导入 `citations_ledger.lang_of`，若删除 Python 需保留冻结副本或接受该历史脚本不可运行。

### 3.10 073 `d7_check.py`

- 路径／规格：`specs/073-residual-consolidation/bin/d7_check.py`／073-residual-consolidation
- 用途：D7 W3 收口双向核对。
- 活跃引用：
  - `rules/03-terminology.md:104`：“27 组逐组规范句与成员键见 `specs/073-residual-consolidation/results/d3-cases.md`（机器核对 `bin/d7_check.py`）；改判须同步本指针与表文件。”
- 历史记录：
  - `specs/073-residual-consolidation/tasks.md:93`（D7 完成记录，历史记录）
  - `specs/073-residual-consolidation/results/w3-summary.md:19,74`、`d3-cases.md`、`d-group-review.md`、`d-group-review-2.md`、`execution-log/2026-12-04.md:215,261`
  - `specs/073-residual-consolidation/bin/d_review.py:305` 调用它；`d3_rules_table.py:33,48` 生成的文字里引用它；均为历史脚本／结果；
  - 粗略 14 文件／22 行历史提及。
- 当前数据核对：`results/d3-collisions.tsv`、`pool-d1.tsv`、`d5-variants.tsv`、`d6-judgments.tsv` 数据行分别 27／50／251／336，与脚本断言一致；当前工作树有 `sep-core/target/debug/sep.exe`（脚本路径可用，但本次未执行）。
- Rust 侧等价：`termbase::relations::run`（`sep termbase relations`，8 例测试）提供当前撞形组；**无 D7 双向核对测试**（判例表 ↔ d3-cases ↔ D1/D5/D6 计数与当前 relations 子集关系）。
- 推荐：**rust-test**。理由：该脚本只校验静态快照与当前 relations 的集合／计数不变量，非持续性用户命令；`rules/03:104` 仍宣称机器核对，转 Rust 测试可去掉 Python 依赖并保留回归防线；无需新增 `sep` CLI。
- 后续动作：在 `sep-core/tests/`（如 `d7_closure.rs`）或 `termbase/relations.rs` 新增 Rust 测试，读取 `rules/03-terminology.md` 判例表、`results/d3-cases.md`／`d3-collisions.tsv`、`pool-d1.tsv`／`d5-variants.tsv`／`d6-judgments.tsv`，断言 27／50／251／336 行与双向一致、当前 relations collision 集 ⊆ 判例表；更新 `rules/03-terminology.md:104` 指向 Rust 测试名；manifest→`history`。**需用户裁定**：测试耦合仓库内冻结结果文件；若不接受，则退 snapshot 并把 `rules/03:104` 的机器核对指针改写为结果快照（豁免登记）。

### 3.11 073 `p11_reclass.py`

- 路径／规格：`specs/073-residual-consolidation/bin/p11_reclass.py`／073-residual-consolidation
- 用途：P11 分诊修正版（073-H1 证据，只读、可复跑）。
- 活跃引用：**0**。
- 历史记录：
  - `rules/adr/0116-P11别名行判据改判.md:15,51,55`（ADR 历史豁免）
  - `specs/073-residual-consolidation/execution-log/2026-12-04.md`（H1 执行记录）
  - `specs/073-residual-consolidation/results/h1-484-reclass.tsv`（结果快照在库）；粗略 5 文件／5 行。
- Rust 侧等价：无 P11 三源分诊实现；`checks::summary` 的 `alias_fragments` 是现行 SUMMARY 结构门，不等价于 484 条重分诊。
- 推荐：**snapshot**。理由：H1 一次性 484 条重分诊证据，数据已定案，无活跃文档／命令／门禁指向（ADR 引用按 A3.5 豁免）。
- 后续动作：manifest→`history`；保留 `results/h1-484-reclass.tsv`；ADR-0116 不改写；无需新 `sep` 命令或 Rust 测试；recheck 迁移时保留旧影子口径即可。

### 3.12 073 `p11_triage.py`

- 路径／规格：`specs/073-residual-consolidation/bin/p11_triage.py`／073-residual-consolidation
- 用途：P11 别名行分诊器（specs/073 H 组，只读、可复跑）。
- 活跃引用：
  - `specs/076-073-supplement/spec.md:73`：075 证据迁入路径（076 补充说明）。
  - `specs/073-residual-consolidation/spec.md:202`（075-B0 证据迁入表行）、`:313`（§落地清单：`bin/p11_triage.py` P11 分诊器）。
- 历史记录：
  - `specs/076-073-supplement/tasks.md:6`（S2 完成记录）
  - `specs/073-residual-consolidation/tasks.md:116`（H0 已完成记录）、`ren-wu-shu-073.md:9,454,485`（任务书历史／规划）
  - `rules/adr/0116-P11别名行判据改判.md:9,56`（ADR 历史豁免）
  - `results/p11-inventory.tsv`、`results/p11-triage.json`、`execution-log/2026-12-04.md:25,116` 等；粗略 6 文件／10 行。
- Rust 侧等价：无 P11 三源分诊实现；`checks::summary` 的 `alias_fragments` 不等于 484 条分诊。
- 推荐：**snapshot**。理由：H0（原 075-B0）一次性 484 条分诊证据，结果在库，075 已销号，无持续运行需求，H4 收口已完成。
- 后续动作：manifest→`history`；保留 `results/p11-*` 与脚本快照；把 `specs/073 spec.md:202,313`、`specs/076 spec.md:73`（及 `076 tasks.md:6` 历史记录）改为指向结果快照或登记历史豁免；ADR-0116 不改写；无需新命令／测试。

### 3.13 078 `audit.py`

- 路径／规格：`specs/078-independent-security-audit/bin/audit.py`／078-independent-security-audit
- 用途：独立全量安全审计器（specs/078）。
- 活跃引用：
  - `specs/078-independent-security-audit/spec.md:39`：验收判据 5 “`python specs/078-independent-security-audit/bin/audit.py` 可独立复跑，二次运行 findings.json 幂等（空 diff）”。
  - `specs/078-independent-security-audit/spec.md:97`：交付物 `bin/audit.py`（审计器，可独立复跑）。
- 历史记录：
  - `specs/078-independent-security-audit/results/report.md`、`findings.json`、`disposition.csv`、`run-manifest.json`、`validation.md` 等（审计结果快照；findings 1715 条）。
  - `specs/078-independent-security-audit/results-full/*`（全量版）、`bin/validate.py`（历史脚本内部引用 audit.py）、`bin/signatures.json`／`manual_findings.json` 注记。
  - 078 状态为“执行完成（2026-12-08）”；spec 非目标 4 明确不接入 `check_all`／CI；`.github/workflows` 未发现该脚本引用。
- Rust 侧等价：无等价实现；982 行独立标准库审计器及签名库／人工发现库，规范要求不复用 Mimosa／semgrep／Sonar／CodeQL；无 Rust 测试。
- 推荐：**snapshot**。理由：一次性独立安全审计已完成，结果在库；继续把“可独立复跑”作为活跃验收与零 Python 方向冲突且审计器未接入 CI；移植 982 行无持续收益。
- 后续动作：manifest→`history`；保留 `results/` 与 `bin/{signatures.json,manual_findings.json,validate.py}` 为冻结证据；改写 `specs/078 spec.md:39,97` 与状态说明为“历史结果快照，审计器冻结（不再作为活跃命令）”；若未来要持续安全审计，另立任务评估 Rust／工具化（不在 A3.6）。**需用户确认**：改写 078 验收判据属于 spec 变更。

### 3.14 035 `entry_pdf.py`（豁免）

- 路径／规格：`specs/035-entry-pdf/bin/entry_pdf.py`／035-entry-pdf
- 用途：SEP Friends 版式仿排:词条中文 md -> 双栏横排 PDF(specs/035)。
- 活跃引用：
  - `specs/035-entry-pdf/spec.md:9`（`bin/entry_pdf.py <slug>` 功能描述）、`:22`（契约命令 `uv run … python specs/035-entry-pdf/bin/entry_pdf.py <slug>`）
  - `pyproject.toml:18`：PDF 线可选依赖注释 `# PDF 线：specs/035-entry-pdf/bin/entry_pdf.py`
  - `zh/qian-yan/ri-zhi-yu-bian-ji-gui-hua-1.md:115`：已发布前言/编年页中的工具记录（历史说明性引用；PDF 链豁免范围内）
- 历史记录：
  - `specs/035-entry-pdf/execution-log.md:37`（固化记录）
  - `specs/035-entry-pdf/bin/entry_pdf_template.typ:2`（模板内部注释）
  - 粗略 11 文件／16 行历史提及（含审计扫描结果清单）。
- Rust 侧等价：无；PDF 链属 Python/Typst，按 ADR-0107 §5 与 073-A3.4 裁定保留；`create-pdf.yml` 仍配置 Python 环境并手动导出 PDF/EPUB。
- 推荐：**exempt-pdf**。理由：A3.6 与 A3.7 manifest 均明确其随 PDF 豁免；不迁 `sep`、不转快照、不删除；保持活跃契约不变。
- 后续动作：manifest 保持 `exempt-pdf`；不改 `specs/035`、`pyproject.toml`、前言引用；A3.8 `python-zero` 门把 PDF 链（`create-pdf.yml` 与 `entry_pdf.py`）列入白名单；本轮无动作。若未来 PDF 链迁 Rust，另立任务。

## 4 Rust 侧等价能力／测试核对表

| 脚本 | 现有 Rust 模块／CLI／测试 | 缺口与判断 |
| ---- | ---- | ---- |
| 013 `gnd_triage` | `sep-core/src/checks/terms.rs:592` 消费最新 `gnd-triage-*.tsv`；测试 `latest_ledger_picks_latest_by_date_suffix`、`person_terminal_gnd_none_and_reject_ledgers` 等 | 无分诊规则实现；仅需消费结果 → snapshot |
| 039 `migrate_en_patches` | `yuanwen::patches` 解析／准入／CHECK 及 20 单测；`sep check en-patches` | 无 `--refresh`／INDEX 写回 → migrate-sep |
| 044 `b0_scan_all` | `checks::en_integrity`（16 测）、`checks::fidelity`（16 测）、`sep convert all`／`check en-integrity`／`check fidelity` | 无 B0 十谓词 → snapshot（若契约要求可另议 Rust 检查） |
| 058 `term_collision_notes` | `termbase::relations::run`＋8 测；`termbase::tbx` 解析测试 | 无撞形记录体例／未留痕组检查 → rust-test |
| 059 `recheck` | `checks::summary`（14 测）、`checks::mulu`（4 测）；`sep check summary`／`mulu` | 无 P1–P8／P11a/b／P13／P14 → migrate-sep |
| 060 `nonlatin_scan` | `checks::cite`（6 测，译文引文锁定）、`checks::citation_overlap`（4 测，Q 台账） | 无 yuanwen 语种摸底 → snapshot |
| 062 `phase12` | 组成命令齐备：`sep fetch`、`sep convert all`、`sep check en-patches`、`sep check fidelity`、`sep check en-integrity`、`sep assemble roundtrip/page`、`sep progress` | 无统一编排／报告，且依赖已删 → migrate-sep（或改 SOP 命令链） |
| 070 `t013_check` | 无 | 一次性 spec-local → snapshot |
| 073 `citations_ledger` | `checks::citation_overlap`（4 测）、`checks::cite`（6 测） | 无 scan/build/mirror/check → migrate-sep |
| 073 `d7_check` | `termbase::relations::run`＋8 测；`sep termbase relations` | 无 D7 双向闭包测试 → rust-test |
| 073 `p11_reclass` | 无；`checks::summary::alias_fragments` 不等价 | 一次性证据 → snapshot |
| 073 `p11_triage` | 无；`checks::summary::alias_fragments` 不等价 | 一次性证据 → snapshot |
| 078 `audit` | 无；独立标准库审计器与规则库 | 无持续需求 → snapshot |
| 035 `entry_pdf` | 无；PDF 链按 ADR-0107 §5 豁免 | 不迁移 → exempt-pdf |

## 5 风险、冲突与需主会话／用户裁定的点

1. **活跃 SOP 的 `phase12`（高）**：SOP 仍写月一次／上游批量修订后本地运行 `phase12.py --fetch`，但脚本依赖的 Python 工具已被 A3.1 删除，当前不可执行；同时 Rust 无单一编排命令。需裁定：新增 `sep` 编排子命令、改写 SOP 为 `sep` 命令链，还是退役阶段 1.2 流程并登记历史豁免。此项会触达活跃 SOP 与可能新增 CLI 面。
2. **规范性规则／契约文档改写（高，逐项需确认）**：
   - `rules/01-repository-structure.md:106`（recheck 机检命令）
   - `rules/03-terminology.md:104`（d7_check 机器核对）
   - `rules/05/patches.md:22`（migrate_en_patches `--refresh`）
   - `baseline/en-template/template-contract.md:51`（B0 判官）
   - `baseline/termbase/terms.tpl.md:11`＋`zh/shu-yu-biao.md:11`（撞形记录机检）
   - `baseline/citations/README.md:5,14`（citations_ledger 与 nonlatin_scan）
   - `.github/SECURITY.md:30`（CodeQL 误报登记中的脚本路径）
   - `specs/062` spec／sop 与 `specs/063` 的 phase12 命令引用
   - `specs/078` spec.md:39,97（可独立复跑验收）
   以上改动涉及公共规则、baseline 契约或已完成检索/安全验收正文，建议主会话逐项呈用户确认；ADR 引用按 A3.5 历史豁免不改写。
3. **`b0_scan_all.snapshot` 与规范契约的冲突（中）**：`template-contract.md:51` 仍把该脚本列为 B0 判官；若用户要求规范契约继续有可执行判官，需另立 Rust B0 十谓词测试/检查（当前无实现），否则需在契约中注明“历史冻结判官＋结果快照”或登记豁免。
4. **把检查写成 Rust 测试的耦合风险（中）**：`d7_check`（27/50/251/336 行及 rules/03 表）与 `term_collision_notes`（TBX 撞形记录体例）若改为 Rust 测试，会读取 `specs/073/results/*` 或 `baseline/termbase/*.tbx` 等仓内数据；需确认测试策略允许这种仓库数据耦合（现有 `golden.rs` 读仓库数据的先例存在）。若不接受，分别回退为 snapshot＋规则指针改写。
5. **`audit.py` 验收冲突（中）**：078 spec 明确写“可独立复跑”；转 snapshot 需要把 078 状态/验收标为历史结果快照，属于对已完成 spec 的重新定性，需用户确认。若要求未来持续安全审计，需另立任务（非 A3.6 范围）。
6. **`citations_ledger` 的活跃数据面（中）**：`baseline/citations/README.md` 标明 B3 尚有 editorial 23 待核，台账仍是活跃正本；迁 `sep` 时须保留 `citations.json` 自动字段刷新不覆盖人工字段的纪律，并同步更新 `generated_by` 与镜像头部。历史脚本 `f2_candidates.py:99` 导入 `citations_ledger.lang_of`，若删除 Python 会影响历史脚本可读性，需保留冻结副本或接受历史脚本不可运行。
7. **`migrate_en_patches` 再生语义（中）**：需确认 Rust `--refresh` 是否要求与 Python 逐字节一致（含 patch 规范化、created/origin 保留、INDEX `generated_at` 之外字段）；同时要更新 Rust 自身报错文案（`patches.rs:199,239`），否则运行期仍指引用户跑 Python 脚本。
8. **“14 件”口径（低）**：任务书／tasks 的“14 件”应统一为“13 活跃＋1 PDF 豁免＝14 特殊件，另 446 历史”；建议主会话修正 `tasks.md`／执行记录措辞（本任务未改）。
9. **并行工作树风险（中）**：本次分析期间工作树有并行 A3.5 修改（rules／AGENTS 等）及未跟踪的 A3.7 产物；本报告行号基于当前工作树（2026-12-16），提交前须复核行号与文件状态，且不得把并行修改一并提交。
10. **A3.8 防复发门衔接**：`sep check python-zero` 的“活跃文档 python 引用 0”会覆盖本报告列出的活跃引用；落地时需按本表逐条清理或登记豁免，并确保 035 PDF 链、历史 specs `.py`（460 件及生成器自身口径）、ADR／历史 results 白名单不被误判。A3.7 已提示 `bin/a3_7_manifest.py` 的自指处理需在 A3.8 白名单体现。

## 6 复核命令（只读）

```bash
# 1. 清单与分类对账
git ls-files 'specs/**/*.py' | wc -l                        # 460
cut -f6 specs/073-residual-consolidation/results/py-history-manifest.tsv | tail -n +2 | sort | uniq -c
ls specs/073-residual-consolidation/results/a3-6-specs-scripts.tsv
awk -F'\t' '{print NF}' specs/073-residual-consolidation/results/a3-6-specs-scripts.tsv | sort | uniq -c  # 全部 8 列

# 2. 本表 14 行与 manifest 逐项对齐
diff <(tail -n +2 specs/073-residual-consolidation/results/a3-6-specs-scripts.tsv | cut -f1 | grep -v 'specs/035-entry-pdf' | sort) \
     <(awk -F'\t' '$6=="active-a3-6"{print $1}' specs/073-residual-consolidation/results/py-history-manifest.tsv | sort)
# 输出应为空；并确认 TSV 中 035-entry-pdf 一行为 exempt-pdf

# 3. 推荐计数
tail -n +2 specs/073-residual-consolidation/results/a3-6-specs-scripts.tsv | cut -f6 | sort | uniq -c
# 期望：4 migrate-sep、2 rust-test、7 snapshot、1 exempt-pdf

# 4. 关键活跃引用抽查
rg -n "gnd_triage|migrate_en_patches|b0_scan_all|term_collision_notes|recheck\.py|nonlatin_scan|phase12\.py|t013_check|citations_ledger|d7_check|p11_triage|p11_reclass|entry_pdf|audit\.py" \
  rules AGENTS.md CONTRIBUTING.md baseline tools sep-core/src .github tasks specs \
  -g '*.md' -g '*.yml' -g '*.rs' -g '*.py' -g '!**/results/**' -g '!**/results-full/**' -g '!**/execution-log/**' -g '!**/execution-log.md' -g '!**/bin/**' -g '!rules/adr/**' -g '!**/target/**'

# 5. Rust 侧缺口与证据（只读）
./sep-core/target/release/sep.exe --help
./sep-core/target/release/sep.exe check en-patches --help
./sep-core/target/release/sep.exe check summary --help
./sep-core/target/release/sep.exe check mulu --help
./sep-core/target/release/sep.exe check citation-overlap --help
./sep-core/target/release/sep.exe audit cite --help
./sep-core/target/release/sep.exe termbase relations --help
rg -n "#\[test\]|fn [a-z0-9_]+\(" sep-core/src/yuanwen/patches.rs sep-core/src/checks/summary.rs sep-core/src/checks/mulu.rs sep-core/src/checks/citation_overlap.rs sep-core/src/checks/cite.rs sep-core/src/termbase/relations.rs

# 6. 历史引用不改写的边界（示例）
rg -n "gnd_triage|migrate_en_patches|b0_scan_all|term_collision_notes|recheck\.py|nonlatin_scan|phase12\.py|t013_check|citations_ledger|d7_check|p11_triage|p11_reclass|entry_pdf|audit\.py" \
  specs -g '**/results/**' -g '**/results-full/**' -g '**/execution-log/**' -g '**/execution-log.md'
```

## 7 局限与未做事项

- 仅做只读分析：未运行任何被分析 Python 脚本（因此未验证脚本当前是否可在本机跑通；已由依赖是否存在于磁盘与源码入口判定 `phase12`、`b0_scan_all`、`term_collision_notes` 的失效／陈旧状态）；未运行 `cargo test`、`sep check --all` 或 `sep` 业务子命令，仅读取 `--help` 与源码。
- 历史引用按粗粒度 `rg` 统计（含本 spec 的 results／任务书及生成物自身），仅用于说明“历史记录仍存在且按 A3.5 不改写”；未逐条审计所有历史 results 文件中的路径引用。ADR 引用按 A3.5 历史豁免统一未列入 `active_refs`。
- 工作树存在并行会话未提交修改（`git status` 可见 rules／AGENTS／tasks 等修改及 A3.7 未跟踪产物）；本报告的行号与引用语境按当前工作树取值，提交前应由主会话复核并在统一工作树上重新定位。
- 本报告只给出推荐与后续动作，未实际修改 `rules/`、`baseline/`、`specs/` 既有文档或 `sep-core` 源码；任何 `migrate-sep`／`rust-test` 方案均需主会话按 A3.6 后续单元实施并复跑门禁。
