# 变更日志

本文件记录 `sep` 工程与仓库工程治理变更，不替代词条内容变更记录。格式遵循 Keep a Changelog 1.1.0；版本遵循 SemVer 2.0.0。

## [Unreleased]

### Added

- 2027-01-02 审计第一批残余收口（ADR-0161；089 SEP-012／SEP-004）：`sep check style` 增 `--all`（词条作用域，复用 `pairs::collect_all`，目录读取／目录项 IO 错误 fail-closed 归 3）并作为独立门键 `style`（运行串 `state/sep check style --all`）进入 `sep check --all`／`--list-gates`／CI 门禁矩阵（门数以 `--list-gates` 实时输出为准）；词条集合存量仅 `zh/d/digital-art.md` 一处 `no-text-fence`（上游 ASCII 图 ` ```text ` 照录）已改无语言标注围栏；新增 `sep check netbuild --weeks 4` 周净构连续绿周机检（GitHub API 在线／`--runs-file` 离线双通道，`status`＝`stable`／`accumulating`／`failing`／`stale`／`no-runs`，`--strict` 供达标认证）并接入 `netbuild-weekly.yml`。
- 2027-01-01 方法论 v3.4.0 参考副本同步（ADR-0162）：上游新增 3 条语言语义告警规则（登记册 78 条）、移出 `AI-033`～`AI-038` 高基线连接词并立独立 AI 味检测规格；参考副本 `references/`／`assets/` 与源仓逐字节一致，不改宿主门禁。
- 2027-01-01 任务 reopen 与 clear 两步组合契约对齐（ADR-0163）：现行 Rust CLI 无 `--clear` 旗标，统一 `AGENTS.md`、`rules/04`、`rules/README.md` 与 `contracts/cli.md` 为 `reopen`＋`task clear` 两步（仅 T6 置空，对齐 ADR-0151 分级）。
- 2027-01-01 密度基线两条存量清零与未舍入判定（ADR-0164／specs/097）：`axiom-choice`“一个”123→5（0.48/千 units）、`japanese-aesthetics` 破折号计数 80→27（2.09/千 units），`rules/density-baseline.json` 清空；`sep check density` 阈值与棘轮比较改用未舍入原始比值；两篇任务 `state` 与 `steps` 不变，顶层 `evidence` 补记单审凭证。
- 2027-01-01 规则登记册下沉批次 2（style）与 prose 跨表补全（ADR-0165／specs/098）：`sep check style` 输出 `registry_rule`（精确对应，非专条/方向相反项不映射）与 `registry` 元数据；`sep check prose` 跨表补齐 `plural-men`／`exists-there`／`chenggong-de` 至 11/11；计数与退出码不变，黄金 `check_style` 重录核验。
- 2027-01-01 规则登记册下沉批次 3（punct）（ADR-0166／specs/099）：`sep audit punct` stdout 样本增 `registry_rule`（按发射点逐实例映射）与 `registry` 元数据；`--init` 报告与 `--out` 格式不变；`punct_audit` 黄金重录并完成非目标样本零变化核验。
- 2027-01-01 方法论 v3.3.0 参考副本同步（ADR-0159）：参考副本升至 v3.3.0（`punct.dash.density`／`style.yige` 独立硬门 6.0/千 N 单位、`E_DASH_DENSITY`／`E_YIGE_DENSITY`、`min_units=500`；AI 味检测解耦；证据登记册 §8 记四份去 AI 味开源技能调研）；`references/`／`assets/` 与源仓逐字节一致，不含 `scripts/`／`tests/`。
- 2027-01-01 宿主密度独立硬门与门禁接入（ADR-0160／specs/096）：`sep check density` 读破折号与“一个”双阈值，按 N 单位（汉字＋西文词＋数字串）判定，超线报 `E_DASH_DENSITY`／`E_YIGE_DENSITY` 退出 1；`--all` 排除生成物与 `zh/qian-yan`／`zh/guan-yu`／`zh/fang-fa-lun`；`rules/density-baseline.json` 登记两项既有存量（`axiom-choice` yige 11.53、`japanese-aesthetics` dash 6.21）作棘轮；`density` 接入 `sep check --all`／`--list-gates` 与 CI 矩阵；`rules/02` 增两项独立硬上限（语义修复不变）；AI 味检测仍 info 线索、后续另立。
- 2027-01-01 方法论 v3.2.1 参考副本补遗同步与密度候选语义复核（ADR-0157）：参考副本升至 v3.2.1（scripts 引用纯文本后 references／assets 与源仓逐字节一致；密度基线、脚本 README 补代码）；`sep check density --all` 唯一边界候选 `zh/qian-yan/ri-zhi-yu-bian-ji-gui-hua-1.md`（6.87/千字）经复核为工作记录列表分隔符，判 false-positive，不修改正文；密度检查保持 info-only。
- 2027-01-01 方法论 v3.2.0 参考副本同步（ADR-0155）：新增规则登记册 `assets/rules/rule-registry.json` 与派生 `references/09-appendix/07-rule-registry.md`；破折号族归一为 `punct.dash.form`／`function`／`density`／`repair`，SEP-CN `specs/015` 的 6/千字收为 `punct.dash.density` 的默认 info 级复核线（不判错）；新增 M-42 量词“一个”密度与 `yige_per_1000` 指标；不改宿主规则与门禁（Q5 不变）。
- 2027-01-01 方法论 v3.1.0 参考副本同步（ADR-0154）：`rules/reference/translation-methodology/` 升级为 v3.1.0（检查器扩展与退出码／JSON 对齐、账本 v3、LLM 评判与 QE 规范、证据登记册、标准条款照录、提示词与词表；移除 AI 披露与登记条款）；不含 `scripts/`／`tests/`，文档 Python 调用改为指向源仓。
- 2026-12-31 方法论 v3.0.0 对齐与工程治理修订（ADR-0150）：复核独立性统一为 ADR-0103；`rules/04` 增开工询问／证据四件套／采纳裁剪登记；`rules/09` 增 P0–P10 映射；参考副本升级为同源 Agent Skill 布局；`Cargo.toml` 开发构建 `debug = "line-tables-only"`＋第三方依赖 `debug = 0`；`sep clean` 的 `rust-target` 增 `llvm-cov-target`、超预算只告警不改退出码；`CITATION.cff` 增许可分层说明；文档门数改为以 `sep check --list-gates` 为准。
- 2026-12-31 WIP 补遗审计整改（ADR-0152）：撤回 `rust-live` 的 `--all`／CI 矩阵接线（保留 `sep check rust-live` 独立子命令）；恢复 `relations` 多义发现器召回（非并列键的多译法＋同键多行）；`i_c_writeplan.js` 支持 `--date=`；参考副本移除 `scripts/`／`tests/` 并去文档 Python 调用以过零 Python 门禁；提交 `p13_*.js`／`d137_recheck.js` 与 `results/az/c/*.tsv`。
- `sep check golden`（ADR-0135，2026-12-27）：黄金回放入门禁矩阵（门数动态以 `sep check --list-gates` 为准），本地 `sep check --all` 与 CI 同源；回放标志改线程局部（`--all` 并行时不影响其他门的报表写盘），案例回调 `check golden`／`check --all` 显式失败。
- 规程（ADR-0135）：开工查 main 最近 CI 结论、红则先修红；新增根级目录、迁移冻结面或改检查器后推送前必跑 `sep check --all`（`AGENTS.md` 开工与收工、`rules/05/ci-workflows.md`、`rules/05/rust-engineering.md` R4.3）。
- `rules/adr/0136-I组并行只读裁定常设授权.md`：073-I 组只读裁定切片常设并行授权（修订 ADR-0034 适用边界；写库仍由主代理单线程并逐条核对，073 关闭即失效）。
- 070 W6：根 workspace、`sep-core` lib＋bin 结构、统一 profiles／lints／dependencies（ADR-0108）。2026-12-31（ADR-0147）：补 `[profile.dev] debug = 1`、`proptest` 上移 `[workspace.dependencies]`。
- 070 W6：标准登记册新增软件工程与供应链安全域；登记 SPDX 3.0.1 与 ISO/IEC 5962:2021（C68／C69）。
- 070 W6：结构、工具链、依赖与供应链、缓存与产物治理 4 份 ADR（0108–0111）。
- 2026-12-31 全量审计整改（二）（ADR-0147）：清理策略单一事实源 `rules/clean-policy.json`（clean/junk 共用、预算 MiB、仓外缓存只报不删、`--force` 清 debug/incremental 保留 release）；CI 缓存收敛为只缓存 cargo registry 并补全指纹；新增周净构 `netbuild-weekly.yml`；`release.yml` SemVer tag 校验、`format.yml` 冻结面排除、Auto-Assign 权限修正；一批门禁与写入 fail-closed（terms 空册、citation-overlap、divergence、doc-shape、term-concepts、collision-parity、task advance/clear/create、link_cache TTL、qchain gate、TBX XML 字符校验与审计事件、原子写统一）；发布件体积进 CI 告警。
- 开源治理文件：GOVERNANCE、CODEOWNERS、issue／PR 模板、CITATION、LICENSES、NOTICE、DEPENDENCIES。
- CI 覆盖率作业：`cargo llvm-cov` 生成 lcov 报告并上传产物；行覆盖最低门按 `specs/080` 逐级上调：46%（2026-12-14 初值；CI Linux 实测 46.13%）→52%（2026-12-15 实测 61.70% 后上调）→56%→60%（2026-12-16，各级连续两次 CI 绿后上调）→70%（2026-12-25）→**80%**（2026-12-27，073-K2 终级目标达成，CI 连续两次实测 ≥80.48%，见 `specs/080` `k2-coverage.md`）。
- `specs/080` 覆盖率补测第一波：新增约 130 例单测（覆盖 checks、termbase、assembly、merkle、patch_pool、summary_sync、campaign、catalog_snapshot 等模块），本地行覆盖 51.75%→73.60%。
- 080 补遗（2026-12-16）：`termbase/harvest` 10 例、`fetch/all` 4 例、`assembly/cli` 8 例、`yuanwen` 7 例、`assembly/reassemble` 2 例；并补 B3.1 判官对齐回归。
- 080 补遗（2026-12-19）：`termbase::flow` 4 例、`termbase::relations` 3 例、`summary_sync` 6 例；`termbase::tbx_export` 6 例、`checks::biblio` 3 例；本地行覆盖率续升。
- `sep clean --cache`：`state`（运行报告）与 `script`（会话草稿）改为逐文件保留期清理（删过期、留新、回收空目录），报告新增 `eligible_files`／`eligible_bytes`。
- `sep check python-zero`（073-A3.8；ADR-0126）：防 Python 面复发门（`tools/**/*.py` 不许存在、`specs/**/*.py` ⊆ 冻结清单、活跃文档无 Python 调用命令）；取代原 CI `unittest` 过渡门并进入 `check --all` 门禁矩阵。
- `sep check toc-titles`（073-A3.6）：`specs/059 recheck.py` 迁 Rust（P1–P8／P11d 旧影子／P13／P14 标题层复算）。
- `sep phase12`（073-A3.6）：`specs/062 phase12.py` 迁 Rust（`--fetch/--no-fetch`／`--config`／`--limit`／`--only`／`--no-convert`／`--rebuild-b3`／`--no-write`；补齐阶段 1.2 编排，`--rebuild-b3` 的 B 族账本未迁部分显式 `W_B3_LEDGER` 告警）。
- `sep audit citations scan|build|mirror|check`（073-A3.6）：`specs/073 citations_ledger.py` 迁 Rust，Q 层引文台账正本与 060 镜像维护、校验。
- `specs/073-residual-consolidation/results/a3-6-report.md` 与 `a3-6-specs-scripts.tsv`：A3.6 脚本退役分析与处置表入库；收口处置见 `a3-6-final-disposition.tsv`／`a3-6-close-report.md`。
- Rust 测试 `sep-core/tests/term_collision_notes.rs`（6 例）与 `sep-core/tests/d7_closure.rs`（5 例）：`specs/058 term_collision_notes.py` 与 `specs/073 d7_check.py` 迁为集成测试（撞形记录体例 430 行／D7 双向闭包 27 组等基线断言）。
- `sep audit py-manifest [--write] [--out]`（073-A3.7 复核整改）：历史 `specs/**/*.py` 冻结清单生成／校验自 Python 迁 Rust；删除 `specs/073-residual-consolidation/bin/a3_7_manifest.py`，`specs/**/*.py` 463 件与清单 463 行严格 ⊆；输出与旧 Python 逐字节一致。
- `sep task backfill-fields [--go] [--drop-legacy]`（073-A5.6 复核整改）：任务账 `zh_docs`／`scope_files` 回填与旧 `zh_doc` 清理（1,876 任务 `zh_doc` 0 残留、`scope_files` 全量覆盖，幂等）。
- `sep-core/tests/a_group_evidence.rs`：A5.1／A5.2／A5.6／A1.5／A1.6 证据防回归 4 例；`task::tests::backfill_fields_populates_scope_and_drops_legacy` 1 例。
- `sep check render-artifacts --exclude <dir>`（可重复；073-C1 复核整改）：G29 中文硬门一次扫 `public` 并排除 `en`／`zh`，补覆盖根级 `index.html`／`404.html`；`render-artifacts` 增根级测试。
- `sep audit citations build --admit`（073-F1 复核整改）：默认 fail-closed 拒绝未裁新条目；`--admit` 以 `pending` 入账，20 必填字段与枚举校验、人工 `quote_lang`／`origin_lang` 保护、`refreshed` 统计与 F3 canonical hash＋`norm_hash`。
- `sep check termbase-parity`（073-B3 T048）：本地可选 TBX parity（terms／persons 各查 idempotent／render／check-md，缺 TBX 显式 skipped；不入 `--list-gates`／CI 矩阵）。
- `rules/adr/0129-术语指纹算法与profile版本规则.md`（B4 TBD-08）；标准基线 v2（`specs/069-tbx-standardization/results/standards/baseline.tsv`，19 条官方 URL／阶段／日期校正）；`specs/073-residual-consolidation/results/{a0-0b,b,c,d,f,h}-*.md` 复核整改证据。
- `sep catalog build-mulu`（2026-12-21）：mu-lu-s 归类账重建自 Python `check_catalog_network.py --build-mulu` 迁 Rust（`zh/mu-lu-s.md` → `baseline/mulu-map.json`：rows＋fixed_rows／head／tail 同式，对旧账逐字节复现；`sep check catalog-network` 非 `--gate` 提示改指该命令）。

### Changed

- 2027-01-02 退出码、清理 IO 与构建供应链残余收口（ADR-0161；089 SEP-037／051／054／055）：`sep-core/src` 全部 46 处 `Envelope::new` 数字退出码字面量改 `crate::EXIT_*` 常量（数值不变，不影响 golden 与外部脚本），新增 `sep-core/tests/exit_code_contract.rs` 静态扫描禁裸数字回潮；`clean` 非缓存与缓存扫描的 `read_dir`／`symlink_metadata`／`modified` 错误显式收集（干跑入 `scan_errors` 告警、`--go` 入 `failures`），空目录回收仅豁免 `DirectoryNotEmpty`；`Cargo.toml` release profile 增 `trim-paths = "all"`，`.cargo/config.toml` 增 `SOURCE_DATE_EPOCH` 默认值（可覆盖），`netbuild-weekly.yml`／`release.yml` Linux 腿经 `RUSTFLAGS` 显式 `--remap-path-prefix`，CI 各腿断言 `rustc -vV` host 三元组（不在共享配置写死 `build.target`，防产物落 `target/<triple>/` 与 Linux 交叉编译）；CI `cargo-deny` 钉 `0.22.3` 与本机一致，`DEPENDENCIES.md` 迁入 `sep-core/`（同步 `rules/01`、`rules/layout.json`、`REUSE.toml`、`python_zero` 活跃文档清单），废止裸 `cargo tree -d` 判据、重复版本硬判据统一为 `cargo deny --locked check bans`。
- 2027-01-01 发布链与 CI 工程治理（D02／D04／D06／D16／D18／D19）：`release.yml` 重构为 validate／build／publish 三阶段并增 Windows LLVM 原生 gnullvm 发布腿（Linux x86_64＋Windows x86_64-pc-windows-gnullvm 同归档、逐平台构建信息与哈希、双平台 attestation）；Syft v1.57.2 改用官方发布包＋SHA-256 校验直装；`catalog-drift.yml`／`en-roundtrip.yml`／`upstream-drift-scan.yml` 补 cargo registry 缓存与指纹键；`Cargo.toml` release profile 增 `opt-level="z"`＋fat LTO，实测发布件 8,375,808 B（7.99 MiB，10 MiB 预算内）且 CI/release 超限即硬失败；`format.yml` 的 lint 工具改 `.github/lint-tools` 锁定 Bun 1.5.0＋`bun.lock`（`--frozen-lockfile`），`create-pdf.yml` 改 `.github/requirements-pdf.txt` 哈希锁＋`pip install --require-hashes`，`taiki-e/install-action` 显式 `checksum: true`＋`fallback: none`；`rust.yml`／`checks.yml` 增 `pull_request` 触发；README 与 CI 规则同步 53 例黄金、现行门禁与 action 白名单表（18 仓库／20 钉版规格）。
- 2027-01-01 CI 运行器与超时基线：全部 workflow 的 Ubuntu 腿显式钉 `ubuntu-26.04`（不再用 `ubuntu-latest`）；补齐缺失的 job 级 `timeout-minutes`（`Auto-Assign.yml` 5、`checks.yml` plan 15／gates 10、`catalog-drift.yml` 20、`codeql.yml` detect 5／analyze 30（原 360 收紧）、`format.yml` lint-pr 10／lint-en 15／fix 30、`release.yml` 30、`scorecard.yml` 15、`sonar.yml` 15）；`rules/05/ci-workflows.md` 运行时基线同步。
- 目录页分层（2026-12-28，用户裁定 2.8／2.9）：`zh/mu-lu-s.md` 顶部的“前言”“关于”两节移出分类目录（分类目录页只保留 A–Z 哲学分类树，正文与左 TOC 都不再出现这两个版式性标题），改列首页 `README.md` 新起的同名两节（`##` 级）。`baseline/mulu-map.json` 随源重建（`sep catalog build-mulu`，rows 1,887→1,877、fixed_rows 3,393→3,387，`order` 整体前移），`sep check catalog-network --gate` G1–G5 全绿（G3 逐行全等、G4 上游 1,877 条 0 未映射／0 多余）。
- 073-Z4 D5／D7 现行复算（2026-12-20）：`d5_variants.py` 跳过依据列“删亦作”历史注记（13 个误报形退出），D5 现行 289 形 0 未判；D1 49／D6 334／D3 27 判例（现行 25 组）刷新，`d7_closure` 常数同步 49／289／334。
- 073-F1 B3 收口（2026-12-20）：24 条 `editorial` 引文逐条核，原待核项清零；`c-grice-001`（Carlyle 1824）与 `c-personalism-001`（Boethius Loeb 1918）改 `published`，另修订 2 条英译；22 条 `editorial` 按 q1-cite C-4 保留 `to_verify` 标记；Q 层 75 分布 41／8／4／22，镜像 `7084a5ce2efa32f5` 与 check 绿。
- 073 D 组留项复核与 I32 收口（2026-12-20）：`专家知识` 回源判为跨概念同形（D5 R→C，289 形分布处置 106／改定 1）；`stare decisis` 无现行 `subjectField`，`《宗义摩尼鬘》` 书名误置待批；I32 按 profile 例外关闭（4,935 条人名条目实查一致，`check --idempotent` 绿），计数 119／70／49。
- 073 I33 L2 人名差集（2026-12-20）：`results/pool-l2.tsv` 8,325 行（`recorded=yes` 1＝Henry VIII／`no` 8,324，0 未分）；`sep-core/tests/i33_l2.rs` 逐行复算通过；不建行、不动终态，计数 119／71／48。
- 073 I31 别名归并复核（2026-12-20）：persons 多值 alias 5 条与两表 key／alias（含剥括注简形）交叉核零冲突；`sep-core/tests/i31_alias.rs` 1 例通过；计数 119／72／47。
- 073 E3 T054 L4 引文层（2026-12-20）：7,619 条 0 未分（转 Q 22／留池 7,597）；`pool-l4-q.tsv` 与 `pool-l4-manual.tsv` 一致；`sep-core/tests/e3_l4.rs` 通过；E 组 1／5，计数 119／73／46。
- 073 E2／E4 验收复核（2026-12-20）：E2 L3 20,140 条三态（in_catalog 1,165 有正文用例；deferred 18,926；registered 49）；E4 L5 5,294 条五态（new_candidate 2,768 有 owner/date；und 100 条复核 68／32）；`sep-core/tests/e2_l3.rs`、`e4_l5.rs` 通过；同日用户裁定选 2 重开补写库：E2／E4 改部分完成（待 E2 1,165 书名汉译／登记、E4 68 补列＋2,768 新登记写 TBX），E 组 1／5，计数 119／73／46。
- 073 I 组以外全量复核（2026-12-20）：F1 22 条 `editorial` 按 q1-cite C-4 恢复 `to_verify` 标记，镜像 `ledger_sha=7084a5ce2efa32f5`；补正 spec／069 tasks／任务书／任务清单／C2 报告／D6 终态／H1 边界状态；计数不变 119／75／44。
- 073 E1 B_check 492 核证（2026-12-20）：`pool-l1-batch20`（100：A 91／C 9）与 `batch21`（392：A 383／C 9）并入 `pool-l1-final.tsv`，B_check 清零；final 3,006＝A 1,021／C 1,894／I 51／W 35／R 5；E1 余 1,631 条 term_shape；`sep-core/tests/e1_l1.rs` 通过。
- 073 E1 term_shape 首批 batch22（2026-12-20）：`pool-l1-batch22`（100：A 39／C 51／I 3／W 3／R 4）并入 `pool-l1-final.tsv`；final 3,106＝A 1,060／C 1,945／I 54／W 38／R 9；E1 余 1,531 条 term_shape；`e1_l1` 测试更新通过。
- 073 E1 term_shape batch23（2026-12-21）：`pool-l1-batch23`（100：A 38／C 40／I 1／W 10／R 11）并入 `pool-l1-final.tsv`；final 3,206＝A 1,098／C 1,985／I 55／W 48／R 20；E1 余 1,431 条 term_shape；`e1_l1` 测试更新通过。
- 073 E1 term_shape batch24（2026-12-21）：`pool-l1-batch24`（100：A 40／C 43／I 4／W 6／R 7）并入 `pool-l1-final.tsv`；final 3,306＝A 1,138／C 2,028／I 59／W 54／R 27；E1 余 1,331 条 term_shape；`e1_l1` 测试更新通过。
- 073 E1 term_shape batch25（2026-12-21）：`pool-l1-batch25`（100：A 45／C 44／I 3／W 6／R 2）并入 `pool-l1-final.tsv`；final 3,406＝A 1,183／C 2,072／I 62／W 60／R 29；E1 余 1,231 条 term_shape；`e1_l1` 测试更新通过。
- 073 E1 term_shape batch26（2026-12-21）：`pool-l1-batch26`（100：A 35／C 45／I 5／W 4／R 11）并入 `pool-l1-final.tsv`；final 3,506＝A 1,217／C 2,117／I 67／W 64／R 41；E1 余 1,131 条 term_shape；`e1_l1` 测试更新通过。
- 073 E1 batch22–26 复核补遗（2026-12-21）：变体比对补正 `Identity relations`、`Regress Arguments`、`microorganisms` 3 条为 `R_registered`；记录 9 组同概念异形 A 译名对供写库归并。
- 073 E1 term_shape batch27（2026-12-21）：`pool-l1-batch27`（100：A 33／C 53／I 2／W 11／R 1）并入 `pool-l1-final.tsv`；final 3,606＝A 1,250／C 2,170／I 69／W 75／R 42；E1 余 1,031 条 term_shape；`e1_l1` 测试更新通过。
- 073 E1 term_shape batch28（2026-12-21）：`pool-l1-batch28`（100：A 38／C 48／I 6／W 5／R 3）并入 `pool-l1-final.tsv`；final 3,706＝A 1,288／C 2,218／I 75／W 80／R 45；E1 余 931 条 term_shape；`e1_l1` 测试更新通过。
- 073 E1 term_shape batch29（2026-12-21）：`pool-l1-batch29`（100：A 42／C 45／I 3／W 4／R 6）并入 `pool-l1-final.tsv`；final 3,806＝A 1,330／C 2,263／I 78／W 84／R 51；E1 余 831 条 term_shape；`e1_l1` 测试更新通过。
- 073 E1 term_shape batch30（2026-12-21）：`pool-l1-batch30`（100：A 33／C 48／I 6／W 6／R 7）并入 `pool-l1-final.tsv`；final 3,906＝A 1,363／C 2,311／I 84／W 90／R 58；E1 余 731 条 term_shape；`e1_l1` 测试更新通过。
- 073 E1 term_shape batch31（2026-12-21）：`pool-l1-batch31`（100：A 35／C 51／I 3／W 7／R 4）并入 `pool-l1-final.tsv`；final 4,006＝A 1,398／C 2,362／I 87／W 97／R 62；E1 余 631 条 term_shape；`e1_l1` 测试更新通过。
- 073 E1 term_shape batch32（2026-12-21）：`pool-l1-batch32`（100：A 25／C 50／I 9／W 12／R 4）并入 `pool-l1-final.tsv`；final 4,106＝A 1,423／C 2,412／I 96／W 109／R 66；E1 余 531 条 term_shape；`e1_l1` 测试更新通过。
- 073 E1 term_shape batch33（2026-12-21）：`pool-l1-batch33`（100：A 75／C 15／I 0／W 0／R 10）并入 `pool-l1-final.tsv`；final 4,206＝A 1,498／C 2,427／I 96／W 109／R 76；E1 余 431 条 term_shape；`e1_l1` 测试更新通过。
- 073 E1 term_shape batch34–38 收口（2026-12-21）：batch34–38 共 431 条并入 `pool-l1-final.tsv`；final 4,637＝A 1,784／C 2,516／I 100／W 111／R 126；复核补正 `neo-liberalism`、`post-modernism`、`Neo-colonialism` 3 条为 R；`suggest=B_check` 4,348 全清零、term_shape 剩余 0；E1 人工复核阶段完成，待 E5 写池；`e1_l1` 测试更新通过。
- 073 E5 写池收口（2026-12-21）：`e5_pool.py --write` 写后池 SHA `bbed9841ec62bfc185ff409a29acb06f85ffb7d45163e355d0408d8ee332febc`；57,099 条 layer／triage 全量落盘（L1 15,721／L2 8,325／L3 20,140／L4 7,619／L5 5,294；triage deferred 42,070／done 1,784／person_line 8,663／queued 3,933／registered 349／work_line 278／q_layer 22）；E1／E5 完成，E 组 3／5，合计 119／75／44；新增 `e5_pool.rs` 测试通过。
- 073 E4 68 条原文列补写（2026-12-21）：新增 `sep termbase set --field source_lang` 白名单字段（写后自动 check，单测覆盖）；按 `l5-und-review.tsv` 写入 68 条 `assign_term`／`assign_lang` 并刷新 `zh/shu-yu-biao.md`；`e4_l5.rs` 增 TBX 防回归断言；复核变体匹配 20 条 `new_candidate` 归 registered，E4 余 2,748 条新登记待判。
- `cargo fmt` 统一为 edition 2024／max_width 120；补齐 `.editorconfig`、`.gitattributes`、`clippy.toml`、`rustfmt.toml`。
- `check_academic` 跳过任意 `target/` 目录，避免构建产物中的第三方许可证 `.md` 被计为非词条文档。
- 升级 Cargo 锁文件中的补丁级依赖 25 项（tokio 1.54.2、rustls 0.23.49 等），并复跑测试／clippy／deny／门禁。
- `deny.toml` 精确豁免旧版 `windows-sys 0.61`／`windows-link 0.2`（anstream 1.0 与 tokio 的传递依赖分裂；新版仍受检，上游统一后删除）；允许集加 `unused-allowed-license = "allow"`，消除“允许但未遇到”告警。
- README／CONTRIBUTING 的旧 Python 命令更新为现行 `sep` 子命令。
- `cli/` 按域拆分（`check/fetch/term/catalog/journal/ops`）后补四域分发测试，含 `wrong_domain` 兜底。
- 规则：新增 ADR-0127（B3.1 判官复刻写盘链、引块空行规范形）；`rules/05/judgment-rights.md` 增“判官须复刻写盘链”条款；`rules/adr/README.md` 补登 0123–0127。
- 073-A3.4／ADR-0126 Python 面清零：退役根级 `pyproject.toml`／`uv.lock`／`.venv`（`layout.json` v4、`rules/01` 同步），移除 CI `checks.yml` 的 setup-python、`codeql.yml` 的 python 语言位、`sonar.yml` 的 4 条 python 规则键；ADR-0098 标 superseded（0126）。
- `yuanwen::citations`：链接作者名可匹配引文且为已有标记序列去重；`en/` 14 件相应重转换（`baseline/entries.json` sha256／cite_markers 同步）。
- `baseline/en-patches` 四个补丁重新生成 hunk 上下文，并经 `sep check en-patches --refresh` 重建 `INDEX.json`。
- 任务账统一 `zh_docs`／`scope_files`：`task::create` 单写并自动计算 `scope_files`，`task`／`taskfile`／`academic`／`backfill` 读取面切换；学术测试夹具任务 JSON 同步；`specs/064-flow-spec-audit/results/t174-archive-template.json` 的 `tasks/h/habermas.json` 归档 sha256 同步。
- `sep check --all` 门禁矩阵 27→**28 门**：`toc-titles`（目录标题与 P11 影子）正式入 `all.rs jobs/gates`；`sep check python-zero` 仍为末项。
- `termbase::write` 并键语义统一（from 键＋全部 from 别名去重合并，仅返回实际新增 `alias_added`／`aliasAdded`，新增 `skipped_aliases`）；审计追加失败不再静默成功（`E_AUDIT`／非零退出，注明 TBX 已落盘）。`citations_ledger` 校验按 20 必填字段／枚举／`pending` 问题；`citations.json` 当前 316 条（新增 2 条 B0 定性的 waived 候选，镜像 rebuilt）。
- 073 `tasks.md`／`ren-wu-shu-073.md`／`spec.md` 状态回填与计数刷新：2026-12-19 复核整改后 **65／119**（剩余 54；B3／D5／D7／F1／H1 标部分完成，见 rev 53 与各组 audit 报告）；`rules/05/ci-workflows.md`／`tools.md`／`specs/080` 门数同步 28。
- 上游目录同步（issue #73，2026-12-21）：`fetch catalog` 快照 `20261221T091620Z-contents.html`（main 1877／alias 653）；接入 `ibn-arabi-school`（伊本·阿拉比学派；`summary-add`＋`task create`，锚 after ibn-arabi）；2 件作者变更写入 SUMMARY／H1／mu-lu-s（`model-theory`、`william-champeaux`），`justice-bad-luck` 的 contents.html 作者拼写误（Rasmussn）不入中文显示侧、登记备查；`mu-lu-s` 补 `pseudo-scotus`；五门全绿，`sep check --all` 28/28，`sep golden --all` 53/53（重录 11 例）。

