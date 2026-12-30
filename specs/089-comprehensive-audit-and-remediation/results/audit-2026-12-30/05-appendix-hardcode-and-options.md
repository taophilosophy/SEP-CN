# 05 附录：站点逐条处置速查表与硬编码／上收清单


| 编号 | 严重度 | 处置状态 | 处置说明 |
| --- | --- | --- | --- |
| SD-01 | 高 | 已修复并线上验证 | `525474d`（2026-12-30）：Contact/Policy 改指 `taophilosophy/taophilosophy.github.io` 自身；线上 200 实测内容正确。 |
| SD-02 | 高 | 已修复并线上验证 | `525474d`：`upload-pages-artifact` 加 `include-hidden-files: true` ＋点文件白名单断言；线上 `/.well-known/security.txt` 实测 HTTP 200 `text/plain`。 |
| SD-03 | 中 | 已部分修复＋整改中 | 根域已由壳站 CI 覆盖（`525474d`）；主题侧 `static/` 两份 security.txt 已由 Z3 在分支删除（待合并发版）。 |
| SD-04 | 中 | 已修复并验证＋整改中 | `zola.toml` 补 `ignored_static`（壳仓 `525474d`）拦截站点 static 的 115 个 TOC JSON；主题词典移出 `static/` 由 Z3 实施中。 |
| SD-05 | 中 | 已修复并部署 | `525474d` 在壳仓 `zola.toml` 补 `data_attr_position = "pre"`。 |
| SD-06 | 中 | 整改中（主题） | 根因 Zola 内建模板非 section alternate 用全局 base_url＋主题 `atom.xml:16` 照抄；Z3 修 `templates/atom.xml` 按语言生成 alternate。 |
| SD-07 | 中 | 整改中（主题与 builder） | builder 少给空分区开 feed（Z1）；主题 `atom.xml` 补合法 `<updated>` 与 `base.html` 自动发现跳过空 feed（Z3）。 |
| SD-08 | 低 | 已修复（注释）＋整改中 | 壳仓 feed 注释已由 `525474d` 订正；21 个空分区 feed 与自动发现逻辑随 Z1/Z3 收口。 |
| SD-09 | 高 | 核实非缺陷（已纠错） | “有变即退出窗口”为文档化设计（run 52637389912 48s 轮询发现变更后 20m45s 内完成质量门＋部署），并非 6 小时空窗故障。 |
| SD-10 | 高 | 已修复并沙盒验证 | `525474d` 将 `pin_to_main` 改为 `pin_to_upstream`：无本地 main 建跟踪分支；force-push 分叉保持工作树在新 origin/main 并告警不切回旧 main。本地三场景沙盒通过。 |
| SD-11 | 中 | 部分缓解/后续建议 | `quality.yml` push 去重已落地（`525474d`）；URL/分支读 `.gitmodules` 列为后续建议（固定单上游为本项目明确契约）。 |
| SD-12 | 中 | 已缓解＋后续建议 | `525474d` 使 `quality.yml` push 忽略 main（消除 push 重复 quality_gate），缓存限受信 main push；浏览器多次 `--build` 合并为后续优化。 |
| SD-13 | 中 | 已修复 | `525474d`：`quality.yml` 的 `cache-enabled` 限定 `event_name == 'push' && ref == 'refs/heads/main'`。 |
| SD-14 | 低 | 设计裁定/记录 | `head_sha` 主修复已验证；Deployment.sha 记录触发 SHA 属 `deploy-pages` 平台固有语义，`build-info.json` 已核验实际部署提交。 |
| SD-15 | 低 | 已部分加固 | `525474d` 增加点文件白名单断言与部署后线上探针；英文残留扫描细则列入后续建议。 |
| SD-16 | 中 | 已修复并线上核对 | `525474d`：浏览器 QA 与 smoke 词条样本改为真实可索引页 `/a/action/`（5 条断言线上逐字命中）。 |
| SD-17 | 低 | 后续建议 | smoke 断言兼容 `--minify` 与非压缩模式属增强项，不阻断本次部署（主部署链固定 `--minify`）。 |
| SD-18 | 低 | 维持＋记录实测值 | `max_html_kb=2600`/`js_gzip_kb=35` 维持并更新实测注释（`525474d`）；压回 2500 会立即红 main，待内容拆页后回落。 |
| SD-19 | 低 | 保留有效覆盖＋主题侧修 | 壳仓站点级 `templates/internal/alias.html` 实测生效（保留）；主题级死文件与 builder 写工作树耦合由 Z3/Z1 处理。 |
| SD-20 | 中 | 本地卫生建议（不代删） | `zola.dev.toml` 未跟踪属个人本地文件，不入库不影响 CI/Pages；仅在报告给出删除/迁移建议。 |
| SD-21 | 低 | 已部分修正 | `SECURITY.md` 的 G29 钉版失实声明与点目录根因已由 `525474d` 订正。 |
| SD-22 | 低 | 部分修正＋建议 | README 部署链说明已由 `525474d` 更新；`zola serve` 抹 Pagefind 注意事项进一步补充列入文档收尾。 |
| SD-23 | 低 | 记录核实 | `builder/` 仅为本地未跟踪旧 target 缓存（0 tracked），不影响 CI；不代删个人本地文件。 |
| SD-24 | 低 | 后续小项 | 壳仓 `CODEOWNERS` 补 `templates/` 与 `pins.yml` 注释对齐可并入后续小提交。 |
| SD-25 | 中 | 整改中（builder Z1） | builder 清空 `content/`/`static/` 改按生成清单精准清理，保留 `processed_images` 与用户静态文件（Z1 分支实施）。 |
| SD-26 | 中 | 整改中＋后续建议 | Zola `lazy_async_image` 只管 Markdown 图片；正文大量原生 HTML `<img>` 懒加载与宽高补齐列入 builder/内容后续项，不阻断本轮安全收口。 |
| SD-27 | 低 | 核实大部分健康＋细节跟进 | 站点配置契约大部分健康；细节差异按源报告逐项跟进。 |

