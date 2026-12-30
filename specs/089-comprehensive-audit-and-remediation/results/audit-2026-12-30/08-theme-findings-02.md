## ZS-R10｜高｜原编号 BRW-07｜性能指标缺失时 CLS/TBT 默认 0.0、LCP None 跳过预算判定的假绿，以及 perf 失败退出码与 JUnit XML 不一致

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-browser/src/perf.rs:141-156; tools/sepctl-browser/src/visual.rs:58-77; tools/sepctl/src/cmd/browser.rs:450-471, 777-792; tools/sepctl/src/cmd/visual.rs:229-245
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：（1）`perf::parse` 中 `cls: value["cls"].as_f64().unwrap_or_default()`、`tbt_ms: value["tbt"].as_f64().unwrap_or_default()`：观测器未成功注入、字段缺失或为 null 时全部默认 0.0——CLS 预算上限 0.1、TBT 上限 300 必然通过。（2）`visual::Budgets::check` 对 LCP 仅在 `if let (Some(limit), Some(actual)) = (self.lcp_ms, lcp_ms)` 时比较：`lcp_ms` 为 None（未捕获到 LCP）直接跳过 LCP 预算检查。（3）`browser` 普通模式下退出码只看 `effective_failed = failed`（`failed_loads()`），完全忽略 `failed_perf`（`perf_failed` 含 `perf.is_none()`、`flame_error`、`navigation_error`）——perf 采样全部缺失时浏览器命令 exit 0，但它写出的 `junit_xml` 却对每个 `load.perf.is_none()` 生成 `<failure message="性能采样缺失...">`：同一运行 shell 退出码是绿（CI 作业过），上传的 JUnit XML 却是红！（4）`visual` 命令无论 `report.errors` 多大（甚至全部用例截图/解码全失败、一张有效对比都没做）最后都返回 `EXIT_OK`（注释说“只报告不改退出码”，但“工具完全没跑成”与“有差异”共用 exit 0，visual.yml 还设了 `continue-on-error: true`，连环境失败都不会让工作流红）。
- **影响范围**：`sepctl browser` / `sepctl visual` 浏览器套件运行期间的 Chrome 进程与 profile、CDP 采集数据完整性、axe/布局/性能门禁结论。具体后果：性能预算门禁在观测数据缺失时给出假绿；CI 系统同时读取 job 状态与 JUnit 插件报告时出现自相矛盾的状态；`visual.yml` 每周跑完永远绿，没有任何失败/issue 通知，视觉劣化静默发生。
- **修复建议**：`perf::parse` 在关键字段缺失时返回 None（或 `PerfSample` 字段全用 `Option<f64>` 并在预算 check 中把缺失记为“指标缺失”失败/单独告警，不可默认 0）；`browser` 在 `failed_perf > 0` 时统一返回 `EXIT_FAIL`（与 JUnit 一致，若允许采样失败应有显式 `--allow-perf-missing` 旗标且 JUnit 也不写 failure）；`visual` 区分“有视觉差异/超预算”（按策略 exit 0 但写 report 供通知）与“0 个用例成功比对 / errors > 0”（返回非零或至少输出 `::error` 并在 visual.yml 增加失败自动开 issue 步骤，参照 compat.yml 的做法）。
- **实测状态与置信度**：代码逐行确认（junit_xml 的 perf failure 分支与 effective_failed 忽略 failed_perf 直接冲突）。置信度高。


## ZS-R11｜高｜原编号 CAC-02｜CI 门禁矩阵每门禁重复 zola build（无视 needs_artifact），产物不共享，plan 写的 SOURCE_DATE_EPOCH 跨 job 失效

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: .github/workflows/gates.yml:96-113, 115-205; tools/gates.toml:50-230; tools/sepctl-core/src/gates.rs:84-88
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：gates.yml 182-186：`if: matrix.id != 'build'` 对所有非 build 门禁一律先执行 `zola build`（注释却说“只有需要产物的 gate 必须自己先构建”）；matrix 载荷只有 `{id, timeout_min}`，`Gate.needs_artifact`（约一半为 `none`）与 `post_build` 字段在 Rust 执行层和 workflow 中均无任何消费方（grep 全仓仅结构体定义与注释命中）。`build` 门禁的 public/ 不作为 artifact 传给 snapshot/audit/budgets。plan 作业写 `SOURCE_DATE_EPOCH=...` 到 `$GITHUB_ENV`（99 行），但 `$GITHUB_ENV` 是 job 级环境文件，不会传递给下游 `gates` jobs。
- **影响范围**：本地重复构建缓存命中、CI rust-cache 恢复与并行缓存写入、以及各门禁共享或各自构建的产物一致性。具体后果：每次 CI 全量跑 3 腿门禁时，`fmt`、`root-dir`、`vendor-pins`、`clippy` 等纯代码门禁也白白各跑一次完整 `zola build`；`snapshot`/`audit`/`budgets` 各自重复构建而非消费 `build` 门禁验证过的同一份产物（若构建非确定或某门禁修改了 public，门禁之间看到的产物并不相同）；`SOURCE_DATE_EPOCH` 按注释声称写入环境供后续 zola build 读取，实际上 gates jobs 根本收不到。
- **修复建议**：让 matrix 携带经过 verify 白名单校验的 `needs_artifact` 枚举（或按 id 白名单映射），`needs_artifact == "public"` 时才下载共享 artifact（build job 上传一次 public artifact 供消费门禁下载），纯文本门禁直接跳过产物准备；`SOURCE_DATE_EPOCH` 通过 job `outputs` + 下游 `env` 显式传递或删掉无效代码与注释；删除未实现的 `post_build` 字段或实现带安全自检的消费逻辑。
- **实测状态与置信度**：workflow 与 gates.rs 交叉 grep 验证；GitHub Actions GITHUB_ENV job 作用域为平台明确语义。置信度高。


## ZS-R12｜高｜原编号 CAC-05｜clippy 门禁参数在未指定 package 的虚拟 workspace 下编译全部成员（含 chromiumoxide），却又漏掉 sepctl 的 browser feature 代码 lint

- **统一处置状态**：部分已落地（gates.toml 已加 cargo test 与 clippy browser feature，提交 bde6cd5）；flaky server 修复与 EXPECTED_GATE_COUNT 常量待合并同步

- **位置**：e65d68da9660: tools/gates.toml:153-161; tools/sepctl/Cargo.toml:26-40; tools/sepctl/src/cmd/browser.rs:85-471; tools/sepctl/src/cmd/visual.rs:66-239
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：clippy gate 的 run 是 `["cargo", "clippy", "--locked", "--manifest-path", "tools/Cargo.toml", "--all-targets", "--", "-D", "warnings", "-D", "unsafe_code"]`——在虚拟 workspace 根未写 `-p` 时默认作用于全部 workspace 成员（实测运行 `cargo clippy --locked --workspace --all-targets` 编译了 chromiumoxide/reqwest/tokio，gates.toml 这条也未加 `-p sepctl`）；同时没有 `--features browser` 或 `--all-features`，因此 `sepctl` 包内 `#[cfg(feature = "browser")]` 门住的 `cmd/browser.rs::run_impl`（约 390 行）与 `cmd/visual.rs::run_impl`（约 175 行）根本不被 clippy 检查（单独 `sepctl-browser` crate 被 lint，但 `sepctl` 内调用与适配它的 run_impl 不被 lint）。gates.toml 其它处注释却声称文本门禁腿不吃 chromiumoxide 编译。
- **影响范围**：本地重复构建缓存命中、CI rust-cache 恢复与并行缓存写入、以及各门禁共享或各自构建的产物一致性。具体后果：（1）lint 假安全感：`sepctl browser` 的 CLI 编排主函数在 CI clippy 里从未被 lint 过（visual.yml 虽跑 `cargo build --features browser` 但没有 `-D warnings`，警告可随意通过）；（2）clippy 门禁照样为 workspace 其它成员支付浏览器依赖全量编译成本，10 分钟 job 上限包含 checkout 与 sepctl 编译后极易超时（本机隔离 target 冷编译 clippy 实测耗时 11m44s）。
- **修复建议**：明确拆两条 lint 门禁或一条带矩阵：纯文本核心用 `cargo clippy -p sepctl-core -p sepctl-site --all-targets -- -D warnings -D unsafe_code`（快、不拉浏览器依赖），另加浏览器腿 `cargo clippy -p sepctl -p sepctl-browser --all-targets --features sepctl/browser -- -D warnings -D unsafe_code`（timeout_min 提到 20 或充分预热缓存），保证 `--features browser` 的代码真实被 lint。
- **实测状态与置信度**：实测 cargo clippy 编译日志与超时参数核对确认；cargo 虚拟 workspace 默认成员规则明确。置信度高。


## ZS-R13｜高｜原编号 CLN-01｜Chrome user-data-dir 使用手工 temp_dir 路径而非 TempDir，错误/早退/进程退出均泄漏 profile（本机已堆积实证）

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-browser/src/lib.rs:679-681, 724-730, 753-766; tools/sepctl-browser/src/visualrun.rs:102-117
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：profile 目录通过 `std::env::temp_dir().join(format!("sepctl-chrome-profile-{pid}-{nanos}"))` 手工创建（lib.rs:753），只在 run() 与 run_visual() 正常跑完的最后执行 `let _ = tokio::fs::remove_dir_all(&profile).await`（错误忽略）。Chrome 启动后中途早退（lib.rs:679-681 `profile_only && perf_tasks.is_empty()` 返回 Err）在 `browser.close()` 与删 profile 之前就 return；`Browser::launch` 失败（visualrun.rs:115-117）直接 `?` 返回，profile 不删；close 结果忽略且未等待 Chrome OS 子进程完全退出即尝试删 profile，Windows 文件锁常导致删除失败。
- **影响范围**：系统临时目录、站点 `public/` 产物目录、宿主/CI 文件系统中的目录联接与符号链接边界、以及主题源素材目录。具体后果：每次异常结束、早退或 Windows 文件锁占用失败都会在系统临时目录永久留下一份完整的 Chrome profile（几十至上百 MB）。实证：本次审计仅跑 cargo test（未运行浏览器矩阵）时，本机 `%TEMP%` 已经存在数十个 `sepctl-chrome-profile-*` 残留目录（来自历史运行累积），证明泄漏在真实使用中持续发生。
- **修复建议**：改用 RAII `tempfile::TempDir`（或自封装 Drop guard 持有 profile 路径并在 Drop 中 best-effort 清理）包住整个运行期；所有返回路径统一经单一收尾 guard 关闭 browser、等待子进程退出后再清理；`keep_profile` 仅在显式调试旗标下保留并打印路径；清理失败打 warn 到 stderr 而不是静默 `let _ =`。
- **实测状态与置信度**：代码静态精读 + 本机 %TEMP% 现存残留目录实证（历史 PID 列表确认）。置信度极高。


