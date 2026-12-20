# Q 层引文台账（073-F1）

- 正本：`citations.json`（本目录，唯一事实源）。
- 镜像：`specs/060-six-axis-quality-gates/results/q1-cite-ledger.md`，由生成器自动产出，**只读，勿手改**。
- 生成器：Rust `sep audit citations`（073-A3.6 自 `specs/073-residual-consolidation/bin/citations_ledger.py` 迁移）
  - `sep audit citations scan` 只读扫描并打印摘要；
  - `sep audit citations build` 生成／更新正本：默认 fail-closed，扫描发现正本不存在的新 ID 即非零报错、列出 ID 且不写盘；加 `--admit` 才允许把新条目以 `disposition=pending`、`q_layer=false`、`verdict=fail` 写入。已有条目只刷新自动字段（`loc`／`anchor`／`hash`／`quote`／`len`／`words`／`form`），不覆盖人工字段；`quote_lang`／`origin_lang` 已有非空值保留（仅新条目或空值自动补填）。保留人工值不计漂移；hash 变化计入 `drifted`，实际自动刷新计入 `refreshed`；`slug`／`scope`／`source_file` 随扫描定位刷新；
  - `sep audit citations mirror` 从正本生成 060 镜像；
  - `sep audit citations check` 校验 schema 的 20 个必填字段、类型／枚举、id 唯一、hash 复算、count、`q_layer` 与 `disposition` 一致性及镜像 SHA；`disposition=pending` 作为未裁定问题报非绿（不得假绿）。判官只读幂等。

## 口径

- 对象：`en/` 全库中“成句引文（≥40 字符且 ≥6 词）且判为非英文”的片段。历史 314 条基线的扫描快照为 2,417 件（主件 1,872＋点号件 545）；2026-12-19 当前全库 `scan` 实测为 **2,422 件／316 行**（行口径：主件 292、点号件 24）。
- **314 条基线的可复现口径**：复刻历史冻结脚本 `specs/060-six-axis-quality-gates/bin/nonlatin_scan.py`（073-A3.6 冻结；结果快照 `results/nonlatin-scan.json`）在 **2026-11-25 07:17 之前**的 `lang_of`（每个提示词去重计 1 次）。现行脚本改为按出现次数累计，同一全库会跑出 2,284 条，两者不可混读；差异见 `specs/073-residual-consolidation/results/f1-report.md`。
- 当前正本 **316 条**（314 历史基线＋2026-12-19 B0 定性的 2 条新候选）：拉丁 161、德 79、希腊 34、法 22、汉 17、意 2、西 1；主件 292、点号件 24。
- 当前 `scan` 为 **316 行**，与正本一一对应；2026-12-19 新增 2 条已人工定性并并入：`art-ethical-value` → `english`/`waived`、`japanese-confucian` → `book`/`waived`。扫描层语种启发式本轮不改。
- 314 是历史扫描基线，不是 Q 层有效条数。启发式会把英文句夹外语术语、书名、纯英文句判进来，故每条有 `disposition`：

| disposition | 含义 | 处置 |
| ---- | ---- | ---- |
| `q` | 整条引文为外文，入 Q 层 | `q_layer=true`；补 `origin_lang`／`original_status`／`english` |
| `q_qt` | 短套语，交 F2 Q-T 候选 | `q_layer=true`；F2 按 ≤12 词／≥2 件同形审定 |
| `book` | 书名／文章标题，术语级 C-4c | `verdict=waived`，不入 Q |
| `mixed` | 英文引文夹外语术语（q1 §9 随英文条登记） | `verdict=waived`，不入 Q |
| `english` | 纯英文或英译，旧口径误判 | `verdict=waived`，不入 Q |
| `pending` | 新扫描候选尚未裁定（`build --admit` 初始状态） | `q_layer=false`、`verdict=fail`；`check` 报 pending 问题，不得放行 |

