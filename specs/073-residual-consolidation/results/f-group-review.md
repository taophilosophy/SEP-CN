# F 组全量复核与补遗（2026-12-06）

复核方法：不采信 2026-12-05 的自报，逐项对事实源复算（`en/` 原文、台账、TBX、门输出）；发现缺陷即修，修后重跑相关门。复核不改变 F1／F2／F3 的任务归属。

## 1 F1 台账复算

| 项 | 复算结果 | 判定 |
| ---- | ---- | ---- |
| 扫描条数 | `scan` 重跑 314；语种 161／79／34／20／17／2／1；主件 290／点号 24 | 与 2026-11-25 基线逐项一致 |
| 字段完整 | 15 字段全在；id 唯一；`hash` 314 条复算全等 | 通过 |
| 镜像 | `citations_ledger.py check`：314 条、镜像 SHA 一致 | 通过 |
| 幂等 | `build` 重跑 314 条、hash 漂移 0、消失 0；已有条目人工字段未被覆盖 | 通过 |
| Q 层 | 75 条（q 73＋q_qt 2）；`original_status=present`；`carrier=—` | 通过 |

**复核发现并修复的三处缺陷**：

1. **loc 空 12 条**：按行兜底时设了 `line` 却没设 `pos`，而 `loc` 的生成条件是 `pos >= 0`。修 `scan()` 的按行分支同时回填偏移；复算后 **空 loc 0**（如 `c-bohr-correspondence-001 L66 §2. The Correspondence Principle Defined`）。
2. **english 假阳性**：`english_in_quote` 把德语引文内括号 `auch wohl mentale` 当英文对译，`c-brentano-005` 被误判 pass。修提取规则（须 ≥2 个英文功能词），并清掉该条假阳性；复算：**pass 1**（`c-feyerabend-002`，引文自带英译）、**fail 74**。生成器同步修复，未来新条目不再复现。
3. **form 全 inline**：未区分引块。加行首 `>` 判定；复算 **inline 296／block 18**。
4. **法语整句漏判**：`c-ikhwan-al-safa-002`（19 词法语长句，旧口径判 latin）落入默认 english。对 81 条 english 全量做外语特征复筛（法语／德语功能词、变音符），仅此 1 条可疑，改归 Q 层（origin_lang=fr、verdict=fail）；复算 **Q 层 75（q 73＋q_qt 2）、english 81**。

## 2 F2 机制复算与补遗

| 项 | 复算结果 | 判定 |
| ---- | ---- | ---- |
| ADR-0118 | 与实现一致（独立文件、profileVersion=2、quotation 标记、必填、不入两 MD） | 通过 |
| quotations.tbx | 1 条（`adaequatio`）；`check --idempotent` 绿；version=2 | 通过 |
| 两表 | `terms`／`persons` profileVersion=1 未变；未动两表写面 | 通过 |
| 候选表 | 入库脚本 `bin/f2_candidates.py` 复算 48 行，SHA `a1e9a5a3f4ae3427` 与已入库一致 | 通过 |
| 审定表 | 1 include、2 defer，与 ADR 一致 | 通过 |

**补遗（已实现）**：

1. **上限 200 硬校验**：`tbx::validate` 对 `Kind::Quotations` 超过 200 条报错；新增单测 `quotations_cap_200`（201 条必红）。
2. **profileVersion 声明校验**：`ParsedTbx` 增 `version`，`parse` 读取头部；`check` 与 `check_after` 比对 `kind.profile_version()`（terms／persons=1，quotations=2），声明不符即红；单测 `profile_version_per_kind`。
3. **候选脚本入库**：原临时脚本迁入 `bin/f2_candidates.py`（ROOT 由文件位置推导，pathlib `relative_to` 钳制输出），候选表可重放。

**不修（设计选择）**：12 词阈值不在 TBX 入口硬拦——“权威工具书独立条目”兜底路径无法机判；阈值由候选表（全部 ≤12 词）与审定记录承载，ADR-0118 已写明判据。

## 3 F3 门复算

| 项 | 复算结果 | 判定 |
| ---- | ---- | ---- |
| 绿门 | `hits=0 exit=0` | 通过 |
| 红演练 | 临时树 quotations key 改为 Q 整句：`hits=1 exit=1` | 通过 |
| 去重 | 同一条目 key／source 双命中只计 1 处 | 通过 |
| hash | 命中输出带 `hash`（归一化文本 SHA-256 前 16），与 F1 口径一致 | 通过 |
| Python／Rust 同判 | 绿 0／红 1，两边一致 | 通过 |
| 门集合 | `sep check --list-gates` 27 与 `check_all.py` GATES 26＋UNIT_TESTS 1 集合相等 | 通过 |
| 只读 | 门运行不改文件（幂等只读判官） | 通过 |

