# 073-D 组全量复核

- 日期：2026-12-06
- 范围：D1–D7 的交付物、写库结果、判例表、文档与提交归属
- 方法：不复用 D 组自报结论，直接从登记册、TBX、rules、git 与门禁独立复算；计数一律现算
- 结论：**D1–D7 交付成立**；复核发现 3 处需修的可复现性/分类缺陷（已修），2 处口径需补记（已补），若干数据质量留项（未改）

> **第二轮复核（同日，见 `d-group-review-2.md`）**：本文件 §1／§3 的 14,220／511／52 为首轮口径；第二轮发现 `termbase relations` 及 D 组解析器把登记册代码围栏内 43 行格式示例计入，已修，真实值为 14,177／510／50（D1 50、D3 组 22 成员 12,205）。首轮 F2／F3／F4 修复经复验成立。以第二轮为准。

## 1 独立复算总表

| 项 | 复核方法 | 结果 |
| ---- | ---- | ---- |
| D4 旧口径 | 用旧过滤器重解析 `zh/` 两登记册 | Python 旧口径 14,248 行／28 组（含「原文」27 表头行）；Rust 旧口径 14,221 行／27 组 |
| D4 新口径 | 独立解析 + Rust `relations --all` | 当前 14,220 行／① 25／② 511／③ 52；两实现一致；`term`（词项）行在册；27 个 `键` 表头全部排除 |
| D1 | 独立重提取 52 行，与 `pool-d1.tsv` 按行号＋键比对 | 52/52 精确匹配；V12／P20／N20；三证、结论、动作无空项 |
| D2 | 解析两登记册与 persons.tbx | 全角括注键 0；半角 326；4 个新键限定语 2／6／2／3 字；旧键均已消失；formerId 4/4 可追 |
| D3 | 冻结 27 组 vs `d3-cases.md`；逐目标键查 source_ref | 27/27 编号／撞形／出口一致；22 条新句全部落库（处置 17、豁免 3、残余并键 2）；2 组 merge 的 formerId 与 audit 均在；当前 ① 25 组全部有判例 |
| D5 | 重跑检测 + 码表闭合 | 251 形、251 码，无未编码／无冗余码；12 个既有组与 D3 对应；抽审 C/H 判定与键详情一致 |
| D6 | 独立重提取 336 行 + 抽审 | 336/336 有结论；不补 336／补 0；分类 书目 156／人名 135／英语 38／非英语查无 6／非英语原形 1 |
| D7 | `d7_check.py` + 手工抽样 | 判例表 27 行双向一致；当前 25 组全有判例；四清单 0 未判 |
| 概念行 | 读 `baseline/term-concepts.md` 与受控域表 | 2 行；定义 34／32 字；学科域均在 36 键受控表内；无主形同义反复 |

## 2 复核发现与处置

### F1（高，归属）D4 提交混入他会话文件

`ee6e08794` 实际包含 6 个文件，其中 `tools/check_tbx_quality.py`、`tools/term_tbx.py`、`tools/tests/test_tbx_quality.py`、`tools/tests/test_term_tbx.py` 非 D 组改动，系共享 index 竞态被一并提交。内容本身是 B1/A2 线的合法文件，已在远端；按“不改写历史”不追溯，只登记归属瑕疵。**不影响 D4 结果**。

### F2（高，已修）D1 判定按行号索引，登记册增删后漂移

复核发现 21 条记录的行号比 `pool-d1.tsv` 少 1：登记册在 D1 生成后又被并发增删，`d1_judge.py` 以行号为字典键，直接重跑会错配判定（或报缺）。**修复**：J 表改为以**键**为稳定索引，`d1_judge.py` 按 `键` 查表；重跑后 52/52 行号与键均与当前登记册精确匹配。报告与 TSV 行号已刷新。

### F3（中，已修）D3 冻结快照会被取数脚本覆盖

`d_group_data.py` 原写 `d3-groups.tsv`；D3 并键后该脚本重跑会产出 25 组，覆盖 `d3_judge.py` 依赖的 27 组冻结快照，导致判例表不可复现。**修复**：取数脚本改写 `d3-groups-current.tsv`（当前 25 组），`d3-groups.tsv` 固定为 27 组冻结输入；`d3_judge.py` 与 `w3-summary` 已注明。

### F4（低，已修）D6 两类误标，结论不变

`ens simpliciter / ens quodammodo` 是拉丁经院术语、`Commentary (long/middle) & Epitome` 是著作题，原被归入“英语术语”。**修复**：增设“非英语原形”类并把 Commentary 纳入书目规则；计数由 155／40 调整为 156／38，另 1 条非英语原形。全部仍为“不补”。

