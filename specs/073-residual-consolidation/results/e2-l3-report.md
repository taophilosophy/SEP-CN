# E2 T053 L3 书名／刊名分层验收复核（2026-12-20）

- 对象：`tasks/term-pool.json` 中 `status=new` 且 `type=italic` 的 20,140 条（池快照 `0fa2aac03e0a20ae`）。
- 产物：`results/pool-l3.tsv`（20,140 行；列 `key／freq／docs／word_count／shape／decision／note／first_source／owner／date`）。

## 验收对照（073 任务书 E2）

| 验收项 | 实测 | 结论 |
| ---- | ---- | ---- |
| 入册候选有配对或正文用例 | `in_catalog` 1,165 行全部有 `first_source` 正文用例与 owner／date；`word_count` 最大 4（无整句） | 达 |
| 其余 deferred | `deferred` 18,926 行全部有 `note` 判据说明（非书名形态／结构词等） | 达 |
| registered | 49 行（既有 TBX） | 达 |
| 不把整句当书名 | in_catalog 形态仅 `single_cap 701／title_case 264／latin_work 127／mixed_title 56／journal 17`；无长句 | 达 |
| 全量分流 | 20,140＝1,165＋18,926＋49，0 未分 | 达 |

- 复算校验：`sep-core/tests/e2_l3.rs`（1 例）逐行断言 20,140 行、三态计数、入册候选正文用例／owner／date、整句排除与 deferred 理由非空。
- **边界**：1,165 条 `in_catalog` 为候选清单，其书名汉译与 TBX 写库不在 E2 产出验收内（E 组只读，写库属后续 W1／I 写队列）；本轮不写 TBX。`registered` 49 条既有条目保持。
- **2026-12-20 用户裁定（选 2：重开并补写库）**：E2 改记**部分完成**；本报告产出验收事实保留，待办为 1,165 条 `in_catalog` 书名汉译与登记实际写 TBX（需大量内容裁定与写库批准）。E 组 1／5，合计 119 单元中 73 完成／46 剩余。
- **2026-12-28 写库进度（b1）**：用户四问裁定（逐条回源裁定／同步更新池／分桶分批流水）；首批 b1 裁定 60 条（new 12／existing 15／deferred 33，含 Book of Letters 并键归 Kitāb al-ḥurūf），TBX 10,030→10,042；详见 `results/e2-l3-write-report.md`、`results/e2-adjudication.tsv`、`tasks/manifests/2026-12-28-e2-b1.json`。
- **2026-12-28 写库进度（b2–b6 补记）**：b1–b6 共裁定 410／1,165 条（new 41／existing 60／deferred 309），TBX 10,030→10,071，pool-l3 计数 755／19,235／150；逐批复算见 `results/e2-l3-write-report.md`、`results/e2-adjudication.tsv`、`results/073-review-2026-12-28.md`。

- **2026-12-28 E2 收口**：b1–b14 完成 `in_catalog` 1,165 条全部裁定与写库（new 187／existing 147／deferred 831）；TBX 10,030→10,217；`pool-l3.tsv` in_catalog 0／deferred 19,757／registered 383；E2 完成，任务清单勾选；证据 `results/e2-l3-write-report.md`、`results/e2-adjudication.tsv`。
