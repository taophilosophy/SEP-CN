# 086 — Zola 生态全面审计与主题/站点改进建议书（2026-12-26）

- 编号：`specs/086-zola-ecosystem-audit`；立项日期：2026-12-26
- 性质：**只读审计 + 建议书**（不执行改造；每条建议单列优先级、兼容性影响与验收判据，待用户裁定后另立任务）
- 上位：`.specify/memory/constitution.md`、`rules/08-intent-first.md`、`rules/05/rust-engineering.md`
- 关联：`specs/079-theme-generalization/`（主题通用化）、`specs/082-theme-out-of-box/`（开箱即用）、`specs/084-theme-security-audit/`（主题安全审计）、`specs/085-full-audit-quality-hardening/`（全量审计）

## 0 方向声明（rules/08 §1）

### 0.1 用户指令与意图复述

> 用户原话：“联网复核全面审计其他zola（避免手动hack等不规范或无法向后兼容等做法）及其流行主题（至少10款）源代码（拉取到临时目录进行审计），找出其优秀可借鉴的设计或功能或内容或其他（标准、安全、规范、文档、部署方法等等），形成不计成本的最佳改进建议书”

意图复述：联网拉取 Zola 生成器本体与官方主题目录中流行的 Zola 主题（≥10 款）的源代码到**仓库外的临时目录**，逐项审计其在标准、安全、规范、文档、部署、工程化上的做法，提炼可借鉴项与应避开的反模式，再对照本仓（`SEP-CN`）、主题仓（`zola-sep`）与壳仓（`taophilosophy.github.io`）的现状，产出一份**尽量完整、优先级清楚、可直接排期**的改进建议书。建议一律要求**优先用 Zola 官方机制**，避免手改产物、旁路补丁与破坏向后兼容的做法。

### 0.2 目标

1. 拉取并审计 Zola 0.23.6 的官方文档、变更日志与关键源码（模板内建、配置、serve 注入逻辑）。
2. 拉取并审计不少于 10 款流行主题的完整源码（官方主题目录 `themes.getzola.org` 收录条目为准）。
3. 产出能力矩阵、逐主题亮点与反模式、我方现状对照与缺口清单。
4. 形成分级（P0／P1／P2／不建议）改进建议，每条给出：问题、依据（来源文件）、方案、兼容性、风险、验收判据。
5. 交付本建议书（只读结论，不改任何生产代码）。

### 0.3 非目标

1. 不修改 `zh/`、`en/`、`html/`、`baseline/`、`tasks/` 的业务内容；不改主题与壳仓的生产代码。
2. 不引入新的构建依赖、不新增 Python／Node 工具链、不改 CI 门禁清单。
3. 不评价各主题的审美；只评工程做法与可迁移设计。
4. 不对任何主题或 Zola 本体提交上游 PR／issue。
5. 审计下载物只落在临时目录（`%TEMP%\zola-audit-20261226`），不入库、不进提交。

### 0.4 验收判据

1. 建议书含：样本清单（≥10 款，含来源、分支、许可、拉取状态）、Zola 能力盘点表、主题能力矩阵、逐主题审计、我方缺口（带证据）、分级建议、路线图、不建议清单、证据附录。
2. 每条建议可回源到：Zola 官方文档／源码路径，或某主题的具体文件路径，或我方仓的 `文件:行`。
3. 明确区分「已核实」「需实现时实测」「截断未覆盖」三类信息，不把推测写成事实。
4. `sep specs index` 与 `sep check --all` 在本建议书落盘后仍全绿。

### 0.5 基点与手段

| 项目 | 取值 |
| ---- | ---- |
| 开工基点 | `c1003452`（`git log -1`，工作树干净） |
| 临时审计目录 | `C:\Users\ykla\AppData\Local\Temp\zola-audit-20261226`（仓库外） |
| 拉取方式 | 第一轮：`codeload.github.com` tarball；单文件走 `cdn.jsdelivr.net/gh`。第二轮（§10）：`git ls-remote` 取分支与 SHA，`codeload`／`codeberg.org`／`gitlab.com` 归档＋jsdelivr 补件；官方画廊 `getzola/themes` 清单与 `generate_docs.py` |
| 新手段 | 无（只读网络拉取 + 文档产出；不向仓库引入脚本／工具链，不需 §10 试金石） |
| 工具链限制 | 本机网络出口约 14–20 KB/s 且有长连接停滞（第一轮 tarball 截断，第二轮用停滞检测＋重试＋单文件补取解决，见 §10.1） |
| 版本 | 第一轮 2026-12-26；第二轮（§10 完整审计＋画廊合规）2026-12-26 |

## 1 审计样本与方法

### 1.1 样本总表（第二轮完整版，2026-12-26）

> 第一轮 14 款后，按用户指令补全 §1.3 全部缺口：**32 款主题**全部拉取完整源码、记录分支与 commit 哈希、并逐款执行 `zola build`（本机 zola 0.23.6）。样本全部来自官方画廊 `getzola/themes` 的 163 个子模块清单（`themes.csv`）与 Zola 官方组织仓库；「构建」列 `ok`＝`zola build -o <tmp> --force` 成功，`fail`＝失败（原因归类见 §10.2）。

| # | 主题 | 仓库 | 许可 | `min_version` | 文件数 | 分支@SHA | 构建 |
| --- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| 1 | tabi | `welpo/tabi` | MIT | 0.23.6 | 556 | main@095b4f36 | ok |
| 2 | abridge | `Jieiku/abridge` | MIT | 0.23.6 | 320 | master@ef81556c | ok |
| 3 | apollo | `not-matthias/apollo` | MIT | 0.14.0 | 237 | main@31e30e27 | ok |
| 4 | adidoks | `aaranxu/adidoks` | MIT | 0.15.0 | 283 | main@5c698271 | fail |
| 5 | linkita | `salif/linkita` | MIT | 0.23.6 | 195 | main@21bf5120 | ok |
| 6 | kita | `st1020/kita` | MIT | 0.23.6 | 80 | main@46e497df | fail |
| 7 | xuan | `jhq223/xuan` | MIT | 0.23.6 | 132 | main@e0a85313 | ok |
| 8 | hook | `InputUsername/zola-hook` | MIT | 0.23.0 | 25 | main@0d318155 | ok |
| 9 | even | `getzola/even` | MIT | 0.17.0 | 45 | master@994bfdb4 | fail |
| 10 | book | `getzola/book` | MIT | 0.17.0 | 29 | master@4d4c44d8 | fail |
| 11 | hyde | `getzola/hyde` | MIT | 0.11.0 | 16 | master@fe9cd5a2 | fail |
| 12 | zola.386 | `lopes/zola.386` | MIT | 0.10.1 | 80 | master@0efe65d9 | fail |
| 13 | after-dark | `getzola/after-dark` | MIT | 0.19.1 | 36 | master@92f883ac | fail |
| 14 | duckquill | `codeberg.org/daudix/duckquill` | MIT | 0.23.0 | 158 | main@6b9fe6ae | fail |
| 15 | serene | `isunjn/serene` | MIT | 0.23.4 | 57 | main@96cbbbf7 | ok |
| 16 | still | `wjianbo/zola-theme-still` | MIT | 0.22.0 | 20 | main@8396636a | ok |
| 17 | nivis | `Resorie/zola-theme-nivis` | MIT | 0.23.4 | 67 | master@e898dba5 | ok |
| 18 | zolarwind | `thomasweitzel/zolarwind` | MIT | 0.23.5 | 180 | main@d6714f8d | ok |
| 19 | archie-zola | `XXXMrG/archie-zola` | MIT | 0.23.4 | 59 | main@e9bfd022 | ok |
| 20 | void | `1eedaegon/zola-theme-void` | MIT | 0.23.0 | 69 | main@8a2f0ec0 | ok |
| 21 | docsascode | `codeandmedia/zola_docsascode_theme` | MIT | 0.10.0 | 76 | master@a968766e | fail |
| 22 | just-the-docs | `jakeswenson/zola-just-the-docs` | MIT | 0.11.0 | 67 | master@652a6e82 | fail |
| 23 | MATbook | `srliu3264/MATbook` | MIT | v1.0 | 52 | main@389ce0a3 | ok |
| 24 | wiki-like | `aterenin/wiki-like` | MIT | 0.23.0 | 28 | main@0abbab1e | ok |
| 25 | academic-paper | `aterenin/academic-paper` | MIT | 0.23.0 | 32 | main@f35795b3 | ok |
| 26 | papermod_2 | `dawnandrew100/zola-theme-papermod-2` | MIT | 0.4.0 | 48 | master@22315046 | fail |
| 27 | volks-typo | `gitlab.com/tisgoud/zola-volks-typo-theme` | MIT | 0.23.0 | 111 | main@6a748da2 | ok |
| 28 | suckless | `enzv/zola-suckless-theme` | MIT | 0.22.0 | 49 | main@2bbe404e | fail |
| 29 | jiaxiang | `iWangJiaxiang/zola-theme-jiaxiang.wang` | AGPL | 0.19.2 | 536 | main@8e911092 | fail |
| 30 | DeepThought | `RatanShreshtha/DeepThought` | MIT | 0.23.0 | 144 | main@b1f5027a | ok |
| 31 | anemone | `Speyll/anemone` | GPL-3.0 | 0.23.5 | 38 | main@23fd554d | ok |
| 32 | hermit | `VersBinarii/hermit_zola` | MIT | 0.4.0 | 30 | master@94faef22 | fail |

> 说明：文件数为解包后实测（含内容与静态资源）；`min_version` 为各主题 `theme.toml` 自述值，未必与 0.23.6 兼容（见 §10.2）；SHA 为 2026-12-26 查询的 HEAD。`abridge` 批量跑时曾出现一次瞬时失败，单跑复测通过（3.0 s），按 `ok` 计。构建合计 **18 ok / 14 fail**。

### 1.2 Zola 本体审计材料

| 材料 | 来源 | 落点（临时目录） |
| ---- | ---- | ---- |
| 变更日志（0.17→0.23.6） | `getzola/zola@master/CHANGELOG.md` | `zola-src/CHANGELOG.md` |
| 文档 60 篇 | `docs/content/documentation/**/*.md` | `zola-src/docs/content/documentation/` |
| 全量源码 188 文件（第二轮补齐） | `components/**`、`src/**`、`crates/**`（经 jsdelivr 单文件拉取，0 失败） | `zola-src/components/`、`zola-src/src/`、`zola-src/crates/` |
| 内建模板 | `components/templates/src/builtins/*`（atom／rss／sitemap／robots／anchor-link 等） | `zola-src/components/templates/src/builtins/` |
| 配置定义 | `components/config/src/config/{mod,markup,languages,link_checker,search}.rs` | 同上目录 |
| 模板函数与过滤器 | `components/templates/src/{lib.rs,functions/*,filters/*}` | 同上目录 |
| serve 注入逻辑 | `components/site/src/lib.rs` L646–654（live reload 注入） | `zola-src/components/site/src/lib.rs` |
| 全仓文件清单 | GitHub Trees API（`zola-tree.json`，771 条） | 临时目录 |
| 画廊清单与生成器 | `getzola/themes`：`.gitmodules`（163 条）、`generate_docs.py`、CI 工作流 | `gallery/`（`themes.csv`、`generate_docs.py`） |

