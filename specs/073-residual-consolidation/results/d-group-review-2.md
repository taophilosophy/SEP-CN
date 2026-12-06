# 073-D 组第二轮全量复核（2026-12-06）

- 日期：2026-12-06（同日第二轮；首轮见 `d-group-review.md`）
- 范围：D1–D7 的交付物、写库结果、判例表、文档、提交归属与门禁；D1–D7 验收逐条复算
- 方法：不复用 D 组自报结论与首轮复核结论，直接从 `zh/` 两登记册、`terms.tbx`／`persons.tbx`、`audit.jsonl`、`rules/03`、D 组 TSV／MD 与 git 独立复算；D3 冻结 27 组从并键提交 `b6adaaaaa` 的父版本重建；脚本 `bin/d_review.py`
- 结论：**D1–D7 交付成立**。本轮新发现 **2 处缺陷**（1 高、1 低，均已修）：登记册代码围栏内的格式示例行被 `termbase relations` 及其 Python／D 组解析器计入登记行；D2／首轮复核把 43 行示例误记为 42 行。首轮 F2／F3／F4 修复经复验仍成立。

## 1 独立复算总表

| 项 | 复算方法 | 结果 |
| ---- | ---- | ---- |
| 登记册／TBX | 跳过代码围栏解析两表；与两 TBX 的 `conceptEntry` 键集合比对 | 术语 9,242／人名 4,935／合计 14,177；键集合与 TBX 全等；TBX header 计数一致 |
| D4 | 分节表头计数；当前撞形组；旧“原文”假组检查 | 27 个 `键` 表头；当前 ① 25 组；无“原文／键”假组；默认报告词条 14（不再为 0） |
| D1 | 独立取第二列 ≥2 形的真实登记行，与 `pool-d1.tsv` 按表＋键＋行比对 | 50／50 精确匹配；V 12／P 20／N 18；并键 50；三证、结论、动作无空项 |
| D2 | 全键形扫描；限定语字数；人名 4 个与术语 2 个 `formerId` 回溯父版本 TBX | 全角键 0；半角括注 326；存量长限定语 168；人名 formerId 4/4、术语 2/2 均指回父版本旧键 |
| D3 | 从 `b6adaaaaa^` 重建父版本撞形组；逐组比对成员／规范句；规范句回查 TBX；并键查 `audit.jsonl` | 父版本 27 组／判例表 27 行一致；组 22 成员 12,205；26 个非“—”组规范句全部落 TBX；merge 2／formerId 2 可追 |
| D5 | 按报告口径独立重建“译法主形∪亦作形”候选，与 `d5-variants.tsv` 比对 | 251／251；豁免 135／处置 98／既有组 12／改定候选 3／误报 3；0 未判；0 写库 |
| D6 | 独立取键含 `/` 且第二列为“—”的真实登记行 | 归并行 510；“—”行 336／336 有结论；不补 336／补 0；书目 156／人名 135／英语 38／非英语查无 6／非英语原形 1；余 174 行有原文 |
| D7 | `bin/d7_check.py` 实跑＋判例表 27 行／当前 25 组双向核对 | OK；当前 25 组全部有判例；D1／D5／D6 三清单 0 未判 |
| 写库总账 | TBX 规范句计数、`formerId`、`audit.jsonl`、`term-concepts.md`、受控学科域 | 2026-12-05 撞形规范句 22 条；merge 2；rename 4；概念行 2；学科域均在 36 键受控表 |

## 2 本轮新发现

### F9（高，已修）代码围栏格式示例被计入登记行

**事实**：`zh/ren-ming-biao.md` 末尾“登记格式说明”用代码围栏承载 43 行格式示例（L5082–L5124），这些行不在 `persons.tbx`，不是登记行。`sep-core/src/termbase/relations.rs`、Python oracle `tools/term_relations.py`、`bin/d_group_data.py`、`bin/d5_variants.py`、`bin/d2_check_keys.py` 只按 `| ` 开头识别表格，**未跳过代码围栏**，把 43 行示例计入。

**影响（均已复算）**：

