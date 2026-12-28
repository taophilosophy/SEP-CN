# 073-K3 第二批修复切片 2 报告

- 清单：`state/k3-b2/slice-2.tsv`（14 条 medium）
- 范围：仅修改清单内 7 个所有权文件；未提交；未运行 cargo/rustc；未调用子代理。
- 结论：14 条全部 `fixed`，新增 25 个回归测试；调整 2 个锁定旧行为的测试断言（详见 C-14 与 style.rs 辅助函数）。

## 逐 finding 结论

### B-49（checks/style.rs，校验器假绿）— fixed

- 旧行为：`run` 对显式不存在路径静默收集为空，`files=0`、`issues=0`，返回 `EXIT_OK`。
- 新行为：显式路径不存在时记入 `missing`，返回 `EXIT_INPUT_MISSING`（2）并附 `E_INPUT_MISSING` 错误；`collect_md` 的目录读取错误也显式带回 `E_READ`。显式存在但无 md 的空目录仍按契约返回 `EXIT_OK`。
- 改动位置：`sep-core/src/checks/style.rs:600`（`collect_md` 返回 `Result`）、`:622`（`run` 缺失路径/读取错误前置检查）。
- 新增测试：
  - `missing_explicit_path_is_input_missing`：断言缺失路径退出码 `EXIT_INPUT_MISSING` 且 errors 含 `E_INPUT_MISSING`。
  - `existing_empty_directory_is_ok`：断言存在的空目录仍 `EXIT_OK` 且 `files == 0`。

### B-50（checks/style.rs，静默兜底）— fixed

- 旧行为：`read_text` 用 `fs::read(path).ok()?`，`check_file` 读失败返回空 issues，不可读文件被静默判净。
- 新行为：`read_text` 返回 `io::Result<String>`；`check_file` 返回 `Result<(Vec<Issue>, Vec<Issue>), String>`，`run` 汇总读取错误后以 `EXIT_INPUT_MISSING` + `E_READ` 显式报错。
- 改动位置：`sep-core/src/checks/style.rs:101`、`:547`、`:677`（`run` 结果汇总）。
- 新增测试：
  - `unreadable_file_is_error_not_clean`：用目录占位触发读取失败，断言 `check_file` 返回含“读取”的错误而非空 issues。
- 既有测试调整：`file_issues` 辅助函数改为 `check_file(...).expect("check_file 应可读")`，测试语义不变。

### B-70（checks/v2.rs，校验器假绿）— fixed

- 旧行为：`check_tbx_sample` 对 `termbase-sample.tbx` 零条 `conceptEntry` 时不进入循环、`errors` 为空而通过。
- 新行为：统计 `conceptEntry` 数量，零条追加 `termbase-sample.tbx 无 conceptEntry 条目` 错误。
- 改动位置：`sep-core/src/checks/v2.rs:777`、`:845`。
- 新增测试：
  - `k2_tbx_sample_requires_concept_entry`：仅含空 `<tbx>` 的样例，断言错误包含“无 conceptEntry”。

### D-16（fetch.rs，规则与实现不一致）— fixed

- 旧行为：`fetch_audit` 未传 `--no-fix` 直接返回 `E_NOT_MIGRATED` exit 3，联网补抓不可用。
- 新行为：实现联网补抓闭包：对缺件按轮次 `fetch` → 原子落盘 → 下一轮重新发现新引用，收敛到不动点；`200` 记入 `fixed`，`404` 记入 `missing_default`，其他状态/网络错误记入 `missing_fetchable`；64 轮上限耗尽仍有未尝试缺件时在结果写入 `error` 并以 exit 2 显式失败；`--no-fix` 保持纯离线（零请求），输出结构与黄金一致；不写 `baseline/`。新增 `fetch_audit_with` 以注入 fetcher 供回归测试。
- 改动位置：`sep-core/src/fetch.rs:720`（上限常量）、`:722`（`audit_slug`）、`:821`（`fetch_audit` 包装）、`:826`（`fetch_audit_with`）、`:885`（汇总 `fixed_total`/`missing_default_total`）。
- 新增测试：
  - `fetch_audit_fix_closure_reaches_fixed_point`：三层引用链 + 404 缺省件，断言全部资产落盘、`fixed` 含 5 项、`missing_default=["gone.png"]`、exit 0、`fixed_total=5`。
  - `fetch_audit_no_fix_is_offline`：断言 `--no-fix` 请求计数为 0、missing_fetchable 保持 `{"asset":"x.png","http":null}`。
  - `fetch_audit_fix_closure_cap_is_error`：70 层链超 64 轮，断言 exit 2、结果含“迭代上限”、顶层 `errors` 非空。

