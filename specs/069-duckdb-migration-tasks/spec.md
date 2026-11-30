# 069 — DuckDB 分域迁移任务书（1/2/4/7 立项；5 逐项；3/4/6/10 往返评估）

- 编号：`specs/069-duckdb-migration-tasks`；立项日期：2026-11-30；**状态**：任务书（批准立项，暂不执行）
- 承办：主会话（ADR-0034 主代理单干）
- 上位：`specs/068-duckdb-storage-eval`（评估报告与结论）、`rules/08-intent-first.md`、ADR-0039（试金石）、ADR-0042（标准筛查）、ADR-0034（禁子代理）
- 用户裁定（2026-11-30）：“批准1、2、4、7到任务书和specs，暂不执行。对于5，分别列出。对于3、4、6、10：评估思路把：1、 en markdown 数据/结构分别根据转换脚本存入duckdb 数据库，再反向导出 HTML，若 sha256一致，实现了可重复构建，则证明转换的一致性。2，相同思路到目录的四方互转”
- 本卡只写任务书与评估协议；**不建库、不迁移、不写回、不改任何事实源、不新增门禁**。

## 0 方向声明

### 0.1 编号映射与批准状态

| 编号 | 域 | 本轮状态 | 落点 |
| --- | --- | --- | --- |
| 1 | 术语库 | **批准立项，暂不执行** | WP-01 |
| 2 | 人名表 | **批准立项，暂不执行** | WP-02 |
| 3 | 目录/SUMMARY/mu-lu-s | **仅批准评估方法，不批准迁移** | WP-07（E2） |
| 4 | 词条元数据 | **批准立项＋评估方法**（迁移以 E1 通过为前提） | WP-03＋WP-06（E1） |
| 5 | 机器生成结果 | **逐项列出，待逐项裁定；本卡不批准迁移** | §2 清单 M01–M18 |
| 6 | 勘误/分歧账 | **仅批准评估方法，不批准迁移** | WP-08（E3） |
| 7 | 任务/日志 | **批准立项，暂不执行**；权威仍为文件/NDJSON | WP-04 |
| 8 | 规则/标准登记 | 不立项 | 维持 068 结论：文件权威、就地查询 |
| 9 | 散文译文 | 不立项 | 维持文件权威；DB 仅派生索引 |
| 10 | 原始 HTML/资产/PDF | **仅批准评估方法，不批准迁移** | WP-09（E4） |
| 11 | 搜索索引 | 不立项 | 维持仅派生 |
| 12 | 缓存/秘密 | 不立项 | 不入库 |

### 0.2 目标

1. 把 1、2、4、7 写成可执行工作包：范围、权威模式、输入输出、表结构、依赖、验收、回退俱全。
2. 把 5 的机器生成结果逐项列出：路径、文件数、体量、记录量、目标表、建议权威形态、优先级、待裁状态。
3. 把 3、4、6、10 的往返评估写成可执行协议：基线、管线、SHA-256 比对、试金石、失败分类、验收。
4. 所有任务保持未勾选；执行须用户另行批准。

### 0.3 非目标

1. 不执行任何迁移、建库、建表、导数据、写 `state/` 或 `specs/*/results`。
2. 不修改 `zh/`、`en/`、`html/`、`baseline/`、`tasks/`、`journal/`、`rules/` 的任何内容。
3. 不新增或修改 `check_all.py` 门禁、CI 工作流、站点构建。
4. 不把 DuckDB 定为全项目唯一权威源；各域的权威模式按 WP 逐项决定。
5. 不启动术语库 TBX 迁移、不冻结 TBX profile、不写 Rust `sep-db` 生产代码。
6. 不改 `rules/standards.json`；新增标准登记仍走治理会话。

### 0.4 任务书验收判据

1. 1、2、4、7 四个 WP 均有范围、权威模式、输入输出、表、依赖、验收、回退。
2. 5 的每个数据集单独一行，路径/文件数/体量/记录量/目标表/建议/优先级/待裁状态齐全。
3. 3、4、6、10 的 E1–E4 均有基线、管线、SHA-256 比对、试金石、失败分类、验收、回退。
4. `tasks.md` 全部为未勾选状态；无任何执行产物。
5. `check_all.py` 仍全绿；本卡只新增文档，不改变任何门禁结果。

