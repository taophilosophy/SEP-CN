# 073-K3 第二批 slice-5 修复报告

范围：`state/k3-b2/slice-5.tsv`，15 条 medium（E-04、E-15、A-07、A-14、B-05、B-06、B-07、B-30、B-31、B-48、C-41、C-20、E-05、E-11、E-12）。

未运行 `cargo`／`rustc`（按切片规则，由主代理统一编译测试）；已做静态阅读与 `rustfmt --edition 2024 --check`（8 个 Rust 文件全过）。

## 逐 finding 结论

### E-04（fixed，工作流侧；配置侧跨文件待补）
- 文件：`.github/workflows/format.yml:53,124-125,131-135,170-179`
- 旧行为：`git ls-files` 与 `lint-pr` 过滤只排除根 `SUMMARY.md`、`shu-yu-biao.md`、`ren-ming-biao.md`；fix 矩阵的 `markdownlint --fix` 读取配置 globs（`**/*.md`）且无禁改区断言，`workflow_dispatch` 时可能改动 `zh/SUMMARY.md`、`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 并由 `add-paths: '**/*.md'` 提交。
- 新行为：两处排除改为含 `zh/` 精确路径（保留根路径兼容）；`markdownlint --fix` 改为从 `$RUNNER_TEMP/files.txt` 读显式清单并加 `--no-globs`，不再回退配置 globs；新增“路径断言”步骤，检查 `git diff`＋未跟踪文件中是否出现禁改区（`en/`、`yuanwen/`、`script/`、`state/`、`.zcode/`、`.specify/`、`node_modules/`、`tools/tests/fixtures/`、`.github/sep-sync-report/` 及两本登记册／SUMMARY，含 `zh/`），命中即失败阻断开 PR。
- 新增测试：无单测（workflow YAML），改动为声明式 CI 断言。
- 跨文件：`.markdownlint-cli2.jsonc` 不在本切片所有权，其 `globs`／`ignores` 仍只排除根 `SUMMARY.md`；需主代理补 `zh/SUMMARY.md`、`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 到 `ignores` 与负向 `globs`，使只读 `lint-pr`／`lint-en` 与本地命令同口径。

### E-15（blocked，跨文件）
- 文件：`Cargo.toml`（本切片仅此文件在所有权；已核对，不需改动）
- 说明：`Cargo.toml` 与 `Cargo.lock` 已一致（fancy-regex =0.22.0、tokio 1.55、roxmltree =0.21.3、sha2 0.11.3、ureq =3.6.0、base64 =0.23.1、sha1 =0.011.0）；缺陷在未列入本切片所有权的 `DEPENDENCIES.md`：表内版本漂移（fancy-regex =0.11.0、tokio 1.54、roxmltree =0.21.2、sha2 0.10、ureq =3.5.2），且漏 `base64`、`sha1` 两行。
- 主代理需处理：更新 `DEPENDENCIES.md` 版本并补两行（用途／许可证／替代方案）；另发现 `sep-core/Cargo.toml` 的 dev-dependency `proptest = "1"` 亦未在登记表（若 R3.1 口径含 dev-dependency 可一并补）；建议增加 Cargo.toml 直接依赖集合与登记表比对检查（新增检查器属跨文件）。

### A-07（fixed）
- 文件：`sep-core/src/checks/academic.rs:208-234,932-938,1238-1262`
- 旧行为：`load_baseline` 在 `baseline/entries.json` 缺失、不可读、JSON 非法或 `entries` 非数组时静默返回空表；`sep check --all`（`strict=false`）下所有 pubinfo／版本钉校验被跳过且门为绿。
- 新行为：`load_baseline` 返回 `Result`；读取失败／非法 JSON／缺 `entries` 数组均返回错误；`run` 返回 `EXIT_DATA_ERROR`＋`E_DATA` 诊断，不受 `strict` 影响。
- 新增测试：`missing_or_corrupt_baseline_is_data_error_even_non_strict`（删台账、写坏 JSON、无 `entries` 字段三种夹具均断言 `EXIT_DATA_ERROR` 且带 `E_DATA`）。

