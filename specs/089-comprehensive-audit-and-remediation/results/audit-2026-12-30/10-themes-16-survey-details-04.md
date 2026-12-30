## 逐主题详审（组4）：3. deep-thought 审计

目录：`themes-src/deep-thought/`，commit `b1f5027acfaed6ed044d21f9b2a7867951ba901e`。4 款中维护时间最新、明确迁移到 Zola 0.23 和 Tera 2 的主题。

#### A. 许可证与 Zola 版本兼容性

- **许可证**：MIT，`Copyright (c) 2020 Ratan Kulshreshtha`（`LICENSE:1-3`），`theme.toml:3` 一致。MIT 代码可被 BSD-2-Clause 项目吸收，但必须保留版权和 MIT 许可声明。
- **捆绑第三方代码**：`sass/bulma/` 是 **Bulma 1.0.4**，MIT 许可，仓库附带了 `sass/bulma/LICENSE`（`sass/bulma/README.md:3`）。如果把 Bulma Sass 或补丁文件引入 BSD-2 项目，必须一并保留 Bulma 的 MIT 文件与许可；只借鉴 vendoring 脚本思路则无需引入 Bulma。
- **未标出处的 mdBook 代码**：`static/js/site.js:18-109` 的 `makeTeaser` 与 docsascode/MATbook 的 mdBook 摘录同源（相同权重常量 40/2/8、滑动窗口、`elasticlunr.stemmer` 循环），但 deep-thought 删掉了来源注释。文件里只挂 MIT LICENSE 不能自动洗掉上游 mdBook 的 MPL-2.0 许可。`zola-sep` 应自行实现摘要高亮或继续用自己已有的检索结果摘要逻辑，避免复制这约 90 行代码。
- **`min_version` 与模板代差**：`theme.toml:6` 为 `0.23.0`，README 明确要求 Zola 0.23+（`README.md:120-155`）。模板使用 `{% component %}` / `{% endcomponent %}`（`templates/components.html:2-27`、`templates/macros.html:1,204,230` 等），正文调用使用 `{{<dt.social_links ... />}}` 和 `{% <katex block={true}> %}`（`templates/index.html:14`、`templates/macros.html`、demo 内容）。`{% import %}` 和短代码在主题内已清零。配置文件正确使用 `generate_feeds`、`feed_filenames`、`[markdown.highlighting]`、`[languages.fr]` 表和 taxonomy `feed = true`（`config.toml:32-37,58-61,87-89,136-145`）。
- **旧依赖/语法残留**：主题 JS 仍是 ES5 风格与全局函数（`var`、隐式全局 `b`/`i`，`static/js/site.js` 和 `templates/page.html:179`），不是语法错误，但难以模块化和严格检查。`config.toml` 顶部仍是旧版注释，如 `feed_filename` 单数说明文字残留（`config.toml:34-35` 已改成 `feed_filenames` 值，但注释个别处仍写单数；第 134 行注释写 `generate_feed`/`feed_filename` 旧名），属于注释未完全同步，不影响解析。

#### B. 实际构建测试

- **原样构建**：`zola --root <copy> build --output-dir <copy>/out`，退出码 **0**，墙钟 **8.256s**，Zola 自报 `Done in 8.0s`，`Creating 17 pages (0 orphan) and 2 sections`。
- **产物规模**：`out/` 共 **81** 个文件，其中 **47** 个 `.html`；总原始大小 **3,138,777 B**（约 3.00 MiB）。本地 CSS 只有 `deep-thought.css` 一个文件：**698,808 B**（gzip **66,412 B**）。本地 JS 共 **637,957 B**（gzip 合计 **32,761 B**），明细为：
  - `search_index.en.js`：**609,919 B**（gzip 24,372 B）——Zola elasticlunr 搜索索引，占本地 JS 字节数 95.6%；
  - `elasticlunr.min.js`：18,062 B（gzip 5,528 B）；
  - `js/site.js`：9,976 B（gzip 2,861 B）。
- **npm 依赖说明**：仓库已提交打补丁后的 Bulma 1.0.4 Sass，无需 npm 预构建即可直接由 Zola `compile_sass` 编译（8 秒构建耗时的大头之一正是全量 Bulma Sass 编译与 demo 大代码块高亮）。`scripts/vendor-bulma.mjs` 只是维护者更新 Bulma 时运行的工具，默认装到临时目录后拷入 `sass/bulma/`，使用者不需要跑它。构建慢并不来自外部 npm 下载，而是纯 Sass 编译和静态渲染。
- **每页实际外部资源负担**：抽查产物 `docs/basic-markdown-syntax/index.html`，共 **13 个 `<script src>`**（10 个外部 + 3 个本地）和 **6 个 `<link rel="stylesheet">`**，此外 Sass 内还有 Google Fonts CSS `@import`：
  - 外部脚本：Google Analytics `gtag.js`、KaTeX 0.15.1 的 `katex.min.js`、`mathtex-script-type.min.js`、`auto-render.min.js`（3 个），jQuery 3.6.0 + Galleria 核心 + Galleria folio 主题（3 个），Mermaid 8.13.5，chart.xkcd 1.1.13，Mapbox GL 2.6.1。
  - 外部样式：Galleria folio CSS、Mapbox CSS、Academicons 1.9.1 CSS、Font Awesome 6.2.0 CSS、本地 `deep-thought.css`、KaTeX 0.15.1 CSS，再加 `@import` 的 Google Fonts Jost CSS。
  - 原因不是默认所有用户都必须开这些，而是 demo `config.toml:156-161,217` 把 `katex`、`chart`、`mermaid`、`galleria`、`mapbox` 全设为 `enabled = true`，模板只按全局配置开关判断、不按当前页是否使用组件判断，于是首页、文档页、404 页全都拉取同一整套库。

#### C. 配置与默认值模式、元数据

