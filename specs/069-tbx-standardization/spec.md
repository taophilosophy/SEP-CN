# 069 — 登记表 JSON→TBX XML 标准化与 Markdown 装配化任务书

- 编号：`specs/069-tbx-standardization`（rev 2 改名；rev 1 路径 `specs/069-duckdb-migration-tasks`，已废）
- 立项日期：2026-11-30；**状态**：任务书 rev 4（批准立项，暂不执行）
- 承办：主会话（ADR-0034 主代理单干）
- 上位：ADR-0086（TBX Core 导出与字段映射）、ADR-0094（TBX 概念库与机器生产治理）、`rules/10-standards-clauses.md` §10.6、`rules/08-intent-first.md`、`sep-core/README.md`（Rust 内核契约）
- 已废上位：`specs/068-duckdb-storage-eval` 的**存储结论**（“分析层可用 DuckDB”不再作为实施依据）；其 §0.6 的依赖口径与“入库—反向重建—哈希判定”的往返思路，仅在 §5.6 的临时验证范围内沿用。
- 工具链语言：**Rust**（`sep-core`，`#![forbid(unsafe_code)]`、`clippy -D unsafe_code`、`cargo deny` 硬门）；**不新增 Python**
- 数据库口径：**禁止持久化/权威库**；唯一例外为阶段 1.1–1.3 的格式验证临时库（§5.6，验证后删除）
- 本卡只写任务书与契约；**不建库、不迁移、不写回、不改正文、不新增门禁项**

## 0 方向声明（rules/08 §1）

### 0.1 指令链

| 轮次 | 用户指令（原话摘要） | 产出 |
| ---- | ---- | ---- |
| 1 | 2026-11-30：批准 1、2、4、7 到任务书；5 逐项列；3、4、6、10 做往返评估；1.1/1.2/1.3 用数据库方法替代 | rev 1（DuckDB 分域迁移，18 WP／134 项） |
| 2 | 2026-11-30：修订任务书，把翻译流程 1.1/1.2/1.3 用数据库方法代替 | rev 1 增补（WP-11/12/13） |
| 3 | 2026-11-30：**修订 069 任务书，放弃任何固定的数据库。仅对术语表、人名表的 JSON 产物标准化 TBX XML** | rev 2：全部 DB 工作包撤销，范围仅剩两登记表 |
| 4 | 2026-11-30：**应 TBX XML 化的尽量 TBX XML 化。术语、人名的 Markdown 改为装配产物** | rev 2：TBX 覆盖面最大化；两 MD 降为装配产物 |
| 5 | 2026-11-30：**能 Rust 的避免使用 Python** | rev 3：工具链改 Rust；Python 只留既有检查器 |
| 6 | 2026-11-30（裁定答复）：①全链 Rust；②“Markdown 不 TBX，并不冲突。TBX 用于查询存储工具链调用”；③既有 Python 版 `term_tbx.py` **重写后删除** | rev 3：`sep termbase` 子命令族；TBX 作存储/查询层；删 Python 版 |
| 7 | 2026-11-30：**不是放弃全部数据库，要保留 1.1–1.3 阶段中的用于格式验证的临时的 duckdb 数据库** | rev 4：禁令收窄为“禁止持久化权威库”；恢复阶段 1.1–1.3 的格式验证临时库（§5.6／WP-06） |

### 0.2 目标

1. 把 `zh/shu-yu-biao.md`（术语）与 `zh/ren-ming-biao.md`（人名）的编辑载体改为 **JSON**：文本、可逐行 diff、可 git 合并、无二进制、无服务进程；JSON 同时是审计与对账的可哈希底稿。
2. 把 JSON 中一切可依 ISO 30042／GB/T 44227 表达的字段**尽量**落入 **TBX XML**；TBX 是本项目工具链的**存储与查询件**（“查询存储工具链调用”），不是人读发布物。
3. 两个 Markdown 改为**装配产物**：由 TBX 渲染，禁手改，parity 拦手改与漂移。**Markdown 本身不作 TBX**，其版式细节由渲染模板固定，不要求 TBX 承载。
4. 工具链**全链 Rust**：抽取、TBX 生成、查询、渲染、校验一律落在 `sep-core`；不新增 Python 工具；既有 Python 版 `term_tbx.py` 在 parity 通过后删除。
5. 保留阶段 1.1（目录抓取与四方互转）、1.2（HTML 重抓·基线·补丁复核）、1.3（上游同步与建账交割）的**格式验证临时库**：以 DuckDB 作一次性验证工具，做往返重建与哈希比对；验证通过即删除，不入库、不作第二事实源（§5.6）。
6. 给出迁移、切换、回退与验收判据，全部可执行、可复算；本卡不执行。

### 0.3 非目标

