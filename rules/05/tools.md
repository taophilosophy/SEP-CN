# 本地工具与配置

## Rust 迁移状态（070 W6 T068）

- 唯一账：`specs/070-full-rust-migration/results/tool-inventory.json`；2026-12-17 A3.2／A2.8／A2.3 收口后：盘上 `tools/*.py` **0 件**（非测试 0／golden 0／tests 0）；台账另记已删 **197 条**（含删除日期与提交）。防复发门 `sep check python-zero`（073-A3.8）拦住新增 Python。
- Rust 映射与分层规则：`rules/05/rust-engineering.md` §8；Tier A＋B 全迁，Tier C 分类留档，Tier D 只清理。
- 已迁并进门禁的代表：`sep check --list-gates`、`sep check v2`、`sep termbase extract|check|render`、`sep golden`、`sep clean --cache`、`sep catalog`、`sep journal`、`sep task`、`sep compare`、`sep stage`、`sep progress`。
- T068 新迁（独立命令，暂未入门禁矩阵）：`sep sync pull|status`、`sep check standard-monitor`、`sep check format-closure <路径>...`、`sep audit baseline [slug...]`、`sep check math [slug...]`、`sep check net-guard [--fetch] <url>...`（公网校验；`--fetch` 实发 HEAD/GET 并逐跳复核重定向）、`sep check en-source [--net] [--net-refresh] <slug>...`（外链活体检查缓存 `state/link_cache.json`）、`sep check prose <路径>... [--strict]`（2026-12-04 迁，全库 1917 件 parity 0 差异）、`sep audit biblio [slug...] | --all`（2026-12-04 迁，全库 1873 件逐字段全等，除 `ran_at`）、`sep check tables-images [--yuanwen] [--corpus <out>] [--gate]`（2026-12-04 迁，zh／yuanwen／corpus 三模式与 Python 全等）、`sep registry azsort [路径...] [--apply] [--allow-dirty]`（2026-12-04 迁，乱序副本写回与 Python 逐字节相等，守恒／幂等规则一致）、`sep registry pair-index [--out] [--std-out]`（2026-12-04 迁，主库 167947 条＋标准库 3911 条，records／by_key／en／cn 四部与 Python 全等）、`sep termbase coverage [词条...]`（2026-12-04 迁，14 个非存根词条／14221 登记行／677 缺口与 Python 修正版逐字段全等）、`sep termbase relations [词条...] [--out]`（2026-12-04 迁，75 行报告与 Python 修正版逐行全等；报告头日期取 UTC）、`sep check term-pool [--pool] [--manifest]`（2026-12-04 迁，I1/I2 与 Python 同判：71936 候选／new 非人名 48774 全过，280 例 termhood 夹具全等）、`sep termbase prescreen [--pool] [--out] [--dry-run]`（2026-12-04 迁，干跑 48774 保留／0 噪声与 Python 同；写回副本池与 manifest 全等；manifest 日期取 UTC）、`sep termbase grade [--pool] [--out]`（2026-12-04 迁，57099 条 new 分档与 Python 逐字段全等，MD 除日期行全等；报告日期取 UTC）、`sep termbase audit [--registry] [--registry2] [--queries] [--out]`（2026-12-04 迁，14221 行四态与 Python 全等：一致 2184／不一致 1069／查无 9685／未查证 1283，维基 17；JSON 逐字段全等、MD 除日期行全等；日期取 UTC）、`sep termbase flow --spec <rowspec.json> [--dry-run]`（2026-12-04 迁，临时树对拍两登记册与池逐字节相等；缺锚点 exit 1 不写盘、干跑不写均与 Python 同）、`sep termbase tbx [--out] [--check] [--sample-out --sample-views]`（2026-12-04 迁，roxmltree 只读解析；导出 9244 概念逐字节相等，校验三件 TBX 与 Python JSON 全等，迁移样本三文件逐字节相等）、`sep campaign init|status|claim|release|advance|next|slugs`（2026-12-04 迁，修 Python 根级 SUMMARY 失效；临时树 19 步计数／退出码全等，账本时间戳归一后逐字节相等）；`sep check terms` 已接 ADR-0088 配对与库名如实战警（五份清单逐字节一致）、`sep check en-lint <路径>... [--strict]`（2026-12-12，073-A2.2b／A2.3b 首增量：MD004／MD022／MD049／HTML 纯度／本地链接缺失；`entry_slug` 主件与补充件同口径复检）。
- 仍在 `tools/` 的：**无**（2026-12-17 `git ls-files 'tools/*.py'` 0 件）；下表为历史登记。
- 退役状态：`retire` 13 件与一次性战役脚本按 T041 分批删除；`tools/__init__.py` 最后删，原 `unittest` 门随之移除。2026-12-04 增补 `migrate_state_names`（一次性迁移已完成）与 `bench_check_all`（对照半随 T041 消失），证据 `specs/070-full-rust-migration/results/t068-retire-oneoff.md`。2026-12-16 A3.1 第 22 批已删 `migrate_state_names`／`migrate_exec`／`compose_from_ledger`／`patch_pack`／`rebuild_dir`／`repair_loop`／`wipe_history`；`cnki_query`（消费面含 tl 系列与测试）与 `__init__` 留后。2026-12-17 A2.8 ADR-0126 冻结退役余下 11 件（cnki_query／common／register_lib／termonline_token／tl_browser_batch／tl_crawler／tl_jwt_crawl／tools tests 辅助 3 件／tools/__init__）＋A2.3 转换器三件（yuanwen／parser／en_patch_lib），原 `unittest` 门待 A3.4 移除。
- **2026-12-11 A0.0 删除（替换确认即删）**：`build_term_pair_index.py`、`campaign.py`、`check_all.py`、`check_catalog_network.py`、`check_mulu_s.py`、`check_render_artifacts.py`、`drift_scan.py`、`fetch_catalog.py`、`journal_migrate.py`、`journal_view.py`、`replay_state.py`、`roundtrip_drift.py`、`spec_index.py`、`standards_table.py`、`summary_sync.py`、`sync_official_snapshot.py`、`term_coverage.py`、`term_relations.py`、`check_citation_overlap.py`、`check_term_anchor.py`（20 件；逐件以当前 Python 复跑 parity，证据 `specs/073-residual-consolidation/results/a0-0-report.md`）。`check_summary.py`（Rust 无 `--sync-headers`）缓删。
- **2026-12-15 A0.0b 台账刷新**：`tool-inventory.json` 与当前树逐件对账（195 条：66 条标已删＋日期／提交、2 条台账外入账）；活跃文档死引用 35 条／18 文件入 `specs/073-residual-consolidation/results/a0-0b-deadrefs.tsv`，逐条给去向（待 A3.5 改写／历史注记保留）。
- **2026-12-16 A3.5 文档命令清零**：活跃文档中旧的 Python 工具命令尽数改写为 `sep` 等价（ADR 与历史 results 豁免；证据 `specs/073-residual-consolidation/results/a3-5-report.md`）。
- **2026-12-18 A3.7／A3.8 历史脚本冻结（复核整改）**：`git ls-files 'specs/**/*.py'` ＝ 463 件＝history 462＋035 `entry_pdf` 豁免 1；`active-a3-6=0`；逐件清单 `specs/073-residual-consolidation/results/py-history-manifest.tsv`（path／sha256＝工作树字节／spec／purpose／last_ref_date＝`git log -1 --format=%as`／category），生成／校验命令 `sep audit py-manifest [--write]`（原 `specs/073-residual-consolidation/bin/a3_7_manifest.py` 已迁 Rust 并 `git rm`；`sep check python-zero` 无生成器白名单，`specs/**/*.py` 463 件与清单 463 行严格 ⊆）。历史脚本不迁 Rust、不进删除面、不得再被当活跃证据引用；新增 `specs/**/*.py` 须走 ADR 并同步清单。