- **`theme.toml` 默认值**：`theme.toml:10-11` 只有空 `[extra]`，真实默认配置全部躺在 demo `config.toml:155-218`。模板深层链式读取除 `favicon` 外还有 `galleria.enabled`（`base.html:27`）、`mapbox.enabled`（`:31`）、`analytics.google`（`:49`）、`katex.enabled`/`auto_render`（`:62,67`）、`chart.enabled`/`mermaid.enabled`（`:211,214`）、`mapbox.enabled`（`:217`）等。用户删掉其中任一张中间表就可能构建失败。相比之下 README 只写了“extra 参数见下表”，没有提供防缺键的最小可运行配置。
- **`default` 与可选链**：作者已经意识到 Tera 2 对 undefined 更严格，在 README 写了用 `a?.b` 或 `a or b`（`README.md:153`），也在分页用了 `paginator?.previous`（`base.html:140`）和 `mastodon_server | default(value='mastodon.social')`（`templates/macros.html:75`）。但主模板的大量 `config.extra.<table>.<key>` 并没有贯彻可选链，导致上面最小配置失败。布尔配置如 `if config.extra.katex.enabled` 对 `false` 判断正常；问题不在 `default` 吞 `false`（§1.4 已证伪），而在配置表缺失时直接报错。
- **front matter 开关**：页面 `[extra]` 支持 `toc = true`（`templates/page.html:40`）和 `comments = false`（`:141`）以及 `disqus_identifier`（`:205`），示例见 `content/docs/config-options.md:10-13`、`content/docs/extended-components/index.md:11-16`。分区有 `sort_by` 与 `paginate_by`（`config.toml:58-61`），但没有统一的逐页权重/大纲层级范围配置，TOC 只有布尔开关。
- **`load_data` 与配置文件数据**：模板不使用 `load_data`，导航数据直接来自 `config.extra.navbar_items`（`config.toml:163-171`、`templates/base.html:86-94`），用字符串 `$BASE_URL` 占位再 `replace` 成 `config.base_url`。导航数据放 `config.extra` 优点是集中且支持按 `item.code` 匹配语言；缺点是数组不能随语言文件分散维护，也不能引用内容页面的 `title` 自动同步。没有数据文件公开泄漏问题（因为没有数据文件）。
- **文档元信息**：
  - 作者显示的是**全站唯一字符串** `config.extra.author.name`（`page.html:19`、`section.html:35` 传入组件），不读 `page.authors` 也不读页面级 `extra.author`；多作者文章或不同文章不同作者无法表达。

#### D. 文档/书籍导航与正文体验

- **左侧/站点目录**：**没有左栏文档树**。全站只有顶栏 `navbar`（`base.html:74-108`），菜单项由用户手写 `config.extra.navbar_items` 数组；当前项激活由 JS 用 `location.href.includes(el.getAttribute("href"))` 做子串匹配（`static/js/site.js:187-192`），既依赖 JS 才加 `.is-active`，又容易把 `/posts` 匹配到 `/posts-xxx`，首页根 URL 更是每页都子串命中、靠循环顺序后写覆盖先写。`section.html` 把当前分区页面渲染成博客卡片列表（`section.html:19-63`），不列出 `section.subsections`（子分区内容不会出现在卡片列表里），所以多级 `docs/` 目录结构在导航上被压扁。
- **页内右侧 TOC**：`page.extra.toc` 为真时在右侧渲染 sticky `<aside class="menu">`（`templates/page.html:40-66`），只支持两层（`page.toc` 一层 + `h1.children` 一层），链接有 `id="link-{{id}}"`，首项默认 `is-active`。内联滚动监听脚本（`page.html:155-199`）问题不少：
  - 最后一项的“下一个位置”取 `document.querySelectorAll("section.section").item(1)`（`:168-170`），硬编码假设页面 DOM 里第二个 `section.section` 是分页区；没有分页区时 `item(1)` 为 `null`，`next.getBoundingClientRect()` 在滚动回调里抛 TypeError。
  - `for (b = true, i = 0; ...)`（`:179`）未声明 `b`/`i`，污染全局 window 属性。
  - 这是未加 hash 的内联 `<script>`，与严格 CSP 冲突；且用 `getBoundingClientRect()` 每滚动帧遍历所有标题，不如 `zola-sep` 现有的 IntersectionObserver 方案。
- **上一页/下一页**：`templates/page.html:74-138` 把 6 个旧新关系字段 `later/earlier/heavier/lighter/higher/lower` 全写在一个 `<nav class="level">` 里。由于 Zola 0.23 只产生 `lower` 和 `higher`，前 4 个分支是永不触发的死代码；对中间位置的文章实际会输出两个按钮（`higher` 分支带左箭头标题、`lower` 分支标题加右箭头，`:114-131`）。箭头方向隐含“时间流/左右阅读”假设：当 section 按 weight 升序时，`higher` 是 weight 更大的下一篇却配左箭头放左位，`lower` 是上一篇却配右箭头放右位，视觉上完全反了（探针 `basic-markdown-syntax` 只渲染出一个带右箭头的下一篇链接，跨章目录也不连续）。两者都是同分区兄弟，跨 section 无衔接；section `sort_by` 未设时 `lower`/`higher` 为空（Zola 源码行为，见 §1.4 第 8 条）。

#### E. 搜索

- **方案与加载成本**：Zola 自带 elasticlunr（`config.toml:65` 开索引，`base.html:220` 全站加载 `elasticlunr.min.js`）。搜索框是页面内 Bulma `.modal`（`base.html:117-135`），点击顶栏放大镜图标打开。
  - 最大问题是**所有页面无条件加载搜索索引**（`base.html:221` 的 `search_index.<lang>.js` 在 demo 下为 610 KB 原始/24 KB gzip），哪怕用户从不搜索。
  - **事件监听器累积 bug**：`documentReadyCallback` 给输入框注册了一个 keyup 监听，回调里调用 `search()`（`static/js/site.js:213-215`）；而 `search()` 每次被调用都重新 `elasticlunr.Index.load(window.searchIndex)`（`:141`）并**再次给同一个 `$searchInput` 添加一个新的 keyup 监听器**（`:143-170`）。随着按键次数增加，监听器数量滚雪球增长，每次触发还可能多次同步重建索引对象，大站点输入时会造成严重主线程卡顿。对比 MATbook `static/book.js:179` 只在初始化时 load 一次索引，deep-thought 这是明确实现错误。
