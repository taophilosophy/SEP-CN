# 073-K3 第三批 low 修复切片 2 报告

范围：`state/k3-b3/slice-2.tsv` 的 9 条（D-22／D-23／D-33／B-13／B-19／B-56／B-57／C-46／C-45）。
所有权文件：`sep-core/src/campaign.rs`、`sep-core/src/checks/mulu.rs`、`sep-core/src/checks/prose.rs`、`sep-core/src/checks/tables_images.rs`、`sep-core/src/drift_scan.rs`、`sep-core/src/merkle.rs`。
未运行 cargo／rustc；未提交；未调用子代理。

## 逐条结论

### D-22（campaign.rs:92，非原子写盘）— fixed
- 旧行为：`save_ledger` 直接 `std::fs::write` 覆盖账本，中断会留下截断 JSON。
- 新行为：新增 `write_atomic`（`campaign.rs:87-109`），同目录临时文件写入后 rename，失败清理临时文件；rename 在目标已存在且失败时按仓库既有模式先删旧再改名；`save_ledger` 改走该助手（`campaign.rs:111-115`）。
- 测试：
  - `write_atomic_replaces_and_leaves_no_temp`（`campaign.rs:739`）：两次覆盖写内容正确、目录无 `.tmp` 残留；目标为目录时显式报错且不留临时文件（旧代码无该助手，测试在旧代码上不可通过）。
  - `save_ledger_roundtrips_without_temp_residue`（`campaign.rs:766`）：Init 写账本与二次 `save_ledger` 后目录仅有 `ledger.json`，内容可解析且更新生效。

### D-23（campaign.rs:385，输入校验）— fixed
- 旧行为：`Advance`／`Release` 不校验批次格式，`Advance bogus` 会把 bogus 永久写入账本；`Release bogus` 落到未认领分支返回 1。
- 新行为：`Release`（`campaign.rs:409-413`）与 `Advance`（`campaign.rs:433-437`）先做 `BATCH_RE` 校验，非法返回退出码 2（与 `Claim`／`Slugs` 一致）。
- 测试：`advance_and_release_reject_invalid_batch`（`campaign.rs:790`）：非法 Advance／Release 均为退出码 2，账本无 bogus 键。

### D-33（campaign.rs:162，静默兜底/计数失真）— fixed
- 旧行为：任务 JSON 读取或解析失败静默跳过，不告警。
- 新行为：`batch_counts` 增加 `warnings` 出参（`campaign.rs:165-210`）：实验文件不存在按正常未建任务处理；解析失败或缺 `state` 字段发 `W_TASK_PARSE`，读取失败发 `W_TASK_READ`；`Status`（`campaign.rs:324-357`）与 `Next`（`campaign.rs:490-521`）把告警挂到 `Envelope.warnings`（告警不改退出码，符合 Envelope 契约）。
- 测试：`status_surfaces_corrupt_or_unreadable_task_files`（`campaign.rs:817`）：损坏 JSON 与目录占位的任务文件产生 2 条告警（分别含 `W_TASK_PARSE`／`W_TASK_READ`），退出码仍 0，total=2 done=0。

