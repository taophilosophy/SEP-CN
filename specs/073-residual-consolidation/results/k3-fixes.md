# 073-K3 缺陷修复报告（第一批，2026-12-28）

- 任务：073-K3——K1 确认缺陷逐处“修前红、修后绿”修复并附回归测试（K1 基线 206 条 `CONFIRMED_DEFECT`）。
- 批次一范围：用户 2026-12-28 批准至多 7 个子代理；按文件所有权切分 7 个互不重叠切片，共修复 **33 条**（high 19 全清、medium 11、low 3）。**第二批（medium 104 条）见 §6：修复 103 条、1 条 C-18 回退待裁；两批合计 FIXED 136／206，余 70 条（medium 1＝C-18／low 69）；073 计数保持 124 单元／81 完成／43 剩余。**
- 方法：各子代理只改自己清单内的文件、写报告至 `state/k3/k3-1.md`–`k3-7.md`（工作区草稿，未入库）；主代理统一补齐跨文件接线（`cli/check.rs`、`cli/mod.rs` 帮助文本）、编译、`cargo fmt`、全量测试、clippy、deny、本地门禁复核并提交。
- 产物：本文件；`results/k1-findings.tsv` 中 33 条状态转 `FIXED`；回归测试清单见 §3。

## 1 逐切片与逐条结论

| 切片 | findings（均 fixed） | 修改文件 | 新增测试数 |
| ---- | ---- | ---- | ----: |
| k3-1 | A-01、A-02、A-06 | `checks/fidelity.rs`、`checks/en_lint.rs` | 4 |
| k3-2 | B-01、B-03、B-34、B-62、B-63 | `checks/math.rs`、`checks/render_artifacts.rs`、`checks/term_pool.rs` | 12 |
| k3-3 | B-64、B-65、B-72、B-73、B-25、B-26 | `checks/terms.rs`、`golden.rs`、`checks/py_manifest.rs` | 6 |
| k3-4 | C-01、C-02、C-12、C-13、C-15 | `backfill.rs`、`termbase/{extract,prescreen,harvest,flow}.rs` | 6 |
| k3-5 | C-40、D-01、D-02 | `compare.rs`、`fetch/entry.rs`、`fetch.rs` | 10 |
| k3-6 | D-03、D-04、E-01、E-02 | `phase12.rs`、`assembly/codec.rs`、`.github/workflows/en-roundtrip.yml` | 8（E-02 无 Rust 单测，见下） |
| k3-7 | A-08、A-09、A-22、A-04、A-05、A-10、A-26 | `checks/images.rs`、`checks/clean.rs`、`checks/logic.rs` | 10 |
| **合计** | **33** | 24 个生产/测试与配置文件 | **56** |

### 1.1 高优先项（19 条，全部覆盖）

