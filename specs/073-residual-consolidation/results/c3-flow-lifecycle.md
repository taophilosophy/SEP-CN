# 073-C3 G32 术语生命周期：未用撤回与并键

- 日期：2026-12-05
- 状态：完成（实现＋测试＋临时副本实跑；未对生产 TBX 做任何撤回／并键）
- 依赖：A2.7（已完成）
- 任务正本：`specs/073-residual-consolidation/ren-wu-shu-073.md` §3 073-C3

## 1 实现

| 项 | 位置 | 要点 |
| ---- | ---- | ---- |
| 子命令 | `sep-core/src/termbase/mod.rs` | `sep termbase withdraw`、`sep termbase merge`；参数与现有 add/set/deprecate/rename 同风格 |
| 写库 | `sep-core/src/termbase/write.rs` | `withdraw()`：置 `deprecated` 并保留原行；`merge()`：删除 from 行、旧 id 追加到 to 的 `formerId`、from 键入 to 的别名 |
| 审计日志 | `baseline/termbase/audit.jsonl` | 逐行 JSON，只追加；字段 `at`／`action`／`kind`／`key` 或 `from`＋`to`／`formerId`／`date`／`reason`／`actor` |
| 兼容 | 现有 rowspec 流水线 | `termbase flow` 旧 rowspec 语义未改；新命令与 flow 共用 TBX 载体、单写者锁、写后 `check_after` |
| 保护 | — | 缺任一 key 全部拒绝且不写盘；`from == to` 拒绝；`date`／`reason` 必填；`--dry-run` 不写 TBX 与审计 |

TBX `status` 合法值只有 `candidate`／`current`／`deprecated`（`tbx.rs` validate），故“未用撤回”落 `deprecated` 并保留原行，不新增非法状态；并键的可追溯性靠 `formerId`（与 T014 rename 同一机制）。

## 2 测试与静态检查

```text
cargo test -p sep-core --locked termbase::write
running 15 tests ... test result: ok. 15 passed; 0 failed

cargo test -p sep-core --locked
test result: ok. 339 passed; 0 failed

cargo clippy --all-targets --locked -- -D warnings -D unsafe_code
Finished (无警告)
```

新增 5 个回归：`withdraw_deprecates_and_audits`、`withdraw_rejects_missing_key_without_writing`、`merge_moves_former_id_and_removes_row`、`merge_rejects_self_merge`、`merge_dry_run_leaves_tbx_and_audit_untouched`。

## 3 临时副本实跑（机制演练，不构成术语裁定）

复制生产 `baseline/termbase/terms.tbx` 到临时目录，只对该副本操作：

```text
sep --root <tmp> termbase withdraw --key "AI art" --date 2026-12-05 --reason "C3 机制演练：未用撤回" --dry-run --json
→ ok，changed=["AI art"]，未写审计

sep --root <tmp> termbase withdraw --key "AI art" --date 2026-12-05 --reason "C3 机制演练：未用撤回" --json
→ ok，check.entries=9244，counts_match=true，audit=baseline/termbase/audit.jsonl，audit_errors=[]

审计行：
{"at":1796471936,"action":"withdraw","kind":"terms","key":"AI art","status":"deprecated","date":"2026-12-05","reason":"C3 机制演练：未用撤回","actor":"ykla"}

sep --root <tmp> termbase merge --from "Ajari" --to "AI art" --date 2026-12-05 --reason "C3 机制演练：并键" --json
→ ok，former_id=t-13652d72fdc1f445，alias_added=Ajari，check.entries=9243，counts_match=true

审计行：
{"at":1796471940,"action":"merge","kind":"terms","from":"Ajari","to":"AI art","formerId":"t-13652d72fdc1f445","aliasAdded":"Ajari","date":"2026-12-05","reason":"C3 机制演练：并键","actor":"ykla"}

验证：terms.tbx 中 from 键残留 0 条；formerId 写入 to 条目。
```

临时目录实跑后已删除；生产 TBX／审计日志未改动。

## 4 验收对照