### A-14（fixed）
- 文件：`sep-core/src/checks/doc_shape.rs:61-166,325-347`
- 旧行为：`check_rule_scope` 对 `rules/pipeline.json` 缺失／读失败／JSON 非法直接 `return issues`；`nodes`／`criteria_owner`／`criteria_carrier` 缺失或类型错误按空值处理，作用域闭合静默失效。
- 新行为：`rules/` 目录缺失、`pipeline.json` 读失败／JSON 非法／顶层非对象、缺 `nodes` 数组、缺 `criteria_owner` 或 `criteria_carrier` 对象、节点非对象／缺 `id`／缺 `criteria` 数组／元素非字符串均记为 `rule=config-invalid` 的 issue（`run` 命中即 `EXIT_VIOLATION`）。
- 新增测试：`corrupt_or_missing_pipeline_is_config_invalid_not_silent_green`（缺文件、截断 JSON、缺 `criteria_owner` 均断言出现 `config-invalid`；缺文件时 `run` 退出码为 `EXIT_VIOLATION`）。

### B-05（fixed）
- 文件：`sep-core/src/checks/math_zh.rs:411-466,468-493`
- 旧行为：`iter_targets` 静默忽略不存在／不可读路径；显式传入不存在路径时 `targets` 为空、`files=0`、`fails=0`，返回 `EXIT_OK`。
- 新行为：`iter_targets` 返回 `Result`；显式路径不存在报“目标路径不存在”；目录／`zh/` 读取失败显式报错；`run` 在 `targets` 为空时返回 `EXIT_INPUT_MISSING`＋`E_INPUT`，不再空集假绿。
- 新增测试：`missing_explicit_target_is_input_missing`（不存在显式路径 → `EXIT_INPUT_MISSING`＋`E_INPUT`；无 `zh/` 目录默认扫描同样为 `EXIT_INPUT_MISSING`）。

### B-06（fixed）
- 文件：`sep-core/src/checks/math_zh.rs:99-120,468-493`
- 旧行为：`load_data` 对 `tools/data/sep-macro-names.json`、`mathjax3-macros.json` 读取／解析失败用 `Value::Null`／空集合兜底，C1（SEP 宏未展开）静默关闭。
- 新行为：两个数据文件缺失／不可读／非法 JSON、`sep-macro-names.json` 顶层非对象、`mathjax3-macros.json` 缺 `needs_expansion` 数组均返回 `Err`；`run` 返回 `EXIT_DATA_ERROR`＋`E_DATA`。
- 新增测试：`missing_or_corrupt_data_is_data_error`（缺数据目录、宏表坏 JSON、缺 `needs_expansion` 均断言 `EXIT_DATA_ERROR`＋`E_DATA`）。

### B-07（fixed）
- 文件：`sep-core/src/checks/math_zh.rs:274-409,497-535`
- 旧行为：`check_file` 对 `axis::read_doc` 失败直接返回空 `Vec`；`run` 二次读取失败也静默丢弃 issues。
- 新行为：`check_file` 返回 `Result`，读失败带路径显式报错；`run` 收集读错误并返回 `EXIT_DATA_ERROR`＋`E_READ`；行号在 `check_file` 内一次计算，避免二次读取。
- 新增测试：`unreadable_doc_is_explicit_error`（对不存在目标直接调 `check_file` 断言 `Err`）。

### B-30（fixed）
- 文件：`sep-core/src/checks/register.rs:261-293,296-320`
- 旧行为：并行扫描闭包内 `axis::read_doc(p).unwrap_or_default()`，目标不可读按空文本扫描，报告 `sections/issues` 为空仍绿。
- 新行为：抽出 `scan_target` 返回 `Result`；读失败返回带相对路径的错误；`run` 汇总 IO 错误并返回 `EXIT_DATA_ERROR`＋`E_DATA`。
- 新增测试：`unreadable_target_is_explicit_error`（缺失目标调 `scan_target` 断言 `Err` 且消息含“读”）。

