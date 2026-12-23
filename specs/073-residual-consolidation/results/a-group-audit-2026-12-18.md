# 073 A 组全量复核与整改报告（2026-12-18）

- 复核范围：`tasks.md` 的 **A 组 43 单元**（A0、A1.1–A1.10、A2.1／2.2／2.2b／2.3／2.3b／2.4／2.5／2.5b／2.6／2.7／2.8／2.9、A3.0–A3.8、A4.1–A4.4、A5.1–A5.7），另抽查 A0.0、A0.0b、A0b、A0c、A2.3c。
- 基点：复核基点 `HEAD 01f555a8c`；整改落地于 `HEAD a79bd28cc`（并行会话 B3.1／080 提交 `520d1f4d4`、`56d9be270`、`fe3091af4`、`a79bd28cc` 已入 `main`）＋本任务改动。复核结论：计数口径 **A 42／43（仅 A4.3 等日历）、合计 70／119**；全部复核发现已按用户批准的最佳方案整改。
- 联网复核（2026-12-18）：
  - `curl -sS -L https://plato.stanford.edu/entries/pseudo-scotus/` → HTTP 200（110,725 B），页面 `First published Thu Dec 10, 2026`，与 `tasks/p/pseudo-scotus.json` 的 `pubinfo_date=Dec 10, 2026` 与上游包一致；用 WebFetch 复核标题 `Pseudo-Scotus`、作者 Boaz Faraday Schuman。
  - `curl -sS -L https://plato.stanford.edu/entries/understanding/` → HTTP 200（168,438 B），`First published Thu May 6, 2021; substantive revision Wed Dec 9, 2026`，支持 `understanding` 包内 `local.js` 属于当前上游包内文件、应纳入 bundle。
  - `gh release view v0.1.0 --json tagName,assets,publishedAt`：tag `v0.1.0`，`publishedAt 2026-12-16T07:15:32Z`，附件 `sep`（12,917,280 B）、`sep-core.spdx.json`（881,064 B）、`SHA256SUMS`（179 B）齐全（A4.2）。
  - `gh run list`／`gh run view`：`HEAD 01f555a8c` 的 checks run `50186661739` success（2026-12-17T23:49:25Z→23:54:05Z，4m40s），Rust run `50186661728` success（23:49:25Z→23:59:29Z），format run `50186661733` success（23:49:25Z→23:52:29Z），Scorecard／sonar／CodeQL 均 success；`76b3c7f07` 的 checks run `50161453556` success（21:26:07Z→21:31:57Z，5m50s），对基线 run `50056105489` 5m34s 为 +4.8%（A3.4 ≤＋20%）。

## 1 复核发现与整改（逐项）

