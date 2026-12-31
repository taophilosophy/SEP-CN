# 090 全量复核补遗（2026-12-31）

- 复核基点：`origin/main`＝`7dd5e171`（含 `14a0398f` 与并行会话提交 `7dd5e171` 方法论 v3 对齐；隔离干净工作树 `C:/Users/ykla/Documents/SEP-CN-wt3`）。
- 方法：对照 089 `01-sep-cn-findings.md`（64 条）与 090 台账（85 条：A01–A20、B01–B20、C01–C21、D01–D20、E01–E04）逐条静态核验当前代码、规则与工作流；在隔离树运行 `cargo test --locked`（库 1658 通过、0 失败，集成套件全过）。基线 `14a0398f` 的远端 CI 六项全绿；`7dd5e171` 为并行会话新提交，本补遗按其实际代码状态判定。
- 口径：本文件为补遗，不改写 089 原始分册证据字节；089 各条最终处置状态以本文件 §2 为准。090 台账状态字段按 §3 勘误。

## 1 总账

### 1.1 089 台账（64 条）

| 严重度 | 条数 | 本轮复核后的最终状态 |
| --- | ---: | --- |
| 致命 | 1 | 已修 1 |
| 高 | 35 | 已修 2（002、003）；部分修 19；未修／开放 10；设计裁定／后置 WIP 4（031–034） |
| 中 | 26 | 已修 12（038、042、043、044、046、047、048、049、056、057、058、059）；部分修 11（037、039、040、041、045、050、051、052、054、055、062）；环境记录／后置 3（053、060、061） |
| 低 | 1 | 合规记录 1（063） |
| 信息 | 1 | 设计裁定／后置 WIP 1（064） |

合计：已修 15、部分修 30、未修／开放 10、设计裁定／环境记录／合规记录 9。与 090 实施记录 §5 相比，中危“已修 13”更正为 **12**：SEP-045 的 R7.1 分类虽已扩四类，但 `rules/05/ci-workflows.md` 仍缺逐 action 理由与替代表（对应 090 D09），改记部分修。高危及高项中 SEP-004（`check_archive` 读错仍吞）、SEP-020（多 `langSec` 后者覆盖仍存）、SEP-027（`lint-pr` 逗号分隔与过滤面缺口）亦改记部分修。

### 1.2 090 台账（85 条）

已修 28、部分修 23、开放 31、记录 2、完成 1（合计 85）。较台账初版（已修 30、部分修 16、开放 36、记录 2、完成 1）：D11、D13、E01 因 S2 整改或复核确认改记已修；A11、B03、B06、B19、D01 因残余或回归改记部分修；D12 改记部分修；C14 更新为部分修（三项已修，阈值 0 语义未修）。

## 2 089 台账逐条复核结果