1. **禁止持久化/权威数据库**：各类数据库（DuckDB 持久库、SQLite、PostgreSQL、MySQL、LMDB 及其它嵌入式或服务端库）一律不作存储、不作事实源；不建被追踪的 `.duckdb`／`.db`／`.sqlite`；不设 schema registry、不设事件日志库。**唯一例外**：§5.6 规定的阶段 1.1–1.3 格式验证临时库——一次性、验证后删除、不入 git、不作缓存、不作第二事实源。
2. 不重开 068 的**迁移**线（不把任何域改为 DB 权威、不做 M01–M18 裁定、不做阶段编排的 DB 替代）；仅沿用其“把数据与结构入库、反向重建、以哈希判定保真”的验证思路（§5.6）。
3. 不做词条元数据、任务/日志、机器生成结果、勘误账、原始字节的迁移与替代（rev 1 的编号 4/5/6/7/10 退出本卡）；目录四方与 en↔HTML 只以临时验证库做格式验证（§5.6），不产生持久化产物。
4. 不替换翻译流程阶段 1.1/1.2/1.3 的现行计算与编排（rev 1 的 WP-11/12/13 作为“替代”撤销）；阶段内只保留格式验证用途（§5.6），oracle 与权威写入不变。
5. 不改 `zh/` 正文、`en/`、`html/`、`tasks/`、`journal/`、`baseline/` 既有账；执行时只按本卡 WP 新增登记表 JSON／TBX 与 Rust 子命令。
6. 不新增或修改 `check_all.py` 门禁项；parity 检查器入册须另立 ADR。
7. 不新增根级条目（ADR-0023）。
8. **不新增 Python**：不新建 `.py` 工具、不扩写既有 Python 工具的业务逻辑；Python 侧只保留既有检查器与 `check_all.py` 编排（只读生成的 MD）。
9. **不保留双实现**：Rust 通过 parity 后删除 Python 版 `tools/term_tbx.py` 与其测试；删除以 git 历史为凭，不做“长期并存”。
10. **不造空壳**：无定义的术语不编造定义；无生卒／籍属的人名不填占位；缺失即缺失，可计数、可查询（ISO 704／1087；ADR-0094 第 2 条）。
11. 不把人名 Markdown 改写成 TBX，也不把 TBX 反作人读登记册：TBX 只服务工具链存储与查询。

### 0.4 验收判据（本卡）

1. 全文的数据库口径一致：禁止的是**持久化/权威库**；`grep -i "duckdb"` 仅出现于三类语境——已放弃的持久库、§5.6 的格式验证临时库、rev 1 撤销清单。
2. 三件产物的职责、方向、权威模式在 §1 单表可读，无双向写入。
3. JSON schema（§2）、TBX 字段映射（§3）、MD 模板（§4）三份契约齐备；两表全部列在映射表中有落点，未落 TBX 者逐项列明理由。
4. 工具链设计全部落在 `sep-core` 子命令，零 unsafe，且有 Python→Rust parity 与删除条件（§6 T020／T028）。
5. 临时验证库（§5.6）具备：唯一例外边界、库名与 run id 规则、验证后删除、失败保留与清理验收、五条禁令。
6. 迁移 M1–M7 每段有判据、失败分类与回退；试金石 ≥3 且含整节往返、Rust/Python parity 与阶段往返。
7. `tasks.md` 全部未勾选，无任何执行产物。
8. `python tools/check_all.py` 全绿；`python tools/spec_index.py --check` 一致。

### 0.5 作废条件

1. 用户裁定恢复持久数据库线 → 本卡废止，重启 068 线。
2. Rust 实现无法在 `#![forbid(unsafe_code)]` 下达成 TBX 字节确定性 → 停线归因，不得退回 Python 实现（须用户改判）。
3. 治理会话改判 TBX-Core 口径（ADR-0086 §10.6／ADR-0094）→ 本卡按新口径重写映射表后再生效。
4. `sep-core` 工具链无法承载时（如需网络查询），须单独立卡，不得在本卡内扩域。
5. 临时验证库两条供应链路径（`duckdb` crate 与 CLI 子进程）均过不了 `cargo deny` → 停 WP-06，其余工作包不受影响。

### 0.6 rev 1 撤销清单（审计留痕）

| rev 1 编号 | 原内容 | 处置 | 去向 |
| --- | --- | --- | --- |
| WP-10 | Rust `sep-db` 基础层、duckdb 供应链、事件日志、备份 | **撤销** | 持久库线放弃；Rust 仍用（`sep-core`），DuckDB 仅留在 WP-06 的临时验证 |
| WP-01／WP-02 | 术语库／人名表 DB 化 | **撤销**，重写 | 由本卡 WP-01–WP-04 取代 |
| WP-03 | 词条元数据 DB 化 | **退出** | 无（rev 1 编号 4 不立项） |
| WP-04 | 任务/日志 DB 视图 | **退出** | 无（rev 1 编号 7 不立项） |
| WP-05（M01–M18） | 机器生成结果逐项裁定 | **退出** | 无（rev 1 编号 5 不立项） |
| WP-06／WP-07／WP-08／WP-09 | E1–E4 往返评估（en↔HTML、目录四方、勘误账、原始字节） | **撤销独立工作包**；E1／E2 的往返方法并入 §5.6 临时验证库 | 编号 4/6/10 不立项；编号 3 只在验证层使用 |
| WP-11／WP-12／WP-13 | 阶段 1.1/1.2/1.3 的 DB 替代 | **收窄保留**：仅格式验证（不替代计算与编排） | §5.6／WP-06；oracle、写入路径、报告格式均不变 |
| WP-14 | 两登记表转 DB 装配产物 | **重写** | 本卡 WP-03／WP-04（改由 TBX 渲染，不经 DB） |

## 1 架构：一源两产物

### 1.1 数据流（单向，禁回流）

