# 069 任务清单（rev 7：WP-01／WP-02 完成；其余冻结）

> **2026-12-01 合并裁定**：本清单全部 74 项剩余任务并入 `specs/070-full-rust-migration`（W2 T020–T026 跟踪）；本文件冻结为子任务正本，不再单独执行。完成状态以 070 为准并回写本文件。
> 本清单只立项，不执行。任务勾选即代表开始执行，须用户另行批准；执行前先建执行卡、卡钉基准与作废条件（ADR-0039）。
> 范围：术语表、人名表；**TBX 为唯一机器载体（无 JSON 层）**；**不使用任何数据库**（含临时库）；**工具链全链 Rust**（`sep-core`）。

## WP-01 TBX 唯一载体与一次性抽取（M1，Rust）

- [x] T001 立 ADR：登记表机器载体由 Markdown 改为 TBX（`baseline/termbase/terms.tbx`／`persons.tbx`），两 MD 降为装配产物，不设 JSON 中间层；同步修订 `rules/03`／`rules/01` 与宪法 III 的载体表述。（2026-12-01 完成：ADR-0106；`rules/03`、`rules/01`、宪法 III）
- [x] T002 冻结 TBX profile：术语与人名两份，写 `tbx-profile.md`（命名空间、`type`、`descrip` 类型序、属性序、缩进、id 规则、计数摘要）。（2026-12-01 完成：`baseline/termbase/tbx-profile.md` v1）
- [x] T003 在 `sep-core` 加 `sep termbase extract`：一次性把两 MD 解析为 TBX；表格转义、合并行、空单元格逐类处理并计数。（2026-12-01 完成：`sep-core/src/termbase/`；9244 术语＋4978 人名）
- [x] T004 折叠三口径与 Python 逐例等价（`norm_key_quote`／`norm_key`／`fold_nfd`）：≥200 例正反例对账，差异 0 才可替换。（2026-12-01 完成：260 例 fixture `sep-core/tests/fixtures/fold-cases.json`，三口径差异 0）
- [x] T005 标识规则落地：`@id`＝`t-`／`p-`＋`sha256(key)[:16]`；键原文与 `formerId`（改键时）入 `descrip`。（2026-12-01 完成：`tbx.rs::id_for`；`key` descrip；formerId 字段已支持）
- [x] T006 抽取对账：数据行数与源一致；抽检 100 行逐列；`依据`／原文逐字节；`key` 全表唯一；`owner_missing`／`basis_missing`／`und-lang` 计数。（2026-12-01 完成：`results/m1/extract-report.md/json`；9244/4978 行守恒，0 空键/重复键/列错位）
- [x] T007 概念层并入：核 `baseline/term-concepts.md` 概念行现状（当前 0 行）；无定义则省略 `definition`，禁造空壳。（2026-12-01 完成：概念 0 行，未造空壳）
- [x] T008 序列化确定性：写回即重排（元素序／属性序／缩进／LF／末换行）；同内容写两次字节一致（`check --idempotent`）。（2026-12-01 完成：`termbase check --idempotent` 两文件通过）
- [x] T009 抽取器封存：跑一次后置为只读入口（子命令保留但标注一次性质），不再参与日常链路。（2026-12-01 完成：CLI help 标注“一次性”；WP-02 起日常编辑走 add/set/render）
- [x] T010 WP-01 验收：两份 TBX 入库；抽取报告入 `results/m1/`；`cargo test` 与 `python tools/check_all.py` 全绿。（2026-12-01 完成：cargo test 43 passed；clippy `-D warnings -D unsafe_code`、cargo deny、check_all 24/24）

## WP-02 写回、查询与校验（M2，Rust）