- **语言隔离与 CJK**：索引 URL 用 `search_index.{{ lang }}.js`（`base.html:221`）是正确方向；对非英文语言提供了 `other_lang_search_js` block 让用户在子主题里补加载 stemmer 脚本（`base.html:222-225`，`README.md:307-324`）。这是可借鉴的“非默认语言搜索扩展钩子”概念，但主题本身不带任何 stemmer 文件，也没有 CJK 分词支持，中文用英文 stemmer 检索效果差。
- **XSS 转义**：`formatSearchResultItem` 返回拼接字符串（`site.js:112-124`），其中 `<a ... href='${item.ref}'>${item.doc.title}</a>` 和 `${makeTeaser(...)}` 直接插入模板字符串，再赋给 `item.innerHTML`（`:166`）。标题含 HTML 时形成存储型 DOM 注入；同时存在重复属性 `class='link' class='link'`（`:115`）。每条结果用一个 `<article><h1>`（`:113-114`），在弹窗内制造多个 h1，破坏文档标题层级。
- **键盘与可访问性**：
  - 没有 `/` 或 Ctrl/Cmd+K 打开快捷键，没有 Escape 关闭逻辑（只能点关闭按钮或背景）。
  - `.modal` 没有 `role="dialog"`、`aria-modal="true"`，打开后只把焦点移到输入框（`site.js:199-200`），没有焦点圈闭（Tab 会跑到弹窗背后页面），关闭后不把焦点还给触发按钮。
  - 打开搜索、深色切换、移动菜单三个入口全是**不带 `href` 的 `<a>`**（`base.html:78,95,100`），不在键盘 Tab 序列里，键盘用户无法触发搜索或切换主题；搜索输入也只有 placeholder 无 `<label>`（`:126`）。结果区域没有 `aria-live` 播报。

#### F. 数学

- **引擎与版本**：KaTeX **0.15.1**（`templates/base.html:62-70`），通过 jsDelivr CDN 加载 `katex.min.css`、`katex.min.js`、`mathtex-script-type.min.js`，以及 `auto_render` 为真时的 `auto-render.min.js`。
- **SRI 与版本固定**：这 4 个资源全部固定精确版本号并带有 `integrity="sha384-..."` 和 `crossorigin="anonymous"`，是 4 款主题里 **CDN SRI 做得最规范的一处**，值得参考其完整性校验纪律（`zola-sep` 已用自托管加本地 SRI 更进一步）。不过 0.15.1 是 2022 年的版本，明显偏旧。
- **加载条件**：只看全局 `config.extra.katex.enabled` 与 `katex.auto_render`（`base.html:62,67`），**没有页面级 `math` 开关或正文检测**。演示配置全局开启后所有页面都下载 KaTeX 字体和脚本。组件 `katex(block=false)` 输出 `<script type="math/tex...">...</script>`（`templates/components.html:10-12`），依赖 `mathtex-script-type.min.js` 处理；如果用户单独开 `auto_render` 却关 `katex.enabled`，组件本身连 CSS 都不会加载。
- **定界符与实测细节**：auto-render 配置 `$$`、`$`、`\\(`、`\\[`（`static/js/site.js:315-322`），单个 `$` 定界符有把货币金额误识别为行内公式的问题（“价格是 $5 到 $10”）。`katex` 组件在探针中输出 `a < b & c > d` 时保留了原始 `<` 和 `&`（组件 body 作为安全 HTML 片段输出），有利于 TeX 的 `<` 语义，但若正文中出现闭合字符串 `</script>` 会提前闭合 script 标签，组件对不可信输入的边界不安全。数学排版在 `DOMContentLoaded` 时对整个 `document.body` 跑一次（`site.js:314-323`），后续动态插入内容不会自动重排。

#### G. i18n

- **做对了的部分**：`<html lang="{{lang}}">` 使用当前语言变量（`templates/base.html:3`），顶栏按 `lang == item.code` 从 `config.extra.navbar_items` 选择对应语言菜单（`:86-94`），搜索索引按 `lang` 拼接（`:221`），README 专门教用户配置 `[languages.fr]` 和对应语言 `build_search_index`（`README.md:241-274`）。按语言数组配置菜单数据是合理概念。
- **不能学的地方**：没有 `i18n/` 目录，没有 `trans`，所有界面文案硬编码英文——`aria-label="section navigation"`、`menu`、`Search`、`Previous`、`Next page`、`Goto page`、`Contents`、`Table`（无，TOC 标题是 `Contents`）、`Tags:`、`Categories:`、`Read More`、`published on`、`min`、`words`、页脚与 404 句子（`base.html:74,78,95,121,126,148,151,159`、`page.html:43`、`section.html:44`、`macros.html:209,223,226,232,248`）。
- **缺失的语言设施**：顶栏只显示当前语言的菜单项，不提供“切换到其它语言对应页面”的链接；`<head>` 没有 alternate `hreflang` 链接（尽管 `page.translations` 可用）；日期过滤 `date(format='%B %d, %Y')` 没传 `locale`（`macros.html:213`），月名固定英文。`zola-sep` 已有原生词典、`[extra.sep.i18n.<lang>]` 覆盖和自引用/alternate/x-default `hreflang`（`templates/partials/head.html:20-25`），远胜于它，只需留意长日期的 `locale=` 参数写法。

#### H. 资源与性能

