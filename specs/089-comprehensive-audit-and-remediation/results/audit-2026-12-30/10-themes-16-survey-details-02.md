## 逐主题详审（组1）：第 4 章 anemone 审计（commit `23fd554`）

#### A. 基本事实与时代兼容性

- **许可证：GPL-3.0（这是四款中与 BSD-2-Clause 边界差异最大的一款，必须特别注意）**：
  - `LICENSE` 文件 35,149 B，开头即 `GNU GENERAL PUBLIC LICENSE / Version 3, 29 June 2007` 全文；`theme.toml:3` 明确 `license = "GPL-3.0"`；`README.md:234` 写明 “Anemone is available under the GPL-3.0 licence”。
  - **借鉴边界明确结论**：
    - **概念/架构设计可以借鉴**（例如递归 TOC 组件的思想、语言切换器在缺译文时退回目标首页并加提示的行为规则、`text_direction` 与逻辑 CSS 属性搭配等设计思路本身不受版权保护）。
    - **模板、组件函数、CSS、JS 代码不可直接复制到 BSD-2-Clause 的 `zola-sep`**——把 GPLv3 代码片段并入后整合作品再按 BSD-2-Clause 对外分发违反 GPLv3 的 copyleft 与再许可条款（GPLv3 允许的组合方式要求整体按 GPLv3 授权，不能降级成宽松的 BSD-2-Clause）。若确需移植其实现，必须**读懂后按 BSD-2-Clause 独立重写（clean-room 风格改写），不复用其表达性代码文本**，或单独取得作者双许可授权。
    - **唯一例外是 vendored suCSS 部分**：`static/css/sucss.css:1-5` 文件头注明 `suCSS ... MIT License / Vendored from upstream 0bb1f8d with Anemone review fixes`，完整 MIT 许可在 `static/css/sucss-LICENSE.txt`（`Copyright (c) 2024 Speyll Lyes`）——但 suCSS 是通用 reset/框架，且 anemone 提到有 “Anemone review fixes”，混在 anemone 仓库里修改的那部分样式若无法清楚区分作者归属，不宜冒险抠取；`zola-sep` 已有自己的原生 CSS 体系，完全不需要拿 suCSS。
  - 无 `REUSE.toml` 或 `LICENSES/` 目录，但 vendored MIT 许可文件齐全并钉了上游 commit `0bb1f8d`（`sucss.css:2`）——把 vendored 上游 commit 写进文件头是很好的归属习惯。
- **`theme.toml`**（全文 15 行）：`min_version = "0.23.5"`（`:5`），`demo = "https://anemone.pages.dev"`（`:6`）。`[extra]` 只有 3 个键：`favicon = "favicon.ico"`、`twitter_card = true`、`display_author = true`（`:8-11`），且都是 snake_case 规范写法。但演示 `config.toml` 的 `[extra]` 还有 `author`、`list_pages = false`、`header_nav`、`footer_content_license` 等（`config.toml:105-125`）没进 `theme.toml`——和 tabi 一样存在 `theme.toml` 与 `config.toml` 默认值不同步问题（`list_pages` 只在 demo 配置出现，模板里靠 `config.extra.list_pages` 直接判真处理）。

#### B. 实际构建测试

- 原样副本执行 `zola --root .../anemone build --output-dir .../anemone/out`：
  - 退出码：**0**
  - 耗时：**1.3s**（Zola 自报 `Done in 1.3s`，四款中最快）
  - 日志：`-> Creating 9 pages (0 orphan) and 3 sections`
  - 产物：HTML 文件 **19** 个，`out/` 目录总大小仅 **241 KB**（注意 tabi 是 54 MB、duckquill 是 9.6 MB——anemone 没有 `static/` 大字体包、没有图片社交卡、没有内嵌重型库，演示图片全外链，所以产物极小）。
- **无需任何预构建步骤**：`compile_sass = false`（`config.toml:5`），没有 `sass/` 目录，`static/css/sucss.css` 和 `style.css` 都是现成纯 CSS 直接链接（`base.html:93-94`），JS 也只有 `static/js/script.js` 一个原生 ES5/ES6 IIFE 文件直接 `<script defer>`。完全满足“使用者 `zola build` 即可，无需 node/npm/sass”原则。
- **产物 CSS/JS 统计**：
  - CSS 共 **2 个文件**：raw 合计 **16,918 B**，gzip 合计 **4,857 B**（`css/sucss.css` raw 9,271 B / gz 2,864 B；`css/style.css` raw 7,647 B / gz 1,993 B——7.6 KB 原始手写布局 CSS 撑起整站，精简程度极高）。
  - 外链 JS 共 **1 个文件**：`js/script.js` raw **1,137 B** / gzip **489 B**（源码 40 行未压缩直接分发，gzip 后不到 0.5 KB）。
  - 另有 `<head>` 内约 430 字符的内联主题初始化 `<script>`（`base.html:78-90`，gzip 计入 HTML 内未单独计 JS 文件）——换来零暗色 FOUC，但付出 CSP 内联脚本代价（见 I 节）。
  - 未启用 `build_search_index`，无搜索索引和搜索脚本产物；无 KaTeX/MathJax 资源。

#### C. 配置与默认值模式

- **默认值位置**：`theme.toml [extra]` 3 个键 + 演示 `config.toml [extra]`（`list_pages = false` 等）+ 模板 `default(value=...)`。默认主题配色不用 config 开关，而用纯 CSS 媒体查询兜底（`[data-theme]` 属性）。
- **布尔 `default(value=true)`（实测安全，不吞 false）**：
  - `base.html:64` `config.extra.twitter_card | default(value=true)`——因为 `theme.toml:10` 已把 `twitter_card` 默认设为 `true` 合并进 `config.extra`，用户写 `false` 时 `default` 原样保留 `false`（第 0 章探针证实）。
  - `page.html:17` `page.extra.display_published | default(value=true)`（页面 front matter 级布尔，false 同样保留）；`page.html:23` `config.extra.display_author | default(value=true)` 同理。
  - 部分字段存在层级覆盖但缺 section 级：如 `page.extra.image` → `section.extra.image`（`base.html:31-35`），`page.extra.display_author` 没有覆盖 `config.extra.display_author`（`page.html:23` 只读 `config.extra.display_author`，想隐藏某一篇的作者名只能靠不写作者名而不是开关），配置作用域一致性比 tabi/zola-sep 弱。
- **选项命名空间**：`[extra]` 平铺少量展示开关（`favicon`、`twitter_card`、`display_author`、`list_pages`），导航结构配置 `header_nav` 和页脚许可 `footer_content_license` 也放 `[extra]`（`config.toml:116-125`）。`header_nav` 条目结构 `{ path = "@/_index.md", key = "nav_home", name = "Home" }` 与 `{ url = "https://...", name = "..." }` 设计得很干净（`config.toml:113-120`）：内部链接用 `path`（按语言解析、带默认语言回退）、外链用 `url`、`key` 查翻译表、`name` 作兜底文本——配置结构语义自解释，非常值得文档主题借鉴（zola-sep 的 `sep.nav_href` 已经实现了几乎一样的 `path`/`url` 解析和默认语言回退，`templates/components/util.html:57-73`，说明 zola-sep 在这点上已是同水准）。
- **多语言字符串机制（特殊路线：Zola `[translations]` 配置表 + 自研 `i18n.t` 组件绕过 `trans` 缺键即死的限制）**：

#### D. 模板架构与 Tera 用法

- **结构清晰轻量**：14 个模板文件全部加在一起不大。`base.html` 定义 `title`、`rss`（可被 `tags/single.html` 覆写扩展 taxonomy feed link，`tags/single.html:3-9` 用 `{{ super() }}` 保留全局 feed 再补当前标签 feed——**`super()` 块继承用得标准漂亮**，其它三款主题只有 tabi/adidoks 部分用到）、`content`、`extra_head` 四个块（`base.html:45,71,99,106`）。
- **组件与 partial 分工**：通用可复用逻辑放 `templates/components.html` 的全局组件（翻译 `i18n.t`、递归大纲 `toc.render`、内容组件 `img`/`youtube`/`webring`/`mark`），页面区域放 `partials/`（header、language-switcher、pagination、schema-article、content-listing-item），`footer.html` 直接放根目录。没有复杂宏继承或全局变量副作用。
- **递归 TOC（教科书级 10 行写法）**：`templates/components.html:47-56`：
  ```html
  {% component toc.render(items: array) %}
  <ul>
      {% for item in items %}
      <li><a href="{{ item.permalink | safe }}">{{ item.title }}</a>
          {% if item.children %}{{ <toc.render items={item.children} /> }}{% endif %}
      </li>
...（代码/输出片段略）
```
  支持任意深度嵌套，被 `page.html:35` 调用（`page.extra.toc` 开启且 `page.toc` 非空时才渲染 `<nav class="toc-container" aria-label=...>` 包裹）。相比 tabi/duckquill/adidoks 全都在写两层固定循环，这段递归组件是最优雅的实现。（注：`zola-sep` 的 `templates/components/toc.html:2-10` 已经用递归组件实现了带 `min`/`max` 深度约束的 `toc_items`，同样优雅且功能更强，所以此处是“确认 zola-sep 现有做法正确”而非需要新引进。）
- **URL 生成与子路径兼容**：
  - 样式、脚本、favicon、feed 全部走 `get_url`（`base.html:74,93,94,98,113`），内链 href 用 `target.permalink`、`translation.permalink`、`page.permalink`（`header.html:32`、`language-switcher.html:47`、`page.html:46` 用 `get_taxonomy_url(kind='tags', term=tag, lang=current_lang)`）——多语言 taxonomy 链接正确传 `lang`（`page.html:46`），比 tabi/duckquill 强。

#### E. 搜索

- **完全不内建搜索**：没有 `build_search_index`，模板无搜索框/搜索脚本/弹窗，`config.toml` 与 `theme.toml` 均无搜索配置（grep 验证为 0）。README 也没把搜索列为功能——定位是极简纯阅读主题，把搜索留给站点自行用第三方或 Pagefind 等接入。
- **对 `zola-sep` 的意义**：`zola-sep` 的搜索是 Pagefind（外部构建后生成 `pagefind/` 目录、运行时按需 `import()`、中文分词好），路线远强于 elasticlunr；anemone 没有可借鉴的搜索实现，唯一的参考点是“默认不输出未启用功能的 UI 壳”——`zola-sep` 的 `theme.toml` 注释里 `pagefind` 默认 `false` 并说明“站点未生成 Pagefind 索引时保持 false，避免渲染空搜索框”已经践行了这一原则。可以补充一条验证：当 `pagefind=true` 但站点忘了跑 `pagefind` CLI 时，`zola-sep` 的 `static/js/search.js` 在 `import()` 失败时有错误提示文案（`partials/search.html:5` 有 `data-text-error` 属性），这比 duckquill 未捕获 `fetch` 异常静默挂起或 adidoks 直接抛 TypeError 健壮。