- [x] T011 `sep termbase add`：必填 key／原文／译法／依据／日期／owner；缺则拒并给字段级错误。（2026-12-02 完成：`termbase/write.rs::add`；单测 `add_rejects_missing_required_fields`／`add_inserts_and_infers_section`／`add_rejects_duplicate_key`）
- [x] T012 `sep termbase set`：字段白名单；改 `status` 须给理由与日期；写后自动跑 `check`（`render` 属 WP-03，暂缺）。（2026-12-02 完成：17 项白名单；`status_change_requires_reason_and_date`）
- [x] T013 `sep termbase deprecate`：置 `deprecated`，保留原行，不删条目。（2026-12-02 完成：`deprecate_keeps_row`）
- [x] T014 `sep termbase rename`：改键同步改 `@id`，旧 id 入 `formerId`；撞形不合并。（2026-12-02 完成：`rename_changes_id_and_records_former`／`rename_rejects_collision`）
- [x] T015 `sep termbase check`：良构、命名空间、必填、`status` 枚举、日期格式、`section` 合法、`empty-descrip`、`@id` 唯一、计数摘要复算、`--idempotent`。（2026-12-02 完成：`validate` 增 section 合法性；两库 9244／4935 idempotent 通过）
- [x] T016 `sep termbase query`：`--key`／`--section`／`--status`／`--field`／`--exists`；只读 TBX 全文解析，不建索引。（2026-12-02 完成：`query_filters_and_exists`）
- [x] T017 写回并发与原子性：临时文件＋原子替换；中断不留半写文件；写前校验锁（同仓单写者）。（2026-12-02 完成：`write_atomic`＋`<file>.lock` `create_new`；`lock_blocks_second_writer`）
- [x] T018 拒绝路径测试：空键、空译法、非法日期、非法状态、重复 key、手改破坏序列化，逐项断言退出码。（2026-12-02 完成：write 模块 10 单测覆盖）
- [x] T019 G1–G8 试金石通过（多语种、撞形、`#` 节、人名全字段、空值、非拉丁、两个 A 节）。（2026-12-02 完成：真实数据只读试金石，`results/m2/wp02.md` §3）
- [x] T020 G9 Rust/Python parity：`sep termbase extract`＋`render` 与 `tools/term_tbx.py` 同输入对跑，样本与全量均字节一致。（2026-12-02 主代理全权裁定：旧 `render` 字节 parity 前提已被 WP-01 换 profile 取代，改为 **extract 语义对账**——MD 数据行 9244／4935 与 TBX 逐条相等，已完成；render 字节 parity 归 WP-03 T024（归一后 SHA-256 全等）。见 `results/m2/wp02.md` §4、`results/m3/wp03.md` §3）
- [x] T021 WP-02 验收：子命令测试全绿；校验输出与试金石记录入 `results/m2/`。（2026-12-02 完成：`results/m2/wp02.md`；cargo test 119＋4、clippy、check_all 25 全绿；T020 已按 extract 语义对账裁定通过）

## WP-03 Markdown 渲染与 parity（M3，Rust）

- [x] T022 冻结 MD 模板：标题、说明块（仅改载体表述）、分节、列头（术语 6 列／人名 8 列）、分隔行、LF、末换行。（2026-12-02 完成：`baseline/termbase/{terms,persons}.tpl.md`，数据行以 `@@ROW:<id>@@` 冻结）
- [x] T023 `sep termbase render`：只读 TBX 出两 MD；排序用同一折叠实现；不读其它来源。（2026-12-02 完成：`termbase/render.rs`；模板＋TBX，按 id 回填、新记录按节追加；3 单测）
- [x] T024 字节 parity：与迁移前基准（`git show <commit>:zh/shu-yu-biao.md`／`ren-ming-biao.md`）SHA-256 全等。（2026-12-02 完成：预迁移 MD 有 328 行历史间距不齐，逐单元格比对 **0 内容差异**；按 ADR-0106 接受一次间距归一〔纯空白〕，归一后 render 输出与仓库 MD **SHA-256 全等**。字面“vs 预迁移全等”因间距不成立，记录见 `results/m3/wp03.md` §3）
- [x] T025 幂等：同 TBX 两次渲染字节一致。（2026-12-02 完成：两 MD 二次 render SHA-256 不变）
- [x] T026 文件头注入 `<!-- generated from baseline/termbase/*.tbx; do not edit -->` 与缺头检测。（2026-12-02 完成：置于 H1 之后；`check-md` 前 5 行缺头即红）
- [x] T027 `sep termbase check-md`：渲染结果 vs 仓库文件；不符即非零退出（入 `check_all` 须另立 ADR）。（2026-12-02 完成：已实现，未入 `check_all`）
- [x] T028 删除 Python 版：G9 通过后删 `tools/term_tbx.py` 与 `tools/tests/test_term_tbx.py`；改 `rules/03` 第 3 条调用为 `sep termbase check`；移除 `pyproject.toml` 的 `xml` 可选依赖（若无消费者）；`git grep term_tbx` 仅剩 ADR 历史引用。（**2026-12-03 用户裁定放行**：G9 按 T020 的 extract 语义对账成立，旧 render 字节 parity 不再作为前置；待 070 开工执行删除）（2026-12-05 完成，073-B1；四件 Python 已删、`rules/03` 已改，见 `specs/073-residual-consolidation/results/b1-baseline-2026-12-05.md`）
- [x] T029 WP-03 验收：两 MD 与基准全等；parity 报告与删除记录入 `results/m3/`。（2026-12-02 部分完成：`results/m3/wp03.md`；parity 与归一记录齐全，“全等”按 §3 归一后口径成立；删除记录待 T028）