| ID | 位置 | 修复摘要 | 回归测试 |
| ---- | ---- | ---- | ---- |
| A-01 | `checks/fidelity.rs` | `load_baseline` 改 `Result`；缺台账／坏 JSON／缺 `entries` → `EXIT_DATA_ERROR`＋`E_DATA`；全部受检件无基线（含空表）在 `--gate` 下判红，非 gate 只报告；`--dump` 不依赖 baseline | `missing_or_invalid_baseline_is_data_error`、`empty_baseline_with_entries_blocks_gate` |
| A-02 | `checks/en_lint.rs` | `lint_slugs` 的 `failed` 直接取 `env.exit_code != EXIT_OK`，与 `run()` 同一 pass 判据（含 `anchors_missing`） | `lint_slugs_fails_on_missing_anchor` |
| B-01 | `checks/math.rs` | baseline 缺失 → `EXIT_INPUT_MISSING`；坏 JSON／缺 `entries` → `EXIT_DATA_ERROR`，不再静默 OK | `missing_baseline_is_input_missing`、`invalid_baseline_json_is_data_error`、`empty_entries_is_data_error` |
| B-34 | `checks/render_artifacts.rs` | 取消隐式 `.vitepress/dist` 默认；无 `--dir`／目录缺失／空目录（含被 exclude 排空）均 fail-closed；新增门禁入口 `run`；主代理将 `cli/check.rs` 接线切到 `run` 并同步帮助文本 | `missing_dir_reports_error_instead_of_empty_pass`、`default_dir_requires_explicit_dir_flag`、`empty_dir_is_error_not_green`、`run_maps_input_errors_and_clean_scan_ok` |
| B-62 | `checks/term_pool.rs` | 候选池坏 JSON／缺 `candidates` 数组 → `EXIT_DATA_ERROR`；显式空数组仍合法 | `invalid_pool_json_reports_data_error`、`pool_missing_candidates_array_reports_data_error` |
| B-64 | `checks/terms.rs` | 登记册缺失/不可读 → `EXIT_INPUT_MISSING`＋`E_INPUT_MISSING`，不再空表通过 | `missing_registry_is_input_missing_not_green` |
| B-72 | `golden.rs` | 拒绝所有 `--root`／`--root=…` 形式；用 clap 解析后的 `command` 判定递归（`Golden`／`Check --all`／`Check golden`） | `replay_rejects_root_equals_and_parsed_recursion` |
| C-01 | `backfill.rs` | 删除硬编码 `gate_names`，判据改由 `rules/pipeline.json` 按节点 `criteria` 驱动；补接 `errata_check`（只取 `errata-apply` issue）；缺失/非法配置显式报错；未知判据 fail | `backfill::tests::rv01_uses_pipeline_criteria_and_runs_errata_check` |
| C-02 | `termbase/extract.rs` | `run_check --idempotent` 差异窗口改用 `safe_slice` 按 UTF-8 边界对齐，中文 TBX 不再 panic | `check_idempotent_slices_chinese_diff_on_char_boundary` |
| C-12 | `termbase/prescreen.rs` | 候选池坏 JSON／缺 `candidates` → `EXIT_DATA_ERROR` 且不写盘；manifest 与池写盘改原子写并传播错误 | `invalid_pool_json_or_missing_candidates_errors_without_overwrite`、`pool_write_failure_returns_data_error` |
| C-13 | `termbase/harvest.rs` | 空池仅在文件不存在时创建；存在但读/解析失败或缺 `candidates` → `EXIT_DATA_ERROR`，不覆盖旧池 | `invalid_or_candidate_missing_pool_errors_without_overwrite` |
| C-15 | `termbase/flow.rs` | 三份写盘改原子写并检查错误；失败返回 `EXIT_DATA_ERROR`，data 记 `wrote=false`、`written`、`failed` | `write_failure_returns_data_error_and_lists_written_files` |
| C-40 | `compare.rs` | `--html` 路径先校验存在/可读，空内容拒绝比较；失败返回退出码 2 且不写 changes | `compare_slug_missing_html_input_is_error_not_all_removed`、`compare_slug_empty_html_input_is_error_not_all_removed` |
| D-01 | `fetch/entry.rs` | 新增 `try_load`：缺账／坏 JSON／缺 `entries` → 硬错；`load` 置毒，`fetch_one` 在建目录/联网前拒绝，`upsert` 拒绝覆盖损坏账本 | `corrupt_baseline_is_rejected_and_ledger_preserved`、`poisoned_baseline_load_refuses_upsert`、`missing_baseline_try_load_is_error_and_creates_nothing`、`fetch_one_aborts_before_network_when_baseline_unreadable` |
| D-02 | `fetch.rs` | catalog 写入前校验规模（items ≥1500、aliases ≥500）；旧基线缺失/损坏拒绝写回；原子写＋`.bak` 备份＋回读比对，失败传播 | `catalog_parse_guard_rejects_empty_and_shrunken_results`、`load_catalog_baseline_rejects_missing_corrupt_and_itemless`、`write_catalog_baseline_backs_up_old_and_replaces_atomically`、`write_catalog_baseline_propagates_replace_failure_and_cleans_tmp` |
| D-03 | `phase12.rs` | `--no-write` 与默认抓取互斥：同时出现返回 `EXIT_INPUT_MISSING`／`E_INPUT`，不触碰任何文件 | `no_write_with_fetch_fails_without_touching_tree` |
| D-04 | `phase12.rs` | `ok` 纳入 fetch、patches、B3 重建退出码；任一步失败 → `ok=false`、`EXIT_VIOLATION` | `fetch_failure_marks_run_not_ok`、`rebuild_b3_failure_marks_run_not_ok`、`compute_ok_requires_all_step_exits_ok` |
| E-01 | `assembly/codec.rs` | 字典哈希改流式并与旧序列化等价；`unpack_pool` 强制校验 `dict_sha256`；`write_retry` 原子化；`repack_pools` 两阶段回验＋临时文件 fsync＋备份回滚提交 | `dict_sha256_matches_legacy_value_serialization`、`unpack_pool_rejects_dict_sha256_mismatch`、`repack_pools_rejects_stale_pool_and_keeps_files_untouched`、`repack_pools_rewrites_consistent_dict_and_pools` |
| E-02 | `.github/workflows/en-roundtrip.yml` | 去掉关键检查 `\|\| true`；divergence/assemble/page/drift 校验 JSON 字段与退出码一致性，失败置 `ok=0`；broken issue 条件纳入全步骤 | 工作流无 Rust 单测；已做 YAML 解析、`bash -n`、真实基线 `jq` 谓词校验 |

