## 逐主题详审（组3）：2.1 Linkita

路径：`themes-src/linkita/`，commit `21bf5120...`。

#### A. 许可证与 Zola 版本兼容性

- 许可证 MIT（`theme.toml:3`、`LICENSE:1-21`），版权行同时列出 `Copyright (c) 2023 st1020` 和 `Copyright (c) 2024-2026 Salif Mehmed`（源自 Kita，见 `theme.toml:13-16` `[original]`）。复制或改写其模板/JS 片段到 BSD-2-Clause 的 `zola-sep` **法律上兼容**，但必须保留上述 MIT 版权与许可声明（放入源文件头或 `NOTICE` / `REUSE.toml`），不能只署 Salif 一人而漏掉 st1020。
- `min_version = "0.23.6"`（`theme.toml:5`）准确。`main` 分支全面使用 Tera 2 组件语法：`{% component ... %}`、XML 风格调用 `{{ <_str key=\`...\` /> }}`、`{% <_profile_name ... /> %}` 标签调用、map 展开 `{...ctx, ...}`、可选链 `?.`、隐式参数 `@config` / `@ctx`（例如 `templates/components/_profile_name.html:1` 声明 `{% component _profile_name(username: string, lang: string, @config: map) %}`，参数带类型标注）。
- README `80` 行明确分流：`main` 用于 Zola > 0.23.0，旧版 Zola 切 `tera1` 分支（`README.md:80-94`），`theme.just:93-104` 也有对应的 `commit_main` 与 `commit_tera1` 配方。这种分支隔离比让单分支同时兼容 Tera 1/2 干净。
- Zola 0.23.6 实测原样挂载构建成功（见 B）。组件兼容上限要求 Zola 0.23.6 特性（如 `config.mode`、`throw()`、隐式参数类型 map 等），不要把这些写法直接照抄进声称兼容 0.22 的主题。

#### B. 实际构建测试

1. **裸仓库**（副本根直接 `zola --root ... build`）：退出码 0，耗时 10.998 s（Zola 自报 10.6 s），`0 pages / 0 sections`，生成 2 个 HTML（`index.html` 是空内容 Linkita 首页骨架，`404.html` 使用 `page.title` 为空后走 `variables.html` 合成的错误页文案）。发布 JS 35 个共 493,737 B raw / 146,585 B gzip；CSS 8 个共 149,845 B raw / 24,879 B gzip；总输出 1,072,264 B。
   - 预置 `config.toml:2-3` 设 `compile_sass = false`、`build_search_index = false`，静态目录自带 `main.min.css`、`zola-theme.min.js` 与本地 KaTeX 全套文件，**使用者不需要 Node/pnpm**。
   - `config.toml:1` 的 `base_url` 被写成一个 GitHub commit URL（疑似临时占位提交残留），且 `[extra]` 为空，不具演示配置参考价值；README `32-34` 引导用户改用外部 `linkita-start` 模板仓库建站点。
2. **真实挂载 harness**（`theme = "linkita"`，`base_url` 带 `/sub/`，en 默认语言 + fr、ar 额外语言，`taxonomies` 在 fr 下重复声明，`build_search_index = true`）：**退出码 0，耗时 1.231 s**（重跑 2.64 s，Zola 自报 2.2 s），生成 4 个内容页和 4 个节，共 16 个 HTML 文件（含分类/标签列表与词条页、`404.html`）。
   - 输出目录共 155 个文件，总输出约 1.23 MB。发布的 JS 38 个共 518,395 B raw / 153,193 B gzip，CSS 10 个共 151,642 B raw / 25,581 B gzip（含为 harness 开启 class 高亮后 Zola 生成的两张 giallo CSS）。
   - **普通首页实际加载本地资源**：JS 仅 `js/zola-theme.min.js`（8,326 B raw / 2,511 B gzip）；CSS 为 `giallo-light.css`、`giallo-dark.css`、`main.min.css`、`icons.css`、`admonition.css` 共 46,831 B raw / 9,167 B gzip（其中两张 giallo CSS 合计约 1.8 KB raw / 0.7 KB gzip）。
   - **开启 `math=true` 与 `mermaid=true` 的文章页实际加载本地资源**：本地 JS 284,893 B raw / 80,362 B gzip（主题包 + 本地 KaTeX 与 auto-render），本地 CSS 71,624 B raw / 12,694 B gzip（多了 KaTeX CSS）。此外页面还会从内联 `<script type="module">` 联网请求 jsDelivr 的 Mermaid ESM（未计入上述本地体积，实际通常还有数百 KB gzip）。

#### C. 配置与默认值模式

- `theme.toml` 本身 `[extra]` 是空表（`theme.toml` 只有 16 行），所有默认配置值都通过**模板内 `default` 与可选链回退**表达，README 给出完整示例并反复标注 “Default value: ...”（如 `README.md:273-346,509-567`），建议使用者“注释掉不用的变量而不是写空值”（`README:185-187`）。这与 `zola-sep` “theme.toml 声明全部键 + 模板默认副本”的路线相反，但不依赖双份真源机械比对。
- 嵌套选项表组织得很清楚：
  - `[extra.languages.<lang>]`：放每个语言的 `locale`、`date_format`、`hreflang`、`num_format`、`page_info`、`header_menu_name`、`header_buttons`、`taxonomy_descriptions`、`term_descriptions`（`README:509-567`，模板如 `_page_info.html:13-23`）。这弥补了 Zola `config.extra` 不按语言分叉（§1.6）的缺口，是**多语言主题值得借鉴的设计**。
  - `[extra.menus]` 用 `@base` 占位 URL 和按语言 `names` 表（`README:370-394`，`_link.html:7-10` 把 `@base` 换成当前语言 `get_url(path="", lang=ctx.lang)`）。
  - `[extra.profiles.<name>]` 和 `[extra.profiles.<name>.languages.<lang>]`（`README:401-476`）支持多作者与作者资料翻译，变量传递时用 `@ctx` 隐式上下文和可选链 `config.extra.profiles?[...]`（`variables.html:61-78`）。
- `default` 使用很规范：字符串默认值显式传 `boolean=true` 让空串也回退（`partial_head.html:1-2` `config.title | default(value="", boolean=true)`、`title_separator | default(value=" | ", boolean=true)`）；布尔回退用普通 `default(value=...)` 保留 `false`（`index.html:55,58` `page.extra.math | default(value=config.extra.math)`）。**没有踩 `boolean=true` 吞 false 或 `or` 吞 false 的坑**。
- 页面/分区覆盖：支持 `page.extra.math` / `mermaid` / `cover` / `toc` / `page_info` / `style.bg_color` 等覆盖全局配置（`index.html:55-60`、`_head_style.html:2-13`），类型混杂如 `toc` 允许布尔或表（README `324-328`），但同键多类型时下游分支要小心。

#### D. 模板架构与可访问组件

- **组件粒度与复用**：`templates/components/` 下约 40 个小组件，基本一个文件一个职责（`_math.html`、`_mermaid.html`、`_og_image.html`、`_datetime.html`、`_str.html` 等），默认参数写在组件签名里（如 `_link_static.html:1` `cachebust=true`、`_cover_image.html`、`_datetime.html:1`）。对比 Serene 把 6 个正文组件塞进一个 `prose.html`，Linkita 的细粒度文件让使用者更容易只覆盖单个组件而不连带复制无关组件。
- **隐式参数减少样板**：`_str` 只声明 `key` 加 `@i18n: map`（`_str.html:1`），`_link` 声明 `@ctx: map`（`_link.html:1`），调用处不用每回传词典/上下文；`variables.html:22-31` 用 spread 持续扩充 `ctx` map（`{...ctx, ...}`），这是 Tera 2 很干净的上下文组装方式。
- **上下文归一化解决 404/分类页缺变量问题**：`variables.html:1-18` 在基模板开头把 `section` 赋给 `page`、为分类页和 404 合成 `page = {"lang": lang, "extra": {}}` 等结构，并显式拒绝 `page` 和 `section` 同时定义（`variables.html:3-5` `throw()`），保证后续所有组件里 `page` 恒为 map，避开 Tera 2 未定义根变量错误。这个模式非常适合想减少重复 `if page is defined` 的主题；代价是后续代码要注意 `ctx.is_page` / `ctx.is_section` / `ctx.is_404` 区分真实页面类型（Linkita 自己用 `is_section` / `is_taxonomy` / `is_404` 标记，`variables.html:6-16`）。
- **覆盖钩子（inject）设计**：主题自带 8 个空钩子文件 `templates/injects/{head,head_end,header_nav,body_start,body_end,page_start,page_end,footer}.html`（`index.html:9,19,26,62` 等处 include），README `159-168` 指导使用者在站点 `templates/injects/...` 放同名文件注入统计脚本、额外 head 标签等，**不需要覆盖整页模板**。配合 Zola 的模板 fallback 机制（§1.6），这是比复制整个 `base.html` 优雅得多的扩展方式，值得 `zola-sep` 参考（zola-sep 当前有 `head_extra`/`page_meta` 钩子概念，可核对是否已覆盖 footer/body_end 等位置）。
- **图标组织**：双轨制——按钮小图标在 `static/icons.css:1-6` 中写成 CSS 变量 `--icons-*: url('data:image/svg+xml;utf8,...')`，HTML 里用 `background-image: var(--icons-home, url(icons/home.svg))`（`partial_header.html:46`），零额外请求、HTML 干净；代价是 `background-image` 里的 SVG **不能继承页面 CSS `color`**，Linkita 只能用 `dark:invert` CSS filter 来翻转图标颜色（`partial_header.html:38`）。社交图标则通过 `icons/*.svg` 路径和 `get_image_metadata(..., allow_missing=true)` 检查本地图标是否存在，不存在时回退到 jsDelivr 上的 simple-icons URL（`_link_social_icon.html:1-13`）——回退外链会影响隐私/CSP 且外部背景 SVG 同样不能继承 `currentColor`。总体不如小型 `<svg>` 内联 `currentColor` 可控，但少请求思路适用于颜色固定或只需明暗两态的图标。

#### E. 搜索

- 方案：**Zola 原生 elasticlunr JS 索引**（`build_search_index = true` 时启用；`index.html:27-29` 只在 `config.build_search_index` 为真时渲染搜索组件）。`_search.html:5-16` 强制要求 `config.search.index_format == "elasticlunr_javascript"`，用户若改成 `fuse_javascript` 或 JSON 格式会直接在模板中 `throw("Search index format is not supported: ...")`。
- **懒加载索引与大库**值得肯定：初始页面只加载 8.3 KB 主题总 JS 包，不加载 elasticlunr 或索引；用户点击搜索按钮后才用 Promise 串行 `loadScript` 按需插入 `<script async>`（`static/js/theme/search.js:25-28,77-86`），依次加载 `search_index.<lang>.js`、`elasticlunr.min.js` 和语言插件（`_search.html:6-13`）。
- **交互与可访问性很弱**：
  - 搜索输入直接使用浏览器原生 `prompt("Enter your search term")`（`search.js:13`），英文硬编码、无输入联想、无结果数实时更新、无键盘上下选择结果；结果写到静态 `<ul id="linkita-search-results">`（`_search.html:3`），容器没有 `role="dialog"`、`aria-modal` 或 `aria-live`。
  - 弹层只是切换一个 div 的 `.hidden` 类（`search.js:11-16`），没有 `<dialog>`、没有 Esc 关闭监听（只能重新触发 prompt 再取消）、没有焦点归还或背景 `inert` 处理。键盘快捷键用 HTML `accesskey` 属性加 Alt 组合键（`partial_header.html:30,78` 等），与屏幕阅读器快捷键冲突风险高。
