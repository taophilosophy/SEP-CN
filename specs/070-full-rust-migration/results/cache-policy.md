# 缓存治理策略（T066，2026-12-03）

## 1 分类与预算

| 类 | 路径 | 预算 | 保留 | 默认动作 |
| ---- | ---- | ----: | ----: | ---- |
| 源码依赖缓存 | `~/.cargo/registry/{index,cache,src}`、`~/.cargo/git/db` | 5 GB | 30 天 | 保留；可清 |
| 构建缓存 | `sep-core/target` | 4 GB | 7 天 | 保留；`--include-target` 才清 |
| 构建加速 | `.sccache` | 2 GB | 7 天 | 未采纳；`--include-target` 才清 |
| 工具缓存 | `.mimosa`、`sep-core/.mimosa` | 1 GB | 7 天 | `--include-mimosa` 才清 |
| 站点缓存 | `.vitepress/cache`、`cache-build`、`node_modules/.cache` | 1 GB | 7 天 | `cache` 默认可清；`cache-build` 需 `--include-site` |
| 站点产物 | `.vitepress/dist`、`public/mathjax` | 1 GB | 按需 | `--include-site` 才清 |
| 运行报告 | `state/` | 1 GB | 30 天 | `--include-state` 才清 |
| 会话草稿 | `script/` | 1 GB | 7 天 | `--include-script` 才清 |
| Python 缓存 | `__pycache__`、`.pytest_cache`、`.mypy_cache`、`.ruff_cache` | 100 MB | 7 天 | 默认可清 |
| CI 缓存 | `actions/cache` | 5 GB | 键控 | 只保 registry＋必要 `.fingerprint`／`build` |
| 密钥／凭证 | `.secrets/`、`.env` | — | 永久 | **永不清理** |

## 2 CI 键设计

`rust.yml` 键：`${{ runner.os }}-cargo-release-${{ steps.rustver.outputs.version }}-${{ hashFiles('Cargo.lock') }}`。

四要素：

1. OS：`runner.os`。
2. 工具链：`rustc -V` 的版本号（安装 stable 后读取）。
3. 锁文件：`hashFiles('Cargo.lock')`。
4. profile／target：键中固定 `release`；target 由 OS matrix 区分。

路径只保 `~/.cargo/registry/{index,cache}`、`~/.cargo/git/db`、`sep-core/target/{debug,release}/.fingerprint`、`.../build`；禁止整仓 `target`。

## 3 观测与复验

- `sep clean --cache --json` 输出：`targets[]`（path／kind／files／bytes／budget_bytes／over_budget／retention_days／eligible／reason）、`total_bytes`、`budget_bytes`、`over_budget`、`over_budget_targets`、`never_deleted`、`deleted`、`failures`。
- 2026-12-03 干跑：`target` 4,200.5 MB（超 4 GB）、`script` 2,077.7 MB（超 1 GB）、`state` 695.1 MB、`.mimosa` 494.0 MB、`.vitepress` 796.3 MB、`node_modules` 220.3 MB、`public/mathjax` 1.8 MB；`total_bytes` 约 10.58 GB，`budget_bytes` 约 9.77 GB，`over_budget=true`。
- 超预算只告警并写报告，不自动删除；`--go` 仍需显式。
- 净构复验：每周一次清 `target`＋CI 缓存跑全门；连续 4 周无“缓存假绿”才可宣称稳定。当前为第 1 周基线。

## 4 待办

- CI `cache-hit`、恢复时长、体积的 job summary 尚未接线；T066 后续批次补。
- `sccache` 未采纳；若采纳须过 ≥3 件试金石并钉版。
- `target` 当前超 4 GB，按需清理；不自动删除。
