# Q 层引文台账（073-F1）

- 正本：`citations.json`（本目录，唯一事实源）。
- 镜像：`specs/060-six-axis-quality-gates/results/q1-cite-ledger.md`，由生成器自动产出，**只读，勿手改**。
- 生成器：Rust `sep audit citations`（073-A3.6 自 `specs/073-residual-consolidation/bin/citations_ledger.py` 迁移）
  - `sep audit citations scan` 只读扫描并打印摘要；
  - `sep audit citations build` 生成／更新正本（已有条目只刷新自动字段，不覆盖人工字段）；
  - `sep audit citations mirror` 从正本生成 060 镜像；
  - `sep audit citations check` 校验字段、hash 与镜像 SHA 一致性（幂等只读判官）。

## 口径

- 对象：`en/` 全库（主件 1,872＋点号件 545＝2,417 件）中“成句引文（≥40 字符且 ≥6 词）且判为非英文”的片段。
- **314 条基线的可复现口径**：复刻历史冻结脚本 `specs/060-six-axis-quality-gates/bin/nonlatin_scan.py`（073-A3.6 冻结；结果快照 `results/nonlatin-scan.json`）在 **2026-11-25 07:17 之前**的 `lang_of`（每个提示词去重计 1 次）。现行脚本改为按出现次数累计，同一全库会跑出 2,284 条，两者不可混读；差异见 `specs/073-residual-consolidation/results/f1-report.md`。
- 语种构成：拉丁 161、德 79、希腊 34、法 20、汉 17、意 2、西 1；主件 290、点号件 24。
- 314 是**扫描基线**，不是 Q 层有效条数。启发式会把英文句夹外语术语、书名、纯英文句判进来，故每条有 `disposition`：

| disposition | 含义 | 处置 |
| ---- | ---- | ---- |
| `q` | 整条引文为外文，入 Q 层 | `q_layer=true`；补 `origin_lang`／`original_status`／`english` |
| `q_qt` | 短套语，交 F2 Q-T 候选 | `q_layer=true`；F2 按 ≤12 词／≥2 件同形审定 |
| `book` | 书名／文章标题，术语级 C-4c | `verdict=waived`，不入 Q |
| `mixed` | 英文引文夹外语术语（q1 §9 随英文条登记） | `verdict=waived`，不入 Q |
| `english` | 纯英文或英译，旧口径误判 | `verdict=waived`，不入 Q |

实测（2026-12-06 复核后）：`q` 73＋`q_qt` 2＝Q 层 75；`book` 45、`mixed` 113、`english` 81。

## 字段

按 q1-cite §4（15 字段）：`id`／`loc`／`form`／`carrier`／`quote_lang`／`origin_lang`／`original`／`original_status`／`english`／`english_source`／`register_system`／`anchor`／`hash`／`verdict`／`reviewer`。台账管理字段：`disposition`／`q_layer`／`note`／`batch`／`suspect`／`slug`／`scope`／`source_file`／`quote`／`len`／`words`。

- `id`＝`c-<slug>-<三位序号>`；`hash`＝引文原文 SHA-256 前 16 位；`anchor`＝`en/<letter>/<slug>.md#L<行号>`。
- `original` 在 Q 层即引文本身（`original_status=present`，上游已给原文）；`original_status` 取 `na`／`present`／`verifiable`／`unavailable`。
- `english`：Q 层非英文直引须补英文；`english_source` 取 `self`／`sep-inline`／`sep-paraphrase`／`published`／`editorial`／`—`。B0 未补者 `verdict=fail`，按 B1–B3 批次逐条查证，不得伪造。
- `reviewer`：`b0-machine` 表示机器初判；人工改判时写 `zcode-b0` 并保留 `note`。

## 批次

| 批 | 对象 | 状态 |
| ---- | ---- | ---- |
| B0 | 314 条逐条定性（disposition／origin_lang／original_status／carrier） | 完成 2026-12-05 |
| B1 | 希腊、拉丁、德、法 Q 层：补英文或原文（`sep-inline`／`sep-paraphrase`／`published`；末位 `editorial` 标 `to_verify`） | 完成 2026-12-06：75／75 pass（sep-inline 41、sep-paraphrase 9、published 2、editorial 23 待核实） |
| B2 | 阿拉伯、梵、巴利、藏、汉、日：转写与原文 | 本批 Q 层无此类整句 |
| B3 | 收口：`verifiable` 未给原文＝0、`unavailable` 有说明、镜像空 diff | 待做：editorial 23 条 `to_verify` 逐条核；`verifiable` 原文未给者挂账 |

判定明细见 `specs/073-residual-consolidation/results/f1-disposition.tsv`。
