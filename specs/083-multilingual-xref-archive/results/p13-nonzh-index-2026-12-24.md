# P13 非中文段落索引与字符比分档（2026-12-24 11:30）

> 对应 Q15（完整性按语言分档）与 Q18（非中文逐段判据）。交付 `baseline/xref/align/para-index-nonzh.jsonl`、`baseline/xref/eval/ratio-bands.json`。

## 1 段落索引

| 项 | 数值 |
| --- | ---: |
| 条目 | **222**（葡 221＋日 1） |
| 段落 | **61,948** |
| 每篇中位 | 243 段 |
| 最长 | 1,960 段 |
| 分册 | 43（葡 42＋日 1） |
| 最大分册 | `15540213` 2,987 段；其次 `15522402` 2,681、`15701043` 2,581 |

索引字段：`item_id/slug/lang/p_id(order)/chars/sha256/head`；`p_id` 形如 `mohism#pt.p001`，供逐段判据与后续台账引用。切分规则：空行分段，跳过 `#` 标题、`>` 引用块与「Autor/Tradução/Revisão/卷次」行。

## 2 字符比分档（Q15）

以全部可比条目计算「译文非空白字符／`src` 英文正文」；满分带 P25–P75，零分带 P5–P95，带外线性衰减。

| 语种 | n | P5 | P25 | P50 | P75 | P95 | 结论 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| pt | 219 | 1.040 | 1.144 | **1.268** | 1.412 | 1.875 | 已校准 |
| ja | 1 | — | — | — | — | — | 样本不足（<5），不设字符比维度 |

- 葡文译／英比中位 1.268，符合葡语较英语冗长的语言事实；旧有的中英 0.18–0.55 阈值对葡文完全不适用，已按 Q15 分档替代。
- 3 条葡文条目缺 `src`（`scientific-explanation`、`sin-christian`、`concepts-god`），未参与校准；日文仅 1 条，完整性只计「节覆盖率＋文献节」。

## 3 对通读排期的影响

- 非中文全量 61,948 段，是中文（5,855 段）的 **10.6 倍**；按每代理 2,500–3,000 段计，需约 **21–25 个代理批**，或 6 代理 × 4 批。
- 拟按分册分批：优先 7 个与中文重叠词条（aesthetic-judgment、epistemology、liberty-positive-negative、mohism、mohist-canons、school-names、wang-yangming）＋`moral-responsibility`（日），再按分册段数从大到小推进。
- 每批仍按 Q18：`paras_read = paras_total`，逐段留判据，产 `issues/<item_id>.tsv` 与台账片段。

## 4 交付

- `align/para-index-nonzh.jsonl`（61,948 行）；
- `eval/ratio-bands.json`（pt 校准、ja 不足）；
- 本节无评分产出，仅为基础设施。
