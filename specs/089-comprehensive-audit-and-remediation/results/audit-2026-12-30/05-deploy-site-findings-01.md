#### SD-01（高）security.txt 的 Contact / Policy 指向无关仓库 `thorndike-history-of-magic`

> **处置状态**：已修复并线上验证。`525474d`（2026-12-30）：Contact/Policy 改指 `taophilosophy/taophilosophy.github.io` 自身；线上 200 实测内容正确。

- 严重度：高
- 位置：`0221f21b:.github/workflows/deploy.yml:219-238`（尤其 227-233 行 heredoc）
- 证据：CI 把安全报告入口写死为：
  - `Contact: https://github.com/taophilosophy/thorndike-history-of-magic/security/advisories/new`
  - `Policy: https://github.com/taophilosophy/thorndike-history-of-magic/blob/main/SECURITY.md`
  - 注释写“安全策略正文见书籍仓 SECURITY.md”。而本仓（部署壳）自己有 `SECURITY.md`（`SECURITY.md:1-17` 明确说明本仓安全策略和报告入口），内容仓是 `SEP-CN`。线上 `curl https://taophilosophy.github.io/security.txt` 返回 200，`text/plain`，正文 390 字节，与上述错误内容完全一致。
- 影响范围：所有通过 security.txt 报告本站或部署链漏洞的研究者都会被引导到无关的图书翻译仓 advisories；RFC 9116 安全联络失真，跨项目泄露/误报漏洞信息。
- 修复建议：立即改为本站或 SEP-CN 的真实安全入口（推荐 `Contact: https://github.com/taophilosophy/taophilosophy.github.io/security/advisories/new`、`Policy: https://github.com/taophilosophy/taophilosophy.github.io/blob/main/SECURITY.md`，与壳仓 `SECURITY.md` 对应；若内容问题归内容仓，应区分部署安全与内容勘误并在 SECURITY.md 写清）。同时不要把 Contact/Policy 字面量硬编码在 workflow bash 里，改由 workflow `env:` 或站点 `[extra.sep.site]` 的安全字段统一读取。
- 实测状态：已实测线上 200 复现，未修复（origin/main `0221f21b` 仍是错值）。

#### SD-02（高）`/.well-known/security.txt` 线上 404 的根因误诊：是上传动作排除了点文件，不是 Pages 不发布点目录

> **处置状态**：已修复并线上验证。`525474d`：`upload-pages-artifact` 加 `include-hidden-files: true` ＋点文件白名单断言；线上 `/.well-known/security.txt` 实测 HTTP 200 `text/plain`。

- 严重度：高
- 位置：`0221f21b:.github/workflows/deploy.yml:225-236, 260-263`；`themes/zola-sep@8161a484`（以及远端 `e65d68d`）提交说明与主题 `static/.well-known/security.txt`
- 证据：
  - CI 写了 `public/.well-known/security.txt` 和 `public/security.txt`，但 `upload-pages-artifact@v5`（SHA `184611a9...`）步骤没有设 `include-hidden-files: true`。
  - 读取该 action 的 `action.yml`：其默认 `include-hidden-files: "false"`，Linux 分支打包命令为 `tar --dereference --hard-dereference --directory "$INPUT_PATH" -cvf "$RUNNER_TEMP/artifact.tar" --exclude=.git --exclude=.github --exclude=.[^/]* .`。`--exclude=.[^/]*` 会把 `public/.well-known` 整个目录排除在产物 tar 之外。
  - 线上实测：`https://taophilosophy.github.io/.well-known/security.txt` 返回 **404**（Pages 404 HTML 页），`/security.txt` 返回 200。因此 12 月 30 日实测出的“点目录 404”只能证明产物里没有它，不能证明 Pages 服务器拒绝点目录。
  - `deploy.yml:231` 把 `Canonical` 写成 `https://taophilosophy.github.io/security.txt`。RFC 9116 §3.1 规定首选标准位置是 `/.well-known/security.txt`，根 `/security.txt` 只是兼容旧版的次要位置；本主题最新远端提交 `e65d68d` 还新增了“根路径 security.txt 存在”的 smoke 断言，把错误根因固化进测试。
- 影响范围：标准 RFC 9116 发现路径（安全扫描器、自动化漏洞报告工具默认请求 `/.well-known/security.txt`）持续 404。
- 修复建议：`upload-pages-artifact` 增加 `with: { path: public, include-hidden-files: true }`（实测当前 `public/` 除 `.well-known` 外没有任何点开头的文件/目录，开启不会误发隐藏垃圾，仍可保留断言防止意外点文件）；`Canonical` 改为 `https://taophilosophy.github.io/.well-known/security.txt`；同步修正壳仓与主题仓里“Pages 不发布点目录”的注释和 smoke 断言（断言应同时检查根文件和 `.well-known` 文件本地存在，并在线上 smoke 或定期探测验证 `/.well-known/security.txt` 200）。
- 实测状态：已实测线上 `/.well-known/security.txt` 404、根路径 200，并通过上游 action.yml 源码定位根因。

#### SD-03（中）主题 `static/` 携带演示站 `security.txt`，裸 `zola build` 会把演示仓安全入口泄漏进消费站点

> **处置状态**：已部分修复＋整改中。根域已由壳站 CI 覆盖（`525474d`）；主题侧 `static/` 两份 security.txt 已由 Z3 在分支删除（待合并发版）。

- 严重度：中
- 位置：`themes/zola-sep@8161a484:static/security.txt:1-6`、`themes/zola-sep@8161a484:static/.well-known/security.txt:1-6`
- 证据：这两个文件内容是 `Contact: https://github.com/taophilosophy/zola-sep/security/advisories/new`、`Canonical: https://taophilosophy.github.io/zola-sep/security.txt`。在壳仓执行裸 `zola build --output-dir <临时目录>`（不跑 CI 后写步骤）后，临时产物中 `security.txt` 和 `.well-known/security.txt` 都存在，内容全部是 `zola-sep` 演示仓的地址。说明 Zola 会把主题 `static/` 合并复制到站点输出根目录，消费站无法靠 theme.toml 关掉。
- 影响范围：任何使用 zola-sep 主题、未在 CI 里手工覆盖 security.txt 的下游站点（包括 SEP-CN 在 Vercel 或本地直接 `zola build`），都会发布一个把漏洞报告指向主题演示仓的安全文件；演示站自己的部署也依赖这套文件与 CI 覆盖叠加，职责混乱。
- 修复建议：把 `security.txt`（两个位置）从主题 `static/` 中移走；主题演示站的安全文件放到主题仓自己的演示部署流程生成，或通过单独的 demo 静态目录（非主题 `static/`）提供。主题本身不应替下游站点声明漏洞接收地址；如需要主题提供便利，可由 `sepctl` 提供显式生成命令并读取站点配置。
- 实测状态：已在临时目录裸 `zola build` 实测复现（产物两个 security.txt 均为 zola-sep 演示仓内容）。

#### SD-04（中）壳仓缺 `ignored_static`，裸 `zola build` 泄漏 115 个 TOC JSON（13.72 MiB）；主题词典 TOML 也被发布

> **处置状态**：已修复并验证＋整改中。`zola.toml` 补 `ignored_static`（壳仓 `525474d`）拦截站点 static 的 115 个 TOC JSON；主题词典移出 `static/` 由 Z3 实施中。

- 严重度：中
- 位置：`0221f21b:zola.toml:20-44`（只有 `ignored_content`）、`deploy.yml:162-191`；`themes/zola-sep@8161a484:zola.toml:20-21`（演示站设了 `ignored_static`）、`tools/sepctl-core/src/sitecheck.rs:114-121,130`、主题 `static/sep-i18n/`
- 证据：
  - 壳仓 `zola.toml` 只设 `ignored_content = ["**/toc.*.json", "**/toc.json", "**/sidebar*.json", "**/authors.json"]`，没有 `ignored_static`。但构建器把 TOC 数据主写到站点根 `static/`（`toc_build.rs:264`），Zola 的 `ignored_content` 管不到 `static/` 资产。主题自己的 `zola.toml:21` 有 `ignored_static`，可 Zola **不会**把主题根目录的 `zola.toml` 合并进站点配置（只合并 `theme.toml` 的 `[extra]`）。
  - 实测裸 `zola build --output-dir <临时>`：输出根目录出现 **115 个 `toc.catalog.*.json` / `toc.doc.*.json` 等文件，合计 13.72 MiB**。CI 日志（run `52637389912`）每次构建都打印 `purge: 删除 115 个构建期数据文件`，证明每次 `zola build` 都先复制一遍再靠 `sepctl` 事后删除。
  - 线上实测 `/toc.zh.json` 和 `/toc.catalog.a.zh.json` 返回 404（CI 管线清理有效），但任何不走 `sepctl site build` 的路径（本地 `zola build`、Vercel 直接构建、别人 fork 后按普通 Zola 流程部署）都会把这 115 个文件公开。
  - `deploy.yml:183-184` 的清洁断言只匹配 `toc.*.json`、`toc.json`、`sidebar*.json`，**漏掉 `authors.json`**（虽然当前 `purge_build_only_assets` 和线上 `/authors.json` 404 正常）。
  - 主题把仅供模板 `load_data` 的界面词典放在 `static/sep-i18n/` 下，导致 4 个 TOML 被原样复制发布：`/sep-i18n/en.toml`、`/sep-i18n/zh.toml`、`/sep-i18n/presets/sep-cn/en.toml`、`/sep-i18n/presets/sep-cn/zh.toml`。线上实测 `/sep-i18n/en.toml` 返回 **200**，`Content-Type: application/toml`，1645 字节。
- 影响范围：本地直接预览/构建、非 `sepctl` 部署路径的数据泄漏与产物膨胀；全站每次 CI 构建多复制并删除 13.7 MB 数据；主题构建期词典不必要公开。
- 修复建议：壳仓 `zola.toml` 增加 `ignored_static = ["**/toc.*.json", "**/toc.json", "**/sidebar*.json"]`（并在 `sepctl check-site` 中把它列为 `sep` 预设必检契约）；`deploy.yml` 清洁断言补上 `authors.json`；主题将 `sep-i18n` 词典迁出 `static/`（例如放到主题 `data/` 或非静态模板目录，由 `load_data` 显式带 `format="toml"` 读取），或从打包发布路径排除。
- 实测状态：裸构建本地实测 115 个泄漏文件；线上抽查 toc JSON 404（sepctl 管线正常）、`sep-i18n/en.toml` 200 泄漏确认。

#### SD-05（中）壳仓 `zola.toml` 漏配 `data_attr_position = "pre"`，主题代码块语言标签失效

> **处置状态**：已修复并部署。`525474d` 在壳仓 `zola.toml` 补 `data_attr_position = "pre"`。

- 严重度：中
- 位置：`0221f21b:zola.toml:58-64`；对照 `themes/zola-sep@8161a484:zola.toml:44-46` 与 `static/css/components.css:1114,1146-1172`
- 证据：主题 `zola.toml:46` 明确注释“把 `data-lang` / `data-name` 挂在 `<pre>` 上（默认在 `<code>`）：主题的代码块语言标签与文件名条读 pre 的这两个属性”，并设置 `data_attr_position = "pre"`。壳仓 `zola.toml` 的 `[markdown.highlighting]` 只有 `style/light_theme/dark_theme/error_on_missing_language`，漏掉了 `data_attr_position = "pre"`（该选项写在主题演示站 `zola.toml` 里，不会传给消费站点）。实测临时裸构建产物中含 `data-lang` 的标签：**`<pre>` 上 0 个，`<code>` 上 7 个**（例如 `<code data-lang="plain">`）。而主题 CSS 规则全部是 `.sep-entry-body pre[data-lang]::before`。
- 影响范围：生产站代码块不显示语言标签和文件名条；站点配置与主题演示配置静默漂移。
- 修复建议：壳仓 `zola.toml` 的 `[markdown.highlighting]` 补上 `data_attr_position = "pre"`；根本解法是由主题提供配置契约检查（`sepctl check-site` 对照一组 `required_zola_config` 规则检查站点配置），或主题 CSS 同时兼容 `pre:has(code[data-lang])` / `code[data-lang]`（优先修配置契约检查，避免长期双套 DOM 分支）。
- 实测状态：本地临时构建已实测 `<code>` 带 7 个 `data-lang`、`<pre>` 为 0。

