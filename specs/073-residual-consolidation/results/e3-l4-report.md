# E3 T054 L4 引文层分流复核（2026-12-20）

- 对象：`tasks/term-pool.json` 中 `status=new` 且 `type=quoted` 的 7,619 条候选（池 SHA-256 前 16 `0fa2aac03e0a20ae`）。
- 产物：`results/pool-l4.tsv`（7,619 行）、`results/pool-l4-q.tsv`（22 行）、`results/pool-l4-manual.tsv`（22 行人工复核）。
- 判据：含限定动词或句末标点者转 Q 层；纯引号片段留池；不裁为术语（`bin/e3_l4.py --check` 复算一致）。

## 结果

| 项 | 数 |
| ---- | ----: |
| L4 候选 | 7,619 |
| 转 Q 层（`q_layer`） | 22 |
| 留池（`pool`） | 7,597 |
| 未分 | 0 |

- 判据分布（`pool-l4.tsv` 覆写后）：`pure_fragment` 7,227（pool 7,222＋q_layer 5）、`verb_review` 376（pool 375＋q_layer 1）、`sentence_like` 16（全 q_layer）。
- 22 条人工复核表 `pool-l4-manual.tsv` 全部 `q_layer` 且有备注，键集合与 `pool-l4-q.tsv`、`pool-l4.tsv` 的 q_layer 集合一致。
- 对账 F 组：22 条为英文整句（如 `Ducks lay eggs`、`John seeks unicorn`），F1 的 316 条为非英文引文台账，两者不混；清单留 E3 证据。
- 复算校验：`sep-core/tests/e3_l4.rs`（1 例）逐行检查 0 未分、去向合法、Q 清单与人工复核三表一致。
- I 组未再推进；E 组由 0／5 进为 1／5；合计 119 单元中 73 完成／46 剩余。