### 1.3 第一轮局限与第二轮完成情况

| 第一轮局限（原 §1.3） | 第二轮完成情况（2026-12-26） | 证据 |
| ---- | ---- | ---- |
| 1. 网络截断：`zola`／`after-dark`／`tabi` 的 tarball 在 5–14 MB 处截断 | **已解决**：Zola 全量源码 188 文件补齐；tabi 全量（`templates/` 95 文件、`i18n/`、`static/` 150 文件、`sass/` 39 文件、`content/` 补 27 个缺失文件），`zola build` 通过（79 页，2.7 s）；after-dark 全量 29 文件（templates／sass／static／theme.toml／config.toml），构建失败（`highlight_code` 旧键） | `zola-src/`、`ex/tabi/tabi-main/`、`ex/after-dark/after-dark-master/` |
| 2. 未取样本：duckquill、serene、still、nivis、zolarwind、archie-zola、void 等 | **已解决**：新增 18 款全部取齐（含 codeberg 的 duckquill、gitlab 的 volks-typo、wiki-like、MATbook、academic-paper、DeepThought、anemone、hermit、docsascode、just-the-docs、papermod_2、suckless、jiaxiang），总计 32 款 | `ex2/` 各目录、`t2/*.tar.gz` |
| 3. 未运行构建 | **已解决**：32 款逐款 `zola build -o <tmp> --force`（zola 0.23.6），18 ok／14 fail，失败原因归类见 §10.2 | `buildcheck2.csv` |
| 4. 未记录 commit 哈希 | **已解决**：32 款均记录「分支@SHA」（`orig-sha.csv`、`fetch6/fetch7` 日志），已并入 §1.1 表 | `orig-sha.csv` |

**残留局限（第二轮后）**：① 仅用 zola 0.23.6 一个版本构建，未逐版本复现旧主题的「当年可构建」；② 未对每款主题跑 `zola check`／链接检查（仅构建）；③ 未构建画廊站点本身（仅对我方主题跑了官方 `generate_docs.py`，见 §10.5）；④ 主题审计以源码与文档静态阅读为主，未逐款做浏览器实测。

## 2 Zola 0.23.6 官方能力盘点

### 2.1 已核实的关键能力（按文档／源码）

| 能力 | 出处 | 我方是否使用 |
| ---- | ---- | ---- |
| Tera 2 组件（替代 0.23 移除的 shortcodes） | CHANGELOG 0.23；`content/overview.md` | 是（`templates/components/content.html`、`sep.*` 组件） |
| 可选链 `page?.extra?.x`、`or`、`throw()` | Tera 2 | 可选链：是；`throw()`：**否** |
| `hidden` 页面／分区字段 | `content/page.md`；CHANGELOG 0.23 | **否**（自造 `extra.hidden`） |
| `backlinks`（页面／分区） | `templates/pages-sections.md` L65、L113 | **否** |
| `reading_time`（按语言语速）、`word_count` | `templates/pages-sections.md` | **否** |
| `aliases` 暴露给模板 | CHANGELOG 0.23 | 未用 |
| `section.higher/lower` | CHANGELOG 0.23 | 未用（`page.lower/higher` 已用） |
| `get_section(..., allow_missing=true)` | CHANGELOG 0.23 | 是 |
| `text_direction()` | CHANGELOG 0.23（0.23.5 修接线） | 是 |
| `@/` 内部链接解析 colocated 资产 | CHANGELOG 0.23 | 未用（用相对路径） |
| `skip_content_templating` | CHANGELOG 0.23；`configuration.md` | 是（壳仓 `["**/*.md"]`） |
| `markdown.highlighting.error_on_missing_language` | `configuration.md` | 演示站：是；**壳仓：否** |
| `markdown.highlighting.data_attr_position` | `configuration.md` | 未设（默认 `code`） |
| `markdown.highlighting.add_color_scheme` | `configuration.md` | 默认 |
| `markdown.highlighting.extra_grammars/extra_themes` | `configuration.md` | 未用 |
| 代码块 `copy` 属性 → `data-copy` | CHANGELOG 0.21 | 未用（`copy-code.js` 未读该属性） |
| 代码块 `name=mod.rs` → `data-name` | CHANGELOG 0.20；`syntax-highlighting.md` L165–193 | 未用（无样式） |
| `linenos`／`linenostart`／`hl_lines`／`hide_lines` | `syntax-highlighting.md` | 解析器支持，主题未做样式定制 |
| `external_links_class` | `configuration.md` | 是（`external-link`） |
| `external_links_target_blank`／`no_follow`／`no_referrer` | `configuration.md` | 未用（默认同窗） |
| `github_alerts` | `configuration.md` | 是 |
| `definition_list` | `configuration.md` | 否 |
| `render_emoji` | `configuration.md` | 否（学术文本，建议保持关） |
| `smart_punctuation` | `configuration.md` | 否（正确：译文标点自管） |
| `generate_feeds`＋`feed_filenames`（atom／rss／json／ics）＋`feed_limit` | `configuration.md`；`templates/feeds/index.md` | **否**（壳仓 `generate_feeds = false`） |
| `include_in_feeds` | CHANGELOG 0.23；`content/page.md` | 未用 |
| `exclude_paginated_pages_in_sitemap` | `configuration.md` | 未用（无分页） |
| `taxonomies`＋`taxonomy_root` | `configuration.md` | 未用 |
| `search.index_format`（elasticlunr／fuse；js／json） | `configuration.md` | 否（用 Pagefind，中文需要） |
| `link_checker.skip_prefixes`／`skip_anchor_prefixes` | `configuration.md` | 否（用自建忽略表） |
| `ignored_static` | `configuration.md` | 否（用 `ignored_content`） |
| `preserve_dotfiles_in_output` | `configuration.md` | 未用 |
| `config.mode`（build／serve／check） | `templates/overview.md` | **否** |
| `zola_version` | CHANGELOG 0.21 | **否** |
| `get_hash` 缓存、`get_url(cachebust)` 缓存 | CHANGELOG 0.23.5 | 是 |
| `resize_image(..., filter=)` | CHANGELOG 0.23 | 未用 |
| `get_image_metadata(..., allow_missing=true)` | 文档 | 是 |
| `zola check`（站内／锚点／外链） | `cli-usage.md` | 仅周巡检 `compat.yml`；**PR 门禁未跑** |
| serve 注入 live reload（内联 script＋ws） | `components/site/src/lib.rs` L646–654 | 与 meta CSP 冲突（见 R-12） |

### 2.2 官方机制边界（避免「以为 Zola 能做」）

1. **无法在模板里输出告警**：Tera 只有 `throw()`（构建失败）与静默两种选择；「警告但不失败」只能交给构建器或 CI。
2. **meta CSP 不支持 `frame-ancestors`／`report-only`／`sandbox`**，且必须位于 `<head>` 最前；响应头级策略需要前置代理（我方文档已写明）。
3. **`load_data` 远程 URL** 可在构建期拉取外部数据（文档示例），但会引入构建期网络依赖与不确定性；本仓「零信任、可追溯」口径下不建议用于生产站。
4. **无内建 backlinks UI、无内建分页 UI、无内建 TOC UI**：数据由 Zola 提供，呈现归主题。
5. **Zola 不生成 `_headers`／`netlify.toml` 等托管平台响应头配置**：需站点自行维护（GitHub Pages 无响应头，故走 meta CSP）。
6. **0.23 移除 shortcodes**：旧主题（even、zola.386、after-dark 等）里的 `templates/shortcodes/*` 在 0.23 下不再生效，需改 Tera 组件——这是评估「老主题能否直接抄」的硬边界。

## 3 主题横向审计

### 3.1 能力矩阵（源码实测，✓ 有／— 无／△ 部分或依赖第三方）

| 主题 | SEO/OG | JSON-LD | CSP | SRI | i18n | 搜索 | 数学 | 评论 | 工程化 | 部署 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| tabi | ✓ | △ | ✓ 配置驱动 | — | ✓ 多语言词典 | ✓ elasticlunr | KaTeX | ✓ 4 种 | CI＋actions.lock＋pre-commit＋cliff | gh-pages |
| abridge | ✓ 含分页感知 hreflang | △ | ✓ 手填字符串 | ✓ | ✓ | ✓ 4 后端 | KaTeX | — | Node 打包＋验证下载脚本 | Netlify／CF Pages |
| apollo | ✓ | — | — | — | △ | ✓ elasticlunr | MathJax | ✓ giscus | Playwright 视觉回归＋Lighthouse CI＋Nix | GH Actions |
| adidoks | ✓ | ✓ 4 类 | — | △ | ✓（fi） | ✓ elasticlunr | KaTeX/MathJax | — | 弱 | Netlify |
| linkita | ✓ 含 rel=license 等 | — | — | — | ✓ | ✓ elasticlunr_js | KaTeX | ✓ giscus | just＋CHANGELOG＋双分支 | — |
| kita | ✓ | — | — | — | △ | — | KaTeX | ✓ giscus | pnpm | CF Pages |
| xuan | ✓ | — | ✓（承 tabi） | — | ✓ | ✓ Pagefind | — | — | smoke 脚本 | CF（wrangler.toml） |
| hook | ✓ 基础 | — | — | — | — | — | — | — | 弱 | — |
| even | ✓ 基础 | — | — | △ | — | — | ✓ CDN KaTeX | — | 弱 | — |
| book | ✓ 基础 | — | — | — | — | ✓ elasticlunr | — | — | 弱 | — |
| hyde | ✓ 基础 | — | — | — | — | — | — | — | 弱 | — |
| zola.386 | ✓ 基础 | — | — | — | △ | ✓ elasticlunr | — | ✓ Disqus | 弱 | Netlify |
| after-dark | 未取到 | 未取到 | 未取到 | 未取到 | 未取到 | 未取到 | 未取到 | 未取到 | 未取到 | 未取到 |

> 「工程化」= 自动化测试／格式检查／依赖升级／发布自动化／预提交钩子等可迁移做法；不是主题功能。

### 3.2 逐主题亮点（可借鉴）

**tabi（welpo/tabi）—— 文档化与工程化标杆**

