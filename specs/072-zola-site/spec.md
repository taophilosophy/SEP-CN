# 072 — 阅读站迁移至 Zola（Rust 构建器 + Pagefind）

- 编号：`specs/072-zola-site`；立项日期：2026-12-03
- **状态**：rev 2 草案；方向已获用户确认（Zola／Rust；URL 迁移不在范围；**2026-12-03 用户裁定：不做中英文比较阅读，对照任务撤销**）；试点已跑（4,333 页／15.7–21.5 s／730 MiB／Pagefind 140.6 s）；主题仓 `taophilosophy/zola-sep` 已建并公开；**主站已切 Zola 并上线，VitePress 已退役；后续硬化项待批准**
- 承办：主会话（ADR-0034 主代理单干）
- 上位：宪法 III（单一事实源）、VI（体例即契约）、VII（知难行易）；`rules/01`、`05`、`08`；ADR-0039（手段试金石）、ADR-0055（构建壳分层）、ADR-0062（`html/` 冻结）
- 编号说明：`specs/` 现最新为 071（待批准），072 未占用（实测 2026-12-03）
- 试点凭证：`results/pilot-2026-12-03.md`；主题方案 `results/theme-repo-plan-2026-12-03.md`；暂存器 `bin/stager/`

## 0 方向声明（`rules/08` §1）

### 0.0 意图复述

用户原话：**“我预期 zola, rust，不用管 URL 迁移”**；随后裁定：**“不做中英文比较阅读”**。即：阅读站从 VitePress 迁到 Zola；构建侧用 Rust；旧 `.html` URL 不在范围；**不做双语对照**，只做单语阅读版式。

### 0.1 目标

1. **换栈**：以 Zola 0.23.6 + Rust 暂存器 + Pagefind 替换 VitePress 2.0 alpha + bun + 四分片构建；CI 用 Bun 编排、Zola 渲染；移除 VitePress 与 npm 链路。
2. **性能**：4,333 页全量构建 ≤ 2 min，端到端（含 Pagefind）≤ 4 min，峰值 RSS ≤ 1.5 GB；每页运行时 JS ≤ 50 KB（对照现状约 940 KB 原始 JS）；彻底移除全站 hashmap 与 Vue 水合税。
3. **语义保真**：2,848 条正文相对 `.md` 链接（不含 SUMMARY）全部解析；`^{…}`／`_{…}`、脚注、MathJax、版本钉不丢；`extra.lang` 保留。
4. **构建治理**：`zh/SUMMARY.md` 仍是唯一目录源，`baseline/entries.json` 仍是版本钉唯一源；暂存树是产物，不入库、不手改。

### 0.2 非目标

- **不做 URL 迁移**：不生成旧 `.html` 重定向桩、不改托管、不做 301、不维护别名表；接受 Zola 目录式 URL（`/en/a/abduction/`）与大小写／下划线保留。
- **不做中英文比较阅读**（2026-12-03 用户裁定）：主题不提供对照面板，`extra.pair` 不注入、不迁移 `BilingualCompare.vue`／`bili-paragraph.ts`。
- 不改 `zh/`、`en/`、`html/` 的任何内容；不重译、不补译、不改勘误。
- 不更换 GitHub Pages；不改站点信息架构与视觉体例（主题移植属实现，不是改版）。
- 不删除 `.vitepress/`，直到全量 parity 通过。
- 不做 Pagefind 之外的搜索后端；不引入数据库或服务端。

### 0.3 验收判据

| 目标 | 判据（二值／可复核） |
| ---- | ---- |
| 暂存 | `stager --repo . --out <tmp>/content` 输出 `pages=4333`、`unresolved=0`；源树 `git status` 无改动 |
| 全量构建 | `zola --root <tmp> build` 退出 0；`find public -name '*.html' \| wc -l ≥ 4333`；墙钟 ≤ 120 s；峰值 RSS ≤ 1.5 GB（`tasklist` 采样，方法见试点报告） |
| 链接 | `zola check` 站内错误 0；2,848 条正文链接逐条有归属（改写／确证代码段／登记例外），未登记遗留 0 |
| 版式 | 三件试金石（`en/w/weyl.md`、`zh/h/habermas.md`、`en/a/abduction.md`）的标题、上下标、脚注、公式、参考文献与 VitePress 产物逐节对照无缺项 |
| 运行时 | 产物无 SPA bundle；主题 JS（MathJax／页脚）单页 gzip ≤ 50 KB；无 `metadata.*.js`、无 `hashmap.json` |
| 搜索 | Pagefind 中文分词可用；10 个中文术语召回人工判定通过；4,335 页索引 ≤ 240 s（试点 140.6 s） |
| 工程 | `cargo clippy -- -D warnings` 通过；无 `unsafe`；CI 无 VitePress／npm；Bun 仅用于编排与 Pagefind；Zola 与 Pagefind 版本、校验和入库 |

