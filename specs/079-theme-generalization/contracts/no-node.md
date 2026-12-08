# 零 Node/Bun 边界契约

* 正本：`specs/079-theme-generalization/spec.md`
* 用户指令（2026-12-08）：`去 bun nodejs`
* 状态：冻结（2026-12-08）

## 1 边界

以下**必须**不依赖 Node.js/Bun/npm/npx：

1. 主题包使用者：`zola build` 即可；不需要 JS 包管理器。
2. 主题仓自身：构建、检查、fixtures、快照、产物审计、转换器、Pages 部署。
3. 壳仓（`taophilosophy.github.io`）：构建器、Zola、Pagefind、产物预算、站内链接检查、部署。
4. 浏览器 QA：不得使用 Playwright／Puppeteer／Lighthouse 等 Node 工具；改用 Rust WebDriver（`fantoccini`）＋固定版本 `axe-core` 注入＋Rust 图像 diff。

## 2 允许的运行时

| 运行时 | 用途 | 约束 |
| ---- | ---- | ---- |
| Zola 0.23.6 | 站点构建 | 二进制钉版；`min_version` 一致 |
| Rust stable | 构建器、转换器、审计器、QA | `Cargo.lock` 入库；`cargo deny`；禁 `unsafe` |
| Pagefind 1.6（extended） | 静态搜索索引 | 独立二进制＋`.sha256` 校验；不禁用 |
| Python 3.11+ | 仅维护侧校验（`check-site.py` 等） | 标准库优先；不得进入使用者运行时 |
| bash | 维护脚本 | 仅主题维护；不得成为使用者依赖 |

**禁止**：`node`、`npm`、`npx`、`bun`、`yarn`、`pnpm`、`deno`、`vite`、`webpack`、`playwright`、`puppeteer`、`lighthouse`。

## 3 防回潮检查

CI 必须包含静态检查：

```sh
git grep -nE '(^|[^A-Za-z])(bun|npm|npx|yarn|pnpm|deno)[[:space:]]+(run|install|exec|x|ci)' -- ':!*.md' ':!docs/**' ':!specs/**'
```

期望输出为空（退出码 1 即红）。另查：

```sh
git grep -nE 'setup-bun|oven-sh/setup-bun|actions/setup-node' -- '.github/**'
```

期望为空。`package.json`／`bun.lock`／`package-lock.json`／`pnpm-lock.yaml`／`yarn.lock`／`node_modules` 不得出现在跟踪文件；出现即红（主题仓与壳仓）。

## 4 迁移对应

| 现状 | 替代 |
| ---- | ---- |
| `tools/nav-fragment.mjs` | 构建器直出 `toc.doc.<key>.json` |
| `tools/metrics.mjs` | `zola-sep-audit budget`（Rust） |
| `tools/linkcheck.py` | `zola check`＋`zola-sep-audit links`（Rust） |
| `bun run build` | `cargo xtask build` 或直接命令序列 |
| `bun install --frozen-lockfile` | 删除；无 JS 依赖 |
| `setup-bun` | 删除；Zola/Rust/Pagefind 安装动作按 SHA 钉 |
| `tests/quality/*.mjs` | `zola-sep-qa`（Rust） |
| `vercel-install.mjs`／`vercel-build.mjs` | 删除；Vercel 若需要，用 Docker 镜像或构建脚本文档化，不进主链 |
| `static/js/*.js`（运行时） | **保留**：浏览器端原生 ES 模块，不是构建依赖 |

## 5 例外与批准

- 浏览器端运行时 JS 不属于本契约的“Node/Bun 依赖”，不受限。
- 若未来必须引入 Node 类工具（例如某个上游资产只能由 npm 构建），须走 ADR 并限定在 `tools/` 维护侧、产物入库、使用者零依赖；默认拒绝。
- 本契约不追溯否定历史提交；但新增与修改必须遵守。
