# 073 H 组复核整改摘要（2026-12-19）

- 范围：073-H（H1–H4；源 075-B1–B3 与 075 收口）的复核整改。
- 依据：2026-12-19 用户批准的 H 组整改方案；本摘要记录实际修改、复核结果与待主代理处理项，不静默改写历史报告与任务记录。
- 约束：不执行 `git commit`／`push`／`checkout`／`reset`／`fetch`；不改 `en/**`、`html/**`、`zh/**`、`tasks/**`、任务书；不调用子代理；未运行 `cargo build`／`cargo test`；只改 `sep-core/src/checks/toc_titles.rs`、`sep-core/src/checks/all.rs`（含其内嵌测试）、`rules/adr/0116-P11别名行判据改判.md`（仅追加补遗段），并新建本文件与 `h1-status-2026-12-19.md`。

## 1 复核结论总览

| 项 | 复核结论 | 证据／落点 |
| ---- | ---- | ---- |
| H1：P11 判据与旧影子 | **部分完成**：硬门 `P11a=0`／`P11b=0`；旧影子 `373` 未到期，按 ADR-0116 保留。任务表最终状态待主代理改。 | `results/h1-status-2026-12-19.md`、`results/h1-shadow-2026-12-05.json`、`rules/adr/0116-P11别名行判据改判.md` 2026-12-19 补遗 |
| H2：判官计数修法 | **已改代码**：`toc_titles.rs` 的 P11a／P11b 改用独立实际计数器，样本仍限前 10 条；新增 12 条命中单测；未运行 `cargo test`。 | `sep-core/src/checks/toc_titles.rs` |
| H3：28 门接入 | **已改代码**：`toc-titles` 加入 `jobs()` 与 `gates()`，命令 `state/sep check toc-titles`；测试断言 28 门；待主代理统一构建验证。 | `sep-core/src/checks/all.rs`；CLI 既有 `CheckCommand::TocTitles`（`sep-core/src/cli/check.rs`） |
| H4：收口对账 | 历史冻结口径 `484`、五类全和；当前 H2 20 条／H3 122 条按四字段内容全匹配，仅行号漂移；历史 TSV 保留；README 的 075 历史说明列为例外；已列输入钉方案与验收文字建议。 | 本文件 §5 |

## 2 H1：硬门与影子状态（部分完成）

- 现行判官 `sep check toc-titles`，2026-12-19 现盘只读输出：
  - `P11a_upstream_or_title=0`、`P11b_orphan_left=0`，退出码 0；
  - `N_lines_SUMMARY=2790`（Rust `split('\n')` 口径；`wc -l` 为 2789，文件末无换行）、`N_lines_mulu=5280`、`N_entries=3777`、`N_alias=641`、`N_group=179`；
  - `P11_legacy_shadow=373`、`P11_alias_left_not_baseline_title=373`、`P13_author_separator=0`、`P14_root_stray=0`；`P12_mulu_heading_digit_dash=[1618, 2136]` 仅报告面。
- 影子 373 组成：`h1-484-reclass.tsv` 表内 legacy **372** 条＋表外 **1** 条 `Taoism — see Daoism`（当前 `zh/SUMMARY.md:2577`）。与 H0 原口径 484 的差 111 为**净差**：两集交集 372 条，旧清单仅 112 条、新影子仅 1 条（484−373=111），不是“集合成员只减少 111 条”的集合差。详见 ADR-0116 2026-12-19 补遗。
- 影子起始 2026-12-05；`v0.1.0` tag 为 2026-12-16。截至 2026-12-19 未满 30 天：按起始 +30 最早 2027-01-04，从严按 tag +30 为 2027-01-15；H1 判部分完成，观察期内不得撤除影子。
- 补充证据：`python -I specs/073-residual-consolidation/bin/p11_reclass.py --check` 输出 `rows=484`、`P11a=0`、`P11b=0`、`new_classes` A285／B196／D2／E1、`variants=3`；`p11_triage.py --check` 输出 `p11_hits=484`、五类 A202／B134／E20／D122／F6（和＝484）。

## 3 H2：`toc_titles.rs` 计数截断修法

- **原缺陷**：P11a 与 P11b 的样本列表上限 10 同时被当作总数来源——P11a 输出 `a_bad.len()`，P11b 的输出还受条件中的 `b_bad.len() < 10` 限制，超过 10 条的命中被截断为 10。P11b 的 `full`／`up_rights`／`variants` 右段判定本身正确，问题只在计数与样本共用容量。
- **修法**：
  - 新增 `n_a`、`n_b` 独立实际计数器，每次命中递增；样本向量仍只在 `len() < SAMPLE_LIMIT` 时压入，`SAMPLE_LIMIT` 统一为 10；输出 `P11a_upstream_or_title=n_a`、`P11b_orphan_left=n_b` 的真实总数。
  - 保留 `full.contains(&nf)`／`full.contains(&nr)` 等原有 `full` 判定与 P11 语义不变；`P11_legacy_shadow` 原有独立 `n_legacy` 计数保持一致；P13 样本上限复用同一常量。
