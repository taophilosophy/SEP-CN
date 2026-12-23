# 068 — 全项目 DuckDB 2.0.1 存储适用性评估

- 编号：`specs/068-duckdb-storage-eval`；立项日期：2026-11-30；**状态**：评估完成（结论＋证据＋建议＋改判表；不含生产迁移）
- 承办：主会话（ADR-0034 主代理单干）
- 上位：项目宪法、`rules/` 与其 ADR；本卡只做评估与只读试点，不改写任何事实源、不新增生产写回流程
- 用户指令：2026-11-30“对项目全体全量进行评估，哪些步骤、环节的产物/本身可以转为 DuckDB 2.0.1 数据库存储？根据国标、国际标准、规范。不计成本代价，力求最佳。”追加约束：“数据库访问一律使用 Rust 工具链（禁止 unsafe，符合既有规范）”“能用 Rust 不用 Python”“全局禁止 unsafe”。

## 0 方向声明（rules/08 §1、§13）

### 0.1 目标

1. 以国标、国际标准、项目规范为判据，清点全项目数据承载物，逐项判定能否转为 DuckDB 2.0.1 持久存储。
2. 给出目标架构、模式设计、Rust 访问层边界、迁移路线、验收判据与回退方案。
3. 用不少于 3 件真实数据做试金石，独立复算，留下可复核证据。

### 0.2 非目标

1. 不迁移生产数据、不改 `baseline/`、`tasks/`、`journal/`、`zh/`、`en/`、`html/`、`rules/` 的任何内容或单一事实源地位。
2. 不把 DuckDB 接入 `check_all.py`、CI 或站点构建；不新增常驻门禁。
3. 不把二进制数据库文件入库，不改变多机同步协议（仍只经 `origin/main`）。
4. 不写回任何事实源；试点数据库与 Parquet 导出只落在 `state/duckdb-eval/`（已忽略）。
5. 不将本卡扩展为规则修订或标准登记册修订；新增标准登记建议另走治理会话。

### 0.3 验收判据

1. 全量清点有文件数、体量、入库/未入库分层凭证。
2. 每个候选对象有“适合／有条件适合／不适合”结论及标准依据；依据可回溯到标准号、版本状态、来源与检索日。
3. 至少 3 件试金石跑通；行数、关键不变量独立复算一致；无解析异常。
4. 目标架构明确区分权威记录层与派生分析层；Rust 访问层零 `unsafe`、只用预处理语句/参数绑定。
5. 报告给出迁移阶段、验收门、回退方案与改判条件。

### 0.4 新手段试金石（rules/08 §10、ADR-0039）

本轮新手段为“DuckDB 2.0.1＋Rust 访问层”。试金石取 6 件，超过最低 3 件：

| 编号 | 试金石 | 源规模 | 覆盖的能力 |
| ---- | ---- | ---- | ---- |
| T1 | `baseline/entries.json` | 1,873 词条，4.6 MB | 嵌套对象、数组展开、版本钉 |
| T2 | `tasks/`＋`journal/` | 1,981/1,873 文件，27.5 MB＋45.7 KB | 文档型任务账、NDJSON 只追加事件 |
| T3 | 术语表＋人名表 | 9,244＋4,978 行 | Markdown 表格解析、概念/人名登记 |
| T4 | `article-ledger.json` | 33 MB，41,584 节 | 大嵌套 JSON、结构查询 |
| T5 | `assembly-patches/` | 1.2 GB，332,483 补丁 | 超大批量重复小对象、Appender 吞吐 |
| T6 | `specs/008` 查询缓存 | 25,750 文件，377 MB，1,165,664 命中 | 海量小 JSON、证据链查询 |

结论：6 件全部通过；未出现解析异常（`eval_anomaly=0`）。因此该手段可进入“影子库”阶段；生产化仍须另立卡。

### 0.5 标准研读边界

- 项目登记册 `rules/standards.json` 已登记的 65 条引用，沿用其 2026-11-25 检索状态，不重读全集。
- 未登记域（记录管理、数据质量、SQL/JSON、数据库迁移、术语库、长期保存）本轮联网检索，逐条给出官方来源与检索日。
- **付费标准正文未取得时，只引范围、摘要、官方预览中可见的条款；不臆造条款号**。报告中的“锚点”即该标准在本评估中的可用条款/主题位置；无法取得条款号者明确标注“范围/摘要”。
- 本报告不改 `rules/standards.json`；新增条目以“建议登记”列出，待治理会话按 ADR-0083 核对代替关系后入册。

### 0.6 裁定记录

- 2026-11-30 用户裁定：“全局禁止 unsafe”指**本仓库所写的 Rust crate 零 unsafe**；`duckdb-rs` 等依赖内部经 FFI 绑定 C++，属第三方组件，按 SBOM、许可证、漏洞审计与版本钉管理；我们不自写 FFI、不在自己的 crate 中写 `unsafe`。
- 因此本评估采用直接 `duckdb` crate 的安全 API；CLI 子进程方案只在“日后改判为依赖树零 unsafe”时启用。

**2026-11-30 用户裁定（迁移线终止，验证用途保留，共四轮）**：①“修订 069 任务书，放弃任何固定的数据库。仅对术语表、人名表的 JSON 产物标准化 TBX XML”；②“应 TBX XML 化的尽量 TBX XML 化。术语、人名的 Markdown 改为装配产物”；③“能 Rust 的避免使用 Python”，并就追问裁定“全链 Rust”“Markdown 不 TBX，并不冲突，TBX 用于查询存储工具链调用”“Python 版 `term_tbx.py` 重写后删除”；④“**不是放弃全部数据库，要保留 1.1–1.3 阶段中的用于格式验证的临时的 duckdb 数据库**”。据此，本卡的实施卡 `specs/069` 由 rev 1（DuckDB 分域迁移）收窄为 rev 2、rev 3（全链 Rust），rev 4 恢复格式验证临时库，rev 5 进一步**废弃两表的 JSON 层**（TBX 为唯一机器载体）并把验证库拆为**五库分域**（目录／条目／补丁／勘误／交割）：**持久化/权威库一律不采用；仅保留阶段 1.1–1.3 的五个格式验证临时库（验证后删除、不入库、不作第二事实源）**，见 `specs/069-tbx-standardization/spec.md` §5.6、§5.7。目录随范围更名为 `specs/069-tbx-standardization`。**本卡以下评估内容保持原样，仅作历史记录**：其“作权威记录层”的路径不进入实施；“临时验证仪器”的用途仅在 069 §5.6 的范围内保留。

## 1 结论摘要

**一句话结论：可以转，而且应当转；但只能转成“可重建的分析/工作层”，不能转成唯一权威记录层。**

1. **权威记录层保持文件＋git＋SHA-256**：`html/`、`en/`、`zh/`、`baseline/`、`tasks/`、`journal/`、`rules/` 的真值仍以开放文本格式保存。DuckDB 原生文件是二进制、单写者、存储版本 69，不能跨克隆合并，也不满足记录管理标准对真实性、可靠性、完整性、可用性的长期要求。
2. **分析/工作层用 DuckDB**：把结构化、机器生成、查询价值高的对象规范化为表，供进度、饱和判定、术语证据、目录网络、质量度量、补丁分析使用；数据库可随时从权威文件重建。
3. **最适合的六类对象**：①`specs/008` 术语查询缓存（25,750 JSON／377 MB）；②`assembly-patches`（1.2 GB／332,483 补丁）；③`article-ledger`（33 MB／41,584 节）；④`entries`＋`catalog`＋`mulu-map`；⑤`tasks`＋`journal`；⑥术语表＋人名表。前两类单独就能把约 1.6 GB JSON 压成约 200 MB 级 Parquet。
4. **有条件适合**：`zh/`、`en/`、`html/` 全文只做派生索引/全文检索，不做权威副本；`assets/`、PDF、原始 HTML 只做元数据索引。
5. **不适合/禁止**：原始 HTML 字节、图片二进制、`.git`、`state/`、`script/`、`.mimosa/` 扫描缓存、构建产物、`.secrets/` 一律不入库。
6. **Rust 访问层可行**：`duckdb-rs 1.20001.0` 对应 DuckDB 2.0.1；我们的 crate 可 `#![forbid(unsafe_code)]`，用 `prepare`＋`params!`＋`Appender` 完成全部读写。依赖内部经 FFI 绑定 C++，属第三方组件审计范围，不是我们代码中的 `unsafe`。
7. **供应链有真实门槛**：默认特性会经 `ureq` 引入 `webpki-roots` 的 `CDLA-Permissive-2.0`，现有 `sep-core/deny.toml` 拒绝；改为 `default-features=false`＋本地固定版 `libduckdb` 后，`cargo deny` 的 advisories/bans/licenses/sources 全过。
8. **不等于“数据库即记录”**：DuckDB 无内部权限边界、无多进程多写、触发器不随 `EXPORT DATABASE` 导出；数据库只能作为可丢弃的派生件，不能作为审计底稿。
9. **最佳架构是四平面**：记录平面（canonical）＋分析平面（DuckDB/Parquet）＋访问平面（Rust `sep-db`）＋证据平面（ETL manifest/质量表）。四者职责分离，任何一层都不能替代另一层。
10. **若只做一件事**：先把 `specs/008` 查询缓存与 `assembly-patches` 规范化为 Parquet＋DuckDB 影子库；这是体量最大、收益最高、风险最低的起点。

