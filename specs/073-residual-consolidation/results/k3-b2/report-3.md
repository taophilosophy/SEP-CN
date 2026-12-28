# K3 第二批切片 3 报告（medium 15 条）

仓库根：`C:\Users\ykla\Documents\SEP-CN`
所有权文件：`sep-core/src/assembly/page_layout.rs`、`sep-core/src/checks/pairs.rs`、`sep-core/src/checks/render_artifacts.rs`、`sep-core/src/checks/term_anchor.rs`、`sep-core/src/cli/ops.rs`、`sep-core/src/ledger.rs`、`sep-core/src/parser.rs`、`sep-core/src/task.rs`、`sep-core/src/termbase/grade.rs`。仅修改上述文件，未提交。

## 逐条结论

| ID | 结论 | 旧行为 → 新行为 | 改动位置 | 新增回归测试 |
| ---- | ---- | ---- | ---- | ---- |
| E-18 | fixed | `split_page` 未检查标记与 meta 顺序，E1 在 B1 前 / citation meta 在 title 前 / DCTERMS 在 citation 前时切片 `start > end` panic → 显式校验 `i2 >= i1`、`first >= tm.end()`、`last >= first`、`line_end >= first`，违规返回 `Err` | `sep-core/src/assembly/page_layout.rs:70-122` | `split_page_rejects_end_marker_before_begin`、`split_page_rejects_citation_meta_before_title`、`split_page_rejects_dcterms_before_citation`（三逆序夹具均断言 `Err` 及错误关键词） |
| B-16 | fixed | 硬编码 `## 八、` 与 `cells.len() != 7`，标题/列数变动静默返回空 map → 按 7 列表头（slug／位置／上游原文／缺陷定性／参考读法／中文承载／凭证）定位所有勘误表；缺失表头、表头分隔行异常、列名 7 列不符、行内列数不符、无数据行均返回 `Err`；`run` 映射为 `EXIT_DATA_ERROR` + `E_ERRATA` | `sep-core/src/checks/pairs.rs:121-197, 965-973` | `errata_located_by_header_and_rejects_malformed_tables`（改章节标题仍可按表头解析；5 列表头缺勘误表头报错；行少列报错） |
| B-17 | fixed | `rules/naming.json` 读取失败／JSON 非法返回空 map → 返回 `Err`；缺 `state_aliases` 对象或值非字符串也报错；`run --gate` 映射为 `EXIT_DATA_ERROR` + `E_NAMING`，不再把别名态任务误计为 out_of_scope | `sep-core/src/checks/pairs.rs:819-841, 986-997` | `state_aliases_missing_or_invalid_naming_is_error`（非法 JSON 与缺失文件均断言退出码 3 且含 `E_NAMING`） |
| B-18 | fixed | `read_text` 用 `unwrap_or_default()`，显式路径不存在按空文通过 → `read_text` 返回 `io::Result`；主件／可选 html、en 件存在但读失败均传播错误；`run` 映射为 `EXIT_INPUT_MISSING` + `E_INPUT` | `sep-core/src/checks/pairs.rs:107-110, 852-890, 975-985` | `run_reports_missing_explicit_path`（缺显式路径断言退出码 2 且含 `E_INPUT`） |
| B-35 | fixed | `text_of` 读失败 `unwrap_or_default()` 当空文本 → 返回 `Err`，`scan_with_excludes` 转 `scan_error("E_READ", ...)`，`run` 按输入错误退非 0 | `sep-core/src/checks/render_artifacts.rs:22-29, 99-104` | `unreadable_html_is_error_not_empty_pass`（非法 UTF-8 HTML 断言 `has=true` 且 `error.code == E_READ`） |
| B-36 | fixed | `walk_html` 丢弃 `read_dir` 与目录项错误 → 返回 `Result`，目录不可遍历／目录项不可读显式报错；扫描入口转 `E_WALK` 阻断 | `sep-core/src/checks/render_artifacts.rs:38-55, 87-90` | `walk_html_reports_directory_read_errors`（不存在的子目录断言 `Err` 含“目录不可遍历”） |
| B-59 | fixed | `anchor-none.tsv` 空文件／仅表头、TBX 零记录时 `zero=0, rate=0` 判 OK → 三类输入均报 `EXIT_DATA_ERROR`（TBX 0 条、锚点表缺表头、锚点表无数据行） | `sep-core/src/checks/term_anchor.rs:22-53` | `run_rejects_zero_records_and_empty_anchor_table`（0 记录 TBX、空文件、仅表头均断言 `EXIT_DATA_ERROR`） |
| D-10 | fixed | `task reopen --upstream-sync --en-lint-gate` 先 `task::reopen` 改状态并写 journal，再判 en lint 红退 3 → 门禁前移到 `task::reopen` 之前；红时直接返回退出码 3 且 `data.en_gate` 保留明细，任务 JSON／steps／journal 均零副作用 | `sep-core/src/cli/ops.rs:267-292, 393-402` | `reopen_en_lint_gate_fails_before_task_mutation`（脏 en 件断言退 3、`data.en_gate.status=="fail"`、state 仍 `rv-01_checked`、steps 空、无 journal 文件） |
| C-30 | fixed | slug 未校验即拼路径、`zh_doc` 可 `../` 或绝对路径、`source_en.path` 在 heading 段豁免 `en/` 前缀 → 所有 slug 过 `slug::is_valid`；路径经 `resolve_under` 拒绝绝对路径／`..` 并对最深已存在祖先 canonicalize 限定在 `root/{tasks,en,zh}` 子树；`source_slice` 与 `check_problems` 对全部 kind 强制 `en/` 前缀 | `sep-core/src/ledger.rs:99-198, 251-259, 339-341` | `rejects_invalid_slug_before_touching_paths`、`compose_rejects_zh_doc_outside_zh_tree`、`heading_source_path_must_stay_under_en` |
| C-31 | fixed | `init` 把任意 `$$` 开头行当多行块起点，单行 `$$ … $$` 吞并后续正文 → 起始行 trim 后长度 ≥4 且以 `$$` 结尾即按单行公式块收束；多行公式保持原逻辑 | `sep-core/src/ledger.rs:543-566` | `init_single_line_and_multiline_formula_blocks`（单行后仍需产出 body 段且行号/哈希正确；多行仍一段 `1-3`） |
| C-32 | fixed | init／compose／migrate 直接 `fs::write`，`create_dir_all` 错误被忽略 → 统一 `write_atomic`（同目录临时文件→write_all→fsync→读回校验→rename→读回校验，失败清理临时件），目录创建／写盘错误显式传播；migrate 序列化失败不再空串兜底 | `sep-core/src/ledger.rs:182-226, 630, 659-678, 726-780` | `atomic_write_replaces_and_cleans_temp_files`（成功替换无 `.tmp` 残留；目标为目录时报错且不留临时件；init 后无 `.tmp`） |
| D-29 | fixed | `tokenize` 对 script/style 用 `to_lowercase()` 的字符数直接映射原文偏移（`İ` 等扩增字符致越界 panic） → 改逐字符 `to_ascii_lowercase()` 保持 1:1 字符数，截取偏移加 `min(n)` 边界钳制 | `sep-core/src/parser.rs:189-195` | `script_and_style_end_tag_scan_keeps_original_offsets`（script/style 含 10 个 `İ` 不再 panic，文本块、结束标签、后续 `ok` 均正确） |
| D-08 | fixed | `clear` 先 `fs::write` 覆盖中文正文再 `save_task`，任务写盘失败时正文已被截断且非原子 → 先 `prepare_atomic_write` 备临时文件，再 `save_task`，成功后 rename 提交；任一步失败清理临时件并按快照回滚任务，读回校验 | `sep-core/src/task.rs:418-466, 522-547` | `clear_keeps_zh_intact_when_task_save_fails`（非法任务 slug 触发保存失败，断言原正文完整、无 `.tmp` 残留） |
| D-09 | fixed | `advance`／`reopen`／`revert_state`／`source_audit` 先落任务状态再写 journal，journal 失败留“状态已迁移无事件” → 新增 `journal_preflight`（构造事件＋目标可追加预检）与 `commit_task_with_journal`（预检→落任务→追加；追加失败回滚任务快照） | `sep-core/src/task.rs:863-901, 584-593, 1003-1011, 1084-1091, 1124-1131` | `journal_failure_leaves_task_state_unchanged`（journal 目标堵成目录时，advance／source_audit／reopen／revert_state 均报错且 state／steps 不变） |
| C-17 | fixed | 非法 pool JSON `unwrap_or(Value::Null)`、缺 `candidates` 即 `total_new=0` 且 OK；输出写盘错误被 `let _` 忽略仍报路径 → 解析失败／缺 `candidates` 返回 `EXIT_DATA_ERROR` + `E_DATA`（显式空数组仍合法 OK）；`create_dir_all`／两次 `fs::write` 失败返回 `EXIT_DATA_ERROR` + `E_WRITE`，不再报成功输出路径 | `sep-core/src/termbase/grade.rs:111-131, 211-240` | `invalid_pool_json_and_missing_candidates_are_data_errors`、`write_failure_is_reported_not_silently_ok` |

