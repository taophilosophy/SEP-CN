# SEP-CN 审计汇编分册（三）：既往审计重审与平台治理交叉复核

- 分册定位：本册为汇编分册之三，完整收录 `prior-audits-crosscheck` 的既往审计关键假设与结论重审（含 2026-12-06 主题审计 8 项假设、2026-12-12 审计包、五份安全审计、079 通用化）、`consolidated-metrics.json` 18 项数字实测、并发 WIP 逐条核验、整改 SHA 可达性核验、四仓 GitHub 平台治理／告警／dismiss／CI／部署矩阵与 NC-01～NC-15 台账，并登记主代理在本轮后续已执行的平台设置、壳仓修复推送与错误根因裁定。SEP-CN 本仓问题总台账见分册一，Rust 工程治理与三大优化方案见分册二。
- 双层时点口径（避免把“复核时点只读快照”与“其后主代理已执行变更”混为一谈）：
  - 时点一（交叉复核只读快照，2026-12-30 早些时候）：四仓本地 `origin/main` 与 GitHub API 实时查询完全一致。A、B 两节全部按此时点实测记录；C 节保留复核时点观测值，并在 SEP-CN 平台设置等行内标注其后变更。
  - 时点二（主代理已执行与裁定，2026-12-30 后续）：SEP-CN push protection 与 ruleset、主题 tag ruleset 已落地；壳仓修复提交 `525474d` 已推送，Pages run `52699535719` 正在部署验证；`.well-known` 根因正式裁定。详见第〇节，D 节 NC 台账状态列同步更新。
- 基线 HEAD 对照（时点一实测）：Thorndike `taophilosophy/thorndike-history-of-magic` `781ef879abfd86b459d3e6758f2c3c02f29e6029`（`781ef87`）；SEP-CN `taophilosophy/SEP-CN` `1258da7a7588a8733b87ceef90fb2ec1a669b5a6`（`1258da7a`）；主题 `taophilosophy/zola-sep` `e65d68da9660b37b62de982fc57ef5b7484ad295`（`e65d68d`）；壳仓 `taophilosophy/taophilosophy.github.io` `0221f21ba94496ef11300a31ba861a9687a16f60`（`0221f21b`）。
- 方法与证据落盘：原交叉复核全程只读，未改本地仓库、未 `git fetch`、未改 GitHub 设置或触发 workflow。原始 API JSON 在 `agent-work/prior-crosscheck/github/`（secret-scanning 只存元数据，返回均为空数组）；SHA 与 run ID 原始核验在 `sha_reachability.json`、`run_ids_check.json`；Zola 0.23.6 上游源码在 `upstream/zola-0.23.6`；线上主题 Pages artifact 样本 id `18200613528`。近 100 run 窗口内“近 7 天”统计受 `per_page=100` 上限影响：高频 workflow 实际覆盖不足 7 天，只看失败密度形态、不作严格七日 SLA 分母。
- 排版约定：直角引号一律改写为中文弯引号“”，不改变原意；表格单元格内的命令或表达式分隔符用“／”或转义竖线表示，避免撑破表格列。


## 〇、主代理已执行与裁定（2026-12-30 最新事实，覆盖时点一快照中的相应状态）

### 0.1 平台设置已执行（凭证 JSON 在临时目录 `platform-settings/`）

| 对象 | 变更前（时点一快照） | 已执行变更与当前状态 | 精确配置与边界 | 凭证 JSON（位于 `Temp/sep-audit-20261230/platform-settings/`） |
| --- | --- | --- | --- | --- |
| SEP-CN `secret_scanning_push_protection` | `disabled`（四仓唯一未开） | 已开启为 `enabled`（`secret_scanning` 同为 `enabled`） | `security_and_analysis.secret_scanning_push_protection.status = "enabled"`；对应 NC-07 平台缺口项状态更新为“已修复（平台侧）” | `sep-cn-before-repo.json`、`sep-cn-security-patch.json`、`sep-cn-after-repo.json` |
| SEP-CN branch ruleset `main-protection` | `rulesets` API 返回 `[]`（无任何 ruleset） | 新增 active ruleset，id **`30870394`**，名称 `main-protection`，enforcement `active` | `target="branch"`；`conditions.ref_name.include=["~DEFAULT_BRANCH"]`、exclude `[]`；规则仅 `deletion`＋`non_fast_forward`；`bypass_actors=[]`；无 `required_status_checks`（直推工作流不变）。对应 NC-07 分支保护缺口更新为“已修复（平台侧，仅 deletion＋non_fast_forward 口径）” | `sep-cn-before-rulesets.json`、`sep-cn-ruleset-create.json`、`sep-cn-ruleset-created.json`、`sep-cn-after-rulesets.json` |
| 主题仓（`zola-sep`）tag ruleset `semver-tag-protection` | 原仅有 branch ruleset `30830967`，无 tag ruleset | 新增 active tag ruleset，id **`30870399`**，名称 `semver-tag-protection`，enforcement `active` | `target="tag"`；`conditions.ref_name.include=["refs/tags/v*.*.*"]`、exclude `[]`；规则仅 `deletion`＋`non_fast_forward`；`bypass_actors=[]`。`v*.*.*` 要求两个点号，**不匹配浮动标签 `refs/tags/v3`**（既不保护 `v3` 也不限制 `v3` 移动）；新建 `v3.2.0` 等版本 tag 不属于 deletion 或 non-fast-forward，**不会被拦截**。对应 NC-02 中“版本 tag 无防删/防强推保护”的平台侧缺口标“已修复（平台侧）”，但 `v3` 仍停在 `cf981f80`、3.2.0 发版本身仍待完成 | `theme-tag-ruleset-create.json`、`theme-tag-ruleset-created.json` |
上述平台项在 D 节 NC 台账中对应平台缺口状态统一更新为“已修复（平台侧）”：NC-07 的 SEP-CN push protection 与 branch ruleset 缺口已修复（平台侧）；NC-02 的版本 tag 防删/防强推缺口已修复（平台侧），但 `@v3` 内容与 3.2.0 发版不在该规则集解决范围内。

未因上述设置改变的事实：四仓 `default_workflow_permissions=read`、`can_approve_pull_request_reviews=false`、`allowed_actions=selected`、`sha_pinning_required=true` 均保持；四仓 branch ruleset 均不含 `required_status_checks`、均不强制 PR（直推 main 不会直接被 CI 红灯拦截）；SEP-CN `Rust 内核` 历史失败率、#879 告警、双 CodeQL workflow 与两个嵌套 Cargo.lock 的 Dependabot 目录覆盖仍需代码/配置整改。

### 0.2 壳仓修复已推送 commit `525474d`（线上部署验证中）

- 提交信息：完整 SHA `525474da1b5ad266ff2e87a79262cfe05cb984d8`（短 SHA `525474d`），提交时间 `2026-12-30 15:02:07 +0800`，已推送壳仓远端；共改 9 个文件（+201／−69）：`.github/workflows/deploy.yml`、`quality.yml`、`tools/poll-upstream.sh`、`zola.toml`、`SECURITY.md`、`README.md`、`tests/deploy-smoke.toml`、`tests/site-budgets.toml`、`.gitignore`。
| 修复面 | 已推送实现内容（`525474d`） | 对既有问题的作用 |
| --- | --- | --- |
| `security.txt` 归属、续期与 Canonical | 由部署壳在产物生成两份：`public/.well-known/security.txt`（RFC 9116 标准位置）与 `public/security.txt`（兼容副本）；`Contact` 与 `Policy` 均改为壳仓 `taophilosophy/taophilosophy.github.io` 自身（不再指 thorndike 书籍仓，线上探针显式 grep 拒绝含 `thorndike`）；`Expires` 按构建时 `date -u -d "+180 days"` 动态滚动；并列两条 `Canonical`（标准 `/.well-known/security.txt` 与 `/security.txt`，符合 RFC 9116 §2.5.2 多 Canonical 允许）；`SECURITY.md` 同步说明 | 同时解决原 security.txt 归属到错误仓库、固定 Expires 过期风险与只依赖非标准路径的问题 |
| 点文件白名单断言＋`include-hidden-files: true` | `deploy.yml` 在上传前新增“点文件白名单断言”：`public/` 内所有点开头名称精确等于 `./.well-known`，且 `./.well-known` 内仅 `./.well-known/security.txt`（非空），否则 `exit 1`，确保开启点文件打包后不会把 `.env` 等秘密文件带入 artifact；随后 `actions/upload-pages-artifact@v5`（SHA `184611a9…`）显式传 `include-hidden-files: true` | 直接消除 `.well-known` 404 唯一根因（默认 `include-hidden-files: false`），且以白名单机检封住开启隐藏文件后的泄露面 |
| 部署后线上探针 | `deploy` job 改为 `needs: [sync, quality_gate, build]`，`EXPECTED_SHA` 取 `needs.sync.outputs.head_sha \|\| github.sha`；部署后用带缓存穿透参数的 curl 最多重试 12 次（间隔 10s）验证：`/.well-known/security.txt` 与 `/security.txt` 200 且 Contact/Policy/双 Canonical/Expires 格式全部匹配、`build-info.json` 的 `sha == EXPECTED_SHA` 且 docs/theme 为 40 hex、首页含“斯坦福哲学百科全书”、`/a/action/` 含“行动 Action” | 把“部署成功”从只看 action 退出码升级为线上内容与目标 SHA 实测校验 |
| `poll-upstream.sh` `pin_to_upstream`（替代 `pin_to_main`） | ① 无本地 `main`（全新 CI 克隆）时 `checkout -B main origin/main` 并设跟踪；② 本地 `main` 是 `origin/main` 祖先时 checkout 并 `merge --ff-only`；③ 本地 `main` 含未推送或已分叉提交（如上游 force-push）时，**保留本地分支不动**，工作区 `checkout --detach origin/main`（不再切回旧本地 main 把 gitlink 退回旧指针）；④ fetch／checkout 失败一律返回非零（去掉 `\|\| true` 吞错）；⑤ 末尾硬断言 `HEAD == rev-parse origin/main` | 根治分叉／历史改写场景下漏同步（旧实现 `checkout main` 使 `git diff --quiet` 误判无变化而空转）与游离 HEAD 处理错误 |
| 本地三场景沙盒通过 | 脚本与日志：`wp-work/shell-tests/test-poll.sh`、`wp-work/shell-tests/sandbox/outA.log`、`outB.log`、`outC.log`。场景 A（正常推进 `docs f200cb4→87ae857`）：输出 `changed=true`；场景 B（上游 force-push 分叉 `87ae857...d60cd2b forced update`）：打印“本地 main 含未推送/已分叉提交……此分叉场景为游离 HEAD”警告，固定到 `d60cd2b` 并输出 `changed=true`；场景 C（分叉修复后 `theme 5ca0537→78c8c18` 推进）：正常检出并输出 `changed=true` | 三场景均证明不再漏同步且能定位到确切上游 SHA（本地沙盒证据，非线上 run） |
| `quality.yml` 去重、缓存限受信 main 与真实词条 | `on.push` 加 `branches-ignore: [main]`（main 的 push 由 `deploy.yml` `quality_gate` 经 `workflow_call` 统一跑一遍，不再重复跑独立 quality push）；`cache-enabled` 收紧为 `${{ github.event_name == 'push' && github.ref == 'refs/heads/main' }}`（PR、schedule、dispatch 均不写共享 Rust 缓存）；浏览器 `--only` 词条页由 `/a/abduction/` 改为 `/a/action/` | 减少重复构建；进一步收窄 NC-03 所述共享缓存写入面（壳 `quality.yml` 内）；消除对骨架页的无效测试 |
| `zola.toml` 与 smoke／预算注释／`.gitignore` | `zola.toml` 补 `ignored_static = ["**/toc.*.json", "**/toc.json", "**/sidebar*.json", "**/authors.json"]`（`ignored_content` 不作用于 `static/`，防止裸 `zola build` 把 static 中的构建期 JSON 复制进 `public/`）与 `data_attr_position = "pre"`（让 `data-lang`／`data-name` 挂在 `<pre>` 上，匹配主题 `pre[data-lang]` 标签选择器），并修正 feed／中文 elasticlunr 注释；`tests/deploy-smoke.toml` 词条用例由 `/a/abduction/`（实测 `stub=true` 的 noindex 骨架，与 sitemap 断言矛盾）改为真实可索引词条 `/a/action/`，`datePublished` 改存在性断言；`site-budgets.toml` 注释实测基线更新为 `2518.99 KiB`（`max_html_kb` 暂维持 `2600.0` 待拆页）；`.gitignore` 补 `/data/` | 封住静态构建期 JSON 泄露路径与代码块语言属性错位；smoke 消除自相矛盾；NC-08 中“注释基线失真”已修正，但拆页与阈值回落仍待办 |
**部署验证状态**：壳仓 Pages run **`52699535719`** 正在部署验证，线上 `/.well-known/security.txt` 等最终 HTTP 实测结果由主代理在部署完成后回填。本册如实记为“代码已修复并推送、线上验证中”，不提前宣告线上已 200。

### 0.3 错误根因订正与旧结论作废声明