- **Sass 架构与体积**：`sass/deep-thought.scss` 通过 `@use "bulma" with (...)` 定制变量（`:4-12`）并 vendoring 了完整 Bulma 1.0.4。它把 Bulma 全部组件（表单、文件上传、dropdown、tabs、modal 等）都编译进来，主题只用了一小部分，产出 **698.8 KB**（gzip 66.4 KB）的单文件 CSS；后续覆盖规则大量依赖具体旧 Bulma 1.0 前的颜色行为（`:36-91` 多段注释解释为何回退 Bulma 1.0 改动）。对轻量文档站属于明显 CSS 超配。
- **Bulma vendoring 脚本（值得借鉴的治理设计）**：`scripts/vendor-bulma.mjs` 明确列出为了让 Zola 内置 Sass 编译器 grass 编译而通过的三类补丁——`color.channel`/`$space` 颜色函数替换、跨模块 `@extend %placeholder` 改 `@include`、partial 文件名加下划线前缀（`:45-99`，说明见 `sass/bulma/README.md:7-11`）。随后脚本扫描确认没有未补丁残留（`:101-118`），保留 `LICENSE`（`:126`），再自动执行一次 `zola build` 冒烟检查（`:133-146`）。不足是默认版本参数是 `"latest"`（`:20,33`），不传参更新不可复现；`zola-sep` 已有 `THIRD-PARTY.lock` 和 pins 工作流，版本锁定意识更严。
- **暗色模式设计（反面教材）**：CSS 用 `body[theme="dark"] { filter: invert(1) hue-rotate(180deg); }` 把整页反色（`sass/deep-thought.scss:28-30`），再给 `img, picture, video, pre` 打 `theme="dark"` 属性再反色一次（`:94-99`），JS 在 DOMContentLoaded 遍历 DOM 给这些元素逐个 setAttribute（`static/js/site.js:175-178,222-232`）。后果：
  - 首屏主题在 DOMContentLoaded 才写入（`:173-180,326-330`），有明显浅色 FOUC；
  - 对 `body` 施加 `filter` 会让它成为 fixed/absolute 后代的包含块，容易干扰 modal、fixed 工具条的定位；
  - 代码块先随 body 反色再被单独反色，颜色经过双重变换并不等于原亮色语法色；Bulma 1.0.4 本身已有 CSS 变量与 `themes/_dark.scss` 机制，却弃而不用反色滤镜，维护成本和视觉失真都高。
- **缓存、字体与第三方资源**：本地 CSS/JS 的 `get_url` 没有 `cachebust`（`base.html:38,220-226`），文件改了 URL 不变，只能靠文件名或服务器缓存策略；第三方固定版本 CDN 大多带 SRI（见 F 节），Google Analytics 动态脚本无 SRI。字体通过 Sass 内 `@import url("https://fonts.googleapis.com/css2?...Jost...")` 引入（`sass/deep-thought.scss:15`），形成 CSS 加载完后再发现字体 CSS 的串行请求链，无本地字体、无 `preconnect`。

#### I. 安全、SEO、可访问性、标准与治理

- **安全与 CSP**：
  - 除搜索 `innerHTML` 外，`Galleria` 初始化把 JSON 中的 `image.src`、`image.title`、`image.description` 拼进 `insertAdjacentHTML`（`static/js/site.js:256-261`），双引号或标签可破坏属性上下文；Mapbox 弹窗用 `.setHTML("<h3>" + marker.properties.title + ...)`（`:295-302`），GeoJSON 属性未转义。
  - Disqus 配置把 `page.extra.disqus_identifier` 用 `| safe` 放进 JS 双引号字符串（`templates/page.html:205-211`），恶意 identifier 可闭合引号。
  - CSP 兼容度低：Google Analytics 内联脚本（`base.html:50-58`）、Disqus 内联脚本（`page.html:202-214`）、TOC 内联脚本（`page.html:156-198`）三处可执行内联 JS，多处组件内联 `style="height: 450px"`/`max-width`（`components.html:7,15`、`index.html:11`），代码高亮又默认 inline style，另有地图/Disqus/分析域名白名单需求。
  - 外链 Markdown 自动配置 `external_links_target_blank = true` 同时开启 `no_follow`、`no_referrer`（`config.toml:73-81`），Zola 会自动加 `rel="noopener"`；但 `templates/macros.html` 手写的 24 个 `target="_blank"` 社交链接里有 **23 个没有显式 `rel="noopener"`**（唯一例外是 Mastodon 只有 `rel="me"`，`macros.html:75`；现代浏览器对 `_blank` 有隐式 noopener，但显式声明更稳，也不该给 `mailto:` 链接写 `target="_blank"`，见 `:171`）。
- **SEO**：`<head>` 没有 meta description、canonical、OG/Twitter 标签或 JSON-LD；`base.html` 也没有 `<link rel="alternate" type="application/rss+xml">`，尽管站点配置了 `generate_feeds = true` 且 `out/rss.xml`、各 taxonomy 的 `rss.xml` 都已成功生成（只能通过正文 RSS 图标发现 feed）。自定义 `templates/robots.txt:2` 写 `Sitemap: {{config.base_url}}/sitemap.xml`，若用户 `base_url` 带尾斜杠会产生双斜杠路径，应用 `get_url(path="sitemap.xml")`。
- **可访问性（WCAG）**：
  - 无 skip link；`nav` 有 `aria-label` 但全英文；`<main>` landmark 在所有主模板里**完全缺失**（`section`/`article`/`div` 包内容，`base.html` 没有 `<main>`）。
## 逐主题详审（组4）：4. zerm 审计

目录：`themes-src/zerm/`，commit `c9c3524cbd0cb90f91158cd33a113da464d32e6b`。它是 Hugo Terminal 主题的 Zola 移植（`theme.toml:20-26` 保留了原作者 Radek Kozieł、原仓库地址及 Terminimal 致谢，README 也说明参考了 Terminimal），单色终端风博客定位。