| 编号 | 位置（commit + 文件 + 行） | 硬编码内容 | 性质与后果 | 去处/建议 |
|---|---|---|---|---|
| H-01 | `0221f21b:.github/workflows/deploy.yml:227-233` | `thorndike-history-of-magic` 的 advisories URL 和 SECURITY.md URL，“书籍仓”注释 | 跨仓错误 URL，安全报告指向无关仓（线上已生效） | 改为本站/SEP-CN 真实地址；从 env 或站点配置注入 |
| H-02 | `themes/zola-sep@8161a484:static/security.txt:1-6` 与 `static/.well-known/security.txt:1-6` | `zola-sep` 演示仓 advisories/Canonical | 主题 `static/` 污染所有消费站点裸 `zola build` 产物 | 移出主题 `static/`，由主题演示部署单独生成 |
| H-03 | `themes/zola-sep@8161a484:tools/sepctl-site/src/main.rs:1617` | `const WIDE_PAGES: &[&str] = &["ren-ming-biao", "shu-yu-biao"];` | 特定词条 slug 硬编码在通用 Rust 构建器里；注释和提交说三页（人名表/术语表/作者），实测 `/authors/` 的 `layout-wide` 来自别处/模板（实测 body class 有 `layout-wide`），而源码列表只有 2 个 slug，注释与代码不一致 | 改由页面 front matter 自带 `layout = "wide"`（内容源声明页面性质），或配置键 `wide_pages` 读取 |
| H-04 | `themes/zola-sep@8161a484:tools/sepctl-site/src/main.rs:1520, 1541`；`toc_build.rs:241`；`main.rs:1522-1525` | `"mu-lu-s.md"` / `"mu-lu-s"`、`SUMMARY.md`、`baseline/catalog.json`、`alias-rulings.json` 字面量路径 | 特定文件名与内容仓目录结构硬编码在 `sepctl-site` 主流程（虽然被包在 `is_sep` 分支里，仍违反预设与通用代码分离原则） | 归入 `sep-cn` 预设模块并通过配置项 `catalog_file`/`summary_file` 声明默认值，通用 builder 核心不写死 slug |
| H-05 | `0221f21b:tools/poll-upstream.sh:40-41, 50, 72` | 默认 `SEP-CN.git`、`zola-sep` URL 和 `main` 分支字面量 | 与 `.gitmodules` 重复维护；改远端地址需改多处 | 用 `git config -f .gitmodules submodule.docs.url` / `branch` 读取（env 仍可覆盖） |
| H-06 | `0221f21b:quality.yml:134` 与 `tests/deploy-smoke.toml:10-65` | 具体词条 slug `/a/abduction/`、`/a/abelard/`、`/a/action/`、`/en/s/sophismata/`、具体日期 `"2011-03-09"` | 测试夹具硬编码本身常见且可接受（shell 测试属于本站内容），但把骨架 stub 当正文词条测（SD-16）且与 sitemap 断言注释冲突；slug 变化时 QA 静默失去覆盖 | 测试样本配置化/注释写实，选非 stub 词条测正文能力 |
| H-07 | `0221f21b:templates/internal/alias.html:2,8,11` | `<html lang="zh">`、`<title>Redirect</title>`、链接文字 `Redirect` | 语言与界面文案写死（当前 2471 个 alias 均 zh 暂未错配，未来英文 alias 会错） | 按目标 URL 或配置推导 lang，文案走主题 i18n |
| H-08 | `themes/zola-sep@8161a484:tools/sepctl/src/cmd/sitecmd.rs:408-421` | `ALIAS_TEMPLATE` 常量 HTML 与 `sitecmd.rs:237` `root.join("public")`、写站点 `templates/` | builder 直接向站点工作树写模板文件、硬编码输出目录、忽略 `static`/`content` 用户文件 | 模板改由主题/上游提供；工作目录和 `--output-dir` 参数化（SD-25） |
| H-09 | `0221f21b:zola.toml:132` 等 `[extra.sep.site.build]` | `reference_note_marker = "原文参考文献已转为脚注引用"` 等内容转换识别标记 | 内容仓正文标记字符串放在壳仓配置中，内容仓改了标记会静默漏处理（其余 `summary_title` 等是展示文案，放壳仓合理） | 内容转换识别规则随 `sep-cn` 预设或内容仓配置走，壳仓只保留展示文案 |

