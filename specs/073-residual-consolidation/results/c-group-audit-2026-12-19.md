# 073 C 组复核整改摘要（2026-12-19）

- 范围：073-C（C1 G29、C2 G31、C3 G32）复核整改收口记录。
- 依据：2026-12-19 用户批准的 C3 复核整改方案；C1／C2 现状按各自既有文件与现行数据引用，**本轮不改 C1／C2 文件**。
- 约束：不执行 git commit／push／checkout／reset／fetch；不改 C1／C2 报告、任务书、`en/**`、`zh/**`、`html/**` 与其他源码；不运行 `cargo`／`sep.exe`（主代理并行转换中）；不调用子代理。

## 1 本次实际修改

| 对象 | 修改 | 结果／证据 |
| ---- | ---- | ---- |
| `sep-core/src/termbase/write.rs` | 统一 `merge` 候选别名语义：`from` 键＋`from.alias` 按 `；` 拆分，去空白／空项／去重保序；对照 `to.alias` 只追加实际新增项。`alias_added` 与审计 `aliasAdded` 改为实际新增数组；新增输出 `skipped_aliases` 与审计 `skippedAliases`；dry-run 同一计算不写盘 | 见 `c3-flow-lifecycle.md` §7.1；辅助函数 `split_aliases`／`merge_candidates`／`plan_aliases`／`append_aliases` |
| 同上 | 审计写入 fail-closed：`audit_append` 失败不再返回 success；`merge`／`withdraw` 返回 `EXIT_DATA_ERROR`（3）错误信封，诊断码 `E_AUDIT`，说明“TBX 已落盘，需修复审计”，`data` 带 `tbx_written: true` 与原始错误 | 见 `c3-flow-lifecycle.md` §7.2；`audit_failure()` |
| 同上（`#[cfg(test)]`） | 更新 3 个既有 `merge` 用例；新增 4 个回归（`from` 键无别名、候选去重保序辅助函数、`merge` 审计失败、`withdraw` 审计失败） | 见 `c3-flow-lifecycle.md` §7.4；未执行，待主代理验证 |
| `specs/073-residual-consolidation/results/c3-flow-lifecycle.md` | 追加“7 复核整改（2026-12-19）”节；§1–§6 历史行未改 | 记录语义、fail-closed、审计两代格式、测试变化与既有 TBX 不重写说明 |
| `specs/073-residual-consolidation/results/c-group-audit-2026-12-19.md` | 本摘要新建 | 汇总 C1／C2／C3 现状与待验证项 |

本轮未改 C1／C2 文件、任务书、`baseline/**`（含 `terms.tbx` 与 `audit.jsonl`）、`sep-core` 其他源码与站点文件。

## 2 C1 现状（文档／G29，未改文件）

以下引用 `results/c1-render-artifacts.md` 的 Zola 时期记录（2026-12-19 复核）与当前工作树事实，本轮不修改该文件：

- **G29 接线**：壳仓 `deploy.yml` 的 build job 在 `zola build` 与站内链接／锚点检查之后跑两步：① 中文成品硬门 `check render-artifacts --dir "$GITHUB_WORKSPACE/public" --exclude en --exclude zh`（覆盖根级 `index.html`／`404.html` 与各字母目录）；② `public/en` 镜像另跑 `check render-artifacts --dir "$GITHUB_WORKSPACE/public/en"`，`continue-on-error: true` 仅报告。
- **主仓文档**：`rules/05/site.md` 已按两步口径更新（当前工作树改动，待统一提交）。
- **最近一次成功构建**：2026-12-16 schedule run `49855217287`，zh 硬门 0 残留，en 镜像 129 页有残留仅报告。
- **当前阻塞**：2026-12-16 起连续 6 次部署失败于 build 的 `sep-site-tools linkcheck public`（`pages=7392 links=869040 broken=36 ignored=3`）；A1 修复进行中（壳仓 builder 锚点继承修正＋`tools/linkcheck-ignore.txt` 25 条上游死锚留证，见 `results/linkcheck-ignore-audit-2026-12-19.tsv`）。
- **待主代理验证**：A1 修复合入后触发一次真实 `deploy.yml`，确认 G29 两步与 linkcheck 同绿；`rules/05/site.md` 与相关改动统一提交；en 镜像残留（最新记录 129 页）仍为只报告项，是否转硬门另定。