#### F. 数学

- **完全不内建数学支持**：没有 KaTeX/MathJax 加载模板，无 `katex`/`mathjax` 配置键，正文数学公式若用标准 `$...$` 只是纯文本。设计定位极简，不背数学库的体积与 CSP 复杂度（其 README 与 theme.toml 强调 “avoids heavy JavaScript”）。
- **对 `zola-sep` 的参照**：`zola-sep` 已经采取“数学按需开启（`math` 开关）＋本地 MathJax 6.3MB＋运行期检测 `.sep-math` 或 `$...$` 才加载”（`static/js/math.js:1-12`），并在非数学站提供 `sepctl prune --mathjax` 清理 `static/` 整体复制到 `public/` 的 17MB 文件（`tools/sepctl/src/cmd/install.rs:20-28` 的实测注释说明 Zola 会整体复制主题 `static/` 与开关无关）。anemone 从反面印证了为什么轻量文档主题倾向于不带数学运行时；而 `zola-sep` 用开关＋懒加载把数学对非数学页面的运行时开销降到 0 是合理折中。若要进一步降低通用非 SEP 站的构建输出体积，可以在打包文档或部署文档里强化 `sepctl prune --mathjax` 指引（或默认安装/CI 部署链路自动执行），这点属于 `zola-sep` 自身机制优化，无需从 anemone 借代码。

#### G. i18n 与 RTL

- **i18n 文件数量与组织**：原生 `i18n/*.toml` 文件数 **0**；翻译集中在 `zola.toml`/`config.toml` 的 `[translations]` 与 `[languages.<lang>.translations]` 表，内置语言显示名通过各语言表里的 `language_name = "English"` / `"Français"` 键自描述（`config.toml:32,73`），未写 `language_name` 时回退语言码本身（`language-switcher.html:28,45` `fallback={current_lang}` / `fallback={code}`）。
- **RTL（支持规范且一致）**：
  - `<html lang="{{ current_lang }}" dir="{{ text_direction(lang=current_lang) }}">`（`base.html:40`）——`dir` 正确放在 `<html>` 上并用 Zola 内建 `text_direction` 函数。
  - 语言切换器内每个语言选项 `<span lang="..." dir="{{ text_direction(lang=current_lang) }}">` 和 `<a lang="..." dir="{{ text_direction(lang=code) }}">` 单独设置方向（`language-switcher.html:37,49`），混合 RTL/LTR 语言菜单排版不会串方向。
  - CSS 全面使用逻辑属性（`static/css/style.css` 有 `inset-inline-start`、`inset-inline-end`、`inset-block-start`、`padding-inline-start`、`margin-inline-end`、`margin-inline` 等，见 `:21,131,230,241,350` 等行），对确实需要翻转的图标方向用 `[dir="rtl"] .pagination .icon, [dir="rtl"] .webring .icon` 显式镜像（`:382-385`），覆盖了键盘焦点 `:focus-visible` 与 `prefers-reduced-motion`（见 H/I 节）。

#### H. 资源处理与性能

- **无 Sass、纯原生 CSS + 自定义属性**：`compile_sass = false`，外链 `sucss.css`（vendored MIT reset/框架，仅 9.3 KB）和 `style.css`（7.6 KB），总计 gzip 4.9 KB。主题色和交互色通过 CSS 自定义属性（如 `--bg`、`--text`、`--hover-bg`、`--hover-text`）驱动；README:214-221 专门解释“vendored suCSS 保证构建永不依赖可变 CDN 分支”，并说明链接与导航在 hover 和 `:focus-visible` 时共享同一组对比色 token——色彩 token 一致性设计很好，文档也说明了如何用用户样式表覆盖变量。
- **暗色模式实现（防 FOUC 优先于严格 CSP 的取舍）**：
  - 防 FOUC 内联脚本：`base.html:78-90` 在 `<head>` 的 CSS `<link>` **之前**放一段内联 IIFE：读 `localStorage.getItem("theme")`，若非 `light`/`dark` 则查 `matchMedia("(prefers-color-scheme: dark)")`，设 `document.documentElement.dataset.theme = theme`，并用 `try/catch` 包住 `localStorage`（存储不可用时退回 CSS 媒体查询，注释 `:87` 明确写了这一点——比 tabi 和 duckquill 的裸 `localStorage.getItem` 更抗异常）。
  - CSS 双兜底：`[data-theme="dark"]` 选择器 + `@media (prefers-color-scheme: dark) { html:not([data-theme]) ... }`（`style.css:198-203`），确保内联脚本被 CSP 拦截或禁用 JS 时系统暗色偏好仍然生效（优雅降级！）。主题图标切换靠 `.theme-toggle .icon-dark`/`icon-light` 在 CSS 里按状态显隐（`:189-203`），JS 不用操作 SVG DOM。
  - 无 JS 时：`<noscript><style>#theme-toggle { display: none; }</style></noscript>`（`base.html:91`）隐藏主题切换按钮（思路对，但内联 `<style>` 在严格 `style-src 'self'` CSP 下会被拦——用外链 `<noscript><link>` 样式表如 tabi 的 `no_js.css` 更严谨）。
  - `static/js/script.js`（40 行 IIFE）：切 `dataset.theme` 时短暂加 `.theme-transition` 类并在 300ms 后移除（只在主动切换瞬间启用颜色过渡，平时不做全页 transition 以防性能浪费和颜色跳变，这个细节很讲究）；支持 OS 主题运行时变更 `media.addEventListener("change", ...)` 且仅在用户未手动选过主题时跟随（`:35-39`）。

#### I. 安全、可访问性、标准与开源规范

- **CSP 与严格 `script-src 'self'` 兼容性**：
  - 主题本身不提供 CSP 配置，也没有 meta CSP（`base.html` 无 CSP `<meta>`）。
  - **在严格 `script-src 'self'` 下开箱不能完整工作**：`base.html:78-90` 的内联主题初始化脚本会被 CSP 拦截（被拦后 CSS 的 `@media (prefers-color-scheme: dark)` 兜底仍让配色跟随系统可用，但用户手动 localStorage 选择不会被预加载脚本应用，主题切换仍可工作—— graceful degradation 是设计好的）；另外 `page.html:4` include 的 `<script type="application/ld+json">`（`schema-article.html:7`）属于内联 `<script>` 块：不同浏览器/CSP 实现对非 JavaScript 类型脚本块是否按 `script-src` 拦截的处理曾有差异，部署严格 `'self'` 无哈希策略时需实测目标浏览器确认（对页面功能无影响）。
  - 若用户想给 anemone 配严格 CSP：要么把内联初始化脚本移到外链同步小 JS（像 tabi 的 `initializeTheme.min.js`，需要内联 HTML 元素在脚本执行前存在——放在 `<head>` 里 documentElement 已存在，完全可以外链同步执行），要么给内联脚本计算 sha256 写进 CSP；JSON-LD 同理。
- **JSON-LD 的 `json_encode` 未防 `</script>` 逃逸**：`templates/partials/schema-article.html:11-24` 逐字段写 `{{ page.title | default(value="") | json_encode | safe }}` 等——用了 `json_encode` 所以引号转义没问题（比 adidoks 强很多），但第 0 章探针证明 Tera `json_encode` **不转义 `<`**，如果标题写成 `x</script><script>alert(1)</script>`，输出就是原样 `</script>`，闭合当前 `<script>` 标签并执行注入脚本。作者控制页面标题时风险是“作者自伤”级别，但标题也可能来自翻译/自动导入内容；正确写法只需跟 `zola-sep` `templates/presets/sep-cn/page-meta.html:22` 一样追加 `| replace(from="<", to="\\u003c")`（GPL 原因不要复制 anemone 这段模板，直接指出问题并参考 zola-sep 自身正确实现即可）。
- **`target="_blank"` 与 `rel`**：全站只有页脚外链（许可证链接、anemone/suCSS/Zola 署名链接，`footer.html:7,16-18`）写了 `target="_blank"`，全部同时带 `rel="noopener noreferrer"`——规范。导航栏 `header_nav` 外链（`header.html:54`）不带 `target`（同页打开），也无 `rel` 问题。`config.toml:19` 开了 `external_links_target_blank = true`（正文外链新标签），此时 Zola 原生会为 Markdown 外链补 `rel`（Zola 在开启 `external_links_target_blank` 时自动加 `rel="noopener"`，规范）。

#### J. CI/CD、文档与部署规范

