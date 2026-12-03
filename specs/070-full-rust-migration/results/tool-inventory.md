# 工具清单（070 T030）

- 生成日期：2026-12-01（2026-12-03 T056 更新：删 `tools/tests/test_reassemble.py`）
- 来源：`git ls-files 'tools/*.py'`（195 件：非测试 112、golden 2、tests 81）
- 机读件：`tool-inventory.json`（schema `sep-cn-tool-inventory/1`）
- Rust 状态口径：`ported` 已有等价命令；`partial` 部分覆盖或仅初版；`missing` 未迁；`retire` 不迁/退役
- 外部依赖：全部 import 均为 Python 标准库或 `tools.*` 内部模块，无第三方包；Rust 侧以现有 `ureq`／`serde`／`regex`／`sha2` 等承接

## Tier B（CI 直接调用，T056）

| 文件 | 用途 | Rust 现状 | 备注 |
| ---- | ---- | ---- | ---- |
| `specs/053-en-template-audit/bin/reassemble.py` | B3.1 逆向装配判官（往返不动点） | ported | `sep assemble roundtrip`；2026-12-03 删 |
| `specs/053-en-template-audit/bin/page_assemble.py` | B3.2 页面级判官／建池器 | ported | `sep assemble page`（`--build` 建池）；2026-12-03 删 |
| `tools/tests/test_reassemble.py` | reassemble 单测 | ported | Rust `assembly::reassemble` parity 测试覆盖；2026-12-03 删 |

## 统计

| 项 | 数量 |
| ---- | ----: |
| 合计 | 195 |
| 非测试 | 112 |
| 测试／黄金 | 81／2 |
| 已迁 ported | 30 |
| 部分 partial | 7 |
| 未迁 missing | 70 |
| 退役 retire | 5 |

## T031 1.1 目录链

| 文件 | 用途 | Rust 现状 | 备注 |
| ---- | ---- | ---- | ---- |
| `catalog_drift.py` | 上游目录四方漂移巡检（specs/054 运营化）：上游 contents.html ↔ 本地三账。 | ported | sep fetch drift |
| `check_catalog_network.py` | 目录四方重放网络门禁＋官方基线快照（specs/054）：zh SUMMARY ／ en SUMMARY ／ contents.html ／ mu-lu-s。 | ported | sep check catalog |
| `fetch.py` | 抓取层：退避重试、逐请求留痕、显式失败。 | partial | http.rs/fetch.rs 已覆盖重试与逐跳 |
| `fetch_all.py` | 全量抓取+原文镜像驱动器（用户 2026-10-27 指令：把所有原文按目录抓取到 html/）。 | partial | sep fetch --all |
| `fetch_audit.py` | 抓取完整性主动闭环（specs/001 fetch-completeness-analysis 建议 1，2026-10-27）。 | ported | sep fetch audit |
| `fetch_catalog.py` | 抓取 contents.html 目录快照并与基线 diff（FR-007）。 | ported | sep fetch catalog |
| `fetch_entry.py` | 抓取词条完整词条包：正文 + 脚注 + 补充材料 + 图片 + 元数据（FR-001…005）。 | ported | sep fetch entry |
| `rebuild_catalog.py` | 目录域装配器（specs/054）：contents.html ⇄ 账⊕规则⊕池 的双向验证。 | missing | 目录域装配 |
| `spec_index.py` | 生成 specs/README.md 索引（ADR-0067）。生成物不手改。 | ported | sep specs index |
| `summary_sync.py` | SUMMARY / mu-lu-s 目录同步（FR-021/022/023，用户 2026-10-27 三条裁定）。 | missing | SUMMARY/目录同步 |
| `sync_official_snapshot.py` | 同步上游官方目录基线 .github/sep-baseline/official-snapshot.json（第五方）。 | ported | sep catalog snapshot |

## T032 1.2 转换器链

| 文件 | 用途 | Rust 现状 | 备注 |
| ---- | ---- | ---- | ---- |
| `check_yuanwen_fidelity.py` | html→en 转换保真校验（ADR-0063 不变量 I2/I3；只读判官） | ported | sep check fidelity（I2/I3） |
| `extract_text.py` | 原始 HTML → 带节号块序列文本（零信任 II：同输入必得同输出，可复算复核）。 | ported | sep convert extract |
| `parser.py` | 词条 HTML 结构解析器（契约来源：specs/001-sep-sync-pipeline/spec.md | ported | parser.rs 覆盖 parse_entry/archinfo/catalog |
| `yuanwen.py` | 原文 Markdown 镜像生成器（html/ → en/）——用户 2026-10-27 裁定。 | missing | html → en 镜像生成 |

