# 软件工程治理

本规则把宪法七原则落实为日常可执行的治理机制：单一事实源登记、变更管理、并发会话纪律、质量门与审计。

## 单一事实源登记表

同一类事实只允许一个地方说了算；两处不一致时，修弱势一方向登记源看齐。

| 事实域 | 登记源 | 派生视图 / 校验工具 |
| ------ | ------ | ------------------- |
| 目录结构与标题 | `zh/SUMMARY.md` | 各文件 H1 与 SUMMARY 一致（`sep check summary --sync-headers` 本地显式同步；`sep check summary` 与 CI 只校验不写回，别名行不覆盖，ADR-0024） |
| 学科分类目录 | `zh/mu-lu-s.md`（手编） | `sep check mulu` 对应性检测 |
| 英文原文镜像 | `en/<letter>/<slug>.md`（`html/` 忠实转换镜像，ADR-0027 起入库） | `sep compare`、`sep check fidelity --gate`、`sep audit baseline` |
| 术语译法 | `baseline/termbase/terms.tbx`（唯一机器载体，ADR-0106） | `zh/shu-yu-biao.md`（`sep termbase render` 生成的装配产物，禁手改；`sep termbase check-md` 校验 parity） |
| 人名译法 | `baseline/termbase/persons.tbx`（唯一机器载体，ADR-0106） | `zh/ren-ming-biao.md`（`sep termbase render` 生成的装配产物，禁手改；`sep termbase check-md` 校验 parity） |
| 词条版本事实 | `baseline/` 元数据清单 | `sep audit baseline` |
| 文档任务状态 | `tasks/<首字母>/<slug>.json` | `sep task show` |
| 流程与验收标准 | `specs/<NNN>-*/spec.md`、`plan.md` | `checklists/`、`demo-log.md` |
| 最高原则 | `.specify/memory/constitution.md` | 本目录规则为其操作性展开 |
| 子代理授权与切片契约 | `rules/06-governance.md` §子代理禁用、`rules/05/subagent-slice-contract.md` | `sep check subagent-policy`、`sep slice verify-az`／`verify-xref`、`sep slice snapshot`／`audit`（ADR-0153） |

## 变更管理

* **规则变更走 ADR**：影响面超出单词条的规则修订，在 `rules/adr/NNNN-标题.md` 新建决策记录（背景、决策、后果），再改规则文件；ADR 只追加不删除，废弃标记 superseded。
* **宪法修订**：提交信息注明“修订宪法 vX.Y”并说明理由（宪法 Governance 节）。
* **破坏性动作** （批量清空、重命名、结构重排）前置条件：受影响词条已有可信英文基线；动作可由 git 历史回溯；完成后运行对应校验工具并留凭证。
* **en markdown 千文件变动前置批准（ADR-0120）**：一次操作／批次写入或重写 `en/**/*.md` 达到或超过 1000 个文件，或启动覆盖全部 `en/` 的重转，必须先提交范围声明并取得用户明确批准；不得以拆批、分批提交或逐目录重转规避门槛，批准只对当轮声明的范围有效。
* **历史改写与批次护栏（tag）**：已裁定允许重写 git 记录（含 force push），**仅限用户显式授权期**（rules/README 判例：force push 属用户授权期专属；日常提交即推沿 ADR-0059 禁 force）。护栏约定：改写或批量动作前先打备份 tag（`git tag backup/<YYYY-MM-DD-说明>`），改写后立即 push 分支与 tag；每完成一个批次打 `batch/<批次名>` tag。tag 不限制自由，只保证任何时刻有退路。
* **CI 工作流变更** 须同步更新 `rules/05/ci-workflows.md` 的工作流清单表。

## 任务方向声明（宪法 VII 落地）

任何任务（翻译、结构、术语、工具、站点、规则修订、发布）开工前，按 [08-intent-first.md](08-intent-first.md) 写方向声明：一句话复述用户到底要什么，列目标、非目标与验收判据；需求含糊先问不猜。落点：文档任务写任务 JSON 的 `evidence` 首条；工程改动写 `specs/<NNN>-*/spec.md` 的 Assumptions 或 ADR 背景节。方向声明缺失视为未立项，质量门不予验收。