### 0.4 作废条件

- 全量构建 > 5 min，或峰值 RSS > 2 GB，且无合理解释与改进路径。
- 链接改写后仍有未登记的死链，或锚点在大规模抽样中失配（标题 ID 变化导致深链失效）。
- 迁移提交触及 `zh/`、`en/`、`html/` 内容，或手改暂存产物。
- Zola 版本未钉死，或升级到未评估的 Tera v2 破坏性版本。
- 用户改判 URL 政策，要求保留旧 `.html`（本规格的非目标被推翻）。

### 0.5 约束与代价

- Zola 0.23 是破坏性版本（Tera v2、短代码改组件），主题生态滞后；本项目自建模板，影响可控，但必须钉 0.23.6。
- Zola 无增量构建；全量 15.7–21.5 s 可接受，dev 反馈以 `zola serve` 全量重建为准。
- 暂存器是新增维护面；试点脚本不是生产件，T001 必须换成 AST 级实现。
- URL 变更由用户明确接受；外部引用、书签、搜索引擎旧链接的损失由本项目承担，不在本规格内补救。
- Pagefind 约 5.3 min 的索引时间不会被 Zola 消除；它将成为 CI 的新关键路径，搜索任务单独设预算。
- 对照功能撤销意味着 `specs/038`（双语对照）不再迁移，其历史正本保留但不再作为本规格目标。

### 0.6 适用规范基线

- `rules/08` §10（≥3 件试金石、回源定性、替换条件）；ADR-0039。
- `rules/05`（构建、CI、抓取失败显式化）；ADR-0055（内容仓／构建壳分工）。
- ADR-0062（`html/` 冻结）、ADR-0012（单一事实源）、ADR-0023（根目录白名单）。
- 无直接适用的 ISO／国标条款；本规格不涉及标准符合性声明。

## 1 决策

| 项 | 决定 | 理由 |
| ---- | ---- | ---- |
| 生成器 | Zola 0.23.6 | Rust 单二进制；零 JS；4,333 页 15.7–21.5 s／730 MiB；Tera 足够表达现有配置逻辑 |
| 暂存器 | Rust（std-only 试点 → `pulldown-cmark` 生产件） | 与 `sep-core` 同栈；把 36 KB `config.mts` 的逻辑收敛为可测试构建器 |
| 搜索 | Pagefind 扩展版（不启用 Zola 原生） | 预编译 0.23.6 不支持 `zh` 索引；英文 4,333 页为 17 MB 单文件 JSON；Pagefind 按语言/页分块 |
| 对照 | **不做** | 2026-12-03 用户裁定；主题只做单语阅读版式 |
| 路径 | `slugify.paths = "safe"` | 默认 `on` 会把 `_` 与 `-` 归一，已实测路径碰撞；`safe` 保留原文件名 |
| 正文模板 | `skip_content_templating = ["**/*.md"]` | 数学 `{{\cal P}}` 被 Tera 误判；本项目正文不需要 Tera 变量 |
| 锚点 | `slugify.anchors = "safe"` + 显式 `{#id}` 固化 | 默认 `on` 把中文标题转拼音；`safe` 也不等于 VitePress slug，需逐页固化 |
| URL | 不做迁移 | 用户明示；旧 `.html` 不保留 |
| 编排 | Bun + `package.json` scripts | 用户 2026-12-03 指示优先 Bun；Zola/Rust 仍是实际渲染 |

## 2 架构

