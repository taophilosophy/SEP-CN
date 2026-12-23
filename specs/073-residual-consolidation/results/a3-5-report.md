# A3.5 文档与契约命令清零报告

- 任务：073-A3.5「文档与契约命令清零」（2026-12-15 补遗）
- 日期：2026-12-16
- 原则：只改活跃文档中的命令与死引用；ADR（`rules/adr/**`）、历史 `results/`、`tasks.md`、execution-log、台账文件不改；不执行任何 git add/commit/push/stash/checkout/reset。
- 范围：`rules/**/*.md`（不含 `rules/adr/**`）、`AGENTS.md`、`tasks/README.md`、`tools/README.md`、`tools/golden/README.md`、`specs/001-sep-sync-pipeline/contracts/cli.md`、`journal/README.md`、`baseline/term-concepts.md`、`.github/pull_request_template.md`。

## 1 检查命令与输出

### 1.1 指定 residual 检查（含 toggle 关闭时的误报范围说明）

命令：

```sh
rg -n "python tools/" rules AGENTS.md tasks/README.md tools/README.md tools/golden/README.md specs/001-sep-sync-pipeline/contracts/cli.md journal/README.md baseline/term-concepts.md .github/pull_request_template.md
```

输出：共 **21 行**，全部为两类明确例外：

- `rules/adr/**` 19 行（ADR 历史豁免，不改写）：`0023`、`0024`（2 行）、`0029`、`0030`、`0031`、`0032`、`0038`、`0040`、`0056`、`0059`、`0067`、`0094`、`0096`、`0097`（3 行）、`0098`、`0107`。
- `rules/05/rust-engineering.md` 2 行（规则条文的判据字面量，属规则定义而非待迁移命令）：

```text
rules/05/rust-engineering.md:61:**R7.2** 白名单外不应出现 `setup-python`、`python tools/` 或内联 Python；`create-pdf.yml` 按 2026-12-03 裁定豁免。
rules/05/rust-engineering.md:64:- owner：§7；判定器：`rg 'setup-python|python tools/|python3 -c' .github/workflows`、工作流 diff；偏离出口：ADR。
```

排除 ADR 后：

```sh
rg -n "python tools/" rules AGENTS.md tasks/README.md tools/README.md tools/golden/README.md specs/001-sep-sync-pipeline/contracts/cli.md journal/README.md baseline/term-concepts.md .github/pull_request_template.md -g '!rules/adr/**'
```

输出：仅上述 `rules/05/rust-engineering.md:61` 与 `:64` 两行（规则字面量例外）。

另查 `python -m tools` 形式：0 行。

### 1.2 命令抽样可跑（6 件，均只读）

本机 `sep` 不在 PATH，实跑用 `sep-core/target/release/sep.exe`；文档中写作 `sep`。

| 命令 | 退出码 | 关键输出 |
| ---- | ----: | ---- |
| `sep check summary --headers --json` | 0 | `ok: true`；`entries: 1892`、`nav_groups: 820` |
| `sep check mulu --json` | 0 | `ok: true`；`summary_paths: 1892`、`mulu_paths: 1885`、`broken: []` |
| `sep check junk --json` | 0 | `ok: true`；`tracked: 49471`、`hits: []`、`root_hits: []` |
| `sep check terms --json` | 0 | `ok: true`；`registry_rows: 10029`、`person_rows: 4978`、`hard: []` |
| `sep check term-concepts --json` | 0 | `ok: true`；`missing_count: 0` |
| `sep check doc-size --json` | 0 | `ok: true`；`scanned: 1354`、`violations: []` |

说明：`rules/04-translation-workflow.md` 改写后一度因字数增加 37 字节越过 30720 字节规则上限，已在同文件压缩表述并复测 `sep check doc-size` 转绿（当前 30677 字节）。

## 2 逐文件改动摘要

共改 21 个既有文件；另新建本报告。

