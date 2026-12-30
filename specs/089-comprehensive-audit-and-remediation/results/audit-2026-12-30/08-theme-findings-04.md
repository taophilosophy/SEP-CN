## ZS-R81｜低｜原编号 CLI-09｜库与二进制职责混淆：`sepctl-site` 与 `sepctl-core` 纯逻辑边界被 stdout 副作用和进程退出破坏

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:599-627, 826-835, 1524; tools/sepctl-site/src/toc_build.rs:250-258; tools/sepctl/src/main.rs:515-523
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：`sepctl` 直接 `use` `sepctl-site` 作为库在进程内调 `sepctl_site::run`，而 `sepctl-site` 并非为纯库设计：模块级 `pub fn main` 混在 lib target、内部直接 `println!` 输出 pages/sections/alias_rulings/toc.* 行、`main` 直接退出进程。`sepctl` 自己在 main 线程模型里也无法给子库调用捕获 stdout（Rust 标准库不能按线程重定向 fd 级 stdout 给 println! 宏）。
- **影响范围**：所有脚本/CI 对 `sepctl` 和 `sep-site-builder` 命令行接口、stdout/stderr 机器解析与退出码语义的调用。具体后果：未来若 `sepctl` 想在某个 `--format json` 命令里复用 builder 库，builder 内部那些裸 `println!` 会直接毁掉 JSON stdout，而且无法从外层参数关掉。
- **修复建议**：把 `sepctl-site` 的 `run`/`stage_gitbook`/`write_toc_files` 全部改为返回结构化报告（pages、sections、alias_rulings、toc 统计等），不执行任何 println/eprintln；输出完全交给 `sepctl` cmd 层按 format 渲染；`src/main.rs` 更名 `src/lib.rs`。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R82｜低｜原编号 CLN-07｜reports/ 中间副本、火焰图、截图与 --keep 产物只增不减，无保留策略

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/cmd/browser.rs:376-385, 556-590; tools/sepctl/src/cmd/visual.rs:226-241; .github/workflows/gates.yml:274-280, 325-351
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：`reports/` 只在 .gitignore 忽略，没有任何轮转或清理机制。当前仓内 `reports/` 已可见历史遗留的 `bayes-probe/staged-content`、`staged2-content`、`shell-old` 等大批量暂存副本目录。浏览器每次写 json/md/junit 三件套，火焰图每次写 cpuprofile json、folded、svg，visual 每次写 PNG 到 `reports/visual/`。gates.yml 分片上传 artifact 时 `path: reports/` 整目录打包（非只传本次两个文件），merge job 用 `actions/download-artifact` `pattern: browser-*` 下载到 `shards/`。
- **影响范围**：系统临时目录、站点 `public/` 产物目录、宿主/CI 文件系统中的目录联接与符号链接边界、以及主题源素材目录。具体后果：自托管 runner 或复用工作目录的本地任务中 `reports/` 无限膨胀，且旧报告可能被整目录 artifact 打包上传混入分片报告（目前 merge 命令显式传两个文件名暂未误读，但目录污染脆弱）。
- **修复建议**：清理无关历史遗留目录；上传 artifact 改为精确路径列表（`reports/browser-mobile.json`、`reports/browser-nojs.json` 等分别命名 artifact，no-js 单独 artifact 或不混入 matrix 报告目录）；为本地报告输出提供 `--clean-report-dir` 或文档定期清理说明。
- **实测状态与置信度**：静态精读与工作树目录抽查确认（reports/ 未入库，属本地垃圾堆积）。置信度高。


## ZS-R83｜低｜原编号 COR-13｜root_dir 白名单放行一切点开头的目录与未核实的 script/，并按未跟踪文件误伤本地开发

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/root_dir.rs:65-74, 108-115, 141-190
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：`dir_allowed` 最后一条是 `name.starts_with('.')`；`IGNORED_DIRS` 包含 `script` 但 .gitignore 中没有 `script/` 条目；`check` 直接 `read_dir` 扫工作树，不区分 git 跟踪文件与 gitignored 本地文件（例如 .gitignore 里允许的 `zola` 二进制、本地 `.env`）。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：PR 在根目录新建 `.secrets/`、`.cache/`、`.tmp/` 等任意目录全部通过 root-dir 门禁，白名单规则被前缀豁免架空；开发者本地存在 `.env` 或 `.gitignore` 忽略的 `zola` 二进制时跑 `sepctl root-dir` 反而报红。
- **修复建议**：去掉 `name.starts_with('.')` 通配，点目录也走显式白名单；`script` 若确属忽略产物目录则补进 .gitignore 并核对名称（是否为 `scripts/` 笔误）；可选按 `git ls-files` 或 `git check-ignore` 区分版本库内容与本地忽略文件（本地忽略物只告警不入 CI 红）。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R84｜低｜原编号 ENG-03｜默认 `cargo tree -p sepctl` 边界声明实测成立，但浏览器 feature 即使禁用 fetcher 仍拉入 reqwest/hyper 大依赖树

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/Cargo.toml:9-10; tools/sepctl/Cargo.toml:23-40; tools/sepctl-browser/Cargo.toml:18-30; tools/sepctl-browser/src/launch.rs:5-7
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：隔离实测 `cargo tree --locked --manifest-path tools/Cargo.toml -p sepctl --edges normal`（默认 features，default=[]）：依赖树中确实不含 `chromiumoxide`、`tokio`、`reqwest`、`tiny_http`——这条架构声明经实测属实（但含非可选的 `sepctl-site` 与 `regex`）。开启 `--features browser` 后 tree 含 chromiumoxide、tokio、tiny_http，并且即使 `chromiumoxide` 声明了 `default-features = false`、launch.rs 注释说“不用 chromiumoxide 的 fetcher”，`cargo tree` 和实际编译日志仍包含 `reqwest v0.13.5`、`hyper`、`tower-http` 等（chromiumoxide 内部非可选依赖 reqwest，不因禁用 fetcher 而消失）。另外 `Cargo.toml` 的 feature `tokio = ["dep:tokio"]` 单独暴露了一个不构成完整子系统语义的裸 feature。
- **影响范围**：`tools/` workspace 编译、跨平台（Windows gnullvm / Linux / macOS）工具链安装、lint 覆盖与开发者本地测试体验。具体后果：默认文本门禁编译链确实轻量（这点设计有效）；但引入 browser feature 时依赖面比注释预期重（reqwest 网络栈照样编），冷编译缓存成本比“只用 chromiumoxide CDP”直觉更高。
- **修复建议**：保持默认 `browser` feature 关闭的设计；在文档中如实记录 chromiumoxide 0.9.1 即便关默认特性也会传递 reqwest（不要用 `default-features = false` 暗示砍掉了网络栈）；清理未被使用的 `tokio` 独立 feature 键或说明用途。
- **实测状态与置信度**：cargo tree --locked 与编译日志实测确认。置信度极高。


## ZS-R85｜低｜原编号 ENG-05｜Cargo 依赖与工具链环境配置细节：`tools/.cargo/config.toml` 平台特定配置基本合理，但依赖版本声明不统一、`[env]` 非强制与 CI 编译参数不共享

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/.cargo/config.toml:1-14; tools/sepctl-site/Cargo.toml:21-25; tools/sepctl-core/Cargo.toml:14-25; tools/Cargo.toml:14-20
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：（1）`.cargo/config.toml` 把 gnullvm 的 linker 与 `-Wl,/Brepro` 放在 `[target.x86_64_pc_windows_gnullvm]` 内（只在目标三元组匹配时生效，Linux/macOS/MSVC Windows 不受影响，这部分做法正确），但 `[env]` 的 CC/CXX/AR 默认 `force = false`——如果开发机环境变量已预先设置同名值，注释“固定链接器”的预期不会覆盖环境值。（2）依赖版本在 workspace 中未统一用 `[workspace.dependencies]` 管理：`sepctl-site` 用 `regex = "1.13.2"`、`serde = { version = "1" }`、`serde_json = "1"`（宽版本），其它 crate 用精确到补丁位的 `serde = "1.0.230"`、`toml = "1.2.3"` 等（在 caret 语义下同样是可浮动到兼容新版，表面写死小版本给人“已精确钉版”错觉，实际 `1.0.230` 是 caret 范围允许 1.1/1.0.x 以上直到 2.0——注释说 `--locked` 锁依赖成立，但改 Cargo.toml 时版本要求并不精确）。
- **影响范围**：`tools/` workspace 编译、跨平台（Windows gnullvm / Linux / macOS）工具链安装、lint 覆盖与开发者本地测试体验。具体后果：`Cargo.toml` 里看似写死的补丁版本号（如 `toml = "1.2.3"`）在语义上仍是范围依赖，依赖统一性靠 Cargo.lock 维持；多人并行添加依赖时容易出现同一 crate 多套声明格式。
- **修复建议**：改用根 `[workspace.dependencies]` 集中声明（版本用统一格式如 `"1.0.230"` 或 `"1"` 但统一口径并明确“锁版本靠 Cargo.lock + --locked”）；若确有固定交叉编译工具链诉求，在 `[env]` 加 `force = true`（仅限确定部署了 llvm-mingw 的 CI 配置）或在文档说明 config 依赖系统 PATH。
- **实测状态与置信度**：manifest 精读与 Cargo 语义核对确认。置信度高。