## ZS-R14｜高｜原编号 CLN-03｜prune 的源目录保护可被绕过：直接对主题 static/ 运行会删掉真 mathjax/字体；JSON deleted 标志在删前决定

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/cmd/prune.rs:58-125, 175-179
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：`looks_like_repo_root(target)` 只在 `target` 同时含 `theme.toml` 与 `templates/` 目录时拒绝删除。然而 `mathjax` 与 `fonts/lxgwwenkaigb` 相对路径正是主题源码目录 `static/` 的直接子目录：`sepctl prune --target static --mathjax --cjk-fonts --yes` 传入主题的 `static/`（或任何站点仓库里直接叫 `static` 的目录）时，守卫检查 `static/theme.toml` 与 `static/templates` 不存在 -> 放行并 `remove_dir_all` 真实素材目录。此外 plan JSON 在循环开头构造 `"deleted": actually_delete && path.exists()`（删除动作之前），后续删除失败只记 reporter.error，已生成的 JSON plan 里该项仍写 `deleted: true`。
- **影响范围**：系统临时目录、站点 `public/` 产物目录、宿主/CI 文件系统中的目录联接与符号链接边界、以及主题源素材目录。具体后果：文档顶部信誓旦旦说“拒绝在仓库根执行 prune，防的就是删主题源素材”，但目标选 `static/` 子目录时照样把不可逆的字体与 17 MB MathJax 源素材删掉（除非有 git 干净副本恢复）；自动化脚本若按 plan JSON 的 `deleted` 字段判断删除结果会被误导。
- **修复建议**：若 target 解析 canonicalize 后名为 `static` 或其父目录含 `theme.toml`+`templates`，或目标 `mathjax` 与 `fonts` 同时带有主题源特征，拒绝执行并要求显式 `--i-know-public` 确认；强制校验 target canonical 后目录名为 `public`（除非显式覆盖）；先执行删除记录每项真实结果再生成 JSON `deleted` 字段。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R15｜高｜原编号 CLN-04｜自写递归遍历在 Windows 目录联接（junction）上会跨出根目录：purge 删外部文件、eager 改外部 HTML、audit 遇链接环栈溢出

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/sitecheck.rs:62-100, 125-172; tools/sepctl-core/src/audit.rs:447-459; tools/sepctl-core/src/sitemetrics.rs:140-157
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：Windows Rust std 中 junction（IO_REPARSE_TAG_MOUNT_POINT）的 `symlink_metadata().file_type().is_symlink()` 返回 false（std 仅把 IO_REPARSE_TAG_SYMLINK 判为 symlink），而 `is_dir()` 为 true。`purge_inner` 用 `meta.file_type().is_symlink()` 拦截链接后 `if meta.is_dir() { purge_inner(...) }`——注释声称“遍历只进入真实目录，不越过 root”，实际会跟进 junction 并在其目标目录里执行 `fs::remove_file` 删除所有匹配 `toc.*`/`sidebar*`/`authors.json` 的文件。`collect_by_extension`（eager_first_image 和 linkcheck 共用）同样跟随 junction，eager 随后对外部目录 HTML 执行 `fs::write`。`audit::collect_html` 用 `path.is_dir()`（直接跟随普通 symlink 与 junction）且没有 canonical 已访问集合，遇到 symlink 环无限递归直到栈溢出。
- **影响范围**：系统临时目录、站点 `public/` 产物目录、宿主/CI 文件系统中的目录联接与符号链接边界、以及主题源素材目录。具体后果：Windows 上 junction 不需要管理员权限即可创建。若 `public/`（或其子目录）含 junction 指向其它目录（例如 mono-repo 复用构建输出、恶意内容/PR 放置联接、测试夹具），`sepctl site build` 的 purge 会删除站外目录里的数据文件，`eager-first-image` 会改写站外 HTML 文件；`audit` 遇到目录符号链接环直接崩溃。对比之下 `linkcheck` 的最终目标检查做了 canonicalize 包含校验（703-710 行，这部分是好的），但页面枚举阶段的递归仍会越界读外部 HTML。
- **修复建议**：所有自写递归统一封装为一个 `walk_dir_no_reparse(root)` 安全迭代器：进入任何子目录前同时检查 `symlink_metadata` 与 canonicalize 后的路径必须 `starts_with(root_canon)`，并在 Windows 检查 `FILE_ATTRIBUTE_REPARSE_POINT` 属性位（junction 与 symlink 一并拒绝）；`audit::collect_html` 改用带 visited 集合且不跟随链接的实现（walkdir 默认 `follow_links(false)` 即可）。
- **实测状态与置信度**：基于 Rust std 在 Windows 的 reparse tag 语义与代码逐行对照确认（静态高置信，未在宿主仓写 junction 实测以免触碰边界外目录）。置信度高。


## ZS-R16｜高｜原编号 CLN-05｜stage_gitbook 输出目录守卫用词法路径不解析 symlink 父目录、允许 out 嵌套于 source 且只查 out==static 不查互相包含

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/gitbook.rs:613-694, 812-844
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：`validate_outputs` 用 `absolute_lexical`（仅拒绝 `..` 后拼 cwd，不 canonicalize 父目录）判断：`out_abs == static_abs` 相等即拒绝，但不拒绝 `out` 在 `static` 内或 `static` 在 `out` 内（如 `out=build, static=build/static` 时后建的 static 位于刚被清的 out 内；反向 `out=build, static=build/..` 等组合）；只拒绝 `source.starts_with(path)`（out 是 source 祖先），明确允许 `out` 位于 `source` 内部（619-639 行 `content_root` 也可含 out）。同时 `walk_files(&content_root)` 在 643 行执行，`validate_outputs` 与 `remove_dir_all` 在 665-675 行才执行。若 `out_abs` 的父路径中含 symlink/junction（如站点内 `out-link -> D:/external`），词法路径看着在站点内，`fs::remove_dir_all(&out_abs)` 会删到外部真实目录。对比 `main.rs` 的 `guarded_output`（668-704）canonicalize 了 parent 且拒绝 out 与 docs 互相包含，但 `run` 也只查 `out == static_dir`（763）不查二者互相嵌套。
- **影响范围**：系统临时目录、站点 `public/` 产物目录、宿主/CI 文件系统中的目录联接与符号链接边界、以及主题源素材目录。具体后果：用户传自定义 `--content-out`（如 `--content-out staged`）指向源目录内部时，首次构建产物留在源内，第二次构建 `walk_files` 把上次暂存页面重新当输入源扫描，递归膨胀、内容翻倍；`out` 与 `static` 嵌套时一次 `remove_dir_all` 会抹掉另一方已写文件；经 symlink 父目录可把递归删除引到站外目录。
- **修复建议**：统一复用 `guarded_output`（canonicalize 最近存在祖先目录并拼接剩余组件），显式拒绝 out/static 任何包含关系（`out.starts_with(static) || static.starts_with(out)`）与 source 关系（除非显式配置的独立暂存子目录且从输入 walk 中排除）；先校验输出再 walk 输入；拒绝 out/static 本身是 symlink/junction。
- **实测状态与置信度**：代码顺序与路径比较逻辑精读确认。置信度高。


## ZS-R17｜高｜原编号 COR-02｜TOC 树挂接把节点 clone 进父数组、把原节点 push 进栈，导致所有嵌套子项写入脱离树的副本而丢失（实测复现）

- **统一处置状态**：待实施（builder 正文改写与 TOC 逻辑修复，列入主代理 tools 收口）

- **位置**：e65d68da9660: tools/sepctl-site/src/toc.rs:763-777; tools/sepctl-site/src/gitbook.rs:569-580
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：两处 attach 同构：`parent.children.push(node.clone())`（或 `arr.push(node.clone())`）之后执行 `stack.push((indent, node))`。之后子节点 push 到 `stack.last_mut().1.children` 改的是栈里那份独立拷贝，已经 push 进树的祖先节点 children 永远不会再收到它们。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：隔离实测：SUMMARY 写 `* [阿尔法](a/alpha.md)` 缩进子项 `  * [阿尔法子节](a/sub.md)`，生成的 `toc.doc.a.zh.json` 中 `alpha` 没有 children 字段、整个 A 组 children 只有 阿尔法和贝塔，`sub.md` 节点完全消失。gitbook 的 `build_toc_items` 同理丢失三级及以下条目（现有单测只断言 `children[0].href`，刚好测不到孙子节点）。多层目录书稿的侧栏层级被静默压平并丢条目。
- **修复建议**：用路径索引（存父节点的索引路径 Vec<usize>）定位可变引用写入，或先按缩进构造 `Vec<Node>` 父子树再一次性返回；补充 3 层以上嵌套且多层分支断言子节点 title/href/keys 完整性的单元测试（toc.rs 与 gitbook.rs 各一组）。
- **实测状态与置信度**：隔离实测复现（SUMMARY 子项缺失于 toc.doc.a.zh.json），代码逻辑双重确认。置信度极高。