- **CI/CD**：无 `.github/workflows/`、无 `.gitlab-ci.yml`、无任何 CI 配置文件。代码质量的保障完全靠 README 声明和现代 Zola 内建机制（例如删掉了自定义 `templates/atom.xml`、`templates/sitemap.xml` 改用 Zola 内建——迁移指南第 5 条明确劝用户删掉旧版本复制的模板覆盖，“Zola's built-ins handle feeds, sitemaps, and sections correctly for multilingual sites”，README:229）。这个理念非常正：**不要无谓覆盖 Zola 原生多语言模板**，能减少升级破坏面。`zola-sep` 自己带了 `templates/atom.xml` 和 `templates/sitemap.xml`（含 `sitemap.xsl`）——若 zola-sep 覆盖了它们是因为自定义多语言或 XSL 需求，建议在注释/文档里写清覆盖理由并纳入 Zola 升级检查（`compat.yml` 每周跑最新 Zola 已能兜住这类上游变动）。
- **发布物打包**：无 release zip、无打包脚本。README:15-28 的安装指引是 `git clone https://github.com/Speyll/anemone` 进 `themes/`（**未建议 `git submodule` 钉 tag/commit**，也没讲升级主题时怎么拉取或锁定版本——用户随手 clone 就是最新 main，后面 `git pull` 升级无版本锚点，容易突然跨大版本坏掉），然后让用户打开 `theme = "anemone"` 并“从 demo `config.toml` 复制需要的选项”。这在四款主题里属于安装指引较随意的一类；zola-sep 的 `install-check`（`tools/sepctl/src/cmd/install.rs:1-29`）已经把“第三方陌生站点 git submodule 安装、PATH 无 node/npm/python 也能 `zola build` 成功”写成了自动化验收——比这四款主题的安装验证都严谨。
- **demo 部署**：`demo = "https://anemone.pages.dev"`（`theme.toml:6`）托管在 Cloudflare Pages；仓库里没有任何 Cloudflare/Netlify/Vercel 配置文件，说明 Pages 的构建命令/根目录/Zola 版本是在 Cloudflare 控制台配置的，仓库内不可见。用户在 Cloudflare Pages 复刻部署时只能猜构建命令（好在无需额外步骤，直接 `zola build` 即可）。
- **README 与文档结构（四款中结构最清晰实用的一份）**：`README.md` 234 行覆盖：Requirements（精确写 Zola 0.23.5+ 及原因）、Installation、Configuration（基础站点设置含 feed/taxonomy 完整最小 TOML 示例）、Interface translations（全量键表与 `{current}` 等占位符说明，README:49-87）、Navigation（`path`/`url`/`key`/`name` 规则及语言回退行为契约，README:89-103）、Multilingual sites（`<html lang>`/`dir`、hreflang、feed 说明）、Content components（Zola 0.23 短代码改组件的语法、独占行/不缩进注意事项、用 `text` 代码围栏而非会被 Tera 执行的标签代码块展示 `{{<...>}}`——`README.md:184` 用 ` ```text ` 围栏展示 `{{<img ... />}}`，正文外展示组件语法则不会被执行，配合在站内文档页需 `{% raw %}` 的分场景提醒）、Styling（vendored CSS 与 CSS 变量定制、WCAG AA 对比度说明）、**Migrating from earlier releases**（6 步明确迁移清单，包括删 `highlight_code`/`highlight_theme` 改用 `[markdown.highlighting]`、短代码换组件、删旧模板覆盖，README:223-230）、Licence（同时声明 GPL-3.0 和 vendored suCSS MIT，`:234`）。

#### anemone 借鉴边界小结

| 类别 | 具体项（文件与行号） | 许可/适配条件 |
|---|---|---|
| 值得借鉴（概念与行为规则，代码需自行重写） | 递归 TOC 组件思想（`components.html:47-56`；zola-sep `toc.html` 已实现，可对照确认无遗漏）；语言切换器行为规则：有译文链 `t.permalink`、无译文链目标语言首页并加“语言名 — 首页”提示文案、链接带 `lang`/`dir`/`hreflang`、当前项 `aria-current`（`language-switcher.html:34-74`）；导航回退项标明目标语言 `lang`/`hreflang` 且回退链接不占 active（`header.html:17-32,51-58` 与 README:103 契约）；`header_nav` 的 `path`/`url`+`key`/`name` 配置形态（`config.toml:113-120`，zola-sep 已有类似实现可对照）；`<html>` 上 `dir=text_direction` + CSS 逻辑属性 + `[dir="rtl"]` 图标翻转 + `:focus-visible` + `prefers-reduced-motion`；内容 `img` 组件强制输出 `alt`（默认空串）+ 默认 `loading="lazy" decoding="async"`（`components.html:62-64`）；`README` 的 0.23 迁移清单、删旧 feed/sitemap 覆盖改用 Zola 内建的理念（`README.md:223-230`）、内容组件在 Markdown 前运行且不可缩进的明确说明（`:180`）；主题切换 JS 的 try/catch localStorage 与系统主题实时跟随（`static/js/script.js:10-39`，作为逻辑参考自行写） | **主体代码 GPL-3.0：不可直接复制文本/模板/CSS/JS 到 BSD-2-Clause**；以上各项以“读懂行为规则后自行编写等价逻辑”的方式吸收。不得把其 TOML 翻译文案或 `components.html` 源码复制进 zola-sep（`[translations]` 的法文/英文具体措辞也有版权，尤其长句如 `license_prefix`，请自行撰写或只沿用行业通用短词如 “Skip to content”——通用短功能词一般不构成独创性表达，稳妥起见逐句自写） |
| 有条件借鉴 | 把翻译覆盖放进 `zola.toml` `[translations]` 或 `[extra.sep.i18n]` 让用户免建文件（zola-sep `base.html:206-211` 已支持 `[extra.sep.i18n]`，已具备）；内联 `<script>` 预置主题再配 `@media (prefers-color-scheme: dark)` 兜底的容错思路（zola-sep 已用外链 `theme-init.js`，若坚持严格 CSP 应继续外链方案而非改回内联）；`super()` 扩展 `rss` block 追加 taxonomy feed 链接的模式（`tags/single.html:3-9`） | 概念不受许可限制；若 zola-sep 已具备则无需改动 |
## 逐主题详审（组2）：1. `even`

源码 commit：`994bfdb426a75f6615a2da649d9eb57870b1ca88`（提交说明 “Update for zola 0.19 (#57)”，浅克隆仅含钉版提交）
一句话定位：经典的单栏博客主题，面向分类/标签文章流，**不是左侧文档树主题**，无文档侧栏、无面包屑、无搜索。

#### A. 基本事实与兼容性

- **许可证**：`LICENSE` 为 MIT（Copyright (c) 2017 Vincent Prouillet）；`theme.toml:3` 声明 `license = "MIT"`。移植来源为 Hugo 主题 `olOwOlo/hugo-theme-even`，在 `theme.toml:21-24` 用 `[original]` 记录原作者与仓库（Hugo even 亦 MIT）。复制到 BSD-2-Clause 项目：允许，但必须保留原作者版权声明与 MIT 许可全文（放进 `NOTICE` 或对应文件头及发行包许可清单）；若抄自 Hugo 原主题的部分代码，还应同时标注上游版权。
- **`theme.toml` 与 `demo`**：字段齐全（`name`、`description`、`license`、`homepage`、`min_version = "0.17.0"`、`demo = "https://getzola.github.io/even/"`、`[extra]`、`[author]`、`[original]`），有 `screenshot.png`（106,360 B）；无 `tags` 字段（可选）。`min_version = "0.17.0"` 严重失真：模板 `index.html:24` 已使用 `config.generate_feeds`（0.19+ 命名），而 demo `config.toml:7` 却写旧字段 `generate_feed = true`——老版本与新版两边都走不通。`demo` 与 `config.toml:2` 的 `base_url`（`https://getzola.github.io/even/`）一致。
- **Zola / Tera 版本兼容点**：
  - 配置层：`config.toml:7` `generate_feed` 在 0.23.6 报 `unknown field generate_feed`；`config.toml:15` `[markdown] highlight_code` 与 `highlight_theme = "css"` 亦已移除。改配 `[markdown.highlighting]` `style = "class"` 后，Zola 0.23 输出 giallo 类（`.z-l-code`、`.z-l-1` 等），而 `sass/_syntax-charcoal.scss:1-30` 写死的仍是旧 TextMate scope 类（`.z-code`、`.z-keyword`），`site.css` 内无任何 `.z-l-*` 规则，模板也不 link Zola 生成的 `giallo-*.css`，因此**代码块语法配色丢失**。
  - 模板层：`templates/post_macros.html:1` 使用 `{% macro %}`，在 `templates/` 下被 Zola 预解析时直接报 `Unknown tag`（即使删掉 `import` 也会失败）；`index.html:1`、`page.html:2` 使用 `{% import ... %}` 同样失败。
  - 短代码：`templates/shortcodes/katex.html` 沿用 `{{ body | safe }}` 短代码模板；0.23.6 已不能用旧 `{{ katex(...) }}` / `{% katex %}` 调用（见 0.2 第 2 条），README:81-85 的教学语法在 0.23.6 全部失效。

#### B. 实际构建测试

构建命令（副本根目录）：`zola --root "<副本>" build --output-dir "<副本>/out"`
1. **未修改原样构建**：退出码 **1**，耗时 **2,930 ms**。精确首错：
   ```
   ERROR TOML parse error at line 7, column 1
     7 | generate_feed = true
       | ^^^^^^^^^^^^^
   unknown field `generate_feed`, expected one of `base_url`, ..., `generate_feeds`, ...
2. **临时副本最小适配后构建**（仅改副本，全部补丁记录在 `agent-work/theme-group2-builds/pass2-patches.json` 及后续脚本）：
   - `config.toml`：`generate_feed` 改为 `generate_feeds = true`；`[markdown]` 下删去 `highlight_code` / `highlight_theme`，改 `[markdown.highlighting]` `style = "class"` + `light_theme = "github-light"` + `dark_theme = "github-dark"`。
   - 把 `title` 宏迁入 `templates/components/even_post_title.html`（`{% component even_post_title(page: map) %}`），调用改为 `{{<even_post_title page={page} />}}`；把不再被引用的 `post_macros.html` 移出 `templates/`（否则 Tera 2 仍预解析报错）。
   - 结果：退出码 **0**；干净计时墙钟 **775 ms**（Zola 自报 577 ms）；`Creating 15 pages (0 orphan) and 1 sections`；输出目录 HTML 文件 **32 个**（含标签/分类列表及分页页、Zola 默认 `404.html`、分页第 1 页跳转页）。
   - 产物体积：`site.css` **15,258 B（gzip 4,043 B）**；自有 `even.js` **2,544 B（gzip 832 B）**；另有 Zola 生成但未被引用的 `giallo-light.css`（886 B）与 `giallo-dark.css`（911 B）。外部运行时还会额外请求 cdnjs 的 Slideout JS（体积未计入本地统计，模板未加 SRI）。
   - `zola check --skip-external-links` 返回 0，但输出中存在 `href="https://getzola.github.io/even//categories"`（双斜杠路径）——模板检查器未拦截。
3. **npm/node 资源编译**：不需要；Sass 用 Zola `compile_sass = true` 编译。

#### C. 配置与默认值

- `theme.toml:9-15` 声明了 `even_menu`（4 项，含 `$BASE_URL/categories` 等）与 `even_title = "Even"`；demo `config.toml:20-27` 又完整复制了一份 `even_menu`（与 `theme.toml` 内容当前一致，属于双份维护点；若用户只用站点 `config.toml` 而未装 `theme.toml` 合并机制，例如直接把模板拷进项目，菜单/标题缺失即报错或空白，模板没有 `default` 回退）。
- **默认值漂移**：`config.toml:19` 另设 `author = "Vincent"`，`theme.toml` 无此键且模板未读取（`page.html` 也不显示 `author`）；`config.toml:15` 的 `even_title` 在模板中无回退（`index.html:60,82` 直接输出 `config.extra.even_title`），未装主题配置时标题空白。
- **`default(value=...)` 对 false 的处理**：本主题模板几乎不用 `default(value=...)`（只在 `page.description` 等用 `if` 判存在），规避了误吞 `false` 的问题；代价是没有内建默认配置兜底。
- **布尔开关与 extra 组织**：所有开关平铺为无前缀键（`extra.katex_enable`、`extra.katex_auto_render`、`extra.even_menu`、`extra.even_title`），`theme.toml` 注释未要求命名空间；菜单 `url` 内嵌 `$BASE_URL` 占位符再由 `replace(from="$BASE_URL", to=config.base_url)` 替换（`index.html:73,87`）。实测当 `config.base_url` 带尾斜杠（Zola 标准化后几乎总带尾斜杠）且条目写 `"$BASE_URL/categories"` 时，输出 **`.../even//categories`**（双斜杠），应改为 trim_end 后用 `get_url` 或去掉占位符写法。
- **多语言字符串**：界面文案全部硬编码英文（`index.html:107` `Read more...`、`:114` `Previous`、`:117` `Next`、`page.html:10` `Contents`、`categories/list.html:6` `categories in total` 等）；`<html lang="en">` 硬编码（`index.html:4`），没有 `trans`、没有 `i18n/` 目录、没有语言切换链接。front matter 覆盖链仅 `page.description` 覆盖 `config.description`（`index.html:12-20`），菜单、标题无页面级覆盖。

