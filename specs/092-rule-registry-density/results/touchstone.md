# 092 试金石结果（2027-01-01）

工具：`sep check density`（`sep-core` debug 构建，`sep-core/target/debug/sep.exe`）；只读、info-only、退出码 0。

## 样本与数字

| 样本 | 角色 | dash2 | dash1 | han | per_1000 | yige | yige_per_1000 | over_threshold |
| ---- | ---- | ----- | ----- | --- | -------- | ---- | ------------- | -------------- |
| `zh/a/action.md` | 主样本 1 | 54 | 9 | 32007 | 1.97 | 103 | 3.22 | 否 |
| `zh/h/habermas.md` | 主样本 2 | 47 | 11 | 40912 | 1.42 | 71 | 1.74 | 否 |
| `zh/i/imprecise-probabilities.md` | 主样本 3 | 40 | 3 | 19001 | 2.26 | 72 | 3.79 | 否 |
| `zh/qian-yan/ri-zhi-yu-bian-ji-gui-hua-1.md` | 边界样本 | 31 | 3 | 4951 | 6.87 | 2 | 0.40 | 是（仅候选） |

阈值取自规则登记册：`registry_found=true`、`rule=punct.dash.density`、`threshold=6.0`、`metric=dash_per_1000`、`mode=info-only`。

## 复核

1. 四件样本数字与 Python `dash_scan` 口径独立复算逐项一致（`dash2`／`dash1`／`han`／`per_1k`）。
2. 三件主样本均低于 6/千字复核线，`over_threshold=false`，无候选；与 SEP-CN 既有基线（约 1.2–2.3/千字）一致，无误报。
3. 边界样本 `ri-zhi-yu-bian-ji-gui-hua-1` 密度 6.87/千字，被列为候选但退出码仍为 0；依 `rules/02-style.md` 由人审语义判断，不自动改写、不判错。
4. `sep check density --all --json`：扫描 `zh/` 下 2436 件（排除 5 个生成物）；候选 1 件（即边界样本）；退出码 0。
5. `--min-han` 默认 500，避免极短子文档的高密度噪声；五件生成物（SUMMARY、mu-lu-s、shu-yu-biao、ren-ming-biao、PROGRESS）不参与 `--all` 候选。

## 结论

试金石通过。该命令保持 info-only，不接入 `sep check --all` 与 `--list-gates`／CI 矩阵；语义判定与修复方式仍按 `rules/02-style.md` 与 ADR-0033。若日后要把密度线升为门禁，须另立 ADR 并再过 ≥3 件试金石。