### B-13（mulu.rs:39-45,97-100，路径穿越）— fixed
- 旧行为：`summary_key` 仅剥一次 `../`，`../../x.md` 得到 `../x.md`，`root.join` 可越出仓库根做存在性探测。
- 新行为：`summary_key -> Option<String>`（`mulu.rs:66-78`），经 `normalize_key`（`mulu.rs:39-63`）按 `/` 与 `\` 分段规范化，拒绝绝对路径、盘符、越过基准的 `..`；非法 SUMMARY 路径与 mu-lu-s 链接均记入 `broken` 而不再探测仓库外（`mulu.rs:100-143`）。
- 测试：`escaping_paths_are_flagged_broken_not_probed`（`mulu.rs:326`）：仓库外真实存在文件时，`../../...` 在 SUMMARY 与 mu-lu-s 均报 broken=2、summary_paths=1、not_in_summary 为空、退出 1（旧代码会判为有效并 EXIT_OK）。既有 `helpers_unescape_and_fake` 因签名变化最小调整为 `Some(...)` 并补越界断言。

### B-19（prose.rs:207-210，静默兜底）— fixed
- 旧行为：`check_file` 读取失败返回空 `Vec`，无诊断。
- 新行为：读取失败返回 `read-error` Issue（line 0，带路径，`prose.rs:213-221`）；`run` 识别 `read-error` 并映射为 `EXIT_INPUT_MISSING` + `E_INPUT_MISSING` 错误（`prose.rs:176-211`），符合文件头“路径不可读显式 exit 2”的契约。
- 测试：`unreadable_file_is_reported_not_silently_clean`（`prose.rs:364`）：不存在文件经 `check_file` 返回 1 条 `read-error` 且含“读文件失败”。

### B-56（tables_images.rs:459-468，非原子写盘）— fixed
- 旧行为：`let _ = fs::write` 写 `state/tables-images-report.json`，忽略错误且非原子；创建目录失败也静默。
- 新行为：新增 `write_atomic`（`tables_images.rs:357-381`），报告先写同目录临时文件再 rename；写入／建目录失败返回 `EXIT_DATA_ERROR` + `E_WRITE`，成功后才设置 `report` 字段（`tables_images.rs:513-527`）。
- 测试：
  - `report_write_failure_is_explicit_error`（`tables_images.rs:798`）：`state` 被普通文件占位时返回 DATA_ERROR 且含 `E_WRITE`。
  - `report_is_written_atomically_without_temp_residue`（`tables_images.rs:809`）：成功后 `state/` 仅有报告文件。

### B-57（tables_images.rs:274-302,436，校验器假绿）— fixed
- 旧行为：`iter_zh`／目录遍历失败退化为空列表，空集跑完 EXIT_OK。
- 新行为：`dir_files_sorted`／`iter_zh`／`iter_yuanwen` 返回 `Result`（`tables_images.rs:276-338`），目录缺失、读取失败、目录项错误均显式报错；`run` 把 Err 映射为 `EXIT_INPUT_MISSING` + `E_INPUT_MISSING`，且 `files.is_empty()` 也显式报错（`tables_images.rs:466-492`），不再空集假绿；`corpus` 经 `?` 传播遍历错误（`tables_images.rs:389-408`）。`--yuanwen` 的 `en` 缺失同属该类一并显式化。
- 测试：`run_errors_when_zh_dir_missing_or_empty`（`tables_images.rs:781`）：缺 `zh`、空 `zh`、缺 `en`（yuanwen 模式）均返回 EXIT_INPUT_MISSING 且错误消息指明目录；既有 `iter_zh_covers_current_layout`（`tables_images.rs:747`）最小调整为 `.expect("iter_zh")`。

### C-46（drift_scan.rs:203-204，抓取失败显式化）— fixed
- 旧行为：`ok = total == 0 || (非 failure 计数之和 > 0)`；failure 不置非零，total==0 也放行。
- 新行为：`total == 0` 在发包前直接返回 `EXIT_INPUT_MISSING` + `E_INPUT_MISSING`，并按是否传 `--only` 给出范围化消息（`drift_scan.rs:109-120`）；`scan_exit`（`drift_scan.rs:48-57`）保证 `failure > 0` 即 `EXIT_VIOLATION`，替代旧公式（`drift_scan.rs:223-224`）。
- 测试：`scan_exit_handles_failure_and_empty_scope`（`drift_scan.rs:257`）覆盖 failure／空范围取值；`zero_scope_is_explicit_error`（`drift_scan.rs:265`）用无词条基线验证无过滤与 `--only` 过滤为空均显式报错且不发网络请求。

### C-45（merkle.rs:266-275,291-295，路径穿越／静默兜底）— fixed
- 旧行为：`verify` 直接 `root.join(manifest path)` 读文件，不拒绝 `..`／绝对路径；`form` 未知字符串静默走 `set_root`。
- 新行为：新增 `is_safe_manifest_path`（`merkle.rs:244-253`），拒绝空路径、反斜杠、绝对路径及非 `Normal` 组件（`..`／`.`／盘符）；`verify` 对缺失／未知 `form` 返回 `EXIT_DATA_ERROR` + `E_FORM`，对缺失 `files[].path` 返回 `E_MANIFEST`，对越界路径返回 `E_PATH`（`merkle.rs:252-306`）。
- 测试：
  - `verify_rejects_unknown_form_with_e_form`（`merkle.rs:463`）：把合法 set 清单的 form 改为 bogus，旧代码按 set 校验返回 OK，新代码返回 DATA_ERROR/E_FORM。
  - `verify_rejects_escaping_paths`（`merkle.rs:485`）：对仓库外真实文件构造 `../` 与绝对路径清单（根哈希匹配），旧代码会校验通过，新代码均返回 DATA_ERROR/E_PATH。

## 跨文件影响与主代理注意点
- 未修改所有权外任何文件。
- `prose::check_file` 签名未变，但读取失败时新增 `rule = "read-error"` 的 Issue；`checks/grammar.rs` 对所有 prose issue 有既有映射（未知规则落 `G-12`），无需改接线。
- `mulu::run` 的 `broken` 数组现在也可能包含来自 SUMMARY 的越界路径项（仍为 `[行号, 原始路径]` 二元数组，结构未变）。
- `merkle verify` 现在要求 manifest 必须有合法 `form` 字段（`merkle build` 始终写入）；若存在旧的缺 form 手写清单，会转为显式 `E_FORM` 错误。
- `drift-scan` 在 `--limit 0` 或过滤后无词条时由原来的退出 0 改为显式退出 2；这是 C-46 要求的范围化报错，若主代理要保留 `--limit 0` 空跑语义请复核。
- `tables-images --yuanwen` 缺 `en/` 与 `--corpus` 遍历失败现在显式报错（同一缺陷类的对称收口）。
- 当前共享工作树里还有其他切片代理对非本切片文件的改动；本切片仅改了上述 6 个所有权文件。

## 未运行编译测试说明
按切片硬性边界未运行 `cargo`／`rustc`（含 test／clippy），仅做静态阅读、diff 核对，并用 `rustfmt --edition 2024 --check` 对 6 个所有权文件做格式静态检查（已通过）；编译与测试由主代理统一执行。新增测试均按 `#[cfg(test)]` 内最小夹具编写，围绕旧行为会失败／新行为通过的核心不变量构造。