## T033 1.2 辅助链

| 文件 | 用途 | Rust 现状 | 备注 |
| ---- | ---- | ---- | ---- |
| `check_en_patches.py` | 补丁池目录正本离线校验（ADR-0062；ADR-0063 扩准入谓词与追溯） | missing | 补丁池离线校验 |
| `check_render_artifacts.py` | 渲染残留物扫描（2026-10-30；已登记 rules/05 与 CI render-artifact-audit.yml 矩阵，ADR-0019/0061） | missing | 渲染残留 |
| `divergence.py` | 原始物分歧账（ADR-0045；ADR-0062 起语义收缩）：en/ 与上游真变的合并与核验。 | missing | 分歧账合并核验 |
| `drift_scan.py` | 全量回源 sha 核对（ADR-0045 跟进项，用户 2026-11-15 批准）。 | missing | 回源 sha 核对 |
| `en_integrity.py` | html/ 镜像逐词条完整性深度复核（specs/001 fetch-completeness-analysis 建议 2，2026-10-27）。 | ported | sep check en-integrity |
| `en_patch_lib.py` | 格式层补丁池目录正本：解析与准入（ADR-0062/0063）。 | missing | 补丁池解析/准入 |
| `en_source_audit.py` | html/<slug>/index.html 本体格式与内容审计（ADR-0052 s0_source_checked 前置环节）。 | ported | sep check en-source |
| `gen_en_summary.py` | 生成 GitBook 英文空间（en/）的目录文件 `en/SUMMARY-en.md`（ADR-0056）。 | missing | en/SUMMARY-en.md |
| `patch_pack.py` | 装配补丁池列式化：打包 / 还原 / 往返校验 / 体积统计。 | missing | 补丁池列式化打包 |
| `rebuild_dir.py` | 上游同构重建工具（ADR-0007 立项；现役面仅 check，specs/040 F-26 澄清）。 | missing | 上游同构重建 |
| `roundtrip_drift.py` | EN 互转漂移对比（en-roundtrip.yml 调用；specs/053 B3 系列运营化）。 | missing | EN 互转漂移 |

## T034 1.3 交割链

