# 069→070 逐项映射与同步检查清单（T006）

- 来源：`specs/069-tbx-standardization/tasks.md`（子任务正本）与 `specs/070-full-rust-migration/tasks.md`（WP 跟踪）
- 口径：069 的 74 个有效编号逐项映射到 070 的 T020–T026；069 勾选是子任务事实，070 勾选是 WP 收口，二者不得互相替代
- 本清单为只读映射；勾选变更须同时回写 069 任务行与 070 对应 WP 的进展说明

## 1 WP 汇总

| 069 WP | 项数 | 已勾选 | 070 父任务 |
| ---- | ----: | ----: | ---- |
| WP-01 | 10 | 10 | T020 |
| WP-02 | 11 | 0 | T021 |
| WP-03 | 8 | 0 | T022 |
| WP-04 | 7 | 0 | T023 |
| WP-05 | 10 | 0 | T024 |
| WP-07 | 25 | 0 | T025 |
| 收口 | 3 | 0 | T026 |

合计：**74** 项（有效编号），已勾选 **10**（WP-01 的 T001–T010 于 2026-12-01 完成；2026-12-02 全量复核按规则 5 追记，与 069 `tasks.md` 实际 10 个 `- [x]` 一致）。

## 2 同步检查规则

1. **子任务先行**：069 某 T 号完成时，先在该行写完成日期与证据；不得只勾 070 的 WP。
2. **WP 收口**：一个 WP 的全部子项均勾选后，才可在 070 对应 T02x 写“完成”并勾选；WP 验收行（各 WP 最后一项）单独核对。
3. **反向同步**：070 T02x 收口时，回写 069 全部子项勾选与日期，并在 069 头注记录“由 070 T02x 收口”。
4. **终局**：T026 收口前，069 必须 74/74 勾选；否则 T026 只能标阻塞并列出缺项。
5. **计数复算**：本清单 §1 的已勾选数须与 069 tasks.md 实际 `- [x]` 数一致；不一致时修清单或修任务书，不得两处并存。

## 3 逐项映射