### 1.2 本轮同时修复的中低优先项（14 条）

| ID | 级别 | 位置 | 修复摘要 | 回归测试 |
| ---- | ---- | ---- | ---- | ---- |
| A-06 | medium | `checks/en_lint.rs` | `html-purity` 改 `literal_tag_spans` 整行扫描，逐个核对白名单标签；同一行仍只报一条 | `html_purity_checks_every_tag_on_line` |
| B-03 | medium | `checks/math.rs` | 指定 slug 未命中 → `EXIT_INPUT_MISSING`；无任何可检条目 → `EXIT_DATA_ERROR` | `unknown_slug_is_input_missing_but_known_slug_checked` |
| B-25 | medium | `checks/py_manifest.rs` | `cleandoc` 按字符而非字节计算缩进与切片，避免全角空格混用 panic | `cleandoc_margin_is_character_based_with_fullwidth_indent` |
| B-26 | low | `checks/py_manifest.rs` | `git log` 加 `-z` 并解析 token，非 ASCII 路径不再被 quotepath 转义漏计 | `last_change_dates_handles_non_ascii_paths` |
| B-63 | medium | `checks/term_pool.rs` | manifest 成为必需事实源：找不到 `prescreen-*.json` → `EXIT_INPUT_MISSING`；读失败／坏 JSON 显式报错，I2 不再跳过 | `missing_manifest_reports_input_missing`、`unreadable_or_invalid_manifest_is_reported` |
| B-65 | medium | `checks/terms.rs` | 人名表缺失/不可读 → `EXIT_INPUT_MISSING`＋`E_INPUT_MISSING` | `missing_person_table_is_input_missing_not_green` |
| B-73 | medium | `golden.rs` | `--all` 无活跃案例（空目录或全退役）→ `E_GOLDEN_EMPTY`／`EXIT_INPUT_MISSING`，不假绿 | `golden_all_with_empty_cases_dir_is_not_green` |
| A-04 | medium | `checks/logic.rs` | logic `--init` 合并旧 verdict/reviewer/note，按句文匹配；整文件内存序列化后原子替换；写失败返回 `EXIT_VIOLATION`＋`E_WRITE` | `logic_init_merges_old_verdicts_and_writes_hash`、`logic_init_reports_write_failure` |
| A-05 | medium | `checks/logic.rs` | 骨架写入 `text_sha256`（schema v2）；gate 校验哈希、逐条 `id/zh/loc` 对齐及覆盖率 100% | `logic_gate_flags_stale_skeleton_after_text_change`、`logic_gate_flags_legacy_skeleton_without_hash`、`logic_gate_flags_row_mismatch` |
| A-08 | medium | `checks/images.rs` | `SKIP_DIRS` 增加 `.mimosa`、`.screenshots`、`target`、`sep-core` | `walk_md_skips_cache_and_build_dirs` |
| A-09 | medium | `checks/clean.rs` | `SKIP_DIRS` 增加 `.mimosa` | `collect_skips_mimosa_tool_cache` |
| A-10 | medium | `checks/clean.rs` | `--include-site` 接线：补齐 `.vitepress/cache`、`cache-build`、`dist*`、`public/mathjax` 候选 | `cache_site_targets_require_include_site` |
| A-22 | low | `checks/clean.rs` | 删除循环过滤 `PROTECTED_PATHS`，strict 下报越界仍不删除 | `go_never_deletes_protected_targets` |
| A-26 | low | `checks/logic.rs` | 读取失败在任何写盘/gate 判定前返回 `EXIT_INPUT_MISSING`＋`E_READ`，保留旧骨架 | `logic_read_failure_is_explicit_and_preserves_skeleton` |
| 辅助 | — | `cli/check.rs`、`cli/mod.rs` | `render-artifacts` 切至 `run` 并更新 `--dir` 帮助；`phase12 --no-write` 帮助注明须与 `--no-fetch` 同用 | `render_artifacts::run` 单测已覆盖 |

## 2 主代理复核与测试修正

