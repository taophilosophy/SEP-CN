# 073-I-c 第三轮回扫（b5）切片规则

- 仓库根：`C:\Users\ykla\Documents\SEP-CN`
- 背景：b4 后 c 波 144 件完成／27 件仍“部分”。按 `i-az-sweep.md` §10.1，波闭合要求“入队者 0 未判”。本轮把 b4 后仍余的 2,004 行余量（19 件）按片均分，单轮裁尽；`carnap` 余量 999 行单件过大，本片配额 240 行，余下并入下一轮。
- 本轮 5 个子代理，互不重叠；仍为**只读裁定**，写库由主代理单线程。

## 1 输入

- 各片清单 `state/b5/slugs-<N>.txt`、队列 `state/b5/queue-<N>.tsv`（主代理已切好，逐行含 slug／key／type／freq／files 等）。
- 英文源文 `en/c/<slug>.md` 与 `en/c/<slug>.<base>.md`；`html/<slug>/` 只读局部。
- 已裁键参照：`specs/073-residual-consolidation/results/az/c/adjudication-b3.tsv`、`adjudication-b4-2026-12-29.tsv`（**勿重复登记**）。

## 2 判据（沿用 b4 BRIEF §2）

1. `termhood_ok` 且（`freq≥5` 或 `files≥2`）者逐条裁定；其余 `triage=deferred` 并计数。
2. 每件本轮入册上限 `cap=4`（carnap 同）。
3. 档位 `A_direct`／`B_check`／`C_deferred`／`I_person`／`W_work`；依据须含理由＋首见 slug＋凭证；未核证不得写“审定”。
4. 概念行：属＋种差 12–80 字，禁“指…的术语／即…／又称…”，禁含该键译名，禁循环；D1／D2 才写。
5. `subjectField` 只取 36 个受控值（`state/ic-b3/subject-fields.txt`）。
6. `relatedConcept` 格式 `上位：X；关联：Y`；目标键须实存于 `baseline/termbase/terms.tbx`（**含 b3／b4 已写入的 560 条**）；≤5。
7. 人名／书名分流；禁 GND 批量。
8. 锚点＝首见件 slug；零命中写 `anchor-none`。

## 3 输出（只写 `state/b5/sq<N>/`，UTF-8 无 BOM、LF）

| 文件 | 列 |
| --- | --- |
| `adjudication-sq<N>.tsv` | `slug`　`key`　`type`　`freq`　`grade`　`translation`　`basis`　`exit` |
| `concepts-sq<N>.tsv` | `key`　`definition`　`subjectField`　`relatedConcept`　`D_grade`　`anchor` |
| `persons-sq<N>.tsv` | `name`　`translation`　`nationality`　`life`　`basis`　`status` |
| `counts-sq<N>.tsv` | `slug`　`queue`　`adjudicated`　`new_registered`　`deferred`　`missing_concept`　`status`　`evidence` |
| `findings-sq<N>.md` | 待回源／并键申请／疑似撞形／未决 |

`exit` 词表：`registered`／`verify`／`deferred`／`reject_fragment`／`reject_trunc`／`person_line`／`work_line`／`merge_request`。
`counts` 的 `status`：`完成`（该件本片队列已裁尽且无余量）／`部分`（本片裁尽但件仍有余量）／`待补`。

## 4 硬边界

- 只写 `state/b5/sq<N>/`；不得写 `baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`specs/`、`state/ic-b*`。
- 不跑 `cargo`／`rustc`，不提交，不调子代理。
- 大件（carnap 240 行）须增量落盘：每完成 40 行即追加写入，防中断丢件。