#### SD-06（中）`/en/atom.xml` 的 `rel="alternate"` 指向中文根首页（Zola 上游根因 + 主题模板回退）

> **处置状态**：整改中（主题）。根因 Zola 内建模板非 section alternate 用全局 base_url＋主题 `atom.xml:16` 照抄；Z3 修 `templates/atom.xml` 按语言生成 alternate。

- 严重度：中
- 位置：`themes/zola-sep@8161a484:templates/atom.xml:7-16`；Zola 0.23.6 `components/site/src/queue.rs:401-420`（`Feed::Site`）、`components/render/src/renderer.rs:206-215`（`build_feed_context`）、`components/config/src/config/mod.rs:396-404`（`serialize`）、内置模板 `components/templates/src/builtins/atom.xml:12-18`
- 证据：
  - 实测线上 `https://taophilosophy.github.io/en/atom.xml` 200，`<link rel="self" ... href="https://taophilosophy.github.io/en/atom.xml"/>` 正确，但 `<link rel="alternate" type="text/html" href="https://taophilosophy.github.io/"/>` 指向中文根。
  - 临时全量生产 `base_url` 构建中 59 个 feed 逐一解析核对：
    - 根 `/atom.xml`：alternate 为 `/`（正确）；
    - 57 个分区 feed（含全部 `/en/<分区>/atom.xml`）：alternate 全部是各自分区 `section.permalink`（正确）；
    - 唯一错误的是 `/en/atom.xml`：alternate 是 `/`（应为 `/en/`）。
  - 源码级根因：Zola 渲染站点级 feed 走 `Feed::Site`，调用 `renderer.render_feed(&input)`（`queue.rs:416`），不往上下文放 `section`；`build_feed_context`（`renderer.rs:209`）放的 `config` 是 `self.cache.configs.get(input.lang)`，即 `config.serialize(lang)`，而 `config/mod.rs:400` 写死 `base_url: &self.base_url`——对英文语言也只是全局根 `https://taophilosophy.github.io/`，不会自动加 `/en/`。主题 `templates/atom.xml:16` 在 `section` 不存在时直接输出 `config.base_url`，照搬了 Zola 内置模板的回退。
  - 对照 Zola master（`upstream/zola-main`）：`components/config/src/config/mod.rs` 的 `base_url: &self.base_url`（行 400）与 `builtins/atom.xml` 的 alternate 分支与 0.23.6 完全相同，上游 master 尚未修。同模板在 `term`（taxonomy）存在时虽然标题会拼 `term.name`，但 alternate 同样落入 `config.base_url` 分支——若未来开启 taxonomy feed，分类 feed 也会指错到根。
  - `<title>` 与 `<subtitle>` 没有串语言：因为 `serialize(lang)` 的 `title`/`description` 取的是 `options.title`/`options.description`（各语言自己的配置），实测 `/en/atom.xml` 标题和摘要都是英文。
- 影响范围：订阅器从英文 feed 跳转“网站首页”时跳到中文首页；feed 阅读器的站点关联与 HTML 回链错误。
- 修复建议：在主题 `templates/atom.xml` 中完善 alternate 分支（不依赖壳仓 hack）：
  1. `section` 存在 -> `section.permalink`；
  2. 否则 `term` 存在 -> `term.permalink`（若 `term.permalink` 字段名按 Zola 序列化实际字段核对为 `permalink`）；
  3. 否则若 `lang != config.default_language` -> 拼接语言根 URL（如 `{{ config.base_url | trim_end(pat="/") }}/{{ lang }}/`，已核对 `base_url` 尾斜杠），或在 Zola 上游提案为 `FeedInput`/`build_feed_context` 增加 `feed_base_url`（`make_feed_url(base_path, ...)` 去掉文件名后的目录 URL 即天然正确）并在合并前于主题内先用上述模板分支兜底。同时给主题补一条针对多语言站点 `/en/atom.xml` alternate 的断言（放主题 `tests/deploy-smoke.toml`，而不是只测壳仓）。
- 实测状态：线上 curl + 本地 59 个 feed XML 解析均已确认。

#### SD-07（中）21 个空分区 Atom feed 缺少强制 `<updated>` 元素，且页面优先自动发现这些空 feed

> **处置状态**：整改中（主题与 builder）。builder 少给空分区开 feed（Z1）；主题 `atom.xml` 补合法 `<updated>` 与 `base.html` 自动发现跳过空 feed（Z3）。

- 严重度：中
- 位置：`themes/zola-sep@8161a484:tools/sepctl-site/src/main.rs:1387-1393`（所有 README 分区无条件写 `generate_feeds = true`）、`templates/atom.xml:7-10,18`；Zola 0.23.6 `components/site/src/feeds.rs:50-55`；主题 `templates/base.html:66-85`
- 证据：
  - 59 个 feed 中 **21 个条目数为 0**（全部是中文分区）：`1, b, c, f, fang-fa-lun, g, guan-yu, m, o, p, q, qian-yan, r, s, t, u, v, w, x, y, z` 对应的 `/<key>/atom.xml`（英文 27 个分区全部非空，0 个空 feed）。
  - 这 21 个 feed 的 XML 里**全部没有 `<updated>`**。根因：`feeds.rs:50-55` 在没有条目时 `last_updated` 为 `None`，`build_feed_context`（`renderer.rs:212-214`）不插入 `last_updated`，主题 `atom.xml:18` 用 `{% if last_updated is defined %}` 跳过输出。Zola 内置模板第 20 行及 Zola master 也是同样写法，但 RFC 4287 §4.2.5 明确规定 `atom:feed` 元素 **MUST** 包含恰好一个 `atom:updated` 子元素，因此这些空 feed 严格来说是不合法的 Atom 文档。
  - 构建器 `main.rs:1392` 只要页面是 `is_readme`（目录 README）就写 `generate_feeds = true`，不检查该目录有没有任何符合 feed 条件的词条。于是 `fang-fa-lun`（标题为 `fang-fa-lun/（已退役目录，2026-11-15）`，已退役目录）、`guan-yu`、`qian-yan` 以及尚未译出正文的 18 个字母卷都生成了公开 feed，`<title>` 直接暴露 `fang-fa-lun/（已退役目录，2026-11-15）` 这类内部目录备注。
  - 主题 `base.html:72-84` 的 feed 自动发现逻辑优先取最近的分区 `generate_feeds`，所以这些分区页面上 `<link rel="alternate" type="application/atom+xml">` 指向的是空 feed 而非非空的站点 feed。线上实测 `/1/atom.xml` 与 `/fang-fa-lun/atom.xml` 均 200、`entries=0`、无 `<updated>`。
- 影响范围：订阅器/校验器读到不合法 Atom（严格校验器报错，部分阅读器拒绝更新）；用户订阅空分区收不到全站新内容；退役目录内部标题外显。
- 修复建议：分两层修：
  1. 生成侧：构建器只在分区至少包含 1 个满足 `feed_limit` 候选条件（有 `date`、非 stub、非 hidden、`include_in_feeds != false`）的页面时才写 `generate_feeds = true`（`is_readme` 不再无条件开启）；非卷工具页和退役目录默认不写 `generate_feeds`。
  2. 模板兜底：主题 `atom.xml` 保证 `<updated>` 始终输出（`last_updated` 未定义时回退一个合法值，如 `pages` 为空则用构建时间不可得——Zola 未注入 build time，因此首选**不生成空 feed**；兜底可回退 `now()` 或让 Zola 上游修复空 feed `<updated>` 语义，避免每次构建假刷新时间戳，更稳妥的是抑制空 feed）。
- 实测状态：本地 59 个 feed 全量 XML 解析 + 线上 2 个空 feed curl 实测确认。

#### SD-08（低）Feed 配置注释互相矛盾与规则表述偏差（附数量、self、limit、RSS 结论）

> **处置状态**：已修复（注释）＋整改中。壳仓 feed 注释已由 `525474d` 订正；21 个空分区 feed 与自动发现逻辑随 Z1/Z3 收口。

- 严重度：低
- 位置：`0221f21b:zola.toml:10-14, 77-85`；`themes/zola-sep@8161a484:zola.toml:10-11`
- 证据：
  - 主题 `zola.toml:10` 注释写“阅读站不提供 feed；如需启用，顶层与每个 `[languages.*]` 都要 `generate_feeds = true`”。这只是在描述主题演示站自身配置，措辞却泛化为“阅读站不提供 feed”，与 SEP-CN 这个阅读站明确开启 feed 冲突。
  - 壳仓 `zola.toml:12` 写“顶层与每个 `[languages.*]` 都要 `generate_feeds = true`（0.23.6 实测）”。核对 Zola 0.23.6 `components/config/src/config/mod.rs:284-305` 与 `languages.rs:76`：顶层 `generate_feeds` 在 `add_default_language` 中构造 `base_language_options` 并与 `[languages.zh]` 合并，合并规则是 `self.generate_feeds = self.generate_feeds || other.generate_feeds`（逻辑或）。`queue.rs:226-230` 只为 `languages` 表里 `generate_feeds=true` 的语言生成 `Feed::Site` 任务。因此：
    - 真正决定各语言全站 feed 的是 `languages.<lang>.generate_feeds`（默认语言也会合并顶层开关）；
    - 壳仓 `languages.zh` 和 `languages.en` 已经显式写了 `generate_feeds = true`，顶层的 `generate_feeds = true` 是冗余的（保留无害）；反过来，只写顶层 `generate_feeds = true` 而 `[languages.en]` 不写，`en` 不会产出 `/en/atom.xml`。注释把因果关系说反了。
  - 壳仓 `zola.toml:11` “`feed_limit` 对站点与分区 feed 同时生效”是**正确的**：Zola `queue.rs:404,434` 对 `Feed::Site` 和 `Feed::Section` 都传 `self.site.config.feed_limit`，实测 16 个英文分区恰好 50 条、没有任何 feed 超过 50 条。
  - RSS 情况：只生成 Atom，未生成 RSS（`rss.xml` 数量为 0）。因为 Zola 各语言 `feed_filenames` 默认是 `["atom.xml"]`，配置中只开了 `generate_feeds` 没有改 `feed_filenames`。这本身符合“启用 Atom feed”的设计目标，但 README/配置注释中未写明“只有 Atom 没有 RSS”。
  - `<id>` 唯一性：59 个 feed 的顶层 `<id>` 等于各自 `feed_url`（59 个全不相同），`<link rel="self">` 59/59 与文件实际 URL 完全一致。条目 `<id>` 使用 `page.permalink`（`atom.xml:33`），同一词条在根 feed 和分区 feed 中 `<id>` 相同（例如 `/atom.xml` 的 11 条里有 2 条也出现在 `/a/atom.xml`），这是 Atom 跨 feed 标识同一篇目条目的**正确做法**（方便阅读器合并去重），不是 bug；但若读者同时订阅根 feed 和多个分区 feed，会看到重叠条目。单个 feed 内部无重复条目 `<id>`。
- 影响范围：后续维护者按错误注释改配置（如删掉语言层 `generate_feeds` 以为顶层已够）会静默丢掉 `/en/atom.xml`。
- 修复建议：改写两处注释为准确规则（按语言开 `languages.<lang>.generate_feeds`；默认语言会合并顶层开关；分区 feed 由分区 front matter `generate_feeds` 控制）；主题 `zola.toml:10` 改为“本主题演示站默认不开启 feed”，不要写成“阅读站不提供 feed”；在注释中注明只产出 Atom（如需 RSS 可在 `[languages.*]` 设 `feed_filenames = ["atom.xml", "rss.xml"]`，但内置 `rss.xml` 模板不含主题对 `extra.authors` 与摘要的定制，需一并覆盖）。
- 实测状态：59 个 feed XML 全量解析 + Zola 源码核对完成（59 行完整清单见附录 A）。