#### D. 模板架构与文档信息架构

- **左导航树**：**没有左侧文档树**。只有顶栏菜单（`index.html:81-94`）和移动端复制的一份菜单（`index.html:69-79`），数据源是 `config.extra.even_menu` 手写数组（不读 `section.subsections`、不读 SUMMARY、不读 TOC JSON）。当前菜单项无高亮逻辑（`<li>` 无 `active` 类判断）。
- **多级嵌套与移动端抽屉**：无多级菜单。移动端采用第三方库 **Slideout.js**（`index.html:31` 从 cdnjs 同步加载，位于 `<head>` 且**无 `defer`/`async`**，阻塞首屏解析；无 SRI `integrity`），`even.js:1-32` 初始化 `padding: 180`、`tolerance: 70` 并 `disableTouch()`。
  - 无 JS 实测（CSS + 模板检查）：`.mobile-menu` 默认 `display: none`（`_slideout.scss:12`），只有 `.slideout-open .slideout-menu`（由 JS 加到 body 的类）才 `display: block`（`_slideout.scss:21-29`）。菜单开关只是 `<div class="mobile-navbar-icon icon-out">` 里三个 `<span>`（`index.html:62-66`），**不是 `<button>`**，无 `tabindex`、无 `aria-label`、无 `aria-expanded`/`aria-controls`；无 JS 时开关完全点不开，且顶部固定移动条遮挡视口。JS 可用时也只有点击展开/关闭、点面板 `touchend` 关闭（`even.js:29-31`），**没有 focus trap、没有 `inert`、没有 Esc 关闭、没有背景滚动锁之外的焦点管理**（`_slideout.scss:21-25` 仅设 `overflow: hidden`）。
- **页内 TOC**（`page.html:8-32`）：
  - 遍历 `page.toc` 写死两层循环（变量名 `h1`/`h2` 只是变量名，实际对应顶层项及其 `children`）；不读 `section.toc`。主题**没有 `templates/section.html`**，在临时副本中新建一个普通 `_index.md` section 实测：Zola 0.23.6 回退到内置占位模板，渲染出 `<title>Zola</title>` 和 “Welcome to Zola! You're seeing this page because we couldn't find a template to render.” 提示页——所以 even 若用于多 section 文档库，章落地页会直接显示 Zola 占位页（demo 只有一个 `render = false` 的 `content/pages/_index.md`，故 demo 构建未暴露）。
  - 锚点链接使用 `{{ h1.permalink | safe }}`（`page.html:16,21`）——生成的是带站点域名的完整 URL（实测 `https://getzola.github.io/even/markdown-overview/#some-code`），对同页锚点而言冗长，且在 `file://` 离线打开或非规范 base_url 时指向固定域名。`h.title` 未加 `safe`，安全转义正常。

#### E. 搜索

- **完全无搜索**：`config.toml` 未开 `build_search_index`，模板无搜索框、无 elasticlunr/Fuse/Pagefind 引用。优点是无索引 JS 负担；缺点是对文档主题而言缺少检索能力。

#### F. 数学

- **KaTeX（可选）**：`extra.katex_enable = true` 开启（README:70-96，默认关闭）。
  - 加载方式：全部来自 `cdn.jsdelivr.net/npm/katex@0.10.0`（`index.html:33-40,47`），CSS/JS 带 `integrity="sha384-..."` 与 `crossorigin="anonymous"`（这是四款中**唯一使用 SRI** 的地方）；但版本 **0.10.0 发布于 2019 年**，极老。
  - **缺陷**：KaTeX CSS 在 `{% block js %}`（`index.html:33`）和 `{% block css %}`（`index.html:47`）里**重复 `<link>` 两次**；`auto-render` 脚本用内联事件属性 `onload="renderMathInElement(document.body);"`（`index.html:39`），违反严格 CSP（不允许 `unsafe-inline` 时必须为内联事件写 hash 或直接禁掉）；auto-render 调用未显式传 `delimiters` 配置，仅依赖库默认定界符，Markdown 正文中普通 `$`（价格、金额）或 `\\[` 转义方括号有误判风险。
  - 短代码模式：`templates/shortcodes/katex.html:1` 输出 `<script type="math/tex{% if block %};mode=display{% endif %}">{{body | safe}}</script>`，依赖额外加载的 `mathtex-script-type.min.js` 扫描这些 script 标签。把用户 `body` 原样 `| safe` 放进 `<script>` 标签内，若公式文本含 `</script>` 序列即可提前闭合标签逃逸（即便 `type` 非 JS，HTML 解析器照样闭合 script 节点）。且 KaTeX 字体文件也需从 CDN 二次拉取（模板未自托管字体，离线不可用）。无数学需求时零开销（不加载任何数学资源）这一点值得肯定。

#### G. i18n 与 RTL

- 无原生 `i18n/`、无 `trans`、无语言回退逻辑，全部硬编码英文和 `<html lang="en">`（`index.html:4`），无语言切换器。
- CSS 全为物理方向属性（`left`/`right`/`margin-left`，见 `_slideout.scss:5`、`_toc.scss:8,33,41`），无 RTL 支持；逻辑属性 `margin-inline-start` 等未使用。

#### H. 资源处理与性能

- **Sass 组织**：`sass/site.scss` 用现代 `@use`（非 `@import`）引入 `_normalize`、`variables` 等下划线部分文件（故无额外零散 CSS 产物），Sass 变量在 `_variables.scss`（配色 map 有 5 套主题色 `$theme-color-map`，但注释 `# TODO: allow to change that` 表明只能编译期改 `$main-colour`，无法运行时或配置切换）；`site.scss:15` 固定包含 syntax light。CSS 用 `@media (max-width...)` 响应式，无 CSS 自定义属性主题变量体系、无暗色模式（主题描述写 “A robust, elegant dark theme”，实际是浅色背景 `#f8f5ec` + 深文字/暗色语法高亮，存在宣传与实现偏差）。
- **缓存与完整性**：模板 `<link href="{{ get_url(path='site.css', trailing_slash=false) }}">`（`index.html:45`）与 `even.js`（`:129`）**都没有 `cachebust=true`**，更新主题 CSS/JS 后客户端易命中旧缓存；CDN 的 KaTeX 有 SRI，但 Slideout（`index.html:31`）**无 SRI**；本地资源也均无 `integrity`。
- **第三方库与字体**：Slideout 外链 CDN（未本地化、未列第三方许可文件）；语法色板内嵌在 Sass 源码；无网络字体（`$font-family` 用系统字体栈 `Consolas`/`Athelas` 等，`_variables.scss:15-16`），字体加载零阻塞。
- **图片**：模板不处理图片属性；实测正文 `<img>`（demo 外链猫图）无 `loading="lazy"`、无 `width`/`height` 尺寸属性（配置未开 `lazy_async_image`，Zola 0.23 有该选项但默认未启用）。
- **JS/CSS 体积与渐进增强**：自有 JS 仅 81 行（2.54 KB raw / 0.83 KB gzip），CSS 15.26 KB raw / 4.04 KB gzip，体量轻；但由于菜单交互完全依赖外部阻塞脚本 Slideout（若 CDN 不可达，`even.js` 中 `new Slideout` 抛 `ReferenceError`，`initMobile` 崩溃——由于 `initMobile()` 与 `initToc()` 在 `DOMContentLoaded` 分别注册，`initMobile` 抛错不会阻断 `initToc` 回调执行，但移动菜单彻底失效），且无 JS 时移动菜单打不开、TOC 二级项收起、窄屏 TOC 整体消失，文档可用性降级明显。

#### I. 安全、可访问性、标准与开源规范

- **严格 CSP**：若开 KaTeX，至少有 1 处内联事件 `onload=...`（`index.html:39`）；语法高亮若用 Zola 默认内联样式也会产生内联 style（需显式 `style="class"` 并手动 link giallo CSS）。正文/菜单常规配置下 HTML 无内联 `<script>` 或 `style=`，外置脚本/CSS 有利于 CSP。`page.summary | safe`（`index.html:104`）是站点作者自己写的摘要，风险可控；`h.permalink | safe`、URL `| safe` 属于多余豁免。
- **外链 `rel`**：模板未设置 `external_links_target_blank`，渲染外链为 `<a rel="external" ...>`（不新开窗，无 reverse tabnabbing 风险）；菜单 URL 若外链也未自动补 `rel="noopener"`（无 target=_blank 故安全）。未加 `rel="nofollow"`（可配置）。
- **WCAG 2.2**：
  - **无 skip link**；`<main>` 存在（`index.html:96`），`<nav>` 无 `aria-label` 区分主菜单与分页/TOC（`page.html:12` 仅外层 div 套 `<nav id="TableOfContents">`）。
  - 移动菜单开关是非语义 `<div>`，键盘完全不可达，无 `aria-expanded`/`aria-controls`（`index.html:62-66`）。
  - TOC 标题锚点没有 `aria-current` 或高亮语义状态。
  - 颜色对比：主色 `#bb5649`（`_variables.scss:10`）在背景 `#f8f5ec` 上实测对比度 **4.24:1**（15px TOC 激活文字 `_toc.scss:25,50-52`），低于 WCAG AA 正常文本 4.5:1；在白底上为 4.63:1 勉强达标。
  - 目标尺寸：移动汉堡图标 50×50 CSS px（`_mobile.scss:37-38`）达标（虽然不可聚焦）；无 `prefers-reduced-motion`（`_animations.scss` 及 `_mobile.scss:17,43` 有位移动画与过渡）。
- **SEO**：有 `<title>` 块、meta description、`feed` `<link rel="alternate">`（`index.html:24-28`，但 atom 链接的 `title` 也硬编码 `"RSS"`，且只读顶层 `config.feed_filenames` 不处理多语言 feed）；**无 canonical、无 Open Graph、无 JSON-LD、无 robots 控制**；无自定义 404。

#### J. CI/CD、文档与部署

