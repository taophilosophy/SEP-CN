## 逐主题详审（组1）：第 1 章 tabi 审计（commit `48e5d3e`）

#### A. 基本事实与时代兼容性

- **许可证**：MIT。`LICENSE:1-3` 为 `MIT License / Copyright (c) 2023 Óscar Fernández`；`theme.toml:3` `license = "MIT"`。无 `REUSE.toml`、无 `LICENSES/` 目录，未发现独立 SPDX/REUSE 元数据；内嵌第三方资源各自保留声明（如 `sass/main.scss:31` Inter 字体注明 SIL Open Font License 1.1，`static/js/searchElasticlunr.js:6` elasticlunr MIT 头注释）。
- **代码借鉴边界**：MIT 与 BSD-2-Clause 兼容。复制模板、Sass、JS 代码时保留原 MIT 版权声明并登记来源/commit 即可；概念借鉴更无限制。
- **`theme.toml`**：`min_version = "0.23.6"`（`theme.toml:7`），`demo = "https://welpo.github.io/tabi"`（`:10`），`[author]` 完整（`:13-15`）。`[extra]` 从 `:21` 到文件末 `:455`：主体平铺约 70 个 snake_case 键，同时混用子表分组：`[extra.analytics]`（`:313`）、`[extra.giscus]`（`:337`）、`[extra.utterances]`（`:355`）、`[extra.hyvortalk]`（`:366`）、`[extra.isso]`（`:378`）、`[extra.webmentions]`（`:391`）、`[extra.hcard]`（`:435`）。
- **字段规范与文档优点**：几乎每个选项都有英文注释说明默认值、层级覆盖关系（page > section > config）和文档链接；明确警告 `lowcontrast_*` 皮肤对比度不足（`theme.toml:40-43`），把警告写进默认值旁非常值得学习。`theme.toml` 与演示站 `config.toml` 的 `[extra]` 是两份手工同步副本：`.githooks/pre-commit:19` 只检查“`config.toml` 和 `theme.toml` 中 `[extra]` 的行数相同”，不看键名与值是否一致（键改名后行数不变照样漏检）。
- **目标 Zola 版本与语法**：四款中要求最新（精确对齐 Zola 0.23.6）。全面使用 Tera 2 `{% component ... %}`（`templates/components/` 下 26 个文件，无 `templates/shortcodes/` 目录），使用 `@lang`、`@config`、`@page` 等隐式上下文参数（如 `templates/components/translate.html:19` `{% component translate(key: string, @lang: string, number = "", @language_strings = {}, default = "", replace = true) %}`），组件调用写作 `{{< translate ... />}}` / `{{< table_of_contents ... />}}`（如 `templates/components/table_of_contents.html` 被 `templates/partials/extra_features.html:17` 调用）。

#### B. 实际构建测试

- 原样副本执行 `zola --root .../tabi build --output-dir .../tabi/out`：
  - 退出码：**0**
  - 输出日志：`Building site... -> Creating 79 pages (0 orphan) and 19 sections. Done in 10.1s.`
  - 产物：HTML 文件 **204** 个（多语言 en/es/ca/ar 与分页/标签/作者页），`out/` 总大小 **54 MB**。体量主要来自演示站自带截图与词条配图（`out/es` 16 MB、`out/ca` 15 MB、`out/projects` 8.5 MB、`out/blog` 5.5 MB），其余主要是 `out/js` 3.5 MB、`out/fonts` 1.6 MB、搜索索引 `search_index.es.json` 656 KB 与 `search_index.en.json` 620 KB。
  - 无需预跑 npm/bun/外部 Sass 编译：仓库已提交预编译的 `main.css` 所需 Sass 源与压缩版第三方 JS/CSS，使用者直接 `zola build` 即可，符合“使用者 zola build 即可”原则。
- 产物 CSS 统计（`out` 下全部 21 个 `.css` 文件合计）：原始 **163,734 B**，gzip 合计 **71,414 B**。Zola 0.23.6 的 Sass 编译产物本身是压缩后的单行 CSS（实测 `main.css` 首字符为 `:root{--admonition-note-border:...}`）：
  - `main.css`：raw **58,094 B** / gzip **13,637 B**（编译期压缩，无需预跑 sass 压缩）
  - `inter_subset_en.css`：raw **26,541 B** / gzip **20,022 B**；`inter_subset_es.css`：raw **28,741 B** / gzip **21,673 B**。这两个子集 CSS 内嵌 base64 字体，导致 gzip 压缩收益只有约 20%–25%，且作为 `<link rel="stylesheet">` 阻塞首屏加载（`templates/partials/header.html:38-45`）。
  - `custom_subset.css`：raw 9,905 B / gzip 7,489 B；`katex.min.css`：raw 25,153 B / gzip 3,634 B；另有 12 个皮肤 CSS（`out/skins/*.css`）和评论 CSS（`isso.css` 8,016 B 与 `isso.min.css` 4,489 B 同时存在于产物——源文件与压缩版双份进 `static/`）。
- 产物 JS 统计（`out` 下全部 70 个 `.js` 文件合计）：原始 **3,492,921 B**，gzip 合计 **1,194,138 B**。注意大头是按需开关默认关闭的库（因为放在 `static/` 会被 Zola 原样复制到所有站点 `public/`，与页面是否引用无关）：

#### C. 配置与默认值模式

- **默认值位置**：三层并存——`theme.toml [extra]`（大部分布尔/字符串默认值）、模板内 `default(value=...)`、以及自研 `evaluate_setting_priority` 组件的 `default_global_value` 参数。部分选项在 `theme.toml` 中被注释掉（如 `# toc = false` `theme.toml:166`、`# social_media_card` `:221`），只在演示 `config.toml` 中给出示例值，导致“默认值表”与“注释示例”边界不完全清晰。
- **`default` 与布尔 `false`（实测纠正误区）**：tabi 使用 `default(value=true)` 的地方如 `templates/partials/footer.html:109`（`config.extra.show_remote_source | default(value=true)`）、`templates/partials/content_security_policy.html:13`（`serve_local_mermaid | default(value=true)`）——见第 0 章探针，Tera 的 `default` 不会吞掉用户写的 `false`，行为安全。
- **真正值得关注的是它的三级优先级组件 `evaluate_setting_priority`**（`templates/components/settings.html:13-83`）：
  - 优先级 `page.extra[setting]` → 最近祖先 section（或嵌套父页面）`extra[setting]` → `config.extra[setting]` → `default_global_value`（注释 `:4`）。
  - 关键行 `:74-79`：`{%- for value in priority_order -%}{%- if value != "" -%}{%- set_global output = value -%}{%- break -%}{%- endif -%}{%- endfor -%}`。用空串作“未设置”哨兵，`false` 不等于 `""`，所以页面写 `katex = false` 能覆盖分区/全站的 `katex = true`。
  - 代价与复杂度：父分区解析写了 35 行路径推算与多次 `load_data`/`get_section`/`get_page`（`:20-54`，且循环内用 `set_global` 修改外层变量）；调用方必须把组件输出捕获进字符串变量再 `| trim == "true"` 或 `| trim == "false"` 转回布尔（如 `templates/base.html:21,25`、`templates/partials/extra_features.html:44-45`），同一个文件里反复出现 4 行模板代码判一个布尔开关，可读性成本明显。同时它只查祖先链（`page.ancestors | last` 最近祖先，`:23-25`）加路径回退，语义对普通文档站足够。
  - 对比：`zola-sep` 的 `templates/components/setting.html` 已实现同类三级覆盖（page → parent section → `config.extra.sep` → fallback），同样正确处理显式 `false` 与空串，且模板调用比 tabi 更短；这块属于英雄所见略同，不需要改换范式。

#### D. 模板架构与 Tera 用法

- **块结构与扩展点**：`templates/base.html:28-43` 结构为 `head`（include `partials/header.html`）→ `<body dir=...>` → skip-link → `nav` → `.content#main-content`（`{% block main_content %}`）→ `footer` → `tabi/extend_body.html`。`partials/header.html:188` 有 `{% include "tabi/extend_head.html" %}`，默认文件 `templates/tabi/extend_head.html`（120 B，仅一行注释）说明用户可在自己站点的 `templates/tabi/extend_head.html` 覆盖它来注入额外 head 标签而不必整份覆盖 `base.html` 或 `header.html`。这个**命名空间隔离的官方扩展钩子**（`tabi/extend_head.html`、`tabi/extend_body.html`）比让用户覆写整个 partial 干净得多，尤其适合 `zola-sep` 的“通用核心＋SEP 预设钩子”思路（zola-sep 目前通过 `presets/` 模板和 `head_extra` 注入，也可补充公开命名的 extend 钩子）。
- **卫生上下文与 Tera v2 特性**：组件显式声明类型与 `@` 上下文参数（`translate.html:19`、`rel_attributes.html:1`），不依赖全局隐式状态穿透；大量使用展开语法 `{{ <component ... /> }}` 或 `{{< component ... />}}`（如 `page.html:108` 标题支持行内 Markdown：`{{ page.title | markdown(inline=true) | safe }}`，这对含代码符号的词条标题很实用，但也意味着标题里的 Markdown 链接会直接变成 HTML）。
- **`page`/`section` 未定义上下文的归一**：`base.html:11-15` 在模板开头把未定义的 `page`/`section`/`term`/`taxonomy`/`paginator` 统一设为 `{}`，再用 `current_path is defined` 判定 404（`:17` `is_404 = not current_path is defined`），下游模板就不需要到处写 `page?.extra`（下游仍普遍写了 `page?.extra`，防御冗余但无害）。注意这个归一也让后续 `if page` 判断必须先像 `extra_features.html:2-3` 那样判空表（`page = {}` 在 Tera 中空 map 求值为假，所以 `if page` 仍可行，`page` 的键访问要靠 `default`）。
- **URL 生成与子路径部署**：大量静态资源、菜单、feed、canonical 都走 `get_url`（`header.html:17,27,79,155` 等），未发现 `href="/..."` 写死根路径的模板（grep 无结果）。但有几处绕过 `get_url` 的绝对 URL 拼接：

#### E. 搜索

- **方案**：Zola 原生 `build_search_index = true` + **elasticlunr**（`index_format = "elasticlunr_json"`，`config.toml:33`），不用 Fuse.js/Pagefind/Algolia。支持两种索引格式：`elasticlunr_json`（运行时 fetch JSON）和 `elasticlunr_javascript`（生成 `<script src="search_index.<lang>.js">` 预挂 `window.searchIndex`，`header.html:170-172`）。
- **触发与懒加载（有亮点）**：
  - 弹窗组件 `templates/partials/search_modal.html:1-30`（放在 `footer.html:126` 全站加载，class 带 `js` 以便无 JS 隐藏）。
  - 索引按需拉取且做**悬停/触摸预热**：`static/js/searchElasticlunr.js:2738-2740` 绑定 `mouseover`、`touchstart`（`{ passive: true }`）到 `loadSearchIndex`，用户鼠标移向搜索按钮时就开始下载索引，点下打开弹窗时通常已就绪；`searchIndexPromise` 单例缓存 Promise（`:2742-2769`）防重复请求。这是所有四款主题里搜索索引预热时机设计最好的。
  - 搜索脚本本身和词干插件仍在每页 `<head>` defer 加载（`header.html:175-184`），其中非英文语言加载 `lunrStemmerSupport.min.js` 和 `lunr.<lang>.min.js`。
