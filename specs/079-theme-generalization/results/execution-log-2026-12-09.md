# 079 执行记录（2026-12-09）

## 范围

用户 2026-12-08 批准后，同日两次收窄：

1. `gitbook 兼容语法不做，仅兼容 markdown（github 语法）`；
2. `放弃兼容 gitbook 结构为目标，含 handbook 部署也放弃，其他有益的仍继续`。

最终执行范围：主题通用化（TOC 契约 v1、按卷/按文档侧栏、SEP 预设隔离）、首页无侧栏、
两套目录切换、壳仓去 Bun/Node、主题仓 Pages 三演示。

## 已完成并验证

| 项 | 证据 |
| ---- | ---- |
| TOC 契约 v1（`toc.doc.*` / `toc.catalog.*` / `toc.*` / `sidebar.*` / 片段 / section 树七级回退） | `contracts/toc.md`；主题 `templates/partials/sidebar.html` |
| SEP 预设隔离 | `templates/presets/sep-cn/`；未启用时产物零 `ScholarlyArticle`／`sep-entry-authors`；启用时 JSON-LD 出现（`grep -c` 0 → 1） |
| 首页无侧栏 | 主题仓 `sep-body is-home`（无 `has-sidebar`）；壳仓 `public/index.html` 同 |
| 两套目录同时渲染 + 切换按钮 | 壳仓 `public/a/abduction/index.html` 含 `data-catalog-panel="summary"` 与 `="catalog"`；`data-catalog-switch` ×2 |
| 按卷 TOC 生成（SUMMARY 顺序） | A 卷 `toc.doc.a.zh.json`：27 组、494 节点、159 叶子、67 条可点击别名 |
| 分类目录 TOC（mu-lu-s） | A 卷 `toc.catalog.a.zh.json`：8 个顶层分类、224 叶子、64 可点击项 |
| 未列入目录的页面兜底 | 每卷末「未列入目录的页面」分组（zh 1,111 / en 1,100 页） |
| 别名 see 解析 | `alias_rows.href_text` → slug；单卷 425/641 命中；未解析保留纯文本、不产生死链 |
| 壳仓去 Bun | `git grep -nE '(bun\|npm\|npx) (run\|install\|exec\|x\|ci)' -- ':!*.md' ':!docs/**'` 输出 0；`package.json`/`bun.lock`/`setup-bun` 删除 |
| 构建全量 | `pages=4858 sections=58`；`zola build` 40.7 s；Pagefind 2,458 页 / 784,653 词 / 106 s |
| 预算门 | `tools/metrics.py`（Python 标准库，替代 `metrics.mjs`）：public 625.3 MB、html 486.3 MB、en p95 330 KB、JS 24.1 KB gzip、MathJax 602.8 KB gzip —— 全绿 |
| 主题仓 Pages | `pages.yml` 通过；`https://taophilosophy.github.io/zola-sep/`（三演示） |
| 主题仓门禁 | `zola check` 0；`check-site.py` 通过；`check-i18n.sh` 63 键；`fixture-build.sh` 12 用例；`snapshot.py` 4 用例；`jsonld-fixture.sh` 通过；Rust 审计 31 HTML / 0 错误 |

## 修复的真实缺陷（自测发现）

1. 首页 `has_sidebar` 未排除 `is_home` → 首页仍渲染侧栏。
2. 两套面板共享 `sep-sidebar-nav` 与 `dom_id` → 产物 id 重复（审计 13 错），加 `uid` 命名空间后归零。
3. `toc.rs` 按卷裁剪缺失 → 每卷重放全站 SUMMARY（`aliases_unresolved` 22,435）；改为解析期过滤后降到单卷量级。
4. `split_last_see` 切片偏移少 1 字节 → `see` 变 `e essential...`，别名全不命中；改用 `marker.len()`。
5. `drop_empty_groups` 把「只有标题、无链接」的节点误判为空 → 丢失 SUMMARY 已列但本卷无页的条目与未解析别名；改为按标题判定。
6. fixture 断言依赖首页侧栏与 `search` 键 → 与「首页无侧栏／`pagefind=false` 默认」冲突；改为断言正文页 `toc` 差量。
7. `sidebar_data` 组件不接受 `book` 参数 → Tera 严格校验直接构建失败；补参数。
8. `docs` 子模块一度被清空（`zh/` 假阴性来自 cwd 重置）——已确认内容完整、无数据损失。

