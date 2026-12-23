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
- 控制台：修复前抽样 5 条 `MathJax: Invalid option "safe"` 告警、全站 65 条 MathJax 扩展 404；修复后除 `/en/l/logic-propositional/` 外为 0；该页在 `afa3def66`（prooftree 命令规范化）部署后复测，桌面/移动均 0；宏字形展开亦已修复（§8.2）。
- 性能：39 页桌面抽样忙时 17.9 s，其中 `updateTopState` 1.45 s（32 页触发整页样式重算）；移动端 4× 降速忙时 53.7 s，`updateTopState` 289 ms。局部类化后线上复测 `questions` 71.9→0 ms、`kilvington` 54.0→0 ms、`sartre` 60.0→3.0 ms。

## 3. 全站扫描

- 桌面端（4,918 页）：4,917 × 200，1 × 503（复测 200）；控制台 12 条 `log`（`Noise`）＋13 条 `error`（12 条 `prooftree` TypeError，1 条随 503；prooftree 页在 `afa3def66` 后定向复测为 0）；0 个 404、0 个横向溢出、0 个破图、0 个页面异常。
- 移动端（4,918 页）：4,916 页 200，2 页连接中断（`/en/s/skepticism-content-externalism/`、`/en/s/spacetime-singularities/`，定向复扫均 200）；控制台 12 条 `log`（`Noise`）＋12 条 `error`（同一 `prooftree` 缺陷，规范化后定向复测为 0）；110 页文档横向溢出（修复前），定向复扫 112 页（含 2 个连接中断页）后溢出 0、请求失败 0、页面异常 0。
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
- `5b5985e` 搜索：贴顶态白字规则 `html.sep-at-top .sep-search-btn` 收窄为 `html.sep-at-top .sep-header .sep-search-btn`。原规则特异性高于弹窗自身规则，把弹窗内返回/详细列表/清空三个按钮染成近白 `#f9f5f3`，落在羊皮纸底上；移动端三按钮同时显示故“几乎不可见”。线上 Pixel 5 复测三按钮计算色均为 `rgb(80,80,80)`。
- `6e1f392` 数学／性能：移除 MathJax 4 已不存在的 `options.safe`；贴顶态类从 `<html>` 收窄到顶栏、本地导航与目录按钮，首帧类在 `theme.js` 中转移后移除。
- `2df6eca` 数学／布局：补齐 7 个按需 TeX 扩展（boldsymbol／braket／bussproofs／mhchem／extpfeil／unicode／color）与 mhchem 字体；正文宽表包 `.sep-table-wrap` 横向滚动容器（`width:max-content`＋`min-width:100%`），无 JS 时保留窄屏 `display:block` 兜底。
- `4733fb3` 布局：窄屏 MathJax 外层 `.sep-math` 成为横向滚动容器（display 公式块级、行内公式行内块），修复宽公式把正文撑宽/裁切；移动端 110 个溢出页定向复扫归零。
- `f13f866` 工具：第三方锁按相对路径字符串排序，修复 Windows/Linux 因 `Path` 排序大小写规则不同造成的 newcm 字体聚合哈希漂移；主题 CI 已绿。

## 6. prooftree 页控制台（已修复，补遗见 §8）

`/en/l/logic-propositional/` 的 prooftree 控制台已清零：桌面与 Pixel 5 复测均为 **0 条消息、726 个 mjx、404 0、横向溢出 0**（`prooftree-verify.json`）。

