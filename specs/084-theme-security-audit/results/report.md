# zola-sep 主题仓独立安全审计报告（基线 95ac726）

- 审计对象：`taophilosophy/zola-sep`，提交钉定 **`95ac726daf39f8702b56e32201377e748954d330`**（`git -C zola-sep rev-parse 95ac726` 复核一致，对象类型 `commit`）
- 审计日期：2026-12-24；任务书：`specs/084-theme-security-audit/spec.md`
- 产物：`inventory.json`、`findings.json`、本报告
- 结论摘要：在钉定基线未发现已证实的 high 级可直接远程利用缺陷；确认 **2 项 medium、4 项 low、1 项 info 缺陷**（共 7 项 `CONFIRMED_DEFECT`），另有 **2 项已接受风险**（`ACCEPTED_RISK`）。关键问题是 GitBook 暂存路径缺少反斜杠/包含校验（构建期路径穿越，可越出 `content/` 写 `.md` 文件）以及 `gates.yml` 将 PR 可控的 `tools/gates.toml` 命令数组直接插值到 `run:` 的 shell 注入面。全部发现与建议未实施，交用户裁定。

## 1. 审计范围与基线

- **纳入审计**：`git ls-tree -r --name-only 95ac726` 的全部 **424** 个跟踪文件（`inventory.json` 逐条记录 path、ext、git blob sha、sha256、bytes；`by_ext` 与 `by_dir` 各自合计 424，与 `git ls-tree -r --name-only 95ac726 | wc -l` 复算一致）。覆盖：
  - Rust 工具链：`tools/sepctl`、`sepctl-core`、`sepctl-site`、`sepctl-browser`（63 个 `.rs`，`tools/**` 共 71 个文件，含 workspace 与各 crate 的 `Cargo.toml`、`Cargo.lock`、`gates.toml`、`rust-toolchain.toml`）
  - 模板与前端：`templates/**` 31 个、`content/**` 41 个、`static/**` 216 个（含自研 CSS/JS、演示 SVG、字体与 MathJax 第三方资产）
  - CI 与配置：`.github/**` 15 个（7 个工作流、2 个复合 action、CODEOWNERS、dependabot、issue/PR 模板）、根级 `zola.toml`、`theme.toml`、`REUSE.toml`、`budgets.toml`、`.sonarcloud.properties`、`.gitignore`、`.gitattributes`、`contracts/hooks.md`
  - 文档、测试与资产：`docs/**` 8 个、`tests/**` 16 个（应用快照、烟雾断言、浏览器负向夹具、axe-core vendor、链接 allowlist）、根级 README/CHANGELOG/SECURITY/LICENSE/NOTICE/CITATION/迁移文档等 25 个文件、`screenshot.png`
- **钉定读取方式**：先用 `git -C zola-sep archive 95ac726` 解到仓外临时目录，再在临时目录读码、计算哈希与运行只读检查；同时用 `git -C zola-sep show 95ac726:<path>` 复核每条 finding 的 `file:line`。**未读取主题仓工作区未提交内容作为审计依据，未修改主题仓任何文件**。
- **范围边界**：壳仓 `taophilosophy.github.io` 的部署配置、工作流与脚本（历史 SEC-23-03/04/05 等壳仓项）不在本次对象内，仅作信任边界说明；主题仓内联的复用工作流 `.github/workflows/deploy-pages.yml` 与 `site-build` action 在范围内。
- **既有审计定位**：`SECURITY-AUDIT-2026-12-23.md`、`SECURITY-AUDIT-2026-12-08.md`、`SECURITY-AUDIT-2026-12-09.md` 仅作交叉参照，未当作本轮结论；§7 给出对 2026-12-23 SEC 项的独立在位复核。

## 2. 方法与覆盖（层）

