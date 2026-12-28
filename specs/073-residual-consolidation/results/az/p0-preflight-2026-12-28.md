# I 组 c 波恢复批（b3）重钉记录（2026-12-28）

- 触发：073-I-c 自 2026-12-10 `b2-complete` 后停摆；2026-12-28 K3 收口（C-18 重建使 TBX `source_ref` 变 249 处）致 2026-12-10 基准钉失效；用户“复核后全量推进，最多5个子代理”批准恢复。
- 新钉（2026-12-28T16:46Z）：

| 项 | 值 |
| ---- | ---- |
| HEAD | `486acbad` |
| `baseline/termbase/terms.tbx` SHA-256 | `ca8fa791…`（前 16 位；10,593 条） |
| `baseline/termbase/persons.tbx` SHA-256 | `80be315d…`（前 16 位；4,935 条） |
| `tasks/term-pool.json` SHA-256 | `df25cd1a…`（前 16 位；71,936 候选，status=new 53,166） |
| `git rev-parse HEAD:en` | `fb662fefc67d834ca15238d4c78fb43d27d9aa8a` |
| `git rev-parse HEAD:html` | `d79aff0f402cfc7bfda1e20846695ff8617321ca` |
| `baseline/entries.json` 词条数 | 1,877 |
| `rustc -V` | 1.101.0 (4fe83d837 2026-12-22) |

- 与 2026-12-10 钉的差异解释：TBX terms SHA 变（E2 187＋E4 376＋K3 撞形补记／D3 重建 249 次 `source_ref` 写库）；persons 不变；pool SHA 变（E2／E4 池状态推进至 new 53,166）；en／html 树未变（无上游 intake）。
- harvest 缓存重建：`specs/008-terminology-campaign/results/harvest-cache/` 缺（gitignored 且工作区已清），已 `sep termbase harvest --letter c` 重建 240 文件（含 69 补充页）＋`cache_written 238`；候选 72,123（全池口径）。
- 本批切片：c 波剩余 **148 件**（171 件中已完成 23；16 待补＋132 部分）按队列负载均衡切 5 片（25／27／29／35／32 件），队列行 276／300／322／373／337（每件 freq 前 12）。
- 纪律：子代理只读裁定，产出 `state/ic-b3/sq<N>/`；写库仍由主代理单线程执行（ADR-0034／ADR-0136）。
