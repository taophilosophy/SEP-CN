# K3 第二批主代理整合记录（2026-12-28）

- 输入：`state/k3-b2/slice-1..7.tsv`（104 条 medium，按文件所有权互不重叠切 7 片；见本目录同名文件）；7 个子代理报告 `report-1..7.md`。
- 结果：**103 条 fixed，1 条 blocked（C-18）**；新增 **144 个回归测试**（子代理 139＋主代理跨文件/补充 5；C-18 自带 1 测试随回退移除）。库测试 1,380→1,524；总计 1,560 通过。
- 主代理跨文件接线与补充测试：
  - B-61：`checks/all.rs` 的 `term-concepts` 门禁改 `strict=true`（真实库 missing 0）。
  - D-14：`fetch/all.rs` 的 `flog`／`checkpoint` 改 `Result`，日志与状态写失败计入退出码并新增 `E_LOG`；状态文件同目录临时文件＋rename 原子写；测试 `flog_and_checkpoint_report_write_failures`。
  - E-19：`assembly/article.rs` 的 `flat_li`、`assembly/article_ledger_extract.rs` 的 `tree_nodes` 加 100 层深度上限与扁平化回退；测试 `flat_li_depth_is_bounded_and_flattened`、`tree_nodes_depth_is_bounded`。
  - B-16：`backfill.rs` 的 `rv01_fixture` 表头改为标准 7 列（slug／位置／上游原文／缺陷定性／参考读法／中文承载／凭证），测试断言实际命中 `上游错字`。
  - E-04：`.markdownlint-cli2.jsonc` 的 `globs` 负项与 `ignores` 增 `zh/SUMMARY.md`、`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`。
  - E-15：`DEPENDENCIES.md` 更新 fancy-regex =0.22.0／tokio 1.55／roxmltree =0.21.3／sha2 0.11.3／ureq =3.6.0，补 base64 =0.23.1、sha1 =0.11.0 与 dev-dependency proptest。
  - E-12：`yuanwen::check_all_with` 与 `cli/catalog.rs` `convert check-all --allow-empty`；测试 `check_all_with_explicit_allow_empty_returns_ok`。
  - B-29：`backfill.rs` 改调 `quotes::scan_docs_checked`，读失败直接给 `E_READ` 诊断。
  - A-09 后续：`checks/clean.rs` 的 `run_cache` 枚举嵌套 `.mimosa`（跳过冻结/语料/构建目录），受 `--include-mimosa` 控制；测试 `cache_nested_mimosa_requires_include_mimosa`。
- C-18 回退说明：子代理按 K1 finding 把 `termbase/relations.rs` 的 `trans` 改为“译法”列后，`sep termbase relations --all` 的 ①重名组从 25 组变为 265 组，`d7_closure::real_repo_d7_closure` 失败（D3 27 组判例逐条按**原文**列构建，如 Gehalt／import、θεωρία 等；见 `d3-cases.md` 与 `d3-collisions.tsv`）。D7 是既有 073 收口门禁，不能为 K3 破坏；已 `git checkout HEAD -- sep-core/src/termbase/relations.rs` 还原（含其测试），C-18 保持 `CONFIRMED_DEFECT`，列为待裁：需裁定 ①“撞形”口径以 D3/D7 的历史原文列为准并订正文档，还是改以中文译法列为准并重建 D3/D7 数据集（265 组）。
- 主代理修正的子代理代码/测试问题：
  - 编译：`checks/stages.rs` `assert!` 括号错位；`term_pairing.rs` `gate` 借用与结构体移动顺序；`registry_azsort.rs` 测试 `expect_err` 需 `Debug` 改用 `.err().expect`。
  - 测试夹具：`compare.rs` E_WRITE 统一按 `EXIT_DATA_ERROR`（`write_change_error` 与断言同步）；`fetch/entry.rs` corrupt journal 夹具路径改 `journal_path`（`journal/a/`）；`task.rs` `audit_gate_blocks_bare_dollar` 补 `tools/data` 两文件；`yuanwen/list.rs` 深嵌套断言删除不成立的 `- ` 数量上限（结构合法嵌套会被正则拆成多层标记；保留不栈溢出、内容不丢、无残留标签断言）。
  - Clippy：`article.rs` 两处 `let...else` 改 `?`；`checks/style.rs` `CheckFileResult` 别名；`fetch/entry.rs` 折叠 `if`；`term_pairing.rs` `rec.first()`；`termbase/relations.rs` 折叠 `if`（随回退还原）；`termbase/render.rs` 测试用 `std::slice::from_ref`；`quotes.rs` `scan_docs` 仅测试用加 `#[cfg(test)]`；`yuanwen.rs` `check_all` 仅测试用加 `#[cfg(test)]`。
- 未进入本批的遗留：E-14 的 `state/sonar-project.properties` 已按 `sonar.yml` 同步（该文件被 `/state` 忽略、未跟踪，不入 git；未新增两处一致性机检）；C-49 历史 `baseline/xref/src/manifest.jsonl` 255 条无 `norm_sha256` 旧记录留待回填；报告-2 指出的 `termbase/tbx_export.rs` `xml:lang` 插值与 `journal.rs::append_event` 读失败兜底未改（不在本批 finding）。