- **新增单测**：`p11_counts_are_not_truncated_by_sample_limit` 构造 12 条 P11a／P11b 双命中别名行，断言两项总数均为 12、`P11a_samples`／`P11b_samples` 长度均为 10。原有 `real_repo_passes_with_expected_counts` 保留（当前真库 P11a／P11b 期望 0）。
- **验证边界**：本轮按分工未运行 `cargo build`／`cargo test`；`rustfmt --check --edition 2024` 已通过。主代理构建后应运行 `cd sep-core && cargo test --locked checks::toc_titles`（或全量 `cargo test --locked`）。

## 4 H3：`toc-titles` 纳入 28 门

- `sep-core/src/checks/all.rs`：
  - `jobs()` 追加 `("toc-titles", |root| crate::checks::toc_titles::run(root))`；
  - `gates()` 追加 `("toc-titles", "目录标题与 P11 影子", "state/sep check toc-titles")`；
  - `jobs_match_gates_exactly` 断言 `jobs`／`gates` 键数均为 28；新增 `toc_titles_gate_is_registered` 断言门名称与 `run` 命令；既有条目形状测试继续校验 `state/sep ` 前缀与键唯一性。
- CLI 既有 `CheckCommand::TocTitles`（`sep-core/src/cli/check.rs:270-271`）并分发到 `checks::toc_titles::run(root)`（同文件 `:616`），因此 `sep check toc-titles` 可执行；该判官只读、不写输出文件。现有二进制实测 `check toc-titles --json` 退出码 0。
- 说明：现有本地 `sep-core/target/debug/sep.exe` 是改动前构建，未重新编译，故当前仍显示 27 门；主代理构建后应验证 `sep check --list-gates --json` 为 28 项、`sep check --all --json` 运行 28 项（含 `toc-titles`）且全绿。`rules/01-repository-structure.md` 已有 `sep check toc-titles` 机检表述，不需因本轮改字；`rules/05/ci-workflows.md` 等 27 门计数文档由主代理 G1 统一更新，本轮未改。

## 5 H4：收口对账、行号漂移与输入钉方案

### 5.1 当前复算（2026-12-19，只读）

- `python -I specs/073-residual-consolidation/bin/p11_triage.py --check`：
  - `snapshot=html/_catalog/20261213T160734Z-contents.html`（最新快照；历史 `p11-triage.json` 记录的是 `20261128T014744Z`，当前最新快照下总数与分类仍一致）；
  - `p11_hits=484`；五类 `A_upstream=202`／`B_index_title=134`／`E_selfref=20`／`D_variant=122`／`F_split_paren=6`，和＝**484**。
- 当前 `sep check toc-titles --json`：`P11a=0`、`P11b=0`、`P11_legacy_shadow=373`、`N_lines_SUMMARY=2790`（其余见 §2）。
- 当前 `zh/SUMMARY.md` 较 `h1-shadow-2026-12-05.json`（`N_lines_SUMMARY=2788`）多 2 行，历史 TSV 行号因此漂移；`baseline/entries.json` 与 `baseline/p11-variants.tsv` 的标题／变体判定仍支持硬门 0。

### 5.2 H2 20 条与 H3 122 条对账

- 以当前 `zh/SUMMARY.md` 重建别名行四字段 `(zh_index, zh_target, left, right)`，与历史 TSV 逐行比对：
  - `results/h2-p11-e-class.tsv`：20／20 内容全匹配，0 缺失；行号漂移分布 `0:5、+1:13、+2:2`（最大 +2）；分类仍 A7／B12／E1，20 条全 `retain`。
  - `results/h3-p11-d-class.tsv`：122／122 内容全匹配，0 缺失；行号漂移分布 `0:23、+1:78、+2:10、+3:11`（最大 +3）；分类仍 A55／B65／D2，122 条全 `retain`。
- 结论：历史 H2／H3 证据内容与当前盘完全对账一致，唯一差异是 **SUMMARY 增长导致的 line 定位漂移**；历史 TSV（`h1-484-reclass.tsv`、`h2-p11-e-class.tsv`、`h3-p11-d-class.tsv`）全部保留原样，不回写、不重生成，不把漂移误记为内容缺失或分类变动。

### 5.3 输入钉方案（建议；本轮未改任务文档）

