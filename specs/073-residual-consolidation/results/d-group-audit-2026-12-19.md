# D 组（D1–D7 关系处置）复核整改报告（2026-12-19）

- 基线：复核时 TBX 现状为术语 **10,030**、人名 **4,935**、登记行 **14,965**（D 组 2026-12-05／06 快照为 9,242／4,935／14,177；I 组写入后净增 788 行）。
- 当前 `sep termbase relations --all --json`：rows 14,965、① 撞形 25 组、② 别名 510、③ 一词多义 50；键位集合核对见下。
- 复核结论：**D1–D7 的历史快照验收成立；现行语料尚未完成 Z4 全量复算**（D5 变体层新增候选、I-c 遗留并键／撞形申请未回填），任务书 D 组状态与旧数字待主代理统一回填（G1）。

## 1 已执行整改

### 1.1 D5 证据纠正（已改数据、未改写历史正文）

- `d5-variants.tsv` 第 14 行（`严谨性／Rigor／conscientiousness`）：结论由“改定候选”改为 **误报**，理由注明当前 TBX `conscientiousness` 现行译法仅“尽责性”，依据列已记“删亦作‘严谨性’”（2026-11-21），旧检测把删除记录误读为亦作形；动作“无（只报告；销项）”。TBX 不改。
- `d5-variants.tsv` 第 188 行（`约翰·柯林斯`）：补记 2026-11-24 复核已定性为**异人合法并存**（17 世纪数学通信枢纽 vs 当代语言哲学家 Columbia；`specs/058.../people-dup-triage-2026-11-24.md`），旧“疑同人重复”留项关闭。
- `sep-core/tests/d7_closure.rs` 新增 `d5_review_corrections_are_recorded`，防两处纠正回退。
- 遗留：`specs/073-residual-consolidation/bin/d5_variants.py`／`d5_codes.py` 为冻结历史脚本，未改；其否定语境误读与遇新形 `SystemExit` 缺陷登记待 Z4 重算（或未来 Rust 承接）时修。

### 1.2 D6 原文列更正与 D1 原文列（已写入 TBX 并重渲染）

- `vijñaptimātra / weishi` 原文列：`—` → `Vijñaptimātra (विज्ञप्तिमात्र)`；依据列追加 2026-12-19 复核补正（wisdomlib 有独立条目，撤回“查无”结论）。
- `aspect(rnam pa) / ākāra` 原文列：`—` → `ākāra (आकार)`；依据列追加 2026-12-19 复核补正（wisdomlib 有 `Ākāra (आकार)` 条目，撤回“查无”结论）。
- `radical evil` 原文列：`radix / Hang zum Bösen` → `—`；依据列追加 D1 复核说明（`radix / Hang zum Bösen` 系同段说明，非原文直接对译；按体例置 `—`）。
- 已执行 `sep termbase render --kind terms` 重渲染 `zh/shu-yu-biao.md`；`termbase check --kind terms --idempotent` 与 `render --check` 通过（10,030 条，幂等）。
- 其余 4 条“非英语查无”（`gzung yul`、`burhān al-taṭābuq / al-taṭbīq`、`dngos rtogs / shugs rtogs`、`rjod byed / brjod bya`）本次未取得可访问工具书反证，维持现状并列入 Z4 逐条复核。

### 1.3 现行数据与旧证据的偏差（只记录，不改历史快照）

- D1 50 行键集合与当前 `relations --all` 多义键集合一致；但 `pool-d1.tsv`／`d1-rows.tsv` 中 30／50 行号随 I-c 插入漂移（例 `Mīmāṃsā / Pūrva Mīmāṃsā` 旧 5074→现 5516）。
- D6 336 行键集合与当前别名集合一致；180／336 行号漂移。
- D3 判例表 27 行／当前 25 组撞形形态一致；第 22 组“—”成员数快照 12,205 → 当前 **12,202**（`d3-report.md`、`d3-cases.md`、`d3-collisions.tsv`、`d3-groups*.tsv` 为历史快照，不静默改写，Z4 重生成时统一刷新）。
- D5 当前按同一算法复算候选形 **302**（旧 251 保留，新增 **51** 形尚无人工结论；示例：范式、五行、宽容原则、认知价值、社会契约论、道德属性、集体义务等）；I-c 遗留并键／疑似撞形申请亦未回填。故现行“0 未判”不成立，D7 保持“历史快照完成、现行待 Z4 复算”。

## 2 未完成／需后续（Z4 或用户内容裁定）