- 安全：CSP 由 `[extra].allowed_domains` 生成（`content/blog/security/index.md`、`templates/partials/content_security_policy.html`）；启用评论／分析／Mermaid 时自动追加对应源；serve 模式追加 `ws:`（L64–67）；数组 `unique | join` 去重拼接。
- 性能与可选 JS：文档逐项给出 JS 体积（搜索 ~23 KB、主题切换 ~1 KB、KaTeX 274 KB、Mermaid ~2.5 MB，见 `content/blog/javascript/index.md`）；「无强制 JS」。
- 内容功能：series（系列文章）、`show_reading_time`（`page.reading_time`，`templates/page.html` L161–167）、Git 仓库历史链接、微格式（`dt-published`／`dt-updated`／`p-category`）、i18n `translate` 组件带 `$NUMBER` 占位、`evaluate_setting_priority`（页面＞分区＞全局，与我方 `sep.setting` 同构）。
- 元数据：`templates/sitemap.xml` 挂 XSL 样式（人可读 sitemap）；`templates/atom.xml` 自定义。
- 工程化：`actions.lock`＋`verify-actions-lock.yml`（`gh actions-lock --verify`，官方锁定校验）；`cd.yml` 用 `git-cliff` 自动生成 release notes；`upgrade-deps.yml` 定时升级 mermaid／katex 并开 PR；`.githooks/pre-commit`（更新 front matter `updated`、压缩 PNG、子集化字体、拦截 draft／TODO／未压缩 JS）。
- 兼容性写法：`base.html` 顶部为 404 等上下文补 `page = {}`／`section = {}`／`paginator = {}` 空表，避免模板对缺失变量报错。
- 文档：`content/blog/*` 即主题文档（含「升级到 Zola 0.23」迁移指南）；`tabi-start` 起步模板仓。

**abridge（Jieiku/abridge）—— 构建安全与组件化**

- `build-zola.sh`：从 `theme.toml` 的 `min_version` 读 Zola 版本；下载后按 GitHub 公开 SHA-256 校验；`safe_extract_tar_gz` 解包前检查成员路径（拒绝绝对路径与 `..`）；私有临时目录＋`umask 077`；固定 tinysearch／rustup／binaryen 版本与哈希。
- SEO 组件（`templates/components/seo.html`）：显式 `index, follow` 与 googlebot／bingbot `max-snippet` 等；分页感知的 hreflang（译文页数不足则不输出该语言 alternate）；taxonomy 页的 hreflang 解析（`get_taxonomy`／`get_taxonomy_term` 带 `required=false`）；`og:locale` 与 `og:locale:alternate`；`article:published_time`／`article:modified_time`。
- 语言切换回退：译文不存在时回退到该语言首页（`templates/base.html` L67–113）。
- 媒体：`<picture>` 组件按 `get_image_metadata` 补 `width/height`；视频 facade（YouTube／Vimeo／Streamable）减少第三方请求；PWA 与离线搜索。
- 主题文档即示例站（`content/overview-*`），并有 `zola-themes-benchmarks` 横向基准仓。

**apollo（not-matthias/apollo）—— 测试与可访问性基线**

- `tests/` 用 Playwright 做内容、导航、主题切换、响应式与**视觉回归快照**；`lighthouserc.json`＋`treosh/lighthouse-ci-action` 做 Lighthouse 预算断言（`ci.yml`）。
- `theme.toml` 声明 `[extra]` 空表并说明「任何键都可被站点覆盖，建议加前缀或嵌套」——与我们的 `[extra.sep]` 命名空间做法一致。
- 反模式：`min_version = "0.14.0"`，但 `templates/base.html` L22 已用 Tera 2 可选链 `page?.extra?.comment`、并有 `templates/components/`——元数据与代码实际要求不符（装到旧版 Zola 必炸）。

**adidoks（aaranxu/adidoks）—— 文档站元数据齐全，但写法需现代化**

- `templates/macros/head.html`：`robots` 与 googlebot／bingbot；JSON-LD 覆盖 `Organization`／`Person`／`WebSite`＋`SearchAction`／`BreadcrumbList`／`Article`；favicon 组＋`webmanifest`＋`theme-color`；字体 `preload`。
- 文档侧栏直接由 section 树生成（`templates/macros/docs-sidebar.html`）；`authors` taxonomy（`content/authors/`）；`docs-edit-page.html` 生成「编辑此页」。
- 反模式：`created_time="2021-05-01T08:08:00+08:00"` 之类默认日期硬编码；手写 JSON-LD 用逗号拼接，容易产出非法 JSON；`page.extra.images` 无空值保护；内联 `gtag` 脚本（与严格 CSP 冲突）；`config.toml` 仍用 `generate_feed`（0.19 起改名 `generate_feeds`）；`is_netlify` 分支写进模板。

**linkita（salif/linkita）—— head 细节最全**

- `templates/partial_head.html`：`meta name="generator" content="Zola v{{ zola_version }}"`；标题／描述 `truncate`；`article:published_time`／`modified_time`／`author`／`tag`；`hreflang` 可按语言映射（`config.extra.languages.<lang>.hreflang`）；feed `<link rel="alternate">`（atom／rss 分类型）；`rel="license"`／`rel="privacy-policy"`／`rel="terms-of-service"`／`rel="search"`；`webmanifest`；相对 URL 模式（`data-href`）。
- `templates/components/_scripts.html`：按 `config.mode` 切「serve 用未合并模块／build 用合并后的 `zola-theme.min.js`」。
- `theme.just`：提交前比对模板改动与静态产物是否同步（`commit_diff`），并跑 `zola check --skip-external-links`。
- 版本兼容：`main` 分支对 Zola ≥0.23（Tera 2），`tera1` 分支对旧版——用分支而不是硬编码兼容层。
- 组件化 head（`_head_preload`／`_head_style` 的 `theme-color` 带 `data-light/data-dark`）。

**kita（st1020/kita）—— 扩展点设计**

- `templates/injects/*.html`（head／header_nav／body_start／body_end／page_start／page_end／footer／page_info）：站点放同名文件即注入，不必覆盖整模板。
- 组件：`admonition`（未知 `type` 直接 `throw`，fail-fast）、`gallery`（`resize_image` 缩略图）、`mermaid`、`inline_svg`。
- 浮动侧栏 TOC、projects／archive 页。

**xuan（jhq223/xuan）—— 测试与 CSP 复用**

- `tests/smoke.py`：纯标准库搭临时 fixture 站，跑 `zola build` 后解析 HTML 断言（多语言、组件、日期、分页、订阅、高亮、可选配置）。
- `templates/partials/csp.html` 沿用 tabi 思路；`components/rel_attributes.html` 依 `config.markdown.external_links_*` 生成 `rel` 列表；Pagefind 中文搜索；`data/` 目录放站点数据。

**hook（InputUsername/zola-hook）—— 模板块契约写进 README**

- README 明确列出可覆盖的 Tera blocks（`title`／`description`／`extra_head`／`header`／`content`），把「怎么改主题」变成契约而不是读源码。
- 页面级 `extra.in_header` 控制首页导航项；首页 20 篇最近文章＋按年归档。

**even／book／hyde（官方老主题）与 zola.386 —— 可借小件与反模式**

- even：`templates/shortcodes/katex.html`（0.23 后失效）、`templates/toc.html` 思路、slideout 移动导航；反模式：CDN 加载 KaTeX 0.10.0（旧版）与 cdnjs slideout（无 SRI），第三方 CDN 成为可用性单点。
- book：mdbook 风格搜索摘要（`static/book.js` 的 `makeTeaser` 加权窗口）；侧栏折叠；反模式：搜索索引写死 `search_index.en.js`。
- hyde：`sass/print.scss`（打印样式）；极简 404。
- zola.386：`reading_time`、分页宏、taxonomy 带 rss；反模式：宏而非组件、404 近乎硬编码、Disqus、JS 动画、`page.extra.lang` 改 `<html lang>`。

### 3.3 生态最佳实践 Top 15（按可迁移价值排序）

1. 配置驱动的 CSP，按功能自动放行源，serve 模式加 `ws:`（tabi／xuan）。
2. 主题元数据 `min_version` 与实际语法一致，并由 CI 用该版本实跑（tabi／abridge／linkita；apollo 是反例）。
3. 主题自带隔离 fixture 的冒烟测试（xuan `tests/smoke.py`；apollo Playwright；我方 fixtures＋sepctl 同构）。
4. Lighthouse 预算断言与视觉回归（apollo）。
5. 锁定并校验 GitHub Actions 引用（tabi `actions.lock`＋`verify-actions-lock.yml`；我方 `pins.yml` 同构且更严）。
6. 发布说明自动生成（tabi `git-cliff`）；CHANGELOG 人工维护（linkita／我方）。
7. 定时依赖升级 PR（tabi `upgrade-deps.yml`；我方目前只有 actions 钉版周核验）。
8. 下载即校验（SHA-256）＋安全解包（abridge `build-zola.sh`）。
9. 文档化模板扩展契约：blocks（hook）或 inject 文件（kita／linkita）。
10. i18n 分层：站点 `i18n/` 覆盖主题词典（tabi／abridge／linkita／我方一致）。
11. 设置优先级链：页面＞分区＞全局（tabi `evaluate_setting_priority`；我方 `sep.setting` 同构）。
12. 可选 JS 与体积透明（tabi 文档逐项列 KB）。
13. `meta generator`／`rel=license`／`theme-color`／`webmanifest`／`rel=alternate` feed 等 head 细节（linkita／adidoks）。
14. 分页感知的 hreflang 与语言切换回退（abridge；我方语言菜单已有回退，hreflang 尚无分页场景）。
15. 严格 fail-fast：未知组件参数直接 `throw`（kita `admonition`）。

### 3.4 生态反模式清单（应避免）

1. 第三方 CDN 承载关键库（even 的旧 KaTeX／slideout）：可用性、版本与隐私三重风险；应自托管＋SRI。
2. `theme.toml` 的 `min_version` 过期（apollo 0.14 但用 Tera 2 语法；adidoks 0.15 且用已改名配置键）。
3. 手写 JSON-LD 字符串拼接（adidoks）：逗号／转义极易出错；应用 `json_encode`＋`<` 转义（我方预设已如此）。
4. 内联分析脚本（adidoks `gtag`）与严格 CSP 冲突；应外置脚本＋CSP 源表（我方 `analytics.js` 已如此）。
5. 硬编码默认日期、硬编码搜索索引语言文件名（book）、硬编码 404（zola.386）。
6. 用 `page.extra` 承载 Zola 已有原生语义（如 `extra.hidden` 对应原生 `hidden`）——本次我方也命中一条（见 R-06）。
7. 主题内写平台判断（`is_netlify`）——把部署平台差异渗进模板。
8. 无体积预算、无构建校验的「纯模板」主题（多数老主题）：升级 Zola 后无人发现失效。
9. 文档与代码脱节：把配置项写在 README 却不进 `theme.toml` 默认值（导致默认值与文档漂移）。

## 4 我方现状对照

### 4.1 已有优势（不建议重做）