实测（2026-12-20 B3 后）：`q` 73＋`q_qt` 2＝Q 层 75；`book` 46、`mixed` 113、`english` 82，`pending` 0（当前正本 316 条）。Q 层 75 条 English 全部 pass：sep-inline 41、sep-paraphrase 8、published 4、editorial 22。B3 已收口：24 条原 `editorial` 逐条核（22 保留本库转译，2 条采用通行英译并改 `published`：`c-grice-001` Thomas Carlyle 1824、`c-personalism-001` Boethius Stewart & Rand Loeb 1918；另修订 `c-francis-marchia.primum-001`、`c-richard-sophister-001` 译文）；22 条 `editorial` 按 q1-cite C-4 保留 `to_verify` 标记（B3 已核、无待核项）；`verifiable` 未给原文者＝0，`unavailable`＝0。

## 字段

按 schema.json 的 20 个必填字段：q1-cite §4 的 15 字段 `id`／`loc`／`form`／`carrier`／`quote_lang`／`origin_lang`／`original`／`original_status`／`english`／`english_source`／`register_system`／`anchor`／`hash`／`verdict`／`reviewer`，加台账管理必填 `disposition`／`q_layer`／`quote`／`slug`／`scope`。附加管理字段 `note`／`batch`／`suspect`／`source_file`／`len`／`words`（新条目由生成器一并写齐）。

- `id`＝`c-<slug>-<三位序号>`；`hash`＝引文原文 SHA-256 前 16 位；`anchor`＝`en/<letter>/<slug>.md#L<行号>`。
- `anchor`／`loc` 属自动定位字段：2026-12-19 复核发现相对正本 314 条中 283 条 anchor 行号需刷新（如行号偏移）；已重跑 `build --admit` 刷新并计入 `refreshed`，不视为人工字段漂移。人工字段（`quote_lang`／`origin_lang`／`original_status`／`english`／`english_source`／`verdict`／`reviewer`／`note`／`disposition`／`q_layer` 等）一律保留。
- `original` 在 Q 层即引文本身（`original_status=present`，上游已给原文）；`original_status` 取 `na`／`present`／`verifiable`／`unavailable`。
- `english`：Q 层非英文直引须补英文；`english_source` 取 `self`／`sep-inline`／`sep-paraphrase`／`published`／`editorial`／`—`。B0 未补者 `verdict=fail`，按 B1–B3 批次逐条查证，不得伪造。
- `reviewer`：`b0-machine` 表示机器初判；人工改判时写 `zcode-b0` 并保留 `note`。
- `disposition=pending` 的新条目由人工 B0 逐条定性；`check` 对 pending 报问题，未裁定不得宣称通过。

## 批次

| 批 | 对象 | 状态 |
| ---- | ---- | ---- |
| B0 | 314＋2 条逐条定性（disposition／origin_lang／original_status／carrier） | 完成 2026-12-05；2026-12-19 新增 2 条已判 english／book 并 waived |
| B1 | 希腊、拉丁、德、法 Q 层：补英文或原文（`sep-inline`／`sep-paraphrase`／`published`；末位 `editorial` 标 `to_verify`） | 完成 2026-12-06：75／75 pass（原分布 sep-inline 41、sep-paraphrase 9、published 2、editorial 23；B3 后现行分布见上） |
| B2 | 阿拉伯、梵、巴利、藏、汉、日：转写与原文 | 本批 Q 层无此类整句 |
| B3 | 收口：`verifiable` 未给原文＝0、`unavailable` 有说明、镜像空 diff | 完成 2026-12-20：24 条原 editorial 逐条核（22 保留本库转译并保留 `to_verify` 标记、2 改 published；修订 2 条译文）；`verifiable`／`unavailable` 0；镜像重建 SHA `7084a5ce2efa32f5`，`sep audit citations check` 绿 |

判定明细见 `specs/073-residual-consolidation/results/f1-disposition.tsv`（2026-12-19 已修正第 155 行 `c-ikhwan-al-safa-002` 为 `q/french`，与正本一致）。