## 线上验收（2026-12-09）

| 站点 | 结果 |
| ---- | ---- |
| `https://taophilosophy.github.io/`（SEP-CN 壳） | 200；首页 `has-sidebar` 为 false |
| `https://taophilosophy.github.io/a/abduction/` | 200；`has-sidebar` true；`data-catalog-panel=catalog` 存在；`data-catalog-switch` 2 按钮；侧栏 220 条、128 条可点击别名 |
| `https://taophilosophy.github.io/en/a/abduction/` | 200 |
| `https://taophilosophy.github.io/zola-sep/`（主题演示） | 200 |
| `…/zola-sep/generic/intro/`、`…/manual/chapter-one/`、`…/demo/entry/` | 均 200 |

壳仓 `deploy.yml` 与主题仓 `pages.yml` 最终均 `success`。截图（1600×1000）已入主题仓 `screenshot.png`。

## 用户裁定后的修正（2026-12-09 第二轮）

用户指出两点，均成立：

1. **别名行不该另造方法，1.1 阶段已有口径。** 复核确认：1.1
   （`tools/check_summary.py`）只校验别名行左段是否为完整标题，**不解析
   see→slug**；目标映射的权威数据是 `baseline/catalog.json` 的
   `alias_rows[].href_text`，标题反查口径为“小写＋去撇号＋只留字母数字后唯一命中，
   同题多命中必须人工裁定”。已按此重写 `AliasIndex`：
   - 删掉此前的倒装/所有格/冠词/后缀包含等**自造模糊规则**；
   - 解析结果分三态 `Found` / `Ambiguous` / `Unresolved`，分别计数；
   - 报告输出 `aliases_found` / `aliases_ambiguous` / `aliases_unresolved`。
2. **测试允许 Bun。** 已恢复 `package.json`、`bun.lock`、`tests/quality/`、
   `quality.yml`（Bun + Playwright + axe）；构建与部署链仍不含 Bun。
   `no-node.md` 改名语义为“构建部署禁、测试允许”，防回潮 grep 排除
   `tests/**` 与 `quality.yml`。

### 别名行归属的两次试错（留痕）

- 先按“SUMMARY 中的分组字母”归属 → 得到 112 found；
- 实测发现 **329 条**别名行挂在 `## A` 下而目标在其他卷
  （如「偶然属性——见 essential vs. accidental properties」，目标 slug
  `essential-accidental` 在 E 卷），该方案错误；
- 改为**按目标卷归属**，解析失败时退回分组字母 → 441 found + 200 unresolved
  = 641（等于别名行总数），不再跨卷重复累计。

### 最终别名口径

| 项 | 数量 |
| ---- | ---- |
| 别名行总数 | 641 |
| `href_text` 精确命中 | 403 |
| 标题归一化唯一命中 | 38 |
| 合计 Found | **441** |
| 同题歧义（须人工） | 0 |
| 真未解析（catalog 无对应条目） | **200** |

200 条真未解析的共同特征：SUMMARY 的 see 用的是**自然语序标题**
（`The Definition of Art`、`Croce's Aesthetics`），而 catalog 只有倒装索引名
（`art, definition of`）或干脆未收录该别名。这类无法用可逆规则还原，
按 1.1 原则交人工，不猜。

## 别名逐条裁定（用户 2026-12-09：「逐条裁定目标，不计成本」）

### 方法（可复算）

对 200 条 catalog 与标题反查都判不出的别名，按以下顺序定案：

1. **页面标题索引**（198 条）：扫描 `html/<slug>/index.html` 的 `<title>`，
   去掉 ` (Stanford Encyclopedia of Philosophy)` 后缀，按 1.1 归一化
   （小写、去撇号、只留字母数字）建索引。1,875 个页面、**0 同题冲突**，
   因此命中唯一，可直接定案。
   证据：`state/title-index.json`。
2. **联网核查**（2 条）：
   - `Croce's Aesthetics` → `croce-aesthetics`：SEP **已归档**的独立条目
     （Winter 2023 版），本地 `html/` 未收录，故保留纯文本、不产生死链；
   - `ethics, biomedical: privacy and medicine` → `privacy-health`
     （页面标题 `Privacy in Health Care and Research`），上游 see 表未收录此行。

### 落盘

`baseline/alias-rulings.json`（schema `sep-cn-alias-rulings/1`，200 行）：
每行 `see` / `slug` / `method` / `label`。`method` 取值
`page-title`（机检可复算）或 `manual`（人工核查，附理由）。

