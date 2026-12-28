# 073-K3 第三批 切片 6（low 10 条）修复报告

- 切片清单：`state/k3-b3/slice-6.tsv`（10 条，全部 CONFIRMED_DEFECT／low）
- 所有权文件：`sep-core/src/checks/cite.rs`、`en_source.rs`、`measure.rs`、`punct.rs`、`v2.rs`、`sep-core/src/replay_state.rs`、`sep-core/src/task.rs`、`sep-core/src/termbase/relations.rs`
- 结果：**10 条全部 fixed**；新增 **12 个回归测试**；未提交，未运行 cargo/rustc（详见末尾）。

## 逐 finding

### A-16（fixed）
- 文件：`sep-core/src/checks/cite.rs:515-524`
- 旧行为：`targets.is_empty() && paths.is_some()` 才报 `E_INPUT`；`paths=None`（`--all`／`sep audit --axis q1`）且 `zh/` 缺失或为空时以 `files=[]`、`problems=[]`、`EXIT_OK` 假绿。
- 新行为：只要 `targets.is_empty()` 即硬错退出 `EXIT_INPUT_MISSING`（2），`E_INPUT`；`paths=None` 消息为“无目标文件（zh/ 缺失或为空）”，`paths=Some` 保留原消息“需要路径或 --all”。
- 新增测试：`empty_all_targets_is_error_not_green`（`cite.rs:905`）——空 `zh/a` 根、`run(root, None, ...)`，断言退出码 2 且错误含 `E_INPUT` + “无目标文件”。

### A-21（fixed）
- 文件：`sep-core/src/checks/en_source.rs:650-680`（`audit_slug` 接收已加载 catalog/lower）、`:692-708`（`load_catalog` 改为 `Result<HashSet<String>, String>`，缺失／坏 JSON／缺 `entries` 数组均报错）、`:728-736`（`run` 加载失败即返回 `EXIT_DATA_ERROR` + `E_CATALOG`）。
- 旧行为：`load_catalog` 读不到或解析不了 `baseline/entries.json` 返回 `None`，`lower` 为空且 `check_links` 中 `catalog.is_some()` 为假，整条 `entry_link_bad` 规则被跳过，`sep check en-source --all` 仍绿。
- 新行为：catalog 为必需数据；读取/解析/结构错误直接返回数据错误，不再静默跳过站内词条链接校验。
- 新增测试：`k3_missing_or_invalid_catalog_is_data_error`（`en_source.rs:1042`）——缺文件、坏 JSON、`entries` 非数组三种夹具均断言 `EXIT_DATA_ERROR` 与 `E_CATALOG`，消息分别含 `entries.json`／“解析”／“entries”。

### B-11（fixed）
- 文件：`sep-core/src/checks/measure.rs:558-587`
- 旧行为：`--out` 用 `let _ = fs::write(...)`，忽略序列化/写盘错误且非原子。
- 新行为：复用文件内 `write_atomic`（同目录临时文件 + rename），序列化或写盘失败记 `out_error`，退出 `EXIT_DATA_ERROR` 并附 `E_WRITE` 诊断（消息含 `--out`）。
- 新增测试：`measure_out_write_is_atomic_and_reports_failure`（`measure.rs:902`）——`blocked` 普通文件阻挡输出目录时断言 `EXIT_DATA_ERROR` + `E_WRITE`；移除阻挡后成功写出合法 JSON 且无 `.tmp` 残留。

### B-12（fixed）
- 文件：`sep-core/src/checks/measure.rs:462-484`
- 旧行为：`axis::target_paths` 对显式路径 `.filter(|p| p.is_file())`，仅当全部缺失才报错，部分缺失被静默跳过。
- 新行为：在 `measure::run` 入口逐个校验显式路径存在且为文件；任一缺失即返回 `EXIT_INPUT_MISSING` + `E_READ`（“读取失败：<path>”），不再进入扫描。
- 新增测试：`measure_explicit_missing_path_is_error_not_silently_skipped`（`measure.rs:883`）——同时给存在与缺失路径，断言退出码 2 且错误含 `E_READ` 与缺失路径。