| 层 | 对象与文件面 | 独立检查内容 |
| --- | --- | --- |
| L1-rust | `tools/**` 71 个文件（63 `.rs`） | 逐文件/逐函数读码：`unsafe`/FFI、`Command` 子进程与参数拼接、路径归一化/包含、符号链接、临时目录、输入解析与边界、panic/切片、递归深度、报告/列表输出；重点读 `sepctl-site/src/main.rs`、`gitbook.rs`、`toc.rs`、`toc_build.rs`、`core/{site,sitecheck,audit,lock,vendor_pins,gates,theme_contract,i18n,allowlist,snapshot,report_merge,metrics}.rs`、`browser/{server,launch,matrix,flame,dom,axe}.rs`、`sepctl/src/cmd/*` |
| L2-frontend | `templates/**`、`content/**`、`static/css`、`static/js` 自研脚本 | 逐模板读 `\| safe` / `json_encode` / 属性输出；CSP 指令与 GA 分支；全部自研 JS 的 DOM sink、URL 来源、localStorage/sessionStorage、`fetch`、下载/跳转、`hash` 处理；Tera 自动转义与信任边界；SRI/`get_hash`；组件 `href/src` 输出 |
| L3-ci | `.github/workflows/*`、`.github/actions/*`、dependabot、根配置 | 所有 `uses:` 钉版与权限、`persist-credentials`、PR 输入/表达式注入、shell 引用、`$GITHUB_OUTPUT`/`$GITHUB_ENV`、Pagefind/Zola 版本与校验、artifact 上传、同步子模块分支与推送权限、发布工作流标签/权限 |
| L4-supply-chain | `tools/Cargo.lock`、`THIRD-PARTY.lock`、`static/fonts/**`、`static/mathjax/**`、littlefoot/medium-zoom/axe-core | `THIRD-PARTY.lock` 15 组完整性；`Cargo.lock` 231 个包与 7 个 npm 组件的 OSV 在线查询；vendored 第三方来源/许可/体积；依赖锁与 `--locked` 约束；workspace lints |
| L5-docs-assets | `docs/**`、`tests/**`、根级文档/元数据、演示内容 | 文档安全承诺与实际代码一致性；测试夹具是否含真实密钥；演示内容/JSON-LD/快照/烟雾断言；历史审计引述复核 |

- **方法纪律**：以独立读码为主，不以既有扫描器为唯一结论；每条 finding 的 `rationale` 给出命中点、成因、影响与处置；对区分“真缺陷/已接受/已核验无问题”给出来源依据（`file:line`）。未运行线上浏览器全量扫描（任务明确不要求）；未复述任何真实密钥（本仓亦未发现）。
- **联网核验**：
  - 2026-12-24 通过 `https://api.osv.dev/v1/querybatch` 查询 `tools/Cargo.lock` 的全部 231 个包条目（含 4 个工作区本地 crate；对 crates.io 生态名查询）以及 littlefoot 4.1.4、medium-zoom 1.1.2、axe-core 4.14.1、MathJax 4.1.3、@mathjax/mathjax-newcm-font 4.1.3、@mathjax/mathjax-mhchem-font-extension 4.1.3、pagefind 1.6.0 共 7 个 npm 组件，结果 0 条命中（仅说明 OSV 当前库无已知公告，不等于第三方代码无缺陷）。
  - 查阅 GitHub Actions 安全加固与 `pull_request` fork 权限文档，用于校验表达式注入/脚本注入口径与权限边界判断（未宣称符合任何未核证标准条款）。
  - GitHub API 匿名查询 action tag→commit 映射被限流（403 rate limit），因此未在线复核每个 action 注释与 SHA 的对应关系；仅静态核对 40 位小写 hex 形态与 `pins.yml` 守卫存在。

## 3. 门禁与测试复核基础（实跑声明）

以下均在**仓外临时解包目录**执行，未写主题仓；环境为 Windows 10（win32 x64）+ 已装 `rustc/cargo 1.100.1`、`zola 0.23.6`、`pagefind 1.6.0`。这些结果不等于 GitHub Actions 实跑结果。

### 3.1 已实跑且通过

