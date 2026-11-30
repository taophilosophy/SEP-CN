# 069 任务清单（全部未勾选）

> 本清单只立项，不执行。任务勾选即代表开始执行，须用户另行批准；执行前先建执行卡、卡钉基准与作废条件（ADR-0039）。

## WP-10 基础层

- [ ] T001 写治理 ADR：DB 权威域/派生域/文件权威域三分，明确 `.duckdb` 不入 git。
- [ ] T002 建 schema registry：表/列定义、数据类目、owner、来源、留存（ISO/IEC 11179）。
- [ ] T003 设计 `change_event`／`term_event` 只追加事件模型（`prev_hash`/`hash`、actor、at、payload）。
- [ ] T004 设计多机方案：事件日志重放或 DB 服务器；二选一并留 ADR。
- [ ] T005 设计备份/恢复：`EXPORT DATABASE` 到 Parquet/TBX、异地保存、恢复演练。
- [ ] T006 建 Rust `sep-db` 骨架：`build`/`verify`/`query`/`export`/`render`/`termbase`。
- [ ] T007 在 `sep-db` 落实 `#![forbid(unsafe_code)]`＋`[lints.rust] unsafe_code="forbid"`＋CI `clippy -D unsafe_code`。
- [ ] T008 在 `sep-db` 落实参数绑定：只用 `prepare`＋`params!`／`Appender`，禁 SQL 拼接、禁外部 SQL。
- [ ] T009 配 `cargo deny` 硬门：`duckdb = "=1.20001.0"`、`default-features=false`、本地 `DUCKDB_LIB_DIR`。
- [ ] T010 记 SBOM/版本钉/预编译包 SHA-256；按 `sep-core/SUPPLY-CHAIN.md` 归档。

## WP-01 术语库（编号 1）

- [ ] T011 冻结 TBX profile 与 data category 映射（ISO 30042／ISO 12620／GB/T 44227）。
- [ ] T012 建 `concept`／`designation`／`equivalent`／`term_source`／`term_collision`／`term_event` 表与约束。
- [ ] T013 写 Markdown→DB 迁移器：9,244 行逐条入表，保留原行号与撞形备注。
- [ ] T014 迁移对账：行数、键唯一性、译法、依据、日期、首现五列逐项比对。
- [ ] T015 写 DB→TBX 导出器；TBX→DB 导入器；做往返语义等价测试。
- [ ] T016 写 DB→Markdown 只读渲染器；文件头标 `generated; do not edit`。
- [ ] T017 建 CI parity：DB→Markdown 与仓库文件一致；手改即红。
- [ ] T018 切换权威：Markdown 停止手改；术语编辑只走 `sep-db termbase`。
- [ ] T019 回退演练：从 TBX/事件日志重建 DB；删除 DB 回到 Markdown 快照。
- [ ] T020 执行前复核：TBX profile、事件日志、多机、备份、权限五项全过。

## WP-02 人名表（编号 2）

- [ ] T021 建 `person`／`person_name`／`person_attribution` 表；人名不塞 TBX。
- [ ] T022 写 Markdown→DB 迁移器：4,978 行逐条入表。
- [ ] T023 对账：别名、籍属、生卒、首现、依据、日期；与 entries 作者联查。
- [ ] T024 写 DB→Markdown 只读渲染器；与现行表逐行一致。
- [ ] T025 评估是否升权威：若升，补 `person_event`、多机、备份；若不升，DB 只作派生。

## WP-03 词条元数据（编号 4）

- [ ] T031 建 `entry`／`entry_author`／`archive_event`／`entry_file`／`yuanwen` 表。
- [ ] T032 建 `catalog_item`／`catalog_alias`／`catalog_cluster`／`mulu_row` 表。
- [ ] T033 写 `entries.json`／`catalog.json`／`mulu-map.json`→DB 迁移器。
- [ ] T034 对账：1,873／2,671／13,414／4,960／1,873／652／187／1,883 行。
- [ ] T035 建 stale 视图：`entry_file.sha256` vs 现文件；版本钉 vs `en/`。
- [ ] T036 建跨域视图：entry↔task↔journal↔term↔patch↔catalog。
- [ ] T037 写确定性 JSON 导出器；与源 JSON 规范化后比对。
- [ ] T038 等 E1/E2 结果：通过才评估“DB 权威＋JSON 导出”；不通过保持派生。
- [ ] T039 回退演练：删除 DB；源 JSON 未变。

## WP-04 任务/日志（编号 7）

