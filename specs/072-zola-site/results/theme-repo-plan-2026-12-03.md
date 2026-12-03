# zola-sep 主题仓建议（2026-12-03）

## 0 结论

1. **独立仓是对的**：`taophilosophy/zola-sep`，主题-only；内容仓只留配置、数据与装配，主题仓只管呈现。按 ADR-0055 的分层，这是把“主题层”从内容仓彻底拆出去。
2. **不要搬 VitePress 主题**：现有 `.vitepress/theme` 是 Vue 组件 + `vp-*` DOM + `--vp-*` 令牌，直接搬会把 VitePress 的耦合带进 Zola。应做 clean-room：复用 SEP 配色、版式规格与行为契约，重写 Tera + 语义 HTML + CSS + 原生 ES 模块。
3. **先冻数据契约，再写主题**：主题只消费 front matter 与 Zola section 树，不读 `zh/`、`en/`、`baseline/`、`SUMMARY.md`；否则主题不可复用，也违反单一事实源。
4. **公开仓从私有起步**：先建私有仓，v0.1.0 的 CI、许可、NOTICE、免责声明、演示页全绿后再转公开；避免半成品公开后被引用。
5. **原生搜索不进生产**：预编译 Zola 0.23.6 直接拒绝 `zh` 索引（实测报错）；英文 4,333 页是 17 MB 单文件 JSON（gzip 1.7 MB）。保留 Pagefind 的分块索引与中文分词。

## 1 为什么独立仓

- **版本化**：主题按 semver 打 tag，内容仓用 git submodule 钉死；主题升级与内容迁移解耦。
- **复用**：同一主题可服务 SEP-CN 主站、卷册子站、演示站；不必在每个站复制模板。
- **CI 边界**：主题仓跑 Zola 0.23.6 + Pagefind 的最小演示；内容仓跑 4,333 页真实构建。两边失败互不掩盖。
- **许可边界**：主题代码 BSD-2-Clause；SEP 正文 CC BY-NC-SA 4.0；字体 OFL；三者不能混在一个 LICENSE 里。
- **职责边界**：内容仓的 stager 负责 `SUMMARY → section`、版本钉、`pair`、`lang`；主题只负责“拿到这些字段怎么排”。

## 2 仓结构

```text
zola-sep/
├─ theme.toml                 # name/description/license/homepage/minimum_version
├─ templates/
│  ├─ base.html
│  ├─ index.html
│  ├─ section.html
│  ├─ page.html
│  ├─ 404.html
│  └─ partials/
│     ├─ head.html
│     ├─ header.html
│     ├─ nav.html             # section 树 / 卷章导航
│     ├─ toc.html
│     ├─ entry-meta.html      # 作者、pubinfo、题区横幅
│     ├─ version-pin.html     # 版本钉
│     └─ footer.html
├─ static/
│  ├─ css/
│  │  ├─ tokens.css           # 唯一色板/字号/间距来源
│  │  ├─ base.css
│  │  ├─ layout.css
│  │  ├─ components.css
│  │  ├─ compare.css
│  │  └─ print.css
│  └─ js/
│     ├─ compare.js           # 双语对照（无框架）
│     ├─ math.js              # MathJax 按需加载与重排
│     ├─ footnotes.js
│     └─ search.js            # Pagefind UI 按需加载
├─ content/                   # 3–5 页演示，不放 SEP 正文
├─ screenshots/
├─ .github/workflows/ci.yml
├─ README.md
├─ LICENSE                    # BSD-2-Clause
├─ NOTICE
└─ CHANGELOG.md
```

不引入 Node 构建链：`compare.js`／`search.js` 用原生 ES 模块，CSS 直接写；`zola build` 即主题构建。若以后要 TypeScript，只在开发期编译并提交产物，不让内容仓依赖 Node。

## 3 数据契约（主题的唯一输入）