| 编号 | 严重度 | 最终状态 | 依据与残余 |
| --- | --- | --- | --- |
| SEP-001 | 致命 | 已修 | `checks/clean.rs` 逐层 `symlink_metadata`／重解析点跳过、`canonicalize` 限根、保护前缀、tracked 保护、junction 回归测试 |
| SEP-002 | 高 | 已修 | `target` 仅显式 `--include-target` 可清；保护判定按规范路径；`.secrets`／`.env` 入 `never_delete` |
| SEP-003 | 高 | 已修 | `rust-target` 只清 `debug`／`incremental`／`llvm-cov-target`，`release` 始终保留；cache 模式 `tracked_set` 失败即 `E_GIT` exit 3 |
| SEP-004 | 高 | 部分修 | `netbuild-weekly.yml` 已落（无缓存、独立 `CARGO_TARGET_DIR`、双次净构比对）；`v2.rs::check_archive` 读错仍 `unwrap_or_default()` 当空字节，4 周机检未实现 |
| SEP-005 | 高 | 部分修 | `rust.yml` 已增字节报告与超限 `::warning::`；实测 release 仍约 15.8 MB 超 10 MiB，裁剪方案／ADR 预算裁定未落 |
| SEP-006 | 高 | 部分修 | `rust.yml`／`checks.yml` 已改 registry-only＋完整指纹＋摘要后移；每日 job 仍无 cargo 缓存（D04） |
| SEP-007 | 高 | 部分修 | cache 报告增 `budget`／`retention`／`outside`／warnings，超预算不阻断；非 cache `Target` 仍仅 `path`／`kind`，缺 8 字段与结构化 `skipped` |
| SEP-008 | 高 | 部分修 | `link_cache` 7 天 TTL、`net_error` 不缓存、harvest cache 入策略；仍无独立 `net-link-cache` 类，Python／VitePress 兼容类未清 |
| SEP-009 | 高 | 未修 | `all.rs` 以 `strict=true` 运行 `term-concepts`，`--list-gates` 的 `run` 字符串无 `--strict`，CI 仍恒宽 |
| SEP-010 | 高 | 部分修 | baseline 缺失／坏 JSON 报数据错、空基线阻断；`iter_entries` 只枚举在盘文件，删 `en/` 文件、缺 `html/<slug>/index.html` 仍不能全拦 |
| SEP-011 | 高 | 未修 | `deep` 仍为字母多重集比较，词序打乱可通过；软信号仍计入阻断 |
| SEP-012 | 高 | 部分修 | `style` 引号跨行／嵌套配对已修并加测试；`--all` 的 `style` 键仍跑 `pairs`，真正 `sep check style` 未进 CI |
| SEP-013 | 高 | 未修 | `kind=="link"` 远端／绝对图片仍跳过；缺 `en/assets` 仍 `mirror_skipped`；`html_only` 未入 hard；未支持引用式图片／`srcset` |
| SEP-014 | 高 | 未修 | `images` 仍默认写／删 `state/image-report.md`，写失败只改布尔；`REPLAYING` 未覆盖 `images` |
| SEP-015 | 高 | 未修 | 仅 `terms` 消费 `replaying()`；golden 无回放命令白名单／临时状态隔离，标志手动置位复位非 RAII |
| SEP-016 | 高 | 未修 | `retired` 缺 `retire_reason` 仍默认“未登记退役理由”通过；回放不比 warnings |
| SEP-017 | 高 | 未修 | `SEP_TERM_ANCHOR_NONE` 仍可换表；`threshold_pct <= 0` 仍改 2.0；`valid_parsed_not_penalized` 仍硬编码 true |
| SEP-018 | 高 | 未修 | `python-zero` 仍只读 `git ls-files`，漏未跟踪 `.py` 与 `specs/<NNN>-*/` 活跃文档引用 |
| SEP-019 | 高 | 部分修 | S2 增显式路径过滤与缺文件 exit 2；`SCAN_DIRS` 仍含不存在顶层名、`EXEMPT` 仍按 basename、`limits_for` 仅认 `rules/0X` |
| SEP-020 | 高 | 部分修 | TBX 已改 `roxmltree` DOM 解析、根与闭合校验、实体解码、往返 parity；同条目多 `langSec` 仍后者覆盖前者（C08） |
| SEP-021 | 高 | 部分修 | `rust.yml` TBX 缺失已 fail-closed；TBX parity 仍未入 `--all`，`local_parity` 缺文件仍 skipped 绿 |
| SEP-022 | 高 | 部分修 | `terms` 默认只读；但 `SEP_TERMS_WRITE_REPORTS=1` 仍可在 `--all` 静默开启写盘（B13），`images`／`qchain` 仍写 state |
| SEP-023 | 高 | 部分修 | 多写入已原子化；`divergence::carry` 仍直写快照／合并结果／冲突件并吞错，`analysis`／`tbx_export` 等切点遗留 |
| SEP-024 | 高 | 部分修 | `task` 原子写用唯一临时名＋`create_new`；`ledger` 仍 `.pid.tmp` 固定名、`codec` 自造临时写未统一委托 `atomic_file` |
| SEP-025 | 高 | 未修 | TBX 写库锁仍无 token，`Drop` 无条件删锁，300 秒租约到期回收可误删接管者锁（C12） |
| SEP-026 | 高 | 部分修 | release tag／版本校验、notes、SBOM 范围、SUPPLY-CHAIN 已修；Windows gnullvm 发布腿仍缺（D02） |
| SEP-027 | 高 | 部分修 | `format.yml` fix 作业冻结面排除、禁改断言、`xargs -d '\n'` 已修；`lint-pr` 仍逗号分隔且过滤面缺 `translations/`、golden fixtures、en-patches、en-errata，`lint-en` 无非空断言 |
| SEP-028 | 高 | 部分修 | 6 处文档一致改 TBX 事实源；代码默认源仍读 MD（`term_concepts` REG、`relations`、`tbx::source_desc`） |
| SEP-029 | 高 | 部分修 | CONTRIBUTING／GOVERNANCE／ci-workflows 已改；`sep-core/README.md` 仍写黄金 31 例与 `run_golden.py`，`tools/README.md` 仍称 Python 标准库 |
| SEP-030 | 高 | 部分修 | README／REUSE／NOTICE 许可分层，CITATION 增 `notes`；`license` 仍单列 BSD、`public/**` 第三方图标未分列（D15） |
| SEP-031 | 高 | 后置-WIP | `rust_live.rs` 未入 `origin/main`，WIP 只读 |
| SEP-032 | 高 | 后置-WIP | 关系多义规则属 WIP，未入库 |
| SEP-033 | 高 | 后置-WIP | 多义分类 JS 与旧快照属 WIP，未入库 |
| SEP-034 | 高 | 后置-WIP | `d137_recheck.js` 未跟踪，未入库 |
| SEP-035 | 高 | 部分修 | R8.5、35 件 JS 冻结清单（sha256）、`python-zero` JS 扫描已落；未另立 `script-policy`，未遍历未跟踪脚本与活跃 specs 文档 |
| SEP-036 | 高 | 未修 | `specs/073-residual-consolidation/bin/p02_apply_blank.js` 仍在库并保留直接写库路径，未改 Rust 或停用 |
| SEP-037 | 中 | 部分修 | ADR-0149 退出码契约、TBX `E_PARSE` 改 3；存量裸字面 2／3 仍有 43 处，缺账本仅 `data.error`、roundtrip 缺输入 3 与 summary 缺输入 2 未统一 |
| SEP-038 | 中 | 已修 | `try_parse_from`＋`--json` 下 `E_USAGE` envelope exit 2；help／version exit 0；spawn／join 失败 exit 3；`cli_usage` 3 例 |
| SEP-039 | 中 | 部分修 | `doc-size` 显式路径＋缺文件 exit 2，`StandardsTable` 冲突 `E_CONFLICT`；`jobs_match_gates_exactly` 仍只比键集，无参数等价测试 |
| SEP-040 | 中 | 部分修 | 根白名单修、`rules/01` 改指 `rules/layout.json`；`junk` 模式仍只扫 tracked，`layout` 读根失败仍返违例字符串而非 exit 3 |
| SEP-041 | 中 | 部分修 | `quotes` 扫未跟踪／缩进冲突标记／清死路径，`style` 跨行配对；真正 `style` 仍未进 CI／`--all` |
| SEP-042 | 中 | 已修 | 括号链接解析、`resolve` 限仓根、`bad_names` 扩充、`norm_rel`、`mu-lu-s-dedupe` 原子写；存量 orphans／frontmatter／near_empty 维持报告项 |
| SEP-043 | 中 | 已修 | `all.rs` 注释改为 CI `state/sep` 布局说明 |
| SEP-044 | 中 | 已修 | `relations --out` 原子写、建父目录、失败 `E_WRITE`＋exit 3，含单测 |
| SEP-045 | 中 | 部分修 | R7.1 分类与钉 SHA 要求已修；`ci-workflows.md` 缺逐 action 理由／替代表（D09） |
| SEP-046 | 中 | 已修 | `--unshallow` 浅克隆守卫；`ci-workflows` 门数改动态口径 |
| SEP-047 | 中 | 已修 | scorecard 补 dispatch＋`upload-sarif`；sonar `continue-on-error` 与参数白名单；CodeQL 旧注释清理 |
| SEP-048 | 中 | 已修 | pins 未知标签 FAIL、catalog-drift 去吞错、en-roundtrip 保留真 rc、SECURITY 历史标注、Auto-Assign 权限 |
| SEP-049 | 中 | 已修 | 宪法 v1.5、`rules/06`、`CONTRIBUTING` 统一为本地 `--sync-headers`、CI 只校验 |
| SEP-050 | 中 | 部分修 | CHANGELOG 80%、`.gitignore` 清理、R4.3 去固定序号；AGENTS 仍写 `yuanwen`／I2／I3，070 tasks 旧计数，R8 owner 路径裸相对 |
| SEP-051 | 中 | 部分修 | 删除失败逐项收集、`deleted` 记录；`scan_children`／`expired_files` IO 静默、`remove_dir` `let _ =` 遗留 |
| SEP-052 | 中 | 部分修 | `--cache --check/--strict` 透传；`--state`／`--script`／`--artifacts`／`--class` 别名未加（ADR-0111 已注记） |
| SEP-053 | 中 | 环境记录 | ADR-0134 补 1.101.0 回退保留项与判定口径；本机 PATH 的 `.llvm-shim` 死项未清（仓库外环境项） |
| SEP-054 | 中 | 部分修 | `[profile.dev] debug = "line-tables-only"`、第三方 `debug = 0`、workspace `proptest`、netbuild `SOURCE_DATE_EPOCH`；无 remap／`build.target` |
| SEP-055 | 中 | 部分修 | ureq／tokio／Q8 表／`cargo doc --locked` 修正；CI deny 0.22.2 与本机 0.22.3、`DEPENDENCIES.md` 根路径、`cargo tree -d` 字面判据遗留 |
| SEP-056 | 中 | 已修 | 6 个超 2000 行模块拆分、内部项 `pub(crate)`、3 个集成测试补 `#![forbid(unsafe_code)]` |
| SEP-057 | 中 | 已修 | `rules/layout.json` 增 target、`.screenshots` 入 policy、clean／junk 共用策略、`tools.md` 计数修正 |
| SEP-058 | 中 | 已修 | ADR-0111 带编号表 1；`clean_policy::require_class` 取消未知 kind 兜底；预算／保留期单源 |
| SEP-059 | 中 | 已修 | C83 GB/T 38674-2020 复核“继续有效”快照、C29/C31/C38 状态、S07 改 SPDX 3.0.1、standards V6–V8 |
| SEP-060 | 中 | 后置-WIP | `i_c_writeplan.js` 未入库只读 |
| SEP-061 | 中 | 后置-WIP | p13 分类 JS 未跟踪只读 |
| SEP-062 | 中 | 部分修 | R8.5、35 件 JS 清单、`python-zero` JS 判据；门键仍 `python-zero`，未遍历未跟踪脚本与活跃 specs 文档 |
| SEP-063 | 低 | 合规记录 | CITATION 结构、NOTICE、LICENSES、hooks、gitbook 配置核对通过；许可分层残余随 SEP-030／D15 |
| SEP-064 | 信息 | 后置-WIP | WIP 综合处置建议仍适用（`rust-live`／relations／JS 不入库） |

