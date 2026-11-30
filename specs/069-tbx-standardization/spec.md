# 069 — 登记表 TBX 标准化与 Markdown 装配化任务书

- 编号：`specs/069-tbx-standardization`（rev 2 改名；rev 1 路径 `specs/069-duckdb-migration-tasks`，已废）
- 立项日期：2026-11-30；**状态**：任务书 rev 6（批准立项，暂不执行）
- 承办：主会话（ADR-0034 主代理单干）
- 上位：ADR-0086（TBX Core 导出与字段映射）、ADR-0094（TBX 概念库与机器生产治理）、`rules/10-standards-clauses.md` §10.6、`rules/08-intent-first.md`、`sep-core/README.md`（Rust 内核契约）
- 已废上位：`specs/068-duckdb-storage-eval` 的**存储结论**；其 §0.6 依赖口径与“入库—反向重建—哈希判定”思路仅在 §5.6 的临时验证内沿用
- 工具链语言：**Rust**（`sep-core`，`#![forbid(unsafe_code)]`、`clippy -D unsafe_code`、`cargo deny` 硬门）；**不新增 Python**
- 数据库口径：**禁止持久化/权威库**；唯一例外为阶段 1.1–1.3 的五个格式验证临时库（§5.6，验证后删除）
- 本卡只写任务书与契约；**不建库、不迁移、不写回、不改正文、不新增门禁项**

## 0 方向声明（rules/08 §1）

### 0.1 指令链

| 轮次 | 用户指令（原话摘要） | 产出 |
| ---- | ---- | ---- |
| 1 | 2026-11-30：批准 1、2、4、7 到任务书；5 逐项列；3、4、6、10 做往返评估；1.1/1.2/1.3 用数据库方法替代 | rev 1（DuckDB 分域迁移） |
| 2 | 2026-11-30：修订任务书，把翻译流程 1.1/1.2/1.3 用数据库方法代替 | rev 1 增补 |
| 3 | 2026-11-30：修订 069，放弃任何固定的数据库；仅对术语表、人名表的 JSON 产物标准化 TBX XML | rev 2：撤销全部 DB 工作包 |
| 4 | 2026-11-30：应 TBX XML 化的尽量 TBX XML 化；术语、人名的 Markdown 改为装配产物 | rev 2：TBX 覆盖面最大化；两 MD 降为装配产物 |
| 5 | 2026-11-30：能 Rust 的避免使用 Python | rev 3：工具链改 Rust |
| 6 | 2026-11-30（裁定答复）：全链 Rust；“Markdown 不 TBX，并不冲突，TBX 用于查询存储工具链调用”；Python 版 `term_tbx.py` 重写后删除 | rev 3：`sep termbase` 子命令族 |
| 7 | 2026-11-30：不是放弃全部数据库，要保留 1.1–1.3 阶段中用于格式验证的临时 DuckDB 库 | rev 4：禁令收窄为“禁止持久化权威库” |
| 8 | 2026-11-30：**打算废弃术语表人名表有关的 JSON；1.1–1.3 用几个库；补丁、勘误表各自成一个库；如何确保数据库确定性、转换后 HTML SHA-256 一致；数据表如何设计** | rev 5：去 JSON，TBX 为唯一机器载体；五库分域；确定性协议（§5.7）；表设计（附录 A） |
| 9 | 2026-11-30：**新增任务：同步修改有关 CI** | rev 6：§4.6 CI 集成；T046–T050（`rust.yml` 作业、parity 本地档、`format.yml` 排除、红项演练、`ci-workflows.md` 同步） |

### 0.2 目标

1. **TBX 为唯一机器载体**：术语、人名的结构化数据只存在于 `baseline/termbase/terms.tbx`、`persons.tbx`；不再设 JSON 中间层。
2. 两个 Markdown 改为**装配产物**：由 TBX 渲染，禁手改，字节 parity 拦手改与漂移；Markdown 本身不作 TBX。
3. 编辑一律走工具链：`sep termbase add|set|deprecate|rename|render|check|query`，不手改 TBX、不手改 MD。
4. 工具链**全链 Rust**（`sep-core`）；不新增 Python；Python 版 `term_tbx.py` 在字节 parity 通过后删除。
5. 阶段 1.1–1.3 的格式验证用**五个分域临时库**（目录／条目／补丁／勘误／交割），验证后删除、不入库、不作第二事实源；确定性与 HTML 等值由 §5.7 的协议保证。
6. 迁移、切换、回退、验收判据齐备可复算；本卡不执行。

### 0.3 非目标

1. **禁止持久化/权威数据库**：各类数据库（DuckDB 持久库、SQLite、PostgreSQL、MySQL、LMDB 等）一律不作存储、不作事实源；不建被追踪的 `.duckdb`／`.db`／`.sqlite`；不设 schema registry、不设事件日志库。**唯一例外**：§5.6 的五个临时验证库——一次性、验证后删除、不入 git、不作缓存、不作第二事实源。
2. **不设 JSON 层**：不建 `terms.json`／`persons.json`，不做 JSON 与 TBX 的双载体同步；两表数据以 TBX 为唯一载体。
3. 不重开 068 的**迁移**线：不把任何域改为 DB 权威，不做 M01–M18 裁定，不做阶段编排的 DB 替代。
4. 不替换阶段 1.1/1.2/1.3 的现行计算与编排；阶段内只做格式验证，oracle 与权威写入不变。
5. 不改 `zh/` 正文、`en/`、`html/`、`tasks/`、`journal/`、`baseline/` 既有账；执行时只按本卡 WP 新增 TBX 与 Rust 子命令。
6. 不新增或修改 `check_all.py` 的**既有**门禁项；parity 检查器入册须另立 ADR。本卡允许且要求的 CI 改动限于 §4.6（`rust.yml` 增作业、`format.yml` 排除复核、`rules/05/ci-workflows.md` 同步），不含改 `checks.yml` 的矩阵来源。
7. 不新增根级条目（ADR-0023）。
8. **不新增 Python**：不新建 `.py` 工具、不扩写既有 Python 工具业务逻辑；Python 侧只保留既有检查器与 `check_all.py` 编排（只读生成的 MD）。
9. **不保留双实现**：Rust 通过 parity 后删除 `tools/term_tbx.py` 与其测试；不做“长期并存”。
10. **不造空壳**：无定义的术语不编造定义；无生卒／籍属的人名不填占位；缺失即缺失，可计数、可查询。
11. 不把 TBX 反作人读登记册，也不把 MD 版式塞进 TBX；版式由渲染模板固定。