- **XSS 防护（给行号）**：结果渲染虽然用了 `innerHTML`（`search.js:56`），但对 `q`、`result.ref`、`result.doc.title` 都调用了 `this.myEscape(...)`（`search.js:50,53-54,58`），`myEscape` 在 `search.js:72-75` 转义了 `& < > " '` 五个字符，因此标题里的 HTML/引号会被转义，**不存在 Blow 那种直接拼接未转义标题的 XSS 洞**。`search.js:24,30` 的错误提示中一处插入了加载失败 reject 出来的 `error`（即 `loadScript` reject 的脚本 URL，`search.js:81`），该 URL 来自 `_search.html` 生成的本地路径，属可控模板输入，风险低。最佳实践仍建议改用 `createElement` + `textContent` 彻底不碰 `innerHTML`。

#### F. i18n（重点审计）

- **整体路线**：明确放弃 Zola 原生 `trans()`（四款主题中只有 Linkita 做了完整界面文案多语言），改用 `load_data` 读取 JSON 词典 + `_str` 组件查表（`variables.html:36-46`、`_str.html:1-9`）。原因很现实：原生 `trans()` 无按键回退、无插值（§1.1），而 Linkita 词典格式支持回退和“待修订标记”。
- **词典 JSON 结构**（如 `static/i18n/zh.json:2-10`）：每个键对应 `{ "value": "标签", "fallback": "Tags", "needs_edit": "" }`。`_str` 组件逻辑（`_str.html:2-8`）：`i18n[key].value` 非空则输出 `value`，否则输出 `fallback`，都没有则 `throw("No translation for key: ...")`。**语言内缺失某条 value 时自动退回英文 fallback**——这比原生 `trans()` 缺键直接炸构建更健壮，也比 zola-sep 单纯扁平字符串多一层“未翻译回退英文”语义。
  - **隐患 1**：`_str` 在值上直接加 `| safe`（`_str.html:3,5`）！如果站点使用者或翻译贡献者在 JSON 的 `value` 里写了 HTML/`<script>`，会绕过 Tera 自动转义直接输出。虽然词典通常是站点自己维护的可信配置，但 `zola-sep` 若参考该回退结构，**普通文案不要用 `| safe`**，只对明确需要链接标记的个别键单独处理（并且先转义或 Markdown inline 渲染）。
  - **隐患 2**：不支持按键级外部差量合并。`load_data` 只返回搜索顺序中第一个命中的文件（§1.5），`variables.html` 选中一个 JSON 后就不再叠加其它文件。实测站点根放只改 1 个键的 `i18n/zh.json` 后，其它键全部报 `No translation for key` 而构建失败（§2.1 B）。使用者若想改一个词，**必须整份复制该语言 JSON**（约 150+ 键）到站点根 `i18n/` 或 `static/i18n/`，漏一个运行时用到键就会让页面构建失败。
- **README 对用户自定义文案的指导不足**：
  - 多语言菜单给得很全：三种方式——`names` 按语言 map、`extra.menu_i18n = true` 使用 `static/i18n/menu.json`、`[extra.languages.<lang>].header_menu_name` 分语言指定菜单（`README.md:379-399`）。这部分体验好。
  - 但界面词典的 Localization 章节（`README.md:636-645`）只面向**主题贡献者**：告诉开发者去 `static/i18n/` 新建 `LANG_CODE.json` 并运行 `node ./static/i18n/sync.js`。它没有告诉普通使用者如何在不改主题仓库的前提下覆盖单个文案；`static/i18n/menu.json` 若用站点 `static/i18n/menu.json` 覆盖则又是一份完整文件覆盖（`variables.html:49` `load_data` 不带 `required=false`，且未写 `format` 但 `.json` 后缀可自动识别格式）。

#### G. 资源处理与性能

- **Sass vs 原生 CSS**：用 Tailwind v4 + CSS 自定义属性（`_head_style.html:14-16` 写 `--bg` 和 `--header` 供浅色/深色使用），主题源码不用 Sass，站点配置 `compile_sass=false`（`config.toml:2`），Zola 构建时不编译 Sass。但产物里同时存在源输入 `app.css`、未压缩 `main.css`、压缩 `main.min.css` 等冗余公开文件（§2.1 C）。
- **`cachebust` 与 SRI**：本地资源通过 `_link_static` 统一走 `get_url(..., cachebust=true)`（`_link_static.html:1-3`），生成 `?h=<sha256前20位>` 查询哈希（实测 HTML 里 `<script src="https://example.org/sub/js/zola-theme.min.js?h=3ec18...">`），且缓存查询不影响静态服务器直接命中文件。开发 `zola serve` 模式 `_scripts.html:2-10` 逐个加载未压缩 `static/js/theme/*.js` 方便调试、生产 `zola build` 加载合并压缩包（`_scripts.html:11-14`），这个 serve/build 分离很贴心。**不足**：本地 CSS/JS 不带 SRI `integrity` 属性（只有同源 cachebust）；SRI 只出现在 CDN KaTeX 分支。
- **字体**：无额外正文字体下载（使用系统/排版字体栈，Tailwind typography），KaTeX 仅 woff2（约 254 KB 字体文件）值得肯定；默认 `katex.min.css` 是 `font-display:block` 不利 FOIT，可改指向已自带但未用的 `katex-swap.min.css`。
- **图片**：封面支持手填 `width` / `height`（`_cover_image.html:9-12`），并用 `og:image` 的 `width`/`height`（`_og_image.html:24-27`）同步 Open Graph，减少 CLS 与分享解析失败。`gallery` 组件用 `resize_image` 生成 240×180 缩略图（`components/gallery.html:20-26`），但 `<img>` 没写 `width`/`height`、没有 `loading="lazy"`。普通 Markdown 图片懒加载依赖用户自己在 `[markdown]` 设 `lazy_async_image = true`（README 配置示例未列这一项）。
- **JS 加载阻塞与内联量**：`zola-theme.min.js` 和 serve 模式 7 个 JS 文件都放在 `<head>` 里且**没有 `defer` / `async` / `type="module"`**（`templates/components/_scripts.html:4-13`，由 `index.html:12` 在 `<head>` 内包含）——**是同步阻塞解析的脚本**，即使文件只有 8.3 KB 也会阻塞首屏 HTML 解析。应当改为 `<script defer src=...>` 或 `type="module"`。此外 `partial_header` 有多个 `onclick="window.location.href=..."`（`partial_header.html:36` 把 `<button>` 当链接用，影响复制链接/中键新标签打开）和 `onclick`/`onkeydown` 内联处理器（第 52-62、71-79、119-120 行），既不利 CSP 也不利可访问性（`<button role=button>` 用 `<div role="button" tabindex="0">` 模拟菜单按钮，`partial_header.html:117-121`）。

#### H. 安全、SEO、可访问性与开源治理

- **CSP 兼容度低**：没有 CSP meta/响应头模板（模板内无 `Content-Security-Policy`）；每页至少 2 个内联 `<script>`（数学/搜索页 4 个）、1 个内联 `<style>`（`_head_style.html:14-16` 把可配置颜色插进 CSS）以及 3–4 个内联 `on*` 事件属性。若用户开启严格 CSP（如 `zola-sep` 的 `script-src 'self'`），Linkita 的搜索初始化、语言按钮初始化、数学初始化、菜单和主题切换都会失效。另有内联动态 `style="--url: url(icons/...)"`（`components/admonition.html:10`）要求 `style-src-attr 'unsafe-inline'`。
- **XSS / 模板注入面**：`_str`、`_copyright`（`components/_copyright.html:3-28`）、`_link` 输出（`_link.html:27-29`）多处使用 `| safe`。`_copyright` 先用 `| safe` 再 `replace` 最后 `markdown(inline=true) | safe`：若站点 `copyright` 配置来自不可信输入则可注入 HTML，配置层属可信站主所以风险有限；普通 `i18n` 文本 `_str` 加 `| safe` 则建议避免。`_link` 对 `dest` 允许外部 URL 输出且没有自动限制 `javascript:` scheme（`zola-sep` 的 `sep.href` 有 `allowed_schemes` 白名单，优于 Linkita `_link`）。
- **SEO / Open Graph / Twitter**：
  - 优点：title 与 description 做了合理长度截断和 summary 回退（`partial_head.html:26-64`），`og:url`、`canonical` 用 `current_url`（65-72 行）；文章输出 `og:type=article`、`article:published_time` / `modified_time`（用 `%FT%T%:z` 生成正确 ISO 时间）、`article:author`、`article:tag`（74-93 行）；`og:image` 绝对 URL + `og:image:alt` + `width/height`（`_og_image.html:1-29`）；Feed alternate 链接细致（107-136 行）；`theme-color` 区分明暗（`_head_style.html:18-20`）。
  - **缺口**：完全没有 Twitter Cards 标签（无 `twitter:card`、`twitter:title`、`twitter:image`）；没有 `og:locale` / `og:locale:alternate`；没有 JSON-LD；无 `og:image` 且 profile 也未配置 `og_image` 时不输出任何分享图（合理回退，但没有全站默认 `og_image` 回退链，只有 profile 级和 cover 级，`_og_image.html:2` 条件只看 `ctx.image.url` 与 profile `og_image`）。canonical 在 404 页因 `current_url` 未定义而不输出（`partial_head.html:65`），合理。
## 逐主题详审（组3）：2.2 Serene

路径：`themes-src/serene/`，commit `96cbbbf7...`。

#### A. 许可证与 Zola 版本兼容性

- MIT（`theme.toml:3`、`LICENSE:1-20`，版权 `2021-present isunjn`）。复制模板或 JS 片段进 BSD-2-Clause `zola-sep` 兼容，保留版权与 MIT 声明即可。
- `min_version = "0.23.4"`（`theme.toml:5`），在 Zola 0.23.6 上原样挂载构建通过。已全面迁移到 Tera 2 组件：`CHANGELOG.md` 6.0.0（2026-09-06）明确写着迁移到 Zola 0.23 / Tera 2、短代码重写为 Tera 组件、`config.example.toml` 改名 `zola.toml.example`（官方 0.23 默认配置文件名 `zola.toml`）。组件文件放在 `templates/_components/`，用 `{% component name(...) %}` 定义，正文里用 `{{ <figure ... /> }}` 或 `{% <quote> %}...{% </quote> %}` 调用（`USAGE.md:325-383`）。

#### B. 实际构建测试

1. **裸仓库**：退出码 0，耗时 2.070 s（Zola 自报 1.4 s），0 内容页/节，2 个 HTML；发布 JS 2 个（17,540 B raw / 5,452 B gzip），CSS 5 个（38,120 B raw / 8,743 B gzip），总输出 83,164 B（33 个文件）。注意 `index.html` 是 Zola 自带“找不到模板”占位页而非主题首页：主题根只有 `templates/home.html`、没有 `templates/index.html`（`zola.toml:5` 的 `theme = "serene"` 也被注释掉，裸跑时根 `templates/` 仍被当作站点模板加载）。使用者必须把 `_index.md` 设 `template = "home.html"`（`USAGE.md:26-28`）或按 README 建内容。
2. **真实挂载 harness**（站点配置 `theme = "serene"`、子路径 `base_url`、`compile_sass=true`、class 高亮，`home.html` / `posts.html` + `page_template="post.html"` / `prose.html` / collection 组件、多篇文章含代码/脚注/数学/Mermaid）：**退出码 0，耗时 1.131 s**（首轮 0.945 s，Zola 自报 561–794 ms），生成 8 个 HTML 页面（首页、文章列表、2 篇文章、projects 页、tags 列表与词条页、404）。
   - 输出目录 42 个文件，总输出 150,078 B。发布的 JS 2 个共 17,540 B raw / 5,452 B gzip（`lightense.min.js` 7,908 B / 2,583 B gzip，`main.js` 9,632 B / 2,869 B gzip）；CSS 5 个共 38,120 B raw / 8,743 B gzip（含 Zola 编译的 `main.css` 26,626 B raw / 5,576 B gzip、`giscus_dark.css`、`giscus_light.css`、两张 giallo CSS）。
   - 文章页实际加载本地 JS 17,540 B raw / 5,452 B gzip，本地 CSS 27,512 B raw / 5,923 B gzip（`main.css` + `giallo-light.css`）；数学 `math=true` 的 KaTeX 资源全部走外部 jsDelivr CDN，未计入本地字节。
   - **子路径实测断链**：在 `base_url = "https://example.org/sub/"` 下，文章页 HTML 中出现 `href="/giallo-light.css"` 和 `src="/js/lightense.min.js"`（`templates/post.html:36,156`，`prose.html:24,82` 同样写死根相对 `/`），这两个请求会打到站点域名根 `/` 而非 `/sub/`；`static/js/main.js:8` 切换主题时把高亮 CSS 改成 `/giallo-${theme}.css` 也写死根路径。首页的 `lightense.min.js` 用了 `get_url`（`home.html:122`），跨模板写法不一致。`figure` 组件传 `/img/a.png` 时原样输出 `src="/img/a.png"`（`_components/prose.html:43`），同样丢 `/sub/`。

