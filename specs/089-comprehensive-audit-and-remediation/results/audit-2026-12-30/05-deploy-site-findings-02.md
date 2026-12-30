#### SITE-VER-02（VER-02｜演示站/版本｜中）`sepctl version-check` 不检查 tag、未进 CI 门禁，文档宣称“三处一致”失实

> **处置状态**：整改中/见对应 Z 包。

- **严重度**：中
- **位置**：`tools/sepctl/src/cmd/version.rs:1-86`；`tools/sepctl/src/main.rs:774`；`tools/gates.toml`（全文件）；`content/docs/reference.md:665`
- **证据**：
  - 代码 `version.rs:11-51` 只读取两个路径：默认 `CHANGELOG.md` 与 `CITATION.cff`；比对 `read_changelog` 和 `read_citation` 的字符串是否相等。没有任何读取 `git tag` / git 命令或参数传入预期 tag 的逻辑。
  - `read_changelog`（`:56-69`）跳过首字符非数字的版本号（如 `[Unreleased]`），取第一个 `## [x.y.z]` 段；`read_citation`（`:77-84`）用 `line.strip_prefix("version:")` 逐行匹配并去掉双引号，**不做 YAML 解析**（若某天行首有空格缩进或改为 `version :` 就会报找不到）。
  - 门禁注册：检索 `tools/gates.toml` 21 条 gate 的 `run` 命令，没有一条调用 `version-check`（只有 `check-site`、`docs --check-commands` 等；`docs --check-commands` 只校验文档列出的命令是否存在，不校验版本值一致）。全仓非文档引用仅 `main.rs:774` 的 clap 子命令分发和测试。CI 从未执行 `sepctl version-check`。
  - 文档 `content/docs/reference.md:665` 写 `$S version-check # CHANGELOG / CITATION / tag 三处版本一致` —— 与代码不符。
  - 实测：在临时副本目录运行预编译 `tools/target/release/sepctl.exe version-check`（只读）输出 `版本一致：3.1.0`、exit 0；负向逻辑从单测（`version.rs:92-110`）可见只覆盖读取，不覆盖与 git tag 或 Unreleased 的关系。
- **影响**：即使有人把 CHANGELOG 或 CITATION 的版本号改错、或 tag 与 CITATION 不一致，CI 也不会变红；只有 `release.yml` 在发版时从 CHANGELOG 抽段落，也不查 CITATION，因此发出版本仍可能与 CITATION 不一致。加上工具本身 `version-check` 长期未被 CI 执行，注释“靠人同步迟早分叉”的目标没有真正落地。
- **修复建议**：
  1. 改造 `version-check`：增加可选 `--expect <版本>`（不传时默认取 CHANGELOG 最新已发布版本，并另增可选 `--check-tag` 在 CI release 场景传入 `${GITHUB_REF_NAME#v}`），统一解析 YAML（项目已有 `toml`/`serde`，可加轻量行解析或 serde_yaml 现有依赖）校验 `version` 与 `date-released` 格式；保留跳过 `Unreleased` 的语义。
  2. 在 `tools/gates.toml` 中注册 `version-check`（注意同时递增 `EXPECTED_GATE_COUNT` 21→22 并更新注释），并在 `release.yml` 的 meta 步骤用 `--expect "${version}"` 强制 tag 与 CHANGELOG、CITATION 三方一致。
  3. 修正 `content/docs/reference.md:665` 注释描述，使其与实际参数能力一致。
- **实测状态**：源码与 `gates.toml` 全量检索核实；在临时副本运行 `version-check` 实测 exit 0（未写原仓）。

---

#### SITE-DEMO-01（DEMO-01｜演示站/版本｜中）`/.well-known/security.txt` 线上 404（RFC 9116 强制路径缺失，根因是缺 `.nojekyll`）

> **处置状态**：**已纠错并根治**：原报告“缺 `.nojekyll` 被 Pages 过滤”结论作废——根因是 `upload-pages-artifact` 默认 `include-hidden-files: false`。根域壳站 `/.well-known/security.txt` 已在 `525474d` 上线实测 200；演示站作为共享域子路径不再发布子路径 security.txt（RFC 9116 §3.1 域级归属），主题侧 security.txt 静态文件已删待合并。