| 领域 | 现状（证据） |
| ---- | ---- |
| 安全 | 本地 CSS/JS 全量 SRI（`templates/partials/head-assets.html`、`scripts.html`）；meta CSP 最前置（`partials/csp.html`）；GA 外置脚本＋源自动追加；外链 scheme 白名单；未知 preset 不注入 SEP 语义 |
| 元数据 | canonical、自引用 hreflang＋x-default、OG／Twitter、JSON-LD（`ScholarlyArticle`／`WebPage`，`json_encode`＋`\u003c` 转义）、Google Scholar `citation_*`（`templates/presets/sep-cn/page-meta.html`）；sitemap 覆盖模板排除 `stub`／`noindex` |
| 功能 | Pagefind 中文搜索＋键盘操作；MathJax 自托管按需；littlefoot 脚注；medium-zoom；代码复制；深浅主题首帧无闪烁；目录双套切换；prev／next；编辑链接；更新时间；面包屑；i18n 分层＋站点覆盖＋`[extra.sep.i18n]` |
| 无障碍 | skip link、焦点管理、`aria-*`、`role="dialog"` 导航屏、键盘可滚动宽表、`prefers-reduced-motion`／`forced-colors`（`static/css/a11y.css`）、axe 门禁（`sepctl browser`） |
| 工程化 | `sepctl` 工具链（build／linkcheck／smoke／a11y／i18n／theme-contract／vendor-pins／site-metrics）；`gates.yml` 多腿门禁；`pins.yml` 周核验 action 钉版；`compat.yml` 周巡检最新 Zola 并自动开 issue；`release.yml` 维护移动主版本标签 `v3`；`budgets.toml` 体积预算；`THIRD-PARTY.lock`；`REUSE.toml`；`CHANGELOG`（Keep a Changelog）；`MIGRATION-*.md`；`COMPATIBILITY.md` |
| 文档 | `content/docs/` 六篇（快速开始、配置参考、部署、GitBook、参考手册、标准基线）＋演示站；`docs/` 下有性能与审计记录 |
| 部署 | 壳仓 `deploy.yml`：定时窗口轮询子模块→质量前置→构建→体积预算→产物清洁断言→build-info.json→残留扫描→上传部署；`SOURCE_DATE_EPOCH`（`gates.yml` 注释） |

### 4.2 缺口清单（带证据）

| 编号 | 缺口 | 证据（现状） | 对应建议 |
| ---- | ---- | ---- | ---- |
| G-01 | 壳仓未开 `error_on_missing_language` | `taophilosophy.github.io/zola.toml` `[markdown.highlighting]` 无该键；主题演示站有 | R-01 |
| G-02 | 无 favicon／apple-touch-icon／manifest／`theme-color` | 主题 `templates/` 中 `rel="icon"`、`manifest`、`theme-color` 命中均为 0 | R-02 |
| G-03 | 无 `meta generator`／`meta author`／显式 `robots index,follow`／非预设页 `article:*` 时间 | 同上 grep 命中 0 | R-03 |
| G-04 | 无 `rel="license"`／`rel="search"` | 同上 | R-04 |
| G-05 | 无 feed（Atom）与 head 发现链接 | 壳仓 `generate_feeds = false`；模板无 `alternate` feed | R-09 |
| G-06 | 未用原生 `hidden`，自造 `extra.hidden` | `templates/section.html` 用 `p.extra?.hidden`；`sitemap.xml` 另判 `extra.stub/noindex` | R-06 |
| G-07 | 未用 `backlinks` | 模板无 `backlinks` | R-07 |
| G-08 | 未展示 `reading_time` | 模板无 `reading_time` | R-08 |
| G-09 | 未用 `throw()`，非法配置静默回退 | 模板 `throw(` 命中 0；`preset` 未匹配即不启用 | R-10 |
| G-10 | `copy-code.js` 不识别官方 `data-copy`，`data-name` 无样式 | `static/js/copy-code.js` 对所有 `pre` 追加按钮；CSS 无 `data-name` | R-05 |
| G-11 | `zola serve` 下 meta CSP 拦 live reload | 主题 `csp.html` 未判 `config.mode`；Zola 注入内联 `<script>`＋`/livereload.js`＋ws（`components/site/src/lib.rs` L646–654） | R-12 |
| G-12 | CSP `style-src 'unsafe-inline'` 恒开 | `partials/csp.html` 固定；来源：内联 `<style>`（`head.html` L48）与 MathJax | R-11 |
| G-13 | `zola check` 不在 PR 门禁 | 仅 `compat.yml` 周跑；`ci.yml`／`gates.yml` 无 | R-13 |
| G-14 | 链接忽略表双轨 | `tools/linkcheck-ignore.txt` 与 `[link_checker]` 各一份 | R-14 |
| G-15 | vendored 资产（MathJax／medium-zoom／Pagefind／字体）无版本巡检 | `pins.yml` 只查 `.github` 的 `uses` | R-15 |
| G-16 | 无 Lighthouse 预算断言与视觉回归 | `quality.yml` 只做 axe／browser 断言 | R-16 |
| G-17 | 模板扩展契约未机器校验（blocks／components 清单） | `sepctl theme-contract` 校验配置键；未见 blocks 清单校验 | R-17 |
| G-18 | `min_version` 与 CI 安装版本仅靠注释对齐 | `site-build/action.yml` L18–20 描述写「与 theme.toml min_version 对齐」，无断言 | R-18 |
| G-19 | 未用 `data_attr_position` 与 `linenos` 样式定制 | 配置未设；CSS 无行号样式 | R-19（可选） |
| G-20 | 404 页无搜索入口 | `templates/404.html` 仅文案＋回首页链接 | R-20（可选） |

## 5 改进建议

> 编号规则：R-nn；优先级 P0（低风险可立即做）／P1（需设计或回归）／P2（中期，需裁定）／「不建议」见 §7。
> 每条均给「兼容性」：**新增**＝只增不改；**行为**＝可能改变现有输出，需回归与迁移说明；**内部**＝不影响站点产物。

### 5.1 P0（低风险、可立即排期）

**R-01 壳仓启用 `error_on_missing_language`（P0）**

- 问题：生产站 `[markdown.highlighting]` 未设该键；未知语言代码会静默退化成无高亮灰块，在 4000+ 页文档站里极难发现。
- 依据：Zola `configuration.md`（`error_on_missing_language`）；Zola CHANGELOG 0.20；主题演示站 `zola-sep/zola.toml` 已启用。
- 方案：`taophilosophy.github.io/zola.toml` 的 `[markdown.highlighting]` 加 `error_on_missing_language = true`；先在内容仓跑一次 `zola build` 统计是否触发（若触发，按错误清单改语言标记或加 `extra_grammars`）。
- 兼容性：新增（可能暴露既有错误语言标记，属预期）。
- 风险：首跑失败；用「先试跑再提交」降风险。
- 验收：`sepctl site build` 绿；`sep check --all` 29/29。

**R-02 补齐站点图标与主题色（P0）**

- 问题：无 `rel="icon"`／apple-touch-icon／`webmanifest`／`theme-color`。
- 依据：adidoks `macros/head.html`（favicon 组＋manifest＋theme-color）；abridge `partials/head.html`；linkita `components/_head_style.html`（`theme-color` 带 `data-light/data-dark`）。
- 方案：`[extra.sep.site]` 新增可选键 `favicon`／`icon_svg`／`apple_touch_icon`／`manifest`／`theme_color`（单值或 `{light,dark}`）；`partials/head-assets.html` 仅在有值时输出；图标文件进站点 `static/`。缺省不输出任何标签（零配置站点不受影响）。
- 兼容性：新增。
- 风险：无；注意图标路径走 `get_url(path=...)` 避免子路径部署丢前缀。
- 验收：fixture 断言标签；linkcheck 无 404；`theme-contract` 键集闭合（`theme.toml` 声明新键）。

**R-03 补齐 head 基础元数据（P0）**

- 问题：无 `meta name="generator"`、无 `meta name="author"`、非 noindex 页未显式输出 `robots index, follow`。
- 依据：linkita `partial_head.html`（`generator`＋`zola_version`）；adidoks／abridge（`robots`、`googlebot`／`bingbot` 的 `max-snippet` 等）。
- 方案：`head.html` 增 `generator`（`Zola v{{ zola_version }}`）、`author`（`[extra.sep.site].author` 或 `config.author`）、非 noindex 时输出 `index, follow`；是否加 `googlebot/bingbot` 建议**不加**（Google 已弃用 googlebot meta，保留显式 `index, follow` 即可）。
- 兼容性：新增。
- 风险：无。
- 验收：head 快照断言（4 类页面：首页、词条页、stub 页、404）。

**R-04 输出 `rel="license"`（P0）**

- 问题：站点已配 `site.license`（如 `CC BY-NC-SA 4.0`），但 HTML 未机器可读地声明。
- 依据：linkita `partial_head.html`（`rel="license"`／`rel="privacy-policy"`／`rel="terms-of-service"`／`rel="search"`）。
- 方案：`[extra.sep.site]` 新增 `license_url`；有 `license` 且有 `license_url` 时输出 `<link rel="license" href="...">`。`rel="search"` 因搜索是弹窗无独立 URL，**暂不输出**（若未来加 `/search/` 页再补）。
- 兼容性：新增。
- 风险：无。
- 验收：fixture 断言；文档补 `license_url` 字段说明。

**R-05 代码块与官方属性对齐（P0）**

- 问题：`copy-code.js` 对所有 `<pre>` 加复制按钮，不认官方 `copy` 属性（`data-copy`）；`name=mod.rs` 产出的 `data-name` 无样式。
- 依据：Zola CHANGELOG 0.21（`copy` 属性）；0.20（`name` 注解）；`syntax-highlighting.md` L165–193 示例 `pre > code[data-name]::before { content: attr(data-name) }`。
- 方案：`copy-code.js` 遇到 `code[data-copy="false"]` 或 `pre[data-copy="false"]` 跳过；CSS 为 `code[data-name]` 增加文件名条（等宽小字，深浅色均适配）；文档「正文约定」补一节说明 `copy`／`name`／`linenos`／`hl_lines` 的写法。
- 兼容性：新增（`data-copy` 缺省行为不变）。
- 风险：需确认 Zola 0.23.6 的 `copy` 属性取值形态（布尔或字符串）——**需实测**。
- 验收：fixture 代码块三种写法（默认、`copy=false`、`name=mod.rs`）＋浏览器断言按钮数与文件名显示。

**R-06 用原生 `hidden` 取代 `extra.hidden`（P0，含一个主版本兼容读）**

- 问题：`section.html` 用 `p.extra?.hidden` 过滤列表；`sitemap.xml` 另行处理 `extra.stub/noindex`。自造字段不会自动把页面排除出 sitemap／search／feeds。
- 依据：Zola `content/page.md`（`hidden = false`，注释明示不进 section 列表／sitemap／search／feeds）；CHANGELOG 0.23（「Add `hidden` property to pages and section to avoid including them in sections/subsections」）。
- 方案：模板条件改为 `p.hidden or p.extra?.hidden`（兼容旧内容）；构建器新写 `hidden = true`；保留 `extra.hidden` 读取到下一个主版本，`MIGRATION-4.0`（或下个主版本）声明移除；`sitemap.xml` 保留对 `stub/noindex` 的处理（原生不覆盖这两个语义）。
- 兼容性：行为（新内容字段变化，旧内容仍生效）。
- 风险：`hidden` 的「不进 sitemap」与 `noindex` 的「可访问但告知不索引」语义不同——`stub` 页要保留可访问，**不要**改成 `hidden`；只有「不该出现在列表里」的页才用 `hidden`。需在迁移说明写清两者边界。
- 验收：fixture 三类页（普通／`hidden`／`noindex`）在 section 列表、sitemap、search 索引中的出现情况符合预期。

### 5.2 P1（需设计／回归）

**R-07 新增「被引用（backlinks）」区块（P1）**