#### C. 配置与默认值模式

- `theme.toml [extra]` 为空（`theme.toml:12`），默认配置集中在根目录 `zola.toml` 和 `zola.toml.example`（75 行），README 引导用户复制整份 `zola.toml` 改配置（`USAGE.md:172-181,505`）。由于默认值靠模板内回退，用户如果只写 `theme = "serene"` 而不复制 `zola.toml`，模板回退仍能跑（`back_link_text` 默认回退在 `post.html` 调用处等），但部分键如 `config.extra.name` 在 `home.html:54` 直接读取且无回退（未设时 Tera 2 打印空串，不崩），`config.extra.nav`（`home.html:66`）和 `config.extra.links`（`home.html:75`）未设时若访问未定义根 map 键字段会报错风险——纯模板直拷需附带推荐配置。
- **布尔回退链做得规范**：`post.html` 中统一模式 `page.extra.math if page.extra.math is defined else (section.extra.math if section.extra.math is defined else (config.extra.math if config.extra.math is defined else false))`（`post.html:38,64,96,122-127,138,143`）。显式 `is defined` 保证**全局 `math=true` 时页面写 `math=false` 可以真正关掉**（不会被 `or` 或 `default(boolean=true)` 吞掉），支持“页面 front matter → 所属 section `_index.md` → 全局 `[extra]`”三级回退，`USAGE.md:216` 明确文档化了这条规则。
  - **缺点**：同一条长链在 `post.html` 里重复写了 10 次左右，可读性差且 `section` 只取直接父级（第 5、10 行 `get_section(path=page.ancestors | last)`，不递归更深层祖先分区），对嵌套深文档库不如 `zola-sep/components/setting.html:15-25` 的祖先链/集中组件优雅。`outdated_alert_text_before` 等字符串没有走 page 级（注释说只 section→config），但 `post.html:127` 又没给默认 fallback 中文/配置字符串回退到空串（`default` 写死 `""`），配置缺省就会出现 `" 120  days"` 拼接。
- **front matter 覆盖丰富**：`toc`、`code_copy`、`comment`、`math`、`mermaid`、`outdated_alert`、`reaction`、`lang`、`date_format`、图片 `og_image` 等均可按页覆盖；front matter 键放在 `[extra]` 下（`USAGE.md:185-218`）。

#### D. 模板架构与可访问组件

- 继承层次：`_base.html` 定义 `lang`、`page`、`title`、`desc`、`head`、`content`、`script` 等 block；页面类型用独立模板文件 + front matter `template` 指定（`home.html`、`posts.html`、`post.html`、`prose.html`、`404.html`）。taxonomy 模板放在 `templates/tags/{list,single}.html` 和 `templates/categories/{list,single}.html`——这是 Zola 原生支持的**按 taxonomy 名指定专用模板**约定：Zola 在缓存构建时探测 `{kind.name}/list.html` 与 `{kind.name}/single.html` 是否存在，存在则优先使用，不存在才回退到通用 `taxonomy_list.html` / `taxonomy_single.html`（`components/render/src/cache.rs:193-196`、`components/render/src/renderer.rs:83,104`）。Blow 的 `templates/categories/list.html` 和 `tags/list.html` 用的也是同一原生约定（优点是可以让 tags 和 categories 页面有不同版式，代价是文件名不直观的用户需要知道这个约定）。本组 harness 中 tags 列表与词条页无需额外配置即成功用 `tags/list.html` 和 `tags/single.html` 渲染。
- **组件内容安全注释与 Markdown 先行渲染**：`_components/prose.html:1-5` 和 `_components/collection.html:1-5` 明确写出关键经验：Zola ≥ 0.23 正文先当 Tera 模板渲染再交 Markdown 解析，所以组件输出 HTML **不能含空行或 4 空格以上缩进行**，否则 Markdown 会把 HTML 块拆断。实测本组在 `prose.html` 中调用 `{{ <collection file="projects.toml" section /> }}` 和 `<figure>`，生成的 `<div class="collection">...</div><figure>...` 连续紧凑 HTML 没有被 Markdown 包成意外 `<p>` 打断（输出片段完整保留了内部 `<strong>` 和 `<figcaption>`）。这条实战经验非常值得 `zola-sep` 在所有正文用组件头部保留/对齐（`zola-sep` `content.html` 已是单行紧凑风格，做法一致）。
- 组件默认参数与 `body`：`_components/prose.html` 定义 `back_link`、`quote(cite="")`、`detail(title="", default_open: bool=false)`、`figure(src, alt="", ...)`、`mermaid()`、`youtube(id, autoplay: bool=false)`，块组件用隐式 `body` 并接 `| markdown | trim | safe`（第 22、37 行）——`body` 先 Markdown 化再输出，允许组件体内写 Markdown，很顺手。

#### E. 搜索

- **无搜索功能**。`build_search_index = false`（`zola.toml:9`），`zola.toml.example:9` 注释原文：`# Keep this false, search is temporarily unsupported`。模板与 JS 中没有搜索框、对话框、elasticlunr/Fuse 加载代码（全仓 `search` 仅出现在 `sessionStorage` 等无关词或配置注释中）。
- 因此**没有原生索引开销、没有 CJK 搜索表现问题、没有搜索 XSS 面，也没有搜索对话框键盘实现**。唯一用到 `<dialog>` 的地方是 RSS 链接复制弹窗（见 H 可访问性部分），可作为原生 `<dialog>` 用法的正面小例子。

#### F. i18n

- **基本不走 Zola 多语言体系**：不用 `trans()`、不读 `i18n/` 目录、不用 `page.translations` 做语言切换、不输出 `hreflang` 链接、不用 `text_direction()`。
- 它自创了一套 `extra.lang` front matter 覆盖：在首页/文章/节的 `_index.md` 或页面 `[extra]` 里写 `lang = "en"`（`USAGE.md:28-31,58,200`），模板里依次查 `page.extra.lang` → `section.extra.lang` → `page.lang`（或 `section.lang`）作为 `<html lang="...">`（`post.html:4-7`、`home.html:4`、`prose.html:5`），同时把这个值传给 `seo` 组件作为 `og:locale`（`post.html:20,31`）。
  - **风险**：`extra.lang` 可以写成任意语言标签而与 Zola 实际 `page.lang`（决定 URL 语言前缀、taxonomy 归属、阅读速度计算）不一致，例如默认 `en` 站点文章 front matter 写 `lang="zh"` 后，HTML `<html lang="zh">` 而 URL 仍是英文无前缀路径、界面按钮仍英文。它更适合标记“单篇文章正文语言”而不是多站点语言本地化，命名与 Zola 原生 `lang` 容易混淆。
- 界面文案本地化程度低：
  - 少数文案可配置：`back_link_text`（`zola.toml:51`，`back_link` 组件里输出，`_components/prose.html:11`）、`footer_copyright`（`zola.toml:56`）、`not_found_error_text` / `not_found_recover_text`（`zola.toml:59-60`）、`outdated_alert_text_before` / `after`（`zola.toml:70-71`）。
  - 大量硬编码英文散落在模板与 JS：`post.html:109` `"Updated on "`、`seo` / `tags` 页标题、`main.js:130` `btn.ariaLabel = 'copy'`、`main.js:176` `ariaLabel = 'backlink'`、`main.js:19` 提示与 `_footer.html:22` `"RSS"` 等。改语言需要改配置 + 覆盖多个模板。
  - **callout 标题用 CSS `content` 生成**：`sass/main.scss:194,206,218,230,242` 用 `content: var(--callout-note-title, "Note")` 等伪元素生成提示块标题，文档指导非英语用户去 `_custom_css.html` 改 CSS 变量（`USAGE.md:315-323`）。CSS 伪元素文本不是所有屏幕阅读器都稳定朗读（且复制正文时可能不带入/混入文本），不如 HTML 实际文本或 `aria-label`。`zola-sep` 也用静态 CSS `:lang()` 方案（`templates/partials/head.html:58-59` 注释），有同样取舍，可留意后续可访问性测试。

#### G. 资源处理与性能

- **Sass 与 CSS 自定义属性**：`sass/main.scss` 由 Zola 编译，样式变量集中在可覆盖模板 `_custom_css.html`（`<style>` 块内定义浅色 `body` 与深色 `body.dark` 下的 `--primary-color`、`--bg-color`、`--callout-*` 等约 30 个 CSS 变量，`_custom_css.html:1-59`）。用户改色只改这一个 partial 而无需重新跑 Sass，机制灵活；代价是每页输出一个 59 行内联 `<style>`（对 `style-src 'self'` 不利）。
- **默认系统字体零下载**：`_custom_css.html:41-42` 默认 `--main-font: ui-sans-serif, system-ui, sans-serif...` 和系统等宽栈，首屏不下载任何字体文件；`templates/_custom_font.html` 是空文件钩子供使用者加自托管 `@font-face`（`USAGE.md:176-181` 详细教使用者用 google-webfonts-helper 自托管 woff2）。`font-display` 与是否 preload 交由使用者自定义（模板默认无 preload）。**“默认零字体下载 + 空字体钩子模板”是四款中最克制的字体策略**（`zola-sep` 自托管 Source Sans 并 preload 三个字重是另一种有意选择）。
- **SRI / cachebust**：本地 CSS/JS 一律裸 `get_url(path=...)` 或写死路径（`_base.html:17,36`、`post.html:156`），**无 `cachebust` 也无本地 SRI**；只有外部 KaTeX CDN 有 SRI。
- **深色图片亮度衰减**：`sass/main.scss:487-493` 用 `body.dark .prose img { filter: brightness(var(--dark-mode-img-brightness)); }` 和 `.mermaid` 亮度变量（默认 0.75，`_custom_css.html:50-51`），能在没有单独暗色配图时避免白底截图刺眼——一行 CSS 思路简单有效（副作用是所有位图包括彩色照片都会变暗，建议只对无暗色替代图启用；`zola-sep` 已支持 `dark`/`light` 双图 `content.html:43-46`，可作为补充选项而非替换双图）。
- **图片缩放库**：自带本地 `lightense.min.js`（v1.0.17，头部带 `MIT` 版权注释），体积 7,908 B raw / 2,583 B gzip，在 `window.load` 后初始化（`main.js:186-188`），跳过 `.no-lightense` 类和复制排除类。缺点：`home.html:122` 首页不管有没有图片都加载 Lightense；文章页即使关闭 `lightbox` 类功能（Serene 没有 lightbox 开关配置，`main.js:266` 只要页面有 `.prose` 就加载）也无条件加载 Lightense。对比 `zola-sep` 的 `lightbox` 三级开关（`scripts.html:19-20`）更可控。