- 修复编译错误 2 处：`backfill.rs` 在 `for name in &gate` 循环内移动 `gate` 的借用冲突（改为 `gate.clone()` 返回）；`fetch/entry.rs` 测试 `unwrap_err` 需要 `BaselineState: Debug`（改为 `.err().expect(...)`）。
- 修正回归夹具 2 处（子代理初稿未真正命中旧缺陷）：
  1. A-02 `lint_slugs_fails_on_missing_anchor`：上游 HTML 路径按 `html/<slug>/index.html` 应为 `html/x/index.html`（原写 `html/b/index.html`，落为 `anchors_unverified` 而仍 pass）；修正后旧代码 `status=pass`，新代码 `fail`。
  2. C-02 `check_idempotent_slices_chinese_diff_on_char_boundary`：原夹具只改译文内容，重序列化与原始 TBX 仍逐字相同，`--idempotent` 不会差异；改为在长中文译法末尾注入未转义 `<`（解析后序列化转义为 `&lt;`，差异点位于汉字流中），旧代码切片落在多字节字符内 panic，新代码返回 `EXIT_VIOLATION` 且含 `check --idempotent`。
- 既有测试最小调整：B-73 两处 golden 既有测试增加活跃案例以避免空 active 新契约；B-64/65 `docs_fixture` 补空人名表；A-05 既有 `skeleton` 辅助函数参数同步；未删除任何既有断言。
- 主代理独立复核：全量测试、clippy、fmt、deny、本地 `sep check --all` 均见 §4。

## 3 回归测试清单（56 个新增测试）

- **k3-1（4）**：`checks::fidelity::tests::missing_or_invalid_baseline_is_data_error`、`checks::fidelity::tests::empty_baseline_with_entries_blocks_gate`、`checks::en_lint::tests::lint_slugs_fails_on_missing_anchor`、`checks::en_lint::tests::html_purity_checks_every_tag_on_line`
- **k3-2（12）**：`checks::math::tests::{missing_baseline_is_input_missing, invalid_baseline_json_is_data_error, empty_entries_is_data_error, unknown_slug_is_input_missing_but_known_slug_checked}`、`checks::render_artifacts::tests::{missing_dir_reports_error_instead_of_empty_pass, default_dir_requires_explicit_dir_flag, empty_dir_is_error_not_green, run_maps_input_errors_and_clean_scan_ok}`、`checks::term_pool::tests::{invalid_pool_json_reports_data_error, pool_missing_candidates_array_reports_data_error, missing_manifest_reports_input_missing, unreadable_or_invalid_manifest_is_reported}`
- **k3-3（6）**：`checks::terms::tests::{missing_registry_is_input_missing_not_green, missing_person_table_is_input_missing_not_green}`、`checks::py_manifest::tests::{cleandoc_margin_is_character_based_with_fullwidth_indent, last_change_dates_handles_non_ascii_paths}`、`golden::tests::{golden_all_with_empty_cases_dir_is_not_green, replay_rejects_root_equals_and_parsed_recursion}`
- **k3-4（6）**：`backfill::tests::rv01_uses_pipeline_criteria_and_runs_errata_check`、`termbase::extract::tests::check_idempotent_slices_chinese_diff_on_char_boundary`、`termbase::prescreen::tests::{invalid_pool_json_or_missing_candidates_errors_without_overwrite, pool_write_failure_returns_data_error}`、`termbase::harvest::tests::invalid_or_candidate_missing_pool_errors_without_overwrite`、`termbase::flow::tests::write_failure_returns_data_error_and_lists_written_files`
- **k3-5（10）**：`compare::tests::{compare_slug_missing_html_input_is_error_not_all_removed, compare_slug_empty_html_input_is_error_not_all_removed}`、`fetch::entry::tests::{corrupt_baseline_is_rejected_and_ledger_preserved, poisoned_baseline_load_refuses_upsert, missing_baseline_try_load_is_error_and_creates_nothing, fetch_one_aborts_before_network_when_baseline_unreadable}`、`fetch::tests::{catalog_parse_guard_rejects_empty_and_shrunken_results, load_catalog_baseline_rejects_missing_corrupt_and_itemless, write_catalog_baseline_backs_up_old_and_replaces_atomically, write_catalog_baseline_propagates_replace_failure_and_cleans_tmp}`
- **k3-6（8）**：`phase12::tests::{no_write_with_fetch_fails_without_touching_tree, fetch_failure_marks_run_not_ok, rebuild_b3_failure_marks_run_not_ok, compute_ok_requires_all_step_exits_ok}`、`assembly::codec::tests::{dict_sha256_matches_legacy_value_serialization, unpack_pool_rejects_dict_sha256_mismatch, repack_pools_rejects_stale_pool_and_keeps_files_untouched, repack_pools_rewrites_consistent_dict_and_pools}`
- **k3-7（10）**：`checks::images::tests::walk_md_skips_cache_and_build_dirs`、`checks::clean::tests::{collect_skips_mimosa_tool_cache, go_never_deletes_protected_targets, cache_site_targets_require_include_site}`、`checks::logic::tests::{logic_init_merges_old_verdicts_and_writes_hash, logic_init_reports_write_failure, logic_gate_flags_stale_skeleton_after_text_change, logic_gate_flags_legacy_skeleton_without_hash, logic_gate_flags_row_mismatch, logic_read_failure_is_explicit_and_preserves_skeleton}`
- **E-02**：工作流无 Rust 单测；该切片报告记录了 YAML `safe_load`、全部 `run` 块 `bash -n` 与真实 `assembly-scan-all.json`／`page-scan-all.json` 的 `jq` 谓词核验。