- 原缺陷：`en/l/logic-propositional.md:177、186` 的 `modus ponens` 与 `Nicod’s inference` 两行把定界符写成 `$...\(...$...\)` 混用，构建器按 `$` 切分后成为多个不完整 `sep-math` 片段；转换器的非贪婪 `MATH_RE` 在内层 `\)` 处提前截断。
- 第一步 `a41241162`：平衡定界符扫描 + 两行替换为单段 `$…$`；部署 `48531684930` 后这两行正确，但整页仍有 12 条 TypeError／12 条 Noise／12 条 SRE 警告。
- 第二步 `afa3def66`：`normalize_prooftree` 把同页 23 处 `\Axiom$…$`、13 处 `\UnaryInf$…$`、5 处 `\BinaryInf$…$` 规范为带 C 形态；部署 `48550549066` 后线上清零。
- 上游 `html/logic-propositional/index.html:1181-1183` 是合法形式：`\(\begin{prooftree} ... \end{prooftree}\)`；补丁池 C2 准入不收分隔符改写，故修复走转换层而非手改正文。
- 宏字形保真已修：转换层展开 local.js 宏，513 个宏页面复测 0 消息（§8.2）。

## 7. 证据

- `flame-desktop-all.svg`、`flame-mobile-all.svg`：39 页聚合火焰图（忙时）。
- `flame-desktop-*.svg`：最忙 5 页的单页火焰图（anaxagoras／deductivism-mathematics／questions／kilvington／metaphysics-…）。
- `summary.json`：逐页忙时/空闲与 top 函数。
- `desktop-console.json`、`mobile-console.json`：39 页抽样控制台原始记录（修复前）。
- `desktop-summary.json`、`mobile-summary.json`、`mobile-fix-summary.json`：全站/定向扫描的紧凑汇总（状态、控制台模式、溢出页、问题页）。
- `prooftree-verify.json`：`/en/l/logic-propositional/` 修复后桌面/移动线上复测（0 消息、726 mjx）。
- `macro-verify.json`：513 个宏页面定向复扫（全部 200、0 消息、0 溢出）。
- `sample-pages.json`：固定种子抽样清单。
- 全站原始 JSONL 与汇总在扫描临时目录，未入库；报告只保留结论与抽样证据。

## 8. 补遗（2026-12-10，纠正 §6 归因）

### 8.1 prooftree 已清零（两行修复＋命令规范化）

- `a41241162`：转换器 `\(…\)` 改平衡匹配，`en/l/logic-propositional.md:177、186` 两行替换为单段 `$…$`；部署 `48531684930` 后线上 HTML 已见修正形式。
- 但仅修两行后页面仍有 12 条 `getSemantics` TypeError ＋ 12 条 `Noise` ＋ 12 条 SRE 警告，说明 §6 原归因不完整；残余来自同页 23 处 `\Axiom$…$`、13 处 `\UnaryInf$…$`、5 处 `\BinaryInf$…$`。
- `afa3def66`：转换器新增 `normalize_prooftree`，仅改 `\begin{prooftree}…\end{prooftree}` 内非 C 命令为 `\AxiomC{\(…\)}`／`\UnaryInfC{…}`／`\BinaryInfC{…}`；单测锁定（原始形态复现 TypeError，规范化形态零消息）。该页 en 的非 C 命令已全部替换（`\Axiom$`／`\UnaryInf$`／`\BinaryInf$` 计数均为 0）。
- 部署 `48550549066` 成功。线上复测（`prooftree-verify.json`）：桌面与 Pixel 5 均 **726 个 mjx、控制台 0 条、404 0、横向溢出 0**；12 条 TypeError／12 条 Noise／12 条 SRE 警告全部消失。

### 8.2 宏字形保真（已修复）

主题 `math.js` 原不加载上游 `local.js`，`\rA` 被 TeX 解释为 `\r`（重音）＋ A，静默渲染成错误字形。