| 任务书验收 | 结果 |
| ---- | ---- |
| 两子命令可用 | `sep termbase withdraw`／`merge` help 与实跑均可用 |
| 审计日志可查 | `baseline/termbase/audit.jsonl` 两行可读，含理由、日期、操作者 |
| 测试绿 | 定向 15／15、全量 339／339 |
| T036 迁移不丢失 | 实现位于 Rust `sep termbase` 等价层；不新增 Python；旧 rowspec 语义未变 |

## 5 复核修复（2026-12-05）

用户裁定“按分号拆分去重”，已落地：`merge` 把 from 的 `alias` 按 `；` 拆成单个别名，逐个与 to 的现有别名（同样按 `；` 拆分）比较，只追加缺失项；审计 `aliasAdded` 与返回 `alias_added` 改为实际新增的数组。

- 回归：`merge_dedupes_multi_alias`（from.alias=“甲；乙”、to.alias=“甲” → “甲；乙”）。
- 实跑：临时副本同一场景合并后 `to.alias=甲；乙`，不再重复。
- 全量测试：`cargo test -p sep-core --locked` 340 passed。

复核报告：`results/c-group-review-2026-12-05.md`。

## 6 留项

- 本卡只提供工具，不代替 D2／D3／D6 的并键与别名裁定；生产库的撤回／并键须逐条有内容裁定与证据。
- `withdraw` 目前逐键操作；批量核销清单可由调用方循环或后续扩 `--keys-file`，本卡不预造需求。

## 7 复核整改（2026-12-19）

本节为经用户批准的 C3 复核整改记录，追加于既有报告之后；§1–§6 历史内容不改写。

### 7.1 并键别名语义统一

- `sep-core/src/termbase/write.rs` 的 `merge` 现以 **`from` 键本身＋`from.alias` 按 `；` 拆分的全部别名** 为候选别名；每项去空白、过滤空项，并对候选去重（保留首次出现顺序）。
- 候选与 `to.alias` 按 `；` 拆分的现有别名（同样去空白、过滤空项、去重后比较）逐项比对；只有 `to.alias` 中尚不存在的项才以 `；` 追加，`to.alias` 原有字符串原样保留在前。
- 覆盖两种情形：`from` 无 alias 时 `from` 键本身成为别名；`from.alias` 非空时 `from` 键与全部别名都参与合并。示例：`from` 键 `此在`、`from.alias` 为 `甲；乙`，`to.alias` 为 `甲` → 合并后 `to.alias` 为 `甲；此在；乙`，实际新增数组为 `["此在","乙"]`（`甲` 记入 `skipped_aliases`／审计 `skippedAliases`）。
- 辅助函数：`split_aliases`（拆分去空白去重）、`merge_candidates`（候选构造）、`plan_aliases`（对照现有别名得出实际新增与跳过）、`append_aliases`（以 `；` 追加且不改写既有别名串）。
- 返回与审计：`alias_added` 与审计 `aliasAdded` 改为**实际新增数组**（`Vec<String>`）；dry-run 走同一计算并返回相同的 `alias_added`／`skipped_aliases`，但不写 TBX 与审计。输出新增 `skipped_aliases` 字段，审计新行新增 `skippedAliases` 字段；既有字段语义不变（`former_id`、`check`、`audit` 等保持原义，成功信封保留 `audit_error: null`／`audit_errors: []` 的既有形状）。

### 7.2 审计写入 fail-closed

- `audit_append` 返回 `Err` 时不再返回 success 信封。`audit_failure()` 统一返回 `EXIT_DATA_ERROR`（退出码 3，`ok=false`）的错误信封，诊断码 `E_AUDIT`，错误信息为“审计日志写入失败（TBX 已落盘，需修复审计）：{原始错误}”；信封 `data` 带 `tbx_written: true`、原始错误（`merge` 的 `audit_error`／`withdraw` 的 `audit_errors` 数组）及计算结果（`alias_added`、`former_id`、`check`、`audit` 等），不丢失错误上下文。
- `merge` 在 `save`＋`check_after` 成功后追加审计；追加失败即返回上述非零错误。
- `withdraw` 尽量继续尝试其余键的审计写入并收集全部错误；只要存在任一错误即返回上述非零错误（`audit_errors` 为全部错误数组）。`changed` 中无键或全部键已 `deprecated` 时不写审计，仍按成功返回。
- 采用最小稳妥做法：未在写 TBX 前预检审计路径可写，也不自动回滚 TBX；失败时以非零错误显式说明“TBX 已落盘，需修复审计”，由操作者补齐审计行或按审计修复流程处理。行为不是“静默成功”。