| 建议编号 | 当前壳仓/主题变通手段 | 位置 | 建议的主题选项 / 原生能力设计 | 优先级 |
|---|---|---|---|---|
| T-OPT-01 | `static/` 被 builder 清空重建，站点想放 `security.txt` 只能在 CI 最后 heredoc 写 `public/`，还被 `upload-pages-artifact` 默认过滤点目录坑了一次 | `deploy.yml:219-238, 260-263`；`sepctl-site/main.rs:768-771` | ① `sepctl site build` 支持 `--work-dir`（暂存 content/static 移到独立临时工作目录，绝不删站点根 `content/`/`static/`），站点根 `static/` 直接放 `static/.well-known/security.txt` 和 `static/security.txt` 即可被 Zola 原生复制；② 或构建器支持 `[extra.sep.site.security] contact / policy / expires` 配置并在暂存 `static/` 时生成 `security.txt`。CI 不再需要后写 heredoc，`upload-pages-artifact` 设 `include-hidden-files: true`（若 CI 后写） | P0 |
| T-OPT-02 | 主题 `static/security.txt` 把演示仓地址带给所有消费站 | 主题 `static/security.txt` 等 | 从主题 `static/` 移除演示站身份文件；主题 demo 的安全文件由 demo 部署脚本生成 | P0 |
| T-OPT-03 | 构建期 TOC 主写 `static/` 但主题没法通过 `theme.toml` 强制消费站的 `ignored_static`，只能每次 `zola build` 复制 115 个 JSON 再 `purge` 删一遍，裸 `zola build` 必漏 | `zola.toml:20-44`；主题 `toc_build.rs:264` | ① 构建器默认把 TOC 构建期数据写到站点根的**非 static 数据目录**（Zola `data/` 目录或工作目录内 `load_data` 可达路径），彻底绕开 `static/` 复制机制，连 `purge` 都不需要；② 过渡期在 `sepctl check-site` 强制检查站点 `zola.toml` 的 `ignored_content` 和 `ignored_static` 包含 TOC 规则；③ 主题 `sep-i18n` 词典同样迁出 `static/` | P1 |
| T-OPT-04 | 主题配置契约靠手写抄 `zola.toml`：壳仓抄漏了 `data_attr_position = "pre"`，代码块标签失效；feed 注释靠人肉对齐 | `zola.toml:58-64` vs 主题 `zola.toml:46` | 主题提供 `sepctl site init` 生成经过验证的完整基线配置 + `sepctl check-site` 在构建前校验“启用 SEP 预设时必须的 Zola 引擎键”（`data_attr_position`、`external_links_class`、`github_alerts`、`ignored_content`/`ignored_static` 等），对缺失给出明确报错而非静默降级 | P1 |
| T-OPT-05 | Feed 模板在主题，但空分区 feed、语言 feed alternate、`<updated>` 规范问题没人收口；主题与站点靠 Zola 原生 `generate_feeds` 散点开关控制 | 主题 `templates/atom.xml`；`sepctl-site/main.rs:1392` | 主题直接修 `templates/atom.xml`（非 section 的 alternate 用语言/term 根 URL；配合不生成为空 feed 消除无 `<updated>` 问题）；构建器提供 `[extra.sep.site.feed] section_feeds = true` 选项（默认按“有候选条目才生成”规则写分区 `generate_feeds`，替代现在无条件写 README 的做法），并在主题文档写清 `feed_limit`/`feed_filenames` 用法 | P1 |
| T-OPT-06 | 别名页因为 Zola 内建模板限制只能由站点根模板覆盖；`sepctl` 在构建时向站点根写模板文件 | `templates/internal/alias.html`；`sitecmd.rs:203-214, 408-439` | ① 主题升级 `ALIAS_TEMPLATE` 脚手架为 CSP 兼容（外部 JS 可选保留 hash）、语言可推导、`noindex`+`canonical` 的标准模板，并提供配置开关 `alias_redirect_js = false`（默认纯 meta refresh 兼容严格 CSP）；② 向 Zola 上游提交 PR 使 `internal/alias.html` 也可被主题覆盖，或内建支持 alias canonical/noindex（去掉各站重复模板）；③ 若目标平台是 Vercel，主题构建器可选输出 `vercel.json` 301 `redirects`（配置开关 `redirect_mode = "meta" \| "vercel-301"`） | P2 |
| T-OPT-07 | 宽版布局由 builder 写死两个 slug（`WIDE_PAGES`）写 front matter，`80vw` 写死在 CSS | `sepctl-site/main.rs:1617`；`layout.css:775-777` | 页面 front matter 直接声明 `layout = "wide"`（内容仓在对应 README/页面头部写）或站点配置 `wide_pages` 列表，删除 builder 内 slug 常量；CSS 宽度抽为 `var(--sep-wide-width, 80vw)` | P2 |
| T-OPT-08 | 正文原生 HTML 图片绕过 Zola 懒加载，靠壳仓设 `lazy_async_image` 只有部分图片生效 | `zola.toml:48`；`sepctl-site` HTML 转换层 | 主题选项 `[extra.sep] image_lazy = "all-except-first"`（默认在转换层给正文非首图补 `loading="lazy" decoding="async"`，首图保持高优先级）和 `image_dimensions = true`（自动回填本地图片宽高，防 CLS） | P1 |
| T-OPT-09 | smoke 用无引号字符串字面量匹配 HTML，强绑定 `--minify`；浏览器 QA 页面 slug 写死在壳仓 workflow 且每次重建两次整站 | `tests/deploy-smoke.toml`；`quality.yml:127-135` | ① 主题 `sepctl` 的 smoke 检查器支持结构化断言（CSS selector + attr 值，不受 minify 引号影响）；② 站点测试页面清单集中到数据文件（现有 `tests/deploy-smoke.toml` 思路延续到 QA），主题提供 QA 夹具推荐生成器（自动挑选一个 `index` 的非 stub 词条测正文、一个 stub 测 noindex，无需人工猜 slug）；③ `sepctl browser` 支持多个 `--only` 或一次预构建多路由复用，避免两个路由跑两次全站 `zola build`+Pagefind | P1 |
| T-OPT-10 | 体积预算在两处维护（站点 `tests/site-budgets.toml` 35 KB 比主题 `budgets.toml` 40 KB 更紧且靠抬线消警） | `tests/site-budgets.toml:19` | 主题提供按组件拆分的默认预算表（核心 JS、MathJax、SRE、CSS 各自独立预算与解释字段），站点只在有特殊内容形态时覆盖对应键，并在 `site-metrics` 输出里显示当前值/预算比值与超预算项来源（哪个文件最大），减少盲目抬总线 | P2 |
