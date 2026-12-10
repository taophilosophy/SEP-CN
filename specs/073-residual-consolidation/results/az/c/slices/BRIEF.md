# I-c 剩余件并行裁定简报（sq1–sq4 共用契约）

本批为 073-I-c 的第一批并行「只读裁定」试金石。四片子代理各自独立，写库统一由主代理串行执行。

## 0 硬边界（违反即作废，整片不计）

- 只读仓；**禁止**写 `baseline/`、`zh/`、`en/`、`html/`、`tasks/term-pool.json`、`tasks/manifests/`；禁止 `git add/commit/push`。
- **禁止**执行任何写库命令：`sep termbase set|add|merge|render|import|export` 一律不得调用。只允许只读查询：`sep --json check terms`、`sep --json termbase relations`、`sep --json termbase coverage`、`sep render --check`（只判不写）。
- **禁止**调用子代理（不得再扇出）；**禁止**批量替换式改写；**禁止**为凑数登记。
- 输出只写自己的目录 `specs/073-residual-consolidation/results/az/c/slices/sq<N>/`。

## 1 必读（按序）

1. `AGENTS.md`（仓定位与硬约束）、`rules/08-intent-first.md`（先定目标与判据）。
2. `rules/03-terminology.md`（术语落地的正反误用手册、ADR-0087/0088/0090 引证规则）。
3. `specs/073-residual-consolidation/i-az-sweep.md` §5–§7（六步、概念行、输出契约）。
4. `specs/073-residual-consolidation/ren-wu-shu-073.md` §0.2（证据规则）。
5. `tools/data/subject-fields.json`（`subjectField` 唯一取值表）。
6. 体例样例（务必对齐列名与写法）：`results/az/c/adjudication-b21.tsv`、`results/az/c/adjudication-b14.tsv`（含并键事故处置）。

## 2 输入

- `results/az/c/slices/slice-<N>.tsv`：本片件清单（slug／title／source_words／candidates／queue／cap／prev_registered／status）。
- `results/az/c/slices/slice-<N>-candidates.tsv`：本片候选摘表（每件按 freq 降序取前 40 行，已滤出 `state ∈ {new, pool_unjudged}` 且 `freq≥5 或 files≥2` 的裁定队列）。列为原始表列：slug／key／type／freq／files／from_supplement／in_main／state／variant_of／form／grade／translation／basis／exit（后五列对未判行为空）。
- 需要首现语境或锚点时，读 `en/<letter>/<slug>.md`（英文主文）与 `html/<slug>/`；补充页为 `en/<letter>/<slug>.<base>.md`。**只读局部**，不得整库载入。

## 3 裁定判据（已由用户裁定，照此执行）

1. **入队**：`termhood_ok` 为真且（`freq≥5` 或跨件数 `files≥2`）者逐条裁定；其余显式标 `triage=deferred`，**必须计数**，不得省略、不得伪造成已判。
2. **每件入册上限**＝切片清单 `cap` 列（片 1/3/4 为 10，片 2 为 5）。上限是硬约束；够不上即为 deferred，不凑数。
3. **档位**（本批口径，与存量 204 条 `A_direct` 的历史标签不追溯、不改写）：
   - `A_direct`：学界通行直译，且依据可指既有 zh 译／权威辞书，无需联网核证；
   - `B_check`：需联网核证、或多译法择一、或存疑后定；依据须留检索日期与来源名；
   - `C_deferred`：候选非术语（泛称／片段／截断）或证据不足；
   - `I_person`：实为人名，转 `persons`；`W_work`：实为书名／篇名，转工作行。
4. **依据**（`basis` 列）写清：判定理由＋首见 slug＋凭证（"Tavily 核证 2026-12-10"／"审定词库 X"／"zh 既译 Y"）。**未核证不得写"审定"**（ADR-0088/0090：审定／GB 引用须配对、库名如实，模糊命中不构成凭证）。无凭证者可写"待回源"并把条目列入 `findings`，出口记 `verify`。
5. **多义**：三证（语境／域／译法）齐才分行；缺一即并键（`formerId` 留存，由主代理执行）；撞形只标"疑似"交 D 组，**不自行并键**。
6. **概念行**（`definition`）：属＋种差，12–80 字；禁"指……的术语""即……""又称……"；禁含该键的中文主形；禁循环；禁 <8 字或"某概念"式占位；D1（属＋种差完整）／D2（属＋种差略简但成立）才算，D3 不写。
7. **`subjectField`**：只取 `subject-fields.json` 的 canonical 值（`一级域.二级域`）；自由文本 0。
8. **`relatedConcept`**：只写 `上位`／`下位`／`关联`；目标键须存在于 `baseline/termbase/terms.tbx`（可 grep 核）；单条 ≤5；无可靠关系留空。
9. **人名**：稳定身份＋可区分；仅出现一次不入表；禁 GND／Wikidata 批量；不改既有占位串（T050 已裁 B）。
10. **锚点**：`anchor` 记首见件 slug；补充页用 `<slug>.<base>`。零命中就写 `anchor-none`，**不猜**。

## 4 输出（只写本目录，UTF-8 无 BOM、LF、TSV）

| 文件 | 列 |
| --- | --- |
| `adjudication-sq<N>.tsv` | `slug`　`key`　`type`　`freq`　`grade`　`translation`　`basis`　`exit`（与 b21 同列同序，不得增减） |
| `concepts-sq<N>.tsv` | `key`　`definition`　`subjectField`　`relatedConcept`　`D_grade`　`anchor` |
| `persons-sq<N>.tsv` | `name`　`translation`　`nationality`　`life`　`basis`　`status` |
| `counts-sq<N>.tsv` | `slug`　`title`　`source_words`　`candidates`　`queue`　`adjudicated`　`new_registered`　`deferred`　`missing_concept`　`from_supplement`　`status`　`evidence` |
| `manifest-draft-sq<N>.json` | 数组，每件一条：`wave`＝"I-c"、`slice`、`slug`、`new_terms`、`merges`、`basis`、`date`＝2026-12-10、`owner`＝"sq<N>"、`outputs` |
| `findings-sq<N>.md` | 待回源／类型纠偏／并键申请／疑似撞形／低 freq 特批／未决，逐条给 slug＋key＋原因 |

`counts-sq<N>.tsv` 的 `status` 取值：`完成`（该件队列已穷尽且入册达上限或无更多合格项）、`部分`（入册达上限但队列有余）、`待补`（因证据不足未能裁定）。`deferred` 为该件未裁定条数（含 triage=deferred 与低于阈）。

## 5 收工自检（写进 findings 末尾）

1. 每件 `adjudicated + deferred + missing_concept` 与 `queue` 闭合；四态求和等于 `candidates` 时给等式。
2. `concepts` 行数 == `new_registered` 行数；`D_grade` 全为 D1/D2。
3. `subjectField` 逐条比对 `subject-fields.json`，自由文本 0。
4. `grade` 只取 `A_direct|B_check|C_deferred|I_person|W_work`；`exit` 只取 `registered|deferred|person_line|work_line|reject_fragment|reject_trunc|verify`。
5. 自报：本片件数、入册条数、deferred 条数、待回源条数，并声明"未写库、未提交"。
