## ZS-R43｜中｜原编号 BLD-06｜git 提交时间读取不支持非 ASCII 路径转义且全量扫历史；文件存在性依赖宿主大小写敏感性导致跨 OS 产物分叉

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:953-990, 3913; tools/sepctl-core/src/audit.rs:404-425
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`load_git_times` 每次运行全量 `git log --pretty=format:%ct --name-only --no-renames -- .`（无 `-z`、无 `--max-count`、无超时）：git 默认 `core.quotepath=true` 会把非 ASCII 文件路径输出成带引号的八进制转义串（如 `"zh/\346..."`），代码只 `line.trim()` 后原样当 key -> 中文路径的 `updated` 永远匹配不上。`resolve_target` 用 `repo.join(&normalized).is_file()` 判断目标存在：Windows 文件系统大小写不敏感时大小写错误的链接也能通过并改写。
- **影响范围**：执行 `sepctl site build`、CI 安装步骤或经 `proc` 调起外部子进程的本地开发与 CI 构建环境。具体后果：含中文/非 ASCII 文件名或目录的页面在 Zola 页面得不到 `updated`；同一源码在 Windows 本地构建时链接改写成功、在 Linux CI 上构建时链接被拆掉变纯文本，跨平台产物不一致；大历史内容仓每次构建全量 git log 耗时数秒至数十秒。
- **修复建议**：git log 加 `-z` 或 `-c core.quotepath=false` 并显式 NUL 分隔解析，缓存解析结果；链接存在性检查除 is_file 外，逐段比对磁盘真实目录项文件名与链接大小写一致（可缓存目录列表）以保证跨 OS 结果相同。
- **实测状态与置信度**：git quotepath 默认行为与代码匹配方式核对确认。置信度高。


## ZS-R44｜中｜原编号 BRW-04｜诊断性裁剪开关（--no-axe/--no-dom/--profile-only/--only/--theme/--viewport）产出的报告在 summary 与 merge 中无“非完整矩阵”标识

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/cmd/browser.rs:228-245, 325-350, 465-471; tools/sepctl-core/src/report_merge.rs:168-250, 271-318
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：CLI 提供 `--no-axe`、`--no-dom`、`--only`、`--theme`、`--viewport`、`--perf-sample 0` 等大量裁剪检查面的开关，运行后照样产出同 schema 报告并 exit 0（仅按本次实际跑的失败数判断）。`RunReport.to_json` 的 `summary` 不含“本次裁剪了哪些维度 / 计划任务数 vs 实际完成数”字段；`merge` 只比 `environment`（不含 `only`/`no_axe`/`no_dom`/`viewports` 配置差异？environment 里若只含 chrome_version/base_url/fail_on 则不能区分一片是 `--no-axe` 跑的）与视口重叠。
- **影响范围**：`sepctl browser` / `sepctl visual` 浏览器套件运行期间的 Chrome 进程与 profile、CDP 采集数据完整性、axe/布局/性能门禁结论。具体后果：一份用 `--no-axe --no-dom` 跑出来的报告在合并与 CI 摘要里看起来和全量矩阵一样干净（0 缺陷、axe_critical=0），评审者若不细看命令行参数无法区分“全跑了且全过”与“根本没跑 axe/DOM”。
- **修复建议**：在 `environment` 中纳入完整测试配置指纹（viewports、themes、only、no_axe、no_dom、perf_sample、axe_ran 计数与 layout_skipped 计数）；`merge` 校验 environment 已含这些字段自然拒绝混拼不同检查面报告，并在 summary 中显式输出 `checks_disabled`/`axe_not_ran`/`layout_skipped` 计数；CI 聚合 job 强制断言 `axe_not_ran == 0` 且覆盖路由/视口完整。
- **实测状态与置信度**：代码与 lib.rs:345-352 的 environment 字段核对确认：environment 仅含 mode/chrome_version/chrome_path/base_url/fail_on，不含 no_axe/no_dom/only/themes/viewports。置信度高。


## ZS-R45｜中｜原编号 BRW-05｜网络失败作用域比较对默认端口 authority 字符串不一致且一刀切丢弃全部 blockedReason 非空请求

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-browser/src/collect.rs:80-120, 130-175; tools/sepctl-browser/src/matrix.rs:360-380; tools/sepctl-browser/src/lib.rs:1382-1395
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：（1）`in_scope` 把 URL 切出的 authority 字符串与 `allowed_hosts` 直接做字符串相等比较：`authority_of` 用 `Url::port()`（对默认端口 80/443 返回 None）生成 `host`（无端口），而 Chrome 事件里原始 URL 若是 `http://host:80/x` 形式 `authority` 就是 `host:80`——不相等，请求被过滤出关注范围 -> 它的网络失败被丢弃（IPv6 host 拼接也可能少方括号）。（2）`finalize` 对 `!failure.blocked_reason.is_empty()` 的请求失败一律 `continue` 丢弃——除 CSP 拦截（本可由 CSP 事件另查）外，其它 CDP `blockedReason`（如 `inspector` 阻断、`mixed-content` 特定上报差异、`other`）也一并豁免。（3）收集阶段 `in_scope` 过滤写在 `network_failures` 生成处，但 `mime_suspect` 规则有 `|| failure.rule == "mime_suspect"` 豁免不受 `in_scope` 限制——跨域外链的字体/JS 缺 MIME 也会算到本页网络失败里（与“跨 host 丢弃”的 in_scope 注释自相矛盾）。
- **影响范围**：`sepctl browser` / `sepctl visual` 浏览器套件运行期间的 Chrome 进程与 profile、CDP 采集数据完整性、axe/布局/性能门禁结论。具体后果：带显式默认端口写法的目标 URL 或 IPv6 目标的网络请求失败被静默漏报；非 CSP 的 blocked 类失败被静默豁免；跨域外部字体 mime 问题误伤本页。
- **修复建议**：`in_scope` 用 `url::Url::parse` 解析双方比较规范化的 `(scheme, host, port_or_known_default)` 而非字符串；`blockedReason` 只豁免白名单明确允许的类型（如 `inspector` 由测试工具自身引起），其它 blockedReason 保留为网络失败并带原因；删除 `|| failure.rule == "mime_suspect"` 特例或在 `is_mime_suspect` 源头只对 in_scope 响应记录。
- **实测状态与置信度**：字符串比较分支与 Url::port() 语义核对确认。置信度高。