### 0.5 试金石纪律（ADR-0039）

- E1/E2 均先做 3 件试金石，样本通过才允许全量；样本不过即停，先归因再改协议。
- E3/E4 先做 3 件样本；E4 只验证字节保真，不构成采用建议。
- 任何“已一致”自报必须附独立复算：SHA-256、行数、差异分类，不以流程走完代替验收。

## 1 批准立项的工作包（1、2、4、7）

### WP-01 术语库（编号 1）

- **目标**：把术语库升级为概念导向的权威数据库；Markdown 与 TBX 均为生成视图。
- **权威模式**：**DB 权威**（当前状态）＋`term_event` 只追加历史；`.duckdb` 不入 git，事件日志入 git 或使用 DB 服务器。
- **输入**：`zh/shu-yu-biao.md`（9,244 行）、`baseline/term-concepts.md`、`baseline/termbase-sample.tbx`、撞形记录、裁定凭证。
- **输出**：`concept`、`designation`、`equivalent`、`term_source`、`term_collision`、`term_event` 表；TBX 导出；Markdown 只读渲染。
- **表要点**：
  - `concept(concept_id PK, subject_field, definition, status, created_at)`
  - `designation(designation_id PK, concept_id FK, lang, text, term_type, status)`
  - `equivalent(concept_id, lang, designation_id, authority, evidence, decided_at)`
  - `term_source(source_id PK, source_type, citation, url, checked_at)`
  - `term_event(seq PK, at, actor, action, payload_json, prev_hash, hash)`
- **依赖**：WP-10 基础层（Rust 访问、schema registry、事件日志、备份）；TBX profile 冻结；治理 ADR。
- **验收**：9,244 行逐条对账；概念/术语唯一性；TBX→DB→TBX 语义等价；Markdown 与 DB 一致；零 `unsafe`；`cargo deny` 全过；多机重放可用。
- **回退**：保留 Markdown 快照与 TBX 导出；删除 DB 可回退到文件态。
- **执行状态**：未执行。

### WP-02 人名表（编号 2）

- **目标**：建立独立 person schema，先作派生索引；是否升为权威另裁。
- **权威模式**：**文件权威（暂定）**；DB 为派生/查询层。
- **输入**：`zh/ren-ming-biao.md`（4,978 行）、`baseline/entries.json` 作者、术语表首现字段。
- **输出**：`person`、`person_name`（别名）、`person_attribution`（籍属/生卒/依据）、`person_event`（若升权威）。
- **表要点**：`person(person_id PK, canonical_name, nationality, lifespan, first_seen, basis, decision_date)`；`person_name(person_id, lang, name, name_type)`。
- **依赖**：WP-10；人名不是 TBX，禁止塞入 TBX。
- **验收**：4,978 行对账；别名/生卒/籍属无冲突；与 entries 作者联查；Markdown 生成一致。
- **回退**：Markdown 仍是权威，删除 DB 即回退。
- **执行状态**：未执行。

### WP-03 词条元数据（编号 4）

- **目标**：把 `entries.json`、`catalog.json`、`mulu-map.json` 的元数据规范化为 DuckDB 表；权威模式在 E1/E2 通过后决定。
- **权威模式**：**派生优先**；若 E1/E2 证明可重复构建，再评估“DB 权威＋确定性 JSON 导出”。
- **输入**：`baseline/entries.json`（1,873 词条/2,671 作者/13,414 归档事件/4,960 文件）、`catalog.json`（1,873/652/187）、`mulu-map.json`（1,883 行）。
- **输出**：`entry`、`entry_author`、`archive_event`、`entry_file`、`yuanwen`、`catalog_item`、`catalog_alias`、`catalog_cluster`、`mulu_row`。
- **依赖**：WP-06（E1）、WP-07（E2）通过；WP-10。
- **验收**：行数与 068 试点一致；版本钉/哈希可查；stale 视图；与 tasks/journal/term 联查；JSON 导出可重放。
- **回退**：JSON 仍是权威时删除 DB；若升权威，保留确定性 JSON 导出与快照。
- **执行状态**：未执行。