| 文件 | 改动摘要 |
| ---- | ---- |
| `AGENTS.md` | `apply-add`→`sep catalog summary-add`；`fetch_catalog`/`compare.py`→`sep fetch catalog`/`sep compare`；`check_doc_size.py`→`sep check doc-size`；`check_junk.py`→`sep check junk`；`check_all.py`、`check_academic.py --docs --strict`→`sep check --all`、`sep check academic --docs --strict`；任务命令加 `sep task` 前缀 |
| `baseline/term-concepts.md` | 校验命令→`sep check term-concepts` |
| `journal/README.md` | 生成/推进说明→`sep journal migrate`、`sep task` 只追加写入；派生视图→`sep journal view` |
| `rules/01-repository-structure.md` | 验收命令→`sep check summary`/`sep check mulu`/`sep check fidelity --gate`；`gen_en_summary.py`→`sep check gen-en-summary`；`check_layout.py`→`sep check layout`；`check_summary.py`→`sep check summary`；`check_doc_size.py`→`sep check doc-size` |
| `rules/02-style.md` | `check_style.py`→`sep check style`；`punct_audit.py`→`sep audit punct`；`check_quotes.py`→`sep check quotes`；`check_pairs`→`sep check pairs`；`check_tables_images.py`→`sep check tables-images`；`check_math_zh.py`→`sep check math-zh`；`check_render_artifacts.py`→`sep check render-artifacts`；`check_prose.py`→`sep check prose`；`check_academic.py`→`sep check academic` |
| `rules/03-terminology.md` | `term_pairing.py`→已并入 `sep check terms` 说明；`check_terms(.py)`→`sep check terms`；`grammar_audit.py`→`sep audit grammar`；`mech_audit.py`→`sep mech-audit`；`term_harvest.py`→`sep termbase harvest`；`term_prescreen.py`→`sep termbase prescreen`；`check_term_pool.py --gate`→`sep check term-pool`（`--gate` 无对应开关，门禁默认生效） |
| `rules/04-translation-workflow.md` | `check_prose.py`→`sep check prose`；`check_style.py`→`sep check style`；`en_integrity.py`/`en_source_audit.py`→`sep check en-integrity`/`sep check en-source`；`task_ops.py source-audit`→`sep task source-audit`；`check_terms --docs`→`sep check terms --docs`；机检拦截网命令统一 `sep check ...`；`indep_review.py --scan` 改为“原六类扫描器已退役（073-A2.9；ADR-0103），同口径由 `sep check style`/`sep check pairs` 分担”并压缩篇幅以守住 30KB 上限 |
| `rules/05/ci-workflows.md` | `checks.yml` 矩阵门禁名全量改为 `sep check ...`/`sep clean ...`；`roundtrip_drift.py --page/--page-baseline`→`sep check roundtrip-drift --page <fresh> --page-baseline <baseline>`；删除 `python tools/` 历史表述改为“Python 工具调用”；`check_all` 表述改 `sep check --all` |
| `rules/05/index.md` | 删除迁移期 `tools/check_all.py --list-gates` 对账句，保留 `sep check --list-gates` 唯一事实源 |
| `rules/05/judgment-rights.md` | 判定权表全部判官由旧 `.py` 名改为 `sep check ...`/`sep audit ...`；升门四件套登记位置改为 `sep-core/src/checks/all.rs` 的 `gates()` |
| `rules/06-governance.md` | 单一事实源表、并发纪律命令、质量门 done 判据中的旧工具名统一为 `sep ...`；`clean.py`→`sep clean`；`campaign.py`→`sep campaign`；`rebuild_dir.py check`→`sep check fidelity --gate`（镜像覆盖） |
| `rules/07-academic-norms.md` | `check_academic.py`/`check_academic`→`sep check academic`；`cite_audit.py`→`sep audit cite`；`check_terms.py --docs`→`sep check terms --docs`；`check_math_zh.py`→`sep check math-zh`；`biblio_audit.py`→`sep audit biblio` |
| `rules/09-process-standard.md` | `indep_review.py --scan`→已退役说明；`check_doc_shape.py`→`sep check doc-shape`，正反例指针改 `sep-core/src/checks/doc_shape.rs` 单测；`check_pairs.py`→`sep check pairs`；`check_all.py`/`check_all`→`sep check --all`；`check_doc_shape`→`sep check doc-shape` |
| `rules/10-standards-clauses.md` | `tools/check_style.py`→`sep check style` |
| `rules/README.md` | 快速判例：`check_summary.py --sync-headers`→`sep check summary --sync-headers`；`check_terms --docs`→`sep check terms --docs`；`tools/check_style.py`→`sep check style`；`tools/check_junk.py`→`sep check junk` |
| `rules/reference/ci-hui-biao-fu-he-bao-gao.md` | 历史叙述 `tools/check_terms.py`→“术语一致性门禁（现 `sep check terms`）” |
| `rules/reference/gong-cheng-fang-fa.md` | 质量门命令 `python tools/check_terms.py`→`sep check terms`；`python script/check_mulu_s.py`→`sep check mulu`；`python script/extract_terms.py`→`sep termbase harvest`；历史注记行（line 103）按 disposition 保留 |
| `specs/001-sep-sync-pipeline/contracts/cli.md` | 总则改为 `sep <子命令>`；各节标题/用法改为 `sep fetch catalog`、`sep task`、`sep check style`、`sep audit baseline`、`sep convert entry|all|summary`、`sep check math`；`compare_versions.py` 标未实现已退役并指向 `sep compare`；职责权属表：`summary_sync.py apply-add`→`sep catalog summary-add`、`rebuild_dir.py stubs`→已退役、`fetch_audit.py`→`sep fetch audit`、`en_integrity.py`→`sep check en-integrity`、`drift_scan.py`→`sep drift-scan`、`task_ops.py`→`sep task`、`check_summary.py --sync-headers`→`sep check summary --sync-headers` |
| `specs/073-residual-consolidation/results/a0-0b-deadrefs.tsv` | 77 条 `待 A3.5 改写为 sep 等价命令` 改为 `已改写（A3.5）`；`tasks/README.md:57` 原误标历史注记的 command 行改为 `已改写（A3.5；原标历史注记，实为命令）`；两条历史注记（`rules/01:71`、`rules/reference/gong-cheng-fang-fa.md:103`）保留 |
| `tasks/README.md` | 例外说明、账本寻址、创建说明中的 `progress.py`/`task_ops.py`/`check_academic.py`→`sep progress`/`sep task`/`sep check academic`；`term_harvest.py`/`term_flow.py`→`sep termbase harvest`/`sep termbase flow`；操作节全部 11 条命令改 `sep task ...`；`create --kind update` 改为现行 `create --kind retranslate --from <变更清单.json>`（update kind 已删，ADR-0068 W5）；`advance --unblock` 补 `--step ""` 以满足 clap 必填位 |
| `tools/README.md` | 快速命令 4 条改 `sep check mulu`/`sep check junk`/`sep clean`/`sep task show`；补标 `fetch_catalog.py`、`task_ops.py`、`check_mulu_s.py`、`check_junk.py`、`clean.py`、`gen_en_summary.py` 为已删并指向 `sep` 承接命令；文档指针 `rules/05-ci-and-tools.md`→`rules/05/tools.md` |

