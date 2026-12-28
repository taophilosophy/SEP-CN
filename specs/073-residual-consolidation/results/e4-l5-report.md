# E4 T055 L5 原文层对账验收复核（2026-12-20）

- 对象：`tasks/term-pool.json` 中 `status=new` 且属 L5 的 5,294 条（foreign／arabic／greek／cjk／devanagari／hebrew／cyrillic；池快照 `0fa2aac03e0a20ae`）。
- 产物：`results/pool-l5.tsv`（5,294 行）、`results/l5-und.tsv`（100 行）、`results/l5-und-review.tsv`（100 行）。

## 验收对照（073 任务书 E4）

| 验收项 | 实测 | 结论 |
| ---- | ---- | ---- |
| 5,294 条 0 未分 | `new_candidate 2,748`／`pool 1,970`／`person_like 228`／`work_like 164`／`registered 184`，合计 5,294，decision 无空 | 达 |
| 新登记有 owner／日期 | 2,748 条 `new_candidate` 全部 `owner=术语员（交 I 组同批）`、`date=2026-12-05` | 达 |
| 补列可复核 | 100 条 und 源语逐条复核：`add_original 68`（有 `assign_lang`＋`assign_term`）、`keep_dash 32`（保留 `—` 终态），每条有 note；见 `l5-und-review.tsv` | 达 |
| TBX 现有键对账 | `registered 184` 有 TBX 溯源（162 条 `tbx_id`＋`tbx_key`；22 条 cjk 中文译名命中记于 note） | 达 |

- 复算校验：`sep-core/tests/e4_l5.rs`（2 例）断言 5,294 行、五态计数、`new_candidate` owner/date、registered 溯源、und 复核 100 行及 68／32；并逐条核对 68 条 `add_original` 的 TBX `source`／`source_lang` 与复核表一致。
- **边界**：68 条补原文列与 2,768 条新登记候选的实际 TBX 写入属写库队列（I 组／W1 同批），不在 E4 只读出表验收内；本轮不写 TBX、池 SHA 不变。`l5-und.tsv` 中 decision 为初始 `review`，复核结论在 `l5-und-review.tsv`。
- **2026-12-21 写入**：68 条 `add_original` 已按 `l5-und-review.tsv` 的 `assign_term`／`assign_lang` 写入 `terms.tbx` 的原文列与 `source_lang`（68/68 核对；`zh/shu-yu-biao.md` 已重渲染）；`sep-core/tests/e4_l5.rs` 增 TBX 防回归断言；`sep termbase set --field source_lang` 已开放（写后自动 check）。**复核补遗**：20 条 `new_candidate` 经引号／连字符／单复数变体匹配既有 TBX（如 `erôs`→`erôs / eros`、`kleśas`→`kleśa`、`Upaniṣads`→`Upaniṣad`、`禮記`→`Liji`、`春秋`→`Chunqiu`），改归 `registered` 并填 `tbx_id`／`tbx_key`／`tbx_src_lang`；故新登记余 **2,748 条**。**待办**：2,748 条 `new_candidate` 新登记仍待人工判定与写 TBX。
- **2026-12-20 用户裁定（选 2：重开并补写库）**：E4 改记**部分完成**；本报告产出验收事实保留，待办为 68 条补原文列与 2,768 条 `new_candidate` 新登记实际写 TBX（需内容裁定与写库批准）。E 组 1／5，合计 119 单元中 73 完成／46 剩余。

- **2026-12-28 E4 收口**：2,748 条 new_candidate 完成逐条判定与写库（new 376／existing 340／person 516／work 398／pool 234／reject 884，7 组重复产物归并、3 组拼音撞键加限定）；TBX 10,217→10,593（概念层 +376 行）；`pool-l5.tsv` 终态 new_candidate 0／registered 900／person_like 744／work_like 562／pool 3,088；`term-pool.json` new 53,166（L5 2,526；queued 0）；E4 完成、E 组 5／5、计数 124／81／43；证据 `results/e4-l5-write-report.md`、`tasks/manifests/2026-12-28-e4-1..12.json`。