1. **D5 现行 51 新候选 + I-c 积压**：待 Z4 全量重算并逐条落 disposition；需扩展 `d7_closure` 按当前全量三清单而非只核旧 TSV。
2. **专家知识／expertise**：当前 TBX 两行并存（`expert knowledge`＝“专家知识”、`expertise`＝“专长（亦作‘专家知识’）”）；未做机械并键／改译，避免丢失“专长”或臆造概念裁定；待权威来源与内容裁定（推荐方向：同概念则并键保留 `expert knowledge` 主形并把 `expertise` 作别名／`formerId`）。
3. **《宗义摩尼鬘》／Nyāyasiddhāntamañjarī／Siddhānta-muktāvalī**：在线书目确认两书不同（`Nyāyasiddhāntamañjarī` 与 `Siddhānta-muktāvalī`）；当前两行共用《宗义摩尼鬘》确有误置风险，但未获权威汉译定名，不臆造改译；待书目核定后改定并同步“同形异书豁免”规范句。
4. **`persons.tpl.md` 43 行字面数据行**：仍在代码围栏外（模板 L5082–L5124），未逐行判定迁 TBX 或改示例形态。
5. **`stare decisis / ratio decidendi` 首现锚点**：按 SUMMARY 顺序 `reasoning-analogy` 确为最早（现网该页含 6 次 `stare decisis`），属**域归属**复核（`subjectField` 现为逻辑学；是否改列法哲学待裁），非锚点错误。
6. **`rules/03` 判例表**：实体 27 行在 `d3-cases.md`，`rules/03` 为指针（30KB 规则文件上限）；D3 验收按“指针同步”记录，若要求字面回填需另立 ADR／放宽文件限。
7. **D 任务书／tasks 状态**：D1–D7 任务书状态仍“未开始”、旧数字 52／511、`bin/d7_check.py` 引用过期；由主代理 G1 统一回填为“历史完成＋现行待 Z4”。

## 3 2026-12-20 Z4 现行复算（主代理收口）

- **D5**：修正 `d5_variants.py` 跳过依据列“删亦作……”历史删除注记；旧 251 中 13 个仅由删除注记形成的候选退出（上确界／下确界／严谨性／人文科学／信念融合／唯识／大弃赌论证／常识／技术／概括公理／纯音乐／良知／预定论），51 个新候选补齐人工结论（H 41／C 9／F 1）。现行 **289 形** 0 未判：豁免 166／处置 106／既有组 12／改定候选 1（《宗义摩尼鬘》）／误报 4；`专家知识` 经回源由 R 改判 C（expert knowledge 与 expertise 为相关但不同概念），详见 `results/d-residuals-2026-12-20.md`。`d5-variants.tsv` 已重生成；`d7_closure` 常数同步。
- **D1**：因 D6 补正 `radical evil` 原文列为 `—`，现行多义 **49** 行（`pool-d1.tsv` 重生成，全并键 49）；`relations --all` ③ 49 一致。
- **D6**：因两条原文列补正，现行“第二列为 —”归并行 **334** 行（`d6-alias.tsv`／`d6-judgments.tsv` 重生成，全不补 334）。
- **D3**：`d3-groups-current.tsv` 重生成，现行 `relations --all` ① 25 组全部命中 27 组判例；`—` 组当前成员 12,201（旧快照 12,205）；判例表与 `d3-collisions.tsv` 保持 27 组冻结记录，D7 验证通过。
- **D7**：`d7_closure` 常数改为 D1 49／D5 289／D6 334／D3 27，`real_repo_d7_closure` 通过；现行三清单 0 未判、当前 25 组全有判例。D5／D7 收口。
- **persons.tpl 复核更正**：`baseline/termbase/persons.tpl.md` 与渲染件 `zh/ren-ming-biao.md` 的 43 行登记格式示例实际均在代码围栏内（L5081–L5125 开闭），不在围栏外；`d_group_data.py` 解析已跳过（不进入 14,965 登记行）。保留为模板说明，不迁 TBX；§2 第 4 项按此关闭，无需改数据。
- **留项复核**：`专家知识` 经文献回源判为跨概念同形（C），已从 D5 改定候选移出；`stare decisis / ratio decidendi` 在 TBX 无 `subjectField`／概念行，首现锚点 `reasoning-analogy` 正确，现行无字段可改（若补概念行按受控表取 `价值理论.法哲学`）；`《宗义摩尼鬘》` 书名误置待用户在两个建议方案中批准后走译法变更；I-c 遗留并键／疑似撞形申请留 I 组 backlog。研究证据见 `results/d-residuals-2026-12-20.md`。