### D-05（fetch/entry.rs，静默兜底/非原子写盘）— fixed

- 旧行为：index 与 `save` 闭包 `let _ = fs::write(...)` 丢弃错误；写失败后以旧内容或空文本继续解析并照常计成功。
- 新行为：新增 `write_atomic_bytes`（同目录临时文件、`sync_all`、读回比对、原子替换、替换后读回）；`save` 改为返回 `Result<Value, String>`，写入/读回/SHA-256 校验失败即中止该词条并返回 `error`；index 目录创建、写盘、读回均传播错误。
- 改动位置：`sep-core/src/fetch/entry.rs:51`（`replace_file`）、`:86`（`write_atomic_bytes`）、`:520`（`fetch_one_with`）、`:601`（`save` 闭包）、`:567`（index 写读）。
- 新增测试：
  - `index_write_failure_aborts_entry`：`index.html` 被目录占据，断言结果含 `error` 且指向 `index.html`。
  - `supplement_write_failure_aborts_entry`：`notes.html` 被目录占据，断言中止并报 `notes.html`，不伪造成功。

### D-06（fetch/entry.rs，抓取完整性）— fixed

- 旧行为：闭包补抓只处理 `.html`，图片/脚本等非 HTML 缺件既不抓也不入 `missing`；64 轮后静默停止。
- 新行为：闭包循环对 `discover_package` 返回的全部缺失文件类型发起抓取（保留 `safe_join` 校验）；显式图片/脚本先占位 `attempted`，由专门循环保留 `kind=image/script` 并避免重复登记；超过 64 轮仍有未尝试缺件时返回显式 `error`。
- 改动位置：`sep-core/src/fetch/entry.rs:644`（注释与 `attempted` 预填）、`:690`（闭包循环全类型）、`:710`（上限显式报错）、`:741`（图片/脚本去重）。
- 新增测试：
  - `closure_fetches_all_asset_types_to_fixed_point`：notes 引用 `pic.png`/`chain1.html`，`chain1.html` 再引 `deep.png`，另含 index 图片/脚本；断言全部落盘、`files[]` 无重复、`missing` 为空。
  - `closure_exceeding_iteration_cap_is_error`：70 层 HTML 链，断言结果含“迭代上限”。

### D-07（fetch/entry.rs，静默兜底/账本一致性）— fixed

- 旧行为：`fetch_slugs` 中 `let _ = s.upsert(...)` 忽略错误，仍记入 `fetched` 并退出 0。
- 新行为：抽出 `commit_upsert`，`upsert` 失败进入 `failures` 并使退出码为 1，不再把失败词条计入 `fetched`。
- 改动位置：`sep-core/src/fetch/entry.rs:831`（`fetch_slugs`）、`:840`（`commit_upsert`）、`:847`（`fetch_slugs_with` 失败分支）。
- 新增测试：
  - `fetch_slugs_reports_upsert_failure`：通过 fetcher 注入在抓取后把 `baseline/entries.json` 替换为目录，断言 exit 1、`fetched` 为空、`failures` 含 alpha。

### D-11（fetch/entry.rs，非原子写盘/审计凭证）— fixed

- 旧行为：`journal_lock` 读取 ndjson 用 `unwrap_or_default`，读失败当空文件后整文件重写；`upsert` 用 `let _ =` 忽略其结果。
- 新行为：`journal_lock` 显式读取现有 ndjson（NotFound 视为空，其他读错硬错），逐行校验 JSON 后经 `crate::journal::append_event` 只追加（含 fsync 与读回校验）；`upsert` 在 journal 写入失败时回滚 `baseline/entries.json` 并返回错误，内存 `doc` 不前移。
- 改动位置：`sep-core/src/fetch/entry.rs:264`（`journal_lock`）、`:189`（`upsert` 回滚）。
- 新增测试：
  - `journal_lock_rejects_unreadable_or_corrupt_history`：非法 UTF-8 与坏 JSON 均返回明确错误且原文件字节不变。
  - `upsert_rolls_back_baseline_when_journal_fails`：journal 损坏时 `upsert` 报错、baseline 回滚到原字节、`state.main_sha` 仍为 None。
- 既有测试：`journal_lock_is_idempotent_and_seq_increments` 保留并仍按原路径与事件字段校验。

### D-12（fetch/entry.rs，非原子写盘）— fixed

