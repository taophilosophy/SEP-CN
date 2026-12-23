# D3 27 组真撞形逐组处置

- 日期：2026-12-05
- 范围：`sep termbase relations --all` ① 类 27 组（含 1 组“—”，实为检测口径归并）
- 出口：071 §7.3 四出口——豁免／改定／处置／残余并键
- 产物：`results/d3-collisions.tsv`（27 行判定与规范句）、`rules/03-terminology.md` 撞形判例表、TBX 依据列 22 条新规范句、2 组并键
- 状态：完成
- **2026-12-20 Z4 现行复算**：现行 `relations --all` ① 25 组（较判例表 27 组少 Sittlichkeit／Mīmāṃsā 两个已并键组）；27 组判例与规范句不变。`d3-groups-current.tsv` 重生成：`—` 组当前成员 12,201（旧快照 12,205），其余 24 组形态与成员数与判例表一致。

## 1 计数与出口分布

| 出口 | 组数 | 组号 |
| ---- | ----: | ---- |
| 豁免 | 8 | 1 Erlebnis、2 Evidenz、4 Geschichtlichkeit、6 Vergeschichtlichung、10 πρόοδος、21 ἐπιστροφή、22 —、23 六藝 |
| 处置 | 17 | 3 Gehalt、7 dictum、8 sophisma、9 θεωρία、11 अधर्म、12 अभाव、13 कर्म、14 गुण、15 धर्म、16 पुद्गल、17 प्रत्यक्ष、18 प्रमाण、20 शब्द、24 名主、25 道、26 金閣寺、27 鬼神 |
| 改定 | 0 | —— |
| 残余并键 | 2 | 5 Sittlichkeit、19 मीमांसा |
| 合计 | 27 | 0 未判 |

## 2 并键两组

| 组 | 从 | 到 | formerId | 依据 |
| ---- | ---- | ---- | ---- | ---- |
| 5 | `Sittlichkeit`（德文键，语料回收，译“伦理”） | `Ethical Life`（英文键，首现 hegel-social-political，译“伦理生活”） | `t-2a7f92763e8c0ce5` | 同概念重复登记；保留实际首现行与“伦理生活”主形 |
| 19 | `Mīmāṃsā`（短形，语料回收） | `Mīmāṃsā / Pūrva Mīmāṃsā`（全称，首现 kumaarila） | `t-2af2aecfef71be96` | 同概念全称／简称重复登记 |

命令：

```bash
sep termbase merge --kind terms --from "<旧键>" --to "<存续键>" --date 2026-12-05 --reason "<理由>"
```

审计日志：`baseline/termbase/audit.jsonl` 两条 `"action":"merge"`。

**并键与豁免的分界（复核补记）**：同概念德／英双键，若两行译法一致，按 2026-11-21 惯例判豁免、两行并留（Erlebnis／lived experience、Geschichtlichkeit／historicity、Vergeschichtlichung／historicization）；若两行给出不同中文主形（Sittlichkeit“伦理生活”vs“伦理”、Mīmāṃsā“弥曼差”vs“弥曼差／前弥曼差”），则属同一概念双主形，判残余并键。区别在**译法是否冲突**，不在键语言。

## 3 规范句落点

- **既有句逐字引用（5 组）**：1、2、4、6、16 的依据列已有 2026-11-21 句；判例表逐字引用，不改写。16 组旧句用“豁免”字样但语义为同语异义，本批另加一条“撞形处置”规范句，旧句保留。
- **新增句（22 组）**：其余 22 组中，21 组在指定成员行的 `source_ref`（依据）列追加规范句；10／21 两组共用 `monē / proodos / epistrophē` 行，两次追加均保留（幂等按“句已存在即跳过”）。
- **无单行落点（1 组）**：22 组“—”为 12,205 条无原文行被检测口径并入，非真撞形，只入判例表。（2026-12-06 复核更正：原记 12,215，含 10 行代码围栏格式示例。）

规范句统一格式：`撞形{出口} 2026-12-05：理由（对象），不合并`；并键组为 `撞形残余并键 2026-12-05：同概念重复登记（对象），并键至…，formerId 留痕`。

## 4 判例表

`rules/03-terminology.md` 新增“撞形判例表（073-D3）”四出口规则与稳定指针；27 行全表落 `results/d3-cases.md`（rules/03 受 300 行／30KB 规则文件硬限，ADR-0004）。指针区间以 `<!-- d3-collision-cases:start/end -->` 标记，`bin/d3_rules_table.py` 幂等重生成两处。

## 5 门禁与前后对照

| 项 | 写入前 | 写入后 |
| ---- | ----: | ----: |
| TBX 条目 | 9,244 | 9,242（−2 并键） |
| 登记行 | 14,179 | 14,177 |
| ① 撞形 | 27 组 | 25 组（−2 并键组） |
| ② 别名 | 510 | 510 |
| ③ 多义 | 50 | 50 |

> 2026-12-06 复核更正：原表记 14,222／14,220、② 511、③ 52，系解析器把 43 行“登记格式说明”代码围栏示例计入所致；真实登记行见上表。① 组数不受影响。

```text
sep termbase check --kind terms --idempotent  → ok=true, entries=9242, idempotent=true
sep termbase render --kind terms --check      → up_to_date=true
sep termbase relations --all                  → 25／510／50
```

当前 25 组与判例表 27 行的差额恰为已并键的 5、19 两组；其余 25 组一一对应。

## 6 口径与工具注记

- **字段名陷阱**：`sep termbase set --field source` 写的是**原文列**（TBX langSec），依据列是 `--field source_ref`（TBX `descrip type="source"`）；二者名称与直觉相反。本任务首次误用 `source` 导致 21 行原文列被覆盖，已 `git checkout` 还原后改用 `source_ref` 重做。建议后续在 CLI help 或 tools.md 明确两字段语义，避免再犯。
- **检测口径**：① 的代码口径是“第二列（术语表为原文、人名表为别名）同形”，报告标题“同一中文主形”为旧称；D4 已记录，判例表用“同形”表述。
- **兼容性**：25 组中 5 组依据列仍为 2026-11-21 泛化句（“同形异语／同概念异形”），语义较粗但结论（不合并）与 D3 判定一致；本任务不批量改写既有句，留 Z7 复评。