## 4 验证记录

- `cargo fmt --all -- --check`：通过（先 `cargo fmt --all` 统一格式）。
- `cargo test --locked`：**1,416 通过／0 失败**（lib 1,380＋集成 36，含新增 56 个回归测试）。
- `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`：通过。
- `cargo deny check`：`advisories ok, bans ok, licenses ok, sources ok`。
- `sep check --all`（重编译 release 后）：**27／30**；红项 `layout`（`specs/**/.mimosa` 与 `specs/078.../results-full` 未登记子目录）、`junk`（根 `.screenshots` 未登记）、`golden`（仅 `check_junk` 因同一 `.screenshots`）——均为本地环境物，非本轮改动引入；其余 27 门全绿（含 `fidelity`、`terms`、`mathzh`、`term-concepts`、`golden` 其余案例）。
- `sep check term-concepts --since 2026-12-01`：missing 0；`sep termbase check --kind terms --idempotent`：通过（E4 撞形补记后）。
- 全量 `en-lint`（2,424 件分块跑）：issues 0、html-purity 0（A-06 未暴露存量违规）；既有 anchors_missing 4 处属存量，非本轮新增。
- 新增回归测试的“修前红”由各切片报告逐条记明；主代理对 A-02、C-02 两处夹具按旧行为重新校准（见 §2）。

## 5 跨文件与遗留事项

1. **C-01 历史事件复算**：代码已按 `rules/pipeline.json` 单一事实源执行并真正跑 `errata_check`；但 K1 建议的“对历史 backfill pass 事件按实际执行判据复算”涉及 `specs/052-mandatory-backfill/results/backfill-*.json` 与 journal 历史账，本批未改动，列为 K3 后续待裁项。
2. **B-63 暴露缺 prescreen manifest**：`specs/008-terminology-campaign/results/` 无 `prescreen-*.json`；修复后 `sep check term-pool` 按契约返回 `EXIT_INPUT_MISSING`（原先 `manifest:null` 假绿）。该门不在 `sep check --all` 矩阵中；恢复绿门需按 specs/050 重建 manifest（会改写池）或经用户裁定退役／另定，等待批准。
3. **A-05 存量骨架**：本地 `state/axis/*.logic.jsonl` 旧格式无 `text_sha256`；下次 `sep audit logic --gate` 会提示重跑 `--init`（新 init 自动合并旧 verdict/reviewer/note）。`state/` 为本地运行态，不入库。
4. **A-09 后续**：`clean --cache` 目前仍只覆盖根 `.mimosa` 与 `sep-core/.mimosa`；`specs/**/.mimosa` 等嵌套缓存未纳入清理候选（新增工作区观察，非本批 finding）。
5. **B-72／B-73 语义变化**：`golden --all` 在空目录／全退役时改判输入缺失（exit 2）；`check render-artifacts` 现要求显式 `--dir`，无 `--dir` 返回 `EXIT_INPUT_MISSING`（CI 两处调用均已带 `--dir`）。
6. **K3 尚未收口**：206 条 `CONFIRMED_DEFECT` 已修 33 条（high 19 全清），余 173 条（medium 104／low 69）待后续批次；`k1-findings.tsv` 状态分布：FIXED 33、CONFIRMED_DEFECT 173、ACCEPTED_RISK 8、FALSE_POSITIVE 5。

## 6 K3 第二批（medium 104 条，7 个子代理切片，2026-12-28）

- 范围：用户批准后按文件所有权切 7 片（每片 14–15 条、文件互不重叠；清单与报告归档于 `results/k3-b2/`，主代理整合记录 `results/k3-b2/MAIN-NOTES.md`）。
- 结果：**103 条 fixed，1 条 blocked（C-18 回退）**；新增 **144 个回归测试**（子代理 139＋主代理跨文件与补充 5；库测试 1,380→1,524，总计 1,560 通过）。

