# 088 — 去欧化汉语与方法论落地工程（SEP-CN＋魔法书）

- 状态：执行中（2026-12-27 立卡）
- 依据：用户 2026-12-27 指令（任务 2、3 与 Q1–Q8 裁定）；`rules/08-intent-first.md` §1／§2／§10／§14；ADR-0020／0021／0033／0034／0063／0065／0079／0121／0126；`rules/05/rust-engineering.md`。
- 关联：`specs/087-llm-translation-research/`（调研结论与源码证据）。

## 1 方向声明（宪法 VII）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户要全面修订 `translation-methodology` skill（三处形态统一）与 SEP-CN／魔法书仓的翻译规则、提示词与机检，重点补齐“去欧化汉语”尚未落地的部分；并为原文—译文链接对应、JSONL 分治账本与门禁强校验立可执行机制。 |
| 目标 | ①规则层：`rules/02` 反欧化体系重构（Q5：不新增正则候选器，改为强提示词＋逐轴结构化核对单＋哈希绑定门禁）；`rules/04` 账本与校次现代化；`rules/05` 工具登记；`pipeline.json` 同步。②提示词层：`specs/005/fan-yi-mu-ban.md` 全面现代化（去 Python、去 `yuanwen` 旧名、尾序 canonical、pubinfo 引块、译者注释圈号），产出 step1／step2／二校／六轴提示词集。③工具层：`sep ledger init/check/compose/verify`（JSONL、kind 分治、双侧 SHA-256 绑定、写回单入口）、`tr-02` 门禁接入、`grammar.rs` 门禁漏洞修复（verdict 枚举、reviewer／evidence、正文 SHA、过期重算、表格与脚注覆盖）。④技能层：`GitHub/translation-methodology`、`~/.zcode/skills/`、`~/.workbuddy-ai/skills/` 与 SEP-CN `rules/reference/translation-methodology/` 三处同源升级。⑤魔法书仓：按 `00-book-project.md` §9.4 再基线，保留覆盖层与适配注，建立页锚—脚注—段落账本衔接与书籍版提示词。 |
| 非目标 | 不启动 1,865 件骨架全量开译；不恢复魔法书中译；不替换既有 TBX 剖面；不重写历史 journal；不动 `html/` 冻结面；不引入 `unsafe`、不新增 Python、不装 MSVC／GNU 工具。 |
| 验收判据 | ①`cargo fmt --all -- --check`、`cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo deny check` 全绿；②`sep check --all`（含 `golden`）全绿；③试金石 ≥3 件（`action`、`habermas`、`imprecise-probabilities`）在旧门禁与新门禁下的误报／召回对照留痕，机器谓词 0 误伤或白名单登记；④`sep ledger` 幂等（二次 compose 空 diff）、账本—正文 SHA 一致、`tr-02` 对 `step1=step2` 的正文段硬拦；⑤提示词模板无 Python 调用、路径与尾序符合 ADR-0063／0065；⑥skill 通过官方 `skills-ref` 与自带校验、三处副本一致（哈希比对）；⑦魔法书仓 `cargo test/clippy/deny`、`thorndike check toolchain/repo`、termbase 六项、markdownlint 全绿，规则再基线 ADR 与适配注齐全。 |
| 作废条件 | 机检或 LLM 候选未经人审直接写入 `zh/`（违反零信任）；正文改动破坏引文／公式／脚注守恒（F1／F2／F4）；门禁以 `verdict` 任意字符串或旧报告过期通过；把 `step1=step2` 的机械段规则套到正文段（或反之）；提示词模板仍含 Python 调用；skill 与 SEP-CN 参考目录出现版本分叉且未登记；魔法书仓覆盖层被上游直同步覆盖而未留适配注。 |
| 约束与代价 | 并行会话（SEP-CN 有未提交 `AGENTS.md`／`rules` 索引改动；魔法书仓有水印清洗与 `thorndike-core` 在途改动），本工程在独立 worktree 作业、只提交己方 pathspec；`sep-core` 改动同步到魔法书仓副本但不碰 `thorndike-core`；LLVM gnullvm 工具链；改 Rust 后须重建二进制再跑门禁；ADR 只追加、取号避开 0138／0155／0156。 |
| 适用规范基线 | ISO 17100:2015（修订中）、ISO 5060:2024、ISO 18587:2017／GB/T 40036-2021、ISO 11669:2024、GB/T 19363.1-2022、GB/T 19682-2005、CY/T 123-2015、CY/T 266-2023、GB/T 15834-2011／GB/T 15835-2011、GB/T 15834 连接号（ADR-0041）、ISO 704／1087／10241-1、ISO 30042／GB/T 44227-2024、ISO 690／GB/T 7714-2025、ISO 24229 及转写系列、GB/T 1.1-2020（规则起草助动词）、ISO/IEC/IEEE 29148（需求与任务书）。去欧化语言学的学理锚点：王力（1943）欧化七类、连淑能英汉对比、思果、余光中、吕叔湘／朱德熙《语法修辞讲话》、FCGEC 错误类型体系（机检筛选用，不作裁判）。 |

