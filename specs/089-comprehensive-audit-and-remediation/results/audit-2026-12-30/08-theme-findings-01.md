## ZS-T01｜高｜原编号 H01｜别名跳转模板作为主题安装时完全失效，CSP 下别名页既不跳转也无 `noindex`/`canonical`

- **统一处置状态**：主题死文件删除与站点级模板文档方案整改中（Z3-A）；站点级覆盖壳仓已生效

**主代理纠错（覆盖原题部分表述）**：主题级 `templates/internal/alias.html` 确因命名空间隔离永不生效；但 Zola 内建 alias 页不含主题 CSP meta，故“csp=true 拦截内联脚本致不跳转”不成立。真实缺陷只是通用站默认 alias 页缺 `noindex`/`canonical`。**站点级** `templates/internal/alias.html` 可覆盖内建（壳仓线上 `/zh/a/abduction/` 实测含 `noindex, follow`＋`refresh`＋`canonical`）。

- 位置：`templates/internal/alias.html:1-13`、`MIGRATION-3.0.md` §1.6（第 52–58 行）、`README.md:78-79`、`csp.html:28`；上游 `components/templates/src/lib.rs:30-31,119-125,148-152`。
- 证据与复现：主题以 `theme = "zola-sep"` 安装时，`templates/internal/alias.html` 只是死文件。实测 fixture（页面 `aliases = ["/old-alias/"]`）生成的 `old-alias/index.html` 是 Zola 内建版本：内联 `<script>window.location.replace(...)</script>` + `<noscript><meta http-equiv="refresh">`，**没有** `canonical` 和 `noindex`。当 `csp = true` 时，`script-src 'self'` 拦截该内联脚本，而浏览器脚本功能处于开启状态，`<noscript>` 内容不会被激活，读者只看到一句跳转链接文字而不会自动跳转。
- 文档矛盾：`MIGRATION-3.0.md` 已知道主题层覆盖不了，并说由 `sepctl site build` 在站点模板写脚手架兜底；但文档同时宣传普通 Zola 站点可直接 `zola build` 使用主题，此时既没有脚手架也没有兜底。主题应提供不依赖内联脚本的替代方案说明或把模板放在站点可继承的位置（例如文档明确禁止依赖主题层 `internal/alias.html`，并在 `csp_extra` 给哈希不可行时要求响应头 CSP 哈希或站点覆盖）。


## ZS-T02｜高｜原编号 H02｜CSP 在 `math = false` 时移除 `unsafe-inline`，与默认开启的 medium-zoom 直接冲突

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/partials/csp.html:7-8,16,28`、`templates/partials/scripts.html:19-20`、`templates/partials/sep-defaults.html:34,47`、`static/js/medium-zoom.min.js`（文件尾部 `createElement("style")` + `textContent=".medium-zoom-overlay..."` + `document.head.appendChild(r)`）。
- 证据：medium-zoom 在被脚本加载时会立即向 `<head>` 追加一个内联 `<style>` 标签（包含 `.medium-zoom-overlay` 的 fixed 定位、透明度过渡、光标等全部浮层规则），且大量样式靠内联样式控制。`csp = true`、`math = false` 时主题输出 `style-src 'self'`（fixture f2 实测 meta policy 为 `style-src 'self'` 且页面同时加载 `medium-zoom.min.js`），该 `<style>` 被 CSP 拦截后 medium-zoom 浮层失去定位与过渡样式。仓库演示站因设了 `math = true`（带 `unsafe-inline`）恰好掩盖了这一默认配置组合。
- 修复建议：把 medium-zoom 所需的少量静态规则收进外部 `components.css`（overlay 默认 `opacity:0` 等基础样式），或只在页面实际含可缩放图片时由外部 CSS 提供兜底并评估 medium-zoom 内联样式需求；在 CI 增加 `csp=true, math=false, lightbox=true` 且有正文的浏览器矩阵用例。


## ZS-T03｜高｜原编号 H03｜Atom feed 自动发现链接在嵌套子分区丢失、非默认语言指到错误的默认语言 URL

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/base.html:75-85`、`templates/partials/head.html:27`、`MIGRATION-3.2.md` §2、`reference.md:55`。
- 实测证据（fixture `fixtures-feed3`）：
  1. `vol` 分区设 `generate_feeds = true`，直属页 `vol/top/` 正确输出 `.../vol/atom.xml`，但二级子分区页面 `vol/sub/deep/` 输出 feed 链接数为 **0**——因为代码只看 `page.ancestors | last`（仅最近一层父分区）的 `generate_feeds`。
  2. 顶层 `generate_feeds = false`，只设 `[languages.en] generate_feeds = true`：Zola 正确生成了 `en/atom.xml`、**没有**生成根 `atom.xml`，但英文页 head 输出 `href="https://example.com/docs/atom.xml"`，指向不存在的文件。原因是 `base.html:85` 的 `get_url(path=feed_name)` 没传 `lang=html_lang`（Zola `GetUrl` 非 `@/` 分支只有显式传 `lang` 参数才加语言路径段，`files.rs:124-133`）。即使默认语言也开了 feed，英文页链接也会指向默认语言 feed 而不是 `/en/atom.xml`。
  3. 修复：遍历 `page.ancestors`（根到父）找最近一个 `generate_feeds` 为真的分区；站点 feed 分支改为 `get_url(path=feed_name, lang=html_lang)` 或拼 `section/lang` 前缀。另外 `zola.toml:10` 和 `reference.md:597` 称“顶层与每个 `[languages.*]` 都要写 `generate_feeds = true`”不准确：顶层只合并进默认语言选项（`config/mod.rs:285-302`），给每个语言各自配置即可，不必强制同时写顶层。


## ZS-T04｜高｜原编号 H04｜`image`/`figure` 组件透传与 URL 处理多处实证错误

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/components/content.html:22-42,79,85-86,94-96`；文档 `reference.md:50,496`、`MIGRATION-1.0.md` §3。
- 实测证据（fixture `b1`）：
  1. 调用 `image(src="pic.png", widths=[480,960], sizes="33vw", ...)` 输出的 `<img>` 同时带 `sizes="(max-width: 48rem) 100vw, 960px"` 和 `sizes="33vw"` **两个重复 `sizes` 属性**，HTML 无效且浏览器忽略后一个，调用方 `sizes` 失效；硬编码 `sizes` 末尾像素值还取最后一档 `last_w` 而非原图或最大宽度。
  2. `figure` 的 `...attrs` 只筛 `id/role/aria-label/aria-labelledby` 放到 `<figure>` 上，**完全不透传**给内部 `<image>`（第 95 行调用未传 `sizes`、`fetchpriority`、`lazy` 等），实测 `figure` 上传 `sizes`/`fetchpriority` 后 `<img>` 上全无。
  3. 文档与 `content.html:39` 白名单写支持 `aria-label`/`aria-hidden`，但 Tera 2 组件参数名必须是标识符：实测在 `{{<image ... aria-label="A&B" />}}` 中直接构建失败，报 `Found '-' but expected '/'`；而改传 `aria_label` 又不命中白名单里的 `"aria-label"`。因此连字符属性透传声明不可达，组件实现应把下划线参数名归一为连字符并改正文档示例。
  4. 远端 URL 判断写死 `src is starting_with(pat="http") or starting_with("//")`（大小写敏感且只覆盖 http 系）：实测 `src="HTTPS://example.org/UP.PNG"` 被当成本地路径，输出 `https://example.com/sub/HTTPS://example.org/UP.PNG`。`og_image`（`head.html:36`）与 `header.html` logo URL 判断有同样的 `http` 前缀大小写问题。
  5. 相对路径只走 `get_url(path=...)` 静态根解析，不支持 colocated 页面资源（`get_url` 只有 `@/` 分支查 `colocated_assets`），组件示例 `src="assets/pic.png"` 依赖构建器把图片放进 `static/` 根才能命中。


## ZS-T05｜高｜原编号 H05｜站点身份多源合并、字符串字段与图标读取逻辑互相矛盾

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/base.html:215-241`、`templates/partials/head-assets.html:14-32`、`templates/partials/analytics.html:15-20`、`zola.toml:109-110` 与 `162-166` 注释、`README.md:88-89`、`configuration.md:29-40`。
- 实测证据（fixtures `f5`、`f8`、`b7`、`b8`）：
  1. **整表替换而非键级合并**：`base.html:217` 只在 `extra.sep.site` 整体为空表时才回退读 `site.toml`/`sep-site.toml`。实测 `site.toml` 写好 `brand`、`icon_svg`、`[analytics]`，同时在 `zola.toml` 只写一行 `[extra.sep.site] github=...`，结果品牌退成 `config.title`（`TestSite`），`site.toml` 的 analytics 也丢了。`configuration.md:33` 的“`[extra.sep.site]`（非空时生效）”没有明确告诉用户这是全表替换，容易踩坑。
  2. **`head-assets.html` 绕过 base 统一回退**：第 14 行直接读 `config.extra.sep.site`，导致 legacy `site.toml` 里的 `icon_svg`/`favicon`/`apple_touch_icon`/`manifest`/`theme_color` 永远不渲染（实测 `b8` 只有 legacy `site.toml` 时 `icon_links=[]`）；而 `analytics` 又通过 base 的 `site` 读，legacy `site.toml` 单独存在时 analytics 能输出（`b8` `analytics_meta=true`）——同一份站点身份文件里有的键生效、有的键静默失效。
  3. **字符串字段不支持**：`zola.toml:110` 注释明确承诺“字符串字段可写单值或 `{ zh=..., en=... }` 本地化表”，但 `base.html:227,233,239` 对 `site.brand/tagline/description` 直接套 `get(key=...)`。实测 `brand = "Plain Brand"` 在 `zola.toml` 和 `site.toml` 中都让构建失败：`Invalid type ... expected Map but got string`（`base.html:227`）。`tagline`/`brand` 为空时回退的 `config.title`/`config.description` 在 Zola 配置缺失时可能是 `none`（`base.html:230,236` 未做 `default`）。
  4. 旧回退文件名顺序（`site.toml` 先于 `sep-site.toml`）与文档一致，这一点实测核对无误；问题在于整表切换与键读取源不统一。建议统一在 `base.html` 做字段级浅合并，并让 `head-assets.html` 复用解析后的 `site` 变量，同时支持字符串或 map 两种形态。


## ZS-T06｜高｜原编号 H06｜脚注气泡转换在重复引用时产生死锚点与跳号（纯 Zola 原生输入即可触发）

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`static/js/footnotes.js:41-105`；上游 Zola 0.23.6 `components/markdown/src/markdown.rs:510-518,650-680` 及快照 `markdown__markdown__tests__multiple_refs.snap`。
- 证据：`bottom_footnotes = true` 时 Zola 对同一脚注 `k` 引用两次输出 `<sup class="footnote-reference" id="fr-k-1"><a href="...#fn-k">[1]</a></sup>` 与 `id="fr-k-2"` 的第二个引用，定义是一个 `<li id="fn-k">` 含两个回链。`footnotes.js` 按循环下标 `const n = index + 1` 编号，第二个引用因 `seen.has(label)` 在第 48 行**提前 return**：它的 `href` 仍指向 `#fn-k`，但原定义 `<li id="fn-k">` 已在处理第一个引用时执行 `def.remove()` 删除，新元素 id 变成 `fn:1`，于是第二次引用点击后无处可跳。后续不同脚注的编号因沿用原始 `index+1` 而跳号（如 1、3、4）。
- 关联问题：
  - `footnotes.js` 删掉原生回链后每条脚注只补一个回链 `#fnref:n`，原多次引用的 `↩2` 回链全部丢失。
  - `bottom_footnotes` 是站点级 Zola 选项（默认 false），`theme.toml` 未声明依赖；`false` 时 Zola 输出 `<div class="footnote-definition" id="k">` 与无 `id` 的 `<sup>`（本仓 fixture 未开 `bottom_footnotes` 时实测如此），此时上面分支勉强能搬动定义，但回链格式与上面不同，维护两套隐式分支脆弱。
  - littlefoot 本身有原生 `allowDuplicates: true` 处理多引用，主题预先把链接全部重写为 `#fn:n` 反而绕过了上游能力。建议要么直接用 littlefoot 原生选择器配置（`anchorPattern` 配 Zola 的 `#fn-`/`#` 形式）不预搬 DOM，要么自行按 `Map<label, {num, def}>` 处理全部引用并保留多回链。