1. **唯一根因**：`/.well-known/security.txt` 返回 404 的唯一根因是 `actions/upload-pages-artifact@v5`（SHA `184611a949513b20f61dfa428290541c8711cfdf`）的 `action.yml:18` 将 `include-hidden-files` 默认设为 `"false"`，`action.yml:39` 打包命令带 `--exclude=.[^/]*`（另排 `.git`、`.github`），在上传打包阶段把根层 `.well-known/` 整枝排除。
2. **排除错误解释**：根因**不是 GitHub Pages 平台不发布点目录**（Pages CDN 正常提供 `/.well-known/`），也**不是缺 `.nojekyll`**。原 NC-01 修复建议括号中关于“顺手加空 `.nojekyll`”的猜测一并作废，正确做法只需 `include-hidden-files: true`（配点文件白名单）。
3. **三方实证链**：① Zola `copy_directory`（`components/utils/src/fs.rs`）基于 WalkDir 遍历并完整复制点目录，不做点开头条目跳过，壳 `deploy.yml` 上传前的 `test -s public/.well-known/security.txt` 也成功，证明文件已生成在 `public/`；② 下载真实线上主题 `github-pages` artifact（id `18200613528`）解包，`artifact.tar` 共 376 条目，含 `./security.txt` 与 `./build-info.json`，但**任何以 `.` 开头的顶层条目数为 0**——点目录是在上传打包时被 action 删掉的，不是 Zola 没复制、也不是 Pages 服务端丢弃。
4. **作废清单与代改边界**：Thorndike `05-regression-guard.md:22`（“不要为了‘符合 RFC 字面’反复改 `.well-known/`”及“已进入 Pages artifact／Pages 不发布点目录”表述）、`implementation-log.md:88` 同口径段落、ADR-0172 中基于“Pages 不发布点目录”得出的相关旧结论**全部作废**。由于 Thorndike 原工作区存在并发会话 WIP（101 个已跟踪文件未提交修改），本轮审计与汇编**不代改 Thorndike 任何受控文件**，在此明确登记纠正，待并发 WIP 收口后由责任会话按本节修订 `05-regression-guard.md`、`implementation-log.md` 与 ADR-0172 补记；壳仓侧的错误注释与 `SECURITY.md` 已在 `525474d` 中改正。


## 一、(A) 既往关键假设与结论重审

### A.1 Thorndike 083 审计、X 组纠错与整改声明重审（A.1 全 23 行覆盖）


| 来源文档与位置 | 原结论摘录 | 本次复核结论 | 证据 | 影响／后续状态 |
| --- | --- | --- | --- | --- |
| `04-remediation-status.md:3`、`00-INDEX.md` | “数字以 `consolidated-metrics.json` 与两仓提交为准”；该 JSON 为唯一底稿 | 部分误导：时点快照未刷新当现行底稿 | JSON `head_commit` 为整改前 `6b9da429…`，仍记 `missingSpecMd`=[008,013,058]、`jsonErrors` 截断文件、`copies_len=48`；当前 `781ef87` 均已修（A.2） | 把 JSON 当现行状态会误判已修项仍在；应标“基线时点快照”（NC-10） |
| `04-remediation-status.md` 全表 vs `02-findings.md` | 宣称“48 项逐条状态对照” | 账目失真：漏 D-02、多出虚构 D-09、漏 P-07/P-08 | `02` 有 48 项（L4、P8、C18〔含 C-04a–d 各计 1〕、D8、S10），D 组仅 D-01…D-08；`04` 全文 `D-02` 0 命中，第 35 行却有 `D-09｜信息项｜无动作`，另漏 Info 正向项 P-07/P-08；C-04a–d 合并一行可接受 | 真实 S3 Medium 缺陷 D-02 被虚构信息项顶替；`implementation-log.md:48` 证明 D-02 只是未提交而非已修（NC-04） |
| `04` L16 C-01；`implementation-log.md:10` | 已修（`1a26895`）：`sep check` 默认只读，`terms --write` 才刷新 | 成立 | `1a26895` 在 main；`SECURITY.md:22` 写明默认只读与 `--write`；main CI run `52667846752` 绿 | 真修复（指 Thorndike 仓；SEP-CN 上游同类问题见分册一 SEP-022） |
| `04` L10 P-01；`implementation-log.md:70` | `links.yml` 增 PR 档（`--offline` 硬阻断）；D-03 42 条死链已修 | 存量修复成立；门禁机制未实证且守不住直推 | `d8085db`、`5ce1f94` 在 main；干净快照剥离代码后查 758 个 `rules/` 相对链接断链 0。但 API `links.yml/runs` `total_count=0`（0 次运行）；cron `00 18 15 * *` 每月 15 日；open PR 为 0 且不强制 PR | 直推死链无 CI 拦截；`04` 标“已修”偏乐观（NC-06） |
| `04` L11 P-02；`implementation-log.md:53,68,121` | P-02 layout 20 红→0 并入 CI；日志 L53 早期写未清零 | 成立（以 origin/main 为准） | `layout.json` `entries` 50 项（15 项有 `index`/`index_exempt`）；`ci.yml:114` 有 `sep check layout`；run `52667846752` 该步 success。L53 属第一批时点记录，后续 §5 已更新 | 此处是 Thorndike layout 20 红清零；主题 `gates` 是 21 条，勿跨仓混淆 |
| `04` L12 P-03；`implementation-log.md:42` | 默认 token read、禁批准 PR、`allowed_actions=selected`、`sha_pinning_required=true` | 成立（四仓实测一致） | 四仓 `default_workflow_permissions=read`、`can_approve_pull_request_reviews=false`、`allowed_actions=selected`、`sha_pinning_required=true`；Thorndike `selected-actions` 与日志逐字一致（含 CI 实际使用的 `oven-sh/setup-bun@*`） | 平台权限声明可信 |
| `04` L13 P-04；`implementation-log.md:89` | 撤回 `required_status_checks`，保留 deletion＋non_fast_forward | 成立 | 主仓 ruleset `30306175`（`main`）、主题 `30830967`、壳仓 `30830961` 均 active，仅 deletion＋non_fast_forward，`bypass_actors=[]`，无 required checks | CI 是事后留痕非推前防线；时点二 SEP-CN 也新增同口径 `30870394` |
| `04` L18 C-03、L27 C-13 | C-03 已修（toc 控制字符拒绝＋`summary-links`）；C-13 部分（如实写 `SECURITY.md:22`，不加 dry-run/out） | C-03 成立；C-13 口径属实、余项未做 | `64722bf`、`bfe8726` 在 main；10 个 SUMMARY 文件含 `summary-links:`；`SECURITY.md:22` 写明无 `--out` 原子替换两表；`termbase.rs` 无 `dry-run`；`cli.rs` 有未提交 WIP（含 `CheckWhat::Fb2`） | 披露诚实；C-13 靠剖面门 `E_TB_HEADER` 维持，仍无干跑 |
| `04` L23 C-09 | `vol4_1934_spread` 双登记清除；归档校验 47/47 | 双登记已清除；计数元数据口径未注清 | `registry.json` `copies` 长度 47、`excluded` 1（`vol4_1934_spread` 不在 `copies`，旧 JSON 为 48）。但 `counts.archived` 仍 45，`by_volume.copies` 加总 45（恰为 `pages != null` 条数，排除了 `vol1_1929_dli`、`vol6_1941_ignca38123`） | 字段名未注明只计非 null 页记录，易再引起下一轮审计误读 |
| `04` L25-26 C-11、C-12 | C-11 收口（http 日志告警、`qchain` 真实执行器、`sync_guard` patch-id 与 `--git-path`） | 成立 | `209cab2`、`1cb2385` 均在 main；`sync_guard.rs` 含 `patch-id`，`BOOK-ADAPTATION.md` 有口径说明 | 第一批未改、第二批收口，时间顺序清楚 |
| `04` L29 C-15；`implementation-log.md:14` | `297cd95` 将 A5 卷 I p.12 脚注 `F. B. Jevons`→`E. B. Havell` | 本地已改，但正本试金石不入 Git，提交仅含报告补注 | `git show 297cd95 --stat` 仅改 `results/2026-12-18-trial-stones.md`（+5 行注记）；`state/trial/preview_v1.md` 不被 git 跟踪，干净克隆不存在；原工作区该文件 L19 已是 `E. B. Havell` | 换机无法取得改后输入，表述易让人以为正文已提交（NC-13） |
| `04` L30-31 D-01/03/04、D-05 | toc 规则与 `max_path_len`、008/013/058 补 `spec.md`、AGENTS 三数改 10,032／4,934／164 | 成立 | 三个 `spec.md` 存在且在 `specs/README.md` 链接；`toc.json` `paths_count=351`、`section_files_count=17`、`max_path_len=186`；`AGENTS.md:64` 为 164／10,032／4,934；两 TBX `conceptEntry` 实测 10032／4934 | 与当前 main 一致 |
| `04` L33 D-07；`AGENTS.md:52` | ADR 状态一致“169 篇” | 门禁实质成立非空转；169 已过期（实际 170） | ADR 文件 170、README 索引 170 行；按 `tests/adr_index.rs` 的 `canonical_status`/`header_status` 原逻辑 Python 复算失配 0；`:98-100,154-195` 对缺状态 panic 并双向核对（`files.len()>=160` 仅宽松下限）。`87d774b` 时 169，后 `23c683b` 加 ADR-0172 变 170 | 修复者自己的注释再次发生计数漂移（Low，NC-11） |
| `04` L34 D-08 | 截断 JSON 改名 `.partial` 保留原字节＋`json_validity.rs` | 成立 | `textfree-check-vol1.json` 不存在，`.partial` 存在且仍为 1024 B；main CI `Test` 步 success | 修复真实且保留截断证据 |
| `implementation-log.md:151-171` §11/§12、`04` L9、`RIGHTS.md` | §11 加 A/B/C 发布边界与 ≤12 页限制 → §12 按用户指示全部撤回 | origin/main 与撤回后一致；01 分册一处年份笔误 | `RIGHTS.md:3`“不施加发布限制”，`:53` 记录 10:54 删除限制；`NOTICE` 写 5 本 HathiTrust、卷 IV ABBYY、161→164／74／15；`legal-assessment.md:17,50` 美国 V–VI 为 2037-01-01（与 1941 表一致），但 `01-summary-and-baseline.md` X 组首条写“2030／2036／2054” | 法务撤回无残留；仅 2036／2037 小笔误 |
| `04` L41 S-01 | `site-metrics` 并入 quality、`inputs.ref` 白名单、`sync` 固定 SHA；线上恢复 | 机制修复成立；预算解堵治标未治本 | 壳 `quality.yml:64-77` 40 hex 白名单、`:114-120` `site-metrics`；`deploy.yml` `quality_gate`/`build` 用 `needs.sync.outputs.head_sha`；线上 `build-info.json` sha=`0221f21b`。但 sync 带 `[skip ci]`，`max_html_kb` 仅从 2500 放宽到 2600 | 线上 `/shu-yu-biao/` 已 2518.99 KiB，余量约 81 KiB（3.1%）（NC-08）；`525474d` 已更新注释实测数 |
| `04` L43 S-04 | `sepctl audit/anchor` 百分号解码，86/86 假阳性清除 | 成立 | 主题 `ff82d6c` 在 main；`tools/sepctl-core/src/audit.rs` 引入 `percent_decode`。86（单页全部 href）、38（抽样报告条数）、28（Python 离线 `brokenFragmentsCount`）是三种样本口径而非前后矛盾 | 修复真实；报告未集中注明三个数字口径差异 |
| `04` L44 S-05；`implementation-log.md:25,44` | 发布硬化已修（静态验证）：`release.yml` semver＋祖先＋CI＋`v3` 单调、`deploy-pages.yml` 固定 SHA | main 已修且 `pages.yml` 实证生效；推荐入口 `@v3` 仍是旧脆弱版 | `25fc03a` 在 main，`pages.yml` 改 `workflow_run` 且要求 success+push，近 7 天 27 success／3 skipped（run `52655765883` 部署 `e65d68d`）。但 `refs/tags/v3`=`cf981f8097…`（同 `v3.1.0`），落后 main **44 个提交**：其 `deploy-pages.yml:118` `git reset -q --hard FETCH_HEAD`、`:191` `checkout --detach FETCH_HEAD` 原样在，`release.yml` 无祖先校验；`README.md:61,67`、`deployment.md:35,66,155`、`quickstart.md:60` 与 `site init` 仍指引 `@v3`；`CHANGELOG` 停在 `[3.1.0]`；`deploy-pages.yml` runs `total_count=0` | 按 `@v3` 接入的外部用户仍跑未修 TOCTOU 与弱 release 链（NC-02）。时点二已加 `v*.*.*` tag 保护规则集，但不覆盖浮动 `v3` 也不代替发版 |
| `04` L45 S-06 | `tiny_http 0.12.2`、cargo Dependabot、CI `cargo deny` | 成立 | `tools/Cargo.lock` 为 `tiny_http 0.12.2`；`.github/dependabot.yml` 有 cargo `/tools`；`ci.yml` 有 cargo-deny advisories | 供应链整改真实落地 |
| `04` L46 S-07；`05-regression-guard.md:25` | 两站点仓 ruleset＋push protection；壳 4 条 dismiss 后 open=0；“非 push 整步跳过缓存”为通用口径 | 壳 4 条 dismiss 在 `quality.yml` 内成立；披露遗漏且口径过宽 | 两站点仓 push protection enabled、ruleset active；壳 #268/#270/#271/#272 由 `ykla` 于 12-29T22:49–22:50Z 以 won't fix dismiss，缓解条件逐行核实成立。但①主题有 **5 条 open**（#16–20，`e65d68d`）083 未提；②`site-build` `cache-enabled` 默认 `"true"` 而壳 `deploy.yml` build 与主题 `pages.yml` 未传；③时点一 SEP-CN push protection disabled、rulesets `[]` | 主题告警漏报（NC-03）；时点二 SEP-CN 平台两项缺口已修，壳 `quality.yml` 缓存已由 `525474d` 收紧至 main push |
| `04` L47-48 S-08；`implementation-log.md:79-90,131` | security.txt 双落盘；fmt 门 21；3 个未实现命令标注；`root-dir` 白名单撤回工具链文件 | fmt／root-dir／未实现标注成立；`.well-known` 根因判错 | `gates.rs:134` `EXPECTED_GATE_COUNT=21` 与 `gates.toml` 一致且 CI 绿；`root-dir` 拒 `rust-toolchain.toml` 有真实失败 run `52630738836`；`lock --check-latest`/`reuse`/`docs --check-links` 在 `main.rs:199,314,476` 标 exit 4；`/security.txt` 与 `/zola-sep/security.txt` 线上 200（`8161a48` 仅改 smoke +7 行）。但 `.well-known` 根因误判（见下两行） | 细节整改真实；`.well-known` 根因以第 0.3 节裁定为准 |
| `implementation-log.md:88`；`05-regression-guard.md:22`；壳旧 `deploy.yml:234`；ADR-0172 | “Pages 不发布点目录；文件虽已进入 Pages artifact 仍 404；不要反复改 `.well-known/`” | 当时即错误，根因被铁证推翻（相关旧结论全部作废） | `upload-pages-artifact@v5` `action.yml:18/39` 默认 `include-hidden-files: false` 且 `tar --exclude=.[^/]*`；线上 artifact（`18200613528`）376 项中 0 个点开头条目；Zola WalkDir 完整复制点目录且上传前 `test -s` 成功。根因唯一在 action 默认打包参数，非 Pages 限制、非缺 `.nojekyll` | 已写入防回归手册与 ADR 误导排障。壳 `deploy.yml` 已用 `525474d` 修正；Thorndike 文档因并发 WIP 本轮不代改，按第 0.3 节登记作废 |
| 主题 `gates.toml:13`；`main.rs:282`；`root_dir.rs` `dir_allowed` | 计数注释、未实现命令标注与根白名单 | 微小漂移与第 4 个未显式标注项 | ① `gates.toml:13` 注释写 20，实际 `EXPECTED_GATE_COUNT=21`（`--verify` 只比常量与列表数）；② `links` 抓取逻辑未实现（`cmd/links.rs:56` exit 4），但 `main.rs:282` help 未像另外 3 个那样明写“当前未实现”（不在 21 门禁内）；③ `dir_allowed` 对任何 `.` 开头目录一律放行（本地 `.mimosa/`、`.workbuddy/` 因此豁免白名单） | Low 级一致性缝隙（NC-15） |