未改（确认范围内无 `python tools/` 或仅历史注记）：`tools/golden/README.md`、`.github/pull_request_template.md`。

## 3 映射表（旧命令→新命令）

| 旧工具/命令 | 新命令 | 备注 |
| ---- | ---- | ---- |
| `python tools/check_all.py` / `--list-gates` | `sep check --all` / `sep check --list-gates` | 门禁清单以 `all.rs` 的 `gates()` 为唯一源 |
| `python tools/check_summary.py [--headers] [--sync-headers]` | `sep check summary [--headers] [--sync-headers]` | 参数同名 |
| `python tools/check_mulu_s.py` | `sep check mulu` | 门禁子命令名 mulu |
| `python tools/check_junk.py` | `sep check junk` | 白名单现读 `rules/layout.json` |
| `python tools/clean.py [--check --strict] [--go]` | `sep clean [--check --strict] [--go]` | 另有 `--cache` 缓存模式 |
| `python tools/check_doc_size.py` | `sep check doc-size` | |
| `python tools/check_layout.py` | `sep check layout` | |
| `python tools/check_doc_shape.py` | `sep check doc-shape` | 正反例在 `sep-core/src/checks/doc_shape.rs` |
| `python tools/check_style.py <路径>... [--connector-scan]` | `sep check style <路径>... [--connector-scan]` | |
| `python tools/check_prose.py` | `sep check prose` | |
| `python tools/check_tables_images.py` | `sep check tables-images` | |
| `python tools/check_math.py` | `sep check math` | |
| `python tools/check_math_zh.py` | `sep check math-zh` | |
| `python tools/check_render_artifacts.py` | `sep check render-artifacts` | |
| `python tools/check_terms.py [--docs ...]` | `sep check terms [--docs ...]` | 审定配对与库名检查已并入 |
| `python tools/check_term_concepts.py` | `sep check term-concepts` | |
| `python tools/check_term_pool.py --gate` | `sep check term-pool` | Rust 无 `--gate` 开关，门禁默认生效 |
| `python tools/check_pairs.py` | `sep check pairs` | |
| `python tools/check_academic.py [--docs ... --strict]` | `sep check academic [--docs ... --strict]` | |
| `python tools/check_quotes.py` | `sep check quotes` | |
| `python tools/check_yuanwen_fidelity.py --gate` | `sep check fidelity --gate` | |
| `python tools/check_en_patches.py --strict` | `sep check en-patches --strict` | |
| `python tools/check_catalog_network.py --gate` | `sep check catalog-network --gate` | |
| `python tools/check_images.py --gate` | `sep check images --gate` | |
| `python tools/en_source_audit.py` | `sep check en-source` | |
| `python tools/en_integrity.py` | `sep check en-integrity` | |
| `python tools/gen_en_summary.py` | `sep check gen-en-summary` | 生成/校验 `en/SUMMARY-en.md` |
| `python tools/roundtrip_drift.py --page/--page-baseline` | `sep check roundtrip-drift --page <fresh> --page-baseline <baseline>` | 参数名由帮助确认 |
| `python tools/check_divergence.py`（`divergence.py`） | `sep check divergence` | 文档已有 `sep check divergence` |
| `python tools/journal_view.py` | `sep journal view` | |
| `python tools/journal_migrate.py` | `sep journal migrate` | 一次性迁移；默认干跑，`--go` 写入 |
| `python tools/journal_ops.py` | `sep task`（推进时写 journal） | 原计划工具未落地；现由 `sep task` 的 advance/reopen 等追加 journal 事件 |
| `python tools/task_ops.py <命令>` | `sep task <命令>` | show/create/clear/reopen/advance/block/source-audit/revert-state |
| `python tools/progress.py` | `sep progress` | |
| `python tools/baseline_audit.py` | `sep audit baseline` | |
| `python tools/term_pairing.py` | 已并入 `sep check terms`；索引 `sep registry pair-index` | 无独立 CLI |
| `python tools/punct_audit.py` | `sep audit punct` | |
| `python tools/mech_audit.py` | `sep mech-audit` | 顶层子命令 |
| `python tools/cite_audit.py` | `sep audit cite` | |
| `python tools/biblio_audit.py` | `sep audit biblio` | |
| `python tools/grammar_audit.py` | `sep audit grammar` | |
| `python tools/term_harvest.py` | `sep termbase harvest` | |
| `python tools/term_prescreen.py` | `sep termbase prescreen` | |
| `python tools/term_flow.py` | `sep termbase flow` | |
| `python tools/fetch_catalog.py` | `sep fetch catalog` | |
| `python tools/fetch_audit.py` | `sep fetch audit` | |
| `python tools/fetch_all.py` | `sep fetch --all` | |
| `python tools/fetch_entry.py` | `sep fetch entry` | |
| `python tools/extract_text.py` | `sep convert extract` | |
| `python tools/compare.py` | `sep compare` | |
| `python tools/drift_scan.py` | `sep drift-scan` | |
| `python tools/summary_sync.py apply-add` | `sep catalog summary-add` | |
| `python tools/yuanwen.py <slug>...` / `--all-baselined` / `--summary` | `sep convert entry <slug>` / `sep convert all` / `sep convert summary` | `--write` 对应写盘；Python 对件仍暂留 |
| `python tools/compare_versions.py` | 无等价命令；原工具未实现并退役，指向 `sep compare` | 待裁（旧 `--old/--new` 接口无对应） |
| `python tools/indep_review.py --scan` | 无等价命令；退役（073-A2.9；ADR-0103），同口径由 `sep check style`/`sep check pairs` 分担 | 待裁 |
| `python tools/rebuild_dir.py check` | 无一对一；按镜像覆盖语义落到 `sep check fidelity --gate` | 待裁 |
| `python script/check_mulu_s.py` | `sep check mulu` | 参考文档顺手迁移（非 tools 范围） |
| `python script/extract_terms.py` | `sep termbase harvest` | 参考文档顺手迁移（非 tools 范围） |

