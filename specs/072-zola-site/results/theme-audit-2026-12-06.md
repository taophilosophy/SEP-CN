# 072 主题全量复核与去 hack 记录（2026-12-06）

用户要求：不计成本研读 Zola 0.23.6 源码与文档、主流 Zola 主题做法（至少 10 个），盘点本主题全部实现点，
逐项判定“复用内建能力／最佳实践／hack”，实证关键假设，并按结论实施改进、回归、部署与留档。

## 0 范围与方法

- **引擎**：Zola 0.23.6（`/c/Users/ykla/.cache/zola/zola.exe`，主题 `min_version = "0.23.6"`）。
- **源码**：`components/config/src/config/mod.rs`（theme extra 合并）、`components/config/src/theme.rs`、
  `components/site/src/queue.rs`（404 只渲染一次）、`components/templates/src/lib.rs`。
- **官方文档**：模板函数（`load_data`／`get_url`／`get_section`）、文件搜索顺序、Sass、Markdown 选项、
  多语言、主题创建、404、搜索。
- **对照主题**：tabi（welpo）、abridge（Jieiku）、anemone（Speyll）、adidoks（aaranxu）、even（getzola）、
  duckquill（daudix，Codeberg）。
- **本地验证**：主题演示站 12 页；壳仓全量 4,329 页／58 sections；Pagefind 1.6.0；CDP 量测。

## 1 关键假设实证

| 假设 | 证据 | 结论 |
| ---- | ---- | ---- |
| `theme.toml` 的 `[extra]` 与站点 `[extra]` 递归合并，站点优先 | 源码 `add_theme_extra` 逐键 `merge`；Zola 单测 `can_merge_with_theme_data_and_preserve_config_value`。壳仓把 `themes/zola-sep/theme.toml` 的 `[extra.sep] outline` 临时改为 `[2,4]` 后重建，`/en/a/abduction-peirce/` TOC 出现 `sep-toc-h4`；还原后消失 | 成立；主题默认值放 `theme.toml`，站点可覆盖 |
| `compile_sass = false` 是否有副作用 | 官方文档：主题目录下的 Sass **始终编译**；站点 `sass/` 需 `compile_sass = true`。本主题与壳仓均无 `.scss/.sass`（`find` 计数 0） | 无副作用；保持 false，注释写明 |
| feed 数量与 self 链接 | 临时把演示配置顶层 `generate_feeds` 改 true：只生成根 `atom.xml`；再给 `[languages.en]` 加 `generate_feeds = true`：生成 `atom.xml` 与 `en/atom.xml`，两者 `rel="self"` 分别指向 `/atom.xml`、`/en/atom.xml` | 多语言 feed 必须逐语言开启；本站 `generate_feeds = false` 属有意关闭（阅读站不提供订阅） |
| 图片懒加载 | 壳仓 `[markdown] lazy_async_image = true`；产物 `<img … decoding=async loading=lazy …>`（如 `en/a/action-perception/`） | 原生能力生效 |
| 资源缓存指纹 | `get_url(..., cachebust=true)` 产物形如 `components.css?h=173c8fef…`；主题 CSS/JS/MathJax/littlefoot 全部加指纹 | 生效；主题更新不再命中旧缓存 |
| 404 语言 | 源码 `render_404` 只产出根 `404.html`，`Job::NotFound` 全站一次；官方 404 文档无按语言模板 | 成立；本站改为静态列出全部配置语言 |
| `load_data` 读站点根文件 | 官方文件搜索顺序首查 `$base_directory + $path`；缓存按文件 mtime；tabi／abridge 均用 `load_data("i18n/…toml")` 并回退主题目录 | 成立；`sep-site.toml` 与 `i18n/*.toml` 都走此机制 |
| `get_url(path='/', lang=…)` 回当前语言首页 | 壳仓英文页品牌链接输出 `https://taophilosophy.github.io/en/`，中文页 `/` | 成立；替代全局 `config.base_url` |