- **严重度**：中
- **位置**：`static/security.txt:1-7`；`static/.well-known/security.txt:1-7`；`tests/deploy-smoke.toml:99-104`；`zola.toml`（`ignored_static` 无关）
- **证据**：
  - 线上 curl 实测：`https://taophilosophy.github.io/zola-sep/security.txt` 返回 **200**（`text/plain`）；`https://taophilosophy.github.io/zola-sep/.well-known/security.txt` 返回 **404**；`https://taophilosophy.github.io/zola-sep/.well-known/` 也返回 404。
  - 在临时副本执行 `zola build`（Zola 0.23.6），输出目录 `public/.well-known/security.txt` **确实存在**（与 `public/security.txt` 同为 366 B）；`sepctl site build --check` 后 purge 日志显示“删除 0 个构建期数据文件”，说明 Zola 和 sepctl 都没有丢弃该文件。上游 Zola 源码（`components/site/src/lib.rs:661-683` `copy_static_directories`）也无条件复制 static 目录内全部文件。
  - 本地 `public` 及 Pages 产物中**没有 `.nojekyll`**。GitHub Pages 对未含 `.nojekyll` 的站点走 Jekyll 处理/过滤规则，跳过以点开头的目录，导致 `.well-known` 在线上空缺。
  - `tests/deploy-smoke.toml:100-101` 注释写“GitHub Pages 不发布点目录（实测 404），故两处都落盘、以根路径为 Canonical”，只断言了 `/security.txt`（`:103`，`sepctl` 的 `check_smoke` 会 `trim_start_matches("/")` 正确处理前导斜杠，`sitecheck.rs:203` 已核实）。
  - 两份 `security.txt` 第 6 行 `Canonical: https://taophilosophy.github.io/zola-sep/security.txt` 指向非 well-known 路径。RFC 9116 §3.1 要求安全政策文件必须在 `/.well-known/security.txt` 可访问，`Canonical` 字段应等于实际获取该文件的 URI。
  - 正面字段：`Contact: https://github.com/taophilosophy/zola-sep/security/advisories/new`（有效安全页）、`Expires: 2027-12-31T00:00:00.000Z`（未过期）、`Policy` 指向仓内 `SECURITY.md`（200 可访问）。
- **影响**：按 RFC 9116 标准路径探测的安全研究人员或自动化扫描器拿到 404；仓库自己也意识到 well-known 线上 404，却用非标准路径代替而不是修复发布配置。
- **修复建议**：在产物根目录发布一个空文件 `.nojekyll`（例如放入 `static/.nojekyll`——Zola 会原样复制；并在 `sepctl site build` 的 Pages 模式下确保保留），删除冗余的 `static/security.txt`（或保留做跳转说明，但 Canonical 统一），将 `static/.well-known/security.txt` 的 `Canonical:` 改为 `https://taophilosophy.github.io/zola-sep/.well-known/security.txt`。`deploy-smoke.toml` 改为断言 `/security.txt`（如保留）和 `/.well-known/security.txt` 在产物内均存在，并在 `compat.yml` 的 `live-sites` 中增加线上 `/.well-known/security.txt` 200 检查。
- **实测状态**：线上 curl 状态码实测；临时副本 `zola build` 与 `sepctl site build --check` 本地构建实测确认文件已进产物。

#### SITE-DEMO-02（DEMO-02｜演示站/版本｜低）演示站路径、链接、canonical/hreflang 与主题品牌默认值核查（大部分健康，含少量文案问题）

> **处置状态**：整改中/见对应 Z 包。