## ZS-T07｜高｜原编号 H07｜i18n 覆盖链路与 `anchor-link`、404 搜索弹窗不一致，第三语言 `og:locale` 串味

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/anchor-link.html:4-13`、`templates/partials/base.html`（即 `templates/base.html:180-211`）、`templates/base-bare.html:15-27`、`templates/404.html:18-20`、`static/sep-i18n/en.toml`、`zh.toml`。
- 实测证据：
  - `base.html` 的词典层是“主题 en → 主题默认语言 → 主题当前语言 → 预设三层 → 站点三层 → `[extra.sep.i18n.<html_lang>]`”。但 `anchor-link.html` 只加载 `sep-i18n/en` → `sep-i18n/<lang>` → `i18n/<lang>` 三层：**漏掉主题默认语言层、预设词典层和最高优先的 `[extra.sep.i18n]`**。fixture `a1` 实测配置 `[extra.sep.i18n.en] anchor_link = "OVERRIDE_ANCHOR"` 后，英文页锚点仍输出 `aria-label="Anchor link: sec-en"`，覆盖完全失效。
  - `anchor-link` 漏主题默认语言层会导致 `default_language` 非英语（如 `zh` 或 `fr`）且当前语言没有主题词典文件时，锚点文案退成英文而不是默认语言文案，与普通模板表现不一致。
  - `base-bare.html:19-26` 仅在 `pagefind_on` 时加载主题 en + 默认语言两层词典，**不加载站点 `i18n/` 也不加载 `[extra.sep.i18n]`**；但 404 页在 `pagefind_on` 时又渲染 `partials/search.html`（弹窗的 `search_*` 文案全部被站点覆盖设置静默忽略），`404.html:18,20` 还写死了中文兜底 `default(value='搜索')`，与 `base-bare.html:16` 注释“缺键时用模板里的中文兜底”覆盖范围不符。`components/error.html` 的 404 正文又单独合并另一套六层（无预设层与配置层）——同一主题存在四套互不相同的词典合并实现。
  - 区域语言码（`zh-Hant`、`en-GB` 等）直接拼进文件名探测，不尝试主语言子标签；核心词典 `og_locale` 写死 `zh_CN`/`en_US`，当站点有第三语言（如 `fr`）而没有 `sep-i18n/fr.toml` 时，法语页会继承默认语言的 `zh_CN` 作为 `og:locale`（`head.html:46`）。
- 建议：把词典合并收敛成一个共享宏/组件（或保留层合并但抽出明确公共 partial 让各上下文显式调用并传齐参数），并补齐 `anchor-link` 的默认语言层、`[extra.sep.i18n]`（可通过把配置文案合并后无法传给 anchor-link 的限制，改在构建期或文档说明）与 `i18n/` 站点层；至少消除四套合并逻辑。


## ZS-T08｜高｜原编号 H08｜默认 `preset = ""` 仍输出 SEP 卷册语义，核心模板夹带词条站点专用逻辑与构建器选择器

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/section.html:17`、`templates/components/error.html:19`、`static/sep-i18n/zh.toml`（`subsections="子卷"`、`not_found_body` 等）与 `en.toml`（`subsections="Volumes"`）、`templates/partials/sidebar.html:35,85-87`、`templates/partials/sidebar.html:4` 与 `header.html:46` 注释、`templates/authors.html:1-47`、`static/js/footnotes.js:22`、`static/css/layout.css:1186-1204`。
- 实测证据：
  - 在不启用预设（默认 `preset = ""`）的最小站点上，404 页渲染出的两个语言 `<p>` 分别为 **“可能是卷册路径调整或链接过期。可以回到首页重新进入。”** 和 **“The volume path may have changed...”**（fixture `f1` 输出原文）。“卷册/volume”是 SEP 卷册概念，直接违背 `theme.toml:22`“空 = 纯通用文档主题，产物不含任何 SEP 词条语义”。
  - 任何有子分区的普通文档站在分区页 `section.html:17` 看到的小标题是“子卷”/“Volumes”而不是通用的“子分区/Subsections”；核心词典还预置 `catalog_summary="原版目录"`、`catalog_classified="分类目录"` 这类“原版 SUMMARY vs 分类目录”双目录文案。
  - `partials/sidebar.html:87` 在核心模板写死 `skip_preamble={current_key == "summary"}`（特定 slug 特判）；同文件第 35 行和 `base.html:268` 的 `doc_key` 正则 `^[A-Za-z0-9][A-Za-z0-9_-]*$` 把顶层目录名限制为 ASCII 字母数字，非 ASCII（如中文目录名）顶层目录永远无法命中 `toc.doc.<doc_key>`。
  - `authors.html`（A–Z 分节、`a.zh` 中文译名列、`letter-*` 锚点）及配套 `authors_*` 文案放在核心模板与核心词典而非 `presets/sep-cn/`，没有 `preset` 开关门控（虽然不指定 `template="authors.html"` 就不会自动渲染，仍属于 SEP 专用页面混入核心模板库）。`presets/sep-cn` 自身之外，核心 `footnotes.js` 的 `.sep-bib-backref[data-key]`（第 22 行）和 `layout.css` 的 `.sep-bibliography-marker`（文献回列隐藏项目符号）也都是构建器/SEP 定制 DOM 钩子，在纯 Zola 内容下不命中或只服务特定管线。
- 建议：核心词典改为通用词（Subsections/Pages、通用 404 文案），SEP 专用文案下沉到 `presets/sep-cn/` 词典覆盖；去掉 `summary` 字面特判或改为数据字段驱动（如 `skip_preamble` 由数据节点属性标记）；`doc_key` 从路径推导改为显式配置映射或支持 Unicode 段；把 `authors` 模板与文献回列样式归入可选预设或文档明确标为构建器扩展模块。


## ZS-T09｜高｜原编号 H09｜主题 `static/` 污染所有下游站点产物根，且站点无法通过 `ignored_static` 排除

- **统一处置状态**：security.txt 与默认词典移出 static 已实施（Z3 提交 da98135/93a1915），待合并发版；sitemap.xsl/logo/重资产按向后兼容方案收口

- 位置：`static/security.txt`、`static/.well-known/security.txt`、`static/logo.svg`、`static/demo-pattern.svg`、`static/sitemap.xsl`、`templates/sitemap.xml:14`、`static/sep-i18n/`；上游 `components/site/src/lib.rs:661-679`。
- 上游机制与实测：`copy_static_directories` 先复制主题 `static/`，调用参数里 `ignored_static_globset` 传的是 `None`（`lib.rs:664-669`）——**站点 `zola.toml` 的 `ignored_static` 只对站点自身 `static/` 生效，不能阻止主题 static 里的文件进入产物**。下游 `static/` 同名文件可以覆盖它们，但默认无同名文件时全部公开。fixture `f1` 实测产物根出现：
  - `/security.txt` 与 `/.well-known/security.txt`（两文件字节相同）：`Contact`、`Policy`、`Canonical` 全部固定指向 `taophilosophy/zola-sep` 与 `https://taophilosophy.github.io/zola-sep/security.txt`，`Preferred-Languages: zh, en`。RFC 9116 要求 `Canonical` 指向获取该文件的规范 URI；在任何其他域名站点上它既不匹配当前 URL，又把该站点用户的安全漏洞报告引到主题仓库（若下游是受监管产品站，属于错误披露渠道与合规责任混淆）。主题应不内置站点级 `security.txt`，改由 `site.toml`/`[extra.sep.site.security]` 配置生成或放进仅演示站使用的路径（如 `content/` 构建步骤生成）。
  - `/logo.svg`（`aria-label="SEP CN theme"` 的 SEP 红方块图标）和 `/demo-pattern.svg`（含 `SEP CN · demo pattern` 字样）：演示/品牌资产进了通用主题 `static/` 根。
  - `/sitemap.xsl` 与 `templates/sitemap.xml:14` 硬编码的 `<?xml-stylesheet?>`：`sitemap.xsl` 内 `<html lang="zh">`、`<p class="count">共 ... 条。本页只是...</p>` 全写死中文。所有下游站点 sitemap 都被迫引用它；不想用只能按注释手工删模板那一行或整份覆盖模板，没有配置开关。
  - `/sep-i18n/en.toml`、`zh.toml`、`presets/sep-cn/*.toml`：主题内部词典数据作为公开静态文件发布在根路径下。


## ZS-T10｜高｜原编号 H10｜第三方许可证全文缺失与 REUSE 标注缺口（再分发合规风险）

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`static/mathjax/`（仅 `fonts/`、`input/`、`sre/`、`tex-svg.js` 四项，无 `LICENSE` 文件）、`static/js/littlefoot.js`（首字节即 UMD 代码，无版权/许可注释头，无 `littlefoot.LICENSE.txt`）、`REUSE.toml`、`THIRD-PARTY.lock`、`NOTICE`。
- 证据：
  - MathJax 及其字体包许可证为 Apache-2.0，但仓库根 `LICENSE` 只有 BSD-2-Clause，无 `LICENSES/` 目录，也没有分发 Apache-2.0 许可证全文。Apache-2.0 第 4(a) 条要求再分发时向接收者提供许可证副本，仅写 SPDX 标识或 `package.json` 的 `"license"` 字段不满足该条。
  - littlefoot 4.1.4 为 MIT，MIT 条款要求所有副本或实质部分包含版权声明与许可声明全文；当前 `littlefoot.js` 无许可头、仓库也无它的 MIT 全文（对比之下 `medium-zoom.LICENSE.txt` 是齐的，并正确计入锁文件）。
  - `static/fonts/OFL.txt` 有完整 OFL 1.1 正文（正面），但正文开头只有通用“This Font Software...”未列 LXGW 与 Adobe 的具体版权归属行；归属信息仅写在 `REUSE.toml`（而 `REUSE.toml` 不会随主题复制进用户站点，字体本身也不会被用户站点再次分发，仅随主题仓分发时 REUSE 信息在仓库内有效）。
  - `REUSE.toml` 首条 glob 覆盖 `templates/**`、`static/css/**`、`static/js/**` 等，但遗漏了 `static/demo-pattern.svg`、`static/logo.svg`、`static/sitemap.xsl`、`static/security.txt`、`static/.well-known/security.txt`、`static/sep-i18n/**`、`budgets.toml` 等主题随仓文件，且包含已不存在的 `scripts/**` 路径；执行官方 `reuse lint` 会对未覆盖文件报错。
