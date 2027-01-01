# 规则目录

本目录是 SEP-CN（斯坦福哲学百科全书）全局规则的唯一存放处。任何体例、结构、流程、治理问题，先查这里。

## 规范层级

发生冲突时，按以下优先级裁决（上位覆盖下位）：

1. **项目宪法** `.specify/memory/constitution.md` —— 七项核心原则（零信任、可追溯、单一事实源、流程先行、抓取失败显式化、体例即契约、知难行易）。修订须在提交信息中注明“修订宪法 vX.Y”并说明理由。
2. **本目录规则** `rules/` —— 宪法的操作性展开。修订须走 ADR（见 `rules/adr/`）。
3. **各 feature 规格** `specs/<NNN>-*/` —— 某项工程的规格、计划与验收清单，只约束该 feature。
4. **README.md** —— 面向访客的项目说明，不承载规则。

## 规则索引

| 文件 | 内容 | 约束对象 |
| ---- | ---- | -------- |
| [01-repository-structure.md](01-repository-structure.md) | 仓库结构、目录职责、命名、SUMMARY 与分类目录、单体文件治理 | 全部贡献者 |
| [02-style.md](02-style.md) | 编写体例：引号、空格、代码块、表格、图片 | 译文与说明页 |
| [03-terminology.md](03-terminology.md) | 术语治理：两登记册的职责与登记流程、落地差异处置（D1–D5、禁机械替换、差异查证；ADR-0036/0048）、审定引用须配对与库名如实（ADR-0088）、GB 标准库同判据（ADR-0089）、机检口径与引证库名如实检查（ADR-0090）、非英语原文查无留“—”为终态且输出为提醒（ADR-0087） | 译文 |
| [04-translation-workflow.md](04-translation-workflow.md) | 翻译与三审三校流程、任务联动、重译纪律 | 翻译与校对会话 |
| [05/](05/index.md) | CI 工作流约定、本地工具清单、批量改写纪律、判定权与规则所有权、提交策略、**Rust 工程治理**（`05/rust-engineering.md`；2026-11-19 按 ADR-0004 拆为目录） | 全部会话 |
| [06-governance.md](06-governance.md) | 软件工程治理：单一事实源登记表、变更管理、并发会话纪律、质量门 | 全部会话 |
| [07-academic-norms.md](07-academic-norms.md) | 哲学学术规范：版本事实、引文文献、禁幻觉引文、结构完整、译注、审校挂钩 | 译文与校对会话 |
| [08-intent-first.md](08-intent-first.md) | 任务意图与方向先行（知难行易）：方向声明、先问不猜、手段后置、以验收判据验收、开工前标准文献启发式研读 | 全部会话 |
| [09-process-standard.md](09-process-standard.md) | 流程过程标准（12207 过程架构、15289 信息项五属性、1028 评审体系、1044 异常分类、15939 度量） | 全部会话 |
| [10-standards-clauses.md](10-standards-clauses.md) | 标准条款锚点与判定：CY/T 123 条款落点、CY/T 154 映射与机检子集、转写系统表、ISO 5060 评分卡／抽样／评估者、TBX 导出字段（ADR-0086） | 译文与校对会话 |
| [11-source-side.md](11-source-side.md) | 源侧工序规范（ex-01–ex-05）：抓取与钉、转换边界、保真不变量、源审计五面与**候选定性豁免清单**（A–E 类，specs/064 G13）、格式闭合八项 | 源侧与源审计会话 |

## 规则地图（统一规范化存储，2026-10-27 分门别类）

每一类流程规则/文档有唯一存放位置；新增内容先归入对应类别，不散落。

