# 子代理切片契约与派发审计（ADR-0153）

本文是子代理只读切片产物的机器契约、派发登记模板与边界审计用法；规则正文在 [06-governance.md](../06-governance.md) §子代理禁用。适用两处常设例外：073-I（AZ 遍历）与 083 J 组（多语种译本对照）。

## 1 通用纪律

* 子代理只写 `state/` 下切片草稿；不得写 `baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`translations/`、`specs/`、`rules/`，不得提交、不得推送、不得再扇出。
* 文件一律 UTF-8 无 BOM、LF 换行；TSV 首行为表头，列序与列数严格等于下文契约，不得增列。
* 每约 40 行或每篇一次原子增量写盘（同目录临时文件＋rename），崩溃后从已落盘内容续做。
* 主代理在复核前运行对应 `sep slice verify-*`；校验失败即整片退回并记对应 `execution-log`。

## 2 AZ 切片（073-I）

### 2.1 目录与文件

目录 `state/<批次>/sq<N>/`（例如 `state/b7/sq1/`），必需六件：

| 文件 | 说明 |
| ---- | ---- |
| `adjudication-sq<N>.tsv` | 逐条裁定 |
| `concepts-sq<N>.tsv` | 概念行草稿 |
| `persons-sq<N>.tsv` | 人名草稿 |
| `counts-sq<N>.tsv` | 逐件计数与闭合 |
| `findings-sq<N>.md` | 发现／未决（非空） |
| `manifest-draft-sq<N>.json` | 切片 manifest 草稿 |

### 2.2 表头与枚举

* `adjudication-sq<N>.tsv`：`slug`　`key`　`type`　`freq`　`grade`　`translation`　`basis`　`exit`。
  * `grade` ∈ `A_direct`／`B_check`／`C_deferred`／`I_person`／`W_work`。
  * `exit` ∈ `registered`／`verify`／`deferred`／`reject_fragment`／`reject_trunc`／`person_line`／`work_line`／`merge_request`。
  * `freq` 为非负整数；`slug`／`key`／`translation`／`basis` 非空；同一片内 `(slug, key)` 不得重复。
* `concepts-sq<N>.tsv`：`key`　`definition`　`subjectField`　`relatedConcept`　`D_grade`　`anchor`。
  * `D_grade` ∈ `D1`／`D2`；`definition` 非空且按 Unicode 字符计 12–80 字；`key`／`anchor` 非空。
  * `subjectField` 必须命中 `tools/data/subject-fields.json` 的 `level1` 或 `level1.level2`。
  * `relatedConcept` 可为空；非空时以 `；` 分隔，每段形如 `上位：<key>`／`下位：<key>`／`关联：<key>`，目标 `<key>` 必须存在于 `baseline/termbase/terms.tbx`。
* `persons-sq<N>.tsv`：`name`　`translation`　`nationality`　`life`　`basis`　`status`，各列非空。
* `counts-sq<N>.tsv`：`slug`　`queue`　`adjudicated`　`new_registered`　`deferred`　`missing_concept`　`status`　`evidence`。
  * 数值列为非负整数；`status` ∈ `完成`／`部分`；`evidence` 非空；`slug` 不重复。
  * 闭合：`deferred = queue − adjudicated`；`adjudicated ≤ queue`；`new_registered ≤ adjudicated`。
  * 与 `adjudication` 对账：按 `slug` 分组行数等于 `adjudicated`；`exit=registered` 的行数等于 `new_registered`；两表 `slug` 集合一致。
  * 若提供 `--input <queue.tsv>`：该队列须含 `slug`／`key` 列，`(slug, key)` 集合与 `adjudication` 完全相等，且每 `slug` 的 `counts.queue` 等于队列行数。

### 2.3 manifest 草稿

`manifest-draft-sq<N>.json` 为 JSON 对象，至少含：

```json
{
  "schema": "sep-cn-az-slice-manifest/1",
  "slice": "sq<N>",
  "adjudication_rows": 200,
  "concepts_rows": 12,
  "persons_rows": 0,
  "counts_rows": 79,
  "slugs": ["…"]
}
```

`adjudication_rows`／`concepts_rows`／`persons_rows`／`counts_rows` 等于对应 TSV 数据行数；`slugs` 等于 `counts` 的 `slug` 集合（升序）。

### 2.4 校验命令

```sh
sep slice verify-az state/b7/sq1 --input state/b7/queue-1.tsv
```

未提供 `--input` 时自动尝试 `<上两级>/queue-<N>.tsv`；不存在则跳过队列覆盖核验（报告注明）。

## 3 XREF 通读切片（083 J 组）

### 3.1 目录与文件

目录 `state/xref-readthrough/<item_id>/`，必需三件：

* `issues.tsv`：表头 `p_id`　`type`　`finding`　`evidence`　`suggestion`　`status`；六列非空；`status` ∈ `open`／`closed`；`p_id` 必须属于该 `item_id` 的段落索引（`baseline/xref/align/para-index-nonzh.jsonl`）；同一 `(p_id, type, finding)` 不得重复。
* `read-through.md`：非空；逐段记录须以 `### <p_id>` 为标题覆盖该条全部段落（集合等于索引 `p_id` 全集）。
* `state.json`：`schema` = `sep-cn-xref-readthrough/2`；`item_id`／`slug`／`reader`／`date` 非空；`verdict` ∈ `ok`／`query`／`changed`；`status` = `complete`；`paras_total` 等于索引段数且 `paras_read = paras_total`；`issues_total` = `issues` = `issues.tsv` 数据行数；`issues_open`／`issues_closed` 分别等于 TSV 对应状态行数且两者之和等于 `issues_total`。

