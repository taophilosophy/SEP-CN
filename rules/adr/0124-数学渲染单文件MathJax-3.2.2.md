# 0124. 数学渲染改用单文件 MathJax 3.2.2（CSP 与零外联约束）

superseded | 2026-12-10（同日被 [ADR-0125](0125-恢复MathJax-4与自托管字形.md) 取代：用户裁定禁止降级，
恢复 MathJax 4.1.3 并自托管 newcm 字形；本条保留决策史）

原裁定（已被取代）：

## 背景

2026-12-09 浏览器全量回归在 `/mu-lu-s/`、`/summary/` 等页抓到 CSP 违规：

```text
Refused to load the script 'https://cdn.jsdelivr.net/npm/@mathjax/mathjax-newcm-font@4.1.3/svg/dynamic/latin.js'
because it violates the following Content Security Policy directive: "script-src 'self' 'wasm-unsafe-eval'".
```

原因：主题 1.1.1 起随包分发 **MathJax 4.1.3** `tex-svg.js` 与 `sre/`，但 v4 的 SVG 输出把字形拆成
`@mathjax/mathjax-newcm-font` 动态脚本，按页面用字从 `cdn.jsdelivr.net` 拉取；站点 CSP 为
`script-src 'self'`（ADR-0064 以来的既有下限），于是首次遇到未缓存字形的公式**静默不渲染**，
控制台只剩 CSP 报错，页面本身不提示。三页实测均触发（含首页 `/` 的目录页）。

候选方案与实测数据（2026-12-10）：

| 方案 | 体积（gzip） | 外联 | 结论 |
| ---- | ---- | ---- | ---- |
| 保留 v4＋自托管 `svg/dynamic/*.js` | 核心 602.8 KB＋按字取包（latin 97 KB、latin-i 128 KB，另需 greek 等） | 取决于用字，不可枚举 | 体积与预算、确定性双输；放弃 |
| 保留 v4＋放开 CDN 到 `script-src` | 不变 | CDN | 降低 CSP 下限，放弃 |
| **换 MathJax 3.2.2 单文件 `tex-svg.js`** | **663.5 KB**（低于 700 KB 预算） | 无 | **采纳** |
| KaTeX | 更小 | 需改构建器输出契约与 CSS | 改动面大，非本轮目标 |

3.2.2 单文件版把字形路径与 SRE（语音/盲文）规则全部内嵌，`grep` 无 `data:font/woff`、无外链；
运行期契约（`span.sep-math`、`options.safe`、`svg.fontCache`、`startup.typeset=false`）与 v4 相同。

## 决策

1. 主题 `static/mathjax/tex-svg.js` 固定为 **MathJax 3.2.2 单文件版**；删除 `static/mathjax/sre/`
   （4.6 MB，v4 专用 worker 与 mathmaps）。
2. `THIRD-PARTY.lock` 与 `scripts/verify-third-party-lock.py` 同步改为 3.2.2 单一组，去掉三个 SRE 组。
3. 预算门维持 `mathjax_gzip_kb ≤ 700`、`sre_worker_gzip_kb ≤ 220`（现为 663.5 / 0.0，`budget=ok`）。
4. **CSP 不放宽**：不把 jsdelivr 加入 `script-src`；将来升级 MathJax 4.x 前，必须先解决字形自托管
   的可枚举性，否则不得升级。
5. 验收口径：公式页出现 `mjx-container`、零控制台错误、零 4xx/5xx、零外部请求；桌面与移动两轮
   全量回归（185＋187 项断言）全绿。

## 后果

- 正面：公式在任何网络与 CSP 下确定性渲染；静态包减少 4.6 MB；第三方清单与版本一一对应。
- 负面：3.2.2 为 2022 年版本，新 TeX 扩展用不上；体积比 v4 核心大 60 KB（仍低于预算）。
- 边界：升级到 MathJax 4 须另立 ADR，先给出字形自托管清单与体积账。
- 证据：`specs/079-theme-generalization/results/execution-log-2026-12-10.md`、
  `perf-2026-12-09.md`（字体/TTFB 结论不变）。