## ZS-R86｜低｜原编号 ENG-07｜`Cargo.lock` 存在多版本重复依赖，供应链漏洞扫描范围外依赖版本浮动点明确

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/Cargo.lock（全文件解析统计）
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：脚本解析 `tools/Cargo.lock`：共 231 个包；存在 10 组同名不同版本包：`syn` 2.0.119 与 3.0.10（clap_derive/serde_derive 用 syn 3，scraper 的 cssparser-macros 等仍用 syn 2）、`digest` 0.10.7 与 0.11.3（连带 `block-buffer`/`crypto-common`/`cpufeatures` 双版本；项目直接用的 `sha2` 只有 0.11.3 一个版本）、`base64` 两版、`getrandom` 两版、`windows-sys` 0.61.2 与 0.101.0 等。版本号与锁文件本身健全（sha256 checksum 由 Cargo.lock 锁定并配合 `--locked` 工作）。
- **影响范围**：`tools/` workspace 编译、跨平台（Windows gnullvm / Linux / macOS）工具链安装、lint 覆盖与开发者本地测试体验。具体后果：两份 `syn` proc-macro 同时编译增加 CI 冷编译时间与二进制元数据体积；无 bans 配置时重复版本会随依赖增加继续累积（与 GAT-17 关联）。
- **修复建议**：通过 `cargo tree --duplicates --locked` 找出是谁拉入 digest 0.10（常见于某 hash/hmac 依赖）与 syn 2（scraper/cssparser 链），评估升级 scraper 版本或减少非必要 scraper 在文本核心中的使用面（scraper 在 sepctl-core 里为 HTML 解析主力，保留合理，则接受并记录在 deny.toml bans 的显式跳过清单）。
- **实测状态与置信度**：Cargo.lock 解析统计确认。置信度高。


## ZS-R87｜低｜原编号 ENG-08｜发布元数据版本三套互不同步（Cargo workspace 1.0.0、sepctl-site 0.1.0、主题/CHANGELOG/CITATION v3.x），CLI --version 不反映主题版本

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/Cargo.toml:15-17; tools/sepctl-site/Cargo.toml:4; tools/sepctl/src/cmd/version.rs:1-4, 19-20
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：workspace 四个 crate 中三个 `version = "1.0.0"`、`sepctl-site = "0.1.0"`，而主题仓库按 v3.x 语义化版本发布（`version-check` 文档要求对 CHANGELOG 与 CITATION 3.x 版本，却不查 Cargo.toml）。`sepctl --version` 输出 clap 默认的 `CARGO_PKG_VERSION` 即 `1.0.0`。
- **影响范围**：`tools/` workspace 编译、跨平台（Windows gnullvm / Linux / macOS）工具链安装、lint 覆盖与开发者本地测试体验。具体后果：现场排障时让用户运行 `sepctl --version` 只能拿到 `1.0.0`，无法判断用户跑的是对应主题 v3.1 还是 v3.2 的工具，也看不出构建器 schema 版本。
- **修复建议**：统一 workspace 版本号（`sepctl-site` 改 `version.workspace = true`）并决定它与主题版本同步还是独立发版；把主题版本与 git commit（CI 通过 env 注入构建或 build.rs 读固定发布文件）嵌入 `--version` 长输出（如 `sepctl 3.2.0 (theme preset schema vX, commit ...)`）；`version-check` 顺带核对 workspace version。
- **实测状态与置信度**：manifest 与 cmd 代码确认。置信度高。


## ZS-R88｜低｜原编号 ENG-09｜Rustdoc/注释腐化面广（跨 crate 数字、职责、优先级、常量数多处失真）

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/Cargo.toml:5; tools/sepctl-core/src/lib.rs:3-16; tools/sepctl-core/src/gates.rs:120-127; tools/gates.toml:12-16; tools/sepctl/src/proc.rs:1-8, 211; tools/sepctl-core/src/fixtures/mod.rs:19-23, 1938; tools/sepctl-site/src/toc.rs:9-10, 435-436
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：核实到的代表性注释失真：workspace 4 个成员注释写 3 个；`sepctl-core/src/lib.rs` 的模块清单列了 13 个模块却漏掉后来加的 `metrics`、`report_merge`、`sitecheck`、`sitemetrics`、`theme_contract`；`gates.rs` 的 `EXPECTED_GATE_COUNT` doc 只讲到 19 号 gate，gates.toml 头注释写“现在 20”，而常量实际已是 21（常量与代码自洽为 21，两处人读注释都没跟上）；proc.rs 注释写“必须有超时”但有无超时入口；fixtures 注释多处说“16 case / 49 断言”而后文常量已是 31 case / 170 断言；toc.rs 头注释还写 `extra_entries` 兜底而代码已移除该组。
- **影响范围**：`tools/` workspace 编译、跨平台（Windows gnullvm / Linux / macOS）工具链安装、lint 覆盖与开发者本地测试体验。具体后果：注释原本是为了防止“改代码忘改规则”写的长解释，但长注释没有测试钉住反而成为新的误导源（本次审计多次遇到代码行为比注释更差或注释声称的机制根本没接线的情况）。
- **修复建议**：删除“复述当前数字/当前临时阶段状态”的易腐注释（如“本轮”“现在 20 条”“16 case”），让数字由常量与 `--list-cases`/self-check 输出；长期架构决策放进 ADR 文档链接；对宣称的行为不变量写成单元测试（如“gate 条数与注释一致”不必测，直接不写具体数在注释里）。
- **实测状态与置信度**：逐处比对代码与注释确认。置信度高。


## ZS-R89｜低｜原编号 GAT-11｜root-dir 作为 CI 门禁对工作树未跟踪与 gitignored 文件无差别判错，却对点开头的任意目录放行

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/root_dir.rs:141-193; .gitignore:1-17
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：`root_dir::check` 用 `fs::read_dir` 检查当前文件系统，未过滤 `.gitignore` 忽略项。`.gitignore` 中明确允许的根目录文件如 `zola`（Vercel 本地下载的二进制）、`nul`（Windows 保留设备名说明）不在 `WHITELIST_FILES` 中——本地一跑过 Vercel 或工具下载，`sepctl root-dir` 门禁即报红；反之 `dir_allowed` 对 `.` 开头任意目录放行（与 COR-13 同源）。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：CI（干净 checkout）与本地开发结果不一致，诱导开发者给本地跑门禁加绕过，或者为通过本地门禁把垃圾塞进 `.` 开头目录逃避检查。
- **修复建议**：用 git 视角区分“入库根目录纪律”（用 `git ls-files --cached --others --exclude-standard -z` 在根层枚举）与“本地可写临时物”，保证 CI 与本地同一规则；收紧点开头的目录通配。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R90｜低｜原编号 GAT-21｜THIRD-PARTY.lock 自写解析器对非法 count 行静默跳过文件数校验

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/lock.rs:256-285, 293-345
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：`parse_lock` 对 `count` 行执行 `value.1.trim().parse::<usize>().ok()`——若锁文件中某组 `count` 行格式不符纯十进制整数（如带注释 `count = 108 # files` 或误写浮点），结果变成 `None`。`verify_with` 中计数比对是 `if let Some(expected) = entry.count { ... }`，`None` 时不报任何错误直接跳过文件数比对（只比聚合 hash——删了一个通配文件仍会改变聚合 hash，因此篡改文件仍会被 hash 抓到；只有“新增一个不在聚合内的文件？”不，新增文件也在 glob 内改变 hash——真正影响是注释宣称的 count 独立校验在坏格式时静默失效且无告警；另重复 `[group]` 块后块覆盖前块静默）。聚合算法本身用相对 posix 路径排序+逐文件 sha256 再 sha256，密码学强度足够，属于设计良好部分。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：`count` 校验声称“少一个文件或文件数变化时给出明确数量诊断”，但 `count` 行解析失败时不报错也不提示解析失败，只是静默退回 hash 比对（仍能防内容篡改，但损坏的锁文件行得不到诊断）。
- **修复建议**：`count` 行存在但解析失败时记录一条 `lock/bad-count` error Finding；`parse_lock` 发现同一组名第二次出现时告警重复定义。
- **实测状态与置信度**：代码精读确认（同时核实了单纯漏文件仍会被 hash 抓到，未夸大其安全后果）。置信度高。


## ZS-CI-01｜高｜原编号 CI-01｜main 无评审与必过检查强制，tag 完全无远端保护（含 `v3` 与不可变发布标签）

- **统一处置状态**：平台 tag 保护已建（ruleset 30870399 deletion＋non_fast_forward，rulesets 08/03 平台核验）；不加 required_status_checks 以保持直推工作流

- **严重度**：高
- **位置**：commit `e65d68da` 远端仓库设置；`.github/CODEOWNERS:1-9`；`GOVERNANCE.md:5,14,29-32`；`.github/workflows/release.yml:169-178`
- **证据**：
  - 只读执行 `gh api repos/taophilosophy/zola-sep/rulesets` 仅返回 1 条规则集：`main-protection`（id `30830967`），其 `rules` 只有 `deletion` 与 `non_fast_forward`，`bypass_actors: []`；详情确认条件仅 `~DEFAULT_BRANCH`。
  - `gh api .../branches/main/protection` 返回 404 `Branch not protected`；因此没有 `pull_request` 评审要求，也没有 `required_status_checks`。
  - 不存在 `target: tag` 的 ruleset（`includes_parents` 默认包含父组织规则集，返回结果仍仅此 1 条）。
  - `gh api .../git/refs/tags/...` 与 `git ls-remote`（只读）实测：`v3`、`v3.1.0`、`v3.0.1`、`v3.0.0`、`v2.2.7`、`v2` 均为 lightweight tag（直接指向 commit，无 GPG 签名对象）；`release.yml:177-178` 用 `git tag -f` + `git push -f` 强推 `v3`，仅靠本地 `merge-base --is-ancestor` 防回退（`release.yml:170-175`）。任何人用写权限令牌也可在本地绕开这段脚本直接强推或删除远端 tag。