## 2 实现点盘点

分类：**N**＝复用 Zola 内建；**B**＝主题层最佳实践；**C**＝自定义增强（有理由）；**H**＝hack（已处置或无）。

| # | 实现点 | 现状 | 判定 | 处置 |
| -- | ---- | ---- | ---- | ---- |
| 1 | 页面/分区模板、`page.toc`、`page.lower/higher`、`section.subsections/pages` | 原生变量 | N | 保留 |
| 2 | 多语言 URL/`page.translations`/`hreflang` | 原生 | N | 保留 |
| 3 | Markdown 脚注、GitHub alerts、外链类、标题锚点、图片懒加载 | `[markdown]` 原生选项 | N | 保留 |
| 4 | 标题锚点模板 | `anchor-link.html` | B | 需自加载文案（无 `config` 上下文），已处理 |
| 5 | 主题默认配置 | `theme.toml [extra.sep]` | N/B | 仅保留 `outline` 默认 |
| 6 | 站点身份（品牌/导航/仓库/编辑/OG） | `sep-site.toml` + `load_data` | B | 从 `zola.toml`／构建器注入迁移出来 |
| 7 | 界面文案 | 主题 `i18n/zh.toml`、`en.toml` + `load_data` | B | 不再要求站点复制 `[translations]` |
| 8 | 导航菜单 | Tera 组件 + `sep-site.toml` | B | 无原生菜单；按主流主题做法 |
| 9 | 侧栏树/折叠 | `get_section` 递归 + 组件 + sessionStorage | B/C | 保留；组件带 `lang` |
| 10 | 页内大纲跟随 | `page.toc` + 小型 JS | B | 修 `absoluteTop`／底部判定 |
| 11 | 深浅色 | 内联初始化 + `theme.js` | B | 修“初始化也写 localStorage” |
| 12 | 搜索 | Pagefind（构建后索引） | C | Zola 内置 elasticlunr 需自带词干，中文分词不足；保留 |
| 13 | 数学 | MathJax 按需加载 | C | 无原生数学；保留离线自托管 |
| 14 | 脚注气泡 | littlefoot + DOM 适配 | C | 渐进增强，失败回退原生脚注；保留并记录风险 |
| 15 | 根 404 | 静态列出 zh/en | B | Zola 0.23.6 单 404 的平台约束；同 tabi/abridge |
| 16 | 分享卡片 OG/Twitter | 主题模板 | C | 站点自身需要；VitePress 旧站也不生成 |
| 17 | 提示块/徽标/图片/图注组件 | Tera components | N/B | 保留 |
| 18 | CSS/JS 资源 URL | `get_url(cachebust=true)` | B | 已加指纹 |
| 19 | 短代码 | 无 `templates/shortcodes` | — | 全部用 Tera 组件 |
| 20 | Sass | 无 sass 源；`compile_sass=false` | N | 原生 CSS，注释说明 |
| 21 | feed | `generate_feeds=false` | N | 有意关闭；已实证多语言开启方式 |
| 22 | `[languages.*]` 标题/描述 | 原生 | N | 保留 |
| 23 | URL 别名（`/zh/…` 重定向） | Zola `aliases` | N | 保留；Pagefind 自动忽略无 `<html>` 的别名页 |
| 24 | 构建器 | Rust 暂存正文/锚点/版本钉 | B | 不再注入站点身份，恢复纯内容职责 |
| 25 | CI | `taiki-e/install-action` + SHA 钉 action | B | 主题与部署仓已改 |

## 3 发现与处置（本轮已实施）

1. **站点身份曾被写死／注入**：`zola.toml` 的 `[extra] brand/nav/...` 与构建器 `SiteConfig` 都承载身份，
   英文页品牌只能是中文。改为 `sep-site.toml`（品牌/副标题/导航/仓库/编辑/OG，按语言表），
   主题 `load_data` 读取；构建器删除 `SiteConfig` 与 `--site`，主题演示站自带同名文件覆盖契约。
