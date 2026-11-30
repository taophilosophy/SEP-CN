# 069 — 登记表 TBX 标准化与 Markdown 装配化任务书

- 编号：`specs/069-tbx-standardization`（rev 2 改名；rev 1 路径 `specs/069-duckdb-migration-tasks`，已废）
- 立项日期：2026-11-30；**状态**：任务书 rev 12（验证方案比较；批准立项，暂不执行）
- 承办：主会话（ADR-0034 主代理单干）
- 上位：ADR-0086（TBX Core 导出与字段映射）、ADR-0094（TBX 概念库与机器生产治理）、`rules/10-standards-clauses.md` §10.6、`rules/08-intent-first.md`、`sep-core/README.md`
- 已废上位：`specs/068-duckdb-storage-eval` 的**存储结论**；其 §0.6 依赖口径与“入库—反向重建—哈希判定”思路仅在 §7.5 的临时验证内沿用
- 工具链：**Rust**（`sep-core`），自写代码零 `unsafe`；不新增 Python
- 数据库：**禁止持久化/权威库**；唯一例外为阶段 1.1–1.3 的五个格式验证临时库（§7.5，验证后删除）
- 本卡只写任务书与契约；**不建库、不迁移、不写回、不改正文、不新增门禁项**
- **批准记录**：2026-11-30 用户批准 rev 10 的三项口径——补丁与勘误不以 TBX 承载（§1.4／FR-33）、标准正文允许转述与第三方来源（§3.4）、ISO 12620-2 名称与状态修正（§3.1）

## 0 方向声明（rules/08 §1）

### 0.1 指令链

| 轮次 | 用户指令（原话摘要） | 产出 |
| ---- | ---- | ---- |
| 1 | 2026-11-30：批准 1、2、4、7 到任务书；5 逐项列；3、4、6、10 做往返评估；1.1/1.2/1.3 用数据库方法替代 | rev 1（DuckDB 分域迁移） |
| 2 | 修订任务书，把翻译流程 1.1/1.2/1.3 用数据库方法代替 | rev 1 增补 |
| 3 | 修订 069，放弃任何固定的数据库；仅对术语表、人名表的 JSON 产物标准化 TBX XML | rev 2 |
| 4 | 应 TBX XML 化的尽量 TBX XML 化；术语、人名的 Markdown 改为装配产物 | rev 2 |
| 5 | 能 Rust 的避免使用 Python | rev 3 |
| 6 | 裁定答复：全链 Rust；“Markdown 不 TBX，并不冲突，TBX 用于查询存储工具链调用”；Python 版 `term_tbx.py` 重写后删除 | rev 3 |
| 7 | 不是放弃全部数据库，要保留 1.1–1.3 阶段中用于格式验证的临时 DuckDB 库 | rev 4 |
| 8 | 打算废弃术语表人名表有关的 JSON；1.1–1.3 用几个库；补丁、勘误表各自成一个库；如何确保数据库确定性、转换后 HTML SHA-256 一致；数据表如何设计 | rev 5 |
| 9 | 新增任务：同步修改有关 CI | rev 6 |
| 10 | **联网检索并核对现行标准规范，据此把任务书与 specs 细化到可执行粒度，逐项标注标准条款来源，附标准依据对照与待定项；能用 Rust 的尽 Rust，有关 Rust 的应并发多线程，自写代码禁止 unsafe** | rev 7 |
| 11 | **采用不计成本最佳方案，力求长期收益** | rev 8：TBD-01—08 全部定案为长期最优解；补 DCA 投影、profile 版本化、性质测试与金样本、CI 样本往返、错误码注册表、可复现产物 |
| 12 | **标准采用最新的** | rev 9：规范性引用一律取最新**已发布**版；在研版列入观察表并设 90 天评估触发；修正 ISO 12620-2 名称与状态 |
| 13 | 询问“把既有补丁、勘误表也使用 TBX 是否合理”，并指示“标准正文允许接受转述，第三方等是” | rev 10：判定**不合理**，补 §1.4 格式选择原则与 FR-33（文件＋schema＋ID＋manifest）；§3.4 改为允许转述与第三方来源的分级引用规则 |
| 14 | **批准建议。然后计算该任务书的完备性** | rev 11：记录批准；新增 §12 完备性度量（九指标、严格 75.5／宽松 92.0）与六项缺口（G-1—G-6）及关闭任务 |
| 15 | 比较“现行 Python/Rust 直接比对”与“数据库方案”优劣；问 LaTeX 可否替代数据库、如何确保数据库唯一、Lean 能否证明、有无其他方案；要求联网查询 | rev 12：新增 §13 方案比较（含外部证据）与三层建议（L0 直接比对＋Merkle／L1 五库降为镜像／L2 LaTeX 仅排版）；数据库唯一性四层保证；TBD-09 待确认 |

### 0.2 目标

1. 术语、人名两张登记表以 **TBX 为唯一机器载体**（存储＋查询）；不设 JSON 中间层。
2. 两个 Markdown 降为**装配产物**，由 TBX 渲染，禁手改，字节 parity 拦截漂移。
3. 编辑一律走 `sep termbase` 子命令；写回即按固定序规范化，不手改 XML。
4. 工具链**全链 Rust**，关键路径**并行多线程**，自写 crate 零 `unsafe`；Python 版 `term_tbx.py` 在字节 parity 后删除。
5. 阶段 1.1–1.3 用**五个分域临时库**做格式验证，验证后删除；确定性与 HTML 等值按 §7.6 判定。
6. 全书按需求工程体例组织（范围／术语／引用标准／FR／NFR／接口／验收／异常／约束），每条需求可追踪到依据与验收方法。
7. 长期能力：DCA 投影（双风格互操作）、profile 与排序规则版本化、性质测试与金样本、可复现产物记录、标准正文采购后的条款级追溯。

### 0.3 非目标

1. **禁止持久化/权威数据库**：各类库不作存储、不作事实源；不建被追踪的 `.duckdb`／`.db`／`.sqlite`。例外仅 §7.5 五库。
2. **不设 JSON 层**：不建 `terms.json`／`persons.json`，不做双载体同步。
3. 不重开 068 的迁移线；不做 M01–M18 裁定；不做阶段编排的 DB 替代。
4. 不替换阶段 1.1/1.2/1.3 的现行计算与编排；oracle 与权威写入不变。
5. 不改 `zh/` 正文、`en/`、`html/`、`tasks/`、`journal/`、`baseline/` 既有账。
6. 不新增或修改 `check_all.py` 既有门禁项；parity 入册须另立 ADR。CI 改动限于 §7.7。
7. 不新增根级条目（ADR-0023）。
8. 不新增 Python 工具，不扩写既有 Python 业务逻辑。
9. 不保留双实现：Rust parity 通过后删除 Python 版及其测试。
10. 不造空壳：无定义不编定义，无生卒不填占位。
11. 不把 TBX 反作人读登记册，不把 MD 版式塞进 TBX。

### 0.4 验收判据（本卡）

1. §1–§3 齐备：适用范围、术语、引用标准（含版本状态与检索日）可逐条核对。
2. §4／§5 每条需求有 ID、陈述、输入输出、验收方法、依据；无“仅原则”条目。
3. §6 接口与数据结构可据以实现：CLI 契约、退出码、TBX 结构约束、五库 DDL、路径命名俱全。
4. §7 验收层级覆盖 M1–M7、五库、CI；不可达时有“不降判据”的处置。
5. §8 异常分类与 fail-closed 可判定；§9 约束含并发模型与零 unsafe 的机检方式。
6. §10 标准对照表覆盖全部引用标准；条款级缺口显式标注“未取得”；§3.5 版本策略含在研观察表与 90 天评估触发。
7. §11 八项 TBD 全部有裁定、理由与代价说明；仅剩采购下单等用户动作，无设计待定项。
8. `tasks.md` 全部未勾选；`check_all.py` 全绿；`spec_index.py --check` 一致。

### 0.5 作废条件

1. 恢复持久数据库线 → 本卡废止。
2. TBX 无法承载某字段且用户拒绝扩展 profile → 该字段退回“仅渲染期计算”并登记。
3. `duckdb` crate 与 CLI 子进程均过不了 `cargo deny` → 停 WP-06，其余不受影响。
4. 需网络查询等超出本卡能力 → 另立卡。

### 0.6 rev 1 撤销清单（审计留痕）

| rev 1 编号 | 原内容 | 处置 | 去向 |
| --- | --- | --- | --- |
| WP-10 | Rust `sep-db` 基础层、duckdb 供应链、事件日志、备份 | **撤销** | 持久库线放弃；Rust 仍用（`sep-core`）；DuckDB 只留 WP-06 |
| WP-01／WP-02 | 术语库／人名表 DB 化 | **撤销**，重写 | 本卡 WP-01／WP-02 |
| WP-03／WP-04／WP-05 | 词条元数据、任务日志、M01–M18 | **退出** | 不立项 |
| WP-06—WP-09 | E1–E4 独立往返卡 | **撤销独立卡** | 方法并入 §7.5 |
| WP-11—WP-13 | 阶段 1.1/1.2/1.3 的 DB 替代 | **收窄保留**：仅格式验证 | §7.5／WP-06 |
| WP-14 | 两登记表转 DB 装配产物 | **重写** | WP-03／WP-04 |

## 1 适用范围

### 1.1 适用

1. `zh/shu-yu-biao.md`（术语表）与 `zh/ren-ming-biao.md`（人名表）的机器载体、编辑链路、渲染产物。
2. 支撑该链路的 Rust 子命令：`sep termbase *`、`sep verify roundtrip`。
3. 阶段 1.1（目录抓取与四方互转）、1.2（HTML 重抓·基线·补丁复核）、1.3（上游同步与建账交割）的**格式验证**活动（不含其计算与编排）。
4. 与之相关的 CI 作业与本地门禁登记。