| 069 任务 | WP | 070 父任务 | 069 状态 | 摘要 |
| ---- | ---- | ---- | ---- | ---- |
| T001 | WP-01 | T020 | 未勾选 | 立 ADR：登记表机器载体由 Markdown 改为 TBX（`baseline/termbase/terms.tbx`／`persons.tbx`），两 MD 降为装配产物，不设 JSON 中间层； |
| T002 | WP-01 | T020 | 未勾选 | 冻结 TBX profile：术语与人名两份，写 `tbx-profile.md`（命名空间、`type`、`descrip` 类型序、属性序、缩进、id 规则、计数摘要）。 |
| T003 | WP-01 | T020 | 未勾选 | 在 `sep-core` 加 `sep termbase extract`：一次性把两 MD 解析为 TBX；表格转义、合并行、空单元格逐类处理并计数。 |
| T004 | WP-01 | T020 | 未勾选 | 折叠三口径与 Python 逐例等价（`norm_key_quote`／`norm_key`／`fold_nfd`）：≥200 例正反例对账，差异 0 才可替换。 |
| T005 | WP-01 | T020 | 未勾选 | 标识规则落地：`@id`＝`t-`／`p-`＋`sha256(key)[:16]`；键原文与 `formerId`（改键时）入 `descrip`。 |
| T006 | WP-01 | T020 | 未勾选 | 抽取对账：数据行数与源一致；抽检 100 行逐列；`依据`／原文逐字节；`key` 全表唯一；`owner_missing`／`basis_missing`／`und-lang` 计数。 |
| T007 | WP-01 | T020 | 未勾选 | 概念层并入：核 `baseline/term-concepts.md` 概念行现状（当前 0 行）；无定义则省略 `definition`，禁造空壳。 |
| T008 | WP-01 | T020 | 未勾选 | 序列化确定性：写回即重排（元素序／属性序／缩进／LF／末换行）；同内容写两次字节一致（`check --idempotent`）。 |
| T009 | WP-01 | T020 | 未勾选 | 抽取器封存：跑一次后置为只读入口（子命令保留但标注一次性质），不再参与日常链路。 |
| T010 | WP-01 | T020 | 未勾选 | WP-01 验收：两份 TBX 入库；抽取报告入 `results/m1/`；`cargo test` 与 `python tools/check_all.py` 全绿。 |
| T011 | WP-02 | T021 | 未勾选 | `sep termbase add`：必填 key／原文／译法／依据／日期／owner；缺则拒并给字段级错误。 |
| T012 | WP-02 | T021 | 未勾选 | `sep termbase set`：字段白名单；改 `status` 须给理由与日期；写后自动跑 `render`＋`check`。 |
| T013 | WP-02 | T021 | 未勾选 | `sep termbase deprecate`：置 `deprecated`，保留原行，不删条目。 |
| T014 | WP-02 | T021 | 未勾选 | `sep termbase rename`：改键同步改 `@id`，旧 id 入 `formerId`；撞形不合并。 |
| T015 | WP-02 | T021 | 未勾选 | `sep termbase check`：良构、命名空间、必填、`status` 枚举、日期格式、`section` 合法、`empty-descrip`、`@id` 唯一、计数摘要复算、`--ide |
| T016 | WP-02 | T021 | 未勾选 | `sep termbase query`：`--key`／`--section`／`--status`／`--field`／`--exists`；只读 TBX 全文解析，不建索引。 |
| T017 | WP-02 | T021 | 未勾选 | 写回并发与原子性：临时文件＋原子替换；中断不留半写文件；写前校验锁（同仓单写者）。 |
| T018 | WP-02 | T021 | 未勾选 | 拒绝路径测试：空键、空译法、非法日期、非法状态、重复 key、手改破坏序列化，逐项断言退出码。 |
| T019 | WP-02 | T021 | 未勾选 | G1–G8 试金石通过（多语种、撞形、`#` 节、人名全字段、空值、非拉丁、两个 A 节）。 |
| T020 | WP-02 | T021 | 未勾选 | G9 Rust/Python parity：`sep termbase extract`＋`render` 与 `tools/term_tbx.py` 同输入对跑，样本与全量均字节一致。 |
| T021 | WP-02 | T021 | 未勾选 | WP-02 验收：子命令测试全绿；校验输出与试金石记录入 `results/m2/`。 |
| T022 | WP-03 | T022 | 未勾选 | 冻结 MD 模板：标题、说明块（仅改载体表述）、分节、列头（术语 6 列／人名 8 列）、分隔行、LF、末换行。 |
| T023 | WP-03 | T022 | 未勾选 | `sep termbase render`：只读 TBX 出两 MD；排序用同一折叠实现；不读其它来源。 |
| T024 | WP-03 | T022 | 未勾选 | 字节 parity：与迁移前基准（`git show <commit>:zh/shu-yu-biao.md`／`ren-ming-biao.md`）SHA-256 全等。 |
| T025 | WP-03 | T022 | 未勾选 | 幂等：同 TBX 两次渲染字节一致。 |
| T026 | WP-03 | T022 | 未勾选 | 文件头注入 `<!-- generated from baseline/termbase/*.tbx; do not edit -->` 与缺头检测。 |
| T027 | WP-03 | T022 | 未勾选 | `sep termbase check-md`：渲染结果 vs 仓库文件；不符即非零退出（入 `check_all` 须另立 ADR）。 |
| T028 | WP-03 | T022 | 未勾选 | 删除 Python 版：G9 通过后删 `tools/term_tbx.py` 与 `tools/tests/test_term_tbx.py`；改 `rules/03` 第 3 条调用为 `sep  |
| T029 | WP-03 | T022 | 未勾选 | WP-03 验收：两 MD 与基准全等；parity 报告与删除记录入 `results/m3/`。 |
| T031 | WP-04 | T023 | 未勾选 | 全库重盘直写两 MD 的脚本（不得只信 spec §5.3 表），分类 active／historical，出清单与命中行。 |
| T032 | WP-04 | T023 | 未勾选 | active 写入器归档只读：加只读守卫或移入归档目录，逐个记录 commit；不删历史文件。 |
| T033 | WP-04 | T023 | 未勾选 | 读取器清点：`register_lib`／`check_terms`／`check_term_concepts`／`term_audit`／`check_tables_images`／`rebuild |
| T034 | WP-04 | T023 | 未勾选 | 读取器回归：对生成后的两 MD 跑全部检查器，输出与迁移前逐项一致；差异逐条归因。 |
| T035 | WP-04 | T023 | 未勾选 | 站点构建本地验证：两表渲染正常，锚点与搜索索引无缺。 |
| T036 | WP-04 | T023 | 未勾选 | 无新增 Python 自检：本卡代码改动中 `*.py` 新增数为 0（删除除外）；`git diff --stat` 留证。 |
| T037 | WP-04 | T023 | 未勾选 | WP-04 验收：写入器清单、归档记录、读取器回归报告、Python 零新增证明入 `results/m4/`。 |
| T041 | WP-05 | T024 | 未勾选 | 立 ADR：切换公告（两 MD 停止手改、编辑走 `sep termbase`、`render` 为唯一写者）、回退触发条件与责任人。 |
| T042 | WP-05 | T024 | 未勾选 | 连续 3 次 parity 绿记录（含 T024 基准哈希与时间）。 |
| T043 | WP-05 | T024 | 未勾选 | 回退演练：删除 TBX 后由 git 快照恢复两 MD 字节；并演练 `git revert` 恢复 Python 工具；报告入 `results/m7/`。 |
| T044 | WP-05 | T024 | 未勾选 | 文档同步：`rules/03`、`rules/05/tools.md`（`sep termbase`／`sep verify` 条目）、`rules/10` §10.6（TBX 为存储与查询层）、`s |
| T045 | WP-05 | T024 | 未勾选 | WP-05 验收：ADR 生效、演练通过、文档同步、`cargo test`＋`clippy -D unsafe_code`＋`cargo deny` 全过。 |
| T046 | WP-05 | T024 | 未勾选 | CI 现状清点与改动清单：`checks.yml`（矩阵来源与无 Rust 的事实）、`rust.yml`（二进制与测试）、`format.yml`（两 MD 排除）、`uv-shadow.yml`、 |
| T047 | WP-05 | T024 | 未勾选 | `rust.yml` 增 `termbase` 作业：`cargo test --locked`（覆盖 termbase 模块）＋`sep termbase check --kind terms\|pe |
| T048 | WP-05 | T024 | 未勾选 | `check_all` 登记 parity 为本地档：以 OPTIONAL 登记，确认 `--list-gates` 不输出、`checks.yml` 矩阵不展开；本地无二进制时给出明确跳过信息；入册 |
| T049 | WP-05 | T024 | 未勾选 | `format.yml` 与 `uv-shadow.yml` 复核：两 MD 排除保留，注释改为“生成物不参与格式化，手改由 parity 拦”；`uv-shadow.yml` 不因 parity 无 |
| T050 | WP-05 | T024 | 未勾选 | CI 红项演练与文档同步：故意改一行 MD 触发 parity 失败→确认 `rust.yml` 对应作业红；恢复后转绿；更新 `rules/05/ci-workflows.md` 作业表与 `rul |
| T081 | WP-07 | T025 | 未勾选 | 建 `results/standards/` 基线：本轮 18 条标准的编号、版本状态、发布/实施日、检索日、官方 URL 逐条落盘；正文未取得的逐条标“条款号未取得”。 |
| T082 | WP-07 | T025 | 未勾选 | 需求追踪矩阵：`FR-01—FR-25`／`NFR-01—NFR-16` → 验收方法（V1–V20）→ 任务号 → 标准依据，输出 `traceability.md`；任一需求无落点即红。 |
| T083 | WP-07 | T025 | 未勾选 | 待定项裁决：TBD-01—TBD-08 逐项请用户裁定（或确认默认假设），结果写回 spec §11 的状态列与 ADR（若涉规则）。 |
| T084 | WP-07 | T025 | 未勾选 | 并发一致性测试：`--jobs 1｜4｜max` 三档下解析、渲染、校验输出字节一致；8 核实测墙钟入报告（不设硬阈值）。 |
| T085 | WP-07 | T025 | 未勾选 | 零 unsafe 机检：自写源码 `git grep -n "unsafe {"` 为空；`cargo clippy --all-targets -- -D unsafe_code`；`cargo d |
| T086 | WP-07 | T025 | 未勾选 | 条款补录（条件任务）：若采购或取得任一标准正文，补“条款—需求”对照并替换范围级引用；未取得则本项标注“不适用”留痕。 |
| T087 | WP-07 | T025 | 未勾选 | DCA 投影：`termbase export --style dca`；DCT↔DCA 字段集合等价与二次导出字节一致（V21）。 |
| T088 | WP-07 | T025 | 未勾选 | profile 版本化：`tbxHeader` 增 `profile`／`profileVersion`／`sortProfile` 三声明；出 `tbx-person-profile.md`；写 b |
| T089 | WP-07 | T025 | 未勾选 | 恢复工具：`termbase repair`（git 恢复＋重校验）与 `termbase rebuild`（TBX→MD），均支持 `--dry-run`（FR-31）。 |
| T090 | WP-07 | T025 | 未勾选 | 测试强度：`proptest` 覆盖折叠／序列化／往返三类，每类 ≥10k 例；TBX 与 MD 各一套金样本，变更须显式接受（NFR-17／18）。 |
| T091 | WP-07 | T025 | 未勾选 | RELAX NG 非规范性模式：`schema/terms.rng`、`schema/persons.rng`；与 Rust 校验器用同一组正反例对账（V22）。 |
| T092 | WP-07 | T025 | 未勾选 | 标准正文采购：按 TBD-07 优先级出采购清单与预算（含 ISO 12620-2）；到货后逐条补条款号并更新 §3.4 缺口表（T086 的采购侧执行）。 |
| T093 | WP-07 | T025 | 未勾选 | 版本观察与巡检：按 §3.5 观察表建 `results/standards/watch.md`，每半年巡检一次在研阶段；任一观察项达 60.60 即启动 90 天评估。 |
| T094 | WP-07 | T025 | 未勾选 | 版本影响评估模板：固定“受影响需求／需改字段／迁移代价／是否立即切换”四栏；评估结论入 `results/standards/`，切换另立 ADR。 |
| T095 | WP-07 | T025 | 未勾选 | 二手来源台账：按 §3.4 建 `results/standards/secondary.md`，登记 C／D 级来源（URL、检索日、可见条款、适用需求）；引用一律标“转述”。 |
| T096 | WP-07 | T025 | 未勾选 | 补丁／勘误记录化：各定版本化 schema（字段表或 JSON Schema）、稳定 ID（`patch_id`／`errata_id`）与 manifest 索引；与词条 slug 双向链接；**禁 |
| T097 | WP-07 | T025 | 未勾选 | 灾难恢复：定 RTO／RPO 目标、TBX 丢失或损坏的恢复路径（git 快照／clones／离线备份）、演练步骤与责任人；结果写入 §9 并留演练记录（G-3）。 |
| T098 | WP-07 | T025 | 未勾选 | 跨机并发写：定“单写者令牌”或“分支合并”策略（二选一并留 ADR）；明确冲突检测与仲裁流程；补入 §8.4（G-4）。 |
| T099 | WP-07 | T025 | 未勾选 | L0 判据层：实现 Rust 直接比对器＋Merkle manifest（每文件 sha256、目录树哈希）；无 DuckDB 依赖；回答“是否与钉存一致、哪一层变了”；样本进 CI（§13.3）。 |
| T100 | WP-07 | T025 | 未勾选 | 无库路径验证：实测“零数据库依赖下可出全部一级判据”，记录依赖清单为零；本项只证明无库可完整验收（五库已废弃）。 |
| T101 | WP-07 | T025 | 未勾选 | 报告层与证明评估：LaTeX 仅用于排版验证报告（可选，需 TeX 环境，不入 CI）；Lean 仅作离线规格证明评估，另立卡，不在本卡实施。 |
| T102 | WP-07 | T025 | 未勾选 | Merkle 实现（Rust）：路径 UTF-8 排序、定长拼接配对、奇节点提升并记 `promoted`、64 KiB 流式读取、按目录并行、`--verify` 输出首个分歧路径；三阶段形态按 § |
| T103 | WP-07 | T025 | 未勾选 | Merkle 规则测试：`proptest` 覆盖排序／配对／奇节点三类；构造单文件改动用例验证定位；实测 8 核耗时入报告（NFR-21，不设硬门禁）。 |
| T104 | WP-07 | T025 | 未勾选 | TBX 数量控制：实现 `termbase check --inventory`（目录内 TBX 集合＝声明集合，基线 2 个）与 `--limits`（单文件 ≤20 MB 且 ≤50,000 条目 |
| T105 | WP-07 | T025 | 未勾选 | 分卷预案（条件任务）：仅当触发阈值时执行，产出 27 卷 A–Z 与 `manifest.json`（卷→键范围→sha256→条目数→profileVersion）及查询路由；未触发则标“不适用”留 |
| T051 | 收口 | T026 | 未勾选 | 执行前复核：用户批准、卡钉基准（两 MD 哈希）、作废条件、回退方案四件齐。 |
| T052 | 收口 | T026 | 未勾选 | 执行后复跑：`python tools/check_all.py` 全绿、`python tools/spec_index.py --check` 一致、`results/standards/` 与  |
| T053 | 收口 | T026 | 未勾选 | 结果归档：`results/` 按 m1/m2/m3/m4/m7 分目录；不留 TBX 中间副本，不留任何库文件。 |
