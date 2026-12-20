# 073-F1 Q 层台账报告（2026-12-05）

> **历史快照（2026-12-05／06）**：以下 §1–§5 保留当时结项记录，不改写历史正文；2026-12-19 复核整改、现行状态与待主代理数据动作见文末“2026-12-19 复核整改”节及 `f-group-audit-2026-12-19.md`。

## 1 目标与口径

任务：从 `cite_audit` 的 314 条非英文片段导入，逐条补 `origin_lang`／可得性／承载形态；正本落 `baseline/citations/`，自动生成 `specs/060` q1-cite 只读镜像（DC-2=C）；与 `check_quotes`／`cite_audit` 同 hash 可对账。

**314 条的可复现口径**（本轮查清）：复刻 `specs/060-six-axis-quality-gates/bin/nonlatin_scan.py` 在 **2026-11-25 07:17 之前**的 `lang_of`——每个提示词按词表去重计 1 次。现行脚本改为按出现次数累计（8f9201a82 起），同一全库会跑出 2,284 条（大量英文句被重复命中的 `in`／`est` 判成拉丁语）；两口径不可混读。旧口径在本轮重跑复现 **314 条，语种构成与 2026-11-25 结果逐项一致**：

| 拉丁 | 德 | 希腊 | 法 | 汉 | 意 | 西 | 合计 |
| ----: | ----: | ----: | ----: | ----: | ----: | ----: | ----: |
| 161 | 79 | 34 | 20 | 17 | 2 | 1 | 314 |

主件 290、点号件 24；扫描 2,417 件（主 1,872＋点号 545）。

## 2 逐条定性（B0，完成）

314 是**扫描基线**，不等于 Q 层有效数。逐条过目后按 `disposition` 分流：

| disposition | 条数 | 判据 | 处置 |
| ---- | ----: | ---- | ---- |
| `q` | 73 | 整条引文为外文 | 入 Q 层 |
| `q_qt` | 2 | 短套语（`wie die Sachen sich zueinander verhalten` 等） | 入 Q 层，交 F2 Q-T 候选 |
| `book` | 45 | 书名／文章标题（术语级 C-4c） | `waived`，不入 Q |
| `mixed` | 113 | 英文引文夹外语术语（q1 §9） | `waived`，不入 Q |
| `english` | 81 | 纯英文或英译，旧口径误判 | `waived`，不入 Q |

- Q 层 75 条：`present`（引文即原文，上游已给原文）75；`carrier=—`（本库尚无中文译文承载）；`register_system` 按 q1 §7 映射。
- 希腊 34 条与汉 17 条**没有一条整条外文**：前者是英文句夹逻辑变量（φ／ψ／α）或术语（`Ἑν καὶ Πάν`），后者是英译夹汉字括注（`Liujing zaidao 六經載道`）。按 q1 §1 C 类／§9 分流，不计 Q。
- `verdict`：pass 75（B1 补齐；其中 sep-inline 41、sep-paraphrase 9、published 2、editorial 23 待核实）、fail 0、waived 239。
- 2026-12-06 全量复核修正（loc 空、english 假阳性、form、ikhwan 漏判）见 `f-group-review.md`。

## 3 交付物

| 产物 | 路径 | 状态 |
| ---- | ---- | ---- |
| 正本 | `baseline/citations/citations.json`（314 条；SHA-256 前 16 `4f5b6370cb51b8ce`） | 完成 |
| schema | `baseline/citations/schema.json`（q1 十五字段＋台账管理字段） | 完成 |
| 说明 | `baseline/citations/README.md`（口径／disposition／批次） | 完成 |
| 060 镜像 | `specs/060-six-axis-quality-gates/results/q1-cite-ledger.md`（自动生成，含正本 SHA） | 完成，`check` 空 diff |
| 判定表 | `specs/073-residual-consolidation/results/f1-disposition.tsv`（314 行） | 完成 |
| 生成器 | `specs/073-residual-consolidation/bin/citations_ledger.py`（scan／build／mirror／check） | 完成，幂等 |

