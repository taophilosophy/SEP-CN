# 072 版面修订与 VitePress 行为对齐（2026-12-04）

用户指令：正文主体加宽到 75%，适配 iPad／iPad Pro／iPhone／480p／720p／768p／1080p／2K／2.5K／4K／带鱼屏；顶栏品牌居左侧 TOC、语言与夜间模式居右侧 TOC；搜索栏及行为位置对齐 VitePress；正文底部补上一条／下一条与 GitHub 编辑位置；`译自 SEP 英文原文` 改指本站英文词条；`最后更新` 改为 `翻译项目最后更新`；作者与译自／首发／实质修订置于开头并合理排序；逐项列出尚未复刻的 VitePress 行为。

## 1 落地

| 项 | 实现 | 文件 |
| ---- | ---- | ---- |
| 正文宽度 | `--sep-content-w: min(75vw, 1200px)`、`--sep-shell-max: 100%`；≤960px 满宽回退；1500px 以下左右栏收窄 224/200px（沿用 specs/037 的 75%＋封顶裁定） | `static/css/tokens.css`、`layout.css` |
| 顶栏栅格 | `sidebar-w / 1fr / toc-w` 三栏：品牌居左栏中线，搜索起于左栏末端＋10% 主栏宽，语言／深浅色／GitHub 居右栏中线 | `templates/partials/header.html`、`layout.css` |
| 搜索按钮 | VitePress `VPNavBarSearchButton` 形态：图标＋“搜索”＋`Ctrl/⌘ K`；`/` 与 `Ctrl/⌘+K` 打开；Mac 显示 ⌘ | `header.html`、`theme.js`、`layout.css` |
| 搜索弹窗 | 桌面 `min(100vw-3.75rem, 900px)`、≤768px 整屏；结果 ↑↓/Home/End/Enter、Esc、查询保持；Pagefind `lang` 过滤 | `static/js/search.js`、`components.css`、`search.html` |
| 题区 | 作者 → 译自（本站英文词条）→ 首发 → 实质修订；英文页显示镜像说明；仅无英文页时回退外链 | `templates/partials/entry-meta.html` |
| 文末 | 对齐 `VPDocFooter`：编辑此页在左、翻译项目最后更新在右；上一篇／下一篇卡片；官方 `page.lower`／`page.higher` | `templates/partials/doc-footer.html`、`page.html` |
| 右栏 TOC | 只取 2–3 级，对齐旧站 `outline.level: [2,3]`；当前项自动滚入视野 | `templates/components.html`、`static/js/toc.js` |
| 左侧目录 | 当前项在桌面首屏自动滚入视野 | `static/js/nav.js` |
| 背景 | 顶部色带由 `fixed` 改为随文档滚动，避免长文阅读时色带固定覆盖正文 | `static/css/base.css` |
| 文案 | `updated` 改“翻译项目最后更新”；新增 `version_original`、`prev_page`、`next_page`、`pager` | 内容仓／主题仓 `zola.toml` |
| 搜索索引 | 页内 `data-pagefind-filter="lang:<code>"`；分区页卡片清单 `data-pagefind-ignore`，空 section 整页不入索引；构建器剥离正文首个 H1，避免隐藏标题进入搜索摘要 | `builder/src/main.rs`、`page.html`、`section.html`、`index.html` |

## 2 量测（CDP，真实词条 `/h/habermas/`）

| 视口 | 正文列 | 左栏 | 右栏 | 横向溢出 |
| ---- | ----: | ----: | ----: | ---- |
| 390（iPhone） | 362 | 抽屉 | 隐藏 | 0 |
| 480 | 452 | 抽屉 | 隐藏 | 0 |
| 768（iPad 竖） | 732 | 抽屉 | 隐藏 | 0 |
| 1024（iPad Pro 竖／1024×768） | 705 | 224 | 隐藏 | 0 |
| 1280（720p） | 960 | 224 | 隐藏 | 0 |
| 1366（768p） | 815 | 224 | 200 | 0 |
| 1440 | 889 | 224 | 200 | 0 |
| 1920（1080p） | 1200 | 280 | 236 | 0 |
| 2560（2K） | 1200 | 280 | 236 | 0 |
| 3440（带鱼屏） | 1200 | 280 | 236 | 0 |
| 3840（4K） | 1200 | 280 | 236 | 0 |

1920 起命中 1200px 封顶；1280 时正文 960＝75vw。封顶沿用 2026-11-24 的 037 裁定，避免 2K／4K 行长失控。若改判为严格 75vw，除 `--sep-content-w` 外还须同步 ≤960px 的满宽回退与打印 `max-width: none`。

## 3 验证