#### A. 许可证与 Zola 版本兼容性

- **许可证**：MIT，含三条版权行（`LICENSE.md:1-5`：elias julian marko garcia、Paweł Romanowski、panr）。`theme.toml:23-26` 明确标注 `[original]` 来源，出处链比其它主题清楚。移植或改写代码到 BSD-2-Clause 项目时须保留这三条版权及 MIT 条款。
- **第三方资产许可边界**：
  - Fira Code 字体附带 SIL OFL 1.1 全文（`static/assets/fonts/LICENSE:1-3`），字体再分发合规基础较好；若复制字体必须连同 OFL 文件和版权声明保留，且遵守 OFL 不得单独售卖字体等条件。
  - `static/assets/katex/` 内是 KaTeX **0.12.0**（从 `katex.min.js` 内嵌 `version:"0.12.0"` 检出），体积共 **1,607,518 B**，但目录里**没有 KaTeX LICENSE 文件**，`katex.min.js`、`katex.min.css`、`auto-render.min.js`、`mathtex-script-type.min.js` 开头也都被压缩掉了 license banner（实测首 200 字符直接是代码，`MIT` 在前 3000 字符出现 0 次）。KaTeX 是 MIT 许可，MIT 要求所有副本包含版权与许可声明。因此**绝不能直接搬 zerm 这份 KaTeX 目录**到 BSD-2 项目；如确需 KaTeX，应从官方 npm 发布包重新获取对应 LICENSE 和校验值。
- **`min_version` 与配置代差**：`theme.toml:6` 标 `min_version = "0.8.0"`，严重过时。`config.toml` 含三项在 0.23.6 不能运行的旧配置：
  - `generate_feed = true`（`config.toml:14`），0.23 改为 `generate_feeds`；注释掉的 `feed_filename`（`:18`）现为 `feed_filenames` 数组。
  - 顶层 `highlight_code = true` 与 `highlight_theme = "axar"`（`config.toml:30,35`），在 0.23 不被 `[markdown]` 识别且 axar 主题已从内置注册表移除。
  - `package.json:4` 的 `install` 脚本下载固定 **Zola v0.13.0** Linux x86_64 tar.gz 并解压，`build` 执行 `./zola build`（`package.json:4-5`）。它不能用系统新版 Zola，下载用 `curl -L -O` 不带 `-f`（HTTP 错误页也可能当压缩包保存）、无 SHA256 校验，并且只支持 Linux x86_64。
- **模板与短代码代差**：全站使用 `{% import "..." as ... %}` 和 `{% macro %}` / `{{ macro::fn() }}`（`templates/index.html:1-13` 等），在 Tera 2 全部报 `Unknown tag`。`templates/macros/head.html:67` 写 `{% macro katex() %}`，第 84 行却写 `{% endmacro katek %}`（拼写错位，Tera 1 忽略结束名时掩盖了笔误）。`templates/macros/toc.html:36` 引用 `h5.permalink` 渲染 `h6.title` 属于手写嵌套逻辑错误，与版本无关。

#### B. 实际构建测试

1. **原样构建**：`zola --root <copy> build --output-dir <copy>/out`，退出码 **1**，墙钟 **1.794s**，0 个输出文件。精确报错：
   ```text
   ERROR TOML parse error at line 14, column 1
      |
   14 | generate_feed = true
      | ^^^^^^^^^^^^^^^^
   unknown field `generate_feed`, expected one of ... `generate_feeds`, `feed_filenames` ...
   结论：**不能直接在 0.23.6 运行**。
2. **无需 npm 预构建**：样式全部由 `sass/style.scss` 和各颜色入口经 Zola Sass 编译生成，菜单 JS 已提交为 webpack 压缩产物（2,159 B），KaTeX 与字体也都在 `static/` 中。因此 `zola build` 不需要 npm；`package.json` 只是作者用来在部署环境下载旧 Zola 二进制的外壳（本次未运行 npm）。
3. **兼容探针结果**：
   - 改 `generate_feeds = true` 并把高亮改到 `[markdown.highlighting] theme = "axar"`：报 `Theme axar does not exist`（0.763s）。
   - 换成存在的主题 `one-dark-pro`：立刻报 `Unknown tag`，定位 `index.html:1:4` 的 `{% import "macros/head.html" as head -%}`（0.352s）。
   - 用最小模板进一步实测即使模板改写成组件后仍会遇到的两类阻断：
     - `templates/macros/head.html:35` 使用 `config.feed_filename`，在 0.23.6 输出时报 `Field feed_filename is not defined`（可用字段只有 `feed_filenames` 等，`config.generate_feed` 倒是有兼容别名）。
     - `templates/macros/lists.html:4` 的 `{% for page in paginator.pages %}` 和 `templates/macros/pagination.html:4` 的 `{% if paginator.previous %}` 在没有分页的页面上报 `Variable paginator is not defined`。首页根 `_index.md` 默认未设 `paginate_by`，只要首页走默认 `lists::list_pages()` 就会失败。
   - 这些静态/最小验证表明，它不只是“改两行配置就能跑”，而是配置、所有模板宏体系、分页上下文和 demo 短代码内容都需要系统迁移。

#### C. 配置与默认值模式、元数据

- **`theme.toml` 与 demo 配置分离**：`theme.toml:14-15` 的 `[extra]` 为空，所有默认项只写在根 `config.toml:47-131` 里。README 不逐项列出配置表，而是让用户去读仓库里的 `config.toml` 注释（`README.md:30-36`）。当用户按 Zola 官方方式把 zerm 安装成 `themes/zerm` 时，`theme.toml` 不提供这些默认值，模板里大量 `config.extra.main_menu`、`config.extra.author` 等就会面对空值。把默认值从 `config.toml` 完整映射到 `theme.toml [extra]` 是任何可分发主题的基本要求（`zola-sep` 已做到）。
- **`default` 与 `false` 被吞实例**：这里找到了教科书级的 `false` 覆盖失效案例——`templates/page.html:27`：
  ```jinja
  {%- if page.extra.ToC or config.extra.ToC -%}
  全局 `config.extra.ToC = true` 时，用户在单页 `[extra]` 写 `ToC = false` 不能关闭目录，因为 `false or true` 仍为真。开关名还混用大小写 `ToC`（`config.toml:131` 注释、模板）与 snake_case 其它键（`show_author`、`theme_color` 等），而 `theme.toml` 注释自己强调统一 snake_case（`theme.toml:13`）。正确模式是显式优先级：页面键存在时用页面值（包括 false），否则用全局值，再否则用 false。