### A.2 `consolidated-metrics.json` 18 项数字实测对照（原表完整保留）

说明：该文件是审计基线 `6b9da42`（2026-12-29 晚／12-30 凌晨）的快照底稿。复核结论分三类：“与当前 main 一致”（修复不影响的数字）、“基线后已被整改改变（快照未刷新）”（JSON 显示的是修复前状态）、“与当前 main 不一致且并非单纯时间差”。本表在干净快照 `Temp/sep-audit-20261230/thorndike`（`781ef87`）上重算：

| # | 指标（JSON 路径） | JSON 记录值（基线 `6b9da42`） | 当前 `origin/main`（`781ef87`）实测 | 复核判定 |
| --- | --- | --- | --- | --- |
| 1 | `head_commit` | `6b9da429682a97cd3f33f39cce3632afc0fd8579` | `781ef879abfd86b459d3e6758f2c3c02f29e6029` | 时点基线不同，非造假 |
| 2 | `head_tracked_total`（`git ls-files` 总数） | 2064 | **2079**（+15） | 基线后新增审计分册/测试/ADR 所致 |
| 3 | `head_by_topdir.specs` | 663（各顶层项加总=2064，内部自洽） | **675** | 快照未刷新（083 补了 4/05 等文档与 083 审计产物） |
| 4 | `head_by_topdir.rules` | 291 | **292** | +1 为 ADR-0172；WIP 另有未提交 ADR-0170/0171（未计） |
| 5 | `head_by_topdir["thorndike-core"]` | 27 | **29** | +2 为 `tests/adr_index.rs` 与 `tests/json_validity.rs` |
| 6 | `head_by_topdir["sep-core"]` 与 NOTICE 的 164 | 164 | **164** | **一致**；`sep-core` 独立文件副本数声明成立 |
| 7 | `rs_counts`（`.rs` 文件分布） | `thorndike-core`:25、`sep-core`:153 | `thorndike-core`:**27**、`sep-core`:**153** | 与第 5 项 +2 完全对应（新增两个测试文件），内部逻辑自洽 |
| 8 | ADR 文件数与 `adr_statusMismatch` | 数组列出 16 条失配（0093、0006、0147 等） | 编号 ADR 文件 **170** 个、README 索引 170 行；按仓库测试逻辑失配 **0** 条 | 快照记的是 D-07 修复前状态；当前修复有效（但 `04`/`AGENTS` 文字写 169 已滞后） |
| 9 | `head_static.specs.missingSpecMd`／`unlinkedInReadme` | 均为 `["008-...","013-...","058-..."]` | **均为空（0 缺失、0 未链接）** | 快照记修复前，D-01/D-04 整改已生效 |
| 10 | `head_static.jsonErrors` 与 `textfree_json_size` | 1 个错误：`textfree-check-vol1.json` 在 1024 B 处截断 | 该 `.json` 已改名为 `.partial`（1024 B 原样保留），受跟踪 `.json` 解析错误 **0** | 快照记修复前，D-08 已生效 |
| 11 | `toc.uniquePaths`／`declaredMaxPathLen`／`actualMaxTocRelPathLen` | 351／186／186 | `baseline/toc.json` `structure.paths_count` **351**、`max_path_len` **186**、`section_files_count` **17** | **一致**（186=186 自基线起已成立，D-01 修的是规则文本而非路径长度数本身） |
| 12 | `tbx_counts` terms／persons | 10032／4934；`agents_tbx_mentions` 记旧 AGENTS 文字“10,030／4,935、161 文件” | TBX 实测 **10032／4934**；AGENTS 第 64 行已改为 10032／4934／164（但第 52 行 ADR 数写成 169） | 核心数一致；AGENTS 第 64 行修复有效、第 52 行新文字滞后 |
| 13 | `registry_details.copies_len`／`vol4_spread_in_copies` | `copies_len`=48，`excluded_len`=1，`vol4_1934_spread` 同时在 `copies` 和 `excluded` | `copies` 实际长度 **47**，`excluded` 1 个，`vol4_1934_spread` **不在 `copies`** | 快照记 C-09 修复前状态；当前双登记已清除 |
| 14 | `sourcesSummary` 底本/对校数与总页数 | `baseCount`=8、`altCount`=50、`sumAll58Pages`=49859（逐卷和自洽） | 当前 `sources.json` 8 卷底本（I=1923, II=1923, III–IV=1934, V–VI=1941, VII–VIII=1958）；`counts` 中 `probe_total=58`、`archived=45`、`excluded=1` 未变 | 核心结构一致；注意 `archived` 元数据字段仍为 45 |
| 15 | layout 门禁（JSON 未单列，但 `head_by_topdir`/04 引用） | 04 文字说 20 红→0、declared=50 | `layout.json` `entries` **50** 条，15 个入库容器有 `index`/`index_exempt`，CI layout 步骤 success | **与当前 main 一致** |
| 16 | `offline_prod.maxHtmlKB` 与 `maxHtmlFile` | 最大 HTML `/shu-yu-biao/` = **2477.1 KiB**（2,536,500 B） | `tests/site-budgets.toml` 注释记整改时实测 **2512.5 KiB**；线上当前未压缩实测 **2518.99 KiB**（2,579,446 B） | 页面随内容/主题构建持续增长，2477.1 早已过期；预算余量进一步收窄 |
| 17 | `offline_prod.flagCounts` 中 `missingH1`／`missingHtmlDir`／`cspIssues` | 三项均 **2471**，恰等于同对象 `aliasZhTotal` **2471**；`missingH1` 与 04/正文口径并列呈现 | 数值相等关系表明这三项扫描把 **2471 个 `/zh/…` 别名跳转页**一并当普通 HTML 计入“缺 H1／缺 html dir／缺 CSP meta”（当时别名页模板又是旧版） | 属离线静态脚本统计口径噪音（把跳转 stub 计为内容页缺陷），报告未在 JSON 摘要旁加注说明 |
| 18 | `offline_prod.links` 与 `browser` 段 | `brokenTargetsCount=0`、`brokenFragmentsCount=28`、`sriFailures=0`；浏览器基线 `prod-ext` axe serious 1059（target-size 1008、link-name 50、list 1） | 线上 `metrics.json` 与 `toc.*.json` 已 404（SEC-085 清洁保持）；主题模板 `dom_id` scope 与 MathJax 命名修复 commit 在 main 且演示已部署（本次未重跑全量 Chrome axe，深读算法与浏览器复测由其他代理承担） | 历史基线快照性质，不能当作当前线上 a11y 实测值 |

### A.3 “由并发会话处置”条目在原工作区 WIP 的落地核验

核验位置 `C:/Users/ykla/Documents/GitHub/thorndike-history-of-magic`（HEAD=`781ef87`）：原工作区有 **101 个已跟踪文件修改**（合计 +1983／−816）及多组未跟踪文件，全部未提交、未推送。`05-regression-guard.md:31` 与 `04` 对“未提交”的描述属实，失真处在内容归属与进度标注。

| 条目（`04` 标签） | WIP diff 实测 | 本次判定 | 具体说明与残余缺口 |
| --- | --- | --- | --- |
| C-02（`rounds compare` 判据） | `thorndike-core/src/rounds.rs` +465 行规模、`contracts/rounds-jsonl.md`、`rounds-compare.jsonl`、ADR-0169 均有改动 | 已在 WIP 落地，未提交 | 新增 `BTreeMap`（8 行）与 `multiset_sym_diff`（5 行），契约 §4 补多重集双向对称差；算法正确性交算法专项深审 |
| C-04a/b/c/d（勘误契约与 Schema） | `errata.schema.json` +166 行（含 `adjudicator`/`second_read`/`escalation`）、`errata.rs` +427 行、`errata.md`、`errata-jsonl.md`；未跟踪 ADR-0171 | 已在 WIP 落地，未提交 | 文件面方向与 Schema 字段补齐相符；22 条 `printed_erratum` 与 8 条 `transcription_error` 数据清洗程度待数据复核 |
| C-05（目录递归／ALTO 四项） | `rounds.rs` 有改动，但 `collect_dir`/`collect_json`/`collect_dir_at` 函数 diff 为 0，仍 `Some("json")` 或 `Some("jsonl")` 全收；新增行 `jsonl`／`<Space`／`Margin`／`fileName` 均 0，仅 ALTO `page_size`（21）与 `HPOS`（6） | 仅部分落地（只改 ALTO 尺寸／坐标子项） | ①目录递归收 `.jsonl` 自吃 `rounds-compare.jsonl` 未改；②零坐标条件输出部分落地；③含空格整行未拆 `<String>`+`<Space>`；④margin/footnote 仍进 `<PrintSpace>`、`<fileName>` 指 JSON 问题未改 |
| C-06（`rounds check` 与契约四项失配） | `rounds.rs` 新增行 `languages`/`scripts`/`running_head`/`margin_headings`/`blank`/`text.trim` 均 0；`rounds-jsonl.md` diff 仅 §4/§5，未碰 §2/3 L23-25 | WIP 中未见针对该四项的实质修改 | 非 ok 轮必填 `languages`/`scripts`、`running_head` 类型、`margin_headings` 无校验、`text.trim()` 截尾四项对应代码与契约行均未变；`04`“属其写域”易误导为对方已改好 |
| C-07（LCS 线性空间） | WIP `rounds.rs` 全文 `Vec<Vec<u32>>` 出现 0 次（HEAD 为全二维矩阵） | 已在 WIP 落地矩阵结构改动，未提交 | 二维矩阵已移除，方向一致；是否达线性空间及结果正确性交算法代理 |
| C-08（FB2 前言路径） | `fb2.rs` +90 行、`ru-paragraphs.jsonl` +4 行路径修改、未跟踪 ADR-0170、`cli.rs` 含 `CheckWhat::Fb2`（`:163,181,195`） | 已在 WIP 落地，未提交 | `j1-j3-status-and-fb2-fix.md` 揭示历史根因：ADR-0168 补遗发现 `00_Foreword.md` 路径错位时误当孤儿 `git rm` 删掉，未修生成器 `foreword_path()`，导致生成器一直往已删子目录写、`fb2 render --check` 纯 HEAD 恒红 |
| C-10（D-20 撤销与 L1 重做） | 未跟踪 `results/2026-12-30-d20-supersede-l1-reopen.md`（4,250 B）撤销卷四 p.261 全卷 `not_applicable`；WIP `tasks.md` L1 标“重开”、L2–L4“待执行”；`en/` 未改 | 与 `04` 描述一致（文档与重开状态已落 WIP，L1 实质重做未做） | `04` 未假称完成，如实写明 L1 重做未开始 |
| C-14（unwrap 治理） | `content.rs` 33 行 diff 全部是表格 `status="pending"` 时允许缺省 `render_locator` 的校验与测试，删除 `unwrap` 行数为 0；`sep-core` 源码零修改 | 未落地，且 `04` 标签自相矛盾 | 三重错位：①原 C-14 主体是 `sep-core` 约 **846** 处 unwrap（`thorndike-core` 仅 10 处），`04` 缩成 `content.rs`；②WIP 改的是 `render_locator` 非 unwrap；③`AGENTS.md:52`/`implementation-log.md:102` 写“后置”、`04` 写“由并发处置”、`05:38` 把 `content.rs` 同时挂 C-10 与 C-14 |
| D-06（ADR-0159 同步） | `spec.md`（+6）、`tasks.md`（+10）、`plan.md`（+6）、`ren-wu-shu-001.md`（仅 +1）有 diff，但改的是 rev 12 L1 重开/节点 20、ADR-0149 三读链、J1–J3 改判；ADR-0159 废止的 OCR1/OCR2 成对条款原文仍在 | “已在工作树同步”不成立：连 WIP 都没修完 | `spec.md:5`、`:209`（§0a 硬规则）与 `ren-wu-shu-001.md:7`、`:68`（R-17）、`:189` 仍保留成对调用；仅 `spec.md:49` 的 D-14 表格行有“已被 ADR-0159 取代”注且不在本次 diff 中（origin/main 早就有） |

补充交叉发现：
- **origin/main 与 WIP 进度数字差**：干净快照 `origin/main` 的 `specs/001/spec.md` 与 `tasks.md` 仍写“已完成 24”“L1 完成（D-20）”“J1–J3 完成”；改判为“完成 20、L1 重开、J1–J3 部分完成”全部只在本地 WIP，`origin/main` 上看不到。
- **V1.2 共识口径冲突**：同工作区 ADR-0169 追加段写 `consensus_pages` 由 0 → **2**（scan 60、61 真共识），而 `results/2026-12-30-v12-batch-a-void-and-redo.md:54` 与 WIP `spec.md` rev 12 写 `consensus_pages: 7`（7/7）。细读后者 §2 步骤 4–5：在 `rounds compare` **之前**已先跑 `apply_v12_rulings.py` 施加 7 处裁定清单替换并做形态归一，且 §6 自述“C 组比较与 D 组裁定仍待执行”。即“7/7”是先施裁定后的结果，与未施裁定的独立盲读共识（2/7）不是同一口径（见 NC-05）。