#### H. 安全、SEO、可访问性与开源治理

- **CSP 兼容度**：未提供 CSP 模板。每页有 `_custom_css.html` 的内联 `<style>`、`_base.html:24-32` 首帧深色模式内联脚本（仅 `color_scheme="auto"` 时），文章/数学页还有数学内联初始化脚本和 Mermaid 内联 module 脚本；`post.html:100` 有 `style="display: none;"`、`main.scss` 或组件里内联 style 属性（`_components/prose.html:20` `style="display: none;"`、`anchor-link.html` 有 style 属性）。开启严格 `script-src 'self'` 和 `style-src 'self'` 后首帧防闪烁脚本、代码复制配置、数学渲染都会被拦截。
- **搜索与 DOM XSS**：无搜索所以无搜索 XSS。`enableReaction`（`main.js:196-211`）用 `textContent` 与 `createElement` 渲染远端 reaction 计数，安全；但第 226 行把成功状态写到了未声明的全局变量 `error = false`（非严格模式隐式全局，漏写 `state.error = false`），小代码质量问题。
- **JSON-LD / 学术引用**：无 JSON-LD，无 BibTeX/citation 支持（collection 可以手工展示 publications，`USAGE:387` 说可用于 publications 列表，但只是通用卡片容器，不是学术元数据或引用格式器）。
- **SEO**：`_components/seo.html:1-39` 把 SEO 集中在一个参数化组件里（`title, desc, config, url="", page_type="website", image="", colocated_path="", published="", updated="", tags=[], lang=""`）：
  - 亮点：`og:image` 解析区分完整 http(s)、`//`、以 `/` 开头的静态路径、相对 colocated 文件名（拼 `colocated_path ~ image`，第 3-19 行），`og:locale`（27 行），文章 `article:published_time`/`modified_time`/`article:tag`（29-34 行），Twitter `summary` / `summary_large_image` 自适应 `og_image`（35-38 行），canonical（21 行）。
  - 注意 `url`、`og_image`、`canonical href` 用了 `| safe`（第 21、26、28、38 行），`image` 若来自页面 front matter（站主可控）风险可控；`og_image` 相对路径经 `get_url` 转绝对 URL 没问题。
  - 缺口：没有 `og:image:alt`、没有 `og:locale:alternate`、没有 `hreflang`；`og:locale` 值可能是短码 `en` 而非 `en_US`。
## 逐主题详审（组3）：2.3 Blow

路径：`themes-src/blow/`，commit `22a3465...`。

#### A. 许可证与 Zola 版本兼容性

- MIT（`theme.toml:3`、`LICENSE:1-21`，版权 2021 Thomas Chartron）。复制片段进 BSD-2-Clause `zola-sep` 兼容，保留 MIT 声明即可。
- **`min_version = "0.9.0"`（`theme.toml:6`）严重过时失真**。模板本身大多还是简单 Tera 表达式，没有 `import`/`macro`，但仓库配置与资源假设停留在 Zola 0.15–0.18 时代：
  - `config.toml:67` `[markdown] highlight_code = true`、`:70` `extra_syntaxes = []`、`:74` `highlight_theme = "base16-ocean-dark"` 均为 Zola 0.23 已移除/重构的配置字段（0.23 用 `[markdown.highlighting]` 与 Giallo）。Zola 0.23.6 反序列化直接报 unknown field。
  - `README.md:98-107` 还教用户写顶层 `highlight_theme = "css"` 和 `highlight_themes_css = [{theme="ayu-dark", filename="syntax-dark.css"}]`，这套配置在当前版本完全不可用。
  - `templates/page.html:140-174` 使用早已不存在的分页字段 `page.earlier`、`page.later`、`page.lighter`、`page.heavier`（Zola 当前序列化字段只有 `lower` 和 `higher`，见 `components/content/src/ser.rs:71-72`），代码块分页前后文章链接永远不输出。
  - 模板未使用短代码目录，但 `page.extra.author.name` 在 Tera 2 严格成员访问下崩溃（见 B）。

#### B. 实际构建测试

1. **裸仓库**（副本根自带 `content/` 演示内容 + 自带 `config.toml`）：**退出码 1，耗时 0.377 s，0 页 0 文件**。首因是配置反序列化失败：
   `TOML parse error at line 70, column 1 ... unknown field 'extra_syntaxes', expected one of 'highlighting', 'render_emoji', ...`（`config.toml:70`）。
   该仓库虽然自带预编译 `static/css/main.css` 和压缩 JS（**以主题为模板运行时不需要先跑 npm**，只要配置合法就能直接 `zola build`），但自带的演示 `config.toml` 在 Zola 0.23.6 下根本进不了渲染阶段。
2. **真实挂载 harness A（干净现代站点配置 + `theme="blow"` + 复制演示 `content/`）**：
   - 站点配置改为现代 `[markdown.highlighting] style="class" theme="github-light"`、`[extra] enable_adsense=false` 等，不加旧字段。
   - **退出码 1，耗时 0.685 s**。Zola 已创建 8 个内容页、3 个节并开始分页渲染，但分页器渲染到第 2 页时报错退出：
     `Failed to render pager 2 ... Reason: error: Field 'author' is not defined --> blow/templates/tags/single.html:54:32`（`{% if page.extra.author.name %}`）。
   - 根因：Tera 2 对缺失 map 键继续访问下一级字段会报错，`page.extra.author` 未定义时 `.name` 抛 `Field author is not defined`（`templates/page.html:49`、`templates/tags/single.html:54` 均有此写法；`categories/single.html` 检查同类访问）。演示文章大多没有写 `[extra.author]`，于是任何未指定作者的页面/标签分页都会炸。原本写在页尾的默认作者回退 `else config.extra.default_author`（`page.html:54-56`）在到达 `if` 判断时就崩了，根本走不到 `else`。
3. **诊断补丁副本（仅在临时副本把上述 3 个文件里的 `page.extra.author.` 改为 `page.extra.author?.`，不改其它主题源码逻辑）**：
   - **退出码 0，耗时 1.158 s**（另一轮 0.741 s），生成 35 个 HTML 页面（8 个内容页、博客与分类标签分页、法语首页等）。
   - 总输出约 1.13 MB（含演示图片资产）；发布的 JS 共 6 个、38,025 B raw / 9,060 B gzip（`elasticlunr.min.js` 18,062 B、`search_index.en.js` 14,333 B，加主题 `main.js` 2,501 B、`search.js` 2,078 B、`page.js` 821 B、`lang.js` 230 B）；发布的 CSS 共 2 个、21,414 B raw / 4,832 B gzip，即 `css/main.css` **20,574 B raw / 4,485 B gzip**（四款中最小的页面样式表）和 `giallo.css` 840 B（因本次 harness 只配了单 `theme` 而未配 `light_theme`/`dark_theme`，Zola 生成的是 `giallo.css`）。

#### C. 配置与默认值模式

- `theme.toml` 有完整 `[extra]` 默认值（`theme.toml:26-102`），Zola 挂载时会递归合并到站点 `[extra]`（B 的 harness 只写了部分键，模板里 `navbar.items`、`lang.items`、`favicon.*` 等都成功从 `theme.toml` 拿到）。嵌套表设计按功能分为 `lang`、`navbar`、`sidebar`、`index`、`default_author`、`social`、`favicon`（`theme.toml:33-102`），结构直观。
- **缺点在默认值内容**：开启型默认值侵略性强（`enable_search=true`、`enable_sidebar=true`、`enable_adsense=true`、`enable_multilingue=true`，`theme.toml:27-30`），头像与首页图指向外部占位服务 `https://via.placeholder.com/200`（第 75、80 行，外网依赖且该域名历史上多次不可用），社交链接全是假账号 URL。
- 配置键拼写与命名：`enable_multilingue` 用了法语拼写混入英语键（`theme.toml:30`），其他键又是 `navbar`、`sidebar` 英语。
- 模板访问 `config.extra.*` 基本不加 `default` 回退，例如 `page.html:49` `page.extra.author.name` 假设嵌套表存在（B 已证会炸），`layout.html:8` 检查 `config.extra.favicon.webmanifest` 而 `theme.toml` 里定义的键叫 `manifest`（`theme.toml:102`），导致 web manifest 链接条件永远不成立；`layout.html:9` 还有双引号笔误 `href="{{ ... }}""`；第 26-28 行把 `apple-touch-icon` 重复输出了两遍；`rel="android-chrome"` 不是合法 link rel 值。
- 不使用 `default` 布尔陷阱（大多直接 `if config.extra.x`），但 `page.html:107` `if page.extra.toc` 和 `page.html:49` 嵌套字段访问在 Tera 2 严格性下容易因缺键路径出错。
- `load_data`：**完全未使用**。所有配置数据都在 `theme.toml` 或站点 `zola.toml` 的 `[extra]` 里（没有数据文件放错位置的问题）。

#### D. 模板架构与可访问组件

- 模板结构是传统 Tera 1 风格：单一 `layout.html`（325 行）内含全部 navbar、搜索框、modal、sidebar、语言菜单、主题按钮、移动端菜单、页脚（含约 25 行注释掉的样板 HTML），子模板 `{% extends "layout.html" %}` 覆盖 `title`、`content`、`pagination`、`extra_js` block。没有 Tera 组件、没有 include 片段拆分（分类页与标签页代码大量重复，`section.html` 和 taxonomy `single.html` 的文章卡片几乎同一份复制三遍）。对想局部定制导航或搜索框的使用者，只能整文件覆盖 325 行的 `layout.html`（或像 README 教的那样只覆盖 footer block，`README:112-123`）。
- 图标全部手写内联 SVG 重复散落（`index.html` 长达 11 KB 几乎全是社交 SVG path，单行超 2000 字符难读难 diff；`404.html` 内嵌一整幅 unDraw SVG，单行约 27 KB），没有 sprite 或宏组件封装；外链 `<a target="_blank">` 大多未加 `rel="noopener"`（`index.html` 社交链接均只有 `target="_blank"`，现代浏览器隐含 noopener 但仍建议显式）。
- **代码块与数学/图表**：
  - 无数学（KaTeX/MathJax 全无）、无 Mermaid、无代码复制按钮、无脚注增强。
  - 代码高亮指望 `/syntax-dark.css`、`/syntax-light.css`（`layout.html:31` 一个空占位 `<link id="syntax_highlight" href="#" rel="stylesheet">`，`src/js/main.js:19-23,42,48` 切换 href 到 `/syntax-*.css`）。实测 Zola 0.23.6 class 模式生成的是 **`giallo-light.css` / `giallo-dark.css`**，`syntax-light.css` 在输出目录中**不存在**，所以代码块高亮样式链接 404。
  - TOC 在 `page.html:107-131` 根据 `page.extra.toc` 开启，但 HTML 结构有嵌套错误（第 117 行 `<li>` 未闭合就在第 118 行又开 `<li>`，第 125 行闭合错位），且 `page.html:114` 用 `h1.permalink` 生成锚点链接；TOC scrollspy 在 `src/js/page.js:3-38` 里若 `page.toc` 为空导致 `page_titles_elements` 为空，`page_titles_elements[0]` 为 undefined 传入 `findCorrespondingTocTitle` 后在 `.id` 处抛错（`page.js:15,34-37`）。
- 无学术引用/BibTeX 支持。

#### E. 搜索（含 XSS 行号实证）