- 说明：锁文件哈希虽全部正确，但“哈希钉住文件内容”与“附带许可证文本”是两件事，不能互相替代。


## ZS-T01｜中｜原编号 M01｜`outline` 配置 fail-fast 只查类型不查数值，非法取值实测全部放行

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/base.html:63-65,131-151`、`MIGRATION-3.2.md` §1.1、`configuration.md:128-129`、`reference.md:37`。
- 实测：用 `zola build` 分别测试 `outline = [0, 99]`、`outline = 99`、`outline = -3`、`outline = []`（以及 `[-3]` 类组合），返回码**全部为 0**。后果：`[0, 99]` 会让 `toc_items` 把 H1 也收进大纲（`components/toc.html:4-7`），`-3` 会得到 `outline_min=outline_max=-3` 从而 `has_outline` 为真但列表为空。类似地 `backlinks_limit`（`backlinks.html:12,18`）未限制非负整数，负值时“其余 N 条略”算出的 N 会大于总数；`reading_time`/`backlinks` 写入非 `"true"`/`"auto"` 字符串也静默关闭而不报错（与“写错即失败”口号不一致）。
- 附带：配置校验只放在 `base.html` 顶层，`base-bare.html`（404 页）完全不做 `preset`/`outline`/`csp_extra` 校验；若站点只验证 404 模板或独立使用 `base-bare` 时错误配置不会触发。


## ZS-T02｜中｜原编号 M02｜预设 `version` 原文链接覆盖显式 `source_url`，无译文且无 `source_url` 时直接炸构建

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/presets/sep-cn/entry-meta.html:18-24`。
- 实测证据：
  1. 代码第 19 行先设 `source_href = v.source_url`，但第 21–22 行循环 `page.translations` 时，只要译文语言不等于 `default_language` 就**无条件**把 `source_href` 改成该译文 `permalink`。实测一个词条配了 `edition` 并同时有 `en`、`fr` 译文（且未给有效 `source_url` 或被覆盖）时，中文页渲染为 `<p class="sep-entry-source">译自 <a href="https://example.com/sub/fr/a/p/" target="_blank" rel="noopener">SEP 英文原文</a>（2nd ed 版）...`——链接文字写的是“SEP 英文原文”，href 却指向法语页！若提供了明确的 `v.source_url`（如 SEP 官网原文 URL），也会被最后一条非默认语言译文 permalink 覆盖掉，失去意义。
  2. 当 `v.source_url` 未写、且 `page.translations` 没有任何非默认语言译文时，`source_href` 保持 `none`/`undefined`，第 24 行传给类型签名 `href: string` 的 `<sep.href>` 组件直接抛类型不匹配，**整个站点构建失败**（fixture `b5` 实测复现）。另 `source_external` 初始写死 `true`，即使 `v.source_url` 是站内相对地址也会加 `target="_blank"`。


## ZS-T03｜中｜原编号 M03｜文档宣称的“父分区覆盖”对 `sidebar/aside/edit_link/last_updated` 全部不生效

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/base.html:109-112,117,153-154`、`content/docs/configuration.md:118-119`、`reference.md:43`。
- 实测：`content/a/_index.md` 的 `[extra]` 写 `sidebar = false`、`aside = false`、`edit_link = false`，子页面不写这些键，构建后子页 `<body>` 仍带 `has-sidebar has-aside`，文末仍有 `sep-edit-link`（fixture `b2`）。
- 原因：`base.html` 中 `has_sidebar` 只看 `sep_cfg.sidebar` 和 `fm.sidebar`；`want_aside` 只看 `fm.aside` 和 `sep_cfg.aside`；`show_edit`/`show_updated` 只看 `fm` 和 `sep_cfg`，都不读第 89–97 行辛苦算好的 `fm_parent`。目前真正支持父分区的只有 `outline` 和 `sep.setting` 管的四个开关（`math`/`lightbox`/`copy_code`/`breadcrumbs`，且只查最近一层父分区）。`configuration.md:119` 把 `sidebar=false`、`edit_link=false` 举例在同一句话后宣称“优先级：页面 → 父分区 → `[extra.sep]` → 内置默认”，属于文档撒谎或实现缺失，二者必改其一。


## ZS-T04｜中｜原编号 M04｜侧栏 id/`aria-controls` 断裂、重复 DOM id 修复无效、双目录第二套按钮无事件

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/partials/local-nav.html:8`、`templates/components/sidebar-data.html:13,21,94-95,103,107-108`、`templates/components/sidebar.html:5`、`static/js/nav.js:105-115,190-215`。
- 实测与代码证据：
  1. 数据驱动侧栏（`nav_mode = "auto"` 且存在 `toc.json` 时的主路径）给 `<nav>` 输出 `id="sep-sidebar-nav-summary"`（fixture `f7` 实测 DOM 中只有这一个 nav id，没有 `sep-sidebar-nav`）。但 `local-nav.html:8` 的抽屉开关按钮写死 `aria-controls="sep-sidebar-nav"`（`aria-controls` 指向不存在的元素，`aria-valid-attr-value` 类问题），`nav.js:108` 打开抽屉执行 `getElementById('sep-sidebar-nav')?.focus()` 也因取不到元素而**不把焦点移进抽屉**。`sep-sidebar.html` 组件固定 id `sep-sidebar-nav` 在双目录并存时若被调用两次还会重复。
  2. `sidebar-data.html:107` 注释声称“2026-12-30 审计 S-03：把父分组 key 并入子级 scope，避免不同父类下同名分组产生重复 dom_id”，但第 95 行算 `dom_id` 时**根本没有用 `scope`**，递归时 `uid_prefix` 也原样下传（第 108 行）。实测两个不同父组下各有一个无 `key`、标题均为 `SameTitle` 的二级分组，生成了两个完全相同的 `id="sep-nav-d-summary-SameTitle-1"`（fixture `a3` 确认重复计数为 2），对应 caret 的 `aria-controls` 同时指向两个重复 id。此外 `dom_key` 只替换空格和 `/`，标题里含换行/制表符时会产生含非法空白字符的 HTML id。
  3. 双目录（`toc.doc` 与 `toc.catalog` 同时存在）时，`nav.js:190` `const navHost = document.querySelector('.sep-sidebar-nav')` 只取 DOM 中第一套目录 nav，后面的 `initGroups(navHost)` 与 `markCurrent(navHost)` 只对第一套执行。第二套（分类目录面板）里的 `[data-nav-caret]` 按钮在模板里正常渲染，但**从未绑定 click 监听器**，切换过去后点折叠箭头毫无反应。`catalog.js` 切回 `summary` 面板时也不处理这个问题。
  4. `nav.js` 的抽屉打开状态没有 `inert` 背景或焦点循环（与导航屏有 `inert` 处理不同），`Tab` 可以直接从抽屉穿到背景正文链接；`is_preamble` 判断在 `sidebar-data.html:21` 用 `group.title == ""`（缺 `title` 字段时不判空），而第 76 行渲染时又用 `default(value="")` 判空，两处口径不一致导致省略 `title` 字段的序言组在 `/summary` 页不会被 `skip_preamble` 跳过。


## ZS-T05｜中｜原编号 M05｜CSP `csp_extra` 拼接缺分号、`<meta charset>` 被推到 1024 字节之后，CSP 文档修法错误

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/partials/csp.html:28`、`templates/base.html:281` 与 `base-bare.html:31`（CSP 在 `head-assets.html` 之前）、`templates/partials/head-assets.html:8`、`MIGRATION-3.2.md` 第 79 行、`deployment.md:203-204`、`content/docs/reference.md:342`。
- 实测与规范证据：
  1. **缺 `;` 分隔**：`form-action 'self'` 与 `csp_extra` 之间只写了一个空格。实测 `csp_extra = "upgrade-insecure-requests"` 生成的 policy 末尾是 `...; form-action 'self' upgrade-insecure-requests`。浏览器会把 `upgrade-insecure-requests` 当成 `form-action` 的一个非法 source 表达式丢弃，独立指令根本不会生效。用户只有碰巧自己在 `csp_extra` 开头手写 `;` 才能绕过，但文档从未说明这一点。
  2. **charset 超窗**：`<meta charset="utf-8">` 在 CSP meta 之后输出，HTML 标准要求编码声明位于文档前 1024 字节内。实测 `csp_extra` 填 1100 个合法字符（`A`）时，`<meta charset>` 起始位置落到**第 1597 字节**；CSP 长度本身默认已近 500 字节，用户只要再写稍长的策略就会超过 1024 字节。应把 `<meta charset>` 放在 `<head>` 绝对第一位（CSP meta 紧随其后仍满足“在任何脚本/资源之前”）。
  3. **文档教了无效的排障方法**：`deployment.md:204` 说遇到 CSP 拦截时把第三方脚本/样式/字体“加入 `allowed_schemes`/`csp_extra`”。实际上 `allowed_schemes` 只过滤模板导航/侧栏链接的 href scheme，**完全不参与 CSP 生成**；而 CSP 规范规定同一条 policy 内重复同名指令时**后面的被忽略**，`csp_extra` 追加在末尾，无法放宽前面已经写死的 `script-src`/`style-src`/`img-src`/`font-src`。`MIGRATION-3.2.md:79` 说内联样式受阻可在 `csp_extra` 追加（指 `style-src`）同样无效（即便不加分号，同名 `style-src` 也会因重复被忽略）。
  4. **外链图片与 CSP 不兼容**：组件 `image` 明确支持 `http(s)://` 远端图片 URL（`content.html:26,46`），Markdown 外链图也是常见用法，但 CSP `img-src` 写死 `'self' data:`（仅 GA 时加 Google 域），开启 CSP 后外链图一律被拦，也没有配置项可扩展 `img-src`/`style-src`/`script-src` 源列表。
  5. 信任配置边界：`csp_extra` 含双引号/换行会 throw（实测/代码 `base.html:59`），但反斜杠或其他控制字符在模板层不拦（文档 `reference.md:342` 声称反斜杠或控制字符也不许，只靠 `sepctl theme-contract` E13 外部检查）。