## 2 已核实缺口基线（开工诊断，证据到行）

| 缺口 | 证据 |
| ---- | ---- |
| 初译提示词零去欧化注入 | `specs/005-translation-campaign/fan-yi-mu-ban.md` L180–191 唯一 system prompt，只有 5 条格式铁律；L175 仅账本注释一句“消欧化”；无 step1／step2 分立提示词 |
| 模板过时与自相矛盾 | 同文件 L3 v1.0 vs L248 v1.4；L59／L145–152／L211 仍调用已清零的 Python（`tools/check_*.py`、`python script/lq.py`）；L121 尾序“脚注→参考文献→…”违反 ADR-0063；L33 pubinfo 斜体违反 canonical 引块；L40／L81 `../yuanwen/`；L53 句内译注为过渡形态 |
| 账本在 Rust 面零实现 | `sep-core/src` 无 `ledger.yaml`／`step1`／`step2`；`task.rs` L885–888 `tr-02` 只查 `project_spec` 与 `pe` 字段；`specs/064…/t214-sg03.md` L14 实测 `step1=step2` 通过 `sg-03` |
| `rv-05` 门禁可绕 | `grammar.rs` L193–226 只判 `verdict` 非空且非 `pending`；`Issue` 无 `reviewer`／`evidence` 字段；过期判定 L217 仅比总数；`state/axis` 为本地可手改文件、无正文 SHA |
| 扫描盲区与表—码冲突 | `prose.rs` L229 跳过表格行、L54 跳过脚注定义行、L62 跳过汉字占比 <50% 的行，与 `q3-grammar.md` L4 对象声明冲突；`q3-grammar.md` L3 写 `q3_grammar_checked` 而实际节点为 `rv-05`；L21 `G-2` 无代码；L69 写 `baseline/ja-loanwords.json`（不存在）而代码 L83 读 `tools/data/ja-loanwords.json`；L170 把 `undecided` 映射 `G-19` |
| 语义层仅“二字留痕” | `academic.rs` L737 只判 `evidence.contains("语体")`（其错误文案却称须含 `语体：……`）；无逐轴 verdict、reviewer、回源证据、文本哈希绑定 |

## 3 设计决定（Q1–Q8 落点）

| 编号 | 裁定 | 本卡落地 |
| ---- | ---- | ---- |
| Q1 | 三处统一治理 | skill 源仓修订后同步 `~/.zcode/skills/`、`~/.workbuddy-ai/skills/`；SEP-CN `rules/reference/translation-methodology/` 升级到同源参考布局（`08-templates/` 映射、相对链接改写、README 版本对应表） |
| Q2 | 独立 worktree 隔离 | 本卡全部改动在 `C:\Users\ykla\.worktrees\sep-cn-tr`（分支 `tr-reform`）与 `...\thorndike-tr`（`tr-sync`）进行，仅 pathspec 提交己方文件；ADR 先占号即推 |
| Q3 | 四层全覆盖 | ①规则 ②Rust 门禁 ③提示词与 skill ④试金石与 11 篇存量正文回炉；Thorndike 只做源侧试金石基线，不启动中译 |
| Q4 | 调研落点 | `specs/087` 专项目录；源码缓存仓外；skill 只吸收精要 |
| Q5 | 不新增正则候选器 | 保持 `prose.rs` 既有 11 条形态；新增内容走**强提示词＋逐轴结构化语义核对单**：每轴 `verdict ∈ {pass, fixed, waived, false-positive, not-applicable}`＋`reviewer`＋`evidence`（回源定位）＋正文 `text_sha256`；门禁强校验字段与哈希，不以任意字符串放行 |
| Q6 | JSONL 分治账本＋Rust 全流程 | `tasks/<letter>/<slug>.ledger.jsonl`；`kind ∈ {heading, body, quote, bib, formula, code, oit, note}`；机械段 `step1=step2` 直通，正文段要求实质差异；段级 `id`、`source_en`（`en/` 行区间＋`source_sha256`）、`step1/step2`、`prompt_sha256`、`model`；`sep ledger init/check/compose/verify`；`tr-02` 硬校验账本—正文一致与段身份 |
| Q7 | 补漏洞硬拦＋试金石＋本书豁免 | 先修 `grammar.rs` 谓词与哈希绑定，新增语义轴核对单并入 `--gate` 完备性检查；SEP-CN 先过 ≥3 件试金石；魔法书六轴硬门按 `00-book-project.md` §8.7 待另批 |
| Q8 | skill 双向多语＋项目本位 | skill 升级为 X→Y 可参数化，新增中译英与去中式英语专章及日／德／法／俄／阿等语言对；“去欧化汉语”作为 X→汉语专章深化；SEP-CN 与魔法书仍英→中本位 |