builder 的 `AliasIndex::load_rulings()` 将其作为**最高优先级**（在
`href_text` 精确匹配与标题反查之前）；文件缺失时自动退回两级索引，行为不变。

### 效果

| 指标 | 裁定前 | 裁定后 |
| ---- | ---- | ---- |
| `aliases_found` | 441 | **638** |
| `aliases_unresolved` | 200 | **3** |
| 可点击别名（A 卷线上） | 128 | **131** |
| 可点击别名（C 卷线上） | — | **149** |

剩 3 条未解析：1 条为归档条目 `croce-aesthetics`（本地无页面，按契约留纯文本），
2 条因目标在其他卷、按卷裁剪时不进入本卷侧栏（属正常行为，非缺陷）。

## 第三轮：浏览器全量测试与两处目录缺失修复（2026-12-09）

用户指令：`在zcode内置浏览器进行不计成本的全量测试`。测试在 ZCode 内置浏览器（iab）
上执行，同时暴露并修复了两处真实缺陷。

### 缺陷与修复

1. **分区首页侧栏不展开**：`sidebar.html` 用 URL 路径（`/a/`）推导 `current`，
   而 TOC 契约的键是内容相对路径（`a/_index`），活跃判定永不命中。
   改为 `page.relative_path` / `section.relative_path` 推导（去 `.md` / `.en.md`），
   并引入作用域：`a/_index` → `a`，该卷分组在卷首页展开。
   主题提交 `f5b34cf`；实测 `/a/` 侧栏 90 → 1,116 个 `li`、63 → 420 条链接。
2. **SUMMARY 开头无卷属条目整体丢失**：根页（术语表/人名表）被当成"伪卷"生成
   只含空分组的 `toc.doc.<slug>.json`；`public/zh` 与全站 `toc.zh.json` 同样为空。
   构建器改为按结构识别"第一个 `##` 之前"的前言组：
   - 全站 `toc.<lang>.json` 收前言条目（含 `qian-yan/`、`guan-yu/` 子目录页）；
   - 每卷目录首位注入同一前言组；前言条目计入 `listed`，不再落入"未列入"；
   - 卷分组标题链接卷首页（`/a/`、`/en/a/`）；
   - 英文侧按语言页面集合过滤前言节点，避免中文页以无链接标题混入。
   主题侧：`title` 为空且无 `key` 的顶层分组不渲染分组头，直接平铺条目
   （`templates/components/sidebar-data.html`）。实测 `/shu-yu-biao/` 12 条链接、
   `/qian-yan/ban-quan-shuo-ming/` 16 条链接，`/a/` 432 条。

### 门禁与清理

- **G29 zh 硬门此前空转**：`deploy.yml` 扫 `public/zh`，而该目录 2,469 个 HTML
  全是 420 字节跳转存根（真中文页在 `public/` 根）。改为逐个中文目录扫描、
  跳过 `en`/`zh`。改后立刻抓出 1 条真实残留：项目日志卷一的
  `行内 [^key]→真脚注`（G29 视为字面脚注标记）；已改为行内代码
  `` `[^key]` ``（语义也更准确），重新扫描全绿。
- **去 Bun 回潮**：`package.json` 仍保留 `build` 脚本调用 `bun run ...`；
  已删除构建链脚本，仅留 `serve`/`check*`/`test:*`。防回潮 grep 现为 0。
- **clippy 清账**：删除死结构 `CatalogOutline`；文档列表缩进、`strip_prefix`、
  `RangeInclusive::contains`、复杂类型别名 `Volumes`/`PageScan`/`CatalogGroups`。
- **Vercel Node 链移除**（主题仓 `250a5e6`）：`vercel.json` 与
  `scripts/vercel-*.mjs` 为 Node 构建链，违反 `no-node.md` §4。

### 验证

- builder：`cargo test` 42 项（含新增前言组用例）、`clippy -D warnings`、
  `cargo fmt --check` 全绿。
- 全量构建：`pages=4859 sections=58`；`zola check` 0 orphan；
  `linkcheck.py` 7,388 页 / 872,128 链接 / 0 broken；`metrics.py` budget=ok。
- 主题仓：`zola build`、`zola check`、check-site、check-i18n、fixture、snapshot、
  jsonld-fixture、第三方锁、Rust 审计（31 HTML / 0 告警）全绿；
  `pages.yml` 增加前言组断言。

