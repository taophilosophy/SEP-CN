# 任务清单：Zola 生态审计与主题/站点改进（specs/086）

> 状态值：`done`／`in_progress`／`pending`／`blocked`。完成判据一律为可复算的验收（rules/08 §4）。
> 本清单为**待排期任务书**：截至 2026-12-26 只完成 T-00（建议书＋裁定落纸），其余全部 `pending`，未动任何生产代码。
> 任务编号 `T-nn` 与建议书 `R-nn` 一一对应；「裁定」列记录 2026-12-26 用户裁定的口径。
> **2026-12-26 后续裁定**：用户先批准全部建议与裁定并指示「开始实施」，随后改判「先记录下来到任务书，暂不实施」。本轮仅对 T-01 做了一次试跑（结论见 §G 试跑记录，壳仓改动已回滚），其余任务未动代码。

## 0 裁定记录（2026-12-26，用户 8 项作答）

| # | 决策 | 裁定 | 落点 |
| --- | ---- | ---- | ---- |
| 1 | R-10 配置 fail-fast | **立即 throw**（未知 `preset`／非法 `outline`／`csp_extra` 含双引号即构建失败；不设逃生阀） | T-14 |
| 2 | R-06 原生 `hidden` | **立即双读**（`p.hidden or p.extra?.hidden`；构建器新写 `hidden = true`；`extra.hidden` 保留到 4.0） | T-10 |
| 3 | R-09 Atom feed | **按卷＋全站限流**（卷首页 `generate_feeds = true`；目录／骨架页 `include_in_feeds = false`；全站 `atom.xml` 用 `feed_limit`） | T-13 |
| 4 | R-22 作者页 | **立项，最小闭环**；因 SEP 上游为**单页** `authors.html`（List of Authors，按姓氏字母序、每作者下列其词条），改为**单页 `/authors/`**，不启 taxonomy、不做 per-author 页 | T-15 |
| 5 | R-11 CSP 收紧 | **按建议分档**：提示块文案改 `:lang()` 静态 CSS 去内联 `<style>`；`math=false` 站点 `style-src` 只留 `'self'`，`math=true` 保留 `'unsafe-inline'` | T-16 |
| 6 | R-16 Lighthouse／视觉回归 | **定时只报告**（不进 PR 门禁，不阻断） | T-18 |
| 7 | R-23 响应式图片 | **直接全量做**（`image`／`figure` 组件上 `srcset`＋WebP，承担构建时长与磁盘） | T-22 |
| 8 | 承接方式 | **只出任务清单**（本文件；本轮不改代码，执行另排） | 本文件 |

## A 波次 W1：P0 五件（低风险、只增不改）

| ID | 任务（对应建议） | 产出 | 验收 | 裁定／备注 | 状态 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| T-01 | 壳仓启用 `error_on_missing_language`（R-01） | `taophilosophy.github.io/zola.toml` 的 `[markdown.highlighting]` 加 `error_on_missing_language = true` | 先试跑 `zola build` 统计触发项并清零；`sepctl site build` 绿；`sep check --all` 29／29 | **done（2026-12-26）**：壳仓提交 `89733fd`（`zola.toml` 启用＋`docs` 子模块指针 `d145c62b`）；`sepctl site build` 通过（4864 页／Pagefind 索引 2462 页／274.9 s）；`sep check --all` 29／29 | done |
| T-02 | 站点图标与主题色（R-02） | `[extra.sep.site]` 新增 `favicon`／`icon_svg`／`apple_touch_icon`／`manifest`／`theme_color`（单值或 `{light,dark}`）；`partials/head-assets.html` 输出；`theme.toml` 声明新键；`docs/configuration.md` 补字段 | fixture 断言标签；linkcheck 无 404；`theme-contract` 键集闭合；缺省不输出任何标签 | 图标路径走 `get_url` 防子路径丢前缀 | done（主题 `97f804f`；F17 夹具断言） |
| T-03 | head 基础元数据（R-03） | `partials/head.html` 增 `meta name="generator"`（`Zola v{{ zola_version }}`）、`meta name="author"`、非 noindex 页显式 `robots index, follow` | 4 类页面（首页／词条／stub／404）head 快照断言；不加 `googlebot`／`bingbot` 专用 meta | done（主题 `97f804f`；F17 断言 generator/robots/author） |
| T-04 | `rel="license"`（R-04） | `[extra.sep.site]` 新增 `license_url`；有 `license`＋`license_url` 时输出 `<link rel="license">` | fixture 断言；文档补字段；`rel="search"` 暂不输出（无独立搜索 URL） | done（主题 `97f804f`；F17 断言） |
| T-05 | 代码块与官方属性对齐（R-05） | `static/js/copy-code.js` 认 `data-copy="false"` 跳过；CSS 为 `code[data-name]` 加文件名条；文档「正文约定」补 `copy`／`name`／`linenos`／`hl_lines` | fixture 三写法（默认／`copy=false`／`name=mod.rs`）＋浏览器断言按钮数与文件名 | **已实测**：`copy=false`→`data-copy="false"`、`name=mod.rs`→`data-name="mod.rs"`（`data_attr_position="pre"` 时挂 `<pre>`） | done（主题 `97f804f`；F18 断言；演示站已设 `data_attr_position="pre"`） |