### 7.3 审计历史两代格式

- `baseline/termbase/audit.jsonl` 历史行不改写。已存在两代 `aliasAdded`：2026-12-05 最初两行 `merge` 为字符串（如 `"aliasAdded":"Sittlichkeit"`、`"aliasAdded":"Mīmāṃsā"`）；2026-12-05 复核整改后至 2026-12-10 的行已为数组（如 `"aliasAdded":["Critical Theory"]`）。2026-12-19 起新写入的 `merge` 行 `aliasAdded` 恒为实际新增数组（即使为空也写 `[]`），并新增 `skippedAliases` 数组。
- `sep-core` 无 `audit.jsonl` 读侧；本仓 `specs/073-residual-consolidation/bin/d_review.py` 仅读取 `action`／`from`／`to`／`formerId` 并忽略 `aliasAdded`，故无需代码兼容层。若后续新增审计分析读取 `aliasAdded`，须同时接受字符串与数组两代格式。`withdraw` 审计行（`key`、`status`、`date`、`reason`、`actor`）未改。

### 7.4 测试变化

- 更新 `merge_moves_former_id_and_removes_row`：校验 `alias` 精确为 `此在`、返回 `alias_added` 为 `["此在"]`、审计 `aliasAdded` 为数组。
- 更新 `merge_dedupes_multi_alias`：按新语义期望 `to.alias` 为 `甲；此在；乙`，返回 `alias_added=["此在","乙"]`、`skipped_aliases=["甲"]`，审计 `aliasAdded=["此在","乙"]`、`skippedAliases=["甲"]`。
- 新增 `merge_adds_from_key_to_alias_without_alias`：`from` 无 alias、`to.alias=甲` → 追加 `此在`，返回与审计均为 `["此在"]`。
- 新增 `merge_candidates_filter_empty_and_dedupe_in_order`：直接校验辅助函数的空项过滤、去重保序与追加逻辑（不依赖文件系统与平台）。
- 更新 `merge_dry_run_leaves_tbx_and_audit_untouched`：dry-run 下 `alias_added`／`skipped_aliases` 与实际计算一致，TBX 字节不变、无审计文件。
- 新增 `merge_audit_failure_returns_error_with_tbx_written` 与 `withdraw_audit_failure_returns_error_with_tbx_written`：把 `baseline/termbase/audit.jsonl` 预建为目录（跨平台稳定的不可追加路径），断言退出码 `EXIT_DATA_ERROR`、诊断含 `E_AUDIT` 与“TBX 已落盘”、`data.tbx_written=true`，并核对 TBX 实际已变更（`merge` 删 from 行／`withdraw` 置 `deprecated`）。Windows 与其他平台在目录作为目标时打开均失败，无须平台分支，故未退化为仅测辅助函数。
- 既有 `withdraw`／`merge` 其他用例（缺键全拒、自并拒绝、审计内容等）经静态复核签名与断言与新行为一致。**本轮按要求未执行 `cargo` 与 `sep.exe`**（主代理并行转换中），上述测试待主代理统一执行 `cargo test -p sep-core --locked termbase::write`、`cargo test -p sep-core --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 与格式检查后确认。

### 7.5 影响与不重写既有 TBX

- 本次仅改 `merge`／`withdraw` 的写回语义与审计错误处理，不改 TBX profile、字段、序列化顺序、锁与校验逻辑；现有 `terms.tbx`／`persons.tbx`／`quotations.tbx` 无需因语义改动重写或迁移。
- 既有已并入条目的 `alias`／`formerId` 保持有效；历史上已完成的并键不追溯更改（如需补全某条别名，按正常 `termbase set` 或后续并键流程处理）。
- 历史审计行保持原样且仍是合法 JSON；新旧 `aliasAdded` 类型差异仅影响未来可能的审计统计脚本，已在 §7.3 注明兼容要求。