- 问题：SEP 词条互引密集，但站内只能单向跳转；Zola 0.23 已为每页算好 `backlinks`，我们没用。
- 依据：`templates/pages-sections.md` L65、L113（`backlinks: Array<{permalink, title?}>`）；CHANGELOG 0.23（`backlinks` 字段）；`content/overview.md`（正文模板化期为空，模板渲染期可用）。
- 方案：主题配置 `[extra.sep].backlinks`（`false`／`true`／`"auto"`，默认 `false`；SEP 预设默认 `true`）；模板在文末 pager 之后渲染「被以下条目引用」列表；i18n 键 `backlinks`；空数组不输出；列表项带 `rel="nofollow"`？——不需要，站内链接；仅输出 `permalink` 与 `title`（无 title 时用 permalink 末段）。样式沿用 `sep-pager` 卡片风格。
- 兼容性：新增（默认关）。
- 风险：`backlinks` 在 `page.content` 模板化阶段为空——只要在 `page.html` 布局模板读，不在正文 Tera 里读即可（**需 fixture 实测**确认页面模板里非空）；大站链接多时列表可能长 → 限制最多 N 条（可配，默认 50）＋「其余略」。
- 验收：fixture 两页互链，A 页出现 B 的 backlink；a11y 无新增违例；体积预算不破。

**R-08 阅读时长（P1）**

- 问题：长词条缺少「读多久」的预期；Zola 已按语言给 `reading_time`（`zh`／`ja` 按字数）。
- 依据：`templates/pages-sections.md`（`reading_time` 按语言语速）；tabi `page.html` L161–167（`show_reading_time` 与 `$NUMBER min read` 文案）。
- 方案：`[extra.sep].reading_time`（默认 `false`，SEP 预设 `true`）；在 `presets/sep-cn/entry-meta.html` 加一项；i18n 新增 `reading_time` 模板串（如 `约 {n} 分钟`），用 `replace(from="{n}", to=...)` 实现占位（tabi 的 `$NUMBER` 同法）。
- 兼容性：新增。
- 风险：中文字数计法由 Zola 决定，与中文阅读习惯可能有偏差——文案用「约」；不参与任何门禁。
- 验收：fixture 断言；i18n 词典 `sepctl i18n` 校验通过。

**R-09 可选 Atom feed（按卷）与 head 发现链接（P1）**

- 问题：读者无法订阅某卷更新；壳仓 `generate_feeds = false`。
- 依据：Zola `configuration.md`（`generate_feeds`／`feed_filenames`／`feed_limit`）；内建 `atom.xml`（`components/templates/src/builtins/atom.xml`）；`include_in_feeds`（CHANGELOG 0.23）；linkita `partial_head.html` 的 feed `<link rel="alternate">`。
- 方案：模板在 `config.generate_feeds` 或 `section.generate_feeds` 时输出 `<link rel="alternate" type="application/atom+xml">`；SEP 站先只对「卷首页」开 `generate_feeds = true`（`_index.md` 的 front matter），目录／骨架页设 `include_in_feeds = false`；全站 feed 暂不开（4000+ 条体积大，且 `feed_limit` 语义是「最新 N 条」）。
- 兼容性：新增（新增 URL，不改现有）。
- 风险：feed 内 `content` 是整页 HTML（内建模板用 `page.content`）→ 体积；`feed_limit` 限条数；需确认 feed 中相对链接是否被 `get_url` 改写（**需实测**，必要时自定义 `atom.xml` 模板，参考 tabi 的 `templates/atom.xml`）。
- 验收：`/atom.xml` 或卷级 feed 可被校验器解析（XML 合法、条目数符合上限）；`zola check` 无新错。

**R-10 配置 fail-fast：`throw()` 替代静默回退（P1）**

- 问题：`preset` 写错（如 `sep_cn`）时静默不启用预设，产物缺 JSON-LD／citation，线上不可见；`outline` 非法值被忽略；`csp_extra` 含双引号会破坏 CSP 字符串。
- 依据：kita `templates/_components/admonition.html`（未知 `type` 直接 `throw(message=...)`）；Tera `throw`。
- 方案：`base.html` 顶层对三类非法值 `throw`：未知 `preset`（不在 `""` 与已注册预设集合内）、`outline` 既非 `false`／数字／数组／`"deep"`、`csp_extra` 含 `"` 或换行。预设集合目前只有 `""` 与 `"sep-cn"`。
- 兼容性：行为（旧站若写了错值会从「静默」变「构建失败」）。
- 风险：破坏性——需要评估历史站点；建议在 4.0 主版本引入，或提供 `[extra.sep].strict = false` 逃生阀（默认 `true`）。`MIGRATION` 写明。
- 验收：三个失败 fixture 断言构建非零退出且错误信息含键名。

**R-11 CSP 收紧（P1）**

- 问题：`style-src 'self' 'unsafe-inline'` 恒开，来源有两处：① `head.html` L48 内联 `<style>` 写提示块文案 CSS 变量；② MathJax 运行时会写内联样式。
- 依据：tabi CSP 文档（`style-src` 仅在需要时加 `'unsafe-inline'`，`content/blog/security/index.md`）；xuan `csp.html`；我方 `head.html`、`csp.html`。
- 方案（两步）：
  1. 提示块文案改为按语言的静态 CSS（`:lang(zh) .markdown-alert-note::before { content: "注意" }` 之类），或模板按当前语言 `link` 一份 `static/css/alerts.<lang>.css`（走 `get_hash` SRI），删除内联 `<style>`；
  2. `csp.html` 按 `math_on` 决定 `style-src`：无 MathJax 时 `'self'`，有 MathJax 时保留 `'unsafe-inline'`（MathJax 需写 style 属性；**需实测**确认 MathJax 4 最小需求）。
- 兼容性：新增／内部（CSP 指令收紧对合规页面无影响）。
- 风险：MathJax 之外是否有其他内联样式（如 `style=` 属性）需全站扫描（`sepctl browser` 的 CSP 测试可验）；提示块标题语言若新增语言未加 CSS 会显示英文回退——在 CSS 里以 `:lang(en)` 兜底。
- 验收：浏览器测试矩阵（math 开／关 × csp 开／关）全绿；`unsafe-inline` 仅在 math 开时出现。

**R-12 `zola serve` 与 meta CSP 冲突（P1）**

- 问题：`zola serve` 会向 HTML 注入内联 `<script>window.LiveReloadOptions=…</script>` 与 `/livereload.js`，并连 WebSocket（Zola 源码 `components/site/src/lib.rs` L646–654）。我们的 CSP 为 `script-src 'self'`、`connect-src 'self'`：内联脚本被拦、`ws:` 被拦 → 本地开 `csp = true` 时热重载失效。
- 依据：Zola 源码（上）；tabi `content_security_policy.html` L64–67 与 xuan `csp.html` 均在 `config.mode == "serve"` 时给 `connect-src` 加 `ws:`。
- 方案：`csp.html` 在 `config.mode == "serve"` 时**不输出 meta CSP**（最简，连内联脚本问题一并规避），并在文档注明「本地 serve 不启用 CSP，浏览器测试以构建产物为准」；若坚持 serve 也带 CSP，则需同时加 `ws:` 与内联脚本哈希（Zola 注入脚本内容随端口变化，哈希不可维护）——不建议。
- 兼容性：内部（只影响本地开发）。
- 风险：本地 CSP 调试需用 `zola build` 产物（`sepctl browser --build` 已是构建产物，不受影响）。
- 验收：本地 `zola serve` + `csp = true` 修改文件后热重载生效；构建产物 CSP 不变（快照断言）。

**R-13 `zola check` 进 PR 门禁（P1）**

- 问题：`zola check` 只在 `compat.yml` 周跑；PR 门禁走 `sepctl site build --check`（产物级 linkcheck）。
- 依据：Zola `cli-usage.md`（`zola check`）；我方 `compat.yml` 已跑 `zola build && zola check --skip-external-links`。
- 方案：`gates.yml` 增一条 `check` 门（`zola check --skip-external-links`，在构建前跑，校验 `@/` 内部链接与锚点）；外链检查仍留给 `sepctl linkcheck`（产物级）。
- 兼容性：内部（门禁 +1）。
- 风险：对 4000+ 页耗时；先用 `time` 实测再决定是否放 PR 门禁或仅 nightly。
- 验收：门禁清单更新且 `--list-gates` 为唯一事实源；CI 时间记录。

**R-14 链接检查忽略表单一事实源（P1）**

- 问题：`tools/linkcheck-ignore.txt`（sepctl）与 `zola.toml [link_checker] skip_prefixes/skip_anchor_prefixes` 各一份，必然漂移。
- 依据：Zola `configuration.md`（`skip_prefixes`／`skip_anchor_prefixes`）；我方两处配置。
- 方案：以 `zola.toml` 的 `[link_checker]` 为唯一事实源，`sepctl linkcheck` 读取同一配置生成跳过表（或由 `sepctl` 生成 `tools/linkcheck-ignore.txt` 并在 CI 断言二者一致）。
- 兼容性：内部。
- 风险：`link_checker` 只支持「前缀」匹配，若忽略表里有精确 URL 或正则，需保留补充字段并文档说明。
- 验收：同一 fixture 在 `zola check` 与 `sepctl linkcheck` 下忽略集合一致。

**R-15 第三方资产版本巡检（P1）**

- 问题：`pins.yml` 只核 `.github` 的 `uses`；MathJax／medium-zoom／Pagefind／字体 的版本与哈希靠手工 `THIRD-PARTY.lock`。
- 依据：tabi `upgrade-deps.yml`（定时检查 mermaid／katex 并开 PR）；renovate.json。
- 方案：新增 `assets-pins.yml`（定时＋手动）：读取 `THIRD-PARTY.lock` 中每个资产的「上游仓库／当前版本」；查询上游最新 release／tag；有新版则开 issue（**只通知，不自动改**，符合零信任与可追溯）。`THIRD-PARTY.lock` 增加「上游 URL＋检查方式」字段。
- 兼容性：内部（新增工作流）。
- 风险：上游 API 速率限制；失败只红该工作流，不影响部署。
- 验收：手工触发一次，输出「当前 vs 最新」表；issue 可创建。

**R-16 Lighthouse 预算与视觉回归（P1）**

- 问题：有 axe／browser 断言，但无「性能／最佳实践／SEO」量化预算，也无视觉回归。
- 依据：apollo `ci.yml`（`treosh/lighthouse-ci-action`）＋`lighthouserc.json`；`ui-tests.yml`（Playwright 快照＋PR 评论）。
- 方案：
  1. 新增 `lighthouserc.json`：对 3 个代表页（首页、典型词条、卷页）跑 `lighthouse`（`numberOfRuns: 3` 取中位），断言 `categories.performance/accessibility/best-practices/seo ≥ 0.95`（阈值先宽后紧）；
  2. 视觉回归先只做 3 页 × 2 主题（light／dark）截图，作为定时任务（不堵 PR），差异只报告；
  3. 结果写 `GITHUB_STEP_SUMMARY`（本仓不接 PR 评论流）。
- 兼容性：内部。
- 风险：GH runner 上 Lighthouse 抖动 → 取中位＋宽松阈值；截图差异受字体渲染影响（Linux 固定容器内跑）→ 先只报告。
- 验收：工作流跑通并产出报告；阈值失败可复现。

