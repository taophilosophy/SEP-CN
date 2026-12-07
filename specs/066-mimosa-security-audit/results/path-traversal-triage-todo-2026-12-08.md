# Mimosa 路径穿越 triage 待办账（2026-12-08）

> 生成物：`script/gen_path_traversal_todo.py`（本地一次性脚本）从最新深扫落账，勿手改。
> 扫描：`scan-2026-12-07T17-04-21.005Z-fd488b11b414`（深扫，focusFiles 见 specs/066 记录）。
> 既有处置账：`findings-triage.csv`（按 path+line 关联，仅作参考，不改变其处置）。

## 口径

- 收录 `title == 路径穿越` 的直接发现，以及消息含 `path-traversal` 的跨文件 advisory；
- `todo_status` 一律 `pending`；`prior_disposition` 为旧账已给处置（可能已过时，需复核）；
- 2026-12-07 我报告的 1017 条为修复前基线；本轮修复后最新扫描为 969 条直接发现＋49 条跨文件。
- 旧账已有的 `OUT_OF_SCOPE_LOCAL`（script/ 一次性草稿）与 `ACCEPTED_TRUSTED_PATH`（本机 CLI 操作者路径）仍保留，待 triage 逐条复核。

## 汇总

| 项 | 计数 |
| --- | ---: |
| 待办总数 | 1018 |
| 直接路径穿越 | 969 |
| 跨文件 advisory | 49 |
| severity=high | 1014 |
| severity=medium | 4 |

### 按批次

| batch | 计数 | 说明 |
| --- | ---: | --- |
| `local-script` | 840 | `script/` 本地草稿（gitignore）；多数旧账判 OUT_OF_SCOPE_LOCAL |
| `specs-bin` | 118 | `specs/*/bin` 一次性批次脚本；次优先 |
| `core-tools` | 47 | `tools/` 生产工具；优先复核 |
| `local-state` | 13 | `state/` 本地运行态 |

### 按旧账处置

| prior_disposition | 计数 |
| --- | ---: |
| `OUT_OF_SCOPE_LOCAL` | 842 |
| `ACCEPTED_TRUSTED_PATH` | 89 |
| `（旧账未覆盖）` | 67 |
| `FP_ENTRY_SUMMARY` | 12 |
| `FP_FIXED_PATH` | 8 |

## 明细

见 `path-traversal-triage-todo-2026-12-08.tsv`，列为 `todo_id / scan_id / kind / path / line / severity / batch / title / prior_disposition / todo_status / batch_key / note`。

## 已知 advisory（非直接写点）

- `tools/check_terms.py` 4 条跨文件链涉及 `load_divergences_doc`，该符号在仓库中不存在，属扫描器符号误报（旧账 `FP_SCANNER_SYMBOL` 类）；`check_ledger` 已在函数入口与 CLI 参数处加读路径边界，直接写点已清零。
