# Zola 构建硬化与手动 hack 清理（2026-12-03）

依据：Zola 官方文档（overview／configuration／multilingual／GitHub Pages）、Pagefind 1.6 文档、Bun `bunx` 文档。线上：<https://taophilosophy.github.io/>。

## 1 已替换的手动 hack

| 原 VitePress 做法 | 现做法 | 性质 |
| ---- | ---- | ---- |
| 四分片 `SEP_SHARD=ad/ek/lp/qz` + `merge-shards.mjs` + `hashmap.json` 并集 + sitemap 拼接 | 单次 `zola build`（约 20–30 s），无分片、无客户端路由 hashmap | 删除 |
| CI 构建前 `cp docs/README.md docs/index.md` | 构建器把根 `README.md` 映射为 `content/_index.md` | 原生约定 |
| `.vitepress/config.mts` 的 `srcExclude` 列治理目录 | 构建器只暂存 `zh/`、`en/`、根 `README.md`、`public/`；治理目录天然不进站点 | 结构性排除 |
| Pagefind `--exclude-selectors "div.aside, a.header-anchor"` | 主题在正文容器加 `data-pagefind-body`，标题加 `data-pagefind-meta="title"`（Pagefind 官方机制） | 原生机制 |
| `.vitepress/math-plugin.mjs` 公式哨兵 + `v-pre` | `skip_content_templating = ["**/*.md"]` + MathJax 按需加载；`v-pre` 随 Vue 一起消失 | 部分替换 |
| `attrs: false` 规避花括号被吞 | Zola 默认无 attrs 插件；正文 `{{` 由 `skip_content_templating` 放行 | 删除 |
| `NODE_OPTIONS=--max-old-space-size` / CI 32 GB swap | 无 Node 堆；Zola 峰值约 730 MiB（试点），CI 不再加 swap | 删除 |
| dev 的 `index.md → README.md` 中间件 | Zola section 的 `_index.md` 约定；`zola serve` 直接可用 | 原生约定 |
| `.vitepress/prepare-assets.mjs` 复制 MathJax | `public/mathjax/tex-svg.js` 入库，构建器复制 `public/ → static/` | 保留静态源 |
| `prepare-gitstamps.mjs` + 2 MB `git-stamps.json` + `transformPageData` 注入 `lastUpdated` | **尚未迁移**：版本钉已有首发/修订日期，页脚“最后更新”暂缺 | 待补 |
| `FootnoteEnhance` / `refsInPlace`（未被正文引用的参考文献定义就地补全、littlefoot 气泡） | Zola 原生脚注 + 文末定义；littlefoot 气泡与“未引用定义补全”未迁 | 功能缺口 |
| 双语对照 `BilingualCompare.vue` + `bili-paragraph.ts` | 不做（用户 2026-12-03 裁定） | 撤销 |

## 2 无法用 Zola 原生替换、必须保留构建器的部分

1. **相对 `.md` 链接 → `@/`**：Zola 只解析 `@/`，不重写相对 Markdown 链接；构建器做 AST 级改写（当前 2,846 条，0 未解析）。
2. **版本钉**：`baseline/entries.json` 是项目单一事实源，Zola 无对应字段；构建器注入 `[extra.version]`。
3. **`zh/SUMMARY.md` → 卷/章 section**：GitBook SUMMARY 不是 Zola 概念；构建器按 `##` 分组与权重生成 `_index.md`。当前为“字母卷 + 目录页”的 v1，SUMMARY 的深层簇尚未映射为嵌套 section。
4. **锚点兼容**：Zola 的 slug 规则与旧站不同；深链需显式 `{#id}` 固化（T002），不能靠 `slugify.anchors = "safe"` 碰运气。
5. **资源复制**：Zola 只复制 colocated assets；`en/assets/`、`public/` 由构建器硬链接/复制到 `static/`。
6. **数学离线与按需加载**：MathJax 是第三方；主题只做检测与懒加载。
7. **长文 `content-visibility`**：保留为 CSS 原生优化，不属 hack。

## 3 多语言适配

Zola 原生多语言（`[languages]`）要求译文文件用 `page.<code>.md` 命名、输出到 `/{code}/`，搜索按语言分开。本项目现状：