```text
zh/、en/、baseline/entries.json、zh/SUMMARY.md
        │
        ▼  sep-site（Rust，生产件）
        │  1. 暂存：硬链接/复制正文，注入 title/template/lang/version pin/updated
        │  2. 链接：相对 .md → @/，锚点 → 显式 id
        │  3. 目录：由 SUMMARY 生成卷/章 _index.md 或 nav.json
        ▼
   zola build（0.23.6）
        ▼
   pagefind（扩展版，中文分词）
        ▼
      dist/ → GitHub Pages
```

### 2.1 主题仓（2026-12-03 已建）

- 主题独立仓 `taophilosophy/zola-sep`：主题-only、BSD-2-Clause，**已公开**（2026-12-03 建仓并启用 Pages 演示 `https://taophilosophy.github.io/zola-sep/`）。
- 结构对齐 VitePress（顶部导航、左栏目录、右页内 TOC），配色按 SEP；品牌“SEP CN 主题”。
- 内容仓以 git submodule 钉 tag（`themes/zola-sep`），不复制主题文件、不跟 `main`。
- 主题只消费 front matter 与 Zola section 树，不读 `zh/`、`en/`、`baseline/`、`SUMMARY.md`；数据由 stager 注入。
- 详见 `results/theme-repo-plan-2026-12-03.md`。

构建壳（`taophilosophy.github.io`）的契约要改：不再 `bun --bun x vitepress`，改为调用钉版的 `zola` 与 `pagefind` 二进制；内容仓仍不声明依赖，二进制版本与校验和由壳或 `DEPENDENCIES.md` 记录。此变更走 ADR-0055 的修订，不在本规格内直接改壳。

## 3 试点结果（摘要）

| 指标 | VitePress（现状） | Zola 试点 |
| ---- | ---- | ---- |
| 页面 | 4,326 | 4,333 暂存，4,335 HTML |
| 单进程构建 | 约 20 min | 15.7–21.5 s |
| 分片 CI | 6 min 21 s | 单作业 15.7–21.5 s + 暂存 5.6–6.2 s |
| 峰值内存 | 约 8 GB | 约 730 MiB |
| 每页 JS | 约 940 KB 原始 | 0（主题另计） |
| 产物 JS | 单分片 90 MB | 0 |
| Pagefind | 约 5.3 min | 140.6 s／146 MB |
| 端到端 | 6 min 21 s（分片 CI） | 约 162 s |

两个已踩的坑：`paths` 碰撞（`leibniz_equivalence` vs `leibniz-equivalence`）与正文 `{{` 被 Tera 解释。详见 `results/pilot-2026-12-03.md`。

## 4 任务

| 任务 | 内容 | 验收 |
| ---- | ---- | ---- |
| T001 | 暂存器生产化：`pulldown-cmark` AST；从 SUMMARY 生成卷/章 `_index.md` 或 nav 数据；注入 version pin／`updated`；硬链接资源 | 4,333 页 0 解析失败；源树无改动；`cargo clippy -D warnings` 绿 |
| T002 | 链接与锚点：2,848 条正文链接逐条归属；2 条差异定性；标题显式 `{#id}` 固化；`zola check` 接管死链门禁 | 未登记遗留 0；三件试金石深链全通；`zola check` 站内错误 0 |
| T003 | 主题仓 `zola-sep` + 移植：tokens CSS、页眉页脚、版本钉、脚注编号与文末顺序、MathJax 4.1.3 离线、代码高亮 | 三件试金石与 VitePress 逐节对照无缺项；单页 CSS gzip ≤ 50 KB |
| T004 | 搜索：Pagefind 扩展版；中文分词；按语言分片并行；排除导航区；召回测试 | 10 个中文术语召回通过；索引耗时与体积入账；预算 ≤ 240 s，端到端 ≤ 4 min |
| T005 | 门禁与 CI：构建预算、死链、搜索 smoke、无 VitePress/npm、产物体积、Pages 工作流 | 单作业 CI 绿；超预算即红；`git grep` 无 bun 构建依赖 |
| T006 | 构建壳契约：ADR-0055 修订；Zola／Pagefind 二进制钉版与校验和；子模块同步 | 壳仓按新契约构建成功；回滚路径可用 |
| T007 | 全量 parity 与回滚：VitePress 并行保留；全量逐节抽样；切换与回滚演练 | 全量抽样通过；回滚 ≤ 10 min；用户批准后才删 VitePress |

## 5 风险