### A.4 `theme-audit-2026-12-06.md` 关键假设与对照结论今日重审

来源：`SEP-CN/specs/072-zola-site/results/theme-audit-2026-12-06.md`（185 行）。核对 Zola 0.23.6 源码、当前主题 `theme.toml`/`zola.toml`/`templates/`、`themes-src/` 主流主题克隆与线上页面。

#### A.4.1 第 1 节“关键假设实证”8 项逐条重审（原表完整保留）

| 原假设与出处 | 原结论摘录（2026-12-06） | 今天复核结论 | 证据（源码行号或线上实测） | 影响 |
| --- | --- | --- | --- | --- |
| `theme.toml [extra]` 与站点 `[extra]` 递归合并，站点优先（L21） | 成立；`add_theme_extra` 逐键 merge，站点可覆盖主题默认 | **成立（至今仍成立）** | Zola 0.23.6 `components/config/src/config/mod.rs:308` `add_theme_extra` 仍在，单测 `can_merge_with_theme_data_and_preserve_config_value`（`:661`）仍在。注意当前主题把默认值同时维护在 `theme.toml [extra.sep]`（25 个键）与 `templates/partials/sep-defaults.html` 两处，由 `theme-contract` E04 等门禁强制同步 | 引擎机制可靠；但“默认值单点”实际上已变成“双处声明＋机检同步” |
| `compile_sass = false` 无副作用（L22）：主题 Sass 始终编译，站点 Sass 需开关；本主题无 sass | 无副作用，保持 false | **成立（源码逐行证实）** | Zola `components/site/src/lib.rs` `build()`：`if theme_path.join("sass").exists() { sass::compile_sass(&theme_path, ...) }` **不受 `compile_sass` 开关门控**；站点部分才包在 `if self.config.compile_sass` 里。主题 `zola.toml:5` `compile_sass=false`，主题仓无 `.scss` | 12-06 这条源码级判断今天完全准确 |
| feed 数量与 self 链接（L23）：多语言须逐语言开 feed；本站 `generate_feeds=false` 属有意关闭（阅读站不提供订阅） | 实证部分（顶层 true 只出根 feed、逐语言开再出 `en/atom.xml`）成立；“本站有意关闭、不提供订阅”今天已被推翻 | **部分成立＋定位已被后续推翻** | Zola `queue.rs` 除 `for (lang, lang_config) in &site.config.languages` 检查 `lang_config.generate_feeds` 生成语言 feed（`:228`）外，`:104` 还有 `if section.meta.generate_feeds` 的**分区级 feed**（12-06 未列入模型）。生产壳仓 `zola.toml:10-15` 现在 `generate_feeds = true`、`feed_limit = 50` 且 `[languages.zh]`/`[languages.en]` 均 `generate_feeds = true`，注释写明“卷分区各自产出 feed（specs/086 T-13）”；线上 `https://taophilosophy.github.io/atom.xml` 与 `/a/atom.xml` 实测均 **200**。主题也新增了 `templates/atom.xml` 覆盖与 `base.html:66` 分区 feed 自动发现 | 生产阅读站已实际提供 Atom 订阅（站点＋语言＋分区三级），12-06“阅读站不提供 feed”定位已过时；主题演示 `zola.toml:10` 注释仍写“阅读站不提供 feed”属注释过时（演示自身关闭 feed 有效，`/zola-sep/atom.xml` 实测 404） |
| 图片懒加载 `lazy_async_image = true`（L24） | 原生能力生效 | **成立** | Zola `components/config/src/config/markup.rs:163` 存在 `lazy_async_image`（默认 false）；主题 `zola.toml:28` 与壳仓 `zola.toml:48` 均 `true` | 仍有效 |
| 资源缓存指纹 `cachebust=true`（L25）；以及 §6（L111）“SRI 未加 integrity” | 全部 CSS/JS/MathJax/littlefoot 加指纹；SRI 暂不采纳（同源可省） | **cachebust 成立；SRI“暂不采纳”已被后续推翻（现在默认开）** | 当前模板 `head-assets.html:52-60`、`scripts.html:10-11`、`head.html:52-53` 等仍带 `cachebust=true`；线上演示 HTML 实测 `css/fonts.css?h=515538…` 等指纹齐全。同时 `theme.toml` 有 `integrity = true` 默认，线上标签实测带 `integrity="sha384-…"`（用 `get_hash(path=..., sha_type=384, base64=true)` 计算） | 当年判断合理，后续版本已升级为“指纹＋SRI 双保险”，重审时应以现行默认 `integrity=true` 为准 |
| 404 只产根 `404.html`（L26） | `Job::NotFound` 全站一次，双语静态列出 | **成立（当前仍单 404，且保留双语与新增搜索入口）** | Zola `queue.rs:153` 只构造单个 `Job::NotFound`，`:527-529` `render_404` 输出固定路径 `PathBuf::from("404.html")`。线上 `/zola-sep/404.html` 实测同时含“页面不存在”和“Page not found”（各 1 次），并含 T-20 新增的搜索按钮与 `sep-sr-only` H1 | 平台约束判断准确，模板演化兼容 |
| `load_data` 读站点根文件（L27）：首查 `$base_directory + $path`；缓存按 mtime；tabi 等用 `i18n/...` 回退主题目录 | 成立 | **核心机制成立；搜索路径清单需补全，主题 `i18n/` 位置已被后续改到 `static/sep-i18n/`** | Zola `components/templates/src/helpers.rs:17-49` `search_for_file`（供 `load_data` 等调用）顺序为：① `base_path/<path>`（站点根）→ ② `base_path/static` → ③ `base_path/content` → ④ 输出目录 → ⑤ `themes/<theme>/static`；首查不通过时才依次查后 4 处。第 5 路只搜主题 `static/`，**不直接搜主题根 `i18n/`**。本地 `themes-src/tabi/templates/base.html:5,7` 证实 tabi 是靠显式第二条 `load_data(path="themes/tabi/i18n/" ~ lang ~ ".toml", required=false)` 回退，而不是靠 Zola 自动搜主题 `i18n/` | 当年 tabi 回退机制描述基本对（显式回退路径），但若只写 `load_data("i18n/zh.toml")` 期待 Zola 自动回退主题 `i18n/` 是找不到的；当前主题把词典放 `static/sep-i18n/` 正好命中第 5 路，设计自洽（12-25 审计把 5 路搜索顺序记对了） |
| `get_url(path='/', lang=…)` 回当前语言首页（L28） | 成立，替代全局 `base_url` | **成立** | 当前 `templates/partials/header.html:18` 品牌链接正是 `get_url(path='/', lang=html_lang, trailing_slash=true)` | 持续有效 |

#### A.4.2 第 2–7 节实现点与“15 主流主题对照”重审（A.4.2 全 11 行覆盖）

| 原条目（出处） | 12-06 原结论 | 今天复核结论 | 证据与影响 |
| --- | --- | --- | --- |
| #5 主题默认配置（L40） | `theme.toml` 仅保留 `outline` 默认 | 已被后续推翻 | 现 `theme.toml [extra.sep]` 有 **25 个键**＋`i18n`/`site` 两个子表；默认值与 `sep-defaults.html` 双处并存，由 `theme-contract` E04/E06/E07 门禁锁同步（QA M09 实证） |
| #6 站点身份（L41、L64-66） | 从 `zola.toml` 迁到 `sep-site.toml`＋`load_data` 是最佳实践 | 已被后续 2.2 版本反转 | `base.html:213-219` 注释“2.2 起统一配置”，主配置回到 `zola.toml [extra.sep.site]`；`sep-site.toml`（1.x）与 `site.toml`（2.x）仅作 `legacy_site` 回退 |
| #7 界面文案（L42、L67-69） | `i18n/{zh,en}.toml`＋`load_data`，`trans()` 清零 | 机制成立，但词典路径改到 `static/sep-i18n/` 并分层 | `templates/` 中 `git grep "trans("` 为 0；`base.html:173-192` 从 `sep-i18n/en.toml`→默认语言→`html_lang`→预设目录用 `load_data(required=false)` 叠加加载，物理位置在 `static/sep-i18n/` |
| #8/#9 导航与侧栏（L43-44） | Tera 组件＋数据文件，`get_section` 递归 | 部分演进 | 侧栏主路径改为 TOC JSON 契约驱动（`sidebar.html:54-75` 加载 `toc.doc.*`/`toc.*`/`sidebar.*`），`sidebar_source` 与 section 树作回退；组件化保留 |
| #12/#13/#14 Pagefind／MathJax／littlefoot | 保留自定义（中文分词、数学、渐进增强） | 方案沿用成立，性能数字已过时 | 壳 `build_search_index=false`，构建后跑 Pagefind。早期“2,458 页／104.7–191.9s”已过时：12-25 安全审计实测 4,864 页未压缩索引超 300s（超时放宽 600s），现全站约 7,396 页 HTML，CI 预算压力更大 |
| #15 双语 404（L50） | 静态列 zh/en，不用 JS 嗅探 | 成立 | 线上 `/zola-sep/404.html` 双语文案均在，无脚本语言嗅探 |
| #19 短代码（L54、L105） | 无 `templates/shortcodes`，全用 Tera 组件 | 成立 | `templates/` 仅 `components`、`internal`、`partials`、`presets/sep-cn` 四个子目录（Zola 0.23 已以组件取代旧 shortcode 体系） |
| #23 URL 别名（L58、L114） | Zola `aliases`；别名页 SEO 需治理 | 成立且被 3.0 补强 | 别名模板含 `noindex, follow` 与 `canonical`；线上 `/zh/a/abduction/` 实测 200 且含二者 |
| #24 构建器（L59） | Rust 构建器纯内容职责、不注入身份 | 已被后续演进调整 | `sepctl-site` 仍生成 front matter、`[extra.version]`、`.en.md` 与 `/zh/` 别名脚手架（`rules/05/site.md:5`）；身份主入口回 `zola.toml [extra.sep.site]`，边界比 12-06 宽 |
| #25 CI（L60、L77-78） | `taiki-e/install-action`＋全 action SHA 钉版 | 成立 | `site-build/action.yml` 用 `taiki-e/install-action@501bf3595…`（全长 SHA）；四仓 `sha_pinning_required=true` |
| §7.1–7.2 15 主题对照（L117-185） | 15 样本支持 `load_data` i18n、静态 404、cachebust；SRI 主用于 CDN、同源可省 | 样本源码摘录可信；SRI“同源可省”已被主题自身放弃；细读覆盖 12 个 | 本地 `themes-src/` 实测 tabi 显式 `load_data` 回退、anemone `compile_sass=false`、adidoks `compile_sass=true` 均属实；但主题现已默认 `integrity=true` 全站 SRI。L119 列名共 15 个，§7 表与 §7.1 细读只覆盖 12 个（hermit_zola、kita、papaya 等未逐一细读） |

### A.5 12-12 审计包、五份安全审计与 079 通用化复核

#### A.5.1 `zola-sep/docs/2026-12-12-audit/`（PRD／TASKS／ARCH／PLAN／QA-round1）

| QA-round1 条目／文档项 | 复核结论 | 证据与现状 |
| --- | --- | --- |
| MAJ-1：`theme-contract` 4 旗标被丢弃 | 已真实修复（非纸面销项） | `sepctl/src/main.rs:728-740` 把 `theme`/`templates`/`readme` 封装 `cmd::theme::Overrides` 传给 `cmd/theme.rs:45` 调 `check_paths`；`--allowlist` 已从结构体移除（`main.rs:231-244`），不再“接受但丢弃” |
| MAJ-2：`browser --build` 不跑／缺 pagefind 仍 exit 0 | 已真实修复 | `cmd/browser.rs:527-558` 显式检查 `pagefind` 在 PATH，对被服务目录运行 `pagefind --site ...` 并断言 `pagefind/pagefind.js` 产物存在 |
| MIN-1（缺文件报空串哈希 `e3b0c442`） | 已真实修复 | `sepctl-core/src/lock.rs` 现报“缺文件”（注释保留历史问题说明） |
| MIN-2（非法 `--fail-on` 静默当 serious） | 已真实修复 | `cmd/browser.rs:261-267` 对非 `critical/serious/moderate/any` 值直接报错返回（注释引当年 `--fail-on critcal` 案例） |
| MIN-4（Chrome ExitStatus(21) 无重试且 exit 1 混淆门禁红） | 已真实修复 | `sepctl-browser/src/lib.rs:505` 加“启动失败重试一次”，仍失败按 exit 4（Internal）上报 |
| 遗留未闭环与文档状态 | 部分仍在／归档隔离有效 | `links` 抓取与 `reuse` 仍未实现（exit 4）；MIN-6 计数注释漂移在 `gates.toml:13`（20 vs 21）重演。目录 7 文件（PRD、TASKS T01–T20、ARCH、PLAN、QA-round1〔基线 `a1c3feb`，12-13 变异测试〕＋2 mermaid）已盘点；`TASKS.md` 保留实施期旧数字（18 stub、门数 14→15 等）属历史任务书，`docs/README.md` 已标归档并指向 `content/docs/` |

#### A.5.2 五份安全审计逐一重审（五份全收录）