## 2 方法与证据

### 2.1 全量清点

- Rust 清点器 `bin/sep-db-eval/src/bin/inventory.rs`，只读；输出 `results/inventory.json`。
- 工作树：1,040,929 文件／19.7 GB（含 `state/` 中本次试点新增的库、导出与构建缓存）。
- 入库（git tracked）：48,039 文件／2.5 GB。
- 未入库：`.mimosa/` 7.4 GB、`state/` 5.8 GB、`script/` 2.0 GB、`.vitepress/` 796 MB、`sep-core/target/` 745 MB，以及 `node_modules` 等构建缓存。
- 结论：**评估对象应是入库的 2.5 GB，而不是工作树的 19.7 GB**；缓存与运行态不应进入数据库。

### 2.2 试点

- 工程：`bin/sep-db-eval/`，Rust 2024，`#![forbid(unsafe_code)]`，`[lints.rust] unsafe_code="forbid"`。
- 依赖：`duckdb = { version = "=1.20001.0", default-features = false }`，链接本机固定版 DuckDB 2.0.1 预编译库。
- 数据库：`state/duckdb-eval/sep_cn_eval.duckdb`；导出：`state/duckdb-eval/export/`（Parquet＋`schema.sql`＋`load.sql`）。
- 证据：`results/pilot-summary.json`、`results/analytics.json`、`results/inventory.json`。
- 复算：两次独立重建，行数、库字节数、导出字节数完全一致；未做逐文件哈希比对，列为后续验收项。

### 2.3 标准检索

- 已登记条目：`rules/standards.json`（65 条 cited、23 条 adopted，检索日 2026-11-25）。
- 新增检索：ISO 13008:2022、ISO/TR 8344:2024、ISO 14721:2025、ISO 16363:2025、ISO 30301:2019、ISO/TS 7538:2024、ISO 16175-1:2020、ISO 8000-1:2022、ISO 8000-61:2016、ISO/IEC 25012:2008、ISO/IEC 25024:2015、ISO/IEC 25010:2023、GB/T 36344-2018、GB/T 36073-2025、ISO/IEC 11179-1:2023、GB/T 13725-2019、GB/T 16786-2007、GB/T 15237-2025、ISO 12620-1/-2:2022、ISO 24613-1:2024 等；检索日 2026-11-30。
- 引用原则：标准号＋名称＋状态＋来源＋检索日；“条款锚点”只写到已公开可见的范围、摘要或预览条款。

## 3 全量清点与分层

### 3.1 顶层目录

| 目录 | 入库文件 | 入库体量 | 主要性质 | 结论 |
| ---- | ----: | ----: | ---- | ---- |
| `baseline/` | 1,916 | 1,247.9 MB | 基线、英文模板契约、装配补丁、勘误账 | T1＋T2 |
| `en/` | 4,262 | 301.9 MB | 英文 Markdown 镜像 | T2（全文索引） |
| `html/` | 5,423 | 363.8 MB | 冻结原始 HTML | T3（仅元数据/哈希） |
| `zh/` | 1,918 | 5.4 MB | 译文、术语表、人名表、目录 | T1＋T2 |
| `tasks/` | 2,003 | 27.5 MB | 任务账 | T1 |
| `journal/` | 1,874 | 45.7 KB | 只追加事件日志 | T1 |
| `rules/` | 162 | 0.9 MB | 规则与登记册 | T1（只读镜像） |
| `specs/` | 29,965 | 639.5 MB | 规格、结果、查询缓存、凭证 | T1＋T2 |
| `tools/` | 252 | 2.8 MB | 检查器与管线代码 | 不入库（代码） |
| `assets/` | 156 | 18.0 MB | 图片资产 | T3（仅元数据） |
| `public/` | 2 | 0.1 MB | 站点生成物 | T3（生成） |
| `sep-core/` | 15 | 0.1 MB | Rust 源码 | 不入库（代码） |
| `state/` | 0（忽略） | 5.8 GB（含试点） | 运行态、缓存、试点库 | T3（可重建） |
| `script/` | 0（忽略） | 2.0 GB | 本地草稿 | T3（不入库） |
| `.mimosa/` | 0（忽略） | 7.4 GB | 安全扫描缓存 | T3（仅摘要） |
| `.vitepress/`、`sep-core/target/`、`node_modules` | 少量/忽略 | 约 1.5 GB＋ | 构建缓存 | T3（不入库） |

注：T1＝直接入库（收益最高）；T2＝派生索引，文件仍是权威；T3＝不入库或仅元数据。

### 3.2 结构化数据对象

| 对象 | 文件 | 体量 | 记录量 | 试点 | 结论 |
| ---- | ----: | ----: | ---- | ---- | ---- |
| `baseline/entries.json` | 1 | 4.6 MB | 1,873 词条；2,671 作者；13,414 归档事件；4,960 文件 | 是 | T1 |
| `baseline/catalog.json` | 1 | 530 KB | 1,873 条目；652 别名；187 集群母行 | 是 | T1 |
| `baseline/mulu-map.json` | 1 | 529 KB | 1,883 行 | 是 | T1 |
| `baseline/en-template/article-ledger.json` | 1 | 33 MB | 1,873 词条；41,584 节；23,297 链接 | 是 | T1 |
| `baseline/en-template/assembly-patches/` | 1,874 | 1.2 GB | 332,483 补丁 | 是 | T1 |
| `baseline/en-template/page-layout.json` | 1 | 1.4 MB | 1,873 词条版式 | 否 | T1 候选 |
| `baseline/en-errata/divergences.json` | 1 | 113 KB | 113 tombstone | 是 | T1 |
| `tasks/**/*.json` | 1,981 | 27.5 MB | 1,875 任务；905 步；1 todo | 是 | T1 |
| `journal/**/*.ndjson` | 1,873 | 45.7 KB | 281 事件；84 非空文件 | 是 | T1 |
| `zh/shu-yu-biao.md` | 1 | 1.8 MB | 9,244 行 | 是 | T1 |
| `zh/ren-ming-biao.md` | 1 | 1.3 MB | 4,978 行 | 是 | T1 |
| `specs/008/.../queries/` | 25,750 | 377 MB | 25,750 查询；1,165,664 命中 | 是 | T1 |
| `specs/008/.../harvest-cache/` | 2,422 | 436 MB | 2,422 计数映射 | 否 | T1 候选 |
| `specs/009/` | 1,883 | 13.4 MB | 归一性复核结果 | 否 | T1 候选 |
| `specs/007/` | 243 | 3.5 MB | 审阅结果 | 否 | T1 候选 |
| `specs/**/*.jsonl` | 62 | 80.7 MB | 公式/逻辑/审计明细 | 否 | T1 候选（可直接查询） |
| `specs/**/*.tsv` | 227 | 28.1 MB | 台账/凭证 | 否 | T1 候选（可直接查询） |
| `rules/*.json` | 16 | 约 0.2 MB | 22 节点；65 引用；23 采纳 | 是 | T1 |
| `zh/SUMMARY.md` | 1 | 249 KB | 2,787 行 | 否 | T1 候选 |
| `zh/mu-lu-s.md` | 1 | 206 KB | 5,274 行 | 否 | T1 候选 |

## 4 标准基线

### 4.1 记录、归档与迁移