- **严重度**：低
- **位置**：`content/_index.md:12-13,23`；`content/_index.en.md:1-10`；`content/manual/_index.md`（正文第 4 段）；`theme.toml`（末尾 `[extra.sep.site]` 空表、`demo` 字段）；`zola.toml:1,65-165`
- **证据**：
  - 线上状态码 curl 实测汇总：
    - 200：`/`、`/index.html`、`/en/`、`/docs/`、`/docs/quickstart/`、`/demo/`、`/demo/code/`、`/generic/`、`/manual/`、`/en/demo/entry/`、`/404.html`（直接访问）、`/robots.txt`、`/sitemap.xml`、`/security.txt`、`/build-info.json`、`/giallo-light.css`、`/css/base.css`、`/js/nav.js`、`/pagefind/pagefind.js`、`/logo.svg`、`/demo-pattern.svg`。
    - 404（符合预期）：`/nonexistent-xyz-123/`（真 404 状态码）、`/sitemap_index.xml`（Zola 生成单文件 urlset，无 index 文件）、`/en/docs/`、`/en/generic/`、`/en/manual/`（这三个 section 没有 `.en.md` 英文内容，Zola 未生成对应英文页）、`/toc.doc.demo.zh.json`（构建期 TOC 数据已被 `ignored_content`/`ignored_static` 正确拦截未发布）。
  - canonical 与 hreflang：上述中文与英文页面 `<link rel="canonical">` 均精确指向自身完整 URL（含 `/zola-sep/` 前缀）；`/generic/`、`/docs/`、`/manual/` 没有英文对应页时只输出 `hreflang="zh"` 和 `hreflang="x-default"`（不输出指向 `/en/generic/` 等 404 页的 alternate）；语言切换器指向 `/en/`（200）。`/en/` 首页 canonical 为 `.../en/`，hreflang 含 `en`（自身）、`zh`、`x-default`。无 canonical/hreflang 死链。
  - 子路径 `/zola-sep/` 链接：用脚本抓取线上 `/` 和 `/404.html` 的全部根相对 `href`/`src`（以 `/` 开头但不以 `//` 开头），不以 `/zola-sep/` 开头的数量为 **0**。临时副本 `sepctl site build --check` 输出：`linkcheck: pages=38 links=2215 broken=0 ignored=0`，`smoke: 通过 15 条用例`，Pagefind extended 索引 37 页正常生成。
  - 演示结构盘点：主题实际提供 3 套演示目录形态——`/demo/`（SEP 预设 `preset = "sep-cn"`，演示词条/组件/数学等子页）、`/generic/`（零数据 section 树通用模式）、`/manual/`（手写 `toc` 目录模式），外加 `/docs/`（主题自身文档）和 `/en/`（英文演示首页与部分英文 demo 页）。并不存在“五套独立主题预设演示”，首页文案 `content/_index.md:12-13` 也只宣称“三套演示站点”，与线上实际一致。
  - 站点身份与品牌隔离（正面）：演示品牌、GitHub URL、编辑入口与导航只配置在站点侧 `zola.toml` 的 `[extra.sep.site]`（`zola.toml:111-161`）；主题默认值 `theme.toml:122` 的 `[extra.sep.site]` 为空表，`theme.toml` 也没有 `demo` URL 泄漏进运行时配置（`theme.toml:7` 顶层 `demo = "https://taophilosophy.github.io/zola-sep/"` 仅是画廊元数据链接）。小建议：画廊访客点击 Demo 进入的根 URL 是 `preset = "sep-cn"` 形态，与主题默认 `preset = ""`（README 宣称默认零 SEP 耦合）不同，可在 `demo` 链接或 README 演示说明中注明根站为 SEP 预设演示、通用默认演示见 `/generic/`。
  - 文案瑕疵（需修）：
    1. `content/_index.md:23` 首页功能表写“MathJax **3** 按需加载”，但 `THIRD-PARTY.lock`（4.1.3）、`NOTICE`（MathJax 4）与 `README.md:16`（MathJax 4）均为 **MathJax 4**，线上首页也展示着“MathJax 3”这一过时数字。
    2. `content/_index.en.md:7-10` 英文首页只有 3 行导语，缺少中文首页的“三套演示”导览与入口链接（英文访客到 `/en/` 后没有 `/demo/` 的说明引导，只能靠顶部导航）。中英文首页信息密度明显不对称。
    3. `content/manual/_index.md` 正文写“数据落在站点根 `toc.doc.manual.json`（按文档键）或 `toc.json`（全站）”——实际文件位于 `content/toc.doc.manual.json`（源码目录而非发布站点根），且 `zola.toml` 明确不发布这些 JSON（线上访问 404 已验证），文案容易让读者去线上根路径找该文件。
- **影响**：无功能性断链；主要是首页文案版本数字错误与文档措辞误导。
- **修复建议**：把 `content/_index.md:23` 的“MathJax 3”改为“MathJax 4”；补齐 `content/_index.en.md` 的演示导览与入口（或明确英文站仅演示部分章节）；将 manual 说明改为“数据文件为 `content/toc.doc.manual.json`（构建期数据，不随站点发布）”。
- **实测状态**：线上 curl 与解析脚本实测；临时副本完整 `site build --check` 实测通过。