### 发现但未改（留待裁定）

- `public/zh` 的跳转存根由 Zola 语言配置生成，仍保留（兼容旧 URL）；
  G29 已不再依赖它。
- 构建器报告 `missing=10`（SUMMARY 有、当前语言无页）为既有口径；
  zh 与 en 各 10，属上游/语言差异，未新增。

## 第四轮：顶栏与搜索（2026-12-09）

用户指令：搜索失效（以“康德”测试）；顶栏 SUMMARY 目录改“原版目录”、点击后显示分类目录；
首页右侧不再重复分类目录/原版中文目录；术语表左侧加人名表；首页/术语表/人名表加椭圆背景
（仿 book.bsdcn.org）。

### 搜索失效根因与修复

主题通用化把 `math`/`pagefind` 在 `theme.toml` 默认设为 `false`（通用站点不加载
6.3 MB MathJax 与搜索索引），而壳仓 `zola.toml` 的 `[extra.sep]` 没有显式覆盖，
导致 SEP 站搜索按钮与弹窗整体不渲染。壳仓已显式开启：

```toml
[extra.sep]
math = true
pagefind = true
```

本地验收：Pagefind 索引 2,459 页 / 830,557 词；搜索“康德”返回 17–20 条
（分类目录、原版目录、术语表、哈贝马斯小节等）。康德词条正文为空
（全库置空阶段，`public/k/kant/index.html` 正文仅 146 字符导航），
因此词条本体无内容可检索，不是搜索缺陷。

### 顶栏

- 目录切换由两按钮改为**单按钮**：初始「原版目录」，点击切到「分类目录」，
  按钮文字、`aria-pressed`、`localStorage` 同步；再点返回。i18n
  `catalog_summary` 改为「原版目录」（en: Original）。
- `sep-site.toml` 顶部导航移除「分类目录」「原版中文目录」两个重复链接，
  新增「人名表」并置于「术语表」左侧：首页｜人名表｜术语表。
- 药丸背景：`.sep-topnav-link` 采用 999px 圆角、`6px 14px` 内边距、浅底；
  透明顶栏（首页大图）用半透明白胶囊；悬停/当前加深。样式参照
  book.bsdcn.org 顶栏实测（GitBook：12px 圆角、6×12 内边距、悬停浅底）。

### 验收

- 本地（`--base-url http://127.0.0.1:8137/`）：首页三药丸、无目录切换按钮
  （无侧栏）；正文页单按钮「原版目录」→ 点击后侧栏切到分类目录且文字变
  「分类目录」；搜索弹窗可开、可检索。
- 主题仓门禁：snapshot、check-i18n、check-site、fixture、jsonld、第三方锁、
  Rust 审计（31 HTML / 0 告警）全绿。
- 壳仓：`zola check` 0 orphan；`metrics.py` budget=ok；G29 中文逐目录扫描 0 残留。

### 性能分析（火焰图，2026-12-09）

按用户指令对主题与部署分别做 CPU 采样（Chrome＋CDP Profiler，200 µs）并生成火焰图。
结论：不是 JS 瓶颈；部署侧主要成本是 **CJK 字体分片**（单页 ~1.5 MB、18–25 个
woff2 请求，字体换入引发重排）与 **GitHub Pages TTFB**（1.5–3.4 s）。滚动场景
`LayoutDuration` 2.36 s、JS 仅 0.15 s；`toc.activate`（0.9%）、`updateTopState`
（0.2%）属微热点。完整数据、读数与建议见
`results/perf-2026-12-09.md` 与同目录 `*.svg`／`*.summary.json`。

## 残余与后续

- 别名解析率 441/641（69%）；剩余 200 条 catalog 无对应条目，按 1.1 原则**不猜**，保留纯文本并在报告计数。若要提高，须回上游 contents.html 补别名或由人工逐条裁定（新任务）。
- 浏览器级 QA 已按用户裁定恢复 Bun+Playwright（`quality.yml`），构建与部署链保持零 Bun。
- `static/fonts`（5.7 MB）与 `static/mathjax`（6.3 MB）未移出核心，属 3.0 资产包阶段；当前 `math=false`、`pagefind=false` 默认已让通用站点不加载。
- Shell `zola-sep-audit` 与 `zola-sep-qa` 两个 crate 尚未落地；现用 `tools/audit`（Rust）与 Python 维护脚本过渡。
