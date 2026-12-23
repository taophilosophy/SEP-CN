# 081 验收记录（2026-12-20）

## 主题仓（`zola-sep`，2.1.0；最终提交 `dbb7e28`）

- `cargo test --locked --manifest-path tools/Cargo.toml`：全部通过（sepctl-core 117 项、sepctl 单元/集成、fixtures 等）。
- `sepctl gates --leg linux --run --except browser`：跑 15 条，失败 0 条（build / check-links / check-site / snapshot / i18n / fixtures / jsonld / lock / audit / theme-contract / budgets / install-check / docs / vendor-pins / no-legacy-scripts）。
- `sepctl i18n`：`i18n 校验通过：51 个核心键 + 10 个预设键，模板引用 59 个`（核心不再含 SEP/演示/语言名键）。
- `sepctl theme-contract`：`主题契约通过：31 个模板，25 个键，23 个默认值，README 26 个键`（E09/E10/E11 启用）。
- `sepctl check-site site.toml`：通过（3 个顶层导航项）；旧 `sep-site.toml` 作为兼容回退保留在模板与测试夹具。
- `cargo fmt --manifest-path tools/Cargo.toml --all -- --check` 与 `cargo clippy --locked --manifest-path tools/Cargo.toml --all-targets -- -D warnings -D unsafe_code`：绿。
- `zola build`（演示站）：20 页 / 9 sections，通过。

## 部署壳（`taophilosophy.github.io`）

- 主题子模块快进 `dbb7e28`（初版 `a11d512`）。
- `cargo test --locked --manifest-path builder/Cargo.toml`：47 单元 + 7 安全测试全通过（含 `[build]` 解析与 TOC `extra_entries` 单测；`site_tools` 已删除）。
- 全量构建：`sep-site-builder --site site.toml` → `pages=4862 sections=58 unresolved=0`；`zola build --minify` → `4862 pages (0 orphan), 58 sections`（65.4s）。
- `public/a/abduction/index.html`：`ScholarlyArticle` 1 次，`sep-entry-authors/meta/pubinfo/source` 均出现（A1 回归恢复）。
- 英文 TOC 渲染：`public/en/a/abduction/index.html` 出现 `Pages not in the catalog`，无“未列入目录的页面”；`content/toc.doc.a.en.json` 含 `"key": "extra_entries"`、无中文字面量。
- `sepctl check-site site.toml`：通过。
- `sepctl eager-first-image public`：327 个页面更新（共 7392 页）。
- `sepctl smoke public --cases tests/deploy-smoke.toml`：2 条用例通过（含 `ScholarlyArticle`、分类目录面板、`sep-nav` 与英文 `<em>insolubilia</em>`）。
- `zola check --skip-external-links`：通过（4862 页，58 sections）。
- `sepctl linkcheck public --ignore tools/linkcheck-ignore.txt`：`pages=7392 links=876552 broken=0 ignored=29`。
- `sepctl site-metrics --public public --theme themes/zola-sep --budgets tests/site-budgets.toml`：budget=ok（原 `sep-site-tools metrics`；阈值已数据化到 `tests/site-budgets.toml`；壳仓 `site_tools.rs` 与 bin 已删除）。
- 工作流去 Bun/Playwright：`package.json`、`bun.lock`、`tests/quality/*` 删除；`quality.yml` 只用 Zola/Rust/Pagefind + 主题 `sepctl browser --features browser --axe ... --allowlist ...`；deploy 用 `site.toml`、`sepctl eager-first-image/smoke/linkcheck`、数据化 `--budgets`。

## 说明

- 主题浏览器门禁 `browser` 在 Linux CI 腿通过；本机以 `--preflight` 验证 Chrome 可用。
- 主题仓 `site.toml`/`sep-site.toml` 1.x 回退由 `sepctl/tests/site.rs` + fixtures 覆盖；推送后 CI 已复跑通过。

## 推送后 CI 复验（2026-12-20）

- 首次推送暴露并修复三处：deploy 的 sync 作业在 push 时因无子模块指针变化而失败（现只判 `docs themes/zola-sep` 指针并空变更跳过）；quality 的 `--fail-on` 取值字面量拼写错误（改取主题接受的 `serious`）；站点 `zola.toml` 缺 `[markdown.highlighting]` 导致 `giallo-light.css`/`giallo-dark.css` 404（补配置后首页网络与 log 失败清零）。另在主题 browser 摘要中增加网络/日志失败明细输出，便于 CI 诊断。
- 最终三仓 CI：主题仓 `build`/`Pages`/`CodeQL` 均 success（run 50589136122、50589136000、50589135119）；部署壳 `quality` 7m54s success（run 50590977936）、站点部署 11m40s success（run 50590977724，`linkcheck broken=0 ignored=29`、`smoke 通过：2 条用例`、`budget=ok`）、CodeQL success（50590977399）。
- 说明：deploy build 的 en 镜像 G29 残留扫描按既有裁定 `continue-on-error: true` 只报告，故其步骤退出码 1 不阻断工作流；工作流整体结论为 success。

## 结论

A1–A12 全部落盘并验收：A9 的 `eager-first-image`、`linkcheck` 与 `site-metrics`（HTML p95 等站点内容级指标，阈值读 `tests/site-budgets.toml`）均已迁入主题 `sepctl`，壳仓 `builder/src/bin/site_tools.rs` 与 `sep-site-tools` bin 已删除；部署链、质量链与 CodeQL 的最终 CI 均绿。
