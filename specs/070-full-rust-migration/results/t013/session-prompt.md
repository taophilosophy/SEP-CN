# T013 组会话开工提示（复制给新会话）

你是独立会话，不是子代理；不调用 `Agent`／`Task`，不把工作再派发。你只经 `origin/main` 与其他会话同步。仓库：`C:\Users\ykla\Documents\SEP-CN`。

## 任务

执行 070 T013（G14 源审计噪声全量普查，组 070-T013-AZ）中的一个字母组。共 26 组 A–Z；数字开头的 `18thGerman-preKant` 并入 A 组（A 共 161 件）。先读：

1. `specs/070-full-rust-migration/results/t013/protocol.md`
2. `rules/11` §5.3 与 `rules/adr/0105-源审计候选定性豁免清单与变更程序.md`
3. `rules/04` 的 ex-04 条

## 开工步骤

```bash
git fetch origin
python tools/sync_guard.py pull
```

列出未认领组：

```bash
python -c "import json,os;d=json.load(open('specs/070-full-rust-migration/results/t013/groups.json'));print([g['group'] for g in d['groups'] if not os.path.exists('specs/070-full-rust-migration/results/t013/claims/%s.json'%g['group'])])"
```

选一个组（建议先领大组 A／C／P／S／L／M，或你指定的组），按协议 §1 建 `claims/<组>.json`，只提交该文件并推送。若推送被拒，先 `sync_guard pull`；若该组 claim 已出现，换组。

## 作业

按协议 §3：

1. 从 `groups.json` 取本组全部 slug。
2. 跑 `python tools/en_source_audit.py --out specs/070-full-rust-migration/results/t013/raw/<组>.json <slug...>`；核对件数。
3. 逐条定性 `warn`：`false_positive`（填 A–E 类）／`true_defect`／`pending`；`hard` 单列并标 `escalate`。
4. 写 `results/t013/<组>.json`、`results/t013/<组>.md`；跑 `python specs/070-full-rust-migration/bin/t013_check.py specs/070-full-rust-migration/results/t013/<组>.json` 通过后，更新 claim 为 `done`。
5. 提交本组四个文件并推送；提交信息 `070 T013-<组>：...`。

## 边界

- 只写 `specs/070-full-rust-migration/results/t013/` 下本组的 `raw/<组>.json`、`<组>.json`、`<组>.md`、`claims/<组>.json`。
- 不改 `html/`、`en/`、`zh/`、`baseline/en-errata/`、`baseline/en-patches/`、`rules/`、`tools/`、`groups.json`、`summary.md`、其他组文件。
- 真缺陷只记录，不改勘误表／补丁池；由主会话统一路由。
- 不跑 `--all`、不跑 `--net`；不用估计值填 totals。
- 完成后向主会话报告：组、件数、候选数、真缺陷／误报／待考、推送 commit。