## ZS-T06｜中｜原编号 M06｜`integrity = true` 并未覆盖全部本地 CSS/JS，文档辩解技术理由不成立

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/partials/analytics.html:28`、`templates/partials/head-assets.html:50-51`、`static/js/footnotes.js`（`loadLittlefoot` 创建 script 处）、`static/js/math.js`（创建 script 处）、`scripts.html:2`、`reference.md:42,374`。
- 证据：`analytics.html:28` 输出的 `<script type="module" src=".../js/analytics.js?...">` **没有 `integrity` 属性**，即使站点设了 `integrity = true`（默认就是 true）。动态加载的 `littlefoot.js` 与 `mathjax/tex-svg.js` 同样未设置 `integrity`；`reference.md:374` 辩解称“动态加载的 MathJax 无法带 SRI”不成立——DOM `HTMLScriptElement` 支持 `script.integrity` 属性（或 `setAttribute('integrity', ...)`），模板完全可以像输出 `sep-mathjax` meta URL 一样输出 hash meta。另外 `giallo-light.css`/`giallo-dark.css` 两条 `<link>` 也无 `integrity`（代码注释解释因为它们由 Zola 生成到产物根、模板阶段拿不到哈希——这个理由对 Zola 生成物成立，应在 `integrity` 选项说明里明确写出白名单，而非笼统说“本地 CSS/JS 输出 sha384 SRI”）。`scripts.html` 头部注释“本地资源全部输出 sha384”同样被 `analytics.js` 证伪。


## ZS-T07｜中｜原编号 M07｜浅色提示块标题与彩色徽标对比度全部不达标，`danger`/`info` 徽标无样式

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`static/css/tokens.css:78-86`、`static/css/components.css:460-515,569-624`、`templates/components/content.html:4-5`。
- 精确计算（WCAG 2.1 相对亮度公式，色值与 `tokens.css` 逐一核对）：
  - 提示块标题 `font-size: 0.9375rem`（15px）、粗体 600，低于大字标准（18.66px 粗体），需 ≥4.5:1。`background: var(--sep-c-*-soft)` 是 rgba 0.1 半透明叠在页面底色上，合成后实测理论对比度：
    - note `#3178c6` 在合成底 `#dfe0e5` 上 **3.44:1**；
    - tip `#2f9e60` 在 `#dee4da` 上 **2.62:1**；
    - important `#8250df` 在 `#e7dce7` 上 **3.79:1**；
    - warning `#b35900` 在 `#ecddd1` 上 **3.64:1**；
    - caution `#c0392b` 在 `#eddad5` 上 **4.04:1**。
  - 同一组五色用于 `.sep-badge.*`（`font-size: 0.75rem` = 12px、字重 500），对比度同样全部低于 4.5:1。暗色主题对应五色在暗底上分别为 5.90–7.10:1（暗色全部达标）。
  - `badge` 组件白名单（`content.html:5`）允许 `danger` 和 `info`，文档（`reference.md:461`）也列出这两个类型，但 `components.css` 只定义了 `note/tip/important/warning/caution` 五种配色，`danger`/`info` 只得到透明边框和默认灰色外观（fixture 输出 `<span class="sep-badge danger">` 但无对应 CSS 规则）。
  - `a11y.css` 与 `tokens.css` 其他主要文字对比度表现良好（如 `--sep-ink-muted` on paper 6.89:1、`--sep-ink-faint` on paper 5.27:1，代码复制按钮对比度注释经核属实），说明只有告警/徽标这一组语义色漏了对比度复算。


## ZS-T08｜中｜原编号 M08｜键盘焦点、搜索结果 ARIA、重复表格停靠与 JS 硬编码多语言文案问题

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`static/css/base.css:54-58`、`static/css/a11y.css`、`templates/partials/search.html:12,19`、`static/js/search.js:95-99,200-238`、`static/js/theme.js:99-107`、`static/js/a11y.js:4-6`、`static/js/math.js:128-140`、`static/js/footnotes.js`（调用 `init` 处）与 `littlefoot.js` 默认 `buttonTemplate`。
- 证据：
  - **forced-colors 焦点消失**：全局 `:focus-visible { outline: none; box-shadow: var(--sep-ring) }`，Windows 高对比/强制颜色模式会强制抹除 box-shadow；`a11y.css` 的 `@media (forced-colors: active)` 只给按钮/链接加了边框，没有给 `:focus-visible` 恢复 `outline`，键盘用户在强制颜色模式下焦点位置不可见。
  - **搜索 ARIA 父子角色错误**：`search.html:19` 的 `<ul id="sep-search-list">` 没有 `role="listbox"`，`search.js` 往里插入 `<li role="option" aria-selected="...">`（`aria-required-parent` 违规），每个 `option` 里又嵌可聚焦的 `<a>`；input 是原生 `<input type="search">`（隐式 role `searchbox`），却配 `aria-autocomplete="both"` + JS 动态 `aria-activedescendant` 并 `setSelected` 切 `li`，未声明 `role="combobox"` 与 `aria-expanded`。虽然 `<ul>` 有 `aria-live="polite"`，但 JS 每次分批回调反复清空/重建列表（最多 10 次/次查询）并让屏幕阅读器频繁重读。回车处理 `input.keydown` 时若 `selected` 为 -1（`items` 非空时初始 setSelected(0)，但 `items` 为空时安全），逻辑本身无明显越界。
  - **表格双停靠**：`theme.js` 把 `.sep-entry-body table` 包进 `div.sep-table-wrap` 并设 `wrap.tabIndex = 0`；紧接着加载的 `a11y.js` 又给 `.sep-entry-body table` 设 `tabindex="0"`。键盘用户经过每个表格要连续停两次，且外层滚动容器没有 `role="region"` 或可访问名。`theme.js` 包装还没覆盖 `.sep-section-block table`（分区卡片页表格只有 `a11y.js` 单独 tabindex）。
  - **JS 硬编码语言文案**：`math.js` 给 `\eqref` 公式链接写 `aria-label` 时直接拼接中文模板 ``公式 (...)``、``公式 ${...}``，英文站同样读中文；`footnotes.js` 调 `littlefoot` 只传了两个开关，未覆盖默认 `buttonTemplate`，littlefoot 默认模板里的 `title="See Footnote N"` 和 SVG `<title>Footnote N</title>` 在所有语言页面都是英文，按钮尺寸 1.15em（约 18px，虽正文内联元素可适用 WCAG 2.5.8 内联例外，但触屏点按偏小）。


## ZS-T09｜中｜原编号 M09｜标题层级与默认图标细节：无标题页空 `<h1>`、首页 H1 探测脆弱、favicon 与 `license_url` 硬绑定

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/page.html:14`、`templates/section.html:7`、`templates/index.html:7-9`、`templates/partials/head.html:7-9`、`templates/partials/head-assets.html:21-24`。
- 实测：无 `title` 的页面（front matter 省略 `title`）输出 `<h1 class="sep-entry-title" ...></h1>`（fixture `b4`），同时 `<title>` 只显示 `config.title`，不区分页面。首页 `index.html:7` 用 `section.content is starting_with(pat="<h1")` 判断是否补隐藏 H1——只要 Markdown 正文在首个 `<h1>` 前有任何字符（如一个短导言段、HTML 注释、`<div>` 包裹开头），就会额外补一个 `.sep-sr-only` H1，造成两个一级标题，与 `reference.md:44`“保证每页恰好一个一级标题”承诺冲突；`reference.md:454` 又规定正文不要写 H1，与首页判断依赖正文自带 H1 的规则自相矛盾（首页正文写 H1 违反正文约定，不写才走隐藏 H1，只有特定内容管线把 H1 放进 `section.content` 才不会重复）。
- favicon 逻辑：`head.html:7-9` 把默认 `<link rel="icon" href="logo.svg">` 放在 `{% if site_license_url %}` 里面——只有配了 `license_url` 才输出默认图标，没配 `license_url` 就完全不输出；若站点同时配了 `[extra.sep.site] icon_svg`，页面又会多出两个互相竞争的 `rel="icon"`，且 `logo.svg` 是主题自带的 SEP CN 红图标。默认品牌图标与许可链接没有任何因果关系，应拆开独立判断。


## ZS-T10｜中｜原编号 M10｜静态重资产 23.18 MB 无条件复制，MathJax 体积注释失真，`fonts.css` 过重

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`theme.toml:61-63` 注释、`static/mathjax/`、`static/fonts/`、`templates/partials/head-assets.html:38-40,53`、`budgets.toml`（`mathjax_mb = 17.5`、`fonts_mb = 5.5`）、`reference.md:72-84,771-778`。
- 实测：主题 `static/mathjax/` 共 **17,575,937 B（16.76 MiB / 17.58 MB 十进制）**，`static/fonts/` 共 **5,597,793 B（5.34 MiB / 5.60 MB 十进制）**，合计约 23.18 MB 十进制。仓库 `budgets.toml` 与 `reference.md:771` 明确写的是 `mathjax_mb = 17.5` 和“17 MB MathJax”，唯独 `theme.toml:62` 注释写成“MathJax 6.3 MB”（若 6.3 指 MiB 也只有实际的一半不到），同一仓库三处数字互相矛盾。
- `math = false`（通用默认）只阻止 `math.js` 进入 `<script>` 标签（实测 `math_script_loaded=false`），Zola 照样把 17.58 MB MathJax 和 5.6 MB 字体复制进每个产物目录；`sepctl prune` 必须事后手工执行且只删 MathJax 不处理其他冗余。即使页面按需下载字体（`unicode-range` 分包机制本身有效），磁盘复制、CI 上传 Pages 产物、GitHub Pages 1 GB 配额都承担全部成本。
- `fonts.css` 单个文件 **143,104 B**（占全部基础 CSS 字节 235,324 B 的 **60.8%**），含 108 条 LXGW @font-face 规则，在每一页 `<link rel="stylesheet">` 同步阻塞加载。此外 `head-assets.html:38-40` 对纯中文页面或完全不用拉丁字体的页面也无条件 `<link rel="preload">` 三个 Source Sans Pro latin 字体（400/600/700），若用户自建字体 CSS 覆盖还会出现预加载用不上浪费带宽。


## ZS-T11｜中｜原编号 M11｜CSS 语法错误、RTL 布局承诺过头与锚点链接悬停死角

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`static/css/layout.css:1026-1029`、`static/css/base.css:24-27,110-115,171-181`、`static/css/layout.css:807` 与 `base.css` 锚点段（约第 242–252 行）、`reference.md:59`。
- 证据：
  - `layout.css:1028` 写了 `padding-inline: 0 var(--sep-pad) 0 0;`——`padding-inline` 最多接受 **2 个值**，写 4 个值整条声明语法非法被浏览器丢弃。作者本意应是 `padding: 0` 加 `padding-inline-end: var(--sep-pad)` 或简写 `padding-inline: var(--sep-pad) 0`（方向相反）。结果 `aside = "left"` 时左栏 TOC 的内边距回退继承 `.sep-toc` 的 `padding-inline-start: var(--sep-pad)`（左侧留空而非右侧），与注释意图相反。
  - `reference.md:59` 宣称“RTL 语言开箱可用”，`<html dir>` 确实由 Zola `text_direction()` 正确输出（Zola 原生用 `unic_langid` 判定方向），但 CSS 大量使用物理方向属性：`base.css` `ul,ol { padding-left: 1.5em }`（RTL 下项目符号在右、左边却缩进 1.5em）、`blockquote` 固定 `border-left` 与左侧 padding、`th,td { text-align: left }`，侧栏抽屉靠 `transform: translateX(-100%)` 收起（RTL 下抽屉在右侧，`translateX(-100%)` 向左平移，虽有 `visibility:hidden` 遮住关闭态不露出内容，但开合动画会从错误的方向滑入）。至少 RTL 排版不能称“开箱可用”。
  - 标题锚点 `.zola-anchor` 默认 `opacity: 0`，CSS 只在 `h2:hover`、`h3:hover`、`h4:hover` 及 `:focus-visible` 显示——**h1、h5、h6 的锚点鼠标悬停永不显示**（`index.html` 文档或页面若有大纲含 5–6 级标题时用户看不到对应锚点链接）。


## ZS-T12｜中｜原编号 M12｜构建期数据 `authors.json` 未纳入默认忽略与演示配置，直跑 `zola build` 即公开

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/authors.html:7`、`zola.toml:20-21`、`MIGRATION-3.2.md` 作者索引段（第 113 行）。
- 实测：在 `content/authors.json` 存在且未配置额外 `ignored_content` 时，`zola build` 会把 `content/authors.json` **原样复制到产物根 `authors.json`**（fixture `b3` 输出目录文件列表中明确出现 `authors.json`）。`MIGRATION-3.2.md` 正文虽然提醒用户加 `**/authors.json`，但本仓自己的演示站 `zola.toml` `ignored_content`/`ignored_static` 只写了 `toc.*` 和 `sidebar*`，漏了 `**/authors.json`，完全依赖 `sepctl site build` 构建后清理；直接按文档跑 `zola build`（README 开发命令第 160 行直接写 `zola build`）就会泄露构建中间聚合数据。


