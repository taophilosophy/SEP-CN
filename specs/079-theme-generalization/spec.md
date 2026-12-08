# 079 — 主题通用化：核心＋预设＋按卷 TOC（2026-12-08）

* 编号：`specs/079-theme-generalization`；立项日期：2026-12-08；**状态**：执行中（用户 2026-12-08 全部批准，含子代理滚动批准）
* 承办：主会话（ADR-0034 主代理单干；本轮子代理获用户明示批准，仅限只读调研）
* 上位：项目宪法（`.specify/memory/constitution.md`）、`rules/` 与其 ADR；072 主题与构建壳分层（ADR-0055）
* 正本契约：`contracts/toc.md`、`contracts/site.md`、`contracts/no-node.md`
* 范围收窄留痕：GitBook 结构导入与 Handbook 演示已放弃（同日第二次裁定），见 §0.1 引文与 ADR-0123

## 0 方向声明（rules/08 §1）

### 0.1 用户指令

> 复核主题及其实际应用（taophilosophy.github.io）学习其他 zola 主题及其实际部署，分析目前的主题结构，设计一套去耦合，高内聚，使主题既默认兼容 SEP-CN 项目（SEP 等特有内容通过选项触发且单独存放（执行行业规范标准））、又兼容 gitbook 结构文档（通过显式指定一个或多个 summary 文件生成目录及其侧边栏？以 freebsd-ask/handbook 为例进行 page 部署测试部署到主题所在 page），也兼容其他通用文档（手动编排目录或学习其他的主题方法）。对以上方案进行评估分析，给出你的建议，必须充分联网学习，不计成本，力求符合主题规范，行业规范，安全规范、开源标准。最终目的：使主题具有通用性、去耦合、部署简单、安全、避免 hack 尽量、去 bun nodejs。

补充裁定（2026-12-08，本轮）：

> 全部批准，并落地到既有 github.io 部署（SEP 壳）。批准多个子代理滚动。

> gitbook 兼容语法不做，仅兼容 markdown（github 语法）。

> 放弃兼容 gitbook 结构为目标，含 handbook 部署也放弃，其他有益的仍继续。

### 0.2 意图复述

把 `taophilosophy/zola-sep` 从“SEP-CN 专属阅读站主题”改造成**通用 Zola 文档主题**：核心零 SEP 语义，SEP 词条能力以预设形式选项触发且代码单独存放；SEP-CN 与通用文档共用一套导航数据契约（TOC v1）；**不做 GitBook 结构导入，也不部署 Handbook 演示**；构建、部署、QA 全链路去除 Bun/Node；主题仓上线 generic／manual／sep-cn 三套 Pages 演示。

### 0.3 目标

1. **导航数据契约 v1**：`toc.doc.<key>[.<lang>].json` 优先、`toc.json` 通用、旧 `sidebar.json` 与片段回退兼容；主题服务端直出，删除 `nav-fragment.mjs` 抽取 HTML 片段的做法。
2. **主题去耦合**：核心 `templates/` 不含 SEP 词条语义；`presets/sep-cn/` 承载作者/版次/pubinfo/JSON-LD/SEP 文案；`[extra.sep].preset` 触发，未触发时产物零 SEP 标记。
3. **按卷 TOC 直出**：站点构建器（SEP-CN 为壳仓 builder）为每个顶层卷写 `toc.doc.<key>.json`，主题服务端直出；不提供通用 SUMMARY 导入器。
4. **三种模式**：A 零数据（section 树＋weight）；B 手写 `toc.json`；C SUMMARY 导入。三类均以同一渲染器出侧栏。
5. **部署**：主题仓新增 GitHub Pages 工作流，演示 generic／manual-toc／sep-cn；壳仓部署链去 Bun/Node，保留 Zola＋Rust＋Pagefind。
6. **标准与安全**：Zola 画廊材料、WCAG 2.2 AA、SemVer／Keep a Changelog／REUSE／OpenSSF 检查项、CSP/SRI、不可信内容 fail-closed、供应链钉版与证明。

### 0.4 非目标

1. **不做 GitBook 结构导入**：不提供 SUMMARY 转换器，不解析 `LANGS.md`、`GLOSSARY.md`、`book.json`、`::: tip`、`{% code %}`、插件；不部署 Handbook 或任何 GitBook 项目演示。
2. 不 fork Zola，不在渲染期解析 Markdown/SUMMARY（`load_data` 不支持 Markdown）。
3. 不把预设做成第二个主题（Zola 只支持单 `theme` 字符串）。
4. 不重命名 `[extra.sep]`／`sep-*` 类名（稳定前缀，非内容耦合）；4.0 若品牌需要再议。
5. 不默认启用分析、CDN、远程字体、远程 MathJax、Pagefind。
6. 不在本轮删除主题 `static/fonts`、`static/mathjax`（3.0 资产包阶段处理），避免打断 SEP-CN 生产。
7. 不改 `docs/`（SEP-CN 内容仓）任何正文、译文、登记册与 `html/`。

### 0.5 验收判据（rules/08 §4，二值可执行）