## 本地工具（历史登记；现存件以 `git ls-files 'tools/*.py'` 为准；迁移期）

| 工具 | 用途 |
| ---- | ---- |
| `fetch.py` / `fetch_catalog.py` / `fetch_entry.py` | SEP 抓取（正文、目录、词条包；退避重试与失败显式化；2026-11-18 起无最小请求间隔，ADR-0069）。`fetch_catalog.py --snapshot-only`＝只落 `en/_catalog` 快照不写账（CI 巡检用）；`--reparse`／`--reparse-snap`＝离线重解析建账。**`fetch_catalog.py`（2026-12-11）与 `fetch_entry.py`（2026-12-16 A3.1）已删**（Rust `sep fetch catalog|entry` 承接）；**`fetch.py` 2026-12-16 A3.1 已删**（Rust `http.rs`／`fetch.rs` 承接，白名单补单测 3 例）；`net_guard.py` 同批已删（Rust `sep check net-guard` 承接，5 例单测） |
| `fetch_all.py` | 全量抓取+原文镜像驱动器（并发路数 A=16 / B=64（默认），不设节拍；`--resume` 断点续跑；逐条留痕 `script/fetch-all-log.jsonl`）。**2026-12-16 A3.1 已删**（Rust `sep fetch --all` 承接，golden `fetch_all_dryrun`） |
| `extract_text.py` / `parser.py` / `yuanwen.py` | 原始 HTML → 提取文本（`en/`、`html/`，ADR-0027 起入库，随抓取批提交）；数学保真（2026-10-27 裁定）：跨块公式保护、公式内部原样保留，仅定界符统一 `$`/`$$`、空白折叠、表格内竖线一律以 `&#124;` 保义。**`extract_text.py` 2026-12-16 A3.1 已删**（Rust `sep convert extract` 承接）；`parser.py`／`yuanwen.py` 2026-12-17 A2.3 已删 |
| `baseline_audit.py` | 基线清单审计（哈希、版本钉一致性）；双账感知（ADR-0046）：已登记分歧且账目相符者计入 `divergent_registered` 不作 `hash_fail`。**2026-12-15 A3.1 已删**（Rust `sep audit baseline` 承接） |
| `divergence.py` | 原始物分歧账门禁（ADR-0045）：`verify` 三账一致（台账原始钉 ↔ 现文件 ↔ 登记；未登记的静默改 `en/` 即退出码 1，CI 经 check_all 覆盖）；`--deep` 加核 `base_commit` 的 git blob（本地，需完整历史）；`register`/`carry`（三方合并逆向补丁随迁，冲突退出码 3 转人工，`--merged` 复跑，随迁即归档新上游快照并前移钉）/`unregister`/`patch`/`list`。**2026-12-16 A3.1 已删**（Rust `sep check divergence` 承接＋单测 23 例） |
| `drift_scan.py` | 全量回源 sha 核对（ADR-0045 跟进项，一次性豁免令 2026-11-15）：1872 词条 live index.html 对原始钉只读审计；64路×10s 已验证并发配置，逐请求留痕、429/5xx 退避不变；报告落盘 specs/001 results/drift-scan-<ts>.json；不进 CI（批量任务按需跑） |
| `task_ops.py` | 文档任务状态机（show / create / advance / clear / block / competence；状态机与闸门见 rules/04）。**2026-12-15 A3.1 已删**（Rust `sep task` 承接＋单测 41 例） |
| `check_risk_matrix.py` | 风险分级矩阵校验（T172；A／B／C、出版 full PE、Critical＝0）。**2026-12-14 A3.1 已删**（Rust `sep check v2` 聚合＋`v2.rs` 13 例单测承接，golden `check_v2`） |
| `check_model_registry.py` | 模型／提示登记校验（T172；provider／model／version／params／数据条款）。**2026-12-14 A3.1 已删**（Rust `sep check v2` 聚合＋`v2.rs` 13 例单测承接，golden `check_v2`） |
| `check_qa_scorecard.py` | ISO 5060 评分卡校验与计分（T173；`--score` 按件计分）。**2026-12-15 A3.1 已删**（Rust `sep check v2` 校验＋`--score` 计分承接，`v2.rs` 单测 11 例＋golden `check_v2`） |
| `check_en_patches.py` | 补丁池目录正本离线校验（命中计数＝expect、C2 准入、INDEX 一致性、git apply 预演、公共性探针；ADR-0062/0063/0085）。**2026-12-15 A3.1 已删**（Rust `sep check en-patches` 承接＋单测 20 例） |
| `check_stages.py` | 判据登记表核对（S1–S7 链闭合／判据唯一／强制集／类型／承载体／对象域／命名对应＋ST1–ST14 阶段轨）。**2026-12-15 A3.1 已删**（Rust `sep check stages` 承接＋反例单测，golden `check_stages`） |
| `qa_sample.py` | H2 分层抽样计划（T173；每层≥1、总量≥max(20,10%)、sha256 定序）。**2026-12-14 A3.1 已删**（Rust `sep qa-sample` 承接，golden `qa_sample`） |
| `check_governance.py` | 归档／留存／度量／AI 治理／发布后校验（T174）。**2026-12-14 A3.1 已删**（Rust `sep check v2` 聚合＋`v2.rs` 13 例单测承接，golden `check_v2`） |
| `check_t175.py` | T175 差异表／pilot 计划／G5／收口校验。**2026-12-14 A3.1 已删**（Rust `sep check v2` 聚合＋`v2.rs` 13 例单测承接，golden `check_v2`） |
| `check_style.py` | 体例检查（引号、quote-spacing、空格、HTML/AsciiDoc 残留、italic-cjk；输出 JSON）；`--connector-scan` 连接号形态告警（connector-form，GB/T 15834 §4.13，ADR-0041，告警级不进 CI）。**2026-12-15 A3.1 已删**（Rust `sep check style` 承接，21 例） |
| `check_prose.py` | 语言质量预检（ADR-0020，**告警级**，不进 CI）：长句、被动、弱动词、“的”链、类名“们”、作为一个、存在着、当…的时候 八则＋时态词冗余、并列连词接动词、“成功地” 三则（2026-11-14 扩项，specs/027）反欧化模式；输出 JSON，默认退出码 0，`--strict` 升硬。**已迁 `sep check prose`（T068，2026-12-04）**；本行保留至 T041 删除 Python。**2026-12-14 A3.1 已删**（Rust `sep check prose` 承接，golden `check_prose`） |
| `axis_lib.py` | 六轴工序共享库（ADR-0079，非 CLI）：保护域掩码（代码/公式/URL/参考文献）、散句与段落块、直引抽取、语种判定（BCP 47 映射）、目标枚举。**已全量迁 Rust（073-A2.1，2026-12-05）**：`axis.rs` 覆盖全部导出；仅测试 API `blank_from` 随库删除。**2026-12-16 A3.1 已删**（Rust `axis.rs` 承接＋补 protect／lang_of 单测 2 例） |
| `cite_audit.py` | rv-03 引文锁定（ADR-0079）：直引清单与 `state/axis/<slug>.cite.json`；`--init` 生清单、`--gate` 校 C-1/C-2/C-6/C-7、`--check-hash` 守恒核对。**2026-12-15 A3.1 已删**（Rust `sep audit cite` 承接＋单测 6 例＋golden `cite_audit`） |
| `logic_audit.py` | rv-04 逻辑一致性（ADR-0079）：逐句骨架 `state/axis/<slug>.logic.jsonl`＋算子配对初筛（all/some/no/not/if/unless/must/should/may）＋辖域初筛（否定×量词同句模式集合，`L-3/4 scope`，strong／partial 两级）；只产候选，人审为判（specs/067）。**2026-12-15 A3.1 已删**（Rust `sep audit logic` 承接＋单测 4 例＋golden `logic_audit`） |
| `lean_arbitration`（按需，不计入管线） | rv-04 `unformalized` 出口的离线仲裁（specs/067 D-3）：两方读法各自形式化为命题骨架，Lean 判等价并输出分岔点；只定位分歧、不裁决，二进制不入库；`logic-skeleton.jsonl` 追加 `lean_arbitration` 字段（trigger／readings／verdict／divergence_point／evidence）；不进门禁与 CI |
| `grammar_audit.py` | rv-05 语法（ADR-0079）：句法三型启发式＋复用 `check_prose` 十一条（映射 G-9…G-16）＋和制汉语词表（G-17…G-19）；`--init` 写 `state/axis/<slug>.grammar.json`。**2026-12-15 A3.1 已删**（Rust `sep audit grammar` 承接） |
| `register_audit.py` | rv-06 语域（ADR-0079）：逐节档位骨架＋文言/口语/称谓候选（R-d/R-e/R-f）；语义判断归人审。**2026-12-15 A3.1 已删**（Rust `sep audit register` 承接＋单测 1 例＋golden `register_audit`） |
| `measure_audit.py` | rv-07 计量（ADR-0079）：单位白名单与量纲（`tools/data/units.json`）、数值-单位空格、同量单位集合、数值范围连接号；`--init` 写 `state/axis/<slug>.measure.json`。**2026-12-15 A3.1 已删**（Rust `sep audit measure` 承接＋单测 4 例＋golden `measure_audit`） |
| `punct_audit.py` | rv-08 标点（ADR-0079）：GB/T 15834 十七种标点机检子集（条款映射 `tools/data/punct-rules.json`）；`--init` 写 `state/axis/<slug>.punct.json`。**2026-12-15 A3.1 已删**（Rust `sep audit punct` 承接＋单测 5 例＋golden `punct_audit`） |
| `qchain.py` | 六轴编排器（ADR-0079）：依次跑 rv-03–rv-08 出工单 `state/axis/qchain-latest.json`；只编排不裁判。**2026-12-14 A3.1 已删**（Rust `sep qchain` 承接，golden `qchain`） |
| `check_render_artifacts.py` | 渲染产物残留物扫描（ADR-0019）：对构建产物 HTML 做文本级检查——裸 `**`（星内空格粗体永不渲染）、字面 `[^`（脚注配对失效）、`](`链接残留、数学哨兵 `@@M`；代码块/预排块内字面量豁免。分期转硬门禁（`raw[^` 待镜像脚注修复后纳入）。**已迁 `sep check render-artifacts`（073-C1，2026-12-05）；部署前接线见 [site.md](site.md)**；本行保留至 T041 删除 Python |
| `check_images.py` | 图片引用检查（rules/01 图片条款、ADR-0115 两套制）：悬空引用、大小写不符（Windows 不敏感/CI 404）、外部地址；镜像资产对账（`en/assets` 每件须在 `html/<slug>/` 有同路径对应且 sha256 一致；`html` 有而 `en` 无单列报告不硬拦）；中文引用基座须为 `../../en/assets/`；`/...` 站点绝对路径单列**告警**（非本仓相对引用，多来自抄录的上游 HTML，不入硬门）；跳过代码块与行内代码，`html/` 缺位（CI）时跳过镜像引用与对账；报告写 `state/image-report.md`（本地）或 `image-report.md`（CI 开 issue 用），无问题即清除旧报告，默认退出码 0；`--gate` 时悬空/大小写/外链/镜像缺失/镜像不一致/中文基座任一 >0 退出 1（check_all 与 CI 门禁用）。**2026-12-14 A3.1 已删**（Rust `sep check images` 承接，golden `check_images`） |
| `check_summary.py` | SUMMARY.md 结构审计（条目解析、缺失文件、孤儿文件、命名、重复）＋ H1 一致性硬门禁（SUMMARY 条目文字 ↔ 文件 H1，ADR-0024）＋ 别名行英文完整标题硬门禁（`alias fragment`，ADR-0024）；硬错误退出码 1；`--headers` 只查标题（CI 用），`--sync-headers` 按 SUMMARY 同步 H1（本地用，写回后跑残差门）。**2026-12-15 A3.1 已删**（Rust `sep check summary` 承接，含 `--sync-headers` 与残差门） |
| `check_mulu_s.py` | 分类目录 ↔ SUMMARY 对应性检测（坏链、覆盖缺口、标题不一致、重复收录、空节——2026-11-22 增：整子树无条目的标题为硬错误，specs/055 空壳骨架教训）；坏链/路径错/标题不一致/空节为硬错误，退出码 1 |
| `rebuild_catalog.py` / `check_catalog_network.py` | 目录域装配器＋四向重放门（specs/054）：`--build` 产骨架账＋噪声池（A5 四类准入，建池冻结）；重放＝账⊕规则⊕池，`--check` sha256 对钉存快照（B3.2 全等）；`--gate`＝G1 装配等值（两时点）/G2 en-SUMMARY 重放/G3 mu-lu 重放（＋文字跟随）/G4 目录↔SUMMARY 对账；禁写回 `en/_catalog/`（oracle 只读）。**2026-12-16 A3.1 已删**（`rebuild_catalog.py` 迁 `sep catalog rebuild` 承接＋单测 16 例；`check_catalog_network.py` 已于 2026-12-11 A0.0 删除） |
| `check_junk.py` | 垃圾/产物入库门禁（ADR-0003 + ADR-0023 + ADR-0027）：缓存、构建产物、系统杂物命中即退出码 1（`en/`、`html/` 已入库，不再判违规）；根目录白名单对跟踪清单与工作区双向核对，根级散件无论是否入库一律红灯。**2026-12-14 A3.1 已删**（Rust `sep check junk` 承接，9 例单测＋golden `check_junk` 覆盖；同批删 `check_quotes.py`，`sep check quotes` 8 例单测＋golden 覆盖） |
| `catalog_drift.py` | 上游目录四方漂移巡检（specs/054 运营化，`catalog-drift.yml` 调用）：上游 contents.html ↔ catalog 账／SUMMARY／mu-lu-s，报增删、改名、作者变、别名变与两向覆盖缺口；`--assembly` 加做 B3.2 装配核验（残差超 A5 四类即格式层漂移）；`--latest` 取最新快照；只报告，退出码 1＝有漂移。**2026-12-16 A3.1 已删**（Rust `sep fetch drift` 承接，golden `catalog_drift` 覆盖） |
| `detect_updates.py` | 上游变更检测（specs/001 T020-21 契约）：`new.html` 的 NEW/REVISED（默认 90 天窗；`sep.xml` 已失效记 `feed=unavailable`）＋ `archinfo.cgi` 版次核对 → 队列（new→retranslate／revised→update）；`--verify-web` 抓 index.html 核内容钉剔除假阳性（列表标改、实际与钉一致）；`synced_skipped`（`fetched_at` ≥ 事件日）与 `verified_same` 两栏解释被剔原因；`--no-write` 仅抑制默认 `baseline/queue.json`。**2026-12-16 A3.1 已删**（Rust `sep detect-updates` 承接＋单测） |
| `check_tables_images.py` | 表格与图片预检（ADR-0037，**告警级**，不进 CI）：表块结构（缺分隔行、列数不一致）、单元格全角空格与多空格填充、表内未译英文散文候选、学术工具节表形态、图片 alt 非中文、引用基座违规与解析失败；`--yuanwen` 扫镜像结构项、`--corpus` 出并集清单；默认退出码 0，`--gate` 时基座违规/解析失败升硬（图片项与 `check_images.py --gate` 重叠处以后者入闸为准）。**2026-12-16 A3.1 已删**（Rust `sep check tables-images` 承接＋单测 18 例；补 ADR-0115 基座口径 `../../en/assets/`） |
| `check_terms.py` | 术语一致性门禁（specs/002、specs/031）：两登记册自洽（废弃链断裂、同键同译法重复为硬错误，退出码 1）；缺依据/裁定日期、非英语术语缺原文、人名缺籍属生卒为告警；`--docs` 定点核销告警级；`--ledger <路径>` 写判读台账骨架、`--check-ledger <路径>` 校验台账闭合（D 类/三出口/证据/凭证/复核人，ADR-0048）。**2026-12-15 A3.1 已删**（Rust `sep check terms` 承接，含人名报表与台账） |
| `check_term_concepts.py` | 术语概念层校验（ADR-0084 D5=B）：2026-12-01 起新登记术语须有定义＋学科域；`--since` 改起点、`--strict` 升硬。**2026-12-14 A3.1 已删**（Rust `sep check term-concepts` 承接，golden `check_term_concepts`） |
| `build_term_pair_index.py` | 预建审定条目配对索引（ADR-0088）：扫 termonline 缓存建 records＋by_key／en／cn 三映射并 gzip 落盘。**已迁 `sep registry pair-index`（T068，2026-12-04）**；本行保留至 T041 删除 Python |
| `term_pairing.py` | 审定引用配对判据共享实现（ADR-0088）：**已全量迁 Rust（T068，2026-12-04）**——索引构建 `sep registry pair-index`（四部全等）；分类判定（classify／needs_pairing／库名如实）已接线 `sep check terms`，五份告警清单与 Python 输出逐字节一致。**2026-12-16 A3.1 已删**（Rust `term_pairing.rs` 承接＋补 `classify_row_hit` 与 11 例单测覆盖 Python 35 例断言；specs 侧 `audit_fuzzy_basis.py`／`a1_basis_adoption.py` 旧批次脚本留 A3.6） |
| `sep termbase tbx`（Rust） | 术语导出 TBX Core（DCT 风格）：GB/T 44227-2024（MOD ISO 30042:2019），只读 `shu-yu-biao.md`＋`baseline/term-concepts.md`、确定性排序、XML 良构；`--out` 落盘（ADR-0086 §10.6）。Python 版已于 T028（2026-12-05）删除 |
| `register_lib.py` | 登记册共享解析/折叠库（specs/033）：键折叠三口径唯一实现——A `norm_key_quote`（引号折叠，登记册↔正文比对）、B `norm_key`（基础折叠，候选/凭证/核销）、C `fold_nfd`（azsort 节内排序内层，禁改）；行解析 `split_row`/`is_data_row`/`parse_registry*` 与 A–Z 分节 `bucket_of`；消费方（check_terms/registry_azsort/term_*）一律引用，禁再复制函数体。**已全量迁 Rust（073-A2.1，2026-12-05）**：`termbase::fold`＋`registry_azsort`＋`termbase::md` 覆盖；仅测试 API 随库删除；本行保留至 T041 删除 Python；**2026-12-17 A2.3／ADR-0126 已删** |
| `mech_audit.py` | 机械替换回溯审计（specs/031，ADR-0048 决策 4/7）：对指定词条历次修复 commit 逐行 diff 分类 `pure`（仅标点变动）/`conn`（≤4 字小块）/`susp`（相似 0.85–0.95），**只产候选不作定性**；`--since`、`--marker`、`--out`（默认 `state/mech-audit-latest.json`）。**2026-12-14 A3.1 已删**（Rust `sep mech-audit` 承接，13 单测＋golden `mech_audit`） |
| `check_math.py` | 数学保真门禁（2026-10-27 裁定）：原始 HTML 每条公式内容必须原样出现在 yuanwen 产物；占位符残留、行内 `$` 失衡为硬错误（退出码 1）。**2026-12-14 A3.1 已删**（Rust `sep check math` 承接，4 单测＋golden `check_math`） |
| `check_doc_size.py` | 单体文件大小门禁（ADR-0004）：叙事/规则/规格类 md 超 1000 行或 100KB 即退出码 1；约束性规则 `rules/0X.md` 超 300 行或 30KB 须拆 `rules/0X/` 目录（`rules/05` 为本规则 2026-11-19 拆分实例）；登记册与生成物豁免。**2026-12-15 A3.1 已删**（Rust `sep check doc-size` 承接） |
| `check_doc_shape.py` | 文档形态三件套门禁（ADR-0092）：`specs/<NNN>-*` 必有 `spec.md`；有 `tasks.md` 则须有 `plan.md`；规则头部禁手写 `applies_to`；`pipeline.json` 判据 owner 与承载体完整；只读，`--json` 出机读。**2026-12-15 A3.1 已删**（Rust `sep check doc-shape` 承接） |
| `check_academic.py` | 哲学学术规范门禁（rules/07、specs/003）：非存根词条的参考文献/学术工具/译注/脚注配对、任务版本钉；`--docs <路径>...` 定点、`--strict` 告警升硬；CI 无 `en/` 原始包时注号定义（`note-*`）的补充材料跨文件引用无从核对，降级 `orphan-def-unverified` 告警（本地 `check_all` 有 en/ 时照常硬拦）。**2026-12-15 A3.1 已删**（Rust `sep check academic` 承接＋单测 10 例＋golden 两例；补修步骤别名解析缺口） |
| `compare.py` | 段落级变更比较（spec 001 US-3）：抓取英文源最新快照（不覆盖 en/ 基线）与基线比较，节级 added/removed/moved + 段落级 diff，映射中文文档与节行号；无 zh_doc 标注待建任务。**2026-12-16 A3.1 已删**（Rust `sep compare` 承接＋单测 11 例） |
| `fetch_audit.py` | 抓取完整性主动闭环：校验每词条包内全部被引用资产在包内，缺件自动补抓（404=缺省件登记）；引用闭包迭代至不动点（一切形如文件名的裸引用皆词条资产——页面/图片/词条自有 js/css/媒体；注释剥离＋实体反解后统计，与浏览器语义一致）。**2026-12-15 A3.1 已删**（Rust `sep fetch audit` 承接） |
| `en_integrity.py` | 英文镜像逐词条深度复核（纯离线）：页面真实性（SEP 签名/截断/零字节）、引用闭包按上游 URL 语义解析（大小写精确、跨词条与子目录资产）、目录结构一致性（在盘文件＝被引用（含跨词条入站）∪已登记，否则游离）、数学形态盘点；全量凭证 `specs/001-sep-sync-pipeline/en-integrity-full.json`。**2026-12-15 A3.1 已删**（Rust `sep check en-integrity` 承接＋单测 16 例＋golden `en_integrity`） |
| `biblio_audit.py` | 参考文献结构盘点与中文文献定位（ADR-0011）：条目量/链接域统计；三探针（实体解码汉字/典籍专名/作者位拼音）标出需按 ADR-0011 还原的词条与条目，供 tr-03 一校与质检定位。**2026-12-15 A3.1 已删**（Rust `sep audit biblio` 承接，探针 4 例对拍） |
| `cnki_query.py` | 术语依据查询（ADR-0012 译名依据源）：知网系权威源（CNKI 翻译助手、术语在线）在线查询与缓存；2026-11-14 起为存量凭证通道，不再新增查询（rules/03）；**2026-12-17 A2.3／ADR-0126 已删** |
| `term_audit.py` | 两登记册凭证审阅（specs/008 US-3）：四态判定＋维基来源排查。**已迁 `sep termbase audit`（T068，2026-12-04）**；14221 行四态与 Python 全等，JSON／MD 除日期行全等。**2026-12-14 A3.1 已删**（Rust `sep termbase audit --dry-run` 承接，golden `term_audit`） |
| `term_flow.py` | 术语落册统一流水线（specs/008）：rowspec 驱动登记册插入＋池 publish，锚点缺失不写盘。**已迁 `sep termbase flow`（T068，2026-12-04）**；登记册与池逐字节相等，缺锚点／干跑不写与 Python 同。**自 069 T032（2026-12-05）起归档只读：实写拒绝，仅留 `--dry-run`**。**2026-12-14 A3.1 已删**（Rust `sep termbase flow` 承接，golden `term_flow`） |
| `sep termbase tbx`（Rust） | 术语表 TBX 导出／校验／迁移样本（ADR-0086／ADR-0094）。**已迁 `sep termbase tbx`（T068，2026-12-04）**；导出 9244 概念逐字节相等，校验三件 TBX 与 Python JSON 全等，样本三文件逐字节相等。**Python 版已于 T028（2026-12-05）删除** |
| `term_harvest.py` | 候选收割（specs/008 池裁定流水线）：逐篇遍历 `en/` 提取术语/人名候选。`termhood_ok` 守卫与提取引擎已迁 Rust（`src/term_hood.rs`＋`src/termbase/harvest.rs`）。**2026-12-16 A3.1 已删**（Rust `sep termbase harvest` 承接＋补 5 例单测覆盖 Python 5 例断言；缺语料退出码对齐 2） |
| `check_term_pool.py` | 候选池术语性门禁（specs/050）：I1 new 非人名不得违反 termhood_ok、I2 自动预筛可追溯。**已迁 `sep check term-pool`（T068，2026-12-04）**；本行保留至 T041 删除 Python。**2026-12-14 A3.1 已删**（Rust `sep check term-pool` 承接，golden `check_term_pool`） |
| `term_prescreen.py` | 候选池自动预筛（specs/050）：对 new 候选打 `rejected:自动预筛-*` 并落 manifest。**已迁 `sep termbase prescreen`（T068，2026-12-04）**；280 例分类夹具与 Python 全等，写回副本池与 manifest 全等。**2026-12-15 A3.1 已删**（Rust 承接＋280 例当前 Python 复核 0 差异＋单测 4 例） |
| `term_grade.py` | 候选池 A/B/C 分档提议（specs/050 §6）：只给建议档位与理由，不登记、不译名。**已迁 `sep termbase grade`（T068，2026-12-04）**；57099 条 new 分档与 Python 逐字段全等。**2026-12-14 A3.1 已删**（Rust `sep termbase grade --dry-run` 承接，golden `term_grade`） |
| `campaign.py` | 全局统计表与批次调度（specs/005 并行设计）：a–z 批次账本（认领/阶段/断点续上），计数实时推导零漂移，多会话独立无耦合。**已迁 `sep campaign`（T068，2026-12-04）**；修 Python 根级 SUMMARY 路径失效，19 步对拍全等 |
| `check_math_zh.py` | 译文侧公式体例门禁（021 战役，D26 接线）：C1 宏残留/C2 内侧空白/C3 不可见字符/C4 未转义 %#/C5 中文入公式/C6 裸 $/C7 未转义货币/C8 英连接语/C9 散文 `\\(` 九类；默认 C1–C6+C8 硬错误，`--strict` 加 C7/C9（check_all 与 rv-09/sg-03 任务门用 strict）。**2026-12-15 A3.1 已删**（Rust `sep check math-zh` 承接，C1–C10 含 C10 告警级） |
| `check_pairs.py` | 格式配对与一致性预检（ADR-0046，**告警级**，不进 CI）：全角括号/书名号配对与方向（序次语 N）豁免）、文内作者-年份引注与书目一致（en 书目交叉、破折号承接链）、书目键重复、节/书目/公式数量对照（zh vs en/yuanwen）、相对链接悬空、出版信息行形态、省略号六连点；输出 JSON，默认退出码 0，`--strict` 升硬。**2026-12-15 A3.1 已删**（Rust `sep check pairs` 承接，含 ADR-0063 体例轴与 `--gate` 状态域） |
| `check_all.py` | 一键全量合规复核（门禁项数以 `--list-gates` 为准，ADR-0061/0067；`--all` 另加 baseline_audit、en_integrity 与 divergence --deep；`--quiet` 只报失败）；`--list-gates` 输出 CI 门禁矩阵 JSON（`checks.yml` 的唯一数据源，改门禁只改 `GATES`）；收工前/推审前跑一次 |
| `check_layout.py` | 目录布局一致性门禁（ADR-0067）：`rules/layout.json` 为唯一事实源，L1 根⊆声明／L2 `rules/01` 表≡源（双向）／L3 容器有索引或写明理由的 `index_exempt`／L4 specs 容器 schema（必需 `spec.md`、禁 `tmp/`、规格根禁 JSON、`execution-log` 两形态不并存）；只读，`--json` 出机读。**2026-12-15 A3.1 已删**（Rust `sep check layout` 承接；修 L4 exclusive_pairs 只查目录的缺口） |
| `spec_index.py` | 生成 `specs/README.md` 索引（ADR-0067，生成物不手改）；`--check` 只校验一致性（CI 可用） |
| `indep_review.py` | 形态横向清账扫描器（ADR-0047，rv-09 前置独立步骤，**告警级**，不进 CI）：六类判据 `bib-heading-form`（参考文献节名正典，W7）、`pubinfo-form`（出版信息行形态＋与 en 源有无一致，W8）、`bib-subsection`（文献分类子标题丢失）、`style`（check_style 全则，O1）、`quote-adjacent`（引号↔西文邻接，O2，脚注键/链接/转写撇号已遮蔽）、`pairs`（ADR-0046 七则）；默认只扫已译集合，`--letter` 分字头、`--class` 单类、`--all-files` 含存根、`--classes` 列判据。**已退役（retire）**：2026-12-15 A3.1 第 14 批随 check_style／check_pairs 删件一并删除 |
| `clean.py` | 本地垃圾清理器：默认／`--check` 只读列出目标（有垃圾退 0）；`--check --strict` 仅在保护件缺失或目标越界时退 1；`--go` 删除未跟踪缓存与临时文件（不触碰跟踪文件，跳过 .git/node_modules/en/html/baseline/script 等保护目录）；已入 `check_all` 的 clean 门禁。**2026-12-14 A3.1 已删**（Rust `sep clean` 承接，10 单测＋golden `clean_check`） |
| `progress.py` | 生成 `PROGRESS.md` 进度汇总（自动生成，不手改）；含二维账与“账实不符”行（引用 `check_taskfile_invariant`）。**2026-12-16 A3.1 已删**（Rust `sep progress` 承接＋单测 12 例） |
| `check_taskfile_invariant.py` | 任务账本↔译文一致性（specs/051，2026-11-19 起**严格档入 CI**）：I1 `cleared` ⟹ 译文仅 H1；I2 有正文 ⟹ journal 至少一个 `pass`；另列 `zh-doc-missing`／`maintenance-doc-missing`。**2026-12-15 A3.1 已删**（Rust `sep check taskfile` 承接） |
| `mandatory_backfill.py` | 强制集回补（specs/052/ADR-0075）：按现行判据重算 ex-04/rv-01/rv-02，记 pass/fail；状态不迁移，fail 即停。**2026-12-15 A3.1 已删**（Rust `sep task backfill` 承接；补账名分离／干跑不写／缺 zh_doc 三类单测） |
| `summary_sync.py` | SUMMARY/mu-lu-s 目录同步与 intake（`apply-add` 为新词条接入唯一入口，职责权属见 specs/001 cli.md；report/apply-add/remove）。**2026-12-11 A0.0 已删除**；现为 `sep catalog`（`summary-add --en-lint-gate` 即 1.1 lint 门：默认只报告，红退 1，073-A2.2b） |
| `sync_guard.py` | 双机同步护栏：`pull`（fetch＋rebase＋判弃自检实拦，ADR-0028）与 `status`（未推送自查；收工核对 `git log origin/main..main` 为空，ADR-0059）。**2026-12-16 A3.1 已删**（Rust `sep sync pull|status` 承接＋单测 9 例） |
| `rebuild_dir.py` | 上游同构重建（ADR-0007 立项）：现役面＝`check` 镜像覆盖核验（rules/06 结构改动 done 判据）；`toletters` 为 ADR-0009 一次性迁移；rebuild/stubs/yuanwen 遗留废弃（specs/040 F-26）。**2026-12-16 A3.1 已删**（retire 清理，第 22 批） |
| `repair_loop.py` | 断链递归修复（2026-10-27 一次性工具，留档）。**2026-12-16 A3.1 已删**（retire 清理，第 22 批） |
| `term_coverage.py` / `term_relations.py` | 术语落地全覆盖核验与三表关系审计（specs/008 常态流程；只报告不修改，告警走 rules/03 三出口）。**两者均已迁（T068，2026-12-04）**：`term_coverage`→`sep termbase coverage`（按 `zh/<letter>/<slug>` 解析，修 Python 根级 `[a-z1]/` 失效；14 词条／677 缺口全等）；`term_relations`→`sep termbase relations`（75 行报告逐行全等；报告头日期取 UTC，本地 00:00–08:00 会与 Python 本地日期差一日） |
| `term_flow.py` | 术语落册统一流水线（rowspec 驱动幂等落册，specs/008）。**自 069 T032 起归档只读（仅 `--dry-run`）**。**2026-12-14 A3.1 已删**（Rust `sep termbase flow` 承接，golden `term_flow`） |
| `registry_azsort.py` | 登记册 A–Z 分节重排（行序守恒门＋幂等，specs/033 消费方）。**已迁 `sep registry azsort`（T068，2026-12-04）**；迁移中发现并修正 Python 侧人名册判定 bug（`basename(path) == PERSON_FILE` 恒假，会把人名表按术语表头重写）。**2026-12-16 A3.1 已删**（Rust `sep registry azsort` 承接＋单测 4 例） |
| `gen_en_summary.py` | 生成 GitBook 英文空间 TOC `en/SUMMARY-en.md`（ADR-0056，生成物不手改）；`--check` 只校验（已并入 `check_catalog_network.py` 的 G2 门）。**2026-12-14 A3.1 已删**（Rust `sep check gen-en-summary` 承接，golden `gen_en_summary`） |
| `en_patch_lib.py` | 补丁池唯一解析实现（目录正本三律＋C2 准入谓词＋`origin` 出处二分类，ADR-0062/0063/0085；消费方＝yuanwen.py；离线体检由 Rust `sep check en-patches` 承接）；**2026-12-17 A2.3／ADR-0126 已删** |
| `common.py` | 管线共享库（UTF-8 读写＋写后读回核验、SHA-256、SUMMARY 三级 zh_doc 匹配；非 CLI）。**大部分已由 Rust std／sha2／serde 承接（073-A2.1，2026-12-05）**；`find_zh_doc`／`zh_doc_from_lines` 挂 A2.5；本行保留至 T041 删除 Python；**2026-12-17 A2.3／ADR-0126 已删** |
| `compose_from_ledger.py` | 【已废弃留档】旧布局（tasks/h/）账本拼装器（specs/040 F-25）。**2026-12-16 A3.1 已删**（retire 清理，第 22 批） |
| `migrate_exec.py` | 【已废弃留档】拼音 slug 迁移执行器（ADR-0007/0008 后布局已不存在）。**2026-12-16 A3.1 已删**（retire 清理，第 22 批） |
| `termonline_token.py` / `tl_browser_batch.py` / `tl_crawler.py` / `tl_jwt_crawl.py` | 术语在线通道四件（token 解密／浏览器批次／编程爬虫／JWT 直连，specs/008；2026-11-14 起不再新增查询，存量凭证）。**ADR-0113 显式留项（2026-12-04）**：JWT 会话 2026-11-27 过期，无法试金石与 parity，保留 Python；恢复会话后按三条查询复评；**2026-12-17 ADR-0126 冻结退役，四件已删** |
| `tests/` | 管线单元测试（unittest，金样本 fixtures） |