| 标准 | 名称/锚点 | 状态 | 在本评估中的用法 | 来源/检索 |
| ---- | ---- | ---- | ---- | ---- |
| ISO 15489-1:2016 | 信息与文献——记录管理——原则；记录四性（真实性、可靠性、完整性、可用性） | 现行；2026-11-06 转 90.92 修订中 | 权威记录层必须保留可审计副本；DuckDB 只作派生 | `rules/standards.json` C39；2026-11-25 |
| ISO 13008:2022 | 数字记录转换与迁移过程；规划、要求、程序；保持四性；测试、版本控制、验证 | 现行（Edition 2，2022-10） | 迁移必须可验证、可回退、有 ETL 凭证 | iso.org/standard/75569.html；2026-11-30 |
| ISO/TR 8344:2024 | 结构化数据环境中的记录管理问题与考虑 | 现行（2024-04） | 数据库中的记录需治理、元数据、完整性控制 | iso.org/standard/83138.html；2026-11-30 |
| ISO 30301:2019 | 记录管理体系——要求（MSR） | 现行；Amd 1:2024 | 记录管理治理框架 | iso.org/standard/74292.html；2026-11-30 |
| ISO/TS 7538:2024 | 记录处置功能要求 | 现行（2024-08） | 留存/销毁策略；对应 `rules/retention.json` | iso.org/standard/83150.html；2026-11-30 |
| ISO 16175-1:2020 | 管理数字记录软件的功能要求：捕获与分类、留存与处置、完整性与维护、发现/使用/共享（4.2.1–4.2.4） | 现行（2020-07） | 数据库作为业务系统时的功能清单 | iso.org/standard/74294.html；2026-11-30 |
| ISO 14721:2025 | OAIS 参考模型；摄入、 archival storage、数据管理、访问、迁移 | 现行（Edition 3，2025-03） | DuckDB 不是保存格式；Parquet/JSON＋模式＋哈希才是 | iso.org/standard/87471.html；2026-11-30 |
| ISO 16363:2025 | 可信数字仓储审计与认证 | 现行（Edition 2，2025-03） | 若数据库承担仓储职责，需组织/对象管理/基础设施与安全审计 | iso.org/standard/87472.html；2026-11-30 |
| GB/T 26162-2021 | 信息与文献——记录管理 | 现行（2022-07-01 实施） | 与 ISO 15489 对齐的中文记录管理基线 | `rules/standards.json` C40；2026-11-25 |
| GB/T 18894-2016 | 电子文件归档与电子档案管理规范 | 现行 | 归档包、元数据、凭证 | `rules/standards.json` C41；2026-11-25 |
| DA/T 22-2015 | 归档文件整理规则 | 现行 | 归档整理与目录 | `rules/standards.json` C42；2026-11-25 |

### 4.2 数据质量、元数据与治理

| 标准 | 名称/锚点 | 状态 | 在本评估中的用法 | 来源/检索 |
| ---- | ---- | ---- | ---- | ---- |
| ISO 8000-1:2022 | 数据质量——概览；原则、路径、系列结构 | 现行（2024 确认） | 数据质量治理与生命周期 | iso.org/standard/81745.html；2026-11-30 |
| ISO 8000-61:2016 | 数据质量管理：过程参考模型 | 现行（2022 确认） | ETL/质量过程设计 | iso.org/standard/63086.html；2026-11-30 |
| ISO/IEC 25012:2008 | 数据质量模型；15 个特性（固有/系统依赖） | 现行（2025 确认） | 完整性、准确性、一致性、时效性等维度 | iso.org/standard/35736.html；2026-11-30 |
| ISO/IEC 25024:2015 | 数据质量测量 | 现行（2022 确认） | 指标与度量 | iso.org/standard/35749.html；2026-11-30 |
| ISO/IEC 25010:2023 | 产品质量模型（九特性） | 现行（2023-11） | 架构质量属性 | iso.org/standard/78176.html；2026-11-30 |
| GB/T 36344-2018 | 信息技术——数据质量评价指标 | 现行；2025-03-04 复审结论“修订” | 中文数据质量指标框架 | openstd.samr.gov.cn；2026-11-30 |
| GB/T 36073-2025 | 数据管理能力成熟度评估模型（DCMM） | 现行（2025-12-31 发布/2026-07-01 实施，代替 2018 版） | 数据管理能力域/能力项/成熟度 | openstd.samr.gov.cn；2026-11-30 |
| ISO/IEC 11179-1:2023 | 元数据注册（MDR）——框架 | 现行（Edition 4，2023-01） | 表/列元数据、识别、来源、质量监控 | iso.org/standard/78914.html；2026-11-30 |
| ISO/IEC 11179-5:2015 | 元数据注册——命名原则 | 现行；DIS 第 4 版 40.60 | 表、列、标识符命名 | `rules/standards.json` C43；2026-11-25 |

### 4.3 术语与语言资源

| 标准 | 名称/锚点 | 状态 | 在本评估中的用法 | 来源/检索 |
| ---- | ---- | ---- | ---- | ---- |
| GB/T 13725-2019 | 建立术语数据库的一般原则与方法；建设原则、类型与信息流程、系统基本要求、建立过程、生成与使用、管理与维护、资源共享 | 现行（2020-03-01 实施；2025-12-08 复审继续有效） | 术语库建设的直接国标依据 | openstd.samr.gov.cn（hcno 8E24EBB690EE751AF0CDA643E6B0EAA5）；2026-11-30 |
| GB/T 16786-2007 | 术语工作——计算机应用——数据类目；名称、内容和表达法 | 现行；修订计划 20256385-T-469 在征求意见 | 术语字段/数据类目 | std.samr.gov.cn；2026-11-30 |
| GB/T 15237-2025 | 术语工作及术语科学——词汇（IDT ISO 1087:2019） | 现行（2025-11-01 实施，代替 GB/T 15237.1-2000） | 术语概念/术语/定义词汇 | std.samr.gov.cn；2026-11-30 |
| ISO 12620-1:2022 | 术语资源管理——数据类目——第1部分：规范；4 数据类目；5 规范建议；6.1.1 唯一助记标识；6.1.2 PID；6.1.3 规范名称 | 现行（90.92，拟修订） | 术语数据类目与注册库 | iso.org/standard/79078.html；2026-11-30 |
| ISO 12620-2:2022 | 数据类目——第2部分：注册库；4.2 DCR 要求；4.4 数据类目选择；5 治理角色 | 现行（90.92，拟修订） | 术语库治理、导出与访问控制 | iso.org/standard/79018.html；2026-11-30 |
| ISO 30042:2019 | 术语交换格式 TBX | 现行；第3版 CD 已转 DIS（30.99，2026-09-09） | 术语库交换/导出 | `rules/standards.json` C12；2026-11-25 |
| GB/T 44227-2024 | 术语资源的 TBX（MOD ISO 30042:2019） | 现行（2025-02-01 实施） | 中文术语交换 | `rules/standards.json` C13；2026-11-25 |
| ISO 24613-1:2024 | LMF 核心模型 | 现行（Edition 2，2024-01） | 词库/词汇资源建模参考 | iso.org/standard/82014.html；2026-11-30 |
| ISO 24613-2:2020 | LMF 机器可读词典模型 | 现行（2026 确认） | 词典型数据参考 | iso.org/standard/75407.html；2026-11-30 |
| ISO 24613-5:2022 | LMF 词汇库交换（LBX）序列化 | 现行 | 词库交换参考 | ISO/TC 37/SC 4 目录；2026-11-30 |
| ISO 25964-1:2011 | 叙词表与信息检索——第1部分 | 现行；第2版 60.00（2026-10） | 概念层级/ broader-narrower 关系 | `rules/standards.json` C47；2026-11-25 |
| ISO 704:2022 | 术语工作——原则与方法 | 现行 | 概念导向、定义、术语 | `rules/standards.json` C07；2026-11-25 |
| ISO 1087:2019 | 术语工作——词汇 | 现行 | 概念/术语/名称 | `rules/standards.json` C08；2026-11-25 |
| ISO 10241-1:2011 | 术语条目——第1部分 | 现行（2022 确认） | 术语条目结构 | `rules/standards.json` C09；2026-11-25 |
| GB/T 10112-2019 | 术语工作——原则与方法 | 现行；2025-12-02 复审结论“修订” | 中文术语原则 | `rules/standards.json` C11；2026-11-25 |

### 4.4 翻译、质量与项目记录