#### SD-09（高）`poll-upstream.sh` 首次发现变更即退出，“320 分钟轮询窗口”提前关闭，留下最长近 6 小时监控空窗

> **处置状态**：核实非缺陷（已纠错）。“有变即退出窗口”为文档化设计（run 52637389912 48s 轮询发现变更后 20m45s 内完成质量门＋部署），并非 6 小时空窗故障。

- 严重度：高
- 位置：`0221f21b:tools/poll-upstream.sh:105-143`（尤其 127-130 行）；`0221f21b:.github/workflows/deploy.yml:5, 15, 47`；`README.md:56`
- 证据：`poll-upstream.sh` 主循环在 `git diff --quiet` 判定指针有变后执行 `echo "changed=true"; exit 0`（128-129 行）。因此 `WINDOW=320` 并不是“持续观察 320 分钟、期间多次同步”，而是“最多等 320 分钟等第一次变化，等到了就收工”。workflow 紧接着提交指针并跑 quality + build + deploy（实测合计约 20 分钟），完成后**直到下一个 6 小时 cron 醒来之前没有任何进程在看上游**。例如 00:20 检测到变更并部署完（00:40），00:41 上游再推一个提交，要等到 06:17 才会被发现，延迟可达约 5 小时 36 分钟（还没算 GitHub schedule 本身的延迟）。
- 同时，cron `17 0,6,12,18` 的实际触发并不可靠：run `52637389912` 的 `event` 为 `schedule`，但 `created_at = 2026-12-29T23:31:23Z`（分钟是 `:31` 而非 `:17`），推迟了数小时才启动；`poll-upstream.sh:4-5` 头注释也记录了过去 30 分钟 cron 被 GitHub 降频到中位 8.37 小时的实测。
- 影响范围：高频内容更新时段的上线延迟从分钟级退化到最长约 6 小时以上；文档“每 6 小时开 320 分钟窗口轮询上游子模块，有变则构建并部署”让读者误以为整个窗口都在持续轮询。
- 修复建议：首选**事件驱动取代长驻 sleep 轮询**：在内容仓 `SEP-CN` 和主题仓 `zola-sep` 的 `main` push 工作流末尾，通过 `peter-evans/repository-dispatch`（钉版 SHA）或直接 `gh api repos/taophilosophy/taophilosophy.github.io/dispatches -f event_type=upstream-updated` 触发壳仓 `deploy.yml` 的 `repository_dispatch`（授予目标仓一个仅限触发 dispatch 的 fine-grained PAT / GitHub App token）。这样上游提交后 1–2 分钟即可触发部署，彻底去掉 320 分钟 sleep 窗口和 cron 延迟不确定性。若短期保留轮询脚本，要么明确文档写“低频 cron 触发的一次性上游同步检查”，要么去掉首次变更即退出的行为并循环调用子工作流（不要在一个 bash 脚本里无限构建）。
- 实测状态：代码走读确认 + 最近一次 schedule run 时间戳核对。

#### SD-10（高）`pin_to_main` 遇到远端非快进（force-push）会切回旧本地 `main` 覆盖新指针，导致上游变更被漏判/卡死；CI 新克隆子模块也从未留在 main 分支

> **处置状态**：已修复并沙盒验证。`525474d` 将 `pin_to_main` 改为 `pin_to_upstream`：无本地 main 建跟踪分支；force-push 分叉保持工作树在新 origin/main 并告警不切回旧 main。本地三场景沙盒通过。

- 严重度：高
- 位置：`0221f21b:tools/poll-upstream.sh:67-103`（尤其 71、81-88 行）与 `119-130` 行
- 证据：
  1. 非快进/强推卡死路径：子模块 `submodule update --remote`（121 行）已经把工作树检出到新的 `origin/main` 提交；随后 `pin_to_main` 先 `fetch origin main`，再执行 `git merge-base --is-ancestor main origin/main`（81 行）。如果上游刚做了 **force-push（历史重写，非快进）**，旧的本地 `main` 分支**不是**新 `origin/main` 的祖先，返回码为 1（或者本地 `main` 因其他原因含未推送提交）。脚本进入 82-88 行分支：打印“本地 main 有未推送提交，保持现状不快进”，然后执行 **`git checkout --quiet main`（84 行）**！这一 checkout 把刚由 `--remote` 放到新提交的子模块工作树**切回了旧的本地 `main`**。回到主循环 127 行 `git diff --quiet` 发现 gitlink 相对壳仓 HEAD 没变 -> 认为没变化，继续 sleep 直到窗口结束输出 `changed=false`。之后每次轮询都重复这个过程，远端 force-push 的提交永远不会进入壳仓指针，直到有人在 CI 之外手工清理本地分支（CI 每次新克隆缓存不存在时症状不同，但本地或带持久缓存的自托管 runner 会稳定复现）。
  2. 新克隆 CI 下根本不切 `main`：fresh checkout 时 `git submodule update` 产生的子模块处于 detached HEAD 且本地通常没有 `refs/heads/main` 分支。`pin_to_main` 第 71 行 `git -C "$path" show-ref --verify --quiet refs/heads/main || return 0` 直接返回 0——既不 `fetch` 也不 `checkout main`。于是脚本注释“子模块一律留在 `main` 分支（避免游离 HEAD）”在标准 CI 环境下从未生效，子模块始终是游离 HEAD（shell `ls` / `git submodule status` 在本地显示 `(heads/main-17-g...)` 也印证分支与游离 HEAD 混杂）。
- 影响范围：上游历史重写或子模块本地状态稍偏离时自动同步静默失效（假绿、`changed=false`）；脚本承诺的分支状态与实际不符。
- 修复建议：在自动同步 CI 信任模型下（SECURITY.md 已明确“上游 main 即构建信任根”），**不要在同步脚本里试图保护子模块本地未推送分支**——CI 是一次性 runner，保护本地分支没有意义。最简正确做法：直接让子模块处于 `origin/main` 对应提交的 detached HEAD（`git submodule update --init --remote` 的结果本来就是目标提交），删除 `pin_to_main` 或改为只做 `git -C "$path" fetch origin main && git -C "$path" checkout --detach origin/main`；不要用 `main` 本地分支与 `origin/main` 的祖先关系去否决 `--remote` 拉到的远端头。若确需非 detached，应先记录拉取前 `old_remote=$(git -C "$path" rev-parse origin/main)`，`submodule update --remote` 后直接 `git checkout -B main origin/main`（强制把本地 `main` 对齐到远端 `origin/main`，用 `reset --hard` 仅限子模块内部或 `checkout -B` 分支重置，不做 `--ff-only` 卡死）。
- 实测状态：代码逻辑推演 + CI 运行行为核对（静态实证，未执行任何会改子模块指针的命令）。

#### SD-11（中）320 分钟 sleep 轮询占用并发槽位、并发组互相取消；URL/分支硬编码未读 `.gitmodules`

> **处置状态**：部分缓解/后续建议。`quality.yml` push 去重已落地（`525474d`）；URL/分支读 `.gitmodules` 列为后续建议（固定单上游为本项目明确契约）。

- 严重度：中
- 位置：`0221f21b:.github/workflows/deploy.yml:14-15, 31-36, 47`；`0221f21b:tools/poll-upstream.sh:25-26, 40-41, 50, 105, 134-143`；`0221f21b:.gitmodules:1-8`
- 证据：
  - 成本细算（更正一个常见误解）：GitHub API 实测本仓 `visibility=public`，**公开仓库使用标准 GitHub-hosted runner 是免费的**，所以目前这 320 分钟 sleep 不直接产生 Actions 账单（`SECURITY.md` 也未提付费，这里给出准确口径）。真实代价是：每个无变更窗口让 `ubuntu-latest` 任务空挂 320 分钟，4 个窗口/天最多占用 **约 21.3 runner·小时/天** 的并发执行名额（个人免费账户私有仓限额 20 并发、公共仓限额更高，但仍占用同一账户下跨仓共享的并发 job 池和队列调度资源；若仓库将来转私有，这部分立刻变成约 640 runner·小时/月的计费时长）。`timeout-minutes: 350` 配 `WINDOW: 320`、`sleep 300`（秒）最多在 deadline 后再多睡 5 分钟（约 325 分钟），在 350 分钟内安全。
  - 并发组：`sync` 的 `concurrency` 为 `group: poll-upstream, cancel-in-progress: true`。手动触发 `workflow_dispatch`（`sync_docs=true`）也会进入 `sync` 并加入同一个 `poll-upstream` 组，从而**取消正在运行的定时轮询窗口**（反之定时档启动也会取消正在 sleep 的手动同步窗口）。`build` 和 `deploy` 的并发组都是 `pages-2` 且 `cancel-in-progress: false`（`deploy.yml:134-136, 275-277`），串行部署本身是对的。
  - 硬编码：脚本 40-41 行写死 `https://github.com/taophilosophy/SEP-CN.git` 和 `https://github.com/taophilosophy/zola-sep`，50 行和 72 行写死 `refs/heads/main` / `origin main`，没有读取 `.gitmodules` 的 `url` 和 `branch` 字段（虽然 `.gitmodules` 当前恰好也是这两个 URL 和 `main`）。
- 影响范围：并发槽位浪费、手动与自动同步互相取消、远端地址或分支改名时需同时改多处。
- 修复建议：采用 SD-09 的上游 `repository_dispatch` 事件驱动后删除长 sleep 窗口；若保留手动/低频检查，脚本从 `git config -f .gitmodules submodule.docs.url`（及对应 `branch`）读取上游地址和分支；手动 `sync_docs=true` 与定时档使用不同 concurrency group 或改 `cancel-in-progress: false` 排队。
- 实测状态：仓库公开属性、workflow 与脚本静态核对完成。

#### SD-12（中）push 一次触发多套全量构建与 Pagefind 索引，且浏览器 QA 测的是“未压缩、未清理、未做首图优化”的另一份产物

> **处置状态**：已缓解＋后续建议。`525474d` 使 `quality.yml` push 忽略 main（消除 push 重复 quality_gate），缓存限受信 main push；浏览器多次 `--build` 合并为后续优化。