| 检查 | 命令（临时包根目录） | 结果 |
| --- | --- | --- |
| Rust 全 workspace 测试 | `cd tools && cargo test --workspace --locked` | 退出 0；共 **286 passed / 0 failed / 0 ignored**（`sepctl` 单测 13、`tests/i18n` 10、`tests/site` 8、`sepctl-browser` 70、`sepctl-core` 121、`sepctl-site` 57、`tests/security` 7；另有 0 测试二进制/doc-test）；编译阶段 13m26s。注意 `tests/security.rs` 中 3 个 `#[cfg(unix)]` 用例在 Windows 未执行（非 ignored，是编译期不包含） |
| 第三方完整性 | `sepctl lock` | 15 组全部 `ok`（`mathjax-*`、`littlefoot-*`、`medium-zoom`、三类字体、`axe-core`、`fonts-license`），退出 0 |
| 第三方钉值守卫 | `sepctl vendor-pins --check` | 9 个 workflow/action 文件通过；Pagefind `1.6.0` 与 64 位 SHA-256 一致；退出 0 |
| 主题契约 | `sepctl theme-contract` | 通过：31 个模板、26 个键、23 个默认值、README 27 个键；退出 0 |
| i18n 契约 | `sepctl i18n` | 通过：51 个核心键 + 10 个预设键、模板引用 59 个；退出 0 |
| 站点身份校验 | `sepctl check-site zola.toml` | 通过：4 个顶层导航项；退出 0 |
| 文档/门禁清单 | `sepctl docs --check-commands` | 通过：16 条门禁内部一致，README 无旧脚本引用；退出 0 |
| 主题夹具 | `sepctl fixtures` | 通过（退出 0）；`sepctl jsonld` 通过（退出 0） |
| 演示站构建与站内检查 | `zola build`；`zola check --skip-external-links` | 26 pages（0 orphan）+ 10 sections；检查通过；退出 0 |
| 结构快照 | `sepctl snapshot` | 4 个用例通过；退出 0 |
| 产物审计 | `sepctl audit public --expect-integrity` | 38 个 HTML，0 项告警；SRI 要求通过；退出 0 |
| 体积预算 | `sepctl budgets --budgets budgets.toml` | 5 项通过（总量 23.39 MB，主题 JS gzip 33 KB，CSS gzip 68 KB）；退出 0 |

### 3.2 未实跑（不虚报）

- **未运行** `cargo fmt --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings -D unsafe_code`、`cargo deny check`；`clippy` 属并行 R4 任务范围，本轮审计仅静态核对 workspace lints 与 `unsafe` 检索（见 §6）。
- **未运行** `sepctl browser` 浏览器矩阵/Chrome/axe/Pagefind 搜索实测、线上站点扫描与部署；未运行 `sepctl gates --run` 全链（需浏览器的门禁与 16 条门禁全跑未做；上表的无外部服务文本门禁/夹具/演示构建已单独实跑）。
- **未运行** 主仓 `sep check --all` 或修改主仓任何文件；未做 GitHub Actions 实际运行；未完成 action tag↔SHA 的在线复核（API 限流）。
- 未在 Linux 上运行 `tests/security.rs` 的 3 个 Unix-only 回归与 GitBook 反斜杠复现（本机为 Windows，反斜杠不能作为文件名）；相关结论来自代码路径静态推演与同级 SEP 构建器的对应单测设计。

## 4. findings 汇总

`findings.json` 共 **9** 条（字段齐全，全部 `file:line` 已用 `git show 95ac726:<file>` 逐条核对）：按严重度 **medium 2 / low 5 / info 2**；按处置 **CONFIRMED_DEFECT 7 / ACCEPTED_RISK 2**；按层 **L1-rust 6 / L3-ci 3**。