- **快捷键与可访问性交互**：
  - 快捷键 `Cmd+K`（Mac）/ `Ctrl+K`（其它），根据 `navigator.userAgent` 判断平台并把按钮 `title`/`aria-label` 里的 `$SHORTCUT` 替换为实际组合键（`searchElasticlunr.js:2601-2621`，模板原文在 `templates/partials/nav.html:34` `Press $SHORTCUT to open search`），快捷键监听在 `:3129-3137` `preventDefault()`。
  - 键盘导航支持 `ArrowUp/ArrowDown/Home/End/PageUp/PageDown/Enter`，并且方向键与 Enter 都检查了 `!event.isComposing`（`:3167`、`:3198`）——**中文/日文输入法选词阶段按 Enter 或方向键不会误触发结果跳转**，这是面向 CJK 用户非常重要的细节。
  - 关闭时归还焦点给触发元素（`lastFocusedElement.focus()`，`:2630-2643`），Escape 关闭（`:2714-2717`），点击遮罩关闭（`:2705-2711`）。
  - 不足：`search_modal.html:1` 是 `<div role="dialog">` 而非原生 `<dialog>` 或 `aria-modal="true"`；Tab 焦点陷阱只在 `searchInput` 和 `clearSearchButton` 两个元素之间循环（`searchElasticlunr.js:3140-3149`），清屏按钮是 `<div tabindex="0" role="button">`（`search_modal.html:10`）而非 `<button>`，背景内容仍可能被读屏光标访问。

#### F. 数学

- **库与托管**：KaTeX，本地自托管于 `static/`（`katex.min.js`、`katex.min.css`、字体与 `mhchem.min.js`），默认 `serve_local_mermaid` 只管 mermaid；KaTeX 总是本地加载（`templates/partials/extra_features.html:46-50`），与 README“本地托管更安全性能更好”一致。
- **按需加载逻辑**：通过 `evaluate_setting_priority` 解析 `katex`（默认 `false`），仅当解析结果为 `"true"` 时在页面尾部（`extra_features.html` 被 `page.html:379`、`section.html:71` 等在正文后 include）加载 `katex.min.css` 和 `katex.min.js`。检测到 `page.content` 含 `\ce{` 或 `\pu{` 时额外加载 `mhchem.min.js`（`extra_features.html:49-51`）——**按化学宏特征按需加载重型扩展**的思路值得借鉴。
- **渲染器藏在哪里（容易误判的点）**：源码里找不到独立的 `auto-render.min.js` 或 `katex-init.js`，但构建出的 `katex.min.js` 末尾追加了 auto-render 代码并注册了 `document.addEventListener("DOMContentLoaded", function(){ renderMathInElement(document.body) })`（实测 `tail` 确认；生成逻辑在 `scripts/upgrade-deps:158-162`）。默认定界符来自 auto-render 默认配置：`$$...$$`、`$...$`、`\(...\)`、`\[...\]` 以及 `equation`/`align`/`alignat`/`gather`/`CD` 环境；默认忽略标签 `script/noscript/style/textarea/pre/code/option`（实测压缩代码段确认），可避开代码块，用户须按文档用 `\$` 转义美元符号（`content/blog/markdown/index.md:41`）。
- **评价与代价**：把 `auto-render` 代码和启动调用直接拼接进 `katex.min.js` 末尾，导致产物 `katex.min.js` 不再是上游原版哈希可校验的文件，且所有逻辑耦合在一个压缩文件里——**不建议借鉴这种拼接方式**（zola-sep 用独立 `static/js/math.js` 驱动 MathJax 干净得多）。另两个可借鉴点：mhchem 内容探测加载、按页面开关控制数学资源；可指出问题：`katex.min.css` 放在页面末尾的 `extra_features.html`（`page.html:379`）才 `<link>`，会在首屏渲染后才加载公式样式，造成公式排版跳动，样式放 `<head>`、仅 JS 延后更合适。

#### G. i18n 与 RTL

- 原生 `i18n/*.toml` 21 个文件（非 Zola `trans` 机制，而是 `load_data` 自管），键扁平、含复数键（`zero_`/`one_`/`two_`/`few_`/`many_`）。`translate` 组件实现了阿拉伯语 6 态复数与斯拉夫语模 100 复数规则（`templates/components/translate.html:20-69`），并通过隐式参数 `@lang` 自动读取当前语言，所以 tabi 里复数判断能拿到正确语言（对比 duckquill 手动传参导致 94 处调用只有 3 处传 `lang`）。前端搜索 JS 复制了一套 `getPluralizationKey`（`searchElasticlunr.js:3070-3110`），靠人工保持两端同步（注释 `translate.html:16-18` 明确提醒“修改复数逻辑需同步 JS”）。
- `| safe` 用于翻译文本（`translate.html:73`），复数替换 `$NUMBER`（`:76-78`）。日期本地化走 `date_locale` 键 + Zola `date` 过滤器 UTS-35 格式（`config.toml:180-185` 支持 `date_formats` 按语言自定义长/短/归档日期格式）。
- 语言显示名来自各语言 TOML 中的 `language_name` 键（`templates/partials/language_switcher.html:26-29`），切换器当前语言名直接纯文本显示（`:13`），下拉结构为 `<details class="dropdown"><summary role="button" aria-haspopup="true">...<div class="dropdown-content" role="menu">` 内放 `role="menuitem"` 链接（`:2-3,11,33`）。把导航链接列表套上 `role="menu"`/`menuitem` 需要完整键盘方向键菜单导航支持，而普通网页导航更合适用普通列表链接；`summary` 原生已是 button 角色，覆盖 `role="button"` 多余。
- **RTL**：使用 Zola `text_direction(lang=...)`（但放在 `<body dir>` 而非 `<html>`，`base.html:30`），Sass 大量使用逻辑属性（`margin-inline-start`、`inset-inline-end`、`padding-inline` 等，`sass/parts/_aside.scss:6-27`、`sass/parts/_code.scss:69-104`），并有 `force_codeblock_ltr` 选项（默认 `true`）让 RTL 页面里的代码块保持 LTR（`theme.toml:90-93`、`base.html:21-26` 输出 `data-code-direction` 属性），这个细节对阿语/希伯来语文档站很实用。有阿拉伯语完整 UI 翻译（`i18n/ar.toml`）和 RTL 演示（`content/_index.ar.md`）。

#### H. 资源处理与性能

- **Sass**：`compile_sass = true`（`config.toml:6`）。`sass/main.scss:1-26` 用现代 `@use` 导入 26 个 `parts/_*.scss` partial（无旧式 `@import`），12 个皮肤在 `sass/skins/*.scss` 用 `@mixin theme-variables($theme)` 输出 CSS 自定义属性（`--primary-color` 等，`sass/skins/teal.scss:5-31`）。暗色模式三态完备：`[data-theme='dark']` 显式 + `@media (prefers-color-scheme: dark) { :root:not([data-theme='light']) }` 跟随系统（`teal.scss:23-31`）。Zola 0.23.6 编译 Sass 自动产出压缩 CSS。
- **暗色模式防 FOUC（优秀范例）**：`templates/partials/header.html:155-156` 在 `<head>` 中放一个**无 `defer`/`async` 的极小外部同步脚本** `js/initializeTheme.min.js`（源码 `static/js/initializeTheme.js` 仅 25 行 / 1,038 B）：读取 `localStorage('theme')` → 服务端 `data-theme` 默认 → `prefers-color-scheme` 媒体查询，在 `<body>` 解析前设置 `<html data-theme>`。既消除了暗色模式闪烁（FOUC），又**不需要任何内联 `<script>`**，完美兼容严格 CSP `script-src 'self'`。对比 duckquill 用 `defer` 加载 theme-switcher 导致闪烁、anemone 用内联脚本导致 CSP 需要哈希，tabi 这条路线对文档站最友好。小瑕疵：`initializeTheme.js:11` 的 `localStorage.getItem` 没有 try/catch，浏览器隐私策略禁用存储时会抛错中断后续 `data-theme` 设置。
- **缓存破坏与 SRI**：大量使用 `get_url(path=..., cachebust=true)`（`header.html:40,42,79,171,175` 等）。实测产物输出形如 `<link href="https://welpo.github.io/tabi/main.css?h=bb64d60212f7ef93597f" rel=stylesheet>`（查询串 `?h=` 形式）。它**只是 URL 查询参数缓存破坏，不是 SRI**——模板里没有 `integrity=` 属性；第三方 CDN 资源（mermaid CDN、iine）全部无 SRI。
- **第三方 JS/CSS 本地化与许可**：KaTeX、Mermaid、mhchem、elasticlunr、lunr 语言包、tinyseg、isso CSS 均本地化。`scripts/upgrade-deps`（369 行 Bash）＋ `.github/workflows/upgrade-deps.yml` 提供定时（每日 cron，`upgrade-deps.yml:13-14`）自动检查 KaTeX/mermaid 新版本、下载 tarball 提取、压缩并跑自定义修改、GPG 签名 git 提交并自动开 PR 的机制（`:25` 矩阵、`:39-48` GPG 签名、`:70-88` 执行升级并开 PR）。对于本地捆绑大体积第三方库的主题，这是比“手工下载扔进 static 永不更新”健康得多的维护模式。`scripts/upgrade-deps` 内还硬编码了 KaTeX/mermaid 版本探测与 CSS 字体 URL 改写函数。

#### I. 安全、可访问性、标准与开源规范

- **CSP（重视程度高）**：默认 `enable_csp = true`（`theme.toml:301`），通过 `<meta http-equiv="Content-Security-Policy">` 输出（`templates/partials/content_security_policy.html:1-2`），基础 `default-src 'self'`，`script-src`/`style-src` 默认仅 `'self'`（`theme.toml:290-297`），声称配服务器 header 可拿 Mozilla Observatory A+，并提醒用 Zola 内联高亮主题时需要 `style-src 'unsafe-inline'`（`theme.toml:289`）。
  - 动态拼接亮点：按启用的评论系统（giscus/utterances/hyvortalk/isso）、mermaid 本地/远程、iine、webmention、分析平台动态追加 `script-src`/`connect-src`/`frame-src`/`style-src`，并在 `zola serve` 模式自动加 `ws:`（`:64-67`，方便本地开发热重载）。最终用数组收集后 `| unique | join(sep=" ")` 去重（`:89-93`）——对比 duckquill 直接字符串拼接导致重复 token，tabi 的 `unique` 处理更稳。也可以在 Zola `serve` 模式下由 CSP 放行 live reload（`zola-sep` 的 `csp.html:11-12` 选择 `serve` 时干脆不输出 meta CSP，两种策略都可）。
  - 局限与不一致：meta CSP 不支持 `frame-ancestors`/`report-uri`（`zola-sep` 注释同样指出了这点）；内嵌 CSP 模板对每个页面重复计算几十个 `evaluate_setting_priority`（`:10-11` 等）增加渲染开销；虽然 `script-src` 默认只允许 `'self'`，主题里却存在内联脚本模板（见下）和远程无 SRI 脚本例外（iine 开启时加 `cdn.jsdelivr.net`）。