## 3 090 台账状态勘误与分片残余

### 3.1 状态字段勘误

| 编号 | 原状态 | 复核后 | 说明 |
| --- | --- | --- | --- |
| A11 | 已修 | 部分修 | 空 `replace` 误判已修；读 html 失败仍 `unwrap_or_default()` 吞错（`phase12.rs:248-253`） |
| B03 | 已修 | 部分修 | 缺 `citations` 数组／非 bool `q_layer`／空 quote／缺 `quotations.tbx` 已修；`citations:[]` 或全 `q_layer=false` 仍退出 0，非对象条目被静默跳过 |
| B06 | 已修 | 部分修 | 畸形 `files[]` 与空 `entries` 已修；entry 缺 `files` 键或非数组仍静默跳过（`divergence.rs:38`） |
| B19 | 已修 | 部分修 | 根与 `specs/` 读失败已记 issue；`check_l4` 子目录 `read_dir` 失败仍 `continue`（`layout.rs:177-191`） |
| C14 | 部分修（无） | 部分修 | `try_parse`／`DocSize`／`StandardsTable` 已修；`term_anchor.rs:72` 的 `--threshold 0 → 2.0` 仍在 |
| D01 | 已修 | 部分修（回归） | `release.yml:23-37` 的 ref／tag 校验步骤排在 Checkout 之前，无 `.git` 与 origin，`git ls-remote` 必失败，会阻断全部 tag 发布 |
| D11 | 开放 | 已修 | `catalog-drift.yml` 去 `|| true`／`continue-on-error`，失败开 issue（S2 SEP-048） |
| D12 | 开放 | 部分修 | unknown 标签已 FAIL；`with.ref` 等钉版仍未校验（`pins.yml` 只扫 `uses:`） |
| D13 | 开放 | 已修 | scorecard dispatch＋`upload-sarif`；sonar `continue-on-error`（S2 SEP-047） |
| D15 | 开放 | 部分修 | README／REUSE／NOTICE 许可分层、CITATION 增 `notes`；`license` 单值与 `public/**` 第三方图标未分列 |
| E01 | 部分修 | 已修 | `specs/README.md` 与 `specs_index.rs` 已含历史档案说明 |

