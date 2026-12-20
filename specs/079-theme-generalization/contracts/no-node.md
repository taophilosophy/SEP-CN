# Node/Bun 边界契约（构建部署与测试均禁；2026-12-20 修订）

* 正本：`specs/079-theme-generalization/spec.md`
* 用户指令（2026-12-08）：`去 bun nodejs`
* 用户裁定（2026-12-09）：`对于问题2测试允许bun`
* 2026-12-20（ADR-0130／081，用户全部批准）：壳仓浏览器 QA 改用主题 Rust `sepctl browser`；站点侧亦不再使用 Bun/Playwright
* 状态：冻结（2026-12-20 修订）

## 1 边界

以下**必须**不依赖 Node.js/Bun/npm/npx：

1. 主题包使用者：`zola build` 即可；不需要 JS 包管理器。
2. 主题仓自身：构建、检查、fixtures、快照、产物审计、Pages 部署。
3. 壳仓（`taophilosophy.github.io`）：构建器、Zola、Pagefind、产物预算、站内链接检查、部署。

**测试面**（2026-12-20 起撤销 2026-12-09 的 Bun 测试例外）：

4. 浏览器 QA 由主题仓 Rust `sepctl browser`（`--features browser`）执行；壳仓与主题仓均不再引入 Bun + Playwright + `@axe-core/playwright`（2026-12-09 的测试例外对两个仓均撤销）。

## 2 允许的运行时

| 运行时 | 用途 | 约束 |
| ---- | ---- | ---- |
| Zola 0.23.6 | 站点构建 | 二进制钉版；`min_version` 一致 |
| Rust stable | 构建器、审计器 | `Cargo.lock` 入库；`cargo deny`；禁 `unsafe` |
| Pagefind 1.6（extended） | 静态搜索索引 | 独立二进制＋`.sha256` 校验 |
| bash | 维护脚本 | 仅主题/壳仓维护 |

**构建/部署禁止**：`node`、`npm`、`npx`、`bun`、`yarn`、`pnpm`、`deno`、`vite`、`webpack`（含测试面）。

## 3 防回潮检查

CI 静态检查（排除测试面）：

```sh
git grep -nE '(^|[^A-Za-z])(bun|npm|npx|yarn|pnpm|deno)[[:space:]]+(run|install|exec|x|ci)' \
  -- ':!*.md' ':!docs/**' ':!specs/**' ':!tests/**'
```

期望输出为空。另查两个工作流不得有 Node/Bun 安装步骤；`package.json`、`bun.lock`、`tests/quality/` 与 Playwright 配置不得存在。

```sh
git grep -nE 'setup-bun|oven-sh/setup-bun|actions/setup-node' -- '.github/workflows'
```

期望为空。

## 4 迁移对应

| 现状 | 处置 |
| ---- | ---- |
| `tools/nav-fragment.mjs` | 删除；构建器直出 `toc.doc.<key>.json` |
| `tools/metrics.mjs` | 删除；`sepctl site-metrics`（阈值读 `tests/site-budgets.toml`） |
| `tools/linkcheck.py` | 删除；`sepctl linkcheck` |
| `bun run build` | 删除；构建链为 `cargo run`（builder）+ `zola` + `pagefind` + `sepctl` |
| `bun install --frozen-lockfile` | 删除（2026-12-20）；`package.json`/`bun.lock` 不保留 |
| `setup-bun` | 全仓删除（部署与质量工作流） |
| `tests/quality/*.mjs` | 删除；壳仓 QA 改主题 `sepctl browser`（Rust） |
| `vercel-*.mjs` | 删除；Vercel 若需要另立文档，不进主链 |
| `static/js/*.js`（运行时） | **保留**：浏览器端原生 ES 模块 |

## 5 例外与批准

- 浏览器端运行时 JS 不属于本契约的"Node/Bun 依赖"，不受限。
- 测试类工具限主题 Rust 套件 `sepctl browser`（`--features browser`）；不得使用 Bun/Playwright/node_modules。
- 构建/部署如需引入 Node 类工具，须走 ADR 并限定在 `tools/` 维护侧、产物入库、
  使用者零依赖；默认拒绝。
- 本契约不追溯否定历史提交；但新增与修改必须遵守。