- **`custom_css` 参数被忽略**：`templates/macros/head.html:22-24` 检查 `config.extra.custom_css is defined` 后，写死加载 `custom.css`，完全没用用户传入的文件名；README/配置注释（`config.toml:69-73`）宣称可以指定自定义 CSS 文件，名不副实。
- **`load_data` 与配置文件**：模板不使用 `load_data`，菜单来自 `config.extra.main_menu` 内联数组（`config.toml:104-108`），不存在数据文件被公开复制的问题。内联菜单数组简单，但同样只能写单语 name 字符串，缺当前页高亮和层级（注释明写“skipping sub-child check”，`menu.html:45`）。
- **front matter 与文档元信息**：
  - 日期与修订：`templates/macros/posts.html:33-41` 显示 `page.date` 和 `[Updated: ...]`（`page.updated`）——4 款中**唯一显示修订日期 `page.updated`** 的主题，这点优于 docsascode、deep-thought、MATbook。但仍用 `<span>` 而非 `<time datetime>`，格式固定 `%Y.%m.%d`；taxonomy 列表也有日期输出（`tags/single.html:12` 未判空）。

#### D. 文档/书籍导航与正文体验

- **左栏/导航结构**：zerm 是顶部菜单博客，**没有文档左栏目录**。顶栏菜单完全来自手写的 `main_menu` 数组（`templates/macros/menu.html`）：
  - 桌面先 `slice(end=show_menu_items)` 显示前 N 项（`menu.html:11`），超出的项放进 “show more” 子菜单（`:23-29`）；移动版另外输出一份全量 `<ul class="menu__inner--mobile">`（`:37-39`）。
  - HTML 嵌套非法：`<ul class="menu__sub-inner">` 里直接放 `<ul class="menu__sub-inner-more">` 而没有 `<li>` 包裹（`menu.html:24-26`）。子菜单触发器是 `<li>`（`:25`），外层移动菜单开关是 `<div class="menu-trigger">`（`macros/header.html:7`），都不是 `<button>`，无 `aria-expanded`/`aria-controls`，键盘无法触发。
  - 当前页无 `.active` 标记（`_header.scss:78-80` 的 active 样式被注释掉，模板也不输出）。
  - logo 链接存在子路径配置陷阱：`config.toml:100` 默认 `logo_home_link = "/"`，`logo.html:2` 优先原样使用这个字符串，导致注释声称的“默认回 `$BASE_URL`”只在用户把该项删空时才生效；部署在子路径时 logo 会跳回域名根 `/`。菜单内部链接则走 `get_url`（`menu.html:52-57`），实测 `get_url(path="/about/")` 在子路径 `base_url` 下会正确带上 `/sub/about`（但会去掉尾斜杠），比 logo 写法好。
- **section 页不列子页面**：`templates/section.html:18-20` 只输出 `{{ section.content | safe }}`，完全不遍历 `section.pages` 或子分区。一个只有 `_index.md` front matter、正文为空的章节目录页，渲染出来是空的 `<article>`，用户看不到本章有哪些章节链接。列表页 `lists::list_pages()` 又直接假设 `paginator.pages`（`macros/lists.html:4`），未分页首页会因缺少 `paginator` 报错。
- **TOC**：
  - 开关 `page.extra.ToC or config.extra.ToC`（`page.html:27`）有前述 `false` 覆盖问题，且 `toc` 宏第一参数 `t` 只用来 `{% if t %}`，内部直接读全局 `page.toc`（`macros/toc.html:1-7`）。
  - 手写六层嵌套 `<ul>`（`:7-56`），没有递归宏——是因为 Tera 1 宏递归与缩进代码膨胀的凑合写法。存在两类 HTML 错误：
    1. h2 以下的子 `<ul>` 被放在父级 `<li>` 已经结束标签之后（例如 `toc.html:15` 已 `</li>`，`:16-17` 才 `{% if h2.children %}<ul>`；h3/h4/h5 同样如此），形成 `<ul>` 直接套 `<ul>` 的非法结构；

#### E. 搜索

完全没有搜索功能：`build_search_index = false`（`config.toml:39`），无搜索模板、无 JS 索引加载、无搜索入口。优点是零搜索字节开销和零搜索脚本 XSS 面；对 `zola-sep` 没有搜索实现可借鉴（`zola-sep` 的 Pagefind 体系比 4 款里的 elasticlunr 都更适合 CJK 和权限/排除页面场景）。

#### F. 数学

- **引擎与托管**：自托管 KaTeX **0.12.0**（2020 年旧版本），位于 `static/assets/katex/`，CSS/JS/字体全本地加载，无 CDN 依赖、无外站隐私请求，这是它相对 CDN 数学方案的最大优势。
- **按页按需开关（值得借鉴的设计概念）**：全局开关 `config.extra.enable_katex`（`config.toml:123`，模板 `head.html:68`）之上再叠加**逐页 front matter 开关** `page.extra.math`（`templates/page.html:5-9` 只在 `{% if page.extra.math %}` 时调用 `head::katex()`），README 也明确教 `[extra] math=true` 并强调未开启页面“不受任何影响”（`README.md:38-57`）。
  - 优点：数学页面才下载 KaTeX CSS、JS 和字形，普通页面网络零额外开销。
  - 边界：受 Zola 页面渲染条件影响，`page.extra.math` 只覆盖 `page.html`，`section.html` 和自定义模板不会自动启用；另外静态目录里 1.6 MB 的 KaTeX 三种字体格式（ttf/woff/woff2）在每次部署时仍全量复制到产物，磁盘占用并不会因为按页开关而减少（浏览器运行时只拉 woff2）。