## 跨文件影响／主代理需处理事项

1. **B-16 严格表头校验与 backfill 测试夹具**：`sep-core/src/backfill.rs` 的 `rv01_fixture`（不在本切片所有权）写的是旧式 7 列表头 `slug｜位置｜上游原文｜类型｜说明｜译法｜备注`，不是现行标准表头。新 `errata()` 会按“7 列表头列名不符”报 `EXIT_DATA_ERROR`；`backfill.rs` 的 `eval_node` 会把该错误格式化为 `errata_check 退出码 3：…`，因此现有 `rv01_uses_pipeline_criteria_and_runs_errata_check` 仍能通过（detail 含 `errata_check`、gate 列表一致），但该测试实际命中“勘误表格式错误”而非 errata-apply 命中。若希望测试走真实 errata-apply 路径，请主代理把该夹具表头改为标准 7 列（跨出本切片所有权，故未改）。
2. **D-10 错误信封形状**：`task reopen --upstream-sync --en-lint-gate` 门禁红时返回 `Envelope { command: "task", exit_code: 3, errors: [E_EN_LINT], data: {"en_gate": ...} }`；`a2_5b_e2e.py` 只断言退出码，未受影响；若有调用方依赖错误时 `data` 为 null，需同步。
3. **退出码变化提示**：`check pairs --all/--gate` 在勘误表缺失／格式错、`naming.json` 缺失／非法时由“可能静默绿”变为 `EXIT_DATA_ERROR`（3）；显式输入路径不可读变为 `EXIT_INPUT_MISSING`（2）。`term-anchor` 空表／零记录变为 `EXIT_DATA_ERROR`（3）。真实仓库现状已用文本脚本核对：`baseline/en-errata/en-errata.md` 标准表头可解析 130 行、`anchor-none.tsv` 76 数据行、全库 1877 个 `html/*/index.html` 均满足 `split_page` 新顺序校验，不会触发新增报错。
4. **未改的 legacy 细节**：`ledger::zh_path` 仍按原有语义把任务 `zh_doc` 相对 `root/zh` 解析（若 `zh_doc` 自带 `zh/` 前缀仍会落到 `root/zh/zh/...`，本次只做越界拦截，未改前缀兼容语义）。

## 未运行编译／测试说明

- 按切片规则未运行 `cargo`／`rustc` 编译或测试，未运行 Golden；仅用 `rustfmt --edition 2024 --check` 对 9 个所有权文件做语法与格式检查并全部通过，另用 node 文本脚本核对真实勘误表与 html 语料顺序假设。
- 新增回归测试 20 个（分布见上表），未删除既有测试；既有 `gate_root` 夹具仅补写最小合法勘误表（因缺失勘误表现在为硬错误）。