```text
zh/shu-yu-biao.md ──M1 抽取（Rust）──> baseline/termbase/terms.json
zh/ren-ming-biao.md ─M1 抽取（Rust）─> baseline/termbase/persons.json
                                             │
                                    M2 生成（Rust）│
                                             v
                        baseline/termbase/terms.tbx ／ persons.tbx
                                   （工具链存储与查询层）
                                             │
                                    M3 渲染（Rust）│
                                             v
                        zh/shu-yu-biao.md ／ zh/ren-ming-biao.md（装配产物）
```

- 编辑入口：JSON（人可审、可 diff、可合并）。
- 工具链读取面：**TBX**（`sep termbase query` 只读，不解析 JSON、不解析 MD）。
- 人读面：MD（只由 TBX 渲染，不参与任何计算）。
- 反向禁止：TBX 不反写 JSON；MD 不反写 TBX；任何反向编辑一律视为手改（§4.5）。
- 迁移完成后，M1 抽取器封存为一次性只读入口，不再参与日常链路。

### 1.2 职责与权威模式

| 对象 | 路径（拟） | 角色 | 格式 | 权威 | 手改 |
| --- | --- | --- | --- | --- | --- |
| 术语 JSON | `baseline/termbase/terms.json` | 编辑与审计载体 | UTF-8 JSON | **是**（编辑入口） | 走工具，不手改 |
| 人名 JSON | `baseline/termbase/persons.json` | 编辑与审计载体 | UTF-8 JSON | **是**（编辑入口） | 走工具，不手改 |
| 术语 TBX | `baseline/termbase/terms.tbx` | 工具链存储与查询件 | TBX-Core XML | 否（生成物） | 禁止 |
| 人名 TBX | `baseline/termbase/persons.tbx` | 工具链存储与查询件 | TBX-Core XML（项目 profile） | 否（生成物） | 禁止 |
| 术语表 MD | `zh/shu-yu-biao.md` | 人读装配产物 | Markdown 表格 | 否（生成物） | 禁止 |
| 人名表 MD | `zh/ren-ming-biao.md` | 人读装配产物 | Markdown 表格 | 否（生成物） | 禁止 |
| 概念层 | `baseline/term-concepts.md` | 定义来源（过渡期人编） | Markdown 表格 | **是**（概念行） | 允许，受 `check_term_concepts` 约束 |
| 临时验证库 | `state/tmp/db-verify-<stage>-<run>.duckdb` | 格式验证仪器（§5.6） | DuckDB | 否（临时，验证后删除） | 禁止 |

### 1.3 取舍理由

1. **TBX 作存储与查询层**（用户裁定）：结构稳定、语言标签内建、可被外部工具消费；工具链只读 TBX，避免每个工具各写一套 JSON 解析。TBX 的角色是**机器载体**，不是发布物，也不是人读登记册。
2. **JSON 作编辑与审计载体**：逐行可 diff、可三方合并、可按行哈希；XML 作编辑面会迫使人手改标签，破坏“先登记后使用”的逐行留痕。
3. **MD 不作 TBX**：两表的 Markdown 版式（分节、列宽、折叠键、撞形句）是体例产物，不是术语数据；把这些塞进 TBX 会产生非标准 `descrip` 噪声。版式由渲染模板固定。
4. **不用持久数据库，但允许一次性的验证库**：068 §1 已证持久库不适合本库权威记录——二进制、单写者、不可 diff、不可跨克隆合并、不满足记录四性（ISO 15489-1／GB/T 26162）。该结论只否定“作记录”，不否定“作仪器”：把数据与结构拆表入库、再反向重建、以哈希判定保真，是有效的格式验证手段；因其一次性、可丢弃、验证后删除，不承担记录职责，故与记录四性不冲突（§5.6）。
5. **不用 Python 做新工具**（用户裁定）：生成链需要确定性字节输出与严格类型；`sep-core` 已有 clap／serde／sha2／regex 依赖与统一退出码契约，扩子命令优于新建脚本。

## 2 JSON 契约

### 2.1 位置与编码

- 目录：`baseline/termbase/`（新增；位于既有 `baseline/` 版本钉区之内，不触根级白名单 ADR-0023）。
- 编码：UTF-8 无 BOM、LF 行尾、文件末尾单个换行。
- 命名：`terms.json`、`persons.json`；不设日期后缀（版本由 git 承载）。

### 2.2 结构

```json
{
  "schema": "sep-cn/termbase@1",
  "kind": "terms",
  "source": {"file": "zh/shu-yu-biao.md", "sha256": "<64 hex>", "rows": 0},
  "counts": {"rows": 0, "sections": 0, "collisions": 0, "with_definition": 0},
  "rows": []
}
```

- `source.sha256` 记录抽取时源文件哈希；`counts` 为自校验计数，渲染与校验时复算比对。
- 顶层键序固定：`schema`、`kind`、`source`、`counts`、`rows`。

### 2.3 `terms.json` 行字段