### WP-04 任务/日志（编号 7）

- **目标**：任务/日志仍以文件/NDJSON 为权威；DuckDB 只做物化视图与跨域查询。
- **权威模式**：**文件/NDJSON 权威**；DB 派生；禁止 DB-only。
- **输入**：`tasks/**/*.json`（1,875 任务/905 步/1 todo）、`journal/**/*.ndjson`（281 事件/84 非空）。
- **输出**：`task`、`task_step`、`task_todo`、`task_blocker`、`journal_event`；视图 `v_progress`、`v_saturation`、`v_stale_pin`。
- **依赖**：WP-03 的 entry 表；WP-10。
- **验收**：任务/事件行数对账；11 个强制集饱和、12 done（11 有 journal＋1 例行）与现行口径一致；视图不写回；NDJSON 只追加不变。
- **回退**：删除 DB 视图即回退；文件从未改变。
- **执行状态**：未执行。

## 2 机器生成结果逐项清单（编号 5，待逐项裁定）

本节只列清单，**不批准迁移**。每项须单独裁定“权威 DB／DB 派生／只读 Parquet 快照／保留文件”。

| ID | 路径/Glob | 文件 | 体量 | 记录量 | 目标表 | 建议形态 | 优先级 | 状态 |
| --- | --- | ---: | ---: | --- | --- | --- | --- | --- |
| M01 | `specs/008.../queries/termonline-all/` | 24,104 | 347.0 MB | 24,104 查询（命中在 term_hit） | `term_query`、`term_hit` | DB/Parquet | P0 | 待裁 |
| M02 | `specs/008.../queries/termonline-standard/` | 1,198 | 15.4 MB | 1,198 查询 | 同上 | DB/Parquet | P0 | 待裁 |
| M03 | `specs/008.../queries/youdao-aux/` | 288 | 14.5 MB | 288 查询 | 同上 | DB/Parquet | P1 | 待裁 |
| M04 | `specs/008.../queries/web-authority/` | 160 | 0.1 MB | 160 查询 | 同上 | DB/Parquet | P2 | 待裁 |
| M05 | `specs/008.../harvest-cache/` | 2,422 | 436 MB | 2,422 counts 映射 | `harvest_count` | DB/Parquet | P1 | 待裁 |
| M06 | `specs/008/results/audit-*.json` | 18 | 44.7 MB | 逐日审计结果 | `term_audit` | DB/Parquet | P1 | 待裁 |
| M07 | `baseline/en-template/assembly-patches/` | 1,874 | 1.2 GB | 332,483 补丁 | `assembly_summary`、`assembly_patch` | DB/Parquet | P0 | 待裁 |
| M08 | `baseline/en-template/article-ledger.json` | 1 | 33 MB | 1,873 词条/41,584 节/23,297 链接 | `article_entry`、`article_section`、`article_link` | DB/Parquet | P0 | 待裁 |
| M09 | `baseline/en-template/page-layout.json` | 1 | 1.4 MB | 1,873 词条版式 | `page_layout` | DB | P1 | 待裁 |
| M10 | `specs/009-normalization-review/` | 1,883 | 13.4 MB | 归一性复核结果 | `normalization_result` | DB | P1 | 待裁 |
| M11 | `specs/007-review-campaign/` | 243 | 3.5 MB | 审阅结果 | `review_result` | DB | P2 | 待裁 |
| M12 | `specs/021-math-formula-audit/results/*.jsonl` | 24 | 68.6 MB | 公式审计明细 | `formula_result` | Parquet/DB | P1 | 待裁 |
| M13 | `specs/058-term-full-reextraction/results/**/*.tsv` | 106 | 24.0 MB | A–Z 术语总表 | `term_az` | DB | P1 | 待裁 |
| M14 | `specs/062-phase12-recheck/results/entries-before.json` | 1 | 4.7 MB | 重抓前快照 | `entry_snapshot` | DB | P1 | 待裁 |
| M15 | `specs/064-flow-spec-audit/results/**/*.json` | 81 | 0.2 MB | 流程审计结果 | `taskfile_audit` | DB | P2 | 待裁 |
| M16 | `specs/**/*.jsonl`（除 M12） | 38 | 12.1 MB | 各线明细 | 按数据集 | Parquet/DB | P2 | 待裁 |
| M17 | `specs/**/*.tsv`（除 M13） | 121 | 4.1 MB | 各线台账 | 按数据集 | DB | P2 | 待裁 |
| M18 | `specs/**/*.csv` | 1 | 0.6 MB | 单表 | 按数据集 | DB | P3 | 待裁 |