### 1.2 不适用

1. 正文翻译质量判定（属 `rules/04`、六轴与 q1–q6 判据）。
2. 词条元数据、任务账、机器生成结果、原始字节的存储改造。
3. 术语/人名的**语义裁定**（属术语员与 ADR-0012／0084 的流程）。
4. 站点前端与视觉设计。

### 1.3 与相邻规格边界

| 相邻对象 | 边界 |
| --- | --- |
| `specs/068` | 只借其 §0.6 依赖结论与往返思路；不承接任何迁移任务 |
| `specs/064` | 不复制流程审计、公理化、标准映射；本卡只做登记表与阶段验证 |
| `specs/058/008/013` | 只将其写入脚本归档只读；不改其历史结果 |
| `rules/10` §10.6 | TBX 字段映射以该节为基线；本卡只补 TBX 的“存储与查询”角色说明 |

### 1.4 格式选择原则（何时用 TBX，何时不用）

| 数据性质 | 采用格式 | 理由 |
| --- | --- | --- |
| 概念、指称、定义、语种、学科域（术语与人名） | **TBX** | ISO 30042 的论域；可被外部术语工具消费 |
| 文本补丁（偏移、长度、期望命中、三态） | 文件（一补丁一文件）＋版本化记录 schema | 属变更操作记录，非术语数据；TBX 无对应语义 |
| 勘误与分歧（行号、锚点、账目） | Markdown（人读）＋JSON（机读）＋schema | 属记录管理对象（ISO 15489-1），非术语数据 |
| 跨域关联（补丁↔勘误↔词条） | 稳定 ID ＋ manifest 索引 | 追溯靠 ID，不靠统一格式 |
| 临时验证 | 五个 DuckDB 临时库 | 仅作仪器，验证后删除 |

**判据**：若某类数据在 ISO 30042 中找不到语义位置，就不得用 `descrip` 硬塞；改用“文件＋schema＋ID”的组合。

## 2 术语与定义

| 术语 | 定义 | 依据 |
| --- | --- | --- |
| 术语数据集合（TDC） | 按一定模型组织的术语数据总体 | ISO 16642:2025 范围 |
| TBX | 术语库交换格式，含核心结构与方言定义方法 | ISO 30042:2019 范围；GB/T 44227-2024（MOD） |
| TBX-Core | ISO 30042 定义的核方言，本项目采用 DCT 风格 | 同上 |
| DCT／DCA | 数据类目作为标签／作为属性两种序列化风格 | ISO 30042:2019 范围 |
| DCR | 数据类目登记库（如 DatCatInfo） | ISO 12620-2:2022 范围（Repositories） |
| 概念条目 | 一个概念及其指称、描述、语种的集合 | ISO 1087:2019；ISO 704:2022 |
| 指称（designation） | 指代概念的词或短语（原文、译法） | ISO 1087:2019 |
| 装配产物 | 由机器载体确定性渲染、禁手改的人读文件 | 本项目定义（ADR 体系） |
| 临时验证库 | 为格式验证一次性建立、验证后删除的 DuckDB 库 | 本项目定义（§7.5） |
| 逻辑指纹 | 表内容的有序摘要：行数＋逐行规范编码的哈希链 | 本项目定义（§7.6.1） |
| 规范行（canonical row） | 字段序固定、长度前缀编码的行序列化 | 本项目定义 |
| Merkle manifest | 逐文件记录 SHA-256 并按固定树形结构两两合并上层哈希，得到唯一根哈希的清单；用于判定“这批文件是否被改动”并定位到具体子树／文件 | 本项目定义（§13.3）；算法来源为 Merkle 哈希树 |
| fail-closed | 判据不可得时按失败处理，不静默通过 | 本项目既有纪律（`rules/05`） |
| 小写术语表 | 本卡中“登记表”指术语表与人名表两者的合称 | 本项目定义 |

## 3 引用标准

### 3.1 规范性引用（构成本卡判据）

| 标准 | 名称 | 版本状态（检索日 2026-11-30） | 本项目用法 | 证据 |
| --- | --- | --- | --- | --- |
| ISO 30042:2019 | 术语资源管理—TBX | 现行；第 3 版在研，2026-09-09 达 30.99（CD 通过转 DIS） | TBX 结构、方言方法、DCT 风格 | A |
| GB/T 44227-2024 | 术语资源管理 术语数据库交换（TBX） | 现行；2024-07-24 发布，2025-02-01 实施；MOD 采 ISO 30042:2019 | 中文语境采标依据 | A |
| ISO 12620-1:2022 | 数据类目 第 1 部分：规范 | 现行（2022-07）；90.92 待修订，DIS 第 2 版 2026-09-23 登记、投票中 | 数据类目定义与登记 | A |
| ISO 12620-2:2022 | 数据类目 第 2 部分：登记库（Repositories） | 现行（2022）；90.92 待修订（2025-11-17），第 2 版 CD 在研（2026-05-02 意见期结束） | 数据类目登记库的治理与持续质量保证 | A |
| ISO 16642:2025 | 术语标记框架（TMF） | 现行；2025-12-10 发布，第 3 版 | 元模型与 TML 映射条件 | A |
| ISO 26162-1:2019 | 术语数据库 第 1 部分：设计 | 现行（2019-11-12） | 库设计原则（含五库分域） | A |
| ISO 26162-2:2019 | 术语数据库 第 2 部分：软件 | 现行；2025-07-22 确认 | 记录/编辑/维护/交换/呈现功能 | A |
| ISO 26162-3:2023 | 术语数据库 第 3 部分：内容 | 现行（2023-01-09） | 内容与数据质量评估 | A |
| ISO/TS 24634:2024 | TBX 中概念关系与学科域表示 | 现行；2024-10-31 发布，第 2 版 | `relatedConcept`／`subjectField` 表示 | A |
| ISO/TR 24633-1:2026 | TBX 配套 第 1 部分：总则 | 现行；2026-05-28 发布 | schema／替代表示总览（本项目不产 XSD） | A |
| ISO 704:2022 | 术语工作—原则与方法 | 现行（2022-07-05，第 4 版） | 概念—定义—指称关系 | A |
| ISO 1087:2019 | 术语工作词汇 | 现行；2025-07-14 确认 | 术语与概念的定义口径 | A |
| ISO 10241-1:2011 | 标准中的术语条目 | 现行；2022-03-16 确认 | 条目字段与呈现要求 | A |
| ISO 860:2007 | 概念与术语协调 | 现行；2021-11-16 确认 | 撞形／并键的处置原则 | A |
| ISO 15489-1:2016 | 记录管理—概念与原则 | 现行；GB/T 26162-2021 IDT 采标，2022-07-01 实施 | 记录四性（临时库不作记录的依据） | A |
| ISO 13008:2022 | 数字记录转换与迁移过程 | 现行（2022-10-05，第 2 版） | 迁移规划、测试与验证证据 | A |
| ISO/IEC 25010:2023 | 产品质量模型 | 现行（2023-11-15，第 2 版，9 特性） | 非功能需求分类框架 | A |
| ISO/IEC 25012:2008 | 数据质量模型 | 现行；2025 年确认（15 特性） | 数据质量维度（完整性、一致性等） | A |
| ISO/IEC/IEEE 29148:2018 | 需求工程 | 现行；2024-05-10 确认；2026-02-16 启动修订，DIS 第 3 版投票中 | 需求条目结构与可验证性 | A |

**证据分级**：A＝官方页面（iso.org／openstd.samr.gov.cn 等）范围与状态经本轮检索确认；B＝官方正文已取得；C＝官方预览（OBP）或国家采标文本的前言／目次，条款号可见；D＝第三方转述（标准机构摘要、国家采标说明、权威厂商文档、学术论文），要点或条款号可见；E＝仅登记未核验。**引用规则**：A／B 可作判据；C／D 只支撑“转述级”引用，须标注来源与级别；E 不得引用。

### 3.2 参考性引用（不构成判据）

| 规范 | 用途 | 状态 |
| --- | --- | --- |
| ISO 26162 系列与 ISO 16642 的关系 | 术语库设计、内容、元模型三层分工 | 已核（见 3.1） |
| BCP 47（RFC 5646） | 语言标签（`xml:lang`） | 未在本轮核验；执行时按 IETF 现行版核对 |
| Unicode UAX #15 | NFD 归一（折叠键内层） | 未在本轮核验；执行时按 Unicode 现行版核对 |
| XML 1.0（第 5 版）／XML Namespaces | TBX 序列化基础 | 未在本轮核验；执行时按 W3C 现行版核对 |

### 3.3 编号易混提示（必须留痕）

`GB/T 26162-2021` 是**记录管理**标准（IDT 采 ISO 15489-1:2016）；`ISO 26162-1/-2/-3` 是**术语数据库**标准。两者编号相近、论域不同，引用时须写全“ISO 26162-1:2019”或“GB/T 26162-2021”，不得简写为“26162”。

### 3.4 条款级引用规则（允许转述与第三方来源）

1. 本轮未取得标准正文，依据列默认到**范围级**。
2. **允许转述**：可据官方预览（OBP）、国家采标文本的前言／目次、标准机构摘要、权威厂商文档与学术论文，写作“据《标准号》某章（转述；来源：…；检索日：…）”，但不得写成引号直引。
3. **条款号的使用**：仅当来源明确显示条款号时可写，并标级别 C／D；无法确认时只写“范围／摘要”，不得推测编号。
4. **三条禁则**：禁把转述写成直引；禁把二手条款号冒充实核；禁以维基类无署名来源单独支撑判据。
5. **台账**：全部 C／D 级来源入 `results/standards/secondary.md`（来源、URL、检索日、可见条款、用于哪条需求）。
6. 取得正文（B 级）后逐条替换，并保留原转述记录，形成可审计的版本差。

### 3.5 版本策略（“取最新”的执行口径）