| 文件 | 原报告主要结论与声称已修项 | 本次复核结论与证据 | 残余／变化 |
| --- | --- | --- | --- |
| `SECURITY-AUDIT-2026-12-08.md` | 0 高危、2 中危（F-1 Vercel 安装链无校验、F-2 CSP 与 GA 冲突）、8 低危；§8 称 F-1～F-13 全批准落地（`799eb71` 等） | 这批修复针对 `scripts/vercel-install.mjs`、`vercel-build.mjs`、`vercel.json`、Python `check-site.py` 等——当前 `e65d68d` 已全部不存在（去 Node/Rust 迁移删除），F-1/F-3/F-4 属“载体删除而失效”，不能拿当年 SHA 当现行防线。仍存活防线成立：F-2 自托管分析脚本 `analytics.html` 带 cachebust；SEC-01 URL 控制字符拒绝在 `sidebar-data.html` `sep.sidebar_href` 仍存在；F-6 第三方锁演化为 `THIRD-PARTY.lock`＋`sepctl lock`（21 门第 8 条） | 已由 `docs/README.md` 标历史归档；引用“全部已修”须注意技术栈已换两轮 |
| `SECURITY-AUDIT-2026-12-09.md` | 修 SEC-01 URL 控制字符、SEC-02 Pagefind 同源 TOFU、SEC-03 构建器路径越界、SEC-04 medium-zoom 入锁、SEC-05 `--locked`、SEC-06 checkout 持久化凭据；当时声明未提交未推送 | 当前 main 均在：① `site-build/action.yml` 下载 Pagefind 用硬编码 `PAGEFIND_SHA256`（`20a992fd…`）`sha256sum -c`，`vendor-pins` 门校验 `pages.yml`/`gates.yml` 哈希一致；② 壳 `deploy.yml`/`quality.yml` checkout 均 `persist-credentials: false`；③ `sepctl` 工具链构建普遍 `--locked`；④ “未提交未推送”是写作时点状态，后续已入 main | SEC-02 已闭环；`PAGEFIND_SHA256` 经 env 传参，未来改下载源/哈希须靠 `vendor-pins` 同步 |
| `SECURITY-AUDIT-2026-12-23.md` | 修 SEC-23-01～08（pins 同仓 `@v2` 标签例外、deploy-pages 输入上限与 theme-path 校验、quality 加 `--check`、poll-upstream 参数校验、壳 SECURITY.md 布局、dependabot.yml、docs 归档标识、`$` 转义与未引用脚注清理） | 抽查均在 main：`deploy-pages.yml` theme-path 拒绝空/绝对/`..`/反斜杠；壳 `quality.yml` `args: --minify --check`；壳有 `.github/dependabot.yml`；`docs/README.md` 归档说明在位；`head-assets.html` SRI 与 math 处理多轮演化 | 同仓 `@v3` 不钉 SHA 例外因 `v3` 停留旧提交而风险放大（NC-02） |
| `SECURITY-AUDIT-2026-12-24.md` | SEC-084-01～07（`gitbook.rs` 路径越界、`gates.yml` shell 插值注入、choco unzip、percent-decode 反斜杠/盘符绕过、TOML 转义、server 盘符前缀、JUnit XML 转义）在 `01fee60` 修复，称 303 tests 过 | 抽查代码仍在 main：`gitbook.rs` 拒反斜杠/控制字符/绝对路径/`..`；`audit.rs` 引入 `safe_relative_path`/`contained_existing_file`/`percent_decode`；`gates.yml` 走 `sepctl gates` 而非拼接 `matrix.run`（可复用 workflow 运行数 0）；未见回潮 | `gitbook.rs` 持续存在证明 079 §0.1“不做 GitBook 导入”后被扩展/推翻（A.5.3） |
| `SECURITY-AUDIT-2026-12-25.md` | SEC-085-01～19（含 3 high：TOC/metrics 公开、质量与部署链游离、预热缺陷）与线上核验值 | 线上 `/metrics.json`、`/toc.doc.a.zh.json` 均 404（085-01 生效）；壳 deploy `quality_gate` 前置且 build 须 result success（085-02）；生产 `/a/abduction/` 含 `datePublished:"2011-03-09"` 与 `ScholarlyArticle`（085-03）；别名 `/zh/a/abduction/` 含 `noindex, follow`＋canonical（085-06）；CSS/JS 带 SRI（085-09）。两项当时“残余未改”**今日已修**：085-16（SEP-CN `AGENTS.md` 与 `rules/05/site.md` 已写 6h 轮询 320 分钟窗口/`sepctl site build`/`quality_gate`）、085-17（`poll-upstream.sh` `ls-remote` 失败 exit 3 不输出 changed=false；`525474d` 又修分叉漏同步） | 线上核验高度可信；两项遗留已闭环但原报告未回填；085-12 ref 对齐在 push 成立，schedule sync 场景仍有 Deployment 偏差（C.5/NC-09） |

#### A.5.3 SEP-CN `specs/079-theme-generalization/` 声称验收项复核

| 079 验收项／契约 | 本次复核结论 | 证据与偏差说明 |
| --- | --- | --- |
| 去 Bun/Node（判据 6／`no-node.md`） | 成立（零回潮） | 按 `no-node.md` §3 正则 `git grep`（排除 `.md`/`docs`/`specs`/`tests`）两仓均 0；workflow 中 `setup-bun`/`setup-node` 0；无 `package.json`/`bun.lock`；浏览器 QA 走 Rust `sepctl browser`（壳 `quality.yml:129-135`）。runner 运行 JS action 属平台内部行为，不违契约 |
| TOC 契约 v1（`contracts/toc.md`） | 核心契约成立（主题消费端符合） | `sidebar.html:30-75` `doc_key` 正则与契约逐字一致（另加 `current_key != "_index"`）；优先级 `toc.doc.<key>.<lang>.json`→`toc.doc.<key>.json`→`toc.<lang>.json`→`toc.json`→`sidebar.<lang>.json`→`sidebar_source`（`:100` 非 data）→section 树；`groups.length > 0` 空则回退；生产方 `sepctl-site/src/toc.rs` |
| 预设隔离与目录位置（§0.2/§4） | 功能成立；物理位置改为 `templates/presets/sep-cn/` | 主题根无 `presets/`，实际在 `templates/presets/sep-cn/`（Tera 组件须在 `templates/` 下才能被主题包加载，后续位置合理而规格文字未更新）；`theme.toml:25` 默认 `preset = ""` |
| `preset=""` 零 SEP 标记（判据 1、5） | 成立（线上实测通过） | 线上 `/zola-sep/`、`/zola-sep/generic/`、`/zola-sep/manual/` 三页 HTML 中 `sep-entry-authors`、`sep-entry-pubinfo`、`ScholarlyArticle` 计数全为 **0** |
| Pages 演示三套 vs 五套（判据 7 vs §4/P3） | 满足判据 7 三路径 200；规格文本自相矛盾且 GitBook 立场后被推翻 | 线上 `/generic/`、`/manual/`、`/demo/` 均 200，`/handbook/` 实测 404（符合 §0.1 放弃 Handbook，非孤儿页）；artifact 顶层含 `demo`/`generic`/`manual`。规格“3 套”（L25/L33/L54）与“5 套”（L99/L104）未改齐；`gitbook.rs` 已实现导入器，说明“不做 GitBook”已被后续产品决策扩展 |
| 主题仓根目录与 `contracts/` | 需澄清：主题仓 `contracts/` 只有 DOM 钩子契约 | 主题 `contracts/` 唯一文件为 `contracts/hooks.md`（DOM 钩子契约 v2.0）；079 的 TOC/site/no-node 契约正本只在 SEP-CN `specs/079-theme-generalization/contracts/`——这是跨仓引用出错的根源 |

#### A.5.4 主题仓跨仓 `specs/` 引用与死引用分类

- 主题仓本身无 `specs/` 目录。扫描全部 tracked `.md` 与非 `.md` 文件（排除 `.gitignore` 忽略的 `reports/bayes-probe/staged-content/` 本地暂存副本），结论分三类：
  1. 指向 SEP-CN 且可解析的合理跨仓引用：`CONTRIBUTING.md` 与 `contracts/hooks.md` 的 `specs/079-theme-generalization/contracts/toc.md`（2 处，有“SEP-CN 仓”语境）、12-24 安全审计的 `specs/078-…`、`specs/084-…`（3 处，均已在文内说明 SEP-CN）。
  2. **真死路径**：`templates/components/sidebar-data.html:2` 注释写 `specs/079/contracts/toc.md`——简写目录 `specs/079/` 在主题仓和 SEP-CN 都不存在（全名为 `079-theme-generalization`），证明 `theme-contract`／`docs` 门不校验注释里的 `specs/` 路径。
  3. **跨仓简写引用**：`.md` 中 14 行裸 `specs/086`（`CHANGELOG.md`、`MIGRATION-3.2.md`、`content/docs/reference.md`，行内含 `T-13` 等任务号）与 `contracts/hooks.md:4` 的 `specs/081`，以及非 `.md` 源码/配置注释 **40 余处** `specs/086 T-xx`（`release.yml`、`theme.toml`、`templates/base.html` 等），均未写“SEP-CN 仓”前缀；另有归档的 `2026-12-12-audit` 自引 `specs/079`。
- 影响判断：没有发现会进入构建产物或破坏 HTML 链接检查的死链接，实际危害是溯源困难与模板注释错路径。建议统一写成“SEP-CN `specs/<完整目录名>`”（见 NC-12）。


## 二、(B) 整改 SHA 可达性核验

### B.0 核验规则与总判定

- 提取范围：从 `04-remediation-status.md` 与 `implementation-log.md` 提取全部 7–40 位十六进制 token（边界正则防截取长 SHA 前缀）共 **47 个唯一 token**；另从 083 的 `00`–`03`、`05` 分册补查 4 个 commit 短 SHA。
- 方法：每个 token 在四仓分别执行 `git cat-file -t` 与 `git merge-base --is-ancestor <sha> origin/main`（必须四仓交叉测，因主题 `ff82d6c`、壳 `5a93c8c` 等 SHA 出现在 Thorndike 审计文档里，单查主仓会误报不存在）；非本地对象或非 commit token 再用 GitHub API 按对应端点核验。
- **总判定**：两份核心文档引用的 **36 个 commit 对象 100% 存在（type=commit）且 100% 为各自所属仓 `origin/main` 的祖先**。各仓本地 `origin/main` 已与 GitHub API 远端 main SHA 逐一核对相等，等价于 **36/36 已全部推送到远端 main**；0 个仅在本地未推、0 个编造不存在。按仓分布：sep-cn 2 个、shell 7 个、thorndike 15 个、zola-sep 12 个。其余 11 个 token 为 ruleset ID（2 个）与 Actions run ID（9 个），另有 `9c61660f9` 为上游基线引用而非本次整改提交。
- 真正需要注意的两点（非 SHA 造假）：① C-15 的 `297cd95` 只含 5 行报告注记，试金石正文不入 Git；② `implementation-log.md:68` 把 run ID `52628447646` 当作“含新 layout 门的 GitHub CI”证据，API 证实它是 **OpenSSF Scorecard**（详见 B.2）。

### B.1 36 个 commit SHA 全量汇总表（36/36 全部为所属仓 `origin/main` 祖先）

| 短 SHA | 所属仓 | 完整 SHA | 是否所属仓 `origin/main` 祖先（commit 存在） |
| --- | --- | --- | --- |
| `00249f7` | shell | `00249f73c2ad848582983ded35fc1319a5af993e` | 是 |
| `0221f21b` | shell | `0221f21ba94496ef11300a31ba861a9687a16f60` | 是 |
| `0579baa` | zola-sep | `0579baa556313afec683f0b9f5cd2cf2b517ec8d` | 是 |
| `0629725` | shell | `06297252973d3d59564b6ac2a25ead444b35b169` | 是 |
| `16068c7` | zola-sep | `16068c7b08478a652f1f395848b3caf10273f04c` | 是 |
| `1a26895` | thorndike | `1a268955c48440a87232a98b4d6a1bd0296af743` | 是 |
| `1cb2385` | thorndike | `1cb238503ab2d639c921232d075829aac4911005` | 是 |
| `1f247d19` | shell | `1f247d193a12376cbc9cc29044450e979dc0d7df` | 是 |
| `209cab2` | thorndike | `209cab26f2924b2df76672f34bb1b622ac2a7600` | 是 |
| `23c683b` | thorndike | `23c683ba4f1baaed5db2653a0f57e56aa431ec13` | 是 |
| `25fc03a` | zola-sep | `25fc03a451b580340d141d7e394f39b674311938` | 是 |
| `297cd95` | thorndike | `297cd95ced73b00fc0d46dfa74bde42bf2d6b6a7` | 是 |
| `3a807a4` | zola-sep | `3a807a4582a23449fac5918630b8dc31521751dc` | 是 |
| `4c7fa13` | zola-sep | `4c7fa138248a98abf46985b6a529a701950855fe` | 是 |
| `5a93c8c` | shell | `5a93c8c02287197caed43317c74d348e70bd6cbc` | 是 |
| `5ce1f94` | thorndike | `5ce1f944cd856518eae8cf2d7944f47f46c2af80` | 是 |
| `64722bf` | thorndike | `64722bf5c6f9e4ef3f05ec215ecae552aa38e267` | 是 |
| `659273c` | zola-sep | `659273c77d9ccc6eb13c4c8011c0b715048c1cf0` | 是 |
| `6716930` | thorndike | `67169300fac0b87c9d41c4c4354956a74cbf91e9` | 是 |
| `6baa411` | zola-sep | `6baa4110d8edddcb5fb134a81c635fc4690a622a` | 是 |
| `72f0559` | thorndike | `72f0559e0b842c921c3219c05f0844e1453582b5` | 是 |
| `7572be0a` | sep-cn | `7572be0a7e3472b7e6615755faaa6bf07475aaa4` | 是 |
| `8161a48` | zola-sep | `8161a484715a23354b4a40059f83164cdecceb05` | 是 |
| `87aa212` | zola-sep | `87aa2122382941c3182171b74b881a3cb01ddda9` | 是 |
| `87d774b` | thorndike | `87d774b8a95b9492ea49cf9eacfde23b1d5dd67c` | 是 |
| `973b964` | thorndike | `973b964bd7d506a388f541df0b498211de06b48c` | 是 |
| `a95f558` | thorndike | `a95f558069caadb812eeaad11c3a694bd29dd48f` | 是 |
| `b7a43d1` | shell | `b7a43d1db191dda6d55c7b939ddaddc50b883462` | 是 |
| `bfe8726` | thorndike | `bfe8726f72d49ac4044626b25775504ca5293ed4` | 是 |
| `d8085db` | thorndike | `d8085db442a5759fbfd385290a3304733e7deeec` | 是 |
| `dc87c82` | thorndike | `dc87c825e81293b6da27caa0b13b4f80de9bd42b` | 是 |
| `e65d68d` | zola-sep | `e65d68da9660b37b62de982fc57ef5b7484ad295` | 是 |
| `e911392` | shell | `e9113926640eaf457d6698302a34cb4e1cd6e1da` | 是 |
| `eb41ca0c` | sep-cn | `eb41ca0c556c7ff0d7c3bdd1ee0e0904f4bae43b` | 是 |
| `fa12175` | zola-sep | `fa1217547b3c17a528b605fc6815d241a4dea078` | 是 |
| `ff82d6c` | zola-sep | `ff82d6cf2fe658bcdf90c56c5559dc0ab0ada94b` | 是 |