- **CI**：仅 `.github/workflows/docs.yml` 一个文件：`on: push: branches: [master]`（**无 `pull_request` 触发，合并前无构建门禁**）；`actions/checkout@v3.0.0` 用版本标签而非 commit SHA（供应链固定性一般）；部署用第三方 `shalzz/zola-deploy-action@v0.17.2`（未固定 SHA，且该 action 版本钉在 Zola 0.17 时代，与现代 Zola 不匹配），直接推 `gh-pages` 分支 + `GITHUB_TOKEN`。无 Zola 版本矩阵、无 `zola build` 以外的校验、无 Lighthouse/axe、无 HTML 校验或链接检查、无 release 打包步骤。
- **文档**：README 约 96 行，覆盖安装、菜单、标题、KaTeX 短代码与自动渲染；**未文档化 `katex` 短代码之外的 `extra` 行为边界**，未说明多语言与配置迁移；仍把 Zola 称为 Gutenberg（`content/pages/about.md:8-20`）；示例 `content/` 是文章流 + Markdown 测试页，不覆盖文档多级目录、搜索、i18n、404（404 直接缺失）。
- **部署与 `base_url`**：GitHub Pages 项目子路径部署（`https://getzola.github.io/even/`），模板大部分使用 `get_url`/`permalink` 能带子路径前缀；但手写 `$BASE_URL` 替换造成 `.../even//categories` 双斜杠路径，`logo` 用 `config.base_url` 直链（`index.html:60,82`）未走 `get_url`。无 Netlify/Vercel 配置。
---
## 逐主题详审（组2）：2. `book`

源码 commit：`4d4c44d8fe36b6ed66844981b774a65260acb960`（2026-01-11，提交标题 “Use giallo CSS”）
一句话定位：Zola 官方组织下的经典两层 GitBook/mdBook 风主题，理念清晰（`subsections` 两层章页 + 章编号 + 跨页前后链 + elasticlunr），但钉版提交在 0.23.6 下直接因不存在的 `filter` 过滤器编译失败，且左树 `is_active` 作用域写错、无页内 TOC、移动端菜单类名逻辑反转。

#### A. 基本事实与兼容性

- **许可证**：MIT（`LICENSE` Copyright (c) 2017 Vincent Prouillet；`theme.toml:3`）。**重要第三方来源瑕疵**：`static/book.js:26` 注释明写 `// Taken from mdbook`（`makeTeaser` 函数，第 36–132 行，约百行逻辑直接取自 mdBook 源码），而 mdBook 的许可证是 **MPL-2.0**，仓库 LICENSE 却只有 MIT、未附 mdBook 版权与 MPL-2.0 说明。逐字把 `makeTeaser` 拷入 BSD-2-Clause 项目会把 MPL-2.0 文件级条款带进闭源/BSD 代码库并造成许可证声明冲突——**该函数应列入“不复制代码、只理解算法思路”清单**（zola-sep 已用 Pagefind，无此需求）。
- **`theme.toml` 与 `demo`**：MIT、`homepage`、`min_version = "0.17.0"`、`demo = "https://getzola.github.io/book/"`、`[extra]`（`book_number_chapters = true`、`book_only_current_section_pages = false`）、`[author]`；有 `screenshot.png`（145,504 B）；无 `tags`。`min_version = "0.17.0"` 不实：demo `config.toml:7-8` 使用 0.22 才引入的 `[markdown.highlighting]` 表结构，CI 实际也只跑 Zola `v0.22.0`。
- **Tera / Zola 兼容点**：模板没有用旧宏（全是原生标签与 `extends`/`block`/`get_section`），唯一致命语法是 `templates/index.html:66` 的 `subsection.pages | filter(attribute="path", value=current_path) | length`——Tera 没有名为 `filter` 的过滤器，在 0.23.6 模板编译期直接报错。即使删掉该过滤器，跨循环 `set` 作用域（`index.html:46-56`）仍是错的（见 D）。

#### B. 实际构建测试

1. **未修改原样构建**：退出码 **1**，墙钟 **2,507 ms**。精确报错：
   ```
   ERROR error: Unknown filter `filter`
     --> index.html:66:163
      66 | {% if subsection.pages and (not config.extra.book_only_current_section_pages or current_path == subsection.path or subsection.pages | filter(attribute="path", value=current_path) | length > 0) %}
        | ... ^^^
   配置文件 `config.toml` 本身在 0.23.6 **解析通过**（已用 `[markdown.highlighting]`），失败发生在模板编译阶段。
2. **临时副本最小适配后构建**：将 `templates/index.html:66` 中的 `subsection.pages | filter(...) | length > 0` 替换为常量 `false`（绕过该分支检测，使 `book_only_current_section_pages = false` 的默认路径保持原行为；测 `true` 时退化为仅当前章）。
   - 退出码 **0**；干净计时墙钟 **588 ms**（Zola 自报 521 ms）；`Creating 5 pages (0 orphan) and 5 sections`；HTML **12 个**（5 页 + 5 章页 + 根 `redirect_to` 跳转 `index.html` + Zola 内置裸 `404.html`）。
   - 产物体积：`book.css` **8,114 B（gzip 2,449 B）**；`book.js` **6,625 B（gzip 2,262 B）**；开启搜索后 `elasticlunr.min.js` **18,062 B（gzip 5,580 B）** + `search_index.en.js` **77,281 B（gzip 5,701 B）** 全站每页加载。
   - `zola check --skip-external-links` 返回 0；但 12 个 HTML 中累计 **290 个内联 `style=` 属性**（Giallo 默认内联高亮样式），严格 CSP `style-src 'self'` 下代码高亮颜色会被拦截。首页 `redirect_to` 生成内联 `<script>` 跳转页且无 `<html lang>`。
   - 把 `book_only_current_section_pages` 改为 `true` 复测：模板可编译渲染（替换为 `false` 后该参数两值路径都测过，但原版 `true` 分支因依赖坏过滤器无法原样工作）。
3. **npm/node 编译**：不需要；`compile_sass = true` 由 Zola 编译 Sass，JS 与 elasticlunr 直接静态分发。

#### C. 配置与默认值

- `theme.toml:9-10` 与 demo `config.toml:11-12` 重复维护同一对 `book_number_chapters`、`book_only_current_section_pages`（当前一致）。
- 模板直接读 `config.extra.book_number_chapters`（`index.html:61,71`）和 `config.extra.book_only_current_section_pages`（`:66`），**无 `default` 回退**；若站点不把 `extra` 合并进来（例如复制模板而非作为主题启用），布尔值缺失时按 falsy 走未编号与展开分支，行为与文档声明的默认编号不一致。
- **文档、变量名、模板注释三方漂移**：
  - 变量名 `book_only_current_section_pages = true` 字面含义是“只显示当前章的页面”。
  - 模板 `index.html:65` 注释写 `Show pages if book_only_current_section_pages is false OR if this is the current subsection`（这与模板逻辑 `not config.extra...` 一致：false 时全展开所有章页，true 时只展开当前章页）。
  - README:57-63 却写：“By default, the `book` theme will list all the pages in the current section. You can disable that by setting `book_only_current_section_pages` in `extra`” 并给出示例 `book_only_current_section_pages = false`——示例把“关闭显示页面”写成了设 `false`，按模板代码设 `false` 恰恰是**全展开**。用户照 README 配置必然得到相反行为。
- `false` 与 `default`：模板直接判布尔真值，不涉及 `default` 吞 false；`book_only_current_section_pages` 类型为 bool，用户写字符串 `"false"` 时非空字符串在 `not` 下会被当 truthy（TOML 用户写对类型即可，建议校验 `is bool`）。
- **多语言字符串**：`<html lang="en">`（`index.html:2`）、搜索占位 `Search..`（`:105`）、JS 内 `No search results for ...`（`book.js:196`）、`search results for`（`:201`）全硬编码英文，无 `i18n/`/`trans`，无语言切换链接；`extra` 平铺无命名空间前缀（键名自带 `book_` 前缀）。

#### D. 模板架构与文档信息架构

- **左导航树来源**：硬编码两层 `get_section`（`index.html:41-81`）：`get_section(path="_index.md")` → 循环 `index.subsections` → 对每项 `get_section(path=s)` → 循环 `subsection.pages`。不是递归模板（不支持第 3 层嵌套子节），不用 `load_data` 或 `toc` JSON；`subsections` 顺序取决于根 `_index.md` 的 `sort_by`（demo 未给根 `_index.md` 设 `sort_by = "weight"`，只给各章 `_index.md` 设 `sort_by = "weight"` 排章内页面！README:36-38 让用户给章 `_index.md` 设 weight 和 sort_by，根节排序实际依赖 Zola 默认 subsections 排序——默认按 weight 排 section，所以章按 weight 有效，页面靠各章 `sort_by="weight"` 有效）。
- **当前项高亮与作用域 bug**（`index.html:46-58`）：
  - 先 `{% set is_active = false %}`，再在内层 `{% for p in subsection.pages %}` 中 `{% if current_path == p.path %}{% set is_active = true %}{% endif %}`——**内层 `for` 的 `set` 不修改外层变量**（实测 `out/chapter1/page1/index.html` 中章 `<li >` 无 `active` 类，只有当前页 `<li class="active">` 有；访问章落地页 `chapter1/` 时因 `current_path == subsection.path` 在循环外直接命中，章 `<li class="active">` 才生效）。
  - 因此 CSS `_navigation.scss:32` 的 `li.active > a` 在页面处于子页时不会高亮所属章链接，祖先高亮链断裂。
  - 匹配方式全部用 `current_path == path` **精确相等**（`:48,53,69`），没有前缀匹配误伤（`/a` vs `/ab` 安全），但也意味着当前页的 URL 必须与 `page.path` 字符串完全一致。
- **多级折叠与 `<details>`**：不使用 `<details>`，子页 `<ul>` 在 `book_only_current_section_pages = false` 时**始终全部展开**（CSS 没有隐藏子 `ul`，`_navigation.scss:37-39` 只设 `padding-left`），长文档无折叠控制；`= true` 时非当前章的 `<ul>` **根本不渲染**（不是折叠而是服务端裁剪）。整个折叠没有键盘展开控件（连 `<details>` 或按钮都没有）。
- **移动端抽屉**：
  - 开关是 `<div class="menu-icon"><span>×3</span></div>`（`index.html:92-96`）——非 `<button>`，不可 Tab 聚焦，无 `aria-label`、`aria-expanded`、`aria-controls`。

#### E. 搜索

- **方案**：Zola 原生 `elasticlunr`，由 `config.build_search_index` 开关控制（`index.html:97,103,130`），默认 demo 开（`config.toml:5`），README:27-28 建议用户开启。
- **加载时机与索引文件**：在 `</body>` 前用普通 `<script src="...">`（无 `defer`）同步加载 `elasticlunr.min.js` 和硬编码的 `search_index.en.js`（`index.html:131-132`），再加 `book.js`。由于位于 body 末尾不阻塞首屏绘制，但**每页都全量下载并执行 elasticlunr 索引库与索引 JSON**（demo 索引 raw 77 KB，小型站虽不算巨大，大站线性膨胀）。
- **语言与 CJK**：硬编码 `search_index.en.js`——当用户 `default_language = "fr"` 或 `"zh"` 时，Zola 生成的是 `search_index.fr.js` / `search_index.zh.js`，模板引用的 `.en.js` 会 **404**，搜索彻底失效。`elasticlunr` 默认英文 pipeline 带英文词干器（`book.js:43` 显式调用 `elasticlunr.stemmer`），按空格分词与 `.split(". ")` 分句（`book.js:50-53`）对中文、日文、泰文等无空格语言基本无法切词和匹配，没有 CJK 支持。
- **快捷键与键盘导航**：无全局快捷键（无 `/`、Ctrl/Cmd+K），无方向键结果选择、无 Enter 跳转、无 Esc 关闭搜索模式；搜索入口 `<span class="search-icon">🔎</span>`（`index.html:98`）不是按钮、不可键盘聚焦，只靠鼠标 click（`book.js:164`）触发。输入监听 `keyup` + 150ms `debounce`（`book.js:181,211`），不监听 `input` 事件，中文输入法 composition 过程和移动端联想粘贴体验差。
- **当前词缓存 bug**（`book.js:183-200`）：输入清空（`term === ""`）时在 `:189` 提前 `return`，**没有把 `currentTerm` 重置为 `""`**；用户清空后再次输入同一个词，`:183` `if (term === currentTerm)` 判定为未变化而直接返回，结果框不再出现。必须清空后再改输入别的词才会恢复。
- **结果 snippet 与 XSS**：`makeTeaser`（mdbook 移植算法，固定 30 词窗口）把原文子串拼上 `<b>` 后通过 `innerHTML` 插入（`book.js:120-138`），标题也通过 `innerHTML = \`<a href="${item.ref}">${item.doc.title}</a>\`` 注入（`:137`）。0.23.6 生成的索引 `doc` 实测含 `{body, id, title}`（`ref` 为 `"id"`），`body` 已剥 HTML 标签（全文 `<` 计数为 0），正文经 `innerHTML` 的 XSS 风险被大幅压低，但 `item.doc.title`（front matter 标题）和 `item.ref` 未转义拼进 `innerHTML` 仍属于不良的 DOM 注入写法，规范做法是用 `createElement`/`textContent` 构造节点、只给高亮词建 `<b>`/`mark` 元素。另外每次搜索遗留 `console.log(results[i])`（`:208`）。