### B-23（fixed）
- 文件：`sep-core/src/checks/punct.rs:537-566`
- 旧行为：`--out` 用 `let _ = fs::write(...)`，忽略错误且非原子。
- 新行为：复用 `write_atomic`，失败设置 `out_error`，退出 `EXIT_DATA_ERROR` 并附 `E_WRITE`（消息含 `--out`）。
- 新增测试：`punct_out_write_is_atomic_and_reports_failure`（`punct.rs:844`）——失败分支同 B-11；修复后成功写出 `punct-audit/v1` JSON 且无 `.tmp`。

### B-24（fixed）
- 文件：`sep-core/src/checks/punct.rs:80-107`（`load_rules` 改为 `Result<Rules, String>`，使用 `fs::read` 区分缺失、解析失败、顶层非对象）、`:455-460`（`run` 失败返回 `EXIT_DATA_ERROR` + `E_RULES`）。
- 旧行为：`tools/data/punct-rules.json` 缺失或非法 JSON 时静默回落内置 `default_hard` / 空 clauses。
- 新行为：规则文件缺失或非法立即报错，不再带默认规则扫描；有效 JSON 仍按原逻辑合并 clauses/hard（空对象 `{}` 保留内置 hard）。
- 新增测试：`missing_punct_rules_is_error_not_default_fallback`（`punct.rs:805`）、`invalid_punct_rules_is_error_not_default_fallback`（`punct.rs:824`）——分别断言 `EXIT_DATA_ERROR`、`E_RULES`、消息含“读规则文件失败”／“解析规则文件失败”。
- 既有测试最小调整：因规则文件改为必需，新增 `write_rules` 夹具并在 3 处夹具/测试（`false_positive_list_suppresses_page_and_isbn_ranges`、`missing_false_positive_list_is_red`、`punct_fixture`）写入最小合法 `{}` 规则文件，保留原断言。

### B-71（fixed）
- 文件：`sep-core/src/checks/v2.rs:371-382`
- 旧行为：`penalty += weight * sev_weight * count` 无溢出检查；`count` 取极大值时 debug panic、release 回绕；`critical += count` 同样未检。
- 新行为：乘法链与 `penalty` 累加使用 `checked_mul`/`checked_add`，`critical` 累加也 `checked_add`；溢出返回 `Err("计分溢出：...")`。
- 新增测试：`k3_score_overflow_is_error_not_wrap_or_panic`（`v2.rs:1305`）——单条 `count=i64::MAX` 乘法溢出、两条 `9e17` 累加溢出，均断言 `score` 返回含“计分溢出”的 `Err` 而非 panic/回绕。

### D-27（fixed）
- 文件：`sep-core/src/replay_state.rs:39-41`（`replay` 返回 `Result<...>` 并传播 `read_events` 错误）、`:163-201`（`run` 按 slug 产出 `journal-read-error` 行与 `error` 字段，附 `E_JOURNAL` 诊断，整体退出 `EXIT_DATA_ERROR`）；文件头注释 `:4` 同步为“输入缺失／日志读取失败除外”。
- 旧行为：`read_events(...).unwrap_or_default()` 把损坏日志当成无事件，归入 `no-journal-evidence` 且退出 0。
- 新行为：坏行/读错误上抛为行级错误字段 + 整体数据错误，不再与“无事件”混同；缺失日志文件仍正常判 `no-journal-evidence` 且退出 0。
- 新增测试：`corrupt_journal_is_explicit_error_not_no_evidence`（`replay_state.rs:319`）——坏 JSON 日志断言退出 3、`E_JOURNAL`、`classes["journal-read-error"]==1`、行内 `error` 非空且 class 非 `no-journal-evidence`；`missing_journal_stays_no_evidence_with_ok_exit`（`:340`）锁定缺失日志的原契约。