## ZS-R46｜中｜原编号 BRW-08｜火焰图输出文件名不含 theme 且 slugify 路由碰撞互相覆盖；visual 截图文件名同样碰撞且反斜杠未过滤；PNG 解码尺寸乘法未防溢出

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-browser/src/flame.rs:666-706; tools/sepctl-browser/src/visual.rs:153-162, 209-235, 531
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：（1）`flame::write_bundle` 的文件前缀 `let prefix = format!("flame-{}-{}", input.viewport, slugify(&input.route))` 不含 `input.theme`：如果性能采样任务包含同一视口和路由的 light 与 dark 两种主题，后一个 `fs::write` 直接覆盖前一个的 `.folded`、`.svg` 和 `profiles/...cpuprofile.json`（汇总数组里却有两条 id 不同的 RunSummary，指向同一批被覆盖的文件）。（2）`visual::baseline_name` 只做 `trim_matches('/')` 和 `.replace('/', "-")`：`/a/b/` 与 `/a-b/` 都映射 `a-b-<theme>.png` 互相覆盖截图和基线；`\` 未替换，Windows 下若 route 含 `..\` 反斜杠路径会参与路径分隔越出 `out_dir`/`baseline_dir`；`slugify` 同理无冲突后缀。（3）自写 PNG 解码 `Vec::with_capacity((width * height * 4) as usize)`（visual.rs:531）对 `u32` 宽高直接做乘法未用 `checked_mul`（大宽高在 debug 下整数溢出 panic，release 下 wrap 后与实际解压缓冲长度不符触发后续越界或巨额分配 OOM）；`decode_png` inflate 无解压字节上限保护（ZIP bomb 式畸形基线 PNG）。
- **影响范围**：`sepctl browser` / `sepctl visual` 浏览器套件运行期间的 Chrome 进程与 profile、CDP 采集数据完整性、axe/布局/性能门禁结论。具体后果：火焰图/截图工件在磁盘上互相覆盖，报告里引用同一文件名内容却对应最后一个运行；手工改基线文件名或配置恶意 route 时可能写出预期目录外；仓库 PR 若修改基线 PNG（visual 非 PR 门禁，本地跑 visual 可触发）可用畸形 IHDR 触发 panic 或内存暴涨。
- **修复建议**：文件名前缀加入 theme（flame）与不可碰撞编码（如对 route 做百分号/hex 编码或 slug+hash 后缀），并在写出前做重名冲突检查；`baseline_name` 拒绝 `\`、`:`、控制字符并限制在规范化基名内；PNG IHDR 宽高先转 u64/usize 并做 `checked_mul`、限制最大像素数（如 32 MP）和解压后最大字节数。
- **实测状态与置信度**：代码逐行核对确认。置信度高（flame 文件名缺 theme 是否实际触发取决于 perf_tasks 主题配置，标注为条件触发）。


## ZS-R47｜中｜原编号 CAC-01｜暂存器零增量/内容寻址缓存：每次全删全写并连带摧毁 Zola 图片处理缓存，文件被重复全树扫描

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:766-825, 953-990, 3076-3116; tools/sepctl-site/src/gitbook.rs:688-747; .gitignore:22-24
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：全代码无任何内容寻址缓存键、hash/mtime 清单、增量写入对比或缓存目录管理。每次 `remove_dir_all` 后全量写所有 `.md` 和 front matter；资产用 hard_link 重新逐个链接；`load_git_times` 每次全量 git log；`upstream_anchors` 对每个 en 页读一次 `html/<slug>/<base>.html` 并字符串拆词解析（无跨页/跨次缓存）；`collect_pages` 对 zh 和 en 各扫一遍 `content/` 并读取每个页面文本。删除 `static/` 同时删除 Zola `static/processed_images` 图片缓存。
- **影响范围**：本地重复构建缓存命中、CI rust-cache 恢复与并行缓存写入、以及各门禁共享或各自构建的产物一致性。具体后果：内容仓只改一行字也会触发全量暂存（数千页面重写）、全部图片缩放缓存失效重算、全量 Zola 渲染与 Pagefind 索引——本地开发与 PR CI 构建时长完全随内容规模线性增长，无法利用增量。
- **修复建议**：引入内容寻址暂存缓存（缓存键 = 源文件 sha256 + 构建器版本/schema 版本 + 相关配置与依赖的 baseline/catalog 哈希），未变页面若目标内容字节相同则不重写（比较内容后再写以保留 mtime）；不再清理整个 static/，只同步 builder 管理的资产子集或写独立挂载目录以保留 `processed_images`；git 时间一次性批量缓存、TOC 一次扫描两用。
- **实测状态与置信度**：静态精读确认（无缓存逻辑，全量删除与重复扫描均在主流程）。置信度高。


## ZS-R48｜中｜原编号 CAC-03｜rust-cache 共享键在文本门禁与浏览器分片间串用，默认 cache-enabled=true 削弱注释声明的缓存防投毒前提

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: .github/workflows/gates.yml:172-179, 236-245; .github/actions/site-build/action.yml:28-33, 50-57
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：ci.yml 调用 gates.yml 时 linux 腿传 `browser: true`（ci.yml:20-22）：于是 gates 矩阵所有 job 的 shared-key 都是 `linux-browser`（表达式 `${{ inputs.leg }}${{ inputs.browser && '-browser' || '' }}`）；而 browser 分片作业 shared-key 也是 `${{ inputs.leg }}-browser` 即 `linux-browser`——两组编译 feature 集不同的作业共享同一键，加上二十多个 matrix job 并发共用同一 key 读写。`site-build` composite action 的 `cache-enabled` 默认值是 `"true"`，注释却写“由调用方按仅受信 main push 才缓存控制”。
- **影响范围**：本地重复构建缓存命中、CI rust-cache 恢复与并行缓存写入、以及各门禁共享或各自构建的产物一致性。具体后果：20 个并行文本门禁（不启用 browser feature）与 2 个浏览器分片（启用 browser）争抢并最后写入者覆盖同一个 rust-cache 条目，导致缓存命中率骤降、browser 分片经常恢复到不含 chromiumoxide 产物的缓存而冷编译上千 crate；`site-build` 被下游直接调用时默认开启缓存，若调用方忘记显式传 `cache-enabled: false` 就会写入可被后续 main 读取的 target 缓存（注释自定的安全前提默认未生效）。
- **修复建议**：rust-cache 的 shared-key 区分用途（文本腿 `text`、browser 腿 `browser`、clippy 腿 `clippy`），同一 job 内串行保存天然合并；`site-build` 的 `cache-enabled` 默认改为 `"false"` 强制受信调用方显式开启（或默认只读 `lookup-only: true` 配合 main push 写缓存）。
- **实测状态与置信度**：表达式求值核对与 workflow 条件核对确认。置信度高。


## ZS-R49｜中｜原编号 CAC-04｜外部二进制每次下载无缓存且 Pagefind 下载无重试、资产与安装路径硬编码 Linux x86_64

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: .github/actions/site-build/action.yml:39-70
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：composite action `site-build` 每次运行：Zola 走 install-action 下载安装（无缓存）；Pagefind 每次 `curl -fsSL` 下载 tar.gz 到当前工作目录（留下 `pagefind_extended-v...tar.gz` 在调用目录——见下），无 `--retry` 参数；资产名写死 `pagefind_extended-v${PF_VERSION}-x86_64-unknown-linux-musl.tar.gz`，解压后 `install -m 0755 ... /usr/local/bin/pagefind`。
- **影响范围**：本地重复构建缓存命中、CI rust-cache 恢复与并行缓存写入、以及各门禁共享或各自构建的产物一致性。具体后果：网络瞬时抖动直接让整个站点构建失败（同仓 gates.yml 下载 llvm-mingw 反而带了 `--retry 3`）；下载的 `.tar.gz` 直接落在 `$GITHUB_WORKSPACE` 根目录当前目录（随后 `tar -xzf` 在 RUNNER_TEMP，但 curl `-o "${asset}"` 没写目录）会在构建根留下未清理的压缩包；该 action 声明为通用站点构建复合 action，却在 Windows/macOS runner 上完全无法运行。若意图跨平台须在 action 描述中写明仅支持 ubuntu 或补平台分支。
- **修复建议**：curl 增加 `--retry 3 --retry-all-errors` 并把临时下载文件放到 `$RUNNER_TEMP`（避免污染站点工作区根）；按 `runner.os`/`runner.arch` 映射 Pagefind 资产名与安装路径（或文档与 name 标注 Linux-only）；可对 Zola/Pagefind 二进制做 key 为版本+SHA256 的 actions/cache。
- **实测状态与置信度**：workflow 逐行精读确认。置信度高。


## ZS-R50｜中｜原编号 CLI-01｜全局 `--format json` 承诺大面积失效：多子命令输出纯文本或在 JSON 前后混入人类文本行，库函数直接写 stdout

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/main.rs:52-55; tools/sepctl/src/cmd/sitecmd.rs:65, 167-177, 208, 243, 271; tools/sepctl/src/cmd/sitecheck.rs:12-18, 21-38, 51-96; tools/sepctl/src/cmd/sitemetrics.rs:13-35; tools/sepctl/src/cmd/gates.rs:50-61; tools/sepctl/src/cmd/theme.rs:65, tools/sepctl/src/cmd/weights.rs:49, tools/sepctl/src/cmd/snapshot.rs:48-55; tools/sepctl-site/src/main.rs:826-835, 1524; tools/sepctl-site/src/gitbook.rs:803; tools/sepctl-site/src/toc_build.rs:250
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：main.rs 全局说明承诺“所有子命令都支持全局 --format=human|json；json 模式下 stdout 只有一个 JSON 对象”。但 `sitecmd::run`（参数名 `_format`）、`sitecheck` 三个 `run_*`（`_format`）、`sitemetrics`（`_format`）完全忽略 format 参数直接 `println!` 纯文本且不返回 JSON；`gates --run --format json` 先打多行 `▶`/`✓` 再输出 JSON；`theme-contract --update-extension-contract`、`weights --update-docs`、`snapshot --update` 在 `--format json` 下先 `println!` 人读消息再输出 JSON 对象；被当库调用的 `sepctl-site::run`、`stage_gitbook`、`toc_build` 直接在库里 `println!` 统计行污染宿主 stdout。
- **影响范围**：所有脚本/CI 对 `sepctl` 和 `sep-site-builder` 命令行接口、stdout/stderr 机器解析与退出码语义的调用。具体后果：调用方按 CLI 顶层契约用 `jq`/`fromJSON` 解析 stdout 时拿到非法 JSON 或纯文本；`sepctl-site` 若未来在其它 `--format json` 子命令中被进程内调用也会静默污染 JSON 输出（目前 `site` 尚未接入 JSON，属于随时爆发的雷）。
- **修复建议**：制定并测试统一的输出契约：所有子命令走 `Reporter` 或专用 `emit(format, human, json)`；库函数（`sepctl-site` 全部公开入口）改为返回统计/诊断结构体，不直接 `println!`，进度信息只写 stderr 且 Human 模式可见；新增一组集成测试对所有子命令跑 `--format json` 并断言 `serde_json::from_slice::<Value>(stdout)` 成功且非空（裸数组例外仅限文档明确写出的 gates matrix）。
- **实测状态与置信度**：代码逐处精读确认。置信度高。


## ZS-R51｜中｜原编号 CLI-02｜退出码映射与 exit.rs 契约不一致：IO/解析错误被映射成 1 或 2，内部跳过码 3 被 gates --run 翻成 1

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/exit.rs:1-8; tools/sepctl/src/cmd/sitecheck.rs:15-18, 22-39, 54-95; tools/sepctl/src/cmd/site.rs:57-63; tools/sepctl/src/cmd/metrics.rs:23-28, 116-122; tools/sepctl/src/cmd/sitemetrics.rs:18-34; tools/sepctl/src/cmd/gates.rs:62-79
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`exit.rs` 顶层契约规定 1=门禁失败有 error Finding、2=用法/参数错误、3=显式跳过、4=内部/IO/解析/子进程错误。但：`sitecheck` 的 eager 遇到 IO/目录错误返回 `EXIT_USAGE`(2)，smoke 缺目录返回 2、TOML 解析失败返回 `EXIT_FAIL`(1)，linkcheck IO 失败返回 1；`check-site` 文件不存在/读取失败/TOML 解析失败返回 1（注释为对齐旧脚本）；`metrics`/`budgets` 读预算文件失败返回 `EXIT_USAGE`(2)、读 public 失败返回 1；`sitemetrics` 任何 Err 返回 1；`fixtures`/`install-check` 缺 zola 返回 3（`EXIT_SKIPPED`），而 `gates --run` 外层只看 `output.success()`（exit code == 0）把 3 当失败塞进 `failed` 列表并以 1 退出——“3 显式跳过”永远无法穿过 `gates --run` 传递。
- **影响范围**：所有脚本/CI 对 `sepctl` 和 `sep-site-builder` 命令行接口、stdout/stderr 机器解析与退出码语义的调用。具体后果：CI 或上层脚本无法按退出码区分“内容不达标（1）”、“我参数敲错了（2）”、“环境缺工具跳过（3）”与“检查器自己崩了/IO 坏了（4）”；旧脚本对齐注释与 ARCH/exit.rs 全局约定长期分裂，同一个二进制里不同子命令遵循不同规范。
- **修复建议**：统一一份 `ErrorKind` 到退出码映射并在所有 cmd 薄封装复用：用法参数错 2、IO/TOML/URL 解析与子进程异常 4、环境缺失明确允许跳过 3（且 gates --run 遇到内层 3 时应把该 gate 标为 skipped 并按 CI 策略决定是否算过或要求显式 `--allow-skip`）、仅当存在真实门禁 Finding 时返回 1；需要兼容旧脚本逐字文案的只保留文案不牺牲退出码语义（或把例外写进 exit.rs 文档白名单）。
- **实测状态与置信度**：逐命令核对退出码 return 常量与 exit.rs 定义。置信度高。


## ZS-R52｜中｜原编号 CLI-03｜`sepctl-site` 手写 argv 缺参数值直接 `.expect` panic（实测退出码 101），且 `[lib] path` 指向 `src/main.rs` 导出 `pub fn main()`

- **统一处置状态**：待实施（`--docs` 缺值 panic exit 101 改参数错误 exit 2）

- **位置**：e65d68da9660: tools/sepctl-site/Cargo.toml:7-16; tools/sepctl-site/src/main.rs:599-627; tools/sepctl-site/src/bin/sep-site-builder.rs:1-4
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`[lib]` 直接指向 `src/main.rs`，里面定义 `pub fn main()` 读 `env::args()` 并直接 `std::process::exit`。手写 match 中 `"--docs" => docs = it.next().expect("--docs 缺参数").into()`（其余 3 个参数同）。隔离实测执行 `sep-site-builder.exe --docs`：stderr 输出 `thread 'main' (13024) panicked at sepctl-site\src\main.rs:607:42: --docs 缺参数`，进程退出码 `101`；而传未知参数却走 `eprintln!` + `exit(2)`。
- **影响范围**：所有脚本/CI 对 `sepctl` 和 `sep-site-builder` 命令行接口、stdout/stderr 机器解析与退出码语义的调用。具体后果：用户或脚本漏写一个参数值就触发 Rust panic（带内部源文件行号与 panic 栈提示）而非干净的 clap 参数错误（exit 2）；非测试代码中唯一可由普通命令行输入直接触发的 panic 点就是这几处 `expect`。库内函数名 `main` 且会 `process::exit` 也污染库 API（外部进程内调用方稍不注意调它会被杀进程）。
- **修复建议**：把 `src/main.rs` 拆成 `src/lib.rs`（纯库，无 `main()` 不读全局 argv、不 `process::exit`）与 `src/cli.rs`/`src/bin/sep-site-builder.rs`（用 clap derive 解析 `--docs`/`--out`/`--static`/`--site` 并调 `sepctl_site::run`），兼容 `sepctl site build` 直接调库 API；若暂时保留手写解析，也把缺值改为打印用法并返回 exit 2 不 panic。
- **实测状态与置信度**：隔离运行二进制实测 panic 与退出码 101 确认。置信度极高。


## ZS-R53｜中｜原编号 CLI-05｜参数语义静默忽略或静默钳制：`browser --profile` 接受后完全不用，`--concurrency` 任意值被 clamp，`VendorPins --check` 解构丢弃，覆盖路径下文档仍取 cwd

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/main.rs:344-349, 773; tools/sepctl/src/cmd/browser.rs:33-49, 330; tools/sepctl/src/cmd/theme.rs:32-47; tools/sepctl/src/cmd/links.rs:37-41
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：（1）`browser` 的 `--profile`（main.rs help 写“配置档：full / smoke”）在 `run_impl` 中从未被读取——用户传 `--profile smoke` 不报错也不生效，照样跑全矩阵；`Args` 结构体 doc 注释写“本轮忽略，保留 CLI 形状”而 main.rs 的 help 没告诉用户忽略。（2）`browser` 的 `--concurrency`（u8）在 0 或 100 时不报错，直接 `.clamp(1, 16)` 静默改成 1 或 16（`links` 的 `--concurrency 0` 则直接放行不校验）。（3）`sepctl vendor-pins` 不带 `--check` 与带 `--check` 行为完全一样（`Command::VendorPins { check: _ }` 忽略旗标），与 `--help` 呈现的模式开关观感不符。（4）`theme-contract` 传 `--theme` 覆盖其它目录主题时，`Overrides::resolve` 先 `Paths::under(Path::new("."))` 再只替换 theme/templates/readme 三个字段，`doc`/`weights_doc` 等 Paths 其它成员仍指向当前 cwd 仓库的文档。
- **影响范围**：所有脚本/CI 对 `sepctl` 和 `sep-site-builder` 命令行接口、stdout/stderr 机器解析与退出码语义的调用。具体后果：命令行给出“我配置了某参数”的确定感但实际没按参数执行，是最难排查的一类测试失真（例如用 `--profile smoke` 指望快速冒烟却跑了 10 分钟全量，或以为跑全量实则未来某版开始识别 profile 后行为突变）。
- **修复建议**：`--profile` 要么真正映射到对应矩阵规模（smoke 只跑代表视口/路由子集），要么在未实现前用 clap 隐藏/删除该参数；`concurrency` 加 `value_parser = clap::value_parser!(u8).range(1..=16)` 让非法值在解析期以 exit 2 拒绝而不是运行时 clamp；无分支意义的 `--check` 改为可选默认检查或文档明确写“纯兼容旗标”；`Overrides::resolve` 当 `--theme` 在其它根目录时以该主题根推导全部 `Paths`（除非对应路径旗标被显式单独覆盖）。
- **实测状态与置信度**：代码逐行 grep 确认 `args.profile` 在 run_impl 无读取点。置信度高。


## ZS-R54｜中｜原编号 CLN-02｜静态服务器 detached 处理线程不 join、背压满员退回同步写重引头阻，固定端口导致并发实例冲突

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-browser/src/server.rs:170-191, 245-262, 312-360; tools/sepctl/src/main.rs:359-361, 429-431
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：每个请求 `std::thread::spawn` 处理但句柄不保存（detached）：`Drop` 只 join 8 个接收 worker，再轮询最多 5 秒等 `in_flight.active() == 0` 就返回，超时的阻塞写线程仍在后台持有已释放 root 的引用运行。背压 `MAX_HANDLERS = 256` 用完后走 `else { handle(&root, &state, request); }` 在接收 worker 线程内同步执行 `handle`——当 256 个慢写线程被不读响应的客户端占满时，8 个接收线程也转入同步阻塞写，重新出现模块头注释声称已根治的全局头阻。`handle` 每次 `fs::read` 全文件进内存，Range 再 `bytes[start..=end].to_vec()` 二次复制。`browser` 默认端口写死 8899、`visual` 写死 8897。
- **影响范围**：系统临时目录、站点 `public/` 产物目录、宿主/CI 文件系统中的目录联接与符号链接边界、以及主题源素材目录。具体后果：同一台机器并发运行两套 `sepctl browser`（CI 同机并行 job、本地边跑 CI 边调试）必然因 8899 端口占用失败；高负载慢客户端超过 256 连接时服务器从“不丢请求”退化成“接收全堵”；大文件高并发读时内存按 2 倍文件大小放大。
- **修复建议**：提供 Handler 线程池（有界 worker + channel 队列 + 可取消写超时）替代每请求无界 spawn；为 socket 写设 write_timeout；全链路改流式 `fs::File` 发送避免全文件读入与二次复制；`--build` 本地模式支持端口默认 0（先绑临时端口获取空闲端口号后释放，再传给 zola base_url 并启动 StaticServer，消除“端口变了 base_url 就对不上”的理由，测试代码已证明支持 port=0）。
- **实测状态与置信度**：静态精读确认（注释与分支语义直接对应）。置信度高。


## ZS-R55｜中｜原编号 CLN-06｜测试临时目录清理大量依赖末尾 `let _ = remove_dir_all` 而非 RAII，异常即残留（本次测试后已实测新增残留）；Windows 安全测试被 cfg 跳过

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:2330-2344, 2445-2465, 2530-2541, 4039-4046, 4124-4158; tools/sepctl-site/tests/security.rs:9-16; tools/sepctl-site/tests/sec084_a.rs:2, 13-21; tools/sepctl-browser/src/server.rs:420 后 scratch_dir 及测试
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：仓内只有 `sepctl/tests/site.rs` 与 `tests/i18n.rs` 手写了 `impl Drop for Scratch`；`fixtures`、`install-check` 和 `browser --build` 用了 `tempfile::TempDir`（这些在早退/panic 时能自动清理）。其余大量测试模块（sepctl-site main.rs、gitbook.rs、toc_build.rs、tests/*、browser server/report_merge/visual、core root_dir/prune/install/version 测试等）全部手工 `temp_dir().join(...)` 加函数末尾 `let _ = fs::remove_dir_all(&dir)`——断言 panic 时不执行，删除报错被忽略。实证：本次两轮 `cargo test` 之后，本机 `%TEMP%` 新出现 8 个属于测试进程（PID 10956、8584）的 `sep-builder-ok-*`、`sep-builder-math-*`、`sep-builder-public-*`、`sep-builder-symbols-*` 目录——即便对应测试断言通过，Windows 下 `remove_dir_all` 仍因句柄占用等原因静默失败并留下目录。此外 `sec084_a.rs` 整个文件 `#![cfg(unix)]`、`security.rs` 中 3 个反斜杠/链接测试 `#[cfg(unix)]`，本次实测 `sec084_a.rs` 在 Windows 运行数为 0，其中不依赖符号链接权限的反斜杠测试也没必要在 Windows 跳过。
- **影响范围**：系统临时目录、站点 `public/` 产物目录、宿主/CI 文件系统中的目录联接与符号链接边界、以及主题源素材目录。具体后果：测试失败后开发机临时目录持续堆积；PID 型目录名（如 `sep-md-link-{pid}`）在下次进程号复用时可能残留旧文件干扰“文件应不存在”的用例；路径逃逸安全回归测试在 Windows CI/开发机完全空转（虽然 CI 目前根本不跑 cargo test，GAT-01）。
- **修复建议**：所有测试临时目录统一改用 `tempfile::TempDir`（自动 RAII + 随机后缀防 PID 复用污染），或最少封装带 Drop 的 Scratch；Windows 支持的纯路径安全负向测试去掉不必要的 `#[cfg(unix)]`；测试进程退出前可用 TempDir 的 close 检查/报告清理失败。
- **实测状态与置信度**：本机 %TEMP% 实测核对到本次测试 PID 对应残留目录；测试输出 `running 0 tests` 已记录。置信度极高。