| 项 | 旧口径（含示例） | 真实值 | 差额来源 |
| ---- | ----: | ----: | ---- |
| 登记行 | 14,220 | 14,177 | 43 行示例 |
| ② 别名归并行 | 511 | 510 | 1 行示例（`al-Ṭūsī, Naṣīr al-Dīn / Naṣīr al-Dīn al-Ṭūsī`） |
| ③ 多义行 | 52 | 50 | 2 行示例（`al-Farghānī`、`al-Battānī`，第二列含 `；` 二形） |
| D1 判定表 | 52 | 50 | 同上 2 行（原判 N／并键） |
| D3 组 22“—”成员 | 12,215 | 12,205 | 10 行示例第二列为“—” |
| D2 `keys=` | 14,220 | 14,177 | 43 行示例 |
| D6 归并行／余行 | 511／175 | 510／174 | 1 行示例；D6 判定对象 336 行不变 |

**为何首轮复核未发现**：首轮用 Python 与 Rust 两实现互证 14,220／511／52，二者共享同一解析口径（都未跳围栏），互证只能证明实现一致，不能证明口径正确。本轮改以 TBX `conceptEntry` 计数与键集合为权威源，才暴露 43 行差额。这正是项目“复核须对事实源复算”的判例：不以卡内互证代替。

**修复**：

