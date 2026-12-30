# 04 Thorndike Rust 内核与工程治理审计分册（问题总台账）

- 审计日期：2026-12-30。本册由 `thorndike-core-audit/report.md`、`thorndike-workspace-audit/report.md` 与 `prior-audits-crosscheck/report.md` 中 Thorndike 部分汇编去重，统一编号 `TH-001` 起，保留全部原编号映射。
- 只读基线：`origin/main` = **`781ef879abfd86b459d3e6758f2c3c02f29e6029`**（短 SHA `781ef87`）。WIP 快照：原工作区未提交工作树（`thorndike-core/` 内仅 `cli.rs`、`content.rs`、`errata.rs`、`fb2.rs`、`rounds.rs` 5 个文件有改动，其余文件 HEAD=WIP）。
- 上游对照：SEP-CN `origin/main` = `1258da7a7588a8733b87ceef90fb2ec1a669b5a6`；fork 再基线 `9c61660f9ef85793d0d4f24c644a20c53045f479`（上游 2026-12-23 已重写历史，该提交不在当前 main 祖先链）。
- 状态口径：`整改中（隔离分支实施，待合并回填 SHA）`、`设计裁定/后置`、`已修复（HEAD …）`（仅指本次复核确认已在 main 闭合的 083 项）。按主代理裁定：**WIP 文件只读审计不修改**；本轮仅修非 WIP 文件（`wm.rs`、`witness.rs`、`util.rs`、`toolchain.rs`、`summary.rs`、`checks/pages.rs`，以及 fork `sep-core` 的 `clean`/`tbx`/`v2`/`render`、`links.yml`、`ci.yml`、`rules/05/ci-workflows.md`），正在隔离分支实施；**不新建 Thorndike ADR/spec 目录**，审计与凭证统一落 SEP-CN 总报告。
- 严重度沿用原报告（High／Medium／Low）；合并条目取最高严重度。

## 1 汇总统计

| 维度 | 数量 | 说明 |
| --- | ---: | --- |
| 统一条目 | 46 | High 11、Medium 26、Low 9 |
| 来源 N 组（thorndike-core） | 19 | N-01～N-19 全部映射；N-07 并入 C-05 条目，N-12 拆并到两条 toolchain 条目 |
| 来源 W 组（workspace） | 18 | W-01～W-18 全部映射；W-03/W-04 与 N-12 合并，W-05 与 N-12 合并 |
| 来源 083 C 组（复核仍有缺陷） | 12 | C-02、C-04a/b/c/d、C-05、C-06、C-07、C-08、C-10、C-13、C-14 |
| 083 复核已闭合（不入开放台账） | 6 | C-01、C-03、C-09、C-11、C-12、C-15（见 §6） |
| 处置状态 | 整改中 41、设计裁定/后置 5 | 后置：TH-029（W-11 双 crate 收敛）、TH-039（C-14 存量 unwrap）、TH-041 的公共 API 收窄部分；其余见各条 |

### 1.1 原编号到统一编号映射（N／W 组）

| 原编号 | 统一编号 | 原编号 | 统一编号 | 原编号 | 统一编号 |
| --- | --- | --- | --- | --- | --- |
| N-01 | TH-001 | N-08 | TH-016 | W-02 | TH-024 |
| N-02 | TH-002 | N-09 | TH-017 | W-03 | TH-005 |
| N-03 | TH-012 | N-10 | TH-003 | W-04 | TH-005 |
| N-04 | TH-013 | N-11 | TH-018 | W-05 | TH-019 |
| N-05 | TH-014 | N-12 | TH-005、TH-019 | W-06 | TH-025 |
| N-06 | TH-015 | N-13 | TH-020 | W-07 | TH-026 |
| N-07 | TH-035 | N-14 | TH-040 | W-08 | TH-027 |
| N-15 | TH-021 | N-16 | TH-022 | W-09 | TH-028 |
| N-17 | TH-041 | N-18 | TH-042 | W-10 | TH-006 |
| N-19 | TH-023 | W-01 | TH-004 | W-11 | TH-029 |
| W-12 | TH-030 | W-13 | TH-031 | W-14 | TH-032 |
| W-15 | TH-043 | W-16 | TH-044 | W-17 | TH-045 |
| W-18 | TH-046 | | | | |

### 1.2 原编号到统一编号映射（083 C 组开放项）

| 原编号 | 统一编号 | 原编号 | 统一编号 | 原编号 | 统一编号 |
| --- | --- | --- | --- | --- | --- |
| C-02 | TH-007 | C-04c | TH-034 | C-07 | TH-037 |
| C-04a | TH-033 | C-05 | TH-035 | C-08 | TH-010 |
| C-04b | TH-008 | C-06 | TH-036 | C-10 | TH-011 |
| C-04d | TH-009 | C-13 | TH-038 | C-14 | TH-039 |

## 2 统一问题台账

### 2.1 High（11 条）

### TH-001｜原 N-01｜High｜WIP 把 fb2 并入 check repo/all，净克隆与 CI 必红

- 位置（HEAD/WIP 分开）：HEAD 不存在（`cli.rs` 无 `CheckWhat::Fb2`）；WIP `thorndike-core/src/cli.rs:163-169,181,195`，`src/fb2.rs:1206-1221`（跳过判据在 `:1212`）。
- 证据：`baseline/ru-sources.json` 入库跟踪，而渲染必需的 `_sources/1.fb2`、`2.fb2` 被 gitignore；WIP 跳过条件 `if *check && registry.is_none() && !reg_path.exists()` 只查登记表。无 `_sources` 副本实测 `check repo` **rc=2**，`failure.code=E_INPUT`，错误 `fb2: 无法读取 _sources/1.fb2`；`cargo test --locked -p thorndike-core` 的 `real_repository_governance_checks_pass` 实测失败（期望 0 得 2）。WIP `--lib` 347 过 1 忽略，但全目标在 `tests/cli.rs` 8 过 1 败。
- 影响：推送该 WIP 即令主仓 CI `quality` 与任何净克隆用户的 `check repo`／`cargo test` 必红；ADR-0170 宣称的“无俄译夹具可跑”失效。
- 修复建议：`check` 分支先 `load_registry`，再检查 `reg.books[].spec.source` 对应 FB2 源是否齐全，**仅源 FB2 缺失且未显式给 `--registry` 时跳过并返回 `skipped:true` 可见原因**；显式 `--registry` 缺文件仍 `E_INPUT`。或按产品决定将 `fb2` 只留 `check all` 不进 `check repo`；补 `parse_all_check_subcommands` 的 `fb2` 用例与最小夹具 `rc=0` 断言；同步 `cli.rs:145` 与 `rules/00:174` 项数说明。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；`cli.rs`/`fb2.rs` 属 WIP 并发写域，由持有者收口）。

### TH-002｜原 N-02｜High｜WIP 勘误 schema 第 17 分支写错，且与 Rust 校验矩阵 4 组反向分歧

- 位置（HEAD/WIP 分开）：HEAD 无三字段分支；WIP `baseline/errata/errata.schema.json` `allOf` 下标 13～17（0 起），WIP `thorndike-core/src/errata.rs:677-743`（`:712`、`:729`）。
- 证据：`allOf[17]` 对一切 `adjudicator=ai_chain` 无条件要求 `second_read.agrees=true`，违背 ADR-0149 条 3.2 与契约“`disposition=unresolved` 允许 `agrees=false`”；Rust `:729` 对缺省 `escalation` 直接放行，schema 各分支 `then.required` 要求必填。同一记录喂 WIP 二进制与标准 `jsonschema` Draft 2020-12 实测 4 组分歧：① `ai_chain+unresolved+to_user_pending+agrees=false` Rust rc=0／schema 失败；② `unresolved` 省略 `escalation` Rust 0／schema 失败；③ `user+direct_correct` 省略 `escalation` Rust 0／schema 失败；④ `ai_chain+direct_correct` 省 `escalation` Rust 默认补 `none` 通过／schema 失败。另 `user+unresolved` 两条规则互相打架。
- 影响：ADR-0171“工具与契约同源”不成立；AI 三读链“二读不同意→转 unresolved”合法路径被 schema 硬拦，反之 Rust 放行会被外部校验器拒绝。
- 修复建议：重写为互斥完备矩阵：`ai_chain→required second_read`；`ai_chain 且 disposition≠unresolved→escalation const none、agrees const true 并必填`；`unresolved→escalation const to_user_pending 必填`；`user→escalation const to_user_decided 必填`。删除 `!escalation_given` 后门，历史 legacy 无三字段记录不受影响；契约明写 `user` 要求 `disposition≠unresolved`；补 4 组双引擎同判差分测试。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；`errata.rs` 与 `baseline/errata/` 属 WIP/装配写域）。

### TH-003｜原 N-10｜High｜wm 输出与输入互撞可覆盖源 PDF；PDF 主产物非原子写且不建父目录

- 位置（HEAD=WIP）：`thorndike-core/src/wm.rs`：`census_cmd:418-451`（`:450` 写 out）；`extract_cmd:468-533`；`clean_cmd:544-556`（只查 `same_file(pdf,out)`，不查 `stats`）；`clean_baked:1005` `doc.save(out)` 与 `clean_object:1412`，仅给 `stats.parent()` 建目录（`:1024`）；`verify_cmd:1446` 起，`:1628` 写报告。
- 证据（临时目录合成 PDF 实测）：`wm census --pdf src.pdf --out src.pdf` rc=0，输入被 JSONL 覆盖；`wm verify src.pdf clean.pdf --out src.pdf` rc=0，源 PDF 被报告覆盖；`wm clean src.pdf --out clean1.pdf --kind object --stats src.pdf` rc=0，`src.pdf` SHA 改变、文件头变为 JSON 统计；`wm clean src.pdf --out nonexist/sub/clean.pdf ...` rc=3（系统找不到路径）。25 个单测只覆盖 `--out == pdf` 一种碰撞。
- 影响：违反 `wm.rs:11` “源 PDF 只读、输出另存”红线；`doc.save` 中途失败/强杀在 `out` 留半截 PDF，覆盖既有清洗正本即损毁。
- 修复建议：在 `wm::run` 分发层解析全部输入输出后两两 `same_file` 交叉检查（`census` 的 out 对全部 `pdfs`；`extract`/`clean`/`verify` 的全部 out/stats 对全部输入及彼此输出），违者 `AppError::Data` rc=3 且不写盘；PDF 输出改为 `create_dir_all(out.parent())` → 同目录临时文件 `doc.save(&tmp)` → 重载/哈希校验 → `rename`，失败清理；补 6 组碰撞反向单测与不存在父目录正例。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；本轮改 `wm.rs`）。

### TH-004｜原 W-01｜High｜links.yml PR 站内链接硬门在干净 HEAD 实测 exit 2

- 位置（HEAD `781ef87`）：`.github/workflows/links.yml:16-20,35-40`；`.github/lychee.toml:24,28`；`rules/adr/0017-参考文献双形态澄清.md:27`；`rules/adr/0121-Markdown-lint中英共用与转换链集成.md:66`。
- 证据：`links.yml:35` 在 `pull_request` 设 `continue-on-error: false`、`fail:true`、`args: --offline`；`lychee-action@v2.9.0` 默认 lychee `0.24.2`。用官方 `lychee 0.24.2` 在干净基线按 Linux 有效排除面（423 输入）实测 `853 Total / 834 OK / 2 Errors / 17 Excluded`，进程退出码 2。两处错误均为含 Unicode 省略号 `…` 的占位 URL（ADR-0017:27 反引号内 `` `http://…/a/abduction` ``、ADR-0121:66 的 `<https://…>`），在 URL 构造阶段报 `invalid international domain name`；`include_verbatim=true` 使反引号内 URL 也进检查，`--offline` 与 `exclude` 均拦不住解析阶段错误。沙盒将两处改为 `http://example.invalid/...` 后原配置 exit 0（`0 Errors / 2 Excluded`）。
- 影响：所有改动 `.md` 或 `lychee.toml` 的 PR 触发该作业必红；且 ruleset 无 required checks，只形成 PR 红叉噪声，不阻断直推。
- 修复建议：用 RFC 2606 保留域名 `example.invalid` 重写两处示例（不要关 `include_verbatim`）；修后以 `workflow_dispatch` 或测试 PR 实证 PR 档由红转绿，并把实施台账“待首个 PR 实证”更新为真实 run 链接。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；本轮改 `links.yml`）。

### TH-005｜原 W-03、W-04、N-12｜High｜check toolchain 多行 run 块与 YAML 行解析多条绕过及误报

