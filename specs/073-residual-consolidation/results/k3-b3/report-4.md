# 073-K3 第三批 low 修复切片 4 报告

范围：`state/k3-b3/slice-4.tsv` 的 10 条（E-16／E-20／E-21／A-24／B-43／B-44／B-45／B-47／D-20／C-25）。
所有权文件：`.github/workflows/sonar.yml`、`rules/pipeline.json`、`sep-core/src/checks/gen_en_summary.rs`、`sep-core/src/checks/stages.rs`、`sep-core/src/checks/standards.rs`、`sep-core/src/fetch.rs`、`sep-core/src/termbase/coverage.rs`。
未运行 cargo／rustc；未提交；未调用子代理。仅改动上述 7 个文件，新增 15 个回归测试。

## 逐条结论

### E-16（.github/workflows/sonar.yml:42，CI 策略／规则冲突）— fixed
- 旧行为：scan 步骤传 `-Dsonar.qualitygate.wait=true`，质量门失败会令步骤非零并阻断 push／PR，与 `rules/05/rust-engineering.md` R7.4“分析类只产报告，不阻断，除非另立 ADR”冲突。
- 新行为：移除 `-Dsonar.qualitygate.wait=true`，并在步骤参数上方注明 R7.4 口径；Sonar 仍上传分析、质量门结果在 Sonar 界面可见，但不再阻断 CI。
- 改动位置：`.github/workflows/sonar.yml:36-42`。
- 测试：纯 CI 配置变更，无同文件 Rust 测试落点；已核对 `state/sonar-project.properties` 无 `qualitygate` 相关键（`grep` 退出 1），未改任何门禁口径。

### E-20（rules/pipeline.json:604，规则与机器事实源不一致）— fixed
- 旧行为：sg-03 的 `does` 写“CI 全绿（14 项门禁）”，与 `sep-core/src/checks/all.rs` 的 30 门方案及 `sep check --list-gates` 唯一事实源不一致。
- 新行为：改为“CI 全绿（门禁清单以 sep check --list-gates 为准）”，不再复制门禁项数。
- 改动位置：`rules/pipeline.json:604`。
- 测试：新增 `sg03_points_to_list_gates_without_hardcoded_count`（`stages.rs:1933`），断言 sg-03 的 CI 条目含 `--list-gates` 且不含“项门禁”；旧文案下必失败。

### E-21（rules/pipeline.json:796，规则与机器事实源不一致）— fixed
- 旧行为：`check_junk` 登记在 `criteria_carrier`（hard，`sep-core/src/checks/junk.rs`），但 `criteria_owner`／`criteria_domain` 均无该键且无节点归属；S6 只遍历 owner 键，故该承载体漏检且现有门禁仍绿。
- 新行为：
  - 将 `check_junk` 从 `criteria_carrier` 移出，单列为顶层 `infrastructure_gates`（注明“非节点判据的基础设施门……不参与 S2/S5/S6 判据域闭环”）；`rules/pipeline.json:915-923`。
  - S6 的“判据对象域已登记”改为覆盖 `criteria_owner` 与 `criteria_carrier` 全部判据键（去重排序），承载体漏登记 domain 即红；`stages.rs:497-512`。
  - `criteria_domain_note` 补充说明 S6 覆盖两类判据键；`rules/pipeline.json:952`。
- 测试：
  - `s6_carrier_key_without_domain_is_red`（`stages.rs:1922`）：向 `criteria_carrier` 注入未登记 domain 的 `ghost_gate`，断言 S6“判据对象域已登记”失败（旧代码只查 owner 会漏检）。
  - `check_junk_lives_in_infrastructure_gates`（`stages.rs:1949`）：断言 `criteria_carrier` 无 `check_junk`，且 `infrastructure_gates.check_junk` 为 rust 且 `path` 指向存在文件。

