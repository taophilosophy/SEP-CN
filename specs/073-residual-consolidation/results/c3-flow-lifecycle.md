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