## 并发会话纪律（多会话并行开发）

本仓库常有多个 AI 会话/人工同时工作，纪律如下：

1. **提交前核对 HEAD**：`git log --oneline -3` + `git status`，确认基点未变；基点变了先 `git diff HEAD` 重放自己的改动。
2. **提交竞态重试**：commit 失败或“no changes added”时，先检查自己的文件是否已被对方提交卷入，确认内容无误后不必重复提交；确有剩余再补提交。提交默认免签（本机 GPG 已根治：`gpg.program` 指向 gpg4win、关闭自动签名，2026-11-06 用户裁定，与 [05](05/index.md) 提交策略同源）——无需 `--no-gpg-sign`；需要签名时显式 `git commit -S`（交互输口令）。
3. **推送先 pull**（2026-10-27 教训固化）：`git push` 被拒（non-fast-forward）或对方已推送时，先 `sep sync pull`（含 fetch+rebase+判弃自检，ADR-0028）再推；带未授权 force push 期间，其他会话应停手或改为先 pull 再推——本日两次 force push 各孤儿化了并行会话的一个提交（587ec741、fb2a3317），其内容需对方会话重新落地。**提交即推**（ADR-0059，2026-11-16 用户裁定）：每次 commit 成功后立即 push，不再等用户要求；本条其余纪律不变。
4. **目录所有权边界**：词条内容归翻译会话；`specs/`、`.specify/`、`tools/`（管线包）、`baseline/` 归管线会话；`rules/`、`tasks/README.md`、`AGENTS.md` 归治理。跨界修改先在提交信息说明理由。
5. **不抢改他人正在写的文件**：发现非本人改动先读再动，禁止用 `git checkout --` / `reset --hard` 清理他人未提交工作。
6. **`script/` 为个人草稿区** （gitignore），一次性脚本与临时日志放这里；沉淀为正式工具的脚本移入 `tools/` 并登记 README；`script/tmp/` 临时文件用 `sep clean` 定期清理。

### 子代理禁用（2026-11-10 用户裁定，ADR-0034；2026-12-31 修订，ADR-0153）