- **内联脚本与严格 CSP 兼容性**：主题自身主体脚本全部外链且无 `onclick=`（grep 所有 `<script` 均带 `src=`，唯一无 `src` 的 `<script` 出现在 `analytics.html:8` 和 `:20` 的跨行 `<script async\n src=...>`——它们其实也是外链脚本，无内联 JS 语句！）。全站核心功能在 `script-src 'self'` 下可运行（前提是 `serve` 模式关闭 CSP 或放行 ws）。但部分第三方集成把远程脚本直接写进模板，如 `iine`（`extra_features.html:86`）从 `https://cdn.jsdelivr.net/gh/welpo/iine@main/iine.mini.js` 拉取——**`@main` 分支浮动引用，无版本钉版、无 SRI**；`mermaid` 非本地模式从 `https://cdn.jsdelivr.net/npm/mermaid@latest/dist/mermaid.min.js` 拉取（`extra_features.html:60`）——**`@latest` 浮动版本、无 SRI**。这两个是明确的供应链反模式（好在默认关闭：iine 默认 false，mermaid 默认本地 `serve_local_mermaid = true`）。

#### J. CI/CD、文档与部署规范

- **仓库内工作流**（`.github/workflows/`）：
  - `ci.yml:11-44`：PR 只做 `zola build` 和 `zola check`（链接检查，`shalzz/zola-deploy-action@v0.23.6`）；push 到 `main` 部署到 `gh-pages`。**没有多 Zola 版本矩阵**（action 钉 `v0.23.6`）、没有 Playwright/axe/单元测试、没有 HTML 快照 diff、没有拼写检查。所谓 Lighthouse 满分是 README 静态截图徽章，不是 CI 门禁。链接检查在 `config.toml:49` 设了 `internal_level = "warn"`（`ci.yml` 里 `CHECK_LINKS: true` 时内部死链只警告不失败，这解释了 B/D 节 259 处内链失效仍能进 main）。
  - `verify-actions-lock.yml` ＋ `.github/workflows/actions.lock`：引入 `gh-actions-lock` 校验第三方 action 依赖锁定文件（`verify-actions-lock.yml:22-23`），且 `renovate.json` 配 Renovate 自动更新依赖。方向是好的，但工作流里 action 本身用的是浮动 tag（如 `actions/checkout@v7.0.1`、`shalzz/zola-deploy-action@v0.23.6`），不如 commit SHA 钉版严格（zola-sep 已全面 SHA 钉版，优于 tabi）。
  - `cd.yml:20-34`：tag `v*.*.*` 触发，用 `orhun/git-cliff-action@main`（注意这里 action 引用 `@main` 可变分支）从 `cliff.toml` 生成 changelog，然后 `gh release create --notes-file CHANGES.md`——**不打包上传 release zip 资产**，只发源码归档和说明。
  - `upgrade-deps.yml`：上文 H 节已述，自动升级 KaTeX/mermaid 并 GPG 签名提交 PR。
  - 另有 `git-sumi.yml`（Conventional Commit 格式检查）、本地 `.githooks/pre-commit`（更新 front matter `updated`、压缩 PNG、跑 `subset_font`、拦截草稿/TODO/未压缩同步 JS、校验配置行数）——`.githooks` 需要用户手动 `git config core.hooksPath .githooks`（脚本注释 `:6-8`）才生效，本地钩子检查再严也代替不了服务端 CI 门禁。
- **发布物打包**：发布不靠 zip 而是 git submodule/clone 或官方启动模板 `tabi-start`（`README.md:29-30, 83, 95-105`）。由于仓库根同时就是演示站，`git clone` 到 `themes/tabi` 会把演示 `content/`（247 个文件）和 54 MB 演示图片一并拉进用户仓库；好在 Zola 的 `theme = "tabi"` 机制只取主题的 `templates/`、`sass/`、`static/`、`i18n`（`load_data` 侧）而**不会**把主题目录下的 `content/` 编译进站点——这是 Zola 主题机制本身的隔离优势，用户不会被演示 `content/` 污染路由，只是 submodule 体积大。`.gitmodules` 指向外部 `https://github.com/welpo/release.git` 到 `scripts/release`（浅克隆未带子模块，该目录为空），真正的 release 打包脚本不直接在本仓维护。

#### tabi 借鉴边界小结

| 类别 | 具体项（文件与行号证据） | 对 BSD-2-Clause 的许可/适配条件 |
|---|---|---|
| 值得借鉴 | `<head>` 非 defer 小型外链 `initializeTheme.js` 防暗色 FOUC 且零内联脚本（`header.html:155`、`static/js/initializeTheme.js`）；`extend_head.html`/`extend_body.html` 命名空间扩展钩子；mhchem 化学宏探测按需加载（`extra_features.html:49-51`）；搜索索引 hover/touchstart 预热＋Promise 单例（`searchElasticlunr.js:2732-2769`）；搜索结果快捷键提示按 OS 替换 `$SHORTCUT`、IME `isComposing` 保护、关闭归还焦点；`#:~:text=` 搜索文本片段链接（`:3020-3024`）；`lowcontrast` 选项对比度警告写进配置注释；外链 `no_js.css` 隐藏 `.js` 控件的无 JS 方案（`no_js.css`、`header.html:154`）；404 列出全部语言提示（`not_found.html`）；`force_codeblock_ltr` 保证 RTL 页代码 LTR；feed link 遍历 `feed_filenames` 带 `lang` 与正确 MIME（`header.html:24-34`）；`upgrade-deps` 定时自动升级本地第三方库并开 PR 的思路 | MIT，可复制代码但须保留 MIT 版权声明并登记来源；建议做轻量化适配而非整段照搬（如 focus trap 改用原生 `<dialog>` 更省事） |
| 有条件借鉴 | `evaluate_setting_priority` 三级覆盖思路（zola-sep 已有等价 `sep.setting`，仅可参考其“空串哨兵”设计核对边界，不必替换）；皮肤 mixin + CSS 变量（需 Sass 或改纯 CSS 变量表，zola-sep 无 Sass，应借鉴 CSS 变量分层概念而非 `.scss` 代码）；`base_canonical_url` canonical 替换（`header.html:137-139`，需防误改路径）；OG `get_image_metadata` 补 `width`/`height`（`social_media_images.html:30-53`，借鉴补尺寸部分，去掉找不到就 `throw`）；`i18n` 21 个语言翻译文件（字符串翻译是内容数据，复制保留 MIT 归属可极大省翻译工作，但需按 zola-sep 词典键表映射而非照搬键名） | MIT；i18n 字符串文件属于创作内容，批量复制翻译前确认键语义一致；Sass 代码因 zola-sep 原生 CSS 架构只取概念 |
| 明确不应借鉴 | `language_switcher.html` 用 `current_url` 字符串 replace 猜语言 URL（实测 259 处内链失效）和 `multilingual_tags.html` 对 `t.permalink` 二次 replace；`load_data` 整文件回退 `i18n/`（`base.html:5-9` 站点改 1 个键丢整份译文）与硬编码 `themes/tabi/...` 路径；mermaid `@latest` CDN（`extra_features.html:60`）与 iine `@main` CDN（`:86`）无 SRI 可变引用；搜索结果 `snippetElement.innerHTML = snippetText` 不转义 snippet（`searchElasticlunr.js:3016`）；`header.html:183` 无条件加载 `lunr.<lang>.min.js` 导致未打包语言 404；把 auto-render 拼进 `katex.min.js` 尾部并在页面末尾才加载 `katex.min.css`；源 `.js` 与 `.min.js` 双份进 `static/`；`pre-commit` 只比配置行数；CI 内部链接 `warn` 且无多版本矩阵/axe 测试；`pre-commit` 与 `cd.yml` 引用可变分支（`git-cliff-action@main`）；把 `dir` 只放在 `<body>` 且缺 `prefers-reduced-motion` | 与许可无关，属于正确性、安全性和工程质量缺陷 |
## 逐主题详审（组1）：第 2 章 adidoks 审计（commit `5c69827`）

#### A. 基本事实与时代兼容性

- **许可证**：MIT。`LICENSE:1-3` 为 `The MIT License (MIT) / Copyright (c) 2021 Aaran Xu`；`theme.toml:3` `license = "MIT"`，另有 `[original]` 标注 Hugo Doks 原作者 h-enk（`theme.toml:14-17`）。内嵌 Bootstrap `sass/bootstrap/LICENSE` 为 MIT（`Copyright (c) 2011-2021 Twitter, Inc.`）。MIT 代码可复制到 BSD-2-Clause，须保留 MIT 声明（含上游 Doks 归属更稳妥）。
- **`theme.toml`**（全文仅 17 行）：`min_version = "0.15.0"`（`:5`），`demo = "https://adidoks.netlify.app/"`（`:6`），**`[extra]` 为空表**（`:8`），没有任何默认值声明或选项说明；作者信息在 `[author]`，来源信息在 `[original]`（字段非 Zola 官方标准，Zola 忽略）。选项默认值完全散落在模板 `default(value=...)` 与演示 `config.toml`/`config.toml.example` 中。
- **目标 Zola 版本与代差（严重过时）**：面向 **Zola 0.15.0**（2021 年末版本），最后一次提交 2022-03-14。全面使用 Tera 1 `{% macro %}` 与 `{{ macros_xxx::func(...) }}` 调用语法（`templates/base.html:18-44` 等 11 个 `templates/macros/*.html`），在 Zola 0.23.6 的 Tera 2 下直接解析失败（见 B 节）。
- **旧配置键与 front matter**：`config.toml` 含 `generate_feed = true`（`:14`，Zola 早已改为 `generate_feeds`）、`[markdown] highlight_code = true`（`:45`，已改为 `[markdown.highlighting]` 表）、`minify_html = false`、`build_search_index = true`。`[search]` 缺新版 `index_format`（默认 `elasticlunr_javascript` 旧行为）。section front matter 写了 `date`、`updated`（`content/authors/_index.md`），Zola 0.23 明确拒绝。无 `templates/shortcodes/` 目录，但演示 Markdown 代码块里直接贴 Tera 宏调用示例（`content/blog/math-typesetting.md:25-28`），Zola 的“先跑 Tera 内容模板、再渲染 Markdown”管线会在代码围栏内执行它（见 B 节）。

#### B. 实际构建测试