| 字段 | 来源 | 主题用途 |
| ---- | ---- | ---- |
| `title` | stager 从 H1／front matter 提取 | `<title>`、页头、目录 |
| `extra.lang` | stager 按 `en/`／`zh/` 注入 | `<html lang>`、字体与标点策略、搜索语言 |
| `extra.pair` | stager 按同名文件配对 | 双语对照按钮与 `data-pair-url` |
| `extra.source` | stager 注入源相对路径 | 页脚来源、调试 |
| `extra.version` | `baseline/entries.json` → stager | 版本钉（首发布、实质修订、存档版、SHA-256、sourceUrl） |
| `extra.authors` | 源条目作者 | 题区作者行 |
| `extra.pubinfo` | 源条目 pubinfo | 题区斜体 pubinfo |
| section 树 | `zh/SUMMARY.md` → stager 生成 `_index.md` | 卷/章导航、上下卷、面包屑 |

**禁止**：主题模板直接 `load_data` 读内容仓的 `baseline/`、`zh/SUMMARY.md`、`terms` 等文件；这些数据必须由 stager 注入。这样主题才能独立发布。

## 4 设计令牌（SEP 配色与版式）

以 `specs/037-vitepress-sep-theme/results/sep-style.css` 的实测为基准，落到 `tokens.css`：

| 令牌 | 亮色 | 暗色 | 用途 |
| ---- | ---- | ---- | ---- |
| `--sep-cardinal` | `#8C1515` | `#E08D8B` | 品牌带、链接、强调 |
| `--sep-cardinal-deep` | `#4A0D0D` | `#4A0D0D` | 页顶渐变暗端 |
| `--sep-paper` | `#F2ECE8` | `#171210` | 页面底色 |
| `--sep-paper-raised` | `#F9F5F3` | `#1E1815` | 页脚、代码块 |
| `--sep-paper-soft` | `#EDEBE9` | `#262019` | 题区横幅 |
| `--sep-ink` | `#1A1A1A` | `#F1ECE8` | 正文 |
| `--sep-ink-muted` | `#505050` | `#B8ADA6` | 次级文字 |
| `--sep-hairline` | `#D8D8D8` | `#3A2F2A` | 发丝线、边框 |

版式要点：

- 页顶 `linear-gradient(180deg, var(--sep-cardinal) 0%, var(--sep-paper) 340px) no-repeat fixed`；暗色同结构。
- 题区：`--sep-paper-soft` 居中横幅、方角、细边、轻投影；标题下作者行 + 斜体 pubinfo + 发丝线。
- 页脚：菜单分栏 + 版本钉 + 版权行；暗色同布局。
- 字体：拉丁 `Source Sans 3`（OFL），中文 `LXGW WenKai Screen`（OFL），代码 `LXGW WenKai Mono`；主题**默认不打包字体**，README 给可选 `@font-face` 与子集说明，避免仓体积。
- 长正文：`content-visibility: auto` + `contain-intrinsic-size: auto 120px`（沿用现有移动端优化）。
- 对比度：cardinal `#8C1515` 于 parchment `#F2ECE8` 上的小字对比度需实测 ≥ 4.5:1；暗色用 `#E08D8B` 提亮。
- 打印：去渐变、去导航、脚注与参考文献完整展开。

## 5 功能模块

| 模块 | 实现 | 契约 |
| ---- | ---- | ---- |
| 页面/章节 | `page.html`／`section.html` | `page.content`、`section.pages`、`section.subsections` |
| 卷章导航 | `partials/nav.html` | 只依赖 section 树；当前 section 高亮 |
| 题区/元信息 | `entry-meta.html` | `extra.authors`、`extra.pubinfo` |
| 版本钉 | `version-pin.html` | `extra.version.*`；`en` 镜像显示“原文镜像” |
| 脚注 | `footnotes.js` + CSS | 保留现有编号与文末顺序；锚点 `fn-*` |
| 数学 | `math.js` | MathJax 4.1.3 离线；仅在含 `.math-tex` 的页面加载；对照面板重排 |
| 双语对照 | `compare.js` | `data-pair-url`、`data-lang`；三布局、localStorage、URL 参数、滚动同步、`en-` id 前缀 |
| 搜索 | `search.js` | Pagefind 扩展版；按需加载 `/pagefind/pagefind.js`；中文分词 |
| 404 | `404.html` | 站内搜索入口 + 返回目录 |

`compare.js` 是最大工作量，建议单独一个文件、单独一套黄金样本（`en/a/abduction`、`zh/h/habermas`、`en/w/weyl`），不要把逻辑塞进模板。

## 6 许可、品牌与免责声明

