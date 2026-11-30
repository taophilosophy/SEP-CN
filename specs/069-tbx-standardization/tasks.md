# 069 任务清单（rev 3，全部未勾选）

> 本清单只立项，不执行。任务勾选即代表开始执行，须用户另行批准；执行前先建执行卡、卡钉基准与作废条件（ADR-0039）。
> 范围：仅术语表、人名表；**禁止持久化/权威数据库**，唯一例外是阶段 1.1–1.3 的格式验证临时库（WP-06，验证后删除）；**工具链全链 Rust**（`sep-core`）。数据链固定 `MD → JSON → TBX → MD`，单向。

## WP-01 JSON 契约与抽取器（M1，Rust）

- [ ] T001 立 ADR：登记表编辑载体由 Markdown 改为 `baseline/termbase/*.json`，两 MD 降为装配产物；同步修订 `rules/03`／`rules/01` 与宪法 III 的载体表述（原则不变，只换载体）。
- [ ] T002 登记 TBX 的角色：在 `rules/05/tools.md` 与 `rules/10` §10.6 补记“TBX 为工具链存储与查询层，非发布物；Markdown 不作 TBX”；**不新立 ADR**（rev 2 所称 ADR-0094 冲突经复核不成立）。
- [ ] T003 建 `baseline/termbase/` 与 `schema@1` 定义（字段名、类型、键序、枚举），与 spec §2.3／§2.4 逐项一致。
- [ ] T004 在 `sep-core` 加 `sep termbase extract`：读两 MD，产出两份 JSON；折叠三口径（引号折叠／基础折叠／NFD 内层）与 Python `register_lib.py` 逐例等价，禁自创新规则。
- [ ] T005 实现 `row_id＝sha256(canonical_row)[:16]`、`counts` 自校验、固定键序序列化（禁 `HashMap` 直出）；二次生成字节一致。
- [ ] T006 抽取对账：数据行数与源一致；抽检 100 行逐列；原文／译法／依据逐字节；`row_id` 全表唯一。
- [ ] T007 空值归一：`—` → `null`；`basis` 缺失计数，不伪造依据；出 `null-field` 报告。
- [ ] T008 撞形句提取：按 `撞形{豁免|改定|处置|残余并键} YYYY-MM-DD：…，不合并` 规范句提取 `collision`；非规范句留 `basis` 并计入 `collision_unparsed`。
- [ ] T009 概念层并入：核 `baseline/term-concepts.md` 概念行现状（当前 0 行）；无定义则 `concept=null`，禁造空壳。
- [ ] T010 WP-01 验收：两份 JSON 入库；抽取报告入 `results/m1/`；`cargo test` 与 `python tools/check_all.py` 全绿。

## WP-02 TBX 生成、查询与校验（M2，Rust）

- [ ] T011 冻结 TBX profile：`terms`／`persons` 两份，写 `tbx-profile.md`（命名空间、`type`、`descrip` 序、属性序、缩进、id 前缀、计数摘要）。
- [ ] T012 在 `sep-core` 加 `sep termbase tbx`：JSON → TBX；优先自写确定性 writer（两空格缩进、LF、末换行、固定属性序），不引重依赖。
- [ ] T013 生成 `baseline/termbase/terms.tbx`：`conceptEntry` 按 `(section, order)` 确定排序；字段映射依 spec §3.2；`@id` 前缀 `t-`。
- [ ] T014 生成 `baseline/termbase/persons.tbx`：`entityType=person`、`subjectField=人名`、`@id` 前缀 `p-`；字段映射依 spec §3.3。
- [ ] T015 在 `sep-core` 加 `sep termbase check`：良构、命名空间、必填、`status` 枚举、日期格式、`section` 合法、`empty-descrip`、`@id` 跨文档唯一、计数摘要复算。
- [ ] T016 在 `sep-core` 加 `sep termbase query`：`--key`／`--section`／`--status`／`--field`／`--exists`；只读 TBX 全文解析，不建旁路索引、不读 JSON。
- [ ] T017 往返幂等：TBX→JSON→TBX 二次字节一致。
- [ ] T018 试金石 G1–G6 逐件通过（多语种、撞形、`#` 节、人名全字段、空值、非拉丁起首）；不过即停归因。
- [ ] T019 节级试金石 G7／G8：术语 A 节、人名 A 节整节往返。
- [ ] T020 G9 Rust/Python parity：同一输入对跑 `sep termbase tbx` 与 `tools/term_tbx.py`，样本 10 行与全量均字节一致；不一致不得进入 T028。
- [ ] T021 WP-02 验收：两份 TBX 入库；校验输出、查询样例、试金石记录入 `results/m2/`。

## WP-03 Markdown 渲染与 parity（M3，Rust）

- [ ] T022 冻结 MD 模板：标题、说明块（仅改“编辑入口”表述）、分节、列头（术语 6 列／人名 8 列）、分隔行、LF、末换行。
- [ ] T023 在 `sep-core` 加 `sep termbase render`：只读 TBX 出两 MD；禁读 JSON 走第二链；排序复用同一折叠实现。
- [ ] T024 字节 parity：渲染输出与迁移前基准（`git show <commit>:zh/shu-yu-biao.md`／`ren-ming-biao.md`）SHA-256 全等。
- [ ] T025 幂等：同 TBX 两次渲染字节一致。
- [ ] T026 文件头注入 `<!-- generated from baseline/termbase/*.tbx; do not edit -->` 与缺头检测。
- [ ] T027 在 `sep-core` 加 `sep termbase check-md`：渲染结果 vs 仓库文件；不符即非零退出（入 `check_all` 须另立 ADR）。
- [ ] T028 删除 Python 版：G9 parity 通过后删 `tools/term_tbx.py` 与 `tools/tests/test_term_tbx.py`；同步改 `rules/03` 第 3 条的 `python tools/term_tbx.py --check` 为 `sep termbase check`；移除 `pyproject.toml` 的 `xml` 可选依赖（若 `defusedxml` 已无消费者）；确认 `check_all`／其它脚本无残留引用（`git grep term_tbx` 仅剩 ADR 历史引用）。
- [ ] T029 WP-03 验收：两份 MD 与基准全等；parity 报告与删除记录入 `results/m3/`。