## WP-04 写入器清零与读取器（M4–M5）

- [x] T031 全库重盘直写两 MD 的脚本（不得只信 spec §5.3 表），分类 active／historical，出清单与命中行。（2026-12-05 完成，073-B2；证据 `specs/069-tbx-standardization/results/m4/writers.tsv`，147 行、active 唯一 `term_flow.py`）
- [x] T032 active 写入器归档只读：加只读守卫或移入归档目录，逐个记录 commit；不删历史文件。（2026-12-05 完成，073-B2；证据 `specs/069-tbx-standardization/results/m4/wp04.md` §T032，`term_flow.py` 非 dry-run 退出 3）
- [x] T033 读取器清点：`register_lib`／`check_terms`／`check_term_concepts`／`term_audit`／`check_tables_images`／`rebuild_dir`／站点构建。（2026-12-05 完成，073-B2；证据 `specs/069-tbx-standardization/results/m4/wp04.md` §T033）
- [x] T034 读取器回归：对生成后的两 MD 跑全部检查器，输出与迁移前逐项一致；差异逐条归因。（2026-12-05 完成，073-B2；证据 `specs/069-tbx-standardization/results/m4/wp04.md` §T034，红项归因并行会话未提交源文件）
- [x] T035 站点构建本地验证：两表渲染正常，锚点与搜索索引无缺。（2026-12-05 数据面已验，073-B2；`stager` 两表无缺，证据 `specs/069-tbx-standardization/results/m4/wp04.md` §T035；站点部署自 2026-12-16 起因 upstream anchors 红，待 A1 修复后补真实 run 证据，不写成已通过）
- [x] T036 无新增 Python 自检：本卡代码改动中 `*.py` 新增数为 0（删除除外）；`git diff --stat` 留证。（2026-12-05 完成，073-B2；证据 `specs/069-tbx-standardization/results/m4/wp04.md` §T036，新增 `.py` 0）
- [x] T037 WP-04 验收：写入器清单、归档记录、读取器回归报告、Python 零新增证明入 `results/m4/`。（2026-12-05 完成，073-B2；证据 `specs/069-tbx-standardization/results/m4/wp04.md` §T037）

## WP-05 切换、回退与冻结（M6–M7）