1. **锚点失配**：Zola 的 slug 规则与 VitePress 不同，中文尤甚；必须在 T002 用显式 id 固化，不能靠 `safe` 碰运气。
2. **Pagefind 成为新瓶颈**：渲染从 20 min 降到 15.7–21.5 s，但索引仍占端到端约 87%（试点 140.6 s）；若不做并行/裁剪，CI 收益会被吞掉。
3. **暂存器复杂度**：链接、脚注、上下标、代码段、资源路径都在一层里；试点用简化扫描，生产件必须 AST 化并加黄金样本。
4. **Zola 0.23 生态滞后**：Tera v2 与短代码移除；主题/插件不可直接复用，需自建模板。
5. **URL 断裂**：用户已接受；但仍应在切换公告与 sitemap 中显式说明，避免把“旧链接 404”误判为站点故障。
6. **孤儿页面**：不生成 section 时 4,327 页 orphan；T001 必须补卷/章索引，否则没有导航与“上一卷/下一卷”。

## 6 与既有规格的边界

- **070**：管 Rust 工程与工具链；本规格管站点栈。生产暂存器最终应落在 `sep-core` 或 `script/`（ADR-0023 根目录白名单），不长期留在 `specs/`。
- **037**：VitePress 主题的历史正本；本规格沿用其配色/版式结论做 Zola 移植。
- **038**：双语对照的历史正本；**本规格不再迁移对照**（用户裁定），038 结论保留但退出本规格范围。
- **005**：翻译战役；本规格不触碰译文与任务状态。

## 7 批准与下一步

本规格待用户批准后，按 T001→T007 顺序执行；每完成一个任务即跑对应验收并更新 `results/`。批准前只保留试点、主题仓与规格，不改 `.vitepress/`、不改构建壳、不提交站点切换。

本轮已完成：规格、Rust 构建器试点、主题仓 `zola-sep` 发布、主站 Zola 切换与上线、VitePress 退役、Pagefind 双语索引、CI 单作业部署。未完成（待批准或待排期）：锚点显式 ID 固化、`lastUpdated`、littlefoot 脚注气泡、字体自托管；详见 `results/zola-hardening-2026-12-03.md`。

## 2026-12-04 多语言迁移与版面修订

用户裁定：不管 URL、启用 Zola 原生多语言、默认中文；第 5 节增强项全部批准；`.vitepress` 删除；脚注与字体自托管；MathJax、字体、littlefoot 归主题仓。

- **多语言**：`default_language = "zh"` + `[languages.en]`；内容按 `<page>.md` / `<page>.en.md` 组织；zh 在站点根，en 在 `/en/`；旧 `/zh/…` 由构建器写入 `aliases` 保留跳转。顶层 `title`/`description` 与 `[languages.zh]` 冲突，故只在语言表内声明。
- **URL 固定**：构建器为每个页面写 `path`，不依赖 Zola 的 slug 规则；文件名中的 `.` 在多语言下会被误判为语言码，构建器统一替换为 `-`。
- **GitBook 兼容**：`README.md` → section 首页，`SUMMARY.md` 只作顺序来源，`assets/` → 静态目录；不引入非 GitBook 约定。
- **版面修订**：删除页顶横幅；作者取 `baseline/entries.json` 的 `authors`，按“名 姓”显示；日期按语言本地化（`Sep 15, 2023` → `2023年9月15日`）；SHA-256 移到文末 colophon；新增“在 GitHub 编辑此页”（`extra.edit_base` + `extra.source`）；顶栏品牌改为“斯坦福哲学百科全书”。
- **资源归属**：MathJax（1.8 MB）、LXGW WenKai Screen（97 子集，5.1 MB）、littlefoot 进入主题 `static/`；内容仓 `public/` 只留 favicon/logo。
- **门禁**：CI 增加 `zola check --skip-external-links`；本地首轮 4,332 页 / 59 sections，0 错误，18.5 s。
- **未做**：Pagefind 按语言并行——CLI 无分语言并行参数，索引仍为单次全量（约 110–160 s）。如需缩短，只能按 `--glob` 分片后合并，收益不抵复杂度。

## 2026-12-04 版面修订（第二轮）

用户裁定：正文主体 75%；顶栏品牌居左侧 TOC、语言与夜间模式居右侧 TOC；搜索栏位置与行为对齐 VitePress；正文底部补上一条／下一条与 GitHub 编辑位置；`译自 SEP 英文原文` 指向本站英文词条；`最后更新` 改“翻译项目最后更新”；作者、译自、首发、实质修订置顶排序；逐项列出未复刻行为。