### Fixed

- 2027-01-02 审计第一批失败路径与契约收口（ADR-0161；SEP-004／SEP-037）：`v2.rs::check_archive` 读文件失败由 `unwrap_or_default()` 空字节改为显式错误（即使 `sha256` 恰为空字节摘要也不判绿）；`roundtrip-drift` 缺输入归 `EXIT_INPUT_MISSING`(2)、JSON 非法归 `EXIT_DATA_ERROR`(3)，`style` 的 `E_READ` 归 3，`citations_ledger`／`v2` 非零 envelope 补 `errors`；`netbuild-weekly.yml` 独立 `CARGO_TARGET_DIR` 移出检出树（`../target-netbuild`，修黄金 `check_junk` `root_hits` 0→2 红）且 4 周机检步骤仅工具／数据故障（rc=3）失败、历史判定只写 summary 与告警（避免失败历史自锁每周 run）；手动实跑 run `53189458514`／`53190778847` 成功，两次净构可执行文件 SHA-256 一致（`77faa5a9…efd44`），第二次运行在线判定 `accumulating`、`consecutive_green_weeks=1`。
- 2027-01-01 图片门禁收口（089 SEP-013）：`sep check images` 对 `kind=="link"` 的远端／绝对图片路径不再跳过（远端入硬拦、绝对入告警报告）；`html` 独有资产（`html_only`）纳入硬门，缺 `en/assets`／`html` 保持 fail-closed；带 `#/media/File:*` 片段的页面链接按资源路径判定，避免误报；补远端／绝对／`html_only`／缺 `en/assets` 回归测试。
- `sep check academic` 遍历排除表增 `translations`（2026-12-27）：`translations/` 迁移（ADR-0133 §2.3c）后 257 件外译本进入学术检查遍历面，`stats.nonentry` 由 0 变 257，黄金 `check_academic`／`check_academic_strict` 红、Rust 内核 CI 连红 8 个提交；补回归测试 `translations_dir_stays_outside_walk_scope`，黄金基准不重录。
- 升级 `pin-project-lite` 0.2.18 → 0.2.19，修复 yanked 依赖导致的 CI `cargo deny` 红。
- `specs/073-residual-consolidation/results/a-group-audit-2026-12-18.md` 复核整改：恢复 A5.1 `supplement-ledger-gap.tsv` 被 `926c2abfe` 覆写的 72／5 定性列（LF）并加测试；A5.2 重建 `catalog bundle`（`--write` 修复 3 件漂移，1,876 项与投影一致）；A1.5／A1.6 恢复被 `6c9a5153b` 覆盖的 `anchor-map.tsv`／`domain-draft.tsv`（9,168＋76＝9,244）；A2.8 口径按 ADR-0126 同步；A3.4 CI run 实测回填；A1.8 1,875 重钉注记。
- `sep-core/src/yuanwen/inline.rs` 的 rustfmt 红项（超长行折行，无语义变化）。
- `checks::catalog_network::find_zh_doc` 精确匹配分支切片错误（原返回链接文字残段而非路径，与 Python `re.search(...).group(1)` 不符）；已改为取路径段并补三级匹配测试。
- `sep clean --cache --go` 对已被逐文件清理回收的目标（如 `script/__pycache__`）不再报错，保持幂等。
- `sep check en-patches --refresh`：以 Rust 重生成 `INDEX.json`，取代已退役的 `specs/039` Python 生成器；`--root` 相对路径下 `git apply --check` 的补丁路径先规范化（Windows `\\?\` 前缀剥离）。
- `baseline/en-patches/` 四个补丁（P-001/002/003/005）的 hunk 上下文按当前 `html/` 重生成，`git apply --check` 全部可应用。
- `sep assemble roundtrip`（B3.1 判官）与现行转换链对齐：补 `normalize_markdown`、链接文字等值（ADR-0121/0122）、特殊表格渲染开关与词条宏表；全库 `en` 1,876 件复判 **1,876 不动点／0 残差（100%，2026-12-18）**。
- `yuanwen::inline`：宏展开后再折数学空白（不 trim），修复宏模板空格与源空格叠加造成的 7 件往返漂移。
- `assembly::reassemble`：空列表项标记（`*`／`5.` 行）按列表项往返；表内 `$$…$` 还原为“行内数学 + 字面 `$`”；`\_` 等转义标点占位符不再当空白（星号紧贴、em 内容 trim）。
- `yuanwen::render`：figlabel 落在原始 HTML 表格行内时星号用 `&#42;` 与表格消毒同形（zeno-elea 判例）。
- B3.1 判官 `notes.html` 路径由 `en/<slug>/notes.html` 改为上游包 `html/<slug>/notes.html`（原路径不存在，导致全库 1,310 件假红的主因）。
- reassembler 补归一器引入的字面 `\_`／`` \` `` 转义还原（原样透传会出现 `\\_` 计数漂移）。
- `yuanwen::render` 的 table 分支补回开标签属性（`class`/`id`）：原按 inner 重建 `<table>` 丢失属性，特殊表往返不等。
- `termbase::flow` 的 `bisect_insert` 跳过登记册表头行：修复人名等 ASCII 键插入时落在表头之前的问题（`| 键 |`／`| 原文 |` 码位大于 ASCII，原判据误命中表头）。
- `checks::images` 的 `norm` 保留前导 `..`：`--root ..` 等相对根下 `../../en/assets/…` 不再被静默解析成 cwd 相对路径（原 `out.pop()` 对空路径无效，导致 readable=0、75 件假悬空）；`sep check --all` 27/27 全绿。
- `yuanwen::normalize`：`>` 空行按空行处理（列表邻接不再插空行，引块单 `>` 成为规范形）；裸 URL 规则：排除 `[` `]` 避免把 `)[^footnote]` 吞入导致整段跳过；剥离尾随标点／不成对右括号时保留 suffix（`<url>).`），修复 MD034 及原规则会丢弃尾随 `,;:` 的文字层缺陷；空有序项标记（仅 `5.` 无尾随空格）纳入全 `1.` 归一，修复 MD029。经转换器重转 68 个受影响词条（69 个 `en/` 文件），`baseline/entries.json` 同步，`sep check en-lint --strict` 通过（073-A3.4 CI 红项修复）。
- `yuanwen::inline` 缺失本地条目链接按 ADR-0128 逐个按引用标题判定：显示 URL／引号标题／显示标题命中本地现存条目且非自指才改指本地，否则退回纯文字（URL 冒号写 `&#58;` 防自动链接并保 B3.1 往返）；A2.5c 缺失基线 30 行／19 目标清零，重生成 29 个 `en/` 源文件（34 处）。
- `checks::math` 全库检查把 `unescape(&md_norm)` 提到逐式循环外（语义不变；全库 2031s→126s，golden `check_math` 回到 600s 门限内）。
- 060-T1 遗留 golden 三条按现行行为重录：`grammar_audit`（G-7 规则移除）、`measure_audit`（M-2／M-4／M-6 误报排除）、`qchain`（action.md measure items 1→0）；`tools/golden/cases/*/expected.json` 与当前 Rust 行为一致。
- `sep-core/src/checks/{cite,measure}.rs` 补 `cargo fmt`（2026-12-17 CI Rust 内核格式门红项）。
- 壳站部署 36 断锚（2026-12-19 复核整改）：转换器 `notes.html` 任意子锚点经 `anchor_footnote_map` 归到所属脚注（`alternate`→note-2、`note24figa`→note-24），嵌套方括号 notes 链接转脚注；归档 URL 按 ADR-0128 本地化并丢弃旧 fragment；builder 继承非标题 `<p>`／`<div indent|figures>` id、标题键支持 TeX 命令宽松匹配与 `Bibliography`↔`References（引用注释）；25 条上游死锚逐条进入 `tools/linkcheck-ignore.txt` 与 `baseline/en-errata/en-errata.md` §二十七；本地重建 linkcheck `broken=0 ignored=29`、G29 根级扫描 2471 页 0 残留；壳仓 deploy run `50439295205`／quality `50439295170` success。
- 073 C2 v3 词表证据与判红：四器 `false_positive_list.errors` 非空返回 `EXIT_VIOLATION`＋`E_FALSE_POSITIVES`；`false_positives.rs` 9 例（通配／`any`／坏正则／缺 reason/date／缺表）、四器真实抑制回归 8 例；四处 golden `dynamic_fields` 清空并同步 v3／6 条 expected；证据 `c2-false-positives-v3-2026-12-19.json`。
- 073 D6／D1 原文列：`vijñaptimātra / weishi` 补 `Vijñaptimātra (विज्ञप्तिमात्र)`、`aspect(rnam pa) / ākāra` 补 `ākāra (आकार)`、`radical evil` 原文列置 `—`（依据列留痕）；`zh/shu-yu-biao.md` 重渲染；D5 `严谨性` 改判误报、`约翰·柯林斯` 留项关闭（`d7_closure` 增防回归测试，6 例）。
- 073 F1 证据与数据：`f1-disposition.tsv` 第 155 行 `c-ikhwan-al-safa-002` 修正为 `q/french`；`c-hermann-lotze-002` 改 `editorial`／`to_verify`，`c-brentano-001`／`c-henry-ghent-007` notes 标注非严格逐字；`baseline/citations/README.md` 计数同步（316 条、Q 75、B3 23 待核）。
- 依赖升级（dependabot 合并：fancy-regex 0.21、sha1 0.11、sha2 0.11、ureq 3.6、roxmltree 0.21.3）导致的 Rust 内核编译断：`fancy_regex::Captures<'_, str>` 泛型化（render／inline／macros／harvest 传 `body.as_str()`），digest 0.11 摘要输出改 `hex_lower()` 辅助（`LowerHex` 不再实现）。
- `specs/073-residual-consolidation/results/py-history-manifest.tsv` 随 078 复核 `audit.py` 改动刷新 `last_ref_date`（2026-12-08→2026-12-21），`python-zero` 门复绿。
- 链接检查（issue #74，2026-12-21）：`.github/lychee.toml` `include_verbatim = false`（代码块示例 URL 不检）、`exclude_path` 增 `specs/*/results/` 与 `tools/golden/fixtures/`、两条实测死链（angelfire 上游 OIR／pdaniell.org）逐 URL 带理由 exclude；`CONTRIBUTING.md` `PROGRESS.md` 链接改 `zh/PROGRESS.md`；ADR 0048／0049／0063／0074 与 reference 两件的旧路径链接改指现行 `rules/05/*`、`rules/08-intent-first.md`、`rules/03-terminology.md`；`zh/guan-yu/bian-wei-hui.md` 三条人物主页更新为现行 URL；`specs/001` 日志占位链接改行内代码。
- `checks.yml` 的 python-zero 作业补全 git 历史（`if: matrix.key == 'python-zero'` 后 `git fetch --unshallow`）：078 复核新增的 `py-history-manifest` 内容校验依赖 `git log` 聚合的 `last_ref_date`，浅克隆下 git 把根提交当全量新增、全部行算成 HEAD 日期而假红；其余 27 门保持浅克隆。
- 外链豁免（issue #83，2026-12-22）：`.github/lychee.toml` `exclude` 按 403／404／超时／TLS／5xx／300 六类逐 URL 带注豁免 109 条（`zh/guan-yu/bian-wei-hui.md` 编委会译稿占 65 条，不改译文）；`zh/shu-yu-biao.md` 5 行、`specs/025-standards-alignment/bin/README.md` 1 处、`zh/guan-yu/bian-ji-xin-xi.md` 1 处 URL 与全角标点粘连格式修复。
- TBX 回写与清单复算（2026-12-22）：`zh/shu-yu-biao.md` 5 行 URL 粘连修复改由 `sep termbase set --field source_ref` 写回 `baseline/termbase/terms.tbx` 后 `termbase render` 重渲染；`specs/073-residual-consolidation/results/py-history-manifest.tsv` 的 `trial.py` 行哈希改回 git LF 字节哈希（本机 CRLF 工作树曾让 `--write` 误算）；`rules/05/ci-workflows.md` 一处直角引号改弯引号。

