# W5 候选池分层收口（073-E5，快照 2026-12-05）

- 池：`tasks/term-pool.json`；SHA-256 `0fa2aac03e0a20aebfe24703acd4a9ff1b5812d164b74f9a2e659abf5e589007`（dry-run，未写）
- 口径：`status=new` 按 type 分层；L2 人名差集计数取池快照，待 I33 回传后复算。

| 层 | 条数 |
| ---- | ----: |
| L1 | 15721 |
| L2 | 8325 |
| L3 | 20140 |
| L4 | 7619 |
| L5 | 5294 |
| **合计** | **57099** |

## triage

| triage | 条数 |
| ---- | ----: |
| deferred | 41430 |
| done | 547 |
| person_line | 8614 |
| q_layer | 22 |
| queued | 6056 |
| registered | 228 |
| work_line | 202 |

## 闭合

- L1 15,721＋L2 8,325＋L3 20,140＋L4 7,619＋L5 5,294＝57,099。
- 未裁者保持 `status=new` 并记 `triage=deferred`；不伪造“已裁”。
- 待办：写池须持写锁（本脚本默认 dry-run）；L2 差额已由 I33 复核（`results/pool-l2.tsv` 8,325 行，与池 L2 8,325 一致；2026-12-20）。