- **宽度**：沿用 037 的 `min(75vw, 1200px)` 与 `layout-max-width: 100%`；1500px 以下左右栏收窄 224/200px；≤960px 满宽。1920 起命中 1200px 封顶，1280 时正文 960＝75vw。
- **顶栏**：三栏栅格与正文同宽；搜索按钮起于左栏末端＋10% 主栏宽；右侧语言／深浅色／GitHub 居右栏中线；搜索按钮与弹窗按 VitePress 形态重写。
- **题区与文末**：`entry-meta` 按“作者 → 译自（本站英文词条）→ 首发 → 实质修订”排列；`doc-footer` 对齐 `VPDocFooter`，编辑此页在左、翻译项目最后更新在右；上一篇／下一篇用 Zola 官方 `page.lower`／`page.higher`。
- **搜索**：Pagefind `lang` 过滤、分区页卡片清单 `data-pagefind-ignore`、结果 ↑↓/Home/End/Enter、查询保持、桌面 900px／移动整屏。
- **验收**：4,333 页构建 20.6–37.2 s；`zola check` 0 错误；Pagefind 2,465 页有正文可索引／752,975 词／2 个语言 filter 值／164–173 s；11 个视口无横向溢出；搜索中英文隔离与键盘导航实测通过。
- **未复刻清单**：见 `results/layout-vitepress-parity-2026-12-04.md` §4（侧栏折叠、移动端页内 TOC、导航下拉、front matter 开关、容器／Badge、代码块增强、外链图标、回到顶部、OG meta、SPA 导航等）。

## 2026-12-05 版面按 FreeBSD-ask 重定与 VitePress 行为复刻

用户指令：“我未裁定 1200px 封顶。按 FreeBSD-ask 存储库 `.vitepress` 文件夹中的配置来”，并“继续 1、2、3、5、6、7、9、10、11、12、15 复刻”；同时下发全局要求（复核 Zola 官方文档与最佳实践、避免 hack、回顾复核既往所有做法、学其他 Zola 文档站并复用、必须联网探索）。上节“75vw＋1200px 封顶”**就此作废**。

- **宽度**：照抄 FreeBSD-ask `.vitepress/theme/custom.css` 的纯 rem 制——侧栏 17rem／≥1200px 18rem／≥1440px `clamp(18rem, 15vw, 22rem)`；正文列 `min(68rem, 100%)`；版心 90rem／≥1920px 110rem／≥2560px 130rem；右栏 ≥1280px、可见宽 14rem；≥1440px 侧栏列与版心同源推导（`(100%−版心)/2 + 侧栏宽`）。实测 1920／2560 正文 1088px＝68rem，8 档视口无横向溢出。
- **Zola 原生优先**：`[markdown] external_links_class`（外链图标，纯 CSS mask）、`[markdown] github_alerts`（提示块）、`[extra]` 页面开关（对齐 VitePress front matter）、Tera v2 组件（`badge`／`image`／`figure`／导航／侧栏／大纲）、原生 `<details>`＋`<dialog>`＋`inert`（导航下拉、大纲下拉、导航屏）、`get_image_metadata`（图片宽高）、`data-pagefind-ignore`（标题锚点不入搜索）。仅侧栏折叠记忆与搜索弹窗保留少量 JS。
- **行为**：侧栏分组折叠＋`sessionStorage` 记忆；窄屏本地导航条（目录按钮、本页大纲下拉、回到顶部）；导航 `items` 下拉与 <768px 导航屏；导航当前项精确高亮；搜索详细列表／“词条 › 小节”面包屑／↑↓ 与 Mac `Ctrl+P/N`；OG/Twitter meta（VitePress 本身不生成，见结果文档 §3）。
- **既往缺陷修复**：英文页侧栏误取默认语言节（`get_section` 需带 `lang`，组件需声明 `@lang`）；分区自身页不展开子项；标题锚点 `#` 污染搜索结果；`content-visibility` 致长词条页大纲高亮错位（已移除）；删除 CSS 隐藏正文 H1 的兜底（`mu-lu-s` 分区 H1 恢复显示）；主题仓行尾归一为 LF（补 `.gitattributes`）；主题 CI 失效的演示路径修正并加 `zola check`。
- **验收**：`zola build` 4,325 页／58 sections 41 s（早前快照 4,333／59，差异来自内容仓在途改动）；`zola check --skip-external-links` 0 错误；Pagefind 2,456 页（zh 37／en 2,419，早前快照 2,465／705,492 词）；真实站交互 14/14、演示站 15/15（CDP，脚本见 `bin/verify-*.mjs`）。证据：`results/parity-2026-12-05.md`、`results/parity-site/`、`results/parity-demo/`。
- **未做/限制**：不解析 `:::`（需预处理器）；无隐式图注（alpha.21 亦无）；组件仅限启用内容模板的页面；词条源 YAML 开关未透传；搜索首查受大词条片段体积影响（已限并发、渐进渲染）。