- 位置（HEAD=WIP）：`thorndike-core/src/checks/toolchain.rs:570-576`（`run` 块内 `record_commands` 后 `continue`）、`:617-624`、`:494-517` `has_pwsh_default`、`:507,609` 放行 `powershell*`、`:597-621` 行首前缀匹配 `uses:`/`shell:`/`run:`。
- 证据（HEAD release 二进制在临时模拟根实测）：`run: |` 块内 `rustup toolchain install stable-x86_64-pc-windows-msvc`、`cargo build --target x86_64-pc-windows-msvc`、`$env:RUSTUP_TOOLCHAIN="...msvc"` 均 rc=0 漏报（`retired_triple` 检查只在块外 token 循环执行）。`scan_workflow:617` 用 `strip_prefix("run:")` 匹配任意缩进，job 级 `defaults:` 下的 `run:` 子键被当成脚本块，下一行 `shell: bash` 落入块内被 `continue` 跳过，顶层 pwsh 又豁免 GNU 别名；`defaults: {run:{shell:bash}}`、步骤 `'shell': bash`、flow 映射 `{ 'shell': bash, 'run': ... }`、`'run': bash -c ...`、`- { uses: actions/checkout@v4 }`、`shell: powershell` 全部 rc=0 漏报；合法 flow `defaults: { run: { shell: pwsh } }` 反被误报 `E_TOOLCHAIN_SHELL`（rc=1）。正向：步骤级 `shell: bash` 正确拦 `E_TOOLCHAIN_SHELL`，全 `pwsh` 基线 rc=0。
- 影响：工具链铁律（R11.4）可被完全合法的 YAML 写法绕过；未钉 SHA 的 action 由平台 `sha_pinning_required: true` 兜底，但 bash shell 无平台兜底；正当 flow 配置误红。
- 修复建议：首选结构化 YAML 解析（新增依赖按 R3.1 登记走 ADR）；过渡最低限度：只在 `steps:` 列表上下文识别 `run:`，键名解析先剥引号并支持 flow `{...}` 切分，对 `defaults` 块 `shell` 也做白名单，`shell` 严格只允许 `pwsh`（兼容 powershell 须改 R11.4），补 flow `defaults` 支持；`run` 块内逐行经 `code_part` 后同样执行 `retired_triple`/程序名检查；把 10 个样本制成负控/正控单测。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；本轮改 `toolchain.rs`）。

### TH-006｜原 W-10｜High｜上游 10+ 项正确性修复未回流；fork 校验器拒绝上游当前 isolate 状态

- 位置（HEAD `781ef87` `sep-core/` 对照上游 `1258da7a`）：`src/termbase/tbx.rs:550`、`src/checks/v2.rs:830`、`src/termbase/render.rs:101-110,121`、`src/termbase/tbx.rs` validate、`src/golden.rs:25,203`、`src/checks/terms.rs:39-57,118-121,202-222`、`src/checks/academic.rs:21,174-178`、`src/checks/false_positives.rs:150-165`。
- 证据：本 fork 缺上游 10 个文件（`src/assembly/article_ledger_extract.rs`、`src/assembly/layout_extract.rs`、`src/checks/collision_parity.rs`、`src/slug.rs`、`src/xref.rs`、`tests/e1_l1.rs`、`tests/e2_l3.rs`、`tests/e4_l5.rs`、`tests/e5_pool.rs`、`tests/p02_collision_parity.rs`）；同名 `src/ledger.rs` 已分叉（上游 1,099 行／本 fork 812 行）。逐项实测未回流：`3a7569a5b` render 节尾空行断表（T1 `render.rs:106-110` 直接追加）；`8f8c975d` `deprecated` 仍进渲染表（T1 只按 section/used 过滤）、persons 缺 `subjectField`/`definition` 必填校验；`7572be0a` `isolate` 四状态（T1 `tbx.rs:550` 与 `v2.rs:830` 只认三值；上游当前 `terms.tbx` 实测 **7 条 isolate**，本 fork 为 0，同步即红）与 golden `shape` 模式（T1 `golden.rs:203` 只支持 `canonical-json`）；`2b24ea4b5` golden `thread_local` + `sep check golden` 门（T1 `golden.rs:25` 仍 `static AtomicBool`）；`10528dfd7` `check terms` 围栏跳过；`97e5ade6a` `HEADER_WORDS` 28 词与 `is_header_row`（T1 17 词）；`4c2fa2341` `academic norm_rel` 相对 root 修复；`090388ed8` `false_positives` 临时目录用墙钟纳秒（Windows 假红隐患）；`bca4941b3` `translations` 排除；K3 三批 206 项缺陷修复整体未回流（上游 `.rs` 83,959→107,989 行，本 fork 86,181）。反向独有：C-01 `sep check` 默认只读（`terms.rs` 有 `write_reports`，上游无条件 `write_all_reports`）、C-11 `sync_guard` 真实调用 `git patch-id --stable` 与 `git rev-parse --git-path` 探测（上游仍 `root.join(".git").join("rebase-merge").is_dir()`，链接工作树恒 false）、`src/atomic_file.rs` 等本地安全补丁。
- 影响：termbase 校验/渲染门弱于上游，无法直接消费上游术语快照；合并时粗暴整目录覆盖又会丢 C-01/C-11 与本地补丁，双向分叉维护债最高。
- 修复建议：按序①先回移 `isolate` 四状态与回归测试；②高优先回流 `render` 断表/deprecated、persons 必填、terms 围栏/表头、academic、false_positives、golden thread_local；③将 C-01/C-11 整理上游补丁（对外动作须先经用户批准）；④K3 按模块分批回移并跑测试；禁止 `git archive` 整目录覆盖。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；本轮已回移 fork `sep-core` 的 `clean`/`tbx`/`v2`/`render` 相关项，其余按优先级分批）。

### TH-007｜原 C-02｜High｜rounds compare 假共识（三类已修、第 4 小项未修）

- 位置（HEAD/WIP 分开）：HEAD `rounds.rs:677-678`（`BTreeSet` 去重）、`:754`（`base=ok.first()`）、`:776-786`（单向 `other.difference(&base)`）、`:534`（`is_punct` 不含上标 `¹`）。WIP `rounds.rs:744-782`（`BTreeMap<String,usize>` 多重集 + `multiset_sym_diff` 双向）、`:895-898`、`:614-616`（`is_punct` 原样）。
- 证据：三组夹具 HEAD 全 `consensus:true`、`diff_counts:{}`；WIP 全 `consensus:false` 且有 `footnote`/`margin` 计数。上标 `magic¹` vs `magic1` HEAD 与 WIP 均归 `wording`、0 `punctuation`。WIP 新增 5 回归单测通过，但同时引入 N-04（计数口径/排列敏感）与 N-05（断词与撇号归并误伤）。
- 影响：把“子集被当全集相等”和“上标被当正文拼写差异”混淆；修改只在 WIP 未提交。
- 修复建议：①凡 `is_punct`/`classify_segment` 明确上标数字归类（先以 ADR 定“上标归标点或须裁定”口径再改码）；②统一 `differences[].wording` 与 `diff_counts` 口径；③保持 `consensus` 等价“全部 ok 轮多重集/流相等、与轮号无关”的语义；④与 TH-013、TH-014 同提交验证。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；`rounds.rs` 属 WIP 写域）。

### TH-008｜原 C-04b｜High｜printed_erratum 指令句/中文占位未清、分类白名单成死代码、契约规则 4 自相矛盾、Before 误读未决

- 位置（HEAD/WIP）：HEAD `errata.rs:360`（强令 `default_text == errata_page.text`）、`:563-582`；WIP `:441` 仍强令、`:644-670` 分类白名单列出全部 8 个 `CLASSIFICATIONS` 致 `!matches!` 恒假死代码；`contracts/errata-jsonl.md:98` 规则 4；`errata.schema.json` `allOf[11]/[12]`；ADR-0166 决策 3／4。
- 证据：WIP 36 条独立统计，22 条 `printed_erratum` 全部 `default_text == errata_page.text`（含 `For…read…`、`Insert "…"`、`Before Liber insert Felix,` 等指令句）；13 条 `first_printing.text` 含中文占位；标准 schema 因允许这些语义而 0 违规，业务规则错误原样存在。非 `printed_erratum` 记录仍可带 `errata_page` 甚至 `default_source=errata_page`。ADR-0166 决策 5 计数写 20/2/1=23，实际 19/2/1=22。
- 影响：把“编辑指令/占位说明”当“原书原印文本”，沿 `default_text` 自动回写会污染正文。
- 修复建议：先由用户裁定 ADR-0166 决策 3/4 以谁为准（建议结构化 `operation`：insert/omit/replace/transpose/move + `anchor` + 目标订正词 `default_text` + 原印真实串或空串；`first_printing` 禁中文占位；`Before` 属定位介词）；schema 增 `comparison_type != printed_erratum` 时禁 `errata_page` 与 `default_source=errata_page`；删/改死代码分支与规则 4；修 ADR-0166 计数。裁定前严禁按 `default_text` 批量改 `en/`。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；数据清洗待用户裁定 ADR-0166 口径）。

### TH-009｜原 C-04d｜High｜ADR-0149 三字段仅部分落地，同源核对名不副实且未接门禁

- 位置（HEAD/WIP）：HEAD schema `additionalProperties:false` 无三字段、`errata.rs:78-80` `RECORD_KEYS` 无三字段；WIP schema `properties` + 5 条件分支（`allOf` 18）、`errata.rs:677-743`、契约 §3、`spec.md` §3.4、`ren-wu-shu-001.md:230`；`errata.rs:1041,1047-1145`（`check_schema_consistency`）。
- 证据：`jsonschema` Draft 2020-12 实测 WIP 36 条历史记录全合规；但 `allOf[17]` 写错（同 TH-002）；`spec.md` 与任务书承诺的 `d-reads` evidence 路径双方均未实现（grep 为 0）；`tasks.md` 未提 `adjudicator`；`check_schema_consistency` 只比 5 个旧枚举 + 必需键 + 正则（`schema_checks:7`），漏新加 `ADJUDICATORS`/`ESCALATIONS` 与 `RECORD_KEYS` 及条件分支，且仅在 `errata check --shards` 调用，不在 `check repo`/`check all`、CI 与真数据 `cargo test` 中；ADR-0171 “五＋二枚举”算术与实现不符。
- 影响：条件逻辑漂移不触发任何门禁；N-02 的 schema 自相矛盾在 `errata check --shards` 下仍 rc=0。
- 修复建议：①按 TH-002 重写分支；②`ai_chain` 的 `evidence` 至少一条匹配 `^results/001-lane-V[0-9]+/d-reads/.+\.md$`（Rust 校验，schema 用 `contains`+`pattern`）；③同源核对扩到 7 枚举、`RECORD_KEYS` 与 `schema.properties` 键集、关键条件分支，并接入 `check repo` 与 `ci.yml`；④增直接对真仓 `baseline/errata` 跑 `check_shards` 断言 `is_ok()` 的单测；⑤补 `tasks.md` 索引说明与 ADR-0171 订正。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-010｜原 C-08｜High｜FB2 前言路径已在 WIP 修好，但并入门禁方式引入新高危；FB2 源仍未归档核验

- 位置（HEAD/WIP）：HEAD `fb2.rs:726-731` 拼 `first.dir/foreword_file`；WIP `fb2.rs:734-747` 取首个非空 `dir` 的父目录，补 3 单测；`cli.rs:163-198`、`fb2.rs:1212`；`1.fb2`/`2.fb2` 未入 `originals.tar` 或独立归档。
- 证据：原工作区 `fb2 render --check` rc=0（`files:26, paragraphs:1372, matches:true`），`ru/` 与 `ru-paragraphs.jsonl` 一致；无 `_sources` 副本却因 TH-001 使 `check repo` rc=2、`cargo test` 红。历史根因（交叉复核补）：ADR-0168 补遗把 `00_Foreword.md` 当孤儿 `git rm` 却未修生成器 `foreword_path()`。
- 影响：HEAD 假绿掩盖本地红；WIP 修好代码却红 CI；`check sources` 不验两件 FB2 哈希。
- 修复建议：执行 TH-001 的跳过判据修正；将两件 FB2 纳入独立归档并登记哈希，`check sources` 或 `check all` 核对（归档缺失的判定分级写清）；同步 `rules/00:174`、`cli.rs:145` 说明；WIP 文件由持有者 `git add` 提交并回填 SHA。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-011｜原 C-10｜High｜L1 12.58% 与卷四 p.261 证伪；D-20 仅文档撤销，台账未落盘且规则/文档自相矛盾