- 内容树是 `content/zh/…` 与 `content/en/…` 两棵并列 section，不是 Zola 的“同页翻译”模型；页面用 `[extra].lang` 标注语言。
- 主题 `<html lang>` 已改为取 `extra.lang`（此前恒为 `zh`，导致 Pagefind 只识别一种语言）。
- Pagefind 1.6 自动按 `<html lang>` 建两套索引：线上 `en` 2,418 页、`zh` 1,975 页。
- 未启用 `[languages]` 的原因：需要把 4,000+ 文件改成语言后缀或重构目录，URL 也会变；本站没有语言切换 UI（对照已撤销），收益不足。
- 若未来要做双语切换，再按官方 multilingual 文档迁移，并同步主题、构建器与 Pagefind。

## 4 CI 与发布路径

`.github/workflows/deploy.yml`（壳仓）：

1. `sync`：只 `git submodule update --init --remote docs`，主题子模块保持钉住；指针有变才提交。
2. `build`：`checkout submodules` → Zola 0.23.6 → Rust stable → Bun → `bun install --frozen-lockfile` → `bun run build`。
3. `bun run build`：`cargo run`（构建器）→ `zola build --minify` → `pagefind --site public`。
4. `upload-pages-artifact path: public` → `deploy-pages`。

已启用：`--minify`、`hard_link_static = true`、`lazy_async_image = true`、`data-pagefind-body`、`content-visibility`、`compile_sass = false`、`build_search_index = false`。

## 5 可选增强（按收益/成本排序）

| 项 | 收益 | 成本 | 建议 |
| ---- | ---- | ---- | ---- |
| `zola check` 站内死链门禁 | 替代 VitePress 死链检查 | 低 | **建议启用**（T002） |
| 构建器注入 `updated`（git log） | 恢复页脚“最后更新” | 中 | 建议 |
| 锚点显式 `{#id}` 固化 | 深链兼容 | 中 | 必做（T002） |
| littlefoot 脚注气泡 | 恢复阅读体验 | 中（第三方 JS + 许可） | 可选 |
| 未引用参考文献定义补全 | 恢复 `refsInPlace` 行为 | 中（构建器/模板） | 可选 |
| 自托管 LXGW 字体 | 视觉与旧站一致 | 中（仓体积/子集） | 可选 |
| Pagefind 按语言并行索引 | 缩短 3–5 min 索引 | 高（两套 bundle + 前端切换） | 暂缓 |
| Pagefind `data-pagefind-filter`（卷/字母） | 搜索过滤 | 中 | 可选 |
| `resize_image` 处理 1,975 张图 | 输出体积 | 高（构建时间/缓存） | 暂缓 |
| Zola `[languages]` 原生多语言 | 语言切换/按语言搜索 | 高（改文件与 URL） | 非必要 |
| CI 缓存 Cargo/Pagefind | 缩短构建 | 低 | 可选 |

## 6 待用户裁定的取舍

1. **`.vitepress` 的“重命名”**：现方案是删除，Zola 约定落在壳仓（`zola.toml`、`content/`、`static/`、`themes/`），内容仓只保留 `public/` 作静态源。若要求在内容仓新建 `site/`，会与壳仓配置重复、违反 ADR-0055；建议维持现方案。
2. **脚注气泡**：保留 littlefoot（需引第三方 JS）还是接受 Zola 原生文末脚注？
3. **字体**：是否自托管 LXGW（视觉一致，仓体积增加）？
4. **Pagefind 索引时间**：当前 CI 约 3–4 min；是否投入按语言并行索引？
5. **`lastUpdated`**：是否恢复页脚“最后更新”（构建器跑 `git log` 注入）？

## 7 验证

- 线上：`/`、`/zh/h/habermas/`、`/en/a/abduction/`、`/mathjax/tex-svg.js`、`/pagefind/pagefind.js` 均 200。
- 构建：4,332 页 + 60 sections；`zola build --minify` 约 20–30 s；Pagefind 约 3–5 min；部署 run 约 3–4 min。
- 门禁：`check_layout`、`check_junk`、`check_doc_size` 绿；`check_all` 受并行会话在途改动影响时以其收口为准。
- 残留：活动配置与 CI 中无 `.vitepress`；`specs/**`、`journal/**`、历史 ADR 中的 VitePress 记述按只追加保留。