- **原样副本实测**（`zola --root .../adidoks build --output-dir .../adidoks/out`）：
  - 退出码：**1**（耗时约 0.8 秒即失败）
  - 完整报错首因：
    ```
    ERROR Failed to build the site
    ERROR TOML parse error at line 14, column 1
    14 | generate_feed = true
       | ^^^^^^^^^^^^^
    unknown field `generate_feed`, expected one of ... `generate_feeds` ...
- **结论**：静态审计有效，但**不能在 Zola 0.23.6 直接运行**；而且不需要 npm 之外的问题——它本来就是 `compile_sass = true`（`config.toml:11`）纯 Zola 编译，连第一步配置解析都过不去。
- **在副本中逐层排障（每次修掉一个再跑，记录全部 7 道阻断）**：
  1. 将 `config.toml:14` `generate_feed` 改为 `generate_feeds` 后重跑：报 `config.toml:45` `unknown field highlight_code`（需改用 `[markdown.highlighting]`）。
  2. 删除 `highlight_code` 后重跑：报模板解析错误 `error: Found ':' but expected }}. --> 404.html:15:17`：`{{ macros_head::seo(title=..., is_404=true) }}`。根因：Zola 0.23 的 Tera 2 移除了 `{% macro %}` 和 `命名空间::宏()` 语法，改用 `{% component %}` 或函数式组件调用；adidoks 全部页面模板与 11 个 macros 文件都基于旧语法，属全局性不兼容。
  3. 在探针副本（`adidoks-sass-probe`）将模板替换为最小桩模板以隔离测量其余环节：先报 `content/authors/_index.md` section front matter `unknown field date`，再去掉 `date` 后报 `unknown field updated`（`expected` 列表里没有 `date`/`updated`，section 元数据规范已收紧）。
  4. 清理 section `date`/`updated` 后报路径冲突：`Found path collisions: /authors/ with taxonomy authors and files {...content/authors/_index.md}`——Zola 0.23 的 `authors` taxonomy 默认根路径 `/authors/` 与内容目录 `content/authors/` 冲突，0.15 时代能跑。
  5. 把探针 `taxonomies` 改为 `[]` 后报内容 Tera 渲染错误：`content/blog/math-typesetting.md` 在 ` ```bash ` 代码围栏里写了 `{% import 'macros/math.html' as macros %}` 教学示例（`:25`），Tera 在 Markdown 渲染前先把代码块里的 `{% import %}` 当真标签执行，报 `Unknown tag`（模板文件里 `{% import %}` 又因 Tera v2 不支持而报错）。设 `skip_content_templating = ["**/*"]`（0.23 需序列）后跳过内容模板化。

#### C. 配置与默认值模式

- **默认值位置**：`theme.toml [extra]` 为空；默认值分散在 `config.toml`（演示配置）、`config.toml.example`（用户拷贝模板）和模板 `default(value=...)` 中。两处示例文件还不一致：`config.toml` 有 `ganalytics`（`config.toml:53`）、无 `[[extra.menu.main]]`（靠 `header.html:48-55` 硬编码 Docs/Blog 兜底），而 `config.toml.example` 有 `[[extra.menu.main]]` 和 `theme = "adidoks"`（diff 实测）。用户照 README 改 `config.toml` 会漏掉菜单配置或得到不同默认值。
- **布尔 `default` 与 `or` 链吞 `false`（具体行证据）**：
  - `templates/macros/math.html:2`：`{% if page.extra.math or section.extra.math or config.extra.math %}`——若全站设 `math = true`，单页在 `[extra]` 写 `math = false` 试图关闭，`or` 链结果为 `true`，**页面 `false` 被 `or` 真值逻辑吞掉**。注释（`config.toml:79-80`）声称 “You can always enable math on a per page” 且全局可开，但双向覆盖做不到。
  - `config.extra.library`（`config.toml:82` `library = "katex"`）是一个过于泛化的平铺键名，放在 `[extra]` 顶层容易和别的插件冲突，且注释里写 options `"katex", "mathjax"` 而模板逻辑是 `if library == "mathjax"` 否则一律走 KaTeX（`math.html:3,19`）——写错字符串静默退回 KaTeX 而不报错。
  - 模板里布尔 `default` 用例本身少（`twitter_card` 之类不存在），问题主要是缺乏统一层级覆盖组件，有的查 `page.extra.x or section.extra.x or config.extra.x`（math），有的只查 `config.extra`（如 `edit_page` `docs/page.html:23` 只读 `config.extra.edit_page`，页面无法单独覆盖）。
- **选项命名空间**：`[extra]` 顶层平铺较杂（`author`、`github`、`twitter`、`email`、`ganalytics`、`is_netlify`、`language_code`、`theme_color`、`title_separator`、`title_addition`、`timeformat`、`timezone`、`edit_page`、`docs_repo`、`repo_branch`、`math`、`library`），同时混用 `[extra.open]`、`[extra.schema]`、`[extra.footer]` 和 `[[extra.menu.social]]`/`[[extra.footer.nav]]`。

#### D. 模板架构与 Tera 用法

- **结构**：`base.html` 导入 11 个宏文件（`base.html:1-11`），页面分 `page.html`/`blog/page.html`/`docs/page.html`、`section.html`/`blog/section.html`/`docs/section.html` 等类型。块有 `title`（实际 `seo` 块里直接写 `<title>`）、`seo`、`body`、`header`、`content`、`footer`、`math`（`base.html:21-44`）。
- **Tera 1 宏架构问题**：
  - `base.html:30` 先调 `macros_math::math()`（在 `<head>` 中 `math()` 输出的 `{% if page.extra.math %}` 对 section 页访问 `page.extra`——Tera 1 对 undefined 链较宽容，Tera 2 虽用 `?.` 但宏整体不可用）。
  - 块内重复调用宏且参数靠手工传字符串：`docs/page.html:9` 与 `docs/section.html:9` **硬编码 `{% set current_section = "docs" %}`** 传给 header/sidebar/navigation。用户只要把文档目录从 `docs/` 改名为 `guide/` 或 `manual/`，左侧目录、面包屑 prev/next、顶部菜单 active 状态全部失效，必须改主题模板源码。这是文档主题最伤灵活性的设计（对比 `zola-sep` 的 `nav_mode`/`toc_per_doc` 数据驱动左栏，灵活性天差地别）。
  - `base.html:32` 在 `{% block body %}` 里 `{% set page_class="home" %}` 依赖子模板 `{% block body %}{% set page_class = "docs single" %}{% endblock body %}` 重写块来传变量给父模板 `<body class="{{ page_class }}">`——依赖 Tera 块执行顺序的隐式副作用，非常脆弱。
- **N+1 的 `get_section` 重复查找**：
  - `docs/section.html:22-33` 已经在 `section` 模板上下文里，却用 `current_path ~ "_index.md"` 拼路径再 `get_section(path=index_path)` 拿 `index`，随后每个 `subsections` 又 `get_section(path=s)` 逐个查一遍（`:32`）。
  - `docs-sidebar.html:4-25` 同样 `get_section` 查当前 section，再循环每个 subsection 各调一次 `get_section(path=s)`——渲染一个侧边栏发起 `1 + N` 次模板内 section 查找，而且只展开一层子分区（`subsection.pages`），二级嵌套子目录的页面从侧栏彻底消失（无递归宏）。
  - `docs-navigation.html` 上一页/下一页手写 90 行 `ancestors | reverse | first`、父 section、循环 `subsections | reverse`、循环里用 `set_global found_current = true/false` 模拟 break（注释里直接写着 `{# no break #}`，`:47,101`）——脆弱且可读性极差。其实 Zola 已提供 `page.lighter`/`page.heavier`（它 `:7,59` 也用了），跨 section 翻页若确需自定义也应基于拍平的页面数组一次生成索引，而不是每次渲染现算树遍历。对根层 page（`ancestors` 只有一个元素）执行 `index.ancestors | reverse | first`（`:17`）还会得到空值传给 `get_section`，潜在运行时错误。

#### E. 搜索

- **方案**：Zola 原生 elasticlunr 索引，但用 `index_format` 默认值 `elasticlunr_javascript`（Zola 生成 `search_index.<lang>.js` 并定义全局 `window.searchIndex`），`macros/javascript.html:4-6` 每页 defer 加载 `plugins/elasticlunr.min.js`、`search_index.<lang>.js`、`js/search.js`。
- **全量同步加载、零懒加载**：索引以 `.js` 文件形式在**每一个页面**下载并由浏览器同步解析执行（哪怕用户从不点搜索框），也没有索引大小截断（`config.toml:33-39` 未设 `truncate_content_length`，`include_content = true`）。页数上千的文档站初始加载代价很高。
- **语言隔离缺陷**：`config.build_search_index` 在模板里读取，JS 脚本路径 `search_index.<lang>.js` 用了当前 `lang`（`javascript.html:5`），若某个语言 `build_search_index` 关闭但全局开启，`config.build_search_index` 取语言级配置尚可，但 `static/js/search.js:1-2` 在脚本一执行就立即 `document.getElementById('suggestions')` / `userinput`，第 71 行立即 `elasticlunr.Index.load(window.searchIndex)`——只要页面未渲染搜索框或索引脚本 404，脚本直接抛 TypeError 停止执行后续所有代码。
- **触发与快捷键**：搜索框常驻在导航栏里（`header.html:59-63`），不是弹窗。`search.js:6-20` 监听全局 `keydown`：按 `keyCode === 191`（斜杠键）且焦点不在 `INPUT`/`TEXTAREA` 时 `preventDefault` 并 focus 输入框；按 `keyCode === 27`（Esc）blur 并隐藏建议。问题：
  - 用已废弃的 `e.keyCode` 和硬编码 `191`，在非美式键盘（如部分欧洲键盘 `/` 需要 Shift 或位于其他键位）上会失灵或劫持别的按键；未检查 Ctrl/Meta/Alt 修饰键（按 `Ctrl+/` 也劫持）；未排除 `contenteditable` 元素。
  - 结果导航（`search.js:39-61`）用上下方向键在 `<a>` 间移动真实 DOM focus（支持 Esc 失焦），这点简单可用，但没有 ARIA `combobox`/`listbox` 角色和 `aria-expanded` 状态。
- **性能与 XSS**：
  - `userinput.addEventListener('input', show_results, true)`（`search.js:72`）**没有任何防抖（debounce）**，每敲一个字符立刻全量搜索 + 循环重建 DOM；`show_results` 每次只追加新结果到最后再删多余节点（`:91-110`），注释/逻辑耦合差。

#### F. 数学