## ZS-R56｜中｜原编号 COR-10｜Front matter、H1、锚点与上游锚点继承的行扫描边界问题导致元数据丢失与重复 DOM id

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:1722-1739, 1784-1855, 2882-2932, 2985-3007, 3076-3186
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`split_front_matter` 只处理 `---` YAML，用 `raw[3..].find("\n---")` 找结尾（`\n----` 分隔线也会命中），只提取 `title:` 一行并丢弃其余全部源 front matter（date/description/taxonomies/extra 全丢），值只 `trim_matches` 引号不解析 YAML 转义。`first_h1` 与 `strip_leading_h1` 不看代码围栏。`heading_with_id` 对上游继承来的 id 不登记到 `ids` 计数表（2906-2910），与后续回退 slug 生成的 id 不查重；`plain_heading` 遇 `<` 找到下一个 `>` 前全删（标题里写 `$a < b$` 且无 `>` 时吞掉后半标题）；`take_block` 用 `blocks.iter().find` 按 64 字符前缀匹配且不消费已命中的块，多个相似段落可反复注入同一个 `<a id>`。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：源 Markdown 页面已有的自定义 front matter 字段全部静默消失；上游 HTML 与正文标题 slug 碰巧同名时出现重复 id（虽然 audit 的 duplicate-id 能事后抓，但 TOC 锚点仍会指错）；短前缀相同的段落被插重复锚点。
- **修复建议**：用 TOML/YAML 解析器处理 front matter（只覆盖需要覆盖的键，其余透传），H1 剥离基于标题块事件；上游 id 与本地生成 id 共用一个占用集 `used_ids` 统一去重（冲突加 `-N` 并告警）；块锚点消费后从候选移除。
- **实测状态与置信度**：静态精读确认。置信度高（代码分支直接可见）。