## ZS-R18｜高｜原编号 COR-03｜全站 TOC 在 book.is_empty() 分支跳过所有分组内的有键页面，生成的全局目录分组为空（实测复现）

- **统一处置状态**：待实施（builder 正文改写与 TOC 逻辑修复，列入主代理 tools 收口）

- **位置**：e65d68da9660: tools/sepctl-site/src/toc.rs:473-490, 435-436; tools/sepctl-site/src/toc_build.rs:196-221
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：build_summary_toc 中：`} else if let Some(k) = &key && (book.is_empty() || k.split('/').next() != Some(book)) { continue; }` —— 当 book 为空（全站目录）且 seen_group 为 true（遇到首个 ## 分组之后），`book.is_empty()` 恒真，所有带 key 的正常页面链接都被 continue 跳过。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：隔离实测：`toc.zh.json` 的 groups 只剩 `{"title":"A","href":"/a/"}`（children 为空数组被 skip_serializing_if 省略），SUMMARY 里的页面链接全部消失。同时注释（toc.rs:435-436、toc_build.rs:190-195）还写“各卷由 write_all 注入前言组/全站目录”，而 write_all 实际只 retain 了空标题前言组、并未把分组注入卷目录，注释与行为进一步脱节。
- **修复建议**：条件应改为 `k.split('/').next() != Some(book)`（仅当 book 非空且卷前缀不等时跳过），并为 `book.is_empty()` 的全站目录补断言“包含各分组全部链接”的单元测试；修正注释。
- **实测状态与置信度**：隔离实测复现（toc.zh.json 分组 children 为空）。置信度极高。


## ZS-R19｜高｜原编号 COR-04｜TOC 分类目录、卷键与链接解析的边界错误导致错链、坏锚点与非字母卷别名丢失

- **统一处置状态**：待实施（builder 正文改写与 TOC 逻辑修复，列入主代理 tools 收口）

- **位置**：e65d68da9660: tools/sepctl-site/src/toc.rs:366-415, 553-567, 647-679, 725-745, 779-785; tools/sepctl-site/src/gitbook.rs:468-476, 534-542; tools/sepctl-site/src/main.rs:1519-1545
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：（1）`build_catalog_toc` 不接 lang，分组 href 硬写 `/{catalog_page}/#{anchor}`；`write_all` 对 zh 和 en 都传同一个中文 `catalog_markdown`（zh/mu-lu-s.md）和 `"mu-lu-s"`——英文卷目录的分类链接与标题全是中文且指向 `/mu-lu-s/`。（2）`href_to_key` 只 trim 尾部 `.md`，`foo.md#sec` 变成 `foo.md#sec` 键失配；`gitbook::build_toc_items` 对 `foo.md#sec` 拼出 `/foo.md#sec/`（因不以 .md 结尾），`parse_summary` 又直接把 fragment 丢掉。（3）`catalog_groups` 不跳过代码围栏，代码块内的 `# 标题` 与行首链接被当成分类与条目。（4）`page_volume` 取 slug 首字符当卷名（数字归 "1"），别名节点 key 拼 `{book}/{slug}` 且 553 行检查 `page_volume(s) != Some(book)`，非单字母卷名全部不匹配；多目标 slug 循环覆盖 href/key/title 只保留最后一个却用 label 拼标题。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：英文侧栏的“分类目录”跳回中文目录页，分组名是中文；SUMMARY 或目录里带页内锚点的链接生成坏 URL 或匹配不到页面（显示成无链接纯文本）；非字母命名的卷无法生成别名目录项。
- **修复建议**：build_catalog_toc 显式接收 lang、按语言传对应 catalog markdown 与语言无关 URL（带 `/en/` 前缀）；链接解析统一用 URL/Path 拆分 path 与 fragment 再处理；catalog_groups 走行级围栏状态机；别名解析以目标页面真实 `PageRef.href` 与卷目录映射表为准，多目标生成多个子节点或分别列出链接。
- **实测状态与置信度**：静态精读确认（调用参数与格式化字符串直接核对）。置信度高。


