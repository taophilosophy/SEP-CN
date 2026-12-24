# 线上全量控制台清零复核（2026-12-24）

* 目标站：`https://taophilosophy.github.io/`（部署时壳仓 `17c5d5e`，主题 `14a7f67`，docs `214176eb`）
* 工具：`sepctl browser --target online`（Rust，主题仓 `tools/`，`--features browser`）
* 口径：**全量**，不抽样。线上 `sitemap.xml` 去重 **4,923 URL** × 双视口 `1440x900` / `390x844`、`theme=light`、`--concurrency 16`、`--perf-sample 0`、`--no-axe --no-dom`
* 分片：17 片 × 300 URL，顺序执行；单次加载口径含 `console_all`（全部 console API）、`log_all`（全部 `Log.entryAdded`）、`issues`（`Audits.issueAdded`）、CSP 违规、异常、网络失败、布局溢出

## 1 基线结果（9,846 次加载）

| 指标 | 值 |
| ---- | ---: |
| 加载次数 | **9,846**（4,923 × 2 视口） |
| 失败加载 | 16（全部为本机 Chrome `无法创建 Target：Request timed out.`，见 §2） |
| `console_all` | **0** |
| `console_warnings` | **0** |
| `log_all` | **0** |
| `log_warnings` | **0** |
| `issues`（DevTools） | **0** |
| `csp_violations` | **0** |
| `network_failed` | **0** |
| `layout_failed` | **0** |
| `dom_failed` | **0** |
| `nojs_failed` | **0** |

逐页复核：17 个分片合计 **0 个页面**出现任何 console／log／issues 条目（脚本核对全部分片 `pages[].console_all/log_all/issues` 均为空）。

## 2 16 条失败的定性（非站点缺陷）

- 分片 06 的 16 条失败全部记录 `navigation_error = 无法创建 Target：Request timed out.`，`status = None`、`requests = 0`、`ready_state = None`——浏览器从未真正打开页面。
- 根因：本机 4 核、扫描并发 16，Chrome 在长时间连续开合 target 后新建 target 超时（单条已耗 200–250 s）。
- 低并发（`--concurrency 2`）对这 16 个 URL × 双视口定向重测：**32 次加载，0 失败**，`console_all`/`log_all`/`issues` 全 0。

## 3 发现并修复的站点侧问题：`content-visibility` verbose 日志

- 现象：定向单页（`/en/b/bayes-theorem/`，390x844，注入 axe）出现 **499 条 + 1 条抑制提示**：
  `Rendering was performed in a subtree hidden by content-visibility.`
- 对照实验：
  - 同页 `--no-axe`：**0 条**（该消息只在有 axe 量测强制布局/绘制时才触发）；
  - 桌面 1440x900（侧栏常驻可见）：**0 条**；768x1024 与 390x844（侧栏为收起抽屉）：**500 条**。
- 根因：主题 `static/css/layout.css` 对窄屏抽屉侧栏用 `content-visibility: hidden`（2026-12-23 为省首屏布局成本引入）。收起状态下子树被 content-visibility 隐藏，axe 触发的绘制即产生该 verbose 日志。
- 修复（主题仓 `ec90224`）：收起态改用 `visibility: hidden`（同样把子树移出绘制与布局热点，但不触发该日志），并删除随之无用的两处 `content-visibility: visible` 覆盖；正文分段渲染的 `.sep-entry-body > * { content-visibility: auto }` 保留（不属隐藏子树，实测不产生该日志）。
- 本地验证：打补丁后的构建副本在 `/demo/`（390x844，注入 axe）**`log_all` 由 500 → 0**。

## 4 主题侧验证（修复提交 `ec90224`）

| 检查 | 结果 |
| ---- | ---- |
| `cargo fmt --all --check` | 通过 |
| `cargo clippy --locked --all-targets -- -D warnings -D unsafe_code` | 通过 |
| `cargo test --workspace --locked` | 303 passed / 0 failed |
| `sepctl gates --run --leg linux --except browser` | 16 条全绿 |

## 5 待办

- 部署（`deploy.yml` run `51579605915`）完成后，按同一全量口径（4,923 URL × 双视口，并发 16）复测，目标 `console_all`／`log_all`／`issues`／CSP／网络／布局全 0，失败 0。
- 复测若再现本机 target 超时，按 §2 方式低并发定向重测并单独登记。

## 6 产物

- 分片报告与本日志：本地临时目录 `online-scan-20261224/`（`urls-00..16.json`、对应 `.log`、`retry-06.json`）；单页定向报告 `probe-*.json`、`cv-before.json`、`cv-after.json`。
- 本文件为结论与口径记录；分片 JSON 合计约 8.3 MB，不随仓入库。