2. **界面文案耦合站点配置**：原先须在 `zola.toml` 复制 49 个翻译键。改为主题 `i18n/zh.toml`、
   `i18n/en.toml`（各 57 键），`load_data` 读取；站点根 `i18n/<lang>.toml` 可整份覆盖。
   `trans()` 调用清零；组件用 `@i18n` 隐式参数；`anchor-link.html` 无 `config` 上下文，单独回退。
3. **英文页品牌链到中文首页**：`config.base_url` 改为 `get_url(path='/', lang=lang, trailing_slash=true)`。
4. **根 404 只有中文**：改为静态 zh/en 双区块（无脚本嗅探；Zola 只生成一个根 404）。
5. **资源无缓存指纹**：CSS/JS/MathJax/littlefoot 全部 `cachebust=true`；littlefoot 地址经 meta 注入。
6. **深浅色初始化固化系统偏好**：`applyTheme` 仅在用户点击时写 `localStorage`；系统偏好变化继续跟随。
7. **题区硬编码 `en`/`zh`**：镜像/译文改按 `page.lang != default_language`；作者分隔与版次格式入 i18n。
8. **标题重复**：`doc_title == config.title` 时不再拼接站点名。
9. **大纲位置计算脆弱**：`offsetParent` 累加改为 `getBoundingClientRect()+scrollY`；底部用 `scrollHeight`。
10. **CI 安装 hack**：`curl | tar` + `sudo install` 改为 `taiki-e/install-action`（`zola@0.23.6`，
    action 按 SHA 钉）；壳仓部署工作流其余 action 也全部钉 SHA。
11. **首页起点高度**：<80rem 首页恢复本地导航条；390/768/1024 与分类目录内容起点一致。
12. **旧栈名称**：主题模板/CSS/JS/README/演示内容、壳仓构建器注释与 `.gitignore` 已清除
    `VitePress`／`Vue` 字样；`NOTICE` 的许可归属与 `CHANGELOG` 历史记录保留（非源码/注释）。

## 4 保留的自定义与理由

- **Pagefind**：Zola 内置 elasticlunr 需逐语言 JS 词干，中文分词不足；本站 2 语言 2,458 页／831,040 词，
  索引 104.7–191.9 s，属已知预算。
- **MathJax**：Zola 无数学渲染；按需加载，无数学页不下载 1.8 MB。
- **littlefoot**：先扫描原生脚注再改写为 littlefoot 结构；脚本失败时保留 Zola 原生文末脚注。
  依赖 Zola 脚注 DOM 结构，列入回归观察项。
- **双语 404**：平台约束下的静态方案；不用 JS 路径嗅探。
- **OG/Twitter**：Zola 无内建社交卡片，站点需要。

## 5 验证

| 项 | 结果 |
| ---- | ---- |
| 主题演示 | `zola build` 12 页／6 sections；`zola check` 0 错误 |
| 壳仓构建 | `bun run build`：builder 4,329 页、`unresolved=0`；Zola 4,329 页／58 sections |
| 链接 | `zola check --skip-external-links` 0 错误 |
| Pagefind | 2 语言，2,458 页，831,040 词，104.7–191.9 s（两次实测） |
| 首页/分类目录起点 | 390：144/144；768：164/164；1024：164/164；1280/1920：112/112 |
| 品牌 | 中文页“斯坦福哲学百科全书”链 `/`；英文页“Stanford Encyclopedia of Philosophy”链 `/en/` |
| 404 | `public/404.html` 同时含“页面不存在”与“Page not found”，首页链接 `/` 与 `/en/` |
| 资源指纹 | `components.css?h=…`、`theme.js?h=…`、`sep-littlefoot` meta 带 `?h=…` |
| 文案 | `trans(` 0 处；`templates/shortcodes` 0 个；`*.scss/*.sass` 0 个；i18n 各 57 键 |
| Pages | `deploy.yml` 重放 run 47660981252 成功；线上品牌/404/指纹核对通过；`verify-site.mjs` 14/14 |