| 字段 | 类型 | 来源列 | 说明 |
| --- | --- | --- | --- |
| `row_id` | string(16) | 计算 | `sha256(canonical_row)[:16]`，行身份 |
| `key` | string | 键 | 原样，含装饰符与变音符 |
| `source_lang` | string | 原文（判定） | BCP 47；无据则 `und`，禁猜 |
| `source_term` | string | 原文 | 逐字节保留 |
| `target_lang` | string | 固定 | `zh-Hans` |
| `target_term` | string | 译法 | 逐字节保留 |
| `first_occurrence` | string | 首现 | slug 或书目，原样 |
| `basis` | string | 依据 | 原样，含撞形记录句 |
| `decision_date` | string | 裁定日期 | `YYYY-MM-DD` |
| `section` | string | 计算 | A–Z／`#` |
| `order` | integer | 计算 | 节内序，从 1 起 |
| `collision` | string\|null | 依据（提取） | 撞形记录句原文，无则 `null` |
| `concept` | object\|null | `baseline/term-concepts.md` | 见下 |
| `concept.definition` | string | 定义 | 无则整对象为 `null` |
| `concept.subject_field` | string | 学科域 | — |
| `concept.related_concept` | string | 概念关系 | — |
| `concept.status` | enum | 计算 | `candidate`／`current`／`deprecated`，默认 `current` |
| `concept.owner` | string\|null | 无来源 | 存量 `null`，新增必填（ADR-0094） |
| `concept.context`／`grammar`／`cross_ref` | string\|null | 无来源 | 有则填，无则 `null` |

### 2.4 `persons.json` 行字段

| 字段 | 类型 | 来源列 | 说明 |
| --- | --- | --- | --- |
| `row_id` | string(16) | 计算 | 同上 |
| `key` | string | 原文 | 逐字节保留 |
| `aliases` | string[] | 别名 | `—` 归一为空数组 |
| `target_name` | string | 译法 | 逐字节保留 |
| `nationality` | string\|null | 籍属 | `—` → `null` |
| `lifespan_raw` | string\|null | 生卒 | 原样（`1910–1989`） |
| `lifespan_from`／`lifespan_to` | string\|null | 生卒（解析） | 可解析则填四位年；不可解析保持 `null`，原文留 `lifespan_raw` |
| `first_occurrence` | string | 首现 | 原样 |
| `basis` | string | 依据 | 原样 |
| `decision_date` | string | 裁定日期 | `YYYY-MM-DD` |
| `section`／`order` | string／int | 计算 | 同上 |

### 2.5 确定性与行身份

1. 键序固定（按 §2.2／§2.3／§2.4 表序），数组保序，无时间戳、无环境路径、无随机 id。
2. `order` 由 `section` 内文件出现次序计算，不重排。
3. 同一输入二次生成字节一致；`row_id` 只依赖行内容，不含生成时间。
4. 全表按 `(section, order)` 输出；节序 A–Z 后接 `#`。
5. 序列化由 `serde_json` 固定键序实现；禁 `HashMap` 直出（须 `BTreeMap` 或显式结构体）。

### 2.6 保真规则

- 原文、译法、依据三列**逐字节保留**，含全角标点、装饰符、`ʿ/ʾ`、变音符、尾随空格（若源存在，登记为缺陷而非静默修剪）。
- 不做 Unicode 归一、不做引号折叠、不做大小写折叠；折叠只用于排序键计算。
- 折叠口径必须与既有 Python 实现逐例等价：`norm_key_quote`／`norm_key`／`fold_nfd`（`register_lib.py`）。Rust 版须以对账用例固定三条口径，禁自创新规则。
- 表格单元格内的 `|` 与转义按 Markdown 原样解析后再还原，禁止二次转义。

## 3 TBX profile（尽量 TBX 化）

### 3.1 两份文档

| 文档 | 命名空间 | type | 承载 | 闸门 |
| --- | --- | --- | --- | --- |
| `terms.tbx` | `urn:iso:std:iso:30042:ed-2` | `TBX-Core`（DCT 风格） | 术语概念条目 | `sep termbase check --kind terms` |
| `persons.tbx` | 同上 | `TBX-Core`＋项目 person profile | 人名条目 | `sep termbase check --kind persons` |

- 沿用 ADR-0086 §10.6 的 TBX-Core 口径，不引入 TBX-Basic／Min 方言模块（避免空壳）。
- 人名文档为**项目 profile**：ISO 30042 面向术语，人名不在其论域；本项目只借 TBX 的条目/语种/描述结构做工具链存储与查询，不主张该标准对人名的适用性。
- 两份文档是**工具链读取面**：`sep termbase query` 只读 TBX，不读 JSON、不读 MD。

### 3.2 术语字段映射（全列覆盖）

| JSON 字段 | TBX 位置 | 必需 | 缺失处置 |
| --- | --- | --- | --- |
| `key` | `conceptEntry/@id`（前缀 `t-`） | 是 | 空键即错，不生成 |
| `source_term`＋`source_lang` | `langSec[@xml:lang=<src>]/termSec/term` | 是 | `und` 时省略 `langSec` 并计数 |
| `target_term` | `langSec[@xml:lang="zh-Hans"]/termSec/term` | 是 | 空译法即错 |
| `concept.definition` | `descrip type="definition"` | 否 | 省略，不填空串 |
| `concept.subject_field` | `descrip type="subjectField"` | 否 | 省略 |
| `concept.related_concept` | `descrip type="relatedConcept"` | 否 | 省略 |
| `basis` | `descrip type="source"` | 是 | 原样输出 |
| `decision_date` | `descrip type="date"` | 是 | 非法日期即错 |
| `concept.status` | `descrip type="status"` | 是 | 枚举外即错 |
| `concept.owner` | `descrip type="owner"` | 新增行是、存量否 | 存量缺失计数 `owner_missing`，不填占位 |
| `concept.context`／`grammar`／`cross_ref` | `descrip type="context"／"grammar"／"crossReference"` | 否 | 省略 |
| `first_occurrence` | `descrip type="firstOccurrence"` | 是 | 原样 |
| `collision` | `descrip type="collision"` | 否 | 省略 |
| `section`／`order` | `descrip type="section"／"order"` | 是 | 供确定性排序与回渲染 |