### A-24（sep-core/src/checks/gen_en_summary.rs:189，非原子写盘）— fixed
- 旧行为：`if let Some(parent) = target.parent() { let _ = std::fs::create_dir_all(parent); }` 吞掉建目录错误，随后 `std::fs::write(&target, &built.text)` 直接覆盖 `en/SUMMARY-en.md`，中断会留下截断生成物。
- 新行为：新增 `write_atomic`（`gen_en_summary.rs:143-166`）：同目录临时文件 `.SUMMARY-en.<pid>.tmp` 写入后 rename；建目录失败、写临时文件失败、替换失败均返回错误并清理临时件；`run` 改走该助手（`gen_en_summary.rs:211-215`），沿用 `EXIT_DATA_ERROR`＋`E_SUMMARY` 契约。
- 测试：
  - `run_write_is_atomic_and_mkdir_failure_is_explicit`（`gen_en_summary.rs:316`）：目标父路径被普通文件占据时返回 `EXIT_DATA_ERROR` 且错误含“建目录失败”（旧实现静默建目录后由 `fs::write` 报 OS 错误）；正常写回后内容正确且 `en/` 无 `.tmp` 残留。
  - `write_atomic_cleans_tmp_on_replace_failure`（`gen_en_summary.rs:350`）：目标被目录占据时返回含“替换”的错误，且目录无临时件残留。

### B-43（sep-core/src/checks/stages.rs:1314-1317,1332,1339-1343，静默兜底）— fixed
- 旧行为：`write_ban` 对不可读的 tasks／journal 文件返回空 `Vec`，对非法 JSON（tasks 整文件、journal 逐行）静默跳过，阶段号／campaign 号写入可能漏检。
- 新行为：`write_ban` 改为 `Result<Vec<String>, String>`（`stages.rs:1502-1566`）：tasks 读取失败报“…不可读”、解析失败报“…非法 JSON”；journal 读取失败同上、逐行解析失败报“…第 N 行非法 JSON”（空行跳过）；`stage_track` 把错误作为 ST8 红项 detail（`stages.rs:1311-1320`）。
- 测试：
  - `st8_invalid_task_json_is_explicit_error`（`stages.rs:2013`）：损坏 task JSON 返回含 `broken.json` 与“非法 JSON”的错误。
  - `st8_invalid_journal_line_is_explicit_error`（`stages.rs:2024`）：journal 第 2 行损坏返回含 `events.ndjson` 与“第 2 行”的错误。
  - `st8_bad_task_json_marks_stage_track_red`（`stages.rs:2035`）：经 `evaluate` 跑临时树，ST8“tasks／journal 无阶段号写入”变红且 detail 含 `broken.json`（旧代码会绿）。
- 既有测试调整：`st8_stage_token_in_tasks_is_red` 由 `write_ban(&d).is_empty()` 最小调整为 `write_ban(&d).expect("write_ban").is_empty()` 并清理临时目录；原断言语义不变。

### B-44（sep-core/src/checks/stages.rs:1230，规则与实现不一致）— fixed
- 旧行为：ST13 本地 `token_re` 仅匹配 ISO／GB／CY/T，DA/T、ASTM、SAE 被忽略；`std_base` 也只识别旧前缀。
- 新行为：标准号解析统一收口到 `checks/standards.rs`：
  - `pub(crate) fn std_tokens(text)`（`standards.rs:29-36`）与 `pub(crate) fn std_base(s)`（`standards.rs:37-44`）供 V5 与 ST13 共用；ST13 改用 `std_tokens`＋共享 `std_base`（`stages.rs:1444-1452`），删除本地 `token_re`／`std_base`。
  - `STD_RE` 扩展覆盖 ASTM／SAE 字母代号（如 `ASTM F2575-25`）与下划线日期后缀（如 `SAE J2450_201608`），`STD_BASE_RE` 规范化基含 DA/T、ASTM、SAE（`standards.rs:13-24`）；V5 的 `citation_resolution` 同步复用 `std_tokens`（`standards.rs:118-123`）。