- 严重度：中
- 位置：`0221f21b:.github/workflows/quality.yml:16-19, 99-138`；`0221f21b:.github/workflows/deploy.yml:96-114, 151-160`；`themes/zola-sep@8161a484:.github/actions/site-build/action.yml:9-12, 72-86`、`tools/sepctl/src/cmd/sitecmd.rs:217-268`、`tools/sepctl/src/cmd/browser.rs:483-516, 526-562`、`tools/sepctl-browser/src/matrix.rs:318-332`
- 证据：
  - `quality.yml` 的 `on:` 同时有 `push:`（不限分支）、`pull_request:`、`workflow_call:`。推 `main` 时，仓库同时启动独立的 `quality` 工作流和 `deploy.yml`；`deploy.yml` 内部又调用一次 `quality.yml`（`quality_gate`），通过后才跑 `build`。
  - 每个 `quality` job 内部的全量处理远不止 1 次构建：
    1. `site build --minify --check`：完整内容暂存（清空并重建 `content/`、`static/`）+ `zola build --minify` + 清理 + 完整 Pagefind 索引 + 链接检查 + smoke；
    2. `zola check --skip-external-links`：重新加载并渲染校验全站（CI 日志 9 秒）；
    3. 两次 `sepctl browser ... --build`：浏览器 `--build` 调用 `build_for_local`（`browser.rs:483-516`），每次新建一个临时目录执行 `zola build --base-url http://127.0.0.1:<port>/ --output-dir <临时目录>`（**不带 `--minify`**，也不经过 `sepctl site build` 的 `purge_build_only_assets`、`eager_first_image` 和 smoke/linkcheck），然后 `index_search` 对临时目录跑一次完整 Pagefind（超时上限 600 秒，`browser.rs:539-543` 注释写明未压缩站点实测索引可超 300 秒）。
    - 因此一次 `quality` = **4 次全站渲染（3 次 `zola build` + 1 次 `zola check`）+ 3 次完整 Pagefind 索引**。而这两次 browser 调用分别只测 `--only /`（精确首页，12 个视口×主题组合）和 `--only /a/abduction/`（前缀匹配，无子页面，也是 12 个组合）共 24 次页面加载，却为此各自重建整站并重建全站索引。`--only` 过滤器支持精确路由或前缀（`matrix.rs:320-331`），本可以一次构建测两个路由。
  - 推一次 `main` 的总重复量 = 独立 `quality`（4 渲染 + 3 Pagefind）+ `deploy.quality_gate`（4 渲染 + 3 Pagefind）+ `deploy.build`（1 次完整 `site build` + Pagefind）= **9 次全站构建/加载 + 7 次完整 Pagefind 索引**。
  - 实测 CI 耗时：
    - 提交 `5a93c8c0` 的独立 `quality`（run `52634731258`）：`23:14:05`–`23:25:37`，耗时 **11 分 32 秒**；
    - 同一提交的 `deploy`（run `52634731486`）：总耗时 **19 分 23 秒**，其中 `quality_gate` `23:14:14`–`23:26:40`（12 分 26 秒），`build` `23:26:46`–`23:32:49`（6 分 03 秒）；
    - 最近一次 schedule 部署 run `52637389912`：`quality_gate` 中“构建站点”3m37s、“浏览器质量测试”5m17s；`build` job 中“构建站点”4m01s，重复做了链接检查（`linkcheck: pages=7396 links=1229317 broken=0` 两次）和 smoke（`smoke: 通过 7 条用例` 两次）。
  - 质量与部署产物不一致：浏览器 QA 测的是临时目录里的未压缩 HTML（属性保留引号、未删 toc JSON、未做 `eager_first_image`），而线上发布的是压缩后、清理过并做了首图处理的产物。
- 影响范围：每次 push 浪费约 2.5–3 倍以上的 runner 时长和 5–7 分钟的排队延迟；浏览器 QA 与线上产物形态不同步，可能漏掉只在 `--minify` 后或后处理后出现的渲染/脚本问题。
- 修复建议（按收益排序）：
  1. 在 `deploy.yml` 中把 `quality_gate` 与 `build` 合并为**同一个 job 共用一次 `site build` 产物**：构建一次到 `public/` -> 跑 `site-metrics`、清洁断言、zh 渲染扫描 -> 上传 `github-pages` artifact；浏览器 QA 若需本地 `base_url`，只对一份预构建的临时目录用 `sepctl browser`（不带 `--build`，直接指向已建好的目录，配合一次性的本地 base_url 构建或主题支持在静态服务器注入 `<base>`/重写 host），两次浏览器运行共用这一个临时目录，不要跑两次 `--build`。
  2. 去掉 push 时的双份 quality：让 `quality.yml` 独立触发只跑 `pull_request` 和非 main 分支 push（或 main 的 push 只由 `deploy.yml` 的 `quality_gate` 承担，`quality.yml` 的 `push` 加 `branches-ignore: [main]`）。若担心 main 上缺名为 `quality` 的 branch protection 检查，可把 deploy 内 job 名对齐或保留单一检查名。
  3. 若要跨 job 复用 Pages artifact：只允许在**同一可信 ref、同一 `deploy.yml` run 内**由受信任的 build job 直接上传 Pages artifact，不要从 `pull_request` 触发的未受信 workflow 下载产物到 `pages: write` job 部署。当前 `deploy.yml` 用 `environment: github-pages`（`deploy.yml:272-274`）是好做法，保持它。
- 实测状态：通过 `gh api` jobs 时间戳与 `gh run view --log` 实测确认。

#### SD-13（中）`cache-enabled` 判断只查事件名不查分支，非 main 分支 push 也能写共享 Rust 缓存

> **处置状态**：已修复。`525474d`：`quality.yml` 的 `cache-enabled` 限定 `event_name == 'push' && ref == 'refs/heads/main'`。

- 严重度：中
- 位置：`0221f21b:.github/workflows/quality.yml:16-17, 106-110`；`themes/zola-sep@8161a484:.github/actions/site-build/action.yml:25-28, 47-56`
- 证据：`quality.yml:110` 写 `cache-enabled: ${{ github.event_name == 'push' }}`，紧邻注释（106-109 行）声称“故缓存只在受信的 main push 上启用，其余路径整步跳过”。但表达式只判断 `event_name == 'push'`，而 `quality.yml` 的 `on.push`（16-17 行）没有任何分支过滤。因此任何协作者向仓库推送任意分支都会触发 `quality.yml` 并启用缓存；`site-build` action 里 `Swatinem/rust-cache` 使用固定 `shared-key: site-build`（action.yml:56），没有按 ref 隔离 key，非 main 分支代码编译出的 `target/` 产物可被写入共享缓存供后续 main 部署恢复。此外在 `workflow_call` 被 `deploy.yml` 的 push 调用时，`github.event_name` 在 reusable workflow 中仍为调用方的 `push`（注释自己也承认 `github` 上下文指向调用方），所以 deploy 的 `quality_gate` 也会写这份共享缓存。目前开放 PR 来自 fork 时 event 是 `pull_request`（缓存关闭，安全），风险主要来自有推送权限账号的非 main 分支 push。
- 影响范围：构建缓存信任边界比文档声称的更宽（分支 push 可污染 main 共享编译缓存键）；同时 PR 完全禁用缓存（连恢复只读缓存都不做）导致 PR Rust 编译全冷启动。
- 修复建议：把表达式改为 `github.event_name == 'push' && github.ref == 'refs/heads/main'`；更进一步在 `site-build` action 内部把缓存 key 与分支/工作流隔离（或仅 main 分支写缓存，其他分支只读恢复 base commit 的缓存，例如用 `actions/cache/restore` 只读恢复配合 `save` 条件，而不是把恢复也一刀切关掉）。
- 实测状态：workflow 与 composite action 源码核对确认。

#### SD-14（低）S-02 `head_sha` 整改与 `build-info.json` 已验证一致；残留注释漂移与 `[skip ci]` 细节说明

> **处置状态**：设计裁定/记录。`head_sha` 主修复已验证；Deployment.sha 记录触发 SHA 属 `deploy-pages` 平台固有语义，`build-info.json` 已核验实际部署提交。

- 严重度：低（整改本身验证通过，记录残留小问题）
- 位置：`0221f21b:.github/workflows/deploy.yml:38-40, 53-64, 99-114, 121-146, 199-217`；`0221f21b:.github/workflows/quality.yml:22-30`
- 证据（正向验证 + 细节）：
  - Run `52637389912`（schedule）：GitHub API 顶层 `head_sha` = `5a93c8c02287197caed43317c74d348e70bd6cbc`（触发时 main 的旧提交）。`sync` job 推送新提交 `0221f21b`，`outputs.head_sha` 输出新提交；`quality_gate` 的 `with.ref`（deploy.yml:113）和 `build` 的 `checkout ref`（:146）都解析为 `needs.sync.outputs.head_sha || github.sha` = `0221f21b`。线上 `https://taophilosophy.github.io/build-info.json` 实测返回 200（`application/json`），内容为 `{"sha":"0221f21ba94496ef11300a31ba861a9687a16f60","docs":"7572be0a7e3472b7e6615755faaa6bf07475aaa4","theme":"8161a484715a23354b4a40059f83164cdecceb05"}`。这证明部署的壳仓提交与线上内容一致，`head_sha` 修复真实生效。GitHub API run 的 `head_sha` 字段仍是触发提交 `5a93c8c0` 是 GitHub Actions 平台固有语义（`head_sha` 记录事件触发 SHA，不随 job 内新 push 改变），排障时不能只看 run 列表的 `headSha`。
  - 手动 `sync_docs=false` 或 `push` 时 `sync` 为 skipped，`needs.sync.outputs.head_sha` 为空，回退到 `github.sha`；quality_gate 与 build 同样一致。`deploy.yml` 不存在 `inputs.ref`（dispatch 输入只有 `sync_docs`）；`inputs.ref` 只存在于 `quality.yml` 的 `workflow_call` 输入中，并有 `^[0-9a-f]{40}$` 白名单校验（`quality.yml:64-77`），`head_sha` 和 `github.sha` 都是 40 位小写 hex，能通过校验。
  - 残留 1：`quality.yml:25-26` 和 `deploy.yml:74-75` 的注释仍写着 `随后 build 用 ref: main 构建`，这是 S-02 修改前的事实，现已改为固定 `head_sha`，注释未同步。
  - 残留 2：`sync` 提交信息带 `[skip ci]`（deploy.yml:61）。实测 `0221f21b` 上**没有**触发独立的 `quality` push 运行（`gh run list` 无对应记录），因为 `[skip ci]` 抑制了 `on: push`；但 `deploy.yml` 本次运行内部的 `quality_gate` 照常运行并校验了 `0221f21b`，所以没有被跳过质量检查上线。CodeQL default setup 的 dynamic 分析不受 `[skip ci]` 影响，仍在 `0221f21b` 上运行成功（run `52637550311`）。
  - 残留 3：`build` 的 `actions/checkout`（`deploy.yml:144-149`）在 `sync` push 刚完成时检出精确 `head_sha` 是好设计；但 `sync` 的 `actions/checkout`（`deploy.yml:42`）未设 `submodules: true`，靠 `poll-upstream.sh` 里的 `git submodule update --init --remote` 现场克隆两个大型仓库，日志实测这一步花了 48 秒（23:31:32–23:32:20），可以接受。
- 影响范围：排障时看注释或 run `head_sha` 容易误判实际部署提交。
- 修复建议：更新 `quality.yml` 与 `deploy.yml` 里残留的 `ref: main` 注释；在 `build-info.json` 中可额外加入 `"run_id": ${{ github.run_id }}` 与构建 UTC 时间（或 `source_event_sha`），让 `/build-info.json` 能直接关联回具体的 Actions run（不必改 `sha` 字段语义）。
- 实测状态：线上 `build-info.json`、GitHub API run/jobs 与提交时间链交叉核对通过。

#### SD-15（低）`upload-pages-artifact` 体积、产物清洁断言与英文残留扫描门禁偏弱

> **处置状态**：已部分加固。`525474d` 增加点文件白名单断言与部署后线上探针；英文残留扫描细则列入后续建议。

- 严重度：低
- 位置：`0221f21b:.github/workflows/deploy.yml:162-191, 248-263`；`0221f21b:tests/site-budgets.toml:5-6`
- 证据：
  - 上传步骤 `path: public`，由主题 action 构建的产物经过 purge（115 个 toc JSON 已删）、smoke 和清洁断言。线上 `/metrics.json` 实测 404（`site-metrics` 写到 `reports/` 且 CI 兜底删 `public/metrics.json`），线上 `/authors.json` 实测 404。但清洁断言漏查 `authors.json`（见 SD-04）。
  - CI 构建（含 Pagefind）`site-metrics` 报告 `public_mb=738.0`、`html_mb=460.0`（MB 十进制口径，run `52546587741` 日志）；上传 artifact tar（未 gzip 压缩 tar，内含文件）日志实测最终大小为 **371,412,838 字节（约 354.2 MiB）**，上传步骤本身约 20 秒。GitHub Pages 对已发布站点有 **1 GB** 规模限制/建议上限，当前 738 MB 占用约 73%，`public_mb` 预算设为 900 MB 已非常接近 1 GB 红线，需留意 Pagefind 索引随词条正文增长而膨胀（当前英文 2425 个索引页、中文 37 个索引页，若中文后续译出上千词条，Pagefind 索引还会明显增大）。
  - 渲染残留扫描 zh 是硬门（`deploy.yml:248-252`），英文扫描 `continue-on-error: true`（:255）且只在日志输出、不上传报告文件，失败后也不会阻断上线。当前英文镜像占全站约 2425/2462 个可索引正文页，英文渲染残留无人拦截。如果这是有意容忍英文上游脏 HTML 残留，建议在 `SECURITY.md` 或 workflow 注释里写明豁免原因；否则把英文扫描也纳入硬门或至少把命中的文件清单写入 `GITHUB_STEP_SUMMARY`。
