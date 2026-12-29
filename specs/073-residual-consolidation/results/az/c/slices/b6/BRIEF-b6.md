# 073-I-c 第四轮回扫（b6）切片规则

- 仓库根：`C:\Users\ykla\Documents\SEP-CN`
- 背景：b5 后 c 波 19 件中 12 件完成、7 件仍有余量（合计 **1,413 行**：carnap 756／chaos 244／church 207／chance-randomness 156／consciousness-temporal 26／common-knowledge 22／counterfactuals 2）。按 `i-az-sweep.md` §10.1，波完成要求「入队者 0 未判」，须把余量裁尽。
- 本轮 5 个子代理，**只读裁定**；写库由主代理单线程。

## 1 输入

- `state/b6/queue-<N>.tsv`：本片队列行（含 slug／key／type／freq／files）。
- `state/b6/slugs-<N>.txt`：本片涉及件清单。
- 源文：`en/c/<slug>.md` 与 `en/c/<slug>.<base>.md`；`html/<slug>/` 只读局部。
- 已裁键参照（**勿重复登记**）：`specs/073-residual-consolidation/results/az/c/adjudication-b3.tsv`、`adjudication-b4-2026-12-29.tsv`、`adjudication-b5-2026-12-29.tsv`。

## 2 判据（沿用 b5）

1. `termhood_ok` 且（`freq≥5` 或 `files≥2`）者逐条裁定；余者 `deferred` 并计数。**本片队列行必须全部给出出口，不得留空。**
2. **每件每轮入册上限 `cap=4`；同一件若跨多片（carnap 分成三段跨 sq1–sq3），各片共享这 4 个名额**——先落片的登记，后续片遇同件只判 `deferred`／`reject_*` 并注明「本件 cap 已由 sqX 占满」。
3. 档位 `A_direct`／`B_check`／`C_deferred`／`I_person`／`W_work`；依据须含理由＋首见 slug（或 `slug:行号`）＋凭证；未核证不得写“审定”。
4. 概念行：属＋种差 12–80 字，禁“指…的术语／即…／又称…”，禁含该键译名，禁循环；仅 `registered` 写。
5. `subjectField` 只取 36 个受控值（`state/ic-b3/subject-fields.txt`）。
6. `relatedConcept` 格式 `上位：X；关联：Y`；目标键须实存于 `baseline/termbase/terms.tbx`（**含 b3／b4／b5 已写入的 598 条**）；≤5 项；不自造键。
7. 人名→`person_line`，书名→`work_line`；疑似撞形只记 findings，不并键。
8. 锚点＝首见件 slug；零命中写 `anchor-none`。

## 3 输出（只写 `state/b6/sq<N>/`，UTF-8 无 BOM、LF）

| 文件 | 列 |
| --- | --- |
| `adjudication-sq<N>.tsv` | `slug`　`key`　`type`　`freq`　`grade`　`translation`　`basis`　`exit` |
| `concepts-sq<N>.tsv` | `key`　`definition`　`subjectField`　`relatedConcept`　`D_grade`　`anchor` |
| `persons-sq<N>.tsv` | `name`　`translation`　`nationality`　`life`　`basis`　`status` |
| `counts-sq<N>.tsv` | `slug`　`queue`　`adjudicated`　`new_registered`　`deferred`　`missing_concept`　`status`　`evidence` |
| `findings-sq<N>.md` | 待回源／并键申请／疑似撞形／未决 |

`exit` 词表：`registered`／`verify`／`deferred`／`reject_fragment`／`reject_trunc`／`person_line`／`work_line`／`merge_request`。
`counts` 的 `deferred`＝**未入队余量**（＝`queue − adjudicated`，本片裁尽时为 0）；出口层的 deferred 数写入 `evidence` 文本，不填该列。
`counts` 的 `status`：`完成`（本片该件队列行全部裁定）／`部分`（仍有未入队余量）。

## 4 硬边界

- 只写 `state/b6/sq<N>/`；不得写 `baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`specs/`、`state/ic-b*`、`state/b5`。
- 不跑 `cargo`／`rustc`，不 git 提交，不再调子代理。
- **增量落盘**：每完成约 40 行即把当前结果写入 `adjudication-sq<N>.tsv`（含表头），不得攒到最后统一写盘。
- 件级余量大的（carnap／chaos／church／chance-randomness）必须逐行给出出口，不得以「泛称／片段」一句话概括整段。
