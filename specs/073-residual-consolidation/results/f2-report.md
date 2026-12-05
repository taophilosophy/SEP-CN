# 073-F2 Q-T 层判定报告（2026-12-05）

## 1 机制（ADR-0118）

- 新增 `rules/adr/0118-QT准术语层TBX-profile-v2.md`（accepted，2026-12-05）：独立文件 `baseline/termbase/quotations.tbx`，profile `sep-cn/quotation`、`profileVersion=2`、`view=quotation`、`descrip type="quotation">true`；上限 200 条；`status` 只可 `candidate`。
- `terms.tbx`／`persons.tbx` 字段序未变，按 profile v1 §6 **不 bump**，继续 `profileVersion=1`；避免与并行写面冲突。
- Rust：`Kind::Quotations`（prefix `q-`、文件、profile、源描述）、`Record.quotation`、序列化序（`key` → `quotation` → …）、parse 分支、`validate` 的 Q-T 必填（definition／subjectField／context／status=candidate）；`termbase add` 增 `--context`／`--source-lang`；`load` 对 quotations 首次 add 由空表创建；`termbase rewrite` 供将来 profile 迁移。
- 检查器与渲染：`sep check terms` 只扫两表，quotations 天然不参与首现括注；`termbase render` 的 `md_path`／`tpl_path` 对 quotations 返回空路径且 `resolve_kind` 拒绝，`zh/shu-yu-biao.md` 不出现 Q-T 条目。
- 入库验证：`sep termbase add --kind quotations ...` → `q-a78057b862042f58`，`sep termbase check --kind quotations --idempotent` 退出 0（entries=1、counts_match=true、重序列化字节一致）。

## 2 候选筛选（≤200 是上限，不是配额）

筛选源与结果（全表 `results/f2-candidates.tsv`，48 行）：

| 来源 | 行数 | 说明 |
| ---- | ----: | ---- |
| Q 层 ≤12 词整条外文 | 37 | 全库模糊同形复算；整句 ≥2 件者仅 `adaequatio` 一族 |
| 池 `italic`／`foreign`／`quoted` 命题式 | 11 | 2–12 词、≥2 件、含系词/限定动词；多为 `quid est` 类短语片段 |

判定分布：`include` 1、`defer` 2、`exclude_t` 9（已登记 T 层：`cogito ergo sum`、`esse est percipi`、`ens realissimum`、`principium individuationis`、`actus purus`、`quid est` 等）、`exclude_nonprop` 2、`exclude_other` 9（诗句、圣经句、名言、书目）、`exclude_threshold` 25（<2 件同形且无权威工具书独立条目）。

## 3 逐条审定（`results/f2-verdicts.tsv`）

**入册 1 条**：

| key | 译法 | subjectField | status | 依据 |
| ---- | ---- | ---- | ---- | ---- |
| `adaequatio rei et intellectus` | 真理即事物与理智的符合（相等） | 形而上学与认识论.认识论 | candidate | 阿奎那《论真理》q.1 a.1；中国社会科学网 2025-05-30 专文；凭证 2026-12-05 |

全库同形 2 件：`en/t/truth-correspondence.md` 整句 `Veritas est adaequatio rei et intellectus`＋`en/t/transcendentals-medieval.md` 术语提及。definition／context／source／target 见 `quotations.tbx`。

**留候 2 条**（不入册，登记理由）：

| key | 理由 |
| ---- | ---- |
| `persona est naturae rationalis individua substantia` | 1 件正文引用（`en/p/personalism.md`）＋1 件书目标题（`en/b/boethius.md`，`rationabilis` 异拼，不计同形）；权威工具书无该短语独立条目 |
| `credo quia absurdum` | 本库 1 件同形（池 italic），未达 ≥2 件硬条件；权威工具书有独立论述，待第二件或用户特批 |

**排除**：已登记 T 层的命题式术语（`cogito ergo sum` 6 件、`esse est percipi` 3 件等）按 ADR-0118 决策 6 不双登记、不迁移；名词性术语（`ens realissimum`、`principium individuationis`、`actus purus`）归 T 层；诗句、圣经句、名言、书目不入 Q-T。

## 4 验收对照

| 验收 | 结果 |
| ---- | ---- |
| ADR accepted | `rules/adr/0118` accepted |
| ≤200 条 | 入册 1 条 |
| 每条 definition／subjectField／context／status=candidate | 1/1 齐全，`check --idempotent` 通过 |
| 12 词阈值 | 入册 6 词；候选表全部 ≤12 词 |
| 不进入正文首现括注 | `check terms` 不扫 quotations；`render` 拒绝 quotations |
| 不建第二套真相 | Q-T 在 TBX，Q 在 citations.json；F3 门防双登记 |

## 5 未做与跟进

- 不迁移既有 T 层命题式术语（`cogito ergo sum` 等）；是否改挂另裁。
- `credo quia absurdum`／`persona est...` 留候；第二件同形出现时按 ADR-0118 续录。
- `sep check terms` 的括注规则未改代码：quotations 独立文件已天然隔离，无需为跳过而改两表检查器（若将来合并扫描再补显式分支）。

## 6 证据

- `rules/adr/0118-QT准术语层TBX-profile-v2.md`
- `baseline/termbase/quotations.tbx`、`baseline/termbase/tbx-profile.md` §7
- `specs/073-residual-consolidation/results/{f2-candidates.tsv,f2-verdicts.tsv}`
- `sep termbase check --kind quotations --idempotent` 输出
