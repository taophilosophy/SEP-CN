# 073-K3 第三批 low 修复切片 5 报告

切片清单：`state/k3-b3/slice-5.tsv`（10 条，low）。所有权文件：`sep-core/src/checks/academic.rs`、`sep-core/src/checks/fidelity.rs`、`sep-core/src/checks/grammar.rs`、`sep-core/src/checks/register.rs`、`sep-core/src/checks/term_anchor.rs`、`sep-core/src/journal_view.rs`、`sep-core/src/stage_of.rs`、`sep-core/src/termbase/tbx_export.rs`。未修改 golden expected，未提交，未调用子代理，未运行 cargo／rustc。

## 逐条结论

### A-15（academic.rs）— fixed

- 旧行为：`EXCLUDE_DIRS` 未列 `sep-core`／`journal`，`collect_docs` 把 `sep-core/SUPPLY-CHAIN.md` 当词条 entry 统计并产 `biblio-missing`／`scholar-tools-missing`／`baseline-lookup-miss` 告警，`sep check academic --strict` 因此变红。
- 新行为：`EXCLUDE_DIRS` 增 `sep-core`、`journal`（`sep-core/README.md`、`journal/README.md` 原已因 `README.md` 在 `EXCLUDE_FILES` 被排除；`.workbuddy*` 原已由点号目录前缀排除，本次一并由测试确认）。非词条容器不再进入遍历面，也不再触发词条级告警。
- 改动位置：`sep-core/src/checks/academic.rs:55`（`EXCLUDE_DIRS` 20→22）、`:78-79`。
- 新增测试：`sep_core_and_journal_containers_stay_outside_walk_scope`（`:1133`）——在 fixture 根写入 `sep-core/SUPPLY-CHAIN.md`、`journal/README.md`、`.workbuddy/memory/MEMORY.md`（首行 `# ` 且正文 >10 非空行），断言 `collect_docs` 结果不变且 `run` 的 `stats` 不变；旧代码会把 `sep-core/SUPPLY-CHAIN.md` 收入并改变 stats，测试失败。
- 跨文件影响（主代理必看）：`tools/golden/cases/check_academic/expected.json` 与 `check_academic_strict/expected.json` 现记录的是缺陷态（`entry: 15`、3 条 `sep-core/SUPPLY-CHAIN.md` 告警；strict 退出码 1）。本次修复后两例黄金回放会红，须由主代理按规程重录／更新黄金基准（本切片按规则未改 golden expected）。

### A-23（fidelity.rs）— fixed

- 旧行为：`check_pins`、`check_supplement_pins`、`check_entry` 三处对基线 `md_sha`／`src_sha` 做 `&s[..12.min(s.len())]`，非 ASCII 或短多字节串会落在字符中间 panic（如 `a中中中中`，13 字节，索引 12 落在字符内）。
- 新行为：新增 `short_sha(s)`，按 `char_indices().nth(12)` 截前 12 个字符，三处统一改用；ASCII 摘要行为不变。
- 改动位置：`sep-core/src/checks/fidelity.rs:227`（helper）、`:262-263`、`:685-686`、`:796-797`。
- 新增测试：`non_ascii_baseline_sha_does_not_panic`（`:1098`）——构造 `yuanwen.sha256 = "a中中中中"` 且 en 件存在，断言 `check_pins` 不 panic 并返回 `md-hand-edited`，detail 含原登记串；另断言 `short_sha("中"*13) == "中"*12`、短串原样返回；旧代码在 `check_pins` 触发 panic。
- 顺带修正：同文件 `:820` 告警文案的直角引号改为中文弯引号（无测试／黄金依赖该字符串）。
- 跨文件影响：同型定长切片仍留在 `sep-core/src/checks/divergence.rs:362` 的 `&pin[..pin.len().min(12)]`（不在本切片所有权，未改）。建议主代理同样换用字符安全截断（finding 记为 divergence.rs:340，当前实为 :362）。

### A-17（grammar.rs）— fixed

- 旧行为：仅 `targets.is_empty() && paths.is_some()` 报输入缺失；`paths = None`（`--all` 或 `audit_chain` q3）且 `zh/` 缺位／为空时 `files=[]`、`problems=[]`，返回 `EXIT_OK` 空集假绿。
- 新行为：`targets.is_empty()` 一律返回 `EXIT_INPUT_MISSING`（exit 2）＋`E_INPUT`；有显式 paths 时保留原消息“需要路径或 --all”，`--all` 时消息为“没有可检查的 Markdown 目标（zh/ 缺失或为空）”。
- 改动位置：`sep-core/src/checks/grammar.rs:282-292`。
- 新增测试：`empty_all_targets_is_not_green`（`:512`）——空临时根上 `run(root, None, false, false, None)` 与 `run(root, Some(&[]), ...)` 均断言 `EXIT_INPUT_MISSING` 与 `E_INPUT`；旧代码 `--all` 路径返回 `EXIT_OK`，测试失败。