| ID | 严重度 | 处置 | 层 | 位置 | 摘要 |
| --- | --- | --- | --- | --- | --- |
| SEC-084-01 | medium | CONFIRMED_DEFECT | L1-rust | `tools/sepctl-site/src/gitbook.rs:629` | GitBook 暂存把内容路径中的 `\` 换成 `/` 后未做包含/前缀校验，markdown 分支直接 `out_abs.join(dest_rel)` 写盘；Linux/macOS 上可用含 `\` 的普通文件名越出 `content/` 写任意 `.md`（资产分支有 `safe_relative`，SEP 构建器有反斜杠拒绝与回归，GitBook 漏掉） |
| SEC-084-02 | medium | CONFIRMED_DEFECT | L3-ci | `.github/workflows/gates.yml:148` | `run: ${{ join(matrix.run, ' ') }}` 把 PR 可控的 `tools/gates.toml` `run` 数组直接插值进 shell；`gates.rs` 校验只查可执行名/禁用词，不拒绝 `;`、`$()`、反引号；`pull_request` 只读 token/无 secrets 限制影响，定 medium |
| SEC-084-03 | low | CONFIRMED_DEFECT | L3-ci | `.github/workflows/gates.yml:108` | Windows 门禁每次 `choco install unzip -y --no-progress` 未钉包版本/校验和；供应链加固建议改用自带 `Expand-Archive` 或固定版本 |
| SEC-084-04 | low | CONFIRMED_DEFECT | L1-rust | `tools/sepctl-core/src/sitecheck.rs:522` | linkcheck 在 Windows 上可被 percent-decode 后的反斜杠/盘符路径绕过 root 包含检查，探测 `public/` 外文件存在性并在 HTML 片段查询时读取锚点 ID；`audit.rs:403` 有同类未规范化 join |
| SEC-084-05 | low | CONFIRMED_DEFECT | L1-rust | `tools/sepctl-site/src/main.rs:996` | zh README 分区 alias 直接拼 `dir_rel` 到 TOML 双引号字符串，未使用 `toml_string`；目录名含 `"` 等可致 front matter 非法或 alias 语义改变 |
| SEC-084-06 | low | CONFIRMED_DEFECT | L1-rust | `tools/sepctl-browser/src/server.rs:198` | 本地测试静态服务器只拒绝 `ParentDir`/`RootDir`，未拒绝 Windows `Component::Prefix`；`/C:foo` 解码后成为驱动器相对路径，`root.join` 替换基准后可读 `public/` 外文件 |
| SEC-084-07 | info | CONFIRMED_DEFECT | L1-rust | `tools/sepctl-core/src/report_merge.rs:113` | 合并报告 JUnit XML 直接插入 `id` 与 `message` 未转义（单份报告有 `xml_escape`），可产生非法 XML/报告内容注入 |
| SEC-084-08 | low | ACCEPTED_RISK | L1-rust | `tools/sepctl-browser/src/launch.rs:198` | CI 环境启动 Chrome 加 `--no-sandbox`（/dev/shm 与 namespace 约束）；本地不加且有单测断言；临时 runner、无 secrets/写权限，按已接受风险记录 |
| SEC-084-09 | info | ACCEPTED_RISK | L3-ci | `.github/workflows/compat.yml:35` | 周兼容作业刻意运行最新版未钉 Zola；仅 `contents: read`，写 issues 作业不运行上游二进制；按设计接受，需保持权限隔离 |

> 逐条完整依据、触发路径、影响边界与处置见 `findings.json` 的 `rationale`；表中位置均可在 `git show 95ac726:<file>` 定位。

## 5. 已核验无问题 / 已排除项与已接受残余风险

### 5.1 已核验无问题（未列 finding 的分类结论）