## ZS-T13｜中｜原编号 M13｜Atom 纯文本摘要 HTML 实体二次转义，部分条目缺必需 `<updated>`，顶部注释过时

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/atom.xml:5,18,23-24,34-41`。
- 实测：正文含 `AT &amp; CO and A & B` 时，输出 `<summary type="text">AT &amp;amp; CO and A &amp;amp; B.</summary>`。原因是 `page.content` 已是 HTML（`&` 已编码为 `&amp;`），`striptags` 只去标签不解码实体，随后模板 XML 自动转义又把 `&amp;` 变成 `&amp;amp;`；阅读器解析 XML 一次后向用户展示字面量“AT &amp; CO”。`type="html"` 分支用 `{{ page.summary }}`（第 38 行）转义一次才是正确的 HTML 编码方式；第 5 行模板顶部注释仍写“条目为纯文本摘要、`page.content` 转义成 `type="html"` 文本”，描述的是改版前逻辑。此外页面既无 `date` 又无 `updated` 时 `<entry>` 内没有 `<updated>` 元素，不符合 Atom RFC 4287 必填约束（该缺陷继承自 Zola 内置模板 `builtins/atom.xml`，主题覆盖时未顺手修正，可注明为上游同源问题）。


## ZS-T14｜中｜原编号 M14｜文档与配置注释契约系统性失配（汇总独立文档失真项）

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

以下各项已逐条回源核对，前面各条已详述的代码问题在此不重复展开：

1. **`permalink` 概念错误**：`configuration.md:25` 与 `templates/components/util.html:24` 注释均写“`page/section.permalink` 是根相对路径（如 `/demo/entry/`）”，实际 Zola `make_permalink` 生成的是含 `base_url` 的绝对 URL（实测 `<link rel="canonical" href="https://example.com/sub/a/p/">` 与 `sep.href` 收到的原始值均为绝对 URL；组件能正常工作只是因为 `sep.href` 第 35 行对 `https://` 原样放行）。`reference.md` 多处依赖这一错误描述解释子路径部署。
2. **`<link rel="license">` 条件不符**：`configuration.md:106` 和 `reference.md:277` 都说“`license` 与 `license_url` 同时给出时输出”，模板 `head.html:7` 只检查 `site_license_url`（只有 license 不给 URL 不输出合理，但只给 URL 不给文本也会输出）。
3. **侧栏数据源优先级描述互相矛盾且漏主路径**：`reference.md:39` 写“`sidebar.<lang>.json` → `sidebar.json` 优先于 section 树”，`reference.md:378` 写“`sidebar.<lang>.json` → `sidebar.json` → `sidebar_source` 片段 → 同语言首页 section 树”，两处都漏掉排在最前面的 `toc.doc.*` 和 `toc.*.json`——实际 `partials/sidebar.html:52-72` 顺序为：`toc.doc.<key>.<lang>` → `toc.doc.<key>` → `toc.<lang>` → `toc.json`（另有独立 `toc.catalog` 分支）→ `sidebar.<lang>` → `sidebar.json` → `sidebar_source` 片段（只在前面全空且 `nav_mode != "data"` 时）→ section 树。`nav_mode` 非法值静默按 `"auto"` 处理（`partials/sidebar.html:43-44`）也未在 fail-fast 文档说明。
4. **开关体积表整体虚增 2 倍（跨 Rust 交叉引用）**：`reference.md:76-84` 表中“基础”JS 写 `76.2 KB`、CSS 写 `459.6 KB`、`math` 写 `17.9 KB`；按表中列出的文件在当前 `static/` 的实测字节数计算，基础 JS 合计 **39,027 B = 38.1 KiB**，基础 CSS 合计 **235,324 B = 229.8 KiB**，`math.js` 实测 **9,143 B = 8.9 KiB**——表中数字**恰好约为真实值的 2 倍**（39027×2/1024=76.23；235324×2/1024=459.59；9143×2/1024=17.86）。交叉定位根因：`tools/sepctl-core/src/weights.rs` 扫描 `scripts.html`/`head-assets.html` 里所有 `path='...'` 引用，`get_url(path=...)` 与 `get_hash(path=...)` 中的同一个文件路径被计为两次下载；E17 门禁再拿这个重复计算结果去校验文档表，导致错误的 2 倍体积被“门禁保证”锁死。用户参考“每开关体积”做取舍会被误导（另表内 `math` 开关下的 JS 体积标签也写成整组重复）。
5. **fixture 数量三处互不相同**：`COMPATIBILITY.md:32` 写“18 个契约 fixture”，`reference.md:657` 写“20 个用例”，`CHANGELOG.md` 顶部 Unreleased 段写“夹具计数 30／165／38 → 31／170／39”。
6. **i18n 禁引号规则的理由已过时**：`reference.md:307` 说禁双引号/反斜杠/换行是“沿用旧 CSS 注入防线”，第 792 行信任边界表更直接写“`head.html` 注入 CSS 变量前由 `sepctl i18n` 禁止引号”——但 3.2 起 `head.html` 已删除内联 `<style>` 与提示块 CSS 变量注入（同文件第 58、147、307 行后段自己也承认删除了），安全约束文档理由自相矛盾；同理 `theme.toml` 与 `MIGRATION-3.2` 对 `csp_extra` 禁反斜杠的说法模板层只查 `"`、`\n`、`\r`（`base.html:59`）。
7. **教用户修改主题子模块文件加语言**：`reference.md:352-353` 让用户新增语言时“复制 `static/sep-i18n/en.toml` 为 `static/sep-i18n/<code>.toml`”，这等于教下游用户改主题 git 子模块里的受控文件，与本页 289 行“站点在根目录 `i18n/<lang>.toml` 只写差量、不用整份复制”及第 93–110 行主题词典在 `static/` 的设计直接冲突；正确的通用语言补充方式就是站点根 `i18n/<code>.toml`（`load_data` 会先命中站点根 `i18n/` 层覆盖）。
8. **站点身份/分析配置推荐位置多处口径打架**：`theme.toml:18` 注释说站点身份“不在本表，见站点根 `site.toml`”，完全不提同文件 119–121 行和 README 推荐的新位置 `[extra.sep.site]`；`templates/partials/analytics.html:2` 注释写“配置写在站点根 `site.toml`（推荐）”，而 `zola.toml:162-165` 注释与 `reference.md:403-406` 写的是 `[extra.sep.site.analytics]`，两者并存时 `site` 整表切换又会导致其中一个失效（见 H05）。`configuration.md:100` 注释写 `langs = ["zh"] # 语言过滤；旧名 langs 等价`，“旧名”与现名写成同一个词，不知所指（模板只认 `item.langs`）。
9. **兼容矩阵与历史迁移文件未更新或自相矛盾**：
   - `COMPATIBILITY.md:6` 把 `get_hash` 列为 `<0.23.6` 不支持的原因（`get_hash` 在 Zola 老版本早已存在；真正要求 0.23.6 的是 Tera 2.4 组件/隐式参数、原生 `hidden`/`backlinks`/`reading_time` 等）；第 19–20 行说有脚本断言 `min_version` 同步，第 46 行又说“两处版本号需人工保持同步”。
   - `MIGRATION-1.0.md` §4 教用户运行 `bash scripts/check-i18n.sh` 和 `scripts/fixture-build.sh`，但 `scripts/` 目录在仓库中已不存在；§5 第 41 行称“Zola/Tera 没有 JSON 编码过滤器”（当时基线就是 Zola 0.23.6，而 Zola 0.23.6 注册了 `json_encode`，`presets/sep-cn/page-meta.html:2` 自己也承认有该过滤器）。
   - `MIGRATION-2.0.md` 正文自称“2.0 的迁移计划”，内容是**未按实际 2.0/3.2 落地的计划稿**：主张 `outline → outline_level` 改名（而 3.0 反而删除了 `outline_level` 只留 `outline`）、宣称 `math=true`、`pagefind=true` 为默认（当前均 false）、§5 宣称 URL scheme 过滤已扩展到 `github`/`edit_base`/`logo`/`og_image`（模板直出未过滤，见 L01）。文件顶部没有“历史作废/未执行计划”横幅，只有 `MIGRATION-3.0.md` 侧面提了一句误存往事，用户从 1.x 升 3.x 时极易误读。
   - `MIGRATION-2.0.md` §3 还说词典为“六层合并”而列出的却是 1.x 规则、当前是“主题 3+预设 3+站点 3 共 9 个文件层 + 配置层”（正文把 7 层或 9 层数字写得含混）；`reference.md` 第 288 行说预设词典“只在 `preset` 非空时加载”，代码虽只限 `preset` 非空但只对白名单 `"sep-cn"` 之外的非空值已在 `base.html:55` throw，文档描述与实际白名单语义存在细微出入。
   - `reference.md:25` 写“1.0.0 起契约冻结”，与同文档 3.0/3.2 破坏性变更说明冲突；`standards.md:8` 引用不存在的路径 `rules/standards.json`；`reference.md:42,43` 说 `integrity` 与本地资源 SRI 全量覆盖，与 M06 矛盾；`reference.md:163-164` 安装示例列出 `csp=false` 却没列常用 `sidebar`/`breadcrumbs`（不算错误，略）。
   - `quickstart.md:121-123` 列出的 `site build` 参数块漏掉了 `deployment.md:180` 实际使用的 `--base-url`（跨 CLI 边界，建议与 `sepctl site build --help` 对齐）。