## 4 残差与例外清单

1. `rules/adr/**` 19 处 `python tools/`：按任务边界与 `rules/adr/` 历史豁免保留，不改写。
2. `rules/05/rust-engineering.md:61,64` 2 处 `python tools/`：R7.2/R7.4 规则条文及判定器 `rg` 表达式字面量，不能改（须保留以维持防复发门）。
3. `rules/01-repository-structure.md:71` `tools/check_junk.py`（`ROOT_ALLOW`）：a0-0b-deadrefs.tsv 原 disposition 为 `历史注记（保留）`，本次未改文本；现行 `sep check junk` 的根白名单实读 `rules/layout.json`，建议主会话裁定是否改写成 `rules/layout.json`/`sep check junk`。
4. `rules/reference/gong-cheng-fang-fa.md:103` `tools/check_terms.py`：同上，原 disposition 为 `历史注记（保留）`，本次未改。
5. `rules/05/ci-workflows.md:9` 的 `check_layout.py`/`coverage.py`/`sonar.py`/`tl_crawler.py`/`tl_jwt_crawl.py` 与 `:21` 的 `page_assemble.py`/`reassemble.py`/`pdf-generator/mdconv.py`：均为历史裁定/Sonar 配置记录或仍存脚本，非 `python tools/`、非本表死引用，保留。
6. `rules/layout.json`（`writer`: `tools/progress.py`、`tools/task_ops.py`、`tools/journal_ops.py`、`tools/journal_migrate.py`、`tools/clean.py`、`tools/yuanwen.py` 等）、`rules/journal-schema.json:217`、`rules/axioms.json` 多条旧工具名：属 JSON 配置/登记而非 `rules/**/*.md` 文档，本次未改（避免擅动机器登记面），列主会话后续裁定。
7. `tools/README.md` 表格中标注“已删”的历史工具行仍保留文件名（工具目录历史登记，非待迁移命令）；`rules/05/tools.md` 为迁移账本同样保留历史工具名。
8. `tools/golden/README.md` 与 `.github/pull_request_template.md` 检查 0 命中，无改动。

