# I33 L2 人名差集复核（2026-12-20）

- 对象：`tasks/term-pool.json` 中 `status=new` 且 `type=person` 的 8,325 条候选。
- 输入钉：`term-pool.json` SHA-256 前 16 `0fa2aac03e0a20ae`；`persons.tbx` SHA-256 前 16 `fa8821714e7d4b2e`。
- 折叠口径：Rust `termbase::fold::norm_key`（剥 `*`、NFD 去组合符、空白归一、casefold）。
- 产物：`results/pool-l2.tsv`（表头 `key\tfreq\tfirst_source\trecorded`；8,325 数据行）。

## 结果

| 项 | 数 |
| ---- | ----: |
| L2 候选 | 8,325 |
| 与 persons 折叠键命中（`recorded=yes`） | 1（`Henry VIII`） |
| 未命中（`recorded=no`） | 8,324 |
| 未分 | 0 |

- `first_source` 取池 `sources[0]`（与 E2／E4 同口径）；`freq` 取池 `freq`。
- 只做差集，不建人名行、不改 `persons.tbx`、不动终态。
- 复算校验：`sep-core/tests/i33_l2.rs` 从当前池与 `persons.tbx` 重算 8,325 行并逐行比对 `results/pool-l2.tsv`（1 例通过，`recorded=yes` 为 1）。
- I 组由 2／35 进为 3／35；合计 119 单元中 71 完成／48 剩余。
