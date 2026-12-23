# zh 补充材料补建清单（2026-12-07）

> 生成物：`specs/001-sep-sync-pipeline/bin/backfill_zh_supplements.py` 计算，勿手改。

## 口径

- 目标面：`en/<letter>/<slug>.<part>.md`，`<slug>` 属于 baseline 1875 条主条目，共 545 件；
- H1 取 en 首行，仅将后缀 `（supplement）` 替换为 `（补充材料）`，不做翻译；
- 只建 zh 缺失件，不覆盖既有文件；不建任务账、不入 `zh/SUMMARY.md`。

## 结果

| 项 | 计数 |
| --- | ---: |
| en 补充材料总数 | 545 |
| zh 原已存在（未改动） | 16 |
| 本次新建（仅 H1） | 529 |

明细见 `zh-supplement-backfill-2026-12-07.tsv`（`path / zh_state / h1`）。

## 复现

```bash
python -I specs/001-sep-sync-pipeline/bin/backfill_zh_supplements.py
```