1. **规范性引用一律取最新已发布版**：本表已按此原则更新（如 ISO 16642 取 2025 版而非 2017 版；ISO 26162 取 -1/-2:2019 与 -3:2023）。
2. **在研版不作判据**：DIS／CD／PWI 阶段文本可能改动或撤销，引用其条文会使判据不稳定；只登记进度，供迁移评估。
3. **观察表**（发布即触发评估，90 天内出影响报告）：

| 在研项 | 当前阶段（2026-11-30） | 将替代 | 对本卡的潜在影响 |
| --- | --- | --- | --- |
| ISO/CD 30042（第 3 版） | 30.99（CD 通过转 DIS，2026-09-09） | ISO 30042:2019 | TBX 结构、数据类目与方言方法；影响 §6.2 与全部校验 |
| ISO/DIS 12620-1（第 2 版） | 40.20（DIS 投票，2026-09-14 起） | ISO 12620-1:2022 | 数据类目规范机制；影响 `descrip` 类型枚举 |
| ISO/CD 12620-2（第 2 版） | 30.60（意见期结束 2026-05-02） | ISO 12620-2:2022 | 登记库治理；影响 DCR 引用方式 |
| ISO/IEC/IEEE DIS 29148（第 3 版） | 40.20（DIS 投票，2026-09-14 起） | ISO/IEC/IEEE 29148:2018 | 需求信息项结构；影响 §4／§7 模板 |
| ISO/PWI 704 | 预研 | ISO 704:2022 | 概念与定义原则；影响术语语义裁定 |
| ISO/PWI 1087 | 预研 | ISO 1087:2019 | 术语词汇；影响 §2 定义口径 |

4. **触发与动作**：观察项达 60.60（发布）后 90 天内，出「版本影响评估」——受影响需求、需改字段、迁移代价、是否立即切换；评估入 `results/standards/`，切换另立 ADR。
5. **不追草案**：不因“取最新”而引用未发布文本；若某草案条款解决了当前阻塞，先在 ADR 中记为“参考”，发布后再转为判据。

## 4 功能需求

> 每条含 ID、陈述、输入、输出、验收方法、依据。验收方法代号见 §7.2。

### 4.1 机器载体与抽取

| ID | 需求 | 输入 | 输出 | 验收 | 依据 |
| --- | --- | --- | --- | --- | --- |
| FR-01 | 系统须以 TBX 作为术语登记表的唯一机器载体 | `zh/shu-yu-biao.md`、`baseline/term-concepts.md` | `baseline/termbase/terms.tbx` | V1＋V2 | ISO 30042:2019 范围；ISO 26162-1:2019 |
| FR-02 | 系统须以 TBX（person profile）作为人名登记表的唯一机器载体 | `zh/ren-ming-biao.md` | `baseline/termbase/persons.tbx` | V1＋V2 | ISO 30042:2019 范围（项目扩展）；ISO 26162-2:2019 |
| FR-03 | 抽取须一次性完成并逐行对账：数据行数、六／八列逐列、原文与依据逐字节 | 两 MD | 抽取报告 | V3 | ISO 13008:2022 范围（转换前源清点） |
| FR-04 | 折叠键须与既有 Python 实现逐例等价（`norm_key_quote`／`norm_key`／`fold_nfd`），差异为 0 | ≥200 例正反例集 | 对账报告 | V4 | ISO 704:2022（概念与指称区分）；本项目口径 |
| FR-05 | `@id` 须由键派生（`t-`／`p-`＋`sha256(key)[:16]`），键原文入 `descrip type="key"`；改键保留 `formerId` | 键 | 条目 `@id` | V2 | 本项目定义（ISO 30042 允许自由 id） |

### 4.2 写回与校验

| ID | 需求 | 输入 | 输出 | 验收 | 依据 |
| --- | --- | --- | --- | --- | --- |
| FR-06 | 须提供 `add`／`set`／`deprecate`／`rename` 四个写回子命令，写回后自动 `check`＋`render` | 命令行参数 | 更新后的 TBX 与 MD | V5 | ISO 26162-2:2019（记录与维护功能） |
| FR-07 | 必填校验须拒绝空键、空译法、非法日期、非法状态、重复键；拒绝时给出字段级错误与退出码 1 | 同上 | 错误诊断 | V5 | ISO 26162-3:2023（内容质量） |
| FR-08 | 写回须原子：临时文件＋原子替换；中断不得留半写文件 | 写回请求 | 一致文件 | V6 | 本项目定义 |
| FR-09 | `check` 须校验良构、命名空间、元素序、必填、枚举、日期、`section` 合法、`empty-descrip`、`@id` 唯一、计数摘要复算 | TBX | 诊断＋退出码 | V2 | ISO 30042:2019（结构）；ISO 26162-3:2023 |
| FR-10 | `check --idempotent` 须验证同内容写回两次字节一致 | TBX | 判定 | V7 | 本项目定义（确定性） |
| FR-11 | 废弃（`deprecate`）须保留条目并置 `status=deprecated`，不得删除 | 键＋理由＋日期 | 更新条目 | V5 | ISO 1087:2019（概念存续）；ADR-0094 |

### 4.3 查询

| ID | 需求 | 输入 | 输出 | 验收 | 依据 |
| --- | --- | --- | --- | --- | --- |
| FR-12 | `query` 须支持按键、按节、按状态、字段投影、存在性判定五种查询 | 查询参数 | TSV／JSON | V8 | ISO 26162-2:2019（检索功能） |
| FR-13 | 查询须只读、不得建旁路索引、不得读 MD | 同上 | 结果 | V8 | 本项目定义（单一读取面） |

### 4.4 渲染与 parity

| ID | 需求 | 输入 | 输出 | 验收 | 依据 |
| --- | --- | --- | --- | --- | --- |
| FR-14 | `render` 须只读 TBX 生成两 MD，版式（标题、说明块、分节、列头、分隔行、LF、末换行）固定 | TBX | 两 MD | V9 | ISO 10241-1:2011（条目呈现）；本项目体例 |
| FR-15 | 生成的两 MD 须与迁移前基准逐字节相等（SHA-256）；二次渲染幂等 | TBX＋基准 | parity 报告 | V9＋V7 | 本项目定义 |
| FR-16 | MD 首行须有 `generated ... do not edit` 头；缺头或 parity 不符即失败 | MD | 判定 | V10 | 本项目定义 |
| FR-17 | `check-md` 须比对仓库 MD 与 TBX 渲染结果，不符非零退出 | TBX＋MD | 判定 | V10 | 本项目定义 |

### 4.5 阶段格式验证

| ID | 需求 | 输入 | 输出 | 验收 | 依据 |
| --- | --- | --- | --- | --- | --- |
| FR-18 | 1.1 须以临时库重建目录四方，并逐字节比对钉存 SHA-256、复跑 G1–G5 | 快照＋四账 | 验证报告 | V11 | ISO 13008:2022（验证）；specs/054 oracle |
| FR-19 | 1.2 须以临时库重建 HTML，并逐件比对 `entries.json` 钉存 SHA-256；失败按 F1–F7 归因 | `en/`＋模板＋补丁 | 验证报告 | V12 | ISO 13008:2022；ADR-0062 |
| FR-20 | 补丁池须独立成库，判定三态（valid／fixed／mismatch）与命中数硬校验 | `baseline/en-patches/`、`assembly-patches/` | 验证报告 | V13 | ADR-0085；ISO 26162-3:2023（一致性） |
| FR-21 | 勘误／分歧账须独立成库，行级与 113 tombstone 全等 | `en-errata.md`、`divergences.json` | 验证报告 | V14 | ADR-0076；ISO 15489-1:2016（完整性） |
| FR-22 | 1.3 须以临时库重建 `task_plan` 并与现行工具决策逐条一致；不得写 `tasks/`／`journal/` | 变更清单 | 计划＋报告 | V15 | ISO 13008:2022（迁移决策与验证） |

### 4.6 CI

| ID | 需求 | 输入 | 输出 | 验收 | 依据 |
| --- | --- | --- | --- | --- | --- |
| FR-23 | `rust.yml` 须就地执行 `cargo test`、`termbase check`、`termbase check-md`；TBX 未入库时显式 skip 并说明 | 仓库 | CI 结果 | V16 | ISO/IEC/IEEE 29148:2018（可验证性）；本项目 CI 纪律 |
| FR-24 | parity 不得进 `checks.yml` 矩阵（该作业无 Rust 二进制）；`check_all` 侧以本地档登记 | 配置 | 门禁清单 | V16 | 同上 |
| FR-25 | 五库**全量**不进 CI；CI 只跑三件样本往返（FR-29），且不得产 `state/tmp` 之外的产物 | 配置 | 边界证明 | V16 | ISO 15489-1:2016（临时物不构成记录） |

### 4.7 长期演进与互操作