- 测试：
  - `std_tokens_and_base_cover_da_t_astm_sae`（`standards.rs:353`）：断言 DA/T／ASTM／SAE 及 GB/T 多段号 token 提取与 `std_base` 去版本后缀结果。
  - `st13_covers_da_t_astm_sae`（`stages.rs:1976`）：临时 `rules/standards.json` 登记 `DA/T 22`，阶段标准混入未登记 `DA/T 9999-2025`、`ASTM F9999-25`、`SAE J9999_209901`，断言 ST13 全部检出而未登记的 DA/T 22 不误报（旧 token_re 完全漏检后三者）。
- 备注：以 node 模拟新 `STD_RE`＋`variants` 扫描现行 `rules/**/*.md`（排除 adr／reference），未解析集合保持 0，V5 对当前仓库无新增红项。

### B-45（sep-core/src/checks/stages.rs:181-183，校验器假绿）— fixed
- 旧行为：`by: HashMap<String, &Value> = nodes.iter().map(|n| (s(n, "id"), n)).collect();` 重复节点 id 静默覆盖，S1／S7 均不报重复。
- 新行为：在 S7 统计管线节点 id 频次，`登记表与管线一一对应` 的通过条件改为 `reg_ids == ids && dup_ids.is_empty()`，重复时 detail 给出 `管线重复=[...]`（`stages.rs:586-623`）。未新增结果行，保持 `check_stages` 黄金案例结果条数与名称不变。
- 测试：`s7_duplicate_node_id_is_red`（`stages.rs:1962`）：向管线追加重复 `ex-01` 节点，断言 S7“登记表与管线一一对应”失败且 detail 含 `ex-01`（旧代码集合相等仍绿）。

### B-47（sep-core/src/checks/standards.rs:43-70,170-178，校验器假绿）— fixed
- 旧行为：`walk` 对 `read_dir` 失败静默返回；规则文件读取失败静默跳过；`rules/` 下无 md 时 `texts` 为空，V5 未解析集合为空而判过。
- 新行为：`rules_texts` 改为 `Result<Vec<(String, String)>, String>`（`standards.rs:63-74`）：规则目录缺失、目录不可读／遍历失败、规则 md 读取失败均显式报错；扫描结果为空（无 md）也报“规则目录无 md 文件”；`run` 将错误映射为 `EXIT_INPUT_MISSING`＋`E_STANDARDS`（`standards.rs:175-181`）。`walk` 同步改为 `Result<(), String>` 且传播文件读取错误（`standards.rs:76-98`）。
- 测试：`run_reports_rules_dir_without_markdown`（`standards.rs:366`）：`rules/` 仅有 `standards.json`、无 md 时返回 `EXIT_INPUT_MISSING` 且错误含“无 md”（旧代码空 texts 假绿返回 `EXIT_OK`）。

### D-20（sep-core/src/fetch.rs:380，静默兜底／报告完整性）— fixed
- 旧行为：`--json-out` 与 `--md` 两处 `let _ = fs::write(...)` 忽略写入失败；父目录不存在或只读时命令仍按 changed 返回 0／1 且无错误。
- 新行为：新增 `write_report_file`（`fetch.rs:302-322`）：先 `create_dir_all` 建父目录，再同目录临时文件＋rename 原子替换，任一步失败返回错误并清理临时件；`catalog_drift` 对 JSON 序列化失败、`--json-out` 写入失败、`--md` 写入失败均返回 `EXIT_DATA_ERROR`＋`E_WRITE`（`fetch.rs:401-416`）。
- 测试：
  - `catalog_drift_creates_report_parents_and_writes_files`（`fetch.rs:1259`）：嵌套不存在的 `reports/nested` 目录自动创建，JSON 可解析、MD 含“上游目录漂移巡检”、无 `.tmp` 残留（旧代码静默不写盘）。
  - `catalog_drift_reports_write_failure_with_e_write`（`fetch.rs:1290`）：`--json-out` 目标被目录占据时返回 `EXIT_DATA_ERROR` 且含 `E_WRITE`；`--json-out` 成功而 `--md` 目标被目录占据时同样返回 `EXIT_DATA_ERROR`＋`E_WRITE`（旧代码两种均静默成功）。