### 3.2 复核后分片状态

- A 片：已修 A01、A03、A05、A07、A14；部分修 A02、A08、A09、A10、A11、A16、A20；开放 A04、A06、A12、A13、A15、A17、A18、A19。
- B 片：已修 B02、B08、B18、B20；部分修 B03、B06、B07、B09、B19；开放 B01、B04、B05、B10、B11、B12、B13、B14、B15、B16、B17。
- C 片：已修 C02、C04、C06、C10、C16、C17、C18、C19；部分修 C01、C14、C21；开放 C03、C05、C07、C08、C09、C11、C12、C13、C15、C20。
- D 片：已修 D03、D05、D07、D08、D10、D11、D13、D14、D17、D20；部分修 D01、D02、D04、D06、D09、D12、D15、D16；开放 D18、D19。
- E 片：E01 已修；E02、E03 记录；E04 完成。

## 4 补遗新增发现

| 编号 | 严重度 | 位置 | 说明 | 建议 |
| --- | --- | --- | --- | --- |
| N0 | 高 | `rules/reference/translation-methodology/{README,CONTRIBUTING,RELEASING,SECURITY,AUDIT-2026-12-31}.md`；`sep-core/src/checks/python_zero.rs` 活跃文档面 | 并行会话提交 `7dd5e171` 新增参考技能文档后，`sep check python-zero` 在 `origin/main` 命中 14 处 Python 调用；本地实测 rc=1，远端 CI“仓库一致性门禁（矩阵）”run `52903206942` 仅 `零 Python 防复发` 作业失败（其余 5 项成功） | 把第三方参考副本 `rules/reference/**` 从活跃工具文档面排除（不改写上游技能文档），在规则／ADR 记录该参考例外；`python-zero` 增回归夹具；同时核查该参考目录下 `.py` 不被 `tools/`／`specs/` 面误计 |
| N4 | 高 | `.github/workflows/release.yml:23-37` | D01 修复引入发布链回归：ref／tag 校验步骤在 Checkout 之前，runner 工作区无 `.git` 与 origin，`git ls-remote --exit-code --tags origin` 必失败，所有语义化 tag 发布会被第一步 exit 1 阻断（仅 main 触发的 CI 不覆盖 tag 路径） | 将校验步骤移到 Checkout 之后（先取回归/tag 再 `ls-remote`），或改用 `gh api`／API 校验远端 tag；补工作流静态测试（步骤顺序断言） |
| N1 | 低 | `sep-core/src/checks/standards.rs:142-153` | V8 本地路径前缀匹配直接取 `read_dir` 首个命中，目录枚举无序；同一前缀存在多个候选时判定不稳定 | 收集全部候选并排序；仅唯一前缀命中才算通过，否则记缺失 |
| N2 | 低 | `sep-core/src/checks/summary.rs:116-130` | `balanced_link_target` 未处理反斜杠转义，链接目标含 `\)` 时会被提前截断 | 解析时跳过转义字符（如 `\)`、`\(`），补反例单测 |
| N3 | 中 | `sep-core/src/checks/divergence.rs:581-583,616-628` | SEP-023 残余未列：`carry` 的冲突件、快照与回滚仍直接 `std::fs::write`，部分错误被 `let _ =` 吞 | 统一改 `atomic_file::write_atomic_str`，写失败显式 `E_WRITE`；回滚失败并入错误列表 |

