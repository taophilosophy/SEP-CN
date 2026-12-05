# A4.4 `sep clean --cache` mtime 保留期报告（2026-12-06）

- 任务：073-A4.4（源 070-T067）`sep clean --cache` 按 mtime 保留期筛选；默认干跑；保护件与越界拒绝；测试。
- 结论：完成。缓存目标新增 `age_days`，`eligible = 显式 flag 且 age ≥ retention_days`；保护件、符号链接、仓外路径三类拒绝保持；单测 10/10。

## 1 改动

- `checks/clean.rs`
  - `CacheTarget` 增 `age_days`；`Retention` 沿用既有 `retention_days_for`（`run-report` 30 天，`rust-build`／`build-accel`／`site-*`／`node-cache`／`python-cache`／`tool-cache`／`session-draft` 7 天）。
  - `dir_usage` 返回最新文件 mtime；空目录回落到目录自身 mtime（目录 mtime 在新建时为 now，若取最大值会把回拨过的文件拉回，故只在无文件时使用）。
  - `eligible = 显式 flag && age_days >= retention_days`；`reason` 区分 `flag-required`／`retention`／`eligible`；`symlink`／`outside-root`／`protected` 三拒绝分支保持且 `age_days=0`。
  - `--go` 删除后目录消失，再次运行无目标可删（幂等）。
- 干跑报告字段：`path／kind／files／bytes／budget_bytes／over_budget／age_days／retention_days／eligible／reason`。

## 2 测试

| 用例 | 断言 |
| ---- | ---- |
| `cache_dry_run_reports_without_deleting` | 目标数、文件数、字节；回拨 40 天的 pycache 合格、未带 flag 的 mimosa 为 `flag-required`；干跑不删 |
| `cache_go_deletes_only_eligible_targets` | 仅删合格目标 1 个 |
| `cache_go_with_flags_deletes_opt_in_targets` | flag 打开后删 2 个 |
| `cache_retention_blocks_fresh_targets` | 新鲜文件 `reason=retention`、`eligible=false`、`age_days<7`、`retention_days=7`；`--go` 不删 |
| `cache_go_is_idempotent` | 二次 `--go` 无删除、退出 0 |

命令：`cargo test --locked --lib checks::clean` → **10 passed／0 failed**。

## 3 构建后验证

| 项 | 命令 | 结果 |
| ---- | ---- | ---- |
| 干跑报告 | `sep clean --cache --json` | `dry_run=true`；字段 `age_days／retention_days／eligible／reason` 齐全；`deleted=[]`（未删文件） |
| 新鲜缓存 | 同上 | `tools/__pycache__` age 0／ret 7 → `reason=retention`、`eligible=false` |
| 显式 flag | 同上 | 未带 `--include-target` 等 → `reason=flag-required` |
| 垃圾门 | `sep check junk` | 退出 0 |
| 清理门 | `sep clean --check --strict` | 退出 0 |

## 4 未做

- 未改预算表（ADR-0111 表 1 为唯一正文）与保留期数值；只接线 mtime 判定。
- 未改 `clean --cache` 之外的清理路径（`clean --check` 仍按白名单与保护路径）。