### C-25（sep-core/src/termbase/coverage.rs:106-114,218-229，静默跳过）— fixed
- 旧行为：`resolve_doc` 找不到 zh 文件、zh 读取失败、`load_en` 找不到 en 镜像（返回空串）均 `continue`，`docs_checked` 不计且始终 `EXIT_OK`；`--docs` 传错路径得 `checked=0` 仍绿。
- 新行为：
  - `resolve_doc` 改 `Result<PathBuf, String>`（`coverage.rs:106-117`），`load_en` 改 `Result<String, String>`（`coverage.rs:119-153`）：缺 en 文件／不可读报“en 镜像缺失或不可读…”，去围栏与尾节后正文为空报“en 正文为空…”。
  - 显式 `--docs` 路径不存在：收集 `E_DOC` 诊断并返回 `EXIT_INPUT_MISSING`（`coverage.rs:232-243,293-295`）；自动模式解析失败、zh 读取失败、en 缺失均记入 `data.missing`（`{doc, reason}` 数组）且不计入 `docs_checked`（`coverage.rs:244-262,296-302`），正常文档照常检查。
- 测试：
  - `run_reports_missing_en_and_rejects_unknown_explicit_doc`（`coverage.rs:461`）：仅有 zh、无 en 镜像时 `EXIT_OK` 但 `docs_checked=0`、`missing.len()=1` 且 reason 含“en 镜像缺失”；显式 `zh/a/nonexistent.md` 返回 `EXIT_INPUT_MISSING` 且含 `E_DOC`（旧代码两种都静默绿）。
- 既有测试调整：`load_en_strips_fences_and_reference_tail` 中“缺 en 文件 → 空”的最小断言随签名调整改为 `expect_err` 且错误含“en 镜像缺失”；原测试其余断言不变。

## 跨文件影响／主代理需处理事项

1. **E-16**：`rules/05/ci-workflows.md:9` 对 `sonar.yml` 的描述仍写“`qualitygate.wait=true`”，请主代理同步为“不等待质量门（按 R7.4 分析类只产报告不阻断）”；本次未改该文件（不在所有权内）。`state/sonar-project.properties` 无需改动（无 qualitygate 键）。
2. **E-20**：`.github/workflows/checks.yml:82` 注释仍写“其余 27 门保持浅克隆”，请主代理同步为不复述数字或改指 `sep check --list-gates`；本次未改该文件（不在所有权内）。
3. **E-21**：`rules/pipeline.json` 新增顶层键 `infrastructure_gates`；如规则文档或审计脚本枚举 `pipeline.json` 顶层键，请主代理按需同步。现有 `doc_shape` 只校验 owner／carrier 闭合，不受影响。
4. **B-44**：统一解析函数为 `checks::standards::{std_tokens, std_base}`（`pub(crate)`）；`STD_RE` 扩展了 ASTM／SAE 字母代号与下划线日期后缀，当前仓库 V5 模拟零新增未解析，主代理实跑 `sep check standards`／`sep check stages` 时留意确认。

## 未运行编译／测试说明

- 按切片边界未运行 `cargo`／`rustc`／`cargo test`／`cargo clippy`，未提交。
- 已做静态核对：逐处阅读改动与调用方；`rustfmt --edition 2024 --check` 对 5 个改动 Rust 文件通过（解析＋格式）；`git diff --check` 通过；`node` 校验 `rules/pipeline.json` 合法性及 carrier／domain 闭环（`carrier-not-domain=[]`）、并以 node 复核 `STD_RE`／`std_base` 对夹具与现行 `rules/**/*.md` 的结果；扫描全库 `tasks/**/*.json` 与 `journal/**/*.ndjson` 均无解析错误，避免新增 ST8 读取／解析红项。
