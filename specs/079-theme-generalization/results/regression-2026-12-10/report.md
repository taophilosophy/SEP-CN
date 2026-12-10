# 主题回归与性能剖析（2026-12-10）

范围：Pagefind 搜索修复的线上验证、桌面与移动两端全量回归、千分之八页面抽样火焰图、全站控制台与布局扫描。目标站为 `https://taophilosophy.github.io`（主题 `zola-sep` 2df6eca，壳仓 657a321）。

## 1. 口径

- 桌面端：Chromium，1280×800。
- 移动端：Playwright `Pixel 5` 设备描述；抽样火焰图另加 4× CPU 降速（`Emulation.setCPUThrottlingRate`）。
- 全量：部署后 sitemap 去重共 4,918 URL，两端各扫一遍；状态码、控制台全类型、页面异常、4xx/5xx、文档横向溢出与破图均记录。
- 扫描在页面 `load` 后等待 700 ms 主动关页；未完成的 SRE 词表/懒加载请求会报 `net::ERR_ABORTED`，属关页中断，不计为站点故障。
- 抽样：`0.008 × 4,918 = 39` 页，固定种子 20261210，其中 zh 21、en 18；CDP `Profiler` 以 200 µs 采样，加载后滚到底部，生成折叠栈与 SVG 火焰图。
- 套件：壳仓 `tests/quality` 全量 13 项，桌面与 Pixel 5 各跑一遍；主题仓 CI 的第三方锁、fixture、站点契约均跑过。

## 2. 结论

- 搜索：线上弹窗搜索 `zzzz`／`qqqq`／`philosophyxyz` 均为 0 条并显示无结果；`哈贝马斯`／`哲学` 正常 20 条；无控制台错误。
- 回归套件：桌面 13/13、移动 13/13；主题仓 CI（f13f866）build 与 Pages 均绿。
- 全站桌面：4,917 页 200，1 页瞬时 503（`/i/impartiality/`，复测 200）；扩展 404 为 0，横向溢出为 0，破图为 0，页面异常为 0。
- 全站移动：见 §3。
- 控制台：修复前抽样 5 条 `MathJax: Invalid option "safe"` 告警、全站 65 条 MathJax 扩展 404；修复后除 `/en/l/logic-propositional/`（§6、§8）外，控制台零消息；该页仍有 12 条 error ＋ 12 条 Noise ＋ 12 条 SRE 警告。
- 性能：39 页桌面抽样忙时 17.9 s，其中 `updateTopState` 1.45 s（32 页触发整页样式重算）；移动端 4× 降速忙时 53.7 s，`updateTopState` 289 ms。局部类化后线上复测 `questions` 71.9→0 ms、`kilvington` 54.0→0 ms、`sartre` 60.0→3.0 ms。

## 3. 全站扫描

- 桌面端（4,918 页）：4,917 × 200，1 × 503（复测 200）；控制台 12 条 `log`（`Noise`）＋13 条 `error`（12 条 `prooftree` TypeError，1 条随 503）；0 个 404、0 个横向溢出、0 个破图、0 个页面异常。
- 移动端（4,918 页）：4,916 页 200，2 页连接中断（`/en/s/skepticism-content-externalism/`、`/en/s/spacetime-singularities/`，定向复扫均 200）；控制台 12 条 `log`（`Noise`）＋12 条 `error`（同一 `prooftree` 缺陷）；110 页文档横向溢出（修复前），定向复扫 112 页（含 2 个连接中断页）后溢出 0、请求失败 0、页面异常 0。
- 两次扫描均未出现请求失败（已过滤关页 `ERR_ABORTED`）、未出现 `main` 缺失。

## 4. 千分之八抽样与火焰图

抽样 39 页的桌面火焰图（忙时，已排除 idle）：