| ID | 需求 | 输入 | 输出 | 验收 | 依据 |
| --- | --- | --- | --- | --- | --- |
| FR-26 | 须提供 DCA 投影：`termbase export --style dca`，确定性输出；DCT→DCA→DCT 字段集合等价，DCA 二次导出字节一致 | TBX（DCT） | DCA 文档 | V21 | ISO 30042:2019（两种风格同属标准）；ISO/TS 24634:2024（DCA 示例） |
| FR-27 | `tbxHeader` 须含 `profile`、`profileVersion`、`sortProfile` 三项声明；缺失或与实现不符即 `check` 失败 | TBX | 判定 | V2 | ISO 16642:2025（TML 与元模型吻合）；本项目定义 |
| FR-28 | 人名 profile 须有独立规范文档 `tbx-person-profile.md`，与实现同版本；字段或语义变更须 bump 版本并记迁移 | 实现 | 规范文档 | V20 | ISO 30042:2019 范围（方言方法）；本项目定义 |
| FR-29 | CI 须跑三件样本往返（G10／G11／G13），`libduckdb` 走缓存；缓存键含引擎版本与 OS | 仓库 | CI 结果 | V16 | ISO 13008:2022（验证）；本项目 CI 纪律 |
| FR-30 | 全量往返（1,873 件＋五库全量）须有每日定时与手动入口，结果入运行工件不提交 | 仓库 | 定时结果 | V16 | 同上 |
| FR-31 | 须提供 `termbase repair`（git 恢复＋重校验）与 `termbase rebuild`（由 TBX 重建 MD），二者支持干跑 | 仓库状态 | 修复结果 | V5 | ISO 13008:2022（迁移失败处置） |
| FR-32 | 须发布 RELAX NG 非规范性模式 `schema/terms.rng`、`schema/persons.rng`，供外部校验；与 Rust 校验器用同一组正反例对账 | 模型 | 模式文件 | V22 | ISO/TR 24633-1:2026（schema 总览） |
| FR-33 | 补丁与勘误**不得**以 TBX 承载；两者各须有版本化记录 schema、稳定 ID（`patch_id`／`errata_id`）与 manifest 索引，并与词条 slug 双向链接 | 现有文件 | schema＋索引 | V25 | ISO 15489-1:2016（记录）；ISO 13008:2022（迁移记录）；§1.4 判据 |

## 5 非功能需求

| ID | 类别 | 需求 | 验收 | 依据 |
| --- | --- | --- | --- | --- |
| NFR-01 | 确定性 | 同输入三次导入，表逻辑指纹相同；三次渲染，输出字节相同 | V7 | ISO 13008:2022（可重复验证） |
| NFR-02 | 确定性 | 库文件自身哈希不作判据（含元数据与布局）；判据为逻辑指纹与重建字节 | V7 | 本项目定义 |
| NFR-03 | 确定性 | 导入序＝路径字典序→行号；每表带显式 `ord`；导出必带全序 `ORDER BY` | V17 | ISO 26162-1:2019（可重复组织） |
| NFR-04 | 确定性 | 排序一律按 UTF-8 字节序；禁 ICU collation；折叠键由 Rust 预算后入库 | V4 | 本项目定义 |
| NFR-05 | 确定性 | 禁 `now()`／`random()`／`uuid()`；时间取输入值 | V17 | 本项目定义 |
| NFR-06 | 并发 | 解析、渲染、校验须支持数据并行（rayon）；并行度可配，默认 `min(逻辑核, 8)` | V18 | ISO/IEC 25010:2023（性能效率） |
| NFR-07 | 并发 | 并行结果须按稳定键归并（`section`＋`order`／`@id`），不得依赖完成顺序；线程数 1／4／全部三档输出字节一致 | V18 | 同上（确定性约束） |
| NFR-08 | 并发 | 写回与库导入须单线程顺序执行（唯一写者）；禁并行写同一文件 | V6＋V17 | 本项目定义（单一写者） |
| NFR-09 | 安全 | 自写 crate 零 `unsafe`：`#![forbid(unsafe_code)]`＋`[lints.rust] unsafe_code="forbid"`＋CI `clippy -D unsafe_code` | V19 | 用户 2026-11-30 全局要求 |
| NFR-10 | 安全 | 第三方依赖内部 `unsafe` 不视为本项目违规，但须 SBOM、许可证、漏洞审计与版本钉 | V19 | `sep-core/SUPPLY-CHAIN.md`；ADR-0099 |
| NFR-11 | 数据质量 | 完整性：两表全部列有落点；缺失可计数（`owner_missing`／`basis_missing`／`und-lang`） | V2＋V3 | ISO/IEC 25012:2008（完整性）；ISO 26162-3:2023 |
| NFR-12 | 数据质量 | 一致性：`tbxHeader` 计数摘要与正文复算一致；`@id` 跨文档不冲突 | V2 | ISO/IEC 25012:2008（一致性） |
| NFR-13 | 可维护 | 子命令与模块边界单一；不新增 Python；不新建 crate | V19 | 本项目纪律（ADR-0034／0023） |
| NFR-14 | 可观测 | 全部子命令支持 `--json` 统一信封（`tool`／`command`／`ok`／`exit_code`／`warnings`／`errors`／`data`） | V5 | `sep-core/README.md` 契约 |
| NFR-15 | 性能 | 1,873 件全量渲染在 8 核上应快于单线程；实测值入报告，不设硬阈值门禁 | V18 | ISO/IEC 25010:2023（性能效率） |
| NFR-16 | 可追溯 | 每条需求可追踪到验收方法与标准依据；变更留痕＝git diff＋提交信息 | V20 | ISO/IEC/IEEE 29148:2018（可追溯） |
| NFR-17 | 测试强度 | 折叠、序列化、往返三类须有性质测试（`proptest`），每类 ≥10k 例；失败最小化用例入回归 | V23 | ISO/IEC 25010:2023（功能正确性） |
| NFR-18 | 回归 | TBX 序列化与 MD 渲染各一套金样本；任何输出变化须显式接受并记理由 | V24 | 同上（可维护性） |
| NFR-19 | 可观测 | 诊断码集中登记于 `error-codes.md`；未登记码不得出现在 CI 输出 | V20 | ISO/IEC/IEEE 29148:2018（信息项一致性） |
| NFR-20 | 可复现 | 每份验证报告须记工具版本（commit）、输入哈希、输出哈希，使任意一次验证可复算 | V17 | ISO 13008:2022（转换记录） |

## 6 接口与数据结构

### 6.1 CLI 契约

| 子命令 | 参数（要点） | 副作用 | 退出码 |
| --- | --- | --- | --- |
| `sep termbase extract` | `--terms-md`／`--persons-md`／`--concepts`／`--out-dir` | 写两份 TBX（仅一次） | 0／1／2／3 |
| `sep termbase add` | `--kind`／`--key`／`--source`／`--target`／`--basis`／`--date`／`--owner` | 追加条目并规范化全文 | 同上 |
| `sep termbase set` | `--kind`／`--key`／`--field`／`--value` | 改字段 | 同上 |
| `sep termbase deprecate` | `--kind`／`--key`／`--reason`／`--date` | 置 `deprecated` | 同上 |
| `sep termbase rename` | `--kind`／`--old`／`--new` | 改键与 `@id`，留 `formerId` | 同上 |
| `sep termbase render` | `--kind`／`--out` | 写 MD | 同上 |
| `sep termbase check` | `--kind`／`--idempotent` | 只读 | 同上 |
| `sep termbase check-md` | `--kind`／`--tbx`／`--md` | 只读 | 同上 |
| `sep termbase query` | `--key`／`--section`／`--status`／`--field`／`--exists` | 只读 | 同上 |
| `sep verify roundtrip` | `--domain dir\|entry\|patch\|errata\|settle`／`--stage`／`--run-id` | 建临时库并删除 | 同上 |

约定：退出码 0 成功／1 违例／2 输入缺失／3 数据错误；`--json` 输出统一信封；任何子命令不得在仓根写散件（ADR-0023）。

### 6.2 TBX 结构约束

| 项 | 约束 |
| --- | --- |
| 声明 | `<?xml version="1.0" encoding="UTF-8"?>`，无 BOM |
| 根 | `tbx`，命名空间 `urn:iso:std:iso:30042:ed-2`，`style="dct"`，`type="TBX-Core"` |
| 头 | `tbxHeader`：`fileDesc/sourceDesc` 记来源与版本；`encodingDesc` 记计数摘要 |
| 条目 | `conceptEntry[@id]`：`descrip*` 按固定类型序在前，`langSec*` 在后 |
| 语种 | `langSec[@xml:lang]`，语言标签按 BCP 47 |
| 描述 | `descrip[@type]`，类型限于 §4 映射表枚举；空值省略 |
| 序 | 条目按 `(section, order)`；`descrip` 按类型序；属性按 `id`→`type`→`xml:lang` |
| 缩进 | 两空格；LF；末换行；无注释、无时间戳、无生成器版本串 |

### 6.3 文件与路径

| 对象 | 路径 | 说明 |
| --- | --- | --- |
| 术语 TBX | `baseline/termbase/terms.tbx` | 唯一机器载体 |
| 人名 TBX | `baseline/termbase/persons.tbx` | 唯一机器载体（person profile） |
| 术语 MD | `zh/shu-yu-biao.md` | 装配产物 |
| 人名 MD | `zh/ren-ming-biao.md` | 装配产物 |
| 临时库 | `state/tmp/db-verify-<domain>-<run>.duckdb` | `<domain>`∈dir/entry/patch/errata/settle |
| 验证报告 | `specs/069-tbx-standardization/results/verify-<domain>/` | 报告与指纹 |
| 临时库失败保留 | `state/tmp/dbg/<domain>-<run>/` | 修复后清理 |

### 6.4 五库数据结构

完整 DDL 见附录 A。分域原则：一域一库、库间不 JOIN、不共享表；联查由 Rust 读两次后内存比对。依据 ISO 26162-1:2019（设计原则）与 ISO 26162-3:2023（内容质量）。

| 库 | 域 | 表数 | 主键形态 |
| --- | --- | --- | --- |
| `dir` | 目录四方与四账 | 10 | `(snap_id, ord)` 等业务组合 |
| `entry` | 条目格式层 | 11 | `slug`＋`ord` |
| `patch` | 补丁池 | 4 | `patch_id`、`(set_id, ord)` |
| `errata` | 勘误与分歧 | 4 | `line_no`、`slug` |
| `settle` | 交割计划 | 5 | `ord` |

通用列：`ord BIGINT`（导入序）、`src TEXT`（来源路径）、`line_no INTEGER`（源行号）。无自增代理键（消除随机源）。

## 7 验收标准

### 7.1 验收层级