* **单一事实源**：本小节为子代理规则唯一现行正文；AGENTS、`rules/README.md`、任务文件只保留摘要与指针；ADR-0034／0136／0138 原文不改，仅以文末注记指向 ADR-0153。
* **主代理单干**：禁止主代理调用子代理（`Agent`／`Task` 工具，以及 workflow 的多子代理扇出）；翻译、校对、检索、核对、工具编写、批量改写一律由主会话亲自完成。写入路径唯一、核对链闭合，是宪法 I（零信任）与 II（可追溯）在会话层的落实。
* **当轮批准**：用户在本轮提示词中显式批准，并写明范围（任务边界、可写文件面、是否允许写入）；批准只对当轮有效，不继承到下一轮、下一任务或下一会话。用户未写明范围时，主代理先提交拟派发清单（任务、切片、路径、数量、边界）请用户确认，确认前不得派发；扩围、增片、跨轮续派（含 `SendMessage` 续写同一子代理）均需新批准。
* **常设例外（ADR-0136，2026-12-26 用户裁定）**：只限 073-I 组（AZ 遍历）的只读裁定切片——子代理只产出 `adjudication-*.tsv`／`concepts-*.tsv`／`persons-*.tsv`／`counts-*.tsv`／`findings-*.md`／`manifest-draft-*.json` 草稿，只写 `state/` 下切片目录；主代理按 `sep slice verify-az` 校验并逐条核对后单线程写库；越界写入、依据与检索不符、禁用通道或机械替换即整片退回；073 关闭即失效，用户可当面撤销。其他规格与工种不适用。
* **常设例外（ADR-0138，2026-12-27 用户裁定）**：只限 083 J 组（多语种译本对照，并入 073 执行）的未完成通读清单只读通读切片——子代理逐篇全篇通读，只写 `state/xref-readthrough/<item_id>/` 下 `issues.tsv`／`read-through.md`／`state.json` 草稿；主代理按 `sep slice verify-xref` 校验、逐条核对后单线程并账并写入 `baseline/xref/eval/`（`read-through.jsonl`／`ref-errata.tsv`／issues／通读单）；不得改 `translations/`／`zh/`，不得写 TBX、不提交；越界或虚报即整片退回；073 关闭即失效，用户可当面撤销。
* **个数不限**：不设子代理总数与同时运行数的硬上限；任何个数限制不得作为拒绝派发的理由。切片按最小粒度入队，队列容量不限；调度按宿主可用内存、句柄／进程状态与 spawn 成功率动态扩缩（启动采样、逐步扩容、低内存暂停放行、恢复后续派），不一次性全量派生。每片每约 40 行或每篇一次原子增量落盘、可断点续跑；OOM／超时／spawn 失败触发熔断，暂停新派发、保留 `state/` 状态并从 checkpoint 续做。派发前先查 `state/<批次>/` 残留并在提示词写明“已有 N 行，续做不要重做”。全表统计与全表术语／人名扫描交主代理 Rust 工具（内容过滤风险，不是个数限制）。
* **派发登记**：每次派发前在对应 `specs/<NNN>-*/execution-log.md` 追加“子代理派发登记”：批准原句逐字引用、授权类型（当轮／常设 ADR）、日期、切片清单（输入文件、行数／段数、输出路径）、允许代理类型、可写面与禁止面、并发策略（不设个数硬上限，资源自适应调度）、验收命令、退回标准、复核人；完成后补登各片行数／段数、校验器结果、退回行数与晋升文件。模板与完整字段见 `rules/05/subagent-slice-contract.md`。
* **产出校验**：正式切片契约见 `rules/05/subagent-slice-contract.md`；主代理复核前必跑 `sep slice verify-az <片目录> [--input <队列TSV>]` 或 `sep slice verify-xref <草稿目录> [--item-id <item_id>]`，校验不过整片退回。判据含表头列数、枚举白名单、输入／输出 ID 集合闭合、计数复算、证据回源、禁用通道检测、UTF-8 无 BOM／LF、逐段覆盖。
* **写面与边界**：子代理只写 `state/` 下切片草稿；主代理校验复核后晋升写入 `results/` 或 `baseline/` 并提交，保持唯一写者。派发前运行 `sep slice snapshot <输出文件>`，回收后运行 `sep slice audit <快照文件>` 核对受保护目录（`baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`translations/`、`specs/`、`rules/`）无越界改动、无新增未跟踪文件；越界即整片退回并记执行日志。只读切片优先只读代理类型；ZCode 支持项目级工具白名单时以专用只读档案强制。
* **核对强度**：AZ 维持主代理逐条核对（每行可回源）＋机器校验；J 组统一为全量机器校验＋全部 issue 行逐条核对（证据回源）＋通读段落分层抽核（`query`／`changed` 与带 issue 段 100%，`ok` 段用公开固定种子抽核并记录编号与比例）；任一处不符即整片退回。整片退回后重做并记执行日志；“同一子代理二次退回即停用链路”中的“链路”＝该子代理实例／同一代理类型路线，停用与恢复须记执行日志并经用户批准。
* **到期与撤销**：两处常设例外均常设于 073 存续期，073 关闭（Z8）即失效。073 关闭同一提交须更新 ADR-0136／0138 失效注记、本节例外条、AGENTS、`rules/README.md`、`i-az-sweep.md` 与 083 `spec.md`，并在本节写明“状态：常设例外已失效”；`sep check subagent-policy` 门禁在 073 已关闭而仍宣称活跃例外时判红。用户当面撤销时立即停派、保留 `state/` 草稿、未核对产物作废并记执行日志。
* **度量与复盘**：执行日志／checkpoint 记录派发批数、切片数、队列吞吐、一次通过率、退回原因、宿主资源峰值、熔断次数与主代理核对工作量；073 关闭前复盘常设授权是否延续。
* **并行不是理由**：需要并行时改为串行，或由用户另开独立会话；独立会话之间只经 `origin/main` 同步（见下节），不属主从派发，也不因此获得豁免。
* **违例处置**：发现无主会话核对记录的写入（子代理产物），不得计入质量门全绿；须由主会话逐条重做、留证据后重新验收，并在对应 `specs/<NNN>-*/execution-log.md` 记一笔。
* **历史口径作废**：2026-11-02“不用子代理直译”与 2026-11-06“机械/工程类批量任务至多滚动 3 路子代理”不再有效，不得援引为先例。

### 多机并行（2026-11-09 起，ADR-0026；sync_guard 判弃自检 ADR-0028；提交即推 ADR-0059；定岗取消收编 ADR-0066）

* 两台机各持**独立克隆**：M1 `C:\Users\ykla\Documents\SEP-CN`（DESKTOP-RLOEIG9）、M2 `D:\SEP-CN`（Desktop-m5p610n）。**唯一同步面是 `origin/main`**，不以对方工作树为真值；共享克隆时代结束。（M1 侧的 `D:` 是映射网络盘 `\\Desktop-m5p610n\d`，只作只读观测，不写。）
* **分工不设岗（ADR-0066 收编 2026-11-16 用户裁定，取代 ADR-0028 定岗分工）**：任一机可做全部工作，无“词条翻译机／管线机”之分；同工种并行时按批次认领互斥（`sep campaign claim`/`release`），唯一同步面仍是 `origin/main`。ADR-0028 中继续有效的是 sync_guard 判弃自检与孤儿件处置（ADR-0059 已将其“积压线”作废）。
* 开工先对齐：`git fetch && git status -sb && sep sync pull`（包装 `pull --rebase`，判弃自检实拦，ADR-0028），落后不干活。
* **提交即推（ADR-0059，2026-11-16 用户裁定）**：每次 `git commit` 成功后立即 `git push`；推前 `git fetch`，落后先 `sep sync pull`，被拒重跑再推；`--force` 仍禁。ADR-0028 的“积压线”（途中 ≤1、收工清零）作废，收工核对改为 `git log origin/main..main` 为空；推不出去（代理不可用、网络中断）时记录失败命令与时间，恢复后第一时间补推。批次认领／`sep campaign advance`／条目 done 三个检查点仍必须已推送。
* **孤儿件处置（ADR-0028）**：本地提交不在远程历史时，先 `git cherry` 判内容是否已在远程；已在→本地弃置；不在→reflog 恢复后推送。处置记入对应 spec execution-log，禁止静默。
* **机器身份以 IP 区分**（两机 git 用户名同为 `ykla`）：M1 `192.168.5.6` → `pc6`，M2 `192.168.5.4` → `pc4`；标签存各克隆本地配置 `git config --local ykla.machine`，会话 ID 前缀取之（`pc6-c-s3-20261109`）。当场取法：`ipconfig | grep -a IPv4 | head -1`。批次交接用 `sep campaign release <批> --note`，接手方重新 claim。
* **生成物冲突不手工解**：`zh/PROGRESS.md` 任取一侧后 `sep progress` 重生成；`zh/SUMMARY.md` 取并集后 `sep check summary`；账本 rebase 后重放 `sep campaign advance`（幂等）；术语表／人名表追加式书写，冲突取并集后 `sep check terms`。
* 两机尽量不同时开工同一字母批，压低 `zh/SUMMARY.md` 与登记册的文本冲突面；本地相（`script/`、`state/`、`.secrets/`；`html/`、`en/` 已随 ADR-0027 入库）各机自持，不入库不共享。
* **M1 的 GitHub 访问经 M2 代理**（`192.168.5.4:7890`，本机直连因 TLS 吊销检查脱机不可用）；M2 关机时 M1 无法 push/pull，需等其上线或改用局域网直连仓库应急。干净 HEAD 下实测 `sep check --all` 不改写入库的 `specs/001-sep-sync-pipeline/en-integrity-full.json`；门禁默认只读，`images`／`qchain`／`terms` 报告仅在显式 `--out`／`--write-reports` 时落盘（`state/` 不入库），无需为此还原入库文件。

## 质量门与完成定义

* **一键全量复核**：`sep check --all`——门禁清单以 `sep check --list-gates` 为准（`sep-core/src/checks/all.rs` 为唯一事实源，ADR-0107；本文件不复制项数，ADR-0015）；`--all` 另加英文完整性与分歧等检查（不含基线审计深核与 `cargo test` 单元测试，单测用 `cargo test --locked`）。收工前与推审前必跑。
* **Rust 工程门**：结构、工具链、依赖、构建、缓存、清理、发布与脚本迁移以 [05/rust-engineering.md](05/rust-engineering.md) 为准；Rust 侧 `cargo fmt --check`、`cargo test`、`cargo clippy -D warnings -D unsafe_code`、`cargo deny check`、`cargo doc -D warnings` 应全绿。
* **文档任务 done** = 六道与 s2.4/s2.5 前置环节全部完成（状态机 `r3_reviewed → done`，含 `s2.4_termchecked`/`s2.5_checked`，ADR-0040/0043；**r3 终审仅用户显式指定的会话执行，未指定时条目停 r2_reviewed、done 冻结，ADR-0054**）+ 学术规范挂钩通过（s3/r3 自动跑 `sep check academic --docs --strict`，0 硬错误）+ `sep check style` 0 issue + markdownlint 绿 + CI 全绿。
* **结构改动 done** = `sep check summary` 与 `sep check mulu` 报告 0 坏链 0 标题不一致；镜像覆盖按 `sep check fidelity --gate` 验收。
* **术语改动 done** = TBX 已写入新条目（有首现与裁定日期）并经 `sep termbase render` 更新装配视图，`sep termbase check-md` 通过（ADR-0106）。
* **更新任务输入** = `sep compare <slug>` 的段落级变更清单（spec 001 US-3），evidence 以 `changes:` 开头引用。
* **完成定义以验收判据为准**：不以工具使用、流程走完、文档篇幅或工时衡量；收工自检“本次改变了哪个决策、产物或门禁”（[08](08-intent-first.md)）。
* 每次提交 = 一个可回溯单元：中文一行提交信息 + 相关文件 + 必要凭证（任务 JSON 的 evidence、demo 日志）。

## 审计与可追溯（宪法 I/II 落地）

* 每件成品可回溯到英文源版本：任务 JSON 的 `version_pin`（pubinfo 日期 + 存档版名 + SHA-256）+ `baseline/entries.json`。
* 原始物双账：`html/` 的台账 sha256 永远是**原始网页钉**（不随勘误/重转改写），批准勘误的本地偏离逐条登记 `baseline/en-errata/divergences.json`（ADR-0076），未登记的静默改动由 `sep check divergence` 门禁红灯；`en/` 的抓取与转换副本不修改，一切产物可由原始字节复算复核（ADR-0027/0038/0045）。
* 演示轮的流程问题与裁定记录在 `specs/<feature>/demo-log.md`，作为流程文档修订的输入。

## 规则自身的维护

* 本目录文件由治理职责的会话维护；其他会话发现规则缺失或过时，开 ADR 草案提请修订，不直接改条文。
* 规则与宪法冲突时：宪法优先；同时按上一条提交 ADR 修正规则。
* **文档质量五属性年审**（GB/T 32424 / ISO/IEC/IEEE 26514，2026-11-14 采纳，ADR-0041）：本目录规则文件年度复审时按完整性、正确性、清晰性、一致性、可用性五属性逐件过一遍；任一属性失守的条文按形式主义条款（doctrine 00 §9）删除、降级或修订。