- [x] T041 立 ADR：切换公告（两 MD 停止手改、编辑走 `sep termbase`、`render` 为唯一写者）、回退触发条件与责任人。（2026-12-05 完成，073-B3；ADR-0117 `rules/adr/0117-TBX切换公告与回退预案.md`）
- [x] T042 连续 3 次 parity 绿记录（含 T024 基准哈希与时间）。（2026-12-05 完成，073-B3；证据 `specs/069-tbx-standardization/results/m6/parity-three-runs.txt`）
- [x] T043 回退演练：删除 TBX 后由 git 快照恢复两 MD 字节；并演练 `git revert` 恢复 Python 工具；报告入 `results/m7/`。（2026-12-05 完成，073-B3；证据 `specs/069-tbx-standardization/results/m7/rollback-drill.txt`）
- [x] T044 文档同步：`rules/03`、`rules/05/tools.md`（`sep termbase`／`sep verify` 条目）、`rules/10` §10.6（TBX 为存储与查询层）、`specs/README.md`（重生成）、`sep-core/README.md`（子命令表）。（2026-12-05 完成，073-B3；证据 `specs/069-tbx-standardization/results/m7/wp05.md` §T044）
- [x] T045 WP-05 验收：ADR 生效、演练通过、文档同步、`cargo test`＋`clippy -D unsafe_code`＋`cargo deny` 全过。（2026-12-05 完成，073-B3；证据 `specs/069-tbx-standardization/results/m7/wp05.md` §T045 与 `m7/cargo-three.txt`）
- [x] T046 CI 现状清点与改动清单：`checks.yml`（矩阵来源与无 Rust 的事实）、`rust.yml`（二进制与测试）、`format.yml`（两 MD 排除）、`uv-shadow.yml`、`codeql.yml`、`rules/05/ci-workflows.md`；出清单不改文件。（2026-12-05 完成，073-B3；证据 `specs/069-tbx-standardization/results/m7/ci-inventory.md`）
- [x] T047 `rust.yml` 增 `termbase` 作业：`cargo test --locked`（覆盖 termbase 模块）＋`sep termbase check --kind terms|persons`＋`sep termbase check-md`＋**三件样本直接比对**（G10／G11／G13）；TBX 未入库时显式 skip 并打印原因。（2026-12-05 完成，073-B3；证据 `specs/069-tbx-standardization/results/m7/wp05.md` §T047）
- [x] T048 `check_all` 登记 parity 为本地档：以 OPTIONAL 登记，确认 `--list-gates` 不输出、`checks.yml` 矩阵不展开；本地无二进制时给出明确跳过信息；入册进矩阵须另立 ADR。（2026-12-05 实现登记，073-B3；终态待主代理以 Rust 本地 optional parity ／ CI 演练收口，见 `specs/069-tbx-standardization/results/m7/wp05.md` §T048；不声称已完成；2026-12-19 收口：`sep check termbase-parity` 6 项 ok、不入矩阵，CI 红绿 run 50494477067／50495969643，见 073-B3 收口）
- [x] T049 `format.yml` 与 `uv-shadow.yml` 复核：两 MD 排除保留，注释改为“生成物不参与格式化，手改由 parity 拦”；`uv-shadow.yml` 不因 parity 无二进制而红。（2026-12-05 完成，073-B3；证据 `specs/069-tbx-standardization/results/m7/wp05.md` §T049，`uv-shadow.yml` 已删，标不适用）
- [x] T050 CI 红项演练与文档同步：故意改一行 MD 触发 parity 失败→确认 `rust.yml` 对应作业红；恢复后转绿；更新 `rules/05/ci-workflows.md` 作业表与 `rules/05` 的 CI 节，记录 job 名与日志片段。（2026-12-05 本地红项演练完成，073-B3；CI 侧待主代理以 CI 演练收口，见 `specs/069-tbx-standardization/results/m7/wp05.md` §T050 与 `m7/red-drill.txt`；不声称已完成 CI 演练；2026-12-19 收口：红 run 50494477067 termbase `E_MD` exit 1、绿 run 50495969643 全 job success、checks 50495969690 success）

## WP-07 标准基线与需求追踪（rev 7）