- 位置（HEAD/WIP）：HEAD `content.rs` 无台账退出 2、`l1-not-applicable.json` 记 `not_applicable`；WIP `2026-12-24-l1-not-applicable.json`（`content_status` 直接覆写 `"superseded"`，未见 `superseded_by`）、`results/.../vol4-p261-table/content-draft.jsonl`、`content.rs:648-657`、`content.schema.json:82-86`、`content-forms.md:75,200`；文档 `AGENTS.md:62`、`ren-wu-shu-001.md:4,46,431`、`tasks.md:23,105,116`、`spec.md:3`。
- 证据：`content check` 默认与 `--volume 4` 均 rc=2（`baseline/transcription/` 只有 `vol1`、`vol6` 且无 `content.jsonl`）；草稿 `printed_page` 误写 `"260"`（表在 p.261 右半）且标准 schema 校验缺 `render_locator`；WIP `content.rs` 为兼容草稿放宽 `pending` 表免 locator，但 `content.schema.json:85` 与 `content-forms.md` 仍写必填；`l1-content-census.md` 未标已证伪；`tasks.md:105` 声称不存在的 `baseline/transcription/vol4/` 已建；`tasks.md:116` 与 `plan.md:32` 前置条件冲突；`spec.md:3` 一边把 J1–J3、L1 列“已完成”一边写总数 20。
- 影响：受控结论与实际台账脱节，审计者读文档会以为 L1 已收口。
- 修复建议：把勘误后的 p.261 表记录（`printed_page:"261"`，核对 `scan_page`/`region_id` 引用）与最小合法 `layout.jsonl` 落到 `baseline/transcription/vol4/`，用 `thorndike content check --volume 4` 验到 rc=0；`l1-not-applicable.json` 保留原值另加 `superseded_by`；同意 `pending` 免 locator 则同步 `content.schema.json` 与 `content-forms.md` 并加同源测试；同步 `AGENTS.md`、`ren-wu-shu-001.md`、`tasks.md`、`spec.md`、`CHANGELOG.md`。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；`content.rs` 与 `baseline/transcription/**` 属并发写域）。

### 2.2 Medium（26 条）

### TH-012｜原 N-03｜Medium｜ADR-0171 check_schema_consistency 核对项残缺、算术名不符实且未接门禁

- 位置（HEAD/WIP）：WIP `errata.rs:1041`（仅 `check_shards` 调用）、`:1047-1145`（`:1083-1085` 只列 5 枚举）、`cli.rs:170-199`（`check all`/`repo` 不含 errata）、`ci.yml` 无 `thorndike errata` 步骤。
- 证据：比对 5 枚举 + `RECORD_REQUIRED` + `printed_erratum` 正则共 `schema_checks:7`；未核 `ADJUDICATORS`/`ESCALATIONS`、`RECORD_KEYS` 与 `schema.properties` 键集、任何 `second_read`/`escalation` 条件分支；N-02 的 schema 矛盾下 `errata check --shards` 仍 rc=0。`errata check --file` 路径不调用该函数。
- 影响：对条件逻辑漂移完全无感，且全仓无自动门禁在真数据上跑它。
- 修复建议：补齐 7 枚举、允许键集合（或显式差集白名单）与 `allOf` 条件分支结构断言；接入 `check repo`（纯文本、毫秒级）与 `ci.yml`；加真仓数据 `check_shards` 断言单测。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-013｜原 N-04｜Medium｜WIP rounds compare 计数口径互相矛盾且依赖基准轮号排列

- 位置（HEAD/WIP）：WIP `rounds.rs:872`（`ok.first()`）、`:876`（只与 base 比）、`:899`、`:910-919`（`diff_counts.wording` 只加 `td.wording`）、`:924`（`differences[].wording` 写 `total_wording`）；HEAD `rounds.rs:754-818` 对应。
- 证据：`C-02_fn_only_r1` 夹具 1 条脚注被 `diff_counts.footnote` 计成 2，`differences` 两条各 1；文本 A×1、B×2 当异类为 r1 时 `diff_counts.wording=2`，轮号互换后异类变 r3 时为 1；`consensus` 两种编号均为 false（正确）。
- 影响：收敛趋势指标（wording 降至 3–16）受配对累加与编号顺序扭曲；`differences` 无文本片段，回查需手工比对。
- 修复建议：`differences[].wording` 与 `diff_counts.wording` 都只含正文 `td.wording`；区分“异读轮次数”与“去重文本桶差异数”（多重集键最大计数差）；补排列不变性单测；`differences` 附有界截断文本片段。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-014｜原 N-05｜Medium｜WIP normalize_compare 断词与撇号归一边界错误，制造跨块假共识

- 位置（HEAD/WIP）：WIP `rounds.rs:534-548`（`:541` 连字符后吞任意空白）、`:558-573`（`fold_apostrophes` `next_alpha` 在 `:564`）、`:792-809`（`bucket_text` 以换行连接 flow 块）；HEAD `rounds.rs:520-532`。
- 证据：r1 两块 `"end-"`、`"next"` 与 r2/r3 单块 `"end-next"` 比较，WIP 实测 `consensus:true, diff_counts:{}`；同行 `pages 12- 15` 与 `pages 12-15` 亦归一。`fold_apostrophes` 注释以 `students’` 为例，代码要求 U+2019 前后均为字母数字，实测 `students’` vs `students'` 得 `consensus:false, punctuation:2`；词中 `man’s` vs `man's` 反被静默归一；`prev_alpha` 用 `is_alphanumeric()` 含汉字。ADR-0169 决策 4 与 `AGENTS.md:60` 表述与实现不一致。
- 影响：跨块/普通空格被抹平产生真共识误判；撇号规则半收半放无法预期。
- 修复建议：连字符只吞“含换行的空白段”（`[\t ]*\n[\t ]*`），并对每个块先各自 `normalize_compare` 再拼接，块边界不跨块吃空白；修正 `fold_apostrophes` 注释或实现二选一（若只折字母间撇号须删 `students’` 例并限 ASCII；若要统一折叠须限定 ASCII 字母并处理 `‘magic.’`）；同步 ADR-0169、`AGENTS.md`。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-015｜原 N-06｜Medium｜WIP rounds 比较与版式签名残余盲区：签名分隔符碰撞、kind/lang/page_size 不计差异、上标空白只认半角

- 位置（HEAD/WIP）：WIP `rounds.rs:582-604`（`:ch == ' '`）、`:828-851`（`layout_signature` 用 `|` 拼三槽、`#` 拼各段）、`:799-807`（仅 margin/footnote 分桶，其余全进 flow）、`:874-886`（只比顶层 languages/scripts 集合）。
- 证据：`left="a|b", center="c"` 与 `left="a", center="b|c"` 产同一签名串；块 `kind` 由 heading 改 body、块级 `lang` 标 en/la（顶层集合相同）、`layout.page_size` 不同均不进任何差异可 `consensus:true`；`"\n¹"` 不被折叠。
- 影响：真实块角色/语言分歧与签名碰撞可被伪一致掩盖。
- 修复建议：`layout_signature` 改结构化序列化（固定键对象）；纳入 `page_size` 与规范化块 kind 多重集/块 lang；`fold_space_before_superscript` 用 `is_whitespace()` 并在契约写归一规则。注意收紧判据会使部分现存共识变非共识，先重跑 V1.2 21 份实测再合并。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-016｜原 N-08｜Medium｜rounds check 非法 JSON/非 UTF-8 退出码 1，违背契约 §6 的 3

- 位置（HEAD=WIP）：`rounds.rs:174-201`（`read_text` 与 `serde_json::from_str` 错误转 `outcome.err("E_ROUNDS_JSON"/"E_ROUNDS_READ")`）；契约 `rounds-jsonl.md` §6。
- 证据：内容 `{not json` 的夹具实测 rc=1、错误码 `E_ROUNDS_JSON`；对照 `summary build` 非法 JSON 走 `AppError::Data` exit 3。契约写“JSON 解析失败、非 UTF-8、输出写失败 → 退出码 3”。`printed_page` 空串被 `req_str` 拒属同类偏差（见 TH-036）。
- 影响：调用方把文件损坏误判为普通字段不合格；同仓同类错误退出码不一致。
- 修复建议：文件不可读/非 UTF-8/JSON 语法失败返回 `AppError::Data`（exit 3），字段/业务判据留 `Outcome.errors`（exit 1），路径不存在 `AppError::Missing`（exit 2）；如改契约须同步写 1 并全仓 grep 调用点（推荐前者）。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-017｜原 N-09｜Medium｜specs/088 宣称已批的前置门在代码中缺位，门 1 路径规则自相矛盾且 output_sha256 循环自指

- 位置（HEAD/WIP）：`specs/088-rounds-write-and-ledger-rustify/spec.md` §2/§3；WIP `rounds.rs:52-76`（无 `Write`、无 `--validate`）、`:211-296`（`validate_round` 不读 R-17 元数据）、`cli.rs:33-94`（无 `lane` 命令）。
- 证据：grep `E_LANE_SCOPE`、`E_ROUNDS_META`、`E_ROUNDS_CONTINUATION`、`E_ROUNDS_FN_SPLIT`、`lane` 在 `thorndike-core/src/` 均为 0；删掉重做记录中的 `session_id` 后 `rounds check` 仍判 `valid`；门 1 前半句落点 `_sources/ocr/<copy_id>/rounds/`、后半句“写入 `baseline/transcription/` 之外即 E_LANE_SCOPE”互不相容；`T-4` 要求 `state/` 脚本删除但 `state/` 不入库无法由仓库证明；`output_sha256` 自指记录自身形成循环定义；续注谓词“末块 `-` 结尾＋次页首块字母开头”过于启发式。
- 影响：T-2“存量 30 份必红”在当前二进制不成立；下游若据 spec 088 宣称“已过 Rust 门禁”属无据。
- 修复建议：spec 088 补注“T-1～T-5 未落地”；明确唯一落点目录与 `--lane` 枚举白名单；`output_sha256` 定义为“剔除该字段后规范化 JSON 的哈希”；续注改按块 kind 一致＋显式 `continuation` 字段；未落地前批次只以人工核验＋现 `rounds check` 为限。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；规格修订归 SEP-CN 总报告统一落盘）。

### TH-018｜原 N-11｜Medium｜witness 私有 write_atomic 先开临时文件后建父目录，新目录写入失败；原子写三套重复发散

- 位置（HEAD=WIP）：`thorndike-core/src/witness.rs:167-207`（`:172-173` 开临时文件，`:195-201` 才 `create_dir_all`），调用方 `:1072`、`:1661`；`errata.rs:1271-1305` 私有实现；`util.rs:95-139`。
- 证据：`witness extract fresh_src.pdf --out new_parent_a/ledger.jsonl` 实测 rc=3，`写 new_parent_a/ledger.jsonl 失败：系统找不到指定的路径 (os error 3)`；`errata` 私有实现无 `TMP_SEQ` 与 `AlreadyExists` 重试（`util` 有 16 次）；`unique_temp_path:1740-1758` 先建后删再开有 TOCTOU。
- 影响：与 `tei project`、`rounds compare/alto`、`wm census` 自动建父目录行为不一致；修复无法单点生效。
- 修复建议：删 `witness`、`errata` 私有 `write_atomic`，统一 `crate::util::write_atomic`，并在其开头 `create_dir_all(out.parent())`；补 `witness extract --out 新目录/a.jsonl` 正例单测；`unique_temp_path` 改由 `create_new` 持有句柄或 `save_to` 流式写入消除窗口。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；本轮改 `witness.rs`、`util.rs`）。

### TH-019｜原 W-05、N-12（配置面）｜Medium｜check toolchain 其他配置面漏检与 R11.4 字面口径不一致

- 位置（HEAD=WIP）：`checks/toolchain.rs:32-52,167-170`（`.exe` 处理）、`:296-298`、`:359-365`、`:436-443`（单行解析 components）、`:468-491`、`:627-633`、`:656-666`（rustc 宿主仅告警）、`:668-703`（只扫顶层 workflow）。
- 证据：模拟根实测：新增无扩展名 `rust-toolchain`（msvc channel）rc=0 未查；`MSVC_GNU_PROGRAMS` 写 `"cl.exe"` 但 `msvc_gnu_program` 先 `strip_suffix(".exe")` 成 `"cl"` 永不相等，`[build] rustflags=["-C","linker=link.exe"]` 或 `cl.exe` rc=0；`rustflags` 只查 `linker-features=-lld` 子串，写成 `linker-features = -lld` rc=0；`[env] CC="cc"` 不走 LLVM 校验 rc=0；`deny.toml [graph].targets` 追加 `aarch64-apple-darwin` rc=0、删 `deny.toml` rc=0 `ok:true` 静默跳过；合法多行 `components = [\n "rustfmt", ...]` 误报 3 条 `E_TOOLCHAIN_COMPONENT`（rc=1）；`rustc -vV` 失败只 `W_TOOLCHAIN_HOST_UNKNOWN` 且 exit 0。
- 影响：链接器/遗留工具链文件/deny 目标等文件面旁路；正当多行 TOML 重排让 CI 误红。
- 修复建议：改用 `toml` crate（走 ADR 与 `DEPENDENCIES.md`）精确解析 `rust-toolchain.toml`/`deny.toml`，强制 `[graph].targets` 集合为 `{x86_64-unknown-linux-gnu, x86_64-pc-windows-gnullvm}` 且文件必须存在；检测根 `rust-toolchain` 遗留文件；`.exe` 比较统一裸名并补单测；`rustflags` 按参数解析 `-C linker=`；`CC` 裸键纳入；`rustc` 宿主取不到改硬错；R11.4 补“无 `run` 步骤的工作流可不声明”或给两工作流补 `defaults.run.shell: pwsh`。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；本轮改 `toolchain.rs`）。

### TH-020｜原 N-13｜Medium｜summary 生成/检查门禁三处残留漏洞与口径错位

