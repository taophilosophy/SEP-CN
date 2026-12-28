# W3 收口（073-D7）

- 日期：2026-12-06
- 范围：D1 多义／D3 撞形／D5 译法变体／D6 别名四份清单与 `rules/03` 撞形判例表双向核对；术语四跑
- 结论：**0 未判**；判例表 27/27 双向一致；当前 ① 25 组全部有判例；四跑全绿
- 状态：完成

## 1 三份清单

| 清单 | 行数 | 结论分布 |
| ---- | ----: | ---- |
| D1 多义行（`pool-d1.tsv`） | 50 | 并键 50（V 12／P 20／N 18）；分行 0；删行 0 |
| D3 撞形（`d3-collisions.tsv`） | 27 | 豁免 8；处置 17；残余并键 2；改定 0 |
| D5 译法变体（`d5-variants.tsv`） | 251 | 豁免 135；处置 98；既有组 12；改定候选 3；误报 3 |
| D6 无原文归并行（`d6-judgments.tsv`） | 336 | 不补 336；补 0 |

> 2026-12-06 第二轮复核口径更正：D1 真实登记 50 行（旧记 52 含 2 行代码围栏示例）；D6 判定对象 336 行不变，所在归并行集合真实为 510（旧记 511 含 1 行示例）；D3／D5 不变。详见 `d-group-review-2.md`。

## 2 双向核对（`bin/d7_check.py`）

```text
判例表 27 行；D3 清单 27 行；当前 ① 25 组
D1 50 行；D5 251 行；D6 336 行
OK: 判例表双向一致；三清单 0 未判；当前撞形组全部有判例
```

- 判例表 27 行（正文 `results/d3-cases.md`，`rules/03` 仅指针）与 D3 清单 27 行编号／撞形／出口逐行一致；判例表无清单外新增。
- 当前 `termbase relations --all` ① 为 25 组，全部落在判例表；差额 2 组即 D3 已并键的 Sittlichkeit、Mīmāṃsā。
- D1／D5／D6 三份清单逐行有结论，无空项；三者的“判例”落在各自 TSV（D1／D6 不属撞形，不入 `rules/03` 判例表）。

## 3 术语四跑

| 检查 | 结果 |
| ---- | ---- |
| `sep check terms` | ok，hard 0（非英语缺原文为提醒级） |
| `sep check term-concepts --strict` | ok，missing 0（补 Ethical Life／Mīmāṃsā 两行概念后转绿） |
| `sep termbase relations --all` | rows 14,177；① 25／② 510／③ 50（2026-12-06 复核口径） |
| `sep termbase coverage` | ok（gaps 报告，退出 0） |
| `termbase check --kind terms/persons --idempotent` | ok，idempotent true |
| `termbase render --kind terms/persons --check` | up_to_date true |
| `termbase check-md --kind terms/persons` | ok |

## 4 本组写库总账

| 动作 | 数量 | 证据 |
| ---- | ----: | ---- |
| D2 全角键→半角（rename） | 4 | persons.tbx formerId；`d2-format.md` |
| D3 规范句（source_ref） | 22 条（21 键，三词组 2 条） | TBX 依据列；`d3-report.md` |
| D3 并键（merge） | 2 组 | `audit.jsonl`；formerId |
| D1／D5／D6 写库 | 0 | 分析型任务，结论落 TSV |
| 概念行补登 | 2 | `baseline/term-concepts.md` |

误写与还原：D3 首轮误用 `--field source`（写原文列）覆盖 21 行，已 `git checkout` 还原后改用 `source_ref` 重做；教训写入 `d3-report.md` §6。

## 5 留项（不阻塞 D7，交 Z／后续）

1. **改定候选 3**：专家知识、严谨性、《宗义摩尼鬘》——同概念主形不一致或疑书名误置；须逐条回源＋凭证，走译法变更流程。
2. **`persons.tpl.md` 43 行字面数据行**（L5082–L5124）不在 `persons.tbx`（D2 §6 发现；旧记 42 行）；绕过 TBX 单一事实源并污染过 `relations` 行数，解析器已补围栏跳过；建议 Z7 单列并另立小卡迁入。
3. **John Collins 疑同人重复登记**（`Collins, John` 两行）；D5 只标“须回源核”，未并。
4. **5 组旧依据句较泛**（1／2／4／6／16）：结论一致但措辞为“同形异语／同概念异形”；未批量改写，留 Z7 复评。
5. **首现锚点可疑**：`stare decisis / ratio decidendi` 首现记 reasoning-analogy（逻辑学域），实际法哲学；D1 已记，未改锚点。
6. **`term` 键曾被表头过滤误杀**：Rust／Python 已修并增单测；D4 报告 §6.1 记录。

## 6 复跑命令

```bash
# d3-groups.tsv 为 27 组冻结快照（D3 判例输入）；d_group_data 只更新 d3-groups-current.tsv
python specs/073-residual-consolidation/bin/d_group_data.py
python specs/073-residual-consolidation/bin/d1_judge.py
python specs/073-residual-consolidation/bin/d3_judge.py
python specs/073-residual-consolidation/bin/d3_rules_table.py
python specs/073-residual-consolidation/bin/d5_variants.py
python specs/073-residual-consolidation/bin/d6_judge.py
python specs/073-residual-consolidation/bin/d7_check.py
```

> **2026-12-19 复核整改**：D5 `严谨性` 改判误报、`约翰·柯林斯` 留项关闭；D6 两条原文列补正；TBX 现 10,030 术语／14,965 登记行，`relations --all` 现 25／510／50；D5 现行 302 形（新增 51）待 Z4 复算，D7 仅旧快照闭合、现行未闭合。历史 `d7_check.py` 已迁 `sep-core/tests/d7_closure.rs`（新增纠正记录测试）；详见 `d-group-audit-2026-12-19.md`。

> **2026-12-20 Z4 现行复算（D7 收口）**：按现行 `relations --all` 复跑（rows 14,965；① 25 组／② 510／③ 49 多义）。D5 解析器排除“删亦作”历史注记后现行 **289** 形 0 未判（豁免 166／处置 106／既有 12／改定 1／误报 4；`专家知识` 回源后 R→C，见 `results/d-residuals-2026-12-20.md`）；D1 现行 **49** 行（`radical evil` 原文列改为 `—` 后退出多义，余 49 行并键全判）；D6 现行 **334** 行（两条原文列补正后退出无原文归并行，334 行全判不补）。`d7_closure` 常数同步 27／49／289／334，`real_repo_d7_closure` 通过。历史快照记录保留；现行三清单 0 未判，D5／D7 收口。

> **2026-12-28 C-18 重建**：用户裁定“改义重建 D3/D7”，`relations` ① 改中文译名主形口径、D3 判例表重建 265 组（原 27 组原文形归档 `d3-cases-source-form.md`），`d7_closure` 同步 D3 265／D1 49／D5 289／D6 334；见 `d3-rebuild-2026-12-28.md`。