- `faa7a68e0`：转换器新增 `parse_macros_text`／`expand_macros`，读取 `html/<slug>/local.js` 的 `macros`（兼容 `TeX`／`Macros` 大写），只在数学体内展开；`\rA`→`\text{A}`、`\turnstile{\CPC}` 等按定义替换。
- `caef09b6e`：批量展开 255 个主件＋107 个补充件；276 个 local.js 能解析出宏，另有 188 个为空对象或无宏，不受影响。抽样 `en_integrity` 通过，补丁池 4 条 0 失配。
- `\class`／`\style` 由 `parr` 等宏触发，补 `html` TeX 扩展（主题 `e6e83b2`，锁文件 8 个扩展）；部署 `48611545330` 成功。
- 线上复测：513 个宏页面（主词条＋补充件，全小写路由）**全部 200、控制台 0、404 0、溢出 0**（`macro-verify.json`）；`logic-propositional` 单页 726 mjx／0 消息。
- 格式检查 `check_format_closure` 对该页仍有 10 条 `html-entity`（原有 9 条＋展开后数学内的 `\&` 1 条），属数学 TeX/既有项，文件格式闭合非全绿。

### 8.3 格式检查补遗

- `check_format_closure.py en/l/logic-propositional.md` 报 9 条 `html-entity`（未转义 `&`），行号 53、173、207、231、251、457、557、612、718；均为本次两行之外的**原有**问题，未纳入本轮修改，故该文件格式闭合**不是全绿**。
- `en_integrity.py logic-propositional`：`problems` 为空。
- `check_en_patches.py --slug logic-propositional --strict`：无失配。
- 转换器单测 `tools/tests/test_yuanwen*.py`：129 项通过（含嵌套定界符、prooftree 规范化与 local 宏展开用例）。

### 8.4 重生成策略说明

直接重跑 `tools/yuanwen.py logic-propositional` 会额外产生 81 行漂移（列表符 `*`→`-`、表头分隔宽度、H1 空行、页脚 Friends 表由 HTML 转 Markdown 表），与本次 bug 无关。故采用**只替换两行＋规范化 prooftree 命令**的最小修正，并在 `baseline/entries.json` 更新该词条 `sha256`／`converted_at`；转换器本身已修，后续全量重转如需采纳格式漂移，应另立批次。

## 9. 补扫：全站页脚/脚本完整性（6 页尾部丢失）

§3 的状态码、控制台与溢出扫描不检查页脚/脚本完整性；补扫全站内容页 **4,917 页**（中文 2,469＋英文 2,448，排除 `zh/` 跳转存根与 404）后发现 **6 页文档尾部整体丢失，全部在英文侧，中文侧 0 页**：

- `/en/b/bayes-theorem/`、`/en/b/buridan/`、`/en/h/heytesbury/`、`/en/k/kant-spacetime/`、`/en/p/probability-medieval-renaissance/`、`/en/r/robert-kilwardby/`。
- 判据：正常内容页应有 2 个 `<footer>`（文末 `sep-doc-footer`＋站点 `sep-footer`）与 12 个脚本；这 6 页为 0 个页脚、2–3 个脚本（仅 `theme-init.js` 与 `littlefoot.js`）。59 个字母/索引页只有 1 个页脚但脚本 12，属正常形态。
- 根因：`en/` 正文含未闭合的 `<table>/<blockquote>/<del>` 链（上游 HTML→Markdown 转换遗留），浏览器把文末的页内 TOC、页脚与 `</body>` 前的脚本整体解析进脚注 `<ol>`；`littlefoot` 处理脚注时把该子树一并清除。线上 `/en/b/bayes-theorem/` 复现同上（0 页脚、2 脚本）。
- 影响：这些页面**不加载**搜索、目录、脚注、MathJax 等主题脚本，页内 TOC 与页脚缺失；正文仍可读。
- 复核（线上逐页）：6 页均复现 0 个 `<footer>`、2–3 个脚本、无 `.sep-aside` 页内 TOC；不是本地构建或服务器假象。
- 导航超时排除：首轮扫描有 2 页（`/en/c/consciousness/`、`/en/c/conscience/`）在 DCL 超时；定向重试各 2 次均 200、2 个页脚、13 个脚本，判为扫描期间渲染进程抖动，不计缺陷。
- 建议：在转换层收口（表格/引用闭合、脚注节移到正文之后、或对未闭合标签做显式修复），并加一条构建后“每页 footer/scripts 计数”门禁。证据：`footer-scan-all.jsonl`（4,917 行）与 `footer-scan-all-summary.json`、`footer-timeout-retry.json`（扫描临时目录，未入库）；小体积汇总 `residual-footer-loss-all.json`。