- **方案**：Zola 原生 elasticlunr JS 索引，但**加载与初始化都很重**：
  - `layout.html:310-314` 在所有页面（包括 404 和 fr 页）只要全局 `config.extra.enable_search` 为真就**同步输出**三个外部脚本：cdnjs `elasticlunr@0.9.6/elasticlunr.min.js`（**无 SRI `integrity`**，而且 Zola 本地已生成 `elasticlunr.min.js` 却不用，多一个第三方 CDN 依赖）、`/search_index.{{lang}}.js`、`/js/search.js`（注意脚本标签无 `type="module"`，URL 均为写死根路径）。索引和引擎在每次页面加载时就下载，**没有按需懒加载**（对比 Linkita 首次点击搜索才加载索引）。在 `build_search_index=false` 的语言页（如本次 harness 的法语页）上，`/search_index.fr.js` 返回 404 导致 `window.searchIndex` 不存在，而 `src/js/search.js:43` 在 `DOMContentLoaded` 里无条件执行 `elasticlunr.Index.load(window.searchIndex)`（其内部立即访问索引对象的 `version` 字段），会抛出 TypeError 并中断该监听器后续逻辑——这是比 404 本身更直接的运行时故障。
- **XSS（确定漏洞）**：`src/js/search.js:93-109`（预编译 `static/js/search.js` 同样逻辑）：
  - 第 95-100 行用模板字符串直接拼接 `${search_result.doc.path}`、`${search_result.doc.title}`、`${search_result.doc.description}`，**没有任何 HTML 转义**；
  - 第 101 行交给 `htmlToElement`，第 108 行执行 `template.innerHTML = html`（第 105-109 行）。
  - 本组在测试页 front matter 写了 `title = "<img src=x onerror=alert(1)>"`、`description = "<b>bold desc</b>"`，构建后检查 `search_index.en.js` 确认 `onerror=alert(1)` 原文进入索引 JSON。当用户搜索命中该页时，`template.innerHTML` 会创建真实 `<img onerror=...>` 节点并执行 `onerror` 回调（即使该节点尚未插入文档，`onerror` 在网络错误时也会触发），构成**存储型/索引驱动 DOM XSS**（在开放投稿或多作者 Wiki 场景尤其危险）。`description` 默认若来自 Markdown summary HTML 更会携带标签（虽然 Zola description 为 front matter 文本）。
  - 正确做法必须用 `document.createElement('a')`、设置 `link.textContent = title` 和 `link.href = safeUrl`（`zola-sep/static/js/search.js:211-248` 正是这样做的）。

#### F. i18n

- 不用 `trans()`，不加载任何词典文件，不用 `page.translations`，不用 `hreflang`，不输出 `xml:lang` 或 `dir`，也没有 `text_direction()`。
- 所谓 `enable_multilingue`（`theme.toml:30`）只做了两件事：
  1. 按 `lang == item.lang` 过滤 navbar、sidebar 和语言下拉列表中手动配置的链接数组（`layout.html:77-83,157-163,177-183`；链接数组按语言重复写在 `theme.toml:35-70`）。每个链接名仍是各语言配置里写死的字符串，模板其它文案（“Home”、“Categories”、“Table of contents”、“Published on”、“words”、“Search”等，`page.html:26,43,110` 等）全部硬编码英文。
  2. 语言切换按钮弹出一个 div 面板（`src/js/lang.js:5-7` 只切换 `.hidden`），里面的链接来自 `config.extra.lang.items` 的 `link.base_url`（`theme.toml:35-42` 写死 `/` 和 `/fr`）。**切换语言永远跳回对应语言首页 `/` 或 `/fr`，丢失当前文章路径**；如果文章在法语版 slug 不同就更无法映射。链接 URL 是硬编码根路径，也丢子路径 `base_url` 前缀。
- Zola 原生多语言配置在 `config.toml:139-149` 启用了 `[languages.fr]`，但语言感知 URL 生成（`get_url(..., lang=...)`）在菜单和文章 taxonomy 链接里都没用（`page.html:69,84` `get_taxonomy_url` 没传 `lang`，依赖上下文 `lang` 尚可；导航链接完全手写 `/fr/...`）。
- 日期格式化硬编码 `format='%B %d, %Y'`（`page.html:43`），月份永远英文全名；无 `date(locale=...)`。

#### G. 资源处理与性能

- **CSS**：Tailwind 3 + PostCSS 预编译，原生 CSS 自定义属性用得极少，颜色直接写死 Tailwind 类（如 `dark:bg-gray-800`）；体积小（20.6 KB raw / 4.5 KB gzip）是最大优点，但没有 `cachebust`（`<link href="/css/main.css">` 写死根路径，`layout.html:30`）。
- **SRI**：无本地 SRI；外部 CDN elasticlunr 也无 SRI（`layout.html:311`）。`adsense_link` 用 `| safe` 输出到 `<script src="...">`（`layout.html:319`），用户配置 URL 直接进脚本地址。
- **字体**：纯系统字体，无自托管字体下载、无 preload。
- **图片**：原始 `<img>` 直接输出 `config.extra.index.image` 和头像（`index.html:8`、`page.html:52,56`），头像 alt 有默认回退配置（`theme.toml:76,81` 提供 `image_alt` / `avatar_alt`，意识尚可）；无 `loading="lazy"`、无响应式 `srcset`、无 `resize_image`。
- **JS 加载**：`main.js` 用 `defer` 放在 body 末尾（`layout.html:309`）其实 defer 在 body 末尾无意义，无妨；`elasticlunr.min.js` 和 `search_index.<lang>.js` **未加 defer/async 同步加载**（第 311-312 行），`search.js` 反而加了 defer（第 313 行），依赖顺序目前能靠同步脚本先于 defer 执行保证，但同步 CDN 脚本会阻塞 DOMContentLoaded 与首屏完成。暗色主题初始化放在 body 末尾的 `main.js`（`src/js/main.js:15-24`），CSS 类暗色切换在页面加载后才执行，会有明显首屏白闪（README 自己在注释里都承认“best to add inline in head to avoid FOUC”第 15 行却没做）。

#### H. 安全、SEO、可访问性与开源治理

- **CSP**：模板本身没有内联 `<script>`（内联脚本数 0、内联 style 标签 0，实测 0 个内联事件属性），这是四款中 CSP 结构最好的一点；但动态脚本加载涉及外部 CDN `cdnjs.cloudflare.com` 和 Google AdSense 域名（外加广告 iframe/connect 域名），严格 `script-src 'self'` 同样无法直接通过；`src/js/main.js:55-61,73-75` 还写 `element.style.setProperty("overflow", ...)` 内联样式（需 `style-src-attr`）。主题无自带 CSP 模板。
- **XSS 与 URL 安全**：除 E 的搜索 innerHTML XSS 外，`layout.html:319` `config.extra.adsense_link | safe` 是配置级 `safe`；普通链接 `href="{{ link.url }}"` 自动转义 HTML 引号但没有协议白名单。
- **SEO**：
  - `<head>` 里除 charset、viewport 和 title 外，**没有 `<meta name="description">`、没有 canonical、没有任何 Open Graph 标签、没有任何 Twitter 标签、没有 `article:published_time`**（`layout.html:3-38` 全文确认；实测首页 `<meta>` 加 canonical 总数极少）。对自称现代博客主题而言 SEO 标签几乎空白（对比 Linkita/Serene 差距明显）。
  - 有自定义 `templates/robots.txt`（3 行，输出 `Sitemap: {{ get_url(path="sitemap.xml") }}`）和 sitemap 用 Zola 内置；无自定义 sitemap.xml。`generate_feeds` 在 `config.toml:29` 为 false，`feed_filenames=["atom.xml"]` 用内置模板但 `<head>` 无 feed link。
- **可访问性**：搜索 modal 自绘 div 无键盘可达关闭按钮、无焦点管理（见 E）；移动菜单按钮有 `aria-controls` 和初始 `aria-expanded="false"`（`layout.html:48`）但 JS `toggleMobileMenu`（`src/js/main.js:65-78`）从不更新 `aria-expanded`；侧栏按钮（`layout.html:87`）没有 `aria-label`；`<html lang="{{lang}}">` 有输出但无 `dir`；icon 链接大多无 `aria-label`（`index.html` 社交 `<a>` 只有 SVG，无文本也无 sr-only 名称，屏幕阅读器读不出链接含义，只有少量按钮有 `<span class="sr-only">`）。
- **CI、README 与发布部署治理**：
  - 无 `.github`、无 CI、无测试、无 lint/typos 配置。提交一个遗留的 `screenshot.png`（实测 **3360×1846**，明显超过官方约 2000×1000 指南）。
## 逐主题详审（组3）：2.4 Terminus

路径：`themes-src/terminus/`，commit `8357a60...`（2026-12-25）。

#### A. 许可证与 Zola 版本兼容性

- `theme.toml:4` 标 MIT，`LICENSE` 是 MIT 许可文本（弯引号排版略有差异），版权 `2025 Eyal Kalderon`；主题注明移植自 Hugo Terminal（`theme.toml:13-16` `[original]` 标 panr）。
  - **嵌套版权提醒**：`templates/shortcodes/references.html:3-5` 注释明确写 Adapted from **tabi** 主题的 `references.html`，`Copyright (c) 2025 Óscar Fernández`。若把这段复制进 `zola-sep`，必须保留 **Óscar Fernández** 的版权行，不能只写 Terminus 作者的版权。
  - 第三方资产许可混杂（见 G/H）：Fira Code 字体 SIL OFL 1.1（`static/fonts/LICENSE` 完整文本），社交图标大多来自 Font Awesome Free **CC BY 4.0**（`static/images/social_icons/LICENSE` 明确说明），与 MIT 主题许可不同；CC BY 4.0 图标若复制到 BSD-2-Clause 项目需要单独 CC BY 4.0 署名与许可标注（`REUSE.toml` / `NOTICE`），不能一概按 MIT 处理。
- `min_version = "0.22.0"`（`theme.toml:6`）在 Zola 0.23.6 下**完全不兼容**，且不是小问题：
  - 模板大量使用 `{% import %}` / `{% macro %}`（`templates/base.html:1-3`、`macros/config.html:1`、`macros/post.html:1` 等），Zola 0.23.6 的 Tera 2.4.0 解析器直接报 `Unknown tag`（`import`）。
  - 主题 `templates/` 下仍有 `templates/shortcodes/` 5 个短代码模板（`alert.html`、`mastodon.html`、`references.html`、`responsive_image.html`、`wide_container.html`），`content/blog/` 演示内容还在用 `{{ alert(...) }}`、`{% alert %}...{% end %}`、`{{/* ... */}}`（`content/blog/shortcodes/index.md:17-197`）。Zola 0.23 已删除短代码（§1.3），`templates/shortcodes/` 目录文件虽然会被 Tera 当普通模板加载，但正文里的短代码语法不再被解析。
  - 为什么最新 commit（2026-12-25）还没迁 Tera 2？看 CI 就明白：`.github/workflows/zola.yml:23,38` 部署与构建仍固定使用 `shalzz/zola-deploy-action@v0.22.1`（旧 Zola 0.22 系 action），CI 从不测试 Zola 0.23，所以作者以 2026 年 12 月的频率继续合入新社交图标，主分支在 Zola 0.23 兼容性上静默腐烂。这是**CI 版本钉死导致 `min_version` 与实际兼容性脱节**的典型反面教材。

#### B. 实际构建测试

1. **裸仓库**（副本根 `config.toml` + 演示 `content/`）：**退出码 1，耗时 0.865 s，0 页**。首因 `templates/base.html:1:5` `Unknown tag` 指向 `{%- import ... %}`。`compile_sass=true` 和 Sass 编译本身没有报错，死在建模解析早期。
2. **真实挂载 harness A（未修改主题源码，`theme="terminus"`，干净现代站点配置但照抄演示 `extra_themes`）**：**退出码 1，耗时 0.431 s**，首因比模板更早——`config.toml` 报 I/O 错误 `系统找不到指定的路径 (os error 3)`：
   - 原因：演示 `config.toml:61` 写了 `extra_themes = ["syntaxes/monokai-classic.json"]`，该相对路径是相对**站点根目录**解析的，而 `syntaxes/monokai-classic.json` 在**主题目录内**（`themes/terminus/syntaxes/...`），站点根没有这个文件。用户按安装说明启用主题并参考仓库配置写 `extra_themes` 时直接构建失败（README 也没教用户要把 `syntaxes/` 复制到站点根）。
