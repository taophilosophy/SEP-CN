# 16 主题借鉴结论与优先清单


## 二、跨 16 主题的共性规律与对 `zola-sep` 的整体启示

1. **默认值与配置模式**：16 款里凡是 `theme.toml [extra]` 为空的主题（MATbook、deep-thought 最小安装配置），被安装为 `themes/<name>` 跑最小 `zola.toml` 时**直接构建失败**；凡用 `a or b` 链回退开关的（terminus `copy_button`、zerm `ToC`）都会**吞掉用户显式写的 `false`**（Tera 2 实测：吞 false 的是 `or` 链，`default(value=...)` 不吞 false 但不吃 null）。`zola-sep` 的 `theme.toml [extra.sep]` ＋ `sep-defaults` 双默认契约与 `sep.setting` 三级覆盖正好避开了这两个大坑——**必须保留，不要倒退**。
2. **Tera 2 迁移是最大的代际分水岭**：16 款中只有约 6 款能在 0.23.6 原样（或挂载/物化软链接后）直接 `zola build` 通过（tabi、anemone、deep-thought、MATbook demo、linkita 挂载、serene 原生 Sass；duckquill 需物化软链接）。其余 9 款全部死于已移除的 `generate_feed`、`highlight_code`、`macro`/`import`、缺 `pat=` 的测试语法或已删除配置键。这直接证明 `zola-sep` 的 CI 必须**同时测“上游最新 Zola 版本”与“钉版 Zola 版本”矩阵**（canary 腿修复），且 `min_version` 在 0.23.6 引擎根本不校验，版本承诺只能靠 CI 矩阵保障。
3. **i18n 的现实选择**：因 Zola 原生 `trans` 不支持 `i18n/` 目录加载、缺键硬失败无回退、无插值，16 款里有自造词典的主题（tabi、anemone、linkita）都用 `load_data` 自管——说明 `zola-sep` 用多层词典合并本身是**合理的最佳实践**，不应强行迁 `trans`；错的是把词典放 `static/` 公开发布与整文件覆盖丢键。链接语言切换方面，tabi/duckquill 用 `current_url` 字符串 `replace` 改语言路径造成大量死链，**只有基于 `page.translations` 的同页映射才可靠**（`zola-sep` 已用 `page.translations`，应继续保持）。
4. **搜索选型**：默认 elasticlunr 对中文需要自行 `cargo build --features indexing-zh`（官方预编译不含 jieba），多款主题硬编码 `search_index.en.js` 或 `typeof lunr` 导致非英文 404 或搜索永不初始化，且 `innerHTML` 拼结果标题/摘要造成 DOM XSS。`zola-sep` 选择 Pagefind extended ＋原生 `<dialog>`＋`textContent` 构建结果节点是明显领先的正确决策；可吸收的是 tabi 的“hover/focus 预热模块 Promise”而不提前拉索引。
5. **严格 CSP 与无 JS 可用性**：多数主题有内联 `onclick`/`onload`、注入式菜单 div、或把 TOC 子级 `display:none` 由 JS 展开——在 `csp=true`（无 `unsafe-inline`）与无 JS 时直接残废。`zola-sep` 的外链初始化脚本、`no-js` 测试、`<details>` 原生展开显著更好；仍需消除 medium-zoom 内联 `<style>` 与 `csp=true` 的冲突（Z3-B/主代理处理），并对无 JS 无意义的按钮用外链 CSS `.js` 类控制显隐而非内联样式。
6. **许可与发布链**：16 款主题里第三方打包物缺许可全文（KaTeX、TikZJax、MathJax）、跨许可混入（MPL-2.0 `makeTeaser` 塞进 MIT 主题、GPL-3.0 主题）非常普遍——再次验证本项目自建 `THIRD-PARTY.lock`（SHA-256 聚合钉版）与 REUSE 3.3＋`LICENSES/` 全文补齐的价值。

## 三、面向 `zola-sep` 的精选借鉴清单（含向后兼容与本轮落地状态）

| 优先级 | 借鉴点 | 来源主题（文件/行号见源报告） | 借鉴形态与许可边界 | 向后兼容设计 | 本轮状态 |
| --- | --- | --- | --- | --- | --- |
| P0 | 反模式转化为产物与 CI 断言（`href="//"` 与同站双斜杠、无 `<html lang>`、禁 `maximum-scale`、禁 `makeTeaser` 来源、禁未 SRI CDN、禁 `innerHTML` 拼搜索标题、默认 `false` 不被吞） | just-the-docs、easydocs、duckquill、blow、terminus、zerm | 自行编写 Rust 断言，无代码复制 | 加为 `sepctl` 门禁负控测试与现有审计项增强 | 列入主代理 `tools` 门禁收口与后续测试补充 |
| P0 | CI 多分支矩阵：作为 `themes/` 安装的最小配置、关键开关 true/false 四态、`zola build`（非仅 `zola check`）、最新 Zola canary 腿真实执行 | deep-thought、MATbook、terminus、book（反面教材实证） | 工作流设计概念（无许可问题） | 现有 `gates.yml` 加 workflow_dispatch canary 与最小配置 fixture job | Z4 已加 canary 触发思路/主代理合并前核对落地 |
| P1 | 跨分区连续上一篇/下一篇可选模式 | book、MATbook（菜单顺序概念） | 自行基于 TOC/分区顺序实现 | 新选项 `pager_scope` 默认 `"section"` 保持现状 | Z3-B 前端组件包/主代理组件收尾 |
| P1 | `date(locale=..., format=UTS-35)` 内建本地化月份 | linkita | 复用 Zola 内建 `date` 过滤器（注意 `locale` 与含 `%` 格式不可混用、`date(lang=...)` 无效） | 可选开关默认关闭保持原日期格式 | 建议后续小版本迭代（本轮避免大改日期展示） |
| P1 | `og:image` width/height（`get_image_metadata(allow_missing=true)`）、`article:published_time/modified_time`、`og:image:alt`、colocated 图先匹配 `page.assets` | tabi、linkita | 模板通用 SEO 写法自行实现 | 增量 `<meta>` 与有图才输出尺寸，不改原 og:image URL | Z3-A（head）与 Z3-B（content.html）范围内 |
| P1 | 搜索按钮 `pointerenter`/`focus` 预热 Pagefind 模块 Promise（只 import 模块不拉全索引） | tabi | 通用懒加载优化自行实现 | 首屏零额外请求，只提前一次 import Promise | Z3-B 前端范围 |
| P2 | 同文档内联 SVG `<symbol>` 雪碧图减少侧栏重复 caret HTML（用 `hidden` 属性与 `href` 不用内联 `style=`/`xlink:href`） | just-the-docs | 自行设计 SVG symbol 组件 | 可选默认关，不破坏现有 SVG class/aria | 建议后续迭代 |
| P2 | 语言切换缺译文回退目标语言首页并加“语言名 — 首页”提示 `title`/`aria-label` | anemone（GPL-3.0，只吸收思路） | **自行编写代码与文案，绝不复制 GPL 文本/代码** | 仅当目标语言无同页 `page.translations` 时生效 | 建议后续小版本迭代（或主代理小步补） |
| P2 | 可选章节序号（递归传 prefix 文本，不用 CSS counter 或 weight 数值）与 `print.css` 补强 | zola_easydocs_theme、MATbook（打印共性增强） | 自行实现 | 序号默认 `false`；print 仅加 media print 规则 | print 补强在 Z3-B 范围，序号后续迭代 |