| 标准 | 名称/锚点 | 状态 | 在本评估中的用法 | 来源/检索 |
| ---- | ---- | ---- | ---- | ---- |
| ISO 17100:2015（+Amd 1:2017） | 笔译服务要求；翻译过程、项目准备、QA | 现行（90.92 修订中） | 任务/步骤/审校记录 | `rules/standards.json` C01；2026-11-25 |
| ISO 5060:2024 | 翻译产出评估；错误分类、严重度、抽样 | 现行（2024-02） | QA 结果表、评分卡、抽样 | `rules/standards.json` C03；2026-11-25 |
| ISO 18587:2017 | 机器翻译输出的译后编辑——要求 | 现行；DIS 第2版在票 | `pe` 字段与 PE 记录 | `rules/standards.json` C04；2026-11-25 |
| ISO 11669:2024 | 翻译项目规格 | 现行（2024-03） | `project_spec` 字段 | `rules/standards.json` C06；2026-11-25 |
| GB/T 19363.1-2022 | 笔译服务要求（IDT ISO 17100） | 现行（2023-07-01 实施） | 中文笔译服务过程 | `rules/standards.json` C02；2026-11-25 |
| GB/T 40036-2021 | 机器翻译结果的译后编辑要求（IDT ISO 18587） | 现行（2021-11-01 实施） | PE 记录 | `rules/standards.json` C05；2026-11-25 |
| GB/T 19682-2005 | 翻译服务译文质量要求 | 现行 | 译文质量指标 | `rules/standards.json` C58；2026-11-25 |
| CY/T 123-2015 | 学术出版规范——中文译著 | 现行 | 译著体例/记录 | `rules/standards.json` C31；2026-11-25 |
| CY/T 266-2023 | 图书编校质量差错判定 | 现行 | 差错率/格式差错 | `rules/standards.json` C36；2026-11-25 |

### 4.5 数据格式、数据库与架构

| 标准/规范 | 名称/锚点 | 状态 | 在本评估中的用法 | 来源/检索 |
| ---- | ---- | ---- | ---- | ---- |
| ISO/IEC 9075-1:2023 | SQL——第1部分：框架 | 现行（Edition 6；Cor 1:2026） | SQL 概念框架 | iso.org/standard/76583.html；2026-11-30 |
| ISO/IEC 9075-2:2023 | SQL——第2部分：基础（含 SQL:2023 JSON 数据类型与 SQL/JSON 语法） | 现行（Edition 6；Cor 1:2026） | 关系/JSON 查询基线 | iso.org/standard/76584.html；2026-11-30 |
| ISO/IEC 9075-14:2023 | SQL——第14部分：SQL/XML | 现行（Edition 6；Cor 1:2026） | XML 数据（TBX）边界 | iso.org/standard/76587.html；2026-11-30 |
| ISO/IEC 21778:2017 | JSON 数据交换语法 | 现行 | canonical JSON 格式基线 | ISO/IEC 21778:2017 |
| ISO 8601-1:2019；GB/T 7408.1-2023 | 日期时间表示 | 项目登记册“待核” | 时间字段统一 | `rules/standards.json` C54/C55 |
| ISO/IEC 10646:2020；GB 18030-2022 | 通用多八位编码字符集 | 现行 | UTF-8 文本/中文编码 | ISO/IEC 10646:2020；GB 18030-2022 |
| ISO 639（各部件）；ISO 3166-1 | 语言代码；国家代码 | 现行 | 术语/人名语言与籍属 | ISO 639；ISO 3166-1 |
| Apache Parquet 文件格式规范 | 列式存储格式 | 开放规范 | 导出/互操作/长期可读 | parquet.apache.org/docs/file-format/；2026-11-30 |
| Apache Arrow 列式格式规范 | 内存/交换列式格式 | 开放规范 | 与 Parquet/查询引擎互操作 | arrow.apache.org/docs/format/Columnar.html；2026-11-30 |
| DuckDB 2.0 存储 | 存储版本 69（v2.0.x）；旧版不可读 | 官方文档 | 固定 2.0.1；跨版本用导出/导入 | duckdb.org/docs/2.0/internals/storage；2026-11-30 |
| DuckDB 2.0 并发 | 单进程多写线程；多进程写经 Quack；只读多进程 | 官方文档 | 不作为多机权威写入 | duckdb.org/docs/2.0/connect/concurrency；2026-11-30 |
| DuckDB 2.0 约束/触发器 | PK/FK/UNIQUE/CHECK/NOT NULL；触发器 2.0 引入 | 官方文档 | 质量约束；触发器不随导出 | duckdb.org/docs/2.0/sql/constraints；duckdb.org/docs/2.0/sql/statements/create_trigger；2026-11-30 |
| DuckDB 2.0 导出 | `EXPORT DATABASE` 到 CSV/Parquet；触发器不导出 | 官方文档 | 可移植导出/回退 | duckdb.org/docs/2.0/sql/statements/export；2026-11-30 |
| ISO/IEC/IEEE 12207:2026 | 软件生命周期过程 | 现行（2017 版废止） | 配置管理/迁移过程 | `rules/standards.json` C45；2026-11-25 |
| ISO/IEC/IEEE 15289:2019 | 信息项内容 | 现行（90.92 修订中） | 规格/记录信息项 | `rules/standards.json` C52；2026-11-25 |
| ISO/IEC/IEEE 42010:2022 | 架构描述 | 现行（2022-11） | 架构视点/模型 | iso.org/standard/74393.html；2026-11-30 |

### 4.6 安全、审计与规则起草

| 标准 | 名称/锚点 | 状态 | 在本评估中的用法 | 来源/检索 |
| ---- | ---- | ---- | ---- | ---- |
| GB/T 22239-2019 | 网络安全等级保护基本要求；第6–10章各级安全要求 | 现行（2019-12-01 实施） | 访问控制、完整性、备份恢复 | openstd.samr.gov.cn（hcno BAFB47E8874764186BDB7865E8344DAF）；2026-11-30 |
| GB/T 37988-2019 | 数据安全能力成熟度模型（DSMM） | 现行（2020-03-01 实施；复审“修订”） | 数据生命周期安全能力 | std.samr.gov.cn；2026-11-30 |
| ISO/IEC 42001:2023 | AI 管理体系 | 现行 | LLM 辅助翻译/模型数据治理 | `rules/standards.json` C63；2026-11-25 |
| ISO/IEC 23894:2023 | AI 风险管理 | 现行 | 风险登记 | `rules/standards.json` C64；2026-11-25 |
| ISO 19011:2026 | 管理体系审核指南 | 现行（Edition 4，2026-05） | 审计证据/审核程序 | iso.org/standard/19011；2026-11-30 |
| GB/T 1.1-2020 | 标准化文件的结构和起草规则 | 现行 | 规则/报告体例 | `rules/standards.json` C49；2026-11-25 |

## 5 逐对象评估矩阵