#### F. 数学

- **无任何 KaTeX/MathJax 支持**：模板无数学脚本/样式引用，`extra` 无数学开关，README 无数学说明。若用户正文写 `$...$` 只按普通文本显示（除非站点自行覆写模板并自托管渲染器）。

#### G. i18n 与 RTL

- 无 `i18n/`、无 `trans`、硬编码英文、`lang="en"` 写死；`get_section` 全部不传 `lang=`（`index.html:41,43`；`page.html:24,27`；`section.html:11,14,40`），多语言站点侧栏与跨章链接会退回默认语言内容。
- CSS 全部使用物理属性 `left`、`padding-left`、`margin-left`、物理 `float`（`_navigation.scss:4,38`、`_header.scss:132`），不支持 RTL。

#### H. 资源处理与性能

- **Sass**：`sass/book.scss` 用 `@use` 引入下划线部分文件（无多余 CSS 碎片），有 `variables.$sidebar-width` 等编译期变量，无 CSS 自定义属性主题切换，无暗色模式（固定浅色 `#fafafa` 侧栏、白底正文）。`_header.scss` 内联了 120 行动画 keyframes  mixin（实际 `.menu-icon` 没加 JS 切换 `icon-click`/`icon-out` 类，动画 mixin 里 `&.icon-click` 分支在 `book.js` 中从未被触发——`book.js` 只切 `.menu` 的类，汉堡图标不会变成 X）。
- **`cachebust` 与 SRI**：本地 `book.css`、`book.js`、`elasticlunr.min.js` 均用 `get_url`（无 `cachebust=true`，`index.html:26,131-134`），无 SRI；无外部 CDN 脚本/字体依赖，全部自托管在 `static/` 或由 Zola 输出。
- **图标与字体**：不用图标字体也不内嵌 SVG，而是用 CSS 画三条 span 横线（菜单图标）+ Unicode 字符 `🔎`（搜索放大镜）+ 文本 `<`/`>` 作前后翻页箭头——零网络开销，但视觉一致性、读屏名称和跨平台 emoji 渲染不稳定（🔎 在不同平台宽度与基线差异大）。字体为系统字体栈（`_document.scss`）。
- **图片与体积**：无图片懒加载/宽高处理；自有 CSS 8.1 KB（gzip 2.45 KB）、自有 JS 223 行 6.6 KB（gzip 2.26 KB），本体很轻；搜索开启后外部库+索引增加约 96 KB raw（gzip 约 11 KB）。
- **渐进增强**：正文、目录页内容、精确匹配链接、章内页列表（默认配置）无 JS 均可点击阅读；移动导航、搜索、菜单折叠完全依赖 JS。

#### I. 安全、可访问性、标准与开源规范

- **严格 CSP**：默认高亮产生大量内联 `style=` 属性（实测 12 页 290 处）；根 `redirect_to` 页和分页第 1 页含内联 `<script>`；JS 中直接写 `$bookContent.style.display = "none"`（`book.js:149,153`）在严格 `style-src` 下同样会被 CSP 拦截（CSSOM 写 style 属性受 CSP 约束）。无内联 `<script>` 主题块本身这点较好。`permalink | safe` 属多余豁免。
- **外链 `rel`**：未设 `target=_blank`，无 tabnabbing 问题；模板自身外链只有用户正文。
- **WCAG 2.2**：
  - 无 skip link；主内容容器是普通 `<div class="page">`（`index.html:90`），**全站无 `<main>` 地标或 `role="main"`**，只有 `<nav role="navigation">`（冗余 role）。
  - 菜单按钮和搜索图标都是不可聚焦 `<div>`/`<span>`，无键盘事件、无 ARIA 属性；搜索结果列表无 `role="listbox"`/`aria-live` 状态播报（结果数量更新写在 `.search-results__header` 普通 div 里）。
  - `<input id="search">` **无 `<label>` 也无 `aria-label`**（`index.html:105` 只有 placeholder `Search..`），placeholder 不能替代标签。
  - 前后翻页 `<a>` 文本是裸 `<`/`>`，无可访问名称。
  - 颜色对比良好（侧栏文字 `#364149` 在 `#fafafa` 上 10.01:1，激活链接 `#0053bc` 在 `#fafafa` 上 6.79:1）；图标 50×50 目标尺寸达标。
  - `_header.scss` 的动画无 `prefers-reduced-motion` 降级。
- **SEO**：只有 `<title>` 和 meta description（`index.html:10-19`），**无 canonical、无 OG、无 JSON-LD、无 feed `<link>` 标签、无 favicon `<link>`**（即使输出 favicon 文件也没有声明）；无自定义 404。

#### J. CI/CD、文档与部署

- **CI**：`.github/workflows/docs.yml`：
  - 仅在 `push` 到 `master` 时运行（无 `pull_request`、无定时构建）——这解释了为何引入 `filter` 过滤器的破坏性改动可以进入 master（若 PR 阶段无构建门禁，直到 push 后才在部署工作流里暴露或部署失败）。
  - 权限与 Pages 新流程规范：`permissions` 显式最小化并含 `pages: write`、`id-token: write`（`:7-10`），`concurrency` 防并发部署（`:12-14`），使用 GitHub Pages artifact + `actions/deploy-pages@v4`（`:28-37`）。
  - Action 固定混合：`getzola/github-pages@06675524...` 固定了完整 commit SHA（好实践，`:24`），但 `actions/checkout@v6.0.1` 与 `actions/deploy-pages@v4` 仍用 tag。
  - 构建版本硬编码 `zola_version: v0.22.0`（`:26`），与 `theme.toml` 声明的 `min_version = "0.17.0"` 不一致，也无多版本矩阵；无 Lighthouse/axe/HTML 校验/链接检查；无 release 打包配置（对 Zola 主题以 git submodule/clone 方式消费来说，仓库根目录的 demo `content/` 不会被当作站点内容编译——Zola 只取主题目录下的 `templates/`、`sass/`、`static/`，所以 demo 无需靠 release 排除；真正需要注意的反而是 `templates/` 里多余模板文件会被 Zola 预加载）。
- **文档**：README 63 行，简短但存在关键错误：`book_only_current_section_pages` 说明写反（见 C），未提搜索的语言限制与配置 `build_search_index` 后默认 `.en` 文件名问题，未提 Zola 0.22/0.23 迁移，示例内容只覆盖两层章页（5 章中有 2 章无子页用于测试空章分支——demo 结构对测试空章是有意设计的，`content/chapter4/_index.md` 和 `chapter5/_index.md` 有价值）。
- **部署**：GitHub Pages 项目子路径 `https://getzola.github.io/book/`。模板链接全用 `permalink` 或 `get_url(path="...")`，子路径兼容良好；`book.js` 搜索跳转用 `item.ref`（即索引里的 URL）也带完整 base 路径。无 Netlify/Vercel 配置文件。
---
### just-the-docs

（详细 A–J 行号证据见源报告 `C:\Users\ykla\AppData\Local\Temp\sep-audit-20261230\agent-reports/theme-group2/report.md`，要点已在上方总表与借鉴清单给出。）

## 逐主题详审（组2）：4. `zola_easydocs_theme`

源码 commit：`542f6999c479782dc78c54bc7da033dc8ab9ca94`（2026-09-05，Merge PR #36 “zola-0.23”）
一句话定位：四款中最接近现代轻量文档主题的一款（原生 checkbox 左树可免 JS 展开、当前分支服务端预展开、`cachebust` 与 `defer`、内嵌小图标字体、三级配置开关），但左树只支持两层且点分组标签不能进章首页，Tera 测试缺 `pat=` 导致 0.23.6 开箱构建失败，无页内右侧大纲（页内 TOC 塞在左栏里且数错层级），i18n/RTL/数学全缺，内联脚本与 innerHTML 搜索写法对严格 CSP 和安全不友好。

#### A. 基本事实与兼容性