### B.2 非 commit 的十六进制 token 全表（含 ruleset ID 与误标 run ID）

以下 12 个非 commit token 均出自 `implementation-log.md`（`9c61660f9` 另见 01/02/03 分册）：

| 原文 token | 类型与 API 核验结果 |
| --- | --- |
| `30830961`／`30830967` | ruleset ID（非提交），API 核实存在且 active：`30830961` 为壳仓 `main-protection`（branch，deletion＋non_fast_forward）；`30830967` 为主题仓 `main-protection`（同规则） |
| `52610792405`／`52610793041` | run ID，均 success：壳仓 `quality` 与 `站点部署（Zola + sepctl site）`，head `00249f73c2`，event push |
| `52616843718`／`52617772783` | run ID，均 success：主题仓 `build`（push）与 `Pages`（workflow_run），head `87aa212238` |
| `52618919513`／`52618919577` | run ID，均 success：壳仓 `quality` 与 `站点部署`，head `b7a43d1db1`，event push |
| `52621284246`／`52662041142` | run ID，均 success：Thorndike `CI`，head 分别为 `209cab26f2` 与 `72f0559e0b` |
| `52628447646` | run ID，success：Thorndike **`OpenSSF Scorecard`**（不是 CI），head `1cb238503a`，event push（误标详见下段） |
| `9c61660f9` | 基线引用（非本次整改提交）：GitHub `/commits/9c61660f9` 解析为 `9c61660f9ef85793d0d4f24c644a20c53045f479`（消息含“073 E3 收口”）；`compare...main` 404、本地对象库未含，**不声称其在当前 SEP-CN main 可达链上** |
**Scorecard 误标专项说明（run `52628447646`）**：`implementation-log.md:68` 写“GitHub CI `52628447646`…（含新 layout 门）”。API 实测该 run 名称为 **`OpenSSF Scorecard`**（head_sha `1cb238503a`，event `push`，conclusion `success`），并非 CI workflow。`1cb2385` 提交本身确有 CI 绿记录（check-runs 中 `Rust quality, tests & coverage` 与 `Windows gnullvm` 为 success，layout 步骤在 CI 中也已实证 success，见 A.1 P-02），故属**引错 run 编号／张冠李戴**，不是“CI 未过却伪称通过”。修复方式是把 `implementation-log.md:68` 的引用改为 `1cb2385` 对应的 `CI` workflow run 或 commit check-runs URL（Thorndike 文档因并发 WIP 本轮不代改，随 NC-12 一并登记）。

### B.3 083 其他分册额外出现的 4 个 commit 短 SHA

另从 083 的 00/01/02/03/05 分册补查 4 个 7–10 位 commit 短 SHA，全部 type=commit 且为各自仓 `origin/main` 祖先（出处 01/02/03 分册）：`1359f015`（sep-cn `1359f015f6b1aae8a17f1e71ce9d94fd058900c5`）、`1b60b2fd`（zola-sep `1b60b2fd46f8c01c9740668f09e5c59512510756`）、`6b9da42`（thorndike `6b9da429682a97cd3f33f39cce3632afc0fd8579`）、`6bff9591`（shell `6bff9591cfb8d3bc6e81b8fe531f9747d56b1739`）。


## 三、(C) GitHub 平台治理、告警、dismiss、CI 与部署矩阵

### C.1 仓库基础设置、安全功能与 Actions 权限矩阵（含时点二变更标注）

| 配置项 | `zola-sep`（主题） | `SEP-CN` | `thorndike-history-of-magic`（主书） | `taophilosophy.github.io`（壳站） |
| --- | --- | --- | --- | --- |
| 默认分支／时点一 HEAD | `main`／`e65d68da` | `main`／`1258da7a` | `main`／`781ef879` | `main`／`0221f21b` |
| 可见性／归档／自动合并／合并删分支 | public／否／false／true | public／否／false／true | public／否／false／true | public／否／false／true |
| Pages | `has_pages=true`，`build_type=workflow` | 无 Pages | 无 Pages | `has_pages=true`，`build_type=workflow` |
| `secret_scanning` | enabled | enabled | enabled | enabled |
| `secret_scanning_push_protection` | enabled | 时点一 **disabled** → **时点二已改为 `enabled`（已修复（平台侧））** | enabled | enabled |
| `non_provider_patterns`／`validity_checks` | disabled／disabled（四仓相同） | disabled／disabled | disabled／disabled | disabled／disabled |
| `dependabot_security_updates` | enabled | enabled | enabled | enabled |
| Actions `default_workflow_permissions`／`can_approve_pull_request_reviews` | `read`／`false`（四仓相同） | `read`／`false` | `read`／`false` | `read`／`false` |
| `allowed_actions`／`sha_pinning_required`／`github_owned_allowed` | `selected`／**true**／`true`（四仓相同） | `selected`／**true**／`true` | `selected`／**true**／`true` | `selected`／**true**／`true` |
| `patterns_allowed`（第三方非 GitHub 自有 action 模式） | `taiki-e/install-action@*`、`dtolnay/rust-toolchain@*`、`Swatinem/rust-cache@*` | 16 条模式（`actions/*`、`github/codeql-action@*` 及重复的 `github/codeql-action/*@*`、`dtolnay/rust-toolchain@*`、`lychee`、`scorecard`、`setup-bun`、`install-action` 等） | `Swatinem/rust-cache@*`、`dtolnay`、`lychee`、`scorecard`、`setup-bun`（与 `implementation-log:42` 逐字一致） | `taiki-e/install-action@*`、`dtolnay`、`Swatinem/rust-cache@*` |
平台治理对照结论：083 声称的 P-03 权限收紧与 S-07 两站点仓 push protection 与平台 API 完全一致；`selected`＋`github_owned_allowed=true`＋`sha_pinning_required=true` 双层配合有效（抽查 `uses:` 均为 40 位 SHA）。时点一 SEP-CN 在 push protection 与 ruleset 上明显弱于另外三仓，时点二两项均已补齐到与另外三仓相同的“deletion＋non_fast_forward、无 required checks”口径。

### C.2 Rulesets 矩阵与分支／标签保护现状（时点二已更新）

| 仓库／ruleset | ID | enforcement | target 条件 | 规则明细与 PR／required checks |
| --- | --- | --- | --- | --- |
| `zola-sep` branch `main-protection` | `30830967` | active | branch `~DEFAULT_BRANCH` | 仅 `deletion`＋`non_fast_forward`；bypass `[]`；无 required checks／不强制 PR |
| `zola-sep` tag `semver-tag-protection`（时点二新增） | **`30870399`** | active | tag `refs/tags/v*.*.*`（不匹配浮动 `v3`） | 仅 `deletion`＋`non_fast_forward`；bypass `[]`；不挡新建版本 tag（已修复平台侧 tag 防删/防强推缺口） |
| `SEP-CN` branch `main-protection`（时点二新增） | 时点一为无（`[]`）→ 时点二 **`30870394`** | active | branch `~DEFAULT_BRANCH` | 仅 `deletion`＋`non_fast_forward`；bypass `[]`；无 required checks／不强制 PR（平台侧分支保护缺口已修复（平台侧），但 CI 红灯直推 main 仍不拦截） |
| `thorndike-history-of-magic` branch `main` | `30306175` | active | branch `~DEFAULT_BRANCH` | 仅 `deletion`＋`non_fast_forward`；bypass `[]`；无 required checks（与 `AGENTS.md:52` 一致，P-04 撤回属实） |
| `taophilosophy.github.io` branch `main-protection` | `30830961` | active | branch `~DEFAULT_BRANCH` | 仅 `deletion`＋`non_fast_forward`；bypass `[]`；无 required checks |
结论：四仓均**无 `required_status_checks`**、均**不强制 PR**，这是所有者直推工作流的有意选择（主仓曾因此撤回 required checks），技术上自洽；直接后果是 CI 红灯不能阻止直推进入 main（SEP-CN 12 次红、主题 6 次红落 main 即由此发生）。时点二新增的 tag ruleset `30870399` 只约束 `v*.*.*` 的删除与非快进更新，不移走也锁不住浮动 `v3`，不解决 `@v3` 内容陈旧问题。

### C.3 安全告警矩阵与 dismiss 论证复核

#### C.3.1 open 告警汇总（时点一 API 实测）

| 告警类型 | `zola-sep` | `SEP-CN` | `thorndike` | 壳仓 |
| --- | --- | --- | --- | --- |
| open code-scanning | **5 条**（#16–20，main HEAD `e65d68d`） | **1 条**（#879，main HEAD `1258da7`） | **0 条** | **0 条** |
| open Dependabot／secret-scanning | 0／`[]`（API 200，非权限 403） | 0／`[]`（API 200） | 0／`[]` | 0／`[]` |

| 仓 | 编号 | rule id | 严重度 | 当前 main 位置 | 消息摘要（均创建于 2026-12-29T20:46–20:47Z，#879 为 12-30T02:33:58Z） |
| --- | --- | --- | --- | --- | --- |
| `zola-sep` | #20 | `githubactions:S7631`（SonarCloud） | high／warning | `.github/workflows/pages.yml:45` | untrusted code from fork 提示 |
| `zola-sep` | #19 | `actions/untrusted-checkout/medium` | medium／warning | `.github/workflows/pages.yml:44` | 非特权 workflow 检出不可信 PR 提示 |
| `zola-sep` | #18 | `actions/untrusted-checkout/medium` | medium／warning | `.github/workflows/deploy-pages.yml:179` | `ref` 取 sync sha 回退 `github.sha` 的检出提示 |
| `zola-sep` | #17 | `actions/cache-poisoning/poisonable-step` | high／error | `.github/workflows/pages.yml:65` | `workflow_run.head_sha` 构建并写缓存投毒面 |
| `zola-sep` | #16 | `actions/cache-poisoning/poisonable-step` | high／error | `.github/actions/site-build/action.yml:72` | 复合 action 内 `Swatinem/rust-cache` 写共享缓存 |
| `SEP-CN` | #879 | `js/file-system-race` | high／warning | `specs/073-residual-consolidation/bin/p16_gen_manifests.js:130` | 检查与使用间 TOCTOU 竞态（12-30 新建告警） |
对主题 5 条 open 告警的独立技术判断：
1. **接近静态误报的部分**：`pages.yml` 的 `workflow_run` 限定 `workflows:["build"]`、`branches:[main]` 且 `if` 要求 success＋push（`:35-37`），此时 head_sha 是推入 main 的提交；`build` job 仅 `contents:read`/`pages:read`，`deploy` job 才拿 `pages:write`＋`id-token:write` 且只跑 `deploy-pages` 不执行被构建代码（Pages artifact 双 job 隔离），故 `#19/#20`“部署上下文执行不可信代码”不成立。
2. **真实缝隙**：`pages.yml` 仍允许 `workflow_dispatch` 且 `if` 放行任意 ref，checkout 用 `github.sha`、调 `site-build` 未传 `cache-enabled`（默认 **`"true"`**）会写共享 Rust 缓存；壳 `deploy.yml` build 亦未传（`525474d` 只收紧 `quality.yml`，未改 `site-build` 默认值或 `deploy.yml` build），故 `05-regression-guard.md:25` 的通用化表述不成立。外部 fork 无权限 upstream dispatch，实际风险中低，但缓解声明不完整。
3. `deploy-pages.yml` #18：PR 调用且 `sync-submodules:false` 时 ref 回退 `github.sha`，build 无写权限/secret 且该 workflow 运行数 `total_count=0`。
4. 结论：5 条不等于正被利用的高危漏洞，但挂在 main HEAD 未关闭；083 S-07 只处理壳仓 4 条就写“两站点仓”结论，读者易误以为两站点仓 open 告警都清零。

#### C.3.2 已 dismiss 告警抽查与历史口径

- **壳仓 dismiss 的 4 条（#268、#271、#272 `cache-poisoning/poisonable-step` high，`quality.yml:99/137/114`；#270 `untrusted-checkout/medium`，`:79`）**：均于 `2026-12-29T22:49:36Z`–`22:50:25Z` 由 `ykla` 以 `won't fix` dismiss，评论全文已核对。**裁定：在 `quality.yml` 当前文本下成立，未误关真实高危 RCE**：白名单只收 40 hex（`:64-77`）、`persist-credentials:false`（`:97`）、`permissions: contents: read`（`:37`）、无 `secrets`、失败仅 `upload-artifact`（runtime token）、无 `pull_request_target`。边界注记：① 时点一 `cache-enabled: ${{ github.event_name == 'push' }}` 在 `workflow_call` 取调用方事件名（`deploy.yml` schedule 调用 false、push 调用 true 且 ref 为 main 提交）；时点二 `525474d` 收紧为再加 `github.ref == 'refs/heads/main'`。② CI 无自动门禁阻止未来改回非 push 缓存或新增写权限/secret，仅靠评论回归条件提醒。
- **SEP-CN 历史 dismiss**：open 少依赖历史人工接受风险——最近 20 条 dismiss 中大量 `py/partial-ssrf` critical 与 `py/path-injection` high 于 `2026-11-28` 以 `won't fix` 关闭（理由“本地 CLI 按操作者 URL/路径工作、非服务暴露”），另有 `py/clear-text-storage-sensitive-data` 标 `false positive`（称已经 `_redact()` 脱敏）。若未来相关脚本进 CI 处理不可信输入须重评；当前 open 的 #879 是 12-30 新 JS 告警，不在历史 dismiss 内。

#### C.3.3 Dependabot 配置与“能报但自动 PR 修不了”机制

