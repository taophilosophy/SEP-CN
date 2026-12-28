# 073-I-c 第二轮回扫（b4）切片规则

- 仓库根：`C:\Users\ykla\Documents\SEP-CN`
- 背景：b3 已把 c 波 148 件各取队列前 12 行裁定、写库 322 条；88 件记“部分”（队列达 cap 而候选有余）。按 `i-az-sweep.md` §10.1，波闭合要求“入队者 0 未判”，故须回扫余量。
- 本轮 5 个子代理，互不重叠；仍为**只读裁定**，写库由主代理单线程。

## 1 输入（现成）

- `state/ic-b3/round2-queue.json`：全量余量（3,835 行／88 件），字段 slug／key／type／freq／files／sup／main／state／slice。
- 各片清单 `state/ic-b4/slugs-<N>.txt` 与 `state/ic-b4/queue-<N>.tsv`（主代理已按负载切分）。
- 英文源文 `en/c/<slug>.md` 与 `en/c/<slug>.<base>.md`；`html/<slug>/` 只读局部。
- 参考 b3 已裁定同件条目：`specs/073-residual-consolidation/results/az/c/slices/b3/sq<N>/adjudication-sq<N>.tsv`（**勿重复登记已裁键**）。

## 2 判据（沿用 b3 BRIEF §3，仅上限改 4／件）

1. `termhood_ok` 且（`freq≥5` 或 `files≥2`）者逐条裁定；其余 `triage=deferred` 并计数。
2. **每件本轮入册上限 `cap=4`**。
3. 档位 `A_direct`／`B_check`／`C_deferred`／`I_person`／`W_work`；依据须含理由＋首见 slug＋凭证；未核证不得写“审定”。
4. 概念行：属＋种差 12–80 字，禁“指…的术语／即…／又称…”，禁含该键译名，禁循环；D1／D2 才写。
5. `subjectField` 只取 36 个受控值（`state/ic-b3/subject-fields.txt`）。
6. `relatedConcept` 格式 `上位：X；关联：Y`；目标键须实存于 `baseline/termbase/terms.tbx`（**含 b3 已写入的 322 条**）；≤5。
7. 人名／书名分流；禁 GND 批量。
8. 锚点＝首见件 slug；零命中写 `anchor-none`。

## 3 输出（只写 `state/ic-b4/sq<N>/`，UTF-8 无 BOM、LF）

| 文件 | 列 |
| --- | --- |
| `adjudication-sq<N>.tsv` | `slug`　`key`　`type`　`freq`　`grade`　`translation`　`basis`　`exit` |
| `concepts-sq<N>.tsv` | `key`　`definition`　`subjectField`　`relatedConcept`　`D_grade`　`anchor` |
| `persons-sq<N>.tsv` | `name`　`translation`　`nationality`　`life`　`basis`　`status` |
| `counts-sq<N>.tsv` | `slug`　`queue`　`adjudicated`　`new_registered`　`deferred`　`missing_concept`　`status`　`evidence` |
| `findings-sq<N>.md` | 待回源／并键申请／疑似撞形／未决 |

`exit` 词表（与 b3 一致）：`registered`／`verify`／`deferred`／`reject_fragment`／`reject_trunc`／`person_line`／`work_line`／`merge_request`。
`counts` 的 `status`：`完成`（该件余量已裁尽）／`部分`（本轮又达 cap 且余量仍在）／`待补`。

## 4 硬边界

- 只写 `state/ic-b4/sq<N>/`；不得写 `baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`specs/`、`state/ic-b3/`。
- 不得调用 `sep termbase` 写命令；可读命令／grep 核键。
- 不跑 cargo／rustc；不提交；不再调子代理。
- 中文引号只用“”，TSV 内不得含制表符／换行／竖线。
- 已裁键（含 b3 全部 1,450 行）不得重复裁定；发现重复请标 `already_adjudicated`。