| 对象 | 性质 | 结论 | 入库形态 | 标准依据 |
| ---- | ---- | ---- | ---- | ---- |
| `html/` 原始 HTML | 冻结事实源（字节） | **不适合**作数据库内容；仅元数据/哈希/全文索引 | `source_file`（路径、SHA-256、字节、状态） | ISO 15489、ISO 13008、ISO 14721；ADR-0062 |
| `en/` Markdown 镜像 | 派生物/可重建 | **有条件适合**：全文/段落派生索引 | `en_doc`、`en_para`、FTS | ISO 13008、ISO/IEC 25012 |
| `zh/` 译文 | 事实源（文本） | **有条件适合**：全文/段落/QA 派生索引 | `zh_doc`、`zh_para`、QA 表 | ISO 17100、ISO 5060、CY/T 266 |
| `assets/` 图片 | 事实源（二进制） | **不适合**：仅元数据/哈希 | `asset` | ISO 15489、ISO 14721 |
| `baseline/entries.json` | 事实源（版本钉） | **适合**：派生主库 | `entry`、`entry_author`、`archive_event`、`entry_file`、`yuanwen` | ISO 15489、ISO 13008、ISO/TR 8344、ISO 14721 |
| `baseline/catalog.json` | 事实源（目录快照） | **适合**：目录网络表 | `catalog_item`、`catalog_alias`、`catalog_cluster` | ISO 25964-1、ISO 15489 |
| `baseline/mulu-map.json` | 事实源/派生 | **适合**：分类目录表 | `mulu_row`、`mulu_node` | ISO 25964-1、ADR-0009/0057 |
| `baseline/en-template/article-ledger.json` | 派生物（结构补集） | **适合**：结构表 | `article_entry`、`article_section`、`article_link` | ISO 13008、ISO/IEC 25012 |
| `baseline/en-template/assembly-patches/` | 派生物（格式补丁） | **适合**：补丁表/Parquet | `assembly_summary`、`assembly_patch` | ISO 13008、ISO 15489；ADR-0062/0076 |
| `baseline/en-template/page-layout.json` | 派生物 | **适合**：版式表 | `page_layout` | ISO 13008、ISO/IEC 25012 |
| `baseline/en-template/anomalies.json` | 事实源（例外登记） | **适合**：例外表 | `template_anomaly` | ADR-0076、ISO 13008 |
| `baseline/en-errata/en-errata.md` | 事实源（人读勘误） | **有条件适合**：派生索引；MD 保留 | `errata` | ISO 15489、ISO 13008；ADR-0076 |
| `baseline/en-errata/divergences.json` | 事实源（分歧账） | **适合**：分歧/墓碑表 | `divergence`、`divergence_tombstone` | ISO 15489、ISO 13008；ADR-0045 |
| `baseline/en-patches/*.patch`＋INDEX | 事实源（补丁池） | **有条件适合**：元数据索引；补丁文件保留 | `patch_index` | ISO 13008；ADR-0076 |
| `baseline/term-concepts.md`、`termbase-sample.tbx` | 事实源/样例 | **适合**：概念/术语/等值表 | `concept`、`term`、`designation`、`equivalent` | GB/T 13725、ISO 12620、ISO 30042、ISO 704/1087 |
| `zh/shu-yu-biao.md` | 事实源（术语登记） | **适合**：术语库工作副本 | `term`＋概念层 | GB/T 13725、GB/T 16786、ISO 12620、ISO 30042、GB/T 44227 |
| `zh/ren-ming-biao.md` | 事实源（人名登记） | **适合**：人名表 | `person` | GB/T 28039-2011、ISO 3166、ISO 639；ADR-0022 |
| `zh/SUMMARY.md` | 事实源（结构） | **适合**：结构索引 | `summary_row`、`summary_node` | ADR-0009/0057、ISO 25964-1 |
| `zh/mu-lu-s.md` | 事实源（分类目录） | **适合**：分类索引 | `mulu_node`、`mulu_row` | ADR-0009/0057、ISO 25964-1 |
| `zh/PROGRESS.md` | 生成物 | **适合**：由视图生成 | `progress_view` | ISO/IEC 15939；ADR-0015 |
| `tasks/**/*.json` | 事实源（调度状态） | **适合**：工作库/派生 | `task`、`task_step`、`task_todo`、`task_blocker` | ISO 11669、ISO 17100、ISO 5060、ISO 18587 |
| `journal/**/*.ndjson` | 事实源（只追加事件） | **适合**：事件库/派生视图 | `journal_event`＋视图 | ISO 15489、ISO 13008、ISO/IEC/IEEE 12207；J4/J5/J7 |
| `rules/*.json` | 事实源（规则登记） | **适合**：只读镜像/校验库 | `rule_doc`、`pipeline_node`、`standard_cited`、`standard_adopted` | ISO/IEC 11179-1/-5、ISO 15489、GB/T 1.1 |
| `specs/008/.../queries/` | 证据/缓存（机器生成） | **最适合**：主库/Parquet | `term_query`、`term_hit` | GB/T 13725、ISO 12620、ISO 8000、ISO/IEC 25012 |
| `specs/008/.../harvest-cache/` | 缓存（机器生成） | **适合**：计数映射表/Parquet | `harvest_count` | GB/T 13725、ISO 12620 |
| `specs/009/`、`specs/007/` | 证据（机器生成） | **适合**：复核结果表 | `review_result` | ISO 5060、ISO 19011 |
| `specs/**/*.jsonl`、`*.tsv`、`*.csv` | 证据（机器生成） | **适合**：直接查询/表 | 按数据集建表 | ISO 5060、ISO/IEC 25024、GB/T 36344 |
| `specs/**/*.md` | 规格/记录（人读） | **有条件适合**：全文索引；文件保留 | `spec_doc`、FTS | ISO/IEC/IEEE 15289、ISO 15489 |
| `specs/025/.../bin/*.pdf` 等标准凭证 | 证据（二进制） | **不适合**：仅元数据索引 | `standard_evidence` | ISO 15489；ADR-0088 |
| `tools/`、`sep-core/` 源码 | 代码 | **不适合**：不入库 | — | ADR-0023 |
| `public/` 站点生成物 | 生成物 | **不适合**：由构建生成 | — | ADR-0064 |
| `state/`、`script/`、`.mimosa/`、构建缓存 | 运行态/缓存 | **不适合**：可重建；仅摘要 | `security_finding`（摘要） | ADR-0023；GB/T 22239/37988 |
| `.secrets/` | 秘密 | **禁止** | — | GB/T 22239、GB/T 37988 |

## 6 逐环节评估（22 节点＋六轴）

| 环节 | 产物 | 入库表/形态 | 结论 | 说明 |
| ---- | ---- | ---- | ---- | ---- |
| ex-01 | `en/<slug>/index.html`；lock 事件 | `source_file`、`journal_event` | 元数据/事件入库；HTML 文件不入 | 字节冻结（ADR-0062） |
| ex-02 | `yuanwen/*.md`；`baseline/en-patches/` | `en_doc`（派生）、`patch_index` | 派生索引；文件保留 | 转换保真 I2/I3 |
| ex-03 | 反校报告（结构差异、字符差异） | `conversion_finding` | 入库 | 审计结果 |
| ex-04 | s0 事件；疑点清单 | `journal_event`、`source_finding` | 入库 | 源审计 |
| ex-05 | F1 事件 | `journal_event` | 入库 | 格式闭合 |
| tr-01 | 术语摘录表；提示词 | `term_candidate`、`term_query` | 入库 | 术语证据 |
| tr-02 | 译文 step2；双版账本 | `task_step`、`paragraph_ledger` | 工作库 | 账本可入库；正文文件保留 |
| tr-03 | 对照记录 | `comparison_finding` | 入库 | 对齐/差异 |
| tr-04 | 修改 diff；语体结论 | `style_finding`、`journal_event` | 入库 | 语体判定 |
| tr-05 | F2 事件 | `journal_event` | 入库 | 格式闭合 |
| rv-01 | 术语锁定记录；勘误核销表 | `term_lock`、`errata` | 入库 | 术语/勘误 |
| rv-02 | 审计记录（changes: 开头） | `audit_finding` | 入库 | 变更审计 |
| rv-03 | `cite-manifest.json` | `citation` | 入库 | 引文 |
| rv-04 | `logic-skeleton.jsonl` | `logic_skeleton` | 入库（可直接查询） | 逻辑 |
| rv-05 | `grammar-report.json` | `grammar_finding` | 入库 | 语法 |
| rv-06 | `register-report.md` | `register_finding` | 派生入库 | 语域 |
| rv-07 | `measure-manifest.json` | `measurement` | 入库 | 计量 |
| rv-08 | `punct-report.json` | `punct_finding` | 入库 | 标点 |
| rv-09 | s3 凭证（适用规范基线结论） | `journal_event`、`spec_baseline` | 入库 | 验收 |
| sg-01/02/03 | 适切性/复核/签字 | `journal_event`、`review_record` | 入库 | 签核 |
| q1–q6 | 六轴质量结果 | `qa_finding` | 入库 | ISO 5060/25012 |
| s2.4/s2.5/s3 | 检查结果/事件 | `qa_finding`、`journal_event` | 入库 | 三轴/体例 |
| 目录网络重放 | 四方互转结果 | `catalog_node`、`catalog_edge` | 入库 | ISO 25964 |
| 术语提取/查证 | 候选池、查询缓存 | `term_candidate`、`term_query`、`term_hit` | 入库（最适合） | GB/T 13725 |
| 进度/度量 | PROGRESS、指标 | `progress_view`、`metric` | 由 DB 生成 | ISO/IEC 15939 |
| 安全扫描 | findings 摘要 | `security_finding` | 摘要入库；原始缓存不入 | GB/T 22239/37988 |
| PDF/站点构建 | PDF、站点产物 | 元数据索引 | 不入库 | ADR-0064 |

## 7 目标架构

### 7.1 四平面