- 总忙时 17.9 s，idle 51.4 s。
- `(program)`（原生解析/布局/绘制）12.2 s，是最大头。
- `updateTopState` 1.45 s，出现在 32/39 页；每次跨过滚动阈值都因 `<html>` 类变化触发整页样式重算，大页面单次 50–70 ms。
- MathJax（`tex-svg.js`）约 2.9 s，集中在 5 个公式页；`parse`、`setAttribute`、`defineChars`、`fontSize` 等。
- `theme-init.js` 131 ms、`nav.js` 86 ms、`littlefoot` 65 ms、`footnotes` 66 ms、`toc.js` 52 ms、`search.js` 46 ms。
- 最忙页面（按忙时）：`/en/d/deductivism-mathematics/` 2.11 s、`/en/q/questions/` 1.91 s、`/en/m/metaphysics-massexpress-challenges-mereological-essentialism/` 0.83 s、`/en/a/anaxagoras/` 0.70 s、`/en/k/kilvington/` 0.67 s。

移动端 4× 降速抽样：

- 总忙时 53.7 s，idle 48.8 s；`(program)` 41.8 s。
- MathJax 约 2.2 s、GC 574 ms、`updateTopState` 289 ms、`footnotes` 270 ms、`littlefoot` 227＋222 ms。
- `russell` 的 idle 7.0 s 对应 TTFB 网络等待，不是脚本。

修复后线上复测（同一页面、同一采样口径）：

- `questions`：`updateTopState` 71.9→0 ms；`kilvington`：54.0→0 ms；`sartre`：60.0→3.0 ms；`russell`：13.5 ms。
- `/en/b/bell-theorem/`（239 个公式）、`/en/c/common-knowledge/`（1,173 个）、`/en/d/disjunction/`（379 个）控制台与 404 均为 0。
- `/ren-ming-biao/` 26 张表全部进入滚动容器，文档横向溢出 84→0；`/shu-yu-biao/` 241→0。

## 5. 本轮修复

- `b34d0be` 搜索：Pagefind 截断回退门。按公开 API 复核命中证据：正文/标题有词以查询词开头，或页面在 `"查询词"` 精确结果集内（同词干）；两者皆无即丢弃；CJK 查询跳过。
- `6e1f392` 数学／性能：移除 MathJax 4 已不存在的 `options.safe`；贴顶态类从 `<html>` 收窄到顶栏、本地导航与目录按钮，首帧类在 `theme.js` 中转移后移除。
- `2df6eca` 数学／布局：补齐 7 个按需 TeX 扩展（boldsymbol／braket／bussproofs／mhchem／extpfeil／unicode／color）与 mhchem 字体；正文宽表包 `.sep-table-wrap` 横向滚动容器（`width:max-content`＋`min-width:100%`），无 JS 时保留窄屏 `display:block` 兜底。
- `4733fb3` 布局：窄屏 MathJax 外层 `.sep-math` 成为横向滚动容器（display 公式块级、行内公式行内块），修复宽公式把正文撑宽/裁切；移动端 110 个溢出页定向复扫归零。
- `f13f866` 工具：第三方锁按相对路径字符串排序，修复 Windows/Linux 因 `Path` 排序大小写规则不同造成的 newcm 字体聚合哈希漂移；主题 CI 已绿。

## 6. 未决：prooftree 页残余控制台消息（补遗见 §8）

`/en/l/logic-propositional/` 仍有 12 条 `TypeError: Cannot read properties of null (reading 'getAttribute')`（`getSemantics`／`getFormulas`）与 12 条 `Noise` 日志，来自 bussproofs 解析；补遗已修正归因：两行定界符修复后整页仍未清零，残余来自同页其他 proof tree 形态与 SRE，详见 §8。

- 原缺陷：`en/l/logic-propositional.md:177、186` 的 `modus ponens` 与 `Nicod’s inference` 两行把定界符写成 `$...\(...$...\)` 混用，构建器按 `$` 切分后成为多个不完整 `sep-math` 片段；转换器的非贪婪 `MATH_RE` 在内层 `\)` 处提前截断。
- 已修：`a41241162` 改为平衡定界符扫描，并把这二行替换为单段 `$…$`（内层 `\(…\)` 保留）；线上 HTML 已见修正形式。单公式注入实测可正常出 `mjx-container`，但不能据此推断整页零消息。
- 上游 `html/logic-propositional/index.html:1181-1183` 是合法形式：`\(\begin{prooftree} ... \end{prooftree}\)`。
- 补丁池 C2 准入只收空白差与标记差，不收分隔符改写；转换器修复 + 两行输出修正走的是转换层，而非手改正文。

