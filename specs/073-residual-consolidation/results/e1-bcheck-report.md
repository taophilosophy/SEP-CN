# E1 L1 B_check 492 核证收口（2026-12-20）

- 对象：`pool-l1-final.tsv` 中 `final=B_check` 的 492 条（此前批次 1–19 的人工 B 档待查证集合）。
- 产物：`pool-l1-batch20.tsv`（100 条）、`pool-l1-batch21.tsv`（392 条）；`pool-l1-final.tsv` 同步更新。
- 判定口径：标准术语／稳定译名者转 `A_direct` 并填译法；泛搭配、形容词短语无法定成术语或残句者降 `C_deferred`；本轮不写 TBX、不登记录。

## 结果

| 批次／集合 | 条数 | A_direct | C_deferred | B_check 残留 |
| ---- | ----: | ----: | ----: | ----: |
| batch20（前 100 条） | 100 | 91 | 9 | 0 |
| batch21（余 392 条） | 392 | 383 | 9 | 0 |
| **B_check 合计** | **492** | **474** | **18** | **0** |

- `pool-l1-final.tsv` 现行 3,006 行：`A_direct 1,021`／`C_deferred 1,894`／`I_person 51`／`W_work 35`／`R_registered 5`；`A_direct` 行译法均非空。
- E1 剩余由 2,123 条降为 **1,631 条**（全部为 `term_shape` 低频候选，尚未进 `pool-l1-final.tsv`）。
- 复算校验：`sep-core/tests/e1_l1.rs`（1 例）验证 `pool-l1-final.tsv` 计数、B_check=0、A 译法非空与 batch20／21 行数。
- E1 仍为部分完成；E 组计数不变（1／5，总 119／73／46）。