## ZS-R57｜中｜原编号 COR-11｜GitBook 暂存的正则链接改写会改代码块、不校验 .md 目标存在性，front matter 与 TOML 转义处理粗糙

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/gitbook.rs:242-330, 332-382, 696-747
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`rewrite_links` 用正则 `([!?]?\[[^\]]*\]\()([^)\s]+)([^)]*\))` 对整篇 body 替换，不跳过围栏代码块、行内代码或 HTML 注释；`.md` 链接不检查目标文件是否在 `markdown_rels` 中就改写成 `url_for`（非 md 资源才查 `existing`）；`url_for` 不做 slug 编码。遇到已有 `+++` front matter 时（708-709）只设 `has_front_matter = true`，既不剥重复 H1 也不补模板/排序字段，原 front matter 内容原样保留；YAML 手写解析只识别顶格 `title:`/`description:`；`toml_escape` 只转义 `\` 和 `"`，不转义 `	`、控制字符。`staged_rel` 用忽略大小写的 readme/index 判断，同目录 `README.md` 与 `index.md` 映射同一 `_index.md` 互相覆盖。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：文档里给读者看的 Markdown 链接语法示例被悄悄改成真实站内 URL；指向不存在 .md 的链接被改成看似站内正常的 404 URL；YAML 多行标题或带 tab 标题生成非法 TOML 使 zola build 失败；README+index 并存时静默丢一页。
- **修复建议**：用 CommonMark Event 流改写 Link/Image destination 并跳过 Code 事件；改写 `.md` 链接前检查目标在暂存页面集合中（不存在则保留并计入 unresolved 告警）；TOML 输出统一用共享 `toml_string`；front matter 用 TOML 解析合并字段并检测 `index.md`/`README.md` 冲突报错。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R58｜中｜原编号 COR-12｜TOC 辅助读取器的语言过滤与标题反转义缺陷

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/toc_build.rs:27-86, 132-152, 88-107
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`collect_pages` 判断语言用 `let is_en = rel_str.ends_with(".en.md"); if (lang == DEFAULT_LANGUAGE) == is_en { continue; }`：只有硬编码 zh/en 两种后缀有效，其它 lang（如 fr）会因 `is_en` 永远 false 而全跳过；zh 侧会把中文文件名恰好叫 `foo.en.md` 的文件误排除。`read_title` 只把 `\"` 替换回 `"`，不处理 `\\`、`\n` 等 TOML 转义；`collect_pages` 在 main.rs:1526/1542 被 zh、en 各全树扫描一遍。
- **影响范围**：经 builder 暂存生成的 `content/`、`static/toc*.json` 及 Zola 渲染出的线上页面链接、锚点、目录与脚注。具体后果：转义反斜杠的标题在侧栏显示双反斜杠；非 en 语言后缀完全无法产出 TOC。
- **修复建议**：collect_pages 一次扫描构建按语言分组的索引，语言判定用显式语言配置后缀表；标题解析直接用 `toml::from_str` 解析 front matter 块取 `title` 字符串。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R59｜中｜原编号 DEC-06｜构建配置 `[build]` 自动探测顺序代码与文档相反，且 site.toml 存在即遮蔽 zola.toml 中的 build 配置

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:399-428, 512-597, 1755; tools/sepctl/src/cmd/sitecmd.rs:152-166; tools/sepctl-core/src/site.rs:42-50
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：load_build_config 的 doc 注释写顺序为 `zola.toml [extra.sep.site.build]` → `site.toml` → `sep-site.toml`；实际代码 567-578 行是显式 --site → site.toml → sep-site.toml → zola.toml。sitecmd.rs 161-166 也按 site.toml → sep-site.toml → zola.toml 找到第一个文件后作为显式 --site 传给 run()，于是 load_build_config 不再尝试其它文件。此外 site.rs 的 BUILD_KEYS 白名单与 main.rs parse_build_table 是两份手写列表；字段名 `supplument_suffix` 拼写少了一个 e；parse_quoted/parse_inline_table 等自写 TOML 解析函数标了 `#[allow(dead_code)]` 仅为旧测试保留。
- **影响范围**：所有通过 `sepctl site build` 或 `sep-site-builder` 暂存内容的站点，以及依赖对应 front matter/JSON 契约的主题 preset 模板与部署配置。具体后果：新规范站点把 build 文案写在 `zola.toml [extra.sep.site.build]` 时，只要目录里残留一个空 `site.toml`（比如旧迁移遗留文件），自定义 summary_title、日期格式、reference_note_marker 等全部静默失效；三处自动探测顺序各写一份，后续改动极易继续漂移。
- **修复建议**：统一为单一函数：显式 --site 优先，否则只从主 Zola 配置（zola.toml/config.toml）的 `[extra.sep.site.build]` 读取，旧 site.toml 兼容回退需显式告警并写进同一测试；修正 supplument_suffix 拼写并共享 serde 结构体给 site.rs 校验。
- **实测状态与置信度**：静态精读确认（代码行与注释逐字比对）。置信度高。


## ZS-R60｜中｜原编号 DEC-09｜通用核心检查器混入 SEP 特定文件名、硬编码白名单或按 basename 豁免

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/sitecheck.rs:106-121; tools/sepctl-core/src/audit.rs:39-40, 426-442; tools/sepctl-core/src/root_dir.rs:74
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：purge 的 is_build_only_asset 除 toc.*/sidebar* 外还写死删除 `authors.json`（任意子目录下同名 JSON 都删）；audit 的 is_zola_generated 对任意路径取 `rsplit('/').next()` basename 匹配 `giallo.css` 等即豁免 SRI（如 `/user/copied/giallo.css` 也豁免），allowed_external 硬编码 Google Analytics 三个域名；root_dir 的 IGNORED_DIRS 含 `script`（单数）而 .gitignore 实际无对应条目。
- **影响范围**：所有通过 `sepctl site build` 或 `sep-site-builder` 暂存内容的站点，以及依赖对应 front matter/JSON 契约的主题 preset 模板与部署配置。具体后果：通用站点若公开提供 `/api/authors.json` 或 `/data/toc.config.json` 会被 `sepctl site build` 静默删除；以 giallo.css 命名的第三方拷贝文件无需 SRI 也能过 audit 门禁。
- **修复建议**：将 purge 目标改为配置化 glob/明确目录前缀（如只清根层及已知 data 子路径的 toc.*），authors.json 从通用名单移除（改由 preset 数据目录承载或显式 ignored_static 处理）；audit 的 SRI 豁免限定精确根路径并支持站点配置追加；root_dir 白名单与 .gitignore 对齐。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R61｜中｜原编号 ENG-01｜`rust-version = "1.101"` MSRV 声明与滚动 stable 不承诺 MSRV 政策、以及 `channel = "stable"` 注释声称钉编译器三方冲突

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/Cargo.toml:18-21; tools/rust-toolchain.toml:1-7; COMPATIBILITY.md:29; content/docs/standards.md:19; README.md:172; .github/workflows/gates.yml:73-76; .github/workflows/pins.yml:5
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`Cargo.toml` 写 `edition = "2024"`、`resolver = "3"`、`rust-version = "1.101"`；`rust-toolchain.toml` 写 `channel = "stable"`，上方注释却写“固定 stable 通道（当前 1.101.0）……`--locked` 已经锁依赖，这里再锁‘编译器的能力面’，避免某次 nightly 提升引入新的 lint 让门禁莫名变红”。仓内正式政策文档（COMPATIBILITY.md、README、standards.md）明确写“Rust stable 滚动（当前 1.101.0）”，`pins.yml` 写“branch 类（# stable）：只输出 note（Q5 C 滚动 stable 口径）”，CI 也用 `dtolnay/rust-toolchain` 显式装 `stable`（覆盖 rust-toolchain.toml）。
- **影响范围**：`tools/` workspace 编译、跨平台（Windows gnullvm / Linux / macOS）工具链安装、lint 覆盖与开发者本地测试体验。具体后果：`rust-version = "1.101"` 在 Cargo 语义里就是承诺最低支持 1.101 的 MSRV 字段，但项目政策与 SEP-CN 的“滚动 stable 不承诺 MSRV”原则相冲突——而且 CI 从不安装 1.101 跑测试或 clippy，1.101 可编译性完全未经验证；`channel = "stable"` 本身是浮动别名，根本不会“锁编译器的能力面”，每次 stable 发新版 clippy 新 lint 照样可能让三腿同时变红，注释承诺恰好不成立。
- **修复建议**：二选一并写清 ADR：（A）坚持滚动 stable 不承诺 MSRV：去掉 `rust-version`（或明确仅为当前编译最低工具门槛并注明非 MSRV 承诺），删除“锁编译器能力面”错误注释，接受滚动 lint 变更但用一个集中 clippy 门禁在 main 先行消化；（B）若要固定编译器能力面：rust-toolchain.toml 写精确版本 `channel = "1.101.0"`（CI dtolnay 也传 `1.101.0`）并定期人工提 PR 升级版本，同时保留一条不钉 stable 的 canary lint 提前预警。edition 2024 与 resolver 3 保留。
- **实测状态与置信度**：文件与 CI 配置交叉核对确认；rust-version 的 Cargo 语义明确。置信度高。


