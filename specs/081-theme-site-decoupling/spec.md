# 081 — 主题与部署站去硬编码、去耦合（2026-12-20）

* 编号：`specs/081-theme-site-decoupling`；立项日期：2026-12-20；**状态**：完成（三仓 CI 绿；验收记录见 `results/2026-12-20-acceptance.md`）
* 承办：主会话（ADR-0034 主代理单干）
* 上位：项目宪法、`rules/` 与 ADR；ADR-0123（主题通用化）、ADR-0130（站点身份契约扩展与主题工具下沉）
* 范围：主题仓 `taophilosophy/zola-sep`、壳仓 `taophilosophy.github.io`；不含正文与冻结面

## 0 方向声明（rules/08 §1）

### 0.1 用户指令（2026-12-20 复核后全部批准 A1–A12）

> 尽量确保SEP主题和实际部署的站点不要硬编码任何东西，并且能由主题提供的，避免部署站点自己手动hack。能做成主题选项和功能的，都去耦合。联网学习研究。

### 0.2 意图复述

把 `zola-sep` 主题与部署壳 `taophilosophy.github.io` 里仍残留的站点特定硬编码、死键、重复工具与手工 hack 清除：主题能力尽量下沉为主题选项 / 预设 / i18n 词典 / `sepctl` 工具；站点只写站点数据（`site.toml`）与内容构建逻辑。

### 0.3 目标（A1–A12，已获用户逐条批准）

- A1 部署站启用 `preset = "sep-cn"` 并回归验证作者/版次/JSON-LD；
- A2 核心 i18n 与预设词典分层，移除 SEP 专属、演示导航与语言名硬编码；修正 `anchor-link` 语言分支、`Loading` / `GitHub` 等模板文案；
- A3 实现 `site.toml` 首选名与 `sep-site.toml` 兼容回退，`check-site` 支持自动探测与双文件告警；
- A4 构建器站点显示文案移入 `site.toml [build]`；`aria-label="Back to reference"` 移交主题脚本；补充材料后缀、日期格式、SUMMARY 标题配置化；
- A5 英文 TOC 不再含中文“未列入目录的页面”：构建器写 `key="extra_entries"`，主题按 i18n 解析分组标题；
- A6 发布 `contracts/hooks.md`，把构建器输出的主题内容钩子列为公开契约；
- A7 deploy 工作流的内容字面量断言改为 `tests/deploy-smoke.toml` + 主题 `sepctl smoke`；预算/指标去硬编码；
- A8 站点浏览器 QA 改走主题 `sepctl browser`，站点去除 Bun/Playwright（package.json、bun.lock、tests/quality、quality.yml 旧链）；
- A9 站点 `sep-site-tools` 的 `eager-first-image` / `linkcheck` / 预算指标（`metrics`→`site-metrics`）全数迁入主题 `sepctl`，壳仓 `builder/src/bin/site_tools.rs` 与 `sep-site-tools` bin 删除；
- A10 README 默认值、命令与演示配置漂移修正；`theme-contract` 新增 E09/E10/E11（README 默认值列、演示 zola.toml 死键/漏项）；
- A11 主题可选能力（CSP 扩展、允许 scheme、搜索参数）按需增加；
- A12 建卡、契约/ADR、验收与证据落地。

### 0.4 非目标

- 不重命名 `[extra.sep]`、`sep-*` 类名、`sep-i18n` 目录名（ADR-0123 已裁定）；
- 不改内容仓正文、`html/` 冻结面、`en/` 镜像；
- 不重写 Zola 引擎；不引入新框架；不保留两套 QA。

### 0.5 验收判据（二值可执行）