- 影响范围：Pages 站点接近 1 GB 上限；英文产物渲染残留无强制门禁。
- 修复建议：清洁断言补 `authors.json`；`public_mb` 预算结合 Pages 1 GB 上限收紧并监控 Pagefind 增量（Pagefind 中文词条增加后提前评估 `--split` 索引或裁剪 SRE/mathmaps 大 JSON，mathmaps 单个语言 JSON 未压缩达 267–394 KB，实测 `public/mathjax/sre/mathmaps/` 下 15 个 JSON 合计约 4.5 MB）；英文残留扫描至少汇总到 Step Summary。
- 实测状态：CI 日志与线上 404 探测、artifact 元数据均已核对。

#### SD-16（中）浏览器 QA 与 smoke 选错词条样本：`/a/abduction/` 本身是骨架 stub 页，且 smoke 文件对它的定性自相矛盾

> **处置状态**：已修复并线上核对。`525474d`：浏览器 QA 与 smoke 词条样本改为真实可索引页 `/a/action/`（5 条断言线上逐字命中）。

- 严重度：中
- 位置：`0221f21b:.github/workflows/quality.yml:127-135`；`0221f21b:tests/deploy-smoke.toml:7-18, 37-40, 52-65`
- 证据：
  - 实测临时全量构建的 `/a/abduction/index.html`：front matter 里带 `stub = true`，HTML `<meta name="robots" content="noindex, follow">`，不在 sitemap 中（sitemap 里 `/a/abduction/` 为 0 条）。项目进度页 `content/progress.md` 也说明全库 1876 个正式词条里 1865 个是“仅标题骨架（H1 之外无正文）”，只有 11 个已译正文词条（例如 `/a/action/` 是 `index, follow` 且在 sitemap 中）。
  - 但 `quality.yml:134` 的浏览器质量测试偏偏选 `--only /a/abduction/`——测试的是一个没有正文段落、没有词条代码块/脚注/图片的 H1 骨架页，页内大纲、脚注回跳、代码复制、正文搜索等真实词条能力根本没被覆盖。
  - `tests/deploy-smoke.toml` 内部自相矛盾：
    - 第 7 行注释称 `/a/abduction/` 为“词条页”，第 11-18 行断言它包含 `"@type":"ScholarlyArticle"`、`"datePublished":"2011-03-09"`、`citation_publication_date`；
    - 第 52 行注释写“stub 词条（noindex, follow）……不得出现在 sitemap”，第 62 行 `absent` 明确列出 `<loc>https://taophilosophy.github.io/a/abduction/</loc>`；
    - 第 37-40 行又用 `/a/abelard/` 作为“未译骨架词条（仅一行 H1）”代表测 `noindex, follow`。
    实测 `abduction` 之所以两条都过，是因为它确实同时满足“带 stub/noindex 因而不进 sitemap”和“JSON-LD 里输出了 ScholarlyArticle 与出版日期”。CI 日志 `smoke: 通过 7 条用例` 只是说明字符串匹配都命中了，不代表语义设计合理。
  - 交叉发现（主题 preset 问题）：一个对读者只有一行 H1 的骨架词条仍然输出完整的 `ScholarlyArticle` JSON-LD 和 Google Scholar `citation_publication_date` 标签（43 KB HTML 里带着完整作者与版本元数据）。虽然有 `noindex` 抑制搜索引擎收录，但学术元数据与页面实际内容严重不符。
- 影响范围：核心词条页面的浏览器质量门禁形同只测导航外壳；外部工具若忽略 noindex 解析 citation meta 会抓到空正文的“学术文章”。
- 修复建议：`quality.yml` 浏览器测试的词条样本换成已译有正文的页面（如 `/a/action/` 或 `/en/a/action/` 及中文正文页，具体 slug 由站点测试配置声明），stub 页面单独用 `abelard` 或 `abduction` 检查 noindex 即可；`tests/deploy-smoke.toml` 第 62 行 `absent` 中的 `/a/abduction/` 与第 11 行的正例混用应厘清（可把正例改为真正有正文的词条或明确注释“该 stub 页仍带出版元数据”，但推荐按上面主题修复处理）；反馈给主题维护者（对应主题 preset）：`stub = true` 或 `noindex` 时不输出 `ScholarlyArticle` 与 `citation_publication_date`（只保留普通 `WebPage` 或不输出学术 JSON-LD），并同步调整 smoke 断言。
- 实测状态：本地 XML/HTML/front matter 实测与线上 `/a/abduction/`（200、压缩后 HTML 41 KB 级）确认。

#### SD-17（低）smoke 断言写法与 `--minify` 强耦合：不带 `--minify` 调用就会假红

> **处置状态**：后续建议。smoke 断言兼容 `--minify` 与非压缩模式属增强项，不阻断本次部署（主部署链固定 `--minify`）。

- 严重度：低
- 位置：`0221f21b:tests/deploy-smoke.toml:5, 13, 34, 47-49`；`themes/zola-sep@8161a484:.github/actions/site-build/action.yml:9-12`；`themes/zola-sep@8161a484:tools/sepctl/src/cmd/sitecmd.rs:36-38, 217-221`
- 证据：smoke 文件第 5 行注释自己说明“部署构建带 `--minify`，HTML 属性会去掉引号（如 `hreflang=en`）”。断言里因此写了 `data-catalog-panel=catalog`、`rel=canonical`、`hreflang=en` 这些**只在压缩模式下成立的字面子串**。主题复合 action `site-build` 的 `args` 默认值却是 `--check`（不带 `--minify`，`action.yml:12`）。只要有人按 action 默认参数或按本地习惯跑 `sepctl site build --check`（不带 `--minify`），HTML 里实际是 `rel="canonical"`、`hreflang="en"`、`data-catalog-panel="catalog"`，这些 `contains` 断言就会全部失败——这就是历史上非压缩构建 smoke 假红的直接原因。当前 `deploy.yml:154` 和 `quality.yml:105` 都显式传了 `--minify --check`，参数一致，CI 因此没触发该问题；另外 `quality.yml:125` 的 `zola check` 是 check 模式（Zola `src/cmd/check.rs` 只做 `site.load()` 链接检查，不写 `public/`），不会破坏之前的 minify 产物。
- 影响范围：本地复现 CI 或改用主题 action 默认参数时出现难以理解的 smoke 假红。
- 修复建议：不要在断言里赌引号。最稳妥是让 `sepctl` 的 `check_smoke` 支持 DOM/CSS 选择器断言（按标签、属性名、属性值匹配，忽略引号与空白差异），过渡期可把需要无引号匹配的断言改成带引号的精确 HTML 片段并在 `--minify` 下验证 Zola minifier 对特定属性的引号保留行为（注意 HTML minifier 对无空格安全字符会稳定去引号），或者明确 smoke 只在 minify 构建下运行并在 `sepctl` 中检查 `--check` 时必须带 `--minify`（不推荐，限制工具灵活性，DOM 断言才是正解）。
- 实测状态：对比未压缩临时构建（`rel="canonical"` 带引号）与线上压缩 HTML（`rel=canonical` 无引号）实测确认。

#### SD-18（低）体积预算放宽与 JS 预算余量过薄（`max_html_kb=2600`、`js_gzip_kb=35`）

> **处置状态**：维持＋记录实测值。`max_html_kb=2600`/`js_gzip_kb=35` 维持并更新实测注释（`525474d`）；压回 2500 会立即红 main，待内容拆页后回落。

- 严重度：低
- 位置：`0221f21b:tests/site-budgets.toml:9-19`
- 证据：
  - `max_html_kb` 从 2500 放宽到 2600。CI 日志证实放宽的直接原因：run `52546587741`（schedule）在 `site-metrics` 步骤失败退出码 1，日志为 `预算超限: max_html_kb=2512.5 超过 2500`（其余指标全部通过：`public_mb=738.0`、`html_mb=460.0`、`en_p95_kb=315.2`、`other_p95_kb=41.6`、`js_gzip_kb=34.0` 等）。
  - 本地未压缩实测最大 HTML：`shu-yu-biao/index.html` 2,568,386 字节（2508.2 KiB，gzip 后仍有 **561.5 KiB**），第二大人名表 `ren-ming-biao` 1652.1 KiB（gzip 374.0 KiB）。预算注释写明“内容侧拆页（SEP-CN）完成前先放宽到 2600.0 解堵”，但注释里没有给出 SEP-CN 拆页任务/issue 链接或到期条件；2600 上限距离当前 2512.5 KiB 只剩约 87.5 KiB（3.5%）余量。2.5 MB 单页的核心代价其实不是下载流量，而是数万个 DOM 节点在移动设备上的解析、样式计算、布局和内存占用（560 KB gzip 传输也不小）。
  - `js_gzip_kb = 35.0`：注释记录 32→34（12-23）、34→35（12-30）连续两次因约 1 KB 的 a11y/滚动功能增量上调；当前 CI 实测 `js_gzip_kb=34.0`（第 52546587741 run），距上限只剩 **1.0 KiB（2.9%）余量**。而主题自身 `budgets.toml` 上限是 40 KB，站点 35 KB 比主题预算更严却没有对应的自动化减包计划，每次主题加一个小无障碍功能都会卡站点预算红（本次正是 S-03 消警时把 34 抬到 35）。
- 影响范围：预算门退化为“遇到超限就临时抬线”，失去防回归意义；超大词汇表页影响移动端体验。
- 修复建议：推动内容侧把术语表/人名表按首字母拆成索引页+子页（在注释中补上具体任务/issue 链接和回落日期，完成后恢复 `max_html_kb` 到 2500 或更严）；对 JS 预算区分“框架核心 gzip”与“按需懒加载 chunk”（MathJax 已经有独立预算），主题核心 JS 合并/精简非首屏代码，或在主题仓统一一份 gzip JS 预算口径（站点不再单独比主题更紧却靠抬线维持），每次预算变更必须附测量来源 run 链接。
- 实测状态：CI 失败 run 日志与本地 HTML 字节/gzip 实测确认。

#### SD-19（低）`templates/internal/alias.html` 覆盖原因合理，但存在锚点丢失、硬编码语言与 builder 写入工作树的耦合

> **处置状态**：保留有效覆盖＋主题侧修。壳仓站点级 `templates/internal/alias.html` 实测生效（保留）；主题级死文件与 builder 写工作树耦合由 Z3/Z1 处理。