- **影响**：
  - 维护者或有写权限的被盗令牌可直接向 main 推入未过 CI 的提交（尽管演示站 Pages 还有 `workflow_run` CI 绿门，但代码仓完整性失去防线），也可绕过 `GOVERNANCE.md` 与 `CODEOWNERS` 宣称的审批流程自合并 PR。
  - `v3.1.0` 等不可变版本标签可被删除或移到别的提交（供应链篡改风险）；下游以 git submodule 钉 tag 的用户若按标签名重新拉取会拿到不同代码。`v3` 移动标签一旦被人为移到非祖先位置，`release.yml` 会拒绝发布（fail-closed），但需要人工介入修复。
- **修复建议**：
  - 在现有 ruleset 或新建 ruleset 中为 main 增加 `required_status_checks`（纳入 `build` 的各门禁或汇总检查）与 `pull_request`（至少 1 名评审、开启 `require_code_owner_review` 视团队规模决定），防止直接推红 main。
  - 新建 tag ruleset：匹配 `refs/tags/v*`（或至少 `v[0-9]*` 与 `v`），禁止 `deletion` 和 `non_fast_forward`（更新），需要更新 `v3` 时用受控 GitHub App/特定 bypass actor 白名单放行，或用独立分支/发布环境保护；发布 tag 建议改用签名 annotated tag。
- **实测状态**：已通过 `gh api` 只读实测确认当前配置；未做任何修改或推送测试。


## ZS-CI-02｜高｜原编号 CI-02｜`cache-enabled` 防投毒开关未接线（永远开启）；5 条 code scanning 高危/中危告警仍 open

- **统一处置状态**：部分已修复（Z4 提交 08ec100 已收紧 site-build cache 与 checkout 边界）；主题 5 条 open 告警待合并推 main 后复测，残余误报按第 9 题授权凭证据书面 dismiss

- **严重度**：高
- **位置**：`.github/actions/site-build/action.yml:25-28,47-57`；`.github/workflows/pages.yml:35-49,65-72`；`.github/workflows/deploy-pages.yml:169-185,232-242`
- **证据**：
  - `site-build/action.yml:26` 注释写“调用方按‘仅受信 main push 才缓存’控制”，`:50` 注释写“只有受信的 main push 才允许写缓存，其余路径整步跳过（连恢复也不做）”，`:52` 条件为 `if: inputs.cache-enabled != 'false'`。
  - 全仓检索 `cache-enabled`：只有 `site-build/action.yml` 自身定义和默认值 `"true"`，**`pages.yml`（66-72 行）和 `deploy-pages.yml`（235-242 行）调用 `site-build` 时都没有传 `cache-enabled`**。因此两处都取默认 `"true"`，缓存步骤（`Swatinem/rust-cache`）始终执行。
  - `pages.yml` 的 `site-build` 第 72 步编译并运行 checkout 出的代码（`cargo run --locked --release ...`）。`pages.yml` checkout 的 ref 表达式为 `${{ github.event_name == 'workflow_run' && github.event.workflow_run.head_sha || github.sha }}`（`pages.yml:47`），在 `workflow_dispatch` 分支上解析为 `github.sha`。
  - 只读调用 `gh api "repos/taophilosophy/zola-sep/code-scanning/alerts?state=all"` 实测 open 告警共 5 条（均在 `e65d68d` 的 `refs/heads/main` 上）：
    - #16 `actions/cache-poisoning/poisonable-step`（high）→ `.github/actions/site-build/action.yml:72`
    - #17 `actions/cache-poisoning/poisonable-step`（high）→ `.github/workflows/pages.yml:65`
    - #18 `actions/untrusted-checkout/medium`（medium）→ `.github/workflows/deploy-pages.yml:179`
    - #19 `actions/untrusted-checkout/medium`（medium）→ `.github/workflows/pages.yml:44`
    - #20 SonarCloud `githubactions:S7631`（high）→ `.github/workflows/pages.yml:45`（fork 代码在特权上下文检出）
  - `action.yml:47` 注释引用的 `#268/#271/#272` 在当前 API 返回的 1–20 号告警列表中不存在（应是 PR 评论/issue 编号或旧告警号），而对应的代码扫描规则并未关闭，告警仍处 open 状态且未见 dismiss 理由。
- **影响**：
  - `workflow_dispatch` 重放非受信提交或未来调用方传入非受信 ref 时，编译产物会被写入 `shared-key: site-build` 的缓存，后续 main 构建可能恢复被污染的编译产物。
  - `deploy-pages.yml` 是下游站点仓库调用的可复用工作流：若下游站点仓库在 `pull_request` 事件调用它（本工作流本身不限定事件），`github.sha` 为 PR 合并提交（含 fork PR 不可信代码），同样带着默认开启的 `cache-enabled` 执行 `site-build`。虽然 GitHub Actions 对 `refs/pull/*` 缓存有作用域隔离、fork PR 不能直接覆盖 main 分支缓存（CodeQL #18 的 untrusted-checkout 告警在此属于平台缓存模型下的中低实际风险），但 `cache-enabled` 设计上要求调用方关闭缓存却完全没关，使防投毒承诺落空。
  - 5 条 open 安全告警挂在仓库安全页，形成“已修复”的假印象。
- **修复建议**：
  - 在 `pages.yml` 调用处显式传 `cache-enabled: ${{ github.event_name == 'workflow_run' && github.event.workflow_run.event == 'push' }}`（或直接默认 `"false"`，Pages 构建频率低，Rust release 冷编译成本远小于投毒风险）；`deploy-pages.yml` 中传 `cache-enabled: ${{ github.ref_name == github.event.repository.default_branch && github.event_name == 'push' }}`。
  - 对 open 告警逐条处置：修代码消除的等下次扫描自动关闭；确认误报的（如 `pages.yml` 已校验 `workflow_run.event == 'push'` 且 checkout `head_sha`）在 GitHub 安全页填写明确 dismissal reason，并在仓内留档。
- **实测状态**：`gh api` 只读核实 open 告警编号、规则、路径、行号与 commit；代码路径静态追踪确认 `cache-enabled` 无调用方传值。


## ZS-CI-03｜中｜原编号 CI-03｜`pages.yml` 的 `workflow_run` fork 伪造已阻断，但手动 dispatch 绕过 CI 且存在旧提交乱序覆盖风险

- **统一处置状态**：整改中（Z4 分支/主代理收口，合并后回填 SHA）

- **严重度**：中
- **位置**：`.github/workflows/pages.yml:10-23,35-49,74-83,95-104`
- **证据**：
  - 防 fork 伪造（正面）：`if` 要求 `github.event.workflow_run.conclusion == 'success' && github.event.workflow_run.event == 'push'`（37 行），`on.workflow_run.branches: [main]`（15 行），checkout 固定用 `github.event.workflow_run.head_sha`（47 行）。GitHub 的 `workflow_run` 只对同一仓库内的工作流触发，fork 仓库 push 不会触发上游 `build`；上游收到 fork PR 触发 `build` 时其 `event` 是 `pull_request`，被 37 行排除。
  - `gh api .../environments/github-pages/deployment-branch-policies` 实测仅允许 `main`（custom branch policy，protected_branches=false），`deploy` 作业绑定 `environment: github-pages`（96 行）；`gh api .../pages` 确认 `build_type: workflow`、`https_enforced: true`。非 main ref 的 dispatch 会在 deploy 作业被环境策略拦截（但 build 作业已先跑完）。
  - 手动 `workflow_dispatch` 分支：`pages.yml:36` `github.event_name == 'workflow_dispatch' || (...)` —— 在 main 上手动 dispatch 时，`github.sha` 是当前 main 最新提交，**不检查该提交是否已有 CI success**（若 main 刚推入红 CI 的提交，CI 尚未跑完或失败，dispatch 可直接构建上线）。
  - 乱序部署竞态：`concurrency: group: pages, cancel-in-progress: false`（21-23 行）只保证一次跑一个部署，顺序按 CI 完成先后排队。若提交 A（旧）的 CI 耗时较长、提交 B（新）CI 先完成：Pages(B) 先部署，随后 CI 才完成的 A 触发 Pages(A)，把线上回退到旧提交 A。部署前没有任何 `head_sha` 与远端 `main` tip 比对的步骤（仅把 sha 写入 `build-info.json`）。
  - 实测运行历史印证失败跳过逻辑正常：commit `659273c7` 的 `build` 失败时，对应 `Pages`（workflow_run）结论为 `skipped`（2026-12-29T22:53:56Z）；当前线上 `build-info.json` 为 `e65d68da`（最新 HEAD）。
- **影响**：需要写权限或 Actions 写权限令牌才能触发（外部攻击者不可直接利用，故评中），但一旦触发或遇到密集推送，会出现绕过 CI 上线或短暂/持续回退线上演示站（后续新提交推送可自愈乱序回退）。
- **修复建议**：
  - `workflow_dispatch` 路径也校验目标 sha 在 `main` 上存在成功的 `build` push run（复用 `release.yml:92` 的查询逻辑，或加 input 允许显式确认跳过重放）。
  - 部署前增加一步用 `gh api repos/.../commits/main --jq .sha`（或 `git ls-remote origin refs/heads/main`）比对本次构建 sha，若不是当前 `main` tip 则跳过上传/部署（或在 deploy 前重新检查）。若允许取消进行中的旧构建，可配合 `cancel-in-progress: true` 减少排队。