## ZS-R62｜中｜原编号 ENG-02｜workspace 结构边界与包元数据漂移：4 个 crate 注释写三个、sepctl-site lib 指向 main.rs、版本号三种口径、两个 bin 却称唯一 bin

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/Cargo.toml:4-13, 15-20; tools/sepctl-site/Cargo.toml:2-16; tools/sepctl/Cargo.toml:1-6, 26-28; tools/sepctl-browser/Cargo.toml:3, 14-17
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：（1）workspace `members` 已有 4 个 crate（加了 `sepctl-site`），顶部注释与 Cargo.toml 自述仍写“三个 crate 的边界”，边界说明只字未提 `sepctl-site`（因此也没说明为什么门禁工具链 workspace 里放了一个站点构建器）。（2）`sepctl/Cargo.toml` description 写“唯一 bin”、main.rs `about` 写“唯一 CLI”，但 workspace 实际有 `sepctl` 与 `sep-site-builder` 两个 bin。（3）`sepctl-site` 单独写 `version = "0.1.0"` 而其余三个 crate `version.workspace = true` 为 `1.0.0`，与主题发布版 v3.x 又是另一套。（4）`sepctl-site` 的 lib 路径是 `src/main.rs` 并导出 `pub fn main`（已在 CLI-03 说明）。（5）`sepctl-browser/Cargo.toml` description 写“本轮为空壳，T10–T13 填充实现”，注释写“本轮故意零依赖”，实际 `[dependencies]` 有 12 个非空依赖（chromiumoxide、tokio、tiny_http、scraper、flate2 等）——边界声明完全停留在脚手架阶段。
- **影响范围**：`tools/` workspace 编译、跨平台（Windows gnullvm / Linux / macOS）工具链安装、lint 覆盖与开发者本地测试体验。具体后果：新人或外部审查者无法从 Cargo.toml 与 crate 说明看出真实的模块边界、哪个 crate 允许依赖网络/浏览器/子进程；`sepctl` 把 `sepctl-site` 作为非可选依赖使所有纯文本门禁都链接构建器代码与 `regex`（虽然体积不大，但架构职责混在一起）。
- **修复建议**：更新 workspace 注释说明四个 crate 的真实定位：建议将 `sepctl-site` 独立出 `sepctl` 工具 workspace（例如作为站点侧构建工具独立仓库/目录，或若保留在主题仓则明确分层为 `sepctl-site` 只被 `sepctl site` 依赖并改成可选依赖/feature 隔离），版本号统一（或全部对齐主题版本/明确工具独立版本策略），删除空壳/零依赖/唯一 bin 等失实描述。
- **实测状态与置信度**：全文精读各 manifest 确认。置信度高。


## ZS-R63｜中｜原编号 ENG-06｜测试工程问题：单测穿插源码中段、依赖宿主 zola 静默跳过的测试与手工目录清理混杂

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-site/src/main.rs:2178-2750; tools/sepctl/src/cmd/sitecmd.rs:599-619; tools/sepctl-core/src/fixtures/mod.rs:139-140, 1630-1690
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：（1）`sepctl-site/src/main.rs` 把 `tilde_escape_tests`、`link_fallback_tests`、`math_mode_tests`、`upstream_anchor_tests` 四个 `#[cfg(test)] mod`（共约 570 行测试代码）插在 `transform_references`（2034）和 `stem`（2752）两个正常生产函数之间——源码文件逻辑被测试模块拦腰截断。（2）`sitecmd.rs` 中 3 个“真跑一次 zola build”的测试先查本机 PATH 有没有 zola，没有就 `eprintln!("跳过..."); return;` 并以 `test result: ok` 通过——测试报告显示 ok 实际未做任何断言（本次机器有 zola 0.23.6 跑了，但 CI 即便补 cargo test 若某腿漏装 zola 也会静默空过）。（3）硬链接树隔离：`fixtures` 先复制一份 `_theme` 再用硬链接铺到各 case（`link_tree`），`apply_phase`/`write_all` 用 `fs::write(&path, body)` 直接截断写入——目前写入目标都是 `content/`、`zola.toml` 等站点侧文件（未 grep 到写 `themes/` 路径），但若有夹具往 `themes/<theme_name>/` 内文件写入，`fs::write` 会改共享 inode 从而污染同一临时树中所有其它用例的主题副本。
- **影响范围**：`tools/` workspace 编译、跨平台（Windows gnullvm / Linux / macOS）工具链安装、lint 覆盖与开发者本地测试体验。具体后果：巨型源文件维护困难；报告里测试数 376 全过但其中若干测试可能实际提前 return 未测到真逻辑；夹具写入共享硬链接文件的隐患属于随时可能踩雷的设计脆弱点（当前未触发）。
- **修复建议**：测试代码移到各文件末尾或 `tests/` 集成测试文件；需要 zola 的测试加显式环境开关（CI 装好 zola 时若缺 zola 直接失败，仅本地 opt-out 才跳过，且跳过计入 ignored 而非 passed）；对 `themes/` 下硬链接文件写入前先 `fs::remove_file` 再新建（断开硬链接写）以杜绝共享 inode 写污染。
- **实测状态与置信度**：静态精读确认；夹具未写 themes/ 路径已 grep 核实故标注为隐患而非已触发缺陷。置信度高。


## ZS-R64｜中｜原编号 GAT-02｜canary 腿名不副实且无任何工作流调用：硬装 zola@0.23.6 与 Zola latest 注释矛盾，diff-legs 白名单只守死配置

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/gates.rs:26-34, 198-206; tools/gates.toml:24-35; .github/workflows/gates.yml:24-27, 140-149; .github/workflows/ci.yml:14-28, .github/workflows/compat.yml:30-55
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`Leg::Canary` 注释写“Zola latest，只跑文本门禁”，`gates.toml` 注释写 canary 跑同 linux 文本腿；`gates.yml` 所有腿统一 `tool: zola@0.23.6`，且 `vendor-pins` 强制 zola 版本等于 min_version。`ci.yml` 只调用 linux（含 browser）与 windows 两条腿，不调用 canary；`ci.yml:6` 注释还声称“不再有 canary 坏了没人知道”。真正测最新 Zola 的 `compat.yml` 只跑 `zola build && zola check --skip-external-links`，不跑其余 20 条门禁。`Leg::runner()` 方法在 gates.yml 中也未使用（workflow 直接用三元表达式）。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：CI 维护者看到 `--diff-legs` 和 canary 门禁说明，会误以为存在一条跟 linux 等价但追 Zola 最新版的门禁防线，实际这条腿从不执行；把 canary 加进 gates.toml `legs` 只会改变 `--diff-legs` 差异判定而无 CI 行为变化。
- **修复建议**：二选一并清理：删除 `Leg::Canary` 与 gates.toml 中全部 canary legs/说明，更新注释指向 compat.yml；或正式启用 canary 腿（在 gates.yml 为 canary 传 `tool: zola` latest 并让 `vendor-pins` 允许 canary 覆盖 min_version），在 CI 定时或受控触发运行。
- **实测状态与置信度**：全 workflow grep 核实 canary 无调用方。置信度高。