**R-17 模板扩展契约机器化（P1）**

- 问题：`base.html` 有 8 个 `block`（`head_start`／`head_extra`／`content_before`／`content`／`content_after`／`toc`／`body_end`／`scripts`）与若干组件，但清单散在模板里；`theme-contract` 只校验配置键。
- 依据：hook README 明确列 blocks；kita／linkita 的 inject 文件；我方 `tools/sepctl-core` 已有 `theme-contract`。
- 方案：`sepctl theme-contract` 增加「blocks 清单」与「components 清单」导出与比对（解析 `templates/**/*.html` 的 `{% block %}` 与 `{% component %}` 声明），生成到 `content/docs/reference.md` 的固定段落（或单独 `docs/extension-contract.md`），CI 断言文档与模板一致。
- 兼容性：内部（文档生成）。
- 风险：Tera 语法解析复杂度；可先用正则限定（`{% block name %}`／`{% component name(`）。
- 验收：`theme-contract` 报告新增两项；文档段落由工具生成，手改会红。

**R-18 `min_version` 与 CI 安装版本断言（P1）**

- 问题：`site-build/action.yml` 的 `zola-version` 默认 `0.23.6` 只在描述里写「与 theme.toml min_version 对齐」，无机器断言；`theme.toml`、`docs`、action 三处可能漂移。
- 依据：abridge `build-zola.sh`（从 `theme.toml` 读 `min_version` 决定版本）；我方 `vendor-pins --check` 已断言多处钉值一致。
- 方案：把 `theme.toml.min_version` 纳入 `vendor-pins --check`（与 action 默认值、`gates.yml`、`deploy-pages.yml`、文档中的版本号比对）；不一致即红。
- 兼容性：内部。
- 风险：无。
- 验收：故意改一处，`vendor-pins --check` 报红；恢复后绿。

**R-19 语法高亮细节（P1，可选）**

- 问题：`data_attr_position` 未设（默认 `code`）；行号样式未定制；`linenos` 场景未在文档说明。
- 依据：Zola `configuration.md`（`data_attr_position`）；`syntax-highlighting.md`（`linenos`／`linenostart`／`hl_lines`／`hide_lines`）。
- 方案：保持默认 `code`（`copy-code.js` 读 `code` 文本，正确）；若未来要按 `pre` 挂属性再改；CSS 增加 `linenos` 行号样式（深浅色）；文档补写法示例。
- 兼容性：新增。
- 风险：行号 `<td>` 布局在窄屏溢出——已有宽表键盘滚动兜底，但需实测。
- 验收：fixture `linenos` 代码块截图与滚动。
- **实施结果（2026-12-27，补登为 T-36）**：本条是 086 里唯一未映射成任务的建议（原先只在建议书有）。**实测推翻本条第三节的假设**：Zola 0.23.6 的 giallo **已原生输出行号**（`<span aria-hidden="true" class="giallo-ln"> 98</span>`），且**自带前导空格按位数补齐**（`linenostart=98` → `" 98"`／`" 99"`／`"100"`，右缘天然对齐），并非"CSS 要从零造行号"；`hl_lines` 的 `.z-l-hl` 背景也由 giallo 提供。因此主题侧只补三件（`static/css/components.css` 的 `.giallo-ln` 规则）：`user-select: none`（复制代码不带走行号）、右侧一道 hairline、颜色取 `--sep-text-muted`。**两处反向实测**：再做 `text-align: right` 会与空格补齐互相打架；`display: block` 会让 `<pre>` 里 `.giallo-l` 之间的换行符各多占一行空行。`data_attr_position` 一项早由 T-05 完成（演示站 `"pre"`）。验收落地：F28 夹具 6 断言；`docs/reference.md` 补写法与两条注意（行号随行横向滚动、`hl_lines` 按块内序号数）。主题 `1b60b2f`。

### 5.3 P2（中期，需用户裁定）

**R-20 404 页加搜索入口（P2）**

- 问题：404 只有文案＋回首页。
- 依据：tabi／linkita／kita 的 404 均带搜索或最近文章。
- 方案：404 页放一个打开搜索弹窗的按钮（复用现有 `data-search-open`）；Pagefind 索引在 404 页路径下是否可加载需实测（`base_url` 子路径下 pagefind 路径计算）。
- 兼容性：新增。
- 风险：404 页可能被托管平台以任意路径提供，相对路径解析需谨慎（用 `get_url` 绝对路径）。
- 验收：本地构造不存在路径，点击可搜索。

**R-21 构建期数据迁移到 `static/` ＋ `ignored_static`（P2，可选）**

- 问题：`toc.*.json`／`sidebar*.json` 放在 `content/` 并用 `ignored_content` 排除；`content/` 本应是内容。
- 依据：Zola `configuration.md`（`ignored_static`）；我方 `load_data(path="sep-i18n/...")` 已证明 `load_data` 能读 `static/`（文件搜索逻辑）；Zola `ignored_content` 的 glob 语义坑已写进壳仓注释。
- 方案：构建器把 TOC 数据写到站点 `static/`（或内容仓 `static/`），`zola.toml` 改用 `ignored_static = ["toc.*.json", "sidebar*.json"]`（同样要 `**/` 或精确名，需实测匹配语义）；`ignored_content` 保留一条 `**/toc.*.json` 作过渡；产物清洁断言保留。
- 兼容性：行为（构建器与模板同时改）。
- 风险：`ignored_static` 的 glob 匹配对象是文件路径还是相对 `static/` 的路径需实测；迁移期间双写。
- 价值：中（语义更干净、少一层 content 污染）。
- 验收：产物无 TOC JSON；`load_data` 命中；页面正常。

**R-22 作者／卷 taxonomies（P2，需裁定 URL 增量）**

- 问题：作者索引缺失（只能全文搜）；Zola 原生 taxonomies 未用。
- 依据：adidoks `content/authors/`＋`taxonomies = [{name = "authors"}]`；zola.386／after-dark 的 tags／categories；Zola `configuration.md`（`taxonomy_root`）。
- 方案：构建器为词条写 `[taxonomies] authors = [...]`（或保留 `extra.authors` 并由模板 `get_taxonomy` 聚合——但 taxonomy 页需要 Zola 生成，必须 front matter）；主题加 `templates/authors/{list,single}.html`（可选，缺省不启用）；`taxonomy_root = "authors"` 或独立路径；作者名 slug 用 `safe` 策略，非 ASCII 作者名会保留中文（需确认 URL 编码）。
- 兼容性：新增 URL；不删不改现有。
- 风险：新增页面数（作者数 × 语言）；作者名同名／异名归并需人工表（内容仓已有 `zh/ren-ming-biao.md` 人名表可作 slug 映射源）；sitemap 增长。
- 价值：高（可引用、可发现）；成本中。
- 验收：作者页 200、无 404；sitemap 包含；`zola check` 绿。

**R-23 响应式图片（srcset／AVIF／WebP）（P2，成本高）**

- 问题：`image` 组件输出单图（有 `width/height`，无 `srcset`）。
- 依据：kita `gallery` 用 `resize_image`；Zola `content/image-processing/index.md`（`resize_image` 支持 `format`／`filter`）；abridge `<picture>` 组件。
- 方案：`image` 组件新增可选 `widths=[480, 960, 1440]` 与 `format="webp"`；生成 `srcset`；默认关闭；SEP 预设仅对 `figure` 大图启用（或仅新图启用）。
- 兼容性：新增。
- 风险：构建时间与磁盘（数千图 × 多尺寸）；Zola 图片缓存可缓解；需先测预算（`budgets.toml` 有体积预算，构建时长无）。
- 价值：中高（移动端流量）；成本高。
- 验收：代表性词条 `srcset` 生效、Lighthouse 图片项改善、构建时间在可接受范围（实测后定阈值）。

**R-24 版本兼容矩阵文档（P2）**

- 问题：`COMPATIBILITY.md` 讲配置兼容，未给「Zola 版本 ↔ 主题版本」表。
- 依据：linkita 用 `main`／`tera1` 双分支；tabi `min_version = "0.23.6"`。
- 方案：`COMPATIBILITY.md` 增表：Zola 0.23.6+ → 主题 3.x；Zola 0.23.x 之前 → 2.x（若仍维护）；写明各版本支持窗口与安全修复策略。
- 兼容性：文档。
- 风险：无。
- 验收：表与 `min_version`、`MIGRATION-*.md` 一致（`vendor-pins` 可顺带校验）。

**R-25 可复现构建声明与验证（P2）**

- 问题：`SOURCE_DATE_EPOCH` 已在 `gates.yml` 出现，但「构建可复现」未写进用户文档，也无二次构建比对。
- 依据：Zola 不写构建时间戳到页面（除非模板用 `now()`）；我方 `build-info.json` 已记录三仓 SHA。
- 方案：文档写明可复现口径（固定 `SOURCE_DATE_EPOCH`、无 `now()` 参与产物）；CI 可选加「构建两次比对 `public/` 哈希」（成本高，可只对演示站做）。
- 兼容性：文档／CI。
- 风险：`now()` 若被模板使用（`abridge` 用 `now() | date(format="%Y")` 做版权年——我们未用，版权写在 `[extra.sep.site.tagline]`），需断言模板无 `now()`。
- 验收：`grep -R "now()" templates/` 为空；文档段落。

**R-26 sitemap 样式化（P2，可选）**

- 问题：sitemap.xml 人读体验差。
- 依据：tabi `templates/sitemap.xml` 挂 `xml-stylesheet`（`sitemap_style.xsl`）。
- 方案：主题 `sitemap.xml` 首行加 `<?xml-stylesheet?>` 指向 `static/sitemap.xsl`；不改变 XML 结构（搜索引擎忽略 PI）。
- 兼容性：新增。
- 风险：XSL 需自托管并过 CSP？XML 文件不受页面 CSP 约束；部分浏览器对跨域 XSL 有限制（同源即可）。
- 验收：浏览器打开 sitemap 显示表格；XML 校验通过。

### 5.4 P3／工程化补充（低优先）

**R-27 Release notes 自动提取（P3）**

- 现状：`release.yml` 创建 Release；CHANGELOG 手写（Keep a Changelog）。
- 借鉴：tabi `cd.yml` 用 `git-cliff`。
- 建议：不引入 git-cliff；改为在 `release.yml` 中从 `CHANGELOG.md` 抽取当前版本段落作为 release body（脚本已具备条件），保证 Release 与 CHANGELOG 同源。
- 兼容性：内部；风险：无。

**R-28 提交前检查（P3，可选）**

- 借鉴：tabi `.githooks/pre-commit`（更新 `updated`、压缩 PNG、字体子集化、拦截 draft／TODO）。
- 建议：不默认启用 git hook（避免绕过门禁与多机差异）；只把「静态产物与源同步」「i18n 词典键集」「theme.toml 键集」做成 `sepctl` 子命令，供开发者手动或 CI 调用（`theme-contract`／`i18n` 已有，可加 `assets-sync`）。
- 兼容性：内部；风险：无。

**R-29 文档里给「每开关体积」表（P3）**