- **双库可选但逻辑老旧**：支持 KaTeX 和 MathJax，全局开关 `extra.math` + 页面/分区 `[extra].math`（但受 `or` 链无法关闭问题影响，见 C 节）。
- **MathJax 分支（`templates/macros/math.html:4-18`）**：
  - 内联 `<script>` 写 `window.MathJax = {...}` 配置（破坏严格 CSP `script-src 'self'`）。
  - 定界符有拼写错误：`inlineMath: [['$', '$'], ['\\(', '\\)']]` 正常，但 `displayMath: [['$$', '$$'], ['\[\[', '\]\]']]`（`:9`）写成了 `[[` 双左方括号而非 `\\[`——在 JS 单引号字符串里 `'\['` 只是 `'['`，所以实际定界符变成 `'[['` 和 `']]'`，正常的 `\[ ... \]` 显示公式根本不会被识别。
  - CDN 脚本 `https://cdn.jsdelivr.net/npm/mathjax@3/es5/tex-mml-chtml.js`（`:18`）：版本只钉到大版本 `@3`（自动漂移），无 `integrity` SRI，无 `crossorigin`；`async defer` 同时写没有意义（`async` 优先使 `defer` 无效，若 async 脚本先于内联配置后执行则没问题，但 MathJax 推荐 async 单属性即可）。
  - `skipHtmlTags` 含 `pre` 但**漏了 `code`**（`:14` 只写 `['script','noscript','style','textarea','pre']`）——行内 `<code>$x$</code>` 不在 `<pre>` 里时会被 MathJax 当公式渲染！（对比 KaTeX 默认 `ignoredTags` 含 `code`）。
- **KaTeX 分支（`:20-24`）**：
  - 版本钉在 `katex@0.11.1`（2019 年的古老版本）。
  - 正面例子：CSS、`katex.min.js`、`auto-render.min.js` 三个 CDN 链接**全部带了固定版本的 sha384 `integrity` 哈希和 `crossorigin="anonymous"`**（`:21-23`），这是四款主题里唯一给 CDN 脚本写 SRI 的地方，值得肯定。
  - 反例：`auto-render.min.js` 用 `onload="renderMathInElement(document.body);"` 内联事件属性触发（`:23`）——**严格 CSP `script-src` 会拦截内联事件处理器**（包括 `onload`），一旦部署严格 CSP，公式完全不渲染；且 KaTeX 0.11 的 auto-render 默认定界符需在该版本支持范围内，没有配置 `$` 以外的显式 delimiters（0.11 默认支持 `$` 与 `$$`，但不包含 `\(` `\[` 等全部现代定界符组合）。

#### G. i18n 与 RTL

- 无 `i18n/` 文件，零 `trans`、零词典机制；所有界面文案硬编码英文或来自 `config.extra` 手填字符串。多语言只停留在 Zola 给内容生成 `/fi/` 路由（`config.toml:29` 定义了芬兰语 title），模板里 `lang` 甚至没有传给菜单 `get_url`（`header.html:39,45` `get_url(path=val.url, trailing_slash=true)` 未传 `lang=lang`——若菜单 url 是相对路径，多语言下菜单会指回默认语言）。
- **RTL**：`<html lang>` 无 `dir` 属性；`sass/bootstrap/` 虽然内嵌了 Bootstrap 5 的 `.rtl.css` 产物文件，但 `sass/main.scss:8` 导入的是普通 `bootstrap/scss/bootstrap`（LTR 版本），Bootstrap 5 的 RTL 支持依赖 `*-rtl.scss` 入口或 `dir="rtl"` + 逻辑方向变量，adidoks 模板没有任何 RTL 处理。

#### H. 资源处理与性能

- **Sass 与 Bootstrap 重量级耦合**：`sass/main.scss:2-33` 用旧式 `@import` 导入整个 `bootstrap/scss/bootstrap` 全量框架（按钮、表格、表单、手风琴、走马灯、toast、modal、offcanvas、tooltip、popover 等全部组件样式）再加 20 个主题 partial。`main.scss:33` 写 `@import "custom.scss"` 而文件实际叫 `sass/_custom.scss`（Sass 能解析下划线 partial，没问题）。
- **编译结果与死代码**：B 节实测 `main.css` 编译后 minified raw **214,519 B** / gzip **31,043 B**，是 tabi `main.css`（58 KB raw / 13.6 KB gz）的 3.7 倍，是 anemone 全站 CSS 的 12.7 倍。而 `macros/javascript.html` 只加载 `js/main.js`（14 行，只做暗色模式），**根本没加载 Bootstrap 的 JS bundle**——也就是说为 modal、dropdown、carousel、tooltip 等下载的 CSS 在这个主题里根本没有对应交互逻辑（顶部下拉导航也没用 Bootstrap JS），绝大部分 CSS 是死重。CSS 自定义属性方面主要靠 Bootstrap 编译期 SCSS 变量 + `common/_dark.scss` 的 `body.dark` 类选择器覆盖，没有现代 `:root` CSS 变量动态调色体系（部分 Bootstrap 5 beta CSS 变量存在）。
- **暗色模式 FOUC 与脚本脆弱**：`static/js/main.js`（共 14 行）通过 `defer` 在 `</body>` 前引入（`javascript.html:2`）：`if (localStorage...) document.body.classList.add('dark')`。由于脚本 defer 到 HTML 解析完后才执行，首次绘制或样式计算阶段可能先闪一下亮色主题（FOUC）；并且把主题 class 挂在 `<body>` 上而非 `<html>`（`body.dark` 无法给 `<html>` 背景/滚动条区域立即着色），`localStorage` 无 try/catch，第 2 行 `document.getElementById('mode').addEventListener(...)` 不判空——若某页模板或用户覆盖 header 后没有 `#mode` 按钮，整段脚本立刻报错，`body.dark` 初始化（`:10`）也一并失效。CSS 未跟随系统偏好做纯媒体查询兜底（除非 JS 读到系统偏好再加 class）。
- **字体与预加载**：自托管 Jost 字体（woff/woff2 各 5 字重/样式，`static/fonts/vendor/jost/`），`macros/head.html:2-3` 给 regular 与 700 两个字重加了 `<link rel="preload" as="font" crossorigin>`，配 `font-display`（在 `sass/common/_fonts.scss`），方向合理；但每页都 preload 这两个字重，若首页大字标题只用其中一种或字体非首屏关键会造成带宽争抢。

#### I. 安全、可访问性、标准与开源规范

- **CSP 与安全头**：完全没有 CSP（无 meta CSP、无 CSP header 配置）。`static/_headers` 是 Netlify 头部文件，内容只有 `/*` 下 `Access-Control-Allow-Origin: *`（`static/_headers:1-2`），连基本的 `X-Content-Type-Options: nosniff`、`Referrer-Policy` 都没配。在严格 `script-src 'self'` 下，其 MathJax/KaTeX `onload` 内联事件和 MathJax 内联配置脚本全部失效。启用 GA 时（`head.html:255-263`）输出内联 `<script>` 配置 `dataLayer/gtag` 也依赖 `'unsafe-inline'`。
- **`target="_blank"` 与外链**：导航社交链接（`header.html:16`）没有 `target="_blank"`，直接同页跳转；`rel="noopener"` 模板层面未见处理，依赖 Zola markdown 外链配置（未配置 `external_links_target_blank` 等）。社交图标 `<a>` 内有 `visually-hidden` 文字（`header.html:16`）尚可，但默认兜底两个图标链接指向写死的 `https://twitter.com/aaranxu` 和作者仓库（`header.html:21-24`）——**用户忘记配 `extra.menu.social` 时，网站页眉会出现指向主题作者私人 Twitter 和 GitHub 的链接**（典型演示默认外泄反模式）。品牌区 `navbar-brand` 文本未配时默认 `"AdiDoks"`（`header.html:7`）同理。
- **可访问性**：
  - 无 skip-link（`base.html` 全文无跳正文链接）；`div role="document"`（`docs/page.html:14`）套 `<main>`（`:19`），首页/文章页需逐一看（`blog/page.html` 同样结构），heading 结构里侧栏分组标题直接跳 `<h3>`（`docs-sidebar.html:7,18` 页面标题才是 `<h1>`，`h3` 跳级）。
  - 移动菜单是 CSS checkbox hack（`header.html:5-6` `<input class="menu-btn" type="checkbox" id="menu-btn"><label class="menu-icon d-md-none" for="menu-btn"><span class="navicon"></span></label>`）：checkbox 没有 `aria-label`，`<label>` 内只有空 span 没有可访问文本，屏幕阅读器只能读到一个无名称复选框；键盘 focus 样式依赖自定义 SCSS，且折叠面板展开状态对读屏不暴露（无 `aria-expanded`/`aria-controls`）。
  - `docs-toc.html:3-6` 在 `<nav aria-label="Secondary navigation">` 内部又嵌套了一个无标签 `<nav id="TableOfContents">`——双 nav landmark 嵌套且内层无可区分名称；TOC 的 `<ul>` 里面 `<li>` 闭合位置错位（`:9-15` `<li><a...></a></li>` 后直接 `<ul>` 作为 `<ul>` 的子元素而不是放进上一个 `<li>`，生成非法列表 HTML 结构：`:8-18` 可见 `<li>` 在 `<ul>` 外提前闭合，`h1.children` 的 `<ul>` 直接挂在父 `<ul>` 下而非 `<li>` 内）。

#### J. CI/CD、文档与部署规范

- **CI/CD**：仓库根**没有 `.github/workflows/` 目录**，没有任何持续集成、多 Zola 版本测试、模板渲染测试、可访问性测试或链接检查。唯一的部署配置是 `netlify.toml`（全文 9 行）：
  - `[build] publish = "public"`、`command = "zola build"`；
  - `[build.environment] ZOLA_VERSION = "0.15.0"`（`netlify.toml:6`）——明确钉死 Zola 0.15.0，这也是它线上 demo 一直没坏的原因：Netlify 构建环境停留在 0.15.0，从来没有升级过 Zola，本地用户若装新版 `zola` 就踩雷。
  - `[context.deploy-preview] command = "zola build --base-url $DEPLOY_PRIME_URL"`（`netlify.toml:8-9`）：**部署预览用 CLI `--base-url` 覆盖为当前 PR 预览域名**——这个做法值得借鉴（不改仓库配置即可让预览站的 canonical、OG、feed 指向预览 URL，避免预览站 canonical 互相指向或指向正式站导致 SEO 混乱）。
- **发布物打包与安装**：无 release 打包脚本或 zip 资产（README 安装步骤是 `git clone` 到 `themes/adidoks` 或 `git submodule add`，README:38-51）。因为仓库即 demo，README 让用户 `cp themes/adidoks/config.toml.example config.toml` 和 `cp -r themes/adidoks/content .`（README:61-74）——把主题作者的博客文章、demo 页面、演示图片直接复制进用户站点 `content/`，需要用户手工删除示例博文并保留目录结构，新手极容易删掉 `docs/` 目录后白屏或残留演示博文上线。
- **README 与文档结构**：README 结构是传统的 Quick Start（直接在仓库里 `zola serve`）→ Installation 五步（init → clone → config → 拷 content → serve）→ Customisation（按配置块逐段列小标题）→ Templates/Content 说明 → Issues/Contributing/License。有帮助用户理解页面类型的说明（homepage / sections / 三类 pages blog/docs/authors），但：
  - 配置参考没有完整的“选项 / 类型 / 默认值 / 作用域”表，只有散文列表（README:118-133），`theme.toml [extra]` 又是空的，用户无法从元数据发现所有开关；
  - 没有升级指引、迁移指南、Zola 版本兼容说明（只写 ≥ 0.15.0，实际连 0.17 以后的多项变更都不兼容，README:12 的 `≥ 0.15.0` 承诺对现代用户构成严重误导）；
  - 无故障排查章节，配置示例分散在 `config.toml` 与 `config.toml.example` 两处。