## 6 剩余风险与未做

- **feed**：本站关闭；如启用，顶层与每个 `[languages.*]` 都要 `generate_feeds = true`（否则只有根 feed）。
- **SRI**：脚本同源且带缓存指纹，未加 `integrity`；如需要可用 `get_hash` 生成。
- **littlefoot**：依赖 Zola 脚注 DOM；Zola 升级需回归。
- **Pagefind**：索引耗时 104.7–191.9 s 是 CI 关键路径；暂不并行。
- **别名页**：1,940 个 `/zh/…` 重定向页无 `<html>` 根，Pagefind 自动忽略；属 Zola 内建行为。
- **NOTICE/CHANGELOG**：保留 VitePress 许可归属与历史记录；如需对外零提及需另行裁定。

## 7 主流主题对照（15 个样本）

除前文 tabi、abridge、anemone、adidoks、even、duckquill 外，另查 terminimal、serene、papermod、radion、zola.386、hermit_zola、kita、papaya、nodep；共 15 个。以下列 12 个与本主题决策直接相关的样本。

| 主题 | 主要功能 | 实现方式（源码/配置） | 对本主题的借鉴 |
| ---- | ---- | ---- | ---- |
| **tabi**（welpo） | 可访问性、可选 JS、原生搜索、多语言、主题切换、KaTeX | `i18n/*.toml` + `load_data`（站点覆盖、主题回退）；`build_search_index=true`；`theme.toml [extra]`；Sass | i18n 随主题交付、`load_data` 覆盖链、可选 JS 分层；本站照此实现 i18n |
| **abridge**（Jieiku） | PWA、搜索（elasticlunr/flexsearch）、KaTeX、多语言、RSS | `i18n/*.toml` + `load_data`；`get_url(..., cachebust=true)`；`get_hash` + SRI；Sass | 资源指纹与 SRI；本站已加 cachebust，SRI 留待需要 |
| **duckquill**（daudix） | 多语言、KaTeX、搜索、RSS、主题切换 | `i18n/*.toml` + `load_data`；`build_search_index=true`；每个 `[languages.*]` 分别 `generate_feeds=true`；Sass | 多语言 feed 必须逐语言开启；本站实测一致 |
| **anemone**（Speyll） | 极简、多语言、RSS、少量 JS | `compile_sass=false`（原生 CSS）；i18n 组件；`generate_feeds=true`；404 按 `lang` 取文案 | 原生 CSS 无需 Sass；404 单页方案需处理语言（本站改静态全语言） |
| **adidoks**（aaranxu） | 文档站、侧栏、原生搜索、RSS | Sass；`build_search_index=true`；单语言 404；`config.extra` 驱动 | 文档侧栏/TOC 可复用原生 section 树；单语言 404 不适用于双语站 |
| **even**（getzola） | 极简博客、KaTeX、RSS | Sass；`shortcodes/katex.html`；无搜索/i18n | 数学可用短代码按需加载；本站正文跳过 Tera，改用运行时按需 MathJax |
| **terminimal**（pawroman） | 无 JS、极简、RSS | Sass；无搜索/数学/i18n；纯 CSS 主题 | 零 JS 是可行基线；本站 JS 均为渐进增强 |
| **serene**（isunjn） | 极简博客、KaTeX | Sass；KaTeX CDN + `integrity`；`load_data` 读内容 TOML/SVG | CDN 资源加 SRI；`load_data` 可读非 i18n 数据（本站站点身份） |
| **papermod**（cydave） | 博客、搜索页、RSS、taxonomy、深浅色 | Sass；`build_search_index=true`；`search.html` + elasticlunr；`config.extra` | 原生搜索页做法；中文分词不足，本站仍用 Pagefind |
| **radion**（micahkepe） | 搜索、MathJax、RSS、taxonomy | Sass；elasticlunr；MathJax CDN + SRI；`[search]` | MathJax 可 CDN+SRI；本站自托管避免外链与版本漂移 |
| **zola.386**（lopes） | 复古皮肤、搜索、动画 | Sass；`search_index.en.js` 硬编码英文；自有 JS 动画 | 搜索索引语言写死是反例；本站按 `<html lang>` 分索引 |
| **papaya**（justint） | 多语言、自动深浅色、OG、项目页 | `[languages.*.translations]` 原生 `trans`；`load_data` 读项目 JSON；Sass | 原生 `trans` 可用但需在站点配置复制文案；本站改为主题 i18n 文件 |