- **许可证**：MIT（`LICENSE` Copyright (c) 2021 Roman Soldatenkov；`theme.toml:3`）。**两项第三方资产许可需单独注意**：
  1. `sass/fabric-icons-inline.scss:1-7` 内嵌了 base64 字体，注释声明其内容受 `https://aka.ms/fabric-assets-license`（Office UI Fabric 图标资产许可证）约束——这不是 MIT，仓库 `LICENSE` 没有附带该许可证全文，只有外链 URL。字体经 base64 编译进 `main.css`，再分发 CSS 即再分发字体文件，须核对 Fabric Assets License 对再分发的要求并随包附上许可证文本。
  2. `static/js.js:230` 注明复制按钮代码来自 Aaron Luna 的博客文章（`README.md:52` 再次致谢），注释只给博客 URL，**没有明确的许可证声明**——博客源码默认保留所有权利（除非文章或代码仓库另附开源许可），把这段约 60 行的复制按钮代码直接搬进 BSD-2-Clause 项目存在版权授权不明风险（zola-sep 已有自己的 `copy-code.js`，不要抄这段）。
- **`theme.toml` 与画廊规范**：`name = "EasyDocs"`（`theme.toml:1`，首字母大写，而仓库/目录名为 `zola_easydocs_theme`；Zola 画廊子模块目录命名与 `name` 一致性检查可能踩坑，使用者 `theme = "..."` 填的是目录名而非 `EasyDocs`），有 `min_version = "0.21.0"`（`:5`）、`demo = "https://zola-easydocs-theme.pages.dev"`（`:6`）、`[author]`；有 `screenshot.png`（150,967 B）；**没有 `[extra]` 默认配置表**（所有 extra 默认值只写在 demo `config.toml` 里，与 README:43 的“缺省行为与 starter config 默认值一致”承诺不完全相符，见 C）；无 `tags`。
  - `min_version = "0.21.0"` 与 README 自相矛盾：README:16-38 专门写了“Zola v0.22 update”说明配置已破坏向后兼容（`highlight_code` 移到 `[markdown.highlighting]`），demo `config.toml:8-9` 也用了 0.22 的新表结构，那么最低支持版本至少应是 `0.22`（甚至本次模板改动面向 0.23，见 PR 标题），却标 `0.21.0`；且模板在 0.23.6 直接语法报错。

#### B. 实际构建测试

1. **未修改原样构建**：退出码 **1**，墙钟 **3,280 ms**。精确报错：
   ```
   ERROR error: Found `.` but expected =.
     --> index.html:72:79
      72 | {% if current_path_safe is starting_with(subsection.path) %}checked{% endif %}/>
        |                                ^
   配置文件 `config.toml` 在 0.23.6 **完全解析通过**（未使用旧 `highlight_code` 或 `generate_feed`），失败仅在模板 Tera 测试参数语法。README 和 `theme.toml` 均未警告这一点。
2. **临时副本最小适配后构建**：
   - `templates/index.html:72` 改为 `current_path_safe is starting_with(pat=subsection.path)` 后重试：配置解析通过，但**正文内容模板化失败**：demo `content/templates/overview.md` 是从旧版 Zola 英文文档原样复制的教程，正文中包含未包裹 `{% raw %}` 的 Jinja 注释式写法 `{{/* get_url(path="css/app.css") */}}`（约 135–160 行）和 `{{ response }}` 等，被 Zola 当 Tera 表达式解析报 `Found '/' but expected ...`；跳过该文件后 `content/content/section.md` 又有示例 `{% for post in section.pages %}` 报 `Variable 'section' is not defined`（页上下文无 `section` 变量）。
   - 尝试配置 `skip_content_templating = true` 报类型错误：`invalid type: boolean true, expected a sequence`（0.23.6 要求 glob 数组）。
   - 先写 `["templates/**"]` 没跳过 `content/content/section.md`（`skip_content_templating` 的 glob 相对于 `content/` 目录匹配，嵌套目录 `content/content/` 对应的是 `content/**`），最终用 `skip_content_templating = ["**/*"]` 后构建通过（代价是 demo 正文里的 Tera 示例不再求值，正适合教程类文档，但不验证 shortcode/组件在 demo 中的渲染）。
   - **最终结果**：退出码 **0**；干净计时墙钟 **734 ms**（Zola 自报 661 ms）；`Creating 34 pages (0 orphan) and 5 sections`；HTML **42 个**（34 页 + 5 章页 + 根 `index.html` + 自定义 `404.html` 共 41 个主题渲染页，外加 `aliases` 生成的 Zola 内置跳转 HTML `documentation/templates/rss/index.html` 1 个）。

#### C. 配置与默认值

- **默认值只散落在 demo `config.toml` 与模板分支里，`theme.toml` 完全无 `[extra]`**：
  - demo `config.toml:12-26` 设置 `logo`（绝对 URL `https://.../logo.svg`）、`release`（GitHub API URL `https://api.github.com/repos/getzola/zola/releases/latest`——注意 demo 显示的是 **Zola 本体的最新 release 号**，放在 EasyDocs 文档站 logo 下方很容易误导访客以为是主题版本号）、`favicon`（外链 `https://www.getzola.org/favicon.ico`）、`easydocs_logo_always_clickable = false`、`easydocs_uglyurls = false`、`easydocs_heading_threshold = 5`。
  - 若用户只写 `theme = "..."` 而不复制这些 `extra` 配置：模板回退为无 logo 时显示 `<h1>{{ config.title }}</h1>`（`index.html:56-58`）——这与 README:43 “未提供时与 starter config 默认行为相同”的承诺不符（starter 默认有图 logo，未配置时却变成文字标题）；同时不显示 favicon、不显示 release（这两点无配置时反而是安全的）。建议把键的默认值收进 `theme.toml [extra]` 并用 `default` 对齐模板回退（zola-sep 的 `sep-defaults` 模式正是正解）。
- **0 与 undefined 混淆的明确自白**：`index.html:99-105` 用 `{% if not config.extra.easydocs_heading_threshold %}{% set _threshold = 5 %}` 处理默认值，注释原话：“Undefined or 0 unable to find a way to differentiate between 0 and undefined.” 因为把判断写成了 `not value`，**用户显式设 `easydocs_heading_threshold = 0` 会被吞成 5**。在 0.23.6 用 `{% if config.extra.easydocs_heading_threshold is not defined %}` 就能区分，或直接把 5 写进 `theme.toml` 用 `| default(value=5)`（已实测 `default` 不会吞 `false`，`0` 在数值 default 下亦正常，只有 `not` 会混）。
- **布尔开关命名空间**：键名自带 `easydocs_` 前缀平铺在 `extra` 下，没嵌套在 `[extra.easydocs]`；`easydocs_logo_always_clickable`（`:48` `not config.extra.easydocs_logo_always_clickable`）和 `easydocs_uglyurls`（`:34` `if not config.extra.easydocs_uglyurls`）用 `not` 判断 falsy，对标准 TOML bool 用户行为正确（`false` 不会被 `default` 吃掉的问题不存在，因为没用 `default`）。

#### D. 模板架构与文档信息架构

- **左导航树构建与层数**（`index.html:66-130`）：
  - 从 `get_section(path="_index.md")` 取根节 → 循环一级 `subsections`（每个 `get_section` 取章）→ 渲染 checkbox+label → `<ul class="subtree">` 循环 `subsection.pages`。
  - **只支持两层**：章的**子节（subsections）完全不出现在侧栏里**，只列章直属的 `pages`；对于把子页组织成二级目录的文档库，三级及以下页面只能从章落地页列表点进去，侧栏里永远看不到。`section.html` 与 `sec_toc_2_level.html` 也只展开两层子节/页列表。
  - **分组本身不可点击跳转**：分组标题是纯 `<label class="tree-toggle-label" for="...">{{ subsection.title }}</label>`（`index.html:73-74`），**没有指向 `subsection.permalink` 的 `<a>`**——用户点击章标题只能展开/折叠复选框，无法通过侧栏直接进入该章的 `_index.md` 章首页！demo 里章首页 `_index.md` 常是概述页，用户很难到达。
- **当前项高亮与祖先展开**：
  - 当前页 `<li>` 用精确相等 `current_path_safe == page.path`（`index.html:78`）加 `class="active"`，CSS `.active a { font-weight: bold }`（`main.scss:282-284`）仅加粗文字，没有颜色或左侧指示条，也没有 `aria-current="page"`。
  - 当前分支自动展开：在 checkbox 上服务端判断 `{% if current_path_safe is starting_with(subsection.path) %}checked{% endif %}`（`index.html:72`）。这是**前缀匹配**：由于 `subsection.path` 在 Zola 中带尾斜杠（如 `/content/`、`/deployment/`），兄弟节 `/content/` 与 `/content-extra/` 通常不会互撞（尾斜杠起到了边界作用），但若 `current_path` 遇到非规范路径或自定义 `path` 无尾斜杠，前缀匹配仍有误命中风险；规范写法是像 zola-sep 那样 trim 尾斜杠后加 `/` 比较并单独处理精确相等（见 zola-sep `components/sidebar.html:23-25`）。注意这里的 `checked` 只能展开**当前页所在章**；其他章保持未勾选（服务端初始收起）。
- **多级折叠实现（纯 CSS checkbox hack，非 `<details>`）**：
  - 结构：`<input class="tree-toggle" type="checkbox" id="{{ subsection.title | slugify }}">` + `<label ... for="...">` + 紧跟的 `<ul class="subtree">`（`index.html:71-76`）。CSS 用 `.tree-toggle:checked + .tree-toggle-label + .subtree` 选择器播放 `slideIn`/`slideOut` 动画（`main.scss:252-262`）。

#### E. 搜索