### A-18（grammar.rs）— fixed

- 旧行为：`load_ja_lexicon` 在 `tools/data/ja-loanwords.json` 缺失或非法 JSON 时返回两个空 Vec，G-18／G-19 静默关闭且不报错。
- 新行为：`load_ja_lexicon` 返回 `Result`，文件缺失／不可读、非法 JSON、缺 `undecided`／`deprecated` 数组、数组元素非字符串均为显式错误；`run` 在扫描前返回 `EXIT_DATA_ERROR`（exit 3）＋`E_DATA`，不再静默降级。词表每个 `run` 只加载一次并传入 `scan`（避免逐文档重读）。
- 改动位置：`sep-core/src/checks/grammar.rs:83-106`（加载器）、`:107`（`scan` 签名接收词表切片）、`:290-308`（`run` 前置加载与错误返回）。
- 新增测试：`missing_or_invalid_ja_lexicon_is_explicit_error`（`:527`）——同一 zh 文档依次在缺词表、坏 JSON 下断言 `EXIT_DATA_ERROR` 与 `E_DATA`，在写入有效词表（`undecided: ["违和感"]`）后断言 `EXIT_OK` 且 `by_rule["G-19"] == 1`；旧代码缺词表／坏 JSON 返回 `EXIT_OK` 且未报错，测试失败。
- 既有测试调整：`rules()`、`gate_root()` 等直接调用 `scan` 的测试改为新签名 `scan(path, rel, &[], &[])`，未删任何测试。

### B-32（register.rs）— fixed

- 旧行为：`--out` 用 `let _ = fs::write(root.join(out), text + "\n")`，忽略序列化／写入错误且非原子。
- 新行为：复用同文件 `write_atomic`（同目录临时文件＋rename，失败清理 tmp）；序列化失败或写入失败返回 `EXIT_DATA_ERROR`＋`E_WRITE`，错误消息含“写 {out} 失败”。
- 改动位置：`sep-core/src/checks/register.rs:354-368`。
- 新增测试：`out_write_failure_is_explicit_error`（`:561`）——将 `--out` 指向既有目录 `zh`，断言 `EXIT_DATA_ERROR`、`E_WRITE` 且消息含“写 zh 失败”，并断言根目录无 `.tmp` 残留；旧代码忽略写错误返回 `EXIT_OK`，测试失败。

### B-33（register.rs）— fixed

- 旧行为：`load_lexicon` 在 `tools/data/register-lexicon.json` 缺失／非法 JSON／字段异常时静默回落内置 `CLASSICAL`／`COLLOQUIAL`／`ADDRESS` 词表；非法正则条目也被静默丢弃。
- 新行为：`load_lexicon` 返回 `Result<Lexicon, String>`；文件缺失／不可读、非法 JSON、缺 `classical`／`colloquial`／`address` 数组、`classical` 条目缺 `pattern`／`label` 或正则非法、`colloquial` 非字符串、`address` 非 `[词, 标签]` 均显式报错；`run` 返回 `EXIT_DATA_ERROR`＋`E_DATA`（消息含“语域词表”）。内置回落常量已删除，避免继续掩盖词表缺失。
- 改动位置：`sep-core/src/checks/register.rs:20-78`（加载器）、`:290-296`（`run` 前置校验）。
- 新增测试：`missing_or_invalid_lexicon_is_data_error`（`:588`）——三组夹具（缺文件、坏 JSON、`classical` 非数组）均断言 `EXIT_DATA_ERROR` 且 `E_DATA` 消息含“语域词表”；旧代码三种情况均回落内置词表并返回 `EXIT_OK`，测试失败。
- 既有测试调整：`false_positive_list_suppresses_shi_yi_construction`、`missing_false_positive_list_is_red`、`unreadable_target_is_explicit_error`、`init_report_write_failure_is_propagated`、`init_report_is_written_atomically_without_temp_residue` 的临时根补写合法词表夹具（`TEST_LEXICON`）；`load_lexicon` 直接调用点补 `expect`。未删测试，测试语义不变。

### B-60（term_anchor.rs）— fixed