#### SITE-DEMO-03（DEMO-03｜演示站/版本｜低）`gallery-check` 对官方画廊要求的转述失真（过严处无害、漏检处有风险）

> **处置状态**：整改中/见对应 Z 包。

- **严重度**：低（当前仓库实测满足官方收录条件，属工具规则口径与文档失真）
- **位置**：`tools/sepctl-core/src/gallery.rs:5-20,26-55,80-88,101-137`；`CONTRIBUTING.md:48`；`CHANGELOG.md`（T-32 条目）
- **证据**（对照审计环境中上游源码快照 `zola-themes-index` commit `90dabcb`，2026-12-29 提交）：
  - 官方脚本 `generate_docs.py` 实际逻辑：
    - 检查 `README.md`、`screenshot.png` 存在（`find_file` 大小写不敏感）、`theme.toml` 可解析 TOML、存在 `zola.toml` 或 `config.toml`。
    - `required_metadata = ['name']`（第 178 行）：硬编码 required 列表只有 `name`；但 `to_zola_content()` 直接索引 `self.metadata["description"]`、`min_version`、`license`、`author"]["name"]`（author homepage 用 `.get`），缺这些键会抛 `KeyError` 异常导致脚本中断，不是 `gallery.rs:7` 注释说的“主题从画廊静默消失”那么简单（CI 会直接报错失败）。
    - 截图尺寸：官方文档 `zola-main/docs/content/documentation/themes/creating-a-theme.md:61` 原文为 “have a `screenshot.png` of the theme in action with a **max size of around** 2000x1000”——即**上限约 2000×1000**，不是“恰好等于 2000×1000”；`generate_docs.py` 只复制 `screenshot.png`，**没有任何尺寸检查代码**。
  - 本仓 `gallery.rs:13,85` 写“screenshot.png 恰好 2000×1000——官方要求 2:1，尺寸不符会被裁或拒收”、`REQUIRED_THEME_KEYS` 注释写“官方 `generate_docs.py` 的判据”（把 5 个键全列为必需）、`SUGGESTED_THEME_KEYS` 只含 `tags`/`demo` 却未把脚本实际强依赖的 `author.name` 纳入必需检查。`CONTRIBUTING.md:48` 同样写“官方要求 2000×1000”。
  - 第 4 项真实差距：官方 `generate_docs.py` 的 `build_with_latest_zola`（`:23-33`）用**最新安装的 Zola** 执行 `zola build -o <temp> --force` 验证可构建性（失败列入 `errors`）；`gallery.rs:17-18` 声称“由 `sepctl site build` 本身覆盖”，但本仓 `site build` 用的是钉死的 Zola 0.23.6，而周任务 `compat.yml`（跑最新 Zola）又不调用 `gallery-check`。
  - 本仓实测值：`screenshot.png` 为有效 PNG，IHDR 宽高 **2000×1000**，文件大小 **80,948 字节**；`theme.toml` 含 `name/description/license/homepage/min_version(0.23.6)/demo/tags/[author]`；`sepctl gallery-check` 在临时副本运行输出“画廊合规：README、截图 2000×1000、theme.toml 必需字段齐备” exit 0；`theme.toml` 的 `demo` URL 线上 200。上游 `zola-themes-index` 的 `.gitmodules` 与根目录列表中当前**尚无 `zola-sep`**——即主题尚未正式作为 submodule 提交进官方画廊仓库。
- **影响**：目前本仓截图恰好是 2000×1000，不会误拦自己；但若未来换成 1800×900 的合规截图会被本地假规则拦下。而若上游新版 Zola 破坏了主题构建（官方画廊真正会拒收/报错的条件），本仓 `gallery-check` 和 `release.yml` 前置检查都不会发现。
- **修复建议**：修改 `gallery.rs` 注释与报错文案：把 2000×1000 标注为“本仓自定的严格截图规格（官方建议最大约 2000×1000）”，或放宽为 `width <= 2000 && height <= 1000`（及合理比例）；修正 `author.name` 必需检查；在 `compat.yml` 上游最新 Zola 作业里补跑一次等价于 `zola build -o <tmp>` 的构建（它已跑 `zola build`，只需在输出/注释里说明官方画廊构建检查由 `compat` 承担）。
- **实测状态**：已读上游 `generate_docs.py` 与 Zola 官方文档原文；本地 PNG IHDR 与 `gallery-check` 实测通过。

---
