# 0118. Q-T 准术语层：TBX profile v2 与独立 quotations.tbx

状态：accepted | 日期：2026-12-05 | 权威：用户 2026-12-04 裁定 DC-1=A（`profileVersion=2` 新增 `quotation`，上限 200 条，另立 ADR）、DC-3=12 词；本 ADR 为 071 DC-1 要求的“另立 ADR”

## 背景

071 §3.2 把非英文引用句段分三层：T 术语（可分析的词或固定短语，入现行 `conceptEntry`）、Q-T 准术语（学界当作概念单位反复引用的短句／套语，如 `credo quia absurdum`）、Q 引文（含限定动词或句末标点的整句／整段，入引文台账 `baseline/citations/`，ADR-0079 六轴）。整句入 TBX 会使撞形检测、覆盖核验、首现括注三项机检同时失真（071 §3.1 已论证）。

用户 2026-12-04 裁定 DC-1=A：扩 TBX profile 承载 Q-T 层，`profileVersion=2` 新增 `quotation` 类型，上限 200 条；DC-3=12 词。071 同时要求“须另立 ADR”。本 ADR 落地该机制，并记录 073-F2 的候选筛选与审定结果。

**现状核对（2026-12-05）**：`cogito ergo sum`、`esse est percipi`、`ens realissimum`、`principium individuationis` 等命题式短语已作为普通 `conceptEntry` 登记在 `terms.tbx`（status=current）。这些条的语义介于 T 与 Q-T 之间，但既有登记是现行事实；本 ADR 不迁移、不重裁。

## 决策

1. **独立文件，不混入两表**：新增 `baseline/termbase/quotations.tbx`，Kind=`Quotations`，根与命名空间同 TBX-Core，`descrip type="profile"`=`sep-cn/quotation`，`descrip type="profileVersion"`=`2`，`sortProfile`=`v1`。`terms.tbx`／`persons.tbx` 字段序未变，按 profile v1 §6 变更程序**不 bump**，继续 `profileVersion=1`；profileVersion=2 只描述 quotations 这一新类型。
2. **条目形态**：仍为 `conceptEntry`，`descrip type="quotation"`=`true` 为类型标记；`@id`=`q-`＋`sha256(key)` 前 16 位；`view`=`quotation`。字段序：`key` → `quotation` → `formerId` → `subjectField` → `definition` → `relatedConcept` → `source` → `context` → `status` → `date` → `owner` → `view` → `section` → `order`（空值省略）。
3. **必填与状态**：key（正字，拉丁转写优先）、source（原句）、target（中文译法）、source（依据）、`definition`（概念内涵，禁句义直译与空壳）、`subjectField`（只取 `tools/data/subject-fields.json`）、`context`（原句全文与出处）、date、owner；`status` 只可 `candidate`，审定后转 `current`。上限 **200** 条，超出即拒绝写入。
4. **判据（Q-T 入选）**：非英文；`(≤12 词 或 权威工具书有独立条目) 且 本库 ≥2 件以同一形引用`；内容上须是学界当作概念单位引用的短句／套语，不是书名、诗句、圣经句、机构名，也不是可作句子成分的名词性术语（后者归 T）。
5. **不入正文括注、不入两 MD**：`sep check terms` 只扫 terms／persons 两表，quotations 不参与首现括注核验；`sep termbase render` 拒绝 quotations，`zh/shu-yu-biao.md` 不出现 Q-T 条目。Q-T 的检索入口是 quotations.tbx 本身。
6. **与 T 层的去重**：已登记为 T 层的条目不再入 Q-T（避免同形双登记）；将来若某条确须改挂，走 `deprecate`＋新建 quotation 的显式迁移，不在本 ADR 自动处理。
7. **与 Q 层分离**：Q 层引文台账在 `baseline/citations/citations.json`（073-F1）；Q-T 在 quotations.tbx。同一片段同一 hash 不得双登记，由 073-F3 的 `citation-overlap` 门硬性检查（0 命中）。

## 073-F2 候选与审定结果（2026-12-05）