- 位置（HEAD=WIP）：`summary.rs:197-200`（`link_line` 只转义 `[`/`]`）、`:452`（`link_count` 用 `starts_with("* [")` 前缀计数）、`:647-657`（`--check` 缺文件先 `continue`，`:656` `E_SUMMARY_BUILD_MISSING` 永不执行）；`checks/summary.rs:16-25`（`MARKER_RE` 不锚定）、`:122-146`、`:240-248`（缺标记无告警）、`:31-50`（`title_matches`）。
- 证据：三语 SUMMARY 基线 `check summary` rc=0；从 `zh/SUMMARY.md` 删 1 行链接并删标记后仍 **rc=0、`errors:[]`**（`links` 9→8，`:240` 注释声称告警未实现），仅 `summary build --check` 能抓（rc=1）；删 `en/SUMMARY.md` 后 `summary build --check` 仍 rc=0 `matched:2`；注记题以 `[` 开头时生成器计数与 `LINK_RE` 不一致可自产失败；`PAGE_SUFFIX_RE` 仅小写罗马数字；`first_h1` 只看首个非空行，前有 HTML 注释会误报缺 H1。
- 影响：单独依赖 `check summary` 或单独依赖 `summary build --check` 各有假绿窗口。
- 修复建议：生成器直接统计实际写入链接数；`validate_summary_toc` 拒绝 `](` 序列或 `LINK_RE` 支持转义括号；`--check` 对 `zh` 及显式 `--lang` 缺文件走 `E_SUMMARY_BUILD_MISSING`（未显式时仅当语言目录整体不存在才跳过）；缺标记补 `W_SUMMARY_MARKER_MISSING`、标记锚定整行并判重；`first_h1` 跳过开头 HTML 注释；`PAGE_SUFFIX_RE` 大小写兼容；统一“`check summary` 与 `summary build --check` 各自职责”的文档。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；本轮改 `summary.rs`、`checks/summary.rs`）。

### TH-021｜原 N-15｜Medium｜临时文件残留回收、非原子产物与内存峰值等工程治理缺口

- 位置（HEAD=WIP）：`util.rs:95-139`（`:123` `fs::read(&tmp)` 整量读回）；`termbase.rs:851-858,888-893`（`StagedFile` 临时名无前导点、`Drop`）；`errata.rs:1271+`、`witness.rs:167-207` 私有写；`wm.rs:905,1301,1452-1453,1524-1529`；`witness.rs:2335-2346`（8KB 循环代替 seek）；`fb2.rs:1078`（整读 FB2）；`checks/junk.rs:236-265`（仅根一层）。
- 证据：`panic="abort"`（根 `Cargo.toml:42`）下 Ctrl-C/强杀/panic 使 `Drop` 不执行，可在 `baseline/`、`zh/` 留下 `.errata.jsonl.tmp-*`、`shu-yu-biao.md.tmp-*` 隐藏文件，全仓无回收命令，`check junk` 不看子目录；`write_atomic` 峰值约 2× 产物；`wm verify` 同时驻留源/目标两个 `Document`，`MAX_DECOMPRESSED=256MiB` 单流上限。正面：5.935GiB tar 用 64KiB 流式扫描、GNU `L` 长名头限 ≤1MiB，未整包读入。
- 影响：孤儿临时文件无声积累门禁不可见；内存与 IO 放大。
- 修复建议：`write_atomic` 去全量读回（fsync 足够或流式 SHA-256），并加显式陈旧 `.tmp-*` 报告/清理命令（默认只报告）；`check junk` 扩到 `baseline/`、`zh/`、`en/` 匹配 `.*.tmp-*`；`skip_archive_bytes` 对常规成员用 `seek`；`termbase` 两表整组事务化；`fb2` 加输入上限预检；`util::write_atomic` 签名保持不变。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；本轮改 `util.rs`、`witness.rs`）。

### TH-022｜原 N-16｜Medium｜content.rs WIP 放宽 pending 表格规则，未同步 content.schema.json 与 content-forms.md

- 位置（HEAD/WIP）：WIP `content.rs:648-657`（`status != "pending"` 才要 `render_locator`）；HEAD `content.rs:648-650` 无条件要求；`contracts/content.schema.json:82-86`、`contracts/content-forms.md:75,200`（WIP 未改）。
- 证据：WIP 新草稿首条 `type:"table", status:"pending"` 无 `render_locator`，标准 `jsonschema` 对 WIP schema 报 1 错 `'render_locator' is a required property`，WIP `content.rs` 不报；`content.rs` 从不读 `content.schema.json`（grep 0）。
- 影响：与 ADR-0171 同型的工具/契约漂移在 content 域新造一份。
- 修复建议：先按 TH-011 落正确台账；同意 `pending` 免 locator 则同步 schema 条件分支与 `content-forms.md`，并加 schema 同源测试或 CI Rust 校验器；因果顺序应先数据后规则。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；`content.rs` 属 WIP 写域）。

### TH-023｜原 N-19｜Medium｜入库 rounds-compare.jsonl 仍指向作废的 state/ 旧批次，结论与重做结果相反

- 位置（HEAD/WIP）：`baseline/transcription/vol1/md-draft/en/_rounds/vol1_1929_dli/rounds-compare.jsonl`（tracked，WIP `M`）；`rounds.rs:957-969`。
- 证据：WIP 二进制对 `_sources/ocr/vol1_1929_dli/rounds/` 21 份重算：3 轮、7 页全 `consensus:true`；入库件 `rounds_total=4`、`rounds[].path` 全指向 `state/001-lane-V1.2/staging/...`，scan 62–66 共 5 页 `consensus:false`，scan 60/61 虽 true 但页眉签名不同（如 `|MAGIC...` vs `14|MAGIC...`）。
- 影响：受控 baseline 留不可从 Git 复核的 `state/` 路径与相反结论；与 `AGENTS.md:60` 7/7 共识叙述分裂。
- 修复建议：用当前 3 轮目录重生成该 tracked 文件并替换，核对 `path` 为稳定相对路径；lane 规则增“作废重写后同步重生成引用产物”，并加轻量路径/哈希校验。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；须由 lane 写域持有者更新）。

### TH-024｜原 W-02｜Medium｜lychee.toml exclude_path 在 Windows 分隔符下失效；lychee 版本未显式钉版登记

- 位置（HEAD `781ef87`）：`.github/lychee.toml:31-42`；`links.yml:37-40`；`rules/05/ci-workflows.md:13`；`DEPENDENCIES.md:59`。
- 证据：`exclude_path` 用 `"^en/"` 等正斜杠正则；lychee 0.24.2 对 `path.to_string_lossy()` 直接匹配不归一；Windows 实测 `--dump-inputs` 输出 1,199 个输入（含 en 347、zh 349、specs results 80），改单引号 `'^en[\\/]'` 等后 rc=0、423 个、en/zh 为 0。`links.yml` 未传 `lycheeVersion`（取 action 默认 v0.24.2），`DEPENDENCIES.md` 工具钉版漏 lychee；`lychee.toml:4 verbose="warn"` 与 args `--verbose` 重复。
- 影响：CI Linux 正常，Windows 本地复跑多扫 700+ 文件、结果不一致；版本随 action 漂移。
- 修复建议：正则改 `'^en[\\/]'`、`'^zh[\\/]'`、`'^specs[\\/].*[\\/]results[\\/]'`；`links.yml` 显式 `lycheeVersion: v0.24.2` 并补登 `DEPENDENCIES.md`；去重复 verbose。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；本轮改 `links.yml`）。

### TH-025｜原 W-06｜Medium｜CI `--locked` 未全覆盖，与 R3.3 及三处“一律 --locked”表述不符

- 位置（HEAD `781ef87`）：`ci.yml:88,90,92`；`rules/05/rust-engineering.md:31`；`SECURITY.md:24`；`DEPENDENCIES.md:54`；`GOVERNANCE.md:29`。
- 证据：`cargo install cargo-deny ...`、`cargo deny check`、`cargo install cargo-llvm-cov ...` 三处无 `--locked`；实测 `cargo-deny 0.22.3` 的 `--locked` 必须写在 `check` 之前（写后面报 unexpected argument，exit 2），`cargo deny --locked --offline check bans licenses sources` exit 0。HEAD CI run `52667846752` 的 deny 步骤本身 success，属约束缺失非现存漏洞。
- 影响：manifest/lock 不一致时门禁重解依赖而不报锁文件过期；工具间接依赖漂移。
- 修复建议：`cargo deny --locked check ...`、两处 `cargo install --locked`；`GOVERNANCE.md:29` 本地评审命令同步。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；本轮改 `ci.yml`）。

### TH-026｜原 W-07｜Medium｜sep release 二进制 14.34 MB 超 10 MB 预算，无 cargo bloat 报告与 CI 体积门

- 位置（HEAD `781ef87`）：`rules/05/rust-engineering.md:41-42` R4.4；`rules/adr/0111:20`；`ci.yml:66-67` 只构建不断言；全仓无 `results/t065-bloat.md`。
- 证据：本地 release 实测 `thorndike.exe` 5,494,272 B（5.24 MiB，达标）；`sep.exe` 14,342,656 B（14.34 MB / 13.68 MiB），超预算约 34%–43%。`ci.yml` 无大小测量步骤；`cargo bloat` 只出现于规则文本。
- 影响：R4.4 声明的 CI 判定器实际不存在；体积预算静默超出无偏差记录。
- 修复建议：补 `sep` cargo bloat 报告与裁剪方案（按 feature 裁 `fetch`/`http`/`qchain` 等网络栈）；CI 两个 release 构建后加文件大小断言；如需改预算走新 ADR。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；预算变更需 ADR）。

### TH-027｜原 W-08｜Medium｜sep-core 覆盖率 60% 有 ADR 授权但上游已升 80%，R3.6 缺失且 CI 不看百分比

- 位置（HEAD `781ef87`）：`ci.yml:96-98`；`rules/adr/0136:26`；`rules/05/ci-workflows.md:27,43`；`rules/05/rust-engineering.md:29-34`（R3 从 R3.5 跳到 owner 行，**R3.6 整条缺失**）；上游 `1258da7a` 的 `.github/workflows/rust.yml:206` 与上游 R3.6。
- 证据：ADR-0136 授权 `thorndike-core ≥90%`、`sep-core ≥60%`；上游 2026-12-27 `08affbdaa` 后硬门升 80%（`--fail-under-lines 80`）。本地 `cargo-llvm-cov 0.9.4` 实测：thorndike-core 行覆盖 **90.74%**（余量 0.74pp）；sep-core **73.48%**（距 80% 差 6.52pp；`termbase/render.rs` 38.19%、`termbase/mod.rs` 44.26%）。HEAD CI 只打印 `Finished report saved`，无百分比表，lcov 不上传工件。
- 影响：门槛与上游脱节不透明；90% 门余量极薄；审计拿不到可核可趋势。
- 修复建议：`ci-workflows.md` 写明 60% 为 ADR-0136 本书裁定、上游已 80%；补回 R3.6 或在 §8 明示豁免；CI 改跑 `cargo llvm-cov report --summary-only --fail-under-lines` 或补 summary 并上传短期摘要/lcov；将 sep-core 向 80% 收敛列为回流目标。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-028｜原 W-09｜Medium｜sep-core 三树漂移数字失真（76/14/62 非 74/15），NOTICE/04/BOOK-ADAPTATION 与逐项清单过期

- 位置（HEAD `781ef87`）：`NOTICE:49`；`04-remediation-status.md:9`；`sep-core/BOOK-ADAPTATION.md:7,11-74,86-105`；`AGENTS.md:64`。
- 证据：T0（再基线 161 文件）／T1（HEAD `sep-core/` 164 文件）／T2（上游当前 172 文件）。T1 相对 T0 新增 3 文件（`BOOK-ADAPTATION.md`、`src/atomic_file.rs`、`src/ledger.rs`）、删除 0；161 共有中 85 相同、**76 差异**（全为 `.rs`），剥离 `#[ignore` 行后 **14 纯 ignore、62 其他**。blob SHA 取证：`1a26895` 前为 74/15，`1a26895` 后 75/14，`1cb2385` 后 76/14；`NOTICE` 于 10:20 重写时已过期。`BOOK-ADAPTATION.md:7` `tests/` 写 16 实为 14（`src/` 144 + `tests/` 14 + 根 3 = 161）；62 个非纯 ignore 文件中仅 35 个被点名，27 个未列（如 `src/assembly/codec.rs`、`src/catalog_bundle.rs`、`src/checks/cite.rs`、`src/errors.rs` 等，含 `41ecbac` 的 `hex_lower` 批量改）；`sep-core/README.md` 与 T0 逐字节相同不含本文档；`tests/` 16→14；`AGENTS.md:64` 的 164/3 正确。
- 影响：`NOTICE` 承担 BSD-2-Clause 归属与改动说明，过期数字误导后续再基线与合规审阅。
- 修复建议：`NOTICE:49` 与 04 改为 161→164、76 差异、14 纯 ignore、62 其他；`BOOK-ADAPTATION.md` 改 `tests/` 14、补 27 项与 `hex_lower` 批次；把再基线号在全仓统一写成 40 位 `9c61660f9ef85793d0d4f24c644a20c53045f479` 并注明上游历史重写；建议加可复算漂移脚本/测试，不手抄数字。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-029｜原 W-11｜Medium｜双 crate／双 bin 重复维护代价实测；收敛需用户裁定 ADR-0134