3. **真实挂载 harness B（去掉 `extra_themes`、现代高亮配置的未修改主题）**：**退出码 1，耗时 0.239 s**，干净复现 `base.html:1` `Unknown tag import` 解析错误。
4. **诊断补丁副本（用于查清首因之后的真实运行状态）**：
   在临时副本 `terminus-patched-site/themes/terminus` 里，把 3 个宏文件移出 `templates/` 并改写为等价 Tera 2 组件（`post_excerpt`、`post_header`、`feed_link`、`prettify`），把 `responsive_image` 短代码逻辑包成显式传 `page`、`@config` 的组件 `responsive_image_demo`；另外做了以下为适配 Zola 0.23.6 所必需的补丁：
   - 删除全部 `{% import %}` 行；
   - 所有位置参数测试改为命名参数 `pat=`（`is ending_with(pat="png")` 等，含 `base.html:24`、`taxonomy_single.html:12`、`partials/menu.html:6`、`partials/footer.html:9`）；
   - `truncate(value=...)` 改为 `truncate(length=...)`（`page.html:42,50`）；
   - 替换 Tera 2 删除的过滤器：`concat` 改数组展开 `[...]`、`slice` 改切片、`linebreaksbr` 改 `newlines_to_br`、`trim_end_matches` 改 `trim_end`（涉及 `base.html:17`、CSP partial、`page.html`、`section.html`、`index.html`、`taxonomy_list.html`、`taxonomy_single.html`、`footer.html`）；

#### C. 配置与默认值模式

- `theme.toml` 的 `[extra]` 默认值声明很完整（`theme.toml:18-102`），注释清楚并附可选值说明（13 种配色方案列表、cover/样式覆盖说明），嵌套表分为 `[extra.content_security_policy]`（`enable`、`allowed_domains`）和 `[extra.responsive_images]`（`widths`、`fallback_width`）——**结构化嵌套选项表比平铺长前缀键更易读**，这点值得借鉴。
- **致命默认值解析方式：`macros/config.html`**：
  ```text
  第 1 行：{%- macro get(setting, default_global_value="") -%}
  第 11 行：{{- page.extra[setting] or section.extra[setting] or ancestor_setting_enabled or config.extra[setting] or default_global_value -}}
  - 设计意图是做“页面 → section/祖先 → 全局 → 默认值”回退，并用 `config_macros::get(...) == "true"` 把返回值转字符串再和 `"true"` 比较（`base.html:35,41`）。
  - **`or` 吞掉 `false`（§1.2 实测语义）**：当全局 `copy_button = true`（`theme.toml:44` 默认就是 `true`！）时，用户在页面 `[extra]` 写 `copy_button = false`，`page.extra["copy_button"]` 为 `false`，`false or ...` 直接跳到后面的 `config.extra["copy_button"]`（true），**页面级 `copy_button = false` 完全失效**。同理 `section.extra` 的 false 也覆盖不了 true。注释和 README 声称的页面级覆盖（`theme.toml:42-43` 明写 `page.extra.copy_button` 可覆盖）对“全局开、单页关”这一最常见场景是坏的。
  - 遍历祖先时循环里的 `set_global ancestor_setting_enabled`（第 6 行）在循环结束后的作用域内可见，但 `page.ancestors` 为空或未定义时变量本身 Undefined（Tera 1 松散处理），且 macro 返回的是字符串化结果，逼着调用方写 `== "true"` 字符串比较（与 `zola-sep` `sep-defaults.html` 的字符串捕获同源问题，但 `zola-sep` 用显式 `is defined` 而不是 `or`，`zola-sep/components/setting.html:20-26` 正确处理了 false，优于 Terminus）。
- 其它配置读取直接访问嵌套键无回退：`base.html:17` `section.extra.stylesheets | default(value=[])`、`page.extra.stylesheets | default(value=[])` 在 404 页（`section`、`page` 根变量不存在）于 Tera 2 直接抛错（Tera 1 容忍 undefined 链所以 0.22 没炸）；`base.html:94` `page.extra.social_media_image.path` 对没有 `social_media_image` 表的页面在 Tera 2 会报 `Field social_media_image is not defined`（Tera 1 返回 undefined 所以旧版能跑）。

#### D. 模板架构与可访问组件

- 继承体系：`base.html` + `index.html` / `section.html` / `page.html` / `archive.html`（extends `section.html`）/ `404.html` / taxonomy 模板，布局分 partials（header/footer/menu/logo/pagination/comments/content_security_policy）与 macros（config/feed/post/taxonomy）。分块思路清晰，但受 Tera 1 macro 体系限制，宏返回 HTML 时到处需要 `| indent | safe` 或双层嵌套 `{% filter indent -%}{%- filter indent -%}`（`base.html:164-168,174-178`、`page.html:24-27`）——**手动调 `indent` 过滤器处理输出排版大量出现，既拖慢模板渲染又容易导致 Markdown/空白噪音**；Tera 2 组件输出 HTML 不需要这种宏拼接缩进舞。
- 注释自证历史包袱：`base.html:78-79` 写着 `# FIXME: Refactor all of these to blocks/set-blocks when Tera V2 is available.`，说明作者明知元信息拼装受 Tera 1 宏限制，但还没做 Tera 2 迁移。
- 图标组织（**值得借鉴的亮点**）：使用**外部 SVG sprite `<use>`**：
  - `templates/partials/footer.html:8-15,24-26`：`<svg role="img" aria-label="..."><use href="{{ get_url(path='images/social_icons/...') }}#icon" aria-hidden="true" /></svg>`。
  - 本地 SVG 文件根元素带 `id="icon"`（实测 `atom.svg` 根为 `<svg id="icon" ...>`），所有图标共享同一个外部 SVG 缓存文件或按图标文件缓存，**HTML 里每个图标只有几行引用而不内嵌大段 path**，外层 `aria-label` 提供可访问名、`<use aria-hidden>` 防止重复朗读。
  - 优点：HTML 体积稳定、图标可缓存、外层 `currentColor` 样式比 Linkita CSS background data-URI 更容易继承。注意点：只放可信同源路径；若改用多符号合并的单张 sprite 文件管理 50 个图标，请求数可进一步降到 1。
- **代码块增强**（`static/js/copy-code-to-clipboard.js` 仅 29 行，本地 `defer` 加载，`base.html:35-37`）：
  - **针对 Giallo DOM 精确剥离行号复制**（第 1、8-14 行）：选 `pre.giallo code[data-lang]:not([data-lang='plain'])`，对每个 `.giallo-l` 行 clone 后移除 `.giallo-ln` 行号 span，再 `join("\n")`——**复制内容不含行号**，这正好补上 `zola-sep` `copy-code.js` 直接 `code.textContent` 可能带行号的短板（行号类 `.giallo-ln` 在 Zola 官方 `syntax-highlighting.md` CSS 与 Linkita `app.css:161` 均得到印证）。

#### E. 搜索

- **无搜索界面、无搜索 JS**。`README.md:36` 功能清单里 `Searchable archive page` 是未勾选的 `- [ ]`；模板和 `static/js/` 中没有任何搜索逻辑。
- 但演示配置 `config.toml:31-32` 却写了 `build_search_index = true`：**实测补丁构建生成了 `search_index.en.js`（2,580 B raw）和 Zola 内置 `elasticlunr.min.js`（18,062 B raw）放在公开根目录，却没有任何页面加载或使用它们**——白白消耗索引构建时间和静态发布空间。对 `zola-sep` 的启示是保持现状原则：不启用不被主题消费的索引（`zola-sep` 用 Pagefind，所以 `build_search_index = false` 是对的）。

#### F. i18n

- **README 声称 multi-language support（第 4 行），实际只做了“内容 URL 与 hreflang 的多语言骨架”**：
  - `<html lang="{{ lang }}">`（`base.html:6`）用 Zola 当前语言码，不用 `extra.lang` 覆盖。
  - 在 `page.html:17-21`、`index.html:3-7`、`section.html:15-19` 用 `block translations` 遍历 `page.translations` / `section.translations` 输出 `<link rel="alternate" hreflang="{{ translation.lang }}" href="{{ translation.permalink | safe }}">`——使用同页翻译映射 `permalink`，包含自引用链接（因 `page.translations` 含自身），按语言码正确关联；URL 经 `permalink` 和 `get_url(..., lang=lang)`（`macros/feed.html:10`）保留语言前缀。
  - **缺 `x-default`**、无 `hreflang` 自定义映射（如 `zh-Hans` 只能用原始 lang 码），404/分类单页未输出 hreflang（只有 page/index/section 模板 override 了 `block translations`，taxonomy 页无此 block）。
  - **没有任何可见的语言切换器 UI**（`partials/header.html`、`partials/menu.html`、footer 里都没有遍历 translations 做切换链接，只有 `<link>` 标签给爬虫看）。所以人类读者无法通过页面菜单切换语言，只能手改 URL 或靠搜索引擎。
  - `get_section` 在 `index.html:21` 和 `archive.html:13` 传了 `lang=lang`，`get_taxonomy_url` 在 `macros/post.html:53,62` 传了 `lang=page.lang`（好），但参数名用了已废弃的 `name=category` 而非 `term=`（Zola `components/templates/src/functions/taxonomy.rs:69-77` 仍兼容但会 `log::warn` deprecated）。
  - 菜单 URL `partials/menu.html:10` `get_url(path=item.url, trailing_slash=...)` **漏传 `lang=lang`**：非默认语言页面的内部菜单项链接没有显式语言参数（`get_url` 对普通非 `@/` 路径的 lang 处理依赖显式参数，见 `files.rs:124-137`），容易指回默认语言路径；`item.url is starting_with("http")` 判断外链硬编码 `http` 前缀。
- **界面文案几乎零本地化**：没有 `trans()`、没有词典 `load_data`，模板里硬编码英文（`page.html:36` `"Read More Posts"`、`macros/post.html:13` `"read more →"`、`page.html:41,49` aria-label `"Next article"`/`"Prev article"`、footer 默认版权 `theme.toml:51`、JS `"Copy"`/`"Copied!"` 和 `theme-switcher.js` 的 `"Theme ↓"`）。用户在法语页面看到的是 `<html lang="fr">` 配满屏英文导航按钮。可配置文案只有 `main_menu` 的 `name`（各语言数组得手写）、`header_title`、`copyright`（`theme.toml:46-51,71,85`），没法按页面语言自动选字符串。

#### G. 资源处理与性能