- `sep-core/src/termbase/relations.rs`：`parse_table()` 增代码围栏状态机（```／`~~~`），围栏内行跳过；新增单测 `fenced_format_examples_are_not_rows`（relations 单测 8 passed）。
- `tools/term_relations.py`、`bin/d_group_data.py`、`bin/d5_variants.py`、`bin/d2_check_keys.py`：同步围栏跳过。
- `bin/d1_judge.py`：删除 2 条示例行的判定；`bin/d7_check.py` 期望 D1 改为 50；`bin/d3_judge.py` 组 22 规范句 12,215→12,205。
- 重生成 `d1-rows.tsv`、`pool-d1.tsv`、`d3-collisions.tsv`、`d3-cases.md`、`d3-groups-current.tsv`、`d6-alias.tsv`、`d6-judgments.tsv`；`d3-groups.tsv` 仅更正组 22 成员数（27 组与出口不变）。
- 回填 D1／D2／D3／D4／D5／D6／W3 报告口径，均注明旧数来源；示例行仍保留作文档，不迁 TBX（F7 留项）。

**复核后事实**：`sep termbase relations`（默认）`docs=14, rows=14,177, ① 25／② 510／③ 50`；`d7_check.py` OK；`bin/d_review.py` 全绿。

### F10（低，已修）示例行数 42 应为 43

`d2-format.md` §6 与首轮复核 F7 记“42 行字面数据行（L5082–L5123）”。实测围栏为 L5082–L5124，共 **43** 行（43 行均为 `|` 数据行，模板共 4,935 个 `@@ROW:` 不含它们）。已改为 43 行并注明解析器污染；迁 TBX 事项仍留 Z7。

## 3 首轮复核 F1–F8 复验

| 项 | 本轮复验 | 状态 |
| ---- | ---- | ---- |
| F1 D4 提交混入他会话文件 | `ee6e08794` 归属瑕疵仍成立；不改写历史 | 维持登记 |
| F2 D1 行号索引漂移 | `d1_judge.py` 以 `J[key]` 查表；本轮重生成 50/50 行号与键匹配 | 修复成立 |
| F3 D3 冻结快照被覆盖 | `d_group_data.py` 只写 `d3-groups-current.tsv`；`d3-groups.tsv` 仍 27 组（本轮仅更正组 22 计数） | 修复成立 |
| F4 D6 拉丁／著作误标 | 类别计数 156／135／38／6／1；`Commentary` 归书目、`非英语原形` 独立类 | 修复成立 |
| F5 并键与豁免分界 | `d3-report.md` §2 已补记“译法是否冲突”判据 | 补记成立 |
| F6 `radical evil` 原文列 | 未改；仍为留项 | 留项 |
| F7 `persons.tpl.md` 字面行 | 行数更正为 43；解析器污染已修；迁 TBX 未做 | 部分收口，留项 |
| F8 日志段落被他会话收编 | 归属记录仍成立；不改写历史 | 维持登记 |

## 4 门禁

| 检查 | 结果 |
| ---- | ---- |
| `termbase check --kind terms/persons --idempotent` | 2/2 ok，idempotent true |
| `termbase render --kind terms/persons --check` | 2/2 up_to_date |
| `termbase check-md --kind terms/persons` | 2/2 ok |
| `check term-concepts --strict` | ok，missing 0 |
| `check doc-size` | ok（`rules/03` 28,710 B） |
| `check terms` | ok，hard 0 |
| `termbase relations`（默认／`--all`） | 14,177／① 25／② 510／③ 50；两实现同值 |
| `cargo test --locked termbase::relations --lib` | 8 passed（含新围栏单测） |
| `bin/d7_check.py` | OK：判例表 27／当前 25／D1 50／D5 251／D6 336 |
| `bin/d_review.py` | OK：A–I 全部复算通过 |
| `sep check --all` | 25/27 绿；红项 `quotes`、`unittest`，均非 D 组（见下） |

**红项归因**：

- `quotes`：`zh/qian-yan/ri-zhi-yu-bian-ji-gui-hua.md:398` 有 2 处直角引号，由上游目录同步提交 `c9783ea4c`（2026-12-06 11:51，非 D 组）带入；D 组未改 `zh/` 正文。
- `unittest`：3 个失败——`test_fidelity_deep_parity`（Rust／Python fidelity 输出 schema 差异）、`test_quotes_parity`（即上述 quotes 红）、`test_body_chain_deep_clean`（`abduction.peirce` `math-asymmetric-diff` 审计档）；均不涉 D 组文件。`sep-core/src/yuanwen/inline.rs` 有他会话未提交改动（243 行，`NOTE_DEFLIKE_RE` 未定义），本机 `cargo clippy --lib` 因此无法完成编译；`relations.rs` 自身 8 项单测全绿、无新增 lint。

## 5 改动清单（本轮）

| 文件 | 改动 |
| ---- | ---- |
| `sep-core/src/termbase/relations.rs` | 解析跳过代码围栏＋围栏单测 |
| `tools/term_relations.py` | Python oracle 同步围栏跳过 |
| `specs/073-residual-consolidation/bin/d_group_data.py` | 取数围栏跳过；组 22 注释 |
| `bin/d5_variants.py`、`bin/d2_check_keys.py` | 围栏跳过 |
| `bin/d1_judge.py` | 删 2 条示例判定；docstring 口径 |
| `bin/d3_judge.py` | 组 22 规范句 12,205 |
| `bin/d7_check.py` | D1 期望 50 |
| `bin/d_review.py` | 新增：D1–D7 独立复算脚本（只读） |
| `results/d1-rows.tsv`、`pool-d1.tsv` | 50 行重生成 |
| `results/d3-groups.tsv`、`d3-groups-current.tsv`、`d3-collisions.tsv`、`d3-cases.md` | 组 22 计数更正后重生成 |
| `results/d6-alias.tsv`、`d6-judgments.tsv`、`d5-variants.tsv` | 按新口径重生成（D5／D6 内容不变） |
| `results/d1-report.md`、`d2-format.md`、`d3-report.md`、`d4-header-fix.md`、`d5-report.md`、`d6-report.md`、`w3-summary.md` | 口径更正与补记 |
| `tasks.md` | D1／D4／D6／D7 计数与复核指针 |

## 6 复跑

```bash
python specs/073-residual-consolidation/bin/d_group_data.py
python specs/073-residual-consolidation/bin/d1_judge.py
python specs/073-residual-consolidation/bin/d3_judge.py
python specs/073-residual-consolidation/bin/d3_rules_table.py
python specs/073-residual-consolidation/bin/d5_variants.py
python specs/073-residual-consolidation/bin/d6_judge.py
python specs/073-residual-consolidation/bin/d7_check.py
python specs/073-residual-consolidation/bin/d_review.py
```

## 7 留项（交 Z／Z4／后续）

1. **Z4 复跑**：`termbase relations --all` 须用本修复后的解析器；预期 14,177／① 25（I 组新增撞形另计）／② 510／③ 50，D7 的“0 未判”以 Z4 为准。
2. **同缺陷面**：`sep-core/src/checks/terms.rs`、`termbase/flow.rs`、`termbase/tbx_export.rs` 等仍有按 `| ` 直接解析两登记册的路径，未逐一确认是否跳围栏；建议在 Z 组统一审计，避免同类示例行二次污染（本轮只修 D 组口径涉及的 5 个解析器）。
3. `radical evil` 原文列订正与 `propensity to evil` 单列研判（F6）。
4. `persons.tpl.md` 43 行示例迁 TBX 或改为非表格文档形态（F7）。
5. John Collins 疑同人重复登记；`stare decisis` 首现锚点；5 组旧依据句措辞泛化（首轮留项）。
6. 3 个改定候选（专家知识、严谨性、《宗义摩尼鬘》）待回源与凭证。
7. `quotes` 门红（qian-yan 直角引号）与 3 项 unittest 红由对应会话收口；D 组不越界修改。