- 严重度：低
- 位置：`0221f21b:templates/internal/alias.html:1-13`；`themes/zola-sep@8161a484:tools/sepctl/src/cmd/sitecmd.rs:203-214, 405-440`；Zola 内置 `components/templates/src/builtins/internal/alias.html:1-12`
- 证据：
  - 为什么壳仓覆盖它：Zola 内置 `internal/alias.html` 用内联 `<script>window.location.replace(...)` 跳转，`<meta http-equiv="refresh">` 只放在 `<noscript>` 里，且没有 `noindex` 和 `canonical`。直接内联 `<script>` 若遇到 meta CSP（`script-src 'self'` 无 `unsafe-inline`）会被拦截；同时内建模板没有 `noindex`。主题 `sepctl` 的 `ensure_alias_template` 注释（`sitecmd.rs:203-206`）说明 Zola 的内建模板按精确名 `internal/alias.html` 注册，**主题目录下的 `templates/internal/alias.html` 覆盖不到它，只有站点根 `templates/internal/alias.html` 能覆盖**（实测有效）。因此壳仓放这个模板本身合理，不是多余的 hack。
  - 但是 `sepctl site build` 会在构建前调用 `ensure_alias_template`：如果站点没有这个文件，它会**往站点仓库工作树写入一个 `templates/internal/alias.html`**（内容常量 `ALIAS_TEMPLATE` 连 `lang` 都没有，见 `sitecmd.rs:408-421`），造成未提交脏文件；注释和代码对转义的描述也不一致（`sitecmd.rs:405-406` 注释说 `{{ url }}` 不做 escape_xml，靠 Tera HTML 自动转义，本身没问题但注释绕弯）。
  - 壳仓版本比 builder 常量多了 `<html lang="zh">`（commit `2b68f45` 为消 SonarCloud `html lang` 告警加的）：
    - 实测 2471 个别名页全部是 `/zh/...`（当前没有英文 alias，front matter 统计 en 文件 alias 数为 0），所以这 2471 个页面 `lang="zh"` 暂时与实际目标语言一致；但模板把 `lang="zh"` 写死，一旦以后给英文页加 alias 就会标错语言。`<title>Redirect</title>` 与链接文字也硬编码英文。
    - 与内建模板相比丢失了 URL fragment：内建模板脚本里有 `window.location.hash`，而壳仓 meta refresh 只跳 `{{ url }}`（目标如 `https://taophilosophy.github.io/a/abduction/`）。读者访问旧链接 `/zh/a/abduction/#1` 时，HTTP 请求不带 `#1`，meta refresh 目标也不含 hash，最终落页丢失小节锚点。
    - 别名页本身不输出 CSP meta（它没有脚本和样式，风险很低，但与其他页面的 CSP 覆盖不一致）。
    - 全部 2471 个别名返回 HTTP **200** + meta refresh + `noindex, follow` + `canonical`（未压缩文件约 405 B，minify 后 smoke `rel=canonical` 通过），**不进 sitemap**（sitemap 里 `/zh/` 前缀为 0）。GitHub Pages 原生不支持任意路径的 301 重定向表，meta refresh 200 是 Pages 上的折中；若部署到 Vercel 并配置 `vercel.json` `redirects`（`permanent: true`），可以返回真正的 HTTP 301（权重传递和浏览器历史更好），当前仓库没有任何 `vercel.json`。
- 影响范围：旧带锚点链接跳转后丢失定位；模板语言硬编码；构建器有向站点根写模板文件的副作用。
- 修复建议：若短期留在 Pages，可保留 meta refresh 方案但明确放弃 JS hash 跳转（CSP 友好）并记录权衡，或用一个外部自托管 `alias-redirect.js`（`script-src 'self'` 允许）读取 `location.hash` 再 `location.replace` 跳转目标（CSP 兼容且能保留 hash）；`<html lang>` 可按目标 URL 是否以 `/en/` 开头用 Tera 判断。建议把带 `lang` 与外部 hash 处理脚本的模板收进主题文档/脚手架常量（`sitecmd.rs` 的 `ALIAS_TEMPLATE` 同步更新），并长期向 Zola 上游提议允许主题覆盖 `internal/alias.html` 或内建支持 alias canonical/noindex，消除 `sepctl` 向站点工作树写文件的副作用。若迁移 Vercel，由 builder 输出 `vercel.json` 301 规则替代 HTML meta refresh。
- 实测状态：2471 个 alias 页面全量统计、本地 HTML 内容与 sitemap 包含关系已实测。

#### SD-20（中）`zola.dev.toml` 为未跟踪陈旧配置：仍是 1.x 的 `[extra]`/`[[extra.nav]]`/`[translations]` 结构，与 2.x/3.x 主题完全不匹配

> **处置状态**：本地卫生建议（不代删）。`zola.dev.toml` 未跟踪属个人本地文件，不入库不影响 CI/Pages；仅在报告给出删除/迁移建议。

- 严重度：中
- 位置：未跟踪本地文件 `zola.dev.toml:1-177`（被 `.gitignore:225` 忽略）；对照 `0221f21b:zola.toml:77-156` 与 `themes/zola-sep@8161a484:theme.toml:117-122`
- 证据：`git ls-files` 中没有 `zola.dev.toml`（`git status --ignored` 显示 `!! zola.dev.toml`）。内容与当前主题 schema 严重漂移：
  - `theme = "zola-sep-dev"`（第 3 行）：本地靠 `themes/zola-sep-dev -> C:/Users/ykla/Documents/zola-sep/` 目录符号链接存在才能工作，其他机器 clone 下来连这个目录都没有。
  - 站点身份放在旧的顶层 `[extra]`（145-154 行 `brand/edit_base/logo/tagline/description/github/license/og_image`）和 `[[extra.nav]]`（156-174 行），而现代主题是 `[extra.sep.site]` 与 `[[extra.sep.site.nav]]`（壳仓 `zola.toml:103-156`）。虽然 `sitecmd`/`theme` 文档提到旧 `site.toml` 兼容读取，但这里写的是 `zola.dev.toml` 的 `extra.brand`/`extra.nav`，需要核实主题是否还兼容读 `extra.nav`/`extra.brand`（`theme.toml` 注释只声明 `[extra.sep.site]` 为正式键，模板读取的是 `[extra.sep.site]` 系字段）。
  - 词典写在大约 80 个键的 `[translations]` 和 `[languages.en.translations]`（33-83、93-143 行），现代主题改为读 `static/sep-i18n/*.toml` 词典加 `[extra.sep.i18n.<lang>]` 覆盖（`base.html:173-192`），这套旧 `[translations]` 键不会进入主题的 `i18n` 变量（模板用 `i18n.search` 等，而 Zola 的 `i18n` 是 `trans` 或主题自定义字典，见 `base.html` 词典组装逻辑；旧 `[translations]` 顶层键 Zola 原生并不自动变成模板 `i18n` 对象）。
  - `[extra.sep]` 里只有 `outline = [2, 3]`（175-177 行），没有 `preset = "sep-cn"`、`csp`、`math`、`pagefind`、`footer_meta`、`nav_mode`、`toc_per_doc`；没有 `[markdown.highlighting]`；没有 `ignored_content` / `ignored_static`；`generate_feeds = false`；zh title 为 `斯坦福哲学百科全书简体中文版`（:86）而生产为 `斯坦福哲学百科全书`（`zola.toml:78`）。
  - README 只写 `zola serve`（`README.md:31`），Zola 默认读 `zola.toml`（且 `--config` 参数名才是指定 `zola.dev.toml` 的方式，README 完全没提 `zola.dev.toml`）。也就是说这份文件既没人维护、默认命令也不用它、还不在版本控制里。
- 影响范围：开发者若手动 `zola serve --config zola.dev.toml` 会得到一个缺失预设语义、导航和主题选项全变样的站点，误导本地排查；双份配置维护漂移典型样本。
- 修复建议：删掉这份全量复制的 `zola.dev.toml`（本次审计按规则不删除用户文件，仅建议），改为不另存全量配置：本地调试直接用 `zola serve`（CSP 已在 serve 模式自动关闭）或 `zola serve --config-override base_url='"http://127.0.0.1:8092/"'`；如需开发专用配置并共享，则把它纳入 git 跟踪，用最小化覆盖并通过 CI 解析校验与生产 `extra.sep` 的同步。
- 实测状态：读取本地文件与符号链接实测确认。

#### SD-21（低）`SECURITY.md` 多处与当前实现矛盾，给出过时的安全保证

> **处置状态**：已部分修正。`SECURITY.md` 的 G29 钉版失实声明与点目录根因已由 `525474d` 订正。

- 严重度：低
- 位置：`0221f21b:SECURITY.md:23-24, 40-46`；对照 `0221f21b:.github/workflows/deploy.yml:240-258`
- 证据：
  - 第 23-24 行写“`sepctl vendor-pins --check` 核对 Pagefind 版本与钉值在 `pages.yml`／`gates.yml` 与主题一致”。当前壳仓 `.github/workflows/` 下只有 `deploy.yml`、`quality.yml`、`pins.yml`，没有 `pages.yml` 和 `gates.yml`（`pages.yml`/`gates.yml` 是主题仓里的文件名，写在壳仓 SECURITY.md 里造成混淆）。
  - 第 42-46 行“已知非漏洞”仍写：“SEC-08 已部分收口：G29 渲染残留扫描改为在固定提交的 `sep-core`（`ed748533a`，2026-12-21）上运行（`git checkout` 后 `cargo run --locked`），不再编译执行自动更新的 `docs` main 代码”。而 `deploy.yml:240-258` 在 commit `10d9038` 已经明确**撤掉了固定提交 checkout**，改为跟随 `docs` 子模块当前指针编译运行 `sep-core`（注释解释了原因：内容仓重写历史导致旧固定提交对象从远端消失，`git checkout` exit 128）。`SECURITY.md` 至今未更新，读者会误以为 G29 扫描器不受上游可变代码影响——这是安全文档给出与事实相反的信任边界保证。
  - 第 40 行把响应头写成 `Referer-Policy`（正确拼写为 `Referrer-Policy`）；线上实测 Pages 响应头确实无 CSP 头、无 `X-Frame-Options`、无 `Referrer-Policy`，另外也缺 `X-Content-Type-Options: nosniff` 和 `Permissions-Policy`，有 `Strict-Transport-Security: max-age=31556952`（约一年，无 `includeSubDomains`）。meta CSP（主题 `csp.html:28`）不支持 `frame-ancestors`，因此本站仍可被任意第三方 iframe 嵌套（点击劫持面；对无登录/无表单的静态阅读站风险低，且 `SECURITY.md` 已声明 SEC-07 接受 Pages 无自定义响应头，但 `SECURITY.md` 应把“可被 iframe 嵌套（frame-ancestors 无法通过 meta CSP 生效）”明确写出来）。
- 影响范围：安全审查与外部协作者误判构建链防护水平。
- 修复建议：删除或更新 42-46 行的固定 `ed748533a` 描述，如实写明“G29 扫描器当前随 docs 子模块指针编译（上游 main 即信任根，SEC-08 接受）”；第 24 行改为 `deploy.yml` 与主题 `site-build` action；修正 `Referrer-Policy` 拼写并补充 `frame-ancestors` 在 meta CSP 下不可用的说明。
- 实测状态：workflow、文件树与线上响应头交叉核对确认。

#### SD-22（低）`README.md` 构建与本地预览指引存在坑：`sepctl site build` 后跑 `zola serve` 会抹掉 Pagefind 索引

> **处置状态**：部分修正＋建议。README 部署链说明已由 `525474d` 更新；`zola serve` 抹 Pagefind 注意事项进一步补充列入文档收尾。

- 严重度：低
- 位置：`0221f21b:README.md:26-35, 53-61`；Zola 0.23.6 `src/cmd/serve.rs:690`（`clean_site_output_folder`）；主题 `templates/partials/csp.html:11-14`
- 证据：
  - README 先让执行 `sepctl site build --minify --check`（会跑 Pagefind 生成 `public/pagefind/`），紧接着第 31 行写“本地预览：`zola serve`”。但 `zola serve` 启动和每次重建时会清理输出目录 `public/`（`clean_site_output_folder`）并执行原生 `zola build`（**不会调用 `pagefind`**，也不会执行 `sepctl` 的 `purge_build_only_assets`）。结果是：刚生成的 `public/pagefind` 被清掉，而页面里 `pagefind = true` 的搜索按钮照样渲染，读者本地预览点搜索会报“搜索索引尚未生成或加载失败”。本地 `public/` 当前正好**没有 `pagefind/` 目录**（实测 `find public -iname '*pagefind*'` 为空）且 `base_url` 是 `http://127.0.0.1:8931/`、根目录残留 115 个 toc JSON，与“在完整构建之后又跑了原生 `zola build`/`zola serve` 或未跑 sepctl 构建”的表现一致。
  - 主题 `csp.html:14` 特意在 `config.mode == "serve"` 时不输出 CSP meta（避免 Zola 注入的 LiveReload 内联脚本和 WebSocket 被拦），这是合理的兼容处理，但意味着 `zola serve` 下不验证生产 CSP，README 未提醒本地预览 CSP 与线上不同。
  - README 第 61 行写“`quality.yml` 在部署前跑质量前置（主题测试、站点构建与浏览器 QA、`sepctl gates`）”。核对 `quality.yml:127-138`：实际跑的是浏览器测试 `sepctl browser` 与 `cargo test -p sepctl-site`，**并没有调用 `sepctl gates`**（`gates` 只在 README 第 41 行的本地手动命令里出现）。
  - README 第 15 行写“`docs/` 与 `themes/zola-sep` 子模块均须 `branch = main`”：`.gitmodules` 确实写了 `branch = main`（正确），`sepctl` 的 `site init` 也会配，但实际 CI 构建时 `actions/checkout` 和 `submodule update` 检出的子模块都是 detached HEAD（构建不依赖子模块分支名，依赖 gitlink 或 `--remote` 解析 `origin/main`），文档措辞把开发态约定与构建态检出混在一起了。
