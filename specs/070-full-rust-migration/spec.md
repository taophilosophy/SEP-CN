# 070 — 064／069 剩余工作合并、全量 Rust 化与缓存治理

- 编号：`specs/070-full-rust-migration`；立项日期：2026-12-01
- **状态**：rev 3（2026-12-03 增补 Rust 工程治理任务书与 T063–T070；用户 2026-12-03 批准开工，T063 已完成；rev 2 为 2026-12-01 全量复核 064 后并入 E2E 残留 G13／G14／G26／G28／G29／G31／G32／G33、形态门与状态同步；rev 1 经用户 2026-12-01 批准：合并 064 剩余与 069 全部剩余；所有 `tools/*.py` 与 1.1／1.2／1.3 全链按 Rust 重写；全项目双审豁免；新增缓存清理机制并立刻执行）
- **2026-12-04 合并裁定**：按用户指令，070 剩余任务并入 `specs/073-residual-consolidation`；**本卡转历史正本，不再单独执行**。已完成项保留为证据；剩余项以 073 为唯一任务源。
- 承办：主会话（ADR-0034 主代理单干）
- 上位：宪法、`rules/`、ADR-0039、ADR-0102（全量 Rust 化）、ADR-0103（双审豁免）、ADR-0104（缓存治理）
- 取代范围：`specs/064-flow-spec-audit` 的未执行工作包 T179–T181 与 2026-12-01 全量复核残留（G13／G14／G26／G28／G29／G31／G32／G33、形态门、状态同步）；`specs/069-tbx-standardization` 全部 74 项未执行任务

## 0 方向声明（rules/08 §1）

### 0.1 目标

1. **合并执行**：064 剩余（EP-04／EP-05／EP-06、E2E 残留 G13／G14／G26／G28／G29／G31／G32／G33、形态门与状态同步）与 069 全部剩余（TBX 唯一载体、写回、渲染、切换、标准追踪）并入本卡；064／069 保留为历史正本，不再单独执行。
2. **全量 Rust**：`tools/*.py` 全部长期程序（含 `yuanwen.py`／`parser.py`／`term_tbx.py`／浏览器抓取器）与 1.1／1.2／1.3 三条链的 Python 全部由 `sep-core` 重写；目标态 `git ls-files 'tools/*.py'` 为空。
3. **双审豁免**：按 ADR-0103，全项目取消 actor 分离与双评强制；保留机检、CI、用户 sg-03 指定与 Critical 一票否决。
4. **缓存治理**：新增 `sep clean --cache`，默认干跑、白名单删除、`.mimosa`／`target` 显式开关；统一 Rust 构建体积与 CI 缓存策略；立即执行首轮清理。
5. **质量评估收口**：EP-04 在双评豁免下产出单评校准与评分卡；EP-05／EP-06 **已于 2026-12-04 用户注销**，不再执行，不用推算冒充实测。
6. **工程治理（2026-12-03 增补，暂不执行）**：Rust 项目结构与工程管理全面优化（结构、依赖、构建、缓存、产物、清理、发布、开源治理、标准对标），本地长期脚本与 CI 全面 Rust 化（CI 必要第三方工具除外）；任务正本 `ren-wu-shu-rust-engineering.md`，任务 T063–T070。

### 0.2 非目标

- 不改写 `html/`（ADR-0062 冻结）；不删除历史 ADR／任务记录；不伪造 EP-05／EP-06 指标；不引入数据库（069 已废弃五库）；不改变 Bun/VitePress 站点栈。
- 不追溯修改已完成的 064 R0–R7 结论；只在其上继续。

### 0.3 验收判据