| 层级 | 对象 | 通过条件 |
| --- | --- | --- |
| L1 单元 | Rust 模块 | `cargo test` 全绿；关键纯函数有正反例 |
| L2 契约 | CLI | 参数、退出码、`--json` 信封逐项断言 |
| L3 迁移 | M1–M7 | 每阶段判据见 §7.3 |
| L4 阶段验证 | 五库 | 每库判据见 §7.5；试金石先过 |
| L5 门禁 | 仓库 | `check_all.py` 全绿；`spec_index --check` 一致 |
| L6 CI | `rust.yml` | `termbase` 作业绿；红项演练可复现 |

### 7.2 验收方法代号

| 代号 | 方法 |
| --- | --- |
| V1 | 结构校验（`check`）通过 |
| V2 | 计数与必填逐项断言＋`tbxHeader` 摘要复算 |
| V3 | 行数与逐列抽检（≥100 行）＋逐字节比对 |
| V4 | 折叠对账 ≥200 例，差异 0 |
| V5 | CLI 契约测试（含拒绝路径与退出码） |
| V6 | 原子性测试：中断模拟后无半写文件 |
| V7 | 幂等测试：两次写回／渲染字节一致 |
| V8 | 查询样例集（五类查询各有断言） |
| V9 | 字节 parity：与迁移前基准 SHA-256 全等 |
| V10 | 缺头与漂移检测：故意改一行，判定为失败 |
| V11 | 四方重建 SHA-256 全等＋G1–G5 等价 |
| V12 | 逐件 HTML 重建 SHA-256 与钉存全等（或逐件 F1–F7 归因） |
| V13 | 补丁三态计数与命中数一致 |
| V14 | 113 tombstone 与行级哈希全等 |
| V15 | `task_plan` 与现行工具决策逐条一致＋二次序列化字节一致 |
| V16 | CI 作业与边界断言（含 skip 语义） |
| V17 | 确定性测试：三次指纹／字节一致；EXPLAIN 无随机源 |
| V18 | 并发一致性：线程 1／4／全部三档输出一致；性能实测入报告 |
| V19 | `cargo clippy -D unsafe_code`＋`cargo deny check`＋`git grep unsafe` 为空 |
| V20 | 追踪矩阵完整：FR／NFR 每条有验收方法与依据 |
| V21 | DCA 投影：字段集合等价＋DCA 二次导出字节一致 |
| V22 | RELAX NG 与 Rust 校验器在同一组正反例上结论一致 |
| V23 | 性质测试：每类 ≥10k 例；失败用例可最小化并回归 |
| V24 | 金样本比对：输出变化必须显式接受并记理由 |
| V25 | 补丁／勘误：schema 校验通过；ID 唯一且可双向解析；manifest 行数＝文件数 |

### 7.3 迁移阶段判据

| 阶段 | 动作 | 通过判据 | 失败处置 |
| --- | --- | --- | --- |
| M1 抽取 | 两 MD → TBX | V3＋V4；`key` 唯一；缺失计数齐 | 归因解析（转义／合并行／空单元格） |
| M2 写回 | 子命令与规范化 | V5＋V7＋V2 | 归因序列化（元素序／属性序／缩进） |
| M3 渲染 | TBX → MD | V9＋V7 | 归因模板（列宽／空白／排序） |
| M4 清零 | 归档只读＋删 Python 版 | V19；全库无直写脚本；parity 在先 | 未过 parity 不得删 |
| M5 读取器 | 继续读 MD → 渐进查 TBX | 检查器与站点输出不变 | 保持读 MD，回退成本为零 |
| M6 切换 | MD 停手改；CI 同步 | 连续 3 次 V9 绿；`rust.yml` 绿；ADR 生效 | 回退到 M5 |
| M7 回退 | 删 TBX 由 git 恢复 | 两 MD 回到迁移前字节 | 演练不过不得宣称完成 |

### 7.4 试金石（ADR-0039，13 件）

| 编号 | 样本 | 覆盖 |
| --- | --- | --- |
| G1 | `Ajari`（日／中双 `langSec`） | 多语种 |
| G2 | 依据列含 `撞形…不合并` 的行 | 撞形句 |
| G3 | 汉字或希腊字母起首键 | `#` 节 |
| G4 | `A.J. Ayer` | 人名全字段 |
| G5 | 生卒／籍属为 `—` 的行 | 空值纪律 |
| G6 | 非拉丁起首人名 | `#` 节 |
| G7 | 术语 A 节整节 | 节级往返 |
| G8 | 人名 A 节整节 | 节级往返（别名多值） |
| G9 | Rust 与 Python 同输入对跑 | 字节 parity（删 Python 前） |
| G10 | 1.1 最新快照四方 | 目录库 |
| G11 | 1.2 `logic-classical` | 公式／脚注／书目 |
| G12 | 1.2 `habermas` | 长件、补丁多 |
| G13 | 补丁池＋勘误账单件 | 两库分域判定 |

样本不过即停：先归因，再改协议，不得扩全量。

### 7.5 五库判据与生命周期

| 库 | 判据 | 不可达处置 |
| --- | --- | --- |
| `dir` | 四方逐字节重建全等；G1–G5 与 `check_catalog_network --gate` 等价 | 按 F1–F7 归因，不降判据 |
| `entry` | 逐件 HTML 与钉存 SHA-256 全等；二次渲染字节一致 | 出“最小不可复现层”报告 |
| `patch` | 三态计数与 `check_en_patches --strict` 一致；命中数＝期望 | 停线归因补丁顺序／准入 |
| `errata` | 113 tombstone 全等；行级哈希全等 | 归因行级格式差异 |
| `settle` | 决策逐条一致；`task_plan` 二次序列化字节一致；未写 `tasks/`／`journal/` | 归因决策口径 |

生命周期：库建 `state/tmp/db-verify-<domain>-<run>.duckdb`；通过→报告与指纹落 `results/verify-<domain>/`→立即删除（含 WAL 与临时导出）；失败→留 `state/tmp/dbg/<domain>-<run>/`，修复后清理该域全部中间件；清理验收＝`state/tmp` 无 `db-verify-*`／`*.wal`、`results/` 与 git 无 DB。五条禁令：不入 git、不入 `results/`、不作缓存、不作第二事实源、不供日常查询与编排。

### 7.6 确定性与 HTML 等值

#### 7.6.1 判据

1. **不作判据**：`.duckdb` 文件自身 SHA-256（含存储版本、块布局、统计信息）。
2. **逻辑指纹**：每表 `row_count` ＋ `sha256(Σ sha256(canonical_row))`，`canonical_row` 用长度前缀（`len:bytes`）串联，字段序固定。
3. **重建字节**：由库重建的 HTML／MD／JSON 与钉存 SHA-256 全等。
4. **幂等**：导入三次指纹相同；重建三次字节相同。

#### 7.6.2 库内条款

`SET threads=1`；`SET preserve_insertion_order=true`；导入序＝路径字典序→行号；`COLLATE BINARY`；禁 `now/random/uuid`；空串与 `NULL` 分列、查询显式 `NULLS FIRST/LAST`；标识与日期一律 `TEXT`；导出必带全序 `ORDER BY`；Rust 侧用 `BTreeMap`／有序 `Vec`。

#### 7.6.3 HTML 等值链

1. 三层分离入库：`skeleton`（模板／骨架）、`structure`（节／段／空行）、`literal`（文字／实体／属性值）。
2. 重建顺序固定：skeleton → structure → literal → 实体还原（HTML4 命名实体优先、十进制兜底）→ 补丁（按 INDEX 序、命中数硬校验）→ 行尾规范化。
3. 渲染器只读库：不读 `html/`、`en/`、`entries.json`（后者只用于比对）。
4. 失败七类：F1 模板／F2 空白／F3 实体／F4 补丁未命中／F5 转换器缺陷／F6 上游不规范／F7 非确定性；逐件归一类。
5. 不可达：出“最小不可复现层”报告，不降判据、不改钉存哈希。

### 7.7 CI 判据

| 工作流 | 处置 | 判据 |
| --- | --- | --- |
| `rust.yml` | 增 `termbase` 作业：`cargo test`＋`termbase check`＋`check-md`＋**三件样本往返**（G10／G11／G13）；`libduckdb` 走缓存（键含引擎版本与 OS） | 作业绿；TBX 未入库时 skip 有原因输出 |
| `checks.yml` | 不展开 parity（无二进制） | `--list-gates` 不含 parity |
| `format.yml` | 保留两 MD 排除，注释改“生成物不参与格式化” | 排除项在位 |
| `uv-shadow.yml` | 不改 | 无二进制不误红 |
| `codeql.yml` | 不改（遇 `*.rs` 自动追加） | — |
| `rules/05/ci-workflows.md` | 同步作业表 | 表与工作流一致 |
| 五库全量 | 不进 CI（全量走每日定时与手动入口，FR-30） | 不建全量库、不产 `state/tmp` 之外的产物；CI 只跑三件样本 |

## 8 边界与异常处理

### 8.1 输入边界

| 项 | 边界 | 处置 |
| --- | --- | --- |
| 空表／零行 | 允许（首次建库前） | 计数为 0，不判失败 |
| 单行含 `|` 或转义 | 按 Markdown 规则解析后还原 | 二次转义即错 |
| 超长依据（>2000 字） | 原样保留 | 报告告警，不截断 |
| 非 UTF-8／含 BOM | 拒绝 | 退出码 3 |
| 重复键（同表） | 拒绝 | 退出码 1，指出两行号 |
| 同键不同译法（撞形） | 允许，记 `collision` | 不合并（ISO 860:2007 协调原则） |
| 日期非 `YYYY-MM-DD` | 拒绝 | 退出码 1 |
| 语种无法判定 | `und` 并计数 | 不猜（NFR-11） |

### 8.2 错误分类