- 时点一四仓 open Dependabot 告警全为 **0**。各仓 `dependabot.yml` 覆盖：`zola-sep` 为 github-actions `/`＋cargo `/tools`（`/tools/Cargo.lock` 被覆盖，根无 Cargo.toml）；壳仓仅 github-actions `/`（Rust 工具在子模块 `/tools` 由主题仓维护，与布局匹配）；Thorndike 为 cargo `/`＋github-actions `/`；SEP-CN 为 github-actions `/`＋cargo `/`。
- **SEP-CN 预防性盲区**：仓内除根 workspace 外还跟踪两个独立嵌套 Cargo 锁文件：`specs/068-duckdb-storage-eval/bin/sep-db-eval/Cargo.lock` 与 `specs/072-zola-site/bin/stager/Cargo.lock`（各配独立 `Cargo.toml`），均不在 cargo `directory: "/"` 内；无 npm 面（无 `package.json`/`bun.lock`）。
- **机制解释**：Dependabot **安全告警**由 dependency graph 扫描识别生成，范围大于 `dependabot.yml` 的 version-update `directory`；而**安全更新 PR** 只在配置了对应 ecosystem 且 `directory` 覆盖 manifest 目录时自动创建。因此上述嵌套 `Cargo.lock` 一旦出 CVE 可被告警但 `directory:"/"` 不会自动开修复 PR（即使 `dependabot_security_updates=enabled`），须手动升级或补配 directory。当前无 open 告警实例，属预防性配置缺口。


### C.4 最近的 CI 运行结论与失败根因矩阵

说明：`branch=main` 只匹配 `head_branch=main`；tag `v3.1.0` 的 Release run 不显示在 main 查询中属正常；`NO_RUNS_ON_MAIN` 指从未产生 `head_branch=main` 记录。C.4.1 与 C.4.2 合并下表（保留全部关键 workflow、失败 run ID 与根因判定）：

| 仓库 | workflow／触发方式 | 最近一次 main 运行（或运行记录状态） | 近期结论分布与失败根因／flaky 判定 |
| --- | --- | --- | --- |
| `zola-sep` | `build`（`ci.yml` push 主 CI） | success（`52654926331`，`e65d68d`） | 当前 HEAD 绿；近 7 天 28 success／**6 failure**（均 12-29 门禁红如 `root-dir` 拒 `rust-toolchain.toml` run `52630738836`、E17 漂移，由 `87aa212`/`0579baa` 修复，非 flaky，但红灯曾落 main） |
| `zola-sep` | `Pages`（`pages.yml` workflow_run） | success（`52655765883`，`e65d68d`） | build 绿后部署；近 7 天 27 success／3 skipped（skipped 为上游非 success 时 `if` 跳过，属 S-05 防护生效） |
| `zola-sep` | 周调度 `assets-pins`／`compat`／`pins`／`visual`；`CodeQL`；`Dependabot`；`Release` | 周调度四项全 success；CodeQL run `52654925509` success；Release main dispatch `51126544834` success，tag `v3.1.0` run `51829765118` success | 扫描成功不等于告警清零（仍 5 条 open）；12-26 后无新 tag，故 `v3` 停在 `cf981f8` |
| `zola-sep` | `deploy-pages.yml` 与 `gates.yml`（可复用） | 两者均 **NO_RUNS_ON_MAIN 且全部分支 `total_count=0`** | `build`（`ci.yml`）内部嵌入门禁矩阵跑门，独立可复用入口 `gates.yml` 与对外 `deploy-pages.yml` 从未被调用运行 |
| `SEP-CN` | 一致性门禁、`Rust 内核`、Markdown 格式、Scorecard、sonar、pins、`codeql.yml` | 时点一 HEAD `1258da7`（12-30T02:31:28Z）均 success（如 `52663498653`、`52663498707`） | HEAD 绿掩盖 `Rust 内核` 近 7 天 12 failure／4 success（见下段）；另有自定义 `codeql.yml`（id `433382124`）与 dynamic 默认设置（id `419201732`）双 CodeQL active 并存（近 7 天 success 13／cancelled 4 并发取消，#879 属 `codeql.yml`） |
| `SEP-CN` | 漂移巡检、`en-roundtrip`、lychee、Dependency Graph、其他 | 均 success（lychee 最近 main 为 dispatch `50889434758`）；`自动分配`／`导出 PDF`／`Release` 在 main `NO_RUNS_ON_MAIN`（触发范围所致，正常） | 本仓链接检查绿与 Thorndike `links.yml` 0 次运行勿混淆 |
| `thorndike` | `CI`、`CodeQL`、`OpenSSF Scorecard`、`Markdown 格式（只读）`、`Dependabot` | 时点一 HEAD `781ef87` 全部 success（`CI` run `52667846752` 含 layout/check repo/fmt/clippy/test/deny/coverage 全绿） | `CI` 近 100 run 窗口：success 20／cancelled 4／failure 1（唯一 failure `52490816603` 双腿 `Test` 同步红，指向确定代码/测试失败而非 flaky，后续已修） |
| `thorndike` | `链接检查（lychee）`（`links.yml`） | **`total_count=0`（建仓 0 次运行）** | 对应 P-01／NC-06：只有 schedule（每月 15 日）、dispatch、PR 三触发，无 push main，PR 也不强制 |
| 壳仓 | `站点部署（Zola + sepctl site）` | 最近一次 main 为 schedule run `52637389912`（触发 sha `5a93c8c`，内部 sync 推出并部署 `0221f21`） | 近 100 run 窗口：success 30／failure 3／cancelled 4；failure 之一 `52546587741` 挂在 `site-metrics` 体积预算导致 deploy skipped（线上停滞根因实证）；另 `52172898582` 与 quality 同源失败 |
| 壳仓 | `quality`（独立触发）、`pins`、`CodeQL`、`Dependabot` | 独立 quality 在 `5a93c8c` success（`52634731258`）；`0221f21` 由 deploy 内 `quality_gate / quality`（23:32–23:42 success）检查通过；其余均 success | sync 提交带 `[skip ci]` 故 `0221f21` 无独立 push quality run（有 `quality_gate` 兜底）；近 100 run 窗口独立 quality 20 success／2 cancelled／1 failure（`52172898389`） |
补充：SEP-CN `Rust 内核` 近 7 天 12 failure／4 success（均 main push）：`52610887069`（`7572be0a`）挂 `fmt`；`52572003407`（`d2657a97`）与 `52565799795`（`8261e1fa`）挂 `fmt`＋`build 测试`＋`coverage`——**系统性“本地未过 fmt/test 直推 main”，非偶发抖动**（同期其余 SEP-CN 工作流各 16 次全绿）。主题跳过的子 job 名显示字面量 matrix 表达式（纯展示问题）；Thorndike CodeQL 23 success／2 cancelled、Scorecard／Markdown 25/25 success（取消为连推并发）。

### C.5 线上部署、Deployment 记录与 `build-info.json` 三方比对（时点一）

| 站点 | 最新 GitHub Deployment | 线上 `build-info.json`（HTTP 200） | 远端 main 与子模块指针 | 三方核对结论 |
| --- | --- | --- | --- | --- |
| 生产站 `taophilosophy.github.io` | id `8945467058`，sha **`5a93c8c02287`**，created `2026-12-29T23:51:52Z` | `sha=0221f21ba944…`，`docs=7572be0a…`，`theme=8161a484…` | main `0221f21b`（提交 diff 仅改 `docs` 指针至 `7572be0a`）；主题子模块 `8161a48` | **内容层一致（线上就是 `0221f21`）**，但 GitHub Deployment 记录 sha 比实际部署 commit 落后 1 个 sync 提交 |
| 主题演示站 `/zola-sep/` | id `8947214674`，sha `e65d68da9660`，created `2026-12-30T01:36:27Z` | `sha=e65d68da9660…`，`ref=main`，`event=workflow_run` | 本仓 `e65d68d` | 三方完全一致 |
机制核实（run `52637389912` jobs 时间线）：`sync`（23:31:30–23:32:23 success）推出 `0221f21` 并输出 `head_sha=0221f21` → `quality_gate`（23:32:30–23:42:44 success）→ `build`（23:42:52–23:51:51 success，checkout 用 `needs.sync.outputs.head_sha || github.sha`，`build-info.json` 写 `0221f21`，S-02 检出对齐生效）→ `deploy`（23:51:59–23:52:07 success）。但 `actions/deploy-pages` 默认沿用 run 级 `GITHUB_SHA`（`5a93c8c`）登记 Deployment，只看 Deployments API 会误判线上版本（NC-09）。生产主题指针 `8161a48` 与 main `e65d68d` 差 1 提交，实测 diff 仅 `tests/deploy-smoke.toml` +7 行，不改模板/CSS/JS，运行资产等价。（`525474d` 在 summary/探针强化实际 SHA 校验，但 Deployment 记录机制未改为显式 deployment。）

### C.6 Pages 陈旧孤儿页面与 Zola 清理 output dir 实证

1. **Zola build 会清空 output dir**：`components/site/src/lib.rs` `pub fn build` 在 `BuildMode::Disk` 下调 `self.clean()` → `clean_site_output_folder`（`components/utils/src/fs.rs:216`）：`preserve_dotfiles_in_output=false`（默认，主题与壳均未改）时直接 `fs::remove_dir_all(output_path)`；为 true 也只保留根层点开头条目。例外只有 `zola serve` 增量模式，CI 跑的是 `zola build`。
2. **CI 双重保证**：GitHub Actions 全新 runner 干净 checkout（`public/` gitignored）；`sepctl site build` 后还有 `purge_build_only_assets`（`sitecmd.rs:237-249`）清 toc 数据并拒 symlink；壳 `deploy.yml` 另有“产物清洁断言”拦 `toc*.json`、`sidebar*.json`、`metrics.json`。
3. **线上 HTTP 实测与 artifact 反验**：

| 探测路径 | 生产站 | 演示站（`/zola-sep` 前缀） | 结论 |
| --- | --- | --- | --- |
| `/handbook/`、`/multi/`、`/gitbook/`、`/presets/` | 均 **404** | 均 **404** | 无陈旧孤儿页（Handbook 本就按 079 §0.1 放弃） |
| `/metrics.json`、`/toc.doc.a.zh.json` | 均 **404**（演示站不适用） | — | SEC-085-01 内部指标与构建期 TOC JSON 未公开 |
线上主题 artifact（`18200613528`）376 项仅含当前对应页面（`demo`/`generic`/`manual` 等）无历史残留目录，演示站根域非 `/zola-sep` 前缀路径也全 404。故“旧文件残留 `public/` 致已删页面继续 200”当前不存在；唯一“进入 `public/` 却在打包后弄丢”的是 `.well-known/`，根因是上传 action 默认排除点文件（第 0.3 节）。


## 四、(D) 新确认问题台账 NC-01～NC-15（含 2026-12-30 主代理处置状态更新）

原交叉复核严重度定义保留：High＝安全暴露面或导致错误安全决策/发布链失控；Medium＝状态声明失真、治理防线缺口或高概率失败；Low＝文档/注释/口径一致性瑕疵。下表在完整保留“编号、严重度、位置、证据、影响、修复建议”六要素之外增加“处置状态（截至本册汇编）”列，凡平台侧已补齐项统一标“已修复（平台侧）”。