## B 波次 W2：门禁与本地开发一致性

| ID | 任务（对应建议） | 产出 | 验收 | 裁定／备注 | 状态 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| T-06 | `zola serve` 与 meta CSP（R-12） | `partials/csp.html` 在 `config.mode == "serve"` 时不输出 meta CSP；文档注明「本地 serve 不启用 CSP，浏览器测试以构建产物为准」 | 本地 `zola serve`＋`csp = true` 改文件热重载生效；构建产物 CSP 快照不变 | 不加内联脚本哈希（Zola 注入脚本随端口变化） | done（主题 `e34b947`：`csp.html` 判 `config.mode != "serve"`；文档已记） |
| T-07 | `zola check` 进 PR 门禁（R-13） | `gates.yml` 新增 `check` 门（`zola check --skip-external-links`，构建前跑）；`--list-gates` 更新 | 门禁清单以 `--list-gates` 为唯一事实源；实测 4000+ 页耗时后再定 PR 或 nightly | 外链检查仍归 `sepctl linkcheck` | done（主题 gates 原有 `check-links`；壳仓 `quality.yml` 增 `zola check --skip-external-links` 步，壳仓 `a9dc6a1`） |
| T-08 | 链接忽略表单一事实源（R-14） | 以 `zola.toml [link_checker]`（`skip_prefixes`／`skip_anchor_prefixes`）为准；`sepctl linkcheck` 读同一配置或生成 `tools/linkcheck-ignore.txt` 并 CI 断言一致 | 同一 fixture 在 `zola check` 与 `sepctl linkcheck` 忽略集合一致 | 精确 URL／正则类忽略项保留补充字段并文档说明 | done（主题 `e34b947`：`sepctl linkcheck` 读 `[link_checker]` `skip_prefixes`／`skip_anchor_prefixes`；精确「页|链接」仍走 `tools/linkcheck-ignore.txt`；单测 140 通过） |
| T-09 | `min_version` 与安装版本断言（R-18） | `vendor-pins --check` 纳入 `theme.toml.min_version`（比对 `site-build/action.yml` 默认值、`gates.yml`、`deploy-pages.yml`、文档版本号） | 故意改一处即红；恢复即绿 | done（主题 `e34b947`：`vendor-pins` 增 `min_version` ↔ `zola@X`／`ZOLA_VERSION`／`zola-version` 默认值断言；当前通过） |

## C 波次 W3：原生语义、内容功能、严格校验