- **实测状态**：配置、环境策略、近 40 次运行记录与线上 `build-info.json` 均已只读实测。


## ZS-CI-04｜中｜原编号 CI-04｜`release.yml` 先推远端 tag 再做全部校验；不支持 SemVer 预发布；发布顺序与文档口径不一致

- **统一处置状态**：已修复于隔离分支（Z4 提交 51fc858 release.yml 先校验后写远端、精确 CI、先 Release 后原生快进 v3），待合并实测发 v3.2.0

- **严重度**：中
- **位置**：`.github/workflows/release.yml:13-21,44-109,117-155,158-186`；`GOVERNANCE.md:13-14`
- **证据**：
  - 顺序倒置：`release.yml:70-76` 在 `VERSION_INPUT` 非空时执行 `git tag "${tag}"` 并 `git push "${remote}" "${tag}"`；而 semver 正则在 `:80`、main 祖先检查在 `:88`、CI 成功检查在 `:92-100`、画廊检查在 `:109`、CHANGELOG 段落检查在 `:146-154`。任一步失败时，远端 tag 已被创建并留在仓库里。
  - `workflow_dispatch` 默认 `github.sha` 是触发时所选 ref 的提交：若在有写权限的操作下对非 main 分支 dispatch，tag 先被推到远端（指向非 main 提交），随后 `:88` `merge-base --is-ancestor` 失败退出，脏 tag 遗留在远端。又因 `on.push.tags: ["v*"]`（15 行）匹配任意 `v*`（如 `v1.2`、`vfoo`），非严格 tag 推送也必然触发一次必失败的工作流运行。
  - SemVer 预发布被拒：`:80` 正则 `^v[0-9]+\.[0-9]+\.[0-9]+$` 拒绝 `v3.2.0-rc.1` 等预发布版本，与 `GOVERNANCE.md:12` 宣称遵循 SemVer 2.0.0 矛盾。
  - CI 前置判断脆弱：`:92` `gh run list --workflow build --commit "${sha}" --limit 20 --json conclusion` 包含所有事件（push / pull_request / workflow_dispatch）的 run；`:93` 只要有任一 `"success"` 即过第一关，`:97` 只要任一结果匹配 `failure|cancelled|timed_out|action_required|stale` 就整体拒绝。同一提交如果曾因 flaky 失败过一次、重跑后已绿，仍会因历史 failure 记录被拒绝（且重跑越多、窗口 20 条也刷不掉）。
  - 发布动作顺序与幂等：`:177-178` 先强推移动标签 `v3` 到远端，`:181-185` 才创建或编辑 GitHub Release。若 `gh release create` 失败，`v3` 已先行指向目标提交。已存在的 tag 若已存在，`:72` 跳过本地打 tag，但不会核对本地/远端 tag 是否指向预期的 `main` 历史版本内容差异之外的异常。
  - 版本一致性校验缺口：只从 CHANGELOG 找任意同名段落（`:126-142`），**不比对 `CITATION.cff` 的 version，也不校验 tag 是否等于 CHANGELOG 顶部已发布条目**，与 `GOVERNANCE.md:14` “tag 必须与 `CHANGELOG.md` 顶部条目一致”不一致。若误重跑旧版本 `3.0.1`（tag 已存在），虽会被 `v3` 单调检查（`:172`）拦住回退，但若未来手动改了 `v3` 指向，Release body 会被旧 CHANGELOG 段落覆盖。
  - 发布资产与 attestation：实测 `gh api .../releases` 11 个 Release 全部 `assets: []`（纯源码发布，无构建二进制，也无 SLSA/provenance attestation 或 SBOM；GitHub 自动生成的 source zip/tarball 由平台按 tag 当前指向即时生成——tag 可强推意味着源码归档内容也随之可变）。
- **影响**：发布失败留下远端无效 tag 后，修复 CHANGELOG 再推同名 tag 会遇到“tag 已存在且指向旧提交”的冲突；发布流程的可追溯性和 SemVer 承诺弱化。
- **修复建议**：
  - 把“创建并推送远端 tag”（`:72-76`）移到所有本地与远端前置校验全部通过之后，放在发布阶段的最后一步（先建 Release 草稿或直接用已有触发 tag 发 Release，成功后再移动 `v3`）。
  - 对 `on.push.tags` 收窄为 `v[0-9]+.[0-9]+.[0-9]+` 与允许预发布的 `v[0-9]+.[0-9]+.[0-9]+-*`（GitHub 标签过滤支持 glob，不支持正则，可用 `v[0-9]*` 加脚本严格校验并同步 CI 检查口径）。
  - 在 meta 步骤中用 `gh run list ... --event push --branch main --json conclusion,event` 查询，要求最新一次 main push run 为 `success`（而不是 grep 20 条历史记录），并用 Python/Rust 解析 JSON 替代 shell grep。
  - meta 步骤增加调用 `sepctl version-check` 并显式传入预期版本比对（改造 `version-check` 支持 `--expect <tag version>`，见 VER-02），同时校验 `CITATION.cff` 与 tag 一致；在 CI-01 的 tag ruleset 中禁止修改已发布版本 tag。
- **实测状态**：脚本静态逐行核对；Release API 资产列表、tag 类型与最近 5 次 Release 运行（`v3.1.0` 等 push 触发均 success）已实测；未执行任何 tag 推送。


## ZS-CI-05｜中｜原编号 CI-05｜`compat.yml` 告警 issue 因 label 不存在而必然创建失败；另含子串版本比较与 cron 大幅延迟

- **统一处置状态**：已修复于隔离分支（Z4 提交 08ec100 compat 幂等建 label 与查重），待合并

- **严重度**：中
- **位置**：`.github/workflows/compat.yml:51-70,72-110`；`.github/workflows/assets-pins.yml:61-96`
- **证据**：
  - `compat.yml:70` 使用 `--label "compatibility"`，`:110` 使用 `--label "live-site"`。
  - 只读执行 `gh api repos/taophilosophy/zola-sep/labels --paginate` 实测全部标签为：`bug, dependencies, documentation, duplicate, enhancement, github-actions, good first issue, help wanted, invalid, question, wontfix`。没有 `compatibility`，也没有 `live-site`。
  - GitHub CLI `gh issue create --label <不存在的标签>` 在预查 label 阶段报错（`could not add label: 'compatibility' not found`）并退出，不会创建 issue；脚本在 `compat.yml:61-70` 和 `:101-110` 均未加兜底，工作流只会显示一步失败，仓库里不会出现告警 issue。
  - `compat.yml` 上周（2026-12-28）运行结论为 `success`（因当时上游 Zola 构建与线上 URL 都正常，没走到告警步骤），所以这个缺陷目前处于潜伏状态。
  - `live-sites` 监控 URL 列表（`:87-92`）包含仓外主站 `https://taophilosophy.github.io/` 与 `/sitemap.xml`（实测当前均 200）；外部站点故障会在主题仓触发本步骤。
  - `assets-pins.yml:88` 判断“最新”用 `if [[ "$ver" == *"$norm"* ]]` 子串匹配：例如当前版本 `1.530`、上游 tag 归一化后 `1.53` 时会误判“最新”；反之字符串包含关系不具 semver 语义。
  - 定时任务实测延迟：计划为周一 03:23（compat）、03:43（visual）、04:43（pins）、05:17（assets-pins）UTC，2026-12-28 实际启动时间分别为 `11:56:54Z`、`12:23:40Z`、`13:41:43Z`、`14:10:08Z`，均延迟约 8.5–9 小时（GitHub Actions 调度队列延迟，非仓内配置错误，供运维知悉）。
- **影响**：上游 Zola 发布破坏性版本导致构建失败、或演示站挂掉时，维护者收不到 issue 通知，“把悄悄坏掉变成有人收到通知”的核心设计目标失效。
- **修复建议**：在 `gh issue create` 前确保 label 已存在（用 `gh label create compatibility --color ... --force` 与 `gh label create live-site ... --force`，或不传 `--label` 改为在标题加固定前缀），并为告警步骤加失败兜底通知（写入 step summary + `::error`）；长期可在建仓脚本或治理文档中声明所需标签。`assets-pins.yml:88` 改为去掉前缀 `v` 后的精确相等比较（或 semver 比较）。
- **实测状态**：`gh api` 标签列表、周任务运行历史与线上监控 URL 均已实测；未创建测试 issue。


## ZS-CI-06｜中｜原编号 CI-06｜`cargo-deny` 工具未钉版、无 `deny.toml`，只查 advisories 不查许可证与来源；Dependabot 覆盖说明

- **统一处置状态**：已部分修复（Z4 提交 3c58212 新增 deny.toml 与钉版 deny 门禁），待合并实测