1. 部署站 `zola.toml` 有 `preset = "sep-cn"`；重建后词条页含 `ScholarlyArticle` 与作者/版次标记；`sepctl smoke` 的 `deploy-smoke.toml` 通过。
2. 主题 `i18n`：`static/sep-i18n/{zh,en}.toml` 无 SEP 专有键、无演示 `nav_*`、无 `lang_*`；`static/sep-i18n/presets/sep-cn/{zh,en}.toml` 存在；`sepctl i18n` 0 错误；`sepctl theme-contract` 0 错误。
3. 站点身份：`site.toml` 为演示站与部署站规范名；仅旧名时仍可读；两者并存时 `check-site` 告警；`sepctl check-site site.toml` 通过。
4. 英文 TOC JSON 分组无中文写死标题；`toc.group` 含 `"key": "extra_entries"`、标题空，主题侧栏英文渲染为 `Pages not in the catalog`（fixtures/snapshot 覆盖）。
5. 构建器：无 `"SEP 原版中文目录"`、`"Back to reference"`、`"未列入目录的页面"`、`"斯坦福哲学百科全书简体中文版"` 等字面量；`cargo test --locked --manifest-path builder/Cargo.toml` 全绿。
6. 工作流：deploy 无内容样本 `grep`；无 `sep-site.toml` 调用；质量工作流无 Bun/Playwright/package.json/bun.lock；`quality.yml` 用 `sepctl browser --features browser`。
7. 主题 `tools/sepctl`：`eager-first-image`、`smoke`、`linkcheck`、`browser --axe/--allowlist/--public` 可用；主题门禁全绿（构建/链接检查/theme-contract/i18n/fixtures/snapshot/lock/audit/budgets/gates 文本腿）。
8. 部署站全量构建：`zola check --skip-external-links` 0；`sepctl linkcheck public --ignore tools/linkcheck-ignore.txt` broken=0；`sepctl smoke` 通过；链接/锚点与既有基线不退化。

### 0.6 作废条件

- 预设 i18n 层导致通用站点出现 SEP 文案或通用站点构建失败 → A2 作废；
- 英文 TOC 仍含中文写死标题或主题分组标题不回退 i18n → A5 作废；
- `site.toml` 改名造成 1.x 站回归或 `sep-site.toml` 兼容失败 → A3 作废；
- 迁移后站点构建/链接检查出现未登记新坏链或产物形态退化 → 实施作废并回退；
- 站点质量工作流仍依赖 Bun/Playwright → A8 作废。

### 0.7 约束与代价

- 主题、壳仓、内容仓三仓提交；先主题后壳仓子模块指针；推送失败按 ADR-0059 记录并补推。
- 所有改动限定在三仓的非冻结面；`specs/` 与 `rules/` 改动按 ADR 流程。
- 负面后果：新增 `site.toml [build]` 与 hooks 契约的维护面；由本卡承担。

### 0.8 适用规范基线（rules/08 §13）

- Zola 0.23.6 官方配置/主题/模板文档（2026-12-20 复核）；
- WCAG 2.2 AA、CSP Level 3（`sepctl browser` axe/CSP 既有门禁）；
- ISO/IEC/IEEE 12207:2026 验证过程与 `rules/09-process-standard.md`（证据留痕）；
- 已登记标准中无新增偏离；本卡属站点工程与契约治理，不声明新标准符合性。

## 1 现状与改动映射

| 项 | 主题仓 | 壳仓 | 证据/验收 |
| ---- | ---- | ---- | ---- |
| A1 | `templates/page.html` 预设启用链 | `zola.toml` 加 `preset` | smoke 断言 `ScholarlyArticle` |
| A2 | `static/sep-i18n/presets/sep-cn/*`、`base.html`、`header.html`、`anchor-link.html`、`search.html`、`sidebars-data.html` | 无 | `sepctl i18n`/`theme-contract`/fixtures |
| A3 | `template/base.html`、`site.rs`、`cmd/site.rs`、README、`site.toml`、tests | `site.toml` 重命名、workflow/README | `check-site` 集成测试 |
| A4 | `footnotes.js` aria-label | `builder/src/main.rs` `[build]` 解析 | `cargo test` + 新单测 |
| A5 | `sidebar-data.html` group key i18n | `builder/src/toc.rs` group key | toc 单测 + fixtures |
| A6 | `contracts/hooks.md` | — | 文档评审 |
| A7 | `sepctl smoke` | `tests/deploy-smoke.toml`、deploy.yml | smoke 通过 |
| A8 | `sepctl browser` 新选项 | `quality.yml` 去 Bun；删 package.json/bun.lock/tests/quality | 工作流静态检查 |
| A9 | `sepctl eager-first-image`/`linkcheck` | 删除对应旧工具实现或收敛 | 命令测试 + 部署链 |
| A10 | README、`theme_contract.rs` E09/E10/E11 | — | `theme-contract` |
| A11 | `[extra.sep]` 选项（见实现记录） | — | `theme-contract`/fixtures |

## 2 证据

- 见 `results/`（本地命令输出、全量构建与门禁结果）。