* 快速命令：

  ```sh
  sep check style a/某词条.md                  # 译文体例预检
  sep check prose a/某词条.md                  # 语言质量（欧化）预检（告警级，ADR-0020）
  sep check --all                              # 一键全量合规复核（收工前/推审前）
  sep check summary                            # 目录结构审计（门禁）
  sep check mulu                               # 分类目录对应性（门禁）
  sep check doc-size                           # 单体文件大小（门禁）
  sep check academic --docs a/某词条.md --strict   # 学术规范定点（rv-09/sg-03 校次）
  sep compare <slug>                           # 段落级变更比较（更新任务输入，spec 001 US-3）
  sep audit baseline [slug...]                # 基线完整性（需本地 en/ 原始物，不进 CI）
  sep progress                                 # 重新生成 PROGRESS.md
  sep task show <slug>                         # 查任务状态
  ```

* markdownlint（配置驱动，仓库根目录执行；包管理统一 bun，不使用 npm，见 [ADR-0014](../adr/0014-包管理统一bun弃用npm.md)）：

  ```sh
  bunx markdownlint-cli2            # 按 .markdownlint-cli2.jsonc 的 globs 与规则检查（默认不含 en/）
  bunx markdownlint-cli2 --fix      # 自动修复可修复项（禁对 en/ 使用：en 由转换器写）
  bunx markdownlint-cli2 --config .markdownlint-cli2.jsonc --no-globs "en/**/*.md"  # en 只读复核（ADR-0121）
  ```