- **`unsafe`/FFI**：全仓 `*.rs` 检索未发现把 `unsafe` 用作代码块的语法（`unsafe` 字样仅出现在 `unsafe_code = "forbid"` lint 配置、`#![forbid(unsafe_code)]` 与 CSP 字符串 `'wasm-unsafe-eval'`），未发现 `extern "C"` 或 FFI；`tools/Cargo.toml` 的 `[workspace.lints.rust] unsafe_code = "forbid"` 生效，4 个 crate 均继承 `[lints] workspace = true`；`sepctl-site/src/main.rs` 另有 `#![forbid(unsafe_code)]`。未见手写分配器/裸指针/内联汇编。
- **命令执行面**：生产代码 `Command::new` 仅出现在 `proc.rs` 通用封装、`sitecmd.rs`（`zola`/`pagefind`）、`sepctl-site/src/main.rs`（`git log`）、`launch.rs`（Chrome `--version`/启动）与测试；均以参数数组传参，无 `sh -c`、`cmd /C`、`eval`；子进程带工作目录/超时/输出限制（`proc.rs` 用双读线程防管道死锁并支持超时 kill）。GitHub 复合 action 的 `SITE_ARGS` 仅做 shell 词拆分（无 `eval`），输入来自调用方工作流；主题自身工作流传常量。
- **路径与符号链接（SEP-CN 构建器与通用工具）**：`sepctl-site/src/main.rs` 的 `guarded_output` 拒绝输出与 docs 重叠、拒绝 `..`；`safe_output_dir`/`safe_volume` 约束目录与 TOC 文件名；`walk_dir` 拒绝反斜杠/控制字符/符号链接；`copy_public` 仅允许 `favicon.ico`、`logo.svg`、`og-cover.png` 与 `symbols/`；`copy_dir` 拒绝符号链接与非普通名；`toc_build` 拒绝符号链接；`tools/sepctl/src/cmd/install.rs` 与 `prune.rs` 有目标/仓库根保护；`sepctl-site` 安全单测（输出点/父目录/重叠、未知 public 资产、符号链接、反斜杠）通过（Unix-only 项见 §3.2）。唯一缺口是 GitBook 分支（SEC-084-01）。
- **模板自动转义与 `\| safe` 清单**：Tera 默认 HTML 自动转义覆盖全部 `{{ }}` 属性/文本输出；`\| safe` 全部逐处核验：
  - `page.html:19`、`index.html:11`、`section.html:11`、`components/content.html:29`（figure body）——内容层信任边界（与 `content/docs/reference.md` 信任表一致；不可信正文需作者流程约束）；
  - `presets/sep-cn/entry-meta.html:31` 的 `pubinfo`——front matter 内容层信任；
  - `presets/sep-cn/page-meta.html:7` 的 JSON-LD——每个字段先 `json_encode` 再 `replace(from="<", to="\\u003c")`，阻断 `</script>` 提前闭合；`jsonld` 夹具通过。
  - 模板无内联事件处理器、无内联 `<script>`（外置脚本均经 `get_url` + SRI）；CSS 变量注入的 i18n 由 `i18n` 字典校验禁止引号/反斜杠/换行（站点配置覆盖属受信任配置层）；`csp_extra` 由 theme-contract E13 限制；`allowed_schemes` token 白名单 E12。