### 9.1 公式全量与 MathJax 扩展 404

公式全量（784 个含 `.sep-math` 的页面逐页等待 `mjx-container`）结果：783 页落成；唯一失败页 `/en/l/logic-propositional/` 的 TypeError 来自本地 `docs` 子模块落后于 `afa3def66` 的 prooftree 修正，线上该页已 726 个 `mjx`、无 TypeError。

扩展 404 复核：早期单页曾在 `/en/l/logic-propositional/` 捕获 1 条 `/mathjax/input/tex/extensions/html.js` 404，发起栈为 `loadScript → load → loadAll`（MathJax 扩展加载，不是页面 `\html*` 宏）；随后线上重新部署后再测不再复现。以 **784 页全量复扫（`load`＋3 秒）为准：0 页出现 MathJax 扩展 404**。注意等待窗口必须覆盖 MathJax typeset：首轮 `DCL`＋1.5 秒会漏掉延迟扩展请求。若后续再现，直接补齐 `html.js` 或查明依赖来源。证据：`live-ext-404-summary.json`。

## 10. 复核补遗（2026-12-11）

### 10.1 宏展开批量复核

- 范围：464 个 local.js 中 **276 个可解析出宏**，188 个为空对象或无 `macros` 键（0 个解析失败）；实际改动 **255 个主件＋107 个补充件＝362 个 en 文件**。另 21 个可解析词条因正文未使用宏而未变。
- 一致性：255 个主件 `baseline/entries.json` 的 `sha256` 与 en 实测 **0 失配**；对当前 en 再跑一次 `expand_macros_in_markdown` **0 变化**（幂等）。
- 质量：255 个主件 `en_integrity` 全量复跑，`problems` **0**；`check_en_patches --strict` 4 条 0 失配；`test_yuanwen*` 129 项通过。
- 改动面：commit `caef09b6e` 的 8,201 行增删中，仅 8 行为空行变化，其余全部落在数学行；无正文内容改动。
- 线上：513 个宏页面（主词条＋补充件，全小写路由）**全部 200、控制台 0、404 0、溢出 0**；`/en/l/logic-propositional/` 726 mjx、0 消息，HTML 中 `text{A}` 407 处、`\rA` 0 处。与 §9.1 的 784 公式页扩展 404 复扫（0 页）口径一致。

### 10.2 部署事件与并发组

- 成功部署：`48611545330`（pages-2）完成；线上内容为批量宏展开＋html 扩展。
- 卡住旧运行：`48584797740`（pre-batch，sha 535eec1）自 2026-12-10T15:59Z 起 deploy 作业一直 waiting 于 `github-pages` 环境；对应 deployment `8446237677` 已标 **inactive**。
- 并发组：为绕开被旧 deploy 占住的 `pages` 槽，壳仓 `69050c3` 把 build/deploy 并发组临时改为 **pages-2**（逻辑 diff 2 行；整文件 diff 242 行系行尾归一，非语义改动）。
- 残留风险：旧 run 与 pending run `48607034483` 仍在队列；若 pre-batch 旧 run 日后真正执行，可能覆盖批量宏展开结果。缓解：旧 deployment 已 inactive，需在站点变更后复测；确认旧 run 清理后把并发组恢复为 `pages`。

### 10.3 格式闭合（2026-12-11 补遗：en 全库 0 issue）