### 0.4 验收判据（本卡）

1. 全文口径一致：无 JSON 层；TBX 为唯一机器载体；数据库仅有五个临时验证库这一例外。
2. §1 单表可读三件产物与五个仪器，无双向写入。
3. TBX 写回契约（§2）、列映射（§3）、MD 模板（§4）齐备；两表全部列有落点，未落 TBX 者逐项列明理由。
4. 五库分域职责、库间不联查规则、生命周期、清理验收齐备（§5.6）。
5. 确定性协议（§5.7）给出可判定条款：引擎设置、导入序、排序、禁函数、表指纹、幂等三轮、库文件字节不作判据。
6. 附录 A 五库表设计含主键、序列表、判定列与指纹口径。
7. `tasks.md` 全部未勾选；`check_all.py` 全绿；`spec_index.py --check` 一致。
8. §4.6 给出 CI 改动清单与“不进 CI”的边界：parity 在 `rust.yml` 就地跑、五库不在 CI 建库、两 MD 排除保留、`ci-workflows.md` 同步。

### 0.5 作废条件

1. 用户裁定恢复持久数据库线 → 本卡废止，重启 068 线。
2. TBX 无法承载某字段且用户拒绝扩展 profile → 该字段退回“仅渲染期计算”，并在 §3.4 登记。
3. `duckdb` crate 与 CLI 子进程两条供应链路径均过不了 `cargo deny` → 停 WP-06，其余工作包不受影响。
4. `sep-core` 需承载网络查询等超出本卡的能力 → 另立卡，不在本卡扩域。

### 0.6 rev 1 撤销清单（审计留痕）

| rev 1 编号 | 原内容 | 处置 | 去向 |
| --- | --- | --- | --- |
| WP-10 | Rust `sep-db` 基础层、duckdb 供应链、事件日志、备份 | **撤销** | 持久库线放弃；Rust 仍用（`sep-core`）；DuckDB 只留 WP-06 |
| WP-01／WP-02 | 术语库／人名表 DB 化 | **撤销**，重写 | 本卡 WP-01／WP-02（TBX 载体） |
| WP-03 | 词条元数据 DB 化 | **退出** | 不立项 |
| WP-04 | 任务/日志 DB 视图 | **退出** | 不立项 |
| WP-05（M01–M18） | 机器生成结果逐项裁定 | **退出** | 不立项 |
| WP-06—WP-09 | E1–E4 独立往返卡 | **撤销独立卡**；方法并入 §5.6 五库 | — |
| WP-11／WP-12／WP-13 | 阶段 1.1/1.2/1.3 的 DB 替代 | **收窄保留**：仅格式验证 | §5.6／WP-06 |
| WP-14 | 两登记表转 DB 装配产物 | **重写** | WP-03／WP-04（TBX 渲染） |

## 1 架构：一源一产物＋五仪器

### 1.1 数据流（单向，禁回流）

```text
zh/shu-yu-biao.md ──M1 一次性抽取（Rust）──> baseline/termbase/terms.tbx
zh/ren-ming-biao.md ─M1 一次性抽取（Rust）─> baseline/termbase/persons.tbx
                                                     │        ▲
                                          M3 渲染（Rust）│        │ 编辑走 sep termbase（唯一写者）
                                                     v        │
                     zh/shu-yu-biao.md ／ zh/ren-ming-biao.md（装配产物）
```

- **TBX 是唯一机器载体**：既是存储件，也是查询件（`sep termbase query` 只读 TBX）。
- **编辑不入 XML 文本编辑器**：一律经 `sep termbase` 子命令，写回时按 §2.3 的确定性序列化重排全文。
- **MD 是终端产物**：只由 TBX 渲染，不参与任何计算，不反写。
- **迁移完成后**：M1 抽取器封存为一次性入口；日常只有“子命令写 TBX → 渲染 MD”。

### 1.2 职责与权威模式

| 对象 | 路径（拟） | 角色 | 格式 | 权威 | 手改 |
| --- | --- | --- | --- | --- | --- |
| 术语 TBX | `baseline/termbase/terms.tbx` | 唯一机器载体（存储＋查询） | TBX-Core XML | **是** | 禁止（走子命令） |
| 人名 TBX | `baseline/termbase/persons.tbx` | 唯一机器载体（存储＋查询） | TBX-Core XML（项目 profile） | **是** | 禁止 |
| 术语表 MD | `zh/shu-yu-biao.md` | 人读装配产物 | Markdown 表格 | 否（生成物） | 禁止 |
| 人名表 MD | `zh/ren-ming-biao.md` | 人读装配产物 | Markdown 表格 | 否（生成物） | 禁止 |
| 概念层 | `baseline/term-concepts.md` | 定义来源（过渡期人编） | Markdown 表格 | **是**（概念行） | 允许，受 `check_term_concepts` 约束 |
| 五库 | `state/tmp/db-verify-<domain>-<run>.duckdb` | 格式验证仪器（§5.6） | DuckDB | 否（临时，验证后删除） | 禁止 |

