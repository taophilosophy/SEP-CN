# c 波余量 triage 与批次计划（2026-12-29）

- 依据：用户 2026-12-29 裁定采纳「选项 A」——按 `i-az-sweep.md` §10.1 补全 triage，使 c 波四态求和闭合、入队者 0 未判。
- 输入：`tasks/term-pool.json`（71,936 候选，`status=new` 53,166）；c 波 171 件涉及 **24,106** 条，其中 `new` **18,467**。
- 产物：`c-sweep-triage-2026-12-29.tsv`（18,467 行，8 列：slug／key／type／freq／files／triage／reason／batch_hint）。

## 1 分桶（依 §10.1 判据 `termhood_ok 且（freq≥5 或 files≥2）`）

| triage | 条数 | 处置 |
| ---- | ---: | ---- |
| `pending-adjudication` | **13,299** | 满足入队判据、尚未裁定——须逐条裁定（b7 起 10 批） |
| `deferred:same-shape` | 1,818 | 与 b1–b6 已裁键同形，已有出口，无需再裁 |
| `deferred:person-line` | 1,881 | `type=person`，归 I29 人名线 |
| `deferred:work-title` | 150 | 斜体作品名，归 work_line（E2 线） |
| `deferred:below-threshold` | 1,319 | `freq<5` 且 `files<2`，§10.1 明定不入队 |
| 合计 | **18,467** | 求和闭合 |

**首次分桶的更正**：初版把 `freq<20` 全归「低频」，实测其中 **3,192 条**其实满足入队判据（`freq 5–19` 或 `freq<5` 但 `files≥2`），已按阈值重分，待裁定数由 10,107 更正为 **13,299**。此更正留痕于本文件。

## 2 批次计划（每片 280 行，对齐 b6 实测单切片容量）

| 批次 | 片数 | 行数 | 状态 |
| ---- | ---: | ---: | ---- |
| b7 | 5 | 1,400 | 2026-12-29 启动（freq 降序头段） |
| b8–b15 | 各 5 | 各 1,400 | 队列已切好，待启 |
| b16 | 3（280／280／139） | 699 | 收尾批 |
| 合计 | 48 片 | 13,299 | — |

队列目录：`state/b8`…`state/b16`（各 `queue-<N>.tsv` 与 `slugs-<N>.txt`），清单见 `state/c-sweep-batches.json`。

## 3 与池的关系（未改单一事实源）

**未改 `tasks/term-pool.json`**。原因：池 status 体系只有 `new` 与 `rejected:<理由>`／`published`，没有 `triage:*` 类值；新增该类值属单一事实源变更，影响全库口径，超出本轮授权。本轮以 **triage 台账**为凭证（每行带 slug／key／freq／files／归因），四态求和时可据台账判「已显式归类」。是否把台账回写池 status（新增 `deferred:below-threshold` 等值）须另行批准。

## 4 波闭合判定口径（本轮采用，留待用户确认）

- `registered`←b1–b6 已裁 5,285 条（口径另见 checkpoint）；
- 已裁且非 registered 者计入 `pool_rejected`（按出口 reject_*／person_line／work_line／verify 等）；
- `deferred:same-shape`／`person-line`／`work-title`／`below-threshold` 计入 `pool_unjudged` 或 `new`（依 §10.1「不入队者显式标 triage 并逐件计数」）；
- `pending-adjudication` 清零即达「入队者 0 未判」。
