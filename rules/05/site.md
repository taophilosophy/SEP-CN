# 站点运行（本地预演）

阅读站已切到 Zola。构建入口在壳仓 `taophilosophy.github.io`（`docs/` 为指向本仓的子模块，ADR-0055）；本仓只提供内容、`public/` 静态源与主题所需数据，不持有站点构建依赖。

* **构建链**：Rust 构建器 `docs → content/ + static/` → `zola build → public/` → Pagefind 索引。主题 `themes/zola-sep` 是壳仓子模块，钉提交，不在本仓复制。
* **命令**（在壳仓根）：`git submodule update --init --recursive`；构建依次为 `cargo run --locked --release --manifest-path builder/Cargo.toml --bin sep-site-builder -- --docs docs --out content --static static --site site.toml` → `zola build --minify` → `pagefind --site public`（部署链另跑 `sepctl eager-first-image`、`sepctl site-metrics`、`sepctl smoke` 与 `sepctl linkcheck`）；本地预览 `zola serve`（需 Zola 0.23.6 在 `PATH`）。浏览器 QA 用主题 Rust `sepctl browser --features browser`，不用 Bun/Playwright。
* **页面范围**：构建器只暂存 `zh/`、`en/`、根 `README.md` 与 `public/`；`rules/`、`specs/`、`tools/`、`tasks/` 等治理目录天然不进站点。新增内容目录时须确认构建器会暂存，新增治理目录无需再补 `srcExclude`。
* **静态源**：`public/` 只放站点自有静态物（`favicon.ico`、`logo.svg`），构建器复制到 `static/` 后由 Zola 发布。MathJax、中文字体、littlefoot 等主题级资源归 `taophilosophy/zola-sep` 的 `static/`，不在本仓复制。
* **阅读形态转换（构建器，不改源文件）**：`en/`、`zh/` 是工作稿；构建器暂存时剥离正文开头重复的首发／修订／作者行，英文页去掉转换器注记（`References（引用注释）`→`References`、`Notes（原文脚注）`→`Notes`、补充材料页的中文来源块），并把文末 `[^key]:` 文献定义移到 `References`／`参考文献` 标题下成表；`note-*` 真脚注保持脚注。源文件与 `html/` 冻结不受影响。
* **URL**：`/zh/…`、`/en/…`，词条为目录式 URL（如 `/zh/a/abduction/`）；旧 `.html` 不迁移（072 裁定）。
* **部署前渲染残留扫描（073-C1／G29）**：壳仓 `deploy.yml` 的 build job 在 `zola build` 与站内链接／锚点检查之后跑两步：① 中文成品硬门——`cargo run --locked -q -p sep-core -- check render-artifacts --dir "$GITHUB_WORKSPACE/public" --exclude en --exclude zh`（默认语言中文，根级 `index.html`、`404.html` 与各字母目录一并覆盖；裸 `**`、字面 `[^`、`](` 残留、`@@M` 哨兵命中即红，失败不进 Pages 产物）；② `public/en` 镜像另跑 `check render-artifacts --dir "$GITHUB_WORKSPACE/public/en"`，`continue-on-error: true` 仅报告不阻断（2026-12-06 用户裁定）。原 `render-artifact-audit.yml` 已按 ADR-0107 废除，不恢复。
* **回滚点**：VitePress 最后状态见 tag `vitepress-final-2026-12-03`；`.vitepress/` 已删除，不再恢复为日常构建路径。