```text
权威记录平面（git）                 分析平面（DuckDB/Parquet）           访问平面（Rust）
┌─────────────────────────┐        ┌──────────────────────────┐        ┌─────────────────────────┐
│ html/ en/ zh/            │  读    │ sep_cn.duckdb            │  查询  │ sep-db build/verify/    │
│ baseline/ tasks/ journal/│ ─────> │ 规范化表 + 视图 + FTS     │ <────> │ query/export/progress   │
│ rules/ specs/ 证据       │  ETL   │ Parquet 导出             │        │ #![forbid(unsafe_code)] │
└─────────────────────────┘        └──────────────────────────┘        └─────────────────────────┘
             │                                  │                                  │
             └────────────── 证据平面：ETL manifest、行数/哈希、schema 版本、构建凭证 ──────────────┘
```

### 7.2 权威记录平面

- 保留现有文本/结构化格式：JSON、NDJSON、Markdown、TBX XML、补丁文件、PDF 凭证。
- git 是合并与审计机制；SHA-256 清单是完整性凭证；`rules/retention.json` 定永久留存/ADR 销毁。
- 任何数据库都不得成为唯一副本；数据库删除后必须能从记录平面重建。

### 7.3 分析平面

- 单文件 `sep_cn.duckdb`，由 Rust ETL 从记录平面重建；每台克隆各自重建，不入 git。
- 规范化核心表：`entry`、`entry_author`、`archive_event`、`entry_file`、`yuanwen`、`catalog_item`、`mulu_row`、`task`、`task_step`、`journal_event`、`term`、`person`、`article_section`、`assembly_patch`、`term_query`、`term_hit`、`divergence`、`rule_doc`、`pipeline_node`、`standard_cited`。
- 视图：`v_progress`、`v_saturation`、`v_stale_pin`、`v_term_evidence`、`v_catalog_graph`、`v_archive_index`、`v_quality_metrics`。
- Parquet 导出：`EXPORT DATABASE ... (FORMAT parquet)`；用于跨工具、跨版本、长期读取。
- 数据库文件与导出均在 `state/` 或 CI artifact；不作为发布内容。

### 7.4 访问平面（Rust）

- 二进制：`sep-db`，建议子命令 `build`、`verify`、`query`、`export`、`progress`、`termbase`、`catalog`、`archive`。
- 安全边界：
  - `#![forbid(unsafe_code)]`＋`[lints.rust] unsafe_code="forbid"`＋CI `cargo clippy -- -D unsafe_code`。
  - 所有外部值走 `prepare`＋`params!` 或 `Appender`；禁止字符串拼接 SQL；命名查询白名单。
  - 只读查询使用 `access_mode=READ_ONLY`；限制 `allowed_paths`；不需要时 `enable_external_access=false`。
  - 不执行用户提供的 SQL；不把 SQL 当配置/模板开放给外部。
- 依赖边界：
  - `duckdb-rs` 公开 API 安全；内部经 FFI 绑定 C++，属第三方组件，须进 SBOM、许可证/漏洞审计与版本钉。
  - 按 2026-11-30 裁定，“全局禁 unsafe”指本仓库所写 crate 零 unsafe；依赖内部 FFI 属第三方组件。若日后改判为依赖树零 unsafe，则不能用 `duckdb` crate，只能走官方 CLI 子进程边界；Rust 仍负责 ETL/校验/查询编排，但参数化能力与性能下降。
- 供应链：
  - `duckdb = "=1.20001.0"`、`default-features=false`、本地固定 `DUCKDB_LIB_DIR`；预编译包 SHA-256 入凭证。
  - `cargo deny check` 硬门；SBOM 按 `sep-core/SUPPLY-CHAIN.md`。

### 7.5 证据平面

每次 `build` 生成 `etl_manifest`：

| 字段 | 内容 |
| ---- | ---- |
| `run_id` / `generated_at` | 运行标识/时间（ISO 8601） |
| `source_root` / `commit` | 源根/提交 |
| `inputs[]` | 每个输入文件路径、SHA-256、字节、mtime |
| `schemas` | schema 版本、迁移号 |
| `engine` | DuckDB 版本、存储版本、duckdb-rs 版本、Rust 版本 |
| `rows` | 每表行数 |
| `checks` | 质量断言/结果 |
| `outputs[]` | 数据库/Parquet 路径、SHA-256、字节 |

这对应 ISO 13008 的测试/版本控制/验证要求，也是 ISO/TR 8344 对结构化数据记录的可追溯性要求。

### 7.6 术语库模式（重点）

当前 `zh/shu-yu-biao.md` 是 6 列平面表；建议在 DuckDB 中升级为概念导向模型：

| 表 | 关键字段 | 标准依据 |
| ---- | ---- | ---- |
| `concept` | `concept_id`、`subject_field`、`definition`、`status`、`source` | ISO 704、ISO 1087、ISO 12620-1 6.1.1 |
| `designation` | `designation_id`、`concept_id`、`lang`、`text`、`term_type`、`status` | ISO 12620-1 6.1.3、ISO 30042 |
| `equivalent` | `concept_id`、`lang`、`designation_id`、`authority`、`evidence`、`date` | GB/T 13725、ISO 12620 |
| `term_source` | `source_id`、`type`、`citation`、`url`、`checked_at` | ISO 15489、ADR-0088/0089 |
| `term_collision` | `key`、`kind`、`reason`、`date`、`resolution` | 现有撞形记录体例 |

导出：TBX 3.0（ISO 30042/GB/T 44227）；Markdown 表由 DB 确定性生成或保留为审阅视图。**不建议**在没有 TBX 导出的情况下让 DB 成为唯一术语事实源。

### 7.7 事件日志与任务账

- `journal` 保持 NDJSON 只追加；DuckDB 表由 ETL 重建，不原地改写。
- DuckDB 触发器可用于记录变更/审计，但触发器不随 `EXPORT DATABASE` 导出，且无内置行级权限；**不能**单靠触发器实现不可篡改。
- 不可篡改性由：NDJSON 只追加纪律＋git 历史＋SHA-256 链＋ETL 校验共同保证。
- `tasks` 保持一任务一 JSON；DB 只做物化视图，避免多会话写同一 DB 的冲突。

### 7.8 安全

- DuckDB 是嵌入式引擎，无内部权限边界；安全边界在宿主进程与操作系统。
- 建议：DB 文件放在受 ACL 保护的本地目录；不放在共享网络盘；不运行 root；只读查询用 `READ_ONLY`；限制 `allowed_paths`；不执行不可信 SQL。
- 加密：DuckDB 支持 AES-256-GCM（存储版本 ≥1.4）；官方文档说明尚未满足 NIST 要求。高保证场景用 OS/卷加密或外部 KMS，DB 加密只作纵深。
- 秘密：`.secrets/`、令牌、Cookie 会话一律不入 DB；查询缓存中的 `raw` 字段如需保留，先脱敏。

## 8 试点结果

### 8.1 规模与吞吐

| 阶段 | 行数/对象 | 耗时 |
| ---- | ----: | ----: |
| schema | 30 表 | 70 ms |
| entries | 1,873＋2,671＋13,414＋4,960＋1,873 | 229 ms |
| catalog/mulu | 1,873＋652＋187＋1,883 | 51 ms |
| tasks | 1,875＋905＋1 | 815 ms |
| journal | 281 事件 | 112 ms |
| registers | 9,244＋4,978 | 170 ms |
| article-ledger | 1,873＋41,584＋23,297 | 1,245 ms |
| assembly-patches | 1,874＋332,483 | 32,766 ms |
| term queries | 25,750＋1,165,664 | 36,713 ms |
| divergences | 113 tombstone | 5 ms |
| rules | 16＋22＋65＋23 | 19 ms |
| export | 32 文件 | 3,623 ms |
| **总计** | — | **75,953 ms** |

- 数据库：845.0 MB（886,059,008 字节）。
- Parquet 导出：224.0 MB（234,877,097 字节，32 文件）。
- 源侧对应 JSON：`specs/008` 查询 377 MB＋`assembly-patches` 1.2 GB＋`article-ledger` 33 MB＋其余约 35 MB；导出约为源侧的 1/7。
- 存储版本：`v2.0.0+`（版本 69）。

### 8.2 完整性复算