## 2026-12-06 用户缺陷清单修复（主题 0.3.3＋构建器）

用户逐项报告：① 移动端顶栏品牌长题截断；② 英文页首发／修订重复显示；③ 中英文题区元信息字号不一、带斜体；④ 移动端本页目录过窄；⑤ 移动端打开导航屏后顶部发白、失去色带；⑥.5 英文页 `References（引用注释）` 为中文，且文献应回到 References 下。另要求排查其他缺陷。

- **题区统一（构建器）**：暂存时剥离开头的英文 `**First published …**`、中文 `> *首次发表于…*` 与英文作者斜体行；作者／译自／首发／修订只由题区渲染一次。主题把 `.sep-entry-source`、`.sep-entry-pubinfo`、`.sep-meta-label` 统一为 `0.9rem`（`1em`），去掉 `font-style: italic`。
- **References 阅读形态（构建器）**：英文标题 `References（引用注释）`→`References`，中文 `参考文献（引用注释）`→`参考文献`；删除“原文参考文献已转为脚注引用”转换说明；文末非 `note-*` 的 `[^key]:` 定义移到标题下成悬挂缩进列表，文内对应 `[^key]` 一并移除（作者-年份仍在正文）；`note-*` 真脚注保留。英文另清 `Notes（原文脚注）`→`Notes` 与补充材料页中文来源块。源文件未改。
- **窄屏版式（主题）**：品牌文本在 `<48rem` 允许换行（三行封顶，320px 实测完整显示“斯坦福哲学百科全书”）；本地导航条成为定位上下文，“本页目录”面板在 `<60rem` 铺满整条（390px 实测 343px，原 107px），`≥60rem` 改为右侧 20rem。
- **导航屏色带（主题）**：`.sep-nav-screen` 背景顶部保留 `--sep-band` 4rem 色带，浅色主题下打开导航屏不再白字落纸色背景。
- **英文界面清理**：主题按钮的 aria/title 改由 `data-label-light`／`data-label-dark` 按语言注入；脚注回链 aria 取 `body[data-footnote-back]`；新增翻译键 `theme_to_light`、`theme_to_dark`、`footnote_back`。
- **顺带修复**：① 顶栏快捷键提示与搜索弹窗底部提示共用 `.sep-search-keys`，`48–60rem` 弹窗规则把顶栏快捷键重新显示并溢出（768px 实测）；顶栏改用 `.sep-search-shortcut`。② littlefoot 从未初始化：Zola 0.23 脚注链接是绝对 URL，选择器 `a[href^="#"]` 恒空；改为从 URL hash 取定义 id，并清掉 Zola 原生空脚注区与重复回链；1280px 实测 24 个脚注气泡生效。
- **验收**：构建器 `cargo test` 6 项、`cargo clippy -D warnings` 绿；`zola build` 4,325 页／58 sections，`zola check --skip-external-links` 0 错误；暂存产物中英文 `References（引用注释）`、`Notes（原文脚注）`、转换说明均 0 残留，1870 个英文页有文献列表且非 `note-*` 标记 0 残留；390／768／1024／1280 与 320px 截图核对。
- **未做**：英文页品牌仍为站点中文名（全局 `extra.brand`，本次未改）；根 404 仍为中文（Zola 单语言 404，英文用户落到根页）。

## 2026-12-06 三层分离、双语 404 与主题全量复核（主题 0.4.x）