- **严重度**：低（供应链中危偏低的配置缺口，评低-中，取低并注明理由）
- **位置**：`.github/workflows/ci.yml:77-99`；`.github/dependabot.yml:22-39`（另参考全仓文件检索）
- **证据**：
  - `ci.yml:94-96` `taiki-e/install-action` 的 `tool: cargo-deny` 未写 `@版本`（对比同文件 `:43` `tool: zola@0.23.6` 钉了版本）。依赖安装动作本身 SHA 已钉，但拉取的 cargo-deny 二进制版本随时间漂移。
  - 全仓 `Glob` 检索确认没有任何 `deny.toml`（`tools/deny.toml` 不存在）。`ci.yml:98-99` 只执行 `cargo deny check advisories`，不检查 `licenses`、`bans`（重复依赖/禁用依赖）和 `sources`（非 crates.io 未知 registry/git 源）。Rust `Cargo.lock` 位于 `tools/Cargo.lock`，没有第三方 crate 进入主题静态分发物（编译期工具），风险面主要是构建工具自身供应链。
  - 纠正任务背景假设：`dependabot.yml:22-23` **已经配置** `package-ecosystem: "cargo"`、`directory: "/tools"`（不是只写 `/` 漏掉 `/tools`），另有 `/` 的 `github-actions` 周更新。实测 `Dependabot Updates` 工作流近期在跑且成功，open Dependabot 安全告警查询结果为空。
  - 第三方 npm 静态产物（MathJax 4.1.3、littlefoot 4.1.4、medium-zoom 1.1.2、axe-core 4.14.1）不在 Dependabot 覆盖内（仓内 `package.json` 仅位于 `static/mathjax/` 字体目录内部，无 lockfile），由 `THIRD-PARTY.lock` 哈希 + 周任务 `assets-pins` 通知覆盖；`assets-pins` 发现新版会开 issue（不带 label，不受 CI-05 影响），但 itself 用子串比较版本（见 CI-05）。
- **影响**：许可证不兼容依赖或未知源依赖引入时 CI 不拦；cargo-deny 新版行为变化可能突然让 CI 变红。
- **修复建议**：`tool: cargo-deny@<当前稳定版本>` 钉版；新增 `tools/deny.toml` 配置 `licenses.allow`（至少含 BSD-2-Clause、MIT、Apache-2.0 等实际依赖许可）与 `sources`，在 `ci.yml` 改为 `cargo deny check advisories licenses sources`（bans 按需要开启）。
- **实测状态**：Dependabot 配置、open 告警列表、文件树均已只读核实。


## ZS-CI-07｜低｜原编号 CI-07｜权限最小化文档失实与若干 workflow 细节瑕疵

- **统一处置状态**：整改中（Z4 分支/主代理收口，合并后回填 SHA）

- **严重度**：低
- **位置**：
  - `SECURITY.md:24`；`.github/workflows/assets-pins.yml:14-16`；`.github/workflows/compat.yml:75-78`；`.github/workflows/deploy-pages.yml:82-83,156-158`；`.github/workflows/release.yml:35-36`
  - `.github/workflows/gates.yml:17,103-109,192-197`；`tools/gates.toml:13-14,21,38`；`tools/sepctl-core/src/gates.rs:134`
  - `.github/actions/site-build/action.yml:21-24,29-32,38,82`
- **证据**：
  - `SECURITY.md:24` 写“CI 全程 `permissions: contents: read`”。实测反例：`release.yml:36` `contents: write`；`assets-pins.yml:16` 与 `compat.yml:58,78` `issues: write`；`deploy-pages.yml:83` sync job `contents: write`；`pages.yml:99-100` 与 `deploy-pages.yml:276-277` `pages: write` + `id-token: write`。按用途拆分权限本身是合理的，但 SECURITY.md 表述失实。
  - `assets-pins.yml:14-16` 把 `issues: write` 放在顶层（全工作流只有 1 个 job，无实际越权扩散，但与 `pages.yml:8` 自述“部署权限按作业级授予”的风格不一）；`compat.yml:76-78` 把 `issues: write` 给了跑 curl 的 `live-sites` 作业，而同文件 `upstream` 作业特意把开 issue 拆到 `upstream-alert`（`:23-24,51-58`），内部模式不一致（curl 仅为固定 URL 网络读取，实际利用面小）。
  - `deploy-pages.yml:156` 同步子模块提交带 `[skip ci]` 并直推默认分支（`:157`），要求站点仓默认分支允许 bot 直推；若站点仓配置了 CI-01 式的严格 required checks，该 push 会被拒。sync job `timeout-minutes: 360`（`:81`）允许最长 6 小时轮询占用 runner。其 `permissions: contents: write` 符合 sync 需求（注释已提醒调用方加 `contents: write`，但 `README.md:54-65` 和 `sitecmd.rs:477` 起的 `INIT_WORKFLOW` 模板均未展示 `sync-submodules` 的权限前提）。
  - `gates.yml:17` 注释称被 `ci.yml / compat.yml` 调用，实际 `compat.yml` 不调用 `gates.yml`（grep 全 `.github/` 仅 `ci.yml:19,26` 调用）。
  - `gates.yml:108-109` 从 matrix 中 `--except browser` 排除了 browser，导致 `:193` `if: matrix.id == 'browser'` 的 Pagefind 安装步骤永远不可能执行（死步骤）。
  - `canary` 腿：在 `tools/gates.toml` 所有条目的 `legs` 中都声明（含 `:21,28` 多处注释），`gates.yml:24-26` 输入描述也写了 `canary`，但没有任何 workflow 传 `leg: canary`（grep `.github/` 仅在注释命中），实际只有 linux 和 windows 两条腿在跑。
  - 门禁计数注释过时：`tools/gates.toml:13` 写“现在 20”，实际清单 21 条；代码 `tools/sepctl-core/src/gates.rs:134` `EXPECTED_GATE_COUNT = 21`，`ci.yml` 在 HEAD 的 `build` 运行 success（说明机器校验通过，仅注释漂移）。提交 `659273c`（补 fmt 门第 21 条）只改了代码常量没改同文件上方注释。
  - `site-build/action.yml` 内部钉值重复与版本偏斜：`:38` 用 `taiki-e/install-action` 的 `# v2.91.3`（SHA `501bf359...` 已核对确为 v2.91.3 提交），而所有 workflow 用 `v2.91.10`；`:22-24` 和 `:29-32` 又在 composite action 里写了一份 Pagefind 默认版本和默认 sha256（小写输入名 `pagefind-sha256`），`vendor_pins.rs` 检查的是大写 `PAGEFIND_SHA256` 与 `with:` 里的 `version:`/`sha256:`（且要求含 `./.github/actions/install-pagefind` 调用，见 `vendor_pins.rs` 源码），本仓两个 workflow 虽显式传了 env 值不会用到默认值，但下游直接单独引用该 composite action 时会用到这份默认钉值。
  - `site-build/action.yml:82` `args+=(${SITE_ARGS})` 未加引号且未关闭 glob（`shellcheck disable=SC2206` 主动屏蔽告警）：`SITE_ARGS` 经 env 传入不会被二次执行命令替换（无命令注入），但若参数含 `*` 会被 bash 展开成当前目录文件名。建议 `read -r -a extra <<< "${SITE_ARGS}"`（或 `mapfile` 配合明确分隔符）。
  - 正面确认：`deploy-pages.yml` 对 `poll-window`、`poll-interval`（`:106-110` 数字与非负/范围校验）和 `theme-path`（`:193-198` 拒绝空、绝对路径、`..`、反斜杠）做了输入校验；inputs 进入 shell 均经 env 中转；未发现 `github.event.*` 直接插入 `run:` 的注入点。
- **影响**：主要是文档可信度与维护性，以及极端参数下的构建命令参数异常，无直接外部攻击路径。
- **修复建议**：按证据逐处更新 SECURITY.md 权限表述、清理死步骤与死注释（或给 canary 增加真正的调用方，若不再需要则从 `gates.toml` legs 移除）、统一 `taiki-e/install-action` 版本、消除 `site-build` 内重复的默认 Pagefind 钉值（改为 required 输入或由 `vendor-pins` 增加小写默认值一致性断言）、将 `SITE_ARGS` 拆词改为不展开 glob 的写法（`set -f`）。
- **实测状态**：grep 全仓核对调用关系、`gh api` 权限与最近 CI 运行结论核实。


## ZS-CI-08｜低｜原编号 CI-08｜SHA 钉版与注释 tag 一致性、供应链白名单（全部实测通过，附小注）

- **统一处置状态**：整改中（Z4 分支/主代理收口，合并后回填 SHA）

- **严重度**：无（通过项，附 1 条流程小注）
- **位置**：`.github/workflows/*.yml` 与 `.github/actions/*/action.yml` 所有 `uses:` 行；`.github/workflows/pins.yml:35-106`
- **证据**：通过 `gh api repos/<owner>/<repo>/git/refs/tags/<tag>` 逐一解析（遇 annotated tag 对象再调 `/git/tags/<sha>` 解包）核对：
  - `actions/checkout` `3d3c42e...` = `v7`（commit）✓
  - `actions/configure-pages` `45bfe01...` = `v6.0.0` ✓
  - `actions/deploy-pages` `368f825...` = `v5` ✓
  - `actions/upload-pages-artifact` `184611a...` = `v5` ✓
  - `actions/upload-artifact` `cf430e0...` = `v7.0.2` ✓
  - `actions/download-artifact` `9000827...` = `v8.0.2` ✓
  - `Swatinem/rust-cache` `d1527c8...` = annotated tag `v2.9.3`（tag 对象 `2201cc5` 解包后的 commit）✓
  - `taiki-e/install-action` `fa9a249...` = `v2.91.10`、`501bf35...` = `v2.91.3` ✓
  - `dtolnay/rust-toolchain` `e3de266...` 注释为 `# stable`（滚动分支标签，`pins.yml:93-99` 按既定策略只 note 不判失败）✓
  - 本地 composite 用 `./.github/actions/...` 或 `$/` 自引用（解析到运行所在 commit，天然钉死）✓
  - 平台层 `gh api .../actions/permissions` 实测：`enabled: true`、`allowed_actions: "selected"`、`sha_pinning_required: true`、`github_owned_allowed: true`、`verified_allowed: false`，`selected-actions` 白名单仅三条第三方 pattern（见 CI-07 摘要第 1 点）。
  - 小注：`pins.yml` 自身是每周 cron 或手动运行（`pins.yml:9-13`），不进 PR 门禁；但因平台 `sha_pinning_required: true` 兜底，PR 里引入未钉 SHA 的第三方 action 也会直接被平台拒绝运行。`pins.yml:57-69` 对同仓 `@v3` 标签引用有特殊豁免逻辑，当前仓内没有跨仓自引用 `taophilosophy/zola-sep/...@v3` 的 `uses:`（`deploy-pages.yml:235` 用的是 `$/` 本地自引用），豁免分支当前未触发。