- **前端 DOM/XSS**：`static/js/search.js` 结果列表只用 `createElement`/`textContent`/`href` 赋值，`innerHTML` 仅用于清空；Pagefind excerpt 用 `DOMParser` 后按白名单（仅 `MARK`）重建文本节点；`footnotes.js`、`nav.js`、`toc.js`、`math.js`、`theme.js`、`catalog.js`、`a11y.js`、`copy-code.js`、`zoom.js`、`analytics.js`、`theme-init.js` 全量读码，未见字符串拼入 `innerHTML`/`outerHTML`/`insertAdjacentHTML`/`document.write`；`nav.js` 的 `fetch` 目标来自主题配置 `sidebar_source`（E14 相对路径白名单）且解析后的节点仅来自同源响应；`analytics.js` 仅接受 `^G-[A-Z0-9]+$` 并支持 DNT/GPC，加载固定 googletagmanager 源。
- **URL scheme 与导航白名单**：`templates/components/util.html` 的 `sep.nav_href` 与 `sidebar-data.html` 的 `sidebar_href` 均按 `allowed_schemes` 允许清单 + `[[:cntrl:]]` 拒绝；`check-site` 对 `github`/`edit_base`/`logo`/`logo_dark`/`og_image` 与 `nav.url` 限定 http/https/mailto/tel 或相对路径并拒绝控制字符/首尾空白；`theme-contract` E12-E15 限制 `allowed_schemes`/`csp_extra`/`sidebar_source`/`preset`。`sep.href` 本身是 base_url 拼接器而非清洗器（允许任意 scheme 原样输出），其直接调用方中除 `entry-meta.html` 的 `source_url`、`doc-footer.html` 的 `prev/next link` 来自受信任内容 baseline/front matter 外，均先经允许清单校验；按现有信任边界记录，建议见 §8 防御性加固。
- **CSP**：`templates/partials/csp.html` 在配置 `csp = true` 时输出 meta CSP：`default-src 'self'`、`script-src 'self' 'wasm-unsafe-eval'`（GA 开启时追加 googletagmanager）、`object-src 'none'`、`base-uri 'self'`、`form-action 'self'`、`worker-src 'self' blob:`、`font-src 'self' data:`；无内联脚本需求。其 meta 限制列为残余风险（§5.2）。
- **CI 权限与钉版**：工作流顶层均 `contents: read`；写权限按作业最小化（`deploy` 仅 `pages: write` + `id-token: write`，`sync` 仅 `contents: write`，`release` 仅 `contents: write`，`compat` 的 issues 写仅在 issue 作业且不运行上游程序）；checkout 均显式 `persist-credentials: false`（除壳仓另论）；实际 YAML 的外部 `uses:` 均为 40 位小写 SHA 并带版本注释，同仓调用使用 `./`/`$/.github/actions/...`；`deploy-pages.yml` 的 `poll-window`/`poll-interval` 边界与 `theme-path` 拒绝空/绝对路径/`..`/反斜杠在位；`pins.yml` 周核钉版存在且同仓 `v*` 例外与历史 SEC-23-01 一致；`pages.yml` 使用 `args: --check`。
- **密钥与敏感数据**：对钉定树排除 vendored 压缩 JS/字体/二进制后检索常见凭证格式（私钥头、AWS/GA/GitHub/OpenAI/Slack 模式、JWT）与高熵串，**0 命中**；仓库仅含公开的 Platform 校验值（Pagefind SHA-256）、测试夹具故意构造的无害内联脚本/违规页（`tests/browser/fixtures/**`）与历史审计文档；按常见模式扫描未发现真实凭据或泄露令牌特征（非穷尽式秘密扫描）。
- **依赖与锁**：`tools/Cargo.lock` 存在且测试/检查用 `--locked`；OSV 对 231 个 Cargo 包与 7 个 npm 组件查询 0 命中；`THIRD-PARTY.lock` 15 组哈希与提取树一致；无 `build.rs`、无 Git hook、无 Python/Node 构建脚本（`.gitignore` 与 `no-legacy-scripts` 一致）。
- **资源上限/DoS/panic（静态）**：`proc.rs` 有超时 kill；`sitecheck` 链接/锚点解析与 `audit` 扫描为有限遍历；`browser` 单页加载 30s 超时、并发上限 `clamp(1,16)`、性能采样可关；`wrap_math`/`transform_segment` 循环均有前进；Rust 正则（`regex` 1.13）线性无回溯；`i18n`/`theme-contract`/`vendor-pins` 对配置文件做有界扫描；未发现无界递归/大文件放大。构建器对超长路径依赖 OS 路径上限，未设深层目录深度上限（低风险观察，不单列 finding）。

### 5.2 已接受残余风险