### 1.3 取舍理由

1. **TBX 作唯一载体**（用户裁定）：一个载体即无同步问题；TBX 的语言标签、条目/描述结构足以承载两表全部列；工具链只解析一种格式。
2. **不设 JSON**（用户裁定）：JSON 与 TBX 双载体必然引入“谁是准”的判定与双向 parity 成本，收益只是 diff 友好；该收益可由“子命令写回 + git diff TBX”部分替代，且 TBX 序列化确定后 diff 噪声可控。
3. **MD 作装配产物**：两表版式（分节、列宽、折叠键、撞形句）是体例产物，不是术语数据；塞进 TBX 只会产生非标准 `descrip` 噪声。
4. **不用持久数据库，但允许一次性验证库**：068 §1 已证持久库不适合本库权威记录（二进制、单写者、不可 diff、不可跨克隆合并、不满足记录四性）。该结论否定“作记录”，不否定“作仪器”：拆表入库→反向重建→哈希判定是有效验证手段，因其一次性、可丢弃，不承担记录职责。
5. **Rust 全链**（用户裁定）：生成链需要字节确定性、严格类型与统一退出码；`sep-core` 已有 clap／serde／serde_json／sha2／regex 与 `#![forbid(unsafe_code)]`。

## 2 TBX 作为真源的写回契约

### 2.1 子命令（唯一写者）

| 子命令 | 作用 | 约束 |
| --- | --- | --- |
| `sep termbase extract` | 一次性：MD → TBX（M1） | 只跑一次；结果与源逐行对账；封存后不再参与日常链路 |
| `sep termbase add` | 新增条目 | 必填：key、原文、译法、依据、日期、owner；缺则拒 |
| `sep termbase set` | 改字段 | 白名单字段；改 `status` 须给理由与日期 |
| `sep termbase deprecate` | 置 `deprecated` | 保留旧行，不删条目 |
| `sep termbase rename` | 改键 | 同步改 `@id` 派生的键摘要，保留 `descrip type="formerKey"` |
| `sep termbase render` | TBX → MD | 只读 TBX；不读其它来源 |
| `sep termbase check` | 结构/必填/枚举/重复/排序/计数 | 退出码 0／1／2／3 |
| `sep termbase query` | 只读查询 | 不建索引；全文解析 |

- 任何子命令写回后必须立即跑 `render` 与 `check`；写回即重排全文（§2.3），不接受局部文本拼接。
- 禁止直接编辑 `.tbx`；CI parity（§4.5）发现与渲染结果不符即红。

### 2.2 标识规则

- `@id` 由键派生：`t-` ＋ `sha256(key)[:16]`（人名 `p-`）；键原文存 `descrip type="key"`。
- 理由：键含汉字、空格、装饰符与变音符，直接做 XML id 会引入转义与排序歧义；哈希 id 稳定、无转义、跨文档可比。
- 改键（rename）时 `@id` 随之改变，旧 id 记入 `descrip type="formerId"`，便于历史对账。

### 2.3 确定性序列化（写回即规范化）

| 项 | 规则 |
| --- | --- |
| 声明与根 | `<?xml version="1.0" encoding="UTF-8"?>`；根 `tbx` 带固定命名空间与 `style="dct" type="TBX-Core"` |
| 缩进 | 两空格；不使用制表符 |
| 元素序 | `tbxHeader` → `text/body`；条目内 `descrip*` → `langSec*`；`descrip` 按固定类型序（见 §3.2／§3.3 表序） |
| 属性序 | 固定：`id`、`type`、`xml:lang`；其余按字典序 |
| 条目序 | 按 `(section, order)`；`section` 序 A–Z 后接 `#` |
| 文本 | 逐字节保留；仅转义 `& < > " '`；不折行、不补空格 |
| 行尾 | LF；文件末单换行；无 BOM |
| 禁项 | 时间戳、生成器版本串、主机名、随机 id、注释 |
| 幂等 | 同一内容写回两次字节一致；`check --idempotent` 复核 |

### 2.4 变更留痕

- 不设事件表：条目自带 `date`／`owner`／`status`；变更账＝git diff + 提交信息。
- 破坏性变更（`deprecate`、`rename`）须在提交信息写明键与理由；`check` 校验 `deprecated` 条目仍保留原行。
- 与 ADR-0076 勘误通道的关系：TBX 承载登记数据，不承载正文勘误；勘误仍在 `baseline/en-errata/`（其验证见 §5.6 勘误库）。

## 3 登记表列 → TBX 映射

### 3.1 两份文档

| 文档 | 命名空间 | type | 承载 | 闸门 |
| --- | --- | --- | --- | --- |
| `terms.tbx` | `urn:iso:std:iso:30042:ed-2` | `TBX-Core`（DCT 风格） | 术语条目 | `sep termbase check --kind terms` |
| `persons.tbx` | 同上 | `TBX-Core`＋项目 person profile | 人名条目 | `sep termbase check --kind persons` |

### 3.2 术语列映射（6 列＋概念层 6 列全覆盖）