- **影响**：当前无漂移或白名单风险。
- **修复建议**：保持现状；`dtolnay/rust-toolchain` 的 `# stable` 行尾注释建议在注释中写明该 SHA 钉的是 stable 分支的哪次快照，避免读者误解为 tag。
- **实测状态**：所有 `uses:` 钉版与上游 tag 引用均经 GitHub API 实时核验一致。

---


## ZS-VER-01｜中｜原编号 VER-01｜版本基线实证（纠正任务背景中的 `v2.0.0` 前提）及多文件版本口径

- **统一处置状态**：整改中（Z4 分支/主代理收口，合并后回填 SHA）

- **严重度**：中（文档/版本叙事不一致部分）
- **位置**：git refs 与 GitHub Releases；`CHANGELOG.md:1-5`（`## [Unreleased]` 及顶部 3.2.0 目标段落）；`CITATION.cff:8-9`；`COMPATIBILITY.md:13-21`；`SECURITY.md:6-11`；`theme.toml` 注释；`zola.toml:104` 注释；`MIGRATION-3.2.md:1-8`；`tools/Cargo.toml:18`
- **证据**：
  - 本地 `git tag -l` 与远端 `git ls-remote` / `gh api .../tags` 实测均含 `v3.0.0`、`v3.0.1`、`v3.1.0`（以及 `v2.2.0`–`v2.2.7`）。最新发布版本是 **`v3.1.0`**（commit `cf981f80976d079f80f25734b94eb6ba87f8cf30`），**不是 `v2.0.0`**。
  - `v3` 移动标签指向 `cf981f8...`（与 `v3.1.0` 相同），`v2` 指向 `52e997c...`（与 `v2.2.7` 相同）。`git describe --tags` 输出 `v3-44-ge65d68d`：因为 `v3` 与 `v3.1.0` 指向同一提交且 `git describe` 对同提交多 tag 选了 `v3`（而非语义版本最大的 `v3.1.0`），显示成 `v3` 后 44 个提交，容易让人误读为“还在 v3 未发布 patch 阶段”。
  - `CHANGELOG.md` 顶部为 `## [Unreleased]`（无日期、无收口版本号），下面堆了十余组 2026-12-26 至 2026-12-29 的条目，多段标注“目标版本 3.2.0”；下一个已发布段为 `## [3.1.0] - 2026-12-26`（`CHANGELOG.md:141`）。
  - GitHub Release `v3.1.0` 的 `published_at` 为 `2026-12-25T18:32:35Z`（UTC），换算为 `Asia/Shanghai` 是 `2026-12-26 02:32`；`CITATION.cff:9` `date-released: 2026-12-26` 与 CHANGELOG 一致（按中国时区日期口径合理，按 UTC 日期差 1 天，建议统一约定）。
  - `COMPATIBILITY.md:13` 把 `3.2.x（当前，Unreleased）` 标为“现行维护版”，`:21` 写“3.2 是当前维护版；3.1 及更早只接安全修复”；但 3.2.0 尚无 tag 也无 Release。同时 `COMPATIBILITY.md:14` 写 3.1.x “仍可用，只接安全修复”，而 `SECURITY.md:7-8` 写 `3.x ✅`、`2.x ✅（维护；v2 标签）`——两份文件对“哪个版本在维护、3.1 是现行还是仅安全修复、2.x 是否还支持”表述互相打架。
  - `theme.toml:38` 注释提“3.0 起只认 outline”，`zola.toml:109` 注释提“2.2 起与 `[extra.sep]` 同文件”，`MIGRATION-3.0.md` 与 `MIGRATION-3.2.md` 并存且 README 已链接两者——这些属于特性引入版本的历史说明，本身不矛盾，但需结合 `COMPATIBILITY.md` 修正“当前维护版”表述。
  - `tools/Cargo.toml:18` `[workspace.package] version = "1.0.0"`：sepctl 工具链 workspace 版本停在 `1.0.0`，与主题版本 `3.1.0`（Unreleased 3.2.0）完全独立。`sepctl --version` 报 1.0.0，而 `CITATION.cff` 与 tag 是 3.1.0，用户看到两套版本号容易混淆（若是有意解耦的工具版本，应在文档说明 sepctl 版本与主题版本各自演进）。
- **影响**：用户难以从单一来源判断“当前发布版/当前维护版到底是多少”；tag 版本、`describe` 输出、工具 `--version`、支持矩阵之间口径分散。
- **修复建议**：统一以 `v3.1.0` 为当前已发布版；若 3.2.0 已具备发布条件，将 CHANGELOG `[Unreleased]` 收口为 `[3.2.0] - <日期>` 并走修复后的 release 流程发版（同步更新 CITATION 与支持矩阵）；若暂不发版，`COMPATIBILITY.md` 把当前维护版改为 `3.1.x`，`3.2.0` 标为“开发中（Unreleased）”，并与 `SECURITY.md` 支持表统一。明确 `tools/Cargo.toml` 的 `1.0.0` 是否独立于主题版本（若跟随主题主版本发布，可设 `3.1.0` 并在发版脚本中同步 bump）。
- **实测状态**：本地与远端 refs、GitHub Releases 列表、`git describe` 均已只读实测。


## ZS-VER-02｜中｜原编号 VER-02｜`sepctl version-check` 不检查 tag、未进 CI 门禁，文档宣称“三处一致”失实

- **统一处置状态**：整改中（Z4 分支/主代理收口，合并后回填 SHA）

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


## ZS-META-01｜中｜原编号 META-01｜`CITATION.cff` 未通过官方 `cffconvert` 校验（`authors[0].name` 非法属性）

- **统一处置状态**：整改中（Z4 分支/主代理收口，合并后回填 SHA）

- **严重度**：中
- **位置**：`CITATION.cff:13-16`（具体 `:15`）；附带 `:9` `date-released`
- **证据**：
  - `CITATION.cff` 片段：`authors: - family-names: "ykla"` 下一行写 `name: "ykla and contributors"`（15 行），另有 `website: "https://github.com/taophilosophy"`。
  - 在临时目录安装官方校验器 `cffconvert`，只读运行 `cffconvert --validate --infile CITATION.cff`，输出：
    `jsonschema.exceptions.ValidationError: Additional properties are not allowed ('name' was unexpected)`，定位 `authors[0]`。官方 CFF 1.2.0 schema 的 `person` 定义 `additionalProperties: false`，合法键为 `family-names`、`given-names`、`name-particle`、`name-suffix`、`alias` 等，没有 `name`。
  - 另用 PyYAML + Draft7 严格校验未加引号的 `date-released: 2026-12-26` 时会得到 `datetime.date(2026, 12, 26) is not of type 'string'`（`cffconvert` 内部做了日期兼容处理，故官方校验器只报 `name` 一处；但其它基于标准 JSON Schema + 默认 YAML loader 的工具会同时报日期类型错误）。
  - `CITATION.cff:8` `version: 3.1.0` 与当前最新 tag `v3.1.0` 一致（正面）。
- **影响**：GitHub 仓库右侧 “Cite this repository” 依赖 CFF 解析，非法 author 键可能导致导出 BibTeX/APA 引用报错、author 丢失或 fallback 到 git 用户名；部分学术引用聚合工具校验失败。
- **修复建议**：
  - 将第 15 行的 `name: "ykla and contributors"` 删除（保留 `family-names: "ykla"`，或用标准键 `given-names`）；如果希望引用时体现“ykla and contributors”，可在 `message` 中说明或把 contributors 放到 CFF 规范的 `entity` 作者结构里（最简方案是 `family-names: "ykla"` 单作者即可）。
  - 给 `date-released: "2026-12-26"` 加双引号，保证 YAML 字符串类型跨工具一致；明确日期采用 UTC 发布日期还是本地日期。
  - 在 CI 中加入轻量 CFF schema 校验（或纳入 `version-check`），避免元数据文件回归。
- **实测状态**：官方 `cffconvert --validate` 实测失败（退出非零并输出上述错误），未修改原文件。

---


## ZS-DEMO-01｜中｜原编号 DEMO-01｜`/.well-known/security.txt` 线上 404（RFC 9116 强制路径缺失，根因是缺 `.nojekyll`）

- **统一处置状态**：交叉见 05 站点分册，随演示配置/画廊口径整改收口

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