| 类别 | 存放位置 | 内容 | 权属 |
| ---- | ---- | ---- | ---- |
| 宪法 | `.specify/memory/constitution.md` | 最高原则 | 治理会话 |
| 约束性规则 | `rules/01-10` + `rules/adr/`（决策记录）；单文件超 300 行/30KB 按主题拆为 `rules/0X/` 目录 | 可执行条文 + ADR 决策史 | 治理会话（修订走 ADR） |
| 清理策略 | `rules/clean-policy.json` | 缓存／产物／垃圾类别、预算（MiB）、保留期、保护名单、垃圾后缀、仓外缓存报告项——`sep clean` 与 `sep check junk` 共用（ADR-0147） | 治理会话（修订走 ADR） |
| 判据机读件 | `rules/pipeline.json` | 22 作业节点（含 rv-03–rv-08 六轴，ADR-0079）、四类型、三档降级、`criteria_owner`——节点与判据唯一事实源（ADR-0068 W2 转正） | 治理会话（修订走 ADR） |
| 公理登记 | `rules/axioms.json` | P1–P33 公理 + 定理 + 退役映射 + 谓词映射——公理唯一登记册（整合 041/042/043 三套，ADR-0068 W6 转正） | 治理会话（修订走 ADR） |
| 事件模型 | `rules/journal-schema.json` | 六类事件、四节点类型、三档降级语义，`nodes_ref` 指 `pipeline.json`——事件日志模型唯一源（ADR-0068 W6 转正） | 治理会话（修订走 ADR） |
| 参考方法论 | `rules/reference/`（[engineering-doctrine](reference/engineering-doctrine/README.md)：G0-G5 门禁、32 条总纲、知难行易（00b）、FR/NFR、交付清单；[translation-methodology](reference/translation-methodology/README.md)：学术翻译方法论 v3.4.0，同源 Agent Skill 布局，PDF／AsciiDoc／PO→目标语 Markdown） | 方法论基线，**不具约束力**，采纳进 rules/ 才生效 | 全体可读 |
| 站点实现文档 | [specs/072-zola-site/spec.md](../specs/072-zola-site/spec.md) | Zola 阅读站迁移、构建链与主题契约（**非规则**，冲突以 rules/ 为准） | 站点会话 |
| 工程规格 | `specs/<NNN>-*/spec.md`（+ plan/tasks/checklist）——含 [specs/005 全流程翻译与债务偿还规划书](../specs/005-translation-campaign/spec.md) | 单项工程规格与验收 | 该工程会话 |
| 管线契约 | `specs/<NNN>-*/contracts/cli.md` | 工具职责权属、CLI 行为 | 该工程会话 |
| 执行记录 | `specs/<NNN>-*/execution-log.md`（超限按 ADR-0004 拆为 `execution-log/index.md`；+ demo-log、分析记录） | 干执行凭证与流程修订输入 | 该工程会话 |
| 散页标准 | ~~`zh/fang-fa-lun/`~~ **已折叠收编（2026-11-15）**：正反误用手册与分档裁定、别名重名 → [03](03-terminology.md)；缺陷分类 A–D → [07](07-academic-norms.md)；提交纪律细节 → [06](06-governance.md)；历史冻结版存 `rules/reference/`；`zh/fang-fa-lun/` 退役留存根 | 治理会话 |
| 任务状态 | `tasks/<slug>.json` | 翻译/更新任务 | 对应会话 |
| 进度汇总 | `zh/PROGRESS.md`（生成物，不手改） | `sep progress` 输出 | 管线 |

> 生成物不承载规则：`zh/PROGRESS.md`、Qoder 仓库 Wiki（`.qoder/repowiki`，2026-10-28 折叠退役，ADR-0015）均非事实源；与它们冲突时以本目录与 `specs/` 为准。

## 规范性引用标准（ADR-0041，2026-11-14 登记）

本仓库体例与流程条款的外部基准（机器事实源 `rules/standards.json` 的 `cited` 层，本表由其生成）。引用时以登记版本与检索日为准；标准修订须先核对代替关系再改登记册（ADR-0083）。研读凭证与官方扫描件存档 `specs/025-standards-alignment/bin/`。开工筛查即从本清单起查（命中即引条款号，不重读全集）；筛查→吃透→落地的约束性条文见 [08](08-intent-first.md) §13（ADR-0042）。