| 列 | TBX 位置 | 必需 | 缺失处置 |
| --- | --- | --- | --- |
| 键 | `@id`（`t-`＋摘要）＋`descrip type="key"` | 是 | 空键即错 |
| 原文 | `langSec[@xml:lang=<src>]/termSec/term` | 是 | 语种无据时 `und`，省略 `langSec` 并计数 |
| 译法 | `langSec[@xml:lang="zh-Hans"]/termSec/term` | 是 | 空译法即错 |
| 首现 | `descrip type="firstOccurrence"` | 是 | 原样 |
| 依据 | `descrip type="source"` | 是 | 原样；含撞形句 |
| 裁定日期 | `descrip type="date"` | 是 | 非法日期即错 |
| 定义 | `descrip type="definition"` | 否 | 省略，不填空串 |
| 学科域 | `descrip type="subjectField"` | 否 | 省略 |
| 概念关系 | `descrip type="relatedConcept"` | 否 | 省略 |
| 状态 | `descrip type="status"` | 是 | 枚举 `candidate/current/deprecated` |
| 负责人 | `descrip type="owner"` | 新增行是、存量否 | 存量缺失计 `owner_missing`，不填占位 |
| 语境／语法／交叉引用 | `descrip type="context"/"grammar"/"crossReference"` | 否 | 省略 |
| 撞形记录 | `descrip type="collision"` | 否 | 省略 |
| 分节／序 | `descrip type="section"/"order"` | 是 | 供排序与回渲染 |

### 3.3 人名列映射（8 列全覆盖）

| 列 | TBX 位置 | 必需 | 缺失处置 |
| --- | --- | --- | --- |
| 原文 | `@id`（`p-`＋摘要）＋`langSec[@xml:lang="en"]/termSec/term` | 是 | 空键即错 |
| 别名 | 同 `langSec` 下多条 `termSec/term`＋`descrip type="alias"` 计数 | 否 | 空即省略 |
| 译法 | `langSec[@xml:lang="zh-Hans"]/termSec/term` | 是 | 原样 |
| 籍属 | `descrip type="nationality"` | 否 | `—`→省略 |
| 生卒 | `descrip type="lifespan"`（原样）＋可选 `lifespanFrom"/"lifespanTo` | 否 | 不可解析则只留原样 |
| 首现 | `descrip type="firstOccurrence"` | 是 | 原样 |
| 依据 | `descrip type="source"` | 是 | 原样 |
| 裁定日期 | `descrip type="date"` | 是 | 非法即错 |
| 分节／序 | `descrip type="section"/"order"` | 是 | 排序与回渲染 |
| 固定标记 | `descrip type="entityType">person`、`type="subjectField">人名` | 是 | 缺失即错 |

### 3.4 不入 TBX 的内容

| 内容 | 为何不入 TBX |
| --- | --- |
| 折叠键中间值 | 排序派生量；由渲染器按固定口径计算 |
| 段落行号、文件偏移 | 体例噪声，随渲染变化，不属术语数据 |
| MD 版式（列宽、分隔行、说明块） | 属装配模板，见 §4.2 |
| 库级统计与指纹 | 属验证报告，属 `results/verify-*` |

### 3.5 空值纪律

1. 缺失＝省略元素，不写空串、不写 `—`、不写 `N/A`。
2. `—` 表示“无”，抽取时省略并计数；`依据` 列若为 `—`，计 `basis_missing`，不伪造依据。
3. 校验器须区分“元素缺失”与“元素为空”：后者即错（`empty-descrip`）。
4. `tbxHeader` 写计数摘要（条目数、省略字段数、`owner_missing`、`und-lang`），与正文复算一致。

### 3.6 校验与查询

- 结构：良构、命名空间、`style`／`type`、条目序、`descrip` 类型序。
- 必填与枚举：§3.2／§3.3 标“是”项；`status` 三值；日期 `YYYY-MM-DD`；`section` ∈ A–Z 或 `#`。
- 唯一性：`@id` 全文档唯一、跨文档前缀隔离；`key` 不重复（撞形另记，不合并）。
- 查询：`--key`／`--section`／`--status`／`--field`／`--exists`；只读全文解析，毫秒级，无需索引。
- 退出码：0 成功／1 违例／2 输入缺失／3 数据错误。

### 3.7 与 ADR-0094 的关系（澄清）

ADR-0094 §2 的迁移样本本就“从两表各取 5 行生成 TBX”，`term_tbx.py` 的 `VIEWS` 亦含 `ren-ming`；「人名不产 TBX」系 rev 1 自设约束，非 ADR 规定。本轮以 TBX 作人名唯一载体，属该条的自然延伸，不改 ADR 条文；执行时只在 `rules/05/tools.md`、`rules/10` §10.6 补记“TBX 为存储与查询层，非发布物”。

## 4 Markdown 装配产物契约

### 4.1 文件头

```text
<!-- generated from baseline/termbase/terms.tbx; do not edit -->
```

- 缺头即红；路径须与实际来源一致；`persons` 同理。
- 原“单一事实源”说明段改为“本文件为装配产物，机器载体见 `baseline/termbase/*.tbx`”。

### 4.2 版式（逐项冻结）

| 项 | 要求 |
| --- | --- |
| 标题 | `# 术语表`／`# 人名表` 不变 |
| 说明块 | 保留体例说明（排序、列序、撞形、ADR 引用），仅改载体表述 |
| 分节 | `## A`…`## Z`、`## #`；`<!-- az-sort:v1 -->` 保留 |
| 列头 | 术语 6 列、人名 8 列，与迁移前一致 |
| 排序 | 分节键与节内折叠键按固定口径（与 Python 实现逐例等价，见 §5.2） |
| 行尾 | LF；文件末单换行；无尾随空格 |
| 分隔行 | 形态固定，不随列宽变化 |

### 4.3 字节 parity