- [ ] T041 建 `task`／`task_step`／`task_todo`／`task_blocker`／`journal_event` 表。
- [ ] T042 写 tasks→DB、journal NDJSON→DB 迁移器；保持源文件只读。
- [ ] T043 建 `v_progress`／`v_saturation`／`v_stale_pin` 视图。
- [ ] T044 对账：1,875 任务／905 步／281 事件／84 非空；11 饱和／12 done。
- [ ] T045 与现行 `progress.py`／`task_ops.py` 输出比对；差异逐条归因。
- [ ] T046 明确禁止 DB-only：NDJSON 只追加；DB 只重建，不写回。

## WP-05 机器生成结果（编号 5，逐项裁定）

- [ ] T051 裁定 M01 termonline-all（24,104／347.0 MB）：权威/派生/快照/保留。
- [ ] T052 裁定 M02 termonline-standard（1,198／15.4 MB）。
- [ ] T053 裁定 M03 youdao-aux（288／14.5 MB）。
- [ ] T054 裁定 M04 web-authority（160／0.1 MB）。
- [ ] T055 裁定 M05 harvest-cache（2,422／436 MB）。
- [ ] T056 裁定 M06 audit-*.json（18／44.7 MB）。
- [ ] T057 裁定 M07 assembly-patches（1,874／1.2 GB／332,483 补丁）。
- [ ] T058 裁定 M08 article-ledger（1／33 MB／41,584 节）。
- [ ] T059 裁定 M09 page-layout（1／1.4 MB）。
- [ ] T060 裁定 M10 specs/009（1,883／13.4 MB）。
- [ ] T061 裁定 M11 specs/007（243／3.5 MB）。
- [ ] T062 裁定 M12 specs/021 JSONL（24／68.6 MB）。
- [ ] T063 裁定 M13 specs/058 TSV（106／24.0 MB）。
- [ ] T064 裁定 M14 specs/062 entries-before（1／4.7 MB）。
- [ ] T065 裁定 M15 specs/064 JSON（81／0.2 MB）。
- [ ] T066 裁定 M16 其余 JSONL（38／12.1 MB）。
- [ ] T067 裁定 M17 其余 TSV（121／4.1 MB）。
- [ ] T068 裁定 M18 CSV（1／0.6 MB）。
- [ ] T069 汇总裁定表：每项“权威/派生/快照/保留＋留存级别＋owner”，经用户批准。

## WP-06 E1 en Markdown ↔ HTML 往返

- [ ] T071 写 E1 协议：对象、基线、管线、SHA-256、失败分类 F1–F7。
- [ ] T072 取 3 件试金石（abduction／logic-classical／habermas）的 HTML 钉存 SHA-256。
- [ ] T073 固化 HTML→en MD 转换器版本/提交号；确认 `en/` 镜像与源一致。
- [ ] T074 建 E1 表：`doc`／`section`／`paragraph`／`link`／`footnote`／`bib`／`math`／`table`／`image`／`entity`／`patch`。
- [ ] T075 写 en MD→DB 解析器；数据/结构分离；零散文丢失。
- [ ] T076 写 DB→HTML 确定性渲染器（Rust 优先）；只用 DB＋模板契约。
- [ ] T077 3 件试金石逐件 SHA-256 比对；全等才扩全量。
- [ ] T078 全量 1,873 件逐件比对；失败逐件归因 F1–F7。
- [ ] T079 二次渲染幂等测试：同一提交输出字节一致。
- [ ] T080 若字节全等不可达：出“最小不可复现层”报告；不擅自降判据。
- [ ] T081 E1 验收：样本 3/3＋全量 100% 或逐件登记；报告入 `results/`。

## WP-07 E2 目录四方互转

- [ ] T091 写 E2 协议：四方、四账、基线、管线、SHA-256、失败分类。
- [ ] T092 取最新/旧两个 `contents.html` 快照 SHA-256。
- [ ] T093 解析四方为 DB 表：`catalog_node`／`alias`／`cluster`／`order`／`summary_row`／`mulu_row`／`skeleton`／`residual`。
- [ ] T094 由 DB 重建 `contents.html`，与钉存 SHA-256 全等。
- [ ] T095 由 DB 重建 `en/SUMMARY-en.md`／`zh/SUMMARY.md`／`zh/mu-lu-s.md`，逐字节/逐行全等。
- [ ] T096 复跑 `tools/check_catalog_network.py --gate` 的 G1–G5，结果与现行门禁一致。
- [ ] T097 旧/新两时点各做一次，验证变动跟随。
- [ ] T098 失败逐项归因；禁止手改 `en/_catalog/`、`zh/SUMMARY.md`。
- [ ] T099 E2 验收：G1–G5 等价＋四方全等；报告入 `results/`。

## WP-08 E3 勘误/分歧账往返

- [ ] T101 写 E3 协议：`en-errata.md`／`divergences.json`／`en-patches/INDEX.json`。
- [ ] T102 解析为 `errata_row`／`divergence`／`divergence_tombstone`／`patch_index`。
- [ ] T103 由 DB 重建 Markdown 与 JSON；行级/确定性序列化比对。
- [ ] T104 失败归因；Markdown 格式差异按 F1–F7 登记。
- [ ] T105 E3 验收：113 tombstone＋errata 行级全等；报告入 `results/`。