- 旧行为：`DEFAULT_NONE` 硬编码为 `specs/073-residual-consolidation/results/anchor-none.tsv`，无参数覆盖，073 关闭后路径失效即全门红。
- 新行为：
  - 长期默认路径改为 `baseline/termbase/anchor-none.tsv`（`DEFAULT_NONE`），并保留 `LEGACY_NONE`（073 旧路径）兼容读取：新路径存在优先，否则回退旧路径，两者皆无才按缺表报 `EXIT_DATA_ERROR`。
  - 支持运行时配置：环境变量 `SEP_TERM_ANCHOR_NONE`（相对仓库根，绝对路径直用，设置即优先于默认候选）。
  - 新增公开入口 `run_with_anchor_none(root, threshold_pct, anchor_none: Option<&str>)` 供主代理接线 CLI 参数；`run` 保持原签名并委托它。
  - 输出 `anchor_none` 字段改为实际解析到的路径（新位置／旧位置／显式值），缺表错误同时列出新、旧候选路径。
- 改动位置：`sep-core/src/checks/term_anchor.rs:11-17`（常量与文档）、`:20-26`（`run`／新入口）、`:39-50`（路径解析与缺表消息）、`:79`（`anchor_none` 输出）、`:91-109`（`resolve_anchor_none`）。
- 新增测试：`anchor_none_path_is_configurable_and_migratable`（`:190`）——三段夹具：新位置 `baseline/termbase/anchor-none.tsv` 成功且 `anchor_none` 指向新路径；仅旧路径存在时兼容成功且 `anchor_none` 指向旧路径；`run_with_anchor_none(..., Some("custom/none.tsv"))` 显式覆盖成功且输出自定义路径。旧代码只认旧路径，第一段（仅新位置）报 `EXIT_DATA_ERROR`，测试失败。
- 跨文件影响（主代理可选处理）：
  - 当前仓库只有旧路径 `specs/073-residual-consolidation/results/anchor-none.tsv`，靠回退保持绿；073 收口时可把该表迁移／复制到 `baseline/termbase/anchor-none.tsv`（`termbase anchors` 的默认输出路径在 `sep-core/src/termbase/mod.rs:561` 仍为旧路径，未在本切片所有权）；或设 `SEP_TERM_ANCHOR_NONE`。
  - 若希望 CLI 暴露 `--anchor-none`，需改 `sep-core/src/cli/check.rs`／`all.rs` 接线调用 `run_with_anchor_none`（不在所有权，未改）。

### D-26（journal_view.rs）— fixed

- 旧行为：`fold_pass` 遇到首个非法 JSON 行即 `break`，该行之后的 pass 被忽略、之前已读 pass 仍计入，且无任何错误或诊断；与 `progress::load_journal` 的整份文件排除口径不一致。
- 新行为：`fold_pass` 返回 `Result<BTreeSet<String>, String>`：读取失败或任意一行非法 JSON（消息含“第 N 行非法 JSON”）即报错；`run` 对出错文件整份排除（与 `progress` 一致），不把半截 pass 计入 `node_count`／`core_done`／`mandatory_ok`／`saturate`。输出新增 `invalid_files`（计数）与 `invalid_details`（`slug: 第 N 行非法 JSON…`），并附 `E_JOURNAL_INVALID` 告警（退出码仍为 `EXIT_OK`；若主代理希望升红可另行裁定）。`total` 语义收紧为有效文件数（`total + invalid_files` 等于发现的 ndjson 总数）。
- 改动位置：`sep-core/src/journal_view.rs:26-43`（`fold_pass`）、`:103-152`（`run` 循环与诊断输出）。
- 新增测试：`invalid_json_line_excludes_whole_file_and_reports_counts`（`:222`）——在有效 `a.ndjson` 之外写入 `b.ndjson`（第 1 行合法 tr-02 pass、第 2 行坏 JSON、第 3 行合法 tr-03 pass），断言 `total == 1`、`invalid_files == 1`、`node_count["tr-02"] == 1`（坏文件前半截不计入）、`invalid_details[0]` 含“b: 第 2 行非法 JSON”、`warnings` 含同文本；旧代码 `total == 2`、`node_count["tr-02"] == 2` 且无 `invalid_files`，测试失败。

### D-34（stage_of.rs）— fixed

- 旧行为：`load_tasks` 对 `tasks` 下不可读或 JSON 非法的任务文件直接 `continue`，`stage --all` 总数静默偏小，`stage <slug>` 把损坏文件误报为未知 slug。
- 新行为：`load_tasks` 返回 `Result<_, Vec<String>>`，收集所有不可读／非法 JSON 的 `tasks/**/*.json`（消息含相对路径与原因）并整体报错；`run` 的 `--all` 与 `<slug>` 分支返回 `EXIT_DATA_ERROR`＋`E_TASKS`（逐条列出损坏文件），不再与“不存在”混同。`--node` 不读任务文件，保持原行为。
- 改动位置：`sep-core/src/stage_of.rs:63-100`（`load_tasks`）、`:102-111`（`load_tasks_checked`）、`:242-245`、`:258-261`（`run` 分支）。
- 新增测试：`corrupt_task_json_is_explicit_error_not_unknown_slug`（`:382`）——在有效任务 `a` 旁写入坏文件 `tasks/a/broken.json`，断言 `--all` 为 `EXIT_DATA_ERROR` 且错误含 `E_TASKS`／`broken.json`；查询 `a`（存在）与 `ghost`（不存在）均返回 `EXIT_DATA_ERROR`＋`E_TASKS`，不得误报未知 slug；旧代码 `--all` 返回 `EXIT_OK`、`a` 返回 `EXIT_OK`、`ghost` 返回 `EXIT_INPUT_MISSING`，测试失败。

