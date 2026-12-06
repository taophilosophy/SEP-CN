# 073-F1 Q 层台账报告（2026-12-05）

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