### F5（中，口径已补）D3 并键与豁免的分界

Sittlichkeit 判残余并键，而 Erlebnis／Geschichtlichkeit／Vergeschichtlichung 判豁免，表面不一致。复核确认分界成立：**两行译法冲突**（同一概念出现两个中文主形）→ 并键；**译法一致**的德／英双键 → 按 2026-11-21 惯例豁免。已在 `d3-report.md` §2 补记，无数据改动。

### F6（中，数据质量，未改）`radical evil` 原文列含注记而非对译

该行原文为 `radix / Hang zum Bösen`：`radix` 是“根”的词源注记，`Hang zum Bösen` 是“向恶的倾向”，均非 radical evil（德文 radikales Böse）的直接对译。D1 判并键（同段并见、非第二义）成立，但原文列本身应另案订正；`propensity to evil` 是否单列亦待定。建议另立小卡，不在 D1 三选一内强改。

### F7（低，留项）模板 42 行字面行

`baseline/termbase/persons.tpl.md` 末尾 42 行字面数据行不在 `persons.tbx` 的复核仍成立；本次未动，交 Z7／另立小卡。

### F8（低，归属）执行日志段落被他会话提交收编

D 组执行日志段落在 `b798a07c8`（E1 第五批）中被一并提交，非 D 组提交；内容正确，仅归属记录问题。

## 3 复核后门禁
- `termbase check --kind terms/persons --idempotent`：ok。
- `termbase render --kind terms/persons --check`：up_to_date。
- `termbase check-md --kind terms/persons`：ok。
- `check term-concepts --strict`：ok（missing 0）。
- `check doc-size`：ok（rules/03 28,710 字节；判例表正文在 `results/d3-cases.md`）。
- `termbase relations --all`：14,220／25／511／52；Python 同值。
- Rust `termbase::relations` 单测 7 passed（含 `term_key_is_not_a_header`）。
- `sep check --all`：25/27，红项 `catalog-net` 与 `unittest`（快照见 `results/d-review-gates.json`）。`catalog-net` 单独以 `--gate` 复跑 G1–G5 全绿，判为并行全跑瞬红；`unittest` 红在 13 个 Rust↔Python parity 用例（academic／catalog／fetch／fidelity／logic／measure／pairs／punct／register／summary 等），归因并行会话对 `sep-core/src/checks` 与 tools 的改动，非 D 组文件；`test_terms_parity` 本轮已转绿。
- clippy 红项在 `write.rs`／`mod.rs`／`lib.rs` 的他会话未提交代码；`relations.rs` 在 7 项单测中全绿、无新增 lint。

## 4 留项

1. `radical evil` 原文列订正与 `propensity to evil` 单列研判（F6）。
2. `persons.tpl.md` 42 行迁 TBX（F7）。
3. John Collins 疑同人重复登记；`stare decisis` 首现锚点可疑；5 组旧依据句措辞泛化（D5／D7 已记）。
4. 3 个改定候选（专家知识、严谨性、《宗义摩尼鬘》）待回源与凭证。
5. `sep-core/src/checks` 的 parity 红项由对应会话收口；D 组不越界修改。

## 5 复核产生的修复清单

| 文件 | 修复 |
| ---- | ---- |
| `bin/d1_judge.py` | 判定表按键索引；注释更新 |
| `bin/d_group_data.py` | 当前撞形写 `d3-groups-current.tsv`，不再覆盖冻结快照 |
| `bin/d3_judge.py` | 注明读 27 组冻结快照 |
| `bin/d6_judge.py` | 增“非英语原形”类；Commentary 归书目 |
| `results/d1-rows.tsv`、`pool-d1.tsv` | 按当前登记册重生成（行号刷新，键不变） |
| `results/d3-collisions.tsv`、`d3-cases.md` | 由冻结快照重生成，内容不变 |
| `results/d6-alias.tsv`、`d6-judgments.tsv`、`d6-report.md` | 分类修正后重生成／更新 |
| `results/d3-report.md`、`w3-summary.md` | 补并键／豁免分界与冻结快照说明 |

## 6 复跑

```bash
python specs/073-residual-consolidation/bin/d_group_data.py
python specs/073-residual-consolidation/bin/d1_judge.py
python specs/073-residual-consolidation/bin/d3_judge.py
python specs/073-residual-consolidation/bin/d3_rules_table.py
python specs/073-residual-consolidation/bin/d5_variants.py
python specs/073-residual-consolidation/bin/d6_judge.py
python specs/073-residual-consolidation/bin/d7_check.py
```