- **Sass 编译**：主题用 `sass/` 多 partial 组织（`sass/css/style.scss` 加 15 个 `_*.scss`），`compile_sass = true`（`config.toml:9`），Zola 内建编译（无需 Node）。编译后 `css/style.css` 为 57,282 B raw / 9,811 B gzip。配色主题通过 CSS 自定义属性 + `<body data-theme="...">` 属性切换（`base.html:162`、`_themes.scss` 13 套配色变量），并配可选的主题切换下拉 JS（`theme-switcher.js`）。
  - **高亮配置耦合缺陷**：`base.html:14-19` 只链接 `css/style.css` 和用户自定义 `stylesheets`，**完全不链接 Zola 生成的 `giallo-*.css`**；仓库演示配置因此只能设 `highlighting.style = "inline"`（`config.toml:56`，靠 HTML 内联 style 上色），若用户用 class 高亮（如 `zola-sep` 默认）就得自己在 `extra.stylesheets` 手动配置 giallo CSS，README 完全没提。另外 `base.html:18` 允许页面 `stylesheets` 任意数组合并加载，带来样式表数量不可控。
  - **字体路径硬编码与 CI `sed` 反模式（典型避坑）**：`sass/css/_fonts.scss:6,14` 把字体 URL 写死为根绝对路径 `url('/fonts/FiraCode-Regular.woff2')`、`url('/fonts/FiraCode-Bold.woff2')`。在子路径部署（如 GitHub Pages 项目站 `/terminus/`）下浏览器会去域名根 `/fonts/` 拉字体 404。作者在 `.github/workflows/zola.yml:35-36` 用 `sed -i "s,url('/,url('/terminus/,g" ./sass/css/_fonts.scss` 在 CI 里**改源码再编译**来糊住自己 demo 的 `/terminus/` 子路径——这意味着普通用户把 base_url 挂在任意其它子路径下都会字体 404，且本地 `zola build` 与 CI 产物不一致。正确做法是用相对 CSS 路径（如 `../fonts/...`，因为 `style.css` 输出在 `/css/` 下）或在 Tera 里生成样式链接，绝不在 Sass 里写根 `/` 路径再靠 CI sed。
  - 另有一处字重写错：`_fonts.scss:12` 给 `FiraCode-Bold.woff2` 标 `font-weight: 800`，而 Bold 字体文件本身是 700 字重，导致 700 粗体匹配不到、800 实际渲染成合成粗体。
- **`cachebust` 与 SRI**：CSS/JS 链接都传了 `cachebust=true`（`base.html:16,18,33,36,39,42-43`），且用 `defer` 加载所有外部 JS（第 33-43 行，**无阻塞脚本**）；但无 SRI `integrity` 属性（本地文件不带 `get_hash`）。

#### H. 安全、SEO、可访问性与开源治理

- **CSP（有亮点也有妥协）**：`templates/partials/content_security_policy.html` 通过 `<meta http-equiv="Content-Security-Policy">` 输出策略，`theme.toml:96-98` 默认 `enable = true`（实际生效策略会出现在产物 HTML 里，补丁构建已验证）。
  - **亮点**：根据 `config.mode == "serve"` 自动追加 `connect-src 'self' ws:` 和 `script-src-elem 'self' 'unsafe-inline'`（第 5-10 行）——只在本地热重载开发模式放宽脚本内联和 WebSocket，生产构建保持收紧（比 `zola-sep` 的“serve 时干脆不输出 CSP meta”更贴近生产，但两种思路都合理，`zola-sep` 避开 live reload 脚本注入更简单）；对 emoji favicon 条件追加 `img-src 'self' data:`（第 13-16 行）；对 `highlighting.style == "inline"` 只追加 **`style-src-attr 'unsafe-inline'`** 而不是放宽整个 `style-src`（第 19-22 行）——**区分 `style-src-attr`（style 属性）和 `style-src-elem`/`style-src`（`<style>` 块/样式表）是精细 CSP 设计**，值得学习。
  - **缺点**：允许用户通过 `config.extra.content_security_policy.allowed_domains` 自定义指令和域名列表，并合并去重后用 `| safe` 输出（第 27-37 行）——配置内容可信，但 `directive` 键名未做白名单限制；默认指令组**没有显式列出 `script-src` 和 `style-src`**，依赖 `default-src 'self'` 兜底（效果是合理的：同源外部脚本/样式可用，内联脚本/内联 `<style>` 被禁），也没有 `object-src 'none'` 和 `base-uri 'self'`（演示配置 `config.toml:91-98` 才手工在 `allowed_domains` 里补了 `base-uri`、`form-action`、`connect-src`、`script-src` 和 Cloudflare Insights 域名，说明 `theme.toml` 默认策略比演示站宽松）。`theme.toml` 默认 `allowed_domains = []` 而演示站开了 Cloudflare Insights 需要额外放开域名，普通使用者若只复制主题默认 CSP 再开统计脚本会被拦截。meta CSP 本身不支持 `frame-ancestors` 等指令（`zola-sep` 注释已正确指出这一点）。
- **XSS 与注入**：
  - `shortcodes/mastodon.html:13-14,24-25` 把远程 Mastodon API 返回的 HTML 内容 `response["content"]` 和 URL 直接 `| safe` 输出到页面——Mastodon API 服务端一般会 sanitize 内容，但主题构建器把外部不可控 HTML 原样嵌入页面，属于远程信任边界，且外部链接无 `rel="noopener"` 强制（第 25 行 `href` 直接拼接）。
## 逐主题详审（组4）：2. docsascode-theme 审计

目录：`themes-src/docsascode-theme/`，commit `a968766e9676b9c3eceebf890605a604bd5321bf`。仓库本身是“主题 + demo 内容 + Nginx Docker 镜像”混合根目录结构，不是纯 `themes/` 子目录包。

#### A. 许可证与 Zola 版本兼容性

- **许可证**：MIT，版权行 `Copyright (c) 2020 Roman`（`LICENSE:1-21`），`theme.toml:3` 标 `MIT`。MIT 代码与 BSD-2-Clause 项目兼容，但复制或实质性修改其代码时必须保留该版权和许可声明（源码头或随二进制/分发物附带的第三方声明文件），不能把原版权声明抹掉后只署 zola-sep。
- **第三方代码与内容许可边界**：
  - `static/search.js:16` 明写 `Taken from mdbook`，`makeTeaser`（`static/search.js:26-121`）来自 mdBook。mdBook 上游许可证是 **MPL-2.0**（文件级 copyleft），不是 MIT。不能把这段 JS 原样拷进标为 BSD-2-Clause 的文件里当作 BSD 代码分发；要借鉴只能自行重写独立的摘要算法，或严格隔离为保留 MPL-2.0 声明的独立文件并履行源码提供义务。`zola-sep` 不应为此引入新 copyleft 文件。
  - `static/initialize-theme.js:2` 注释写 `Copyright Koos Looijesteijn` 及博客 URL，但未给出该段代码的具体许可证；只靠仓库整体 MIT 声明不够稳妥，深色主题脚本应自己重写（`zola-sep` 已有自己的 `theme-init.js`/`theme.js`）。
  - demo 的 `content/documentation/` 大段复制自 Zola 官方文档内容，仓库 MIT 代码许可不应自动外推到这些文档文本；不要搬运 demo 文案。
- **`min_version`**：`theme.toml:5` 写 `0.10.0`，Dockerfile 实际固定下载 **Zola v0.15.2**（`Dockerfile:4-5`）。两处都远落后于 0.23.6，而且如前所述 `min_version` 在 0.23.6 构建期根本不检查。
- **配置代差**：
  - `config.toml:12-13` 使用已移除的顶层 `highlight_code`/`highlight_theme`，0.23.6 在 `[markdown]` 下用 `deny_unknown_fields` 直接拒绝；须改成 `[markdown.highlighting]` 下的 `theme` 或 `light_theme`/`dark_theme`。
  - 旧高亮主题 `kronuz`（`config.toml:13`）在 0.23.6 的 Giallo 注册表中不存在；修正字段后实测报 `Theme kronuz does not exist`。
  - `config.toml:7-8` 的 `{name="tags", rss=true}` 被 0.23.6 静默忽略，必须改为 `feed = true` 才有 term feed。
  - demo 文档中的 Tera 1 模板写法（如 `README.md:93-101`、`content/_index.md:100-106` 的 `{% if ... %}`/`{{ ... }}` 和 `content/documentation/templates/overview.md:121` 的旧 Tera 注释 `{{/* ... */}}`）在 0.23 内容模板化下会编译失败或语法过时。

#### B. 实际构建测试

1. **原样构建**：修正全局参数顺序后执行 `zola --root <copy> build --output-dir <copy>/out`，退出码 **1**，墙钟 **1.431s**，0 个产物文件（CSS/JS/HTML 均为 0）。精确错误：
   ```text
   ERROR TOML parse error at line 12, column 1
   12 | highlight_code = true
      | ^^^^^^^^^^^^^^
   unknown field `highlight_code`, expected one of `highlighting`, ...
   结论：**不能直接在 Zola 0.23.6 运行**。
2. **无需 npm 预构建**：`sass/main.scss` 由 Zola `compile_sass = true` 编译，JS 是普通静态文件且已提交，没有 `package.json`。原样失败与 npm 无关。`Dockerfile` 是唯一容器构建路径，固定下载 Zola 0.15.2。
3. **分阶段兼容探针（均非原样结果）**：
   - 只把高亮配置改为 `[markdown.highlighting] theme = "one-dark-pro"`：失败于 `templates/index.html:1:4` 的 `{% import %}` `Unknown tag`（0.300s）。
   - 把 `templates/macro.html` 改为 `templates/components.html` 中的 `{% component tree(section) %}`，调用改为 `{{ <tree section={section} /> }}` 后：
     - 若不设 `skip_content_templating`，在渲染 `content/documentation/templates/overview.md` 时因 fenced 代码块内旧注释 `{{/* ... */}}` 报 Tera 语法错误（`Found / but expected ...`）。
     - 若再加 `skip_content_templating = ["**/*.md"]`，构建 **exit 0**，墙钟 **0.449s**（Zola 自报 420ms），产物 69 个文件、61 个 HTML、总原始字节 1,171,186 B；`main.css` 为 **3,267 B**（gzip **1,111 B**）；本地 JS 共 **617,265 B**（gzip 合计约 60,314 B），其中 `search_index.en.js` 588,416 B、`elasticlunr.min.js` 18,062 B，主题自身三个 JS 仅 10,787 B。
     - 但这个可构建副本仍有功能性断链：根 `_index.md:3` 设了 `sort_by = "date"`，`content/search.md:1-3` 无 date/weight，Zola 警告忽略后**没有输出 `search/index.html`**，而页面头部仍输出 `<a href="/search">`，搜索链接稳定 404。

#### C. 配置与默认值模式、元数据

- **配置默认值**：`theme.toml` 没有 `[extra]`；主题模板实际上**完全不读取 `config.extra`**（配色、阈值、断点都写死在模板和 Sass 里），所有行为差异靠用户改根 `config.toml` 和 front matter。README 的“6 步建站”是 fork 整个仓库、删 demo 内容、改根 `config.toml`、接 Docker Hub 自动构建（`README.md:24-42`）。这对“fork 模板仓库”成立，但对 Zola 标准 `theme = "..."` 子主题安装方式不成立——主题根 `config.toml` 不会合并进用户配置。若改造成可复用主题，应把可配开关放进 `theme.toml [extra]`，并提供模板内回退。
- **`default` 与 `false`**：本主题几乎不用 `default` 过滤器，也不存在 Tera 的 `default` 吞 `false` 问题；主要问题是没有配置入口。全局统一原则见 §1.4 第 5 条。
- **`load_data` 与目录数据**：模板里没有任何 `load_data` 调用；仓库里 `load_data` 只出现在 demo 教 Zola 语法的正文（`content/documentation/templates/overview.md`）。它没有 SUMMARY 文件、JSON/TOML 目录清单或构建脚本。对 `zola-sep` 的启示：SUMMARY 解析不要塞给 Tera 模板，沿用现有 Rust builder 生成 `toc.*.json` 的路线；构建期私有清单不要裸放 `static/`。
- **front matter 与文档元信息**（`README.md:52-84`、`templates/page.html:17-35`）：
  - 支持 `title`、`description`、`sort_by = "date"`（README 示例）或 `weight`、`date`（或 weight）、`insert_anchor_links`、`draft`、`[taxonomies]` 的 `tags` 和 `authors`。
  - 作者用 **taxonomy `authors`** 而非 Zola 原生 `authors` 字段；页面显示时从 `page.taxonomies.authors` 循环生成 `get_taxonomy_url` 链接（`page.html:21-27`）。这能复用作者聚合页，但与博客/学术元数据的字符串数组语义不同，并且与 0.23 的 `page.authors` 并存时容易形成两套作者来源。
  - 日期格式化为 `%d.%m.%Y`，外面包的是自定义 `<date>` 标签（`page.html:18`；Sass 选择器也是 `date`，`sass/main.scss:190`）。这不是标准 `<time datetime="...">`，机器可读性差，也无法被 CSS `time` 语义或读屏通用规则识别。
  - `page.description` 在标题下用 `<em>{{ page.description | safe }}</em>` 输出（`page.html:12`），taxonomy 单页也写 `page.description | safe`（`templates/tags/single.html:17`）。description 语义上是纯文本摘要，加 `safe` 会让作者写入的 HTML/脚本直接进入页面，属不必要的注入面。

#### D. 文档/书籍导航与正文体验

- **左栏目录策略**（`templates/macro.html:1-12`）：
  - 宏 `tree()` 先遍历 `section.subsections | sort`，再遍历 `section.pages`，两层都只有**当前 section 的直接子项**，完全不递归。对深层目录，`chapter -> subchapter -> page` 里的 page 在左侧看不到。
  - `section.subsections | sort`（`macro.html:4`）把 Zola 已经按 `sort_by` 排好的子分区相对路径数组重新按字符串字典序排序，破坏 weight 顺序；`section.pages` 没加 `| sort` 则保留 Zola 排好的顺序，但在 date/weight 排序下会丢掉缺字段的页面。
  - **上下文断裂**：根 `index.html` 在 nav 里调用 `tree()`（`index.html:31`），只列根下直属项；`section.html:14` 覆盖 nav 后调用当前 section 的 `tree()`，进入某章后看不到兄弟章；`page.html:5-13` 覆盖 nav 后**根本不调用 `tree()`**，只剩面包屑、`h1` 和 `<em>` 描述。也就是说真正阅读文章时左侧没有文档树，这与文档主题定位严重不符。
  - 当前项没有 `is-active`/`aria-current`，没有父级展开逻辑（因为只渲染一层）。`get_section(path=subsection)` 在循环里逐个取 section（`macro.html:5`），N 个节点产生 N 次模板函数查找；图标是每项重复输出的 data URI PNG 且 `width="16px"` 非标准 HTML 宽度写法、无 `alt`（`macro.html:6,9`）。
  - 移动端 `#bger` 默认 `display:none`（`sass/main.scss:247-249`），开关是 `href="javascript:void(0);" onclick="burger()"` 的锚点（`macro.html:2`）和底部内联函数（`index.html:72-81`）。无 JS 时移动端目录完全打不开。