## ZS-DEMO-02｜低｜原编号 DEMO-02｜演示站路径、链接、canonical/hreflang 与主题品牌默认值核查（大部分健康，含少量文案问题）

- **统一处置状态**：交叉见 05 站点分册，随演示配置/画廊口径整改收口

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


## ZS-DEMO-03｜低｜原编号 DEMO-03｜`gallery-check` 对官方画廊要求的转述失真（过严处无害、漏检处有风险）

- **统一处置状态**：交叉见 05 站点分册，随演示配置/画廊口径整改收口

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


## ZS-GOV-01｜高｜原编号 GOV-01｜REUSE 3.3 不合规（官方 `reuse lint` 实测 exit 1，5 项许可证全文缺失 + 95 处文件标注问题 + 1 处误识别）

- **统一处置状态**：整改中（Z4 分支/主代理收口，合并后回填 SHA）

- **严重度**：高（合规硬指标不达标）
- **位置**：`REUSE.toml`（全文件）；缺失的根目录 `LICENSES/`；`docs/2026-12-12-audit/ARCH-rust-gate-toolchain.md:857`；`tools/gates.toml`（无 reuse 门禁）
- **证据**：在临时目录用 `pip --target` 安装官方 `reuse` 包并运行 `python -m reuse lint`（只读扫描原仓，未写入任何文件），退出码 **1**，输出 `Unfortunately, your project is not compliant with version 3.3 of the REUSE Specification`。
  - 摘要统计（原样引用）：
    - `Missing licenses: Apache-2.0, BSD-2-Clause, MIT, MPL-2.0, OFL-1.1` —— 根目录无 `LICENSES/` 目录，5 个用到的 SPDX 许可证全文文本全部缺失。
    - `Invalid SPDX License Expressions: 1` —— `docs/2026-12-12-audit/ARCH-rust-gate-toolchain.md:857` 正文里写了反引号示例 `` `SPDX-License-Identifier: MPL-2.0` ``，REUSE 的行扫描把 `SPDX-License-Identifier:` 后面整段（含反引号和后续中文说明）误识别成许可证表达式（`MPL-2.0`），导致解析失败。
    - `Files with copyright information: 372 / 465`；`Files with license information: 371 / 465`。
    - `MISSING COPYRIGHT AND LICENSING INFORMATION` 共 **93 个文件**完全无版权与许可信息，典型包括：
      - 全部 `.github/` 文件（9 个 workflow、2 个 composite action.yml、dependabot.yml、CODEOWNERS、issue/PR 模板）；
      - `theme.toml`、`zola.toml`、`budgets.toml`、`THIRD-PARTY.lock`；
      - `README.md`、`CHANGELOG.md`、`NOTICE`、`SECURITY.md`、`GOVERNANCE.md`、`CONTRIBUTING.md`、`CODE_OF_CONDUCT.md`、`COMPATIBILITY.md`、`CITATION.cff`、4 份 `MIGRATION-*.md`；
      - **随主题分发的词典数据**：`static/sep-i18n/en.toml`、`zh.toml`、`static/sep-i18n/presets/sep-cn/en.toml`、`zh.toml`（`REUSE.toml` 只注解了 `static/css/**` 和 `static/js/**`，漏了 `static/sep-i18n/**` 和 `static/*.svg`）；
      - `static/sitemap.xsl`、`static/logo.svg`、`static/demo-pattern.svg`、`static/security.txt`、`static/.well-known/security.txt`、`contracts/hooks.md`；
      - `tests/` 下的快照 HTML、浏览器测试夹具 HTML、基线截图 PNG（二进制文件需用 `.license` sidecar 文件或在 `REUSE.toml` 注解覆盖）、`tests/deploy-smoke.toml` 等；
      - 另有 `static/fonts/OFL.txt` 单独列在“The following files have no licensing information”（有版权声明但无 SPDX 许可标识）。
    - `screenshot.png` 也在缺失列表中（根目录的截图文件 `REUSE.toml` 未注解）。
  - `REUSE.toml:7` 的注解 path 数组仍包含已不存在的 `scripts/**`；`REUSE.toml` 文件本身也未被任何注解覆盖（出现在缺失列表里）。
  - CI 未执行 `reuse lint`：`tools/gates.toml` 与所有 `.github/workflows/` 均无 `reuse` 步骤，导致该状态长期无人发现。
- **影响**：以 REUSE 合规为对外承诺的仓库实际不通过 `reuse lint`；下游合规扫描工具（如 FOSSA、REUSE 依赖者检查）会报错；部分随主题分发的文本（`static/sep-i18n/*.toml`）连 SPDX 许可证归属都未标明。
- **修复建议**：
  1. 创建 `LICENSES/` 目录并补齐 5 个标准许可证全文：`BSD-2-Clause.txt`、`Apache-2.0.txt`、`MIT.txt`、`OFL-1.1.txt`、`MPL-2.0.txt`（可用 `reuse download --all` 生成后提交）。
  2. 扩充 `REUSE.toml` 注解：覆盖根目录文档/配置/`.github/**`、`contracts/**`、`docs/**`、`tests/**`（为 `tests/vendor/axe-core/**` 等第三方保持各自许可，并给 `.png` 等二进制补 `.license` 或精确注解），补上 `static/sep-i18n/**`、`static/*.svg`、`static/sitemap.xsl`、`static/*.txt` 等；删除 `scripts/**` 死路径。
  3. 修复 `ARCH-rust-gate-toolchain.md:857`：用 `REUSE-IgnoreStart` / `REUSE-IgnoreEnd` 注释包住该行，或把示例拆写成不连成 `SPDX-License-Identifier: <值>` 形式的文字。
  4. 给 `static/fonts/OFL.txt` 补 `SPDX-License-Identifier: OFL-1.1` 头（或放 `.license`）。
  5. 在 CI 中加入 `reuse lint` 门禁（注意 `gates.toml` 的 `run[0]` 白名单与 `EXPECTED_GATE_COUNT` 同步调整；也可单独在 `ci.yml` 增加一个 job 运行官方 `fsfe/reuse-action` 钉 SHA 版本——注意加入白名单）。
- **实测状态**：官方 `reuse lint` 工具实测运行并确认 exit 1；完整原始输出已保存在审计工作目录 `agent-work/reuse-lint.txt`（原始仓库未被改动）。


## ZS-GOV-02｜中｜原编号 GOV-02｜MathJax（Apache-2.0）与 littlefoot（MIT）许可全文/版权头分发缺失；littlefoot `source` URL 实测 404

- **统一处置状态**：整改中（Z4 分支/主代理收口，合并后回填 SHA）

- **严重度**：中
- **位置**：`static/mathjax/tex-svg.js`（文件首尾）；`static/js/littlefoot.js`（首行）；`THIRD-PARTY.lock:76,85`（`[littlefoot-js]` 与 `[littlefoot-css]` 的 `source`）；`NOTICE`（第 2、5 项）；`REUSE.toml` littlefoot 注解块
- **证据**：
  - `THIRD-PARTY.lock` 一致性本身**实测通过**：在临时副本运行 `sepctl lock`（只读）15 组全部 `ok`（MathJax 7 组共 71 个文件、littlefoot 2 个、medium-zoom 2 个、字体 162 个+OFL、axe-core 1 个），输出“第三方完整性校验通过”。
  - 但许可分发不完整：
    - `static/mathjax/tex-svg.js`（1,849,625 B）首字节即为 `(()=>{var t,e,s={981...` 压缩代码，文件首尾均无 MathJax 版权或 Apache-2.0 license 声明。`static/mathjax/` 目录下没有任何 LICENSE 全文文件（`find static -iname "*license*"` 只找到 `medium-zoom.LICENSE.txt`，`find static -iname "*ofl*"` 找到 `OFL.txt`；仅未压缩的 `input/tex/extensions/mhchem.js` 等扩展文件内部嵌有 Apache 头）。`LICENSE` 文件本身是 BSD-2-Clause，不能充当 Apache-2.0 许可证副本。
    - `static/js/littlefoot.js`（8,091 B）首行直接是 `!function(t,e){...`，无 MIT license 或版权 banner；仓内也无 littlefoot 的 MIT LICENSE 全文文件（对比 medium-zoom 有独立的 `static/js/medium-zoom.LICENSE.txt`，littlefoot 缺同等文件）。`REUSE.toml` 标其版权人为 `Chris Sauve`，而 `NOTICE` 第 5 项只写了许可类型 `MIT` 未附全文或版权许可声明。
  - `THIRD-PARTY.lock` 中 littlefoot-js 和 littlefoot-css 的 `source = https://github.com/davidchambers/littlefoot/releases/tag/v4.1.4` **实测 curl 返回 404**（跟随重定向后仍 404），`gh api repos/davidchambers/littlefoot` 返回 404 Not Found；正确上游 `https://github.com/goblindegook/littlefoot/releases/tag/v4.1.4` 实测 **200**，`gh api repos/goblindegook/littlefoot/releases/latest` 返回 `v4.1.4`。`upstream` 字段写的是正确的 `goblindegook/littlefoot`，但 `source`（来源溯源链接）已死。
- **影响**：
  - MIT 许可证要求在所有副本或实质性部分中包含版权与许可声明；Apache-2.0 §4 要求向接收者提供许可证副本并保留归属声明。随主题分发的这两个第三方压缩文件缺许可文本，属于实际再分发合规瑕疵（REUSE 的 `LICENSES/MIT.txt` 和 `LICENSES/Apache-2.0.txt` 补齐后也能覆盖 SPDX 要求，但仍建议把第三方原始许可文件随 vendor 目录放好，满足“保留原声明”要求）。
  - 溯源 `source` URL 死链使人工复核上游版本与文件来源时无法直达对应 release。