### 3.3 人名字段映射（全列覆盖）

| JSON 字段 | TBX 位置 | 必需 | 缺失处置 |
| --- | --- | --- | --- |
| `key` | `conceptEntry/@id`（前缀 `p-`） | 是 | 空键即错 |
| `key` | `langSec[@xml:lang="en"]/termSec/term` | 是 | 原样 |
| `target_name` | `langSec[@xml:lang="zh-Hans"]/termSec/term` | 是 | 原样 |
| `aliases[]` | 同 `langSec` 下多条 `termSec/term`＋`descrip type="alias"` 计数 | 否 | 空数组即省略 |
| `nationality` | `descrip type="nationality"` | 否 | `null` 省略 |
| `lifespan_raw` | `descrip type="lifespan"` | 否 | `null` 省略 |
| `lifespan_from`／`to` | `descrip type="lifespanFrom"／"lifespanTo"` | 否 | 不可解析则省略 |
| `first_occurrence` | `descrip type="firstOccurrence"` | 是 | 原样 |
| `basis` | `descrip type="source"` | 是 | 原样 |
| `decision_date` | `descrip type="date"` | 是 | 非法即错 |
| `section`／`order` | `descrip type="section"／"order"` | 是 | 排序与回渲染 |
| 固定标记 | `descrip type="entityType">person`、`descrip type="subjectField">人名` | 是 | 缺失即错（区分于术语文档） |

### 3.4 「尽量 TBX 化」的边界：仅存 JSON 的字段

| 字段 | 为何不入 TBX |
| --- | --- |
| `schema`／`kind`／`source.sha256`／`counts` | 文档级技术元数据；TBX 由 `tbxHeader/fileDesc/sourceDesc` 承载来源叙述，不复刻哈希 |
| `row_id` | 行身份用于对账；TBX 以 `@id` 承担主键，重复承载会产生两套主键 |
| `section`／`order` 的折叠键中间值 | 排序派生量，非业务数据；折叠规则留在渲染器与排序测试里 |

除上表外，两表所有列必须出现在 §3.2／§3.3；执行时若发现新列而无落点，先改本表再改生成器（禁止“生成器里丢字段不记账”）。

### 3.5 空值纪律

1. 缺失＝省略元素，**不写空串、不写 `—`、不写 `N/A`**。
2. `—` 在源表中表示“无”，抽取时归一为 `null`；`basis` 列中的 `—` 视作缺失并计数，不伪造依据。
3. 校验器须区分“元素缺失”与“元素为空”：后者即错（`empty-descrip`）。
4. 每份文档在 `tbxHeader` 写入计数摘要（条目数、省略字段数），供对账；摘要与正文不符即错。

### 3.6 校验与查询

校验（`sep termbase check`）：

- 结构：XML 良构、命名空间、`style`／`type`、`conceptEntry` 顺序确定。
- 必填：§3.2／§3.3 标“是”的项；`@id` 全文档唯一、跨文档不冲突（`t-`／`p-` 前缀）。
- 枚举：`status` 三值；日期 `YYYY-MM-DD` 且可解析；`section` 属 A–Z 或 `#`。
- 计数：`conceptEntry` 数＝JSON `rows` 数；`owner_missing`／`und-lang`／`null-field` 逐项出报告。
- 往返：TBX→JSON 再生成 TBX，二次字节一致（幂等）。

查询（`sep termbase query`，只读）：

| 能力 | 参数（拟） | 输出 |
| --- | --- | --- |
| 按键取条目 | `--key <k>` | 条目全字段 |
| 按节列举 | `--section A`／`--section '#'` | 键序列表 |
| 按状态 | `--status current\|candidate\|deprecated` | 计数与键表 |
| 字段投影 | `--field target_term,status` | TSV／JSON（`--json`） |
| 存在性判定 | `--exists <k>` | 退出码 0／1（供检查器调用） |

- 查询不建旁路索引：每次读 TBX 全文解析；表规模（约 1.4 万条）在毫秒级，无需缓存层。
- 退出码沿用 `sep-core` 契约：0 成功／1 违例／2 输入缺失／3 数据错误。

### 3.7 与 ADR-0094 的关系（澄清，非冲突）

- rev 2 曾判“人名 TBX 与 ADR-0094‘人名不产 TBX’冲突”，该判断**有误**：复核 ADR-0094 §2，其迁移样本明写“从两表各取 5 行生成 TBX 与两表视图”，`tools/term_tbx.py` 的 `VIEWS` 亦含 `ren-ming`；“不产人名 TBX”系 rev 1 自设约束（WP-02 验收条），非 ADR 规定。
- 本轮按用户裁定撤销该自设约束：**人名 Markdown 不改作 TBX；TBX 仅作工具链存储与查询件**。二者层次不同，故不冲突，无需新立 ADR。
- 执行时只在 `rules/05/tools.md`、`rules/10` §10.6 的条目说明中补记 TBX 的这一角色（“存储与查询层，非发布物”），不改 ADR 条文。

## 4 Markdown 装配产物契约

### 4.1 文件头