- 旧行为：`upsert` 先改内存 `self.doc`，再 `fs::write` 整份 `entries.json`，失败或中断会截断账本且内存已前移。
- 新行为：构造 `new_doc` 副本后用 `write_atomic_bytes` 写入（临时文件→fsync→读回→原子替换→再读回）；写入与 journal 均成功后才提交 `self.doc`；失败时路径与内存状态保持原样。
- 改动位置：`sep-core/src/fetch/entry.rs:86`、`:189`。
- 新增测试：
  - `failed_upsert_leaves_state_and_path_intact`：目标路径被目录占据时 `upsert` 失败，断言目录仍在、内存账本未前移。
  - 同上 `upsert_rolls_back_baseline_when_journal_fails` 同时覆盖写盘回滚路径。

### D-13（fetch/entry.rs，静默兜底/原始冻结保护）— fixed

- 旧行为：`load_ctx` 对 `baseline/en-errata/divergences.json` 读失败/解析失败、`zh/SUMMARY.md` 读失败均静默为空，拒抓护栏被绕过。
- 新行为：新增 `load_ctx_checked` 返回 `Result`：divergences 必须可读、可解析且含 `divergences` 数组，SUMMARY 必须可读；保留 `load_ctx` 旧签名返回带 `load_error` 的 `Ctx`（兼容 `fetch/all.rs` 不改），`fetch_one` 在联网/落盘前检查 `ctx.ensure_loaded()`，`fetch_slugs` 直接以 `EXIT_INPUT_MISSING` + `E_INPUT` 中止。
- 改动位置：`sep-core/src/fetch/entry.rs:333`（`Ctx` 与 `ensure_loaded`）、`:352`（`load_ctx_checked`）、`:380`（`load_ctx`）、`:536`（`fetch_one_with` 检查）、`:858`（`fetch_slugs_with` 检查）。
- 新增测试：
  - `corrupt_divergences_aborts_before_network`：损坏 divergences 后 `load_ctx` 置毒，`fetch_one_with` 返回“上下文载入失败”且 fetcher 调用计数 0，`fetch_slugs_with` 退出 2。
  - `missing_summary_is_context_error`：缺 SUMMARY 时 `load_ctx_checked` 返回含 `zh/SUMMARY.md` 的错误。

### D-15（journal_migrate.rs，破坏性写盘/静默兜底）— fixed

- 旧行为：`--go` 先逐件 `remove_file`（错误被 `let _` 忽略），重建时 `create_dir_all`/`fs::write` 错误被忽略，最后仍按内存计数返回成功。
- 新行为：先在 `state/journal-migrate-stage-<stamp>/` 完整生成：复制原 journal 中所有非 ndjson 文件（README 等，逐件读回校验），写入全部派生 ndjson（逐件 fsync + 读回字节比对 + 逐行 JSON 可解析校验），校验 slug 合法性；随后把原 `journal/` 改名为 `state/journal-migrate-backup-<stamp>/` 作为自动快照，再把暂存目录原子改名换入；任一步失败中止并清理暂存、保留或恢复原目录，返回 `EXIT_DATA_ERROR` + `E_WRITE`；报告登记 `backup` 路径。
- 改动位置：`sep-core/src/journal_migrate.rs:150`（`copy_non_ndjson`）、`:172`（`stage_journal`）、`:206`（`migrate_go`）、`:248`（`run` 接线与 report）。
- 新增测试：
  - `go_write_failure_preserves_original_journal`：`journal/a/a.ndjson` 被目录占据使暂存写入失败，断言 exit `EXIT_DATA_ERROR`、errors 非空、原 `old.ndjson` 与 README 仍在。
  - `go_keeps_backup_snapshot_and_reports_path`：断言报告登记 backup 且其中保存 `old.ndjson` 原文、新 `a.ndjson` 在位、无暂存目录残留。

### C-14（termbase/harvest.rs，静默兜底）— fixed

- 旧行为：`load_cache` 读失败或 JSON 损坏返回空 `Extraction`，该词条按零候选处理且不重抽取、不刷新缓存。
- 新行为：`load_cache` 返回 `Result<Extraction, String>`（读失败/解析失败/非对象均报错）；`run` 命中损坏缓存时重新 `extract_slug`、重写缓存并计入 `cache_written` 与新增字段 `cache_repaired`，重抽取/重写失败显式 `fail`（`EXIT_DATA_ERROR`）。
- 改动位置：`sep-core/src/termbase/harvest.rs:329`（`run` 缓存分支）、`:494`（`cache_repaired` 字段）、`:559`（`load_cache`）。
- 新增测试：
  - `corrupt_cache_is_repaired_by_reextraction`：截断缓存后二次运行，断言 exit 0、`cache_written=1`、`cache_repaired=1`、缓存恢复为合法 JSON 且候选池仍含 `quuxological realism`。