- **修复建议**：
  - 在 `static/mathjax/` 加入上游 Apache-2.0 `LICENSE` 全文（如 `static/mathjax/LICENSE.txt`）及版权说明，并核对 `THIRD-PARTY.lock` 的 `count`/`sha256` 是否需要将新增许可文件纳入 `fonts-license` 式的独立组（或单独加一组 `[mathjax-license]`，避免改变现有 7 组的文件计数）；若选择把 license 文件放在非 lock 目录（如根 `LICENSES/Apache-2.0.txt`）并在 `NOTICE` 中明确引用该路径，则可不动现有 vendor 哈希组——注意 `sepctl lock` 只按组检查登记文件，需确认额外文件是否会触发未知文件检查（本次实测 `sepctl lock` 对仓内其他文件不报错）。
  - 为 littlefoot 补一份 `static/js/littlefoot.LICENSE.txt`（上游 MIT LICENSE 原文），并在 `REUSE.toml` 为它添加相应注解（如 `MIT`）。
  - 将 `THIRD-PARTY.lock` 两处 `source` 改为 `https://github.com/goblindegook/littlefoot/releases/tag/v4.1.4`（`source` 仅注释/溯源用途，`sepctl lock` 不校验该字符串哈希，改完再跑 `sepctl lock` 复核）。
- **实测状态**：`sepctl lock` 通过；两个 URL 与 `goblindegook` API 均经实时 HTTP/API 实测；文件头尾字节已读取核验。


## ZS-GOV-03｜中｜原编号 GOV-03｜`CODEOWNERS` 含失效路径与覆盖缺口，且治理规则未被分支规则强制执行

- **统一处置状态**：整改中（Z4 分支/主代理收口，合并后回填 SHA）

- **严重度**：中（与 CI-01 的 ruleset 缺口叠加）
- **位置**：`.github/CODEOWNERS:1-9`；`GOVERNANCE.md:5,28-33`
- **证据**：
  - `.github/CODEOWNERS:3` 写 `scripts/ @ykla` —— 根目录已无 `scripts/` 目录（`ls` 根目录确认无此目录，`MIGRATION-3.0` 变更已删除脚本，`REUSE.toml:7` 同样残留 `scripts/**`）。
  - 安全敏感路径未覆盖：`.github/actions/`（两个 composite action 下载并安装 Pagefind/Zola 并执行 cargo）与 `tools/`（`sepctl` 门禁执行器、构建脚本与 `gates.toml`）不在 `CODEOWNERS` 中。`CODEOWNERS:2` 只列了 `.github/workflows/`。
  - `CODEOWNERS` 全部行只指向个人账号 `@ykla`，而 `GOVERNANCE.md:5` 写“本仓由 `taophilosophy` 组织维护，`CODEOWNERS` 指定最终审阅人”——组织维护的表述与实际单人 owner 不一致（单人维护可接受，但文档应避免暗示多人组织评审）。
  - `GOVERNANCE.md:30-33` 审批表要求“补丁：一名维护者；次要：一名维护者 + CI 全绿；主要：维护者讨论 + 迁移文档 + CI 全绿”。由于 CI-01 实测 main 无 `pull_request` 与 `required_status_checks` 规则，作者可以直接 push 到 main 或不经他人 review 合并自己的 PR，表中审批规则完全依赖自觉。
- **影响**：安全相关 CI 执行链（`tools/`、`.github/actions/`）变更不会请求安全 owner 审查；治理承诺与平台实际约束脱节。
- **修复建议**：删除 `scripts/` 行；增加 `/.github/actions/`、`/tools/`、`/CITATION.cff`、`/Cargo.lock`（`/tools/Cargo.lock`）等归属；考虑加团队句柄 `@taophilosophy/...` 或备份维护者（降低单点风险）；配合 CI-01 在 ruleset 开启 `pull_request`（必要时 `require_code_owner_review`），并在 `GOVERNANCE.md` 明确“是否允许直接 push main”（若开启 PR 规则，将“小修可直接 PR”表述与分支保护对齐）。
- **实测状态**：本地文件树与 `gh api` ruleset/branch protection 实测确认。


## ZS-GOV-04｜低｜原编号 GOV-04｜`CODE_OF_CONDUCT.md` 将行为准则举报导向漏洞报告渠道；`bug_report.yml` 版本示例过时

- **统一处置状态**：整改中（Z4 分支/主代理收口，合并后回填 SHA）

- **严重度**：低
- **位置**：`CODE_OF_CONDUCT.md:29`；`SECURITY.md:14-16`；`.github/ISSUE_TEMPLATE/bug_report.yml:23`；`.github/ISSUE_TEMPLATE/config.yml`
- **证据**：
  - `CODE_OF_CONDUCT.md` 写“可举报至 `SECURITY.md` 所列私下渠道”，而 `SECURITY.md` 的唯一私密渠道是 GitHub **Security Advisories**（`.../security/advisories/new`，专为漏洞报告设计）。Contributor Covenant 2.1 要求提供具体的社区行为执行联系方式（通常是专用邮箱或明确的维护者联系渠道）。`CODE_OF_CONDUCT.md` 中唯一的 owner 指引是“见 `CODEOWNERS`”，没有邮箱或 @用户名可直接联系，举报人只能误用安全漏洞私密工单。
  - 模板正面：`blank_issues_enabled: false`（`config.yml`），安全漏洞私密链接正确指向 advisories/new，主题文档链接 `https://taophilosophy.github.io/zola-sep/docs/` 实测 200。PR 模板包含 cargo test、fmt/clippy、sepctl 门禁与浏览器测试自检项，内容合理。
  - 小瑕疵：`bug_report.yml:23` placeholder 为 `例如 v2.2.0 或 commit sha`，落后于当前主版本 `v3.1.0`。
- **影响**：行为准则举报人可能不知道该往哪报或误入安全漏洞流程；模板小版本示例过时影响极小。
- **修复建议**：在 `CODE_OF_CONDUCT.md` 写明专门的执行联系邮箱（或明确 GitHub 私密联系方法/指定维护者账号并说明“请勿用安全漏洞 Advisory 报告行为问题”）；`bug_report.yml` placeholder 改为 `例如 v3.1.0 或 commit sha`。
- **实测状态**：文件内容与链接 HTTP 状态已实测。


## ZS-GOV-05｜低｜原编号 GOV-05｜跨仓 `specs/` 相对路径与内部编号残留；`.sonarcloud.properties` 路径有效

- **统一处置状态**：整改中（Z4 分支/主代理收口，合并后回填 SHA）

- **严重度**：低
- **位置**：`CONTRIBUTING.md:70`；`content/docs/reference.md:481,503,593,697`；`MIGRATION-3.2.md:15,35,50`；`docs/2026-12-12-audit/TASKS.md`（任务 2 行）；`.sonarcloud.properties:7`
- **证据**：
  - 主题仓内不存在 `specs/` 目录（根目录 `ls` 与 `git ls-files` 确认）。`CONTRIBUTING.md:70` 写“侧栏数据契约见 `specs/079-theme-generalization/contracts/toc.md`（SEP-CN 仓）与 README”——虽然括号注明“SEP-CN 仓”，但用的是纯反引号相对路径而非 URL，在 GitHub 网页阅读时无法点击跳转；`content/docs/reference.md` 和 `MIGRATION-3.2.md` 多处面向用户的文档引用 `specs/086 T-xx` 任务编号（外部读者没有该编号索引无法查到具体含义，尽管 `taophilosophy/SEP-CN` 仓经 `gh api` 实测为 `visibility: public`）。
  - `docs/2026-12-12-audit/TASKS.md` 自身任务清单里曾写明“删除 6 处 `specs/079`”，但 `CONTRIBUTING.md:70` 这一处面向新贡献者的核心契约引用仍然残留，且无完整 URL 或 commit 钉版。
  - `.sonarcloud.properties`（根目录 7 行）：`sonar.projectKey=taophilosophy_zola-sep`、`sonar.organization=taophilosophy`、`sonar.exclusions=tests/snapshots/**,tests/browser/fixtures/**`。经本地文件树核实，`tests/snapshots/` 与 `tests/browser/fixtures/` 两个目录都真实存在且正是快照与故意违规夹具，排除合理；对应 SonarCloud `Web:S7039` 告警 #5–#8 在 code scanning API 中已为 `fixed` 状态。该文件无失效路径引用（但自身无 SPDX 头，已在 GOV-01 覆盖）。
- **影响**：外部贡献者与用户阅读契约文档时无法直接定位上游契约原文；不影响构建和测试。
- **修复建议**：将 `CONTRIBUTING.md:70` 的契约路径改为可点击的完整 URL（例如 `https://github.com/taophilosophy/SEP-CN/blob/<固定commit>/specs/079-theme-generalization/contracts/toc.md` 或该契约在主题仓 `contracts/` 内的实际同步位置——本仓已有 `contracts/hooks.md`，若侧栏契约已内化为 `theme-contract` 代码，直接指向代码与 README 章节更好）；`content/docs/` 中的 `specs/086` 编号改为指向 `docs/` 内可读的说明或直接删去内部任务编号只留技术描述。
- **实测状态**：路径存在性、`SEP-CN` 仓库可见性与 code scanning 告警状态均只读实测。

---
