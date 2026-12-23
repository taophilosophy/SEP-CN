# VitePress 退役记录（2026-12-03）

## 回滚点

- 内容仓 tag：`vitepress-final-2026-12-03`（`.vitepress/` 删除前最后状态）。
- 构建壳 tag：`vitepress-shell-final-2026-12-03`（分片 VitePress `deploy.yml` 最后状态）。
- 回滚：`git checkout vitepress-final-2026-12-03 -- .vitepress`，壳仓检出对应 tag 并恢复旧 `deploy.yml`。

## 迁移映射

| VitePress 件 | Zola 对应物 | 状态 |
| ---- | ---- | ---- |
| `.vitepress/config.mts`（36 KB） | 壳仓 `zola.toml` + `builder/src/main.rs`（SUMMARY 权重、front matter、版本钉） | 已迁 |
| `.vitepress/theme/`（Vue 组件、`vp-*` CSS） | `taophilosophy/zola-sep`（Tera + 原生 ES 模块 + SEP tokens） | 已迁 |
| `.vitepress/prepare-assets.mjs`（MathJax 复制） | `docs/public/mathjax/tex-svg.js` 入库；builder 复制 `public/ → static/` | 已迁 |
| `.vitepress/prepare-gitstamps.mjs`（页脚时间戳） | 未迁：版本钉已含首发/修订日期；`lastUpdated` 页脚时间待补 | 缺口 |
| `.vitepress/merge-shards.mjs`、`dist-*` | 无：Zola 单次全量构建 15–25 s，不再分片 | 退役 |
| `.vitepress/math-plugin.mjs`（公式哨兵） | `skip_content_templating = ["**/*.md"]` + MathJax | 部分迁；Markdown 对 `_`/`*` 的吞噬需逐页抽样 |
| `.vitepress/config.build-check.mts`、`math-plugin.test.mjs` | 无对应；由 `zola build` + `zola check` 取代 | 退役 |
| `.vitepress/theme/components/BilingualCompare.vue`、`bili-paragraph.ts` | **不做**（2026-12-03 用户裁定） | 撤销 |
| `public/`（favicon、logo、mathjax） | 保留为唯一静态源；builder 复制到 `static/` | 复用 |

## 站点约定

- URL：`/zh/…`、`/en/…`，词条目录式（`/zh/a/abduction/`）；旧 `.html` 不迁移。
- 搜索：Pagefind 1.6.0，`data-pagefind-body` 限定正文；`<html lang>` 按 `extra.lang`，线上索引 en 2,418 / zh 1,975 页。
- 主题：`themes/zola-sep` 子模块钉提交；主题不读 `zh/`、`en/`、`baseline/`。
- 构建：`bun install` → `bun run build`（Rust builder → Zola → Pagefind）；壳仓单作业部署，约 3–4 min。

## 残留引用

- **活动配置已清零**：`AGENTS.md`、`CONTRIBUTING.md`、`CITATION.cff`、`NOTICE`、`rules/01`、`rules/05/site.md`、`rules/09`、`rules/README.md`、`.github/**`、`.gitignore`、`tools/check_junk.py` 不再引用 `.vitepress`。
- **历史记录保留**：`specs/**`、`journal/**`、历史 ADR 中的 VitePress 记述按“只追加”原则保留，不回改；它们是历史凭证，不是构建路径。
- `public/` 未改名为 `static/`：Zola 的 `static/` 由 builder 生成，若把 `public/` 直接改名会丢失“内容仓持静态源”的分层；现方案保留 `public/` 并在构建期复制，符合“复用现有 public”的要求。