| 码 | 类 | 例 | 退出码 |
| --- | --- | --- | --- |
| E1 | 输入缺失 | 文件不存在、目录不可读 | 2 |
| E2 | 格式违例 | XML 不良构、必填缺失、枚举越界 | 1 |
| E3 | 数据错误 | 重复键、非法日期、`@id` 冲突 | 3 |
| E4 | 一致性错误 | 计数摘要不符、parity 漂移 | 1 |
| E5 | 环境错误 | 无写权限、依赖缺失、`cargo deny` 不过 | 3 |
| E6 | 临时库异常 | 建库失败、清理失败、库残留 | 3 |
| E7 | 验证不可达 | 重建字节不等且无法归因 | 1 |
| E8 | 外部依赖失败 | 上游抓取 4xx/5xx（仅 1.1 验证路径） | 3 |

### 8.3 fail-closed

1. 判据不可得（无法读取、无法复算、无法比对）一律按失败处理，不静默跳过。
2. TBX 未入库时 CI 的 `termbase` 作业显式 skip 并打印原因；skip 不得计入绿。
3. 生成失败不得用旧 MD 顶替；站点与检查器读到 stale 即失败。
4. 临时库清理未过验收，不得宣称验证通过。

### 8.4 幂等与并发写

1. 写回原子：临时文件＋`rename`；中断留 `.tmp` 视为失败并可清理。
2. 单写者：同一 TBX 同时只允许一个写回进程（文件锁）；冲突即退出码 3。
3. 并行只用于只读计算（解析／渲染／校验）；写回与库导入单线程。
4. 并行结果按稳定键归并；线程数变化不得改变输出字节（NFR-07）。

### 8.5 临时库泄漏

1. 提交前检查：`git status --ignored` 与 `state/tmp` 均无 `db-verify-*`。
2. 报告中记录库路径、引擎版本、输入输出哈希、删除时间。
3. 失败库只许留 `state/tmp/dbg/`；修复通过后清理该域全部中间件。

## 9 约束与依赖

### 9.1 语言与工具链

| 项 | 约束 |
| --- | --- |
| 语言 | Rust（edition 2024，`rust-version` 随 `sep-core`）；不新增 Python |
| crate | 落既有 `sep-core`，不新建 crate、不新建 bin |
| 已有依赖 | `clap`／`serde`／`serde_json`／`sha2`／`regex`／`rayon`／`tokio` |
| 新增依赖 | 仅在必要处；XML 写入优先自写确定性 writer（控输出、少依赖）；测试侧可用 `proptest`（性质测试）与金样本工具，均为 dev-dependency |
| 数据库访问 | 仅在 `sep verify`；`duckdb` crate 安全 API、`default-features=false`、本地固定版 `libduckdb`；不过则 CLI 子进程 |
| 供应链 | `cargo deny check` 硬门；SBOM 与版本钉入 `SUPPLY-CHAIN.md` |

### 9.2 并发模型

| 环节 | 并行 | 归并 | 备注 |
| --- | --- | --- | --- |
| MD 解析 | 按文件／按节并行 | 按 `(section, order)` 排序 | 结果与单线程一致 |
| TBX 生成 | 按条目并行渲染文本 | 按条目序拼接 | 拼接前统一排序 |
| MD 渲染 | 按节并行 | 按节序拼接 | 同上 |
| `check` | 按条目并行校验 | 诊断按 `(行号, 码)` 排序 | 诊断顺序稳定 |
| 查询 | 不并行（毫秒级） | — | 避免无谓复杂 |
| 写回 | 不并行 | — | 单写者 |
| 库导入 | 不并行（`threads=1`） | — | 保证插入序 |

并发度：`--jobs N`（默认 `min(逻辑核, 8)`）；测试须在 1／4／全部三档下输出字节一致（V18）。

### 9.3 零 unsafe

1. crate 级 `#![forbid(unsafe_code)]`（现状已设）。
2. `Cargo.toml [lints.rust] unsafe_code="forbid"` 保持。
3. CI `cargo clippy --all-targets -- -D warnings -D unsafe_code`。
4. `git grep -n "unsafe"` 在自写源码中仅允许出现在注释或属性中；出现 `unsafe {` 即失败。
5. 第三方依赖内部 `unsafe` 不属本项目代码；按 NFR-10 审计。

### 9.4 平台与运行

| 项 | 约束 |
| --- | --- |
| 平台 | Windows 与 Linux（CI 两平台构建）；macOS 不保证 |
| 路径 | 一律用 `std::path`；不硬编码分隔符；不写仓根散件 |
| 区域设置 | 不依赖系统 locale；排序与大小写折叠显式实现 |
| 时间 | 不读系统时钟用于生成（仅报告层可记运行时刻） |

### 9.5 治理约束

本卡受 ADR-0023（根目录白名单）、ADR-0034（禁子代理）、ADR-0039（试金石）、ADR-0088／0089／0090（标准引用如实）约束；标准正文未取得时不得写条款号。

## 10 标准依据对照说明

### 10.1 需求→标准映射

| 需求组 | 主要依据 | 对应关系说明 |
| --- | --- | --- |
| FR-01／02（TBX 载体） | ISO 30042:2019；GB/T 44227-2024；ISO 16642:2025；ISO 12620-1/-2:2022 | 结构合规取 TBX-Core；元模型一致性取 TMF；数据类目取 12620-1，登记库治理取 12620-2 |
| FR-03／04（迁移与折叠） | ISO 13008:2022；ISO 704:2022 | 迁移前源清点与可重复验证；概念与指称区分 |
| FR-06—FR-11（写回） | ISO 26162-2:2019；ISO 26162-3:2023；ISO 1087:2019 | 术语系统功能要求；内容质量；概念存续 |
| FR-12／13（查询） | ISO 26162-2:2019 | 检索与呈现功能 |
| FR-14（渲染） | ISO 10241-1:2011；ISO 704:2022 | 条目字段与呈现；定义与指称关系 |
| FR-15—17（parity） | ISO/IEC 25012:2008；ISO 13008:2022 | 一致性与可重复验证 |
| FR-18（目录四方） | specs/054 oracle；ISO 13008:2022 | 以既有 oracle 为准，不另造判据 |
| FR-19（HTML 往返） | ADR-0062；ISO 13008:2022 | 冻结原文；转换验证 |
| FR-20（补丁） | ADR-0085；ISO 26162-3:2023 | 补丁准入与命中；内容一致性 |
| FR-21（勘误） | ADR-0076；ISO 15489-1:2016 | 勘误通道；记录完整性 |
| FR-22（交割） | ISO 13008:2022 | 迁移决策与验证 |
| FR-23—25（CI） | ISO/IEC/IEEE 29148:2018；ISO 15489-1:2016 | 可验证性；临时物不构成记录 |
| FR-26（DCA 投影） | ISO 30042:2019；ISO/TS 24634:2024 | 两种风格同属该标准；关系与学科域示例用 DCA |
| FR-27／28（profile 版本） | ISO 16642:2025；ISO 30042:2019 | TML 与元模型吻合；方言定义方法 |
| FR-29／30（CI 与定时） | ISO 13008:2022 | 验证的层级与频次 |
| FR-31（恢复工具） | ISO 13008:2022 | 迁移失败处置 |
| FR-32（RELAX NG） | ISO/TR 24633-1:2026 | schema 与替代表示总览 |
| NFR-01—05（确定性） | ISO 13008:2022 | 转换过程可重复、可验证 |
| NFR-06—08（并发） | ISO/IEC 25010:2023 | 性能效率与确定性约束 |
| NFR-09／10（安全） | 用户要求；`SUPPLY-CHAIN.md` | 自写零 unsafe；依赖审计 |
| NFR-11／12（数据质量） | ISO/IEC 25012:2008；ISO 26162-3:2023 | 完整性、一致性 |
| NFR-16（可追溯） | ISO/IEC/IEEE 29148:2018 | 需求可追踪与可验证 |
| NFR-17／18（测试强度） | ISO/IEC 25010:2023 | 功能正确性与可维护性 |
| NFR-19／20（可观测与可复现） | ISO/IEC/IEEE 29148:2018；ISO 13008:2022 | 信息项一致性；转换记录 |

### 10.2 未采纳及理由

| 标准／做法 | 未采纳理由 |
| --- | --- |
| ISO 30042 DCA 风格 | 沿用 DCT（ADR-0086／0094）；ISO/TS 24634 示例用 DCA，但两风格同属该标准框架，切换会改全部序列化与校验 |
| TBX-Basic／TBX-Min 方言模块 | 本项目字段少、无模块需求；引入模块会产生空壳字段 |
| 以 XSD／Schematron 作为**规范性**校验 | ISO/TR 24633-1:2026 只给 schema 的总体说明；规范性校验仍由 Rust 校验器承担（可给字段级诊断）。RELAX NG 仅作**非规范性**外部校验产物（FR-32），不进 CI 依赖 |
| 持久化术语数据库（含 ISO 26162 意义上的完整 TMS） | 与项目“文本可 diff、可 git 合并、记录四性”冲突（068 结论）；只保留五个临时验证库 |
| JSON 双载体 | 用户裁定废弃；避免双载体同步与“谁是准”判定 |
| **用 TBX 承载补丁与勘误** | 语义错位：TBX 的概念／指称模型无补丁偏移、命中数、三态与勘误锚点的位置；外部 TBX 工具会把非术语条目误判；维护专用 profile 的收益为零。改用“文件＋schema＋稳定 ID＋manifest”（FR-33） |
| ICU collation | 跨平台不确定；改用 UTF-8 字节序＋自算折叠键 |

### 10.3 条款级缺口清单