1. **GitHub Pages 部署边界与 meta CSP**：Pages 不提供自定义响应头，CSP 只能走 `<meta http-equiv>`，因此缺 `frame-ancestors`、`report-uri`、`sandbox`；为 MathJax/提示块保留 `style-src 'unsafe-inline'`，为 Pagefind 保留 `script-src 'wasm-unsafe-eval'`、`worker-src blob:`，字体允许 `data:`。静态站点无登录态/敏感表单，且外置脚本有 SRI，按现有边界接受；若壳仓/代理可设响应头，建议另加。
2. **主题信任边界**：`templates/`、`zola.toml`/站点身份、内容 front matter 与 `i18n/` 由站点维护者控制；`page.content`/`section.content`、`pubinfo`、figure body 的 `| safe` 以及 `source_url`/`prev-next` 等链接依赖内容层自律（`content/docs/reference.md` 已声明）。内容侧若需接收不可信作者，应在内容生成/审核层做 HTML 清洗或收紧模板。
3. **CI 浏览器 `--no-sandbox`**（SEC-084-08）：临时 runner 上的取舍；自托管 runner 需重新评估。
4. **`compat.yml` 未钉版最新 Zola**（SEC-084-09）：兼容巡检目的；已隔离权限，要求保持。
5. **可复用部署工作流的子模块自动同步**：`deploy-pages.yml` 的 `sync` 作业在调用方显式启用 `sync-submodules` 时以 `contents: write` 将配置了 `branch = main` 且 URL 为 `https://` 的子模块同步到远端 `main` 并推送 `[skip ci]` 提交；上游 `main` 是信任根（ADR-0064），调用方仓库 `.gitmodules` 亦为信任配置；非本轮缺陷。
6. **可选 `tests/deploy-gates.sh`**：`deploy-pages.yml` 在调用方站点仓库存在该脚本时执行（构建作业权限 `contents: read` + `pages: read`）；脚本来自站点仓库（与站点内容同信任级），不属于主题仓代码，提醒审查站点仓库脚本来源。
7. **第三方产物仅锁哈希/OSV，未逐行审阅压缩代码**：`static/mathjax/**`、`littlefoot.js`、`medium-zoom.min.js`、字体、`tests/vendor/axe-core/axe.min.js` 由 `THIRD-PARTY.lock` 钉版并做哈希/许可核对；`littlefoot` 压缩实现内部使用 `innerHTML` 构造气泡（上游 4.1.4 行为，输入为已渲染脚注 DOM），按许可与上游维护处理，未做源码级逐行审计。
8. **Zola 二进制供应链**：CI 由 `taiki-e/install-action`（action SHA 钉版，版本 v2.91.3）按 `zola@0.23.6` 安装上游二进制；与 Pagefind 不同，未对 Zola 发布资产做仓库内 SHA-256 校验；沿用既有接受口径。
9. **符号链接在构建输出/清理侧**：构建器与拷贝逻辑已拒绝/限制符号链接，但 `prune`/`install-check` 的本地临时删除路径信任本地目标目录；仅本地 CLI 使用，不列缺陷。

## 6. 与 2026-12-23 历史审计的交叉复核

| 历史项 | 本轮独立复核（基线 95ac726） |
| --- | --- |
| SEC-23-01 同仓 actor 标签例外 | `pins.yml:54-70` 仍在位：同仓 `v*` 仅核对标签存在，跨仓仍强制 40 位 SHA；钉版格式静态检查通过 |
| SEC-23-02 `deploy-pages` 输入边界 | 在位：`WINDOW_MIN ≤ 720`、`INTERVAL 1..3600`（`deploy-pages.yml:101-106`）、`theme-path` 拒绝空/绝对/`..`/反斜杠（202-210） |
| SEC-23-03/04/05 壳仓项 | 壳仓文件不在主题仓，无法在本次范围核验（范围外）；未直接采信历史结论 |
| SEC-23-06 issue/PR 模板与 dependabot | 主题侧在位：`.github/ISSUE_TEMPLATE/` 3 件、`PULL_REQUEST_TEMPLATE.md`、`dependabot.yml`；壳仓侧范围外 |
| SEC-23-07 docs 归档标注 | `docs/README.md` 明确标注历史档案与当前 `content/docs/` 入口，在位 |
| SEC-23-08 `sepctl-site` 数学/参考文献构建缺陷 | 修复代码仍在位：`escaped_at` 奇数反斜杠判定、未引用脚注可达性裁剪；对应单测随 57 项 `sepctl-site` 单测通过；`fixtures`/`jsonld` 通过 |
| 历史“模板/搜索 DOM/URL 白名单/权限/供应链/构建器输入边界无问题”结论 | 大部分独立复核一致；但本轮新增发现 GitBook 路径包含缺口（01）、CI `matrix.run` 表达式注入（02）、Windows 下 linkcheck/server/audit 路径包含缺口（04/06）、CI 未钉 choco（03）、alias TOML 未转义（05）、合并 JUnit XML 未转义（07）；历史报告的“PR 本来就能改 workflow”前提不能覆盖表达式注入加固口径 |

## 7. 建议（均未实施）