- **方案**：原生 elasticlunr，`build_search_index` 控制（`index.html:137,163`），开关判断比 book 和 JTD 一致：搜索框 HTML 和底部 JS 引用**同用一个 `config.build_search_index` 条件**，关掉索引就不会请求不存在的索引 JS（这一点优于 book 的开关分散，与 JTD 形成鲜明对比）。
- **加载与语言索引**：JS 放在页面底部并全部带 **`defer`**（`index.html:164-168`）和 **`cachebust=true`**——不阻塞首屏解析、脚本间执行顺序可靠（`elasticlunr` → 索引 → `js.js`），资源缓存更新友好，这几点是四款里做得最规范的。索引路径写 `'search_index.' ~ lang ~ '.js'`（`:165`），利用 Zola 上下文 `lang` 变量按当前页语言选择索引文件（优于 book 写死 `.en.js`）；但**没有检查该语言是否真的开启了搜索索引生成**，如果站点 `default_language = "en"` 且加了一个未启用搜索索引的语言（Zola 语言配置中未开 search），该语言页面仍会渲染搜索框并请求不存在的 `search_index.<lang>.js` 导致 404。`js.js` 加载后 `initSearch` 在 DOMContentLoaded 才初始化（`js.js:207-213`），`defer` 脚本执行时 readyState 为 `interactive` 走注册分支，顺序正常。
- **快捷键与键盘可达**：无全局快捷键（无 `/` 或 Ctrl/Cmd+K），无 Esc 关闭搜索模式，无结果上下键导航、无 Enter 选择（结果链接本身可 Tab 聚焦后回车，但在动态列表与焦点保持上未优化）；搜索触发图标是 **`<span id="search-ico" class="ms-Icon--Search"></span>`**（`index.html:139`）——无 `role="button"`、无 `tabindex`、无 `aria-label`、**键盘完全无法打开搜索**。搜索框 `<input id="search">` 无 `<label>`、无 `aria-label`（只有 placeholder）。搜索模式通过切换 `#wrap` 的 `style.display = "none"`（`js.js:141,145`）隐藏正文，严格 CSP `style-src` 下 JS 写 style 属性可能被拦。搜索打开后点击关闭按钮（同一个 span）恢复正文，没有“点结果后自动收起”之外的焦点归还管理。
- **结果 snippet 与 XSS**：与 book 一样借用了 mdBook 的 `makeTeaser`（`js.js:18-124`，同样带 **MPL-2.0 许可证来源问题**——即使主题标 MIT，复制此函数代码同样有许可边界问题）。`MAX_ITEMS = 100`（`js.js:162`）比 book 的 10 条宽松很多（容易一次性插入大量 DOM）。`formatSearchResultItem`（`:126-132`）用 `li.innerHTML = \`<a href="${item.ref}">${item.doc.title}</a>\`` 加 `teaser` 拼接字符串插入——同 book 的 DOM XSS 写法隐患。`elasticlunr.stemmer` 英文词干器对 CJK 不适用；正文里还因 anchor-link 模板带 `&nbsp;` 和私用区图标字符，实测索引 `body` 里混入了 `"&nbsp;\ue732"` 字符串（在生成的 `search_index.en.js` 首条文档 body 中亲眼所见），污染正文词元（如 `headings\ue732` 连成一个 token），降低搜索命中率。

#### F. 数学

- **无数学支持**：无 KaTeX/MathJax、无 CDN 或自托管脚本、无定界符处理、README 与 `extra` 无数学配置。需要公式只能用户自己扩展模板。

#### G. i18n 与 RTL

- `<html>` **连 `lang` 属性都没有**（`index.html:2` 输出 `<html>`，实测全部 41 个主题渲染页均无 `html lang`，WCAG 3.1.1 页面语言缺失，屏幕阅读器无法正确切换中英文发音规则）；无 `i18n/`、无 `trans`、无语言切换链接；`get_section` 不传 `lang`。
- CSS 全用物理属性：`left`、`right`、`margin-left`、`margin-right`、`border-left`、`text-align: right`（`main.scss:122,124,140,145,174,288,289,349,353` 等），搜索输入框 `text-align: left`、`border-left`（`_search.scss:12-13,15`）——**RTL 完全不适配**（连文本对齐都写死靠左）。

#### H. 资源处理与性能

- **Sass 与变量**：`sass/main.scss` 用 `@import "variables"`、`@import "fabric-icons-inline"`、`@import "search"`（第 1,410,411 行）；因 `fabric-icons-inline.scss` 非下划线前缀，既被打包进 `main.css`（字体 base64 内嵌其中，实测确认 `main.css` 含 `data:application/octet-stream;base64`），又被 Zola 单独编译出一份多余的 `fabric-icons-inline.css` 放在输出根目录（白增静态文件）。样式变量在 `_variables.scss`（背景 `#f9f9f9`、颜色 `#222`、链接色、字体等 21 行），改主题需改 SCSS 重编译，无 CSS 自定义属性与暗色模式。`blockquote.markdown-alert-*` 五色提示块（`main.scss:355-408`）适配了 GitHub Alerts 类名与 emoji `::before` 前缀——配色在浅色底上对比度均达标（实测 note 5.70:1、tip 5.83:1），但硬编码英文 emoji+文字（Note/Tip/Warning 等）不支持中文界面，且 Zola 本身有原生 GitHub alerts 渲染配置可配合。
- **`cachebust` 与 SRI**：本地 `main.css`、`js.js`、`search_index.<lang>.js` 全部加 `cachebust=true`（`index.html:5,165,168`），四款中唯一对本地资源系统使用 `cachebust` 的主题；但没有用 SRI（`get_hash` 生成 `integrity`），不过全是同源静态资源，配合 CSP `script-src 'self'` 已能满足基本安全模型（无需 SRI）。`elasticlunr.min.js`（`:164`）反而没加 `cachebust`（第三方固定版本可不缓存刷新）。外部 favicon 默认配置指向 `www.getzola.org`（外链图标，跨域泄露 Referer）。
- **图标字体策略**：内嵌约 4KB base64 的 `FabricMDL2Icons` 字体（只含少量图标子集，体积小、不依赖网络），用私用区 Unicode 码点（`\E970`、`\E700`、`\E8C8` 等）绘制菜单、关闭、复制、链接箭头图标。缺点明显：① 私用区字符对屏幕阅读器无意义（复制按钮用 `innerHTML = "&#xE8C8;"` 注入，没有 `aria-label`，读屏会读“私有区字符”或空白）；② 依赖 CSS `font-family` 在特定元素生效——例如锚点链接 `.anchor` 只在 `h2:hover .anchor`（`main.scss:58-63`）里设置了 `font-family: 'FabricMDL2Icons'`，未悬停或非 h2/h3/h4 标题下的锚点状态字体不对，可能显示成豆腐块/怪字符（实测 `h2` 锚点文本为 `&#xE732;`）。对比之下 zola-sep 用内联 SVG 无字体依赖，方案更现代。

#### I. 安全、可访问性、标准与开源规范

- **严格 CSP**：严重不兼容：
  - `index.html:20-30` 内联 `<script>` 块（只要配置了 `extra.release` 就输出，而 demo `config.toml:13` 默认就配了！）；
  - `index.html:64` 按钮内联 `onclick="burger()"`；
  - `config.toml` 未设 `style="class"`，语法高亮默认产生大量内联 `style=`（实测 42 页共 1,126 处）；
  - JS 修改 `element.style.display`（`js.js:141,145,179,221-225`）在严格 `style-src` 下受限制。
  - 要达到无 `unsafe-inline` CSP，需要把 release fetch 外置成 JS 文件、把 `onclick` 改成事件监听、开启 class 高亮并把 `style.display` 切换改成 class 切换（CSS 类规则本身在 CSP 中是允许的）。
- **注入与 `| safe` 审计**：
  - `release` fetch 回调把远端 GitHub API 返回的 `data.name` 和 `data.html_url` 直接拼进 `release.innerHTML = \`<a href='${html_url}'>${release_name}</a>\``（`index.html:28`）——远端数据未转义插入 HTML，且依赖浏览器把 `id="release"` 元素映射成全局变量 `window.release`（依赖命名元素全局这一脆弱隐式特性）。此外每次打开任何页面都向 `api.github.com` 发请求（泄露访客 IP 给 GitHub、受 API 匿名速率限制 60 次/小时/IP、离线环境 fetch 失败产生未捕获 Promise rejection 报错且徽章空白）。正确做法是在构建期把版本写进静态配置或预生成 JSON/片段，不要在客户端每页 fetch 远端 API。
  - `index.html:21` `fetch('{{ config.extra.release | safe }}')`：把配置字符串用 `| safe` 直接插进单引号 JS 字符串字面量，若 URL 含 `'` 可直接逃逸 JS 上下文（应用 `| json_encode` 输出安全 JS 字符串字面量）。`_logo | safe`、`_favicon | safe`、`permalink | safe` 放在 HTML 属性里也是多余的自动转义豁免。
  - 搜索 `innerHTML` 拼接（见 E）应避免；`templates/anchor-link.html:1` 用 `&nbsp;<a class="anchor" href="#{{ id }}">&#xE732;</a>` 输出（`href` 自动转义 `id` 正常，但 `&nbsp;` 进入标题文本和搜索索引，且无 `aria-label`）。
  - 外链 `rel`：实测正文外链是 `<a rel="external" href="...">`（无 `target="_blank"`，无 tabnabbing 风险）；favicon/logo 允许 `http` 开头字符串直接输出未走 `get_url`（`:9,45`），配置为相对路径时用 `get_url` 正常。

#### J. CI/CD、文档与部署

- **CI/CD**：**没有任何 CI 工作流**（无 `.github/` 目录）。demo 部署在 Cloudflare Pages（`demo = "https://zola-easydocs-theme.pages.dev"`，`config.toml:1` `base_url` 与之同源一致），但仓库里**没有 `wrangler.toml`、GitHub Action、CI 构建配置**来锁定 Cloudflare 构建所用的 Zola 版本或跑构建验证——这也是模板引入 Tera 语法错误后没被发现的原因之一。README:14 在讲部署时外链了另一个个人站点仓库的工作流例子（`o365hq.com` 的 Azure 工作流，含拼写检查与链接检查两步——**思路值得借鉴，但链接指向别人的私有部署仓库而非本仓库可用的配置**）以及另一个主题仓库 `zola_docsascode_theme` 的 Dockerfile（交叉引用兄弟项目文件而非本仓库内提供）。无 release 打包步骤。
- **文档与安装模式**：
  - README 只有 52 行：核心安装建议是**“Fork 这个仓库并替换 `content/` 里的 demo 内容”**（`README.md:11`），甚至说 `theme.toml`、screenshot 和 README 都可以删掉。这是把主题当网站模板 fork 的思路，**放弃了 Zola 主题机制带来的独立升级能力**——用户 fork 后目录仍是主题模板而非主题引用，`git pull` 升级会与用户自己的文档改动混杂；正确文档应优先教 `themes/` 下 clone/submodule + `config.toml` 设 `theme`（README:12 第二段才顺带提了一句 Zola 官方主题安装文档链接）。
  - 配置文档列出 3 个选项（`easydocs_logo_always_clickable`、`easydocs_uglyurls`、`easydocs_heading_threshold`，README:45-47），但 `theme.toml` 无 `[extra]` 默认表、`logo`/`release`/`favicon` 只在 README:12 文字里口头提到；README 没有专讲搜索（搜索配置只在 demo `content/content/search.md` 里且是复制 Zola 旧文档，其中 `content/content/multilingual.md:12-18` 还在教旧语法 `languages = [{code = "fr", feed = true}, {code = "fr", search = true}]` 重复 `fr` 项并写 `feed = true`/`search = true`，对 0.23 已过时）。
  - demo `content/` 覆盖较广（安装、配置、模板、部署到 GitHub/GitLab/Netlify/Vercel 等平台说明，共 34 页 5 个一级分组），但作为**Zola 官方文档的翻译搬运/拷贝**而来，与 EasyDocs 主题自身特性的对应说明混在一起（例如侧栏只支持两层这件事没有任何说明；`content/content/table-of-contents.md:12-31` 教的示例代码片段仍是两层 `h1.permalink` 循环，与主题实际左栏 TOC 行为不一致）。