## 5 待批准事项（逐条）

1. **先修 N0 与 N4（两项高优先回归）**：N0 将第三方参考副本 `rules/reference/**` 从 `python-zero` 活跃工具文档面排除并记录例外（不改写上游技能文档），补回归夹具；N4 将 `release.yml` 的 ref／tag 校验移到 Checkout 之后并补步骤顺序断言；两项修复后恢复 `main` 全绿与发布链可用，再叠加本补遗提交。
2. 以本补遗为正式记录：提交并推送本文件，同步 090 台账 §3.1 状态勘误，在 089 分册首部加指向本文件的说明（不改原始证据）。
3. 修正 089 实施记录 §5 的中危汇总：已修由 13 改为 12（SEP-045 降为部分修），部分修 11、环境／后置 3。
4. 修 SEP-009／SEP-039：统一本地与 CI 的 `term-concepts --strict` 参数，`style` 键与真正 `sep check style` 语义对齐，补逐门参数等价测试。
5. 修 SEP-017：门禁路径忽略 `SEP_TERM_ANCHOR_NONE`（仅显式调试旗标可覆写并发 warning）；`--threshold 0` 合法、仅拒负值；`valid_parsed_not_penalized` 按实计算。
6. 修 SEP-016：`retired` 缺理由判失败；回放比对 warnings；`shape` 数组路径全元素校验。
7. 修 SEP-010／SEP-011：fidelity 以 baseline 与实际文件双向核对，缺 `en/` 文件与缺 `html` 页阻断；`deep` 换词元序列比对，软信号移 warnings。
8. 修 SEP-013／SEP-014／SEP-015：images 缺 `en/assets` 不跳过、`link` 远端入检；报告写入与 `REPLAYING` 白名单／RAII 统一隔离。
9. 修 SEP-018／SEP-062 与 B13：脚本扫描覆盖未跟踪文件与活跃 specs 文档，门禁路径无条件禁用 `SEP_TERMS_WRITE_REPORTS`（改显式 `--write-reports`），保留 `python-zero` 键兼容并评估 `script-policy` 别名。
10. 修 SEP-019／SEP-040：`doc-size` 修 `SCAN_DIRS`、精确豁免与 `rules/\\d{2}-` 阈值；`junk` 覆盖未跟踪垃圾；`layout` IO 失败 exit 3。
11. 修 SEP-021／SEP-022：TBX parity 纳入 `--all`／缺 TBX 不 skip 绿；默认只读彻底化。
12. 修 SEP-025／C12：TBX 写库锁改标准库 `File::try_lock` 句柄锁（进程退出自动释放），删除租约／token 竞争。
13. 修 SEP-028：代码默认源与 `source_desc` 切 TBX，同步金样与 TBX 快照。
14. 修 SEP-005／SEP-026／D02／D06：评估裁剪或经 ADR 调预算；补 Windows gnullvm 发布腿。
15. 修 SEP-030／D15 与 SEP-035／SEP-036：许可元数据分列、第三方图标归属；停用／Rust 化 `p02_apply_blank.js`。
16. 修其余开放／部分修项（A/B/C/D 片与 N1–N3），按切片分批提交并逐批回归。
