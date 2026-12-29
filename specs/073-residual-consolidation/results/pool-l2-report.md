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

## 追加重算（2026-12-29，I-c b3 人名收口后）

I-c b3 入库 17 位人名（persons 4,935 → 4,952），其中 11 位本就在本差集内，`recorded=yes` 由 1 增至 **12**：

| key | 说明 |
| ---- | ---- |
| Henry VIII | 原有命中 |
| Bertrando Spaventa／Silvio Spaventa／Claudia Card／Peter Vanderschraaf／John Gray／Rahel Jaeggi／Stephen Wolfram／Stevan Harnad／Grant Lamond／William Morris／Stephen Langton | 本轮新登，折叠键与池候选一致 |

- 数据：`results/pool-l2.tsv` 按 `termbase::fold::norm_key` 口径全量重算 `recorded` 列（8,325 行不变，`yes` 12／`no` 8,313）。
- 断言同步：`i33_l2.rs` 的 `pkeys.len()` 4,935→4,952、`recorded` 1→12；persons 折叠键新增的 11 条在池侧仍标 `no` 之外的 `yes`，不改池 `type`／`status`（池侧纠偏另线处理）。


## 追加重算（2026-12-30，P0-4 池回写后）

池回写把 614 条已入册候选离开 `new`（ADR-0144），其中 **77 条为 `person` 型**，故本差集由 8,325 降为 **8,248** 行；`recorded=yes` 仍为 **12**（Henry VIII＋b3 新登 11 人，这 12 位在 persons.tbx 与池中均未变动）。

- 重生器：`specs/073-residual-consolidation/bin/i33_l2_regen.js`（`write` 参数才写盘；排序须与 Rust `Ord` 逐字节等价，不能用 `localeCompare`——后者区域感知排序会与 Rust 字节序分叉）。
- 判据治理：`sep-core/tests/i33_l2.rs` 同日由「精确快照断言（8,325 行／4,960 键／recorded=12）」改为**结构判据**——逐行仍按当前池重算比对（派生视图陈旧即红），另加非空、行数对齐、重算命中数与文件 yes 行数一致、Henry VIII 锚点四项结构断言。与 `term_grade` 黄金案例（同日改 `compare_mode=shape`）同族处理：数据快照不作契约。