| 切片 | 分配 | fixed | blocked | 修改文件 | 新增测试 |
| ---- | ----: | ----: | ---- | ---- | ----: |
| k3b2-1 | 15 | 15（B-61 主代理接线） | 0 | checks/roundtrip_drift.rs、checks/stages.rs、checks/term_concepts.rs、http.rs、mech_audit.rs、registry_azsort.rs、term_pairing.rs、termbase/audit.rs、yuanwen/list.rs（＋checks/all.rs） | 21 |
| k3b2-2 | 14 | 14 | 0 | checks/style.rs、checks/v2.rs、fetch.rs、fetch/entry.rs、journal_migrate.rs、termbase/harvest.rs、termbase/tbx.rs | 25 |
| k3b2-3 | 15 | 15 | 0 | assembly/page_layout.rs、checks/pairs.rs、checks/render_artifacts.rs、checks/term_anchor.rs、cli/ops.rs、ledger.rs、parser.rs、task.rs、termbase/grade.rs | 20 |
| k3b2-4 | 15 | 14 | 1（C-18） | .github/workflows/create-pdf.yml、assembly/article.rs、backfill.rs、checks/citations_ledger.rs、checks/cite.rs、checks/divergence.rs、checks/punct.rs、checks/taskfile.rs、termbase/write.rs（relations.rs 回退） | 19 |
| k3b2-5 | 15 | 15（E-15 主代理补表） | 0 | .github/workflows/format.yml、checks/academic.rs、checks/doc_shape.rs、checks/math_zh.rs、checks/register.rs、checks/standards_table.rs、compare.rs、termbase/export.rs、yuanwen.rs（＋DEPENDENCIES.md、.markdownlint-cli2.jsonc） | 16 |
| k3b2-6 | 15 | 15（E-14 主代理同步本地配置） | 0 | .github/workflows/sonar.yml（未改）、assembly/article_ledger_extract.rs、catalog_snapshot.rs、checks/math.rs、checks/standard_monitor.rs、checks/tables_images.rs、convert_extract.rs、termbase/tbx_export.rs、xref.rs | 15 |
| k3b2-7 | 15 | 15 | 0 | assembly/ledger.rs、checks/{measure,python_zero,quotes,summary}.rs、summary_sync.rs、termbase/{inventory,render}.rs、yuanwen/patches.rs | 23 |
| **合计** | **104** | **103** | **1** | — | **139＋5＝144** |

- 主代理跨文件接线（3 条 blocked 收口＋关联遗留）：
  - **B-61**：`checks/all.rs` 的 `term-concepts` 门禁改 `strict=true`（真实库 missing 0）；`term_concepts.rs` 非 strict 时补显式告警。
  - **E-15**：`DEPENDENCIES.md` 更新 fancy-regex =0.22.0／tokio 1.55／roxmltree =0.21.3／sha2 0.11.3／ureq =3.6.0，补 base64 =0.23.1、sha1 =0.11.0 与 dev-dependency proptest。
  - **E-14**：`state/sonar-project.properties` 按 `sonar.yml` 同步（仅 e1–e5，删 Python 遗留键与 .vitepress 排除、注释整理；该文件被 /state 忽略，不入 git）。
  - **D-14**：`fetch/all.rs` 的 `flog`／`checkpoint` 改 `Result` 并传播 `E_LOG`，状态文件改原子写；新增 `flog_and_checkpoint_report_write_failures`。
  - **E-19**：`assembly/article.rs::flat_li` 与 `article_ledger_extract.rs::tree_nodes` 加 100 层深度上限与扁平化（测试 `flat_li_depth_is_bounded_and_flattened`、`tree_nodes_depth_is_bounded`）。
  - **B-16**：`backfill.rs` rv01 夹具改标准 7 列表头并断言命中真实 `上游错字`。
  - **E-04**：`.markdownlint-cli2.jsonc` 的 globs 负项与 ignores 增 `zh/SUMMARY.md`、`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`。
  - **E-12**：`yuanwen::check_all_with`＋CLI `convert check-all --allow-empty`；新增 `check_all_with_explicit_allow_empty_returns_ok`。
  - **B-29**：`backfill.rs` 改调 `quotes::scan_docs_checked`。
  - **A-09 后续**：`checks/clean.rs::run_cache` 枚举嵌套 `.mimosa`（受 `--include-mimosa` 控制，跳过冻结/语料/构建目录）；新增 `cache_nested_mimosa_requires_include_mimosa`。