## 3 C2 现状（v3，未改文件）

- **现行词表**：`tools/data/inspection-false-positives.json` 为 `inspection-false-positives/v1`、`version=3`、`updated=2026-12-17`，共 6 条：logic `L-3/4/5/6`（each／all／some，detail）、register `R-d`（是＋以，detail）、measure `M-6`（跨纪元范围，line）、punct `P-13`（页码范围，line），以及 2026-12-17 新增的 measure `M-2`（Stepanus／Bekker 页码引注）与 punct `P-13`（ISBN／书号内部连字符）。
- **v3 依据**：v3 状态见词表 JSON 自身、`rules/adr/0079-六轴独立质量工序与状态机v3.md` 所引（`inspection-false-positives.json` v3 补 ISBN 与页码行）；`specs/060-six-axis-quality-gates/results/t1-preconditions-2026-12-17.md` 为相关前置凭据。
- **报告现状**：`results/c2-false-positives.md` 仍为 v1／v2 历史记录（§1 写 `version=1`，§5 记复核后 v2），本轮按约束不改该文件。现行口径以 JSON v3 为准；C2 报告与 v3 的文档同步（版本号、6 条清单、2026-12-17 两条的判例与命中／抑制数）留待主代理或另批整改，不在本轮伪造证据。
- **待主代理验证**：C2 报告补 v3 记录时需复跑或引用四器现行实跑证据（suppressed 计数、`false_positive_list.version=3` 落 rv）；现有 v1／v2 历史结论不追溯改写。

## 4 C3 整改详情

### 4.1 并键语义与返回／审计

- 候选别名：`from` 键本身在前，随后 `from.alias` 按 `；` 拆分的各项；去空白、过滤空项、去重保序。
- 与 `to.alias` 按 `；` 拆分后的现有别名比较；只把实际新增项以 `；` 追加到原 `to.alias` 字符串末尾。
- 示例（已入回归）：`from` 键 `此在`、`from.alias=甲；乙`、`to.alias=甲` → 合并后 `to.alias=甲；此在；乙`，`alias_added=["此在","乙"]`，`skipped_aliases=["甲"]`。
- `from` 无 alias 时，`from` 键成为别名（如 `to.alias=甲` → `甲；此在`，`alias_added=["此在"]`）。
- `alias_added`／审计 `aliasAdded` 为实际新增数组；dry-run 不写 TBX 与审计但返回同一 `alias_added`／`skipped_aliases`；成功信封保留 `audit_error: null`（`withdraw` 保留 `audit_errors: []`）的既有字段形状。

### 4.2 审计 fail-closed

- `audit_failure()` 返回 `Envelope::new(command, EXIT_DATA_ERROR)`，`ok=false`，诊断 `E_AUDIT`，消息含“TBX 已落盘，需修复审计”及原始错误；`data` 带 `tbx_written: true`、原始错误与已计算结果，便于修复审计与核对 TBX。
- `merge`：`save`＋`check_after` 之后追加审计，失败即返回错误信封。
- `withdraw`：逐键尝试追加并收集错误，任一失败即返回错误信封；无 `changed` 时不写审计，仍成功返回。
- 未做写前路径预检、不回滚 TBX；以非零错误显式暴露“部分写入”状态，避免脚本误判成功。

### 4.3 历史审计两代格式

- `baseline/termbase/audit.jsonl` 历史行不改写：2026-12-05 最初两行 `aliasAdded` 为字符串（`"Sittlichkeit"`、`"Mīmāṃsā"`）；2026-12-05 复核后至 2026-12-10 行为数组（如 `["Critical Theory"]`）。
- 2026-12-19 起新 `merge` 行恒为实际新增数组（空也为 `[]`），并新增 `skippedAliases`；`withdraw` 行字段未变。
- `sep-core` 无 `audit.jsonl` 读侧；`specs/073-residual-consolidation/bin/d_review.py` 忽略 `aliasAdded`，无需兼容改动。未来分析脚本须同时接受字符串与数组两代。