- 借鉴：tabi `content/blog/javascript/index.md` 逐项列 JS 体积。
- 建议：用 `sepctl site-metrics` 的产物，为演示站生成一张「开关 → JS/CSS 增量」表，写进 `content/docs/reference.md`；数据由工具产出，避免手写漂移。
- 兼容性：文档；风险：无。

**R-30 `zola serve` 开发体验（P3）**

- 借鉴：linkita 按 `config.mode` 切未压缩脚本；Zola `zola serve --store-html`／`--watch`。
- 建议：主题不做打包，无「未压缩/压缩」切换需求；可在文档补 `zola serve --store-html` 与 `--watch` 用法（排查构建差异时有用）。
- 兼容性：文档；风险：无。

## 6 实施路线（建议波次）

| 波次 | 内容 | 依赖 | 门 |
| ---- | ---- | ---- | ---- |
| W1 | R-01、R-02、R-03、R-04、R-05（P0 五件） | 无 | 主题仓 gates 全绿；壳仓 `sep check --all` 29/29；新增 fixture 断言 |
| W2 | R-12、R-13、R-14、R-18（serve CSP、zola check、忽略表、min_version 断言） | W1 合并后 | 门禁清单更新；CI 时间记录；本地 serve 热重载实测 |
| W3 | R-06、R-07、R-08、R-09、R-10（原生 hidden、backlinks、阅读时长、feed、fail-fast） | 用户裁定 R-10 是否 4.0 引入 | 主版本迁移说明；fixture 覆盖三类页 |
| W4 | R-11、R-15、R-16、R-17（CSP 收紧、资产巡检、Lighthouse、契约机器化） | W3 | 浏览器矩阵全绿；新工作流跑通 |
| W5 | R-20 ～ R-26（需裁定的中期项） | 用户逐条裁定 | 每条单独验收 |

> 排期原则：先做「只增不改」的 P0；任何改变现有输出或可能让旧站构建失败的项（R-06、R-10、R-11）走主版本或提供逃生阀；所有新键先进 `theme.toml` 默认值、`docs/configuration.md`、`theme-contract` 三处，缺一即红。

## 7 不建议采纳（明确说 no）

| 项 | 来源 | 理由 |
| ---- | ---- | ---- |
| 第三方 CDN 加载 KaTeX／JS 库 | even（cdnjs／jsdelivr 旧版） | 可用性／版本／隐私风险；我方自托管＋SRI 已是优势，不倒退 |
| 评论系统（Disqus／giscus／utterances） | apollo／tabi／kita／linkita | 学术百科站不设评论区；引入第三方脚本与隐私负担 |
| webmention／indieweb／微格式全套 | tabi | 与学术阅读站定位不符；微格式可局部借鉴（如 `dt-updated`），不必全套 |
| PWA／Service Worker 离线 | abridge | 4000+ 页缓存策略复杂、失效难控；阅读站无离线刚需 |
| 内联分析脚本（`gtag` 内联） | adidoks | 与严格 CSP 冲突；我方外置 `analytics.js` 已解决 |
| Nix devshell／Node 打包／pnpm／just | apollo／abridge／linkita／kita | 与「零 Node、Rust 工具链、LLVM 原生」约束冲突；引入新工具链须过 rules/08 §10 试金石，收益不抵成本 |
| 自动 OG 图片生成服务 | 生态常见 | 需外部服务或构建期浏览器；`og_image` 静态图已够用 |
| `now()` 参与产物（如版权年） | abridge | 破坏可复现构建；我方版权写在配置里 |
| 主题内平台判断（`is_netlify`） | adidoks | 部署平台差异不应进模板 |
| 引入 git-cliff／git-sumi 等提交/发布工具 | tabi | 本仓直接推 main、单行中文提交，工具无落点；用 R-27 的 CHANGELOG 抽取替代 |
| 全站 Atom feed | — | 4000+ 条过大；按卷开（R-09）即可 |
| `render_emoji`／`definition_list` 等解析开关 | Zola | 学术文本不需要；保持最小解析面 |

## 8 证据附录

### 8.1 临时目录结构（`%TEMP%\zola-audit-20261226`）

```text
zola-audit-20261226/
  zola-src/                     # Zola 文档 60 篇 + 关键源码（config/templates/builtins）
  zola-tree.json                # Zola 全仓文件清单（GitHub Trees API）
  theme-index/                  # 官方主题目录 index.md 条目（含 repository 字段）
  tabi-files/                   # tabi 关键模板与 theme.toml（单文件补取）
  ex/<theme>/<repo-branch>/     # 解包后的主题源码（13 个，含部分截断的 tabi／after-dark）
  *.tar.gz                      # 原始 tarball（含截断件）
```

### 8.2 关键引用（可回源）

| 主题／来源 | 文件 | 要点 |
| ---- | ---- | ---- |
| Zola | `docs/content/documentation/getting-started/configuration.md` | 全部配置键与默认值 |
| Zola | `docs/content/documentation/templates/pages-sections.md` L65、L113 | `backlinks` 字段 |
| Zola | `docs/content/documentation/content/page.md` | `hidden`、`render`、`aliases`、`include_in_feeds` |
| Zola | `components/site/src/lib.rs` L646–654 | serve 注入内联 script＋livereload |
| Zola | `components/templates/src/builtins/{atom.xml,rss.xml,sitemap.xml,robots.txt}` | 内建模板 |
| Zola | `CHANGELOG.md` 0.19–0.23.6 | 特性与破坏性变更 |
| tabi | `templates/partials/content_security_policy.html` L15–93 | 配置驱动 CSP |
| tabi | `content/blog/security/index.md`、`content/blog/javascript/index.md` | CSP 与 JS 体积说明 |
| tabi | `.github/workflows/{actions.lock,verify-actions-lock.yml,cd.yml,upgrade-deps.yml}` | 工程化 |
| tabi | `templates/page.html` L161–167 | `reading_time` |
| abridge | `templates/components/seo.html`、`templates/base.html` L67–113 | 分页感知 hreflang、语言回退 |
| abridge | `build-zola.sh` | 校验下载、安全解包 |
| apollo | `.github/workflows/ci.yml`、`lighthouserc.json`、`tests/` | Lighthouse／视觉回归 |
| apollo | `theme.toml`、`templates/base.html` L22 | `min_version` 过期反例 |
| adidoks | `templates/macros/head.html` | favicon／manifest／JSON-LD |
| adidoks | `templates/macros/docs-sidebar.html`、`docs-edit-page.html` | 文档侧栏、编辑链接 |
| linkita | `templates/partial_head.html` | generator／hreflang 映射／feed／rel=license |
| linkita | `templates/components/_scripts.html`、`theme.just` | `config.mode`、提交前校验 |
| kita | `templates/injects/*.html`、`templates/_components/admonition.html` | 注入点、`throw` |
| xuan | `tests/smoke.py`、`templates/partials/csp.html` | fixture 冒烟、CSP |
| hook | `README.md` | 模板 blocks 契约 |
| 我方 | `zola-sep/templates/partials/{csp,head,head-assets}.html`、`templates/base.html`、`templates/section.html`、`templates/presets/sep-cn/page-meta.html`、`static/js/copy-code.js`、`.github/actions/site-build/action.yml`、`.github/workflows/*.yml` | 现状与缺口 |
| 我方 | `taophilosophy.github.io/zola.toml`、`.github/workflows/deploy.yml` | 生产站配置与部署链 |

### 8.3 未覆盖／需实测清单（第一轮记录，第二轮已补全，见 §10）

1. ~~tabi 模板未取全~~ → 第二轮已取全（templates 95 文件、static 150、sass 39、i18n、content 补齐）并构建通过（§10.1）。
2. ~~after-dark 完整模板未取到~~ → 第二轮已取全（29 文件），构建失败（`highlight_code` 旧键，§10.2）。
3. ~~duckquill 未取~~ → 第二轮已取（codeberg，158 文件），构建失败（`@/` 缺失译文链接，§10.2）。
4. 仍需实测项：R-05（`copy` 属性取值形态）、R-07（模板期 `backlinks` 非空；void／duckquill／xuan 已在模板里用 `page.backlinks`，可作先例参考）、R-09（feed 内相对链接与体积）、R-11（MathJax 4 对 `style-src` 的最小需求）、R-12（serve 热重载）、R-13（`zola check` 在 4000+ 页的耗时）、R-21（`ignored_static` glob 语义）、R-23（构建时间与磁盘）。

## 9 决策记录（2026-12-26 用户裁定）

| # | 决策 | 裁定 | 任务 |
| --- | ---- | ---- | ---- |
| 1 | R-10 fail-fast | **立即 throw**（未知 `preset`／非法 `outline`／`csp_extra` 含双引号即构建失败；不设逃生阀） | T-14 |
| 2 | R-06 原生 `hidden` | **立即双读**（模板 `p.hidden or p.extra?.hidden`；构建器新写 `hidden = true`；`extra.hidden` 保留到 4.0） | T-10 |
| 3 | R-09 Atom feed | **按卷＋全站限流**（卷首页 `generate_feeds = true`；目录／骨架页 `include_in_feeds = false`；全站 `atom.xml` 用 `feed_limit`） | T-13 |
| 4 | R-22 作者页 | **立项，最小闭环，单页 `/authors/`**。已核实 SEP 上游有 `https://plato.stanford.edu/authors.html`（List of Authors，557 KB，按姓氏字母 A–Z，每作者下列其词条链接，单页）；按上游对齐只做单页，**不启 taxonomy、不做 per-author 页** | T-15 |
| 5 | R-11 CSP 收紧 | **按建议分档**：提示块文案改 `:lang()` 静态 CSS 去内联 `<style>`；`math=false` 站点 `style-src` 只留 `'self'`，`math=true` 保留 `'unsafe-inline'` | T-16 |
| 6 | R-16 Lighthouse／视觉回归 | **定时只报告**（不进 PR 门禁、不阻断） | T-18 |
| 7 | R-23 响应式图片 | **直接全量做**（`image`／`figure` 上 `srcset`＋WebP，承担构建时长与磁盘） | T-22 |
| 8 | 承接方式 | **只出任务清单**（`tasks.md`；本轮不改代码，执行另排；不并入 073／085） | T-00 |

> 裁定落纸于 `tasks.md` §0；任务拆分见同文件 W1–W6。

### 9.1 第二轮裁定（2026-12-26，用户 4 项作答）

| # | 决策 | 裁定 |
| --- | ---- | ---- |
| 1 | 官方画廊提交 | **本地达标即可**（换 2000×1000 截图＋官方 `generate_docs.py` 本地跑通；不向 getzola/themes 提 PR） |
| 2 | 截图方式 | **Chrome headless 自动截取**；实际截演示站 `/manual/chapter-one/` 文档页（首页内容过少、不具代表性，且旧截图同为文档页三栏） |
| 3 | 样本规模 | **扩到约 30 款**：实取 32 款（原 14 ＋ 新 18） |
| 4 | 修订方式 | **就地修订 086**（本节与 §10） |

## 10 第二轮完整审计补遗（2026-12-26）

### 10.1 范围与手段