筛选源：Q 层 314 条基线中的整条外文条目（74 条，其中 ≤12 词 37 条）＋全库模糊同形复算＋池 `italic`／`foreign`／`quoted` 层。判定结果：

| 候选 | 全库同形 | 处置 | 理由 |
| ---- | ----: | ---- | ---- |
| `adaequatio rei et intellectus` | 2 件 | **入册** | 经院哲学真理定义；阿奎那《论真理》q.1 a.1；1 件整句引用（truth-correspondence）＋1 件术语提及（transcendentals-medieval），句法完整、学界当概念单位引用 |
| `persona est naturae rationalis individua substantia` | 1＋1 书目 | 留候（不入册） | 1 件正文引用（personalism）＋1 件书目标题（boethius，`rationabilis` 异拼，不计引用）；权威工具书无该短语独立条目，未达 ≥2 件硬条件 |
| `credo quia absurdum` | 1 件 | 留候（不入册） | 符合“权威工具书独立条目”兜底，但本库仅 1 件同形，未达 ≥2 件硬条件；待第二件出现或用户特批 |
| `cogito ergo sum` | 6 件 | 排除 | 已登记 T 层（status=current），按决策 6 不双登记 |
| `esse est percipi` | 3 件 | 排除 | 已登记 T 层 |
| `ens realissimum`／`principium individuationis`／`actus purus` | 2–4 件 | 排除 | 名词性术语，可作句子成分，归 T 层（已登记或留 T 候选） |
| `quid est`／`id quod est`／`esse ad aliud` 等 | 2–14 件 | 排除 | 短语片段，非概念单位引语 |

入册 **1** 条（≤200 上限，不追求配额）。该条的 `definition`／`subjectField`／`context`／译法／依据与联网凭证见 `specs/073-residual-consolidation/results/f2-verdicts.tsv`；留候两条同表登记，第二件出现时按本 ADR 续录。

## 取代链

- 落实 ADR-0106：TBX 是登记表唯一机器载体；本 ADR 新增第三类载体，不改变 terms／persons 的写者与序列化纪律。
- 落实 ADR-0079／ADR-0087：Q 层沿用六轴字段与“原文列留 — 为终态”，Q-T 不另造字段。
- 不取代其他 ADR；`shu-yu-biao.md` 的单一事实源地位不变（quotations 不是其数据源）。

## 后果

- **正面**：整句／套语有了不污染术语库的合法承载；Q 与 Q-T 边界可机检；上限 200 防止 TBX 退化为语料库；独立文件使写面与两表隔离。
- **负面／跟进**：新增一个 Kind 与文件，`termbase` 子命令、profile 文档、检查器需同步；`cogito ergo sum` 等既有命题式术语仍在 T 层，属历史登记，将来是否迁移需另裁；Q-T 候选池很小（入册 2 条），后续新译件出现新套语时按本 ADR 续录。
- **回退**：删除 `quotations.tbx` 与 Kind 分支即撤销；两表未动，回退不影响术语与人名。

## 证据

- `specs/073-residual-consolidation/results/f2-candidates.tsv`（候选筛选全表）
- `specs/073-residual-consolidation/results/f2-verdicts.tsv`（逐条审定与凭证）
- `baseline/termbase/quotations.tbx`、`baseline/termbase/tbx-profile.md` v2 节
- `sep termbase check --kind quotations --idempotent` 输出

## 参考

- 宪法 III（单一事实源）、VII（知难行易）
- 071 §3.1–3.5（三层分治与 DC-1／DC-3）；073 任务书 F2
- ADR-0079（引文六轴）、ADR-0086（TBX 序列化）、ADR-0087（原文列终态）、ADR-0106（TBX 唯一载体）
- 标准条款级对标（不认证）：ISO 1087:2019（术语是 designation）、ISO 704:2022（概念指称可含固定短语）、ISO 30042:2019／GB/T 44227-2024（TBX-Core）

2026-12-19 勘误注记：入册 1 条（另有留候 2 条），原‘入册 2 条’为笔误，不改原决定。