- 影响范围：按 README 操作的新手本地搜索必坏、看到与生产不同的数据文件/行为；对 CI 检查内容形成错误预期。
- 修复建议：本地预览建议改为：`sepctl site build` 后用普通静态服务器直接伺服产物（例如 `python -m http.server 8080 --directory public`），保留 Pagefind 索引和压缩 HTML 用于验证生产形态；若用 `zola serve` 做热重载编辑正文，明确注明“会重建 public 并清空 Pagefind 索引，仅适合改文案、不适合测搜索与生产 CSP，且应先在 `zola.toml` 设 `ignored_static`”。修正第 61 行去掉不存在的 `sepctl gates`，第 56 行按 SD-09 如实描述轮询窗口在首次变更后即结束。
- 实测状态：Zola serve 源码、sepctl 代码与本地 `public/` 现状交叉验证。

#### SD-23（低）`builder/` 核实：不是受控死源码，而是未跟踪的本地旧构建缓存残留

> **处置状态**：记录核实。`builder/` 仅为本地未跟踪旧 target 缓存（0 tracked），不影响 CI；不代删个人本地文件。

- 严重度：低
- 位置：本地未跟踪目录 `builder/`（`git ls-files` 无任何 `builder/` 条目）；`0221f21b:.gitignore:220`；`SECURITY.md:56-60, 68`；`CODEOWNERS:2`
- 证据：
  - ADR-0123 / SECURITY.md 所说的 builder 迁移已完成：壳仓 git 树里**没有** `builder/src`、`builder/Cargo.toml` 或任何测试源码，`builder/` 整个目录被 `.gitignore:220`（`builder/target/`）忽略。
  - 磁盘上的 `builder/` 里只有一个 `builder/target/` 目录，内含 12 月 9–21 日生成的 `debug/sep-site-builder.exe`、`debug/sep-site-tools.exe` 及其 `.pdb` 符号文件和大量 `build/` 依赖缓存（rustc info 显示 12-21 编译）。这些是迁移前旧包名 `sep-site-builder`/`sep-site-tools` 的本地 Cargo target 缓存残留，不会影响 CI（CI checkout 里没有它），也不占 git 仓库空间，但占本地磁盘、容易让后来审计者误以为 builder 还在壳仓。
  - `.gitignore` 同时忽略整个 `content/`、`static/`（218-222 行），`SECURITY.md:55-60` 还列了一堆已删除的 `tools/metrics.py`、`builder/src/main.rs` 的 CodeQL 历史驳回记录——历史留档可以保留，但建议明确标注“历史归档，非当前树文件”。
- 影响范围：本地磁盘占用与审计/新成员认知混淆。
- 修复建议：建议用户在确认无在途编译后**手动删除本地 `builder/` 目录**（本次审计遵守“不删除用户文件”边界，未删它），并把 `.gitignore:220` 的 `builder/target/` 删除（若将来根目录会有 Rust target 缓存可写通用 `/target/`）。
- 实测状态：已通过 `git ls-files`、`ls -laR builder` 实测确认。

#### SD-24（低）`CODEOWNERS` 未覆盖 `templates/` 等文件；`pins.yml` 注释“每日”与实际每周 cron 不符（附钉版门禁正向确认）

> **处置状态**：后续小项。壳仓 `CODEOWNERS` 补 `templates/` 与 `pins.yml` 注释对齐可并入后续小提交。

- 严重度：低
- 位置：`0221f21b:.github/CODEOWNERS:2-9`；`0221f21b:.github/workflows/pins.yml:3-10, 14, 44-115`；`0221f21b:.github/dependabot.yml:1-11`
- 证据：
  - `CODEOWNERS` 只列了 `.github/`、`tools/`、`tests/`、`zola.toml`、`.gitmodules`、`.sonarcloud.properties`、`SECURITY.md`，**漏掉了 `templates/`（尤其是本次新增的 `templates/internal/alias.html`，会影响全站 2471 个跳转页）、`README.md`、`LICENSE`、`.gitignore`、`.gitattributes`**。第 2 行注释写“（`builder/` 已迁入主题仓 `tools/sepctl-site`；`site.toml/.github/SECURITY.md` 已删除）”，“`site.toml/.github/SECURITY.md`”斜杠连写容易让人误读为一个不存在的深层路径，建议写清楚是“根 `site.toml` 与 `.github/SECURITY.md`”。
  - `pins.yml` 第 9 行注释说“故每日检出的主题子模块也在扫描范围内”，但 `pins.yml:14` cron 是 `43 4 * * 1`（每周一 04:43 UTC），第 3 行注释写的也是“每周”，同一文件自相矛盾。
  - 正向确认 `pins.yml` 核验逻辑：扫描 `.github/workflows/*.yml` 与主题 `.github/workflows/`、`.github/actions/*/action.yml` 中的 `uses:`，要求 40 位小写 hex，tag 注解标签会解包到 commit 再比 SHA，`stable` 分支只提示不失败；同仓 `v*` 标签只验证标签存在（64-80 行注释明确解释了同仓标签不增信任边界的理由，属已知取舍）。当前壳仓和主题的 `uses:` 均为 40 位小写 SHA 且注释标签对应版本，依赖 bot 每周一分组更新 GitHub Actions 依赖配置正常。未进 PR 门禁是注释里声明的设计选择（PR 改 action 钉版不会被 pins 提前拦，建议在 PR 上对改动到 `*.yml` 的路径加一次轻量静态钉版格式检查，成本 <5 秒）。
- 影响范围：模板变更无人自动认领评审；文档小误导。
- 修复建议：`CODEOWNERS` 增加 `templates/ @ykla`（或直接 `* @ykla` 加专项行）；修正 `pins.yml:9` 的“每日”为“每次运行”；`.github/` 下如有 `.yamllint`/shellcheck 也可纳入现有静态检查（可选）。
- 实测状态：文件与钉版表达式静态核对完成。

#### SD-25（中）构建器直接清空并重建仓库根的 `content/` 和 `static/`，硬编码输出目录 `public`：站点自定义静态物/页面无处安全存放

> **处置状态**：整改中（builder Z1）。builder 清空 `content/`/`static/` 改按生成清单精准清理，保留 `processed_images` 与用户静态文件（Z1 分支实施）。

- 严重度：中
- 位置：`themes/zola-sep@8161a484:tools/sepctl-site/src/main.rs:768, 771`；`themes/zola-sep@8161a484:tools/sepctl/src/cmd/sitecmd.rs:143-144, 217-237`；`0221f21b:.gitignore:218-222`、`deploy.yml:220-221`、本地 `static/` 与 `content/`
- 证据：
  - `sepctl site build` 不是把构建中间产物放到独立临时目录，而是直接在站点根写 `content/` 和 `static/`：`sepctl-site/src/main.rs:768` 对 `out`（`root/content`）执行 `fs::remove_dir_all(&out)`，771 行对 `static_dir`（`root/static`）也执行 `fs::remove_dir_all(&static_dir)`，然后整体重建。
  - 因此壳仓根目录的 `content/` 和 `static/` **不能放任何站点自有的手写 Markdown 或自定义图片/文件**：下次跑 `sepctl site build` 会被 `remove_dir_all` 无提示清空（`.gitignore` 又把它们整个忽略，git 也无法帮你找回被删的未提交文件）。`deploy.yml:220-221` 注释里专门解释了为什么连 `security.txt` 都不敢放 `static/`（“本仓 `static/` 被 .gitignore 忽略（由内容仓 docs/ 提供）”）——这正是这个耦合设计的后果。
  - 同时 `sitecmd.rs:237` 写死 `let public = root.join("public")`，即使站点在 `zola.toml` 设置了 `output_dir` 或想给 `zola build` 传 `--output-dir`，`sepctl` 后续清理、Pagefind、smoke 检查仍然只认 `root/public`。
  - 本地 `static/` 实测除了从 `docs/public` 拷来的 `favicon.ico`（59,995 B）、`logo.svg`（91,974 B）、`og-cover.png`（76,872 B）和 `symbols/` 小图标外，还有 115 个 toc JSON 被构建器硬链接写入（链接计数为 12），跟 `content/` 里的同名文件互为硬链接。`hard_link_static = true`（`zola.toml:7`）进一步把硬链接关系带入后续复制。
- 影响范围：站点无法安全拥有自己的 `static/` 或 `content/` 自定义文件（连 `.well-known/security.txt`、自定义 `_headers`、自定义静态页都得绕道 CI 后写 bash）；`.gitignore` 为了遮中间产物被迫忽略整个标准 Zola 目录，违背 Zola 项目布局直觉；本地构建与 Zola 原生产物路径解耦困难。
- 修复建议：这是典型的应解耦为主题/构建器能力的架构点。建议主题构建器增加显式的工作目录与输出目录选项（例如 `sepctl site build --work-dir .sep-build --output-dir public`，默认 `.sep-build` 或 `target/site-work`），把暂存的 `content/` 和构建期 `static/`（TOC JSON、从 `docs/public` 收集的静态物）放到工作目录下，用 Zola 的 `--root`/临时项目目录或配置覆盖指向它，**绝不删除站点根原有的 `content/` 和 `static/`**；站点根自己的 `content/`、`static/` 里的文件作为叠加层最后合并。同时透传 `--output-dir` 给 `zola build` 并同步传给后续 purge/Pagefind/smoke。这样 `security.txt`、`robots.txt`、Vercel 重定向头等都能用普通 `static/` 文件管理，不再需要在 CI 最后写 heredoc。
- 实测状态：源码行核对 + 本地硬链接计数与文件内容核实（未执行清空命令）。

#### SD-26（中）大量正文 `<img>` 缺少 `loading` 与宽高属性，CLS 和首屏外图片流量风险高

> **处置状态**：整改中＋后续建议。Zola `lazy_async_image` 只管 Markdown 图片；正文大量原生 HTML `<img>` 懒加载与宽高补齐列入 builder/内容后续项，不阻断本轮安全收口。

- 严重度：中
- 位置：`0221f21b:zola.toml:48`（`lazy_async_image = true`）；`themes/zola-sep@8161a484:tools/sepctl/src/cmd/sitecmd.rs:264`（`eager_first_image`）
- 证据：在临时未压缩全量构建（生产 base_url）中扫描 7,396 个 HTML 文件里的 `<img>` 标签：
  - 全站共 **14,443 个 `<img>`**，其中 **9,515 个（65.9%）没有同时带 `width` 和 `height` 属性**（典型例子：`<img src="../../symbols/sepman-icon.jpg" alt="sep man icon" />`、`<img src="../../symbols/inpho.png" ...>`）；
  - 正文容器 `.sep-entry-body` 内共 **9,519 个 `<img>`**，其中 **7,586 个（79.7%）完全没有 `loading=` 属性**（浏览器默认立即加载，即 eager），只有约 1,933 个带 `loading="lazy"`；
  - 原因：Zola 的 `lazy_async_image = true` 只改写 pulldown-cmark 渲染出的 Markdown 原生图片语法，SEP 转换后正文里大量保留的原始 HTML `<img>` 绕过了它；主题 `eager_first_image`（`sitecmd.rs:264`）只负责把首图改成 eager/优先加载，没有给其余原生 HTML 图片补 `loading="lazy"`。仓库也没有配置 Zola 图片处理（`processed_images` 目录不存在，本地 `public/` 中 `.png` 42.37 MiB + `.jpg` 36.35 MiB + `.gif` 2.52 MiB 基本是原图直出）。
  - 浏览器报告 `reports/repro-unmin.summary.md` 里 CLS=0.0000 的样本是 `/a/abduction/`——一个 H1 骨架页（正文没图），这个 CLS 数据不能证明有图词条页没有布局位移。