| 目标 | 判据 |
| ---- | ---- |
| 合并 | 070 任务表覆盖 064 T179–T181、G13／G14／G26／G28／G29／G31／G32／G33、形态门与状态同步，以及 069 全部 74 项；064／069 头部标注“剩余并入 070” |
| 全量 Rust | 每批：黄金／差分／性质测试通过 → 删除对应 Python → `cargo test`＋`clippy -D unsafe_code`＋`cargo deny` 全绿；最终 `tools/*.py` 计数 0 |
| 1.1–1.3 | 1.1 四方重建与钉存全等；1.2 逐件 HTML 与 `entries.json` 钉存 SHA-256 全等；1.3 `task_plan` 决策逐条一致＋二次序列化字节一致；三链无 Python |
| 双审豁免 | `rules/04`／`rules/10` 与 ADR-0093／0095 状态同步；同一 actor 四审不再机检红；evidence 如实记录单审 |
| 缓存 | `sep clean --cache` 干跑/删除两模式；首轮清理报告落 `results/cache-2026-12-01.md`；不误删保护件 |
| 质量 | EP-04 评分卡版本化＋单评校准记录；EP-05／EP-06 已于 2026-12-04 注销，不再要求对照报告或分层基线 |
| 工程治理（增补） | 结构／构建／缓存／清理／开源治理／标准矩阵各有基线、预算与二值验收；Tier A＋B 脚本 Python 计数 0；白名单外工作流无 `setup-python`／`python tools/`；`sep check standards` 与 `standards-table --check` 绿。判据详见 `ren-wu-shu-rust-engineering.md` §0.4 |

## 1 合并映射

### 1.1 064 剩余（13 项）

| 070 任务 | 原任务 | 调整 |
| ---- | ---- | ---- |
| T010 | 064 T179 EP-04 | 双评校准改为单评＋局限记录（ADR-0103）；仍须 MQM 2.0 二选一与评分卡版本化 |
| T011 | 064 T180 EP-05 | 模型环境未就绪时只做方案与样本冻结，不伪造分流率；**2026-12-04 注销** |
| T012 | 064 T181 EP-06 | 先建计时台账与字段；无实际工时时只登记缺口，不填基线；**2026-12-04 注销** |
| T013 | 064 G14 | 检测器噪声全量普查；26 组 A–Z 并行认领（数字开头 1 件并入 A）；前置与汇总为 T013-0 |
| T014 | 064 G26 | 引块承载形态登记或统一回炉 |
| T015 | 064 G28 | 五段语域基准已建（2026-12-01 用户裁定） |
| T016 | 064 G29 | 部署前／构建后渲染扫描接线 |
| T017 | 064 G31 | 机检误报词表版本化 |
| T018 | 064 G32 | term_flow 未用撤回／并键 |
| T019 | 064 G33 | 书目类勘误承载单列 |
| T027 | 064 G13 | 已立 ADR-0105（豁免清单规范地位与变更程序） |
| T028 | 064 T167 残留 | 补 069／070 plan.md；形态门入 check_all／CI |
| T029 | 064 状态同步 | pilot 快照与 spec 状态复位；G5／G16 残留归属 |

G27 由 q1 §3／C-3／C-4b 闭合；G30 由 ADR-0103 关闭；G34 早已闭合，均不占任务。

### 1.2 069 剩余（74 项）

069 任务文本仍以 `specs/069-tbx-standardization/tasks.md` 为正本（T001–T105，74 项）；070 以 WP 为跟踪粒度，完成时两处同步：

| 070 任务 | 069 范围 | 项数 |
| ---- | ---- | ---- |
| T020 | WP-01 T001–T010 | 10 |
| T021 | WP-02 T011–T021 | 11 |
| T022 | WP-03 T022–T029 | 8 |
| T023 | WP-04 T031–T037 | 7 |
| T024 | WP-05 T041–T045 | 10 |
| T025 | WP-07 T081–T105 | 25 |
| T026 | 收口 T051–T053 | 3 |

## 2 全量 Python→Rust 工作分解

### 2.1 阶段链（1.1／1.2／1.3）