### 3.2 校验命令

```sh
sep slice verify-xref state/xref-readthrough/<item_id> --item-id <item_id>
```

省略 `--item-id` 时从 `state.json` 读取。主代理校验复核后，将三件晋升写入 `baseline/xref/eval/issues/<item_id>.tsv`、`baseline/xref/eval/read-through/<slug>--<lang>.md` 并并账 `read-through.jsonl`／`ref-errata.tsv`。

## 4 派发登记模板

每次派发前在对应 `specs/<NNN>-*/execution-log.md` 追加：

```md
### 子代理派发登记：<批次/用途>（<日期>）

- 批准原句（逐字）：<用户当轮原句>
- 授权类型：当轮／常设（ADR-0136／ADR-0138，ADR-0153）
- 切片清单：<切片 ID>｜输入 <路径>（<行数/段数>）｜输出 <state/路径>
- 允许代理类型：<如 Explore 只读／general-purpose>
- 可写面：<仅列出 state/ 下精确目录>
- 禁止面：baseline/、zh/、en/、html/、tasks/、journal/、translations/、specs/、rules/；不提交、不推送、不再扇出
- 并发策略：不设个数硬上限；资源自适应调度（启动采样、逐步扩容、低内存暂停、熔断续跑）
- 验收命令：<sep slice verify-az|verify-xref 参数>
- 退回标准：契约校验失败、依据不符、禁用通道、机械替换、越界写入、二次退回停用链路
- 复核人：主代理
- 回收记录（完成后补）：行数／段数｜校验结果｜退回行数｜晋升文件
```

## 5 边界审计

派发前与回收后各跑一次：

```sh
sep slice snapshot state/subagent-boundary-before.json
sep slice audit state/subagent-boundary-before.json
```

快照对受保护目录（`baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`translations/`、`specs/`、`rules/`）记录逐文件 SHA-256 与当前 git HEAD；审计重新计算并列出新增、删除、变更；任一差异即判违例（exit 1），除非该差异在主代理派发登记中写明为派发期间主代理自身的操作。无越界即 exit 0。
