# I-c 第二批并行裁定简报（b2／六片共用契约）

本批为 073-I-c 第二批并行「只读裁定」，覆盖 `c` 波剩余全部 166 件（每件至少过一次）。写库仍由主代理串行执行。

## 0 硬边界（违反即作废，整片不计）

- 只读仓；**禁止**写 `baseline/`、`zh/`、`en/`、`html/`、`tasks/term-pool.json`、`tasks/manifests/`；禁止 `git add/commit/push`。
- **禁止**任何写库命令：`sep termbase set|add|merge|render|import|export`。
- **禁止**运行 `sep termbase audit`——它会改写 `specs/058-term-full-reextraction/results/term-pairing-warnings.txt`（越界产物，本批已两次回退）。
- 只读查询限：`sep --json check terms`、`sep --json termbase relations`、`sep --json termbase coverage`、`sep termbase query --exists`。
- **禁止**调用子代理（不得再扇出）；**禁止**批量替换；**禁止**凑数。
- 输出只写自己的目录 `results/az/c/slices/b2/sq<N>/`。

## 1 必读

1. `AGENTS.md`、`rules/08-intent-first.md`、`rules/03-terminology.md`。
2. `specs/073-residual-consolidation/i-az-sweep.md` §5–§7、§10（波完成判据与并行授权）。
3. `tools/data/subject-fields.json`（`subjectField` 唯一取值表）。
4. 本批第一批成品的体例样例：`results/az/c/slices/sq3/adjudication-sq3.tsv`、`results/az/c/slices/sq3/concepts-sq3.tsv`。

## 2 输入

- `results/az/c/slices/b2/slice-<N>.tsv`：本片件清单（`cap` 列＝**3**）。
- `results/az/c/slices/b2/slice-<N>-candidates.tsv`：候选摘表（已剔除**当前** TBX 已登记键，每件按 freq 降序取前 30 行）。
- 语境需要时读 `en/<letter>/<slug>.md` 局部；补充页 `en/<letter>/<slug>.<base>.md`。

## 3 判据（沿用第一批，三点变化）

1. **每件入册上限＝3**（本批硬约束）。够不上即 deferred，不凑数；已登记键不得重复登记。
2. **档位**：`A_direct`＝无歧义直译（可指既有 zh 译／权威辞书）；`B_check`＝需联网核证或多译法择一，依据须留检索日期与来源名；`C_deferred`＝非术语；`I_person`／`W_work` 分流人名与书名。
3. **概念行**：属＋种差，12–80 字；禁“指…的术语／即…／又称…”；禁含该键译名；禁循环；D1／D2 才写。
4. **`subjectField`**：只取受控表 canonical 值（`一级域.二级域`）。
5. **`relatedConcept`**：格式统一 `上位：X；关联：Y`（全角冒号＋分号，多个目标各起一句，不用逗号连缀）；目标键须存在于 `baseline/termbase/terms.tbx`（可 grep 核）；≤5 条；无可靠关系留空。
6. **多义**：三证（语境／域／译法）齐才分行；缺一即并键申请交主代理；撞形只标“疑似”。
7. **人名**：稳定身份＋可区分；仅出现一次不入表；禁批量。
8. **锚点**：首见件 slug；补充页用 `<slug>.<base>`；零命中写 `anchor-none`，不猜。

## 4 输出（只写 `b2/sq<N>/`，UTF-8 无 BOM、LF、TSV）

| 文件 | 列 |
| --- | --- |
| `adjudication-sq<N>.tsv` | `slug`　`key`　`type`　`freq`　`grade`　`translation`　`basis`　`exit` |
| `concepts-sq<N>.tsv` | `key`　`definition`　`subjectField`　`relatedConcept`　`D_grade`　`anchor` |
| `persons-sq<N>.tsv` | `name`　`translation`　`nationality`　`life`　`basis`　`status` |
| `counts-sq<N>.tsv` | `slug`　`title`　`source_words`　`candidates`　`queue`　`adjudicated`　`new_registered`　`deferred`　`missing_concept`　`from_supplement`　`status`　`evidence` |
| `manifest-draft-sq<N>.json` | 数组：`wave`="I-c-b2"、`slice`、`slug`、`new_terms`、`merges`、`basis`、`date`="2026-12-10"、`owner`="sq<N>" |
| `findings-sq<N>.md` | 待回源／类型纠偏／并键申请／疑似撞形／低 freq 特批／未决 |

`counts` 的 `status`：`完成`（该件队列已穷尽或已无合格项）／`部分`（达 cap 而队列有余）／`待补`（证据不足未裁定）。

## 5 收工自检

1. `adjudicated + deferred + missing_concept == queue` 逐件闭合。
2. `concepts` 行数 == `new_registered` 行数；`D_grade` ∈ {D1,D2}。
3. `subjectField` 全命中受控表；`grade`／`exit` 取值合规。
4. 自跑 `python specs/073-residual-consolidation/bin/azc_slice_validate.py --slices specs/073-residual-consolidation/results/az/c/slices/b2 sq<N>`，须 `TOTAL problems = 0`。
5. 自报：件数、入册、deferred、待回源，并声明“未写库、未提交、未跑 audit”。