| # | 发现（复核时状态） | 处置（已执行） | 验证 |
| ---- | ---- | ---- | ---- |
| 1 | **A5.6 未真正收口**：1,876 个任务全部仍带旧字段 `zh_doc`；`art-ethical-value`／`taxation` 缺 `zh_docs`、`scope_files`，`pseudo-scotus` 缺 `scope_files`；`--drop-legacy` 留给 A3.2 后但未执行（原 Python 脚本已冻结） | 在 Rust `task.rs` 实现 `sep task backfill-fields [--go] [--drop-legacy]`（字段回填＋旧字段移除；保持键序、`Ctx::save_task` 原子写）；`task::create` 改为只写 `zh_docs`＋`scope_files`；`taskfile`／`academic`／`backfill` 全部改读 `zh_docs[0]`；对 9 个学术夹具任务 JSON 更新 `zh_docs`；执行 `--go --drop-legacy` 覆盖 1,876 任务 | `changed=1876/written=1876`；全 1,876 任务 `zh_docs`＋`scope_files` 齐备、`zh_doc` 0 残留；幂等复跑 `changed=0`；`sep check taskfile --strict` 绿；`task`／`taskfile`／`academic`／`backfill` 测试全绿；新增 `a_group_evidence.rs` A5.6 测试 |
| 2 | **A5.2 bundle 漂移**：`sep catalog bundle --check` exit 1，changed `[pseudo-scotus, social-procedures, understanding]`；`catalog.json` 1,876 项中 `pseudo-scotus` bundle=null、`bundles.json` 1,875 个；报告仍为 1,873 | 联网复核上游 `pseudo-scotus`／`understanding` 条目后执行 Rust `sep catalog bundle --write`；重建 `baseline/catalog.json` bundle 与 `baseline/bundles.json` 投影；报告补“2026-12-18 复核整改”注记 | `sep catalog bundle --check --json`：`checked=1876`、`changed=[]`、`missing_package=[]`；`catalog.items=1876`、`bundles.bundles=1876`；新增 `a_group_evidence.rs` A5.2 投影一致测试 |
| 3 | **A5.1 证据 TSV 被覆写**：`supplement-ledger-gap.tsv` 的 verdict/action 被 `926c2abfe`（标题仅“修 LF”）在 apply 后重跑 triage 覆盖为 77 行全 `误判`；与报告 72／5／0 矛盾（`entries.json` 结果本身仍正确：77 路径在 `files[]`、5 `orphan_retained`） | 从 `50cf00845` 恢复正确 TSV 内容并统一 LF（72 闭包补抓／5 上游残留／0 误判）；冻结 Python triage 脚本不再重跑；在 `a5-1-report.md` 记整改说明；新增 `a_group_evidence.rs` A5.1 测试校验分布及 entries 对应关系 | TSV 77 数据行，verdict 计数 72／5；`a_group_evidence` 4 例全绿 |
| 4 | **A1.5／A1.6 证据文件漂移**：后续无关提交 `6c9a5153b` 覆盖 `anchor-map.tsv`／`domain-draft.tsv`，删掉 `Mīmāṃsā`、`Sittlichkeit` 两键；anchor-map 9,166 行（rebuild 3,591）、domain 9,242 行，与报告 9,244／3,593／8,940 不符 | 恢复 `628cce74a` 原始证据文件并与报告对齐；在 `a1-5-6-report.md` 补整改注记；新增 `a_group_evidence.rs` A1.5／A1.6 基线测试 | 恢复后 anchor-map 9,168 数据行（valid 3,747／parsed 1,828／rebuild 3,593）＋anchor-none 76＝9,244；domain-draft 9,244 行（domained 8,940／undetermined 304）；测试绿 |
| 5 | **A2.8 记录口径冲突**：`tasks.md` 勾选并计入完成；`ADR-0126` 写“冻结退役关闭（非迁移完成）”；但 `ren-wu-shu-073.md` 与 `spec.md` 仍写“留项／不计完成”，任务书 A 组状态字样整体未回填 | 以 ADR-0126 统一记录：`ren-wu-shu-073.md` A2.8 验收行与 A0.0／A1／A2／A3／A4／A5 状态回填；`spec.md` T037 行改“冻结退役关闭（ADR-0126）”；A3.6 证据指针补最终表与边界 | `rg` 复核 `spec.md`／`ren-wu-shu-073.md` 已无 A2.8“不计完成”的现行口径；`tasks.md` 计数保持 A 42／43 |
| 6 | **A3.7／A3.8 生成器白名单不一致**：`git ls-files 'specs/**/*.py'`=464、manifest=463，唯一差额 `a3_7_manifest.py`；`python_zero.rs` 硬编码 `GENERATOR` 放行，违反“`specs/**/*.py` ⊆ 冻结清单”与 R8.4 字面；生成器仍是仓内 Python | 新建 Rust 模块 `checks/py_manifest.rs`，提供 `sep audit py-manifest [--write] [--out]`（与旧 Python 输出逐字节一致：463 行／`identical=true`）；`git rm specs/073-residual-consolidation/bin/a3_7_manifest.py`；`python_zero.rs` 移除 `GENERATOR` 白名单与测试项；更新 `rules/05/tools.md`、`rules/05/rust-engineering.md` R8.4、a3-7／a3-8 报告 | `git ls-files 'specs/**/*.py'`=463＝manifest 463；`sep audit py-manifest --check` 绿；`sep check python-zero`：`specs_py=463`、`manifest_paths=463`、`outside=[]`、`active_ref_hits=[]`、`ok=true`；`py_manifest` 4 单测绿 |
| 7 | **低级证据口径**：A3.4 报告未落实际 CI run 号／时长；A1.8 tasks 行仍写 1,873（现盘 1,875）；A3.6 旧报告/表未指向最终处置 | `a3-4-report.md` 回填 CI run `50161453556`（5m50s vs 基线 5m34s，+4.8%）及 `01f555a8c` 各 run；`tasks.md` A1.8 行与 `a1-8-wave-ledger.md` 补 2026-12-09 重钉 1,875 注记；`a3-6-report.md` 补收口注记与最终表指针；`ren-wu-shu-073.md` A3.6 证据列更新 | 文件对照见各报告；`a3-6-profile` 边界已显式登记（`W_B3_LEDGER`、citations 316 vs 314 两候选待 B3 人工定性） |

连带同步：本轮 A5.6 字段迁移改写了 `tasks/h/habermas.json`，随之更新 `specs/064-flow-spec-audit/results/t174-archive-template.json` 的归档 sha256（`sep check v2-checks` 绿）；并行 B3.1 归一化后 `tools/golden/cases/check_pairs/expected.json` 与 `check_math/expected.json` 按当前输出重录，`sep golden --all` 53/53（两例非 A 组缺陷，属基线同步）。

## 2 复核通过项（未改动）

- A0（handoff-gate-074.md，7 条件与签注）；A1.1–A1.4、A1.7、A1.9、A1.10（数据核对：relations `docs=1889`／TSV 321,079 数据行、basis-tier 9,244 四档 1,622／270／5,375／1,977、058 对账 1,446、adoption 1,622 三态 pair 842／en-only 6／cn-only 57／tw-only 13／none 704、anchor 五样本、subject-field 5／36／36）；A2.1–A2.7、A2.9 证据与当前工具面一致；A3.0–A3.3、A3.5、A4.1、A4.2、A4.4、A5.3–A5.5、A5.7 通过（A4.2 release 附件与校验见联网复核）。
- A4.3 仍为剩余：`results/netbuild-*.md` 不存在，0／4，等日历；A 组仅此 1 项未完成。