| 标准 | 已确认 | 缺口 | 补法 |
| --- | --- | --- | --- |
| ISO 30042:2019 | 范围、状态、第 3 版进度 | 条款号与正文 | 采购或 OBP 预览后补条款对照 |
| ISO 12620-1:2022 | 范围、状态、修订进度 | 同上 | 同上 |
| ISO 12620-2:2022 | 范围、状态、修订进度 | 同上 | 同上 |
| ISO 16642:2025 | 范围、状态 | 同上 | 同上 |
| ISO 26162-1/-2/-3 | 范围、状态 | 同上 | 同上 |
| ISO/TS 24634:2024 | 范围、状态 | 同上 | 同上 |
| ISO 15489-1／GB/T 26162-2021 | 范围、采标关系、实施日 | 条款号 | GB/T 正文可购，优先补 |
| ISO 13008:2022 | 范围、状态 | 条款号 | 同上 |
| ISO/IEC 25010／25012 | 范围、状态 | 条款号 | 同上 |
| ISO/IEC/IEEE 29148:2018 | 范围、状态、修订进度 | 条款号 | 同上 |

## 11 待定项裁定（rev 8：八项全部定案）

> 判据不是“省事”，而是十年尺度上的可维护、可交换、可验证。凡需额外成本的项，均已按“成本不计”取舍，并写明代价与缓解。

| ID | 裁定 | 理由（长期收益） | 代价与缓解 |
| --- | --- | --- | --- |
| TBD-01 | **DCT 为 canonical，DCA 为确定性投影**；新增 `termbase export --style dca`，并做 DCT↔DCA 语义等价往返 | ISO 30042 同时规范 DCA 与 DCT，ISO/TS 24634:2024 的示例用 DCA；双风格可同时服务“人读可审”（DCT）与“属性式交换／后续转 RDF”（DCA），避免被单一风格锁定 | 多一套序列化与校验；用一份“字段—两种风格”对照表＋往返用例控制，不做双真源 |
| TBD-02 | **人名 TBX 定为正式项目 profile 并版本化**：`tbxHeader` 写 `descrip type="profile">sep-cn/person</descrip>` 与 `profileVersion`；另出 `tbx-person-profile.md` 说明论域扩展与字段语义 | 长期看，隐式扩展会在交接、外部校验、工具升级时反复被质疑；把扩展写成版本化规范，可被第三方实现与校验 | 多一份规范文档与版本迁移责任；以 profile 版本号＋迁移记录承担 |
| TBD-03 | **`section`／`order` 入 TBX**；折叠键**不入库**，由版本化代码计算；`tbxHeader` 记 `descrip type="sortProfile">v1</descrip>` | 位置是确定性的前提，必须随数据走；折叠键是算法产物，入库会形成第二份真值 | 排序规则变更需改 `sortProfile` 并重跑金样本；不迁移数据 |
| TBD-04 | **维持五库分域**；另出“跨域对账报告”（非库）承接联查 | 故障隔离与判定粒度是长期可维护性的核心；单库联查便利可用内存比对替代 | 多几次读盘；表规模小，成本可忽略 |
| TBD-05 | **不设手改逃生口**；新增 `termbase repair`（从 git 恢复＋重校验）与 `termbase rebuild`（由 TBX 全量重建 MD） | 逃生口一旦存在，序列化与 parity 纪律必然退化；用工具化恢复替代人改 | 极端故障多一步工具调用；换来长期一致 |
| TBD-06 | **CI 跑三件样本往返**（G10／G11／G13，带 `libduckdb` 缓存）；全量 1,873 件改为每日定时与手动 | 转换链回归应在合并前暴露；全量放定时，兼顾时长 | CI 体积与分钟数上升；用缓存层与样本上限控制 |
| TBD-07 | **采购标准正文**（优先 GB/T 44227-2024、GB/T 26162-2021，再 ISO 30042／12620-1／12620-2／16642／26162 系列／TS 24634／13008／25010／25012／29148）；购前用 OBP 预览核对条款号，不复制正文 | 条款级可追溯是长期审计与争议处理的基础；范围级引用撑不住十年 | 采购费用与登记工作量；分期采购，先中文后 ISO |
| TBD-08 | **单独立 ADR 固定指纹算法**：sha256＋长度前缀编码＋字段序；ADR 同时固定 `sortProfile v1` 与 profile 版本策略 | 指纹一旦用于跨年对账，算法变更即历史不可比；写入 ADR 才有约束力 | 一份 ADR 的维护成本；换来可比性 |

**仍待用户执行的事项**（不是设计待定，而是动作）：TBD-07 的实际采购下单；CI 分钟预算如需上限则由用户设定。其余七项自本版起生效，执行时不再询问。

## 12 完备性度量（2026-11-30 实测）

### 12.1 方法与可复算口径

| 指标 | 复算口径 |
| --- | --- |
| M1 结构维度 | 用户指定的九项（范围／术语／引用标准／FR／NFR／接口／验收／异常／约束）逐项在位计数 |
| M2 需求三要素 | §4／§5 每条需求须同时含“陈述＋验收方法＋依据”；缺一即不合格 |
| M3 验收双向闭合 | §7.2 的 V 定义集 与 全文引用集 求双向差；两向皆空为合格 |
| M4 标准可核 | §3.1 每行须有“版本状态＋检索日＋证据级”；另计条款级（B 级）覆盖率 |
| M5 异常与边界 | §8 的检查点计数：错误类＋输入边界＋幂等并发＋泄漏处置；逐项判有无 |
| M6 需求→任务显式率 | §4／§5 定义的需求 ID 在 `tasks.md` 中被显式提及的比例 |
| M7 待定闭合 | §11 中“设计待定”条数（采购等外部动作不计） |
| M8 试金石覆盖 | G1–G13 是否覆盖两表与五库关键路径 |
| M9 质量特性覆盖 | ISO/IEC 25010:2023 九特性逐项对照（N/A 不计入分母） |

### 12.2 实测

| 指标 | 实测 | 判定 | 权重 | 得分 |
| --- | --- | --- | ---: | ---: |
| M1 结构维度 | 9／9 | 全在位 | 10% | 10.0 |
| M2 需求三要素 | 53／53（FR 33＋NFR 20） | 全合格 | 15% | 15.0 |
| M3 验收双向闭合 | 定义 25／引用 25；孤儿 0 | 全闭合 | 15% | 15.0 |
| M4 标准可核 | 状态 19／19；条款级 B 0／19 | 状态满分、条款级空 | 10% | 5.0 |
| M5 异常与边界 | 21／23 检查点 | 缺 2 项（灾难恢复、跨机多写） | 10% | 9.1 |
| M6 需求→任务显式率 | 8／53 = 15.1% | **主要短板** | 20% | 3.0 |
| M7 待定闭合 | 8／8（外部动作 1 项不计） | 设计层全闭合 | 5% | 5.0 |
| M8 试金石覆盖 | G1–G13 覆盖两表＋五库 | 全覆盖 | 5% | 5.0 |
| M9 质量特性 | 7.5／9（交互能力 N/A，safety 部分） | 基本覆盖 | 10% | 8.3 |

### 12.3 结论

- **严格口径（显式可机检）：75.5／100**。扣分集中在 M6（需求—任务追踪未成文，仅语义覆盖）与 M4（条款级引用为空）。
- **宽松口径（语义覆盖成立即计满）：92.0／100**。即在“任务确实覆盖了需求、只是没写编号”的假设下，完备性已达 92。
- **判断**：结构、需求、验收三层已达可执行粒度；**真正的缺口是“可追溯性”而非“内容缺失”**。这也解释了为什么 §0.4 把追踪矩阵列为验收项。

### 12.4 缺口与关闭动作

| ID | 缺口 | 影响 | 关闭动作 |
| --- | --- | --- | --- |
| G-1 | 需求—任务显式矩阵缺失（8／53） | 无法机检“每条需求是否有人做” | T082 建 `traceability.md`，逐条落任务号 |
| G-2 | 条款级引用 B 级 0／19 | 判据只到范围级，审计时需二次核对 | T092 采购＋T095 转述台账（C／D 级先行） |
| G-3 | 灾难恢复未写（TBX 丢失／损坏的恢复路径与时限） | 极端故障缺预案 | 新增 T097：定 RTO／RPO、恢复演练与责任人 |
| G-4 | 跨机并发写未定（现仅单机文件锁） | 双机同时编辑可能覆盖 | 新增 T098：定“单写者令牌”或“分支合并”策略 |
| G-5 | 人名 profile 字段未逐项列全 | 外部实现者需猜 | T088 产出 profile 文档时列全字段与枚举 |
| G-6 | 五库 DDL 仅主键，无 CHECK 与索引 | 约束靠代码、查询无索引 | T063／T064 建表时补 CHECK 与必要索引 |

### 12.5 复算命令

```bash
cd specs/069-tbx-standardization
awk '/^## 4 功能需求/{f=1} /^## 5 非功能需求/{f=0} f && /^\| FR-/{n++} END{print "FR="n}' spec.md
awk '/^## 5 非功能需求/{f=1} /^## 6 接口与数据结构/{f=0} f && /^\| NFR-/{n++} END{print "NFR="n}' spec.md
awk '/^### 7.2 验收方法代号/{f=1} /^### 7.3/{f=0} f && /^\| V[0-9]/{n++} END{print "V="n}' spec.md
grep -oE '(FR|NFR)-[0-9]+' tasks.md | sort -u | wc -l   # 需求→任务显式提及数
```

## 13 验证方案比较（2026-11-30 检索）

### 13.1 三个候选路径

| 维度 | A 现行直接比对（Python/Rust） | B 五库临时镜像（本卡现行） | C LaTeX 作存储 |
| --- | --- | --- | --- |
| 判据本质 | 读文件→重建→逐字节比 | 入库→SQL 重建→逐字节比 | 无法成立：TeX 无查询与事务 |
| 外部依赖 | 无（仅 std） | DuckDB 引擎＋Rust 绑定 | TeX 引擎与宏包 |
| 失败定位 | 直接到行／字节 | 到表与行，需回映射 | 宏展开后不可定位 |
| 跨域问答 | 需另写脚本 | SQL 直接可问 | 不可 |
| 确定性风险 | 低（纯函数） | 中（排序、行序、文件元数据） | 高（宏、catcode、引擎版本） |
| 第二真源风险 | 无 | 有（须靠禁令与清理） | 有（且不可校验） |
| 结论 | **适合作一级判据** | 适合作**二级分析镜像** | **不适合作存储** |