### B-31（fixed）
- 文件：`sep-core/src/checks/register.rs:243-259,284-292,306-320`
- 旧行为：`--init` 路径 `let _ = fs::create_dir_all(...)` 与 `let _ = fs::write(report_path(...), ...)` 忽略错误且非原子。
- 新行为：新增 `write_atomic`（同目录临时文件＋`rename`，失败清理临时文件并返回错误）；`scan_target` 建目录/写文件错误显式返回，`run` 返回 `EXIT_DATA_ERROR`＋`E_DATA`。
- 新增测试：`init_report_write_failure_is_propagated`（以文件阻塞 `state/axis` 目录，断言 `EXIT_DATA_ERROR`＋`E_DATA`）；`init_report_is_written_atomically_without_temp_residue`（正常 `--init` 后报告存在且无 `.tmp` 残留）。

### B-48（fixed）
- 文件：`sep-core/src/checks/standards_table.rs:46-63,88-96`
- 旧行为：`rules/README.md` 用 `std::fs::write` 原地覆盖，非原子。
- 新行为：新增 `write_atomic`（同目录 `.README.md.<pid>.<seq>.tmp` 临时文件＋`rename`，失败清理临时文件；仍走 `EXIT_DATA_ERROR`＋`E_WRITE`）。
- 新增测试：`write_atomic_replaces_by_rename_not_in_place`（对原文件建硬链接后原子写入：目标为新内容、硬链接仍为旧内容，证明替换非原地改写；并断言无 `.tmp` 残留）。

### C-41（fixed）
- 文件：`sep-core/src/compare.rs:446-461,620-623,666-668,708-729,1038-1060`
- 旧行为：`write_change_file` 对 `create_dir_all`／`fs::write` 均 `let _`，失败后仍把 `changes_file` 写入结果 JSON，信封与后续建账引用不存在的文件。
- 新行为：`write_change_file` 返回 `Result<(), String>`，仅成功后写 `changes_file`；两处调用失败时返回 `E_WRITE` 错误结果（退出码 2，不含 `changes_file`）；`run` 生成 `E_WRITE` 诊断（其他数据错误保留 `E_COMPARE`）。
- 新增测试：`compare_slug_change_file_write_failure_reports_e_write`（用文件阻塞 `specs/` 目录，断言 `compare_slug` 返回 `E_WRITE` 且无 `changes_file`，`run` 返回 `EXIT_DATA_ERROR` 且错误码 `E_WRITE`）。

### C-20（fixed）
- 文件：`sep-core/src/termbase/export.rs:16,79-176,224-239,352-373`
- 旧行为：`deterministic` 比较同一入参两次调用恒等；`field_equivalent` 用同一 `source/target` 非空计数再去数生成文本中的 `<langSet `，恒等，`--check` 永不失败且无法发现字段缺失。
- 新行为：新增 `verify_dca` 用 `roxmltree` 独立解析生成的 DCA XML，核对根元素／命名空间、termEntry 数与顺序/id、每条 `descrip` 字段集与值（对照 DCT `Record` 的 `descrip_lines`）、`langSet` 语言与 term 文本；`deterministic` 改为对反转输入顺序的副本重生成比对，验证排序确定性；错误逐条转 `E_FIELD_MISMATCH`。
- 新增测试：`independent_parse_detects_dropped_descrip_and_langset`（对合法生成文本 `verify_dca` 为空；删去一条 `definition` descrip 或一条 `zh-Hans` langSet 后断言检测到不匹配并含对应字段信息）。

### E-05（fixed）
- 文件：`sep-core/src/yuanwen.rs:511-642,771-773,801-869,888-1000`
- 旧行为：`entry_slug` 在补充件循环中立即写 `en/<letter>/<slug>.<base>.md`，随后才校验主 md 哨兵泄漏、写主 md、复制/删除资产，最后 `update_baseline` 直接 `fs::write`；任一步失败留下部分文件或 en/ 与 baseline 哈希不一致。
- 新行为：全部主件／补充件／资产清单先在内存生成并完成校验（主件与补充件都查哨兵泄漏；补充件标记非法即中止）；`prepare_baseline_update` 只读-改并返回新文本，不落盘；`commit_files` 事务式提交：先写全部临时文件（文本用 `Bytes`、资产用 `CopyFrom`），拒绝非普通文件目标，备份既有目标，按“主件→补充件→资产→baseline”顺序统一 `rename`（baseline 在最后），任一步失败删除已放置文件、恢复备份并清理临时文件；删除非图片资产改为先备份、成功后弃备份，失败可恢复。
- 新增测试：`entry_slug_baseline_failure_leaves_no_en_files`（baseline 无对应 slug 时返回 `EXIT_DATA_ERROR`，主件与补充件均未落盘、baseline 字节不变）；`commit_files_rolls_back_on_replace_failure`（目录目标被拒绝且不留下已放置文件／临时文件／备份，原目录内容完好）。