1. 生成输出与仓库文件逐字节相等（SHA-256 比对）。
2. 首次切换基准＝迁移前文件（`git show <commit>:zh/shu-yu-biao.md`），不是生成器自身输出。
3. 二次渲染幂等。

### 4.4 失败闭合

生成失败即失败：不回退旧文件、不手补、不跳过；站点与检查器读到缺头或 stale 即失败。

### 4.5 手改检测

头缺失、parity 不符、行数不符，任一即红；`sep termbase check-md` 检出；入 `check_all` 须另立 ADR。

### 4.6 CI 集成（同步改造）

现状（2026-11-30 核实）：

| 工作流 | 机制 | 与本卡的关系 |
| --- | --- | --- |
| `checks.yml` | 矩阵由 `tools/check_all.py --list-gates` 展开；作业只装 Python，无 Rust 二进制 | parity 门禁**不能**进此矩阵（无二进制，且 Python 版已删） |
| `rust.yml` | push 触发；`cargo build --release`／`cargo test`／`clippy -D warnings -D unsafe_code`／`cargo-deny`；上传 `sep` 产物 | 新子命令的测试与 lint 自动覆盖；parity 在此就地跑 |
| `format.yml` | 格式化范围显式排除 `shu-yu-biao.md`、`ren-ming-biao.md` | 两表成为生成物后**保留**排除，注释改为“生成物不参与格式化” |
| `uv-shadow.yml` | uv 锁定环境跑 `check_all --quiet` | 不改；parity 为本地档，不因无二进制而红 |
| `codeql.yml` | 语言自检遇 `*.rs` 自动追加 rust | 不改 |
| `rules/05/ci-workflows.md` | 工作流变更须同步该表 | 本卡改动必须同步 |

规则：

1. **parity 不进 `checks.yml` 矩阵**：该作业无 Rust 二进制，无二进制即无法执行，且不得回退 Python（Python 版将删）。改为在 `rust.yml` 内就地跑。
2. **`rust.yml` 新增 `termbase` 作业**：`cargo test --locked`（覆盖 termbase 模块）；`sep termbase check --kind terms|persons`；`sep termbase check-md`（两表 parity）。TBX 尚未入库时**显式 skip 并输出原因**，不得静默成功。
3. **`check_all` 侧登记为本地档**：parity 检查器以 OPTIONAL（本地）登记，`--list-gates` 不输出，`checks.yml` 矩阵不展开；本地有二进制才跑，入册（进矩阵）须另立 ADR。
4. **`format.yml` 保留两 MD 排除**，并在注释写明“生成物不参与格式化，手改由 parity 拦”；删除排除即视为红。
5. **五库验证不进 CI**：不在 CI 建库、不下载 `libduckdb`、不产生 `state/tmp` 产物；验证在本地/专用会话执行，报告与指纹入 `results/verify-*`。
6. 改 `checks.yml`／`rust.yml`／`format.yml` 任一，须同步 `rules/05/ci-workflows.md` 的作业表（既有纪律）。

## 5 迁移、切换与回退

### 5.1 阶段

| 阶段 | 动作 | 通过判据 | 失败处置 |
| --- | --- | --- | --- |
| M1 抽取 | 两 MD → TBX（一次性） | 数据行数与源一致；抽检 100 行逐列；`依据`／原文逐字节；`key` 唯一 | 归因解析（表格转义／合并行／空单元格），修抽取器重跑 |
| M2 写回与校验 | 子命令可用、序列化确定 | 同内容写回两次字节一致；`check` 全过 | 归因序列化（元素序／属性序／缩进） |
| M3 渲染 MD | TBX → MD | §4.3 字节 parity；二次幂等 | 归因模板（列宽／空白／排序） |
| M4 清零旧写入器 | 归档只读＋删除 Python 版 | 全库无脚本直写两 MD；Python parity 在先 | 未过 parity 不得删 |
| M5 读取器迁移 | 继续读生成的 MD → 渐进查 TBX | 检查器与站点输出不变 | 保持读 MD，回退成本为零 |
| M6 切换冻结 | MD 停手改；编辑走子命令；CI 同步（§4.6） | 连续 3 次 parity 绿；`rust.yml` 的 `termbase` 作业绿；ADR 生效 | 回退到 M5 |
| M7 回退演练 | 删 TBX 由 git 恢复；演练恢复 Python 工具 | 两 MD 回到迁移前字节 | 演练不过不得宣称完成 |

### 5.2 折叠口径（与既有实现逐例等价）

- 三条：`norm_key_quote`（引号折叠，登记册↔正文）、`norm_key`（基础折叠）、`fold_nfd`（节内排序内层）。
- Rust 实现须以现有 Python 实现的正反例集合逐例对账（≥200 例，含全角、装饰符、变音符、希腊／阿拉伯／汉字起首），差异为 0 才可替换。
- 折叠只用于排序键计算，不改写存储文本。

### 5.3 旧写入器清零（执行前须全库重盘）

| 脚本 | 写入对象 | 处置 |
| --- | --- | --- |
| `specs/008-terminology-campaign/bin/bing_wang.py` | 术语 MD＋人名 MD | 归档只读 |
| `specs/008-terminology-campaign/bin/apply_orig_column.py` | 术语 MD | 归档只读 |
| `specs/008-terminology-campaign/bin/fill_person_meta.py` | 人名 MD | 归档只读 |
| `specs/013-person-attribution/bin/apply_person_meta.py` 及 `patch_b*` | 人名 MD | 归档只读 |
| `specs/058-term-full-reextraction/bin/patch_b*_terms.py`、`reg_*.py` | 术语/人名 MD | 归档只读 |
| `tools/term_tbx.py` | 读两 MD、写 TBX | **Rust parity 通过后删除**（含测试）；同时改 `rules/03` 第 3 条调用为 `sep termbase check`，移除 `pyproject.toml` 的 `xml` 可选依赖（若无消费者） |
| 任何新脚本 | 两 MD | 禁止；唯一写者为 `sep termbase render` |

