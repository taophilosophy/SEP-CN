# 073-I-c 第五轮（b7，triage 批首轮）切片规则

- 仓库根：`C:\Users\ykla\Documents\SEP-CN`
- 背景：c 波 171 件在池中 18,467 条 `status=new`；经 triage 得 13,299 条 `pending-adjudication`。经剔除 100 条已裁定键与 355 条 TBX 已有中文译名的键后，真净待裁 **12,844** 条，按 7 片×200 行分批推进；本批为 **b7**（freq 降序头段 1,400 行，freq 62–516）。
- 本轮 **7 个只读裁定切片**；写库由主代理单线程执行（ADR-0034／ADR-0136）。用户 2026-12-29 批准本轮至多 7 个子代理。

## 1 输入

- `state/b7/queue-<N>.tsv`：本片队列行（列 `slug`／`key`／`type`／`freq`／`files`／`from_supplement`／`in_main`／`state`／`slice`）
- `state/b7/slugs-<N>.txt`：本片涉及件清单
- 源文：`en/c/<slug>.md` 与同目录 `en/c/<slug>.<base>.md`（**`slug` 列已修正为首见 c 波件，可直接拼路径**）；`html/<slug>/` 只读局部
- 已裁键参照（**勿重复登记**）：`specs/073-residual-consolidation/results/az/c/adjudication-b3.tsv`、`adjudication-b4-2026-12-29.tsv`、`adjudication-b5-2026-12-29.tsv`、`adjudication-b6-2026-12-29.tsv`

## 2 判据

1. 队列行逐条给出出口，**不得留空、不得整段一句概括**；本批全部 `freq≥62`，均为高价值候选。
2. **每件本轮入册上限 `cap=4`**（只限 `registered` 名额；`deferred`／`reject_*` 不占名额）。跨片同件共享名额，名额归最早落片：后续片遇同件仍须给出非 `registered` 的明确出口，并在 `basis` 注明“本件 cap 已由 sq<N> 占满”。
   **跨片同键降级须同步 counts**（2026-12-29 补，源自 b3／b4 复核）：若某键已被先登片判 `registered`、本片同一键改判 `deferred`，本片 `counts` 的 `new_registered` **不得计入该行**，并在 `findings` 记“跨片同键降级：<key> 归 sq<N>”。b3／b4 的切片 `counts` 合计比合并台账多 5 条（b3 4／b4 1）即因当时未同步此列。
3. 档位 `A_direct`／`B_check`／`C_deferred`／`I_person`／`W_work`；依据须含理由＋首见（`slug` 或 `slug:行号`）＋凭证；未核证不得写“审定”。
4. 概念行（仅 `registered`）：属＋种差 12–80 字，禁“指…的术语／即…／又称…”，禁含该键译名与循环。
5. `subjectField` 仅取 36 个受控值（`state/ic-b3/subject-fields.txt`）。
6. `relatedConcept` 格式 `上位：X；关联：Y`；目标键须**实存**于 `baseline/termbase/terms.tbx`（含 b3–b6 已写入的 617 条）；≤5；不自造键；**大小写与库内字形一致**（如库内为 `turing machine` 就写小写）。
7. 人名→`person_line`；书名→`work_line`；疑似撞形只记 findings，不并键。
8. 锚点＝首见件 slug；零命中写 `anchor-none`。

## 3 输出（只写 `state/b7/sq<N>/`，UTF-8 无 BOM、**LF**）

| 文件 | 列（**严格按此列数与顺序，不得多列**） |
| --- | --- |
| `adjudication-sq<N>.tsv` | `slug`　`key`　`type`　`freq`　`grade`　`translation`　`basis`　`exit` |
| `concepts-sq<N>.tsv` | `key`　`definition`　`subjectField`　`relatedConcept`　`D_grade`　`anchor` |
| `persons-sq<N>.tsv` | `name`　`translation`　`nationality`　`life`　`basis`　`status` |
| `counts-sq<N>.tsv` | `slug`　`queue`　`adjudicated`　`new_registered`　`deferred`　`missing_concept`　`status`　`evidence` |
| `findings-sq<N>.md` | 待回源／并键申请／疑似撞形／未决 |

- `exit` 词表：`registered`／`verify`／`deferred`／`reject_fragment`／`reject_trunc`／`person_line`／`work_line`／`merge_request`。
- `counts.deferred`＝**未入队余量**（＝`queue − adjudicated`，本片裁尽时为 0）；出口层的 deferred 数写入 `evidence` 文本，不填该列。
- `counts.status`：`完成`（本片该件队列行全部裁定）／`部分`。

## 4 硬边界与交件纪律

- 只写 `state/b7/sq<N>/`；不得写 `baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`specs/`，也不得写其它片目录。
- 不跑 `cargo`／`rustc`，不 git 提交，不再调子代理。
- **增量落盘**：每完成约 40 行覆盖写一次 `adjudication-sq<N>.tsv`（含表头）。禁止攒到最后统一写。
- 交件前自检：列数正确、无 CRLF、无 BOM、无直角引号“”（一律用弯引号 “ ”）、counts 闭合。**历次教训**：sq3／sq4 多带 `slice` 列、sq3 counts 带 CRLF、sq5 关系目标大小写不符——本批一律先自检再交。
- 每片 200 行，**逐行给出口**；若某件 200 行内出现大量同形键，仍逐行写，不得合并。