### E-11（fixed）
- 文件：`sep-core/src/yuanwen.rs:311-330,494-504,801-823,1757-1783`
- 旧行为：`article_from_html` 在 `BEGIN/END ARTICLE HTML` 缺失或逆序时退回 `html.to_string()`，整页 head／导航污染写出；`convert_supplement` 返回 `String` 无错误通道；主件与补充件处理不一致。
- 新行为：`article_from_html` 返回 `Result`，缺任一标记或逆序均报错；`article_and_stash` 传播错误（主件入口报 `E_ENTRY` 中止）；`convert_supplement` 改为返回 `Result<String, String>`，`entry_slug` 对补充件标记错误立即中止（`EXIT_INPUT_MISSING`＋`E_ENTRY`，且未写任何文件）。
- 新增测试：`article_markers_must_exist_and_be_ordered`（合法标记通过；缺 BEGIN、缺 END、逆序 4 例均 Err；`convert_supplement` 无标记 Err）；`malformed_supplement_markers_abort_before_any_write`（补充件无标记时主件／补充件均不落盘）。

### E-12（fixed）
- 文件：`sep-core/src/yuanwen.rs:1096-1165,1270-1328,1861-1881`
- 旧行为：`check_all` 对 `tasks/` 及子目录 `read_dir` 失败和迭代错误全部静默忽略；`tasks/` 缺失或为空时 `slugs` 为空仍返回 `EXIT_OK`、`entries:0`；`en/<letter>` 读取失败亦静默跳过。
- 新行为：`tasks/` 读取失败返回 `EXIT_INPUT_MISSING`＋`E_TASKS`；子目录读取失败返回 `EXIT_DATA_ERROR`＋`E_TASKS`；`skipped` 记录 `manifests`、非目录条目、无 `*.json` 的任务目录及原因；任务数为 0 时返回 `EXIT_VIOLATION`＋`E_TASKS`（附完整零计数 data）；`en/<letter>` 迭代/读取错误计入 `errors` 并记录 `en_dir_read_error`（缺失目录仍按 md_missing 处理，不双重计错）。
- 新增测试：`check_all_requires_tasks_dir_and_nonempty`（缺 `tasks/` → `EXIT_INPUT_MISSING`＋`E_TASKS`；仅有 `manifests` 与非目录文件 → 零任务 `EXIT_VIOLATION`＋`E_TASKS`，`skipped` 含两条路径及原因）。

## 跨文件／主代理需处理事项
1. `.markdownlint-cli2.jsonc`：补 `zh/SUMMARY.md`、`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 到 `ignores` 与 `globs` 负项（本切片无所有权）。
2. `DEPENDENCIES.md`：按 E-15 更新 7 项版本并补 `base64`／`sha1` 行；视口径补 `proptest` dev-dependency；可增 Cargo.toml 与登记表一致性检查。
3. `check_all` 的“显式 allow-empty”参数：当前 CLI `cli/catalog.rs` 不在本切片所有权，未加该开关；现实现为空任务一律 `EXIT_VIOLATION`。若需 `--allow-empty` 需主代理在 CLI 接线。

## 验证说明
- 未运行 `cargo`／`rustc` 编译或测试（按切片规则由主代理统一运行）。
- 已对 8 个改动 Rust 文件执行 `rustfmt --edition 2024 --check`（全通过），保证语法可解析与格式一致。
- 新增回归测试共 16 个：academic 1、doc_shape 1、math_zh 3、register 3、standards_table 1、compare 1、export 1、yuanwen 5。