### 5.4 读取器

- 过渡期不变：`register_lib.py`、`check_terms.py`、`check_term_concepts.py`、`term_audit.py`、`check_tables_images.py`、`rebuild_dir.py`、站点构建继续读生成的 MD。
- 正式期可选：改调 `sep termbase query`（读 TBX）；须 parity 证明等价。
- 读取器只读；发现不一致只报告，修复在 TBX。

### 5.5 回退

1. 任一阶段失败：`git checkout -- zh/shu-yu-biao.md zh/ren-ming-biao.md` 回到迁移前。
2. TBX 为新增文件，删除即回退（不影响既有门禁）。
3. 切换后回退：恢复 MD 手改权＋`git revert` 恢复 Python 工具；触发条件写入 ADR。

### 5.6 阶段 1.1–1.3 的五个格式验证临时库

**分域原则**：一域一库，库间不 JOIN、不共享表；需要联查时由 Rust 读两次后内存比对。理由：故障隔离（补丁失配不污染条目往返结论）、判定粒度（每库一套判据与指纹）、清理粒度（失败只留该域中间件）、规模可控（单库可整体复算）。

| 库 | 阶段 | 验证对象 | 主要表 | 判据 |
| --- | --- | --- | --- | --- |
| ① 目录库 `dir` | 1.1 目录抓取与四方互转 | `html/_catalog/<snap>-contents.html`、`en/SUMMARY-en.md`、`zh/SUMMARY.md`、`zh/mu-lu-s.md` 及四账 | `snapshot`／`node`／`alias`／`cluster`／`doc_order`／`summary_row`／`mulu_row`／`skeleton`／`residual`／`drift` | 四方逐字节重建 SHA-256 全等；G1–G5 与 `check_catalog_network --gate` 等价；旧／新两快照各一次 |
| ② 条目库 `entry` | 1.2 HTML 重抓·基线复核 | `html/<slug>/index.html` 与 `en/<letter>/<slug>.md` 的格式层 | `entry`／`section`／`paragraph`／`link`／`footnote`／`bib`／`math`／`tbl`／`image`／`entity`／`skeleton` | 反向渲染 HTML 与 `entries.json` 钉存 SHA-256 全等；I2 问题 0 |
| ③ 补丁库 `patch` | 1.2 补丁复核 | `baseline/en-patches/`、`baseline/en-template/assembly-patches/` | `patch_set`／`patch`／`patch_hit`／`patch_index` | 三判定（valid／fixed／mismatch）计数与 `check_en_patches --strict` 一致；命中数硬校验；INDEX 序列一致 |
| ④ 勘误库 `errata` | 1.2–1.3 跨阶段 | `baseline/en-errata/en-errata.md`、`divergences.json` | `errata_row`／`divergence`／`tombstone`／`errata_link` | 113 tombstone 全等；errata 行级全等；JSON 确定性序列化全等 |
| ⑤ 交割库 `settle` | 1.3 上游同步与建账交割 | `compare.py` 变更清单→`task_ops` 决策→置空事件 | `change_event`／`task_plan`／`wipe_event`／`source_audit`／`format_closure` | 决策与现行工具一致；`task_plan` 二次序列化字节一致；**不写** `tasks/`／`journal/` |

**生命周期（硬规则）**：

1. 路径 `state/tmp/db-verify-<domain>-<run>.duckdb`；`<domain>` ∈ `dir|entry|patch|errata|settle`；`<run>`＝UTC 时间戳＋4 位输入哈希。
2. 通过 → 报告与指纹落 `results/verify-<domain>/` → 立即删除 DB、WAL、临时导出件。
3. 失败 → 留 `state/tmp/dbg/<domain>-<run>/` 排错；修复并通过后清理该域全部中间库（含失败尝试）。
4. 清理验收：`state/tmp` 无 `db-verify-*` 与 `*.wal`；`results/` 无 DB；`git status` 无 DB。未过清理验收不得宣称验证通过。
5. 不触发 `rules/retention.json` 销毁流程：临时库不是记录，报告、指纹、双跑凭证才是记录。

**五条禁令**：不入 git；不入 `results/`；不作缓存；不作第二事实源；不供日常查询与阶段编排。

**实现**：`sep verify roundtrip --domain dir|entry|patch|errata|settle`（Rust）。DuckDB 访问按 068 §0.6 口径（`duckdb` crate 安全 API、`default-features=false`、本地固定版 `libduckdb`、`cargo deny` 硬门）；不过则改 CLI 子进程，仍由 Rust 调用。

**边界**：只出验证结论与计划，不动 `html/`／`en/`／`zh/`／`baseline/`／`tasks/`／`journal/`；`clear` 仍由现行工具执行。

### 5.7 确定性与 HTML 等值协议

#### 5.7.1 判定对象：逻辑确定性，不是库文件字节

- **不作判据**：`.duckdb` 文件本身的 SHA-256（DuckDB 文件含存储版本、块布局、统计信息，跨次生成不稳定）。
- **判据一（逻辑指纹）**：每表 `row_count` ＋ `sha256(Σ sha256(canonical_row))`，`canonical_row` 采用长度前缀编码（`len:bytes` 串联），字段序固定。
- **判据二（重建字节）**：由库重建的 HTML／MD／JSON 与钉存 SHA-256 全等；重建两次字节一致。
- **判据三（幂等）**：同输入导入三次，三次指纹相同；重建三次，三次字节相同。