<!-- standards:begin -->
| 域 | 标准 | 版本/状态 | 落点 |
| ---- | ---- | ---- | ---- |
| 笔译服务 | ISO 17100:2015（+Amd 1:2017） | 修订中（90.92，2025-08-04；AWI 在研） | rules/04 |
| 笔译服务 | GB/T 19363.1-2022 | 现行（2023-07-01 实施） | rules/04 |
| 翻译质量评估 | ISO 5060:2024 | 现行（2024-02 发布） | rules/04 |
| 译后编辑 | ISO 18587:2017 | 现行；DIS 第2版（非人类译文输出）在票，预计 2026 年底 | rules/04 |
| 译后编辑 | GB/T 40036-2021 | 现行（2021-11-01 实施） | rules/04 |
| 翻译项目规格 | ISO 11669:2024 | 现行（2024-03） | rules/04 |
| 术语工作 | ISO 704:2022 | 现行 | rules/03 |
| 术语工作 | ISO 1087:2019 | 现行（2025 确认） | rules/03 |
| 术语工作 | ISO 10241-1:2011 | 现行（2022 确认） | rules/03 |
| 术语工作 | ISO 860:2007 | 待核（本轮未取得官方页） | rules/03 |
| 术语工作 | GB/T 10112-2019 | 现行；复审 2025-12-02 结论“修订” | rules/03 |
| 术语数据 | ISO 30042:2019 | 现行；第 3 版 CD 已通过转 DIS（30.99，2026-09-09） | rules/03 |
| 术语数据 | GB/T 44227-2024 | 现行（2025-02-01 实施）；MOD 采用 ISO 30042:2019 | rules/03 |
| 引文与参考文献 | ISO 690:2021 | 现行 | rules/07 |
| 引文与参考文献 | GB/T 7714-2025 | 现行（2026-07-01 实施） | rules/07 |
| 引文转写 | ISO 24229:2022 | 现行（2022-11） | rules/07 |
| 引文转写 | ISO 9:1995／233:1984（-3:2023）／259:1984／843:1997／3602:1989／7098:2015／15919:2001 | ISO 9:1995（+Amd 1:2024）90.92 修订中、ISO/FDIS 9 在研；ISO 233:1984 90.92、ISO/FDIS 233-1 在研，233-2:1993／233-3:2023 现行；ISO 259:1984 90.93（2022-06-29 确认）；ISO 843:1997 90.93（2026-04-27 确认）；ISO 3602:1989 90.93（2024-09-05 确认）；ISO 7098:2015 90.93（2026-06-16 确认）；ISO 15919:2001 现行，第 2 版 DIS 已通过转 FDIS（40.99，2026-07-01） | rules/07 |
| 量和单位 | ISO 80000-1:2022 | 现行（2022-12） | rules/02 |
| 量和单位 | SI Brochure 第9版 | 现行 | rules/02 |
| 量和单位 | GB 3100-1993 | 现行 | rules/02 |
| 量和单位 | GB/T 3101-1993 | 现行；复审 2026-03-02 结论“修订” | rules/02 |
| 量和单位 | GB 3102.1-13 | 待核（本轮未逐册复核） | rules/02 |
| 量和单位 | GB/T 8170-2008 | 现行 | rules/02 |
| 标点 | GB/T 15834-2011 | 现行；修订计划 20240034-T-360 暂缓 | rules/02 |
| 数字 | GB/T 15835-2011 | 现行（复审 2025-09-05 继续有效） | rules/02 |
| 拼音 | GB/T 16159-2012 | 现行 | rules/01 |
| 人名 | GB/T 28039-2011 | 现行 | rules/03 |
| 地名 | GB/T 17693.1-2008 | 现行 | rules/03 |
| 中英混排 | CY/T 154-2017 | 现行 | rules/02 |
| 引文 | CY/T 122-2015 | 现行 | rules/07 |
| 中文译著 | CY/T 123-2015 | 现行 | rules/04 |
| 学术出版 | CY/T 118-2015 | 现行 | rules/02 |
| 注释 | CY/T 121-2015 | 现行 | rules/07 |
| 表格 | CY/T 170-2019 | 现行（2019-07-01 实施） | rules/02 |
| 插图 | CY/T 171-2019 | 现行（2019-07-01 实施） | rules/02 |
| 校对 | CY/T 266-2023 | 现行 | rules/04 |
| 出版制度 | 图书质量保障体系（1997，署令第8号） | 现行 | rules/04 |
| 出版制度 | 图书质量管理规定（2004，署令第26号） | 现行 | rules/04 |
| 记录管理 | ISO 15489-1:2016 | 现行；2026-11-06 转 90.92 修订中 | rules/09 |
| 记录管理 | GB/T 26162-2021 | 现行（2022-07-01 实施） | rules/09 |
| 记录管理 | GB/T 18894-2016 | 现行 | rules/09 |
| 记录管理 | DA/T 22-2015 | 现行 | rules/09 |
| 标识命名 | ISO/IEC 11179-5:2015 | 现行；DIS 第4版在票（2026-09-17） | rules/naming.json |
| 标识命名 | GB/T 18391.5-2009 | 现行 | rules/naming.json |
| 工程过程 | ISO/IEC/IEEE 12207:2026 | 现行（2026-04；2017 版 2026-04-29 废止） | rules/09 |
| 叙词表 | ISO 25964-1:2011 | 第2版在版（60.00，2026-10）；第2部分 2013 版现行 | rules/03 |
| 规则起草 | GB/T 1.1-2020 | 现行 | rules/README.md |
| 工程过程 | ISO/IEC/IEEE 29148:2018 | 现行（2018 版；2024 复审确认；DIS 在研） | specs 模板 |
| 工程过程 | ISO/IEC/IEEE 26514:2022 | 现行（2022 版） | specs 模板 |
| 工程过程 | ISO/IEC/IEEE 15289:2019 | 现行（2019 版；2025 确认；2026-06-11 转 90.92 修订） | specs 模板 |
| 语义标注 | ISO 24617-8:2016／-11:2021／-12:2025 | 待核 | rules/04 |
| 日期时间 | GB/T 7408.1-2023 | 待核 | tasks/ |
| 日期时间 | ISO 8601-1:2019 | 待核 | tasks/ |
| 用字 | 通用规范汉字表（2013） | 现行 | rules/02 |
| 人名 | 《世界人名翻译大辞典》（新华社译名室，2007 修订） | 工具书 | rules/03 |
| 译文质量 | GB/T 19682-2005 | 现行（复审 2023-12-28 继续有效） | rules/04 |
| 学术出版 | CY/T 174-2019 | 现行 | rules/07 |
| 工程过程 | GB/T 32424-2015 | 待核 | rules/09 |
| 工程过程 | ISO/IEC 15939:2007 | 待核 | rules/09 |
| 引文转写 | ISO 15924:2022 | 现行 | rules/10 |
| AI 治理 | ISO/IEC 42001:2023 | 现行 | rules/09 |
| AI 治理 | ISO/IEC 23894:2023 | 现行 | rules/09 |
| 术语 | CY/T 119-2015 | 现行（2014-07-16 发布／实施） | rules/03 |
| 索引 | GB/T 22466-2023 | 现行（2023-12-01 实施；代替 GB/T 22466-2008） | rules/04 |
| 索引 | ISO 999:1996 | 现行（ISO/FDIS 999 在研，发布后重评） | rules/04 |
| 供应链安全 | SPDX 3.0.1 | 现行（2024-12 维护版；ISO/IEC 5962:2021 对应 SPDX 2.2.1；SPDX 3.0.x 非 ISO 编号） | sep-core/SUPPLY-CHAIN.md（T065 转正）；rules/05/rust-engineering.md（T070 建） |
| 供应链安全 | ISO/IEC 5962:2021 | 现行（2021；对应 SPDX 2.2.1；Ed.2 对应 SPDX 3.0，2026-12 处 60.00 付印） | sep-core/SUPPLY-CHAIN.md（T065 转正） |
| 软件工程 | ISO/IEC 25010:2023 | 现行（Ed.2，2023-11，60.60；仅工具质量域） | rules/10-standards-clauses.md（T070 迁 rules/05/rust-engineering.md） |
| 软件工程 | ISO/IEC 25040:2024 | 现行（Ed.2，2024-09；2011 版已撤销 95.99） | rules/09-process-standard.md |
| 软件工程 | ISO/IEC/IEEE 29119-1:2022 | 现行（Ed.2，2022） | rules/09-process-standard.md |
| 软件工程 | ISO/IEC/IEEE 29119-2:2021 | 现行（Ed.2，2021） | rules/09-process-standard.md |
| 软件工程 | ISO/IEC/IEEE 29119-3:2021 | 现行（Ed.2，2021） | rules/09-process-standard.md |
| 软件工程 | ISO/IEC/IEEE 29119-4:2021 | 现行（Ed.2，2021） | rules/09-process-standard.md |
| 软件工程 | ISO/IEC/IEEE 29119-5:2024 | 现行（Ed.2，2024） | rules/09-process-standard.md |
| 软件工程 | ISO/IEC 5055:2021 | 现行（Ed.1，2021-03） | rules/10-standards-clauses.md |
| 供应链安全 | ISO/IEC 27001:2022 | 现行（2022；含 Amd 1:2024；参考，不认证） | .github/SECURITY.md |
| 供应链安全 | ISO/IEC 27002:2022 | 现行（Ed.3，2022；参考，不认证） | .github/SECURITY.md |
| 供应链安全 | ISO/IEC 5230:2020 | 现行（Ed.1，2020-12） | rules/06-governance.md |
| 软件工程 | GB/T 8567-2006 | 现行（2006-07-01 实施） | rules/10-standards-clauses.md |
| 软件工程 | GB/T 25000.51-2016 | 现行（2016；采 ISO/IEC 25051:2014） | rules/10-standards-clauses.md |
| 软件工程 | GB/T 38674-2020 | 现行（2020-04-28 发布，2020-11-01 实施；2025-12-08 复审结论：继续有效） | rules/10-standards-clauses.md |
| 供应链安全 | SLSA v1.0 | 行业框架（2023-04-19 稳定；非 ISO/GB 标准） | sep-core/SUPPLY-CHAIN.md |
| 供应链安全 | NIST SP 800-218 | 行业框架（2022-02 终稿；v1.2 草案待核；非 ISO/GB 标准） | .github/SECURITY.md |
| 供应链安全 | OpenSSF Scorecard | 行业工具（持续更新，无固定版；非 ISO/GB 标准） | rules/06-governance.md |
| 供应链安全 | REUSE 3.3 | 行业规范（2024-11-14；非 ISO/GB 标准） | rules/06-governance.md |
| 供应链安全 | SemVer 2.0.0 | 行业规范（非 ISO/GB 标准） | rules/06-governance.md |
| 供应链安全 | Keep a Changelog 1.1.0 | 行业规范（非 ISO/GB 标准） | rules/06-governance.md |
| 供应链安全 | Conventional Commits 1.0.0 | 行业规范（非 ISO/GB 标准；与现行中文一行提交并存，不强制改写历史） | rules/06-governance.md |
| 软件工程 | ISO/IEC 25051:2014 | 现行（Ed.2，2014-02；被 GB/T 25000.51-2016 采用） | rules/10-standards-clauses.md |
| 软件工程 | ISO/IEC/IEEE 29119 | 系列；分册 -1:2022、-2:2021、-3:2021、-4:2021、-5:2024 均现行 | rules/09-process-standard.md |
<!-- standards:end -->