### 13.2 关键外部事实

1. **DuckDB 的行序不天然稳定**：`GROUP BY`、`JOIN`、`ORDER BY` 均不保证稳定序；`preserve_insertion_order` 只控制流入 sink 的顺序，默认 true（duckdb.org 文档，检索日 2026-11-30）。故“确定性”必须靠显式全序 `ORDER BY`＋`threads=1`，不能依赖引擎默认。
2. **LaTeX 不宜作数据存储**：TeX 用户组邮件列表原话——“LaTeX is spectacularly bad for storing in databases, because of the interdependency caused by macros and catcodes”（tug.org，2003）；另有分析指出 LaTeX 面向呈现而非语义、机器处理困难、无可自由获得的 TeX 规范。LaTeX 的合理角色是**排版报告**。
3. **Lean 能证“模型”，不能证“这批产物”**：MQTT 的 Lean 4 验证解析器论文明确写明，其 round-trip／reconstruction 定理的正确性是**相对于自己的序列化器**，不构成对标准符合性的绝对保证；同类工作（Nickel JSON、NASA JPL L4YAML、leancjson）也都验证自建实现。故 Lean 不能替代对 1,873 件既有 HTML 的字节比对。
4. **DataFusion 是查询引擎库，不是数据库**：无 ACID、无自有持久层，需宿主提供存储与目录；若只为验证，引入 Arrow 全家桶得不偿失（whichdb／spice.ai，检索日 2026-11-30）。
5. **DuckDB 与 DataFusion 均单写者**：DuckDB 每库单写进程；这与“临时库、单写者”的定位一致，但不适合作为长期共享存储。

### 13.3 建议（三层，待批准后改 FR-18—22）

| 层 | 承担者 | 职责 | 是否进 CI |
| --- | --- | --- | --- |
| L0 判据层 | **Rust 直接比对 ＋ Merkle manifest**（每文件 sha256、目录树哈希） | 回答“是否与钉存一致”“哪一层变了”；无外部依赖 | 是（样本） |
| L1 分析层 | 五库临时镜像（保留，降级为可选） | 回答跨域结构问题、生成指纹；验证后删除 | 否（仅样本可选） |
| L2 报告层 | LaTeX（仅排版） | 把验证报告排成 PDF 供人读 | 否 |
| 否决项 | LaTeX 作存储、Lean 作验收、DataFusion／SQLite 作第二真源 | — | — |

理由：验证的核心是“重建字节 == 钉存字节”，这是纯函数比对；数据库只在“要问结构化问题”时增值。把五库从“判据”降为“镜像”，可同时保住跨域分析能力与判据的零依赖、可解释、可复算。

### 13.4 数据库唯一性的四层保证

1. **实例唯一**：每次运行一个 `run`（UTC 时间戳＋输入哈希），禁止复用库文件；验证后删除，故不存在“多份库”。
2. **写入唯一**：路径固定 `state/tmp/db-verify-<domain>-<run>.duckdb`；单写者文件锁；`.duckdb` 不入 git（提交前检查）。
3. **键唯一**：主键用业务列组合；TBX `@id` 全文唯一、跨文档前缀隔离；重复即错。
4. **内容唯一**：以逻辑指纹（行数＋逐行规范编码哈希链）判“是否同一内容”；跨机只交换指纹，不交换库文件。**不追求库文件字节唯一**。

### 13.5 待确认（TBD-09）

上述“L0 直接比对为判据、五库降为镜像”的建议，与 rev 5 起“五库即验证路径”的设定相反。采纳则改 FR-18—22 的措辞与 §7.5 的定位；不采纳则维持现状，但需接受 DuckDB 依赖与确定性协议的全部成本。

## 14 交付物

| 路径 | 内容 |
| --- | --- |
| `spec.md` | 本任务书（rev 7） |
| `tasks.md` | 可执行任务清单（全部未勾选） |
| `results/` | 执行时按 M1–M7 与 `verify-<domain>` 建子目录 |
| `results/standards/` | 执行时补条款—需求对照（若取得正文） |

## 附录 A 五库表设计（草案）

> 通用列：`ord BIGINT`（导入序）、`src TEXT`、`line_no INTEGER`。主键用业务列组合，无自增键。

### A.1 目录库 `dir`

```sql
snapshot(snap_id TEXT PK, source_url TEXT, fetched_at TEXT, sha256 TEXT, bytes BIGINT, path TEXT)
node(snap_id TEXT, ord BIGINT, slug TEXT, title TEXT, authors TEXT, alias_of TEXT, level INT,
     PRIMARY KEY(snap_id, ord))
alias(snap_id TEXT, ord BIGINT, label TEXT, href_text TEXT, level INT, target_slug TEXT,
      PRIMARY KEY(snap_id, ord))
cluster(snap_id TEXT, ord BIGINT, label TEXT, level INT, PRIMARY KEY(snap_id, ord))
doc_order(snap_id TEXT, ord BIGINT, slug TEXT, page_pos INT, ledger_pos INT, title_sort TEXT, diff_flag TEXT,
          PRIMARY KEY(snap_id, ord))
summary_row(snap_id TEXT, side TEXT, ord BIGINT, level INT, path TEXT, title TEXT,
            PRIMARY KEY(snap_id, side, ord))
mulu_row(snap_id TEXT, ord BIGINT, kind TEXT, label TEXT, href TEXT, indent INT,
         PRIMARY KEY(snap_id, ord))
skeleton(snap_id TEXT, part TEXT, ord BIGINT, text TEXT, PRIMARY KEY(snap_id, part, ord))
residual(snap_id TEXT, ord BIGINT, class TEXT, text TEXT, PRIMARY KEY(snap_id, ord))
drift(old_snap TEXT, new_snap TEXT, ord BIGINT, kind TEXT, slug TEXT, detail TEXT,
      PRIMARY KEY(old_snap, new_snap, ord))
```

### A.2 条目库 `entry`

```sql
entry(slug TEXT PK, ord BIGINT, title TEXT, pubinfo_date TEXT, archive_edition TEXT,
      sha256_pinned TEXT, bytes BIGINT, template_fp TEXT)
section(slug TEXT, ord BIGINT, level INT, heading TEXT, heading_id TEXT, PRIMARY KEY(slug, ord))
paragraph(slug TEXT, section_ord BIGINT, ord BIGINT, kind TEXT, text TEXT,
          PRIMARY KEY(slug, section_ord, ord))
link(slug TEXT, section_ord BIGINT, para_ord BIGINT, nth INT, text TEXT, href TEXT, is_lead INT,
     PRIMARY KEY(slug, section_ord, para_ord, nth))
footnote(slug TEXT, note_id TEXT, def_text TEXT, ref_ord BIGINT, PRIMARY KEY(slug, note_id))
bib(slug TEXT, group_ord BIGINT, item_ord BIGINT, group_label TEXT, text TEXT,
    PRIMARY KEY(slug, group_ord, item_ord))
math(slug TEXT, ord BIGINT, delim TEXT, tex TEXT, PRIMARY KEY(slug, ord))
tbl(slug TEXT, ord BIGINT, row_no INT, col_no INT, cell TEXT, span TEXT,
    PRIMARY KEY(slug, ord, row_no, col_no))
image(slug TEXT, ord BIGINT, src TEXT, alt TEXT, width TEXT, height TEXT, PRIMARY KEY(slug, ord))
entity(ord BIGINT, html_name TEXT, codepoint TEXT, kind TEXT, PRIMARY KEY(ord))
skeleton(kind TEXT, ord BIGINT, text TEXT, PRIMARY KEY(kind, ord))
```

### A.3 补丁库 `patch`

```sql
patch_set(set_id TEXT PK, kind TEXT, root TEXT, index_sha256 TEXT)
patch(patch_id TEXT PK, set_id TEXT, ord BIGINT, target_slug TEXT, r TEXT, len INT,
      sha_before TEXT, after_text TEXT, expect_hits INT, admission TEXT)
patch_hit(patch_id TEXT, target_slug TEXT, hit_count INT, status TEXT,
          PRIMARY KEY(patch_id, target_slug))
patch_index(set_id TEXT, ord BIGINT, patch_id TEXT, path TEXT, PRIMARY KEY(set_id, ord))
```

### A.4 勘误库 `errata`

```sql
errata_row(line_no INTEGER PK, ord BIGINT, section TEXT, kind TEXT, text TEXT, anchor TEXT, patch_ref TEXT)
divergence(slug TEXT PK, kind TEXT, en_sha TEXT, html_sha TEXT, status TEXT, ord BIGINT)
tombstone(slug TEXT PK, reason TEXT, date TEXT, commit TEXT, ord BIGINT)
errata_link(line_no INTEGER, slug TEXT, note_id TEXT, PRIMARY KEY(line_no, slug, note_id))
```

### A.5 交割库 `settle`

```sql
change_event(ord BIGINT PK, slug TEXT, old_sha TEXT, new_sha TEXT, class TEXT, detected_at TEXT, evidence TEXT)
task_plan(ord BIGINT PK, slug TEXT, action TEXT, reason TEXT, evidence TEXT, plan_hash TEXT)
wipe_event(ord BIGINT PK, slug TEXT, at TEXT, actor TEXT, old_sha TEXT, gate_ok INT)
source_audit(ord BIGINT PK, slug TEXT, tool TEXT, issue_count INT, detail TEXT)
format_closure(ord BIGINT PK, slug TEXT, check TEXT, issue_count INT, detail TEXT)
```