用户指令：① 首页与分类目录内容起点高度不同；② 增加“原版中文目录”入口；③ 主题、Zola 配置、SEP 站点配置两两分离（高内聚低耦合）；④ 英文页顶栏品牌仍为中文；⑤ 根 404 仍为中文；⑥ 修订主题与部署 CI 的 hack，Zola 安装改用 `taiki-e/install-action`；⑦ 不计成本复核 Zola 源码/文档与主流主题，逐项判定复用内建/最佳实践/hack，实证关键假设并落改；⑧ 源码与注释不再出现旧栈名称。

- **主题（zola-sep 0.4.0–0.4.1）**：站点身份改由站点根 `sep-site.toml` 经 `load_data` 读取（品牌/副标题/导航/仓库/编辑/OG，本地化表）；界面文案随主题交付 `i18n/zh.toml`、`i18n/en.toml`（各 57 键），站点可整份覆盖，`zola.toml` 不再需要 `[translations]`；品牌链接按 `lang` 回对应首页；根 404 静态列出全部配置语言；CSS/JS/MathJax/littlefoot 加 `cachebust`；深浅色只在用户切换时持久化；题区镜像/译文判断与作者分隔、版次格式入 i18n；标题去重；大纲位置计算与底部判定修正；首页 <80rem 恢复本地导航条，与分类目录起点一致。
- **壳仓**：`zola.toml` 只留引擎与语言配置；新增 `sep-site.toml`；构建器删除 `SiteConfig` 与 `--site`（恢复纯内容职责），并修正首页标题取锚点前的问题；部署工作流 Zola 安装改 `taiki-e/install-action`（`zola@0.23.6`），全部 action 按 SHA 钉；源码/注释/`.gitignore` 清除 `VitePress`／`Vue` 字样。
- **复核证据**：`results/theme-audit-2026-12-06.md`（假设实证、25 项实现点判定、**15 个主流 Zola 主题对照（12 个源码级细读）**、采纳/不采纳清单、保留项与剩余风险）。
- **验收**：主题演示 12 页／6 sections、`zola check` 0 错误；壳仓 `bun run build` 4,329 页／58 sections、`unresolved=0`、`zola check` 0 错误；Pagefind 2 语言／2,458 页／831,040 词／104.7–191.9 s（两次实测）；首页与分类目录起点 390/768/1024 为 144/164/164、1280/1920 为 112；英文品牌链 `/en/`；404 同时含中文“页面不存在”与英文“Page not found”；`trans(`、shortcodes、sass 文件计数均为 0；Pages 重放部署 run 47660981252 成功，线上 `verify-site.mjs` 14/14（搜索、导航、脚注、窄屏）。
- **保留**：Pagefind（中文分词）、MathJax、littlefoot 渐进增强、双语 404（平台约束）、OG/Twitter；`NOTICE` 许可归属与 `CHANGELOG` 历史记录保留旧栈名称（非源码/注释）。

## 2026-12-07 顶栏基线、英文参考文献气泡与返回原文

用户报告：① 顶栏“首页”（2 字）与“分类目录”（4 字）高度不一；② 英文原文的参考文献看不到气泡；③ 参考文献处没有返回原文。用户同时指示 Related Entries 一线不再处理（该线由并行提交 `c17712550`／ADR-0122 收尾，本节不涉）。

- **顶栏基线（主题 0.4.2，`8c904d6`）**：根因是 `base.css` 的正文列表规则
  `li + li { margin-top: .25em }` 外溢到 `.sep-topnav-list`，第二项起下移 4px。
  Chrome CDP 实测修前“首页”元素 top=2、其余 top=4，文本 top 24.5／26.5；
  给 `.sep-topnav-list > li` 显式 `margin: 0` 后，1280px 四项 top=0、文本 top 22.5 全一致。
- **英文参考文献气泡（壳仓 builder）**：`transform_references` 此前把英文
  `[^key]` 标记与定义一并删除、只留 References 列表，故没有可激活的脚注引用。
  现英文保留标记与定义（Zola 渲染脚注 → `footnotes.js` → littlefoot 气泡），
  References 列表照旧保留；中文维持文献回列（不提供气泡）。