- 位置（HEAD `781ef87`）：`AGENTS.md:46,64`；`rules/00:160,175-176,206,215`；`rules/adr/0134:13`；`specs/081/spec.md:79`；`thorndike-core/src/cli.rs:40-44,97-103`；`thorndike-core/src/termbase.rs`；`SECURITY.md:22`；`rules/05/ci-workflows.md:28`。
- 证据：`sep-core` 86,181 行 `.rs` + `thorndike-core` 26,339 行 = 112,520 行；`cargo tree --locked -e normal,build` 去重：thorndike-core 93 crate、sep-core 110、workspace 148，即保留 `sep` 多编 **55 个 crate**（主要 `ureq→rustls→aws-lc`、`tokio`、`rayon`）；CI 只用 `sep` 跑 termbase 六项与 `check layout`。`thorndike-core/src/termbase.rs` 1,731 行与 `sep termbase` 操作同一批文件，在本书 `sep-cn/term` 剖面 TBX 上 `thorndike termbase check/render` 实测均 exit 1（`E_TB_HEADER` profile 应为 thorndike/term 实际 sep-cn/term、`owner_missing`、`descrip type: view`），fail-closed 不写盘。ADR-0134 裁定 `sep-core/` 为 `git archive` 完全独立副本。
- 影响：CI 长期编译测试完整抓取栈；随二进制交付必败死命令；手工同步 8 万+ 行不可持续。
- 修复建议：方案 A（不违 ADR-0134）保留独立副本＋自动三方补丁重放＋把 C-01/C-11 上游化，并单独申请批准清理旧 `thorndike termbase`（`specs/081` 已列“待批”）；方案 B `git subtree`＋受控补丁队列需补 ADR；方案 C 上游拆 feature 后依赖上游 crate 须用户拍板并立新 ADR 取代 ADR-0134 相关条款。
- 处置状态：设计裁定/后置（需用户裁定架构方案；本次仅记录并维持 clean 兼容）。

### TH-030｜原 W-12｜Medium｜sep clean 严格模式因 html 恒红、target 双模式矛盾、--include-site 死参数、超预算不告警

- 位置（HEAD `781ef87`）：`sep-core/src/checks/clean.rs:11-34,36-55,57-61,106-108,206-219,387-403,461,475,499-548,580-620`；`sep-core/src/cli/mod.rs:157-180`；`rules/05/rust-engineering.md:48-49,54-58`；`rules/adr/0111:20-25`。
- 证据：`PROTECTED_PATHS` 写死含 `html`（本书无），干净 HEAD `sep clean --check --strict` **rc=1** `保护件缺失：html`，违反 R6.4/ADR-0111 双绿（`check junk` 绿）；非缓存 `run` 删除循环不检查 `include_target`（参数未传入），`sep clean --go` 会删根 `target/`；缓存 `run_cache` 候选写 `sep-core/target`，WIP 根 `target/` 不在报告；`--include-site` 为 `_include_site` 死参；非缓存 `Target` 只有 path/kind，缺 R6.3 字段；WIP `state/` 4.33 GB 超 1 GiB 预算，JSON `over_budget:true` 但 exit 0、`warnings:[]`；`eligible` 仍 false（不自动删）。
- 影响：R6.4 不可满足；误删 release 产物；缓存清理找不到真正根 target；预算告警缺失。
- 修复建议：保护路径与候选改读 `rules/layout.json` 或做存在过滤，去 `html`、纳入 `ru/`/`tasks/`/`journal/`；根 `target` 为 Rust 缓存候选并把 `include_target` 传入非缓存 `run`；实现或删除 `--include-site`；补 R6.3 字段；超预算发 `W_CLEAN_OVER_BUDGET`（exit 0 保持）；修订 ADR-0111 本书口径。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；本轮改 fork `sep-core` 的 `clean`）。

### TH-031｜原 W-13｜Medium｜CI 缓存键未含 profile、缓存范围表述与 ADR-0111/R5.2 不一致，周定时未做清缓存净构复验

- 位置（HEAD `781ef87`）：`ci.yml:7-8,47-50,153-156`；`rules/05/rust-engineering.md:47-48`；`rules/adr/0111:21,23-24`。
- 证据：`rust-cache` 钉版 `d1527c8`（v2.9.3）`key` 只是附加在自动键后；自动键含 job id、rustc 版本/host/哈希、Cargo.lock/manifest/toolchain/config 哈希；缓存 `./target` 前会清工作区 crate 自身、增量与超一周产物（缓存依赖产物而非整仓 target）；`ci.yml` `key:` 写 `runner.os + hash(Cargo.lock)`，profile 未入键；线上实测 9 条缓存共 2,917 MB（低于 5 GB）；周一 03:17 UTC `schedule` 存在但无 `if: schedule` 净构分支，照常恢复缓存。
- 影响：防“缓存假绿”的规则承诺未落地；规则与工具机制文字冲突。
- 修复建议：`schedule` 档禁 restore（`lookup-only:true` 或 `cache-targets:false`/新 `CARGO_TARGET_DIR` + 前置清理）并跑全门；或新 ADR 修订 ADR-0111 决策 3 与 R5.2 文字，明确依赖缓存机制与键组成。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA；本轮改 `ci.yml`）。

### TH-032｜原 W-14｜Medium｜本书与上游 ADR 0127+ 大量同号不同义，代码裸引用在本书语境指错 ADR

- 位置（HEAD `781ef87`）：`rules/00:229,212`；`rules/adr/README.md:211`；`GOVERNANCE.md:22`；`sep-core/src/ledger.rs:1`；`sep-core/src/checks/academic.rs:21`；对照 `sep-core/src/cli/ops.rs`、`src/cli/mod.rs` 的“承 SEP-CN ADR-0140”写法。
- 证据：同号异义示例：本书 0134 再基线／上游 0134 LLVM 原生工具链；0135 术语人名库／上游 0135 CI 连红防线；0136 流程规格复刻／上游 0136 I 组只读授权；0138 底本升级／上游 0138 083J 组授权；0140 底本复核／上游 0140 LLM 初译账本；0144 卷四底本／上游 0144 TBX isolate；0145 全局勘误表／上游 0145 cap 每轮上限。`ledger.rs:1` 裸写 `ADR-0140`（实指上游账本）在本书打开《底本完整性复核》；`academic.rs:21` 裸写 `ADR-0139` 实指上游语体核验；本书 `rules/adr/` 内编号本身唯一（170 篇无重复）。
- 影响：按号查依据打开错误决策；回移补丁内 `ADR-0144` 等引用在本书全错位。
- 修复建议：不改历史 ADR 编号，修订 `rules/00` §9.2 与 `rules/adr/README.md` 承认数字不唯一；立引用规则——凡指 SEP-CN 0127+ 必写 `SEP-CN ADR-NNNN`，裸写视为本书；改 `ledger.rs:1`、`academic.rs:21`；加 grep 机检测试拦截未带前缀且主题不符的引用。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-033｜原 C-04a｜Medium｜E-1001 schema 自相矛盾（WIP 已修 schema、未提交）

- 位置（HEAD/WIP）：HEAD `baseline/errata/errata.schema.json` `record_only` 分支 `classification.enum` 仅 `typesetting_only/other`；WIP 同分支加 `slip_typo`（`allOf` 18 个分支），`errata.rs` 常量未变（Rust 本就豁免 `catalog_error`）。
- 证据：标准 `jsonschema` Draft 2020-12 实测 WIP 36 条记录 **0 违规**，E-1001（`catalog_error`+`slip_typo`）合规；HEAD 同法 1 违规即 E-1001。原工作区 `errata check --shards` rc=0、`errata render --merge --check` rc=0。
- 影响：HEAD schema 拒绝合法记录；WIP 修正未提交，外部校验器与 Rust 互不一致。
- 修复建议：提交 WIP schema 与 `errata.md`；按 TH-009/TH-012 把标准 Draft 2020-12 校验接入可复跑 Rust/CI 门（现 Rust 无 jsonschema 依赖；可经 ADR 引入 crate 或在 CI 用钉版独立工具）。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-034｜原 C-04c｜Medium｜transcription_error 无错误串载体，fp==rp 无约束，8 条 notes 仍现在时

- 位置（HEAD/WIP）：HEAD `errata.rs:525-534`、schema `allOf[8]`；WIP `errata.rs:603-614` 原样，`RECORD_KEYS` 未加 `transcribed_text`/`applied_at`，schema `allOf[8]` 仍只约束分类与 `annotation_required:false`。
- 证据：WIP 8 条 `transcription_error` 全部 `first_printing.text == reprint.text == default_text`；构造 `fp!=rp` 记录无约束拦截；`notes` 写“en 的 X 系误读”现在时，而 `en/` 8/8 已是正确串。
- 影响：无法区分“原印错字”与“转录误读”两种证据，历史记录语义不可复核。
- 修复建议：Rust 与 CI 语义校验强制 `transcription_error` 时 `fp.text==rp.text`（Draft 2020-12 无标准跨字段相等关键字，须在 Rust 实现并写进契约）；增可选后转必填 `transcribed_text`、`applied_at`/`applied_commit`；`notes` 改过去时；加 `fp!=rp` 负例单测；历史 8 条回填须逐条回页图核对，不可盲解散文。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-035｜原 C-05、N-07｜Medium｜rounds check 误收 .jsonl、自吃输出；ALTO 文件/词拆分/边注几何与契约漂移

- 位置（HEAD/WIP）：HEAD `rounds.rs:163-166,181-193,1003,1026-1060,1051`；WIP `rounds.rs:165`（仍收 jsonl）、`:55,61`（帮助称只收 *.json）、`:1123`（fileName 仍 JSON 路径）、`:1192-1197`（整行单 String 无坐标）、`:1152,1202`（margin/footnote 全在 PrintSpace）、`:1138-1152`（Page 无 BASEDIRECTION）、`:1143-1191,1206-1242`（page_size/bbox/line_bbox 可选输出）、`:331-346,1115`（W_ 与 E_ 注释不一致）；契约 `rounds-jsonl.md` §2/§3/§5。
- 证据：目录放 `rounds-compare.jsonl` 后 `rounds check dir` rc=1；`rounds compare dir --out dir/rounds-compare.jsonl` 第一次 rc=0、**第二次 rc=1 自爆**。ALTO 夹具输出 `Page` 仅 `{ID,PHYSICAL_IMG_NR,PRINTED_IMG_NR,LANG,WIDTH,HEIGHT}`、无 `BASEDIRECTION`、`fileName="alto/r1.json"`、4 个 `<String>` 各含整行、4 块全在 `PrintSpace`；非法 `bbox` 被静默忽略；新字段未入契约字段表与 `rounds check` 形状校验。（本轮环境无 `xmllint`/`lxml`，未独立重跑 XSD，如实标注。）
- 影响：下游按契约取 `Page@BASEDIRECTION` 失败；消费者无法用 `<fileName>` 定位页图；整行无词级几何与边注混正文降低 ALTO 可用性；契约/代码再次漂移。
- 修复建议：目录递归只收 `*.json`（保留显式单 `.jsonl` 文件输入并同步帮助与契约 §1）；`<fileName>` 取 `layout.source_image` 或缺省告警；按空白拆 `<String>` 并用 `<Space>` 分隔，仅在有权坐标时输出词级坐标，不臆造词宽；`margin` 块映射边注页位置；`Page` 补 `BASEDIRECTION`；`page_size`/`bbox`/`line_bbox` 入契约并做形状校验（非法报错）；修 `:1115` 注释与 §5 声明。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-036｜原 C-06｜Medium｜rounds check 与契约 4 处失配，另有 languages 空数组、printed_page 空串、退出码偏差

- 位置（HEAD/WIP）：WIP `rounds.rs:226-230,248-266,305-318,437`（同 HEAD 对应行）；契约 `rounds-jsonl.md` §2/§3/§6。
- 证据：`blank` 最小夹具（省 languages/scripts/layout）rc=1（仍强要非空）；`running_head:"center"` rc=1 `E_ROUNDS_HEAD`（现网 22 份真实轮次全用 `{left,center,right}` 对象）；`margin_headings:123` rc=0；块与页 text 同为 `" magic"` 时顶层被 `trim()` 成 `"magic"` 误报 `E_ROUNDS_PAGE_TEXT`（rc=1）；`languages: []` 以 rc=0 通过（契约写非空）；`printed_page:""` 被 `req_str` 拒（契约仅写必填 string）；非法 JSON rc=1 而契约 §6 写 3。
- 影响：契约、真实数据与工具三方不一致，合法空白页/字符串页眉被误拒，非法字段反被放行。
- 修复建议：**以改契约对齐现网为主**——`languages/scripts/layout/blocks` 仅 `status=="ok"` 必填非空；非 ok 缺省给默认空值、给出则验类型；`running_head` 契约改为 `{left,center,right}` 对象结构（Rust 可宽容字符串归一）；`margin_headings` 实现数组校验或删字段；`req_str` 对 text 不 trim；`printed_page` 允许空串（无印刷页码页合法）；退出码按 TH-016 统一（建议 3）；补契约正反例与夹具测试。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### TH-037｜原 C-07｜Medium｜LCS 仍为全二维矩阵，内存与耗时随词数平方增长