| 检查 | 结果 |
| ---- | ---- |
| `entry` vs `task` | 0 个词条无任务；0 个翻译任务无词条 |
| `journal` vs `entry` | 0 个日志词条无对应词条 |
| 术语/人名依据与日期 | 0 条缺失 |
| 装配补丁声明 vs 实际 | 332,483＝332,483 |
| 解析异常 | 0 |
| 术语行独立复算 | 9,298 总行−27 表头−27 分隔＝9,244 |
| 人名行独立复算 | 5,030−26−26＝4,978 |
| 日志行独立复算 | 281 行；84 个非空文件；1,873 个文件 |
| 任务数独立复算 | 1,981 JSON−104 manifest−2 非任务＝1,875；其中 1,873 翻译任务＋2 例行 |
| 强制集饱和 | 11 个词条通过全部 12 个强制节点 |
| done 任务 | 12 个；其中 11 个有 journal（另 1 个为例行任务） |

两次独立重建：行数、数据库字节数、导出字节数完全一致。未做逐文件哈希比对，列为下一阶段验收项。

### 8.3 供应链与 unsafe 边界

- `duckdb-rs 1.20001.0`（2026-11-20 发布，对应 DuckDB 2.0.1）；crate 许可证 MIT；`libduckdb-sys 1.20001.0`。
- 预编译包：`duckdb-shared-libs-windows-amd64.tar.gz`，SHA-256 `d51f23831423b82418ee1d5bae324484f9fbe4a2c2424fa5b6be3392453c62ce`；`duckdb.dll` SHA-256 `b20c708edfa245f313701d2a97be5c04d4c8fa1a12ae685d0db5f354fcff665d`。
- 默认特性：`cargo deny` 因 `webpki-roots` 的 `CDLA-Permissive-2.0` 拒绝（`ureq` 下载链）。
- 关闭默认特性＋本地 `DUCKDB_LIB_DIR`：`cargo deny` 的 advisories/bans/licenses/sources **全过**。
- 本 crate：`#![forbid(unsafe_code)]`；Rust 1.100；edition 2024。依赖内部 FFI 属第三方组件，按 SBOM/许可证/漏洞审计与版本钉管理（2026-11-30 裁定）。若日后改判为依赖树零 `unsafe`，改用 CLI 子进程边界。

## 9 迁移路线

### 9.1 阶段

| 阶段 | 内容 | 验收门 | 回退 |
| ---- | ---- | ---- | ---- |
| P0 治理 | ADR：两层架构、Rust 访问层、unsafe 边界、标准新增登记 | 用户/治理会话批准 | 不落地 |
| P1 影子库 | entries/catalog/tasks/journal/registers/rules 只读重建；与现有工具对账 | 行数/关键不变量一致；`check_all` 不依赖 DB | 删除 `state/` 库 |
| P2 大数据集 | `specs/008` 查询缓存、`assembly-patches`、`article-ledger` → Parquet/DuckDB | 声明/实际计数一致；查询样例通过；导出可重读 | 删除导出，保留源 JSON |
| P3 派生视图 | progress/saturation/stale/term-evidence/catalog-graph/QA 指标 | 视图结果与现行报告一致；幂等重建空 diff | 删除视图/DB |
| P4 术语库/归档/源清单 | 概念层、TBX 导出、archive_index、source manifest | TBX 往返；归档八类齐全；源哈希一致 | 保留 Markdown/TBX 权威 |
| P5 清理 | 仅对可重建缓存做去重/归档；不删权威 | ADR＋留存审查 | 从 git/备份恢复 |

### 9.2 每阶段硬门

1. **行数守恒**：每表行数与源对象独立计数一致。
2. **哈希守恒**：输入文件 SHA-256 与 `baseline/entries.json`/清单一致；输出 Parquet 可重读。
3. **零解析异常**：`eval_anomaly=0`；异常必须显式登记，不得静默跳过。
4. **幂等重建**：同一提交两次 `build`，表行数/关键字节一致；逐步做到逐文件哈希一致。
5. **回退一行**：删除 DB/导出目录即可回到文件态；代码回退为一次提交。
6. **安全检查**：`cargo deny` 全过；无秘密入库；只读查询 `READ_ONLY`；SQL 参数绑定。
7. **标准登记**：新增标准先入 `rules/standards.json`（另行批准），报告引用可解析。

## 10 风险与不采纳

### 10.1 主要风险

| 风险 | 说明 | 缓解 |
| ---- | ---- | ---- |
| 二进制不可合并 | DuckDB 文件不能像 JSON 一样 merge | DB 不入 git；每克隆重建 |
| 单写者 | 多进程写需 Quack/DuckLake；默认单写进程 | 权威写入仍走 git；DB 只读/单会话 |
| 存储版本 | v69 仅 2.0+ 可读 | 固定 2.0.1；跨版本 `EXPORT/IMPORT` |
| 不是保存格式 | 原生格式非 OAIS 保存格式 | Parquet/JSON＋schema＋哈希 |
| 触发器不导出 | `EXPORT DATABASE` 不含触发器 | 触发器只作辅助；不可篡改靠日志/git |
| 无内部权限边界 | 嵌入式引擎，SQL 即代码 | OS ACL/沙箱/只读/白名单 |
| 加密未达 NIST | 官方文档明示 | OS/卷加密或外部 KMS |
| FFI 供应链 | `duckdb-rs` 内部绑定 C++ | 版本钉/SBOM/cargo deny/哈希 |
| 过度规范化 | 把文档拆碎丢失语义 | 只规范化机器生成/高查询价值对象 |
| 术语双源 | MD 与 DB 可能漂移 | 明确单一权威；确定性导出；对账门 |
| 模式漂移 | JSON 字段演进 | schema 版本/迁移/契约测试 |
| 多会话冲突 | 共享 DB 文件锁/网络盘 | 本地重建；不改共享 DB |
| 留存/销毁 | DB 可能被误删/误留 | `rules/retention.json`；DB 为派生件 |

### 10.2 明确不采纳

1. 不把 DuckDB 作为唯一事实源或审计底稿。
2. 不把 `.duckdb` 文件提交到 git 或跨机传递。
3. 不把原始 HTML、图片、PDF、`.git`、构建缓存、扫描缓存、秘密写入 DB。
4. 不让 Python 工具直连 DuckDB；Rust 访问层统一出入口。
5. 不在我们的 crate 中写 `unsafe`；不使用需要手写 FFI 的访问方式。
6. 不用 DuckDB 替代 TBX/Markdown 的术语交换/审阅格式。
7. 不用 DuckDB 触发器冒充“不可篡改”；不把数据库权限当记录管理权限。
8. 不在未立 ADR 的情况下把 `specs/008` 缓存当永久证据或删除。

## 11 改判表

| 条件 | 当前结论 | 改判 |
| ---- | ---- | ---- |
| 日后改判为“依赖树也不得含 unsafe” | 已裁定不采用；当前用直接 `duckdb` crate | 改用官方 `duckdb` CLI 子进程；Rust 仍为访问层，参数化/性能下降 |
| 要求 DB 作唯一事实源 | 不接受 | 需 DuckLake/Postgres/多写事务＋审计；仍不解决 git 合并与保存格式问题 |
| 要求多机并发写同一 DB | 不接受 | DuckLake＋PostgreSQL 或 Quack；权威写入仍走 git |
| 要求 NIST 合规静态加密 | DuckDB 加密不足 | 用 OS/卷加密或外部 KMS；DB 加密只作纵深 |
| TBX 成为术语唯一事实源 | 术语 DB 为工作/查询层 | 以 TBX 为 canonical；DB 做索引/校验；Markdown 降为视图 |
| DuckDB 升级到 3.0 或存储版本变更 | 固定 2.0.1 | `EXPORT DATABASE` 迁移；不跨版本共享 DB 文件 |
| 数据量 >100 GB 或高并发查询 | 单机 DuckDB 可评估 | 考虑 DuckLake/对象存储/专用引擎；先做基准 |
| ISO 15489/13008 等标准更新 | 按现行版本 | 按 ADR-0083 核对代替关系后重评 |
| 用户要求“只评估、不试点” | 试点为证据 | 保留报告与结果，删除 `state/` 试点库与构建缓存 |

## 12 开放问题与后续裁定