- 用户 2026-12-28 批准的遗留收口：
  - **B-63**：回填 `specs/008-terminology-campaign/results/prescreen-2026-12-28.json`（11,267 条自动预筛键／13 类）；`sep check term-pool` 通过（i1 0／i2 0）；临时根用当前分类器复算 10,436 条、831 条历史分类器遗留已存档于 `prescreen-2026-12-28-rebuild.md`。
  - **C-01**：历史 384 个含 errata_check 的 backfill pass 事件复算，`errata-apply` 0 条，无需重开；证据 `c01-historical-recheck.md`。
  - **A-05**：`state/axis` 12 份 `.logic.jsonl` 迁移（5,717→5,729 句，1,254 条旧裁定保留，467 条因正文已变更置 pending，全部加 `text_sha256`；备份在临时目录）。
- **C-18 回退待裁**：子代理按 K1 finding 将 `termbase/relations.rs` 的 `trans` 改取“译法”列后，①重名组 25→265，`d7_closure::real_repo_d7_closure` 失败（D3 27 组判例按**原文**列构建：Gehalt／import、θεωρία、अधर्म 等；`d3-cases.md` 第 22 组“—（无原文）”亦明证）。为守 D7 既有收口门禁已回退该文件改动，C-18 保持 `CONFIRMED_DEFECT`；待用户裁定：维持 D3/D7 原文主形口径并订正文档，或改为中文译法口径并重建 D3/D7 数据集（265 组）。
- 验证：`cargo test --locked` **1,560 通过／0 失败**（lib 1,524＋集成 36）；`cargo fmt --check`／`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`／`cargo deny check` 通过；重编 release 后本地 `sep check --all` **27／30**，仅余环境物三红（`layout` 的嵌套 `.mimosa`／`results-full`、`junk` 与 `golden check_junk` 的根 `.screenshots`），`sep check term-pool` 通过（i1 0／i2 0）。
- 总计（截至第二批）：`FIXED` **136／206**（high 19 全清／medium 114／low 3），余 `CONFIRMED_DEFECT` **70**（medium 1＝C-18／low 69）；K3 仍未收口，073 计数保持 **124 单元／81 完成／43 剩余**。

## 7 K3 第三批（low 69 条，7 个子代理切片，2026-12-28）

- 范围：用户“继续K3”后按文件所有权切 7 片（清单与报告归档 `results/k3-b3/`，主代理整合记录 `results/k3-b3/MAIN-NOTES.md`）。
- 结果：**69 条全部关闭**（68 fixed＋1 already_fixed：B-08 已在第二批修复）；新增 **90 个回归测试**（子代理 88＋主代理 2）；库测试 1,524→1,614，总计 **1,650 通过**。

| 切片 | 条数 | 关闭 | 修改文件 | 新增测试 |
| ---- | ---: | ---- | ---- | ----: |
| k3b3-1 | 10 | 10（B-08 already_fixed） | .github/workflows/rust.yml、checks/py_manifest.rs、compare.rs、detect_updates.rs、http.rs、progress.rs（math_zh.rs 核对未改） | 12 |
| k3b3-2 | 9 | 9 | campaign.rs、checks/mulu.rs、checks/prose.rs、checks/tables_images.rs、drift_scan.rs、merkle.rs | 13 |
| k3b3-3 | 10 | 10 | rules/standards.json、catalog_bundle.rs、checks/doc_shape.rs、checks/roundtrip_drift.rs、checks/terms.rs、journal.rs、summary_sync.rs | 14 |
| k3b3-4 | 10 | 10 | .github/workflows/sonar.yml、rules/pipeline.json、checks/gen_en_summary.rs、checks/stages.rs、checks/standards.rs、fetch.rs、termbase/coverage.rs | 15 |
| k3b3-5 | 10 | 10 | checks/academic.rs、checks/fidelity.rs、checks/grammar.rs、checks/register.rs、checks/term_anchor.rs、journal_view.rs、stage_of.rs、termbase/tbx_export.rs | 10 |
| k3b3-6 | 10 | 10 | checks/cite.rs、checks/en_source.rs、checks/measure.rs、checks/punct.rs、checks/v2.rs、replay_state.rs、task.rs、termbase/relations.rs（C-19 仅引号） | 12 |
| k3b3-7 | 10 | 10 | checks/biblio.rs、checks/divergence.rs、parser.rs、patch_pool.rs、termbase/extract.rs、termbase/write.rs、xref.rs | 12 |
| **合计** | **69** | **69** | — | **88＋2＝90** |