- **1.1 `mirror.catalog-recheck`**：`fetch_catalog`／`fetch_entry`／`rebuild_catalog`／`summary_sync`／`sync_official_snapshot`／`catalog_drift`／`check_catalog_network`／`spec_index`（目录侧）。
- **1.2 `mirror.refetch-recheck`**：`yuanwen`／`parser`／`extract_text`／`en_patch_lib`／`check_en_patches`／`divergence`／`roundtrip_drift`／`rebuild_dir`／`gen_en_summary`／`check_render_artifacts`（`en_integrity`／`fidelity` 已 Rust）。
- **1.3 `mirror.change-settle`**：`compare`／`detect_updates`／`task_ops`／`journal_lib`／`journal_migrate`／`journal_view`／`repair_loop`／`replay_state`／`migrate_exec`／`progress`／`stage_of`。

**判据**：三链的输入快照/账本可复算；Rust 与 Python 同输入输出字节或规范化 JSON 全等；删 Python 后无运行时调用。

**Markdown lint 交付面（ADR-0121，2026-12-06 用户裁定）**：三链均增 `en/` 只读 markdownlint 与最小转义／HTML 纯度验收，不通过项由转换器或 `baseline/en-patches/` 格式补丁修，禁为 `en/` 关规则。1.1 的 `apply-add`／`rebuild_catalog`／`summary_sync` 重建受影响件后跑 lint；1.2 的转换器输出逐项过共同规则面（`MD003/025/041`、`MD022/031/032/058`、`MD040`、`MD047/012/009`、`MD034`、`MD049/050`、`MD060` compact＋aligned_delimiter），每项入 golden／单测；1.3 的 `compare`／`detect_updates`／`reopen`／`retranslate` 触发 `en/` 变更后跑 lint，不得静默带入下一环节。

**Related Entries 本地交叉引用（ADR-0122，2026-12-07 用户裁定）**：相对 `../<slug>/`、绝对 `/entries/<slug>/` 与归档 `/archives/.../entries/<slug>/` 一律映射为 `en/<letter>/<slug>.md` 的本地链接；内层方括号转义；本地目标缺失只登记 `missing_entry_links` 与报告 TSV，**不回退外链、不降级纯文本、不删链**。1.1 重建受影响件、1.2 转换输出、1.3 变更交割后均须检查；缺口处置由用户另行裁定。

### 2.2 全部 `tools/*.py`

以 T030 产出的逐文件清单为准，按族分批（检查/审计、术语/登记、抓取/浏览器、生成器/运维、库与测试）。任何文件不得因“低频/B 级/D 级”留下；用户裁定覆盖 064 LPR-3 的例外。

**CI 调用面补口（2026-12-03 用户裁定）**：`specs/053-en-template-audit/bin/reassemble.py`／`page_assemble.py` 不被 T030 的 `tools/*.py` 清单覆盖，却由 `en-roundtrip.yml` 直接调用；由 T056 迁移。T042 的本地判据仍为 `git ls-files 'tools/*.py'` 为空，CI 面另以“工作流无 python 调用”复核（`create-pdf.yml` 按 2026-12-03 裁定豁免）。

### 2.3 语义风险

`yuanwen`／`parser` 受 I2／I3 逐字节锁定；`re` 的回溯/反向引用/lookaround 与 `unicodedata` 行为须逐条重放；浏览器抓取器须另选 Rust CDP 方案并过试金石。样本不过即停（ADR-0039）。

## 3 双审豁免落地

- ADR-0103 已立；`rules/04` 第 125 行、`rules/10` §4 评估者条、`rules/README` 偏离表、ADR-0093／ADR-0095 状态同步。
- 同一 actor 可完成 tr-02…sg-03；`task_ops` 与 `check_academic` 移除 actor 分离硬拒；evidence 记录“单审/同人”。
- EP-04 校准改为单评＋方法/局限；不得称“统计一致性”。

## 4 缓存与构建体积

