# 079 执行记录（2026-12-10）：全量回归缺陷收口

## 范围

承接 12-09 第四轮（顶栏、药丸、搜索修复）后的浏览器全量回归。12-09 夜间一轮 178 项断言
报 5 类失败；本轮逐项定性、修复、复测，新增移动端与公式页断言。

## 缺陷、定性与修复

### 1 公式静默不渲染（CSP 拦截 CDN 字形）

* 现象：`/`、`/mu-lu-s/`、`/summary/` 控制台报 `cdn.jsdelivr.net/npm/@mathjax/mathjax-newcm-font@4.1.3/...` 违反 `script-src 'self'`。
* 定性：主题随包 MathJax 4.1.3 的 SVG 输出按用字动态取字形脚本；站点 CSP 下限不放宽。
* 处置：换 **MathJax 3.2.2 单文件** `tex-svg.js`（gzip 663.5 KB），删除 `static/mathjax/sre/`（4.6 MB）；
  第三方锁、README、CHANGELOG 同步。决策见 **ADR-0124**。
* 验收：`/en/d/decision-theory/` 出现 `mjx-container`；全量回归零 CSP/零外部请求。

### 2 侧栏分组字号仍是 14px（选择器特异度）

* 现象：`.sep-nav a`（0,1,1）压过 `.sep-nav-group-link`（0,1,0），分组标题 14px，与 book.bsdcn.org 的 12px 不符。
* 处置：`.sep-nav .sep-nav-group-link`（0,2,0）。登记时一度被旧工作区副本覆盖，已重新落盘并在主题仓 **6473b82** 复核。

### 3 `/en/symbols/*` 三枚图标 404

* 现象：英文词条 `../../symbols/{inpho.png,pp.gif,sepman-icon.jpg}` 解析到 `/en/symbols/`；中文页解析到 `/symbols/`。全站 3,748 处引用。
* 根因：`static/` 是 builder 产物（构建前整目录删除），书稿仓 `public/` 只允许 3 个站点图标。
* 处置：`docs/public/symbols/`（源在 SEP-CN `public/symbols/`）＋ builder 白名单新增目录 `symbols`，
  同一份复制到 `static/symbols/` 与 `static/en/symbols/`；新增回归测试 `copies_symbols_into_both_trees`。
* 证据：本地产物两处均在；全量回归零 4xx。

### 4 根页没有分类目录切换

* 现象：`/shu-yu-biao/`、`/ren-ming-biao/`、`/mu-lu-s/`、`/summary/` 只有一套目录（前言＋各卷入口），无切换按钮。
* 定性：**不是缺陷**。分类目录按卷生成（`toc.catalog.<letter>.<lang>.json`），根页无卷属；给根页套全站
  分类目录会让每页多出上千个节点（单卷分类目录已 246 KB / 1,470 节点）。前言页 `qian-yan/*` 属
  构建器的“前言卷”，有分类目录，双面板正常。
* 处置：测试口径改为“根页单面板、无切换；正文页双面板、一个可见切换”。记入本节，避免下次回归误判。

### 5 窄屏无法切换目录

* 现象：≤47.99rem 时 `.sep-catalog-switch` 整体 `display:none`，抽屉里也没有按钮，移动端只能看原版目录。
* 处置：`sidebar.html` 在两套目录都在时输出 `.sep-sidebar-switch`（窄屏显示、桌面隐藏）；
  `catalog.js` 改为遍历全部 `[data-catalog-toggle]`，文案/`aria-pressed`/`is-active` 同步；
  CSS 基础规则先于窄屏媒体查询（同特异度顺序坑）。主题快照基线 `tests/snapshots/entry.html` 随之更新。
* 验收：移动端“目录”抽屉内出现按钮，点击切到分类目录并可切回。

### 6 搜索 Esc 关不掉弹窗

* 现象：查询非空时第一次 Esc 只清空输入（Chrome 对 `input[type=search]` 的默认行为），弹窗不关；
  用户视角是“Esc 失效”。
* 处置：`search.js` 输入框 `keydown` 捕获 `Escape` → `preventDefault()` + `closeSearch()`；清空交给清空按钮。
* 验收：一次 Esc 关闭；重开正常。