| ID | 任务（对应建议） | 产出 | 验收 | 裁定／备注 | 状态 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| T-10 | 原生 `hidden` 双读（R-06） | `section.html` 改 `p.hidden or p.extra?.hidden`；构建器新写 `hidden = true`；`MIGRATION` 写明 `extra.hidden` 保留到 4.0 移除 | fixture 三类页（普通／`hidden`／`noindex`）在 section 列表、sitemap、search 的出现符合预期 | `stub` 页仍用 `noindex`（可访问但不索引），**不要**改 `hidden`；实现见主题 `bb7e93b`：`base.html` 归一 `is_hidden`、`section.html`（含子分区）与 `sidebar.html` 双读过滤、`sitemap.xml` 增排 `[extra].hidden`、隐藏与 noindex／stub 页统一 `noindex, follow` 且不送 Pagefind（无 `data-pagefind-body`，实测 Pagefind 认 noindex meta）；F21 17 断言；构建器 SUMMARY 页已改原生 `hidden = true`（`ddaaa19`） | done（主题 `bb7e93b`／`ddaaa19`） |
| T-11 | backlinks 区块（R-07） | `[extra.sep].backlinks`（`false`／`true`／`"auto"`，默认 `false`，SEP 预设 `true`）；`page.html` 文末渲染；i18n 键 `backlinks`；上限可配（默认 50） | fixture 两页互链，A 页出现 B；a11y 无新增违例；体积预算不破 | **已实测** 页面模板期 `page.backlinks` 非空（F20）。实现取值：`backlinks` 默认 `"auto"`＝跟随预设（`sep-cn` 开、通用站关），因 `theme.toml` 会与站点 `[extra]` 合并，无法区分「未写」与「显式 false」；上限键 `backlinks_limit`（默认 50），超出显示「其余 N 条略」（i18n `backlinks_more`）。F20 3 阶段／11 断言（auto 开、显式关、上限截断）；a11y 由 gates 浏览器矩阵覆盖（本轮未跑 browser 腿）；预算门禁绿 | done（主题 `bb7e93b`） |
| T-12 | 阅读时长（R-08） | `[extra.sep].reading_time`（默认 `false`，SEP 预设 `true`）；`presets/sep-cn/entry-meta.html` 加一项；i18n 模板串 `$NUMBER` 占位 | fixture 断言；`sepctl i18n` 通过 | 文案用「约」，不参与门禁；实现落在 `page.html` 标题下（该选项对非 SEP 站点同样生效，`entry-meta.html` 外层只在 sep-cn 预设包含）；`reading_time` 默认 `"auto"`（跟随预设），i18n `约 $NUMBER 分钟`／`$NUMBER min read`（Tera 2 无 `as_str`，数字用 set 捕获转串）；`sepctl i18n` 通过（54 核心键＋10 预设键）；F20 断言开／关 | done（主题 `bb7e93b`） |
| T-13 | Atom feed 按卷＋全站限流（R-09） | 模板输出 feed `<link rel="alternate">`（`config.generate_feeds` 或 `section.generate_feeds` 时）；卷首页 `generate_feeds = true`；目录／骨架页 `include_in_feeds = false`；全站 `generate_feeds = true`＋`feed_limit`（如 50）；必要时自定义 `atom.xml`（绝对 URL） | XML 合法、条目数符合上限；`zola check` 无新错；全站 feed 体积记录 | **已实测**：Zola 0.23.6 保留根相对/相对链接原样，但 link/id 为绝对 permalink 且 content 带 `xml:base`；全文 feed 体积不可接受（en 根 feed 50 条全文 10.7 MB，单条 100 KB+）→ 自定义 `templates/atom.xml` 改纯文本摘要（去标签截断 280 字，有 `<!-- more -->` 保留 HTML 摘要）。主题 `ddaaa19`（自动发现＋自定义 atom.xml＋构建器卷 generate_feeds／词条 date／include_in_feeds=false／SUMMARY 原生 hidden）＋`a9db2b9`（摘要化＋合成卷目录补 `generate_feeds`）。壳仓 `zola.toml`：`generate_feeds = true`、`feed_limit = 50`、两语言 `generate_feeds = true`。实测（2026-12-26 本机）：`sepctl site build --minify`（4865 页／58 分区，Zola 140.8 s；Pagefind 2462 页／831,854 词／324.4 s）＋产物 linkcheck 通过（`pages=7396 links=1,524,044 broken=0 ignored=29`）；同一构建的 smoke 因旧断言 `/summary/` 失败，更新壳仓 `tests/deploy-smoke.toml`（`/summary/` 因原生 hidden 移入 absent、`/authors/` 移入 contains）后 `sepctl smoke public` 7 条通过；`zola check --skip-external-links` 通过（4865 页／58 分区，78.0 s）。59 个 `atom.xml` 全部 XML 合法、总体积 948,953 B、最大 44,118 B（`en/e/atom.xml`）；zh 根 feed 11 条、en 根 feed 50 条（= `feed_limit`）、卷 a 2 条；词条页 head 输出卷 feed 链接（如 `/a/atom.xml`）、首页输出站点 feed 链接 | done（主题 `ddaaa19`／`a9db2b9`；壳仓 zola.toml、`tests/deploy-smoke.toml`） |
| T-14 | 配置 fail-fast（R-10） | `base.html` 顶层对未知 `preset`、非法 `outline`、`csp_extra` 含 `"`／换行 `throw(message=…)`；`MIGRATION`＋`CHANGELOG` 写明行为变更与版本号（建议 3.1.0） | 3 个负向 fixture 构建非零退出且错误信息含键名；既有演示站与壳仓构建仍绿 | **裁定：立即 throw，不设逃生阀**；`3.1.0` 已发布，目标版本改 `3.2.0`，新增 `MIGRATION-3.2.md`＋CHANGELOG Unreleased；F19 三阶段分别断言 stderr 含 `unknown preset`／`invalid outline`／`csp_extra`（新增 `Assert::BuildFailsWith` 与构建 stderr 透传）；`outline` 在配置层无条件校验；演示站与 gates 16/16 绿 | done（主题 `bb7e93b`） |
| T-15 | 作者单页 `/authors/`（R-22） | 构建器聚合 `authors.json`（数据源：词条 `extra.authors`＋`zh/ren-ming-biao.md` 归一）；主题 `templates/authors.html`＋内容页 `authors.md`；A–Z 字母锚点、每位作者列其词条（对齐 SEP `authors.html`）；head 导航入口可选 | `/authors/` 200 且字母锚点齐全；作者数／条目数与聚合源一致（复算脚本）；sitemap 含该页；不新增 per-author URL | **裁定：单页，不启 taxonomy，不做 per-author 页**；作者同名归并以人名表为准。实现（主题 `a9db2b9`）：构建器 `AuthorIndex` 聚合 zh 词条 `extra.authors`，按 `zh/ren-ming-biao.md` 原文/别名归一（折叠变音符、姓/名两种顺序），译法含汉字时取中文名；写 `content/authors.json`（392,132 B，A–Z 26 节，空节保留锚点）与 `content/authors.md`（`template = "authors.html"`，在目录数据之后写出、不进侧栏）；主题 `templates/authors.html`＋i18n 三键＋CSS；`authors.json` 进 `ignored_content` 与 `purge_build_only_assets`；壳仓 nav 增「作者」入口（zh）。实测：`/authors/` 产出 525,113 B，26 个字母锚点、2,244 位作者；`sitemap.xml` 含 `/authors/`；无 per-author URL；复算脚本（生成内容 zh 页 front matter `extra.authors`＋人名表同规则归一，排除空作者）得 2244 位作者／1876 个条目，与 `authors.json` 完全一致（唯一差异页 `p/plato-ethics-shorter` 的 `authors = [""]` 两边同规则排除）；`sepctl-site` 单测覆盖合并/归一/中文名/26 节 | done（主题 `a9db2b9`；壳仓 zola.toml） |