#### adidoks 借鉴边界小结

| 类别 | 具体项（文件与行号） | 许可/适配条件 |
|---|---|---|
| 值得借鉴（仅限极少量概念） | 文档三栏布局（左侧分组目录、中间正文、右侧 `On this page` 大纲）的产品形态与 `docs-sidebar`/`docs-toc` 的 landmark 意图（`docs/page.html:17-19`）；Netlify 预览部署 `zola build --base-url $DEPLOY_PRIME_URL`（`netlify.toml:8-9`）；CDN 数学资源必须带 sha384 SRI + `crossorigin="anonymous"` 的意识（`math.html:21-23` 的写法示范，版本要换） | MIT；建议只借鉴概念自行实现，`netlify.toml` 通用部署写法可直接用于文档或示例配置 |
| 有条件借鉴 | KaTeX 本地 CDN 双模式思路（若提供 CDN 模式必须换现代 KaTeX 版本＋外链初始化脚本替代 `onload`，zola-sep 已选本地 MathJax 按需加载，无需引入 KaTeX CDN 模式）；Jost 字体 preload 思路（仅首屏真正使用的 1 个字重） | MIT；数学配置与加载器需完全按 Zola 0.23/CSP 重写 |
| 明确不应借鉴 | Tera 1 `{% macro %}`/`ns::fn()` 与正文字面量 `{% import %}`（在 0.23.6 全挂）；硬编码 `current_section = "docs"`；侧栏非递归一层子目录＋循环 `get_section` N+1 查询；90 行 `set_global` 手搓 prev/next；手写字符串拼接 JSON-LD（尾逗号、不转义引号、BreadcrumbList 缺 `itemListElement` 裸对象）；`page.description \| safe` 与 URL 一律 `\| safe`；`or` 链吞 `false`；`language_code` 覆盖 `html lang`；无 i18n 硬编码英文与默认指向作者私人 Twitter/GitHub 的兜底链接；菜单 `weight` 字段不排序；整包引入 Bootstrap 5.0.0-beta3 并携带无 JS 支撑的死 CSS（214 KB）；`body.dark` defer 切换 FOUC 与 `#mode` 不判空；`keyCode=191` 搜索快捷键、无防抖搜索、`innerHTML` 未转义摘要、隐式全局变量；MathJax `skipHtmlTags` 漏 `code` 与定界符 `'\[\['` 笔误；内联 `onload`/`window.MathJax`；无 skip-link、checkbox 无标签菜单、TOC `<ul>` 非法嵌套；无 CI 且 Netlify 钉 Zola 0.15.0 造成“≥0.15.0 都能用”的假象；让用户整份拷贝 `content/` 进站点 | 与许可无关，应作为 zola-sep 回归测试与审查的反例清单 |
## 逐主题详审（组1）：第 3 章 duckquill 审计（commit `6b9fe6a`）

#### A. 基本事实与时代兼容性

- **许可证**：MIT。文件名为 `LICENSE.txt`（`theme.toml:3` 写 `license = "MIT"`），全文是标准 MIT 许可证，`Copyright (c) 2024-2025 David "Daudix" Lapshin`（`LICENSE.txt:3`）。无 `REUSE.toml`/`LICENSES/` 目录，但根目录有 `typos.toml`（拼写检查配置）和 `.editorconfig`。README 有醒目的 `nogithub.codeberg.page` 徽章表明作者反对镜像上传 GitHub（`README.md:1`），项目托管在 Codeberg（`theme.toml:4` `homepage = "https://codeberg.org/daudix/duckquill"`）。MIT 与 BSD-2-Clause 兼容，复制代码保留 MIT 版权声明即可。
- **`theme.toml`**（全文仅 10 行）：`min_version = "0.23.0"`（`:5`），`demo = "https://duckquill.daudix.one"`（`:6`），`[author]`（`:8-10`），**完全没有 `[extra]` 表**。所有默认值都不进 `theme.toml` 合并，而是写在模板 `default(...)` 和演示 `config.toml` 里——这带来一个好处：把 `templates/` 拷到站点模板目录用时行为一致（只要模板不依赖硬编码 `themes/duckquill/` 的 `load_data` 文件），代价是用户无法通过 `theme.toml` 或 Zola 元数据发现可配置项，README 又把文档全部指向在线 demo（`README.md:13-15`），离线不可查。
- **目标 Zola 版本与语法**：面向 **Zola 0.23.0+**（README:9、theme.toml:5），使用 Tera 2 `{% component %}`（如 `templates/components/translate.html:21` `{% component translate(key, number=-1, language_strings={}, default="", replace=true, lang="en") %}`——注意参数无类型标注，参数默认值与推断类型绑定，导致 `number` 只能用 `-1` 哨兵而不能用 `""`/`none` 可选值，`translate.html:23`）。支持可选链 `?.`（`config.extra.nav?.links`、`page?.extra?.toc`）和展开列表 `[...styles, ...]`（`head.html:48`）。`templates/components/*.html` 既承载模板组件（如 `translate`），也承载 Zola 0.23 内容组件（如 `image`、`video`、`youtube`、`alert`、`mastodon`），内容里用 `{{<image url="..." alt="..." />}}` 调用（`content/demo/index.md:199`）。无 `templates/shortcodes/` 目录。

#### B. 实际构建测试

- **原样副本实测（Windows 首次运行）**：退出码 **1**（< 1 秒失败）。
  - 完整报错首因：
    ```
    Building site...
    ERROR Failed to build the site
    ERROR Couldn't find front matter in `\\?\C:\...\duckquill\content\_index.ar.md`. Did you forget to add `+++` or `---`?
  - **根因（不是主题内容语法坏了，而是 Git 符号链接在 Windows 默认配置下的退化）**：仓库用 Git 符号链接让 8 个非默认语言共享英文演示 Markdown（如 `content/_index.ar.md` 是指向 `_index.md` 的 symlink，共 7 种附加语言 × 多篇文章目录 + 首页/blog/mods/demo 索引共 **73 个 `.md` 符号链接**）。在 Windows 默认 `core.symlinks=false`（未开开发者模式/未以管理员授权）下 clone，这些 symlink 被写成内容是 `_index.md` 或 `index.md`（9 B）的普通文本文件。Zola 读到这 9 字节正文找不到 front matter，直接终止构建。
  - **对主题使用者的真实影响**：在 Linux/macOS 上 symlink 原生存在，`zola build` 开箱即用；但在 Windows 默认 git 配置下，用户 `git clone` 主题仓库进 `themes/duckquill` **不影响**用户站点的 `content/`（主题仓 `content/` 不被当作站点内容编译），只有直接把主题仓库根目录当站点根 `zola build`（即跑它的 demo）才会触发。在 Windows 上贡献/测试 duckquill demo 必须开 `core.symlinks=true` 或做物化处理。
- **在副本中把 73 个 symlink 文件物化为目标文件实体副本后重跑**（只改 `agent-work` 副本）：
  - 退出码：**0**，墙钟耗时 **8.64s**（Zola 自报 `Done in 8.3s`）
  - 页面与 section：日志 `Creating 64 pages (8 orphan) and 15 sections`；产物 HTML 文件数 **161**（8 语言首页/博客/标签/分页等）。
  - 产物 `out/` 总大小 **9.6 MB**（其中 `out/fonts` 1.3 MB 主要是 KaTeX woff2 字体，`out/card.png` 单张默认分享卡片图竟达 **1.2 MB**，`out/search_index.<lang>.json` 8 个文件各约 25.7 KB）。
  - **CSS 统计**（14 个 `.css` 文件）：raw 合计 **128,991 B**，gzip 合计 **25,310 B**：
    - `style.css`：raw **73,856 B** / gzip **12,557 B**（主题主样式，Sass 编译后压缩）

#### C. 配置与默认值模式

- **默认值位置**：`theme.toml` 无 `[extra]`；模板内 `default(value=...)`（如 `accent_color` 在 `variables.html:8` 默认 `#6f8396`，但演示 `config.toml:106` 设成了 `#ff7800`——**内置默认色与演示配置色不一致**，用户不配时拿到蓝灰、看 demo 却是橙色，容易产生认知落差）；其余默认散落在 `partials/head.html` 的 `scripts`/`styles` 数组条件和 `config.toml` 注释示例（很多键在 `config.toml` 里以 `# key = true` 注释形式给出，如 `# katex = true`、`# toc = true`）。
- **`default` 与布尔 `false`（用 `or` 链吞掉页面 `false` 的典型）**：
  - 直接布尔 `default` 如 `nav.html:74` `config.extra.nav?.show_theme_switcher != false or config.extra.nav?.show_theme_switcher`——这行表达式本身写得很别扭（且运算符优先级 `and` 高于 `or`）：`A and B != false or B` 在 `B` 为 undefined 且 `default_theme` 已设时第一个分支为假、整体为假；用户显式设 `show_theme_switcher = false` 时 `B != false` 为假，结果也正确但绕弯。真正简洁安全的写法是 `show_theme_switcher | default(value=true)`（第 0 章探针已证 `default` 不吞 false）。
  - **明确吞 `false` 的 `or` 链**：`head.html:43` 与 `:80` 的 `{% if page?.extra?.katex or section?.extra?.katex or config.extra?.katex %}`——全站或父分区开了 `katex = true` 后，单页写 `katex = false` 仍无法关闭 KaTeX CSS/JS 加载。同类 `toc_ordered` 在 `partials/toc.html:1` 也是 `page?.extra?.toc_ordered or section?.extra?.toc_ordered or config.extra?.toc_ordered` 真值链，无法页面级覆盖回 `false`。
  - 分页内联 TOC 条件写错键名：`page.html:6` 判断 `{%- if page?.extra?.toc and not page?.extra?.toc_sidebar -%}` 包含内联 TOC，而模板注释/config 另有 `toc_inline`（`config.toml:164` `# toc_inline = true`）；`article.html:128-130` 检查 `toc_inline`，但 `partials/toc.html:9` 里面又硬条件要求 `page?.extra?.toc or section?.extra?.toc` 才渲染列表——用户只设 `toc_inline = true` 而不设 `toc = true` 时，外层 include 了 `partials/toc.html`，组件内部 `:9` 却直接不输出任何列表，得到空 TOC 区域。多个开关条件之间互相打架。

#### D. 模板架构与 Tera 用法