### 7 Pagefind 的“零结果”难构造（测试口径，非缺陷）

* 观察：`zzzz`（16）、`qqzzxxvv`（10）、`aeiouxyz`（26）都有结果，`不存在zzz` 7 条——Pagefind 的前缀/分词召回很宽。
* 处置：空态断言改用 `@@@@`（实测 0 条）。中文检索召回宽属索引器行为，另行评估，不改测试预期以外的逻辑。

## 验收（2026-12-10，本地干净构建）

构建：临时根（`content`/`static` junction ＋ 主题干净 worktree `6473b82`），`zola build --minify`，
Pagefind 1.6.0（2,458 页 / 829,696 词），`tools/metrics.py` `budget=ok`（MathJax 663.5 KB，SRE 0）。

| 轮次 | 断言 | 失败 | 控制台 | 页面异常 | 请求失败 | 4xx/5xx |
| ---- | ----: | ----: | ----: | ----: | ----: | ----: |
| 桌面（1440×900，15 页） | 185 | **0** | 0 | 0 | 0 | 0 |
| 移动（390×844，同页集） | 187 | **0** | 0 | 0 | 0 | 0 |

覆盖：首页三药丸、无侧栏、搜索入口；正文页侧栏 14px／6px 圆角／6×12 内边距／32px 行高；
分组 12px／600；双面板与切换（桌面顶栏、移动抽屉）；搜索“康德”有结果、空态、一次 Esc；
深浅色切换；移动导航屏开合；页脚无 GitHub/问题反馈且含“彫刻工藝研究社 © 2024-2026”；
logo 加载；公式页 `mjx-container`；404 页；符号图零 4xx。

## 提交

| 仓 | 提交 | 内容 |
| ---- | ---- | ---- |
| zola-sep | `17ac134` | MathJax 3.2.2、删除 SRE、第三方锁、分组字号 |
| zola-sep | `e1d779b` | 搜索一次 Esc 关闭 |
| zola-sep | `5680987` | 窄屏抽屉切换按钮 |
| zola-sep | `6473b82` | 恢复分组选择器特异度、更新快照基线 |
| SEP-CN | `da3f5b3c6` | `public/symbols/` 三枚符号图 |
| 壳仓 | `3364fc2` | builder 符号图白名单＋两子模块指针 |

## 线上验收（Pages 部署完成后）

* 提交 `3364fc2` 触发 `站点部署`（run 48372432338）：`sync`／`build`／`deploy` 全 success。
* 关键资源探测（HTTP 200）：`/`、`/a/abduction/`、`/k/kant/`、`/shu-yu-biao/`、`/mu-lu-s/`、
  `/en/a/abduction/`、`/en/d/decision-theory/`；`/symbols/inpho.png`、`/en/symbols/pp.gif`、
  `/en/symbols/sepman-icon.jpg`；`/mathjax/tex-svg.js`（2,108,580 B，与 v3 一致）；`/pagefind/pagefind.js`。
* 线上全量回归：桌面 185 项、移动 187 项，**均 0 失败**；console/pageerror/requestfailed/4xx
  四类全为 0（含“康德”检索、一次 Esc、移动抽屉切换、公式页 `mjx-container`）。
* 线上火焰图重采（`live-2026-12-10/`）：TTFB 1.3–2.0 s、load 3.7–4.6 s、传输 1.67 MB，
  CPU 与 12-09 同构；`perf-2026-12-09.md` §6 记读数。
* 截图：`shots-2026-12-10/`（首页、正文侧栏、公式页、移动抽屉）。

## 更正（同日晚，用户裁定）：恢复 MathJax 4.1.3

上文第 1 条“换 3.2.2”被用户当轮裁定推翻：**“恢复 MathJax 4，必须最新版本，禁止无安全、
功能外的降级，必须显式确认通过”**。复核后确认 3.2.2 属以降级换 CSP 通行，不可取。