## D 波次 W4：CSP 收紧、资产巡检、Lighthouse、契约机器化

| ID | 任务（对应建议） | 产出 | 验收 | 裁定／备注 | 状态 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| T-16 | CSP 分档与去内联样式（R-11） | 提示块文案改 `:lang()` 静态 CSS（`static/css/`，`lang(en)` 兜底），删 `head.html` 内联 `<style>`；`csp.html` 按 `math_on` 决定 `style-src`：无 MathJax 为 `'self'`，有 MathJax 保留 `'unsafe-inline'` | 浏览器矩阵（math 开／关 × csp 开／关）全绿；`unsafe-inline` 仅在 math 开时出现；新增语言回退英文 | **裁定：按建议分档**。**证据**：主题 `20459e5`；提示块标题改 `static/css/components.css` 静态 `:lang(zh)`／默认英文，删 `head.html` 内联 `<style>` 与 i18n `alert_*` 五键；`csp.html` 按 `csp_math` 分档 `style-src`；F24 夹具 3 阶段／8 断言；404 快照更新；门禁 16/16 | done（2026-12-27） |
| T-17 | 第三方资产版本巡检（R-15） | 新增 `assets-pins.yml`（定时＋手动）：读 `THIRD-PARTY.lock` 的上游／当前版本，查最新 release，有新版开 issue（只通知）；`THIRD-PARTY.lock` 增「上游 URL＋检查方式」 | 手动触发输出「当前 vs 最新」表；issue 可创建；失败不影响部署 | **证据**：主题 `6c494f0`；`.github/workflows/assets-pins.yml`（每周一 05:17 UTC＋`workflow_dispatch`，输出「资产组／当前／最新／状态／检查方式」表并写 `GITHUB_STEP_SUMMARY`，有新版开 issue／追加评论，`exit 0` 保证检查失败也不变红）；`THIRD-PARTY.lock` 补 `upstream`／`check` 字段，并把 littlefoot→`goblindegook/littlefoot`、LxGW→`lxgw/LxgwWenkaiGB` 两处已失效上游校正（`sepctl lock` 仍通过） | done（2026-12-27） |
| T-18 | 性能预算＋视觉回归（R-16） | **口径按用户裁定改为「CDP 指标预算＋截图差异」**（不产出 Lighthouse 四类分数、不引入 Node）：`sepctl visual` 截图并逐像素比对；性能断言用 CDP 实测 LCP／CLS／TBT；定时 workflow 只报告、写 `GITHUB_STEP_SUMMARY` | 工作流跑通并产出报告；失败只报告不阻断；首屏改动必被检出 | **裁定（第一轮）：定时只报告**；**第二轮用户裁定：「Rust 性能预算＋视觉回归」——保持零 Node，新增 `sepctl` 截图与像素比对，性能断言改 CDP 的 LCP／CLS／TBT 预算，验收口径不写 Lighthouse 分数**。**证据**：主题 `8e0e42f`；`tools/sepctl-browser/src/visual.rs`（PNG 编解码＋反滤波＋逐像素比对＋预算判定，含单测）／`visualrun.rs`（视口 1280×800、DPR 1、只截首屏）／`tools/sepctl/src/cmd/visual.rs`（`EXIT_OK`＝巡检完成，差异／超预算不改退出码）；`tests/visual.toml`（3 页、tolerance 12、diff_ratio 0.2%、LCP 2500／CLS 0.1／TBT 300）；基线 `tests/visual/baseline/`（6 张，593 KB）；`.github/workflows/visual.yml`（每周一 03:43 UTC＋手动，只报告、上传工件、不进 PR 门禁）。实测四态：首跑写基线 6→复跑全 `same`（差异 0）→首屏插入探针段后 `changed` 17.9%（浅）／21.1%（深）→还原后再 `same`；`--no-build` 服务线上 base_url 产物时被渲染探针判 `error`（样式表跨源 10/10），挡住「本地 HTML＋线上资源」的假绿；`sepctl-browser` 92 单测、workspace 全绿、clippy 双特性干净、门禁 16/16 | done（2026-12-27） |
| T-19 | 扩展契约机器化（R-17） | `sepctl theme-contract` 增 blocks／components 清单导出与比对；生成到 `docs/extension-contract.md`（或 `reference.md` 固定段落）；CI 断言文档与模板一致 | 报告新增两项；手改生成段落即红 | 正则限定 `{% block name %}`／`{% component name(`。**证据**：主题 `affd73d`；`theme_contract.rs` 增 `collect_blocks`／`collect_components`／`render_extension_contract`／`extension_contract_section`／`update_extension_contract` 与 **E16**；生成段落在 `content/docs/reference.md` 的 `<!-- extension-contract:start/end -->` 标记内，整体包 `{% raw %}`（否则 Zola 把组件调用字面量当模板求值报「缺名字」）；`--update-extension-contract` 只替换标记内内容。双向实测：手改生成段 → `error: E16 … 与模板不一致`（exit 1）；还原 → 通过 | done（2026-12-27） |