- `zola build --minify`：4,333 页／59 sections，20.6–37.2 s，退出 0。
- `zola check --skip-external-links`：4,333 页，0 错误（17.2 s）。
- Pagefind：2,465 页有正文可索引（en 2,419／zh 46；H1-only 占位页与空 section 不索引）／752,975 词（Pagefind 日志口径）／2 languages／2 个语言 filter 值（同一 `lang` 维度）／164–173 s。索引计数按“有正文页”而非 HTML 文件数，故小于 4,333。
- 搜索实测（zh 页搜“哈贝马斯”）：8 条，全部中文页；en 页搜 “habermas”：107 条命中，列表显示前 12 条，全部 `/en/` 页。Ctrl+K 打开、焦点入输入框、↓ 选中、Enter 跳转、`/` 重开、Esc 关闭、查询保持均通过。
- 文末实测：`编辑此页` 指向 `github.com/taophilosophy/SEP-CN/edit/main/zh/h/habermas.md`；`翻译项目最后更新 2026-12-04`；上一条“高阶证据 Higher-Order Evidence”、下一条“此性论 Haecceitism”。
- 中文页“译自 SEP 英文原文”指向 `https://taophilosophy.github.io/en/h/habermas/`，无 `target=_blank`。
- 截图：`results/vitepress-parity-desktop.png`（1440 顶栏＋题区）、`results/vitepress-parity-footer.png`（文末）、`results/vitepress-parity-search.png`（搜索弹窗）。

## 4 尚未复刻的 VitePress 行为

逐项列，按“可复刻性”排序；均为当前未实现，不含已完成的搜索、文末、TOC 级别、语言过滤。

| # | 行为 | 现状 | 可复刻性 |
| ---- | ---- | ---- | ---- |
| 1 | 侧栏分组折叠／展开与状态记忆 | 只自动展开当前祖先，不可手动收起 | 高：`<details>` 或按钮＋localStorage |
| 2 | 窄屏页内 TOC／local nav | ≤1280px 右栏直接隐藏，移动端无法看本页目录 | 高：移动端折叠面板 |
| 3 | 导航项下拉／分组（`NavItemWithChildren`） | 只支持平铺链接 | 高：`<details>` 下拉 |
| 4 | 顶栏空间不足时的“更多”收纳菜单 | 无溢出收纳，窄桌面靠隐藏 topnav 处理 | 中：需测量溢出并生成菜单 |
| 5 | 顶栏导航当前项高亮 | 无 `aria-current`／active 态 | 高 |
| 6 | 每页 front matter 开关：`sidebar:false`、`aside:false`、`outline:false/deep`、`prev:false`、`next:false`、`editLink:false`、`lastUpdated:false`、`layout:page/home` | 主题只有全局开关 | 中高：模板逐项读取 `page.extra` |
| 7 | 自定义容器（tip/info/warning/danger/details）与 `Badge` 组件 | 未实现；现有内容未使用 | 中：需 Markdown 扩展或构建器转换 |
| 8 | 代码块增强：行高亮、聚焦、diff、行号、代码组、复制按钮 | 仅 Zola 基础高亮；无复制按钮 | 中：复制按钮易，语法扩展难 |
| 9 | 外链图标（`externalLinkIcon`） | 无 | 高：CSS 或模板 |
| 10 | 图片 figure／说明／深浅色双图 | 仅 `lazy_async_image` | 中 |
| 11 | 搜索详细视图切换、结果层级面包屑、`p/n` 选结果 | 当前标题＋摘要、↑↓/Home/End/Enter | 中：Pagefind 结果可加 |
| 12 | 回到顶部按钮（旧站 `returnToTopLabel`） | 无 | 高 |
| 13 | 页脚 `footer.message/copyright` 配置 | 使用 SEP 版式自定义页脚 | 低（设计不同，非缺陷） |
| 14 | SPA 路由、预取、切换进度条 | Zola 为 MPA，整页导航 | 低：需引入路由器，违背零 JS 目标，不建议 |
| 15 | Open Graph／Twitter 卡片 meta | 只有 description、canonical、hreflang | 高 |
| 16 | 代码高亮主题与 Shiki 双主题 | Zola 内置 highlighter | 低：替换渲染链成本高 |
| 17 | Carbon Ads、Team Page、Home features | 未实现 | 不适用（本站不需要） |
| 18 | 旧 `.html` URL 重定向 | 规格明确不做 URL 迁移 | 不适用（072 非目标） |

## 5 备注

- 本篇的“75%”按 037 裁定解释为 `min(75vw, 1200px)`；1920 以上封顶生效，1280 时正好 75vw。
- 搜索索引由 Pagefind 生成，与 VitePress 的 MiniSearch 不是同一引擎；快捷键、弹窗结构、键盘导航与语言隔离已对齐，索引格式差异属实现选择。
- 分区页卡片清单不属于 VitePress 索引面，已用 `data-pagefind-ignore` 排除；空字母/分区壳页整页不索引，搜索只命中分类目录、人名表等真实内容页。
- 构建器已剥离正文首个 H1；主题里保留 `h1:first-of-type { display:none }` 供独立主题演示内容兜底。英文页“更新时间”文案为 `Source last updated`，避免把镜像页称作译文。