## ZS-R65｜中｜原编号 GAT-08｜assets-sync 对 CSS 越界 url 与查询串/注释处理错误，模板路径拒绝 ./ 且漏检 JS 运行时资源

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/assets.rs:57-152, 161-240, 255-276
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`resolve_relative`（224-240）处理 CSS `url()` 相对路径时不限定在 `static_dir` 内：如 `url(../../Cargo.toml)` 只要弹栈后落在仓库里真实文件上且 `is_file()` 就判存在（假绿，Zola 不会从 CSS URL 提供它）；`..` 弹出根目录时返回 None 被当跳过不报错；不剥 `?v=...`/`#fragment`（带缓存指纹查询串的字体 URL 误报缺失）；不跳过 CSS 注释里的 `url()`；`css_url_re` 大小写敏感且第三个分支 `[^')]*` 会把未加引号含空格路径整段吞入。`asset_exists`（207-220）拒绝任何 `.` 组件使 `get_url(path='./js/a.js')` 误报；`literal_asset_references` 与整体策略明确不扫 `static/js` 内运行时 URL。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：字体/图标引用写错目录只要指向仓库内另一个存在的文件就能骗过 assets-sync；带查询串的合法字体引用误报；CSS 注释里的示例路径造成误报；JS 动态拼接错的静态路径无静态检查（browser 腿若未覆盖对应交互则漏网）。
- **修复建议**：`resolve_relative` 返回 `PathBuf` 前强制校验 `starts_with(static_dir_canon)` 且越界即报错（不返回 None 静默跳过）；解析前先剥掉 `?` 与 `#` 后缀；先用简单扫描剔除 CSS 注释；`asset_exists` 允许归一化的 `.` 并用同一相对路径规范化函数；`css_url_re` 加 `(?i)`。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R66｜中｜原编号 GAT-09｜i18n 门禁的行正则与注释无感引用扫描同真实 TOML/Tera 解析视图不一致

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/i18n.rs:34-65, 125-142, 344-421
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`parse_dict` 只认正则 `^[A-Za-z0-9_]+[ \t]*=[ \t]*".*"[ \t]*$`：合法 TOML 行尾注释、单引号字符串、带 `-`/`.` 的 key 全部被跳过不算键（单测还专门断言带行尾注释的键“不算键”——但 Zola 在运行时若按 TOML 读它它就是存在的键）。`collect_refs` 对 `templates/**/*.html` 全文跑 `i18n\.key` 正则，不剔除 `{# ... #}` 注释或 HTML 注释；`config_i18n_keys` 手写逐行判断 `[extra.sep.i18n.<lang>]` 段头，不处理 TOML 内联表写法（如 `[extra.sep] i18n = { zh = { toc = "..." } }`）。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：词典里加了带行尾注释的键：Zola 模板能正常读到，i18n 门禁却报“引用缺失”或把该键当死键漏查 zh/en 对称性；模板作者只在注释里写了一个示例 `i18n.foo` 就触发 missing-ref 假红，注释里提到真键 `i18n.toc` 又让门禁误以为 toc 已被使用而掩盖未引用死键。
- **修复建议**：词典文件本身用 `toml` crate 解析后按表键集合校验（值中的双引号/反斜杠限制是主题 CSS 变量注入的业务约束，可对解析出的字符串值检查，无需限制文件排版格式）；`collect_refs` 先复用 theme_contract 的 Tera 单元扫描器剔除 `{# #}` 注释并在模板语句单元里找 `i18n.<key>`；config 键用解析后的 `toml::Value` 遍历 `extra.sep.i18n` 表。
- **实测状态与置信度**：静态精读与单测断言对照确认。置信度高。


