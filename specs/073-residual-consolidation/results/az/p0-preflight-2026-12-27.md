# 073-I0 重钉（2026-12-27，12-09 后上游新增两件）

- 结论：基准已按 2026-12-27 树重钉；27 波台账补 2 行（1,875→**1,877**）；I 组继续按 ADR-0136 常设授权推进；写库批准沿用 2026-12-05 A0 签注“批准写库”（写库单线程，按波次提交）。
- 触发：12-09 重钉后上游新增 2 件词条（`pseudo-scotus` 2026-12-13、`ibn-arabi-school` 2026-12-21），`baseline/entries.json` 1,875→1,877，而 `results/az/*.tsv` 仍 1,875 行。
- 复核：12-09 后有无“已扫词条”失效？逐项核 `entries.json` 中 `fetched_at` 晚于 12-09 的 4 条——

| slug | fetched_at | 变化 | 台账状态 | 处置 |
| ---- | ---- | ---- | ---- | ---- |
| `pseudo-scotus` | 2026-12-13 | 新词条（first published Dec 10, 2026） | 不在台账 | 补 p.tsv 一行（见 §3） |
| `ibn-arabi-school` | 2026-12-21 | 新词条（first published Dec 18, 2026） | 不在台账 | 补 i.tsv 一行 |
| `social-procedures` | 2026-12-13 | 实质修订（`substantive_revision` Dec 9, 2026） | 待执行 | 未扫描，无过期；s 波（第 4）按新文扫 |
| `understanding` | 2026-12-13 | 实质修订（`substantive_revision` Dec 9, 2026） | 待执行 | 未扫描，无过期；u 波（第 24）按新文扫 |

- 另核：12-09 同步那批 32 件真变更中，落在已开工的 c 波的 7 件（cellular-automata、chinese-logic-language、chinese-room、comte、content-nonconceptual、croce、cugoano）均系 12-10 c 波开工之后按新文抽取（c 波 checkpoint：2026-12-10、baseline head `1ca9f66c9`）→ 不存在过期抽取。
- 结论：**当前无已扫词条失效；待重扫队列空**。

## 1 新基准钉

| 项 | 2026-12-09 重钉 | 2026-12-27 重钉 |
| ---- | ---- | ---- |
| HEAD | `2d8414dbb` | `dab4d0fb` |
| `terms.tbx` SHA-256 | `9c61a567…` | `07f39ab64a31b67b3719e7d91d64f93f03eeeac5db2ca2c42e08699903b0d215`（10,030 条） |
| `persons.tbx` SHA-256 | `fa882171…` | `fa8821714e7d4b2e833f725c1c106de0b935e5127908182a49f31e3990fd70c1`（4,935 条，未变） |
| `term-pool.json` SHA-256 | `0fa2aac0…` | `bbed9841ec62bfc185ff409a29acb06f85ffb7d45163e355d0408d8ee332febc`（57,099 条） |
| `en/` 树对象 | `82dcbcaa…` | `fb662fefc67d834ca15238d4c78fb43d27d9aa8a` |
| `html/` 树对象 | `58cff6a1…` | `d79aff0f402cfc7bfda1e20846695ff8617321ca` |
| 词条数 | 1,875 | **1,877** |
| rustc | 1.100.1 | 1.101.0（host `x86_64-pc-windows-gnullvm`；ADR-0134） |

漂移解释：

- 词条数／`en/`／`html/`：上游 12-13 新增 `pseudo-scotus`（html＋en 入库）、12-21 新增 `ibn-arabi-school`；其余 `en/` 树漂移来自 12-13～12-23 的转换器全量重生成（A2.3 逐差归一、A2.3c HTML 纯度、A2.3e 数学定界符补遗），`html/` 无手改。
- `terms.tbx`：I-c 波写入 791 条（12-10～12-22）＋各并行组写入，9,245 级 → 10,030 条。
- `persons.tbx`：未变（4,935）。
- `term-pool.json`：E5 写池（57,099 条，layer／triage 落盘，`bbed9841…`）。
- 上述非上游漂移不改变 I 组抽取口径；按 §11.2 一并记录。

## 2 A0 条件复核（沿用）

- A0 七条（A1 全、A2.7、A5.2–A5.4、A5.7、命令面、基准钉、写队列空、用户批准）均无变化；2026-12-05 签注“批准写库”继续有效；ADR-0136 常设授权有效。
- 写前再核 `terms.tbx`／`persons.tbx`／池 SHA 与本文件一致；不一致即停并重钉（§8 停止条件）。

## 3 27 波台账更新

- 新增行（格式同 12-09 先例：`status=待执行`、`candidates=new_registered=missing_concept=from_supplement=0`、`evidence` 空；`source_words` 取现 `en/` 主文空白分隔 token 数）：
  - `results/az/p.tsv`：`pseudo-scotus`（`伪司各脱 Pseudo-Scotus (Boaz Faraday Schuman)`，12,918）——插在 `pseudo-science` 与 `pythagoras` 之间（紧随 `pseudo-science` 行后）；p 节 164→**165** 行。
  - `results/az/i.tsv`：`ibn-arabi-school`（`伊本·阿拉比学派 The School of Ibn ʿArabi (Fitzroy Morrissey、Ismail Lala)`，22,614）——紧随 `ibn-arabi` 行后；i 节 76→**77** 行。
- 其余 25 节件数不变；合计 1,875→**1,877**；`i-az-sweep.md` §4 表与 §9 行数已同步。
- `pseudo-scotus` 字母归属 p（slug 首字母）；`ibn-arabi-school` 字母归属 i。

## 4 开工判据

- 继续按 §5 每波六步；波完成判据按 §10.1；上游变动后的重扫按 §11（ADR-0137，2026-12-27 新立）。
- 待重扫队列：空；待补扫新行：2（p 波第 2 顺序、i 波第 10 顺序，随各自波次执行）。