`citations_ledger.py check`：314 条字段齐全、id 唯一、hash 复算一致、镜像 SHA 一致，退出 0。

## 4 对账与未做

- **同 hash 口径**：`hash`＝引文原文（strip 后）SHA-256 前 16 位；F3 的交叠门用同一口径。`check_quotes` 是直角引号体例检查，不产引文 hash；本台账的“可对账”落在 F3 门的同片段比对。
- **B1 已补（2026-12-06）**：Q 层 74 条 english 全部补齐并 pass——上游逐字英译 41（sep-inline）、作者英文阐释 9（sep-paraphrase）、通行英译 2（KJV, John 21:22）、本库转译 23（editorial，全部标 `to_verify`，未冒充上游）。B2 本批无对象。
- **B3 待做**：23 条 editorial 逐条核实（通行译本或原文版本）；`verifiable` 未给原文者挂账；镜像空 diff（现绿）。
- **不改**：`en/`／`html/`／`zh/` 正文未动；不建第二套真相（060 镜像只读）；不把 314 条硬塞成 Q 层（如实分流 240 条 `waived`）。
- **E3 关系**：E3（池 L4 分流）不是 F1 的实质前置——F1 的 314 条来自 `en/` 引文扫描，池侧对账待 E3 回传后补；任务书原依赖行按此解耦执行。

## 5 证据

- `specs/073-residual-consolidation/results/f1-disposition.tsv`
- `baseline/citations/{citations.json,schema.json,README.md}`
- `specs/060-six-axis-quality-gates/results/q1-cite-ledger.md`
- `python -I specs/073-residual-consolidation/bin/citations_ledger.py check` → `OK：正本 314 条，镜像与 SHA 一致`

## 6 2026-12-19 复核整改

本节记录 2026-12-19 已批准的 F 组复核整改与尚未由主代理落盘的数据事项；不改写 §1–§5 历史结论。

- **状态拆分**：F1 的台账主体（314 条生成、字段／hash／镜像校验、B0 定性、B1 补齐）已完成；但 **B3 仍未完成**（23 条 `editorial` 均标 `to_verify`，待逐条核实通行译本或原文版本；“verifiable 未给原文＝0”与不可用说明仍待收口）。因此 F1 不能整体宣称闭合，需拆记“主体完成／B3 未完成／数据对账待主代理”。
- **扫描与现行统计（2026-12-19 只读复核）**：`sep audit citations scan` 为 2,422 件／316 行（拉丁 162、德 79、希腊 34、法 21、汉 17、意 2、西 1；主件行 292、点号件行 24）；正本仍为 314 条（拉丁 160、德 79、希腊 34、法 21、汉 17、意 2、西 1；主件 290、点号件 24）。差异 2 条候选为 `art-ethical-value`（应判 `english`）与 `japanese-confucian`（应判 `book`），扫描层语种启发式不改，待 B0 人工定稿。
- **判定表漂移**：`f1-disposition.tsv` 第 155 行 `c-ikhwan-al-safa-002` 仍记 `english／latin／旧口径误判`，与正本中的 `q／french`（`origin_lang=fr`，人工改判）不一致；TSV 不在本轮可改清单，待主代理修正第 155 行后与正本对账。
- **anchor 刷新**：复核发现当前扫描相对正本有 **283／314 条** anchor（及配套 loc）需按现行源行号刷新（如 `c-hermann-lotze-002`、`c-henry-ghent-005` 等偏移）。anchor／loc 属自动字段，重建时刷新并计入 `refreshed`，不视为人工字段漂移；待主代理统一 `build` 落盘。
- **3 条英文摘录异常（待主代理数据面修正）**：`c-hermann-lotze-002` 的 `english_source` 由 `sep-paraphrase` 改 `editorial` 并在 note 标 `to_verify`（不冒充上游逐字英译）；`c-brentano-005`、`c-henry-ghent-005` 的 note 按摘录异常修正。三条均不改 `en/`／`zh/`／`html/` 正文，只改 `baseline/citations/citations.json` 数据。
- **build 安全（fail-closed）**：Rust `sep audit citations build` 默认拒绝扫描中出现但正本不存在的新 ID：非零报错、列出新增 id、不写盘；只有新增 `--admit` 才把新条目以 `disposition=pending`、`q_layer=false`、`verdict=fail` 写入（初始条目已补 schema 全部 20 必填字段，并写齐 `note`／`batch`／`suspect`／`source_file`／`len`／`words`）。已有条目刷新自动字段（`loc`／`anchor`／`hash`／`quote`／`len`／`words`／`form`）及结构定位字段；`quote_lang`／`origin_lang` 已有非空值保留（仅新条目或空值补填）；人工字段被保留不计漂移，hash 变化计入 `drifted`，实际自动更新计入 `refreshed`。
- **schema 与校验**：`schema.json` 的 `disposition` 补 `pending`；`validate_ledger` 按 schema 20 个必填字段、类型／枚举、id 唯一、hash 复算、count、`q_layer` 与 `disposition` 一致性校验；`pending` 必使 `check` 返回问题（非 ok），避免未裁定候选假绿。生成器／校验单测已补（未在本轮运行，待主代理 `cargo test` 验证）。
- **待主代理数据步骤**：按 `f-group-audit-2026-12-19.md` §3 执行：先验证默认 `build` 拒绝并列出 2 个新 ID；用 `--admit` 写入 pending 与 283 条 anchor 刷新；完成 2 条候选 B0 定性、第 155 行 TSV、3 条摘录异常与 B3 23 条 editorial 核验；运行 `sep audit citations mirror` 与 `sep audit citations check`（pending 未清前 check 预期报问题，不得假绿）。