- EN 互转漂移 issue #69（2026-12-24）：`assembly::reassemble` 修复五族回归——自动链接还原为文字 URL（含 `](` 跨度让位链接规则、链接文字内同律）、删除 `decode_md_entities` 不预解码实体、单希腊行内数学还原补边界空白（`\( \phi \)`）、`collapse_math_spans` 仅限带账（`macro_uses` 非空）、`<sup>`／`<sub>` 内全部映射键字符实体化；B3.1 全库 **1,877／1,877（0 失败）**；全量重建 B3.2 补集池并更新 `page-scan-all.json` 基线（pool **1,733**／gap 140／stale 0）；新增 `issue69_roundtrip_families` 回归用例；记录 `specs/053-en-template-audit/execution-log/2026-12-24.md`。

- 门禁与冻结清单收口（2026-12-24）：`sep audit py-manifest --write` 重生成 463 行（仓库重整压平历史后 `last_ref_date` 不可复算，全列更新为 2026-12-24）；`sep check doc-size` 改按 `git ls-files` 已跟踪 Markdown 扫描（未跟踪暂存目录不再令本地门禁与 golden 变红，与 `checks.yml` 干净检出同域；新增 `tracked_scope_ignores_untracked_md` 测试）；`sep check --all` **29/29** 全绿、`sep golden check_doc_size` 转绿、`cargo test --locked` **1248 passed／1**（仅余既有 `reassemble_matches_python_fixtures` 旧夹具差异）。

- 登记册表格断行（2026-12-28）：`termbase::render::flush_section` 追加模板未覆盖记录时，先暂存节末空行再插入，追加行落在表格内部而非空行之后；修复 `zh/shu-yu-biao.md` 25 处、`zh/ren-ming-biao.md` 4 处 Markdown 表格被空行截断（后续 `|` 行退化为段落）；两 MD 由 `sep termbase render` 重生成，断表 0，`render --check`／`check-md` 通过；新增回归测试 `appended_rows_stay_inside_table`（原 `appends_records_not_in_template_at_section_end` 只断言顺序，未查空行，故未捕获该缺陷）。

## [0.1.0] - 2026-12-01

### Added

- `sep` Rust 内核：判据检查、抓取、术语、目录、journal、任务与黄金回放。
- `sep clean --cache`：默认干跑、白名单、`.mimosa`／`target` 显式开关。
- 1.1／1.2／1.3 链的 Rust 迁移与 Python parity 证据。

[Unreleased]: https://github.com/taophilosophy/SEP-CN/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/taophilosophy/SEP-CN/releases/tag/v0.1.0