1. **P0（路径包含）**：修复 SEC-084-01：在 `gitbook::walk_files` 统一拒绝含 `\`/控制字符的文件名（与 `sepctl-site/src/main.rs` 的 `walk_dir` 同口径），并对 markdown 输出路径调用 `safe_relative`/输出根包含校验；补充 `#[cfg(unix)]` 回归测试（含反斜杠文件名/目录名越界用例），纳入 `security.rs`。
2. **P0（CI 注入）**：修复 SEC-084-02：删除 `run: ${{ join(matrix.run, ' ') }}` 的直接插值；改为将 JSON 经环境变量传给固定解析器（如 `sepctl gates --run`），或只让 matrix 传递经校验的 gate id、由固定命令表执行；保留 `--verify` 并考虑拒绝命令参数中的 shell 元字符。修复后同步更新 `gates.toml` 头注释的安全边界说明。
3. **P1（供应链）**：SEC-084-03 去掉未钉版 `choco install unzip`，改用 Windows 自带 `Expand-Archive`/预装 `unzip`，或固定包版本并校验 checksum；按 R2 主仓口径把 `taiki-e/install-action` 升到 v2.91.6 并复核 pins。
4. **P1（Windows 路径包含）**：统一 `sitecheck::resolve`、`audit::local_exists`、`browser::server::resolve` 的路径校验：先拒绝 `Component::Prefix`/`RootDir`/反斜杠与控制字符，再在写入/读取前 `canonicalize` 并断言位于 `site_dir`/`root` 内；为 Windows 增加 `C:foo`、`%5c..`、`%3a` 用例。
5. **P2（输出编码）**：SEC-084-05 改用 `toml_string` 输出 alias 并对异常目录名做白名单；SEC-084-07 复用 `xml_escape` 转义 JUnit XML 的 `id`/`message`；为两处补单测。
6. **P2（防御性加固）**：`sep.href` 增加可选的 scheme 允许清单（或所有调用点统一经已经过验证的 helper），覆盖 `source_url` 与 `prev/next link` 等当前依赖内容层信任的入口；对 `i18n` 站点配置覆盖值也加入与字典相同的引号/反斜杠校验。
7. **P3（治理）**：将新增回归（GitBook 反斜杠、CI matrix 注入、Windows 路径、JUnit 转义）纳入门禁；在壳仓/反代可用时补响应头 CSP（`frame-ancestors` 等），保持 `tests/browser/allowlist.toml` 与 `tests/links/allowlist.toml` 到期复核。

## 8. 未覆盖限制与声明

- 本报告基于钉定提交 `95ac726` 的静态读码与本轮**本地 Windows 环境**临时解包验证；未执行线上浏览器全量扫描、未部署、未修改主题仓/主仓其它文件、未提交或推送。
- 未运行 clippy/fmt/cargo-deny、未在 Linux 执行 Unix-only 测试、未在真实 GitHub Actions runner 执行工作流；相关检查结果以本轮实际运行项为限。
- 未对第三方压缩/二进制资产（MathJax、littlefoot、medium-zoom、axe-core、woff2 字体等）逐行审阅；仅验证锁哈希（`sepctl lock` 15 组通过）与 OSV 查询（231 Cargo 包 + 7 npm 组件 0 命中），OSV 不等于无漏洞证明。
- 未完成 GitHub API 在线 tag→SHA 映射核验（匿名限流）；仅静态确认全部外部 `uses:` 为 40 位小写 hex 且 `pins.yml` 守卫存在。
- 未审计壳仓 `taophilosophy.github.io` 及其部署脚本；未审计下游 SEP-CN 内容仓/实际线上产物；未评估具体部署环境的网络/主机安全。
- 未宣称本仓“符合”CWE Top 25、NIST SSDF、OWASP ASVS/WSTG、GitHub Actions Security Hardening 或任何标准的全部条款；提及基线仅用于检查口径与加固参考，未做条款级逐条核证。 findings 处置中 `CONFIRMED_DEFECT` 表示本轮独立复核确认的代码/配置缺陷，最终修复与风险接受由用户决定。