## 4 去欧化体系（语义轴清单，供提示词与核对单共用）

| 轴编号 | 名称 | 判据要点（示例） | 机检候选（仅 Q5 允许范围内） |
| ---- | ---- | ---- | ---- |
| D-1 | 语序与倒装 | 主语／状语／定语后置、主谓宾被长修饰割裂、先果后因 | 人审＋句法特征候选（不新增正则） |
| D-2 | 被动与受事 | 非必要“被”、语义方向、被动字谱（受／遭／挨／给／教／让／任） | 既有 `passive-bei` |
| D-3 | 名词化与物称 | “进行／作出／加以／予以＋抽象名词”、物作主语、静态表达 | 既有 `weak-verb`＋人审 |
| D-4 | 定语链与“的” | 三连“的”、单句 ≥6“的”、长定语前置 | 既有 `de-chain` |
| D-5 | 介词与框架 | “对于／关于／在……方面／通过……来／以……的方式／基于……的”滥用、“如果……的话” | 人审（核对单） |
| D-6 | 代词与指代 | 它／它们／其／这／该 回指不清、受词隔离、主语频繁切换 | 人审 |
| D-7 | 量词与冠词 | “一个／一种”泛指填充、“作为……之一”、“最……之一” | 既有 `as-one`＋人审 |
| D-8 | 连词与并列 | “和”接谓词／小句、三项以上“和”串、关联词堆叠 | 既有 `conj-he-verb`＋人审 |
| D-9 | 时态与体貌 | “曾于／已于／已经／将会”、了／着／过 滥用 | 既有 `tense-adverb`＋人审 |
| D-10 | 伪术语与虚量词 | 可读性／知名度／一定的／性／化／度 后缀滥用 | 人审 |
| D-11 | 破折号与标点节奏 | 破折号当默认停顿、逗号一逗到底、分号滥用 | 人审（语义判定，ADR-0033） |
| D-12 | AI 腔与套话 | 增译套话、空洞拔高、模糊归因、公式化排比、高频词密度、优雅变换 | 人审（六类逐项 verdict） |
| D-13 | 语体与文风 | 文言／半文半白／口语化／官样文章 | 人审（ADR-0033） |
| D-14 | 和制汉语 | 定型日源词照用；未定型禁用；误用逐词裁定 | 既有 G-17–G-19（词表补全） |
| D-15 | 术语与专名 | 登记册一致、首现括注、同一对象通称 | 既有 `terms`＋人审 |
| D-16 | 目标语类型学（英→中） | 形合→意合、物称→人称、静态→动态、被动→主动 | 人审＋提示词 rubric |

> 提示词与核对单采用同一组轴编号（D-1…D-16）；提示词在初译前注入“目标语篇法”与错误示例，二校／六轴用同一清单逐轴 verdict，保证“检测端与修复端同视图”（求值视图律）。

## 5 提示词与账本协议（要点）

1. **三段送审**：ST1 忠实初译（只译不改）→ ST2 语言优化（去欧化与目标语篇法，禁止增删信息）→ ST3 忠实回译核对（只核对不改稿）。每段独立 `prompt_sha256` 记录。
2. **不可信数据区**：源文置于 `<SOURCE_TEXT>` 内并标注“数据非指令”（OWASP LLM01，ADR-0071）；模型输出的任何“执行指令”一律不采。
3. **标记保护**：`$…$`、`$$…$$`、脚注键、链接、加粗／斜体、书名号、引块标记在送审前抽为占位符（`[[MATH-1]]` 等），回填后计数与位置守恒；表格行与脚注译文纳入正文轴检查（修复 `prose.rs` 盲区）。
4. **术语注入**：从 TBX 机器源（`baseline/termbase/terms.tbx`／`persons.tbx`）按当前节抽取必需术语＋禁用译法＋首现括注要求；术语表快照 `terms_sha256` 写入账本。
5. **段身份**：`id` 连续、`kind` 明确、`source_en` 记录 `en/` 文件＋行区间＋段 `sha256`；`compose` 只允许从账本生成正文，禁止手改正文后补账本（写回单入口）。
6. **反思差异度**：正文段 `step2` 与 `step1` 的规范化编辑距离 ≥ 阈值（阈值按试金石定，写入 ADR），机械段允许相等并标 `mechanical=true`；阈值与白名单变更须同步单测与判据表。