1. **钉输入身份**：今后任何 P11 复算／对账证据头部登记日期、`N_lines_SUMMARY`、`zh/SUMMARY.md` SHA-256、`baseline/entries.json` SHA-256、`baseline/p11-variants.tsv` SHA-256、上游 `html/_catalog/*-contents.html` 文件名与 SHA-256；复跑前先核对输入钉，不一致即按新日期另立结果。
2. **当前 2026-12-19 输入钉样本**：`SUMMARY.md` SHA-256 `7f509090a33b5a7cc0e39cf0cbc23505f48cfb50501bf5f81780910fecc2de1a`（2790 行，Rust split 口径）；`entries.json` `15943bfadafb755cd41b02cf31a8db2458d1615858125eab96b2a6dcc51644af`；`p11-variants.tsv` `d79b5c4b61192d3263f676dafd1ae78d70baeaf76ef86c0be7e7c1d27f887aaf`；最新快照 `20261213T160734Z-contents.html` `2e89958595a08e1e74c36fdb287929a3b76de97dcbd02483623cc43a4b557d1e`。
3. **稳定主键**：对账以四字段内容元组为主键，`line` 仅作历史定位；需要当前行号时另出带日期的新表，不覆盖历史 TSV。本轮受只改指定文件约束，仅在本文记录对账结果，未新建 TSV。

### 5.4 075 历史说明例外与残留边界

- `specs/075` 目录与 `git ls-files 'specs/075*'` 均为空；`specs/README.md` 第 80–81 行在 073／076 的说明中提及“原 075 并入 073-H、两号销号”，属于**历史说明**而非活跃 075 规格或残留路径，列为例外保留，不修改。
- 因此 H4 的“075 无残留”验收应写明为“无 `specs/075` 目录／跟踪文件；`specs/README.md` 的并入历史说明属显式例外”。

### 5.5 H4 验收文字建议（供主代理改任务书／spec／plan）

建议将 `ren-wu-shu-073.md` 的 073-H4 等验收文字统一为：

1. `python -I specs/073-residual-consolidation/bin/p11_triage.py --check` 输出 `p11_hits=484` 且五类和为 484（历史冻结复算）；`p11_reclass.py --check` 的新谓词硬门 `P11a=0`／`P11b=0`。
2. 现行硬门 `sep check toc-titles`（Rust 判官）P11a／P11b 均 0，已入 `sep check --all`／`--list-gates` 的 28 门方案；`sep check summary` 硬错误 0。
3. 075 无目录与跟踪文件；`specs/README.md` 的并入历史说明作为例外保留。
4. 历史 H1／H2／H3 TSV 保留不改；H2 20 条与 H3 122 条按四字段内容对账一致（仅 SUMMARY 2790 导致行号漂移）；证据复跑须记录输入钉（§5.3）。
5. 旧 P11 影子 373 按 H1 单独跟踪，不纳入 H4 收口；H1 在影子观察期（最早 2027-01-04，从严 2027-01-15）满前判部分完成。

### 5.6 主代理待办

1. 统一构建并运行测试／门禁：`cargo fmt --check`、`cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo deny check`；重建 `sep` 后跑 `sep check toc-titles --json`、`sep check --all --json`（应 28/28）、`sep check --list-gates --json`（应 28 项）。
2. 更新任务表与文档计数（本轮未改）：H1 状态按 `results/h1-status-2026-12-19.md` 记部分完成并登记影子到期跟踪；H4 验收文字按 §5.5 统一；G1 统一更新 28 门文档（至少 `rules/05/ci-workflows.md:7` 的矩阵描述、相关 27 门计数与 `specs/073...` 执行记录；`rules/01` 的 toc-titles 机检表述已无需改）。
3. 影子观察期内保留 `P11_legacy_shadow`／`P11_alias_left_not_baseline_title` 报告；到期复算确认无新增残段后，再按 ADR-0116 撤除影子并另记。

## 6 本轮修改清单与验证边界

- 修改：`sep-core/src/checks/toc_titles.rs`（P11 计数修法＋12 例单测）、`sep-core/src/checks/all.rs`（28 门 job／gate＋测试）、`rules/adr/0116-P11别名行判据改判.md`（仅追加 2026-12-19 补遗段旧文未改）。
- 新建：`specs/073-residual-consolidation/results/h1-status-2026-12-19.md`、`specs/073-residual-consolidation/results/h-group-audit-2026-12-19.md`。
- 未改：`rules/01-repository-structure.md`（现有 `sep check toc-titles` 表述已够）、`rules/05/ci-workflows.md`、任何 `tasks/**`／任务书／`en/**`／`zh/**`／`html/**`。
- 已执行只读验证：`sep-core/target/debug/sep.exe check toc-titles --json`（旧二进制，exit 0，见 §2 输出）；`p11_triage.py --check`、`p11_reclass.py --check`；`rustfmt --check --edition 2024`（两 Rust 文件通过）；H2／H3 四字段对账、373 组成核对。
- 未执行：`cargo build`／`cargo test`／`git commit`／`git push`／`git checkout`／`git reset`／`git fetch`；上述构建与 28 门运行验证留主代理。