## ZS-T01｜低｜原编号 L01｜非导航链接的 scheme 过滤缺口与 `target` 属性细节

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/components/util.html:27-40`（`sep.href` 第 36 行允许任意匹配 `^[a-z][a-z0-9+.-]*:` 的 scheme 原样通过）、`templates/partials/doc-footer.html:59,74,82`、`templates/partials/header.html:88`、`templates/partials/footer.html:7,9`、`templates/authors.html:35`、`templates/components/nav.html:26,69,110`。
- 说明：主题的威胁模型（`reference.md:784`）把 front matter 与配置文件都归为可信维护者输入，只防正文不可信内容，因此以下不是匿名远程 XSS，但在多作者可改 front matter 的场景或站点仅跑 `zola build` 不跑 `sepctl check-site` 时值得收敛：
  - `doc-footer.html` 的 `prev`/`next` 支持自定义 `{ link, target }`（来自页面 `[extra]`），`link` 交给 `sep.href` 后 `javascript:...` 或 `data:...` 会被原样写进 `href`；`authors.json` 的 `e.url` 同理。`sep.href` 注释甚至写明“数据 scheme 原样”。
  - `site_github`（`header.html:88`、footer 两处）与 `site_edit_base`（`doc-footer.html:59` 与 `source` 直接拼接）在模板中**不做任何 scheme 过滤**，而 `MIGRATION-2.0.md` §5 声称这些字段已纳入过滤；`reference.md:791` 承认要靠外部 `sepctl check-site` 把关。`doc-footer` 的 edit 链接还因无 scheme 白名单导致 `javascript:` 配置在 `target="_blank"` 下生成可执行链接。
  - `item.target` 若指定为命名窗口（非 `_blank`）则不加 `rel="noopener"`（`nav.html:26` 等），现代浏览器只对 `_blank` 隐式 noopener，命名窗口仍可访问 `window.opener`（低危配置面）。


## ZS-T02｜低｜原编号 L02｜`load_data` 与 Tera 使用的剩余性能/无效参数细节

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/base.html:180-205`、`templates/components/setting.html:18`、`templates/partials/breadcrumbs.html:17`。
- 说明：已存在文件的 TOML 解析结果有 `load_data` 缓存（证伪“每页重解析”），但仍有可收敛开销：
  - `base.html` 的三层文件列表 `[en, default_language, html_lang]` 在 `html_lang == "en"` 或 `default_language == html_lang` 时包含重复文件路径，词典 map 每页用 `{...i18n, ...layer}` 合并 9 次（预设开启时），其中多次是重复合并同一张表；`sep_cfg` 未配置的页面仍做 `site.toml`/`sep-site.toml` 两次缺文件探测（缺文件结果不缓存）。在大站点逐页渲染时会累积可观的 HashMap 分配与文件系统 stat 开销。
  - `get_section`/`get_page` 调用传入的 `metadata_only=true` 在 Zola 0.23.6 中不是有效参数（源码无此字段，Tera 忽略多余 kwarg），代码作者误以为用了轻量元数据模式，实际每次都拿全量序列化 section map（好在有 `RenderCache` 缓存）。


## ZS-T03｜低｜原编号 L03｜核心词典死键、未定义导航 `key` 与写死 GitHub 文案

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`static/sep-i18n/en.toml` 与 `zh.toml`、`templates/components/util.html:49`、`templates/components/nav.html:44-45`、`templates/components/sidebar-data.html:126`。
- 证据：脚本交叉比对全部静态 `i18n.<key>` 引用与词典键集——静态引用键全部存在（无拼错死读）；核心 `en` 与 `zh` 键集完全一致、预设 `en` 与 `zh` 完全一致、所有值都是字符串且不含双引号/反斜杠/换行。但存在以下边角：
  - `extra_entries` 在核心 `en`/`zh` 词典都有，任何模板都没有引用（死键）。
  - 演示站 `zola.toml` 导航项写 `key = "nav_home"`、`"nav_docs"`、`"nav_demo"`、`"nav_library"`、`"nav_catalog"`，但这些键**都不在核心词典里**（演示站靠同时写 `labels` 才显示正常）。文档（`reference.md:280`）告诉用户导航标签可用 `key`（翻译键兜底），一旦用户只写 `key = "nav_home"` 不写 `labels`，`sep.nav_label` 输出空串，`nav_bar`/`nav_screen` 第 44 行直接把该导航项**整项隐藏**，而不是回退显示 key 原文（对比 `sidebar-data.html:126` 缺标题时回退 `group.key` 原文，两处行为也不一致）。
  - 核心 `zh` 词典 `edit_page = "在 GitHub 上编辑此页"`（英文是通用的 `Edit this page`），当站点 `edit_base` 指向 GitLab/Gitea 或自托管代码库时中文按钮文案写错平台名。


## ZS-T04｜低｜原编号 L04｜图片尺寸回退与 `og_image` 路径边角

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/components/content.html:59-73,79`、`templates/partials/head.html:33-36`。
- 说明：`image` 多尺寸分支中若 `widths` 数组未按升序给出（例如 `[960, 480]`），循环最后记录的 `last_w` 是最后一个元素而非最大宽度，拼出的 `sizes` 上限像素值不可靠；`widths` 元素若传非数字类型（Tera 数组未约束元素类型）`w <= meta.width` 会抛类型错误。`og_image` 只取 `fm.image`/`site_og_image`/`sep.og_image`，`head.html:36` 对非 `http`/`//` 开头的值一律 `get_url(path=og_image)` 拼到 `base_url` 根下，若用户在页面 `[extra] image = "cover.png"` 放的是与 `.md` 同目录的 colocated 资源图，生成的 `og:image` URL 会指向站点根而 404。


## ZS-T05｜低｜原编号 L05｜标题品牌去重启发式子串误伤

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/base.html:292-297`。
- 说明：为避免标题重复拼接站点名，模板把标题按 `" — "` 切首段，然后做**双向子串包含判断**（`not (doc_head containing cfg_head) and not (cfg_head containing doc_head)`）。当站点名较短（如 `config.title = "数学"` 或英文 `"A"`）而文章标题中出现“数学”（如“数学史概述”）时，文章标题不再追加站点品牌名，标题信息变弱；反过来文章标题很短（如 `"数学"`）而站点名包含该词（`"数学百科"`）时，`cfg_head containing doc_head` 也成立，页面 `<title>` 只剩两个字。启发式去重应限定在精确相等或分隔符结尾匹配，而非任意子串包含。


## ZS-T06｜低｜原编号 L06｜`authors.html` 模板上下文与锚点边角

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/authors.html:14,23,26`。
- 说明：模板第 14 行硬编码 `page.title`，若站点把 `_index.md` 的 `template` 设为 `authors.html`（Zola 按 section 渲染）则输出空 H1；`group.letter` 直接拼进 `href="#letter-{{ group.letter }}"` 与 `id="letter-{{ group.letter }}"`（Tera 会转义引号防注入，但含空格或非 ASCII 字符的 `group.letter` 未做 slug 化，依赖浏览器 URL 编码匹配）。模板内 `load_data(path="content/authors.json")` 写死 `content/` 前缀，与 `toc.*` 已迁移 `static/` 的趋势不一致（放在 `static/` 时不会被这条路径命中）。


## ZS-T07｜低｜原编号 L07｜`sidebar_source` 片段替换后的当前项残留风险与 URL 拼接

- **统一处置状态**：整改中（Z3-A/Z3-B 隔离分支实施，合并并发 v3.2.0 后回填 SHA）

- 位置：`templates/partials/sidebar.html:98-108`、`static/js/nav.js`（`markCurrent` 与 `hydrateSidebar` 函数）。
- 说明：`sidebar_source` 拼 URL 用字符串拼接 `base ~ "/" ~ sub ~ "/" ~ html_lang ~ ".html"`（未用 `get_url`），把文件名格式 `<lang>.html` 硬编码进模板契约（与文档一致但不够灵活）。`hydrateSidebar` 拉取片段并用 `doc.querySelector('.sep-sidebar-nav .sep-nav')` 取第一个 nav 的 `<ul>` 替换当前列表后，`markCurrent` 只给匹配 `location.pathname` 的链接**添加** `is-active`/`aria-current="page"`，**不清除片段自带的首页/其他页面的 `is-active` 或 `aria-current`**。若片段文件是预渲染的静态片段（例如保留了首页或生成时的选中态），替换后会出现多个 `aria-current="page"`；`initGroups` 在替换后对含 `has-active` 的分组强制展开，也可能把片段源页的分组展开状态带过来。另外 `hydrateSidebar` 同样只处理第一个 `navHost`，双目录与 `sidebar_source` 混用时第二套目录不会被替换。


## ZS-R01｜严重｜原编号 COR-01｜文件名 slug 无冲突检测导致同批静默覆盖；CJK 名称塌缩为 untitled 且 URL 与目录错配（实测复现）

- **统一处置状态**：待实施（Z1 构建器 CJK 碰撞失败关闭与文件名映射修复，主代理统一收口）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:1171-1194, 1292, 1494-1498, 2776-2799, 3936-3966; tools/sepctl-site/src/toc_build.rs:120-129
- **严重度与理由**：**严重** —— 直接破坏源内容/暂存页面完整性或使核心质量门禁长期处于零执行状态，影响面为核心构建与合入门禁主链路。
- **证据**：slug_component 只保留 ASCII 字母数字（转小写）、`-`、`_`，其余连续非字母数字折成 `-`，空结果改为 `"untitled"`；`staged_name` 对目录 parent 不做 slug 直接 join，但文件名用 slug_component；`url_for` 则对目录每一段做 slug_component。全链路没有任何目标路径或 URL 冲突登记表。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：隔离实测（用已编译 sep-site-builder.exe 跑临时内容树）：`zh/哲学/甲.md` 与 `zh/哲学/乙.md` 都写成 `content/哲学/untitled.md`，后处理者覆盖先处理者（实测产物 title 只剩“甲”，另一篇永久丢失）；`a/foo.bar.md` 与 `a/foo-bar.md` 同写为 `a/foo-bar.md`；同目录 `index.md` 与 `README.md` 都映射 `_index.md`。更甚者，实测 `content/哲学/untitled.md` 的 front matter 是 `path = "untitled/untitled"`、`aliases = ["/zh/untitled/untitled/"]`，而 TOC 中链接却是 `/哲学/untitled/`——页面真实 URL 与 TOC 链接不一致，两个不同中文目录还会生成相同的 `path = "untitled/..."` permalink 冲突。
- **修复建议**：废除有损 slug 做文件名的做法：暂存文件名默认保留源文件名 stem（或 URL 编码路径），front matter `path` 与 URL 统一由同一 slug 函数生成；建立全局 `HashMap<PathBuf, 源文件>` 与 `HashSet<URL>` 冲突表，任何重复输出路径、重复 permalink、大小写折叠冲突立即构建报错并列出两个源文件路径。
- **实测状态与置信度**：隔离实测复现（输出文件清单、title 覆盖结果、front matter path 与静态 TOC 链接均已核对）。置信度极高。