- 主代理跨文件收口：
  - A-15 黄金基准：`check_academic`／`check_academic_strict` expected 更新（entry 15→14，3 条 `sep-core/SUPPLY-CHAIN.md` 告警清零，strict exit 1→0）。
  - D-30：`fetch.rs::referenced_assets` 改调 `parser::package_asset_refs`（单双引号／srcset／style／object data），新增解析覆盖测试；真实库 `turing-machine` 新检出 2 个缺失对象 `Sall-jessy.svg`／`tmall-jessy.svg`，`fetch_audit` 黄金基准按规程更新（complete 1877→1876、missing_fetchable_total 2）。
  - D-28：`en_integrity::run` 消费 `PatchPool.errors`（并入 errors／hard_total，坏补丁即红），新增 `corrupt_patch_pool_is_hard_error`。
  - A-23 同型：`checks/divergence.rs` 钉子摘要改字符安全截断。
  - A-25 同步：`rules/pipeline.json` criteria_carrier.note 改为全部登记口径；`checks/stages.rs::carrier_ok` 删除 tools/*.py 回退。
  - E-16／E-20／E-23：`rules/05/ci-workflows.md`、`.github/workflows/checks.yml` 注释、`DEPENDENCIES.md` 与 `rules/05/rust-engineering.md` R3.6 登记 `cargo-llvm-cov=0.9.4`。
  - D-25 夹具：backfill 两处 journal 测试事件补 `seq`；tbx_export `Row` 补 Debug；stage_of 消除 result_large_err。
- 跨批遗留（未强改）：E-22 standards 路径存在性校验未加（数据已修）；B-60 anchor-none 未迁移／CLI 未接线（新默认＋旧回退＋env 可用）；C-37 catalog-verdict 未重跑；C-10 specs/069 extract-report 未重生成；B-12 其它 --out 静默写盘、A-21／B-24 严格夹具影响、C-49 历史 255 条 manifest 留待后续。
- 验证：`cargo test --locked` **1,650 通过／0 失败**（lib 1,614＋集成 36）；`cargo fmt --check`／`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`／`cargo deny check` 通过；重编 release 后本地 `sep check --all` **27／30**（仅环境物 `layout`／`junk`／`golden check_junk` 三红，同前两批）；`sep check term-pool` 通过（i1 0／i2 0）；`sep golden --all` 48 通过／1 失败（仅 `check_junk` 环境物）／4 退役。
- 总计（截至第三批）：`FIXED` **205／206**（high 19 全清／medium 114／low 72），仅余 `CONFIRMED_DEFECT` **1**（C-18，medium，待裁）；K3 仍未收口，073 计数保持 **124 单元／81 完成／43 剩余**。

## 8 C-18 收口与 D3/D7 撞形口径重建（2026-12-28）

- 用户裁定：选定“改义重建 D3/D7”——`relations` ① 改按中文译名主形（`译法` 列）统计，原 27 组原文形判例归档为历史表，重建 265 组判例、回填 rules/03 与 D7 门禁。
- 代码：`termbase/relations.rs` 按表头定位译法列并跳过 META 占位形；补/改关系单测；`relations --all --tsv` ① 265 组。
- 数据：`d3-cases.md`／`d3-collisions.tsv` 重建为 265 行（豁免 158／处置 106／改定 1／残余并键 0）；历史源形 27 组归档 `d3-cases-source-form.md`、`d3-collisions-source-form.tsv`、`d3-groups-source-form.tsv`、`d3-groups-current-source-form.tsv`；`rules/03` 指针同步；重建报告 `d3-rebuild-2026-12-28.md`。
- 判定：D5 译法变体层沿用 238 组；既有撞形记录沿用 11 组；新增 14 组；特殊 2 组（《宗义摩尼鬘》改定、Wilkinson 豁免异人）。
- TBX：265 组中 11 组沿用旧句；10 条 E4 短注原位替换为完整规范句；其余 244 组写入代表登记行（5 组共享落行同句跳过）；`source_ref` 实际写库 249 次；`termbase check --idempotent`、`render --check`、`check term-concepts` 通过。
- 门禁：`d7_closure.rs` D3_EXPECTED 265、当前撞形 265 组；`term_collision_notes.rs` 基线 579 行（豁免 383／改定 44／处置 134／残余并键 18）、未留痕组 0；D1／D5／D6 维持 49／289／334。
- 验证：`cargo test --locked` **1,651 通过／0 失败**（lib 1,615＋集成 36）；fmt／clippy／deny 通过；clean-tree 本地 `sep check --all` **27／30**（仅环境物 `layout`／`junk`／`golden check_junk`）、`sep golden --all` 48／1（`check_junk` 环境物）／4 退役、`sep check term-pool` 通过。
- 总计：K1 `FIXED` **206／206**、`CONFIRMED_DEFECT` 0；K3 完成，K 组 3／3；073 计数 **124 单元／82 完成／42 剩余**（剩余 42＝A4.3 1＋G2 1＋H1 1＋I 31＋Z 8）。