- 影响范围：图片较多的词条页在移动端/慢网首屏大量图片并发下载，页面滚动时因无固有宽高出现布局偏移（CLS）和阅读位置跳动。
- 修复建议：在主题 `sepctl-site` 的内容转换层（而不是壳仓后处理）统一处理正文 HTML `<img>`：
  1. 除页面首张正文图片（交给 `eager_first_image` 或统一逻辑标 `fetchpriority="high"`）外，默认给无 `loading` 的图片补 `loading="lazy" decoding="async"`；
  2. 构建时读取图片固有尺寸（本地静态图片可直接读文件头宽高）写入 `width`/`height`（CSS 已有 `max-width:100%;height:auto` 时不破坏响应式缩放），无法读尺寸的给容器或 CSS `aspect-ratio` 占位；
  3. 做成主题选项（例如 `[extra.sep] lazy_images = "all-except-first"`、`image_dimensions = true`），壳仓只消费开关不写自定义脚本。
- 实测状态：全量 HTML `<img>` 属性扫描实测确认。

#### SD-27（低）站点配置契约、语言、sitemap、404、robots、`extra.sep` 键同步核对（大部分健康，记录细节差异）

> **处置状态**：核实大部分健康＋细节跟进。站点配置契约大部分健康；细节差异按源报告逐项跟进。

- 严重度：低（除已单列的问题外，本项记录实测结论）
- 位置：`0221f21b:zola.toml:1-156`；`themes/zola-sep@8161a484:theme.toml`、`templates/sitemap.xml:14-32`、`templates/404.html:1-28`、`templates/partials/head.html`、`static/css/layout.css:770-777`
- 证据与结论：
  - `base_url = "https://taophilosophy.github.io/"`（`zola.toml:1`）带尾斜杠，实测所有 `get_url`、canonical、`make_feed_url` 拼接结果均无双斜杠，正常。
  - `zola.toml` 刻意**没有**顶层 `title`/`description`，只有 `[languages.zh]` 和 `[languages.en]` 里有。核对 Zola `config/mod.rs:284-305` 和 `languages.rs:60-70`：若默认语言 section 和顶层都设了 `title`/`description`，`merge_field!` 会因“default language 指定两次”直接报错，所以壳仓只在语言层写标题是**正确的**。
  - `minify_html` 未在 `zola.toml` 写（靠 CI `--minify` 传入），`compile_sass = false` 与主题原生 CSS 一致，`build_search_index = false` 配合 Pagefind 合理；`skip_content_templating = ["**/*.md"]` 避免正文出现 `{{` 字面量导致 Tera 报错（主题演示站因为要用 Tera 组件没开它，消费站开了合理）。
  - `extra.sep` 与 `theme.toml` 键同步核对：壳仓写的 `preset/csp/nav_mode/toc_per_doc/math/pagefind/footer_meta` 全部在 `theme.toml` `[extra.sep]` 中声明（`csp`/`csp_extra` 在 `theme.toml:102-108`），无拼写错误键。`[extra.sep.site]` 下的 `brand/tagline/description/language_labels/nav` 以及 `[extra.sep.site.build]` 下的 `summary_title/home_fallback_title/supplement_suffix/date_formats/reference_note_marker` 经源码 grep 确认全部被 `sepctl-site` 读取（`main.rs:405-426, 521-530`），**没有死配置键**。不过 `[extra.sep.site.build]` 下内容转换规则文案（如 `reference_note_marker = "原文参考文献已转为脚注引用"`、`supplement_suffix = { zh = "（补充材料）" }`）本质上还是 SEP-CN 内容仓的转换规则参数，放在壳仓配置里意味着内容仓标记变了要同步改两个仓；更合理的归属是随 `sep-cn` 预设内置默认值或放在内容仓配置中，壳仓只覆盖展示文案（低优解耦建议）。
  - `sitemap.xml`：线上实测 200、`application/xml`、359,291 字节，是单一 `<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">`（不是 sitemap index），共 **2,518 个 `<loc>`**（远低于单文件 50,000 URL / 50 MB 上限）。含首页、`/a/`、`/en/`、`/authors/`；排除 `stub`、`noindex`、`extra.hidden`、原生 `hidden = true` 和 render=false（主题 `templates/sitemap.xml:16-31` 通过 `sitemap_entry.extra` 判断，实测有效）；不含任何 `/zh/` 别名页、`/summary/`、`/a/abduction/`、`/a/abelard/`（与 smoke 一致）。带 `<?xml-stylesheet href=".../sitemap.xsl"?>` 方便浏览器查看，不影响爬虫解析。部分没有 `updated` 字段的页面（首页、分区页）无 `<lastmod>`，符合协议。
  - `robots.txt`：线上实测 200、`text/plain; charset=utf-8`、86 字节，内容 `User-agent: *` / `Disallow:` / `Allow: /` / `Sitemap: https://taophilosophy.github.io/sitemap.xml`（Zola `generate_robots_txt=true` 原生生成，未做多余 hack）。
  - `404.html`：线上对任意不存在路径（含 `/.well-known/security.txt` 和 `/en/...` 不存在路径）返回 HTTP **404** 并渲染根 `public/404.html`。Zola 0.23.6 只为全站生成一个根 `404.html`（无 `/en/404.html`），主题 `404.html:24-27` 已在页面正文里同时输出默认语言和其余语言（zh + en）的提示块；但页面 `<html lang="zh">` 和 `<title>404 — 斯坦福哲学百科全书</title>` 固定为中文，`/en/...` 走错地址的英文读者浏览器标签页仍显示中文标题（主题模板小瑕疵，非壳仓问题）。
  - `[[extra.sep.site.nav]]` 中的 `/ren-ming-biao/`、`/shu-yu-biao/`、`/authors/` 是壳仓通过主题 `[extra.sep.site.nav]` 正式选项声明的站点导航数据，属于“主题提供选项、站点给参数”的**正确解耦方式**，不算 hack。主题自身硬编码宽度 `body.layout-wide .sep-entry { max-width: 80vw; width: 80vw; }`（`layout.css:775-777`）是固定 80vw，建议抽成 CSS 自定义属性 `--sep-wide-width` 供站点主题化调整（低优建议）。
- 影响范围：见上，各项已注明。
- 修复建议：保持正确的 sitemap/robots/base_url/语言 title 配置方式；把上述主题模板小项（404 title 多语言、`layout-wide` 宽度 CSS 变量）作为主题增强建议提交。
- 实测状态：线上与本地全量产物双重核对完成。

---

#### SITE-VER-01（VER-01｜演示站/版本｜中）版本基线实证（纠正任务背景中的 `v2.0.0` 前提）及多文件版本口径

> **处置状态**：整改中/见对应 Z 包。

- **严重度**：中（文档/版本叙事不一致部分）
- **位置**：git refs 与 GitHub Releases；`CHANGELOG.md:1-5`（`## [Unreleased]` 及顶部 3.2.0 目标段落）；`CITATION.cff:8-9`；`COMPATIBILITY.md:13-21`；`SECURITY.md:6-11`；`theme.toml` 注释；`zola.toml:104` 注释；`MIGRATION-3.2.md:1-8`；`tools/Cargo.toml:18`
- **证据**：
  - 本地 `git tag -l` 与远端 `git ls-remote` / `gh api .../tags` 实测均含 `v3.0.0`、`v3.0.1`、`v3.1.0`（以及 `v2.2.0`–`v2.2.7`）。最新发布版本是 **`v3.1.0`**（commit `cf981f80976d079f80f25734b94eb6ba87f8cf30`），**不是 `v2.0.0`**。
  - `v3` 移动标签指向 `cf981f8...`（与 `v3.1.0` 相同），`v2` 指向 `52e997c...`（与 `v2.2.7` 相同）。`git describe --tags` 输出 `v3-44-ge65d68d`：因为 `v3` 与 `v3.1.0` 指向同一提交且 `git describe` 对同提交多 tag 选了 `v3`（而非语义版本最大的 `v3.1.0`），显示成 `v3` 后 44 个提交，容易让人误读为“还在 v3 未发布 patch 阶段”。
  - `CHANGELOG.md` 顶部为 `## [Unreleased]`（无日期、无收口版本号），下面堆了十余组 2026-12-26 至 2026-12-29 的条目，多段标注“目标版本 3.2.0”；下一个已发布段为 `## [3.1.0] - 2026-12-26`（`CHANGELOG.md:141`）。
  - GitHub Release `v3.1.0` 的 `published_at` 为 `2026-12-25T18:32:35Z`（UTC），换算为 `Asia/Shanghai` 是 `2026-12-26 02:32`；`CITATION.cff:9` `date-released: 2026-12-26` 与 CHANGELOG 一致（按中国时区日期口径合理，按 UTC 日期差 1 天，建议统一约定）。
  - `COMPATIBILITY.md:13` 把 `3.2.x（当前，Unreleased）` 标为“现行维护版”，`:21` 写“3.2 是当前维护版；3.1 及更早只接安全修复”；但 3.2.0 尚无 tag 也无 Release。同时 `COMPATIBILITY.md:14` 写 3.1.x “仍可用，只接安全修复”，而 `SECURITY.md:7-8` 写 `3.x ✅`、`2.x ✅（维护；v2 标签）`——两份文件对“哪个版本在维护、3.1 是现行还是仅安全修复、2.x 是否还支持”表述互相打架。
  - `theme.toml:38` 注释提“3.0 起只认 outline”，`zola.toml:109` 注释提“2.2 起与 `[extra.sep]` 同文件”，`MIGRATION-3.0.md` 与 `MIGRATION-3.2.md` 并存且 README 已链接两者——这些属于特性引入版本的历史说明，本身不矛盾，但需结合 `COMPATIBILITY.md` 修正“当前维护版”表述。
  - `tools/Cargo.toml:18` `[workspace.package] version = "1.0.0"`：sepctl 工具链 workspace 版本停在 `1.0.0`，与主题版本 `3.1.0`（Unreleased 3.2.0）完全独立。`sepctl --version` 报 1.0.0，而 `CITATION.cff` 与 tag 是 3.1.0，用户看到两套版本号容易混淆（若是有意解耦的工具版本，应在文档说明 sepctl 版本与主题版本各自演进）。
- **影响**：用户难以从单一来源判断“当前发布版/当前维护版到底是多少”；tag 版本、`describe` 输出、工具 `--version`、支持矩阵之间口径分散。
- **修复建议**：统一以 `v3.1.0` 为当前已发布版；若 3.2.0 已具备发布条件，将 CHANGELOG `[Unreleased]` 收口为 `[3.2.0] - <日期>` 并走修复后的 release 流程发版（同步更新 CITATION 与支持矩阵）；若暂不发版，`COMPATIBILITY.md` 把当前维护版改为 `3.1.x`，`3.2.0` 标为“开发中（Unreleased）”，并与 `SECURITY.md` 支持表统一。明确 `tools/Cargo.toml` 的 `1.0.0` 是否独立于主题版本（若跟随主题主版本发布，可设 `3.1.0` 并在发版脚本中同步 bump）。
- **实测状态**：本地与远端 refs、GitHub Releases 列表、`git describe` 均已只读实测。