**2026-11-30 用户裁定**：①编号 1（术语库）、2（人名表）、4（词条元数据）、7（任务/日志）批准写入任务书与 specs，暂不执行；②编号 5（机器生成结果）逐项列出、待逐项裁定；③编号 3、4、6、10 批准“往返评估”方法（en Markdown→DuckDB→HTML SHA-256 全等；目录四方互转同思路），不批准迁移；④编号 8、9、11、12 不立项；⑤翻译流程阶段 1.1/1.2/1.3 以 DB 方法替代，批准任务书修订（069 WP-11/12/13），暂不执行；替代只做计算/编排，oracle 与权威写入不变；阶段内任何 DB 仅转换期存在，验证通过即删除，失败排错，成功后清理所有中间库；⑥`zh/shu-yu-biao.md`／`zh/ren-ming-biao.md` 改为装配产物，DB 为真源；术语 DB→TBX→MD，人名 DB→MD（不产 TBX）；旧写入器清零后才切换。任务书见 `specs/069-duckdb-migration-tasks`。

1. 术语库：已批准立项（069 WP-01），TBX canonical 的具体 profile 与迁移方案在执行卡中定；本条转为“待执行”。
2. `specs/008` 查询缓存等 M01–M18 的留存/权威形态：待逐项裁定；裁定前按 068 结论只作派生/快照。
3. 是否批准把本轮新增标准登记进 `rules/standards.json`（建议编号 C66 起）？
4. `sep-db` 生产化（P1 影子库）执行未批；1/2/4/7 只到任务书，勾选任务即执行须另行批准。

## 13 建议登记的新标准（未改登记册）

以下条目本轮已核验来源与状态，建议由治理会话按 ADR-0083 入 `rules/standards.json` 的 `cited` 层；编号待分配。

| 建议条目 | 名称 | 状态 | 来源 |
| ---- | ---- | ---- | ---- |
| ISO 13008:2022 | 数字记录转换与迁移过程 | 现行 | iso.org/standard/75569.html |
| ISO/TR 8344:2024 | 结构化数据环境中的记录管理 | 现行 | iso.org/standard/83138.html |
| ISO 14721:2025 | OAIS 参考模型 | 现行 | iso.org/standard/87471.html |
| ISO 16363:2025 | 可信数字仓储审计与认证 | 现行 | iso.org/standard/87472.html |
| ISO 30301:2019 | 记录管理体系要求 | 现行 | iso.org/standard/74292.html |
| ISO/TS 7538:2024 | 记录处置功能要求 | 现行 | iso.org/standard/83150.html |
| ISO 16175-1:2020 | 管理数字记录软件的功能要求 | 现行 | iso.org/standard/74294.html |
| ISO 8000-1:2022 | 数据质量——概览 | 现行 | iso.org/standard/81745.html |
| ISO 8000-61:2016 | 数据质量管理过程参考模型 | 现行 | iso.org/standard/63086.html |
| ISO/IEC 25012:2008 | 数据质量模型 | 现行 | iso.org/standard/35736.html |
| ISO/IEC 25024:2015 | 数据质量测量 | 现行 | iso.org/standard/35749.html |
| ISO/IEC 25010:2023 | 产品质量模型 | 现行 | iso.org/standard/78176.html |
| GB/T 36344-2018 | 数据质量评价指标 | 现行 | openstd.samr.gov.cn |
| GB/T 36073-2025 | 数据管理能力成熟度评估模型 | 现行 | openstd.samr.gov.cn |
| ISO/IEC 11179-1:2023 | 元数据注册框架 | 现行 | iso.org/standard/78914.html |
| GB/T 13725-2019 | 建立术语数据库的一般原则与方法 | 现行 | openstd.samr.gov.cn |
| GB/T 16786-2007 | 术语工作 计算机应用 数据类目 | 现行 | std.samr.gov.cn |
| GB/T 15237-2025 | 术语工作及术语科学 词汇 | 现行 | std.samr.gov.cn |
| ISO 12620-1:2022 | 术语资源管理 数据类目 第1部分 | 现行（拟修订） | iso.org/standard/79078.html |
| ISO 12620-2:2022 | 术语资源管理 数据类目 第2部分 | 现行（拟修订） | iso.org/standard/79018.html |
| ISO 24613-1:2024 | LMF 核心模型 | 现行 | iso.org/standard/82014.html |
| ISO/IEC 9075-1/-2/-14:2023 | SQL 框架/基础/SQL-XML | 现行 | iso.org/standard/76583.html 等 |
| ISO/IEC/IEEE 42010:2022 | 架构描述 | 现行 | iso.org/standard/74393.html |
| GB/T 22239-2019 | 网络安全等级保护基本要求 | 现行 | openstd.samr.gov.cn |
| GB/T 37988-2019 | 数据安全能力成熟度模型 | 现行 | std.samr.gov.cn |
| ISO 19011:2026 | 管理体系审核指南 | 现行 | iso.org/standard/19011 |

## 14 证据与复现

### 14.1 文件

- `results/inventory.json`：Rust 全量清点（工作树/入库/扩展名）。
- `results/pilot-summary.json`：30 表行数、完整性、耗时、库/导出体量、存储版本。
- `results/analytics.json`：饱和、done 任务、Top 补丁/节/术语查询、空查询分布。
- `bin/sep-db-eval/`：Rust 源码、`Cargo.toml`、`Cargo.lock`、`.cargo/config.toml`。
- `state/duckdb-eval/sep_cn_eval.duckdb`、`state/duckdb-eval/export/`：试点产物（忽略，不提交）。

### 14.2 复现命令

```sh
# 1) 取得 DuckDB 2.0.1 预编译库（首次可联网；之后固定本地）
export DUCKDB_LIB_DIR='<path>/v2.0.1'
export DUCKDB_INCLUDE_DIR="$DUCKDB_LIB_DIR"

# 2) 构建与运行（Rust 1.100）
cargo run --release --manifest-path specs/068-duckdb-storage-eval/bin/sep-db-eval/Cargo.toml --bin sep-db-inventory
cargo run --release --manifest-path specs/068-duckdb-storage-eval/bin/sep-db-eval/Cargo.toml --bin sep-db-eval
cargo run --release --manifest-path specs/068-duckdb-storage-eval/bin/sep-db-eval/Cargo.toml --bin sep-db-analytics

# 3) 依赖审计
cargo deny --config sep-core/deny.toml check \
  --manifest-path specs/068-duckdb-storage-eval/bin/sep-db-eval/Cargo.toml
```

### 14.3 独立复算命令（不依赖 DuckDB）

```sh
# 术语表：9298 总行 - 27 表头 - 27 分隔 = 9244
grep -c '^|' zh/shu-yu-biao.md
grep -c '^| 键 |' zh/shu-yu-biao.md
grep -c '^| ---' zh/shu-yu-biao.md

# 人名表：5030 - 26 - 26 = 4978
grep -c '^|' zh/ren-ming-biao.md
grep -c '^| 原文 |' zh/ren-ming-biao.md
grep -c '^| ---' zh/ren-ming-biao.md

# journal：281 行，84 个非空文件，1873 个文件
find journal -name '*.ndjson' -exec wc -l {} + | awk '$2!="total"{s+=$1} END{print s}'
find journal -name '*.ndjson' -size +0c | wc -l
find journal -name '*.ndjson' | wc -l
```

## 15 结论与建议

1. **批准两层架构**：权威记录层保持文件＋git；DuckDB 只作可重建的分析/工作层。这是本评估的核心建议，也是唯一同时满足记录管理、迁移、保存与多机协作的方案。
2. **先做 P2 大数据集**：`specs/008` 查询缓存＋`assembly-patches`＋`article-ledger` 规范化入库/Parquet；收益最大、风险最低、无需改任何权威格式。
3. **再做 P1 影子库**：entries/catalog/tasks/journal/registers/rules 只读重建，对账现行工具；为 progress/saturation/term-evidence 视图做准备。
4. **术语库单独立卡**：按 GB/T 13725、ISO 12620、ISO 30042 建概念层与 TBX 导出；不要把 Markdown 与 DB 做成双主。
5. **Rust 访问层按现行规范落地**：`sep-db` crate 级 `forbid(unsafe_code)`、预处理语句/Appender、`cargo deny` 硬门、SBOM/版本钉；按 2026-11-30 裁定，“全局禁 unsafe”指我们写的 crate 零 unsafe，依赖内部 FFI 按第三方组件审计；若日后改判为依赖树零 unsafe，改用 CLI 子进程边界。
6. **不把 DB 入库、不把 DB 当底稿、不用 Python 直连**；三件事任何一件被突破，本架构即失去标准依据。