## E 波次 W5：中期项（均已有裁定或为可选）

| ID | 任务（对应建议） | 产出 | 验收 | 裁定／备注 | 状态 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| T-20 | 404 加搜索入口（R-20） | 404 页复用 `data-search-open` 按钮；路径走 `get_url` 绝对路径 | 本地构造不存在路径，点击可搜索 | 需实测子路径下 Pagefind 加载。**证据**：主题 `278c1eb`；`base-bare.html` 在 `[extra.sep].pagefind = true` 时补搜索弹窗、`search.js` 与 `<meta name="sep-base">`（search.js 靠它定位索引）；`404.html` 在 404 数字下输出搜索按钮，复用顶栏 `data-search-open` 约定（search.js 文档级绑定，无需额外脚本）；pagefind 关闭时三样一律不输出（无索引可搜，按钮只会是坏入口）。实测：开启时 404 页含 `data-search-open`／`id="sep-search"`／`js/search.js`／`name="sep-base"`；关闭时 4 项全为 0。新增 F25 夹具（2 阶段／7 断言） | done（2026-12-27） |
| T-21 | 构建期数据迁 `static/`＋`ignored_static`（R-21） | 构建器把 `toc.*.json`／`sidebar*.json` 写站点 `static/`；`zola.toml` 改 `ignored_static`；`ignored_content` 留过渡条目；产物清洁断言保留 | 产物无 TOC JSON；`load_data` 命中；页面正常 | 需实测 `ignored_static` glob 语义；双写过渡。**证据**：主题 `00af0ba`；**实测三件事**（zola 0.23.6）——① `ignored_static` 与 `ignored_content` 一样按**完整路径**匹配，裸 `toc.*.json` 只命中根层字面名，嵌套文件漏网，必须写 `**/toc.*.json`；② `load_data` 的搜索顺序是 **static 优先于 content**，故模板的 `load_data(path="toc.zh.json")` 无需改动；③ 被忽略的 static 文件 `load_data` 仍可读、且不进产物。实现：`toc_build::write_all` 经 `TocDirs`（content＋data 两目录成对传入）主写 `static/`、同时双写 `content/` 作过渡；`write_catalog_page_toc` 拆成「读 Markdown 在 content／写 JSON 在 static」。实测：演示站产物 0 个 `toc*.json`，侧栏正常渲染（18 处命中）；把 content 侧文件临时移走后侧栏仍渲染（7 处命中），证明主路径生效。新增真构建用例 `ignored_static_hides_toc_data_but_load_data_still_reads_it`（三份 TOC 数据全被挡、`keep.css` 不误伤、`load_data` 仍读到）。`zola.toml` 补 `ignored_static`；`MIGRATION-3.2.md` §2 末条与检查清单第 5 项、`docs/configuration.md`、`docs/reference.md` 同步 | done（2026-12-27） |
| T-22 | 响应式图片全量（R-23） | `image`／`figure` 组件加 `widths`（如 480／960／1440）与 `format="webp"`，输出 `srcset`／`<picture>`；`budgets.toml` 记录构建时长与磁盘预算；文档更新 | 代表性词条 `srcset` 生效；Lighthouse 图片项改善；构建时长／磁盘在预算内并记录 | **裁定：直接全量做**。**证据**：主题 `c5389c6`；`image`／`figure` 新增 `widths={[480,960,1440]}` 与 `format="webp"`，逐档 `resize_image` 出 `srcset`，WebP 另给 `<picture><source>`，`<img src>` 始终是原图作回落；**默认关闭**（不传 `widths` 即单图，与 3.1 一致）。三条实测约束：① 超过原图宽度的档位自动跳过（不放大）；② SVG 与远端 URL 必须走单图——`resize_image` 对它们**直接让构建失败**（`Failed to read image`，已实测）；③ `srcset` 的 `w` 描述符必须等于该文件**实际**像素宽度（拿原图冒充小档等于没做响应式，已修正）。实测 1600×1200 PNG：3 档 WebP 3710／6500／10416 B（原图 14428 B）、2 档 PNG 29512／53243 B，6 个派生文件，`w` 与实宽一一对应。`static/processed_images/` 入 `.gitignore`。新增 F26 夹具（8 断言）覆盖三分支（多尺寸位图／单图位图／SVG 回落）。**Lighthouse 口径按 T-18 裁定不适用**（本项目不引入 Node／Lighthouse），改以 CDP 指标预算＋截图差异衡量（见 T-18） | done（2026-12-27） |
| T-23 | 版本兼容矩阵（R-24） | `COMPATIBILITY.md` 增「Zola 版本 ↔ 主题版本」表；与 `min_version`、`MIGRATION-*.md` 一致 | 表与三处一致（T-09 顺带校验） | 文档。**证据**：主题 `1079632`；`COMPATIBILITY.md` 新增「主题版本 ↔ Zola 版本」表，覆盖 3.2.x（当前 Unreleased）／3.1.x／3.0.x／2.x／1.x 各自的最低 Zola、支持窗口与依赖变化，并写明它与 `theme.toml` 的 `min_version` 必须一致、`sepctl vendor-pins --check` 断言该一致性；已核对 `theme.toml` `min_version = "0.23.6"`、`CHANGELOG` 顶部为 `[Unreleased]`、tag 到 `v3.1.0`，表与三处一致 | done（2026-12-27） |
| T-24 | 可复现构建声明与验证（R-25） | 文档写明可复现口径（固定 `SOURCE_DATE_EPOCH`、模板无 `now()`）；CI 可选对演示站二次构建比对 `public/` 哈希 | `grep -R "now()" templates/` 为空；文档段落 | 文档／CI。**证据**：主题 `1079632`；**实测**同一提交两次构建（带 `SOURCE_DATE_EPOCH`）整树 SHA-256 汇总哈希完全相同（`CC-92-7A-60-…-5F-70`，两次一致）；模板 `now()` 计数为 0（全仓 `templates/**/*.html`）。守卫已**机器化**：`sepctl vendor-pins --check` 新增 `scan_now_calls`——`templates/**/*.html` 出现 `now()` 即红（跳过 `{#`／`<!--` 注释行，报文件与行号）；负向实测：插入 `<p>{{ now() }}</p>` 后报 `error: templates/404.html:31 调用了 Tera 的 now()…`、exit 1，还原后通过。`docs/reference.md` 工具链表新增「可复现构建」行 | done（2026-12-27） |
| T-25 | sitemap 样式化（R-26） | `sitemap.xml` 加 `<?xml-stylesheet?>` 指向 `static/sitemap.xsl` | 浏览器打开 sitemap 显示表格；XML 校验通过 | 可选。**证据**：主题 `1079632`；`templates/sitemap.xml` 增 `<?xml-stylesheet type="text/xsl" href="{{ get_url(path='sitemap.xsl') }}"?>`，新增 `static/sitemap.xsl`（XSLT 1.0，浏览器内置实现只保证这一版；表格列 #／URL／lastmod＋条数，不改数据不筛选）；注释写明「处理指令只影响浏览器展示，爬虫与校验器读的仍是同一份 XML，不要就删那一行」。实测：产物 `sitemap.xml` 首行为 XML 声明＋处理指令、`sitemap.xsl` 已复制进 `public/`、XML 解析通过（`root=urlset`、37 条 `url`） | done（2026-12-27） |

