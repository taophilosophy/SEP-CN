# 073-I-c 恢复批（b3）只读裁定切片规则

- 仓库根：`C:\Users\ykla\Documents\SEP-CN`
- 本轮用户已批准至多 5 个子代理；每个代理只负责自己切片（sq1–sq5），互不重叠。
- 本批为 **073-I-c 恢复批**：b2 之后 148 件未完成，切 5 片并行只读裁定；写库仍由主代理单线程执行。

## 1 必读（按序，只读）

1. `specs/073-residual-consolidation/i-az-sweep.md` §5（六步）、§6（概念／锚点／人名）、§7（输出契约）、§10（波完成判据与并行授权）。
2. `specs/073-residual-consolidation/results/az/c/slices/b2/BRIEF-b2.md`（本批沿用其判据与输出列，唯 `cap` 改 4）。
3. `rules/03-terminology.md`（正反误用手册、ADR-0087／0088／0090 引证规则）。
4. `tools/data/subject-fields.json`（`subjectField` 唯一取值表；本批导出副本 `state/ic-b3/subject-fields.txt`，36 个二级域）。
5. 体例样例：`specs/073-residual-consolidation/results/az/c/slices/b2/sq1/adjudication-sq1.tsv`、`.../sq2/adjudication-sq2.tsv`、对应 `concepts-sq*.tsv`。

## 2 输入（全部现成，不需自己重建）

- `state/ic-b3/slugs-<N>.txt`：本片 slug 清单。
- `state/ic-b3/slice-<N>.tsv`：本片件台账（slug／candidates／freq 分布／四态／原 status）。
- `state/ic-b3/cand-<N>.tsv`：本片全候选三源表（slug／key／type／freq／files／from_supplement／in_main／state／variant_of／form）。
- `state/ic-b3/queue-<N>.tsv`：本片**裁定队列**（每件按 freq 取前 12 行，已滤 `state ∈ {new,pool_unjudged}` 且 `freq≥5 或 files≥2`）。
- 英文源文：`en/c/<slug>.md`；补充页 `en/c/<slug>.<base>.md`；HTML 包 `html/<slug>/`。**只读局部**，禁止整库载入。

## 3 裁定判据（用户已裁；照此执行）

1. **入队**：`termhood_ok` 为真且（`freq≥5` 或跨件 `files≥2`）；其余显式 `triage=deferred` 并计数（`counts` 行的 `deferred` 列）。
2. **每件入册上限 `cap=4`**（本批硬约束）。够不上即 deferred，不凑数；已登记键不得重复。
3. **档位**：`A_direct`（学界通行直译，可指既有 zh 译／权威辞书）；`B_check`（需联网核证／多译法择一／存疑，须留检索日期与来源名）；`C_deferred`（非术语：泛称／片段／截断／书目／人名）；`I_person`（实为人名）／`W_work`（书名篇名）分流。
4. **依据**：写清“判定理由＋首见 slug＋凭证”。未核证不得写“审定”（ADR-0088／0090：审定／GB 引用须配对、库名如实）。证据不足写“待回源”并 exit=`verify`。
5. **多义**：三证（语境／域／译法）齐才分行；缺一即并键申请（交主代理执行）；撞形只标“疑似”，不自行并键。
6. **概念行**：属＋种差，12–80 字；禁“指…的术语／即…／又称…”；禁含该键译名；禁循环；D1／D2 才写，D3 不写。
7. **`subjectField`**：只取 `state/ic-b3/subject-fields.txt` 的 36 个值之一（`一级域.二级域`），自由文本 0。
8. **`relatedConcept`**：格式 `上位：X；关联：Y`（全角冒号＋分号；多条各起一句）；目标键须存在于 `baseline/termbase/terms.tbx`（可 grep 核）；≤5；无可靠关系留空。
9. **人名**：稳定身份＋可区分；仅一次出现不入表；禁 GND／Wikidata 批量。
10. **锚点**：`anchor` 列写首见件 slug（补充页 `<slug>.<base>`）；零命中写 `anchor-none`，不猜。

## 4 输出（只写 `state/ic-b3/sq<N>/`，UTF-8 无 BOM、LF、TSV）

| 文件 | 列 |
| --- | --- |
| `adjudication-sq<N>.tsv` | `slug`　`key`　`type`　`freq`　`grade`　`translation`　`basis`　`exit` |
| `concepts-sq<N>.tsv` | `key`　`definition`　`subjectField`　`relatedConcept`　`D_grade`　`anchor` |
| `persons-sq<N>.tsv` | `name`　`translation`　`nationality`　`life`　`basis`　`status` |
| `counts-sq<N>.tsv` | `slug`　`title`　`source_words`　`candidates`　`queue`　`adjudicated`　`new_registered`　`deferred`　`missing_concept`　`from_supplement`　`status`　`evidence` |
| `findings-sq<N>.md` | 待回源／类型纠偏／并键申请／疑似撞形／低 freq 特批／未决 |

`exit` 取值：`registered`（新登记，须有概念行）／`verify`（待回源）／`deferred`（留池）／`reject_fragment`／`person_line`／`work_line`／`merge_request`。
`counts` 的 `status`：`完成`（该件队列已穷尽或已无合格项）／`部分`（达 cap 而队列有余）／`待补`（证据不足未裁定）。

## 5 硬性边界

- 只写 `state/ic-b3/sq<N>/`；**不得**写 `baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`specs/`。
- 不得调用 `sep termbase` 任何**写**命令（add／set／merge／rename／deprecate／withdraw）；只可读 `sep termbase`／`grep`／`rg` 核对键存在性。
- 不得运行 `cargo`／`rustc`；不得提交；不得再调子代理。
- 中文引号只用“”，禁直角引号。TSV 内不得含制表符与换行；`basis` 内不得含竖线（`|`）与制表符。
- 不得整库载入上下文：`en/c/*.md` 只读本片 slug 相关局部。

## 6 完成与回执

- 逐片写 `state/ic-b3/sq<N>/findings-sq<N>.md`（列明：本片件数、队列行数、裁定行数、registered／verify／deferred 计数、并键申请、疑似撞形、未决）。
- 最终回复一段摘要：件数、裁定行数、registered 数、概念行数、待主代理事项。