- **脚本执行与 CSP 缺陷**：加载 `katex.min.js`、`mathtex-script-type.min.js` 和 `auto-render.min.js` 三个脚本（`templates/macros/head.html:71-75`），并在 auto-render `<script>` 标签上写**内联事件属性** `onload="renderMathInElement(document.body, {...})"`（`:75-82`）。严格 CSP 的 `script-src 'self'` 会拦截内联事件处理器，导致 KaTeX 文件下载成功但公式完全不排版。仓库自身没有使用 `<script type="math/tex">` 的 katex 短代码模板，却仍加载 `mathtex-script-type.min.js`，属于冗余请求（浏览器 `defer` 下按序执行）。
- **定界符与版本**：支持 `$$`、`$`、`\\(`、`\\[`（`head.html:77-80`），同样有单 `$` 货币误判风险；`renderMathInElement` 直接在 `document.body` 上执行，未在 `<pre>`/代码块外配置更细的忽略策略（KaTeX 默认忽略 script/noscript/style/textarea/pre/code/option，基本安全）。KaTeX 0.12.0 原生输出 HTML+MathML，屏幕阅读器语义比纯图片公式好，但版本老且仓库分发缺 MIT LICENSE（见 A 节）。

#### G. i18n

- `index.html:16` 的 `<html lang="{{ lang }}">` 使用当前语言变量，不像 docsascode 和 MATbook 写死 en。
- 有页面翻译链接组件 `posts::langs`（`templates/macros/posts.html:19-28`）：遍历 `page.translations` 输出链接，`page.html:24` 引入。注意两点：标签直接显示 `en`/`zh` 原始语言码，未本地化显示名；链接只有 `href` 没有 `hreflang` 和 `lang` 属性；链接文字 `Translations:` 后注释明写 `# TODO translate the span content too`（`posts.html:22`）。
- `config.toml:9-10` 明写 TODO 说希望更好支持多语言；没有 `i18n/`、没有 `trans`、没有 `<link rel="alternate" hreflang>`，顶栏菜单、read more、menu more、newer/older、Table of Contents 全部硬编码英文或单一配置字符串（`config.extra.menu_more`、`read_more` 只能配一种语言文本）。
- 日期格式固定 `%Y.%m.%d`（纯数字无语言问题），没有使用 `date(lang=...)`。

#### H. 资源与性能

- **Sass 与 CSS 结构**：`sass/style.scss:1-10` 顺序 `@import` 10 个小 partial，`color/*.scss` 作为独立顶层入口各编译成小调色板 CSS。主样式通过 `var(--accent)`、`var(--accent-alpha-20)`、`var(--accent-alpha-70)`、`var(--background)`、`var(--color)` 等 CSS 变量引用颜色，5 种强调色切换只需换一个小 CSS 文件（`templates/macros/head.html:16-21`）。
  - 隐式耦合点：`_toc.scss:4` 直接 `@include menu`，这个 mixin 定义在 `_header.scss`，只因 `style.scss` 先 import header 再 import toc 才生效，重排 import 就会编译失败。
  - 变量定义完全依赖第二张颜色 CSS：如果用户把 `theme_color` 写错导致 `color/<value>.css` 404，`--accent` 等变量没有根回退，按钮、链接、边框都会失色（`head.html:16-21` 未做颜色白名单校验）。
- **缓存刷新**：`style.css`、颜色 CSS 和自定义 CSS 的 URL 都传了 `cachebust=true`（`templates/macros/head.html:15-24`），在 4 款主题里是唯一主动用 Zola 查询串缓存破坏参数的（MATbook、docsascode、deep-thought 都是 0 次）。不足是 `assets/js/main.js` 没有 `cachebust`（`templates/macros/footer.html:13`），JS 更新后仍可能命中旧缓存。`zola-sep` 已对所有本地 CSS/JS 统一 `cachebust` + 可选 SRI，比它完整。
- **字体**：自托管 Fira Code，`@font-face` 声明 `font-display: swap`（`sass/_font.scss:4,13`），`<head>` 预加载两个字重 woff2（`macros/head.html:9-12`）。woff2 优先、woff 兜底，预加载 `crossorigin` 写法正确（字体请求要求 CORS）。小瑕疵：Bold 字体文件在 CSS 里标成 `font-weight: 800`（`_font.scss:12`）而文件名是 Bold（通常字重 700），会导致 CSS 字重匹配与实际字形字重不完全对齐；全站正文都用等宽代码字体（`main.scss:16`），长文阅读密度和中文回退字体体验偏极客向。
- **JS 体积与无 JS 行为**：主 JS 是压缩 webpack bundle，仅 **2,159 B**，通过读取 `--phoneWidth` CSS 变量字符串配合 `matchMedia` 判断断点（`static/assets/js/main.js:1`、`sass/_variables.scss:5`），没有外部运行时库。
  - 无 JS 时顶栏菜单在桌面和移动主列表仍可见（CSS 媒体查询控制 `.menu__inner--desktop`/`--mobile` 显示切换，`_header.scss:64-76`），比 docsascode 移动目录全隐藏好。

#### I. 安全、SEO、可访问性、标准与治理