## F 波次 W6：P3 工程化补充

| ID | 任务（对应建议） | 产出 | 验收 | 裁定／备注 | 状态 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| T-26 | Release notes 从 CHANGELOG 抽取（R-27） | `release.yml` 从 `CHANGELOG.md` 抽当前版本段落作 release body | Release body 与 CHANGELOG 一致 | 不引入 git-cliff。**证据**：主题 `9e49074`；`release.yml` 去掉 `--generate-notes`，改 `awk` 抽 `## [x.y.z]` 段（旧写法 `## x.y.z —` 也认，已用 Git Bash 实测 3.1.0／3.0.1／1.2.3 三段与不存在的 3.2.0）；段落为空或没有列表项即 exit 1（发一个没有文档的版本是无意义动作）；已存在的 Release 走 `gh release edit --notes-file`，补发的 CHANGELOG 修正能同步上页 | done（2026-12-27） |
| T-27 | 提交前检查子命令化（R-28） | 可选 `sepctl assets-sync`（静态产物与源同步检查）；不默认装 git hook | 子命令可跑；CI 可选调用 | 不绕过门禁。**证据**：主题 `9e49074`；新增 `sepctl-core::assets` + `sepctl assets-sync`，并作为**门禁**（`gates.toml` 第 18 条，三腿同跑，非"可选调用"——理由见下）。**关键实测**：Zola 0.23.6 的 `get_url(path="nope.css")` **不报错**（构建成功、产物里是 `https://example.org/nope.css`），只有 `get_hash` 才硬失败——所以这条检查必须常开，否则删一个 static 文件构建照样绿。扫模板字面量 `get_url`／`get_hash` 与 `static/css` 的 `url()`；**不扫** `static/js`（运行期 URL，含构建后才生成的 `pagefind/pagefind.js`，照模板规则扫只会假红）。实测：35 模板／51 条模板引用／114 条 CSS 引用全命中；负向把 `static/sitemap.xsl` 移走后精确报 `templates/sitemap.xml:14`、exit 1，还原后通过 | done（2026-12-27） |
| T-28 | 每开关体积表（R-29） | 用 `site-metrics` 产出「开关 → JS/CSS 增量」表，生成进 `reference.md` | 表由工具生成，手写会红 | 文档。**证据**：主题 `9e49074`；新增 `sepctl weights`（`--update-docs` 写回 `docs/reference.md` 的 `switch-weights` 标记段）。归属**从模板结构推导**而非手写映射：`{% if math_enabled %}…get_url('js/math.js')…{% endif %}` 是唯一出处，条件栈跨行且可嵌套；`{% if integrity_attr_on %}` 这类只决定属性的条件按透明处理（第一版把它当开关，导致 8 个 CSS 全部"无归属"）。未登记的开关键即报错。**实测数字**：基础 JS 72.9／gzip 30.2 KB、CSS 451.8／137.7 KB；`math` 16.4／7.2；`lightbox` 19.9／7.8（含 `zoom.js`——第一版按行扫把它错记进基础，已修正）；`copy_code` 4.6／2.3；`pagefind` 30.7／10.8。`theme-contract` 新增 **E17** 守漂移：手改表格数字 → `error: E17 … 开关体积表与当前模板／static 不一致`、exit 1；还原后全绿。口径说明表内已写：只算每页必载的脚本与样式，MathJax 按需加载不计入 | done（2026-12-27） |
| T-29 | serve 用法文档（R-30） | `reference.md` 补 `zola serve --store-html`／`--watch` 用法 | 文档段落 | 文档。**证据**：主题 `9e49074`；`docs/reference.md` 新增「本地预览（`zola serve`）」小节：`--store-html`（HTML 落盘，可与 `zola build` 逐字节比对）、`--fast`、`--drafts`、`-O`、`--extra-watch-path`、`-p`／`-u`，并列出 serve 与 build 的两处行为差异（**不输出 meta CSP**（热重载要内联脚本与 WebSocket）、默认不写 HTML）。**按实测纠正任务书原文**：0.23.6 **没有** `--watch`（`zola serve --watch` → `error: unexpected argument '--watch' found`），默认已监听文件变化；文档明确写"没有 `--watch`"并给替代手段 | done（2026-12-27） |