- 位置（HEAD=WIP）：WIP `rounds.rs:667-711`（`dp` 在 `:671`），`similar_ops` 被 `text_diff` 每对轮次调用；HEAD `rounds.rs:591` 同实现。
- 证据：debug 二进制单对（2 个 ok 轮）全异词序列：3,000 词 1,111 ms／矩阵 36.0 MB；6,000 词 4,198 ms／144.0 MB；9,000 词 11,284 ms／324.1 MB（另加 n+1 个 `Vec` 头）。`compare_page` 对 N 个 ok 轮做 N−1 次与 base 比较，每对重分配释放整矩阵；根 profile `panic="abort"` 使分配失败直接 abort。交叉复核曾称 WIP 已移除 `Vec<Vec<u32>>`，与 core 对 WIP 源码逐行核对及实测不符，以 core 为准（见 §7）。
- 影响：大页或异常长文本可能使工具 OOM abort（无结构化错误），耗时线性放大。
- 修复建议：改 Hirschberg 分治线性空间或两行滚动 DP＋Myers diff；设页级词数护栏（超限先分句/分行锚点切块，超硬上限报 `AppError::Data` exit 3 而非 OOM）；保留 `text_diff` 分类语义做随机小样本差分等价测试。
- 处置状态：整改中（隔离分支实施，待合并回填 SHA）。

### 2.3 Low／信息项（9 条，紧凑表）

| 统一编号 | 原编号 | 严重度 | 位置（HEAD/WIP 分开） | 证据与影响 | 修复建议 | 处置状态 |
| --- | --- | --- | --- | --- | --- | --- |
| TH-038 | C-13 | Low | HEAD=WIP `cli.rs:41-44,98-103`（Termbase 仅 Check/Render，无 --out/--dry-run）；`termbase.rs:900-912` 硬编码写 `zh/shu-yao` 无关，实为 `zh/shu-yu-biao.md`/`ren-ming-biao.md`；`termbase.rs:70-74,382-390` 剖面门 | `--help` 未标退役；`sep-cn/term` TBX 实测 exit 1 `E_TB_HEADER` fail-closed 不写盘；`sep` 为独立二进制，CI 门禁走 `sep termbase`。影响：退役歧义命令随二进制分发 | 按 ADR-0135/0172 标退役（默认 `E_TB_RETIRED` 或 `--allow-legacy-profile`）并改 `--help`；若保留则加 `--out <DIR>` 与 `--dry-run` 及 clap 单测 | 整改中（隔离分支实施，待合并回填 SHA；整体退役需 ADR 裁定） |
| TH-039 | C-14 | Low | HEAD=WIP `content.rs:93-101`（9 处 `LazyLock` 正则 unwrap）、`checks/pages.rs:16,18,21`、`checks/summary.rs:17,21,25`、`checks/transcription.rs:20-27,639`；`sep-core` 存量大头在本 fork 外 | 非测试 unwrap 均为静态正则/受正则保证的 `cap.get(0)`，不随输入 panic；WIP 未清理也未新增裸 unwrap；`sep-core` 约 846 处主体属 SEP-CN 核心分册 | 不为消数字机械改动常量正则；新代码禁输入路径裸 unwrap（可加 lint/评审约定）；无需占用并发写域返工 | 设计裁定/后置（长期约束新代码；存量静态正则常量不返工） |
| TH-040 | N-14 | Low/Medium | HEAD=WIP `checks/pages.rs:16-17`（`MARKER_RE` 只匹配 `p.N`）；`checks/doc_size.rs:61-65`（files 含豁免）；`checks/quotes.rs` 主循环不掩蔽 HTML 注释 | 真仓 `<!-- p.` 17 处、`<!-- scan.` 6 处；`check repo` markers 17 而 transcription markers 23；scan.N 拼错/错配不被 pages 查；`rules/00` §2.4 并列定义两类锚点。影响：前页/插页锚点配对缺门；`files` 统计口径略虚；注释内直引号可误报 | 先定 `scan.N` 在 `zh/` 的脚注键规范再扩 `MARKER_RE`；过渡期先把 `scan.N` 纳入重复锚点检查；`doc_size` files 计数移到豁免过滤后；quotes 掩蔽 HTML 注释 | 整改中（隔离分支实施，待合并回填 SHA；本轮改 `checks/pages.rs`） |
| TH-041 | N-17 | Low | HEAD=WIP `lib.rs:21-33`（13 模块全 pub）；WIP `cli.rs:99-102,145,338-355`；`rounds.rs:55,61` | R1.4 默认 `pub(crate)` 未执行；`All 聚合八项` 过期（WIP all 10 项/repo 9 项，HEAD all 9 项/repo 8 项）；`parse_all_check_subcommands` 漏 `summary-build`/`fb2`；Termbase help 未标退役；rounds 帮助称只收 `*.json` | 帮助文本与 doc 按实际同步；补单测漏项；公共模块收窄属破坏性 API 变更，另立 ADR 或保持现状 | 整改中（隔离分支实施，待合并回填 SHA；公共 API 收窄设计裁定/后置） |
| TH-042 | N-18 | Low/Medium | HEAD=WIP `wm.rs:1507-1534`（连续 5 个解码失败 `continue`，`:1532` 样本短 `continue`）；报告 `:1613-1625` | `baked_pages_checked` 仅在整页比对后 +1；跳过页无计数/告警，损坏图像流只要页数/页框/资源检查过即可能 `ok`；无 `skipped_pixel_pages`。影响：像素一致结论覆盖不到损坏页 | 报告加 `skipped_pixel_pages` 与 `pages_total/baked_pages_checked/skipped_non_cleanable/skipped_unreadable` 四数守恒；非豁免跳过计入问题或非零告警；补“图像流损坏→判红”单测 | 整改中（隔离分支实施，待合并回填 SHA；本轮改 `wm.rs`） |
| TH-043 | W-15 | Low | HEAD `781ef87` `rules/adr/0172:3`；`AGENTS.md:52`；`04:33`；`tests/adr_index.rs:26-39,49,81-110,155`；`rules/adr/README.md:9,15-19`；原工作区未跟踪 `0170-*`、`0171-*` | `0172` 已入库（`23c683b`）；`0170`/`0171` 未跟踪，main 编号跳空且 0172 引用不存在文件；HEAD 实为 170 篇，`AGENTS/04` 写 169；`adr_index` 只断言 `>=160`、不查连续性；README 映射漏 `已被取代`/`提议`；`header_status` 用 `find("状态")` 有误读面；0170/0171 在 WIP 时测试 3/3 绿 | 协调持有会话 `git add` 0170/0171 与 README 两行并推送；169→170 或不写死数字；README 补两别名、模板统一；`header_status` 收窄到状态标签行；分配新号先查远端/占位 | 整改中（隔离分支实施，待合并回填 SHA；WIP 文件由持有者提交） |
| TH-044 | W-16 | Low | HEAD `781ef87` `checks/doc_size.rs:11-57`；`sep-core/src/checks/doc_size.rs:8-19,53-86`；`rules/01:160-163`；`rules/00:167`；`thorndike-core/src/cli.rs:179-181` | 两套判定器扫描面/豁免/`rules/00` 阈值不同（thorndike 版 `00` 算规则文件 300 行/30 KiB，sep 版不算吃 1000 行/100 KiB）；`rules/00` 实测 235 行 **30,714 B**，距 30,720 B 仅 **6 字节**；全仓 9 个 tracked `.md` 超 1000 行/100 KiB（`zh/shu-yu-biao.md` 10,179 行/2,090,425 B、`zh/ren-ming-biao.md` 5,126 行/1,389,016 B、两 SUMMARY 约 119 KB/118 KB、`*.tpl.md`、`ru/` 4 个 FB2 转换章如 `04_Galen/00_Galen.md` 228,236 B 等），均因不扫而未被检查；ADR-0004 适用范围大于实际扫描面 | 明确 `thorndike` 版为唯一实现并改 `rules/01:162` 门禁名；`rules/00` 给独立预算（如 400 行/40 KiB，走 ADR）或拆节；ADR-0004/`rules/01` 补 `*.tpl.md`、`ru/`、SUMMARY 豁免与扫描范围 | 整改中（隔离分支实施，待合并回填 SHA；预算调整需 ADR） |
| TH-045 | W-17 | Low | HEAD `781ef87` `rules/01:95,99-103,162`；`rules/00:204,209`；`rules/05/rust-engineering.md:73`；`layout.json:395-415`；`sep-core/src/checks/layout.rs:119-229,253`；`junk.rs:64-75`；`thorndike-core/src/checks/junk.rs:88` | `sep check layout` HEAD/WIP 均 exit 0、L1–L4 空；`rules/01:99-103` 仍指不存在的 `tools/check_junk.py` `ROOT_ALLOW`；继承表旁误导性“同源”说明；`rules/00:209` 与 R8.4 称“本书无 tools/”，但 `tools/data/` 存在且 `layout.json` 已登记；`python-zero`/`py-manifest` 不在 CI（但 tracked `.py` 由 `check junk` 拦住）；L4 未知子目录仅告警不失败；WIP 新增 `specs/088` 未登记 `specs/README.md` 而 layout 仍绿；`known_subdirs` 含可疑 `execution-log`；`target-dir=sep-core/target` 表述与实际 `.cargo/config.toml` 不符 | 清理 ROOT_ALLOW 表述指向 `layout.json`；修正“无 tools/”为“仅有 tools/data 复用 JSON”；注明 python-zero 门禁归属；`specs/README.md` 漏登改硬错或汇总告警；修 `execution-log` 项；统一 target 文案 | 整改中（隔离分支实施，待合并回填 SHA） |
| TH-046 | W-18 | Low | HEAD `781ef87` `rules/05/ci-workflows.md:4,12-14,17,50,52`；`GOVERNANCE.md:30,53`；`AGENTS.md:13,64`；`rules/00:191,227`；`specs/083/.../audit/00-INDEX.md:3,10` 与三册 `:8,10`；`rules/05/tools.md:125-127` | `ci-workflows.md:13` 仍写 links.yml 只报告不阻断、触发缺 PR，漏 scorecard `workflow_dispatch`；默认面基线 44,068/120 已涨至 45,369/188；`ci-workflows.md:50,52` `cargo run ... -- check repo/all` 实测 **exit 101**（虚拟 workspace 两 bin，需 `--bin thorndike`）；再基线 AGENTS 两次/`rules/00` 五次 `8428aacd`/`GOVERNANCE` 只列三次互相矛盾；三册第 10 行引用不存在的 `2026-12-30-implementation-log.md`，第 8 行“不入库”与已入库事实相反；原 368 行单文件从未入 git；`bunx markdownlint-cli2` 缺 `@0.25.0` | 更新 ci-workflows 行、补 `--bin thorndike`；统一再基线叙述（规则面第五次 8428aacd，sep-core 代码副本第四次完整 SHA 9c61660f9…）；`GOVERNANCE` 补 0134/0157；修三册死文件名与位置描述；`tools.md` 补版本钉值 | 整改中（隔离分支实施，待合并回填 SHA；本轮改 `rules/05/ci-workflows.md`） |

## 3 WIP 未提交改动专项评估

### 3.1 结论

1. **不可原样提交**：WIP 在 HEAD 已绿的基础上把 `fb2` 并入 `check repo`/`check all`，但跳过判据只看已跟踪的 `baseline/ru-sources.json`，不看渲染必需的 `_sources/*.fb2`；净克隆/CI 下 `thorndike --json check repo` 实测 **exit 2（`E_INPUT: fb2: 无法读取 _sources/1.fb2`）**，`tests/cli.rs::real_repository_governance_checks_pass` 实测失败。推送即令主仓 CI `quality` 必红（TH-001）。
2. **WIP 已真实改善但未提交/不完整的项**：C-02 三类假共识已修（第 4 小项上标未修，且新引入 N-04/N-05/N-06）；C-04a schema 已修（标准 schema 36 条 0 违规）；C-04d 三字段进入 schema/Rust/契约/spec 但新分支写错；C-08 `foreword_path()` 与 3 单测、`ru/` 与 `ru-paragraphs.jsonl` 已重渲一致（但新门禁必红）；C-05 仅新增可选 `page_size`/`bbox` 输出；C-07 未改算法；C-06 四项未改；C-10 仅文档/`l1-not-applicable.json` 撤销，台账未落盘。
3. **WIP 测试与构建实测**：WIP `cargo build`、`clippy --all-targets -D warnings -D unsafe_code`、`fmt --check`、`cargo doc -D warnings` 全绿；`--lib` 347 过 0 败 1 忽略（`witness::tests::debug_dump_spans`）；全目标 `tests/cli.rs` 8 过 1 败（即 TH-001）。HEAD 全目标 lib 325 + cli 9 + adr_index 3 + json_validity 1 + tei_cli 2 = 340 过 1 忽略。真数据只读命令（原工作区）`fb2 render --check`、`errata check --shards`、`errata render --merge --check`、`rounds check` 全 rc=0；`content check` 默认/指定卷 rc=2。
4. **提交卫生**：WIP 约 110 项 `git status` 变更（101 个已跟踪文件修改；含大量 ADR 仅 `-`→`*` 或补末尾换行的机械改动、约 40 篇旧 ADR 补换行），另有未跟踪 ADR-0170/0171 与 `specs/088`。应拆分为“工具代码修复／契约与 schema／台账数据／纯格式再基线”独立提交，切勿一锅端；务必 `git add` 0170/0171 否则 `tests/adr_index.rs` 提交后变红。