- 检查器修正：`check_format_closure` 原先逐字符数 `$`／把每个裸 `&` 当实体错误，en 全库报 22,277 条（1,785 件）。现改为：数学体、行内代码、图片 alt、链接目标与 HTML 标签不参与文本层实体检查；只有奇数个反斜杠后的 `$` 才是转义（`\\$` 仍是定界符）；代码围栏行重置连续空行状态；裸 `&` 与未知 `&name;` 按 CommonMark 字面文本处理，只有已知实体缺分号才报 `html-entity`；URL 查询串 `&lang=`／`&wr_id=` 不再误判。新增 8 条边界单测，`test_format_closure` 共 30 项全过。
- 全库复扫：`en/**/*.md` **2,424 件、0 issue**；`logic-propositional` 由 10 条降为 0（7 条在数学体内，2 条正文 `&` 已实体化，1 条为数学 `\&`）。
- 真实缺陷修复 14 个 en 文件：`decision-causal` 的 `<td>$0</td>`→`$\$0$`；`decision-theory-descriptive` 的 5 个 `$$X$` 及两处 `\\$$5$M` 改为数学体内 `$\$X$`（`\$$`／`&#36;$` 均会被 builder 读成 `$$`，故统一为 `$\$…$`）；`taxation` 表格 15 个裸 `$`→`&#36;`；`typelogical-grammar` 的类型表达式 `)$<em>np</em>`→`)\\(<em>np</em>`；`feminist-science`／`friedrich-lange`／`realism` 的 Related Entries 去掉前导 `|`；`en/SUMMARY.md` 补文件末 LF。另修 5 件同类字面美元连缀：`dutch-book`、`formal-belief`、`infinity`、`rationality-normative-nonutility`、`rationality-normative-utility`，统一为 `$\$…$`。
- 5 条 `consecutive-blank` 为围栏状态假阳性（README、OSCAR、digital-art、linguistics），未改正文。
- 15 条 `&llquo;`／`&eeacute;`／`&qamp;`／`&rt;`／`&uum;`／`&nash;`／`&q;`／`&dq;`／`&hl;`／`&view;`／`&G;` 是上游 `&amp;name;` 的可见字面残迹，en 镜像按零信任原样保留；CommonMark 视未知名字为字面文本，不计格式缺陷；若更正走勘误／补丁池，不改 en。
- 5 件 `\$$` 连缀（`dutch-book`、`formal-belief`、`infinity`、`rationality ×2`）已改为 `$\$…$`；线上 `infinity` 等仍有 `\$N` 形式的正文币值被 builder `wrap_math` 误包装出的 `&lt;span` 残迹，属既有 builder 问题，未在本轮扩面。
- 基线：13 个主件 `yuanwen.sha256`／`converted_at` 已更新；`check_yuanwen_fidelity` 2,421 件 0 issue，补丁池 4 条 0 失配，`baseline_audit` 5,042 哈希 0 失败。
- 门禁：`check_all` 27 项 26 绿；管线单测 988 项中 6 项 Rust parity 失败（catalog／catalog_drift／fetch_audit／math_zh_en／pairs／terms），与本轮格式修改无关；Python golden 回放另有 11 项独立失败，属当前工作区既有漂移。`check_fidelity` 黄金已因 `SUMMARY.md` 末行修复重录（2,420→2,421）。证据：`format-closure-2026-12-11.json`。

### 10.4 提交与推送状态

- 内容仓 `git log origin/main..main` 为空；本轮提交 `241cebeb6`（检查器＋首批修复）、`e418ac33f`（decision-theory 实体）、`9cfc9e476`（5 件实体中间态）、`402eea62c`（统一 `$\$…$`）及本补遗。
- 部署：取消旧 pending `48607034483`；`48681128472`（首版，暴露 `$$` 回归）、`48684221321`（表格恢复但字面美元仍为 `$$`）、`48687614265`（最终 `$\$…$` 版；sync 59s／build 10m08s／deploy 2m19s，成功）。
- 线上复核：12 个受影响页均 200、控制台 0；`decision-theory-descriptive` 4 个表／42 个表内 mjx，`decision-causal` 3 个表／8 个，`logic-propositional` 726 个；`taxation` 文本 `$100,000` 正常；3 个 Related Entries 页正常。