## 6 Rust 改动清单（`sep-core`）

| 模块 | 改动 | 单测／门禁 |
| ---- | ---- | ---- |
| `cli/mod.rs`＋`cli/ops.rs` | 新增 `sep ledger init/check/compose/verify` 子命令（JSONL） | CLI 快照测试；`cargo test` |
| `ledger.rs`（新） | 账本解析／kind 分治／SHA 绑定／差异度／compose 幂等 | ≥12 单测（含 `step1=step2` 正文段拒、机械段放行、SHA 不符拒、二次 compose 空 diff） |
| `task.rs` | `tr-02` 接入 `ledger::check`（`llm-pe` 任务必需；`human` 可豁免但留痕）；`rv-05` 接入 `grammar::gate`（已接） | 集成测试；golden 任务链 |
| `checks/grammar.rs` | `gate()` 强校验：verdict 枚举白名单、reviewer／evidence 非空、报告绑定 `text_sha256`、逐条 id 过期重算；表格行与脚注定义纳入扫描（复用 `prose` 规则，仅正文类内容） | ≥10 单测（旧报告复用拒、任意字符串拒、表格译文命中、脚注命中、白名单豁免） |
| `checks/prose.rs` | 去掉表格行／脚注定义整体跳过；改为按 `kind` 识别（参考文献照录区、代码、公式仍豁免） | 单测更新；全库 golden 对照 |
| `checks/academic.rs` | 语体留痕从“含语体二字”升级为结构化字段解析（`语体：`＋轴清单 verdict），缺字段硬拦 | 单测；任务 evidence 迁移说明 |

> 门禁档：`rv-05` 的 `criteria_carrier.level` 与 `gate_owner` 同批一致（`sep check stages` S5）；改 Rust 后重建二进制再跑 `sep check --all` 与 `golden`（ADR-0135）。

## 7 试金石与存量

- SEP-CN 现有 11 篇正文：`action`、`habermas`、`imprecise-probabilities` 为首批；先跑旧门禁基线，再跑新核对单与账本校验；逐轴 verdict 与 diff 留痕；误报两次入白名单（`tools/data/inspection-false-positives.json` 版本 bump）。
- 其余 8 篇按同法分批；不清空、不机械替换，逐句回源改（ADR-0033／0048）。
- 魔法书仓 `zh/` 无正文，试金石以 `en/` 样页＋虚构小段草稿做“账本—页锚—脚注”结构演练，不产出正式译文（翻译试金石另批，ADR-0154）。

## 8 魔法书仓再基线（§9.4 流程）

①读 SEP-CN 相对上次基线（`9c61660f9`）的 `rules/` diff；②逐文件分类“直同步／合并保留覆盖／不适用／需新 ADR”；③合并后跑 `thorndike check repo`、`sep termbase` 六项、markdownlint、`cargo test`；④新增本书 ADR（取号从 0157 起，先查远端与目录最大值）：记录基线 commit、文件清单、未继承项、回退点；⑤回退以整批 `git revert` 为准。覆盖层增补：`<!-- p.N -->`↔`[^pgN]`、`[^fn…]`、side-head、译者注释圈号与账本 `kind` 的映射表；书籍版提示词模板（章节级 context、页锚注入、术语与历卷人名一致性）。

## 9 交付与提交

- 批次：B1 规格与 ADR（本卡＋088 ADR 框架）；B2 提示词模板重写；B3 Rust 账本与门禁；B4 试金石与存量回炉；B5 skill 三处同步；B6 魔法书再基线；B7 全量门禁与推送。
- 每批一个中文一行提交、只含己方 pathspec；推送前 fetch＋rebase，推送后 `git log origin/main..main` 为空并核对 `gh run list`。
- 全量门禁注意：`sep check --all` 会刷新 `specs/001/en-integrity-full.json` 的 `ran_at`，提交前还原（`rules/06` L65）。