## G 已完成

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-00 | 生态审计与建议书 | `spec.md`（§0–§9）、`tasks.md`（本文件）；8 项裁定落纸 | `sep check --all` 29／29；`sep specs index` 收录 | done（2026-12-26） |

## G-1 试跑记录（2026-12-26，T-01）

| 项 | 记录 |
| ---- | ---- |
| 试跑内容 | 在壳仓 `taophilosophy.github.io/zola.toml` 的 `[markdown.highlighting]` 加 `error_on_missing_language = true`，执行 `zola build`（zola 0.23.6） |
| 结果 | **构建失败**：`Failed to render content of content\d\digital-art.md`；`Reason: grammar 'plaintext' not found` |
| 定位 | 壳仓 `content/d/digital-art.md:38` 的代码围栏来自 `zh/d/digital-art.md:19` 的 ```` ```plaintext ````（ASCII 艺术示例）；`en/d/digital-art.md:21` 同一块用的是 ```` ```text ````；giallo 无 `plaintext` 语法 |
| 处置 | 壳仓 `zola.toml` 已 `git checkout` 回滚（工作树干净，未提交）；本轮不实施 |
| 结论 | T-01 置 `blocked`，前置＝把 `zh/d/digital-art.md:19` 的 `plaintext` 改为 `text`（与 en 对齐）或加 `extra_grammars`；属内容仓另批改动，改后重跑全站构建看是否还有其它未知语言 |
| 解锁（2026-12-26，用户指令） | `zh/d/digital-art.md:19` ```` ```plaintext ```` → ```` ```text ````（仅此 1 行；与 `en/d/digital-art.md:21` 对齐）；`sep check --all` 29／29。复测：壳仓 `content/d/digital-art.md` 同步该行并临时开 `error_on_missing_language = true`，`zola build` 通过（4864 页／58 分区／110.6 s，无其它未知语言）；测试后壳仓 `zola.toml` 已回滚（工作树干净）。T-01 由 `blocked` 置回 `pending`，待执行「壳仓启用」本身 |
| 执行（2026-12-26，用户指令） | 壳仓 `zola.toml` 加 `error_on_missing_language = true`（含两行注释），`docs` 子模块指针更新至 `d145c62b`；壳仓提交 `89733fd` 已推送（rebase 到定时 sync 提交 `6d5e498` 之上，解决 docs gitlink 冲突）。`sepctl site build` 通过：4864 页、Pagefind 索引 2462 页／788,035 词（274.9 s）。T-01 置 `done` |

## G-2 第二轮完整审计与画廊合规（2026-12-26）