| 编号 | 严重度 | 位置 | 证据（实测） | 影响 | 修复建议 | 处置状态（截至本册汇编） |
| --- | --- | --- | --- | --- | --- | --- |
| NC-01 | High（根因判错并固化进规范与 ADR） | 主题 `pages.yml:86`（原未开 `include-hidden-files`）；壳旧 `deploy.yml` 注释；Thorndike `05-regression-guard.md:22`、`implementation-log.md:88`、ADR-0172 | 线上 `/.well-known/security.txt` 曾 404；`upload-pages-artifact@v5` `action.yml:18/39` 默认 `include-hidden-files: false` 且 `tar --exclude=.[^/]*`；artifact `18200613528` 376 项中 0 个点开头条目；Zola WalkDir 完整复制点目录。唯一根因为打包排除点文件，非 Pages 限制、非缺 `.nojekyll` | RFC 9116 标准路径不可用；错误认知误导后续排障 | upload 开 `include-hidden-files: true` 并配点文件白名单（无需 `.nojekyll`），保留 `/security.txt` 副本；按第 0.3 节订正 Thorndike 三处文档与 ADR-0172 | 壳代码已修并推送 `525474d`；Pages run `52699535719` 正在部署验证，线上结果待主代理回填；Thorndike 文档作废已登记（并发 WIP 期间不代改） |
| NC-02 | High（S-05 未送达推荐入口 `@v3`） | 主题 tag `v3`（`cf981f8097…`）；`README.md:61,67`、`deployment.md:35,66,155`、`quickstart.md:60`、`sitecmd.rs` `site init` | `v3`=`v3.1.0`=`cf981f80` 落后 main **44 提交**，其 `deploy-pages.yml:118/191` 仍有 `reset --hard FETCH_HEAD` 与 `checkout --detach FETCH_HEAD`，`release.yml` 无祖先校验；文档与 `site init` 仍指引 `@v3`；`CHANGELOG` 停在 `[3.1.0]`，新特性堆 `[Unreleased]`；`pins.yml` 允许同仓 `@v3` 不钉 SHA | 外部按官方文档接入 `@v3` 仍运行旧 TOCTOU 与弱发布链 | 收口并发布 `v3.2.0`（整理 `CHANGELOG`、走硬化 `release.yml` 单调推进 `v3`）；发版前在 README/deployment/`site init` 提示 `@v3` 停留 3.1.0，示例优先给精确 tag 或 SHA | 版本 tag 防删/防强推缺口：已修复（平台侧）（已建 active tag ruleset `30870399`，仅作用 `refs/tags/v*.*.*` 的 deletion＋non_fast_forward；不匹配浮动 `v3`，不挡新建版本 tag）；`v3` 内容更新与 3.2.0 发版仍待办 |
| NC-03 | High（告警披露遗漏＋缓存默认值跨调用方缝隙） | 主题 `pages.yml`、`deploy-pages.yml`、`site-build/action.yml`（`cache-enabled` 默认 `"true"`）；壳 `deploy.yml` build；083 `04:44,46`、`05:25` | 时点一主题有 **5 条 open**（#16–20，3 high／2 medium 严重度口径见 C.3.1）挂在 `e65d68d`，083 只字未提；`site-build` 默认开缓存而主题 `pages.yml` 与壳 `deploy.yml` build 未显式传 `cache-enabled`，故“非 push 跳缓存”非普适成立 | 读者误以为站点 CodeQL 清零；新调用方或 dispatch 非 main ref 静默写共享缓存；照搬 dismiss 模板会误关真实缝隙 | 主题 5 条单独建台账逐条处置：`workflow_dispatch` 限 `github.ref=='refs/heads/main'`、`site-build` `cache-enabled` 默认改 `"false"` 并由受信调用方显式传 true；订正 `05:25` 泛化表述 | 未闭环（壳 `quality.yml` 缓存已在 `525474d` 限受信 main push，但 `site-build` 默认值与壳 `deploy.yml` build／主题 `pages.yml` 传参及主题 5 条告警处置仍待办） |
| NC-04 | Medium（台账漏真项、造虚项） | Thorndike `04-remediation-status.md` 第 1 节 D 组（L30–35） | `02-findings.md` 48 项中 D 组仅 D-01…D-08；`04` 漏 `D-02`（全文 0 命中）却列 `D-09｜信息项｜无动作`，另漏 P-07/P-08；D-02 在 `02:106` 是 S3 Medium（状态机四套并存、journal/tasks 空壳），`implementation-log:48` 证明未提交 | Medium 结构缺陷被虚构信息项顶替，按表销项必漏 D-02 | 删虚构 D-09、补 D-02 真实状态行、补列或注明 P-07/P-08 略，修正条目计数说明 | 未闭环（Thorndike 文档因并发 WIP 本轮不代改，已登记待修） |
| NC-05 | Medium（WIP 归属与完成度错标） | `04:20,28,32`、`05-regression-guard.md:36-39`、`AGENTS.md:52` vs 原工作区 WIP diff | ①D-06：OCR1/OCR2 成对条款在 `spec.md:5,209`、`ren-wu-shu-001.md:7,68,189` 未动却称“已在工作树同步”；②C-14：`content.rs` 33 行全改 `render_locator`、0 删 unwrap、`sep-core` 零改，且主体是 846 unwrap；③C-05/C-06 多项对应代码与契约行 0 diff；④WIP `consensus_pages: 7`（先施加 7 处裁定替换再比）与 ADR-0169 的 2（真盲读共识）混写 | 把“文件有别的 WIP 改动”误当“该审计项已修”，并发提交后缺陷原样进 main；7/7 高估盲读一致性 | 按真实 diff 改标签：C-14 未启动、D-06 未同步、C-05 仅部分子项、C-06 未见修改；分别标注“未施裁定盲读共识（2/7）”与“施裁定清单后结果（7/7）” | 未闭环（并发 WIP 未提交，且本轮不代改 Thorndike 文档；事实已在 A.3 钉死） |
| NC-06 | Medium（links CI 形同虚设） | Thorndike `.github/workflows/links.yml`；`04` P-01 | `links.yml/runs` `total_count=0`（0 次运行）；仅 schedule（每月 15 日 `00 18 15 * *`）、dispatch、PR 触发；open PR 0 且不强制 PR。存量 758 相对链接 0 断链属实，但新增 PR 档不拦直推 | 向 main 直推死链无任何 CI 拦截；`04` 标“已修”掩盖门从未跑过 | 把 `--offline` 站内链接检查并入每次 push 必跑的 `CI` quality job（或 `links.yml` 加 `push: branches:[main]` 硬阻断），保留月调度外链只报告，并 dispatch 实证一次 | 未闭环（代码改动待并发收口后处理） |
| NC-07 | Medium（SEP-CN 分支质量与平台治理缺口） | GitHub `taophilosophy/SEP-CN`：rulesets、`security_and_analysis`、Dependabot、CodeQL、`Rust 内核` workflow | 时点一：rulesets `[]`、push protection `disabled`；`Rust 内核` main push **12 failure／4 success（75% 红）**（fmt 与测试步）；open high #879（JS TOCTOU）；双 active CodeQL（`codeql.yml`＋dynamic `419201732`）重复扫描；两个嵌套 Cargo.lock 不在 Dependabot cargo `/` 内 | 平台防线低于其他三仓；红灯大量直推落 main；重复扫描与供应链维护盲区 | 开启 push protection、建 main ruleset（主代理已做）；纪律/钩子强制本地 fmt＋test 过再推；二选一合并 CodeQL 消除重复；处置 #879；为仍使用的两个嵌套 Cargo 目录补 Dependabot `directory` | push protection 与 main ruleset 缺口：已修复（平台侧）（push protection 已 `enabled`，active ruleset `main-protection` id `30870394`，仅 `~DEFAULT_BRANCH` 的 deletion＋non_fast_forward）；仍未闭环：`fmt/test` 高失败率与直推纪律、#879、重复 CodeQL、嵌套 lock Dependabot 目录 |
| NC-08 | Medium（体积预算贴边解堵） | 壳 `tests/site-budgets.toml`（`max_html_kb=2600.0`、`js_gzip_kb=35.0`）；083 `04` S-01 | 线上 `/shu-yu-biao/` 实测 `2,579,446 B = 2518.99 KiB`，距 2600 KiB 仅剩 **81.0 KiB（3.1%）**；`js_gzip_kb` 余量约 0.8 KiB；近 100 run 窗口部署已有 3 次 failure，其中 `52546587741` 已证实是 `site-metrics` 超预算导致 deploy skipped（线上曾停滞约 7.8–9h） | 词条页约 3% 自然增长或 JS 增约 1 KB 即再次卡部署；定时档无新提交时线上再次停滞 | 内容侧按拼音/部首或页数拆分 `/shu-yu-biao/` 并同步 SUMMARY，`max_html_kb` 回落 ≤2500；注释更新实测值与口径（已由 `525474d` 完成）；拆页前设 3%–5% 预警线 | 部分处理：`525474d` 已把预算注释基线更新为 `2518.99 KiB`；但 `max_html_kb` 仍 `2600.0`、内容拆页未做，贴边风险未解除 |
| NC-09 | Low-Medium（Deployment 记录 SHA 偏差） | 壳 `deploy.yml` `deploy`／`sync` job；GitHub `deployments` API | Deployment `8945467058` sha 为 `5a93c8c`，而 run `52637389912` 实际构建部署 `0221f21`（`build-info.json` 证实）；`deploy-pages` 默认用 run 级 `GITHUB_SHA`。sync 带 `[skip ci]` 故新提交无独立 push quality run | 按 Deployments 列表查线上版本会被误导到旧 docs 子模块指针（S-02 只根治了构建 checkout 一半） | 改用显式 deployment 创建步骤或调整触发结构使 Deployment.sha 对齐；至少在 deploy summary 写明实际构建 `head_sha`（`525474d` 已在 summary/探针用 `EXPECTED_SHA` 验证 `build-info.json`）并注明 `[skip ci]` 原因 | 部分改善（`525474d` 探针断言 `build-info.json` 等于预期 head_sha）；GitHub Deployment API 元数据 sha 偏差机制未改 |
| NC-10 | Low（时点快照当现行底稿） | `04-remediation-status.md:3`、`00-INDEX.md` vs `consolidated-metrics.json` | JSON `head_commit=6b9da42`（整改前），含已修的 `missingSpecMd`、`jsonErrors`、`copies_len=48`、16 项 ADR 失配；tracked 2064 vs 现 2079；`missingH1`/`missingHtmlDir`/`cspIssues` 三个 2471 实为把 2471 个 `/zh/` 别名跳转页计入内容页缺陷的口径噪音 | 重审者把已修问题误判复发，或把快照差异误判为报告造假 | 元数据加 `snapshot_note` 标明审计基线时点快照不回溯刷新，改 `04:3` 与 `00-INDEX` 措辞，并对别名页计数加口径注记 | 未闭环（Thorndike 文档/快照注记待并发收口后修订；本册 A.2 已逐项给出当前实测） |
| NC-11 | Low（计数注释漂移） | Thorndike `04:33`、`AGENTS.md:52`；主题 `tools/gates.toml:13` | ADR 文件与索引均 **170**（`23c683b` 加 ADR-0172 后），但两处写 169（测试 `>=160` 下限不报错）；`gates.toml:13` 注释写 20，实际 `EXPECTED_GATE_COUNT=21` | 刚修完 D-05/D-07 计数漂移就在修复者文档重演，损害事实源可信度 | 两处 169 改 170 或不写死数字（推荐“以动态校验为准”）；`gates.toml` 注释改 21 或不写具体数 | 未闭环（主题仓文件亦不在本轮壳仓 `525474d` 修改范围内，待对应仓整改批次处理） |
| NC-12 | Low（证据引用与跨仓路径错误） | ①`implementation-log.md:68`；②主题 `templates/components/sidebar-data.html:2`；③主题 `CHANGELOG.md` 等 | ①run `52628447646` 实为 `OpenSSF Scorecard` 被写为 GitHub CI（`1cb2385` 实际 CI check-runs 确绿）；②模板注释 `specs/079/contracts/toc.md` 两仓均不存在；③`.md` 14 行 `specs/086`、1 行 `specs/081` 与代码 40 余处裸 `specs/086` 未注明 SEP-CN 仓 | 按 run ID 追溯看到 Scorecard 误以为证据错；开发者按注释路径找契约扑空 | 更正 run ID 引用为 `1cb2385` 的 CI run；`sidebar-data.html:2` 改 `SEP-CN specs/079-theme-generalization/contracts/toc.md`；统一加“SEP-CN 仓”前缀或在 `docs/README.md` 约定源码 `specs/0xx` 均指 SEP-CN | 未闭环（Thorndike 文档与主题模板注释待后续批次修订） |
| NC-13 | Low（试金石正文不入库） | Thorndike `state/trial/preview_v1.md`（gitignored）；commit `297cd95`；`04:29` | `297cd95` 仅提交 `2026-12-18-trial-stones.md` +5 行注记；`preview_v1.md` 不在 `git ls-files`，干净克隆不存在；仅原工作区 L19 已改 `E. B. Havell` | 读者以为正文修正已入提交，换机器无法复核同一试金石输入 | 文档补注该文件属本地不入库、提交内仅报告注记；若需作可复算基准，把脱敏输入快照或哈希与出处纳入受控 `baseline/` | 未闭环（本地事实核实无误，文档澄清待并发收口后处理） |
| NC-14 | Low（feed 注释与 079 冻结文本过时） | 主题 `zola.toml:10`；SEP-CN `specs/079/spec.md`（L25/33/38/54/99/104、L97）；主题 `theme.toml:23` | 生产已开站点/语言/分区 feed（线上 `/atom.xml`、`/a/atom.xml` 200），主题有 `templates/atom.xml`，但主题 `zola.toml:10` 注释仍写“阅读站不提供 feed”；079 写“不做 GitBook”但 `gitbook.rs` 已实现，“3 套 vs 5 套”并存（实际 3 套入口 200），`presets/sep-cn/` 实为 `templates/presets/sep-cn/` | 新维护者误判生产订阅能力与演示/目录契约 | 主题注释改“演示默认关 feed；生产壳已开站点/语言/分区 feed”；079 spec 追加勘误小节（GitBook 扩展、演示 3 套口径、`templates/presets/sep-cn/` 路径） | 部分进展（壳侧 `zola.toml` 注释已在 `525474d` 修正；主题 `zola.toml:10` 注释与 SEP-CN 079 spec 勘误待各自主责分支处理） |
| NC-15 | Low（`root-dir` 点目录豁免与未实现标注） | 主题 `sepctl-core/src/root_dir.rs` `dir_allowed`；`sepctl/src/cmd/links.rs:56`、`main.rs:282` | `dir_allowed` 放行任意 `name.starts_with(".")` 目录（本地 `.mimosa/`、`.workbuddy/` 豁免白名单）；`links` 抓取未实现 exit 4 但 help 未标“当前未实现”（不在 21 门内，CI 不会误调） | 白名单门可被任意新建点目录绕过；用户调用 `links` 才发现 exit 4 | 若保留点目录豁免，在代码注释与 `CONTRIBUTING.md` 明示；否则收紧为已知点目录清单。给 `Links` doc comment 补“当前未实现：默认构建调用 exit 4” | 未闭环（待主题仓 Z 组分支整改） |

## 附：本次复核未复验边界与遗留回填项（如实声明）

1. **未重跑全量 Rust 测试套件与浏览器 axe 全站扫描**：依据 GitHub CI 最新 main jobs/steps、测试源码审查（如 `adr_index.rs` 非空转）与线上 HTTP/DOM 抽检交叉验证；主题 a11y 残余精确数字未重启 Chrome 全量跑分。
2. **并发 WIP 未编译或单测实跑**：仅做 `git diff` 与关键字/行内容检查，避免在原工作区产生构建产物或触碰并发文件。`rounds.rs` 去二维矩阵后是否达线性空间且结果正确、`errata.schema.json` 是否全过 36 条等，留算法/构建代理在隔离副本验证。
3. **已提交 Rust 逻辑未另起本地全量 cargo 构建**：依据提交在 `origin/main`、源码特征存在及 main CI `cargo test` 绿确认（SEP-CN 清理定向单测除外，已在分册二隔离实测 15/15 过）。
4. **主流主题抽样边界**：本地抽查了 `themes-src/` 已有克隆的 tabi、anemone、adidoks 与 12-06 引用的 Zola 0.23.6 源码；未重新联网克隆 duckquill、abridge 逐行复核（其与 Zola 0.23.6 feed/cachebust 机制不冲突）。
5. **本册待主代理最终回填清单**：① 壳仓 Pages run `52699535719` 部署完成后的线上 `/.well-known/security.txt`（200、Contact/Policy/双 Canonical/动态 Expires）、`/security.txt`、`build-info.json` SHA 与首页/`/a/action/` 实测结果；② SEP-CN 各 `wp/sep*` 隔离分支合并后的提交短 SHA；③ 规则修订 ADR-0146 与 `specs/089-comprehensive-audit-and-remediation/` 的合并状态。Thorndike 的 `05-regression-guard.md:22`、`implementation-log.md:88`、`04-remediation-status.md` 与 ADR-0172 的修订，须待原工作区并发 WIP 收口后按本册第 0.3、NC-01/04/05/10/12/13 登记内容落地。

