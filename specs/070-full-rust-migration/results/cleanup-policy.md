# 产物与垃圾清理策略（T067，2026-12-03）

## 1 分类与保留期

| 类 | 示例 | 可再生 | 保留 | 删除方式 |
| ---- | ---- | ---- | ---- | ---- |
| 构建产物 | `sep-core/target/{debug,release}`、`.rlib`、`.rmeta` | 是 | release 二进制保留；其余 7 天 | `sep clean --cache --include-target --go` |
| 测试产物 | `target/debug/deps`、快照临时 | 是 | 7 天 | 同上 |
| 运行报告 | `state/*.json`、`state/axis/*` | 部分 | 30 天 | `sep clean --cache --include-state --go` |
| 会话草稿 | `script/*` | 否（但非源） | 7 天 | `sep clean --cache --include-script --go` |
| 工具缓存 | `.mimosa`、`sep-core/.mimosa` | 是 | 7 天 | `--include-mimosa` |
| 站点缓存 | `.vitepress/cache`、`cache-build`、`node_modules/.cache` | 是 | 7 天 | `sep clean --cache --go`（`cache-build` 需 `--include-site`） |
| 站点产物 | `.vitepress/dist`、`public/mathjax` | 是 | 按需 | `--include-site` |
| Python 缓存 | `__pycache__`、`.pytest_cache` 等 | 是 | 7 天 | `sep clean --cache --go` |
| CI 工件 | artifact、日志 | 是 | 14 天 | GitHub retention |
| 密钥 | `.secrets/`、`.env` | 否 | 永久 | **不删**（`never_deleted` 报告） |

## 2 清理语义

- `sep clean --cache` 默认干跑；`--go` 才删除；`--json` 输出预算与超限。
- 保护件：`.secrets/`、`.env`、`en/`、`html/`、`zh/`、`baseline/`；符号链接目标、仓外路径、未登记目录拒绝。
- `--include-target`／`--include-mimosa`／`--include-state`／`--include-script`／`--include-site` 分别控制高影响类；未给开关时 `eligible=false`、`reason=flag-required`。
- 删除前报告含 path／kind／files／bytes／budget_bytes／over_budget／retention_days／eligible／reason；`--go` 幂等。
- Windows 长路径、只读文件、符号链接失败逐项进 `failures`，不静默跳过。

## 3 与 junk 门对齐

- `check junk` 根白名单与 `sep clean` 分类常量都从 `rules/layout.json` 与代码常量核对；`check junk`＋`sep clean --check --strict` 双绿。
- 根目录白名单变更走 `rules/layout.json`＋`rules/01` 表同步；`target/` 等构建目录不入库。
- `.screenshots` 已移除；如再次出现，按未登记工作区目录处理，不静默删除。

## 4 验收命令

```bash
sep --root . clean --cache --json
sep --root . clean --cache --include-state --include-script --include-site --json
sep --root . clean --check --strict
sep --root . check junk
```

## 5 待办

- 保留期按 mtime 自动筛选尚未实现；当前只给 `retention_days` 字段与分类口径，删除仍按显式开关整类执行。
- 预算超限只告警；不自动删除。
- CI artifacts 14 天由 GitHub retention 配置承担；仓库侧不另写清理器。