首行固定（H1 之后以 HTML 注释置入，执行时固定一种形态）：

```text
<!-- generated from baseline/termbase/terms.tbx; do not edit -->
```

- 缺头即红；头中路径须与实际来源一致；`persons` 文档同理。
- 原“单一事实源”说明段改写为“本文件为装配产物，编辑入口见 `baseline/termbase/*.json`”。

### 4.2 版式（逐项冻结）

| 项 | 要求 |
| --- | --- |
| 标题 | `# 术语表`／`# 人名表` 不变 |
| 说明块 | 保留原有体例说明（排序、列序、撞形、ADR 引用），仅改“事实源”表述 |
| 分节 | `## A`…`## Z`、`## #`；`<!-- az-sort:v1 -->` 保留 |
| 列头 | 术语 6 列、人名 8 列，与迁移前完全一致 |
| 排序 | 分节键与节内折叠键须与既有实现逐例等价（§2.6 第三条） |
| 行尾 | LF；文件末单换行 |
| 空白 | 不产生尾随空格；表格分隔行形态固定 |

### 4.3 字节 parity

1. 生成器输出与仓库文件**逐字节相等**，比对用 SHA-256。
2. 首次切换的 parity 基准＝迁移前文件（`git show <commit>:zh/shu-yu-biao.md`），不是生成器自身输出。
3. 二次生成幂等：同输入两次输出字节一致。

### 4.4 失败闭合

- 生成失败即失败：不得回退旧文件顶替，不得手补，不得跳过。
- 站点构建与检查器读到缺头或 stale 文件即失败（不静默降级）。

### 4.5 手改检测

- 头缺失、parity 不符、行数不符，三者任一即红。
- 检出口径：`sep termbase check-md --tbx <p> --md <p>`（拟）比对渲染结果与仓库文件；入册 `check_all` 须另立 ADR（§0.3.6）。

## 5 迁移、切换与回退

### 5.1 阶段

| 阶段 | 动作 | 通过判据 | 失败处置 |
| --- | --- | --- | --- |
| M1 抽取 | 两 MD → JSON（Rust，一次性） | 数据行数与源一致；抽检 100 行逐列；`basis`／原文逐字节；`row_id` 唯一 | 归因到解析（表格转义／合并行／空单元格），修抽取器重跑 |
| M2 出 TBX | JSON → TBX（Rust） | §3.6 全过；`conceptEntry` 数＝行数；往返幂等 | 归因到映射缺失，先改 §3 表 |
| M3 渲染 MD | TBX → MD（Rust） | §4.3 字节 parity；二次幂等 | 归因到模板（列宽／空白／排序），修渲染器 |
| M4 清零旧写入器 | 归档只读 + **删除 Python 版 TBX 工具** | 全库检索无脚本直写两 MD；`tools/term_tbx.py` 及其测试已删除且 Rust parity 在先 | 逐个归档；删除前 parity 未过则不得删 |
| M5 读取器迁移 | 继续读生成的 MD → 渐进读 TBX | 检查器与站点输出不变 | 保持读 MD，回退成本为零 |
| M6 切换冻结 | MD 停手改；编辑走 JSON → 重生成链路 | 连续 3 次 parity 绿；ADR 生效 | 回退到 M5 |
| M7 回退演练 | 删 JSON／TBX，由 git 快照恢复 | 两 MD 可回到迁移前字节 | 演练不过不得宣称完成 |

### 5.2 试金石（ADR-0039，≥3，本轮取 9）

| 编号 | 样本 | 覆盖能力 |
| --- | --- | --- |
| G1 | `Ajari`（术语，日文＋中文双 `langSec`） | 多语种、`source_lang` 判定 |
| G2 | 依据列含 `撞形…不合并` 的术语行 | `collision` 提取与回渲染 |
| G3 | 汉字或希腊字母起首的术语键 | `#` 节归属 |
| G4 | `A.J. Ayer`（人名，含籍属与生卒） | 人名字段全量 |
| G5 | 生卒／籍属为 `—` 的人名行 | 空值纪律（§3.5） |
| G6 | 非拉丁起首人名 | `#` 节归属 |
| G7 | 术语 A 节整节 | 节级往返、排序稳定 |
| G8 | 人名 A 节整节 | 节级往返、别名多值 |
| G9 | Rust 与 Python `term_tbx.py` 同一输入对跑 | 字节级 parity（删除 Python 版的前置） |

样本不过即停：先归因、再改协议，不得扩到全量。

### 5.3 旧写入器清零（执行前须全库重盘，不得只信此表）

| 脚本 | 写入对象 | 处置 |
| --- | --- | --- |
| `specs/008-terminology-campaign/bin/bing_wang.py` | 术语 MD＋人名 MD | 归档只读 |
| `specs/008-terminology-campaign/bin/apply_orig_column.py` | 术语 MD | 归档只读；原文列改由 JSON 字段生成 |
| `specs/008-terminology-campaign/bin/fill_person_meta.py` | 人名 MD | 归档只读；籍属/生卒改由 JSON→TBX 生成 |
| `specs/013-person-attribution/bin/apply_person_meta.py` 及 `patch_b*` | 人名 MD | 归档只读 |
| `specs/058-term-full-reextraction/bin/patch_b*_terms.py`、`reg_*.py` | 术语/人名 MD | 归档只读 |
| `tools/term_tbx.py` | 读两 MD、写 TBX | **Rust parity 通过后删除**（含 `tools/tests/test_term_tbx.py`；git 历史为凭）；同步改 `rules/03` 第 3 条的 `--check` 调用为 `sep termbase check`，并移除 `pyproject.toml` 仅供其使用的 `xml` 可选依赖（若无人再用 `defusedxml`） |
| 任何新脚本 | 两 MD | **禁止**；唯一写者为 `sep termbase render` |