## 5 待裁/不确定项（请主会话裁定）

1. **`sep task reopen --clear` CLI 缺口**：`rules/04-translation-workflow.md`（与本次按原义保留的 `specs/001 cli.md`、`AGENTS.md`）使用 `sep task reopen ... --clear`，但 `sep task reopen --help` 只有 `--reason`/`--actor`/`--upstream-sync`/`--en-lint-gate`，无 `--clear`；`clear` 是独立子命令。需裁定：补 CLI 原子 `--clear`（ADR-0050 语义）或在文档改为 `sep task reopen ...` 后接 `sep task clear <slug>`。本次不改 `sep-core/**`，仅在 `tasks/README.md` 保留可运行的 `sep task reopen` 写法并在 `cli.md`/`AGENTS.md` 保留原契约 `--clear` 字面。
2. **`sep task advance --unblock` 必填 `--step`**：Rust CLI 的 `--step` 为 clap 必填（`advance <SLUG> --step <STEP> --evidence ...`），而旧契约写 `advance --unblock --evidence ...`。本次在 `tasks/README.md` 写成 `--step "" --unblock`（代码路径在 unblock 分支先返回，空值可用）；其他文档仍沿用旧简写。建议主会话统一 CLI（允许 `--unblock` 免 `--step`）或统一文档。
3. **`sep task create --kind update`**：help 明示 `kind 仅 retranslate`；旧 `tasks/README.md` 的 `create --kind update --from` 不可运行，本次已改为 `create --kind retranslate --from <变更清单.json>`（与 ADR-0068 W5、`rules/04` 及 cli.md 现有注释一致）。另 `--from` 的 help 注释为“兼容位：解析后从未使用”，若实际要生效需主会话确认。
4. **`rebuild_dir.py check` → `sep check fidelity --gate`**：原工具 073-A3.1 retire，无同名等价命令；按“镜像覆盖/转换保真”语义选 fidelity，建议主会话确认或指定替代门禁。
5. **`indep_review.py --scan` → 退役说明**：原工具 073-A2.9 retire（ADR-0103 双审豁免），六类判据中部分（bib-heading-form 等）无现成单独 CLI；本次按无等价命令规则保留文字说明，未擅自指定新门禁，待主会话裁定是否归并 `sep check pairs`/`style` 或删除该节。
6. **`compare_versions.py`**：从未实现，文中保留为历史契约并指向 `sep compare`；旧 `--old/--new` 快照参数无对应，请确认是否直接删除该节。
7. **`yuanwen.py` 仍入库**：本次按命令改写为 `sep convert entry/all/summary`，未动 `tools/yuanwen.py` 文件本身（属主会话工具清理范围）；`specs/001 cli.md` 仍提及其转换层实现，待 A2.5/后续删件同步。
8. **`rules/03-terminology.md` 属 marks 源文件**：本次按任务要求已改（含 `term_pairing`/命令），未提交，ST5「marks 源文件零改写」在提交前会因工作树脏而红；请主会话提交时一并处理。
9. **`rules/05/ci-workflows.md:7` 门禁数量行**：仅替换工具名为 `sep check ...`，未改“25 门中 24 门…”计数口径（计数以 `sep check --list-gates` 为准，当前清单含 unittest 共 27 键，实际文案可能需另修）。

## 6 证据

- 本文件 `specs/073-residual-consolidation/results/a3-5-report.md`
- `specs/073-residual-consolidation/results/a0-0b-deadrefs.tsv`（disposition 更新）
- 21 个既有文件修改（20 个文档＋TSV）＋本报告 1 件；`git diff --stat` 为 239 insertions／237 deletions；未执行任何 git 写命令。