- **代码**：BSD-2-Clause（与 SEP-CN 主仓一致）。
- **字体**：OFL-1.1，随字体包分发；主题仓不打包时在 README 给来源与许可见 `OFL.txt`。
- **演示内容**：最多 3–5 段自写占位文本，不放 SEP 正文；如放，必须 CC BY-NC-SA 4.0 并注明来源。
- **品牌**：`zola-sep` 是“非官方主题”，README 首段写明 “Unofficial Zola theme for the SEP-CN bilingual reading site; not affiliated with Stanford University or the Stanford Encyclopedia of Philosophy.” 不使用 SEP 徽标、不复制 SEP 官网图片。
- **NOTICE**：列 Pagefind（MIT）、MathJax（Apache-2.0）、字体（OFL）与 SEP 正文许可边界。

## 7 版本与消费

- `theme.toml`：`minimum_version = "0.23.6"`；主题版本 semver。
- 内容仓：`themes/zola-sep` 作为 git submodule，钉 tag（如 `v0.1.0`），不跟 `main`。
- `zola.toml`：`theme = "zola-sep"`；主题配置放 `[extra.sep]`。
- CI 校验：子模块 commit 必须是 tag 指向的 commit；主题仓 tag 附带 `CHANGELOG` 条目。
- 主题升级流程：主题仓发版 → 内容仓单独 PR 更新 submodule → 三件试金石回归 → 合并。

## 8 实施顺序

| 阶段 | 内容 | 门 |
| ---- | ---- | ---- |
| P0 | 私有仓 + `theme.toml` + tokens + base/page/section + 演示 3 页 | `zola build` 绿；截图 |
| P1 | 冻结数据契约（与 T001/T002 对齐） | 契约表评审通过；主题不读内容仓文件 |
| P2 | T003 主题移植：题区、页脚、版本钉、脚注、数学、打印 | 三件试金石逐节对照 |
| P3 | T004 双语对照 + T005 搜索 | 31 篇译文回归；中文召回 |
| P4 | `v1.0.0` → 转公开 → 内容仓钉 tag | 全量 parity；回滚演练 |

P0 可与 T001/T002 并行，但 P2 必须等契约冻结；不要先写死模板再回头改数据。

## 9 原生搜索实测（回答“原生搜索无法支撑？”）

| 测试 | 结果 |
| ---- | ---- |
| Zola 0.23.6 预编译 + `default_language = "zh"` + `build_search_index = true` | **构建失败**：`Tried to build search index for language zh which is not supported` |
| 改为 `default_language = "en"`，4,333 页 | 构建 15.4 s；`search_index.en.json` **16,984,007 B（17 MB；gzip 1.7 MB）** |
| Pagefind 1.6 Extended，4,335 页双语 | 140.6 s；索引 146 MB，但按语言/页分块，首次搜索只取所需片段 |

结论：

- **中文／双语生产态：不能靠原生搜索**。预编译二进制不支持 `zh`；要支持必须自行 `cargo build --features indexing-zh`（官方文档称约 +5 MB 字典），且索引仍是单文件、按语言整体加载。
- **英文单语小站：可以跑**。17 MB 单文件（gzip 1.7 MB）不是不能用，但移动端首次搜索要解析整份 JSON，且没有分块/按需加载；4,333 页已在边缘。
- **架构不匹配**：Zola 搜索以 `[languages]` 为单位；本站是 `en/`、`zh/` 两棵树 + `extra.lang` 单默认语言，要用原生搜索得先把内容改造成 Zola 多语言结构，代价高于收益。
- **决定**：生产保留 Pagefind；`build_search_index = false`。主题的 `search.js` 只接 Pagefind，不接 elasticlunr。

## 10 建仓命令（待批准）

建议先私有：

```sh
gh repo create taophilosophy/zola-sep --private \
  --description "Unofficial Zola theme for the SEP-CN bilingual reading site" \
  --homepage "https://taophilosophy.github.io"
```

P0 通过后再转公开：

```sh
gh repo edit taophilosophy/zola-sep --visibility public --accept-visibility-change-consequences
```

当前 `gh` 登录为 `ykla`，token 含 `repo`／`read:org`，未见 `admin:org`；能否在组织下建仓取决于组织成员权限。若 `gh repo create` 被拒，先在个人账号建同名仓再转移，或让组织 owner 建空仓后推。