### 5.4 读取器

- 过渡期不变：`register_lib.py`、`check_terms.py`、`check_term_concepts.py`、`term_audit.py`、`check_tables_images.py`、`rebuild_dir.py`、站点构建继续读**生成的 MD**。
- 正式期可选：读取器改调 `sep termbase query`（读 TBX），减少一次 MD 解析；须 parity 证明等价后再切。
- 读取器一律只读；发现不一致只报告，修复在 JSON。

### 5.5 回退

1. 任一阶段失败：`git checkout -- zh/shu-yu-biao.md zh/ren-ming-biao.md` 即回到迁移前，链路其余部分未动。
2. JSON／TBX 为新增文件，删除即回退（不影响既有门禁）。
3. 切换后回退：恢复 MD 手改权＋恢复 Python 工具（`git revert` 删除提交），须在 ADR 中写明回退触发条件。

### 5.6 阶段 1.1–1.3 的格式验证临时库（唯一数据库例外）

**定位**：DuckDB 只作**验证仪器**，不作存储、不作查询服务、不替代阶段计算与编排。验证对象是“格式与结构能否无损往返”，判据是哈希与逐字节／逐行比对，不是“库里有没有数据”。

| 阶段 | 验证对象 | 入库表 | 反向重建 | 判据 |
| --- | --- | --- | --- | --- |
| 1.1 目录抓取与四方互转 | `html/_catalog/<snap>-contents.html`、`en/SUMMARY-en.md`、`zh/SUMMARY.md`、`zh/mu-lu-s.md`，及四账 | `catalog_node`／`catalog_alias`／`catalog_cluster`／`catalog_order`／`summary_row`／`mulu_row`／`catalog_skeleton`／`catalog_residual` | 四方逐字节重建 | 四方 SHA-256 全等；G1–G5 与 `check_catalog_network.py --gate` 等价；旧／新两快照各一次 |
| 1.2 HTML 重抓·基线·补丁复核 | `html/<slug>/index.html` 与 `en/<letter>/<slug>.md` 的格式层；补丁与保真计数 | `doc`／`section`／`paragraph`／`link`／`footnote`／`bib`／`math`／`table`／`image`／`entity`／`patch` | 反向渲染 HTML | 与 `baseline/entries.json` 钉存 SHA-256 全等；`check_en_patches --strict` 三判定计数一致；`check_yuanwen_fidelity --gate` I2 问题 0 |
| 1.3 上游同步与建账交割 | 变更清单→任务计划→置空事件的序列化 | `change_event`／`task_plan`／`wipe_event`／`source_audit`／`format_closure` | 重建 `task_plan.json` | 与 `compare.py`／`task_ops.py` 决策一致；二次序列化字节一致；**不写** `tasks/`／`journal/` |

**生命周期（硬规则）**：

1. 库路径固定 `state/tmp/db-verify-<stage>-<run>.duckdb`；`<run>`＝UTC 时间戳＋4 位输入哈希。
2. 通过 → 报告与哈希落 `results/verify-<stage>/` → 立即删除 DB、WAL、临时导出件。
3. 失败 → 保留于 `state/tmp/dbg/<stage>-<run>/` 排错；修复并通过后清理该阶段**全部**中间库（含失败尝试）。
4. 清理验收：`state/tmp` 无 `db-verify-*` 与 `*.wal`；`results/` 无 DB；`git status` 无 DB。未过清理验收不得宣称验证通过。
5. 不触发 `rules/retention.json` 的销毁流程：临时库不是记录，报告、哈希、双跑凭证才是。

**五条禁令**：不入 git；不入 `results/`；不作缓存；不作第二事实源；不供日常查询与阶段编排。

**实现**：`sep verify roundtrip --stage 1.1|1.2|1.3`（Rust）。DuckDB 访问按 068 §0.6 口径：`duckdb` crate 安全 API、`default-features=false`、本地固定版 `libduckdb`、`cargo deny` 硬门；若供应链不过，改 `duckdb` CLI 子进程（仍由 Rust 调用，不写 Python 直连）。

**试金石**（ADR-0039）：G10 为 1.1 最新快照四方往返；G11 为 1.2 `logic-classical`（公式／脚注／书目较全）；G12 为 1.2 `habermas`（长件、补丁多）。三件通过后扩全量；1.3 先做一次空变更与一次单变更。

**边界**：只出验证结论与计划，不动 `html/`／`en/`／`zh/`／`baseline/`／`tasks/`／`journal/`；`clear` 仍由现行工具执行。

## 6 工作包（全链 Rust）

