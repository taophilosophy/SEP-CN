# 072 主题全量复核与去 hack 记录（2026-12-06）

用户要求：不计成本研读 Zola 0.23.6 源码与文档、主流 Zola 主题做法，盘点本主题全部实现点，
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