注：

1. M01–M04 合计 25,750 查询、377 MB；068 试点已全量入库并得到 1,165,664 命中。
2. M07＋M08 是本清单体量最大的两项；068 试点已入库，导出 224 MB Parquet。
3. M05、M10、M13 未在 068 试点中入库，列为候选。
4. M16–M18 只给汇总；逐文件清单在实施时按目录展开，禁止“一揽子批准”。
5. `tasks/manifests/` 104 个 manifest 不在此清单；归 WP-04（任务/日志）的输入。
6. 每项裁定时须回答：是否证据（留存）、是否可重建、是否需要逐字节保全、是否多机写。

## 3 往返评估工作包（3、4、6、10）

### WP-06（E1）en Markdown ↔ HTML 往返

**对象**：`html/<slug>/index.html`（钉存字节）、`en/<letter>/<slug>.md`、`baseline/en-patches/`、`baseline/en-template/assembly-patches/`、`baseline/en-template/skeleton/`、`baseline/entries.json` 的 `files[].sha256`。

**假设**：若 HTML → en Markdown → DuckDB（数据/结构分离）→ 反向渲染 HTML 的 SHA-256 与钉存 HTML 全等，则转换链在该件上可重复构建，转换一致性得证。

**管线**：

1. 读 `baseline/entries.json` 取该件 `files[].sha256`、字节数、路径；确认 `html/` 未被改动（ADR-0062）。
2. HTML → en Markdown：复用 `tools/yuanwen.py` 的转换逻辑（或既有 `en/` 镜像）；记录转换器提交号/版本。
3. en Markdown → DuckDB：按“数据/结构分离”建表：
   - `doc`（slug、标题、作者、pubinfo、模板指纹）
   - `section`（层级、标题、id、序）
   - `paragraph`（节内序、文本、类型）
   - `link`（文本、href、nth、lead）
   - `footnote`（编号、定义、引用点）
   - `bib`（分组、条目、序）
   - `math`（定界符、TeX、显示/行内）
   - `table`（行列、属性）
   - `image`（src、alt、尺寸）
   - `entity`（HTML 实体映射）
   - `patch`（格式补丁：r/len/sha/after）
4. DuckDB → HTML：新增确定性渲染器（Rust 优先；命名为 `sep-db render` 或独立 crate），按模板/骨架/补丁重建 HTML；渲染器不得读 `html/` 作为答案，只读 DB 与模板契约。
5. 比对：渲染结果 SHA-256 vs `baseline/entries.json` 钉存 SHA-256；全等即通过。

**试金石**（先 3 件，ADR-0039）：

| 样本 | 选取理由 |
| --- | --- |
| `abduction` | 短件、结构简单、补丁少 |
| `logic-classical` | 公式/脚注/书目较全 |
| `habermas` | 长件、补丁多、结构复杂 |

**失败分类**（每件必须归入一类，不得静默跳过）：

| 类 | 含义 | 处置 |
| --- | --- | --- |
| F1 模板/骨架 | 头尾模板、letter 骨架、空行 | 入模板账，渲染器补齐 |
| F2 空白/换行 | 行尾、空行、缩进 | 入格式补丁或渲染规则 |
| F3 实体编码 | HTML4 命名实体/十进制兜底 | 入 `entity` 表，纯函数 |
| F4 补丁未命中 | `assembly-patches`/`en-patches` 未应用或 sha 不符 | 修渲染器/补丁顺序，不改补丁内容 |
| F5 转换器缺陷 | en Markdown 丢结构/文字 | 回 `tools/yuanwen.py` 修，重跑 |
| F6 上游不规范 | 未闭合标签、内联标记等 | 入 `catalog-residual` 类残差账，人审登记 |
| F7 非确定性 | MathJax/随机 id/时间戳 | 固定种子/规范化，或声明不可复现层 |