**偏离登记**（单一事实源 `rules/standards.json` 的 `deviations`）：①引号与西文/数字间保留半角空格（偏离 CY/T 154-2017 8.2）；②着重号以加粗替代、中文不用斜体；③参考文献骨架、数学定界符与单位照录（豁免 GB/T 7714、GB 3100、GB/T 15834 连接号）；④三审前两审与初译同人的偏离已撤销（ADR-0093：译者≠初审≠复审≠终审，无补偿；该口径自 2026-12-01 起被 ADR-0103 全项目双审豁免取代）；⑤2026-11-25 之前的 journal 与 steps 历史已按用户授权清空（ADR-0082／0084 D4=B，此后恢复只追加）；⑥全项目双审豁免（ADR-0103，2026-12-01）：四审 actor 分离与双评强制取消，单审须记录方法与局限，偏离 ISO 17100 5.3.3／GB/T 19363.1／ISO 5060 §4。

**规则起草约定（GB/T 1.1-2020 助动词分级，ADR-0041）**：新写规则条文以“应/不应”表要求（不满足即违规）、“宜/不宜”表推荐（有理由可偏离但须留痕）、“可”表允许（选择自由）；“禁止”仅用于 NON-NEGOTIABLE 层（宪法/零信任级）。存量条文不追溯改写，随修订逐步归一。