## WP-04 写入器清零与读取器（M4–M5）

- [ ] T031 全库重盘直写两 MD 的脚本（不得只信 spec §5.3 表），分类 active／historical，出清单与命中行。
- [ ] T032 active 写入器归档只读：加只读守卫或移入归档目录，逐个记录 commit；不删历史文件。
- [ ] T033 读取器清点：`register_lib`／`check_terms`／`check_term_concepts`／`term_audit`／`check_tables_images`／`rebuild_dir`／站点构建。
- [ ] T034 读取器回归：对生成后的两 MD 跑全部检查器，输出与迁移前逐项一致；差异逐条归因。
- [ ] T035 站点构建本地验证：两表渲染正常，锚点与搜索索引无缺。
- [ ] T036 无新增 Python 自检：本卡全部代码改动中 `*.py` 新增数为 0（删除除外）；`git diff --stat` 留证。
- [ ] T037 WP-04 验收：写入器清单、归档记录、读取器回归报告、Python 零新增证明入 `results/m4/`。

## WP-05 切换、回退与冻结（M6–M7）

- [ ] T041 立 ADR：切换公告（两 MD 停止手改、编辑走 JSON→TBX→MD 链路、`sep termbase render` 为唯一写者）、回退触发条件与责任人。
- [ ] T042 连续 3 次 parity 绿记录（含 T024 基准哈希与时间）。
- [ ] T043 回退演练：删除 JSON／TBX 后由 git 快照恢复两 MD 字节；并演练 `git revert` 恢复 Python 工具的路径；报告入 `results/m7/`。
- [ ] T044 文档同步：`rules/03`、`rules/05/tools.md`（`sep termbase` 子命令条目）、`specs/README.md`（重生成）、《`sep-core/README.md` 子命令表》。
- [ ] T045 WP-05 验收：ADR 生效、演练通过、文档同步、`cargo test`＋`clippy -D unsafe_code`＋`cargo deny` 全过。

## WP-06 阶段 1.1–1.3 格式验证临时库（§5.6）

- [ ] T061 立 ADR：临时验证库为“禁止持久库”的唯一例外；写明用途（格式验证）、生命周期、清理验收、五条禁令与作废条件。
- [ ] T062 在 `sep-core` 加 `sep verify roundtrip --stage 1.1|1.2|1.3`；DuckDB 访问按 068 §0.6 口径（`duckdb` crate、`default-features=false`、本地固定版 `libduckdb`、`cargo deny` 硬门）；供应链不过则改 CLI 子进程。
- [ ] T063 1.1 建表与导入：`catalog_node`／`alias`／`cluster`／`order`／`summary_row`／`mulu_row`／`skeleton`／`residual`；行数与 `baseline/catalog*.json`、`mulu-map.json` 一致。
- [ ] T064 1.1 四方重建与判据：`contents.html` 逐字节、三份 MD 逐字节／逐行；G1–G5 与 `check_catalog_network --gate` 等价；旧／新两快照各一次。
- [ ] T065 1.2 建表与导入：`doc`／`section`／`paragraph`／`link`／`footnote`／`bib`／`math`／`table`／`image`／`entity`／`patch`；行数与哈希与 `entries-before.json` 一致。
- [ ] T066 1.2 反向渲染 HTML：与 `baseline/entries.json` 钉存 SHA-256 全等；`check_en_patches --strict` 三判定计数一致；`check_yuanwen_fidelity --gate` I2 问题 0。
- [ ] T067 1.3 建表与计划对账：`change_event`／`task_plan`／`wipe_event`／`source_audit`／`format_closure`；与 `compare.py`／`task_ops.py` 决策一致；二次序列化字节一致；验证不写 `tasks/`／`journal/`。
- [ ] T068 生命周期实现：`state/tmp/db-verify-<stage>-<run>.duckdb` 命名；通过即删（含 WAL、临时导出）；失败留 `state/tmp/dbg/<stage>-<run>/`；清理验收脚本化。
- [ ] T069 试金石 G10（1.1 最新快照四方）、G11（1.2 `logic-classical`）、G12（1.2 `habermas`）；1.3 空变更＋单变更各一次；连续 3 次双跑一致才扩全量。
- [ ] T070 WP-06 验收：报告与哈希入 `results/verify-<stage>/`；`state/tmp` 无 `db-verify-*` 与 `*.wal`；`git status` 无 DB；`cargo deny` 通过。

## 收口

- [ ] T051 执行前复核：用户批准、卡钉基准（两 MD 哈希）、作废条件、回退方案四件齐。
- [ ] T052 执行后复跑：`python tools/check_all.py` 全绿、`python tools/spec_index.py --check` 一致。
- [ ] T053 结果归档：`results/` 按 m1/m2/m3/m4/m7 与 verify-<stage> 分目录；不把 TBX／JSON 中间副本与任何 DB 文件堆进 `results/`。