## WP-09 E4 原始字节往返

- [ ] T111 写 E4 协议：HTML／图片／PDF 各 3 件样本。
- [ ] T112 BLOB 入库、导出、SHA-256 比对；9/9 全等。
- [ ] T113 HTML 另走 E1 渲染路径；与 E1 结果互证。
- [ ] T114 结论：只证明字节保真，不改变“文件权威”建议；报告入 `results/`。

## WP-11 阶段 1.1：目录抓取与四方互转 DB 替代

- [ ] T131 写 1.1 替代协议：现行工具、DB 表、DB 命令、oracle、双跑、切换、回退。
- [ ] T132 建 `catalog_snapshot`／`catalog_node`／`alias`／`cluster`／`order`／`summary_row`／`mulu_row`／`skeleton`／`residual`／`drift` 表。
- [ ] T133 导入钉存 contents.html 与四账；校验与 `baseline/catalog*.json`／`mulu-map.json` 行数一致。
- [ ] T134 DB 计算四方差集（ADD/REMOVE/RENAME/alias）与挂起集；与 `catalog_drift --latest` 比对。
- [ ] T135 DB 复现 G1–G5（装配/en-SUMMARY/mu-lu/对账/官方快照）；与 `check_catalog_network --gate` 比对。
- [ ] T136 DB 重建 contents.html，SHA-256 与钉存全等；旧/新两快照各一次。
- [ ] T137 DB 重建 `en/SUMMARY-en.md`／`zh/SUMMARY.md`／`zh/mu-lu-s.md`，字节/逐行全等。
- [ ] T138 双跑 3 次：DB 路径与 `phase11.py` 全链结果逐项一致。
- [ ] T139 切换 ADR＋回退演练：删除 DB 后由 `phase11.py` 重跑；文件未变。

## WP-12 阶段 1.2：HTML 重抓·基线·补丁复核 DB 替代

- [ ] T141 写 1.2 替代协议：现行工具、DB 表、DB 命令、oracle、双跑、切换、回退。
- [ ] T142 建 `refetch_run`／`entry_before`／`entry_after`／`entry_delta`／`entry_meta_delta`／`patch`／`patch_judgement`／`fidelity`／`page_layout`／`article_*`／`assembly_patch`／`progress_snapshot` 表。
- [ ] T143 导入抓取前后快照与 en 镜像；行数/哈希与 `entries-before.json` 一致。
- [ ] T144 DB 复现 `new/layout/tokens/text` 分类；与 `en_delta.py` 逐件一致。
- [ ] T145 DB 复现补丁三判定（有效/已修复/失配）；与 `check_en_patches --strict` 一致。
- [ ] T146 DB 复现 I2 与 B3.1/B3.2 计数；与 `check_yuanwen_fidelity`／`reassemble`／`page_assemble` 一致。
- [ ] T147 DB 生成进度报告；与 `phase12.py` 报告逐项一致。
- [ ] T148 双跑 3 次：DB 路径与 `phase12.py` 全链结果逐项一致。
- [ ] T149 切换 ADR＋回退演练：删除 DB 后由 `phase12.py` 重跑；源文件未变。

## WP-13 阶段 1.3：上游同步与建账交割 DB 替代

- [ ] T151 写 1.3 替代协议：现行工具、DB 表、DB 命令、oracle、双跑、切换、回退。
- [ ] T152 建 `change_event`／`task_plan`／`wipe_event`／`source_audit`／`format_closure`／`journal_event` 表。
- [ ] T153 DB 计算 create／reopen_clear／reopen_upstream_sync／noop 计划；与 `compare.py`＋`task_ops` 决策比对。
- [ ] T154 DB 汇总 `en_integrity`／`en_source_audit`／ex-05 结果；只读，不替代检查器。
- [ ] T155 `task_plan` 确定性序列化；同一输入二次运行字节一致。
- [ ] T156 双跑 3 次：计划与 `task_ops` 实际决策、journal 事件逐项一致。
- [ ] T157 验证“只出计划”：DB 不写 `tasks/`、`journal/`、`zh/`；`clear` 仍由现行工具执行。
- [ ] T158 切换 ADR＋回退演练；Rust 写入器另立 ADR，不在本卡。

## 收口

- [ ] T121 更新 `specs/README.md` 与 `rules/05` 工具/门禁登记（仅执行后需要）。
- [ ] T122 执行前复核：用户批准、卡钉基准、作废条件、回退方案四件齐。
- [ ] T123 执行后复跑 `check_all.py`；全绿才可交付。