**结论**：
- 站点身份/文案用 `load_data` 数据文件是主流做法（tabi、abridge、duckquill、serene、papaya 均有），不是本站自创。
- 404 主流做法是“单页 + 按语言列文案”（tabi/abridge/anemone），本站采用无 JS 的静态全语言版本。
- 缓存指纹是成熟主题的常规项（abridge 明确 `cachebust=true`）；SRI 多用于 CDN，自托管同源可省。
- 原生搜索（elasticlunr）在英文主题占主流，但中文需要词干/分词支持；本站 Pagefind 属必要偏离，已记录理由。
- Sass 不是必需（anemone、nodep 用原生 CSS）；本站 `compile_sass=false` 有先例。

### 7.1 逐主题细读（12 个）

**tabi（welpo）** — 功能：可选 JS、原生搜索、多语言、主题切换、KaTeX、可访问性。实现：`templates/base.html` 用 `load_data("i18n/<lang>.toml")`，缺失时回退 `themes/tabi/i18n/`；搜索走 Zola `build_search_index`；导航用 `get_url(path="/", lang=lang)`；主题切换在 `initializeTheme.js` 读 localStorage，不主动覆盖系统偏好。借鉴：i18n 文件覆盖链、语言感知首页链接、可选 JS 分层，均已采用。

**abridge（Jieiku）** — 功能：PWA、搜索（elasticlunr/flexsearch）、KaTeX、多语言、RSS。实现：`templates/base.html` 用 `load_data("i18n/<lang>.toml")` + 主题回退；`partials/head.html` 对样式用 `get_url(..., cachebust=true)`，部分脚本用 `get_hash` 生成 SRI；配置可切换搜索库。借鉴：cachebust 已采用；SRI 主要用于 CDN，本站同源自托管，暂不引入。

**duckquill（daudix）** — 功能：多语言、KaTeX、搜索、RSS、主题切换。实现：`config.toml` 中顶层与**每个** `[languages.*]` 分别 `generate_feeds=true`、`build_search_index=true`；`templates/base.html` 用 `load_data` 取 i18n；Sass。借鉴：多语言 feed 的逐语言开关已实证并写入配置注释；本站因阅读站定位仍关闭 feed。

**anemone（Speyll）** — 功能：极简、多语言、RSS、少量 JS。实现：`compile_sass=false`（原生 CSS）；`templates/components.html` 的 `i18n.t` 组件；`generate_feeds=true`；404 继承 base，用当前 `lang` 取文案；`static/js/script.js` 只做主题切换与系统偏好跟随。借鉴：原生 CSS 可行；404 需处理语言（本站改为静态全语言）；主题切换不固化偏好（本站已修）。

**adidoks（aaranxu）** — 功能：文档站、侧栏、原生搜索、RSS。实现：`compile_sass=true`；`build_search_index=true`；单语言 404；大量 `config.extra` 驱动；Sass 组件化。借鉴：文档侧栏可复用 section 树（本站侧栏同路）；单语言 404 不适合双语站。