- 既有测试调整：`cache_roundtrip_and_corrupt_inputs` 原断言锁定“缺失/非法缓存返回空不报错”，按新契约改为 `is_err()`（说明见注释），有效与部分字段缓存断言保留。

### C-04（termbase/tbx.rs，TBX 序列化／属性注入）— fixed

- 旧行为：`validate` 不校验 `source_lang`；`serialize` 直接 `format!("xml:lang=\"{}\"", lang)` 不转义，`en"><x` 可写出非法 XML。
- 新行为：新增 `quote_attr` 对全部动态属性值（`id`、`descrip type`、`xml:lang`）转义；新增 `valid_lang_tag`，`validate` 对非空 `source_lang` 校验 BCP 47 形语言标签（主标签 2–8 字母、子标签 1–8 字母数字）；`parse` 的 `attr` 对属性值做实体反解以保持转义后往返一致。
- 改动位置：`sep-core/src/termbase/tbx.rs:190`（`quote_attr`）、`:208`（`valid_lang_tag`）、`:339`（`serialize`）、`:563`（`validate`）、`:419`（`attr` 反解）。
- 新增测试：
  - `validate_rejects_invalid_source_lang`：`en"><x` 报“source_lang 非法”，`en`/`zh-Hant`/`grc`/`und`/`pt-BR` 通过。
  - `serialize_escapes_attribute_values`：断言输出含 `xml:lang="en&quot;&gt;&lt;x"`、不含裸注入串，且解析往返恢复原值。

### C-05（termbase/tbx.rs，非原子写盘）— fixed

- 旧行为：rename 失败分支先 `fs::remove_file(path)?` 再 rename，二次失败会丢正本；无 fsync 与写后比对。
- 新行为：新增 `replace_file`：目标存在且首次 rename 失败时先把原文件改名为备份，再换入临时文件，失败则恢复备份；原文件在替换成功前不删除；`write_atomic` 增加目录目标拒绝、临时文件 fsync、写前读回校验、替换后读回校验，失败清理临时件。
- 改动位置：`sep-core/src/termbase/tbx.rs:658`（`replace_file`）、`:684`（`write_atomic`）。
- 新增测试：
  - `write_atomic_directory_target_leaves_no_tmp`：目录目标立即报错、目录完好、无 `.tmp-`/`.bak-` 残留。
  - `replace_file_restores_original_when_swap_fails`：注入二次 rename 失败，断言原文件内容恢复为 `old`。
  - `write_atomic_replaces_existing_and_cleans_temp`：覆盖既有文件后内容正确且无临时件/备份残留。

## 跨文件影响 / 主代理需处理事项

1. `sep-core/src/termbase/tbx_export.rs:430`（非本切片所有权）仍有 `xml:lang="{lang}"` 直接插值，且其 `validate` 不校验 `source_lang`。正常写路径现已由 `tbx.rs` 的 `validate` 拦住，但建议主代理在可改该文件时同步 `quote_attr`/语言标签校验。
2. `sep-core/src/journal.rs:108`（非本切片所有权）`append_event` 读取现有 ndjson 仍用 `unwrap_or_default()`；本切片 `entry.rs` 已在其调用前显式校验并拒绝坏文件，但其他调用方仍可能继承该静默兜底，建议主代理单独硬化。
3. 文档过期：`specs/064-flow-spec-audit/results/r5-fetch.md:37`、`:54` 仍记载“`fetch_audit --fix` 未迁移（显式 exit 3）”，现已实现联网闭包，建议主代理同步更新该记录。
4. `sep-core/src/fetch/all.rs`（非本切片所有权）通过兼容入口 `load_ctx` 使用置毒 `Ctx`；当前行为是每个 slug 经 `fetch_one` 显式失败并在 `fetch_failures` 汇总，exit 1。如需在 `all.rs` 启动前直接 `E_INPUT` 中止，可另行追加预检（不改本切片契约）。

## 未运行编译测试说明

按切片规则未运行 `cargo`/`rustc`（未编译、未跑测试），仅做静态阅读、diff 检查与文本核对；所有新增/调整代码与测试均基于逐行静态检查，待主代理统一编译运行验证。