- 样本：32 款（§1.1），全部来自官方画廊 `getzola/themes` 的 163 条子模块清单（`themes.csv`）与 Zola 官方组织仓库；每款记录「分支@SHA」。
- Zola 本体：源码 188 文件补齐（`components/**`、`src/**`、`crates/**`，经 jsdelivr 单文件拉取，0 失败）；文档 60 篇、CHANGELOG、Trees 清单 771 条。
- 拉取：`git ls-remote --symref` 取默认分支与 SHA → `codeload`（GitHub）／`codeberg.org`／`gitlab.com` 归档 tarball（带停滞检测与重试）；大仓/缺件用 jsdelivr 按树补单文件（tabi 的 templates／i18n／static／sass／content 缺失件、after-dark、zola 源码）。
- 构建：32 款逐款 `zola build -o <tmp> --force`（zola 0.23.6，Windows 本机）。
- 残留局限见 §1.3 末尾。

### 10.2 构建普查（32 款，zola 0.23.6）

**结果：18 ok／14 fail（56% 可在最新 Zola 构建）**。失败原因归类：

| 失败类别 | 主题 | zola 报错（摘） |
| ---- | ---- | ---- |
| 旧配置键 `generate_feed`（0.19 改名 `generate_feeds`，0.23 移除） | adidoks、even、hyde | `unknown field generate_feed` |
| 旧配置键 `highlight_code`（0.22 移入 `[markdown.highlighting]`） | after-dark、docsascode、just-the-docs、papermod_2 | `unknown field highlight_code` |
| 旧配置键 `generate_rss` | zola.386 | `unknown field generate_rss` |
| 旧配置键 `extra_syntaxes`／`extra_syntaxes_and_themes`（0.22 改 `extra_grammars`／`extra_themes`） | hermit、jiaxiang | `unknown field extra_syntaxes` |
| Tera 2 移除 `filter` 过滤器 | book | `error: Unknown filter filter` |
| Tera 2 测试函数须命名参数 | suckless | `Found string but expected identifier`（`is starting_with("/")` 应写 `pat="/"`） |
| `@/` 内部链接严格校验（缺失译文文件即报错） | duckquill | `could not resolve URL for link @/blog/_index.ar.md`（demo 只有默认语言内容） |
| `load_data` 路径解析（组件内读同目录资产） | kita | `load_data: …Van_de_Graaf_canon_in_book_design.svg doesn't exist` |

**结论与启示**

1. **画廊收录 ≠ 可在最新 Zola 构建**：32 款中 14 款（44%）在 0.23.6 失败，主因是 0.22／0.23 的配置键改名与 Tera 2 迁移未跟进（不是主题坏，是未维护）。
2. **`min_version` 自述值不可信**：papermod_2／hermit 写 0.4.0、docsascode 0.10.0、just-the-docs 0.11.0、adidoks 0.15.0、zola.386 0.10.1 均与 0.23 语法脱节；MATbook 写 `v1.0`（非 semver）。
3. **我方相对优势**：`min_version = 0.23.6` 与实际一致；每次 PR 用钉版 Zola 构建（`gates.yml`）＋周巡检最新 Zola（`compat.yml`，失败自动开 issue）；T-09（R-18）再把 `min_version` 与安装版本做机器断言。
4. **新增建议 R-34**：把本节 8 类失败整理为「0.23 迁移常见错」对照表写入主题文档，帮助从旧主题/旧站点迁移的用户。

### 10.3 新增 18 款主题亮点（简表）

| 主题 | 构建 | 可借鉴点（证据） |
| ---- | ---- | ---- |
| serene | ok | Tera 2 组件化（`_components/{seo,prose,collection}.html`）；`collection` 组件从 TOML 读数据渲染卡片/画廊；**注释点明正文内组件输出须 markdown-safe（无空行、无 4 空格缩进）**；`zola.toml.example`、`USAGE.md`、`CHANGELOG.md` |
| still | ok | 极简 4 模板（base/index/page/section）；min 0.22；feed link 支持 |
| nivis | ok | `_search_assets.html` 按 `build_search_index` 条件加载搜索脚本；`atom.xml`＋`feed.json`；MathJax；`shortcodes/{collapse,image}.html`；置顶帖 |
| zolarwind | ok | **GDPR-clean by default**（零第三方请求、无 cookie）；Tailwind＋Node 构建；KaTeX／Mermaid；**MiniSearch 搜索页**（分页/窗口/无结果文案走 data-* 属性）；series 导航（`extra.series_order` 排序、缺失回退日期）；Artalk 自托管评论；JSON-LD `BlogPosting`；`sitemap.xml` 覆盖；`highlight-css.html` |
| archie-zola | ok | 博客主题；README 含迁移、故障排查章节 |
| void | ok | **「无脚本文件、无 web 字体」**；`see_also.html` 用 **`page.backlinks` ＋ 标签权重（1000/持有数）** 算「相关笔记」（显式 related 优先）；series；搜索页；JSON-LD；`sitemap.xml` 覆盖 |
| duckquill | fail | 组件丰富（alert／crt／image／mastodon／translate／video／youtube／vimeo）；CSP 承 tabi；`favicon.html`；comments；多语言 i18n；`typos.toml` 拼写检查配置；`.editorconfig` |
| docsascode | fail | docs-as-code 主题：`authors`／`tags` taxonomy、`search.html`、`macro.html`；min 0.10.0（旧） |
| just-the-docs | fail | Jekyll Just-the-Docs 移植：`macros/{nav,toc,head,anchor_headings}.html`；min 0.11.0（旧） |
| MATbook | ok | 数学教材主题；`min_version = "v1.0"`（非 semver） |
| wiki-like | ok | 维基风格；0.23.0 |
| academic-paper | ok | 学术论文版式；0.23.0 |
| papermod_2 | fail | PaperMod 移植（fork；`homepage` 指回原仓）；min 0.4.0（旧） |
| volks-typo | ok | 包豪斯／工业排版；`.gitlab-ci.yml`、`CHANGELOG.md`；0.23.0 |
| suckless | fail | 极简；Tera 2 位置参数报错（`is starting_with("/")`） |
| jiaxiang | fail | **AGPL 许可**（与 MIT 生态不同，复用需注意）；536 文件；min 0.19.2 |
| DeepThought | ok | 文档主题；SRI 14 处；`zola_version` 输出 |
| anemone | ok | **GPL-3.0**；0.23.5 |
| hermit | fail | min 0.4.0（旧）；`extra_syntaxes` 旧键 |

### 10.4 第二轮新增／强化建议

| 编号 | 建议 | 优先级 | 依据与方案 |
| ---- | ---- | ---- | ---- |
| R-31 | 内容组件「markdown-safe」约束写入文档＋fixture | P1 | serene `_components/collection.html` 注释：正文内 Tera 组件先求值再进 markdown，输出不得含空行与 4 空格缩进；我方 `templates/components/content.html` 的 badge/image/figure 需在 `docs/reference.md`「正文约定」写明，并加「多行/缩进调用」fixture |
| R-32 | R-07 增强：backlinks 加权「相关条目」 | P2 | void `partials/see_also.html`：显式 related ＞ `page.backlinks` ＞ 共享标签权重；SEP 可用「卷/分类」权重；R-07 先做纯 backlinks，再评估加权 |
| R-33 | 画廊合规自检纳入发布流程 | P1（本轮已部分完成） | 官方 `generate_docs.py` 四项硬检查（README、screenshot、theme.toml 必需字段、`{zola,config}.toml`＋最新 Zola 构建）；本轮已本地跑通并换 2000×1000 截图（§10.5），建议在 release 检查清单固化 |
| R-34 | 「Zola 0.23 迁移常见错」对照表 | P2 | §10.2 的 8 类失败：配置键改名 4 类、Tera 2 语法 2 类、`@/` 严格校验、`load_data` 路径；写进主题文档，帮助迁移者 |
| R-35 | `get_url(path="@/…")` 字面量检查 | P2 | duckquill 因 `@/blog/_index.ar.md` 缺失在 0.23.6 直接失败；建议 `sepctl theme-contract` 增「模板中 `@/` 字面量必须存在」检查（我方当前 0 处硬编码，作防回归） |
| R-36 | 演示站「配置语言必须有内容」断言 | P1 | duckquill 配置 7 种语言但 demo 只有默认语言内容导致构建失败；我方 zh/en 齐全，建议 `fixtures`/`install-check` 增「`config.languages` 每种语言至少 1 个页面」断言 |

> 第二轮未发现需要推翻第一轮结论的证据；第一轮 30 条建议与 8 项裁定全部维持。新增 6 条（R-31～R-36）已同步登记到 `tasks.md`（T-30～T-35）。

### 10.5 画廊合规（zola-sep 对 getzola/themes 全部要求）

要求来源：`getzola/themes` 的 `generate_docs.py`（机器检查）、`.github/workflows/{ci,generate}.yml`（CI 以最新 Zola 跑生成器）、Zola 文档 `themes/creating-a-theme.md`（文档要求）。

| 要求 | 来源 | 我方现状 | 状态 |
| ---- | ---- | ---- | ---- |
| `README.md`（不区分大小写） | generate_docs.py L179 | 有（10 KB，含安装／配置／特性／文档链接） | ✓ |
| `screenshot.png`（不区分大小写，约 2000×1000） | L184；creating-a-theme.md | 有；本轮由 1600×1000 改为 **2000×1000**（演示站 `/manual/chapter-one/` 文档页，Chrome headless 截取，80,948 字节） | ✓ |
| `theme.toml` 可解析且含 `name`／`description`／`min_version`／`license`／`author.name` | L67–73、L133–146、L195–200 | 全有（另有 `tags`／`homepage`／`demo`／`author.homepage`） | ✓ |
| 根目录有 `zola.toml` 或 `config.toml`，默认站点可构建 | L202–211 | `zola.toml` ＋ `content/`（41 个受控文件），`zola build` 通过（1.1 s） | ✓ |
| 用最新 Zola `zola build -o <tmp> --force` 成功 | L24–35、L207 | 本机 zola 0.23.6 通过 | ✓ |
| 文档要求：README 详尽、质量可靠 | creating-a-theme.md | README ＋ `content/docs` 六篇 ＋ 演示站 | ✓ |
| 作为子模块加入 `getzola/themes` 并发 PR | README；generate.yml | **按用户裁定：只做本地达标，不提 PR** | 未做（裁定） |

本地验证：在临时目录用官方 `generate_docs.py`（Python 3.15＋`toml==0.10.2`）跑我方主题，输出 `Themes successfully processed: 1 / Themes with errors: 0 / Themes excluded: 0`，生成的 `index.md` front matter 字段齐全（`title`／`description`／`date`／`taxonomies.theme-tags`／`extra.{created,updated,repository,homepage,minimum_version,license,demo,author}`）。

改动落点：`zola-sep` 提交 `0c60fac`（`screenshot.png` 换 2000×1000、`CHANGELOG.md` 记「画廊合规」）；主题仓 gates（windows 腿，除 browser）16／16 绿。

---

*本建议书为只读审计结论；任务清单见 [tasks.md](tasks.md)，执行须按 `rules/04`／`rules/06` 留痕。*
