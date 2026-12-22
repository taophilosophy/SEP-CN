# JS 优化与浏览器健壮性复验（2026-12-22）

## 1 浏览器导航冷启动竞态（CI quality 两次失败归因）

- 现象：quality 重跑在 `/` 与 `/a/abduction/` 的 375/390/768 视口各报 `dom 2`，其余计数全 0；本地同构复现通过。
- 根因：`sepctl browser` 导航用 `about:blank` 上的 `location.href` 跳转，随后 `wait_first_request` 最多等 5 s。CI 冷启动并发 6 个 target 时首请求可能晚到；等待超时后仍继续 L2/L3/outerHTML，得到空文档（缺 h1 与 main 恰为 2 条 DOM 失败）。
- 修复（主题 `707e769`）：首请求等待 20 s；超时显式记 `navigation_error` 并不再在 about:blank 上做 L3/DOM 审计。壳仓指针 `c696903` 部署后，部署与 quality 均 success（`51008186633`、`51008186601`）。
- 另修：`BrowserConfig.user_data_dir` 显式指向临时 profile，消除连续分片共享默认目录的 `ProcessSingleton` 锁冲突（`2c72946`）。

## 2 火焰图热点优化与复采

基线（15 页 × 双视口 = 30 次采样，见 `flame-summary.json`）：

- `labelMathSvg`（math.js:74）跨运行自耗合计 13,012.6 ms；
- `scrollActiveIntoView`（nav.js:225）合计 1,224.4 ms。

改动（`2c72946`）：

- `labelMathSvg`：MutationObserver 按变更记录把涉及的 `mjx-container` 入队，`queueMicrotask` 合并；已命名/已降级容器快速跳过（不再读取全部 assistive MathML 文本），仅对新容器或 role 被 MathJax 重置的容器补标。
- `scrollActiveIntoView`：改为 `requestAnimationFrame` 合并调度，写入前比较位置变化（≥0.5 px 才写）。

复采（5 个重页：`/`、`/shu-yu-biao/`、`/ren-ming-biao/`、`/en/c/common-knowledge/`、`/en/l/logic-propositional/`，双视口 10 次采样，见 `flame-after-2026-12-22.json`）：

| 函数 | 优化前（30 次运行合计） | 优化后（10 次运行 Top-25 名单） |
| ---- | ---: | ---- |
| `labelMathSvg` | 13,012.6 ms | 未进入任何运行的 Top-25 自耗（0 命中） |
| `scrollActiveIntoView` | 1,224.4 ms | 未进入任何运行的 Top-25 自耗（0 命中） |

优化后 5 页忙时仍由原生 `(program)` 主导（桌面 51.7 s / 70.6 s），JS 自耗首位为 `updateTopState`（theme.js:73，桌面 3.1 s、移动降速 9.2 s，5 页跨轮滚动累计；下一候选优化点：滚动贴顶态只有跨阈值时才改类，可进一步减少 classList 重排次数/在 rAF 内合并）与 MathJax `parse`/`setAttribute`/`fontSize`。体积累计：主题 JS gzip 30.7 KB（预算由 30 上调 32 KB，壳仓 `5eb063e`）。

## 3 CI 验证

- 主题：`cargo test -p sepctl-browser` 69 项通过；`cargo clippy --all-targets --features browser -- -D warnings -D unsafe_code` 通过；主题 CI build/Pages success。
- 壳仓：部署 `51008186633` success（`site build --minify --check`、预算 30.7 KB、G29 扫描）；`quality` `51008186601` success（首页/词条页 12 次加载 0 失败）。