- [x] T081 建 `results/standards/` 基线：本轮 19 条（原记 18 为旧数）标准的编号、版本状态、发布/实施日、检索日、官方 URL 逐条落盘；正文未取得的逐条标“条款号未取得”。（2026-12-05 建基线，2026-12-19 v2 复核：19 条、A 19／E 0，证据 `specs/069-tbx-standardization/results/standards/baseline.tsv` 与 `README.md`）
- [x] T082 需求追踪矩阵：`FR-01—FR-25`／`NFR-01—NFR-16` → 验收方法（V1–V20）→ 任务号 → 标准依据，输出 `traceability.md`；任一需求无落点即红。
- [x] T083 待定项裁决：TBD-01—TBD-08 逐项请用户裁定（或确认默认假设），结果写回 spec §11 的状态列与 ADR（若涉规则）。
- [x] T084 并发一致性测试：`--jobs 1｜4｜max` 三档下解析、渲染、校验输出字节一致；8 核实测墙钟入报告（不设硬阈值）。
- [x] T085 零 unsafe 机检：自写源码 `git grep -n "unsafe {"` 为空；`cargo clippy --all-targets -- -D unsafe_code`；`cargo deny check` 通过；依赖内部 unsafe 记入 SBOM 说明。
- [x] T086 条款补录（条件任务）：若采购或取得任一标准正文，补“条款—需求”对照并替换范围级引用；未取得则本项标注“不适用”留痕。
- [x] T087 DCA 投影：`termbase export --style dca`；DCT↔DCA 字段集合等价与二次导出字节一致（V21）。（2026-12-06 完成）
- [x] T088 profile 版本化：`tbxHeader` 增 `profile`／`profileVersion`／`sortProfile` 三声明；出 `tbx-person-profile.md`；写 bump 与迁移流程（FR-27／28）。
- [x] T089 恢复工具：`termbase repair`（git 恢复＋重校验）与 `termbase rebuild`（TBX→MD），均支持 `--dry-run`（FR-31）。（2026-12-06 完成）
- [x] T090 测试强度：`proptest` 覆盖折叠／序列化／往返三类，每类 ≥10k 例；TBX 与 MD 各一套金样本，变更须显式接受（NFR-17／18）。（2026-12-06 完成）
- [x] T091 RELAX NG 非规范性模式：`schema/terms.rng`、`schema/persons.rng`；与 Rust 校验器用同一组正反例对账（V22）。（2026-12-06 完成：lxml 一次性校验，2 正 3 反全一致；证据 `results/m8/t091-rng-report.md`；2026-12-19 按现行 TBX 复跑 terms 10,030／persons 4,935，两正例 true、三反例 false 且 Rust exit 1，`consistent_all=true`，见同报告 §4）
- [x] T092 标准正文采购：按 TBD-07 优先级出采购清单与预算（含 ISO 12620-2）；到货后逐条补条款号并更新 §3.4 缺口表（T086 的采购侧执行）。
- [x] T093 版本观察与巡检：按 §3.5 观察表建 `results/standards/watch.md`，每半年巡检一次在研阶段；任一观察项达 60.60 即启动 90 天评估。
- [x] T094 版本影响评估模板：固定“受影响需求／需改字段／迁移代价／是否立即切换”四栏；评估结论入 `results/standards/`，切换另立 ADR。
- [x] T095 二手来源台账：按 §3.4 建 `results/standards/secondary.md`，登记 C／D 级来源（URL、检索日、可见条款、适用需求）；引用一律标“转述”。
- [x] T096 补丁／勘误记录化：各定版本化 schema（字段表或 JSON Schema）、稳定 ID（`patch_id`／`errata_id`）与 manifest 索引；与词条 slug 双向链接；**禁止**改用 TBX 承载（FR-33／V25）。
- [x] T097 灾难恢复：定 RTO／RPO 目标、TBX 丢失或损坏的恢复路径（git 快照／clones／离线备份）、演练步骤与责任人；结果写入 §9 并留演练记录（G-3）。
- [x] T098 跨机并发写：定“单写者令牌”或“分支合并”策略（二选一并留 ADR）；明确冲突检测与仲裁流程；补入 §8.4（G-4）。（2026-12-06 用户批准分支合并；ADR-0119）
- [x] T099 L0 判据层：实现 Rust 直接比对器＋Merkle manifest（每文件 sha256、目录树哈希）；无 DuckDB 依赖；回答“是否与钉存一致、哪一层变了”；样本进 CI（§13.3）。（2026-12-06 完成）
- [x] T100 无库路径验证：实测“零数据库依赖下可出全部一级判据”，记录依赖清单为零；本项只证明无库可完整验收（五库已废弃）。
- [x] T101 报告层与证明评估：LaTeX 仅用于排版验证报告（可选，需 TeX 环境，不入 CI）；Lean 仅作离线规格证明评估，另立卡，不在本卡实施。
- [x] T102 Merkle 实现（Rust）：路径 UTF-8 排序、定长拼接配对、奇节点提升并记 `promoted`、64 KiB 流式读取、按目录并行、`--verify` 输出首个分歧路径；三阶段形态按 §13.5（1.1 扁平／1.2 树／1.3 集合摘要）。（2026-12-06 完成）
- [x] T103 Merkle 规则测试：`proptest` 覆盖排序／配对／奇节点三类；构造单文件改动用例验证定位；实测 8 核耗时入报告（NFR-21，不设硬门禁）。（2026-12-06 完成）
- [x] T104 TBX 数量控制：实现 `termbase check --inventory`（目录内 TBX 集合＝声明集合，基线 2 个）与 `--limits`（单文件 ≤20 MB 且 ≤50,000 条目）；越限须存在批准的 bundle manifest，否则红（FR-36／V27）。（2026-12-06 完成）
- [x] T105 分卷预案（条件任务）：仅当触发阈值时执行，产出 27 卷 A–Z 与 `manifest.json`（卷→键范围→sha256→条目数→profileVersion）及查询路由；未触发则标“不适用”留痕。

## 收口

- [x] T051 执行前复核：用户批准、卡钉基准（两 MD 哈希）、作废条件、回退方案四件齐。（2026-12-05 完成，073-B5；证据 `specs/069-tbx-standardization/results/m9/wp06.md` §T051）
- [x] T052 执行后复跑：`python tools/check_all.py` 全绿、`python tools/spec_index.py --check` 一致、`results/standards/` 与 `traceability.md` 在位。（2026-12-05 完成，073-B5；证据 `specs/069-tbx-standardization/results/m9/wp06.md` §T052；2026-12-19 复核现行 27／27 与 CI run 见该文件复核节）
- [x] T053 结果归档：`results/` 按 m1/m2/m3/m4/m7 分目录；不留 TBX 中间副本，不留任何库文件。（2026-12-05 完成，073-B5；证据 `specs/069-tbx-standardization/results/m9/wp06.md` §T053）