| 文件 | 用途 | Rust 现状 | 备注 |
| ---- | ---- | ---- | ---- |
| `check_taskfile_invariant.py` | 任务账本与译文文件的一致性检查（specs/051，2026-11-18）。 | ported | sep check taskfile |
| `compare.py` | 段落级变更比较（spec 001 US-3，用户 2026-10-27 指令实现）。 | missing | 段落级变更比较 |
| `compose_from_ledger.py` | 【已废弃留档，勿再执行（specs/040 F-25）】旧布局（tasks/h/、h/<slug>.md）拼装器。 | retire | specs/040 F-25 已废弃 |
| `detect_updates.py` | 上游变更检测（specs/001 T020-21 契约实现）：What's New ＋ 版次核对 → 待办队列。 | missing | 上游变更检测 |
| `journal_lib.py` | journal 事件写入原语（ADR-0068 W3 双写）：task_ops 与 journal_migrate 共用。 | missing | journal 写入原语 |
| `journal_migrate.py` | 事件日志一次性迁移（ADR-0068 W1）：tasks/*.json 的 steps+state → journal/<letter>/<slug>.ndjson。 | missing | steps → ndjson 迁移 |
| `journal_view.py` | journal 派生视图（ADR-0068 W4 的一部分）：只读，不写任何文件（P6/P24）。 | missing | journal 派生视图 |
| `migrate_exec.py` | 存量文件名迁移执行器：拼音 → SEP slug（FR-021，用户 2026-10-27 全量批准）。 | missing | 拼音→slug 迁移 |
| `migrate_state_names.py` | tasks.state 迁移：旧状态名 → identifier 派生状态（ADR-0080）。 | missing | 旧状态名迁移 |
| `progress.py` | 进度汇总：从 SUMMARY/baseline/journal/tasks 生成 zh/PROGRESS.md（自动生成，不手改）。 | missing | PROGRESS.md 生成 |
| `repair_loop.py` | 递归修复循环：文件布局变更后，使 SUMMARY / mu-lu-s / baseline 与磁盘一致， | missing | 布局修复循环 |
| `replay_state.py` | 状态重放诊断：从 journal 折叠每个词条的状态，与 tasks 的 state 逐条对照（ADR-0080）。 | missing | journal 状态重放 |
| `stage_of.py` | 阶段派生视图（063 D6／T102）：只读，不写盘，不改 tasks。 | missing | 阶段派生视图 |
| `task_ops.py` | 文档任务状态机（FR-011/012/013；状态图见 specs/001-sep-sync-pipeline/data-model.md）。 | partial | sep task show/clear/reopen 初版 |
| `wipe_history.py` | 置空翻译历史（用户 2026-11-25 追加授权：“允许置空翻译历史”）。 | missing | 置空翻译历史 |
| `wipe_translations.py` | 全库置空：既有中文译文只留 H1，任务游标归零（用户 2026-11-25 裁定）。 | missing | 全库置空 |

## T035 检查与审计

| 文件 | 用途 | Rust 现状 | 备注 |
| ---- | ---- | ---- | ---- |
| `baseline_audit.py` | 基线完整性审计（宪法门 I 的机器实现，FR-002/017）。 | missing | 基线完整性审计 |
| `biblio_audit.py` | 参考文献结构盘点与中文文献定位（specs/001 biblio-analysis 优化建议 5，2026-10-28）。 | missing | 参考文献盘点 |
| `check_academic.py` | 学术规范门禁（specs/003-academic-norms，rules/07 哲学学术规范）。 | ported | sep check academic |
| `check_all.py` | 一键全量合规复核（用户 2026-10-27 指令：新增一整套流程确保项目整体符合 | partial | sep check --all 仅覆盖 8 门，未覆盖 24 门编排 |
| `check_doc_shape.py` | 文档形态与规则作用域机检（ADR-0092；T167）。 | missing | ADR-0092 形态门 |
| `check_doc_size.py` | 单体文件大小门禁（ADR-0004 + 2026-10-27 规则文本专用阈值）。 | ported | sep check doc-size |
| `check_format_closure.py` | ex-05 格式闭合检查（rules/11 §6 八项；T166／T281）。 | missing | ex-05 八项 |
| `check_governance.py` | 记录／归档／度量／AI 治理／发布后校验（T174／CP-S14-26–31；ADR-0096）。 | missing | 记录/度量治理 |
| `check_images.py` | 图片引用检查（rules/01「图片」三条硬性要求；CI check-images 工作流的数据源）。 | missing | 图片引用 |
| `check_junk.py` | 垃圾入库门禁（ADR-0003 + ADR-0023）：扫描 git 跟踪清单与根目录工作区，命中即非零退出。 | ported | sep check junk |
| `check_layout.py` | 目录布局一致性门禁（ADR-0067）：rules/layout.json 为唯一事实源，本脚本只读比对四个面。 | missing | rules/layout.json 四面 |
| `check_math.py` | 数学保真门禁（用户 2026-10-27 裁定：内含大量数学公式，必须格式准确）。 | missing | 数学保真 |
| `check_math_zh.py` | 译文侧数学公式门禁（021 战役，用户 2026-11-13 裁定）。 | ported | sep check math-zh |
| `check_model_registry.py` | 模型／提示登记校验（T172／CP-S14-17；ADR-0094）。 | missing | 模型/提示登记 |
| `check_mulu_s.py` | 分类目录 mu-lu-s 结构与来源核验 | missing | 分类目录 mu-lu-s |
| `check_pairs.py` | 格式配对与一致性预检（告警级，不进 CI；ADR-0045 流程增补）。 | ported | sep check pairs |
| `check_prose.py` | 语言质量预检（反欧化；ADR-0020，告警级，不进 CI）。 | partial | prose.rs 模块存在，CLI 未接 |
| `check_qa_scorecard.py` | ISO 5060 评分卡校验与计分（T173／CP-S14-19–22；ADR-0095）。 | missing | ISO 5060 评分卡 |
| `check_quotes.py` | 文本卫生总检：直角引号（rules/02-style.md 第 11 条）＋ 合并冲突标记残留。 | ported | sep check quotes |
| `check_risk_matrix.py` | 风险分级矩阵校验（T172／CP-S14-16；ADR-0094）。 | missing | 风险矩阵 |
| `check_stages.py` | 管线判据登记表核对（ADR-0068：rules/pipeline.json 为判据唯一事实源）。 | ported | sep check stages |
| `check_standard_monitor.py` | 标准状态监测表校验（064 T176／EP-01）。 | missing | 标准状态监测 |
| `check_style.py` | 体例检查（宪法 VI / FR-015；三校步骤的可判定工具）。 | ported | sep check style |
| `check_summary.py` | SUMMARY 结构审计（导航/标题/别名） | ported | sep check summary |
| `check_t175.py` | T175 清单校验：规则差异表、11 件 pilot 计划、G5 检查单、收口声明。 | missing | T175 清单 |
| `check_tables_images.py` | 表格与图片预检（ADR-0037；020 表格图片复核战役的候选清单生成器）。 | missing | 表格图片预检 |
| `check_v2.py` | 流程 v2 校验聚合门（T175 P1；check_all GATES）。 | missing | 流程 v2 聚合门 |
| `cite_audit.py` | q1 引文锁定扫描器（ADR-0079；机检为筛，人审为判）。 | ported | sep audit cite |
| `grammar_audit.py` | q3 语法扫描器（ADR-0079；机检为筛，人审为判）。 | ported | sep audit grammar |
| `indep_review.py` | 独立形态审校扫描器（ADR-0047 独立审校流程的机检面）。 | retire | ADR-0103 双审豁免后独立形态审校不再设门 |
| `logic_audit.py` | q2 逻辑一致性扫描器（ADR-0079；机检为筛，人审为判）。 | ported | sep audit logic |
| `measure_audit.py` | q5 计量扫描器（ADR-0079；机检做形态与白名单，人审判换算与语境）。 | ported | sep audit measure |
| `mech_audit.py` | 机械替换回溯审计器（自 specs/015 破折号线工具泛化，specs/031 FR-3）。 | missing | 机械替换回溯 |
| `punct_audit.py` | q6 标点扫描器（ADR-0079；形态可机判，语义类只出告警）。 | ported | sep audit punct |
| `qa_sample.py` | ISO 5060 人工抽样计划（T173／CP-S14-21；ADR-0095）。 | missing | ISO 5060 抽样 |
| `qchain.py` | 六轴工序编排器（ADR-0079；只编排不裁判）。 | missing | 六轴编排（sep audit --axis all 已部分替代） |
| `regex_audit.py` | 正则语义审计（064 T080／R6）：列出无法直译到 Rust regex crate 的模式与处置。 | retire | Rust regex 迁移审计，迁移完成后退役 |
| `register_audit.py` | q4 语域扫描器（ADR-0079；语义判断归人审，机检只产候选）。 | ported | sep audit register |

## T036 术语工具

| 文件 | 用途 | Rust 现状 | 备注 |
| ---- | ---- | ---- | ---- |
| `build_term_pair_index.py` | 预建审定条目配对索引（ADR-0088，2026-11-26）。 | missing | 审定配对索引 |
| `check_tbx_quality.py` | TBX 样本数据质量校验（064 T177／EP-02）。 | missing | TBX 样本质量 |
| `check_term_concepts.py` | 术语概念层校验（ADR-0084 D5=B）：新登记术语必须同时有概念行。 | missing | 术语概念层 |
| `check_term_pool.py` | 候选池术语性门禁（specs/050 口径层）：防提取噪声回归 + 自动预筛可追溯。 | missing | 候选池术语性 |
| `check_terms.py` | 术语一致性检查器（specs/002 FR-001..005；ADR-0012/specs/008 扩展双表；ADR-0036 词汇表并网）。 | ported | sep check terms |
| `registry_azsort.py` | 登记册 A–Z 分节重排（术语表 / 人名表，specs/008 配套设施）。 | missing | 登记册 A–Z 重排 |
| `term_audit.py` | 两登记册全量逐条审阅驱动器（specs/008-terminology-campaign US-3）。 | missing | 两登记册逐条审阅 |
| `term_coverage.py` | 术语落地全覆盖核验（specs/008 常态流程，2026-10-31）。 | missing | 术语落地覆盖 |
| `term_flow.py` | 术语落册统一流水线（specs/008 常态流程优化，2026-11-01）。 | missing | 落册流水线 |
| `term_grade.py` | 候选池全量 A/B/C 分档提议（specs/050 §6；rules/03 分档裁定的机器提议半）。 | missing | 候选池分档 |
| `term_harvest.py` | 逐篇遍历 en/ 全库提取术语/人名候选（specs/008-terminology-campaign US-1）。 | missing | 候选提取 |
| `term_pairing.py` | 审定引用配对判据的共享实现（ADR-0088，2026-11-26）。 | missing | 审定引用配对 |
| `term_prescreen.py` | 候选池自动预筛（specs/050 治标）：对 term-pool.json 的 new 候选逐条判非术语， | missing | 候选预筛 |
| `term_relations.py` | 三表术语关系审计（specs/008 常态流程，2026-10-31）。 | missing | 三表术语关系 |
| `term_tbx.py` | 术语表导出／校验／迁移样本（TBX-Core；GB/T 44227-2024 MOD ISO 30042:2019；ADR-0086／ADR-0094）。 | missing | TBX 导出/校验（069 正本） |

## T037 术语在线与浏览器通道

| 文件 | 用途 | Rust 现状 | 备注 |
| ---- | ---- | ---- | ---- |
| `cnki_query.py` | 译名查证驱动器（specs/008-terminology-campaign US-2，ADR-0012 依据优先级）。 | retire | CNKI 通道已禁用，不迁 |
| `termonline_token.py` | 术语在线（termonline）localStorage token 解密工具（specs/008 P0 破译辅助）。 | missing | 术语在线 token 解密（ctypes DPAPI） |
| `tl_browser_batch.py` | termonline 审定名词库·浏览器通道批量查询（specs/008 第六轮标准流程）。 | missing | 术语在线浏览器通道 |
| `tl_crawler.py` | 术语在线·审定名词库爬虫（编程式 HTTP 抓取，不做页面点击）。 | missing | 术语在线 HTTP 爬虫 |
| `tl_jwt_crawl.py` | 术语在线·JWT 直连爬虫（ADR-0074）：无浏览器 profile，裸 JWT 发 allSearch 落凭证。 | missing | 术语在线 JWT 直连 |

## T038 生成器与运维

| 文件 | 用途 | Rust 现状 | 备注 |
| ---- | ---- | ---- | ---- |
| `bench_check_all.py` | T065 基准：`sep check --all` 与等效 Python 门禁集的 P50／P95／峰值内存。 | missing | 性能基准 |
| `campaign.py` | 全局统计表与批次调度（specs/005 parallel-design，2026-10-27 用户指令）。 | missing | 批次调度统计 |
| `clean.py` | 本地垃圾清理器（ADR-0003）：删除工作区中未跟踪的缓存与临时文件。 | ported | sep clean 与 clean --cache |
| `mandatory_backfill.py` | 强制集存量回补（specs/052，ADR-0075）：按现行判据重算，据实记 pass/fail。 | missing | 强制集回补 |
| `standards_table.py` | 从 rules/standards.json 的 cited 层生成 rules/README.md 标准表（ADR-0083）。 | missing | 标准表生成 |
| `sync_guard.py` | 双机同步护栏（ADR-0028）：pull 判弃自检与积压自查。 | missing | 双机同步护栏 |

## T039 共享库

| 文件 | 用途 | Rust 现状 | 备注 |
| ---- | ---- | ---- | ---- |
| `axis_lib.py` | 六轴质量工序共享库（ADR-0079；q1–q6 的共同底座，非 CLI）。 | partial | 六轴共享库；axis.rs 已覆盖保护/分句/引号等 |
| `common.py` | 管线公共设施：路径、UTF-8 无 BOM 读写、SHA-256、写后读回自校验。 | partial | Rust std/sha2/serde 已替代主要能力 |
| `naming_lib.py` | 命名登记表读取与别名解析（ADR-0080）。 | missing | 命名登记与别名 |
| `net_guard.py` | 外部链接的公网可达性护栏（链接检查器用，2026-11-28 安全审计）。 | missing | 公网可达性护栏 |
| `register_lib.py` | 登记册共享解析/折叠库（specs/033）。 | missing | 登记册解析/折叠 |

## T041 Python 退役

| 文件 | 用途 | Rust 现状 | 备注 |
| ---- | ---- | ---- | ---- |
| `__init__.py` | - | retire | Python 包标记，随 Python 退役删除 |

## T040 测试与黄金（82＋2）

* golden：2 件——`tools/golden/fixtures/fake_tool.py`、`tools/golden/run_golden.py`
* tests：82 件——`tools/tests/__init__.py`、`tools/tests/test_adr0063.py`、`tools/tests/test_axis_gap_cases.py`、`tools/tests/test_biblio_audit.py`、`tools/tests/test_catalog_drift.py`、`tools/tests/test_check_academic.py`、`tools/tests/test_check_all.py`、`tools/tests/test_check_doc_size.py`、`tools/tests/test_check_images.py`、`tools/tests/test_check_junk.py`、`tools/tests/test_check_layout.py`、`tools/tests/test_check_math.py`、`tools/tests/test_check_math_zh.py`、`tools/tests/test_check_pairs_rules.py`、`tools/tests/test_check_prose.py`、`tools/tests/test_check_quotes.py`、`tools/tests/test_check_stages.py`、`tools/tests/test_check_style.py`、`tools/tests/test_check_summary_headers.py`、`tools/tests/test_check_summary_nav.py`、`tools/tests/test_check_tables_images.py`、`tools/tests/test_check_taskfile_invariant.py`、`tools/tests/test_check_terms.py`、`tools/tests/test_check_terms_person_terminal.py`、`tools/tests/test_check_v2.py`、`tools/tests/test_cite_audit.py`、`tools/tests/test_clean.py`、`tools/tests/test_cnki_query.py`、`tools/tests/test_common.py`、`tools/tests/test_compare.py`、`tools/tests/test_divergence.py`、`tools/tests/test_doc_shape.py`、`tools/tests/test_en_integrity.py`、`tools/tests/test_en_patch_pool.py`、`tools/tests/test_en_patch_reverse.py`、`tools/tests/test_en_patches_dir.py`、`tools/tests/test_en_source_audit.py`、`tools/tests/test_fetch_all.py`、`tools/tests/test_fetch_audit.py`、`tools/tests/test_fetch_entry.py`、`tools/tests/test_format_closure.py`、`tools/tests/test_gen_en_summary.py`、`tools/tests/test_golden.py`、`tools/tests/test_governance.py`、`tools/tests/test_greek_style.py`、`tools/tests/test_logic_scope.py`、`tools/tests/test_mandatory_backfill.py`、`tools/tests/test_measure_audit.py`、`tools/tests/test_mech_audit.py`、`tools/tests/test_model_registry.py`、`tools/tests/test_naming.py`、`tools/tests/test_patch_codec.py`、`tools/tests/test_progress.py`、`tools/tests/test_punct_audit.py`、`tools/tests/test_qa_sample.py`、`tools/tests/test_qa_scorecard.py`、`tools/tests/test_rebuild_catalog.py`、`tools/tests/test_register_audit.py`、`tools/tests/test_register_lib.py`、`tools/tests/test_registry_azsort.py`、`tools/tests/test_risk_matrix.py`、`tools/tests/test_rust_parity.py`、`tools/tests/test_security_hardening.py`、`tools/tests/test_six_axis.py`、`tools/tests/test_stage_of.py`、`tools/tests/test_standard_monitor.py`、`tools/tests/test_sync_guard.py`、`tools/tests/test_t175.py`、`tools/tests/test_task_ops.py`、`tools/tests/test_tbx_quality.py`、`tools/tests/test_term_audit.py`、`tools/tests/test_term_concepts.py`、`tools/tests/test_term_flow_quotes.py`、`tools/tests/test_term_grade.py`、`tools/tests/test_term_harvest.py`、`tools/tests/test_term_pairing.py`、`tools/tests/test_term_prescreen.py`、`tools/tests/test_term_tbx.py`、`tools/tests/test_yuanwen.py`、`tools/tests/test_yuanwen_backslash.py`、`tools/tests/test_yuanwen_fidelity.py`

验收：迁 `cargo test`／黄金 runner 后，`python -m unittest` 不再作为门禁。

## 迁移顺序

按 070 任务书：T031（1.1）→ T032（转换器）→ T033（1.2 辅助）→ T034（1.3 交割）→ T035（检查/审计）→ T036（术语）→ T037（术语在线）→ T038（生成器/运维）→ T039（共享库）→ T040（测试）→ T041（删除）→ T042（零 Python 门禁）。