**验收**：

1. 3 件试金石 SHA-256 全等；任一不等先归因，不得扩到全量。
2. 全量 1,873 件逐件 SHA-256 比对；全等，或每件有 F1–F7 归因与登记。
3. 同一提交二次渲染，输出字节一致（幂等）。
4. 不修改 `html/`、`en/`；渲染器只写 `state/` 临时目录。
5. 若全量字节全等不可达，提交“最小不可复现层”报告，再决定是否接受规范化哈希；不得直接降低判据。

**适用**：编号 4（词条元数据迁移以 E1 通过为前提）；编号 10（HTML 字节保真）。

### WP-07（E2）目录四方互转

**四方**（与 specs/054/062 一致）：

1. `html/_catalog/<snapshot>-contents.html`（上游钉存）
2. `en/SUMMARY-en.md`
3. `zh/SUMMARY.md`
4. `zh/mu-lu-s.md`

**支撑账**：`baseline/catalog.json`、`baseline/catalog-skeleton.json`、`baseline/catalog-residual.json`、`baseline/mulu-map.json`。

**管线**：

1. 取最新钉存快照与旧快照各一；记录 SHA-256。
2. 把四方与四账解析为 DuckDB 表：`catalog_node`、`catalog_alias`、`catalog_cluster`、`catalog_order`、`summary_row`、`mulu_row`、`catalog_skeleton`、`catalog_residual`。
3. 由 DB 重新生成四方：contents.html（逐字节）、en/SUMMARY-en.md、zh/SUMMARY.md、zh/mu-lu-s.md（逐字节/逐行）。
4. 比对 SHA-256：HTML/MD 用字节哈希；JSON 用确定性序列化后哈希；同时复跑既有 `tools/check_catalog_network.py --gate` 的 G1–G5。
5. 两个时点各做一次，验证“变动跟随”：旧快照用旧账，新快照用新账，各自全等。

**验收**：

1. G1–G5 与现有门禁结果一致（不是另造一套判据）。
2. 四方字节全等；JSON 账确定性序列化全等。
3. 旧/新两时点均通过，证明账差＝上游变动、装配各自全等。
4. 任一不等，按 F1–F7 同类分类；禁止手改 `en/_catalog/` 或 `zh/SUMMARY.md`。
5. 不改变 specs/054 的 oracle 只读地位。

**适用**：编号 3（目录/SUMMARY/mu-lu-s）。

### WP-08（E3）勘误/分歧账往返

**对象**：`baseline/en-errata/en-errata.md`（795 行）、`baseline/en-errata/divergences.json`（113 tombstone）、`baseline/en-patches/INDEX.json`。

**管线**：解析为 `errata_row`、`divergence`、`divergence_tombstone`、`patch_index`；由 DB 重新生成 Markdown 与 JSON；比对行级哈希/确定性 JSON；Markdown 若不能逐字节复现，记录格式差异类，改用行级结构等价＋人读模板固定。

**验收**：113 tombstone 全等；errata 行级全等；JSON 确定性序列化全等；不等项按 F1–F7 归因；不修改 `baseline/en-errata/`。

**适用**：编号 6。

### WP-09（E4）原始字节往返

**对象**：`html/<slug>/index.html`（BLOB）、`assets/` 图片、PDF 凭证。

**管线**：抽样 3 件 HTML、3 件图片、3 件 PDF；以 BLOB 存入 DB，导出后 SHA-256 比对；HTML 另走 E1 渲染路径。

**验收**：样本 9/9 字节全等；全量可选。**结论只证明“DB 可保真存字节”，不构成“应采用 DB 存原始物”的建议**；原始物仍按 068 结论文件权威（ADR-0062、ISO 14721）。

**适用**：编号 10。

### WP-10 基础层（跨工作包）