## 快速判例

* 新任务或需求含糊 → 先写方向声明（用户到底要什么、目标/非目标、验收判据），再选手段（[08](08-intent-first.md)）。
* 动笔前 → 先筛查适用标准：已登记清单（本文件“规范性引用标准”节）命中即引条款号；未登记域先检索 ISO/IEEE/国标/官方文档，吃透到条款级并落地；判“无适用”也留筛查结论（[08](08-intent-first.md) §13，ADR-0042）。
* 批量批次（波次/战役）开工 → 先立卡钉基准、列作废条件；新手段先小样本试金石；自报完成须独立复算；返工先按四元组归因登记（specs/004 §五）再返工，同一缺口二次发案必须升级防线（[08](08-intent-first.md) §9–12，ADR-0039）。
* 想用子代理（`Agent`／`Task`／workflow 扇出）跑任务 → 不许：主代理单干，翻译/检索/核对/工具一律主会话亲自做；仅当用户本轮提示词显式批准并写明范围才可派发（[06](06-governance.md) §子代理禁用，ADR-0034、ADR-0153）。常设例外两处：073-I（AZ 遍历）的只读裁定切片（ADR-0136）与 083 J 组的只读通读切片（ADR-0138）；**个数不限、资源自适应调度**，子代理只写 `state/` 草稿，经 `sep slice verify-az`／`verify-xref` 校验并逐条核对后由主代理单线程写库／并账。
* 改标题 → 只改 `zh/SUMMARY.md`，再跑 `sep check summary --sync-headers` 同步 H1；门禁与 CI 同器实拦，CI 不写回（[01](01-repository-structure.md)、ADR-0024）。
* 新术语 → 先入 `baseline/termbase/terms.tbx`（用 `sep termbase` 子命令登记），再经 `sep termbase render` 渲染生成 Markdown 登记册 `zh/shu-yu-biao.md`（装配产物，禁手改）后使用（[03](03-terminology.md)；ADR-0106）。
* 登记译法与正文不一致 / `sep check terms --docs` 告警 → 先按 D1–D5 定性再处置（修复／登记／豁免），**不得机械替换**；涉译法抉择或登记改动须联网查证留凭证（[03](03-terminology.md)、[ADR-0048](adr/0048-术语落地差异处置标准.md)）。
* 动手翻译 → 先建/查任务 `tasks/`，按状态机推进，禁止跳步（[04](04-translation-workflow.md)）。
* 上游变更落地（修订/换血）→ 先按 [ADR-0151](adr/0151-上游变更分级与处置限度.md) 分级（T1 格式／T2 元数据／T3 链接／T4 字词／T5 段节／T6 全量；取最高级、存疑从重），按 [04](04-translation-workflow.md) 上游更新处置表执行（仅 T6 才以 `sep task reopen --reason ...` 后接 `sep task clear` 两步全量置空重译，现行 CLI 无 `--clear` 旗标，见 [ADR-0163](adr/0163-task-reopen与clear两步组合契约对齐.md)）。
* 发现 `html/` 文字缺陷（typo、年份、人名、条目重复、缺空格）→ **不改 html/**（绝对冻结，与原始钉逐字节一致）：文字层入全局勘误表（`baseline/en-errata/en-errata.md`）＋中文译注承载；格式层入 `baseline/en-patches/` 补丁池（一补丁一文件，转换层应用，命中计数硬校验）；`en/` 忠实于 HTML 文字（[ADR-0062](adr/0062-en原始物文字冻结与全局勘误表.md)、[ADR-0076](adr/0076-英文侧审计产物三类目制.md)）。
* 想推进终审（sg-03）→ 不进行：仅用户显式指定的会话执行（`advance --step sg-03 --mandate "<指定记录>"`），未指定时条目停 sg-02_checked、done 冻结（[04](04-translation-workflow.md)、[ADR-0054](adr/0054-终审须用户显式指定会话.md)）。
* 引号、空格、表格格式 → 按 [02](02-style.md)，机器可判部分用 `sep check style` 预检。
* 学术规范（参考文献/译注/版本事实）→ 按 [07](07-academic-norms.md)，定点 `sep check academic --docs <路径> --strict`；收工前 `sep check --all` 一键全量。
* 开工与推送 → 除本机门禁外先看 main 的远端 CI 结论，红则先修红再做新工作；`sep check --all` 含 `golden` 门（黄金回放），新增根级目录、迁移冻结面或改检查器后必跑，并先重建二进制（ADR-0135）。
* 推送 → 先 `git pull --rebase`，被拒不硬推；force push 属用户授权期专属（[06](06-governance.md)）。
* 批量或破坏性动作 → 先满足宪法附加约束（可信基线 + 可回溯），见 [06](06-governance.md)。
* 批次/阶段符合性自检、信息项凭证规格、评审与度量口径 → 按 [09](09-process-standard.md) 三张自检单与字段表（ADR-0044）。
* 单体文档超 1000 行或 100KB → 按文件夹拆分（登记册与生成物豁免），见 [01](01-repository-structure.md) 与 ADR-0004。
* 根目录出现散件/未知目录 → 迁 `script/`（本地草稿）、`state/`（运行态）或 `specs/<NNN>-*/bin|results/`（入库凭证）；根目录白名单见 [01](01-repository-structure.md) 与 ADR-0023，门禁 `sep check junk`。
* 改 Rust 结构 / 工具链 / 依赖 / 构建 / 缓存 / 发布 / 脚本迁移 / CI 白名单 → 先读 [05/rust-engineering.md](05/rust-engineering.md)；预算数值以 ADR-0111 表 1 为准，标准登记以 `rules/standards.json` 为准。
* 改站点构建 / 主题 / 搜索 → 先读 [specs/072-zola-site/spec.md](../specs/072-zola-site/spec.md)；命令与门禁口径仍以 [05](05/index.md) 为准。
* 标准化中文 markdown / 尾序·编号·H1·脚注位次 / 回退重走体例校 → 按 [04](04-translation-workflow.md) rv-01 双轴与 ADR-0063；体例判定表在 04，判定权与规则所有权在 [05](05/index.md)。
* 动 `html/` 或 `en/` 的"看起来错了"处 → 先读 ADR-0062 三出口（文字→全局勘误表＋译注；HTML 格式→`baseline/en-patches/`；转换器缺陷→改 Rust 转换器 `sep-core/src/yuanwen*`）；`html/` 与 `en/` 文字一致性由不变量 I2/I3 机检（ADR-0063），禁手改产物。