- **安全与 CSP**：内联脚本和事件处理器使它不满足严格 CSP：KaTeX 脚本标签 `onload`（`macros/head.html:75`）、可选 Disqus 内联 `<script>`（`templates/macros/comments.html:11-27`）。Disqus 片段里 `page.permalink | safe` 被放进单引号 JS 字符串（`comments.html:17-18`），若 permalink 含单引号会破坏脚本字符串；`copyright | safe` 允许站点配置写 HTML（配置可信时可接受，但文档应标明信任边界）。本地资源同源不需要 CDN SRI，但也没有对 CSS/JS 开启 SRI 属性。
- **SEO**：在 4 款中基础社交元数据最全：
  - 有 `og:title`、`og:type`、`og:url`、`og:description`、可选 `og:image`（`templates/macros/social.html:1-11`）和 `meta name="description"`（`macros/head.html:42-46`），以及 RSS `<link rel="alternate">`（`head.html:33-37`）。
  - 但 `og:type` 写死 `website`（文章应为 `article`，`social.html:3`）；`og_description` 先判断 `page.summary | string` 再考虑 `page.description`（`:20-27`），有 summary 时显式 description 被忽略，宏输出的换行缩进也会进入 content 属性；`og_title` 把 `-&nbsp;` 写进属性内容（`:32`），产生连字符加不换行空格的别扭分隔；`meta description` 拼成“全站 description + page.title + page.description”（`head.html:43`）重复冗长，`meta keywords`（`:48-64`）已无搜索引擎价值。
  - 没有 canonical、Twitter card 或 JSON-LD。RSS `<link>` 用 `config.feed_filename`（`head.html:35`），在 Zola 0.23.6 下一旦走到该模板会报缺字段错误（即使 HTML 属性输出用 Tera 过滤器也要改成遍历 `config.feed_filenames` 并匹配 MIME 类型）。
- **可访问性（WCAG）**：
  - 无 skip link；主内容容器是 `<div class="content">` 而不是 `<main>`（`templates/index.html:67-71`），整站缺主 landmark；菜单 `<nav class="menu">` 无 `aria-label`。
  - 菜单触发器为不可聚焦 `<div>` 和 `<li>`，无键盘支持、无 `aria-expanded`；分页按钮只有 newer/older 英文。
  - 按钮样式明确 `outline: none`（`sass/_buttons.scss:16`）且没有补 `:focus-visible`；标题锚点同样 `visibility:hidden` 仅 `:hover` 显示（`sass/_main.scss:39-57`，仅在窄屏媒体查询改为可见），键盘桌面用户不可达；正面点是 `templates/anchor-link.html:1` 给了 `aria-label`。
## 逐主题详审（组4）：R9（P1）：把 MATbook 定理/证明思路改写成 0.23 原生组件，配合 GitHub Alerts

- **来源与定位**：
  - MATbook `templates/shortcodes/proof.md:1-4`（`<details class="proof"><summary>` 证明折叠）和 `templates/shortcodes/theorem.md:1-19`（定理容器与标题拼接）——两者都是 0.23 已失效短代码；样式参考 `sass/_style.scss:18-80`。
  - 0.23 组件 body 处理的正面对照：deep-thought `templates/components.html:1` 关于空行结束 HTML 块的警告；本次最小探针验证 `{{ body | markdown | safe }}` 才能把多段 Markdown 完整渲染进 `<div>`。
  - zola-sep 已实现的提示块：`zola.toml:32`（`github_alerts = true`）和 `static/css/components.css:425` 起（`.markdown-alert-*` 含 `:lang()` 标题）。
- **可借鉴类型**：`适配 0.23 后参考`。
- **zola-sep 落点与做法**：
  - 不要把 note/warning/tip 等通用提示再做一套自定义组件去和 Zola 原生 `github_alerts` 竞争——继续以原生 alerts 为主。
  - 学术组件只补通用文档常用的 **theorem（定义/引理/命题/定理可传 `kind` 文案或 i18n key）** 和 **proof（原生 `<details><summary>` 证明）**，放在 `.html` 组件文件（例如 `templates/components/academic.html`）中，用 `{% component ... %}` 声明：
    - 定理组件把标题行和 `body | markdown | safe` 紧凑输出到容器里，显式参数 `number: string = ""`、`description: string = ""`、`kind: string = "theorem"`；`number` 由作者或 builder 显式传入，**不伪造自动定理编号**（Tera 每页独立上下文做不可靠的全局计数，CSS counter 又不进 DOM 文本）。
    - proof 组件默认输出 `<details>`，可选 `open: bool = false` 参数；summary 文案走 i18n 词典（新增键同步 `static/sep-i18n/en.toml`、`zh.toml` 与词典校验），proof 内容同样用 `body | markdown | safe` 确保列表/公式/多段完整解析。
    - 注意数学公式里的 `<`、反斜杠和换行：在渲染前确保 Markdown filter 不会吞掉数学分隔符（先用最小组件探针测试 TeX 公式与定理 body 混排，必要时让 builder 在公式外层包 `.sep-math` 标记后再交给组件或先保护数学块）。打印样式与 R5 的长 details 分页规则协调。
- **许可证边界**：MATbook 为 MIT，若实质性复用 `theorem.md` 的字符串拼接逻辑或照搬 `.MATbook-admonish` 样式文本，需保留其 MIT 声明（注意其 LICENSE 署 Vincent Prouillet）。更推荐只借“theorem 容器 + `<details>` proof”概念，类名改为 `sep-theorem`/`sep-proof`、样式按 `zola-sep` tokens 自行重写，即无需复制其代码文本。定理编号字符串的手动参数概念不涉及代码许可。
- **向后兼容与验证**：纯新增可选组件，不修改 `page.html` 输出，不被 Markdown 调用就零影响；若只希望在特定预设出现，也可先放可选组件文件并在 README 说明需内容组件模板化开启（与 `skip_content_templating` 的关系写清楚：全局 skip 某个目录后该目录内就不能再写组件调用）。组件测试断言 `<strong>` 标题、多段 `<p>` 在容器内、公式渲染、summary 键盘可聚焦及多语言 label。