* 最新版本：npm `mathjax` `latest` 与 GitHub Releases 均为 **4.1.3**（2026-07-03）。
* 4.1.3 的 `tex-svg.js` 只内嵌基础字形，动态字区分片（`@mathjax/mathjax-newcm-font`）默认走
  jsDelivr；官方自托管办法是配置 `loader.paths.fonts`（或 `output.fontPath`）。
* 落地：恢复 `static/mathjax/tex-svg.js`（与 npm 逐字节同 SHA-256）与 `sre/`，新增
  `static/mathjax/fonts/mathjax-newcm-font/{package.json,svg.js,svg/dynamic/*.js}`（40 分片），
  `static/js/math.js` 设 `loader.paths.fonts`；CSP 保持 `script-src 'self'`。
* 预算：新增 `mathjax_fonts_gzip_kb ≤ 3600`（实测 3,412.6）；`mathjax_gzip_kb` 602.8、
  `sre_worker_gzip_kb` 122.4 回到 v4 口径。
* 决策记录：**ADR-0125** 取代 ADR-0124（后者标 superseded，保留决策史）。
* 显式验收（本地干净构建）：MathJax 4.1.3，三页 `mjx-container` 545／533／1,206、`merrors` 0；
  字形请求为 `…/mathjax/fonts/mathjax-newcm-font/svg/dynamic/calligraphic.js`、SRE 为
  `…/mathjax/sre/*`，**HTTP 请求主机只有本机，CDN 请求 0**；桌面 185／移动 187 项全绿，
  console/pageerror/requestfailed/4xx 全为 0。
* 线上验收（部署 run 48485373904 success 后）：同组断言复跑通过——桌面 185／移动 187，
  失败 0、console 0、pageerror 0、请求失败 0、4xx 0；`MathJax.version=4.1.3`，
  `fontPath=https://taophilosophy.github.io/mathjax/fonts`；实际请求
  `…/fonts/mathjax-newcm-font/svg/dynamic/calligraphic.js` 与
  `…/sre/{speech-worker.js,mathmaps/base.json,en.json,nemeth.json}` 均为本站主机，
  **主机集合只有 `taophilosophy.github.io`（另有 blob:），CDN 0**。
  注：页面切换会中止仍在飞的懒加载（Pagefind 片段／SRE 语言地图），`net::ERR_ABORTED`
  已单列计数、不判失败；被中止的资源均单独 200 复核。

## 控制台与 DevTools Issues 清零

用户指令：“解决所有控制台提示，告警，错误”。

审计口径（Playwright + CDP，线上 20 页：首页、卷首页、正文、根页、前言、404、中英，
另做搜索/目录/深浅色交互与移动端 3 页 + 抽屉）：

* `console` 全类型（log/info/warning/error）、`pageerror`、`requestfailed`、
  响应 ≥400、CDP `Log.entryAdded`（浏览器级 deprecation/intervention/CSP）、
  `Runtime.exceptionThrown`、`securitypolicyviolation`——**全部 0 条**（桌面与移动）。
* Chrome DevTools **Issues** 仅 1 条：`LazyLoadImageIssue`，`/en/d/decision-theory/` 首图
  `loading=lazy` 却在视口内（页面仍会加载，属标记无效）。
  - 处置：新增 `tools/eager_first_image.py`，产物层把每页正文
    （`data-pagefind-body`）第一张 `<img>` 的 `loading=lazy` 改为 `eager`，其余图片保持懒加载
    （避免 256 图长页一次性拉全）；脚本幂等（第一张已 eager 即不再改）。
  - 接线：`deploy.yml` 在 `zola build` 与 Pagefind 之间调用；本地验证
    （`public-local` 构建 + 修正 326 页）Issues 0，线上部署后 Issues 0。
* 结论：控制台与 Issues 两面板均无提示、告警、错误；未改内容与 `html/`。

## 残余

* 移动端切换按钮位于“目录”抽屉顶部；抽屉关闭时不可见属预期。
* Pagefind 召回偏宽（拉丁串与中文片段都易命中），检索质量另立任务，不在主题范围。
* 主题仓工作区仍有并行会话未提交的改动（`index.html` h1 守卫、`doc-footer` noreferrer 等），
  本轮未触碰；归属由该会话处理。