- Rust `sep-db`（或独立 crate）：`build`、`verify`、`query`、`export`、`render`、`termbase`；crate 级 `#![forbid(unsafe_code)]`；预处理语句/Appender；Python 不直连。
- Schema registry：表/列定义、数据类目、owner、来源、留存（ISO/IEC 11179）。
- 事件日志：`term_event`/`change_event` 只追加、`prev_hash`/`hash`；多机重放。
- 备份：`EXPORT DATABASE` 到 Parquet/TBX，异地保存；备份不是第二权威源。
- 供应链：`duckdb = "=1.20001.0"`、`default-features=false`、本地 `DUCKDB_LIB_DIR`；`cargo deny` 硬门；SBOM/版本钉。
- 安全：DB 在 `state/` 或受 ACL 目录；只读查询 `READ_ONLY`；`allowed_paths`；秘密不入库。

## 4 依赖与顺序

| 顺序 | 工作包 | 前置 | 说明 |
| --- | --- | --- | --- |
| P0 | WP-10 基础层 | 治理 ADR | Rust 访问、schema、事件日志、备份 |
| P0 | WP-06 E1、WP-07 E2 协议 | 无 | 先写协议与试金石，不执行迁移 |
| P0 | M07/M08 逐项裁定 | 无 | 体量最大、收益最高 |
| P1 | WP-01 术语库 | WP-10；TBX profile | 单独立卡执行 |
| P1 | WP-03 词条元数据 | E1/E2 通过 | 派生优先，权威另裁 |
| P1 | WP-04 任务/日志 | WP-03 | 只做视图，文件权威 |
| P2 | WP-02 人名表 | WP-10 | 先派生 |
| P2 | M01–M06、M09–M14 | 逐项裁定 | 机器结果 |
| P3 | WP-08 E3、WP-09 E4 | 无 | 评估方法；不迁移 |
| P3 | M15–M18 | 逐项裁定 | 小数据集 |

## 5 标准与证据

- **ISO 13008:2022**：转换/迁移的规划、要求、程序、测试、版本控制、验证；E1–E4 的 SHA-256 往返即“验证”证据。
- **ISO 15489-1:2016／GB/T 26162-2021**：记录四性；DB 不是唯一底稿，事件日志/快照/哈希是审计凭证。
- **GB/T 13725-2019／ISO 12620-1/-2:2022／ISO 30042:2019／GB/T 44227-2024**：术语库与 TBX。
- **ISO 5060:2024／GB/T 36344-2018／ISO/IEC 25012:2008**：QA 与数据质量指标。
- **ISO 14721:2025**：原始物/长期保存；E4 只证明字节保真，不改变文件权威。
- **ADR-0039**：试金石、独立复算；**ADR-0042**：标准筛查。

## 6 风险与回退

| 风险 | 处置 |
| --- | --- |
| E1 字节全等不可达 | 先归因 F1–F7；提交“最小不可复现层”报告，不擅自降判据 |
| E2 与 specs/054 判据分叉 | 复用 `check_catalog_network --gate`，不另造 oracle |
| 术语 TBX profile 未定 | 先冻结 profile，再迁移；未定不写库 |
| 多机写冲突 | `term_event` 重放或 DB 服务器；禁止共享 `.duckdb` |
| 证据留存 | 逐项裁定 M01–M18 的留存/访问级别；不可重建者保留快照 |
| 生成的 Markdown 被手改 | 文件头 `generated; do not edit`＋CI parity；手改即红 |
| 依赖许可证/漏洞 | `cargo deny` 硬门；默认特性 CDLA 已实测拒绝，保持 `default-features=false` |
| 误把评估当实施 | 本卡所有任务未勾选；执行另立卡 |

## 7 交付物

| 路径 | 内容 |
| --- | --- |
| `spec.md` | 本任务书 |
| `tasks.md` | 可执行任务清单（全部未勾选） |
| `results/` | 本卡不产生；执行时按 WP 建子目录 |

## 8 任务清单

见 `tasks.md`。所有任务 `[ ]` 未勾选；勾选即代表执行，须用户另行批准。