- **章节编号**：没有章节自动编号，也没有 CSS counter。全组 4 款主题都没有任何 `counter-reset`/`counter()` 规则。
- **上一页/下一页**：完全没有使用 `page.lower`/`page.higher`，也没有手写跨章导航；只有祖先面包屑（`page.html:6-10`，`section.html:7-11`）和 taxonomy 链接。
- **页内 TOC**：当遍历到的 h2/h3/h4 标题总数 `> 4` 时输出 `<ul id="toc">`（`page.html:38-62`，`index.html:38-62`）。阈值硬编码不可配；统计了 h4 数量却只渲染两层（h2 和其下 h3，`page.html:52-56`），深层结构丢失。TOC 是普通正文前的列表，不是侧栏 `<nav aria-label>`，也没有当前滚动位置高亮。

#### E. 搜索

- **方案与加载成本**：原生 Zola elasticlunr（Zola 构建时额外产出 `elasticlunr.min.js` 和 `search_index.en.js`），只在 `search.html` 页面用 3 个 `defer` 脚本加载（`templates/search.html:19-21`）。“只在搜索路由加载索引”这一点优于 deep-thought 和 MATbook 的全站加载。代价是全局 `<nav>` 无论 `build_search_index` 是否为真都硬编码 `<a href="/search">`（`index.html:21`），关掉搜索索引后点击会 404 或脚本 404；在 `base_url` 带子路径时也指错位置。
- **语言隔离与 CJK**：脚本硬编码 `search_index.en.js`（`search.html:20`），多语言站点非英语页面也用英语索引。输入监听用 `keyup` + 150ms debounce（`static/search.js:154,184`），中文输入法组词期间 `keyup` 会反复触发未上屏拼音检索，未处理 composition 事件。摘要算法按 `. ` 分句、按空格分词（`static/search.js:40-44`），对中文没有句号空格边界和空格分词，词干化 `elasticlunr.stemmer` 也不适用于 CJK。
- **XSS 与转义**：结果头部用 `innerText` 写查询词（`search.js:169,174`），这部分安全；但结果项用 `innerHTML` 拼接 `${item.ref}` 和 `${item.doc.title}` 以及 `makeTeaser` 返回值（`search.js:125-129`）。虽然 0.23 Zola 的 `body` 索引用空标签白名单 Ammonia 清洗（`components/search/src/lib.rs:12-25`），标题和 URL 并未在 JS 端做文本节点转义；含 HTML 的标题或可控 permalink 进入 `innerHTML` 存在注入风险，正确写法是 `createElement`/`textContent` 并单独生成 `<b>`/`mark` 节点。
- **键盘与可访问性**：无 `/` 或 Ctrl/Cmd+K 快捷键；`<input type="search">` 只有 `placeholder="Search.."`，无 `<label>` 或 `aria-label`（`search.html:12`）；结果列表无 `aria-live`；每条结果在控制台输出 `console.log(results[i])`（`search.js:181`），生产环境遗留调试噪音。

#### F. 数学

完全没有数学支持：无 MathJax/KaTeX、无脚本、无短代码或组件、无 `$` 定界符处理。`$...$` 在正文里按普通文本显示。不能从这里借鉴数学方案。

#### G. i18n

- 没有 `i18n/` 目录，没有任何 `trans` 调用，`<html lang="en">` 写死（`templates/index.html:4`）。
- 面包屑分隔、搜索提示、无结果文案 `Nothing like «...»`（`static/search.js:169`）、结果计数文案和按钮提示全部硬编码英文；链接大量硬编码 `/` 根路径（`index.html:21,27`），子路径部署直接失效。
- 没有语言切换器、没有 `hreflang`、日期用纯数字 `%d.%m.%Y` 也没有传 `lang`/`locale`。这是典型的“英文单语 demo 仓库”，`zola-sep` 不应照搬它的语言处理方式。

#### H. 资源与性能

- **Sass 架构**：仅 `sass/main.scss`（约 4 KB）和 `sass/_search.scss`，`compile_sass` 由 Zola 原生编译。CSS 自定义属性 `--bg-color`/`--first-text-color`/`--second-text-color` 配合 `@mixin color` 写 fallback（`main.scss:26-35`）兼容旧浏览器，思路简单。实测转换后 `main.css` 仅 3.27 KB（gzip 1.11 KB），体积非常轻。
- **暗色模式 FOUC 与逻辑缺陷**：`<head>` 里同步加载的 `initialize-theme.js` 只注册跨标签 storage 监听和 OS 媒体查询监听（`static/initialize-theme.js:4-7`），并不立即应用当前主题；真正首次 `enableTheme` 在页面底部才加载的 `update-theme-elements.js`（`index.html:70`、`static/update-theme-elements.js:2-8`）执行。因此深色偏好用户会先看到浅色 CSS 再变深色，存在明确 FOUC。此外 localStorage 偏好被写死为 **120 分钟有效期**（`update-theme-elements.js:22-38`），超时后按时间段（20 点后或 5 点前，`:41-46`）猜深色；系统主题变化监听还会调用 `enableTheme(..., save=true)` 覆盖用户保存的偏好（`initialize-theme.js:24-33`）。`mediaQueryList.addListener` 也是已弃用 API（`:24`）。
- **主题按钮状态 bug**：CSS 把 `.theme-button` 设为 `display:none`，仅 `.enabled` 显示（`main.scss:49-65`）。JS 给当前主题按钮设 `aria-pressed="true"` 但同时把它的 `enabled` 移除使其隐藏，给另一个主题按钮 `aria-pressed="false"` 并显示（`update-theme-elements.js:61-67`）。结果可见按钮永远是 `aria-pressed="false"`，读屏状态失真。
- **缓存、SRI、CDN 与字体**：没有使用任何 CDN，图标内联 data URI，字体用系统无衬线栈（`main.scss:39`），离线与隐私成本低；但没有 `cachebust`、没有 SRI（本地资源非必需但 zola-sep 已统一开启）。`html { scroll-behavior:smooth }`（`main.scss:16`）没有配 `prefers-reduced-motion` 降级，主题切换脚本强制 reflow 触发动画（`update-theme-elements.js:82-85`）也没有完整动画样式或 reduced-motion 处理。
- **无 JS 可用性**：桌面端正文可读、文章内链可用；移动端导航因 `#bger` 隐藏和 `javascript:` 链接受阻，主题切换按钮虽在 HTML 中可见但点了无反应（内联 onclick）。

#### I. 安全、SEO、可访问性、标准与治理

- **安全与 CSP**：5 处内联事件属性（主题按钮 `onclick`、移动端链接 `onclick`、taxonomy `<select onChange>`，如 `index.html:18-19`、`tags/list.html:18`）、1 段内联 `<script>`（`index.html:72-81`）和 `javascript:void(0)` 都过不了不含 `unsafe-inline` 的 `script-src`。`page.description | safe` 和搜索 `innerHTML` 构成内容注入面。`meta viewport` 写 `maximum-scale=1`（`index.html:8`）限制双指缩放。
- **SEO**：只有 `<title>` 和正文可见描述；`<head>` 没有 meta description、canonical、OG/Twitter、JSON-LD 或 RSS/Atom `<link>`。taxonomy `rss=true` 在 0.23.6 被忽略。搜索页没有输出是严重可发现性问题。
- **可访问性（WCAG）**：
  - 无 skip link；文章页 `<h1>{{ page.title }}</h1>` 被放在 `<nav>` 内（`page.html:8-12` 覆盖 `index.html:15-33` 的 nav block），不在 `<main>` 里，导航 landmark 里塞入整页主标题和描述，屏幕阅读器地标语义混乱。
  - 标题锚点 `.anchor` 默认 `visibility:hidden`，只在 `h1..h6:hover` 显示（`sass/main.scss:88-102`）；`visibility:hidden` 元素无法被 Tab 聚焦，CSS 又没写 `:focus-within`，键盘用户完全用不到这个锚点链接。
  - 次要文字 `#999` 配 `#fafafa`、暗色 `#666` 配 `#262626`（`main.scss:20-24`）对比度都约 2.7:1，远低于普通文本 4.5:1；`#mobile` 聚焦时 `outline:none`（`main.scss:234`）没有替代焦点样式；图标按钮用几何字符 `◦`/`●` 且没有 `aria-label`（`index.html:18-19`）；搜索输入无标签。
- **供应链与 Docker**：`Dockerfile:1,4,6` 使用浮动的 `ubuntu:latest`、`nginx:stable-alpine`，并用 `ADD https://...zola-v0.15.2...tar.gz` 下载二进制后直接 `tar` 到 `/usr/bin`，没有 SHA256/签名校验；最终镜像以 root 启动 Nginx master。
- **治理与 CI**：没有 `.github/` 或 CI 配置，没有 `i18n/`、测试脚本或版本升级说明。`.gitignore:1-2` 竟然忽略 `README.md` 和 `LICENSE`——fork 者修改说明或许可证文件会被 git 默认忽略，既不卫生也有合规风险。README 对 Docker 和目录 front matter 写得直观，但完全没教标准 `themes/` 安装，也没有任何 Zola 0.19–0.23 升级路径。部署文档只散落在 demo 内容里（复制来的 Zola 部署说明），仓库自身只有 Dockerfile。
