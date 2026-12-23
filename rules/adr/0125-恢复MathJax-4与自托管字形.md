# 0125. 恢复 MathJax 4.1.3 并自托管 newcm 字形（取代 0124）

accepted | 2026-12-10（用户裁定：“恢复 MathJax 4，必须最新版本，禁止无安全、功能外的降级，
必须显式确认通过”）

## 背景

ADR-0124 于同日把主题从 MathJax 4.1.3 降到 3.2.2，理由是 v4 的 SVG 输出会按用字向
`cdn.jsdelivr.net` 动态取 `@mathjax/mathjax-newcm-font` 字形脚本，被站点 `script-src 'self'`
拦截导致公式静默不渲染。用户随即裁定不成立：**以降级换 CSP 通行属功能换版本，禁止；
必须用最新版本并显式验收**。

复核事实（2026-12-10，npm registry 与官方文档）：

* `mathjax` 当前 `latest` 与 GitHub Releases 最新均为 **4.1.3**（2026-07-03）；
* 4.1.3 的 `tex-svg.js` 与主题旧文件 SHA-256 一致（`23c036de…`），说明此前用的就是完整组件，
  它只内嵌基础字形，**动态字区分片仍单独加载**（官方文档 “Dynamically Loaded Font Ranges”）；
* 官方自托管方案（docs.mathjax.org “Hosting Your Own Copy of MathJax” 与
  mathjax/MathJax#3521）：把 `@mathjax/mathjax-newcm-font` 放到站点目录，配置
  `loader.paths.fonts` 或 `output.fontPath` 指向它，动态分片即从本地加载；
* 字体包结构：`svg.js`＋`svg/dynamic/*.js` 40 个分片（SVG 输出所需），`package.json` 供版本识别；
  CHTML 的 `woff2/` 在纯 SVG 站点不需要。

## 决策

1. **恢复 MathJax 4.1.3**（`tex-svg.js` 与 npm `mathjax@4.1.3` 逐字节一致），恢复
   `static/mathjax/sre/`（语音/盲文；4.1.3 组合件默认启用）。
2. 自托管字形：`static/mathjax/fonts/mathjax-newcm-font/` 收 `package.json`、`svg.js`、
   `svg/dynamic/*.js`（40 个）；`static/js/math.js` 设
   `loader.paths.fonts = <siteBase>mathjax/fonts`（官方默认模板 `[fonts]/%%FONT%%-font`
   解析为本地包）。
3. **CSP 仍为 `script-src 'self'`**：不允许 CDN，不放宽；字形请求只允许同源。
4. 预算：`mathjax_gzip_kb ≤ 700`（602.8）、`sre_worker_gzip_kb ≤ 220`（122.4）、新增
   `mathjax_fonts_gzip_kb ≤ 3600`（实测 3,412.6，40 分片整包 gzip；浏览器按用字只取所需分片）。
5. 验收硬判据（“显式确认”）：公式页出现 `<mjx-container>`；全量回归 zero console errors、
   zero 4xx/5xx、**零 `cdn.jsdelivr.net` 请求**；桌面与移动两轮全绿。
6. 今后升级 MathJax：版本钉 npm `latest`，同步更新 `@mathjax/mathjax-newcm-font` 与
   `THIRD-PARTY.lock`；**不得以降版本方式规避 CSP**。

## 后果

- 正面：保持最新引擎与无障碍能力；零外联；字形完整（含 calligraphic/greek/cyrillic 等
  按需分片），不再有“首次遇字形才静默失败”的隐患。
- 负面：主题 `static/` 增加约 14.5 MB（字体 10.7 MB＋SRE 4.6 MB，均为静态体积，
  实际传输按需）；预算新增一项。
- 边界：未收 CHTML 字形（纯 SVG 站；若未来允许切换渲染器需补 `chtml/woff2/`）。
- 证据：`specs/079-theme-generalization/results/execution-log-2026-12-10.md`、
  `results/perf-2026-12-09.md` §6。