## 4 遗留与边界

- **B1 已完成（2026-12-06）**：Q 层 74 条 english 全部补齐，`pass 75／fail 0`；来源 sep-inline 41、sep-paraphrase 9、published 2（KJV）、editorial 23（全部 `to_verify`，未冒充上游）。
- **B3 待做**：23 条 editorial 逐条核实通行译本或原文版本；`verifiable` 未给原文者挂账。
- **既有 T 层命题式术语不迁移**（`cogito ergo sum`、`esse est percipi` 等），ADR-0118 决策 6。
- **Q-T 留候 2 条**（`persona est...`、`credo quia absurdum`）待第二件同形或用户特批。
- **form／loc 刷新属自动字段**：将来 `en/` 更新后重跑 `build` 会刷新；人工字段（origin_lang／english／verdict 等）保留。

## 5 复核后门禁

- `citations_ledger.py check`：绿（314 条、镜像一致）。
- `sep termbase check --kind quotations --idempotent`：绿。
- `sep check citation-overlap`：绿（0 命中）；红演练 1 命中退出 1。
- `cargo test --locked`：375 passed（含新增 2 单测）；`clippy -D warnings -D unsafe_code`：绿。
- `sep check --list-gates` 27 门与 Python 集合一致。

## 6 证据

- `specs/073-residual-consolidation/results/{f1-report.md,f2-report.md,f3-report.md,f1-disposition.tsv,f2-candidates.tsv,f2-verdicts.tsv}`
- `specs/073-residual-consolidation/bin/{citations_ledger.py,f2_candidates.py}`
- `baseline/citations/{citations.json,schema.json,README.md}`、`baseline/termbase/quotations.tbx`、`rules/adr/0118-*.md`
- 本报告复算命令与输出见 §1–§3

## 7 2026-12-19 复核整改注记

本节只追加 2026-12-19 F 组复核整改记录，不改写 §1–§6 的 2026-12-06 历史正文；完整清单见 `f-group-audit-2026-12-19.md`。

- **F1 代码安全**：Rust `sep audit citations build` 改为默认 fail-closed（发现正本不存在的新 ID 即非零报错、列 ID、不写盘；新增 `--admit` 才以 `disposition=pending`／`q_layer=false`／`verdict=fail` 入账）；初始条目补齐 schema 全部 20 必填字段及 `note`／`batch`／`suspect`／`source_file`／`len`／`words`；`validate_ledger` 扩至 20 必填字段、类型／枚举、`q_layer` 与 `disposition` 一致性，pending 必报问题使 `check` 非绿。
- **F1 人工字段保护**：`quote_lang`／`origin_lang` 已有非空值保留（仅新条目或空值自动填），`c-ikhwan-al-safa-002` 的手工 `french／fr` 不再被扫描回写；自动字段 `loc`／`anchor`／`hash`／`quote`／`len`／`words`／`form` 可刷新，保留人工值不计 `drifted`，实际自动更新记录于 `refreshed`。
- **F1 数据待主代理**：当前正本 314 条／扫描 2,422 件 316 行（新增 2 候选待 B0：`art-ethical-value` 应 `english`、`japanese-confucian` 应 `book`）；283／314 条 anchor 需刷新；`f1-disposition.tsv` 第 155 行与正本不一致待修正；3 条英文摘录异常（`c-hermann-lotze-002` 改 `editorial`／`to_verify`，`c-brentano-005`／`c-henry-ghent-005` note）待数据修正；B3 23 条 editorial 仍待核，F1 状态拆为“主体完成／B3 未完成”。
- **F2 勘误**：候选来源实际 36 条 `q_layer`＋12 条 `pool:italic`＝48；入册 key 4 词、候选整句 6 词；TBX `order=1` 与 TSV `order=0` 不一致留注；入册 1 条（非 2），ADR-0118 已追加勘误注记，原决定不改。
- **F3 hash 口径**：命中 `hash` 改取 F1/Q 台账原文 canonical hash，新增 `norm_hash` 保留归一化 hash；当前 `tbx_entries=14966`、`q_layer=75`、`hits=0` 成立；历史 Python 路径已删。
- **验证边界**：本轮未运行 `cargo build/test`、未改 `citations.json`／镜像／`en`／`zh`／`html`；代码仅静态复核，待主代理统一构建、`cargo test`／`clippy`／`deny`、重生成台账与镜像后验收。