### D-31（fixed）
- 文件：`sep-core/src/task.rs:1423`（`pending` 暂存）、`:1501`（构造后入队不写盘）、`:1516-1521`（全量校验 `missing`/`no_bundle` 通过后再统一 `save_task`）。
- 旧行为：`go=true` 时逐任务 `save_task`，循环尾发现 `missing`/`no_bundle` 才返回 `Precondition`，此前已改写部分任务 JSON。
- 新行为：两阶段——先完成全部任务读取、字段计算与 `missing`/`no_bundle` 汇总；有任何缺口直接返回错误且不写盘；仅在闭合时统一写回并累计 `written`。
- 新增测试：`backfill_fields_validates_all_before_writing`（`task.rs:2771`）——任务 a 可回填、任务 b 缺 `en/b/b.md`；断言返回 `Precondition` 且 `missing=1`，任务 a 的 `task.json` 仍保留 `zh_doc`、无 `zh_docs`、无 `.tmp`（旧代码会先改写 a）。

### C-19（fixed）
- 文件：`sep-core/src/termbase/relations.rs:210`（报告 ① 重名输出由直角引号 `「{f}」` 改为弯引号 `“{f}”`）；`:50`、`:532` 注释同步换弯引号。
- 旧行为：报告 format 串直接输出 U+300C／U+300D，违反体例要求。
- 新行为：报告使用 U+201C／U+201D；**未改** 任何重名/多义/别名统计口径，TSV `collision` 行字段与键序原样保留，`d7_closure` 的撞形集合/25 组预期不受影响。
- 新增测试：`collision_report_uses_curly_quotes`（`relations.rs:604`）——断言报告含 `  “同形”← ` 且不含 `「`／`」`。

## 跨文件影响／主代理注意事项

1. **B-12 的同类路径过滤仍存在别处**：`axis::target_paths` 属所有权外文件，本切片只在 `measure.rs` 对显式路径逐项校验；`cite.rs`（部分缺失）与 `punct.rs` 等仍会过滤显式缺失路径（`cite.rs` 仅在全部为空时报错）。若后续批次处理，需改 `axis.rs` 或各调用方。
2. **`--out` 静默写盘仍存在于其它检查器**：`cite.rs`、`grammar.rs`、`logic.rs`、`register.rs` 仍是 `let _ = fs::write(...)`（不在本切片清单，未动）；本切片仅修 `measure.rs` 与 `punct.rs`。
3. **B-24 严格加载规则文件**：任何在临时根上跑 `sep audit punct`／`sep qchain`（含 `rv-08`）的测试或脚本，若未准备 `tools/data/punct-rules.json`，现在会返回 `EXIT_DATA_ERROR`／`E_RULES` 而不是带默认规则成功；真实仓库有该文件，golden `punct_audit` 不受影响。模块内既有测试已补最小规则夹具。
4. **A-21 严格加载 catalog**：`sep check en-source` 及经由 `task::source_gate`／`backfill::eval_node`（`en_source_audit` 判据）调用时，没有 `baseline/entries.json` 的临时根现在会返回 `EXIT_DATA_ERROR`；现有检查过的测试夹具要么绕过 gate、要么已提供 baseline，未见受影响的调用点，但主代理跑全量测试时请留意。
5. **D-27 行为变化**：`sep journal replay` 坏 journal 从退出 0／`no-journal-evidence` 改为退出 3、`E_JOURNAL`、行 class `journal-read-error`；无下游 golden 覆盖该命令，但若外部脚本依赖“恒 0”需知会。
6. **C-19 与 C-18 边界**：`relations.rs` 仅动引号与注释，未恢复 C-18 口径改动，`d7_closure::real_repo_d7_closure` 仍按原 25 组数据运行，预期不受影响。

## 未运行编译测试说明

按切片规则未运行 `cargo`／`rustc`（含编译与测试），仅做静态通读核对，并用 `rustfmt --edition 2024 --check` 对 8 个所有权文件做格式校验（通过，无 diff）。新增 12 个测试需主代理统一编译运行复核。