#### 5.7.2 库内确定性条款

| 项 | 条款 |
| --- | --- |
| 引擎 | DuckDB 2.0.1；记录 `storage_version`；`SELECT version()` 入报告 |
| 并发 | `SET threads=1`；`SET preserve_insertion_order=true` |
| 导入序 | 文件路径字典序 → 文件内行号；每表带显式 `ord` 列 |
| 排序 | 一律 `COLLATE BINARY`（UTF-8 字节序）；禁 ICU collation；折叠键由 Rust 预算后入库为 `sort_key` |
| 禁函数 | `now()`／`current_date`／`random()`／`uuid()`；时间取输入值，日志时间只在报告层出现 |
| 空值 | 导入时空串与 `NULL` 分列处理，规则固定；查询显式 `NULLS FIRST/LAST` |
| 数值 | 计数用 `BIGINT`；一切标识、键、日期用 `TEXT`（不转数值，避免前导零与全角问题） |
| 查询序 | 任何导出查询必须带全序 `ORDER BY`（含 tie-breaker 的 `ord` 或 `@id`） |
| 集合遍历 | Rust 侧用 `BTreeMap`／有序 `Vec`；禁 `HashMap` 直接迭代产出文本 |

#### 5.7.3 HTML 等值链（`entry` 库）

1. **三层分离入库**：`skeleton`（模板／头尾／letter 骨架）、`structure`（节／段／内联标记／空行）、`literal`（文字、实体、属性值）。
2. **重建顺序固定**：skeleton → structure → literal → 实体还原（`entity` 表，HTML4 命名实体优先、十进制兜底）→ 补丁应用（按 `patch_index` 的序，逐条校验命中数）→ 行尾规范化（LF、末换行）。
3. **只读库**：渲染器不读 `html/`、不读 `en/`、不读 `baseline/entries.json`（该文件只用于比对，不参与生成）。
4. **比对**：逐件 `sha256(rendered) == entries.json.files[].sha256`；1,873 件全等，或每件有归因。
5. **失败七类**：F1 模板／骨架；F2 空白／换行；F3 实体编码；F4 补丁未命中；F5 转换器缺陷；F6 上游不规范；F7 非确定性。逐件必须归入一类，不得静默跳过。
6. **不可达处置**：出“最小不可复现层”报告（列出具体字节差异位置与覆盖面），不降判据、不改钉存哈希。
7. **补丁与勘误不混库**：补丁命中在 `patch` 库判定，勘误行级在 `errata` 库判定；`entry` 库只接受“补丁已判定有效”的结果作为输入，不自行重判。

#### 5.7.4 试金石（ADR-0039，13 件）

| 编号 | 样本 | 覆盖 |
| --- | --- | --- |
| G1 | `Ajari`（日／中双 `langSec`） | 多语种 |
| G2 | 依据列含 `撞形…不合并` 的术语行 | 撞形句 |
| G3 | 汉字或希腊字母起首术语键 | `#` 节 |
| G4 | `A.J. Ayer` | 人名字段全量 |
| G5 | 生卒／籍属为 `—` 的人名行 | 空值纪律 |
| G6 | 非拉丁起首人名 | `#` 节 |
| G7 | 术语 A 节整节 | 节级往返 |
| G8 | 人名 A 节整节 | 节级往返（别名多值） |
| G9 | Rust 与 Python `term_tbx.py` 同输入对跑 | 字节 parity（删 Python 前） |
| G10 | 1.1 最新快照四方 | 目录库往返 |
| G11 | 1.2 `logic-classical` | 公式／脚注／书目 |
| G12 | 1.2 `habermas` | 长件、补丁多 |
| G13 | 1.2 单件补丁池＋勘误账 | 补丁库／勘误库分域判定 |

样本不过即停：先归因，再改协议，不得扩全量。

## 6 工作包

| WP | 内容 | 产出 | 依赖 |
| --- | --- | --- | --- |
| WP-01 | TBX 唯一载体与一次性抽取（M1） | `sep termbase extract`；两份 TBX | 无 |
| WP-02 | 写回、查询与校验（M2） | `add/set/deprecate/rename/query/check` | WP-01 |
| WP-03 | MD 渲染与 parity（M3）；删 Python 版 | `render`／`check-md`；两份 MD | WP-02；G9 |
| WP-04 | 写入器清零与读取器（M4–M5） | 归档记录、迁移说明 | WP-03 |
| WP-05 | 切换、回退与冻结（M6–M7）＋CI 同步（§4.6） | ADR、演练报告、CI 作业与 `ci-workflows.md` 同步 | WP-04 |
| WP-06 | 五库格式验证（§5.6／§5.7） | `sep verify roundtrip`；`results/verify-*` | 无（可与前五包并行） |

Rust 约束：落 `sep-core`；零 unsafe；`cargo deny` 硬门；输出确定性（§2.3／§5.7）；退出码 0／1／2／3；测试用 `cargo test`，不新增 Python 测试。

## 7 标准与证据

| 标准 | 用途 |
| --- | --- |
| ISO 30042:2019／GB/T 44227-2024（MOD） | TBX 结构与数据类目 |
| ISO 12620-1/-2:2022／GB/T 13725-2019 | 数据类目与术语资源管理 |
| ISO 704:2022／ISO 1087:2019／ISO 10241-1:2011 | 概念与术语条目编制 |
| ISO 15489-1:2016／GB/T 26162-2021 | 记录四性（临时库不作记录的依据） |
| ISO 13008:2022 | 转换/迁移的规划与验证 |
| ISO/IEC 25012:2008 | 数据质量（完整性、一致性） |