- **返回原文（主题 0.4.2，`720e58b`）**：`footnotes.js` 不再覆盖 Zola 原引用 id
  `fr-<key>-<n>`；References 列表条目由 builder 追加 `data-key` 占位链接，脚本运行时
  解析为 `#fr-<key>-1`；气泡回链指向另插的 `fnref` 锚点，避开 littlefoot 按引用 id
  剥离回链的规则，气泡内 `↩` 得以保留。列表回链不在 Markdown 里写死锚点，
  `zola build` 的链接检查器不再把自生成脚注 id 判为缺失。
- **验收**：`en/a/abduction` 本地构建实测——77 个脚注引用、65 个 littlefoot 按钮；
  点击按钮弹出文献气泡且含 `↩`；点击气泡 `↩` 后 hash=`#fnref:1`、滚动至引用处
  （scrollY 3472、目标 top 80）；点击 References 列表 `↩` 后 hash=`#fr-achinstein-2001-1`、
  目标进入视口。builder `cargo test` 7 项绿；`zola build` 4,329 页、0 错误。
- **未做**：中文译文的参考文献仍无气泡（按本次范围只改英文）；气泡触发沿用小脚注
  数字上标，未做“作者-年份”整段可点。

## 2026-12-07 已译中文条目渲染复核

用户指令：“复核已经翻译的中文条目的样式渲染情况”。

- **范围**：`zh/` 下 25 个有实质正文的文件——11 个 `state=done` 词条（habermas、
  environmental-aesthetics、action、imprecise-probabilities、newton-principia、
  logic-preference、axiom-choice、digital-art、logic-dynamic、japanese-aesthetics、
  kokugaku-school）、6 个 japanese-aesthetics 补充材料、6 个“关于”页、方法论 README。
- **方法**：本地 `bun run build:content` + `zola build`（本地 base URL）；Chrome CDP
  在 1280 与 390 两档量测结构/样式（字数、标题、表格溢出、图片、上下标、MathJax、
  脚注按钮、目录、横向溢出、字体与行高、标记泄漏）；代表性页面截图人工核对。
- **通过项**：25 个文件全部无横向溢出、表格无横向溢出、图片（japanese-aesthetics 33 张等）
  无 404、脚注气泡可用且回链 aria 为“返回正文”、目录与侧栏高亮正常、无 `[^`／“原文脚注”
  等标记泄漏；正文 16.32px／行高 29.7px，中文字体 LXGW WenKai Screen 生效。
- **发现并修复的渲染缺陷（构建器）**：
  1. `transform_segment` 不识数学区，把公式里的 `^{}`／`_{}` 转成 `<sup>`／`<sub>`，
     破坏 MathJax 输入（如 axiom-choice 表格 `${^{1}\unicode{x2044}_{2}}$`）。改为
     `$…$`、`$$…$$`、`\(…\)`、`\[…\]` 内原样透传（`math_mode_tests` 3 项）。
  2. pulldown-cmark 仍会把公式里的 `_`、`*`、`[` 当强调／链接，拆坏公式。新增
     `wrap_math`：只对含敏感字符的公式插入 `sep-math` 容器，并把敏感字符转成数字
     实体（浏览器解码后 MathJax 读到原字符）；fenced code 与行内代码不碰。
  3. `\unicode{xNNNN}` 依赖 MathJax unicode 扩展，单文件 `tex-svg.js` 未带该扩展。
     `replace_unicode_macros` 在暂存层把 4 处码位（U+2040／U+2044，3 个文件）直接
     换成字符；主题侧撤销无效的 `packages` 配置（`ee48a90`）。
- **验收**：builder `cargo test` 13 项绿；`zola build` 4,329 页 0 错误。渲染后残留 `$`
  统计：imprecise-probabilities 8→0、axiom-choice 28→0、logic-dynamic 46→2；剩余 1 处为
  上游原文的跨公式未闭合大括号（`\(V(\Delta\alpha) = \{x: \) … \}`，见 `html/logic-dynamic`），
  属 SEP 写法，不在渲染层改。英文抽验 3 页（AIXI 49 式、belief-merging 239 式、
  newton 65 式）无残留、无溢出、气泡正常。
- **观察项（非渲染缺陷，未改）**：中文段落 `text-indent: 0`（主题采用段间距式 Web 体例）；
  habermas 中文正文首句与题区“首发”信息重复（内容层）；补充材料标题为
  `japanese-aesthetics — ryoanji（补充材料）`（标题语言混杂，属内容层）。