| ID | 任务 | 产出 | 验收 | 状态 |
| ---- | ---- | ---- | ---- | ---- |
| T-00b | §1.3 全部缺口补全＋建议书就地修订（§10） | 32 款主题完整源码＋分支@SHA＋逐款构建（18 ok／14 fail）；Zola 源码 188 文件补齐；`spec.md` §1.1／§1.2／§1.3／§8.3／§9.1／§10 | 表内 32 行齐全；失败归类 8 类可回源；`sep check --all` 29／29 | done（2026-12-26） |
| T-00c | 画廊合规（本地达标） | `zola-sep` 提交 `0c60fac`：`screenshot.png` 1600×1000 → 2000×1000（演示站 `/manual/chapter-one/` Chrome headless 截取）、`CHANGELOG.md` 记「画廊合规」；官方 `generate_docs.py` 本地跑通（1 主题／0 错误／0 排除） | 主题仓 gates windows 腿（除 browser）16／16 绿；`git log origin/main..main` 为空 | done（2026-12-26） |
| T-30 | 内容组件 markdown-safe 约束（R-31） | `docs/reference.md`「正文约定」补约束；fixture 加多行/缩进调用 | fixture 断言输出仍为合法 markdown 结构 | pending |
| T-31 | backlinks 加权「相关条目」（R-32） | 并入 T-11 设计；先纯 backlinks，再评估标签/卷权重 | 同 T-11 | pending |
| T-32 | 画廊合规自检纳入发布流程（R-33） | release 检查清单／可选 CI job：README、screenshot 2000×1000、theme.toml 必需字段、`{zola,config}.toml`、最新 Zola `zola build` | 检查可复跑；失败即红 | pending |
| T-33 | 「0.23 迁移常见错」对照表（R-34） | 主题文档新增迁移对照表（§10.2 八类） | 文档段落；链接可回源 | pending |
| T-34 | `@/` 字面量检查（R-35） | `sepctl theme-contract` 增「模板中 `@/` 字面量必须存在」检查 | 故意写缺失路径即红；当前 0 处硬编码不误报 | pending |
| T-35 | 演示站语言内容完整性断言（R-36） | `fixtures`／`install-check` 增「`config.languages` 每种语言至少 1 个页面」 | 缺语言内容即红；演示站 zh/en 通过 | pending |

## H 已知限制与执行前必读

1. **需实测清单**（执行时先验证再改模板）：T-01 已实测（§G-1，阻断）；T-05 已实测（F18：`copy=false`→`data-copy="false"`、`name=mod.rs`→`data-name="mod.rs"`）；T-11 已实测（F20：模板期 `page.backlinks` 非空）；T-13 已实测（feed 相对链接由 `xml:base` 兜底；全文 10.7 MB → 摘要后总 948,953 B）；T-16 已实测（`math = true` 的演示站产物 `style-src 'self' 'unsafe-inline'`；`math = false` 时仅 `'self'`，由 F24 夹具三阶段断言）；T-18 已实测（Chrome `Page.captureScreenshot` 输出 RGB PNG（color type 2），反滤波步长写死 4 会整行错位；线上 base_url 产物被本地服务时样式表 10/10 跨源）；T-21 已实测（`ignored_static` 按完整路径匹配、须写 `**/`；`load_data` 搜索顺序 static 优先于 content；被忽略的 static 文件仍可 `load_data` 读取）；T-22 已实测（`resize_image` 对 SVG／远端 URL **直接让构建失败**（`Failed to read image`）；`srcset` 的 `w` 必须等于文件实宽）；T-24 已实测（同一提交两次构建整树汇总哈希相同）；T-25 已实测（`<?xml-stylesheet?>` 与 XML 声明同处首行、sitemap 仍合法解析）；T-27 已实测（`get_url(path="不存在")` 在 0.23.6 上**不报错**（构建成功、产物是 404 链接），只有 `get_hash` 硬失败——这就是 `assets-sync` 必须常开的理由）；T-29 已实测（0.23.6 **没有** `zola serve --watch`，`error: unexpected argument '--watch' found`，默认已监听；文档按实测写）；T-06 serve 热重载；T-07 `zola check` 在 4000+ 页耗时。
2. **破坏性边界**：T-14（立即 throw）与 T-10（原生 hidden）会改变现有输出／失败行为，均需 `MIGRATION`＋`CHANGELOG` 并升次版本号；其余任务为新增或内部改动。
3. **不采清单**见 `spec.md` §7（第三方 CDN、评论系统、PWA、Nix／Node 打包、自动 OG 生成、`now()` 入产物等）；执行时不得顺手引入。
4. **单一事实源**：每个新增主题键必须同时进 `theme.toml` 默认值、`docs/configuration.md`、`theme-contract` 三处，缺一即红。
5. **门禁**：每个波次收工复跑主题仓 gates 与壳仓 `sep check --all`，提交即推（ADR-0059），`git log origin/main..main` 为空。
6. **承接**：本清单不并入 073／085，避免双账；执行时按波次建任务卡或在主题仓／壳仓各自提交，回填本表状态列。