1. **通用模式**：`zola build` 于 `content/generic`（无 TOC 数据）成功，产物无 `sep-entry-authors`／`sep-entry-pubinfo`／`ScholarlyArticle`。
2. **手写模式**：`toc.json` 的分组顺序、外链、折叠在产物中原样出现；`zola check` 0 内部错误。
3. **按卷模式**：两个顶层卷同站构建，`/a/` 与 `/b/` 各自侧栏 `data-key` 前缀正确、互不串卷；`toc.doc.a.json` 与 `toc.doc.b.json` 均被消费。
4. **SEP-CN 生产**：壳仓构建后每个顶层卷有 `toc.doc.<letter>.json`；当前卷侧栏完整、其余卷为卷级条目；`nav-fragment.mjs` 不再运行；`zola check` 0 错误。
5. **预设开关**：`preset = "sep-cn"` 时作者/版次/pubinfo/JSON-LD/citation meta 出现；置空时以上字符串计数 0（同一 fixture 两次构建 diff 只含预期差异）。
6. **去 Bun/Node**：主题仓与壳仓 `git grep -nE 'bun (run|install)|npm |npx |node ' -- ':!*.md' ':!docs/**'` 为 0；壳仓部署工作流无 `setup-bun`、无 `bun install`、无 `bun run`。
7. **主题仓 Pages**：`https://taophilosophy.github.io/zola-sep/` 可访问；`/generic/`、`/manual/`、`/demo/` 均 200；Pagefind 索引存在且中文检索可用。
8. **产物审计**：`cargo run --manifest-path tools/audit/Cargo.toml -- public --expect-integrity` 0 错误。
9. **契约漂移**：壳仓重建后 `toc.doc.*.json` 与 SUMMARY 顺序一致；手改 JSON 未重生成即由校验脚本判红。
10. **标准材料**：`theme.toml` 含 `demo`；`screenshot.png` 存在且 ≤ 2000×1000；`CONTRIBUTING.md`／`CODE_OF_CONDUCT.md`／`SECURITY.md`／`GOVERNANCE.md`／`REUSE.toml` 齐备；`CHANGELOG` 采用 Keep a Changelog 六类标题。

### 0.6 作废条件（rules/08 §1）

- 若为兼容 GitBook 而引入 SUMMARY 转换器、`LANGS.md`／`:::`／`{% %}`／插件解析，则范围作废，须重审（语义层）。
- 若 TOC JSON 与 SUMMARY 不一致而 `--check` 未红，则契约漂移门作废（机检层）。
- 若 SEP-CN 生产构建出现除有意变更外的产物 diff，则预设抽离结论作废（机检层）。
- 若主题仓 Pages 构建依赖 Bun/Node，则“去 Bun/Node”结论作废（机检层）。

### 0.7 约束与代价

- 主题仓 2.x 保留全部 1.x 回退路径；3.0 才移除旧名与重资产，避免打断生产。
- 子代理仅在本轮获准且仅只读；其产出由主会话复核后才落地，ADR-0034 的写入唯一路径不变。
- 负面后果：TOC 契约新增一层数据（由各站点构建器生产）；主题仓 Pages 首次上线带来部署面。由本规格承担并留证。

### 0.8 适用规范基线（rules/08 §13）

| 规范 | 版本/状态 | 本规格用法 |
| ---- | ---- | ---- |
| Zola 主题规范 | 0.23.6；`theme.toml` 字段与画廊要求 | 主题包、演示站、README、截图 |
| GFM | GitHub 现行 | 正文唯一 Markdown 方言 |
| WCAG | 2.2（2024-12-12 Recommendation） | AA 目标与 axe 门 |
| SemVer | 2.0.0 | 版本与破坏性变更 |
| Keep a Changelog | 1.1.0 | CHANGELOG 结构 |
| REUSE | 3.3 | 许可标注 |
| OpenSSF Scorecard | main 分支 checks | Pinned-Dependencies／Token-Permissions／Security-Policy 等 |
| CSP | CSP Level 3 | meta CSP 与条件收紧 |

## 1 现状

| 仓 | 现状 | 与本规格的差距 |
| ---- | ---- | ---- |
| `zola-sep` | 1.2.0；28 模板；`[extra.sep]` 默认值集中；`sidebar.json`→`sidebar_source`→section 树三级回退；SEP 语义在 `page.html`／`entry-meta.html` 内联；无 Pages 工作流；有 Vercel `.mjs` | 缺 TOC v1、预设隔离、Pages、元数据 |
| `taophilosophy.github.io` | Rust builder 已解析 SUMMARY 生成 section/weight；`nav-fragment.mjs` 抽 HTML 片段；Bun 编排 | 需直出 TOC JSON、删片段脚本、去 Bun |
| `SEP-CN` | `zh/SUMMARY.md` 唯一目录源；072 已定分层 | 无需改动正文；仅消费新契约 |

## 2 决策摘要

1. 单仓三发布物：主题包、转换器二进制、资产包（3.0）。
2. TOC 契约 v1，按顶层 `doc_key` 选侧栏；旧路径保留回退。
3. 预设目录 `presets/sep-cn/`，`preset` 键触发，核心零 SEP 语义。
4. 不做通用 SUMMARY 转换器；TOC JSON 由各站点构建器生产。
5. 主题仓 Pages 部署五套演示；壳仓部署去 Bun。
6. 全链路标准门与安全门，见 `contracts/`。

## 3 实施顺序

P0 治理与契约（本文件＋四契约＋ADR-0123）；P1 主题 TOC v1＋预设钩子；P2 壳仓按卷 TOC 直出；P3 主题仓 Pages 五演示；P4 壳仓逐卷 TOC＋去 Bun；P5 标准与画廊材料；P6 3.0 资产包（另立）。

## 4 证据

- `results/` 记录每阶段复跑输出（构建页数、检查器输出、导入报告、Pages 验收）。
- 契约正文见 `contracts/toc.md`、`site.md`、`no-node.md`。
