# W5 候选池分层收口（073-E5，快照 2026-12-05）

- 池：`tasks/term-pool.json`；SHA-256 `0fa2aac03e0a20aebfe24703acd4a9ff1b5812d164b74f9a2e659abf5e589007`；写入后 `bbed9841ec62bfc185ff409a29acb06f85ffb7d45163e355d0408d8ee332febc`
- 口径：`status=new` 按 type 分层；L2 人名差集计数取池快照，I33 已核对一致（`results/pool-l2.tsv` 8,325 行）。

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
| deferred | 42070 |
| done | 1784 |
| person_line | 8663 |
| q_layer | 22 |
| queued | 3933 |
| registered | 349 |
| work_line | 278 |

## 闭合

- L1 15,721＋L2 8,325＋L3 20,140＋L4 7,619＋L5 5,294＝57,099。
- 未裁者保持 `status=new` 并记 `triage=deferred`；不伪造“已裁”。
- 2026-12-21 已写池（layer／triage 全量落盘，57,099 条闭合，写后 SHA `bbed9841ec62bfc185ff409a29acb06f85ffb7d45163e355d0408d8ee332febc`）。