* 纳入/豁免写在 `.markdownlint-cli2.jsonc` 的 `globs` / **`ignores`** 两键——`ignoreGlobs` 与 `overrides` 是死键（官方 README 无此键；2026-11-06 README 考据＋A/B 实测复现“静默无效”，v0.24.0 验证，排除生效时 finding 以 `!` 前缀可见）；按文件豁免用行内 `<!-- markdownlint-disable -->`。
* 中英共用一套规则面（ADR-0121）：以 `.markdownlint-cli2.jsonc` 为准，官方现行规则除 `MD013`／`MD024`／`MD026`／`MD033`／`MD036`／`MD043`／`MD044`／`MD045`／`MD053`／`MD059` 外一律从严启用；内容层规则按用户 2026-12-06 裁定关闭（上游没有描述的不强制生成），`MD053` 关闭是因为会把 `[^脚注]` 定义误判为未使用引用定义（脚注配对由 `check_pairs`／`check_style` 管），不是为 en 放水。`MD060` 用 `compact`＋`aligned_delimiter`；`en/` 不通过项改转换器或打格式补丁，禁为 en 关规则。
* 表格风格统一 **compact**（每个单元格两侧恰一个空格，空单元格恰一个空格）；`aligned_delimiter` 要求分隔行管道按显示宽度与表头对齐（CJK 记 2、ASCII 记 1；无冒号 W、左／右 W−1、居中 W−2 个 dash）；正文行只保持单空格（官方 doc/md060.md，2026-12-06 用户裁定）。
* 中文另过 `md-padding`（CJK／拉丁空格；`format.yml` 带连续脚注、日文假名、方括号插入语、CJK 链接、全角标点、上游星号错位 `P\*hilosophy`／`Principia\*[:：]` 等 ignore-patterns）与 `autocorrect`（空格与全角标点；根 `.autocorrectrc` 关闭 `space-bracket`／`halfwidth-word`／`halfwidth-punctuation`／`no-space-fullwidth-quote`，避免误改图注、引证与西文引号空格）。