## 7. 证据

- `flame-desktop-all.svg`、`flame-mobile-all.svg`：39 页聚合火焰图（忙时）。
- `flame-desktop-*.svg`：最忙 5 页的单页火焰图（anaxagoras／deductivism-mathematics／questions／kilvington／metaphysics-…）。
- `summary.json`：逐页忙时/空闲与 top 函数。
- `desktop-console.json`、`mobile-console.json`：39 页抽样控制台原始记录（修复前）。
- `desktop-summary.json`、`mobile-summary.json`、`mobile-fix-summary.json`：全站/定向扫描的紧凑汇总（状态、控制台模式、溢出页、问题页）。
- `sample-pages.json`：固定种子抽样清单。
- 全站原始 JSONL 与汇总在扫描临时目录，未入库；报告只保留结论与抽样证据。

## 8. 补遗（2026-12-10，纠正 §6 归因）

### 8.1 prooftree 两行已修，但整页未清零

`a41241162` 已修转换器的嵌套 `\(…\)` 平衡匹配，并把 `en/l/logic-propositional.md:177、186` 两行替换为单段 `$…$`（内层 `\(…\)` 保留）；部署 `48531684930` 成功，线上 HTML 已见：

- `$\begin{prooftree} \AxiomC{\(\rA\supset\rB\)}\AxiomC{\(\rA\)}\BinaryInfC{\(\rB\)} \end{prooftree}$`
- `$\begin{prooftree} \AxiomC{\(\rA\)} \AxiomC{\(\rA|(\rB|\rC)\)} \BinaryInfC{\(\rC\)} \end{prooftree}$`

但线上控制台**仍有 12 条** `getSemantics` TypeError ＋ 12 条 `Noise`，因此 §6 把 12 条全部归因于这两行是**不完整**的。该页另有：

- 23 处 `\Axiom$…$`、13 处 `\UnaryInf$…$`、5 处 `\BinaryInf$…$`（非 `…C{}` 形态）；
- 12 条 SRE `Speech generation error` 警告（对有效 proof tree 重建语义树失败）。

剩余错误来自这些 proof tree 形态与 SRE，需另行处置：

1. 让构建器/主题加载上游 `html/<slug>/local.js` 的 `macros` 与 `loader.load`（`bussproofs`／`extpfeil`／`centernot`），再评估 `\Axiom$…$` 是否仍失败；
2. 或在转换器里把 proof tree 规范为 `\AxiomC{\(…\)}` 等带 C 形态；
3. SRE 警告需单独裁定（关闭语音会损无障碍，不建议顺手改）。

### 8.2 宏配置缺口（既有保真问题）

主题 `math.js` 只设置定界符/fonts，不加载上游 `local.js`。`local.js` 定义 `rA`／`rB`／`CPC` 等宏并加载 `bussproofs`／`extpfeil`／`centernot`；缺失时 `\rA` 被 TeX 解释为 `\r`（重音）＋ A，**静默渲染成错误字形而非控制台错误**。这是既有内容保真问题，不是本轮引入，也会影响其他带 local 宏的词条；需页面级宏加载或转换层宏展开方案，单列任务处理。

### 8.3 格式检查补遗

- `check_format_closure.py en/l/logic-propositional.md` 报 9 条 `html-entity`（未转义 `&`），行号 53、173、207、231、251、457、557、612、718；均为本次两行之外的**原有**问题，未纳入本轮修改，故该文件格式闭合**不是全绿**。
- `en_integrity.py logic-propositional`：`problems` 为空。
- `check_en_patches.py --slug logic-propositional --strict`：无失配。
- 转换器单测 `tools/tests/test_yuanwen*.py`：127 项通过（含新增嵌套定界符用例）。

### 8.4 重生成策略说明

直接重跑 `tools/yuanwen.py logic-propositional` 会额外产生 81 行漂移（列表符 `*`→`-`、表头分隔宽度、H1 空行、页脚 Friends 表由 HTML 转 Markdown 表），与本次 bug 无关。故采用**只替换两行**的最小修正，并在 `baseline/entries.json` 更新该词条 `sha256`／`converted_at`；转换器本身已修，后续全量重转如需采纳格式漂移，应另立批次。