### 4.4 测试变化与未执行声明

- 更新：`merge_moves_former_id_and_removes_row`、`merge_dedupes_multi_alias`、`merge_dry_run_leaves_tbx_and_audit_untouched`。
- 新增：`merge_adds_from_key_to_alias_without_alias`、`merge_candidates_filter_empty_and_dedupe_in_order`、`merge_audit_failure_returns_error_with_tbx_written`、`withdraw_audit_failure_returns_error_with_tbx_written`。
- 审计失败用例以“把 `baseline/termbase/audit.jsonl` 预建为目录”制造跨平台稳定的不可追加路径，并核对 TBX 已实际变更（`merge`／`withdraw` 均验证）；未退化为只测辅助函数。
- **本轮未执行 `cargo` 与 `sep.exe`**，测试仅经静态复核（函数签名、借用、JSON 字段与断言一致）；`cargo fmt` 风格为手写对齐，未运行格式化器。

## 5 待主代理验证项

1. **C3 编译与测试**：`cd sep-core && cargo test --locked termbase::write`；`cargo test --locked`；`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`；`cargo fmt --check`（手写格式若与本仓 rustfmt 输出有差异请以 `cargo fmt` 为准并复核本报告）。
2. **C3 行为抽验（可选，临时副本）**：将生产 `baseline/termbase/terms.tbx` 复制到临时根，对副本执行一次 `termbase merge --dry-run` 与一次真实 `merge`（或单测已覆盖场景），确认 `alias_added`／`skipped_aliases` 数组与审计行 `aliasAdded` 数组、历史行未被改写；生产 TBX／审计不应因本整改重写。
3. **C1 构建链路**：A1 修复（builder 锚点继承＋`tools/linkcheck-ignore.txt`）合入后触发真实 `deploy.yml`，验证 linkcheck 与 G29 两步；`rules/05/site.md` 与 c1 报告工作树改动统一提交；确认 en 镜像残留报告数。
4. **C2 文档同步**：若批准改 `results/c2-false-positives.md`，将其从 v1／v2 历史口径补齐到现行 v3（6 条、2026-12-17 两条判例、四器 rv 的 `version=3` 与 suppressed 实测数）；本轮按约束未改，不声称已同步。
5. **收尾提交**：本轮改动仅 `sep-core/src/termbase/write.rs`、`c3-flow-lifecycle.md`、`c-group-audit-2026-12-19.md`；提交与推送由主代理统一处理，提交前复核工作树无越界文件。

## 6 边界与结论

- 现有 TBX 无需因本次语义改动重写：profile、字段与序列化未变，改写仅影响后续 `merge`／`withdraw`；既有 `formerId`／`alias` 与历史审计行保持有效。
- C1／C2 文件本轮未改；C2 现行 v3 与 C2 报告历史口径的差异已显式登记为待同步项，不静默视为已闭合。
- C3 代码与文档整改已按批准范围落地；待主代理完成第 5 节验证后可将 C 组记为复核收口。

## 7 2026-12-19 执行收尾（主代理）

- **C1**：壳仓 `f428721` 已推送，部署 run **50439295205 success**（本地同样验证 G29 根级范围 `pages=2471 pages_with_artifacts=0`、en 报告 2451 页／97 页残留不阻断）；C1 由历史快照更新为现行可通过（`c1-render-artifacts.md` 已补 Zola 时期记录）。
- **C2**：`false_positive_list.errors` 非空判红已落地四器；`false_positives.rs` 9 例与四器真实抑制回归 8 例在 `cargo test --lib` 1200 例中通过；v3 证据 `c2-false-positives-v3-2026-12-19.json`、golden 四例 expected/meta 更新且 `golden --all` 53/53 通过；`c2-false-positives.md` 已追加整改节。
- **C3**：`termbase::write` 新语义与审计 fail-closed 已通过 `cargo test --lib`（含新增 6 个相关测试）及 `cargo clippy -D warnings`；生产 TBX 未因此重写。
- 结论：C1／C2／C3 均按批准收口；`sep check --all` 28/28、main CI `6f57726b7` 六工作流 success。