## ZS-R02｜严重｜原编号 COR-05｜wrap_math 跨段吞正文、两套数学状态机口径分裂、缩进代码块被当正文改写（实测复现）

- **统一处置状态**：待实施（builder 正文改写与 TOC 逻辑修复，列入主代理 tools 收口）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:3254-3414, 3416-3494, 3567-3660
- **严重度与理由**：**严重** —— 直接破坏源内容/暂存页面完整性或使核心质量门禁长期处于零执行状态，影响面为核心构建与合入门禁主链路。
- **证据**：（1）`wrap_math` 对 `$$` 与 `\[` 的 `find_close` 使用 multiline=true，搜索范围是 `&rest[open_len..]`（当前位置到整篇末尾）——未闭合开标记会把后续整段正文包进 `<span class="sep-math sep-math-display">`。（2）`transform_segment` 自带 `MathMode` 状态机（按行内成对判断 `$`，闭标记 `\$` 检查前 1 字节），`wrap_math` 又在 transform 之后另跑一套状态机（`math_open` 对 `$` 要求下一个字符非空白、`needs_wrap` 敏感字符表不含 `^`），两套规则对同一文本的起点/终点判定不同。（3）围栏识别只比较 trim 后前 3 个字符（``` 与 ~~~），不处理 4 反引号嵌套围栏、引用块 `> ``` `、HTML `<pre>` 块，也完全不处理 4 空格缩进代码块。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：隔离实测输出（原文见证据片段）：未闭合 `$$未闭合公式` 跨空行吞掉下一段 `第二段仍然重要 $y_1$ 不应被吞` 与 `$$`，生成 `<span class="sep-math sep-math-display">$$未闭合公式 ... $$</span>z=1$$`，把段落正文变成数学公式且跨段内嵌 span 破坏 HTML 段落结构；缩进代码行 `    $code_1$ 与 x^{2}` 被改写成 `    <span class="sep-math">$code&#95;1$</span> 与 x<sup>2</sup>`（代码内容被 HTML 标签和实体污染）。
- **修复建议**：不要用自写双状态机改 Markdown：接入标准 CommonMark 解析器（pulldown-cmark 已在 Zola 侧，或 Rust 侧直接引入 pulldown-cmark）按 Event 流区分代码块、行内代码、HTML 块、文本事件，只对非代码文本的 TeX 定界符做包装；`$$`/\[` 闭标记搜索限制在段落块内或按行扫描并记录未闭合告警；缩进代码、引用块内代码、HTML 块一律原样透传；优先使用 Zola/MathJax 原生 `$`/`\(` 支持配合 Markdown 数学扩展而非 HTML span 预包。
- **实测状态与置信度**：隔离实测复现（builder 输出正文逐字核对），两套状态机差异逐行确认。置信度极高。


## ZS-R03｜严重｜原编号 GAT-01｜CI 门禁清单完全不执行 cargo test：376 条 Rust 测试仅靠 PR 模板手勾，实测已抓到失败测试仍照绿

- **统一处置状态**：部分已落地（gates.toml 已加 cargo test 与 clippy browser feature，提交 bde6cd5）；flaky server 修复与 EXPECTED_GATE_COUNT 常量待合并同步

- **位置**：e65d68da9660: tools/gates.toml:45-228; .github/workflows/ci.yml; .github/PULL_REQUEST_TEMPLATE.md:7
- **严重度与理由**：**严重** —— 直接破坏源内容/暂存页面完整性或使核心质量门禁长期处于零执行状态，影响面为核心构建与合入门禁主链路。
- **证据**：grep 全仓 `.github/` 与 `tools/gates.toml`：`cargo test` 只出现在 `PULL_REQUEST_TEMPLATE.md:7` 的人工 checklist `- [ ] cargo test --locked ...` 中，21 个门禁（build、clippy、fmt、fixtures 等）没有一个运行 `cargo test`。clippy `--all-targets` 只编译测试目标不运行断言。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：大量核心安全与算法断言（路径越界、链接解析、TOC、门禁自检）在 CI 从未被执行。实证后果：本次审计隔离执行 `cargo test --locked --workspace`，第一遍即失败退出（exit 101）：`sepctl-browser` 的 `server::tests::stalled_reader_does_not_block_other_requests` 在 server.rs:615 读响应头 5 秒超时（OS error 10060），91 过 1 失败；且 cargo 默认 fail-fast 中止了后续 crate 测试目标，前面的 18+10+8 与这 91 共 127 个通过、1 个失败，后面的 `sepctl-core`（173 个）、`sepctl-site`（68 个）与集成测试根本没跑。即便用 `--no-fail-fast` 第二遍全量跑（376 通过 0 失败，exit 0）证明它是 Windows 并发负载下的不稳定测试，没有 cargo test 门禁 CI 也完全发现不了。
- **修复建议**：立即在 `gates.toml` 增加 `cargo-test` 门禁（三腿等价：`cargo test --locked --workspace --no-fail-fast` 或拆文本 `cargo test -p sepctl-core -p sepctl-site -p sepctl` 与 browser 分片测试，避免浏览器单测拖慢文本腿但必须在 linux/browser 腿跑齐），并将 `cargo test` 失败阻断合并；同时排查并消除 `stalled_reader` 的 5 秒脆弱超时（增加重试/事件同步替代固定 sleep 300ms + 读头超时）。
- **实测状态与置信度**：本机实测复现首跑 exit 101 与二遍 376 全过，CI/gates 全 grep 核实无 cargo test。置信度极高。


## ZS-R04｜高｜原编号 BLD-01｜Zola 安装无 SHA-256 钉值且构建器不校验版本；vendor-pins 把 min_version 误当下限以上的唯一版本

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: .github/actions/site-build/action.yml:17-20, 39-40; tools/sepctl/src/cmd/sitecmd.rs:217-234; tools/sepctl-core/src/vendor_pins.rs:274-344
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：Zola 通过 `taiki-e/install-action` 按 `zola@${{ inputs.zola-version }}` 安装（仅版本字符串，无 sha256 输入；同 action 内 Pagefind 却专门做了 SHA-256 校验）；`sitecmd` 直接 `Command::new("zola")` 调用，只在失败 stderr 里提示“需 Zola 0.23.6”，从不运行 `zola --version` 比对。`vendor_pins::check_min_version` 强制所有 `zola@x.y.z`、`ZOLA_VERSION: "x.y.z"`（只认双引号）与 `zola-version` 后 8 行内的 `default:` 必须等于 `theme.toml` 的 `min_version`。
- **影响范围**：执行 `sepctl site build`、CI 安装步骤或经 `proc` 调起外部子进程的本地开发与 CI 构建环境。具体后果：上游 GitHub release 资产被替换时 Zola 没有项目侧摘要校验（完全信任 install-action 与 release 页面）；用户本地跑任意版本 Zola（包括不兼容的旧版）都能进入 builder，直到模板莫名报错。`check_min_version` 把“最低支持版本”当成“唯一允许测试的版本”，导致 CI 不能测试更高 Zola 版本——这正是 canary 腿名存实亡的根因之一。
- **修复建议**：给 Zola 也固定版本 + 官方 release SHA-256 校验（或钉 digest 的安装参数），在 action input 与 vendor-pins 同步校验；`sitecmd` 启动时先 `zola --version` 解析 semver 并断言 `>= theme.min_version`；`vendor-pins` 改为断言 `zola@` 版本 >= min_version（CI 主腿可等于 min_version，另设专门 latest 腿并豁免该断言），解析 YAML 改用 serde_yaml 或严格行规则。
- **实测状态与置信度**：workflow 与代码静态精读确认。置信度高。


## ZS-R05｜高｜原编号 BLD-02｜Pagefind 在 site build 缺二进制时 fail-open 放行上线，在 browser --build 却 fail-closed，两种口径相反且不校验 extended 构建

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/cmd/sitecmd.rs:249-263; tools/sepctl/src/cmd/browser.rs:526-555; .github/workflows/gates.yml:190-195
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：`sitecmd` 中 `Command::new("pagefind")...status()` 若返回 `Err`（PATH 里找不到 pagefind），只打 `warn: 未运行 Pagefind...` 然后继续执行并可能返回 EXIT_OK；只有进程启动后退出码非 0 才失败，且不检查 `public/pagefind/pagefind.js` 是否真的生成，也不校验当前 pagefind 是否为 extended 分词版本。`browser.rs` 的 `index_search` 相反：找不到 pagefind 直接失败，注释明确批评“把 pagefind 从 PATH 剔掉套件照样绿”是假绿。
- **影响范围**：执行 `sepctl site build`、CI 安装步骤或经 `proc` 调起外部子进程的本地开发与 CI 构建环境。具体后果：下游站点 `pagefind = true` 的部署若 PATH 里漏装 pagefind，`sepctl site build` 会成功产出带搜索 UI 但没有索引文件的站点并正常部署，线上搜索 404 失效。另外 `gates.yml` 中 `if: matrix.id == 'browser'` 的 Pagefind 安装步骤永远为假（matrix 已通过 `--except browser` 排除了 browser），是死步骤。
- **修复建议**：统一策略：`site build` 在 `!skip_pagefind` 时找不到 pagefind 一律失败（或仅在显式配置 `pagefind` 为 false 时跳过），运行 `pagefind --version` 并验证产物 `pagefind.js` 存在；如需兼容无搜索站点，应由站点配置 `pagefind` 开关决定是否必须生成索引而不是静默放行。删除 gates.yml 永不命中的安装步骤。
- **实测状态与置信度**：代码逐行精读确认两处逻辑相反。置信度高。


## ZS-R06｜高｜原编号 BLD-04｜proc.rs 超时只 kill 直系子进程不杀进程树，随后 join 读管道线程可能永久挂死，stdout/stderr 无上限缓冲

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/proc.rs:101-187
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：超时分支执行 `let _ = child.kill(); break child.wait()...;`，随后无条件调用 `collect(stdout_reader)` 和 `collect(stderr_reader)`，对 reader 线程 `handle.join()`。reader 线程内部是 `pipe.read_to_end(&mut buffer)`。
- **影响范围**：执行 `sepctl site build`、CI 安装步骤或经 `proc` 调起外部子进程的本地开发与 CI 构建环境。具体后果：若子进程（如 cargo、cmd、node 包装器）派生了孙进程并继承了 stdout/stderr 管道写端，超时杀掉直系 child 后孙进程仍存活并持有管道写端 -> reader 线程一直阻塞在 read_to_end，主线程 `join()` 永久挂死，“超时强杀”形同虚设；Windows 下 cargo run 派生的 exe、浏览器子进程等都可能脱离直系 PID 继续运行（孤儿进程）。无上限 Vec 缓冲在子进程失控刷输出时还会导致内存耗尽。超时返回 Err 只带 stderr 尾 20 行，丢失 stdout 与完整上下文。
- **修复建议**：引入进程组/Job Object 管理（Unix 设 process group 并对组发 SIGKILL；Windows 创建 Job Object 配 KILL_ON_JOB_CLOSE 或 timeout 时用 `taskkill /PID /T /F` 杀树）；先 kill 树再收集并给 reader join 加上超时上限（或共享环形缓冲线程而非阻塞 join）；限制单管道最大保留字节（如 16 MiB 环形/截断保留头尾）。
- **实测状态与置信度**：代码机制分析确认（Rust std 与 OS 管道语义明确）；未实际构造恶意孙进程挂死演示。置信度高。


## ZS-R07｜高｜原编号 BRW-01｜页面就绪未完成（readyState 未达 complete）与布局跳过不导致失败，L1 30s/20s 超时常量未接线

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-browser/src/ready.rs:11-16, 23-50; tools/sepctl-browser/src/lib.rs:265-276, 1196-1233, 517-520; tools/sepctl-browser/src/launch.rs:203-205
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：（1）`ready::wait_script()` 在 `document.readyState` 等待超过 L3（8s）仍未到 `complete` 时返回 `{ ok: false, docComplete: false, reason: "readyState" }`。（2）`lib.rs` 调用处只检查 `if let Ok(evaluation) = page.evaluate(ready::wait_script()).await && let Some(value) = evaluation.value()`，然后只看 `layout::skipped_reason(value)` 把 `result.layout_skipped = Some(reason)` 记录，从不检查 `value["ok"]`，也不设 `navigation_error` 或失败项（字体 500ms 超时与 MathJax 超时同理只改字符串字段）。（3）`RunReport::load_failed` 只检查 `navigation_error`、`verdict.failed()`、`dom`、`nojs`、`layout`、`theme_mismatch`、`axe::exceeds`——不含 `layout_skipped`、不含 `ready_state != Some("complete")`、明确不含 `stall`。（4）`PAGE_TIMEOUT = 30s`（注释说“单页加载总上限（ARCH §4.1：30 s）”）与 `L1_TIMEOUT_MS = 20_000`（模块头写 L1 文档事件层）在整个代码库里均无引用（死常量）；实际 BrowserConfig `request_timeout` 是 120s，外层没有任何包裹 `load_one` 的总超时 `tokio::time::timeout`。
- **影响范围**：`sepctl browser` / `sepctl visual` 浏览器套件运行期间的 Chrome 进程与 profile、CDP 采集数据完整性、axe/布局/性能门禁结论。具体后果：一个因为资源挂起导致 8 秒内一直停在 `readyState=interactive` 的页面，会跳过布局横向溢出断言（只留一个 `layout_skipped` 备注），只要 console/network 当时还没报错，`load_failed` 就返回 false、门禁退出 0——“页面根本没加载完”被当成测试通过；单页因 CDP evaluate 卡住最长可耗 120s×多次请求，破坏 15 分钟 job 预算。
- **修复建议**：当 L3 返回 `ok: false`（非明确允许的环境超时类且没有其它断言覆盖）时，对 `ready_state` 未达 complete 直接判加载未就绪失败（或将 `layout_skipped` 纳入非 perf 非 `--only` 窄化模式下的失败条件）；`load_failed` 显式检查 `ready_state`（在 JS 启用且非预期 hang 夹具时要求 `Some("complete")`）；真正用 `tokio::time::timeout` 包住整个单页 `load_one` 实现 `PAGE_TIMEOUT`（或修正 ARCH/注释约定为合理上限，同时保证超时分支也关闭 page）；删除未使用的 L1 常量或实现 L1 事件等待。
- **实测状态与置信度**：代码逐行追踪与全仓 grep 常量引用确认。置信度高。


## ZS-R08｜高｜原编号 BRW-02｜CDP 域 enable 与 console/log/exception 订阅失败被 `let _`/`if let Ok` 静默吞掉，axe evaluate 失败当 0 违规通过

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-browser/src/lib.rs:890-895, 912-998, 1298-1326; tools/sepctl-browser/src/axe.rs:72-93
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：（1）`RuntimeEnable`、`LogEnable`、`NetworkEnable`、`PageEnable`、`AuditsEnable` 五个 `page.execute(...)` 全部 `let _ = ... .await` 丢弃结果——`lib.rs` 模块头第 3 条原则明确写“`Log.enable` 是必需项：CSP 违规只在 Log 域，Runtime.consoleAPICalled 看不到”，但当 LogEnable 失败时代码不报错继续跑，CSP 违规就永远收不到。（2）console、log、issues、exceptions、dialogs 五个事件订阅都是 `if let Ok(mut stream) = page.event_listener...`：订阅 Err 时既不设 `navigation_error` 也不重试（只有网络四流订阅失败在 1148-1150 行显式设置了 `navigation_error`）。（3）axe 阶段条件 `if options_axe.is_some() && !options.no_js && !task.perf && result.navigation_error.is_none() && let Ok(evaluation) = page.evaluate(axe::run_script()).await && let Some(value) = evaluation.value()`：当 CDP `evaluate` 返回 `Err`（超时、执行上下文销毁、渲染进程崩溃）或返回 `None` 时，整条链式条件静默为假，跳过整个 if 块——`result.axe` 保持空 vec，`result.axe_ran` 保持 false，而 `load_failed` 不检查 `axe_ran` -> 该页 axe 检查算 0 违规通过。（4）`Threshold::from_fail_on("any")` 与 `"moderate"` 映射完全相同（都是 critical=0/serious=0/moderate=0，minor 不参与），`--fail-on any` 名字暗示“任何级别”却漏掉 minor impact。
- **影响范围**：`sepctl browser` / `sepctl visual` 浏览器套件运行期间的 Chrome 进程与 profile、CDP 采集数据完整性、axe/布局/性能门禁结论。具体后果：浏览器测试最忌讳的“采集器自己坏了却报 0 缺陷”假绿：Log 订阅失败则 CSP 失守；axe 在 MathJax 重页或 CDP 抖动下 evaluate 超时则该页直接免做可访问性检查且仍绿；用户传 `--fail-on any` 以为连 minor 无障碍问题都抓实际不抓。
- **修复建议**：对非显式关闭的采集面一律 fail-closed：LogEnable/RuntimeEnable/PageEnable 失败直接设 `navigation_error`（或返回内部错误 4）；所有默认开启的事件流订阅失败同网络流一样报错；把 axe 运行改为显式 match：期望运行 axe 的页面只有在 `axe_ran == true`（且 value.ok == true）时才可判绿，evaluate Err/None/缺失一律判失败（或按环境错误码处理但绝不可 exit 0）；为 `Threshold` 增加 minor 维度并令 `any` 含 minor（或在 `--help` 明确 `any` = critical+serious+moderate 不含 minor）。
- **实测状态与置信度**：代码条件链逐行确认；`load_failed` 不含 `axe_ran` 已核对。置信度高。


## ZS-R09｜高｜原编号 BRW-03｜Chrome 关闭未等进程退出即删 profile、重试共用同一 user-data-dir、早退路径不关 browser，且 visual 多错误分支不关 page

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-browser/src/lib.rs:507-543, 675-681, 724-730; tools/sepctl-browser/src/visualrun.rs:115-128, 256-370
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：（1）`Browser::launch` 失败重试循环（0..2）对两次尝试使用同一个 `profile` 路径：第一次启动失败如果留下半初始化的 Chrome 进程还持有 `ProcessSingleton` 锁，500ms 后第二次启动会在同一 profile 上直接撞单实例锁（且第一次 `user_data_dir` 下可能已有残留锁文件）。（2）结束阶段 `let _ = browser.close().await; handler_task.abort(); ... remove_dir_all(&profile)`：`browser.close()` 结果忽略，未显式等待 Chrome 子进程句柄退出（chromiumoxide `Browser::close` 通过 CDP 请求关闭，不保证返回时 OS 进程已退出）就立即删 profile（删除错误吞掉），容易残留孤儿 Chrome 进程和锁定的 profile 目录。（3）`run()` 在 Chrome 启动后的 `profile_only && perf_tasks.is_empty()` 分支直接 `return Err`（679-681），不执行 `browser.close()`、不 abort `handler_task`、不清理 profile；`Browser` 若不做可靠的 kill-on-drop 保证，进程内依赖方就留下活 Chrome。（4）`visualrun::capture` 在 `new_page` 成功后，导航失败（307-308）、evaluate 失败（309-314）、跨源样式表（339-343）、样式表未生效、无样式表、`screenshot` 失败、`decode_png` 失败等十余个 `return Err` 分支都在 `page.close().await`（370 行）之前返回，失败页面的 Target 一直开着累积到整场巡检结束。
- **影响范围**：`sepctl browser` / `sepctl visual` 浏览器套件运行期间的 Chrome 进程与 profile、CDP 采集数据完整性、axe/布局/性能门禁结论。具体后果：CI 上 Chrome 启动偶发 exit 21 时（代码注释自承曾复现），重试因共享 profile 锁而失败率更高；长跑任务或反复本地调试后残留 chrome 进程和 profile 目录；visual 大面积失败（如配置错导致全部页面跨源报错）时 Chrome 同时挂着几十上百个未关闭 tab，内存与句柄飙升进一步导致后续 case 超时假错。
- **修复建议**：每次 launch 尝试使用独立的 `TempDir` profile（或重试前彻底清理上一次 profile），成功后由 `TempDir` guard 持有；用 RAII wrapper 封装 `Page`（`impl Drop` 或 scopeguard 确保任何返回路径都尝试 `page.close().await`——异步 Drop 可用 scopeguard 触发 spawn close 并在收尾统一 drain）；用 `browser.close().await` + 显式等待/终止 Chromium 子进程句柄后再 drop `TempDir`；消除 Chrome 启动后的无收尾早退 `return Err`（提前校验所有前置条件后再启动浏览器，如把 perf 任务非空检查挪到 launch 之前！）。
- **实测状态与置信度**：代码控制流精读确认（launch 前完全可计算 perf_tasks，却被放到 launch 之后才检查，属实结构缺陷）。置信度高。