| WP | 内容 | 产出 | 依赖 |
| --- | --- | --- | --- |
| WP-01 | JSON 契约与抽取（M1） | `sep termbase extract`；两份 JSON | 无 |
| WP-02 | TBX 生成、查询与校验（M2） | `sep termbase tbx`／`query`／`check`；两份 TBX | WP-01 |
| WP-03 | MD 渲染与 parity（M3） | `sep termbase render`／`check-md`；两份 MD；删 Python 版 | WP-02；G9 parity |
| WP-04 | 清零与读取器（M4–M5） | 归档记录、读取器迁移说明 | WP-03 |
| WP-05 | 切换、回退与冻结（M6–M7） | ADR、回退演练报告、`results/` | WP-04 |
| WP-06 | 阶段 1.1–1.3 格式验证临时库（§5.6） | `sep verify roundtrip`；`results/verify-<stage>/`；无持久产物 | 无（可与 WP-01–05 并行；供应链依 068 §0.6） |

Rust 实现约束（全部 WP 适用）：

1. 落在既有 `sep-core` crate，`src/termbase/` 新模块与 `main.rs` 子命令；不新建 crate，不新建 bin。
2. `#![forbid(unsafe_code)]`；`Cargo.toml [lints.rust] unsafe_code="forbid"` 已设，保持；CI `clippy -D unsafe_code`。
3. 依赖只增不减必要项：`serde`／`serde_json`／`sha2`／`regex`／`clap` 已在；如需 XML，优先自写确定性 writer（输出受控），避免为写 20 行标签引入重依赖。
4. 输出确定性：固定键序、固定属性序、固定缩进（两空格）、LF、末换行；禁时间戳、禁主机名、禁随机序。
5. 退出码沿用 `sep-core` 契约（0／1／2／3）；`--json` 输统一信封。
6. 测试放 `sep-core` 的 `#[cfg(test)]` 与 `cargo test`；不新增 Python 测试替代 Rust 测试。

任务编号见 `tasks.md`（全部未勾选）。

## 7 标准与证据

| 标准 | 用途 | 状态 |
| --- | --- | --- |
| ISO 30042:2019 | TBX 结构与数据类目 | 现行（第 3 版 CD 已转 DIS，30.99；现行仍为 2019） |
| GB/T 44227-2024 | TBX 采标依据（MOD ISO 30042:2019） | 现行（2025-02-01 实施） |
| ISO 12620-1/-2:2022 | 数据类目与管理 | 现行 |
| GB/T 13725-2019 | 术语资源管理 | 现行 |
| ISO 704:2022／ISO 1087:2019 | 概念与术语原则 | 现行 |
| ISO 10241-1:2011 | 术语条目编制 | 现行 |
| ISO 15489-1:2016／GB/T 26162-2021 | 记录四性（真实性、可靠性、完整性、可用性） | 现行 |
| ISO 13008:2022 | 转换/迁移的规划与验证 | 现行 |
| ISO/IEC 25012:2008 | 数据质量维度（完整性、一致性） | 现行 |

- 标准正文未取得时只引范围与字段语义，不臆造条款号（ADR-0088／0089／0090）。
- 本卡不改 `rules/standards.json`；如需新增登记，另走治理会话。
- 证据留存：抽取报告、TBX 校验输出、parity 哈希、往返幂等记录、`cargo test`／`cargo deny` 输出，一律落 `specs/069-tbx-standardization/results/`。

## 8 风险与处置

| 风险 | 处置 |
| --- | --- |
| TBX 表达力不足 | §3.4 显式列“仅 JSON”，不硬塞、不造壳 |
| 往返丢行／串行 | `row_id`＋计数＋逐列 diff；G7／G8 节级往返先过 |
| Rust 与 Python 输出不一致 | G9 字节级 parity 为删除前置；不一致不得删 Python 版，先归因 |
| Rust 重写引入排序/折叠回归 | 折叠三口径（§2.6）以对账用例固定；整节试金石先过 |
| 新增依赖带来许可证/漏洞面 | `cargo deny` 硬门；能不引依赖就不引（优先自写确定性 writer） |
| 旧写入器未清零 | M4 先做；未清零不得进 M6（否则双主） |
| 手改 MD | 文件头＋parity；检出即红 |
| 生成不确定 | 固定键序/属性序/缩进；二次字节一致 |
| 过渡期读取方不一致 | 读取器继续读 MD；切 TBX 查询须 parity 证明 |
| 把“写了任务书”当实施 | 全任务未勾选；执行须另行批准（ADR-0039） |
| 以“Rust 更严”为由扩大范围 | 本卡只做两登记表＋1.1–1.3 验证；扩域另立卡（§0.5.4） |
| 临时库被当权威或缓存 | 五条禁令；`state/tmp` 与 git 均不得有 DB；清理验收不过不算通过 |
| 临时库未删／失败库滞留 | 通过即删；失败集中 `state/tmp/dbg/<stage>-<run>/`；修复后清理该阶段全部中间库 |
| `duckdb` 依赖供应链不过 | `default-features=false`＋本地固定版 `libduckdb`＋`cargo deny` 硬门；不过则改 CLI 子进程（仍由 Rust 调用） |
| 1.1／1.2 往返字节不等 | 按模板／空白／实体／补丁／转换器／上游不规范／非确定性七类归因；不降判据 |
| 1.3 验证误触写入 | 只出 `task_plan`；`tasks/`／`journal/` 写入仍走 `task_ops.py`；`clear` 由现行工具执行 |

## 9 交付物

| 路径 | 内容 |
| --- | --- |
| `spec.md` | 本任务书（rev 3） |
| `tasks.md` | 可执行任务清单（全部未勾选） |
| `results/` | 本卡不产生；执行时按 M1–M7 建子目录 |