- **结构与块**：`templates/base.html:19-48` 极简：`<html ... dir="{{ text_direction(lang=lang) }}" lang="{{ lang }}" {% include "partials/default_theme.html" %}>` → include `head.html` → `<body>` → 可选 nav → 可选 sidebar TOC（`page?.extra?.toc_sidebar or section?.extra?.toc_sidebar`，`:27`——注意这里也是 `or` 链，分区开 sidebar TOC 后单页无法关）→ `<main id="main-content">`（`block custom` + `block content`）→ footer → `extra_features.html` → `strings.html`。`base.html` 只定义 `body`（整包）、`custom`、`content` 三个块，页面模板通过覆写 `content` 或 `body` 定制（`article.html`、`page.html` 覆写 `content`）。没有独立的 `head` block 供子模板追加 meta/link（要加额外资源只能靠 `extra.styles`/`extra.scripts` 配置数组或覆盖整个 `head.html`），扩展灵活性不如有明确 `extra_head` block 的主题（tabi 用 `extend_head`、anemone 用 `block extra_head`）。
- **组件分工**：`templates/partials/` 负责页面区域拼装；`templates/components/` 放参数化组件。组件参数无类型注解（`image(url, url_min="", alt="", ...)` `translate.html` 等），例如 `alert` 组件用 7 个互斥布尔参数 `note=false, tip=false, important=false...`（`templates/components/alert.html:1-18`）串 if/elif 决定样式类名——用 7 个布尔选一个枚举值比直接 `type="warning"` 字符串参数繁琐且无法表达非法类型报错，不如 `component alert(type: string = "note")` 配白名单校验直观。
- **正文组件 `body` 处理**：`alert.html:20` 用 `{{ body | markdown | safe }}` 渲染块级正文，符合 Zola 0.23 块组件惯例；演示 Markdown 里展示组件代码时用 `{% raw %}...{% endraw %}` 包裹（`content/demo/index.md:256` 等）防止被内容模板提前执行——这是写组件文档必须遵守的正确姿势，值得 `zola-sep` 文档直接采用。
- **TOC 只展开两层**：`templates/partials/toc.html:13-25` 手写两层循环 `for h1 in toc` 和 `for h2 in h1.children`，`h2` 下面的三级标题不再递归（`article.html:80-96` 浮动 TOC 又复制粘贴了一遍同样两层循环，而 `partials/toc.html:9` 外层条件还要求 `toc = true`，两处条件还不完全一致）。对深章节文档站非常不友好；对比 anemone 10 行递归组件 `toc.render` 即可通吃任意深度。

#### E. 搜索

- **双后端可选**：通过 `config.search.index_format` 在 `elasticlunr_json` 与 `fuse_json` 间切换（`head.html:84-90`）：
  - `fuse_json`（demo 默认）：Zola 生成 `search_index.<lang>.json`（数组，每项含 `url`、`title`、`body` 等字段——实测 `out/search_index.zh-Hans.json` 结构为 9 个对象的数组，键为 `url/title/body`，`body` 是纯文本正文），前端加载 `fuse.js` + `search-fuse.js`。
  - `elasticlunr_json`：前端加载 `elasticlunr.min.js` + `search-elasticlunr.js`（如 B 节所述，`elasticlunr.min.js` 未随主题打包进 `static/`，用户开箱切换会报 `elasticlunr is not defined`）。
- **触发与索引加载**：索引 JSON **不预加载**，在点击搜索图标或按 `/` 打开搜索框时 `initIndex()` 里 `fetch(url)` 拉取并 `new Fuse(json, options)` 建索引（`search-fuse.js:5-29`）；URL 从隐藏 `<span id="search-index">` 文本读取（`extra_features.html:6`，`{{ config.base_url | trim_end(pat="/") }}/search_index.{{ lang }}.json`——按当前语言隔离索引，多语言各有一份 `search_index.<lang>.json`，且每个语言 `config.toml` 里都单独开了 `build_search_index = true` 与 `generate_feeds = true`）。**但是搜索脚本本身（`fuse.js` 24 KB + `search-fuse.js` 3.8 KB，或弹性搜索版两文件）在每页 `<head>` 都被 `defer` 加载**（`head.html:84-90, 110-114`），真正懒加载的只有 JSON 索引。对于 Pagefind 这类按块分包索引，`zola-sep` 的后端架构仍明显更优。
- **严重交互 bug**：
  - `/` 快捷键无上下文守卫（`search-fuse.js:113-118`）：全局 `keydown` 只要 `event.key === "/"` 就 `event.preventDefault(); toggleSearch()`。不检查 `event.ctrlKey`/`metaKey`/`altKey`，不检查当前焦点是否在 `<input>`/`<textarea>`/`contenteditable` 里，甚至**不检查搜索框自身**——用户在搜索框里输入含 `/` 的路径（如 `api/v2`）时，敲下 `/` 键会直接触发 `toggleSearch()` 把搜索框关掉！而 `elasticlunr` 版（`search-elasticlunr.js:185-190`）原样复制了同样的 bug。adidoks 至少检查了焦点不在 INPUT/TEXTAREA（`adidoks search.js:9-10`），duckquill 连这个都漏了。

#### F. 数学

- **KaTeX 全本地化且字体裁剪到位**：`static/katex.css` + `static/katex.min.js` + `static/auto-render.min.js` 都在 `static/` 本地。实测解析 `katex.css` 中全部 `url(...)`：只引用了 **20 个 `.woff2` 字体**（无 `.woff`/`.ttf` 回退引用），`static/fonts/` 下 20 个 KaTeX woff2 全部存在、0 缺失——作者预先裁剪了 `katex.css` 的非 woff2 格式引用，避免打包一整套几十种 `.woff`+`.ttf` 字体（对比 tabi 打包整套 KaTeX 字体更省静态体积，duckquill `out/fonts` 含 Inter/JetBrains Mono/KaTeX 合计约 1.3 MB 已算克制）。
- **按需开关但条件有缺陷**：`katex.css` 加入样式列表和 `katex.min.js`/`auto-render.min.js`/`katex-init.js` 加入脚本列表的条件都是 `page?.extra?.katex or section?.extra?.katex or config.extra?.katex`（`head.html:43-45, 80-82`）——全局默认 `katex` 不开（`config.toml:154` 注释 `# katex = true` 并明确警告 “This will make your page significantly heavier. Instead, consider enabling it per page/section”），这点有体积意识；但 `or` 链导致单页无法关全局开启（C 节），且**不是检测页面是否真有公式而是靠手工开关**，没开 `katex` 的页面写了公式也不会渲染（不像 zola-sep 有 `math.js` 按 DOM 内容探测兜底）。
- **定界符与代码块规避**：`static/katex-init.js`（仅 8 行）在 `DOMContentLoaded` 对 `document.body` 调 `renderMathInElement(document.body, { delimiters: [ {left:"$$",right:"$$",display:true}, {left:"$",right:"$",display:false} ] })`：
  - 只支持 `$$` 和 `$` 两种定界符，**不支持 `\(...\)` 和 `\[...\]`**；
  - 显式传了 `delimiters` 后，KaTeX auto-render 默认 `ignoredTags`（含 `pre`/`code` 等）仍然生效（KaTeX 内部 `ignoredTags` 与 delimiters 独立默认值），所以 `<pre><code>` 内代码块不会被误渲染——但内联 `<code>$x$</code>` 在 KaTeX 默认忽略标签里包含 `code`，同样被保护；美元货币 `$5 and $10` 在同一行出现两个 `$` 时仍会被当行内公式解析（KaTeX auto-render 的常见副作用，只能靠页面关闭 katex 规避，没有转义检测脚本增强）。

#### G. i18n 与 RTL

- **i18n 文件与键组织**：`i18n/` 共 **10 个** TOML 文件（含 `zh-Hans`、`zh-Hant`、`ar`、`fa`），键为扁平 snake_case，包含复数前缀键（如 `zero_minutes_read`/`one_minutes_read`/`many_minutes_read` 等）与 `language_name`（自描述语言名）。不用 Zola `trans`，用 `load_data` + `<translate>` 组件，`$NUMBER` 占位符替换（`translate.html:71-73`）——替换只处理 `$NUMBER`，不支持多占位符通用插值（如同时替换 `$DATE` 和 `$AUTHOR` 需要链多个 `replace` 或像 `footer.html:48` 那样手工 `replace(from="$ZOLA", to=...)`）。模板里仍有不少硬编码未走 `translate` 的英文，最明显是 404 页 `<h1>Page Not Found</h1>` 和正文、按钮 `Go Home`/`File an Issue`（`templates/404.html:9-16`）以及 `404` 页 title 用 `404 - Duckquill` 拼接逻辑（`partials/title.html`）。
- **RTL 支持（相对扎实）**：`<html dir="{{ text_direction(lang=lang) }}" lang="{{ lang }}">`（`base.html:20`）方向与语言都正确放在根元素；Sass 大量使用逻辑属性（`margin-inline-start/end`、`inset-inline-start/end`、`padding-inline`），并且有专门的 `:root[dir*="rtl"] &` 选择器处理特定组件方向（如 `sass/_article-list.scss:29,88,134,221,371` 翻转箭头伪元素/悬停位移，`sass/_article.scss:115,208`）；`dir*="rtl"` 写法兼容 `ar` 及地区变体。404 动图用 `<picture>` 媒体查询给减少动态用户静态图（`404.html:5`）也是细节亮点。语言切换链接加了 `lang="{{ lcode }}"` 但漏 `dir`/`hreflang` 属性（`language_switcher.html:26,32,37`）。

#### H. 资源处理与性能

- **Sass 与 `@use`**：`compile_sass = true`，`sass/style.scss:7-...` 使用现代 `@use` 导入约 40 个 partial 与 `mods/` 下的 7 个官方改装样式（classic-article-list、sticked-nav 等）。`_variables.scss` 提供 `theme-variables` mixin 给自定义 CSS 属性赋值；但 `content/mods/index.md` 的教程教用户在站点 Sass 里写 `@import "../themes/duckquill/sass/_variables.scss"; @include theme-variables using ($theme)`——把站点样式和硬编码主题目录名 `../themes/duckquill` 及内部 Sass mixin 耦合，主题改目录名或重构变量文件就会炸用户样式（主题 Sass API 契约不应作为公共接口暴露给站点 `@import`）。
- **暗色模式与 FOUC**：暗色实现为 `[data-theme="dark"]` + `@media (prefers-color-scheme: dark) { :root:not([data-theme="light"]) }`（`variables.html` 与 Sass 一致），三态（light/dark/system）切换器在 `<details class="closable">` 菜单里提供三个按钮（`nav.html:75-99`）。**防 FOUC 失败**：`partials/default_theme.html` 只在服务端写死 `config.extra.default_theme`（或 page/section 覆盖）对应的 `data-theme` 属性；用户存在 `localStorage` 里的主题偏好由 `static/theme-switcher.js:12-21` 读取并改 `data-theme`，但 `theme-switcher.js` 在 `<head>` 里以 **`<script defer>`** 加载（`head.html:92-94,112`）——defer 脚本在 HTML 解析完成后、DOMContentLoaded 前执行，若外部 CSS 已先渲染了默认浅色页面，就会先亮后暗闪一下（FOUC）；且 `localStorage.getItem` 无 try/catch（`theme-switcher.js:12`），`theme-switcher.js` 第 88-96 行直接 `document.getElementById("theme-light").addEventListener` 不判空——如果用户禁用了主题切换器按钮却仍加载了该脚本会报错（当前 `head.html:92` 条件与 `nav.html:74` 按钮条件基本同步，勉强不触发）。
- **缓存破坏与 SRI**：模板 `get_url(path=style)` / `get_url(path=script)` **全部没有 `cachebust=true`，也没有 SRI `integrity` 属性**（`head.html:59,112`）——升级主题 CSS/JS 后若 CDN/浏览器缓存了旧 `style.css`（无文件名哈希、无查询参数哈希），用户端会持续拿到旧样式导致新旧模板不兼容。本地 JS/CSS 命名固定（`style.css`、`theme-switcher.js`），必须配服务器短缓存策略否则易脏缓存。第三方库全本地化（Fuse、KaTeX、auto-render、GoatCounter `count.js` 也下载到了 `static/` 本地托管，见 `head.html:77,112` 用本地 `count.js` 加 `data-goatcounter` 属性——本地托管统计脚本避免第三方域请求这点比 tabi 从 `gc.zgo.at` 加载更隐私友好），但没有附带统一的第三方许可文件目录（`static/` 里未见 `LICENSE` 文件对应 Fuse/KaTeX/GoatCounter，仅 SCSS 头有 Duckquill MIT 头）。

