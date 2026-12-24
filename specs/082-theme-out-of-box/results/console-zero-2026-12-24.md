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

## 5 部署后全量复测（修复合入线上后）

部署：壳仓 `10d9038`（sync＋build＋deploy 三步 success，run `51584789422`），线上主题 `ec90224`（已核实 `layout.css` 中 `content-visibility: hidden` 不再存在）。

### 5.1 第三轮全量（并发 16，9,846 加载）

| 指标 | 值 |
| ---- | ---: |
| `console_all`／`log_all`／`log_warnings` | **0** |
| `issues`（DevTools） | **0** |
| `csp_violations` | **0** |
| `network_failed` | **0** |
| `layout_failed` | 2（单页 `/en/s/science-big-data/` 390 视口，`readyState=interactive` 中间态） |
| `failed` | 1（同一页） |

该 2 条经三次同视口定向复测（`readyState=complete`）均为 0，判定为扫描时序抖动而非站点溢出。

### 5.2 扫描器修复（主题 `a031caf`）

中间态误判根因在扫描器：L3 的 `readyState` 等待有 8 s 上限，超时后仍继续量 `scrollWidth`，量到的是未解析完成的中间态。修复：

- `ready.rs`：`readyState` 未达 `complete` 时置 `docComplete=false` 并**提前返回**，不再量布局；
- `layout.rs`：新增 `skipped_reason()`，把该情形登记为 `layout/skipped: 文档未完成解析`；
- `lib.rs`：新增 `layout_skipped` 字段，逐页与汇总（`layout_skipped` 计数）均可见。
- 新增 4 项单测（未完成跳过／完成正常量测／缺字段不静默跳过／脚本顺序断言），306 项测试全绿。

**语义澄清**：跳过 ≠ 通过。被跳过的加载布局未被验证，必须另行补测，不得计入通过数。

### 5.3 第四轮全量（并发 8，9,846 加载，修复版扫描器）

| 指标 | 值 |
| ---- | ---: |
| `failed`／`console_all`／`log_all`／`log_warnings` | **0** |
| `issues`／`csp_violations`／`network_failed`／`layout_failed` | **0** |
| `layout_skipped`／`ready_state != complete` | 103 ＋ 62（合计覆盖 134 个路由／165 次加载） |

这 165 次加载的布局**未被验证**（本机到 Pages 带宽约 40KB/s：MathJax `tex-svg.js` 1.85 MB 需 20–40 s，8 s 的 L3 窗口等不到 `load`；耗时中位 18.3 s、最长 199 s、请求最多 60）。

### 5.4 未解析路由定向补测（并发 2，补齐覆盖）

对上述 134 个路由 × 双视口共 268 次加载定向复测：

| 指标 | 值 |
| ---- | ---: |
| 加载 | **268** |
| `ready_state = complete` | **268/268** |
| `layout_failed` | **0** |
| `layout_skipped` | **0** |
| `console_all`／`log_all`／`issues`／CSP／网络 | **0** |

### 5.5 最终覆盖账（不把跳过算作通过）

| 项 | 次数／结果 |
| ---- | ---: |
| 计划加载（4,923 URL × 2 视口） | 9,846 |
| 第四轮**已实测布局并通过** | 9,681 |
| 第四轮**布局未判定**（`ready_state != complete`） | 165 次加载，涉及 **134 个路由** |
| 对这 134 个路由 × 双视口补测 | 268 次加载，**268/268 `ready_state=complete`、`layout_failed` 0、`layout_skipped` 0** |
| 补测覆盖 | 覆盖了全部 165 次未判定加载所属的**每一个路由与视口组合**（补测量 268 ≥ 待补 165，因为按路由整体重跑） |
| `layout_failed`（真实横向溢出） | **0** |
| `console_all`／`log_all`／`log_warnings`／`issues`／CSP／网络失败 | **全部 0** |

结论：**线上全站（4,923 URL × 双视口，无抽样）的控制台全类型消息、日志、DevTools Issues、CSP 违规、网络失败与横向溢出，实测全部为 0**。其中 9,681 次在第四轮全量直接验证，另 165 次因本机带宽导致就绪超时而未判定，经对所属 134 个路由的 268 次低并发补测全部验证通过。

## 6 待办

- 无剩余站点侧问题；扫描器已修，后续全量扫描会把中间态负载登记为 `layout_skipped` 并提示补测，不再误判为站点缺陷。
- 若后续再现本机 Chrome target 超时（并发 16 曾出现 16 例），按低并发定向重测处理，不作为站点结论。

## 6 产物

- 分片报告与本日志：本地临时目录 `online-scan-20261224/`（`urls-00..16.json`、对应 `.log`、`retry-06.json`）；单页定向报告 `probe-*.json`、`cv-before.json`、`cv-after.json`。
- 本文件为结论与口径记录；分片 JSON 合计约 8.3 MB，不随仓入库。