- `sep clean --cache`：白名单、干跑默认、`--go` 删除、`.mimosa`／`target` 显式开关；报告 schema `sep-cn-cache-report/1`。
- 构建：release 保持 thin LTO＋strip＋单 codegen unit，并采纳 `panic="abort"`（2026-12-01 实测 9,267,200 → 6,396,416 字节，−31.0%；见 `results/cache-2026-12-01.md`）；CI 缓存只保 registry 与必要 target 子目录；禁止整仓 target 缓存。
- 首轮清理：干跑报告已落 `results/cache-2026-12-01.md`；实际删除待用户确认（`.mimosa` 约 7.95 GB、`target` 约 2.54 GB 需显式开关）。
- 二进制入库：`.gitignore` 显式忽略 `/sep-core/target/`、`*.exe`／`*.pdb`／`*.dll`／`*.rlib`／`*.rmeta`／`*.dSYM/`；`check_junk` 与 `rust.yml` 的 `git ls-files` 断言双拦。

## 5 执行顺序

W0 治理/合并 → W4 缓存首轮（立即）→ W3 1.1 链 → W3 1.2 转换器 → W3 1.3 交割 → W2 069 TBX → W3 其余 Python → W1 064 剩余（EP 与 E2E 残留）→ W1b 064 治理与状态收口 → 收口。
并行分组以 `tasks.md` 的“并行任务组”为准：070-1～070-4 与 070-T013-AZ 可同时起；070-5 为串行收口；070-6 为 T063→（T064–T067）→T068→T069 的工程治理段，共享面串行。
069 TBX 与 1.1–1.3 全量 Rust 在 `sep-core` 同仓，必须串行提交，禁止并行会话共树写同一批文件。

## 6 开放项

- **TBD-00**：2026-12-04 用户销项（确认无此需求）。
- **EP-05／EP-06**：2026-12-04 用户注销（不再执行，不作欠账；历史阻塞记录与 schema 保留）。
- MQM 2.0 版本选择已在 EP-04 中定为 Linear Calibrated；其余 069 TBD-01—08 与标准采购仍待外部输入。
- 064 残留：G14 已裁定全量普查（不抽样，1873 件全部候选），排期执行；G28 已建五段基准；G13 已立 ADR-0105。
- 069 T083 的 TBD-01—08 仍需逐项裁定；070 不代裁。

## 7 Rust 工程治理（2026-12-03 增补，暂不执行）

- **任务正本**：`ren-wu-shu-rust-engineering.md`；任务 T063–T070（摘要见 `tasks.md` W6）。
- **范围**：`sep-core` 结构与工程管理（workspace／lib＋bin、依赖、构建、缓存、产物、清理、发布、开源治理、标准对标）；本地长期脚本与 CI 的全面 Rust 化（CI 必要第三方工具白名单除外）。不含译文、`en/`／`html/`、站点栈。
- **验收**：以任务书 §0.4 总表与 §3 各任务判据为准；关键红线为 Tier A＋B 脚本 Python 计数 0、白名单外工作流无 `setup-python`／`python tools/`、`sep check --list-gates` 25 门全 Rust、缓存／清理有预算与净构复验、标准矩阵无“未核证即符合”。
- **顺序**：T063（基线／标准／ADR）→ T064–T067（结构／构建／缓存／清理，可并行但共享面串行）→ T068（本地脚本）→ T069（CI）→ T070（规则合入 rules／AGENTS.md）→ T060–T062 收口。
- **前置裁定**：Q1–Q8 已于 2026-12-03 全部裁定（A／B／A／C／C／B／C／A；详见任务书 §10 与 `results/w6-rulings.md`）；用户 2026-12-03 批准开工。T063 的 4 份 ADR（0108–0111）已 accepted，T064–T070 可动结构、依赖白名单、缓存策略与工作流。
- **关系**：T063 复用并扩展 `rules/standards.json`；T068 承接 T039／T031／T034／T056／T040；T069 承接 T055 与 `create-pdf` 豁免（2026-12-03 裁定）；T070 把 W6 结论合入 `rules/` 与 `AGENTS.md`；T060–T062 的最终验证与收口覆盖 W6。