- 正文未取得时只引范围与字段语义，不臆造条款号（ADR-0088／0089／0090）。
- 不改 `rules/standards.json`；新增登记另走治理会话。
- 证据落 `results/`：抽取对账、TBX 校验、parity 哈希、五次验证报告与指纹、`cargo test`／`cargo deny` 输出。

## 8 风险与处置

| 风险 | 处置 |
| --- | --- |
| TBX 表达力不足 | §3.4 显式列“不入 TBX”，不硬塞、不造壳 |
| 手改 TBX 破坏序列化 | 写回即重排；`check --idempotent`；CI parity 红 |
| 折叠口径漂移 | §5.2 逐例对账 ≥200 例，差异 0 才替换 |
| Rust 与 Python 输出不一致 | G9 字节 parity 为删除前置；不一致不删 Python 版 |
| 五库混用导致判定串味 | 一域一库、库间不 JOIN；需要联查走内存比对 |
| 库文件哈希被误当判据 | §5.7.1 明示：判据是逻辑指纹与重建字节；库文件字节不作判据 |
| HTML 重建不可达 | F1–F7 归因＋最小不可复现层报告，不降判据 |
| 临时库未删／滞留 | 通过即删；失败集中 `dbg/<domain>-<run>/`；清理验收不过不算通过 |
| `duckdb` 供应链不过 | `default-features=false`＋本地 `libduckdb`＋`cargo deny`；不过改 CLI 子进程 |
| 无 JSON 导致 diff 噪声 | 序列化确定后 diff 可控；变更看 `key` 与 `descrip` 行 |
| CI 无 Rust 二进制，parity 无处跑 | 不进 `checks.yml` 矩阵；在 `rust.yml` 就地跑；`check_all` 侧登记为本地档（§4.6） |
| 未执行阶段 CI 误红 | TBX 不存在时显式 skip 并输出原因；不静默成功、不误判绿 |
| 格式化器改写生成物 | `format.yml` 保留两 MD 排除；注释写明生成物不参与格式化 |
| 五库验证被塞进 CI | 明令不进 CI：不建库、不引 `libduckdb`、不产 `state/tmp`（§4.6.5） |
| 把任务书当实施 | 全任务未勾选；执行另行批准 |

## 9 交付物

`spec.md`（本任务书）、`tasks.md`（未勾选清单）、`results/`（执行时按 M1–M7 与五次验证建子目录）。

## 附录 A 五库表设计（草案）

> 通用列：`ord BIGINT`（导入序，主排序键）、`src TEXT`（来源路径）、`line_no INTEGER`（源行号）。所有表无代理自增键（避免随机性），主键用业务列组合。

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

判据：由 `node`／`alias`／`cluster`／`skeleton`／`residual` 重建 `contents.html`，与 `snapshot.sha256` 全等；`summary_row` 重建两份 SUMMARY；`mulu_row` 重建 `mu-lu-s.md`。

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

判据：重建 HTML 逐件 `sha256 == entry.sha256_pinned`；见 §5.7.3。

### A.3 补丁库 `patch`

```sql
patch_set(set_id TEXT PK, kind TEXT, root TEXT, index_sha256 TEXT)
patch(patch_id TEXT PK, set_id TEXT, ord BIGINT, target_slug TEXT, r TEXT, len INT,
      sha_before TEXT, after_text TEXT, expect_hits INT, admission TEXT)
patch_hit(patch_id TEXT, target_slug TEXT, hit_count INT, status TEXT,
          PRIMARY KEY(patch_id, target_slug))
patch_index(set_id TEXT, ord BIGINT, patch_id TEXT, path TEXT, PRIMARY KEY(set_id, ord))
```

判据：`status` 三值计数与 `check_en_patches --strict` 一致；`hit_count == expect_hits`；`admission` ∈ 准入谓词枚举。

### A.4 勘误库 `errata`

```sql
errata_row(line_no INTEGER PK, ord BIGINT, section TEXT, kind TEXT, text TEXT, anchor TEXT, patch_ref TEXT)
divergence(slug TEXT PK, kind TEXT, en_sha TEXT, html_sha TEXT, status TEXT, ord BIGINT)
tombstone(slug TEXT PK, reason TEXT, date TEXT, commit TEXT, ord BIGINT)
errata_link(line_no INTEGER, slug TEXT, note_id TEXT, PRIMARY KEY(line_no, slug, note_id))
```

判据：tombstone 113 条全等；`errata_row` 行级哈希全等；`divergence` 确定性序列化全等。

### A.5 交割库 `settle`

```sql
change_event(ord BIGINT PK, slug TEXT, old_sha TEXT, new_sha TEXT, class TEXT, detected_at TEXT, evidence TEXT)
task_plan(ord BIGINT PK, slug TEXT, action TEXT, reason TEXT, evidence TEXT, plan_hash TEXT)
wipe_event(ord BIGINT PK, slug TEXT, at TEXT, actor TEXT, old_sha TEXT, gate_ok INT)
source_audit(ord BIGINT PK, slug TEXT, tool TEXT, issue_count INT, detail TEXT)
format_closure(ord BIGINT PK, slug TEXT, check TEXT, issue_count INT, detail TEXT)
```

判据：`task_plan.action` 与 `compare.py`／`task_ops.py` 决策逐条一致；`task_plan` 二次导出字节一致；库内不存在对 `tasks/`／`journal/` 的写入路径。
