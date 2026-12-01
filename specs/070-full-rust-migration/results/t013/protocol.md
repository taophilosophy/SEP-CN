# T013 G14 源审计噪声全量普查：并行执行协议

- 卡：`specs/070-full-rust-migration` T013；来源 064 G14
- 组名：**070-T013-AZ**；`T013-0` 为前置与收口组（主会话）
- 裁定：用户 2026-12-01“全量，全部”，不抽样
- 范围：1873 件 SEP 词条，26 组＝A–Z；数字开头的 `18thGerman-preKant` 并入 A 组（A 共 161 件）
- 性质：人工逐条定性 `en_source_audit` 的 typo 候选；**不改 `html/`、`en/`、`zh/`、勘误表、补丁池**
- 并行：每个独立会话认领一组或多组；会话之间只经 `origin/main` 同步，不互相派发、不调用子代理（ADR-0034）

## 1 组与认领

组清单与每件 slug 见 `groups.json`（schema `sep-cn-t013-groups/1`，total 1873）。组规模：

| 组 | 件数 | 组 | 件数 | 组 | 件数 |
| ---- | ----: | ---- | ----: | ---- | ----: |
| A | 161 | J | 38 | S | 160 |
| B | 63 | K | 36 | T | 69 |
| C | 171 | L | 144 | U | 4 |
| D | 92 | M | 139 | V | 15 |
| E | 99 | N | 50 | W | 36 |
| F | 96 | O | 21 | X | 3 |
| G | 49 | P | 164 | Y | 2 |
| H | 61 | Q | 33 | Z | 6 |
| I | 76 | R | 85 | — | — |

认领用 Git 做乐观锁：`claims/<组>.json` 不存在即可认领；已存在即已被认领或已完成。

```json
{
 "schema": "sep-cn-t013-claim/1",
 "group": "A",
 "session": "pc6-c-s3-20261201",
 "state": "claimed",
 "claimed_at": "2026-12-01T08:00:00Z",
 "updated_at": "2026-12-01T08:00:00Z",
 "report_md": "specs/070-full-rust-migration/results/t013/A.md",
 "report_json": "specs/070-full-rust-migration/results/t013/A.json",
 "raw": "specs/070-full-rust-migration/results/t013/raw/A.json",
 "counts": null
}
```

- 会话名按 `rules/06`：机器前缀（`pc6`／`pc4`）＋会话名＋日期；当场用 `ipconfig` 取 IPv4 判定。
- 认领步骤：`sync_guard pull` → 确认 `claims/<组>.json` 不存在 → 写 claim → 只提交 claim → 推送。
- 推送被拒：先 `python tools/sync_guard.py pull`；若该组 claim 已出现，改认领其他组；否则重推。**禁 force**。

## 2 开工必读

1. `rules/11` §5.3（A–E 豁免清单）与 `rules/adr/0105-源审计候选定性豁免清单与变更程序.md`
2. `rules/04` 的 ex-04 源审计条
3. 本协议与 `groups.json`
4. `schema.json` 与 `bin/t013_check.py`（台账机检）

## 3 单组作业

### 3.1 取本组 slug

```bash
python -c "import json;d=json.load(open('specs/070-full-rust-migration/results/t013/groups.json'));print(' '.join(next(g['slugs'] for g in d['groups'] if g['group']=='A')))"
```

### 3.2 跑源审计（离线，不加 `--net`）

```bash
python tools/en_source_audit.py --out specs/070-full-rust-migration/results/t013/raw/A.json <本组全部 slug>
```

- 输出结构：`{"checked_at": "...", "reports": [{"slug": "...", "hard": [...], "warn": [...]}]}`
- `warn` 即 typo 候选：字段 `kind`／`token`／`ctx`／`cls`。
- `hard` 是硬问题，不在“噪声率”口径内；逐条记下并标 `escalate`，交主会话处置。
- 若审计器对该组某件报 `errors`（如缺 `html/<slug>/index.html`），不得跳过：记入台账 `hard`／`escalate` 并在报告中单列，交主会话判定。
- 一件也不要漏：跑完核对 `reports` 件数＝本组 `count`。
- 若本组 slug 过多导致命令行超长，可拆成 2–4 批分别 `--out`，再把 `reports` 数组合并成一个 `raw/<组>.json`；不得漏件或重复计数。

### 3.3 逐条定性

对每个 `warn`：

| 判定 | 含义 | 记录 |
| ---- | ---- | ---- |
| `false_positive` | 按 A–E 判为误报 | 必填 `exempt_class`（A／B／C／D／E）与理由 |
| `true_defect` | 真缺陷 | 必填理由与证据；**只记录，不改勘误表／补丁池** |
| `pending` | 无法判定 | 必填待查事项；不得用“大概”结案 |