#### I. 安全、可访问性、标准与开源规范

- **CSP 生成机制与实测 bug**：`templates/partials/csp.html` 用 `<meta http-equiv="content-security-policy">` 输出，`default-src 'none'`，`base-uri 'none'`、`form-action 'none'`（`config.toml:178-188`），并支持 `zola serve` 模式给 `connect-src` 自动加 `ws:`（`csp.html:27-30`）。结构上有三个实测/源码问题：
  1. **`script-src` 重复拼接且不去重**：`csp.html:8` 初始化 `script_src = "script-src 'self'"`，`:39-42` 遇到用户配置的 `directive == "script-src"` 时又往后面拼 `domain.domains`（demo `config.toml:182` 自己就写了 `{ directive = "script-src", domains = ["'self'"] }`）。实测产物 `out/index.html` 的 CSP meta 原文末尾为：`...;connect-src 'self' https://duckquill.goatcounter.com/count https://vmst.io https://toot.community;script-src 'self' https://duckquill.goatcounter.com/count 'self'`——`'self'` 出现两次，且把 GoatCounter 的信标接收路径 `https://.../count` 也加进了 `script-src`（脚本实际从本地 `count.js` 加载，`script-src` 里的这个 `/count` URL 没意义）。分号处理上由于 `:36`、`:42` 的 `continue` 跳过了 `:48` 的 `{% if not loop.last %};` 分隔符输出，最后靠 `:52,55` 手动补 `;connect-src` 和 `;script-src` 才没把相邻指令粘连——代码非常脆弱，用户调数组顺序极易产出拼接错误的指令。tabi 用数组+`unique` 明显更稳（zola-sep `csp.html` 单行固定模板+显式插值也比 duckquill 的 `continue` 绕法稳，只需注意 `csp_extra` 里别让用户重复写同名 directive）。
  2. **严格 `style-src 'self'` 无法工作**：`variables.html:1` 和 `strings.html:1` 每页都输出内联 `<style>`，`footer.html:58` 社交图标有内联 `style='--icon:...'`，所以默认 CSP 的 `style-src` 必须写 `'self' 'unsafe-inline'`（`config.toml:183`）。配色覆盖本可以用 CSS 自定义属性写到外部样式表或 `style` 最小化+哈希方案，或者允许 CSS 变量通过其它非内联手段；但“开 CSP 就必须 unsafe-inline 样式”对 XSS 纵深防御打了折扣（相比 `script-src 'self'` 无内联脚本要好，至少脚本层面较干净）。

#### J. CI/CD、文档与部署规范

- **CI/CD**：克隆下来的仓库根目录**没有任何 CI 配置文件**——无 `.github/`、无 `.forgejo/`、无 `.gitlab-ci.yml`、无 `.woodpecker.yml` 目录（目录列表核实过，只有 `.editorconfig`、`.gitattributes`、`.gitignore`、`.prettierignore`、`typos.toml`）。项目托管 Codeberg，发布/测试流程不在仓库内公开维护（或依赖作者本地脚本/外部私有 CI）。这直接导致前述诸多可验证 bug（`/fr/` feed link 错误、`translate` 缺 `lang`、meta description 写死站点描述、URL 猜测 404、`or` 链吞 false）长期留在主干而未被发现——因为没有任何自动化门禁跑构建后断言。
- **发布物打包与版本**：`sass/style.scss:2` 头注释标明 `Duckquill v6.3.0`；有 `CHANGELOG.md`（31 KB 维护记录）和 `theme.toml` 规范字段。无 release 打包脚本、无打包白名单；用户安装依赖从 Codeberg `git clone` 或 submodule。`static/processed_images/` 里提交了 Zola 构建缓存图片，说明作者发布前未对产物/构建缓存目录做严格清理边界（`.gitignore` 只有几行，查看内容确认只忽略 `public` 等——未忽略 `static/processed_images`）。演示内容通过 73 个符号链接做多语言复用，在非 Linux/macOS 或打包 zip（zip 常不保留 symlink）分发时极易损坏。
- **demo 部署**：演示地址 `https://duckquill.daudix.one` 是独立域名（非 GitHub Pages 子路径），仓库内**没有** `netlify.toml`、`vercel.json`、Pages 部署 workflow 或 nginx 配置——部署平台配置不在仓库内，外人无法审计它的 `base_url`、重定向和缓存头配置。
- **README 与文档结构**：README 本身极薄（42 行）：徽章、一句话定位、Zola ≥0.23.0 要求、截图、一句 “Docs are provided in form of a live demo”（README:15）、一段“Know your rights”逐条解释 MIT 权利的口语化说明（`:17-27`）、行为准则与作者签名。没有离线安装步骤、没有 `theme = "duckquill"` 配置示例、没有升级指引和故障排查。
  - 详细文档全部放在 demo 内容目录中：`content/demo/index.md`（组件/特性展示与配置代码示例，含 `{% raw %}` 示范）、`content/mods/index.md`（官方 Sass 改装指南，教用户改 Sass 变量/引入 mixin）以及博文示例。`content/mods/` 把“可组合的样式 mod”单独成目录并维护说明是不错的社区扩展形态（例如 `sticked-nav`、`classic-nav` 等视觉偏好作为 mod 而非都堆开关），但文档依赖网络、离线无法阅读配置表，且 `.editorconfig` 声明 `indent_style = space / indent_size = 2` 与实际代码 Tab 缩进不符，显示工程细节疏于自动化校验。

#### duckquill 借鉴边界小结

| 类别 | 具体项（文件与行号） | 许可/适配条件 |
|---|---|---|
| 值得借鉴 | KaTeX `katex.css` 只保留 woff2 URL 并配齐 20 个本地 woff2 字体、0 缺失（实测 `katex.css` 与 `static/fonts/` 对比）；默认系统字体栈＋可选 `bundled_fonts`（`config.toml:110-113`、`head.html:39-41`）；`get_url` 解析 `@/blog/_index.md` 内部内容链接（`nav.html:35,55` 与 `config.toml:205-210`）；`resize_image` 1200×628 生成 OG 卡片＋`colocated_path` 取同目录封面（`card.html:5-7`）；404 动图配 `<picture>` 静态降级（`404.html:4-7`）；`github_alerts`、`bottom_footnotes`、`smart_punctuation` 与 `style="class"` 双 giallo 主题高亮配置（`config.toml:27-36`）；演示代码示例用 `{% raw %}` 包裹 `{{<...>}}`（`content/demo/index.md:256`）；组件本地化字符串注入隐藏 `<span>` 的做法在 `script-src 'self'` 下能避免内联 script 传参（但 zola-sep 已用 `data-*` 属性传参，更优） | MIT；单个小函数/模板片段复制需保留 MIT 归属，Katex CSS 修改产物若复制注意 KaTeX MIT 许可一并保留 |
| 有条件借鉴 | Fuse 作为无 Pagefind 环境回退搜索的思路（`search-fuse.js` 配置权重 title:3/description:2/body:1 可参考，但代码必须重写为 DOM `textContent` 渲染＋await 索引就绪＋防抖＋输入框守卫）；Mastodon 评论点击按钮再加载的模式（`comments.html:50-61`，代码须重写昵称 `innerHTML` 为 `textContent`，且去掉外部二维码服务）；KaTeX `katex-init.js` 的 `$`/`$$` auto-render 精简调用（需自行加代码块忽略与 `\$` 转义说明，不如 zola-sep 现有 math 检测+MathJax 方案）；`feed_filenames` 同时输出 rss.xml 和 atom.xml 并用 `<details>` 列多个 feed（`config.toml:10`、`nav.html:100-127`，比 tabi/duckquill 自己重写 atom 模板更贴合 Zola 原生） | MIT；评论/搜索代码不建议直接复制，概念吸收后按 zola-sep 的 XSS/CSP 基线重写 |
| 明确不应借鉴 | 73 个内容 `.md` 符号链接复用语言内容（Windows/zip 分发直接构建失败）；语言切换器字符串替换 `current_url` 不读 `translations`（`language_switcher.html:23-38`）且无 hreflang 标签；404 文案硬编码英文且无 noindex、canonical 退化为 `/`（`404.html:9-11`、`head.html:14`）；`<link rel=alternate>` feed 漏 `lang`（`head.html:26-30`）；meta description 全站写死 `config.description`（`head.html:4`）；`translate` 组件 `lang` 默认 `"en"` 而 94 处调用只 3 处传 lang（`translate.html:21`）及文件级词典回退；`or` 链吞 `false` 控制 `katex`/`toc`（`head.html:43,80`）与 TOC 只支持两层且 `toc_inline`/`toc` 开关互相冲突；搜索结果 `innerHTML` 拼 title/body 且不转义、href 不加引号（`search-fuse.js:70,81,92-96`、`search-elasticlunr.js:126-129`）；`/` 快捷键在输入框内也触发关闭搜索框（`search-fuse.js:113-118`）、`fuse` 未就绪竞态与未使用的 debounce；缺 `elasticlunr.min.js` 却提供 elasticlunr 模式开关；主题脚本 `defer` 导致 localStorage 暗色 FOUC；模板无 `cachebust` 也无 SRI；内联 `<style>`/内联 `style` 迫使 CSP 样式 `unsafe-inline`，CSP `continue` 拼接产生重复 `'self'`（`csp.html`）；评论 `display_name`/`spoiler_text` 用 `innerHTML` 远端 XSS 与外部二维码服务泄露 IP；`base.html` 未定义 `target_blank` 变量导致 `rel` 拼接失效、`rel=" me"` 前导空格；`.editorconfig` 与实际缩进不一致、无 CI、无离线安装文档、提交 `static/processed_images` 构建缓存、教程耦合 `../themes/duckquill` 内部 Sass 路径 | 与许可无关，属正确性/安全/可维护性问题 |
