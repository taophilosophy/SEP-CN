# Node/Bun 边界契约（构建部署禁、测试允许）

* 正本：`specs/079-theme-generalization/spec.md`
* 用户指令（2026-12-08）：`去 bun nodejs`
* 用户裁定（2026-12-09）：`对于问题2测试允许bun`
* 状态：冻结（2026-12-09 修订）

## 1 边界

以下**必须**不依赖 Node.js/Bun/npm/npx：

1. 主题包使用者：`zola build` 即可；不需要 JS 包管理器。
2. 主题仓自身：构建、检查、fixtures、快照、产物审计、Pages 部署。
3. 壳仓（`taophilosophy.github.io`）：构建器、Zola、Pagefind、产物预算、站内链接检查、部署。

**测试例外**（用户 2026-12-09 裁定）：

4. 浏览器 QA **允许** Bun + Playwright + `@axe-core/playwright`；只出现在
   `tests/` 与 `.github/workflows/quality.yml`，不进入构建与部署路径。

## 2 允许的运行时

| 运行时 | 用途 | 约束 |
| ---- | ---- | ---- |
| Zola 0.23.6 | 站点构建 | 二进制钉版；`min_version` 一致 |
| Rust stable | 构建器、审计器 | `Cargo.lock` 入库；`cargo deny`；禁 `unsafe` |
| Pagefind 1.6（extended） | 静态搜索索引 | 独立二进制＋`.sha256` 校验 |
| Python 3.11+ | 维护侧校验、产物预算（`metrics.py`） | 标准库优先；不进入使用者运行时 |
| bash | 维护脚本 | 仅主题维护 |
| **Bun + Playwright（仅测试）** | 浏览器 QA、axe 无障碍 | 只允许 `tests/` 与 `quality.yml`；不得成为构建依赖 |

**构建/部署禁止**：`node`、`npm`、`npx`、`bun`、`yarn`、`pnpm`、`deno`、`vite`、`webpack`。

## 3 防回潮检查

CI 静态检查（排除测试面）：

```sh
git grep -nE '(^|[^A-Za-z])(bun|npm|npx|yarn|pnpm|deno)[[:space:]]+(run|install|exec|x|ci)' \
  -- ':!*.md' ':!docs/**' ':!specs/**' ':!tests/**' ':!.github/workflows/quality.yml'
```

期望输出为空。另查部署工作流不得有 Node/Bun 安装步骤：

```sh
git grep -nE 'setup-bun|oven-sh/setup-bun|actions/setup-node' -- '.github/workflows' \
  ':!.github/workflows/quality.yml'
```

期望为空。`package.json` 与 `bun.lock` **允许存在**，但只能承载测试依赖
（Playwright/axe/Pagefind 二进制）；新增任何构建依赖即违反本契约。`node_modules` 不入库。

## 4 迁移对应

| 现状 | 处置 |
| ---- | ---- |
| `tools/nav-fragment.mjs` | 删除；构建器直出 `toc.doc.<key>.json` |
| `tools/metrics.mjs` | 删除；`tools/metrics.py`（Python 标准库） |
| `tools/linkcheck.py` | 保留（Python，维护侧） |
| `bun run build` | 删除；构建链为 `cargo run` + `zola` + `pagefind` + `python3 tools/metrics.py` |
| `bun install --frozen-lockfile` | 仅保留在 `quality.yml` |
| `setup-bun` | 部署链删除；`quality.yml` 保留 |
| `tests/quality/*.mjs` | **保留**（测试允许 Bun） |
| `vercel-*.mjs` | 删除；Vercel 若需要另立文档，不进主链 |
| `static/js/*.js`（运行时） | **保留**：浏览器端原生 ES 模块 |

## 5 例外与批准

- 浏览器端运行时 JS 不属于本契约的"Node/Bun 依赖"，不受限。
- 测试类工具不受限，但只能出现在 `tests/` 与 `quality.yml`。
- 构建/部署如需引入 Node 类工具，须走 ADR 并限定在 `tools/` 维护侧、产物入库、
  使用者零依赖；默认拒绝。
- 本契约不追溯否定历史提交；但新增与修改必须遵守。