## ZS-R67｜中｜原编号 GAT-10｜theme-contract 跳过全部 {{ }} 输出表达式导致漏读配置/误报死键，扫描器不识别字符串转义与内嵌闭合符

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/theme_contract.rs:975-1070, 1220-1285; tools/sepctl/src/cmd/theme.rs:33-60
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`scan_template` 对 `{{ ... }}` 调用 `advance` 跳过不生成 Unit（998-1003），其注释（975 行附近）写“`{{ sep_cfg.x }}` 是直接输出，不算读取配置”——这违反基本语义：Tera 表达式直接输出 `{{ sep_cfg.csp_extra }}` 就是对 `csp_extra` 的运行时读取。E01/E02 只遍历收集到的 `units` 中的 Block 与 Component 单元调用 `extract_reads`，完全不扫 `{{ }}` 内的 `sep_cfg`/`config.extra.sep` 引用。`advance` 用 `rest.find(needle)` 直接找 `%}`、`}}`、`>}}`，若字符串字面量里含 `"%}"` 会提前截断单元；`blank_strings` 不处理反斜杠转义（`"` 被当成字符串结束引号），转义引号后方的正常表达式可能被当成字符串内容抹成空格，导致漏检 E01 或漏检 E08 动态键。E15 `preset` 只查 `static/sep-i18n/presets/<p>/` 词典不查 `templates/presets/<p>/` 模板目录是否存在；演示站 zola.toml 只启用 `sep-cn`，其它 preset 的模板 include 错误在普通 `zola build` 中不会触发。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：一个键若只在输出表达式 `{{ sep_cfg.foo }}` 中被使用会被 E02 误判为“无人读取的死键”强制删键；反之在 `{{ config.extra.sep.unregistered }}` 里直接输出一个未声明键会逃过 E01（Tera 对未定义值输出行为随设置而定，造成静默空值）；含转义引号的模板字符串可能掩护一处动态键访问逃过 E08。
- **修复建议**：把 `{{ ... }}` 也作为 `UnitKind::Output` 收集进扫描单元并对非字符串空白区跑 `extract_reads`（E08 同样覆盖 Output 单元），修正错误注释；字符串消隐器支持 `\` 转义状态（只有非转义的匹配引号才闭合字符串），advance 找标签结束符时跳过引号内文本；E15 同时检查 `templates/presets/<preset>/` 存在并加一条启用该 preset 的轻量夹具构建。
- **实测状态与置信度**：代码逻辑精读确认（当前仓所有键恰在 `{% if/set %}` 也有读取故现有测试能过，但静态规则漏洞明确）。置信度高。


## ZS-R68｜中｜原编号 GAT-12｜vendor-pins 只扫最后一次 env 声明、不防 flow YAML 与带参 now()，llvm-mingw SHA 多处手写无人守、action 版本漂移不查

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/vendor_pins.rs:116-140, 274-344, 352-420, 440-560; .github/workflows/gates.yml:81-93, 145-171; .github/actions/site-build/action.yml:39; .github/workflows/ci.yml:118
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：（1）`scan_text` 在循环里对 `scanned.version = Some(value)` / `sha256` 直接覆盖：同一 workflow 文件里若 env 或 job env 写了两个不同的 `PAGEFIND_VERSION`，只保留最后一行参与跨文件比对，文件内部漂移漏检。（2）`yaml_scalar` 不剥行尾 YAML 注释；`tool_pagefind_re` 只匹配 `^\s*tool:`，flow mapping 写法 `with: { tool: pagefind }` 漏检。（3）`label.contains(".github/actions/")` 时强制所有 composite action YAML 必须含字面 `pagefind_extended-`——以后新增一个与 Pagefind 无关的 composite action 会被这条全局规则误报红。（4）`scan_now_calls` 只扫 `.html` 不扫 `.xml` 模板，只匹配 `now()` 字面不识别 Tera 合法调用 `now(utc=true)`，且跳过任何以 `<!--` 开头的行（多行注释内部行处理不一致）。（5）只查 Pagefind 与 Zola 版本：`taiki-e/install-action` 在 `site-build/action.yml` 用 `501bf...（v2.91.3）`，在 `ci.yml`/`gates.yml` 用 `fa9a2...（v2.91.10）`，同一 action 两个版本并存无告警；llvm-mingw 的 SHA-256 在 gates.yml 多处手写硬编码（PowerShell 各写一遍），`vendor-pins` 不核对一致性；`ci.yml` 安装 `cargo-deny` 不带版本号（`tool: cargo-deny` 浮动）。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：部分钉值漂移可绕过 vendor-pins 守卫上线；新增普通 action 会被莫名其妙卡住；llvm-mingw 或 install-action 的版本在不同 job 间悄悄不一致，破坏“同一工具同一钉值”的承诺。
- **修复建议**：把同一文件内所有 `PAGEFIND_VERSION`/`SHA256` 收集为 `Vec` 并全部纳入跨文件取值唯一性比对；`tool: pagefind` 检测改为匹配任意 `tool:` 键（含 flow 写法中的 `tool:`）；把“必须含 pagefind_extended-”断言限定在真正提供 Pagefind 安装的 action（如 install-pagefind 与被 install-pagefind 委托的 action）白名单内；`now()` 检测改为正则 `\bnow\s*\(` 扫所有模板扩展名并处理多行 Tera/HTML 注释状态；扩展 vendor-pins 校验 install-action 与 llvm-mingw 版本/SHA 单源一致，并要求 cargo-deny 钉版本。
- **实测状态与置信度**：代码与三份 workflow 交叉核对确认。置信度高。


## ZS-R69｜中｜原编号 GAT-13｜no-legacy-scripts 只查 git 跟踪的 .py/.sh，docs --check-commands 完全不核对“文档命令集等于门禁命令集”

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/cmd/docs.rs:1-12, 49-154; tools/sepctl/src/main.rs:451-459; tools/gates.toml:66-72, 221-227
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：（1）`check_legacy` 运行 `git ls-files -- *.py *.sh`：只覆盖 `.py` 与 `.sh` 两种扩展名的已跟踪文件，`.bash`、`.ps1`、`.cmd`、`.bat`、无扩展名的 shell 脚本（如 `scripts/deploy` 无后缀）完全漏检，也未在 `strict` 下阻止 workflow 内联 bash 调用 python（gates.yml 自身有大量 bash/PowerShell 内联脚本）。（2）`docs --check-commands` 在 main.rs 的 help 文案写“文档里的命令集与 gates.toml 集合相等”，但实现 `check_command_consistency` 只调 `manifest.verify()` 加上 README 不含三个固定字符串、且包含一次 `"tools/Cargo.toml"` 子串——README 把绝大多数门禁命令删掉也照样通过。模块头注释（4-5 行）还说“README 的命令集比对留到 T17”与代码已经部分查 README 互相漂移。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：门禁自描述名不副实，给人“文档与 CI 命令集合已被严格证明相等”的错误印象；旧脚本防护对非 `.py`/`.sh` 扩展名静默漏过。
- **修复建议**：修正 help 文案如实描述当前行为，或真正实现 README/文档命令清单与 gates.toml 中 `run` 的集合比对（若仍由 docs 承载）；`check_legacy` 文件模式扩到 `*.bash`、`*.ps1`、`*.cmd`、`*.bat` 与可执行 shebang 文件（用 `git ls-files -z` 配合内容首行 `#!` 判断 shell 脚本，比扩展名可靠）。
- **实测状态与置信度**：代码与 help 文案逐行核对确认。置信度高。


## ZS-R70｜中｜原编号 GAT-14｜已发布的 CLI 含恒失败未实现子命令与空 feature 开关（links/reuse/lock --check-latest/docs --check-links/net）

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/Cargo.toml:36-40; tools/sepctl/src/cmd/links.rs:32-69, tools/sepctl/src/cmd/reuse.rs:20-45, tools/sepctl/src/cmd/lock.rs:25-32, tools/sepctl/src/cmd/docs.rs:30-43
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`links` 在未启用 `net` 时返回 2（feature_missing），但 `net = []` 是空 feature——启用 `--features net` 后 `links` 解析完 allowlist 仍走 `未实现：links 的抓取逻辑` 返回 `EXIT_INTERNAL`（4）。`reuse` 子命令无论参数是否合法，确认文件存在后恒返回 4。`lock --check-latest` 和 `docs --check-links` 也恒返回 4。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：用户与下游站点看到 `--help` 中列出的正式子命令，按其说明传 `--features net` 或调用命令仍只能拿到 exit 4；虽然有注释说“提前定死参数形状”，但对外宣称工具已取代全部旧脚本门禁的语境下，这些命令不具备生产能力（目前 gates.toml 未挂它们，未造成 CI 假绿）。
- **修复建议**：对未实现功能要么在 release 构建中用 feature 隐藏或显式标注 `[unimplemented]` 并从对外稳定承诺中剔除；`net` 若需触网应把 `reqwest`（可选）与 tokio 真正关联到 `net` feature 或在未实现前隐藏 `--features net` 选项避免误导。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R71｜中｜原编号 GAT-15｜version-check 未接入 gates.toml 或 release.yml，且 help 声称校验 tag 三处一致而实际只比两个文件、解析口径与 release.yml 不一致

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/main.rs:447-451; tools/sepctl/src/cmd/version.rs:14-96; .github/workflows/release.yml:109-145
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`main.rs` 对 `VersionCheck` 的文档写“CHANGELOG / CITATION / tag 三处版本一致（P1-05）”；`cmd/version.rs` 实现只读 CHANGELOG 与 CITATION 两个文件互比（从不调用 git 或读 tag，也不校验 Cargo.toml version），`read_changelog` 只认 `## [x.y.z]` 方括号格式，`read_citation` 只 `strip_prefix("version:")`（不处理前导空白与单引号）。同时全仓 grep 确认 `version-check` 不出现在 `tools/gates.toml` 或 `release.yml` 任何执行步骤里——release.yml 用自带 awk 脚本按另一种规则抽 CHANGELOG 段（兼容无方括号格式），完全不检查 CITATION.cff。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：CITATION.cff 的版本号写错可以在发版流程中一路绿灯上线；`sepctl --version` 报 `1.0.0`（Cargo workspace 版本）与主题 release tag（v3.x）无对应关系；文档声称的 tag 一致性校验根本无人执行。
- **修复建议**：将 `version-check` 加进 `gates.toml`（注意 EXPECTED_GATE_COUNT 与注释同步）或 `release.yml` 前置步骤；实现真正三处一致性（CHANGELOG 当前段版本 == CITATION version == 发布 tag 去 v 后的版本，并同步核对 workspace 或 theme 版本来源，消除两个手写解析器口径）；修正 help 描述与实际一致。
- **实测状态与置信度**：grep 工作流与代码精读确认。置信度高。


## ZS-R72｜中｜原编号 GAT-16｜已实现的 linkcheck/smoke/预算等强检查在 CI 或默认部署中是可选或缺文件静默跳过

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/gates.toml:45-228; tools/sepctl/src/cmd/sitecmd.rs:268-331; .github/workflows/deploy-pages.yml:241-251; tools/sepctl/src/cmd/sitecmd.rs:442-475
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：（1）`sepctl linkcheck` 与 `sepctl smoke` 独立子命令不在 `gates.toml` 21 条里：CI 跑的是 Zola 自带 `zola check --skip-external-links` 与 `audit`，部署演示站走 `site build --check` 才跑 `linkcheck_full` 和 smoke。（2）`site build --check` 中 `smoke` 用例文件 `tests/deploy-smoke.toml` 不存在时直接静默跳过（312-330 行无任何提示）。（3）`deploy-pages.yml` 的 `site-budgets` 输入默认空字符串，为空的站点调用方不做任何站点级体积预算。（4）`version-check` 与 `weights` 不在 gate（weights 表内容间接被 E17 覆盖）。（5）`cargo deny` 只在 ci.yml 单独作业跑 advisories（见 GAT-17）。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：下游调用 `deploy-pages.yml` 默认配置时，站点部署只有 zola build + 默认 `linkcheck`（若 --check 在默认 args 里）而可选 smoke 与体积预算全部关闭；`deploy-smoke.toml` 文件名拼错（例如写成 deploy_smoke.toml）也静默跳过而不是报错提醒。
- **修复建议**：对显式开启 `--check` 的站点构建，若配置了站点检查清单或部署模式，把缺失 smoke 文件降级为可见 warning（或配置项要求必须存在）；在 `deploy-pages.yml` 文档与示例中给出 `site-budgets` 默认推荐值，或把通用产物预算并入主流程；明确 gates.toml 与 deploy 检查的职责划分并在 README 画清矩阵。
- **实测状态与置信度**：workflow 与代码条件分支精读确认。置信度高。


## ZS-R73｜中｜原编号 GAT-17｜cargo-deny 缺少 deny.toml 配置且只跑 advisories、安装未钉版本；许可证/重复依赖/未知源不受检查

- **统一处置状态**：部分已落地（deny.toml 与 CI deny 作业提交 3c58212），合并前实测 cargo deny 验证

- **位置**：e65d68da9660: .github/workflows/ci.yml:101-126; tools/Cargo.toml; 全仓无 deny.toml
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：已核实仓根与 `tools/` 下均无 `deny.toml`（文件不存在）。`ci.yml` security 作业通过 `taiki-e/install-action` 安装 `tool: cargo-deny`（无 `@版本`，每次解析最新发布版），随后只执行 `cargo deny check advisories`。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：cargo-deny 默认配置在无 `deny.toml` 时只覆盖部分 advisory 检查：许可证兼容性（本主题含第三方字体 OFL、axe MPL-2.0、BSD-2-Clause 等多许可证组合）、`bans`（通配版本/重复版本治理）、`sources`（只允许 crates.io，禁未知 git/registry 依赖）都没有机器门禁。安装工具本身版本浮动导致同一 Cargo.lock 在不同时间跑出不同 advisory 库结果。
- **修复建议**：新增 `tools/deny.toml`（明确 advisories、licenses 允许列表与例外、bans 策略——先治理或白名单现有已知重复依赖、sources 只允许 crates.io），CI 改跑 `cargo deny --manifest-path tools/Cargo.toml check`（全项），安装写成 `tool: cargo-deny@<钉版>`。
- **实测状态与置信度**：文件存在性与 workflow 命令精读确认。置信度高。


## ZS-R74｜中｜原编号 GAT-20｜`site-metrics` 预算手写 TOML 行解析接受 NaN/inf 且未知键静默跳过，部署工作流可选预算形同虚设

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-core/src/sitemetrics.rs:159-181, 343-356; .github/workflows/deploy-pages.yml:243-251
- **严重度与理由**：**中** —— 在特定配置、边界输入或平台条件下触发契约偏差、误判漏判或资源清理不完整，削弱工具契约的一致性与可预期性。
- **证据**：`load_limits` 手写逐行按 `split_once('=')` 后用 `raw.parse::<f64>()` 解析（跳过 `[section]` 行但把任何 section 下的 `key = value` 都塞进同一平面表）：`raw.parse::<f64>()` 接受 `NaN`、`inf`、`inf` 与 `NaN` 没有 `is_finite()` 检查——一旦 limit 为 `NaN` 或正无穷，`metric.as_f64() > *limit` 恒为 false，预算项永远不违规。而 limits 里的键若不在内置 13 个 metrics 键名中（比如拼错 `html_p95_kb`，实际键名是 `other_p95_kb`/`en_p95_kb`），`sitemetrics.rs:351` 的 `.find(...)?` 在 filter_map 里直接返回 None 静默跳过。TOML 下划线数字（`10_000`）与行尾注释则导致 parse 失败。
- **影响范围**：`gates.yml` / `ci.yml` / `deploy-pages.yml` 中的 PR 与主分支门禁判定、发布前检查以及调用方对退出码与报告的消费。具体后果：下游站点配置 `site-budgets` 时只要键名拼错（预算表最常见的失误），或把阈值写成极大/NaN 值，CI 的“站点预算（可选）”步骤 0 违规通过，且 summary 里根本不列出“哪些预算键生效了”（rows 只打印 metrics 键不打印生效 limits）。
- **修复建议**：用 `toml` crate 读取指定预算表并做键名白名单反序列化（未知键报错），限制值必须 `is_finite()` 且非负；报告输出中增加 `applied_budgets` 键值列表，并在 0 个有效 limits 生效时报错或告警。
- **实测状态与置信度**：Rust f64 FromStr 对 NaN/inf 接受规则与 filter_map `?` 语义确认。置信度高。


## ZS-R75｜低｜原编号 BRW-06｜Viewport 解析不拒绝 0x0 或超大视口，URL 列表 `sitemap <loc>` 手写切分忽略 XML 命名空间与实体细节

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-browser/src/matrix.rs:112-120, 221-250, 384-430
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：`Viewport::parse` 只做 `u32` 解析不检查 `width >= 1` 或合理上限：`--viewport 0x0` 或 `--viewport ,,`（全空 piece 后 parsed 为空会报错，但 `0x0` 会成功）可通过 `parse_viewports`；随后 `SetDeviceMetricsOverride` 对 width=0 的处理可能失败且失败被 `let _` 忽略，在旧视口/默认视口上继续测量造成结果不代表用户指定视口。`parse_urls` 解析 sitemap 用 `text.split("<loc>")` 手写字符串切分（不支持带命名空间前缀如 `<sm:loc>`，虽标准 sitemap 通常裸 `<loc>`）。
- **影响范围**：`sepctl browser` / `sepctl visual` 浏览器套件运行期间的 Chrome 进程与 profile、CDP 采集数据完整性、axe/布局/性能门禁结论。具体后果：畸形视口参数不报错但后续 CDP 设置失败被忽略，产出的测量对象并非指定视口却标着 0x0 的 label；非典型 sitemap 前缀解析为空。
- **修复建议**：`Viewport::parse` 校验 `width` 在 1..=10000、`height` 在 1..=10000；`load_one` 中 `SetDeviceMetricsOverride` 失败设 `navigation_error` 而非忽略；sitemap 解析若需稳妥可用 scraper/xml 或宽松匹配 `<(?:\w+:)?loc>`。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R76｜低｜原编号 BRW-09｜Chrome 预检只查文件存在（把任意 exe 都判为可用 Chrome）、macOS 常见路径缺失、CI=false 也触发 --no-sandbox 与无超时 --version

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl-browser/src/launch.rs:66-143, 158-198
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：`resolve` 对 `--chrome-path` 与 `SEPCTL_CHROME` 只检查 `path.is_file()` 就直接返回 `preflight.ok() == true`（单测甚至故意用当前测试二进制 current_exe 验证这个行为），并不验证它真是 Chrome；`common_paths` 的 `#[cfg(not(windows))]` 只列 `/usr/bin/...` 等 Linux 路径，完全没有 macOS 的 `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome` 或 Chromium app 路径；`version_of` 用 `Command::new(path).arg("--version").output()` 无超时；`launch_args` 判断 `std::env::var("CI").is_ok()` 不检查值——环境变量写成 `CI=false` 也加 `--no-sandbox` 和 `--disable-dev-shm-usage`。
- **影响范围**：`sepctl browser` / `sepctl visual` 浏览器套件运行期间的 Chrome 进程与 profile、CDP 采集数据完整性、axe/布局/性能门禁结论。具体后果：用户误传了普通程序路径给 `--chrome-path` 时，`sepctl browser --preflight` 报“Chrome 可用”返回 0（或 preflight JSON `available: true`），进入真启动后才失败；macOS 开发者必须每次手动指定 Chrome 路径；`CI=false` 本地安全沙箱意外被关。
- **修复建议**：预检对非显式路径探测时校验文件名特征并最好实际跑一次带超时的 `--version` 验证输出含 Chrome/Chromium/Edge（显式 `--chrome-path` 若用户强行指定可放宽但标注未验证）；补 macOS 常见路径；`CI` 判断改为值为 true（非空且不等于 "false" 亦可，明确语义）；`version_of` 改用带超时的子进程调用。
- **实测状态与置信度**：代码逐行精读确认。置信度高。


---


## ZS-R77｜低｜原编号 CLI-04｜扁平超大 Command enum 导致 debug 栈溢出隐患，用 16 MiB 线程栈兜底并吞掉 panic 结构化诊断

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/main.rs:68-70, 337-451, 512-547
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：`Command` 把 40 多个子命令变体全部平铺在一个 enum 里（`Browser` 变体含 30+ 个 String/Option/Vec 字段，单个变体体积庞大），标注 `#[allow(clippy::large_enum_variant)]` 压掉警告；注释承认“实测 `sepctl --help` 栈溢出”，解决办法是在 `main` 里 spawn 一个固定 `16 MiB` 栈的 `sepctl-cli` 线程跑 `Cli::parse()` 和 `dispatch`。worker 若 panic，`worker.join()` 返回 Err 后仅映射 `EXIT_INTERNAL`(4)（除默认 panic hook 输出 stderr 外无统一 JSON 错误输出）。
- **影响范围**：所有脚本/CI 对 `sepctl` 和 `sep-site-builder` 命令行接口、stdout/stderr 机器解析与退出码语义的调用。具体后果：继续往 `Command` 加参数或加子命令时栈帧会继续膨胀，16 MiB 只是延迟问题；`#[allow(clippy::large_enum_variant)]` 掩盖了 enum 内存布局膨胀（每次构造任何小变体也按最大变体分配栈空间）。
- **修复建议**：把大参数组（Browser、Visual、Site）拆成独立的 `#[derive(clap::Args)]` 子结构体并将超大变体 `Box` 装箱（`Command::Browser(Box<BrowserArgs>)`），或将深层子命令拆成多级 subcommand 缩小单帧；届时无需手工 16 MiB 线程 hack（或保留 modest 栈但注释原因）。
- **实测状态与置信度**：代码结构与 clap derive 机制分析确认（实测当前版本正常退出，未触发溢出）。置信度高。


## ZS-R78｜低｜原编号 CLI-06｜cwd 相对路径硬编码与错误前缀格式不统一，使同一子命令在不同工作目录下结果不同

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/cmd/lock.rs:46-49; tools/sepctl/src/cmd/snapshot.rs:34-35; tools/sepctl/src/cmd/metrics.rs; tools/sepctl/src/cmd/sitecheck.rs:17, 23, 43, 55, 95; tools/sepctl-core/src/format.rs:8-16
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：`sepctl lock`、`snapshot`、`metrics`、`budgets`、`audit` 默认根路径硬编码 `Path::new(".")`（部分支持 `--root` 如 i18n/check-site 支持位置参数，支持方式五花八门：i18n 用 `--root` + `SEPCTL_ROOT` 环境变量、check-site 用位置参数、lock 用 `--lock` 但根仍锁死 cwd）；`sitecheck` 的 cmd 错误直接 `eprintln!("{error}")` 不带 `error:` 前缀，违反 format.rs 模块头“human 措辞带 error:/warn: 前缀”的全局约定。
- **影响范围**：所有脚本/CI 对 `sepctl` 和 `sep-site-builder` 命令行接口、stdout/stderr 机器解析与退出码语义的调用。具体后果：脚本从子目录调用 `sepctl lock` 或 `sepctl snapshot` 会去子目录找 `THIRD-PARTY.lock` 或 `tests/snapshots` 并报找不到；调用方解析 stderr 行首 `error:` 前缀识别失败时部分命令匹配不到。
- **修复建议**：统一所有接受仓库根语境的子命令都支持一致的 `--root`（默认 `.`），文档写清默认相对 cwd；所有错误输出统一经 Reporter 或 `eprintln!("error: ...")` 前缀助手输出。
- **实测状态与置信度**：静态精读确认。置信度高。


## ZS-R79｜低｜原编号 CLI-07｜`gates` 子命令互斥旗标不用 clap 声明冲突而是按硬编码优先级静默忽略，与模块头优先级顺序说明不一致

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/main.rs:599-634; tools/sepctl/src/cmd/gates.rs:2-3, 152-174
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：`gates` 有 `--run`、`--only`、`--except`、`--diff-legs`、`--verify`、`--summary`、`--leg` 七个相互牵制的参数，clap 结构体上没有任何 `conflicts_with` 约束：在 `--run` 模式下同时传 `--diff-legs` 或 `--summary` 或 `--verify` 会被静默忽略直接跑门禁；模块头写优先级 `--verify` > `--diff-legs` > `--summary` > `--leg`，代码在非 run 分支先判断 `verify`/`diff`，然后检查 `--leg` 是否存在（没有 `--leg` 即使传了 `--summary` 也在 166 行报“需要 --leg”）。非 run 模式同时传 `--diff-legs` 与 `--leg` 时 `--leg` 被静默忽略。
- **影响范围**：所有脚本/CI 对 `sepctl` 和 `sep-site-builder` 命令行接口、stdout/stderr 机器解析与退出码语义的调用。具体后果：用户敲错组合参数时工具按另一套模式执行并返回成功，容易被误读为另一项检查已执行。
- **修复建议**：在 clap 字段上用 `conflicts_with_all` 明确声明 `run` 与 `diff_legs`/`verify`/`summary` 互斥，`diff_legs` 与 `leg`/`summary` 互斥，非法组合统一由 clap 在解析期返回 exit 2 并给出清晰冲突提示。
- **实测状态与置信度**：代码分支顺序与字段属性核对确认。置信度高。


## ZS-R80｜低｜原编号 CLI-08｜多处 `--help`/模块注释与真实行为严重脱节（汇总典型误导项）

- **统一处置状态**：整改中（主题 tools 隔离实施，合并收口后回填 SHA）

- **位置**：e65d68da9660: tools/sepctl/src/main.rs:4-8, 99, 220, 452; tools/sepctl/src/cmd/browser.rs:33-48; tools/sepctl-site/src/main.rs:2-15, 399-402, 564-566, 1439-1440, 1611-1617
- **严重度与理由**：**低** —— 主要影响代码可维护性、注释/文档准确性与边缘参数体验，一般不直接改变核心产物安全判定。
- **证据**：典型清单（均经代码核对）：`main.rs:4-6` 头注释仍说只落地 7 个命令、其余全是 exit 4 stub（实际绝大多数已实现）；`main.rs` `theme-contract` 文档说 P0-05 未提 E16–E18 细节可接受但 `cmd/theme.rs:1` 注释写“只打 E01–E16 首跑结果”而实际已有 E18；`Browser` Args 注释写 `no_js`“本轮忽略”而代码实际支持；`Browser` Args 注释写 `--target` 为 `local / demo / reading` 而 `run_impl` 只接受 `local` 或 `online`（传 `demo`/`reading` 会报 exit 2 用法错误）；`main.rs` `docs --check-commands` 文案与 `version-check` 文案夸大（已在 GAT-13/GAT-15 单列，不重复计）；`sepctl-site/src/main.rs` 头注释（6-13 行）宣称“注入 front matter ... [extra].lang/source”而不提强制双语言目录、`aliases` 与 `WIDE_PAGES` 等隐式行为。
- **影响范围**：所有脚本/CI 对 `sepctl` 和 `sep-site-builder` 命令行接口、stdout/stderr 机器解析与退出码语义的调用。具体后果：维护者按过期注释理解代码会做出错误改动（例如以为 `no_js` 没实现又写一遍，或以为 `--target demo` 可用写进工作流结果 CI 报错）。
- **修复建议**：把 CLI 帮助文本改为直接引用枚举/结构体上的 doc 注释（clap 已自动同步 main.rs doc），删除 `cmd/*` Args 结构体中与 main.rs 重复且互相矛盾的第二套注释（或让 Args 直接 clap derive 共用一套字段定义，消除“Args 定义一份 + 内联 Args 构造再搬一份”的双份维护）。
- **实测状态与置信度**：逐处 grep 与代码对照确认。置信度高。