A–E 口径以 `rules/11` §5.3 为准：A 存档与 URL 片段；B 年代与数字缩写；C 标题接正文（回原文确认，多判误报）；D 标点连串（真候选）；E 外链失效（只登记，不改正文）。`ctx` 是截断上下文，必要时打开 `html/<slug>/index.html` 或 `en/<字母>/<slug>.md` 看全文；**只读**。

### 3.4 产出

以下路径均相对仓库根：

1. `specs/070-full-rust-migration/results/t013/raw/<组>.json`：审计器原始输出。
2. `specs/070-full-rust-migration/results/t013/<组>.json`：定性台账，schema `sep-cn-t013/1`。
3. `specs/070-full-rust-migration/results/t013/<组>.md`：人读报告，含总览与逐条表。
4. `specs/070-full-rust-migration/results/t013/claims/<组>.json`：`state=done`，填 `counts` 与报告路径。

台账 JSON 结构：

```json
{
 "schema": "sep-cn-t013/1",
 "group": "A",
 "session": "pc6-c-s3-20261201",
 "generated_at": "2026-12-01T09:00:00Z",
 "source_audit": "specs/070-full-rust-migration/results/t013/raw/A.json",
 "entries": [
  {
   "slug": "action",
   "candidate_count": 1,
   "hard": [],
   "candidates": [
    {
     "kind": "punct_run",
     "token": ",,",
     "ctx": "……",
     "verdict": "false_positive",
     "exempt_class": "D",
     "reason": "原文为引文内标点连串，非 typo",
     "evidence": "html/a/action/index.html"
    }
   ]
  }
 ],
 "totals": {
  "entries": 160,
  "candidates": 1,
  "true_defect": 0,
  "false_positive": 1,
  "pending": 0,
  "by_kind": {"punct_run": 1}
 }
}
```

- `entries` 必须覆盖本组全部 slug；无候选的件写 `candidate_count: 0`、`candidates: []`。
- `totals.entries`＝组 `count`；`candidates`＝`true_defect＋false_positive＋pending`；`by_kind` 按键计数。
- 判定字段只允许上述三值；`exempt_class` 只允许 A–E（`true_defect`／`pending` 可为 `null`）。
- 机器可读 schema：`schema.json`；提交前跑 `python specs/070-full-rust-migration/bin/t013_check.py <组>.json`，通过再推送。

Markdown 报告最低内容：

```markdown
# T013 A 组报告

- 会话：… ｜ 时间：… ｜ 来源：raw/A.json
- 总览：160 件，候选 N，真缺陷 x／误报 y／待考 z

| slug | kind | token | 判定 | 类 | 理由 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| action | punct_run | ,, | 误报 | D | 引文内标点连串 |
```

### 3.5 收口

先跑校验器，`[OK]` 后再提交：

```bash
python specs/070-full-rust-migration/bin/t013_check.py specs/070-full-rust-migration/results/t013/A.json
```

```bash
git add specs/070-full-rust-migration/results/t013/raw/A.json \
        specs/070-full-rust-migration/results/t013/A.json \
        specs/070-full-rust-migration/results/t013/A.md \
        specs/070-full-rust-migration/results/t013/claims/A.json
git commit -m "070 T013-A：源审计候选定性（N 件／候选 M）"
git push origin main
```

- 只提交本组四个文件；不改 `groups.json`、`summary.md`、其他组文件。
- 推前落后先 `sync_guard pull`；被拒重跑再推；禁 force。

## 4 主会话收口（T013-0）

1. 前置已于 2026-12-01 通过（工具、规则、分组、样本 schema；见 `T013-0.md` §6）；以下为收口步骤。
2. 检查 26 份 `claims/*.json` 均为 `done` 且四件产物齐全。
3. 按组汇总：件数、候选数、真缺陷／误报／待考、按 kind 分布、全库误报率。
4. 真缺陷统一路由：文字层入全局勘误表（ADR-0076），格式层入补丁池（ADR-0085）；**组会话不得自行改表**。
5. 更新 `summary.md` 与 070 T013；全部组完成后才勾选 T013。
6. 认领超过 72 小时无更新：主会话可在 claim 记 `released` 并放回，须写明时间与理由。

## 5 禁止事项

- 不调用子代理、不把本组工作再派发（ADR-0034）。
- 不改 `html/`、`en/`、`zh/`、`baseline/en-errata/`、`baseline/en-patches/`。
- 不跑 `--all` 重复全库；不跑 `--net` 扩大范围。
- 不改 `rules/`、`tools/`、`groups.json`、其他组的 claim／报告。
- 不把 `pending` 当误报，不用估计值填 `totals`。