## ZS-R20｜高｜原编号 COR-06｜wrap_math 行内代码反引号跨行匹配、多反引号失效、链接标签启发式误伤与 Zola shortcode 定界符未隔离

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:3266-3287, 3358-3366, 3381-3389, 3482-3491
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：（1）`wrap_math` 检测行内代码用 `stripped.find('`')` 在剩余整篇文本里找下一个单反引号，未限制在当前行——若正文有一个未闭合或奇数个反引号，会把其后几百行内容当代码跳过包装（或错配闭合）。（2）`transform` 用 `line.split('`')` 奇偶分段判断代码，对双反引号代码 `` `` `x` `` `` 或行尾转义 `` \` `` 奇偶全错。（3）`link_label` 只在闭定界符后紧邻 `](` 时生效，`\] (` 带空格或换行即漏判；反之链接文字里的真公式 `[Euler \(e\)](url)` 被当链接标签跳过包装，pulldown-cmark 会把 `\(` 当转义吃掉反斜杠。（4）`escape_math` 不处理 `{`/`}`，LaTeX 中 `{{...}}` 或 `{%` 序列仍原样保留。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：多反引号代码里的 `$x_1$` 被错误转实体或包装；正文里未配对反引号使后续公式漏包装；含 `{{`/`{%` 的公式在 Zola 渲染时先被 Zola 的 shortcode 预扫描捕获（Zola 在 Markdown 渲染前提取 `{{ }}`/`{% %}` shortcode，包进 `<span>` 完全挡不住），轻则 shortcode 解析报错让整站构建失败，重则渲染异常。
- **修复建议**：统一由 CommonMark parser 的 Event 流识别行内 Code 事件（天然支持多反引号与转义），删除 split('`')；链接标签场景改为精确解析 Markdown link span；针对 Zola shortcode，检查 Zola 配置或对非 shortcode 的数学源码在送入 Zola 前做 shortcode 安全转义/禁用冲突定界，并用含 `{{` 的 LaTeX 夹具跑真 `zola build` 验证。
- **实测状态与置信度**：代码逐行精读确认；Zola shortcode 预扫描顺序为 Zola 已知机制（本次未另跑含 `{{` 的 shortcode 崩溃用例，置信度高但对具体 Zola 报错文案标注未实测）。


## ZS-R21｜高｜原编号 COR-07｜transform_segment 不识别 HTML 标签/注释上下文，属性与注释内被注入 <sup>；转义反斜杠只看 1 字节且裸 ~ 无差别实体化

- **统一处置状态**：待实施（builder 正文改写与 TOC 逻辑修复，列入主代理 tools 收口）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:3505-3565, 3586-3592, 3662-3688
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：`transform_segment` 对每个 segment 扫描 `^{` 与 `_{` 直接输出 `<sup>`/`<sub>`，完全不跟踪是否处于 `<tag attr="...">` 属性内或 HTML 注释内；转义判断为 `seg.as_bytes()[abs-1] == 0x5C`（即只检查前 1 个反斜杠字节，不数连续反斜杠奇偶，区别于下方已定义的 `escaped_at`）。`escape_prose_tildes` 把除前一字符为 `/` 或反斜杠外的一切 `~` 改成 `&#126;`，其 `in_tag` 状态只在单个 segment 内维护。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：隔离实测：`<span title="a^{b}">` 被改成 `<span title="a<sup>b</sup>">`（属性值语义被破坏），HTML 注释 `<!-- 页码 p.1 x^{2} -->` 被改成含 `<sup>` 的注释（若属性不加引号，插入的 `<sup>` 会直接撕裂 HTML 标签）。`\$` 处理：写 `\\$x_1$`（字面反斜杠后跟公式）因前 1 字节是反斜杠被判为转义 `$` 而不开公式；任何希望使用 GFM `~~删除线~~` 的作者内容全部失效。
- **修复建议**：同样改用 Markdown 解析器文本节点处理上下标扩展（只对 Text 事件处理且跳过 HTML/Link/Code 上下文）；转义统一调用已有的 `escaped_at` 奇偶计数；`~` 转义改为只处理非成对 GFM 删除线的场景或由配置开关启用（SEP 否定符号需求做成 preset 开关 `escape_negation_tilde`）。
- **实测状态与置信度**：隔离实测复现（属性与注释内 `<sup>` 注入已在生成文件中核对）。置信度极高。


## ZS-R22｜高｜原编号 COR-08｜References 脚注重排基于逐行字符串规则，拆断多行脚注、误删普通脚注引用并误删引用块（实测复现）

- **统一处置状态**：待实施（builder 正文改写与 TOC 逻辑修复，列入主代理 tools 收口）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:1959-2028, 2055-2102, 2126-2176
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：`bibliography_def` 把任何 `[^key]:` 且 key 不以 `note-` 开头的行都当文献定义，只取该行文本；脚注续行（后续缩进行）完全不在 `biblio` 中；可达性裁剪 `kept.retain` 只保留定义首行（续行原样留在 `kept` 里成为孤立文本），且收集引用时跳过 `footnote_def_key(line).is_some()` 的行。`reference_note_marker` 只要出现在以 `>` 开头的行内就删除整行。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：隔离实测：正文 `正文引用真脚注[^1]`、定义 `[^1]: 这是真正的脚注（不是参考文献）...` 加一行缩进续行，生成结果中：`[^1]` 正文引用标记被删掉（zh 分支），文献列表里只剩 `- 这是真正的脚注（不是参考文献）...`，脚注续行 `    这是第二行缩进续行内容。` 孤立留在列表后面的原位置。真实脚注引用丢失、脚注定义结构被撕裂；多行参考文献条目的后续行同样变成无项目符号的游离段落。
- **修复建议**：用 CommonMark 脚注解析或先按 CommonMark 缩进规则把脚注定义聚合为“首行 + 后续缩进/空行续块”的完整块再处理；文献键集合必须由内容配置显式给出（或按文献区块内的定义归属识别），不能用 `note-` 前缀全局猜测；删除说明块只匹配完整行前缀/精确模板字符串而非子串 contains。
- **实测状态与置信度**：隔离实测复现（输出 front matter 后正文逐行核对）。置信度极高。


## ZS-R23｜高｜原编号 COR-09｜链接改写器 resolve_target / rewrite_html_attrs 多类合法链接被静默拆成文本或改出 404，子路径部署链接断裂

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:3455-3491, 3691-3738, 3774-3934
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：（1）resolve_target 只接受规范化后路径以 `zh/`、`en/` 或 `assets/` 开头，其它顶层目录（如 `notes/x.md`、非 zh/en 语言目录）一律返回 None；transform_segment 对 `!is_md` 且非绝对相对链接（如 `images/pic.png`）以及所有 is_md 失败链接执行“拆链接留 label”操作（3718-3731）。（2）查文件前不做 percent-decode（3913），链接 `foo%20bar.md` 在磁盘叫 `foo bar.md` 时判不存在并拆链。（3）生成 URL 一律域名根绝对 `/...`，不含 `base_url` 子路径前缀，静态资源非 md 分支直接拼未编码的 `rest`。（4）非 md 目标只要磁盘 `is_file()` 存在就改写（例如 `notes.html`），但 `copy_assets` 只复制 assets 与 public，从不复制这些 html 文件——生成的链接线上必 404。（5）rewrite_html_attrs 在 inline code 拆分之前跑，只认 `src="`/`href="` 双引号且值以 `.` 开头，会改代码片段里的字符串却漏掉 `src="img/a.png"`。（6）`zh/SUMMARY.md` 被当普通页暂存为 `content/summary.md`（`path = "summary"`，计入 stats.pages），非 zh 的 `SUMMARY*` 文件却被静默跳过（1277-1280）。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：隔离测试中已复现 `pages=8` 实际只有 7 个内容页（多出的 1 个是 `summary.md` 目录页副本）；含空格百分号链接、目录外 Markdown 链接、不以 `.` 开头的相对图片链接（`images/x.png` 在 `rewrite_html_attrs` 不改而在 `transform_segment` 若目标存在 `resolve_target` 又只认 zh/en/assets）出现改写失败甚至文本化；子路径部署（如 GitHub Pages 项目站 `/repo/`）下正文里的 `/a/x/` 与 `/assets/x.png` 链接在浏览器解析到 `https://host/a/x/`（丢子路径 404）。
- **修复建议**：统一基于解析器的 Link/Image 事件处理链接；先对 path 做 percent-decode 再规范化并查文件（确认存在且确实会被复制到产物才改写），非 `.md` 文件不在已知可复制资产集合时保留原样并告警而不是静默拆链；所有内部 URL 结合站点 `base_url` 的 path 前缀生成；SUMMARY.md 只作为目录输入不落成 content/summary.md 页面；`rewrite_html_attrs` 用 HTML parser 或只在非代码文本段处理并支持单引号与裸相对路径。
- **实测状态与置信度**：代码路径追踪确认；pages 计数含 SUMMARY 已在隔离 fixture 实测观察。置信度高。


## ZS-R24｜高｜原编号 COR-14｜linkcheck 主动跳过 javascript: 且 audit 不检查普通 <a> scheme，smoke 路径与空用例缺乏防护（Zola 实测产出 javascript 链接）

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/sitecheck.rs:196-237, 334-370, 520-590; tools/sepctl-core/src/audit.rs:196-215, 332-350
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：实证：本机 Zola 0.23.6 对正文 Markdown `[click](javascript:alert(1))` 原样渲染为 `<a href="javascript:alert(1)">click</a>`。builder 的 `resolve_target` 对非 mailto/tel/data 的相对 `javascript:...` 会因 `is_file` 失败拆成纯文本，但纯 Zola 站点路径（site build 不走 builder）或源内原生 HTML `<a href="javascript:...">` 会原样进 HTML。此时：`linkcheck_full` 的 `starts_with_skip_scheme` 明确包含 `"javascript:"` 直接 continue；`sepctl audit` 只查 `script[src]`、`link[rel=stylesheet]`、`img`、`a[href^='#']` 与 id/重复 id，完全不检查普通 `<a href>` 的 scheme；两者交叉都不管。另外 `check_smoke` 的 `case.path` 直接 `trim_start_matches('/')` 后 `root.join(rel)` 未校验 `..` 越界，空 `case = []` 返回 `(0, [])` 被上层判为“smoke 通过 0 条”；`linkcheck` 的忽略文件 `page|raw` 条目无 reason/expires 约束，且 `attr_values` 会把 HTML 注释、`data-href` 中的文本当 href 检查，注释中的 `id=` 被算作合法锚点。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：正文里的 `javascript:` 链接可以带着全绿 audit 与 linkcheck 上线（click 型 XSS/钓鱼跳转）；smoke 可用 `../` 读产物目录外文件做断言或通过空文件获得假绿；坏链只要加进 `tools/linkcheck-ignore.txt` 就永久豁免且不过期。
- **修复建议**：linkcheck 对显式 `javascript:`/`vbscript:` scheme 直接报错（不从黑名单跳过），audit 增加对 `a[href]` 非白名单 scheme（用 `site::split_scheme` 同源逻辑）的检查；smoke 路径过 `safe_relative_path` 并在用例数为 0 时返回错误或显式 `--allow-empty`；把 linkcheck-ignore 升级为带 reason/expires 的结构化 TOML 豁免；`attr_values` 改为 scraper 选择器提取真实 DOM 属性（忽略注释与 script 文本，严格按属性名匹配排除 data-href）。
- **实测状态与置信度**：Zola 渲染行为已在本机隔离实测（HTML 中 javascript: href 原样保留）；门禁跳过逻辑静态精读确认。置信度高。


## ZS-R25｜高｜原编号 DEC-01｜构建器把语言集写死为 zh 与 en，非双语内容仓无法使用

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:756-760, 780-813, 1184, 1210, 1277-1291, 1359, 1379-1408, 3937-3965; tools/sepctl-site/src/toc_build.rs:13, 60-62, 120-128; tools/sepctl/src/cmd/sitecmd.rs:126-138
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：run() 硬性要求 docs/zh 与 docs/en 同时存在（缺一返回错误），只遍历这两个目录；write_homepage 只认 README.md（zh）与 en/README.md；默认语言常量 toc_build::DEFAULT_LANGUAGE 写死 "zh"，collect_pages 的语言筛选只判断 ends_with(".en.md")，其它语言后缀（如 .fr.md）一律被跳过；front matter 硬写 lang 字段，path 只在 lang=="en" 时加 en/ 前缀。
- **影响范围**：所有通过 `sepctl site build` 或 `sep-site-builder` 暂存内容的站点，以及依赖对应 front matter/JSON 契约的主题 preset 模板与部署配置。具体后果：号称“GitBook 结构适配 + 通用文档主题构建”的 `sepctl site build`，一旦内容仓只有单语言 en、或只有 zh 而无 en、或含法语等第三语言，轻则报错退出，重则静默漏收语言；中文文件名以 .en.md 结尾时还会被误判为英文页。
- **修复建议**：把默认语言、语言列表、语言后缀映射与语言子路径策略做成站点配置（默认读取 Zola default_language 与 [languages.*]）；builder 按语言参数遍历，用显式语言后缀表识别文件，默认语言页是否落根目录由配置决定。
- **实测状态与置信度**：静态精读确认；代码路径清晰。置信度高。


## ZS-R26｜高｜原编号 DEC-02｜内容仓目录布局、元数据文件 schema、目录文件名与别名裁定格式全部写死在构建器

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:217-262, 777, 840-881, 1277, 1517-1524, 1541, 1617; tools/sepctl-site/src/toc_build.rs:241, 387; tools/sepctl-site/src/toc.rs:96-174, 565-567, 725-736
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：硬编码清单包括：baseline/entries.json（及 zh_doc、yuanwen.md、files[].kind=="main"、archive_edition、pubinfo.first_published/substantive_revision 字段）、zh/SUMMARY.md（且只认 `* [..](..)` 列表符 `*`，`load_summary` parse_bullet 不支持 `-` 列表，与 toc.rs parse_summary_line 支持 `*`/`-` 口径不一致）、zh/mu-lu-s.md、baseline/catalog.json 的 alias_rows.href_text/slug、baseline/alias-rulings.json 的 rows.see/slug、zh/ren-ming-biao.md 的 `| 原文` 表头与固定 3 列序、WIDE_PAGES = [ren-ming-biao, shu-yu-biao]、PREAMBLE_HEADINGS = [前言, 关于]、toc_build::write_all 内写死 "mu-lu-s" 目录键。别名与卷归属假定卷目录就是 slug 首字母（非字母数字归 None 或数字卷 "1"）且词条文件平铺在 `<卷>/<slug>.md`。
- **影响范围**：所有通过 `sepctl site build` 或 `sep-site-builder` 暂存内容的站点，以及依赖对应 front matter/JSON 契约的主题 preset 模板与部署配置。具体后果：构建器与 SEP-CN 内容仓的内部数据格式一一焊死。换任何一个其它百科/书籍内容仓，都必须伪造 entries.json、catalog.json、mu-lu-s.md、ren-ming-biao.md 和单字母卷结构才能复用 TOC 与页面元数据；`toc.rs` 文件头自称“未列入目录的页面不能丢、进 extra_entries 兜底分组”（9-10 行注释），而 621-627 行代码已改为不兜底只计数，注释与实现已直接矛盾。
- **修复建议**：将内容项目元数据映射抽成显式配置（如 [extra.sep.site.build.sources] 的 entries/summary/catalog/authors 路径与 JSON 字段映射，或默认读取内容仓自带 manifest）；卷 key 应来自页面路径首段而非 slug 首字母；同步删除过时注释。
- **实测状态与置信度**：静态精读确认，发现 parse_bullet 与 parse_summary_line 列表符口径不一致的新细节。置信度高。


## ZS-R27｜高｜原编号 DEC-03｜SEP 译文清洗规则硬改 Markdown 正文，属于内容项目知识而非通用构建能力

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:1341-1346, 1741-1782, 1792-1894, 1896-1957
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：硬编码删除或替换：标题末尾英文括号作者注（按含 `, ` 或 `、` 猜测）、`（supplement）` 后缀本地化、开头最多 3 行内的 `**First published ...**`、含 `首次发表于`/`首次發表` 的引用或斜体行、含 `（《` 且含 `词条补充材料` 的 en 行、`Notes（原文脚注...）`/`注释（原文脚注...）` 标题后缀、`References`/`参考文献` 与 `（引用注释）` 后缀；`body_is_stub` 绑定内容仓 `rules/01` 的“未译词条只有一行 H1”约定；再向 `[extra]` 写 `stub`、`source`、`authors`、`[extra.version].*` 等 SEP preset 字段。
- **影响范围**：所有通过 `sepctl site build` 或 `sep-site-builder` 暂存内容的站点，以及依赖对应 front matter/JSON 契约的主题 preset 模板与部署配置。具体后果：构建器并非在做通用 Markdown 规范化，而是在替 SEP-CN 的内容转换器做“返修清洗”。其它内容项目只要在开头写一行提到“首次发表于”的真实说明、或标题括号含逗号，就会被静默删行/改标题；主题通过 `preset = "sep-cn"` 已能做词条元信息展示，却仍需 builder 预先改写正文才能配合。
- **修复建议**：属于 SEP-CN 工作稿转换产物的清洗应前移到 SEP-CN 内容仓导出阶段（产出干净 Markdown 与 front matter）；必须保留在 builder 的通用转换须改成显式可选规则（配置列表 pattern->replacement）默认关闭；元数据字段 schema 写入主题 preset 文档契约。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R28｜高｜原编号 DEC-04｜参考文献回链依赖 `.sep-bib-backref[data-key]` 与 `fr-<key>-1` 的跨仓隐式运行时契约 hack

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:1959-1972, 2135-2167; static/js/footnotes.js:5-20, 42-43; static/css/layout.css:1186
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：builder 在文献列表项后输出 `<a class="sep-bib-backref" data-key="..." href="#">↩</a>`（Markdown 源码里故意写死 href="#" 绕开构建期链接检查）；主题 footnotes.js 运行时再遍历这些链接，拼出 `'fr-' + data-key + '-1'` 查 DOM id：找到才改 href，找不到直接 `a.remove()`。
- **影响范围**：所有通过 `sepctl site build` 或 `sep-site-builder` 暂存内容的站点，以及依赖对应 front matter/JSON 契约的主题 preset 模板与部署配置。具体后果：（1）绕开链接检查器的做法同时把“引用目标存在性”检查推迟并取消了——链接检查器看到的是占位 href="#"，真实锚点只在浏览器运行后由 JS 决定，JS 找不到时直接删链接，坏锚点永久隐身；（2）隐式依赖 Zola 0.23.6 内部脚注引用 id 格式 `fr-<key>-1`（且只回链到首次引用）；（3）禁用 JS 时链接保留 href="#"，点击跳页首。整条契约没有写在任何共享 schema/测试里。
- **修复建议**：放弃用假 href 骗过 linkcheck 的做法：优先在 Markdown 层用 Zola 原生脚注回链或显式稳定的 Markdown 内锚点；若必须用 JS 回填，应由主题提供正式 macro/shortcode 与对应 front matter/模板配置声明契约，并加“JS 禁用与无 JS 时回链存在且 href 有效”的夹具测试，同时让 linkcheck 把 `href="#"` 占位回链列为失败。
- **实测状态与置信度**：代码交叉核对确认（builder 与 footnotes.js 均已读）。置信度高。


## ZS-R29｜高｜原编号 DEC-05｜本应由主题选项提供的版式/模板/feed/排序/别名能力被 builder 硬写进 front matter

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:360-373, 737-747, 1147-1150, 1359, 1383-1444, 1585-1593, 1611-1617; zola.toml:119-130; theme.toml:105, 157
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：硬写 front matter：template = index.html/section.html/page.html/authors.html，layout = "wide"，sidebar = false，weight = 999999 或 SUMMARY 序号或 1_000_000，sort_by = weight/title，path，aliases（强制 /zh/... 旧前缀），generate_feeds = true（每个分区都开，尽管 theme.toml:157 全局写 generate_feeds = false），date 与 include_in_feeds = false（凡 ver.is_none() 即无 baseline 记录页面一律排除 feed）。write_authors 还无条件生成 `title = "作者列表"` 的 content/authors.md（与 zh/authors.md 同名冲突时静默覆盖），其注释说“这三页”而 WIDE_PAGES 只有 2 个元素。
- **影响范围**：所有通过 `sepctl site build` 或 `sep-site-builder` 暂存内容的站点，以及依赖对应 front matter/JSON 契约的主题 preset 模板与部署配置。具体后果：站点无法通过 theme.toml `[extra.sep]` 选项统一控制宽版页规则、模板选择、feed 开关、排序或别名策略；作者列表被当成所有构建者的强制页面输出。builder 与主题模板之间的“wide”含义（80vw、关侧栏、关右栏）由注释口头约定，主题修改 wide 版式时 builder 注释与字段组合不会自动同步。
- **修复建议**：把登记表页识别改为内容页 front matter 自带 `extra.layout = "wide"` 或按主题 preset 规则由模板侧判定（如 `page.extra.table_page` 或 `layout` 枚举）；generate_feeds、feed_limit、sort_by、模板映射改为 builder 配置项并从站点 Zola 配置继承默认；authors 页由 preset 配置开关显式启用且冲突报错。
- **实测状态与置信度**：静态精读确认（WIDE_PAGES 实测数组长度 2，write_authors 无条件调用）。置信度高。


## ZS-R30｜高｜原编号 DEC-07｜theme.toml 顶层的 ignored_content/ignored_static/generate_feeds/[markdown] 不被 Zola 合并，下游主题安装侧形同虚设

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: theme.toml:149-182; .github/actions/site-build/action.yml; tools/sepctl/src/cmd/sitecmd.rs:442-475
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：theme.toml 把 `generate_feeds = false`、`ignored_content`、`ignored_static`、`[markdown]`（bottom_footnotes、github_alerts 等）写在顶层，注释（151-153 行）宣称能靠 ignored_content/ignored_static 防止 toc.*.json 公开。隔离实证：在临时目录建最小主题，`theme.toml` 写 `ignored_static = ["**/secret.txt"]`、static/secret.txt 存在、站点 zola.toml 仅写 `theme = "t"`，运行本机 Zola 0.23.6 `zola build`，结果 `public/secret.txt` 存在（被原样复制进产物）。Zola 只合并 theme.toml 的 `[extra]` 到站点 extra，不合并其它顶层配置键。
- **影响范围**：所有通过 `sepctl site build` 或 `sep-site-builder` 暂存内容的站点，以及依赖对应 front matter/JSON 契约的主题 preset 模板与部署配置。具体后果：下游站点以 `theme = "zola-sep"` 正常方式安装主题、未在自己 zola.toml 里手抄 `ignored_static`/`ignored_content`/`[markdown]` 时，builder 写进 static/ 与 content/ 的全部 TOC JSON 都会先被 Zola 复制进 public/，只能靠 `sepctl site build` 后处理 `purge_build_only_assets` 删除；一旦用户直接运行 `zola build` 或 Zola watch 预览（例如 gates.yml 所有 job 直接 `zola build`），构建期目录数据与自定义底稿 JSON 即公开泄露。
- **修复建议**：文档与模板说明必须明确：站点 zola.toml/config.toml 必须显式声明 ignored_static、ignored_content、markdown 选项（theme.toml 的对应顶层行只作示例或移除并注释其非继承性）；`site init` 的 INIT_ZOLA 模板必须包含 `ignored_static = ["**/toc.*.json", "**/toc.json", "**/sidebar*.json"]`、`ignored_content` 与必要 `[markdown]` 项；builder 最好只把数据写到不被 Zola 当静态文件复制或自定义 data 目录。
- **实测状态与置信度**：本机 Zola 0.23.6 隔离实测复现（theme.toml 的 ignored_static 未生效，secret.txt 出现在 public/）。置信度极高。


## ZS-R31｜高｜原编号 DEC-08｜暂存器全删重建 content/ 与 static/（误删用户静态文件与 Zola 图片缓存），TOC 双写 + 别名模板污染源工作树

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:766-774; tools/sepctl-site/src/gitbook.rs:665-679; tools/sepctl-site/src/toc_build.rs:262-278; tools/sepctl/src/cmd/sitecmd.rs:203-214, 399-440; .gitignore:22-28
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：run() 与 stage_gitbook() 都先 `fs::remove_dir_all` 整个 out 与 static_dir 再重建；write_toc 把同一 TOC JSON 同时写到 `static/` 与 `content/` 两份（注释自承“过渡双写”，长期未删）；ensure_alias_template 在站点源码树写 `templates/internal/alias.html`，已存在则永不更新；主题仓自己的 `.gitignore` 不得不加上 `templates/internal/` 与 `static/processed_images/`（后者注释明确是 Zola `resize_image` 生成的图片处理缓存）。
- **影响范围**：所有通过 `sepctl site build` 或 `sep-site-builder` 暂存内容的站点，以及依赖对应 front matter/JSON 契约的主题 preset 模板与部署配置。具体后果：（1）站点若把用户手工维护的 `static/CNAME`、`static/favicon.svg`、自定义静态文件放在 `static/` 下，`sepctl site build` 会无提示全部删掉；（2）每次构建先删 static/ 把 Zola 已缓存的缩放图片一并抹掉，迫使 Zola 每次重算图片处理（缓存失效）；（3）`ensure_alias_template` 写入后主题后续升级 ALIAS_TEMPLATE 内容时，因“已存在不覆盖”老站点永远用旧脚手架；（4）content/ 双写依赖 ignored_* 或后处理删除。
- **修复建议**：不要把构建期暂存目录指向站点用户 static/ 根：为暂存产物使用独立目录（如 `content/` 之外结合 Zola mount，或只清理自己管理的子目录 `.sep-build/` 并在 config 写 mount）；删除 content/ 双写；alias 覆盖模板随主题版本校验哈希或改由主题模板/配置方案替代，确实需脚手架时写 `.gitignore` 之外并记录生成版本号自动刷新。
- **实测状态与置信度**：代码与 .gitignore 交叉确认；Zola 合并行为另有实测佐证。置信度高。


## ZS-R32｜高｜原编号 DEC-10｜GitBook 通用暂存器把非 md 文件一律复制进 static 公开，且任意深度按名跳过 content/static/public/target 目录

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/gitbook.rs:16-29, 178-217, 648-694, 766-783
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：walk_files 在任意目录层级遇到名字等于 SKIP_DIRS（content、static、public、target、themes 等）或以 `.` 开头的目录一律跳过；stage_gitbook 把所有非 `.md` 文件放进 `asset_rels` 并原样复制到 `static/` 对应相对路径；目录缺索引时写死英文 `title = "Home"`；补出的 section front matter 写 `sort_by = "weight"` 但页面根本没有写 `weight`。
- **影响范围**：所有通过 `sepctl site build` 或 `sep-site-builder` 暂存内容的站点，以及依赖对应 front matter/JSON 契约的主题 preset 模板与部署配置。具体后果：根目录直接作为 GitBook 源时，`zola.toml`、`.gitmodules`（点文件跳过但 zola.toml 不跳过）、`Cargo.lock`、构建脚本输出外的任意非 md 文件都会被复制进站点 static/ 并部署为公开可下载文件（配置/工程信息泄露）；正文中名为 `target/` 或 `public/` 的章节目录被静默跳过；生成的 section 按不存在的 weight 排序。
- **修复建议**：资产收集默认只允许白名单扩展名（图片/字体/音视频/PDF 等静态媒体）或只收集被 Markdown/HTML 引用到的资源，绝不把 `.toml`/`.lock`/脚本文件复制进 static/；SKIP_DIRS 只用于源根层级排除构建输出目录；为 GitBook SUMMARY 解析顺序生成 weight 或用 `sort_by = "title"` 并配置化；fallback 标题取站点配置。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R33｜高｜原编号 ENG-04｜lints 配置覆盖缺口：`sepctl --features browser` 下的代码完全不在 CI clippy 与测试执行面内

- **统一处置状态**：部分已落地（gates.toml 已加 cargo test 与 clippy browser feature，提交 bde6cd5）；flaky server 修复与 EXPECTED_GATE_COUNT 常量待合并同步

- **位置**：e65d68da9660: tools/Cargo.toml:23-28; tools/gates.toml:153-161; tools/sepctl/Cargo.toml:29-40
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：lints 基础配置合理（workspace `unsafe_code = "forbid"`、clippy `all = warn`、四 crate `[lints] workspace = true`），但 CI clippy gate 不带 `--features browser`（详见 CAC-05），同时没有任何 CI 步骤对 `-p sepctl --features browser --all-targets` 跑 `clippy -D warnings`：visual.yml 跑了 `cargo build --locked -p sepctl --features browser` 无 `-D warnings`，browser 分片用 `cargo run` 也无 `-D warnings`。叠加 CI 不跑 `cargo test`（GAT-01），`sepctl/src/cmd/browser.rs` 与 `cmd/visual.rs` 近 600 行特性门控代码处于 lint 警告、测试执行双盲区。
- **影响范围**：`tools/` workspace 编译、跨平台（Windows gnullvm / Linux / macOS）工具链安装、lint 覆盖与开发者本地测试体验。具体后果：clippy `-D warnings` 在默认特性下 exit 0（本次实测 workspace clippy 也是 0 警告退出，因为 clippy 未检查 sepctl 的 browser 分支代码——`sepctl-browser` 库被检查了但 `cmd/browser.rs` 的调用层没查），不能证明开 `--features browser` 后 `-D warnings` 依然能过。
- **修复建议**：CI 增加显式步骤或门禁：`cargo clippy --locked --manifest-path tools/Cargo.toml -p sepctl -p sepctl-browser --all-targets --features sepctl/browser -- -D warnings -D unsafe_code`（在 browser 腿或专用 lint 腿跑，缓存独立）；本地验收同样把这一条纳入 Rust 优化验收命令。
- **实测状态与置信度**：配置推导确认；本次按任务指定的 clippy 命令（未加 features）实测 exit 0，不能外推 browser feature 分支零警告。置信度高。


## ZS-R34｜高｜原编号 GAT-03｜gates.toml 自检与执行器的安全模型漏洞：post_build/needs_artifact/timeout 上限未校验，git/cargo 白名单可间接执行任意命令，--format json 被进度行污染

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/gates.rs:99-189, 219-288; tools/sepctl/src/cmd/gates.rs:22-106
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：（1）`Gate::safety_violations` 只遍历 `self.run` 不检查 `post_build`；`verify` 不校验 `needs_artifact` 取值集合、不限制 `timeout_min` 上限。（2）黑名单字符只列 `; & | ` $ ( ) < > " '` 与控制符，但 `ALLOWED_EXECUTABLES` 含 `git` 和 `cargo`：例如 run 写 `["git", "-c", "core.fsmonitor=<命令字符串>", "status"]`（`<` 被禁，换成无 `<` 的 `touch C:/temp/pwn` 或写文件到绝对路径命令：空格、`=`、`/`、`:` 均不在禁用字符集）即可让 git 执行外部命令；`cargo install <crate>`、`cargo run -p <PR新增含build.rs的crate>` 同理直接执行任意代码。说明这套“元字符黑名单”挡不住蓄意 PR，只能防误写。（3）`cmd/gates.rs` `execute` 在 JSON 模式下仍打印 `▶`、`✓`、`✗` 到 stdout（部分 ✗ 走 stderr 但 ▶/✓ 走 stdout），违反模块头“stdout 只有 JSON”承诺；MANIFEST 写死相对 `"tools/gates.toml"` 且不支持 `--root`。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：（安全语境须准确）：在公开仓 PR 场景下，gates.toml 本身 PR 可改，Cargo.toml/build.rs 也 PR 可改，因此真正防供应链 RCE 的边界是 GitHub fork token 只读、不授 secrets、不用 pull_request_target 跑未审代码，而不是 gates.toml 元字符黑名单——当前文档（gates.toml 头 10-15 行）把自检描述成强安全笼子，容易误导维护者放松对其它执行路径的审查。（功能）JSON 输出混入文本行会让任何机器消费 `gates --run --format json` 的调用方解析失败。
- **修复建议**：文档明确威胁模型边界（自检防手滑与配置漂移，不防恶意 PR 代码执行）；删除未消费 `post_build` 字段或纳入同等校验；校验 `needs_artifact` 枚举与 `timeout_min` 合理上限（如 1..=60）；`execute` 进度信息一律写 stderr（`eprintln!`）保持 stdout 单 JSON；支持 `--root` 或在文档注明必须在仓根执行。
- **实测状态与置信度**：代码与 token 字符集逐行核对确认。置信度高。


## ZS-R35｜高｜原编号 GAT-04｜同一 timeout_min 同时充当整个 GitHub job 上限与内部命令执行上限，未给环境安装/编译预留预算且冷编译实测超期风险高

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: .github/workflows/gates.yml:115-195, 218-220; tools/gates.toml:153-161, 214-220; tools/sepctl/src/cmd/gates.rs:50-56
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：`gates.yml` job `timeout-minutes: ${{ matrix.timeout_min }}`（默认 5 分钟）：job 内串行执行 checkout（fetch-depth: 0 全历史！）、切 host、install Zola、install Rust + llvm-mingw 下载解压、rust-cache 恢复、`zola build` 准备产物，最后才 `cargo run` 编译并启动 sepctl，由 sepctl 再给内部 gate 一个完整的 `timeout_min` 分钟超时。所有 gate 都用 `cargo run --locked ...` 现场编译 `sepctl`（无共享预编译二进制 job），`fmt` 这种只需毫秒级运行的 gate 也要先冷编译 sepctl 本体。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：5 分钟是 GitHub job 总上限，不是 gates.toml 注释声称的“纯 gate 执行上限”。一旦 rust-cache 未命中或 llvm-mingw 下载慢，job 在执行 `cargo run` 冷编译阶段就逼近 5 分钟，被 GitHub 强杀后连“哪个门禁失败”都没来得及报告；clippy 门禁 `timeout_min = 10` 要装完全部编译环境 + 冷编译 workspace（含 browser 依赖）——本次本机隔离冷缓存跑 clippy 实测耗时 11 分 44 秒（11m44s），在无 rust-cache 命中的 PR 上极易超 10 分钟 job 上限被误判为 lint 失败。另外 checkout 一律 `fetch-depth: 0`（为了 `SOURCE_DATE_EPOCH` 只需首提交时间，却拉全历史）进一步拖慢每个 job。
- **修复建议**：解耦两个超时：job `timeout-minutes` 按环境+构建+执行总开销单独设上限（如文本 15 分钟、clippy 25 分钟），内部 gate 执行 `timeout_min` 保持门禁自身合理预算（另由 workflow 传独立 env 或在 plan matrix 中另给 `job_timeout_min`）；CI 用单独 prebuild 作业构建 sepctl 二进制后把 `sepctl` 可执行文件以 artifact 分发给各门禁 job 直接执行（免去每 job 重复冷编译 sepctl）；除确需 git log 的 job 外 `fetch-depth` 改 1（SOURCE_DATE_EPOCH 可经 checkout 后单点 `git fetch --depth=1 origin <sha>` 或用 GitHub 事件 head_commit timestamp）。
- **实测状态与置信度**：workflow 步骤链与本机 clippy 计时实测确认。置信度高。


## ZS-R36｜高｜原编号 GAT-05｜浏览器分片合并缺覆盖集校验、merge 恒退出 0、汇总字段口径偏差与 JUnit csp 硬编码 0

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/report_merge.rs:20-22, 87-126, 142-250, 271-318; tools/sepctl/src/cmd/merge.rs:19-63; .github/workflows/gates.yml:222-351
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：（1）`merge` 只拒绝视口跨片重叠与重复 `id`、`environment` 不一致，不要求输入份数（`paths` 只有 1 份也合并成功，147 行错误文案“至少一份”），也不核对合并后的视口集合是否等于预期 6 档、路由集合是否等于预期全站页面——少一整档视口或一整批路由“在结构上照样绿”（与其模块头 9 行注释“少跑一档视口也不会有人发现”的反向承诺相矛盾）。（2）`cmd/merge.rs` 最后无条件 `EXIT_OK`：即使合并后 `summary.failed` 大于 0 也返回 0。（3）`browser` 门禁本身在 `gates.toml` 中整条命令与 `gates.yml` browser 分片执行的不是同一条命令（gates.toml 无 `--viewport` 6 档分片参数），`gates.yml` 用 `--except browser` 剔除它再手工跑分片，两份清单并非“单真源”。（4）`merge` 的 `environment` 相等检查因 `environment` 含 `base_url` 等需两 shard 相同（同 port 同参数，可行），但重算的 summary 键集与 `RunReport::to_json` 原生 summary 不一致（原生有 `console_warnings`、`log_warnings`、`issues`、`layout_skipped`、`perf_failed`、`flame_runs` 等键，合并 summary 把它们全丢掉，`perf_samples` 原生含义是 `self.perf.len()` 而重算变成“LCP 非空条数”）；`junit_xml`（report_merge.rs:109）里 `csp={}` 格式化参数写死字面 `0`，失败消息中的 CSP 计数永远是 0。另外 merge 不合并也不失败于 `perf_pages` 中 `perf` 为 null 或 `flame_error` 非空的性能失败项。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：分片配置失误漏跑一档视口或部分路由时聚合报告不会报红；任何把 `sepctl browser-merge` 接入 CI 的调用方都会因恒返回 0 而在有失败页面时拿到绿灯；合并报告 summary 与单份报告 schema 不一致，下游按固定键解析会丢字段或拿 NaN/0。
- **修复建议**：`merge` 增加显式 `--expect-viewports`（默认 6 档）与 `--expect-routes`（可由清单或 sitemap 计算）覆盖断言，至少要求分片数与预期一致；`cmd/merge.rs` 在 `summary.failed > 0` 或 `perf` 失败项存在时返回 `EXIT_FAIL`；统一 `summary` 字段与单份报告 schema（复用同一函数）；修正 junit 的 `csp` 计数参数；把 browser 分片参数从单一数据源生成（或修正 gates.toml 注释说明 browser 门由专门 job 承载而非 matrix 执行）。
- **实测状态与置信度**：report_merge 与 lib.rs 的 to_json 键逐一对照确认；merge.rs 退出路径静态确认。置信度高。


## ZS-R37｜高｜原编号 GAT-06｜负向夹具“构建失败即通过/文件不存在即拒绝”空过漏洞，与浏览器 allowlist 作用域丢失及过期错误码错位

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/fixtures/mod.rs:1772-1808, 1857-1880; tools/sepctl/src/cmd/fixtures.rs:117-139; tools/sepctl-core/src/allowlist.rs:1-9, 312-320; tools/sepctl/src/cmd/browser.rs:302-318; tools/sepctl-browser/src/lib.rs:1310-1317
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：（1）`Assert::BuildFailsOrTreeClean` 只要 `build_failed` 为 true 就返回 None（通过），完全不看 stderr 失败原因；F6 XSS `javascript:` 负向用例若因模板本身被改坏全局语法错误而 build 失败，照样绿。（2）`tolerable` 在 cmd/fixtures.rs 只要一个阶段里有一条负向断言，整阶段构建失败都被容忍（其它正向断言随后可能对旧产物评估——虽多数 NotContains 文件不存在时报错，但 TreeNotContains 在 public/ 不存在时返回 None 通过）。（3）`SiteRejects` 把 `crate::site::check_file` 的 `Err(_)`（文件不存在、IO 读取失败、TOML 语法解析失败）统统视为“拒绝成功”——夹具写错文件名根本没生成目标 TOML 时负向用例照样通过。（4）`Browser` allowlist：schema 支持 `match` 等字段（`derive_id` 中 `entry_table.get("match")` 可见预期），但 `cmd/browser.rs` 只抽取 `entry.fields.get("rule")` 放进扁平 `Vec<String>`，`lib.rs:1314` 只按 `item.rule` 字符串匹配全局抑制 axe 违规——针对某个选择器或某个 URL 写的豁免变成了全站所有页面该规则一律豁免。且未按 `is_valid_at` 过滤条目。（5）过期条目：allowlist 模块头注释说“expires 过期的条目视为失效，原违规重新计入失败”（即应让原违规重新出现导致 exit 1），实际 parse 直接产出 error Finding 并由 browser.rs 返回 `EXIT_INTERNAL`（4，工具内部错误）——把“豁免到期需复核”混成“工具坏了 4”，且原违规并没有重新计入失败。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：安全负向测试可能在没有真正触发预期防护的情况下绿；浏览器 a11y 豁免范围被静默放大（一个局部已知缺陷换来全站同规则免检）；豁免到期或 schema 输入错误退出码与契约文档不一致。
- **修复建议**：`BuildFailsOrTreeClean` 要求 `BuildFailsWith` 一样匹配预期 stderr 片段，或者至少构建失败同时排除模板编译类无关错误并单列计数；`SiteRejects` 仅当 `check_file` 返回 `Ok(report)` 且 `report.has_errors()`（目标校验器真实解析并判违规）才通过，`Err` 一律算夹具自身错误；allowlist 结构体显式定义 `rule`、`selector`/`url_match` 作用域并在 `lib.rs` 按 axe 违规节点的 selector 与当前 URL 匹配后才 suppress；过期条目行为统一为“条目失效、原违规按普通违规判失败（exit 1）”并在报告中显式给出 `allowlist-expired` 标签，schema 解析错误才走 4。
- **实测状态与置信度**：代码逐行精读确认。置信度高。


## ZS-R38｜高｜原编号 GAT-07｜audit 与 linkcheck 的 URL 解析、base_url、百分号解码和产物视图互相矛盾（多处假绿与假红）

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/audit.rs:55-65, 113-128, 196-260, 383-443; tools/sepctl-core/src/sitecheck.rs:298-450, 473-503, 534-590, 641-737; tools/sepctl/src/cmd/sitecheck.rs:51-90; tools/sepctl/src/cmd/sitecmd.rs:275-290, 374-397
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：分项核实如下：
1. `audit::classify` 对相对 src（`img.png`、`../img.png`）不按当前 HTML 页面 URL 解析，直接当根相对 path 交给 `local_exists` 拼 `site_dir.join(...)`（local_exists 随后 `safe_relative_path` 把开头的 `..` 弹空拒绝），合法相对资源被误报 missing（或根目录恰好同名文件造成假绿）。
2. `audit` `same_host` 只比 `url.host_str()` 不比端口与 scheme；`local_exists` 的 `path.strip_prefix(base_path)` 不按路径段边界（base_path `/zola` 会把 `/zola-sep/a.css` 剥成 `-sep/a.css`）。
3. `audit::read_base_url` 只读 `site_dir.parent()/zola.toml`（不读 `config.toml`），手写行扫描不剥行尾注释/单引号，失败静默回退 `http://localhost/`——`config.toml` 站点会把自身域名绝对 CSS/JS 全判为站外资源。
4. `expect_integrity` 只查 `attr("integrity").is_some()`：空字符串 `integrity=""` 通过，伪造哈希值也通过（不对实际文件算 sha384 校验）；`is_zola_generated` 按 basename 匹配 giallo 豁免任意目录。
5. `linkcheck_full` 同源绝对 URL 分支在 377 行 `percent_decode(url.path())` 一次，传进 `resolve` 后 721 行 `percent_decode(joined.path())` 又解码一次（double decode）；而相对/根相对分支在 395 行未先解码、只在 resolve 解一次——同一 URL 两种写法结果不同。`percent_decode` 用 `decode_utf8_lossy`（不产生 panic，但 `%FF` 与 `%FE` 都变 U+FFFD 碰撞）。
6. `linkcheck` `normalize_internal_path` 对相对路径（如 `foo/`、`../bar/`）在 `resolve` 按页面 URL 解析之前就要求 `has_base_prefix(path, base_path)`：只要站点部署在子路径 `base_url`（如 GitHub Pages 项目站 `/zola-sep/`）下，普通相对链接全部因 `path` 不以 `/zola-sep/` 开头被误报“缺少 base 路径前缀”。配合 builder `resolve_target` 写出的根绝对链接（不带 base 前缀）在子路径部署下既真 404 又被误报。
7. `resolve` 中 `base.join(target).unwrap_or(base)` 把解析失败的畸形 URL 静默回退成当前页面自身 URL（自己指自己永远存在假绿）；`Url::parse("http://sep.invalid{page_url}")` 失败也回退站点根。`attr_values` 手写扫描把 HTML 注释、`<script>` 文本、`data-href` 内的 href 以及注释内的 `id` 当成真实链接/锚点。
8. 独立 `sepctl linkcheck`（cmd/sitecheck.rs:68）调用 `sitecheck::linkcheck`（不传 base_url、不读 skip_prefixes），而 `sepctl site build --check` 调用 `linkcheck_full` 传 base_url 和 skip_prefixes；`site_base_url`（sitecmd.rs:374-397）只认 zola.toml/site.toml/sep-site.toml 手写行解析（不认 `config.toml` 与单引号）——两个入口跑同一个检查器结果不同。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：带子路径 base_url 的站点（正是 Pages 项目站默认形态）站内 linkcheck 大量误报或 builder 链接真实 404；审计器在 config.toml 站点、相对资源、SRI 有效性上给出错误结论；同一产物用独立 linkcheck 与 site build --check 得到不同判定。
- **修复建议**：统一底层链接检查内核：使用 scraper 抽取真实 DOM 节点的 href/src/id（避免注释/属性子串误配），相对 URL 一律先用 `Url::join(page_url)` 解析到页面基准再规范化与剥离 base_path（剥离按 segment 边界），百分号解码全程只做一次并使用 `percent_decode_str(...).decode_utf8()` 严格 UTF-8（失败原样报错）；非法 URL 直接记 broken 不 fallback；base_url 与配置统一用 `toml` crate 从 zola.toml/config.toml 解析；audit 的 integrity 校验改为计算文件 sha384 并比对 base64 摘要（或只查非空 + 格式但明确声明不验哈希）；独立 linkcheck 子命令补齐 `--base-url` 与 skip_prefixes 参数与 site build 共用入口。
- **实测状态与置信度**：代码逐行交叉追踪确认；`normalize_internal_path` 前缀逻辑已用具体字符串推演。置信度高。


## ZS-R39｜高｜原编号 GAT-18｜init 生成的可复用工作流引用浮动 @v3 tag 并授高权限；deploy-pages 自动执行站点 bash 脚本在检查之后改产物；SITE_ARGS 未加引号产生 glob 展开

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/cmd/sitecmd.rs:477-504; .github/workflows/deploy-pages.yml:243-261; .github/actions/site-build/action.yml:76-87
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：（1）`INIT_WORKFLOW` 写死 `uses: taophilosophy/zola-sep/.github/workflows/deploy-pages.yml@v3`（非 commit SHA），生成的调用方 workflow 授予 `pages: write`、`id-token: write`（注释还提示 sync-submodules 时要 `contents: write`）。`init` 还打印指引 `git submodule add -b main` 跟踪主题主分支。（2）`deploy-pages.yml` 在 `site build`（含 zola build、purge、pagefind、linkcheck、smoke）和可选预算都跑完之后、`upload-pages-artifact` 之前，自动执行站点仓库的 `bash tests/deploy-gates.sh`（不存在则跳过）——脚本可任意修改已审计的 public/ 内容后原样上传。讽刺的是主题仓自己有 `no-legacy-scripts` 门禁禁 `.sh` 门禁，而正式部署工作流主动调用站点 `.sh`。（3）`site-build/action.yml:82` 中 `args+=(${SITE_ARGS})` 变量未加双引号：Bash 会对其做 word splitting 和**文件名通配展开**（若参数中含 `*`、`?`、`[...]`，例如 `--only '/demo/*'`，会展开成当前目录匹配的文件名）——注意这不构成 `$(...)` 命令替换重执行（Bash 不对变量展开结果做二次命令替换求值），但会静默改变传入 CLI 的参数列表。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：主题仓 `@v3` 可动 tag 或 main 分支若被推送污染，所有用 `site init` 生成薄调用工作流的下游站点在下次部署时自动执行新代码并持有 OIDC Pages 部署权限与（可选的）写仓权限；站点脚本在部署门禁之后改产物绕过审计；带通配符的 CLI 参数被路径展开损坏。
- **修复建议**：生成的 workflow 引用改为固定 commit SHA（或文档强烈建议并说明 `@v3` 信任假设），权限保持最小必需；站点自定义部署检查若保留，明确文档它属于“部署前最后打包前钩子”并在其后重跑轻量完整性哈希/链接检查或禁止写 public（只读挂载校验）；`SITE_ARGS` 的拆分改用 Bash 数组安全解析（避免 glob：`set -f` 关闭 pathname expansion 后再分词，或使用 JSON 数组输入解析）。
- **实测状态与置信度**：workflow/bash 语义分析确认（区分了 glob 展开与命令替换，未夸大命令注入）。置信度高。


## ZS-R40｜高｜原编号 GAT-19｜`sepctl budgets` 预算门禁缺 [budgets] 表或拼错键时静默零项通过，critical_css 预算被计数但永不判定，`--metrics` 缺字段默认 0

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/metrics.rs:227-305; tools/sepctl/src/cmd/metrics.rs:109-190; budgets.toml:10-18
- **严重度与理由**：**高** —— 已证实或可沿明确代码路径触发门禁假绿/绕过、内容或链接错误输出、敏感文件/目录越界风险或显著资源泄漏。
- **证据**：（1）`Budgets` 与 `BudgetItems` 都 `#[serde(default)]` 且没有 `#[serde(deny_unknown_fields)]`：若把表名写成 `[budget]` 单数、或键写成 `js_gzip_kbb`，serde 静默忽略未知键并把已知键全置 `None`——`run_budgets` 得到 `violations` 为空，Reporter 输出 `预算通过：0 项` 并退出 0。（2）`BudgetItems` 包含 `critical_css_gzip_kb`，`count_limits`（cmd/metrics.rs:161-172）把它计入“预算通过 N 项”的 N，但 `metrics::check`（278-303）根本没有检查这一项（302 行注释“由调用方填入实测值再判”而 Metrics 结构体里连这个字段都没有）——budgets.toml 里一旦取消注释 `critical_css_gzip_kb = 25`，门禁报“预算通过：6 项”却一项都没比过它。（3）`budgets --metrics FILE` 的 `read_metrics` 对每个字段 `.unwrap_or(0.0)`：传一个 `{}` 空 JSON 进去，所有 Metrics 字段全是 0，所有预算判过；且 to_json 已先 `round2` 四舍五入到两位小数，重建回字节数再比会引入舍入误差。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：`budgets` 是 21 条 CI 门禁之一（三腿都跑，needs public），其“防无意识变大”的职责可以被一次拼写错误或表名笔误无声废除，且输出“预算通过：0 项”不会触发任何人警觉（因为 CI 只看退出码）。
- **修复建议**：给 `Budgets`/`BudgetItems` 加 `#[serde(deny_unknown_fields)]`，并在 `run_budgets` 中当 `count_limits == 0`（未设置任何有效预算项）时返回错误或显式警告非零；未实现 `critical_css` 指标前从 `BudgetItems` 移除该字段并同步从 `count_limits` 删除（或实现真实度量后再开放）；`--metrics` 反序列化用强类型 serde struct 并要求所有必要字段存在、禁止把四舍五入展示值当精确测量值回读。
- **实测状态与置信度**：代码逐行精读确认。置信度高。


## ZS-R41｜中｜原编号 BLD-03｜site build 调用 zola/pagefind 使用无超时的 .status() 且不复用仓内 proc 模块，继承 stdin 无限等待

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/cmd/sitecmd.rs:217-235, 249-262; tools/sepctl/src/proc.rs:59-70
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`sitecmd.rs` 直接 `Command::new(...).status()`（未设 stdin(Stdio::null())、未设 timeout、未用 crate::proc）；proc.rs 自身还另提供 `run`/`run_in_dir` 两个不设超时的函数，与模块头注释“必须有超时；超时按 4 退出”直接矛盾。
- **影响范围**：执行 `sepctl site build`、CI 安装步骤或经 `proc` 调起外部子进程的本地开发与 CI 构建环境。具体后果：本地或自托管 runner 上 Zola 卡在文件锁/资源读取、Pagefind 异常挂起时，`sepctl site build` 无限期挂起（CI 只能等整个 25/30 分钟 job 超时被硬杀）；`proc::run` 被其它门禁调用时同样无超时。
- **修复建议**：`sitecmd` 改用 `proc::run_with_timeout`（zola、pagefind 可配置超时，默认如 600s，stdin 置 null），删除或收窄 proc 无超时入口，强制新调用方默认走带超时接口。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R42｜中｜原编号 BLD-05｜install-check 测试的是已提交 HEAD 而非工作树，PATH 净化误删整个系统目录且“0 warning”文案从未检查 stderr

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/cmd/install.rs:105-126, 149-198, 251-266, 281-344; tools/sepctl/src/proc.rs:212-265
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：（1）scaffold 用 `git submodule add` 把本地 `theme_src` 装进临时站点——git submodule 克隆的是 git 对象库里的提交，工作树未提交改动完全不会进入被测主题。（2）`sanitized_path` 的 `dir_contains_forbidden` 只要某目录里存在 `node`/`python3` 等任何一个可执行文件就把该目录整体从 PATH 剔除：在 Linux `/usr/bin` 几乎总有 python3 -> `/usr/bin` 整个被删（连同里面的 git/sh/其它工具）；而泄漏断言只检查 `node`、`python3`、`bun` 三个名字（漏 `python`、`npm`、`npx`）。（3）成功文案硬写 `两次构建（zola.toml / config.toml）0 warning`，但 `build` 闭包在 `output.success()` 分支完全不检查 `output.stderr` 是否含 warning。
- **影响范围**：执行 `sepctl site build`、CI 安装步骤或经 `proc` 调起外部子进程的本地开发与 CI 构建环境。具体后果：开发者本地改了主题源码未 commit 就跑 `sepctl install-check`，得到绿灯时测的其实是旧代码；净化 PATH 在某些机器上可能剔掉 zola 所在目录导致误报失败或把测试变成证明另一个问题；`0 warning` 宣传语无事实依据。
- **修复建议**：scaffold 改为复制当前工作树（用 materialize/copy_tree 排除 target/public/.git）到临时 submodule 仓库并 git add/commit 后再 `submodule add`，保证测的是当前源码；PATH 净化改为逐个拒绝命中可执行文件但保留同目录其它工具（或构造只含白名单工具的干净 bin 目录放 zola/git 软链）；真正检查 stderr 无 warning 才输出“0 warning”，或删掉“0 warning”字样。
- **实测状态与置信度**：静态精读确认（git 行为与代码分支核对）。置信度高。