**even（getzola）** — 功能：极简博客、KaTeX、RSS。实现：Sass；`templates/shortcodes/katex.html` 输出 `<script type="math/tex">`，配合页面脚本渲染；无搜索/i18n。借鉴：数学可按需加载；本站正文 `skip_content_templating`，改用运行时检测 + MathJax。

**terminimal（pawroman）** — 功能：无 JS、极简、RSS。实现：`compile_sass=true`；无搜索/数学/i18n；仅模板与 CSS；README 明确“Absolutely no JavaScript”。借鉴：零 JS 是可行基线；本站所有 JS 均为渐进增强，禁用后正文/导航仍可读。

**serene（isunjn）** — 功能：极简博客、KaTeX、内容数据文件。实现：Sass；KaTeX 走 CDN 并带 `integrity`；`templates/_components` 用 `load_data` 读内容 TOML 与 SVG 图标。借鉴：`load_data` 可读非 i18n 数据（本站用于 `sep-site.toml`）；CDN 加 SRI 的做法留作备选。

**papermod（cydave）** — 功能：博客、搜索页、RSS、taxonomy、深浅色。实现：Sass；`build_search_index=true`；`templates/search.html` 加载 elasticlunr 与 `search_index.*.js`；`config.extra` 控制。借鉴：原生搜索页是英文主题主流；中文分词不足，本站仍用 Pagefind。

**radion（micahkepe）** — 功能：搜索、MathJax、RSS、taxonomy。实现：Sass；elasticlunr；`templates/partials/latex.html` 从 CDN 加载 MathJax 并带 SRI；`[search]` 配置。借鉴：MathJax 可 CDN+SRI；本站自托管避免外链与版本漂移，保留升级可控性。

**zola.386（lopes）** — 功能：复古皮肤、搜索、动画。实现：Sass；`templates/index.html` 直接引用 `search_index.en.js`，把语言写死为英文；`static/js/zola386.js` 做动画。借鉴：搜索索引语言写死是反例；本站按 `<html lang>` 由 Pagefind 自动分索引。

**papaya（justint）** — 功能：多语言、自动深浅色、OG、项目页。实现：`[languages.*.translations]` 原生 `trans`；`load_data` 读项目分类 JSON；Sass；`auto` 模式用 `prefers-color-scheme`。借鉴：原生 `trans` 可用，但要在站点配置复制整套文案；本站改为主题 `i18n/` 文件，站点可整份覆盖。

### 7.2 采纳与不采纳清单

| 做法 | 样本 | 本站处置 |
| ---- | ---- | ---- |
| 主题自带 i18n + `load_data` 覆盖链 | tabi、abridge、duckquill | 已采纳 |
| 站点数据文件 `load_data`（非 i18n） | serene、papaya、tabi | 已采纳（`sep-site.toml`） |
| 语言感知首页链接 | tabi、abridge | 已采纳 |
| 多语言 404 静态列全语言 | tabi、abridge、anemone（部分） | 已采纳 |
| `cachebust` 资源指纹 | abridge | 已采纳 |
| 逐语言 `generate_feeds` | duckquill、anemone | 已实证并注释；本站关闭 feed |
| 原生 CSS、`compile_sass=false` | anemone、nodep | 已采纳 |
| 原生搜索 elasticlunr | tabi、abridge、papermod、radion、386 | 不采纳：中文分词不足，保留 Pagefind |
| KaTeX（CDN 或短代码） | even、serene、kita、hermit、nodep | 不采纳：现有内容用 MathJax 宏，保留 MathJax |
| SRI（`integrity`） | abridge、serene、radion | 暂不采纳：同源自托管 + cachebust；需要时用 `get_hash` |
| `[languages.*.translations]` 原生 trans | papaya | 不采纳：文案要在站点配置复制，改主题 i18n 文件 |
| 搜索页（独立页面） | papermod | 不采纳：本站用搜索弹窗，减少页面跳转 |
| 主题切换不固化系统偏好 | tabi、anemone | 已采纳 |
