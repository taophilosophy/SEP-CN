# 073-K3 第二批 slice-6 修复报告

仓库根：`C:\Users\ykla\Documents\SEP-CN`
范围：`state/k3-b2/slice-6.tsv`，15 条 medium（E-14、E-07、E-09、E-13、C-33、B-02、B-46、B-54、B-55、E-06、C-21、C-48、C-49、C-50、C-51）。
所有权文件（9 个；实际修改 8 个）：`.github/workflows/sonar.yml`（未改，见 E-14）、`sep-core/src/assembly/article_ledger_extract.rs`、`sep-core/src/catalog_snapshot.rs`、`sep-core/src/checks/math.rs`、`sep-core/src/checks/standard_monitor.rs`、`sep-core/src/checks/tables_images.rs`、`sep-core/src/convert_extract.rs`、`sep-core/src/termbase/tbx_export.rs`、`sep-core/src/xref.rs`。未提交。

未运行 `cargo`／`rustc` 编译或测试；已对上述 8 个 Rust 文件运行 `rustfmt --edition 2024 --check`（全部通过，且已格式化）。

## 逐 finding 结论

| ID | 结论 | 旧行为 → 新行为 | 改动位置 | 新增回归测试 |
| ---- | ---- | ---- | ---- | ---- |
| E-14 | blocked（跨文件越界） | `.github/workflows/sonar.yml` 本身已是正确基线（`multicriteria=e1..e5`，e5 为 `rust:S4790`／`article_ledger_extract.rs`）；缺陷实体在所有权外的 `state/sonar-project.properties`（`e1..e9`，e5-e8 仍为已删 `tools/*.py` 的 Python 规则、e9 为重编号前的 article_ledger）。该文件（`/state` gitignored，未跟踪）本切片不得改。建议补丁见下。 | 无（未改所有权文件） | 无（配置项） |
| E-07 | fixed | `build` 直接 `root.join("html").join(slug)` 与 `root.join(md_rel)` → 入口先对 `slugs` 与 `drop_slugs` 逐个 `slug::is_valid`，非法即 `Err("非法 slug: …")`；html、yuanwen.md、旧账、输出父目录与输出文件在读写前均 canonicalize 并校验 `starts_with(root_canon)`；baseline 的 `yuanwen.md` 拒绝绝对路径与 `..`（越界直接 `Err`，不读取外部文件）。`cli::ledger_build` 调用本函数，故 CLI 也获得校验与 `EXIT_DATA_ERROR`。 | `sep-core/src/assembly/article_ledger_extract.rs:1745-1899` | `k3_build_rejects_invalid_slugs_and_path_traversal`（`../outside`、`a/b`、`a\b`、`-lead`、空串、`/tmp/x` 作为 slug／drop 均 Err；baseline md 指向仓库外绝对路径时 Err 且含“越界”） |
| E-09 | fixed | `extract_math_dollars` 以字节下标构造 `body[i..]`，body 含非 ASCII 且含 `$` 时在字符中间 panic → 改为直接在 `bytes` 上比较 `b'\\'`＋`b'$'` 前缀，不再按字节下标切 `&str`（语义与原算法等价）。 | `sep-core/src/assembly/article_ledger_extract.rs:404-420` | `k3_extract_math_dollars_handles_unicode_bodies`（`\(α$\)` 得 `d` 不 panic；`\(α\$ β$\)` 得 `bd`） |
| E-13 | fixed | 缺 html／缺 B1E1／正文区间非法／baseline 无 md／md 缺失或不可读均静默 `continue`／`.ok()`，返回 `Ok((0,0))` 且空结果覆盖旧账 → 全部收集进 `skipped`（含 slug 与原因）；任一跳过即 `Err`（错误信息含 `skipped` 与 JSON 列表，`ledger_build` 映射为 `EXIT_DATA_ERROR`/`E_LEDGER`）且不写回；全量模式额外拒绝 0 条结果覆写旧账；成功路径行为与返回 `(processed, total)` 不变。 | `sep-core/src/assembly/article_ledger_extract.rs:1761-1899` | `k3_build_reports_skips_and_refuses_empty_full_overwrite`（空 baseline 全量 Err 且旧账保留；请求不存在 slug／无标记 html／缺 md 分别 Err 且旧账保留；有效条目成功并入旧账得 total=2） |
| C-33 | fixed | `--snap` 直接 `catdir.join(name)`（`..`／绝对路径可读仓库外文件） → 新增 `confined_snapshot`：`catdir` 与目标均 canonicalize，目标须 `starts_with(catdir_canon)`，否则 `E_SNAPSHOT`/`EXIT_DATA_ERROR`（消息含“越界”）；不存在仍报 `EXIT_DATA_ERROR`。 | `sep-core/src/catalog_snapshot.rs:164-194` | `snapshot_rejects_path_outside_catalog`（`../outside.html`、仓库外绝对路径、前缀相同的 `../_catalog-evil/…` 均 `EXIT_DATA_ERROR` 且消息含“越界”） |
| B-02 | fixed | `check_entry` 对 yuanwen md 读取失败 `return (0, [], [])`，该词条公式检查静默跳过 → 记录 `missing` 条目 `{kind:"md-unreadable", excerpt:…}`；`run` 汇总后退出码变为 `EXIT_VIOLATION`（契约 `missing` 即失真）。 | `sep-core/src/checks/math.rs:70-83` | `missing_yuanwen_md_is_reported_not_skipped`（缺 md 时 `EXIT_VIOLATION` 且 `missing` 含 `slug=a`、`kind=md-unreadable`） |
| B-46 | fixed | 必填字段判空用 `!v.to_string().trim_matches('"').trim().is_empty()`，JSON `null`→“null”、`[]`→“[]”、`{}`→“{}” 均误判存在 → 新增类型感知 `is_blank`：`null`／空白字符串／空数组／空对象为缺，布尔与数字（含 `0`）为显式值。 | `sep-core/src/checks/standard_monitor.rs:9-45` | `null_and_empty_containers_count_as_missing`（`owner=null`、`watch=[]`、`trigger={}`、`std="  "` 均报“缺 <key>”；`checked=0`、`watch=false` 不报缺） |
| B-54 | fixed | `parse_tables` 先更新 `heading` 再在非表行分支关闭表块，表格紧邻下一 H2 时块 heading 被写成下一节标题 → 遇到 H2 先以旧 heading 关闭当前表块、重置 `start`，再更新 heading；表格／围栏分支逻辑不变。 | `sep-core/src/checks/tables_images.rs:92-111` | `table_block_keeps_heading_when_next_h2_follows`（`## 学术工具` 表块紧邻 `## 下一节`：两块 heading 分别为“学术工具／下一节”，且仍报 `academic-table`） |
| B-55 | fixed | `check_file` 读失败 `return Vec::new()` 静默判净 → 返回单条 issue `(0, "read-error", "读文件失败 <path>：<err>")`；`HARD_RULES` 增补 `"read-error"`，`--gate` 下计入 `hard` 并置 `EXIT_VIOLATION`（`E_HARD` 文案同步更新）；模块头注同步。 | `sep-core/src/checks/tables_images.rs:28,149-157,495-500` | `unreadable_file_is_reported_not_silently_clean`（不存在的 md 返回 `read-error`、消息含文件名、`HARD_RULES` 含 `read-error`） |
| E-06 | fixed | `extract` 不校验 slug（`../../tmp/x` 或绝对路径可读写仓库外），`--to` 可为任意路径且相对路径按 CWD 解析 → 入口对全部 slugs 先 `slug::is_valid`（非法返回 `EXIT_INPUT_MISSING`/`E_SLUG`，与其它 convert 命令一致）；`--to` 相对路径按仓库根解析，`confine_output` 拒绝 `..` 并对最深已存在祖先 canonicalize 后校验 `starts_with(root_canon)`，越界返回 `EXIT_DATA_ERROR`/`E_EXTRACT`；source 在仓库内也做 canonicalize 越界检查；默认输出仍为 `html/<slug>.txt`（slug 合法化后固定）。 | `sep-core/src/convert_extract.rs:103-213` | `extract_rejects_invalid_slug_before_path_use`（7 个非法 slug 均 `EXIT_INPUT_MISSING`＋`E_SLUG` 且无落盘）；`extract_confines_output_paths_to_root`（默认 `html/alpha.txt`；相对 `--to` 落仓库根；仓库外绝对路径与 `../escape.txt` 均拒绝且不落盘） |
| C-21 | fixed | `write_sample` 对 out_tbx、views_dir、两份视图 md 的写入全部 `let _` 忽略，`run` 仍 `EXIT_OK` → `write_sample` 返回 `Result<Vec<Rec>, String>`，逐项收集写入／建目录错误，任一失败以 `E_WRITE`＋`EXIT_DATA_ERROR` 返回；全成功路径不变。 | `sep-core/src/termbase/tbx_export.rs:592-629,690-696` | `sample_write_failures_return_e_write`（out 父目录缺失、views 被普通文件占位两种失败均 `EXIT_DATA_ERROR` 且含 `E_WRITE`） |
| C-48 | fixed | `src_fetch` 的 slug 未校验直接进 URL／路径，可 `../` 跨目录写，Windows `\` 同理 → 入口先对全部 slugs `slug::is_valid`（非法 `EXIT_INPUT_MISSING`/`E_XREF_SLUG`，不发起抓取）；构造 `src/<edition>/<slug>.jsonl` 后校验 `starts_with(root/baseline/xref/src)`；写盘前 `create_dir_all` 错误显式入 `failed`，并在建目录后 canonicalize 校验目录仍在仓库根内；URL 因白名单 slug 不再可注入路径段。 | `sep-core/src/xref.rs:914-922,983-1033` | `k3_src_fetch_rejects_invalid_slug_before_fetch`（7 个非法 slug 均 `EXIT_INPUT_MISSING`＋`E_XREF_SLUG`，在解析版次／抓取前返回） |
| C-49 | fixed | `src_fetch` 幂等只查 `join_rel(...).is_file()`；`audit_src_manifest` 只查存在 → 幂等判据新增 `manifest.norm_sha256 == 新算 norm_sha` 且盘上文件复算 SHA-256 == 新算 norm_sha（任一不符即重抓）；审计对 `norm_sha256` 非空的 OK 记录复算盘上文件 SHA-256 比对，不符报违规，读失败也报违规。历史 255 条无 `norm_sha256` 的旧记录（见下）暂按现状保留。 | `sep-core/src/xref.rs:678-694,997-1018` | `k3_audit_flags_tampered_src_hash`（未篡改 manifest+文件 `run` 通过；追加篡改后 `EXIT_VIOLATION` 且 violations 含 “SHA-256”） |
| C-50 | fixed | `quality_recompute` 与 `align_items` 的 quality 写回均被 `!new_quality.is_empty()` 守卫，重算结果 0 条时旧 quality 行残留 → 两处守卫均改为 `!dry_run && !replaced.is_empty()`，仍按 `replaced` 过滤旧行后照常写回（0 条则写出空表）。 | `sep-core/src/xref.rs:1389-1394,1794-1799` | `k3_quality_recompute_writes_empty_result_and_clears_stale_rows`（预置 stale quality 行，重算 0 条后 `quality_rows==0` 且文件为空、stale 消失） |
| C-51 | fixed | `dim_tbx` 的 `has_lex` 由调用方传 `!lex_rows.is_empty()`，只有 person 行时 terminology（及反向）仍得满分 → `dim_tbx` 去掉 `has_lex` 参数，内部按 `kind` 过滤行；无该 `kind` 行返回 `DimScore::absent`（0 分、`computable=false`、入 `unscored`），有该 `kind` 行才按 clean 冲突扣分。 | `sep-core/src/xref.rs:2296-2330,2560-2563` | `k3_dim_tbx_requires_rows_of_matching_kind`（仅 person 行时 terminology 不可算 0 分、persons 得 8 分；仅 term 行时反向；全空不可算） |

新增回归测试合计 15 个（分布见上表），未删除既有测试。

## 跨文件影响／主代理需处理事项

1. **E-14（必须主代理收口）**：`state/sonar-project.properties` 不在本切片所有权。建议按 `sonar.yml` 重写：
   - 第 16 行改为 `sonar.issue.ignore.multicriteria=e1,e2,e3,e4,e5`；
   - 删除第 25-34 行（`e5`-`e8` 四条 Python 规则及重编号前的 `e9`），改为
     `sonar.issue.ignore.multicriteria.e5.ruleKey=rust:S4790`／
     `sonar.issue.ignore.multicriteria.e5.resourceKey=sep-core/src/assembly/article_ledger_extract.rs`；
   - 第 9-15 行注释清理 Python／`tools/` 遗留叙述（ADR-0126 已 Python 零面）；
   - `sonar.exclusions` 第 8 行仍有 `.vitepress/cache/**`、`.vitepress/dist/**`（仓库已无 `.vitepress`，`sonar.yml` L58 亦无），建议按 `sonar.yml` 删除；
   - 建议增加一致性检查（例如在 `sonar.yml` 前加一步脚本或独立检查器比较两处 `multicriteria` 与 `exclusions`），属跨文件新门禁，需主代理决定落点。该文件当前被 `/state` 忽略、未入 git（`git ls-files` 无它），若只在本地磁盘生效需主代理确认其一并更新。
2. **E-13 接口形状**：`assembly/cli.rs::ledger_build` 不在所有权，`build` 只能以 `Result<(usize, usize), String>` 返回；跳过的结构化列表已嵌入 `Err` 文本（JSON 数组，含 `skipped`），CLI 退出码为 `EXIT_DATA_ERROR`（`E_LEDGER`）。若主代理希望 `Envelope.data` 提供机器可读 `skipped` 数组，需改 `cli.rs`（跨文件）。
3. **C-49 历史 manifest**：实测 `baseline/xref/src/manifest.jsonl` 中 513 条 `status=OK`：258 条含 `norm_sha256`（逐一复算全部吻合），255 条为旧抓取记录无 `norm_sha256`（且无 `parser_rev`，故 `src-fetch` 幂等判据会视其为旧、下次抓取会重写并补 `norm_sha256`）。审计对无 `norm_sha256` 行暂不判违规，否则真实仓库 `sep check xref` 会红 255 条；建议后续安排一次 `src-fetch` 回填或单独补 `norm_sha256` 的迁移任务。3 条非 OK 记录（HTTP 404／NOPARAS）不受影响。
4. **E-06 行为变化**：`sep convert extract --to <相对路径>` 由“相对当前工作目录”改为“相对仓库根”（在仓库根运行时等价），并拒绝仓库外目标；仓库内现有脚本无调用（仅文档记载 `--to`），如外部习惯依赖 CWD 语义需在发布说明提示。
5. **B-55**：`tables_images::HARD_RULES` 由 2 项增为 3 项（新增 `read-error`），`backfill.rs::eval_node` 的 `check_tables_images` 分支会同时把读失败计为硬失败（符合“不得空集假绿”）；真实仓库文件均存在可读，未发现既有不兼容测试。模块头注与 `E_HARD` 文案已同步。
6. **B-54**：已用文本脚本扫描当前 `zh/*/*.md`，表格紧邻下一 H2 导致 boilerplate heading 变化的真实用例为 0，不会改变现有报告数字。
7. **E-07/Ledger 全量**：已用脚本核对真实仓库 1877 条 baseline 全部具备 `html/<slug>/index.html`、B1/E1（且顺序正确）与 `yuanwen.md` 可读，故新的严格全量 `build` 对现状不会误报；`phase12` 既有失败夹具（非法 UTF-8 html、无 patches）仍按预期失败。

## 未运行编译／测试说明

- 按切片规则未运行 `cargo`／`rustc` 编译或测试，未运行 golden；仅静态阅读核对契约，并运行 `rustfmt --edition 2024 --check` 对 8 个所有权 Rust 文件做语法与格式检查（通过）。
- 新增回归测试 15 个；既有测试未删除、未修改（Phase12／backfill 等跨文件测试逻辑已静态核对不受破坏）。