## 7 2026-12-20 F1 B3 收口

- **逐条核**：24 条原 `editorial`（23 条 B1＋2026-12-19 新增 `c-hermann-lotze-002`）全部核对原文（`original_status=present`，引文见 SEP 英文原文）并复核本库英译；原待核项清零；22 条仍为 `editorial`（无通行英译）按 q1-cite C-4 保留 `to_verify` 标记，`reviewer` 保留 `b0-machine`，逐条在 `note` 记账。
- **改采通行英译 2 条**（`english_source: editorial → published`）：
  - `c-grice-001`（Goethe）：`Know’st thou the land where the lemon-trees bloom?`（Thomas Carlyle 1824 英译，Wikisource《Mignon》）；
  - `c-personalism-001`（Boethius）：`the individual substance of a rational nature.`（H. F. Stewart & E. K. Rand, Loeb 1918, Contra Eutychen III）。
- **译文修订 2 条**（仍 `editorial`）：`c-francis-marchia.primum-001` 改为 `there is such power in the ideas that no one can be wise without them.`；`c-richard-sophister-001` 改为 `being of relation / being which is the operation of a being`。
- **现行分布**：Q 层 75 条（pass 75／fail 0）＝sep-inline 41、sep-paraphrase 8、published 4、editorial 22；`verifiable` 未给原文＝0、`unavailable`＝0；`sep audit citations mirror` 重建（`ledger_sha=7084a5ce2efa32f5`，316 条）、`sep audit citations check` 绿（`OK：正本 316 条，镜像与 SHA 一致`）。
- **2026-12-20 全量复核补正**：按 q1-cite C-4，`editorial` 必标 `to_verify`；22 条 editorial 已恢复该标记（`note` 记“B3 已核… editorial，to_verify”），原待核项仍为 0；镜像 SHA 随之更新为 `7084a5ce2efa32f5`。
- **计数**：F1 完成（B1–B3 闭环）；F 组 3／3，合计 69／119、剩余 50（A4.3 1＋E 5＋G2 1＋H1 1＋I 34＋Z 8）。