## 3 整改后复跑（2026-12-18）

- `sep check --all --json`：**27/27** 全绿（`failed=0`，`elapsed_ms=107523`），含 `taskfile`／`academic`／`python-zero`／`en-patches`／`fidelity`／`en-integrity`／`v2-checks`。
- `sep golden --all --json`：**53/53**（`cases=53`、`passed=53`、`failed=0`）。
- `cargo test --locked`：**1,194** 例全绿（lib 1,167＋集成 27；0 failed／ignored），含 `task::tests::backfill_fields_populates_scope_and_drops_legacy` 与 `tests/a_group_evidence.rs` 4 例；`cargo fmt --check` 与 `cargo clippy --locked --all-targets -- -D warnings -D unsafe_code` 均通过。
- 定点复核：`sep audit py-manifest --check`：463 行、`identical=true`；`sep check python-zero`：`specs_py=463`、`manifest_paths=463`、`specs_py_outside_frozen=[]`、`active_ref_hits=[]`、`ok=true`；`sep catalog bundle --check`：`checked=1876`、`changed=[]`、`missing_package=[]`；`sep task backfill-fields` 幂等复跑 `changed=0`。
- 提交：本整改随本轮提交推入 `main`（只含本任务文件；并行会话已先行提交 B3.1／080 改动；`a3_7_manifest.py` 的删除已由并行提交 `fe3091af4` 随其 rustfmt 提交入库，本整改保持该删除并补齐其余改动）。

## 4 结论

A 组 43 单元中 42 项按记录完成（仅 A4.3 余日历）；本轮 7 项复核发现全部关闭，并连带同步归档模板 sha256 与两例 golden 期望；新增/修改的 Rust 命令与测试将 A5.1／A5.2／A5.6／A3.7／A3.8 的防复发约束固化。未再发现未处置的 A 组验收缺陷；已披露边界（A3.6 phase12 B 族账本、citations build 候选、A4.3 日历）保持显式登记。

## 2026-12-19 复核注记

不改上文 2026-12-18 原结论，只记 2026-12-19 状态复核：

- **A0b 当前失败**：壳站 `站点部署` 自 2026-12-16 23:59 起连续 6 次 schedule 运行失败（`49936973745`／`49986278194`／`50057958873`／`50167801348`／`50230572802`／`50296656380`），失败步为 build 的 `sep-site-tools linkcheck public`：`pages=7392 links=869040 broken=36 ignored=3`（A1 修复中）；最后一次成功为 12-16 17:08 run `49855217287`（zh 0 残留、en 129 页仅报告）。历史 12-08／09 验收见 `trigger-chain-test.md` 快照，A0c 链机制本身正常。
- **A0.0b 台账 205**：`tool-inventory.json` 由 197 补全至 **205**（补 8 个早期删除历史路径；盘上 `tools/*.py` 0 件，`counts.deleted=205`、`refresh.deleted_entries=205`）；见 `a0-0b-report.md`。
- **A2.3c 当前 197**：全 en 单反斜杠转义 `\<` 197／`\>` 197，覆盖 **47 件**（2026-12-18 实测；旧 189／43 为 12-13 快照）；notes.html 基线 19 处／9 件中，13 处旧相对链接已由转换器修复重生成（当前相对残留 0），6 处 SEP 外部绝对链接保留；见 `a2-3c-report.md`“2026-12-19 复核整改”。
- **A4.3 仍 0／4**：`results/netbuild-*.md` 仍不存在，等日历；A 组计数仍 **42／43**（A4.3 为唯一剩余）。

## 2026-12-19 整改完成复核（同日收尾）

- **A0b 恢复完成**：主仓 `cfbede400`（转换器 notes 锚点／归档 fragment／builder 配套修复）与壳仓 `f428721`（builder 继承非标题与宽松标题键、`tools/linkcheck-ignore.txt` 25 条上游死锚、deploy G29 根级扫描）已推送；壳仓部署 run **50439295205 success**（2026-12-19T03:44:24Z，`f428721`；linkcheck `broken=0 ignored=29`，zh 硬门 G29 通过）、quality run **50439295170 success**；随后 sync 提交 `a7e9574b1` 部署 run 50454219347 亦 success。
- **36 断锚闭环**：25 个唯一上游死锚（26 次出现）逐条豁免＋勘误 §二十七；3 处 notes 子锚点映射、2 处归档 URL 带旧 fragment、3 处非标题 id、2 处标题键失配由转换器／builder 修复；本地重建 `pages=7392 links=… broken=0 ignored=29`，G29 中文根级范围扫描 `pages=2471 pages_with_artifacts=0`（en 报告 2451 页／97 页残留，不阻断）。
- **A0.0b／A2.3c**：205 台账与 `a0-0b-report.md`、A2.3c 历史快照／197 复核节已入 `cfbede400`；main CI `cfbede400` 六工作流与 `6f57726b7`（`.gitattributes` 恢复 `eol=lf`，修 Windows CI source-drift）六工作流均 success；`sep check --all` 28/28（2026-12-19，新增 `toc-titles` 门）。