### C-22（termbase/tbx_export.rs）— fixed

- 旧行为：`parse_rows` 读取失败返回空 Vec；数据行列数与表头不符时 `header.zip(cells)` 静默截断／补空；主路径在 `is_file` 后可能以空 items 写出空 TBX；样本路径同样忽略。
- 新行为：`parse_rows` 返回 `Result<Vec<Row>, String>`：读取失败报“读取 … 失败”，逐行校验列数等于表头（错误消息含路径、行号、表头列数、本行列数）；主路径与样本路径的解析错误统一返回 `EXIT_DATA_ERROR`＋`E_DATA_ERROR`（新增 `data_error` 助手）；`write_sample` 改为直接接收已解析行切片，避免重复读并正确区分解析错误与 `E_WRITE`。
- 改动位置：`sep-core/src/termbase/tbx_export.rs:152-193`（`parse_rows`）、`:648-651`（`data_error`）、`:679-750`（样本／主路径调用）。
- 新增测试：`parse_rows_reports_missing_files_and_column_mismatches`（`:839`）——缺文件断言 `Err` 含“读取”；少列（5 对 6）与多列（7 对 6）表格分别断言 `Err` 含“列数”及列数；主路径写入缺列 `zh/shu-yu-biao.md` 后 `run` 断言 `EXIT_DATA_ERROR`＋`E_DATA_ERROR`；旧代码缺文件返回空 Vec、缺列静默产出 1 条并返回 `EXIT_OK`，测试失败。
- 既有测试调整：`parse_rows_and_concepts_merge_concept_fields`、`migrate_items_limits_and_maps_views` 直接调用 `parse_rows` 处补 `.unwrap()`。未删测试。
- 备注：三张真实表（`zh/shu-yu-biao.md` 10,593 行、`zh/ren-ming-biao.md` 4,978 行、`baseline/term-concepts.md` 1,357 行）已用 node 静态核对列数全部等于表头（0 不符），解析器仍按 `|` 切分（仓库当前无转义竖线）；若未来表格引入转义竖线，新列数校验会显式报错而非静默截断。

## 跨文件影响汇总（主代理需处理）

1. A-15：`tools/golden/cases/check_academic/expected.json`、`check_academic_strict/expected.json` 记录的是缺陷态（`entry: 15`、3 条 `sep-core/SUPPLY-CHAIN.md` 告警、strict exit 1）；代码修复后须按规程重录／更新黄金基准（本切片未改 golden expected）。
2. A-23：`sep-core/src/checks/divergence.rs:362` 仍有 `&pin[..pin.len().min(12)]` 同型字节切片（不在本切片所有权，未改）；建议主代理顺带改为字符安全截断。
3. B-60：`sep-core/src/termbase/mod.rs:561` 的 `termbase anchors` 默认输出仍为 073 旧路径；073 收口迁移 `anchor-none.tsv` 到 `baseline/termbase/anchor-none.tsv` 或改默认输出路径；当前门禁靠新旧路径回退保持绿。CLI 如需 `--anchor-none` 需改 `cli/check.rs`／`all.rs` 接线 `run_with_anchor_none`。
4. B-33：任何在临时根上调用 `audit register`／`check register` 的既有或新增夹具都必须提供 `tools/data/register-lexicon.json` 合法词表；本文件内既有测试已补，仓库级测试若在缺该文件的自造根上跑会按设计报 `EXIT_DATA_ERROR`。

## 未运行编译测试的说明

按 INSTRUCTIONS 硬性边界，本切片未运行 `cargo`／`rustc` 编译或测试（避免共享 `target` 锁），也未运行 `cargo fmt`／`clippy`／`deny`／`sep check --all`／`sep golden`。改动仅经静态阅读、`git diff` 逐行复核、node 文本检查（真实三张术语表列数核对、长行扫描、括号／引号人工检查）。新增 10 个回归测试均在旧逻辑上按断言或签名变化失败、在新逻辑上通过（逻辑推演）；请主代理统一执行：`cd sep-core && cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo fmt --check`、`cargo deny check`，随后 `sep check --all`（含 `golden` 门），并优先处理 A-15 对应的两条黄金基准。