### 3.2 WIP 文件逐个评估

| WIP 文件 | 规模/性质 | 复核结论 | 关键问题与建议 |
| --- | --- | --- | --- |
| `thorndike-core/src/rounds.rs` | +381 行（交叉复核对原工作区 diff 记 +465 行规模） | 修 C-02 三类假共识；新增可选 ALTO bbox/page_size；新增 `fold_apostrophes`、`fold_space_before_superscript`、多重集与约 23 个单测 | TH-013/TH-014/TH-015 计数口径、断词撇号边界、签名碰撞；TH-035/TH-036/TH-037 原问题大多未动；补排列不变性/跨块反例/C-06 负例测试 |
| `thorndike-core/src/errata.rs` | +427 行 | 三读链三字段解析、人读表“裁定主体”列可用；36 条 legacy 向后兼容 | TH-002 schema 与 Rust 4 组分歧；TH-012 同源核对仅 7 项且未入 CI；TH-008 恒假分类死代码；本地 `write_atomic` 重复无重试 |
| `thorndike-core/src/fb2.rs` | +87 行（另一审计记 +90） | 前言路径根因修好、3 单测到位；本机真数据 `--check` 全绿 | `run` 跳过条件写错引发 TH-001；`render_all` 整读 FB2；非 `--check` 写盘非整体事务 |
| `thorndike-core/src/cli.rs` | +11 行 | 加 `CheckWhat::Fb2` 并接 `All`/`Repo` | 直接触发 TH-001；`parse_all_check_subcommands` 未补 `fb2`/`summary-build`；注释“聚合八项”过期 |
| `thorndike-core/src/content.rs` | +29 行 | 放宽 `pending` 表缺 `render_locator` 并配 1 测试（同测还改了 `layout.jsonl` 的 `content_status`/region status） | 与 `content.schema.json`/`content-forms.md` 失同步（TH-022）；为未落盘且有字段错误的草稿改核心校验器，因果倒置 |
| `baseline/errata/errata.schema.json` | +166 行 | 修 C-04a 有效；加三字段与条件分支 | `allOf[17]` 写错、`escalation` 必填性与 Rust 不一致、未禁 `errata_page` 反向使用（TH-002、TH-008） |
| `baseline/errata/errata.md` | 与 `errata render --merge` 一致 | `--merge --check` 实测 rc=0 | 可提交性取决于 `errata.rs`/schema 先修好 |
| `baseline/ru-paragraphs.jsonl`、`ru/` | `ru-paragraphs.jsonl` 有改；`ru/` 与 HEAD 一致（未列 M） | `fb2 render --check` rc=0（26 文件、1372 段、matches:true）证明工作树自洽 | HEAD 的错在前言缺席/清单指向章目录；与 ADR-0170 提交同步 |
| `rules/adr/0169-*.md` | 追加“方案 A／第四步判据事故修复／第五步 ALTO”记录 | 诚实记录假共识根因（单向差集+BTreeSet） | 早期“批 A 实测收敛”表与后文最终成果并存；“上标/引号直弯仍阻断”与“静默归一”口径冲突；`AGENTS.md:60` 未限定条件（TH-014） |
| `rules/adr/0170-*.md`（未跟踪） | accepted；声明门禁并入与 J1–J3 改判部分完成 | 路径修复与测试落实；但“登记缺失时跳过”未覆盖“登记在库而 FB2 源缺失”的 CI 场景；验证表 `check repo ok:true` 仅在有 `_sources` 本机 | 提交前 `git add`；补写源缺失跳过规则与 J1–J3 恢复条件 |
| `rules/adr/0171-*.md`（未跟踪） | accepted；声明 schema 同源 | 三字段入契约/schema/Rust 方向对；“不再漂移”被 4 组反例证伪，同源检查未入 CI | 修订补记把 `schema_checks` 从形式 7 项改为实质覆盖；`git add` |
| `rules/adr/0172-*.md`（已入 HEAD） | 声明 C-03 等已落地，`errata`/`rounds`/`fb2`/`content` 属并发写域后置 | 与 HEAD 核实吻合（C-03、ADR 状态测试、JSON 测试已在 HEAD） | 真正风险是 WIP 未收口即被提交，以及文档超前“已完成”表述 |
| `specs/088-*/spec.md`（未跟踪目录） | 状态写“已批（2026-12-30）”，规划 T-1～T-5 | 纯立项规格；代码中无 `Write`、`--validate`、`lane` 与相关错误码 | 门 1 路径自相矛盾、`output_sha256` 循环自指、续注启发式、`state/` 不可证；见 TH-017 |
| `results/2026-12-30-*` 与 `vol4-p261-table/` | 5 个 `.md` 报告＋1 结果目录 | 记录 L1 撤销、V1.2 批 A 作废重做、J1–J3 改判等事实 | 多处“立即落台账/已建台账/门禁同源”超前；入库 `rounds-compare.jsonl` 仍指旧批（TH-023） |

### 3.3 并发写域（本轮不得由整改分支直接改写）

按 `rules/00` §3.5/§6、`spec.md` lane 写域段（ADR-0147）与 ADR-0172 第 8 条：

- **并发会话/主会话单点写域**：`thorndike-core/src/cli.rs`、`rounds.rs`、`errata.rs`、`fb2.rs`、`content.rs`；`baseline/errata/`（`errata.jsonl`、`errata.md`、`shards/`、`errata.schema.json`）；`baseline/transcription/**`；`baseline/ru-paragraphs.jsonl`；`baseline/toc.json`；`en/`、`zh/`。原工作区 `git status` 显示这些文件已有大量并发未提交改动，直接覆盖会丢他人工作。
- **本轮可独立小步处理（不在 WIP 清单，仍需先确认无他人打开分支）**：`checks/toolchain.rs`、`summary.rs` 与 `checks/summary.rs`、`wm.rs`、`witness.rs`、`checks/pages.rs`、`util.rs`；`links.yml`、`ci.yml`、`rules/05/ci-workflows.md`；fork `sep-core` 的 `clean`/`tbx`/`v2`/`render`。`util.rs` 被全部并发域依赖，保持签名不变、行为兼容，最适合先合。
- **建议落地次序**：①先合工具内部修复（`util::write_atomic` 自建父目录并收敛重复写实现、`wm` 碰撞与原子保存、`toolchain` 绕过/误报、`summary`、`pages`、`links.yml`/`ci.yml`）；②由写域持有者收口 WIP：先修 TH-001 使 `check repo`/`cargo test` 回绿，再修 TH-002/TH-012 与 C-06 契约对齐及 TH-013/TH-014；③契约与数据同提交：TH-011 的 vol4 台账与 schema 同步、TH-023 重生成 compare、补 `git add` 0170/0171、同步 `AGENTS.md`/`ren-wu-shu-001.md`/`tasks.md`/`spec.md`。

## 4 fork sep-core 与上游漂移量化表

### 4.1 三树规模与差异

| 指标 | T0 上游再基线 `9c61660f9` | T1 本仓 HEAD `781ef87` | T2 上游当前 `1258da7a` |
| --- | ---: | ---: | ---: |
| `sep-core/` 跟踪文件 | 161 | 164 | 172 |
| `.rs` 文件数 / 行数 | 151 / 83,959 | 153 / 86,181 | 162 / 107,989 |
| `src/` 全部文件 | 144（142 rs + 2 数据） | 146（144 rs + 2 数据） | — |
| `tests/` 全部文件 | 14（9 rs + 5 fixture） | 14 | — |
| 相对 T0 本地新增 | — | 3（`BOOK-ADAPTATION.md`、`src/atomic_file.rs`、`src/ledger.rs`） | — |
| 相对 T0 删除 | — | 0 | — |
| 与 T0 共有文件：相同／有差异 | — | 85 相同／**76 差异**（全为 `.rs`） | — |
| 差异中纯 `#[ignore]`／其他 | — | **14／62** | — |
| 相对 T2：上游独有／本 fork 独有 | — | 上游独有 **10**／本 fork 独有 **2** | — |
| 与 T2 共有的 162 个文件中内容不同 | — | **134（82.7%）** | — |

### 4.2 上游未回流修复清单（抽查逐代码核实，详见 TH-006）

| 上游提交（日期） | 上游修复内容 | 本 fork 状态与影响 |
| --- | --- | --- |
| `3a7569a5b`（12-28） | `termbase/render.rs` 暂存节尾空行，修复追加行落到 Markdown 表格外 | 未回流；T1 `render.rs:106-110` 直接追加，新增/改名记录可断表；CI `render --check` 与 markdownlint ignores 均不拦 |
| `8f8c975d`（12-30）P0-3 | `deprecated` 条目不再进渲染表；`render_text` 返回 `Result` | 未回流；T1 只按 section/used 过滤；本书当前 terms/persons `deprecated` 为 0，未触发 |
| `8f8c975d`（12-30）P1-2 | persons 固定 profile `subjectField` 为“人名”且 `definition` 非空 | 未回流；每天跑的 `sep termbase check --kind persons` 少一道防假绿门；当前 4,934 人名未漏 |
| `7572be0a`（12-30） | 新增 TBX `isolate` 状态；render 只排 `deprecated`、`isolate` 照常渲染 | 未回流且前向不兼容；上游 `terms.tbx` 实测 7 条 `isolate`，本 fork 为 0，同步即 `check`/`v2` 红 |
| `7572be0a`（12-30） | golden 回放 `compare_mode="shape"` 与 `ShapeRules` | 未回流；T1 `golden.rs:203` 只支持 `canonical-json` |
| `2b24ea4b5`（12-27） | golden 回放标志改 `thread_local!` + `Cell<bool>` + 递归守卫；新增 `sep check golden` 门入 `checks/all.rs` 与 `cli/check.rs` | 未回流；T1 `golden.rs:25` 仍进程级 `AtomicBool` 有测试竞态；`check` 矩阵少门 |
| `10528dfd7`（12-29） | `check terms` 登记表解析跳过围栏代码块 | 未回流；T1 `terms.rs:118-121,219-222` 只判 `starts_with('\|')` |
| `97e5ade6a`（12-29） | `HEADER_WORDS` 扩 28 词并改用 `is_header_row` | 未回流；T1 为 17 词表与首格过滤，有丢行风险 |
| `4c2fa2341`（12-26） | `academic norm_rel` 对相对路径加 `path.exists()` | 未回流；T1 `academic.rs:174-178` 仍 `root.join(path)`，相对 `--root` 路径前缀重复 |
| `090388ed8`（12-28） | `false_positives` 测试临时目录改 pid + 原子序号 + 随机/纳秒 | 未回流；T1 用纯墙钟纳秒并先删目录，Windows 并发可能撞名假红 |
| `bca4941b3`（12-27） | `check academic` 的 `EXCLUDE_DIRS` 加 `translations` | 未回流；本书无该目录，业务影响小 |
| K3 三批（`07746e871`/`292696f40`/`9f1e3ca6b`，12-28） | 合计 206 项缺陷修复（high 19 全清、medium 103、low 69）与大量回归测试 | 整体未回流；T1 `assembly/codec.rs` 相对 T0 仅 1 行 `hex_lower`；上游 `.rs` 10 天 +24,030 行 |
| `dd02c9fc`（12-30） | 上游 TBX 判例数据、`d3-collisions.tsv`、语料测试 fmt 折行 | 不属通用代码缺陷；随数据/测试快照同步处理，不计入遗漏 bugfix |

反向独有（合并上游时绝不能整目录覆盖丢失）：C-01 `sep check` 默认只读（`write_reports` 字段，`--write` 才刷新；上游 `terms.rs:1068-1075,1211-1214` 默认无条件 `write_all_reports`）；C-11 `sync_guard` 真实 `git patch-id --stable` 与 `git rev-parse --git-path` 探测（`src/sync_guard.rs:141,89`）；ADR-0141 本地安全补丁（`src/atomic_file.rs`、`http.rs` 域名/https_only/错误不吞空体、TBX 写锁与 `let _` 吞错修复）；上游 10 个独有文件与 tests。

## 5 既往 083 整改复核摘要

### 5.1 复核范围与总判定

- 复核对象：`specs/083-full-audit-and-remediation/results/2026-12-30/audit/` 的 `00-INDEX`、`01-summary-and-baseline`、`02-findings`、`03-roadmap-and-evidence`、`04-remediation-status`、`05-regression-guard` 与 `implementation-log.md`、`consolidated-metrics.json`。
- **SHA 可达性**：从 `04-remediation-status.md` 与 `implementation-log.md` 提取 47 个唯一十六进制 token，其中 **36 个 commit 对象全部存在且全部是各自所属仓 `origin/main` 的祖先**（等价已推送远端 main）；0 个本地未推、0 个不存在。其余 2 个为 ruleset ID、9 个为 Actions run ID；另 `9c61660f9` 是上游再基线提交，不在当前 SEP-CN main 祖先链（上游 12-23 重写历史），短 SHA `git fetch` 报 `couldn't find remote ref`，完整 40 位 SHA 可拉取已实测。补查 00–03/05 分册 4 个短 SHA（`1359f015`、`1b60b2fd`、`6b9da42`、`6bff9591`）亦均在各自仓 main。跨仓归属样例：主题 `ff82d6c`/`8161a48`/`e65d68d`、壳仓 `5a93c8c`/`0221f21b` 出现在 Thorndike 审计文档中，须按所属仓查。
- `04` 标称“S-05 已修（静态验证）”如实，但当时未真实发版；今日复核补出“对外 `@v3` 仍停留 44 个提交前旧链”（属站点卷，见 SITE-054）。

### 5.2 复核成立（无虚报）

| 条目 | 复核结论与证据 |
| --- | --- |
| C-01 | 成立：`1a26895` 在 main，`sep check terms --write` 才刷新，CI run `52667846752` 绿 |
| C-03 | 成立：`64722bf`/`bfe8726` 在 main；`summary.rs:227-254` 拒控制字符、写 `<!-- summary-links: N -->`；残留假绿见 TH-020 |
| C-09 | 双登记已清除：`registry.json` `copies` 47、`excluded` 1、交集 0；残留 `counts.archived=45`、`by_volume.copies` 加总 45 与 47 口径未注明（`textfree_dir` 死路径、无 `cross_witness`） |
| C-11 | 成立：`209cab2`、`1cb2385` 在 main，`qchain` 真实执行器名、`sync_guard` patch-id + `--path` |
| C-12 | 口径说明成立（`sep check quotes` 与 `thorndike check quotes` 不同判据，前者 120 处、后者只扫 `zh/` 为 0） |
| C-13 | 部分：`SECURITY.md:22` 如实描述无 `--out`、直接原子替换两表；余项未做（TH-038） |
| C-15 | 本地 `state/trial/preview_v1.md:19` 已改为 `E. B. Havell`，但 `297cd95` 只提交试金石报告 `+5` 行改判注记，原文件不入 Git（NC-13） |
| D-01/D-03/D-04/D-05 | 成立：`toc.json` `paths_count=351`、`max_path_len=186`、`section_files_count=17`；008/013/058 `spec.md` 已建并入索引；`AGENTS.md:64` 10,032／4,934／164 与 TBX 实测一致 |
| D-07 | 门禁实质成立且非空转：170 篇头/索引一致；按 `canonical_status`/`header_status` 原逻辑 Python 复算状态不一致 0；测试源码非空转（缺状态/不可归一直 panic，双向核对索引） |
| D-08 | 成立：`textfree-check-vol1.json` 已改名 `.partial`（1,024 B 原样），json_validity 绿 |
| L 组（法律） | 当前 main 与用户指示撤回后一致：`RIGHTS.md:3` 不施加发布限制、`:53` 记录 10:54 删除 A/B/C 边界；`ru/README.md` 保留“仅内部校对”事实说明；`legal-assessment.md:17,50` 美国 V–VI 为 2037-01-01。小笔误：`01-summary-and-baseline.md` X 组首条写 2036，与 2037 差一年/口径混写 |
| P-02 | 成立：`layout.json` 50 项、15 个容器有 index/index_exempt，`ci.yml:114` 有 `sep check layout`，HEAD CI run `52667846752` 该步 success（注意与主题 `gates` 21 条是不同对象） |
| P-03 | 成立：四仓 `default_workflow_permissions=read`、`can_approve_pull_request_reviews=false`、`allowed_actions=selected`、`sha_pinning_required=true`；Thorndike 白名单含 `oven-sh/setup-bun` |
| P-04 | 成立：主仓 ruleset `30306175`（name `main`）`enforcement=active`，规则仅 `deletion` 与 `non_fast_forward`，无 `required_status_checks`，`bypass_actors=[]` |
| P-05 | 成立：lcov 写 `target/llvm-cov/*.info` 不上传；`format.yml:3-5` 注释把 Rust 格式硬门归 `ci.yml` 与代码一致 |
| P-06 | 存量成立：`5ce1f94` 已修 42 条死链，干净快照 `rules/` 758 个相对链接 0 断链；但 P-01 门禁从未运行（见下） |
| S-06 | 成立：`tiny_http 0.12.2`、cargo `/tools` Dependabot、`cargo deny` advisories 在 CI |
| 其他 | `implementation-log` 所称 `1cb2385` CI 绿属实（check-runs `Rust quality, tests & coverage` 与 `Windows gnullvm` success），但引用的 run `52628447646` 实为 OpenSSF Scorecard（NC-12） |

### 5.3 查出的账目与归属失真（交叉复核 NC 项）

| 编号 | 严重度 | 结论与证据 | 处置 |
| --- | --- | --- | --- |
| NC-04 | Medium | `02-findings.md` 48 条（L4、P8、C18〔C-04a–d 各计 1〕、D8、S10），D 组为 D-01…D-08 无 D-09；`04` 表完全无 `D-02`（全文 0 命中），却列 `D-09｜信息项｜无动作`；另漏 P-07、P-08。D-02 是 S3 状态机四套并存/journal/tasks 空壳/version_pin 问题，`implementation-log:48` 自己提过其未提交，属制表遗漏 | 删虚构 D-09，补 D-02 真实行（如实写未处置/并发写域未提交），补列或表头注明 P-07/P-08，修正计数口径 |
| NC-05 | Medium | ①D-06：`04` 称 ADR-0159 废止 OCR1/OCR2 成对条款“已在工作树同步”，实测 WIP `spec.md:5,209`、`ren-wu-shu-001.md:7,68,189` 原成对条款未动，仅 `spec.md:49` 的 D-14 表格行早有取代注（HEAD 已存在）；②C-14：04 写“由并发会话处置”，WIP `content.rs` 33 行 diff 全为表格 `render_locator`、删 unwrap 行数 0，`sep-core` 零修改，原问题主体是 `sep-core` 约 846 处 unwrap；`AGENTS.md:52` 一处写后置；③C-05/C-06：`collect_dir_at` 等零 diff、ALTO `<Space>`/`Margin`/`fileName` 零新增、C-06 四项代码与契约行零 diff；④V1.2 共识口径：`spec.md` rev 12 与 `v12-batch-a-void-and-redo.md:54` 写 `consensus_pages: 7`（且 compare 前先做 7 处裁定清单替换），同工作区 ADR-0169 追加段写 `consensus_pages → 2`（scan 60/61 真共识） | 按真实 diff 修正状态标签：C-14 未启动/后置、D-06 未同步、C-05 仅 ALTO 尺寸/坐标子项有改、C-06 未见对应修改；共识分别标注“未施裁定盲读 2/7”与“施加裁定后 7/7” |
| NC-06 | Medium | `links.yml` 建仓以来 `runs total_count=0`（从未跑过）；`on` 只有 `schedule`（每月 15 日 18:00 UTC 只报告）、`workflow_dispatch`、`pull_request`；仓内 open PR 0 且 ruleset 不强制 PR，直推 main 不触发 PR 档。存量 42 死链已清属实 | 把 `--offline` 站内链接检查加入每次 main push 必跑 CI（或 `check repo`），`links.yml` 增 `push: branches:[main]`；保留外链月调度只报告；改后 `workflow_dispatch` 实证 |
| NC-10 | Low | `consolidated-metrics.json` `head_commit` 为整改前 `6b9da42`，仍含 `missingSpecMd`、`jsonErrors`、`copies_len=48`、`adr_statusMismatch` 16 项等已修状态；`head_tracked_total` 2064 vs 当前 2079；`offline_prod` 的 `missingH1/missingHtmlDir/cspIssues` 三项 2471 实为 `/zh/` 别名跳转页计入内容页的口径噪音 | 元数据标 `snapshot_note` 时点快照，`04:3`/`00-INDEX` 改“以 main 实测与提交号为准”；对别名计数加口径注 |
| NC-11 | Low | `04:33`、`AGENTS.md:52` 写 169 篇，实为 170 篇；主题 `gates.toml:13` 注释写 20 实为 21（站点卷） | 改 170 或不写死数字（以测试动态校验为准） |
| NC-12 | Low | ①`implementation-log:68` 把 run `52628447646` 当 CI，实为 OpenSSF Scorecard；②主题模板注释 `specs/079/contracts/toc.md` 路径不存在（主题卷）；③跨仓裸 `specs/086` 等 | 改引 `1cb2385` 对应 CI run 或 check-run 名称；32 改口径见站点卷 |
| NC-13 | Low | `297cd95` 只含试金石报告注记；`state/trial/preview_v1.md` 不入库，干净克隆无此文件 | `04`/`implementation-log` 补注“本地不入库文件已改，提交仅含报告注记”；如需可复算应把脱敏输入/哈希纳入 `baseline/` |
| V1.2 口径 | Medium | 工作区 `AGENTS.md:60` 称 7/7 共识；`ADR-0169` 追加段称 2 真共识；同时入库 `rounds-compare.jsonl` 仍停旧批 4 轮 5 页非共识（TH-023） | 统一三类口径并在 `spec.md`/ADR 分列，重生成受控 compare |

### 5.4 `consolidated-metrics.json` 与当前 main 差异（节选）

| 指标 | JSON（基线 `6b9da42`） | 当前 `781ef87` | 判定 |
| --- | --- | --- | --- |
| `head_tracked_total` | 2064 | 2079 | 时点差（新增审计分册/测试/ADR） |
| `specs` 顶层文件 | 663 | 675 | 快照未刷新 |
| `rules` 顶层文件 | 291 | 292 | +ADR-0172 |
| `thorndike-core` 顶层文件 | 27 | 29 | +`tests/adr_index.rs`、`tests/json_validity.rs` |
| `sep-core` / NOTICE 的 164 | 164 | 164 | 一致 |
| `missingSpecMd`／`unlinkedInReadme` | 008/013/058 | 均空 | 快照记修复前 |
| `jsonErrors`／`textfree_json_size` | 1 个截断 1024 B | 0（改 `.partial`） | 快照记修复前 |
| `adr_statusMismatch` | 16 条 | 0（170 篇） | 快照记 D-07 修复前 |
| `registry copies_len` | 48（双登记） | 47（excluded 1） | 快照记 C-09 修复前 |
| `toc.uniquePaths`／`max_path_len` | 351／186 | 351／186 | 一致 |
| `tbx_counts` | terms 10032／persons 4934 | 同 | 一致；`AGENTS:52` 的 169 滞后 |
| `offline_prod.maxHtmlKB` | 2477.1（`/shu-yu-biao/`） | 预算注释 2512.5；WIP/线上更高 | 页面持续增长，已过期 |
| `offline_prod` 三个 2471 | `missingH1`/`missingHtmlDir`/`cspIssues` 均 2471 | 等于 `aliasZhTotal` 2471 | 把别名跳转页计入内容页的口径噪音 |

## 6 复核分歧与未决事项

1. **C-07 是否已改**：`prior-audits-crosscheck` A.3 称 WIP `rounds.rs` 全文 `Vec<Vec<u32>>` 出现 0 次、已移除全二维矩阵；`thorndike-core-audit` 对 WIP 源码逐行核对（`rounds.rs:667-711`，`dp` 在 `:671`）并实跑 debug 二进制测得 3k/6k/9k 词耗时与 36/144/324 MB 内存，判定**未改算法**。本册以专项源码核对＋双版本实测为准，取 TH-037 未修。
2. **C-05/C-06 的 WIP 状态**：两份报告一致认为四项失配/目录 `.jsonl` 未改；仅 ALTO 尺寸/坐标子项有新增（TH-035）。
3. **待用户裁定**：ADR-0166 决策 3/4（`printed_erratum` 语义，TH-008）；ADR-0134 架构方案 A/B/C（TH-029）；`rules/00` 6 字节临界处理（TH-044）；`thorndike termbase` 退役（TH-038）；`specs/088` 立项口径（TH-017）。
4. **未复验边界**：`cargo test --workspace --locked`（含 `sep-core` 全量）与 `cargo build --release` 的 ≤10 MB 预算未由 core 审计覆盖（`sep` 体积由 workspace 审计实测 14.34 MB，见 TH-026）；WIP 是否在会话期间继续变化以合并时回填 SHA 为准；ALTO XSD 未独立重跑（TH-035 证据已注明）。
