# 069 WP-07 标准基线与需求追踪：B4 执行报告

- 日期：2026-12-05
- 归属：073-B4（源 070-T025；069 T081–T105，25 项）
- 执行：主代理单干（ADR-0034）
- 基点：HEAD `b5dc7b24a` 之后；TBX／MD 的提交态哈希见 `results/m7/wp05.md`。

## 1 完成（14 项）

| 项 | 产物 | 判据／说明 |
| ---- | ---- | ---- |
| T081 | `results/standards/baseline.tsv`＋`README.md` | 19 条标准（不是 18：spec §3.1 实为 19 行）；A 级 8 条带官方 URL，E 级 11 条“官方页未取得、不得引用”；条款级全部未取得 |
| T082 | `results/standards/traceability.md` | FR 36＋NFR 21＝57 行，每条有验收方法、任务号／落点、标准依据；无空落点 |
| T083 | `results/standards/tbd-confirmation.md` | TBD-01—08 逐项状态；设计层 8／8 定案，仅 TBD-07 下单与 CI 分钟预算为用户动作 |
| T084 | `results/concurrency-test.txt` | `RAYON_NUM_THREADS=1/4/8` 三档：`termbase check` 输出 md5 全同（`8d5a7760…`），`render --check` 全同（`05f78504…`）；本机 4 逻辑核（非 8 核）；墙钟 jobs=1 1173 ms、jobs=4 1420 ms（单表渲染，4 档无收益，如实记录，不设阈值） |
| T085 | `results/unsafe-check.txt` | `git grep "unsafe {"` 0 命中；`#![forbid(unsafe_code)]` 与 `[lints.rust] unsafe_code="forbid"` 在位；clippy `-D unsafe_code` 与 cargo deny 在提交态 worktree 绿（`m7/cargo-three.txt`） |
| T086 | `results/standards/clause-gap.md` | 条件任务：未取得正文 → **不适用**，已留痕 |
| T088 | `baseline/termbase/tbx-person-profile.md` | 人名 profile 全字段与枚举（含 T050 例外登记）；机器侧 `profile/profileVersion/sortProfile` 已在 `tbx.rs` 实现 |
| T092 | `results/standards/procurement.md` | 11 组采购清单与优先级；预算待询价（不编价格）；下单为用户动作 |
| T093 | `results/standards/watch.md` | 6 项在研观察表；半年巡检、60.60 后 90 天评估 |
| T094 | `results/standards/impact-template.md` | 四栏模板（受影响需求／需改字段／迁移代价／是否立即切换） |
| T095 | `results/standards/secondary.md` | C／D 级台账建表；本轮无 C／D 来源支撑判据，空表留痕 |
| T096 | `baseline/en-patches/schema.md`＋`baseline/en-errata/schema.md`＋`baseline/en-errata/manifest.json` | 补丁侧 `sep-cn-en-patches-dir/1`（id `P-NNN`、slug、sha256、expect）；勘误侧 `sep-cn-en-errata/1`（派生 `errata_id`）；manifest 580 条、580 唯一 id、554 有 slug、2 条挂补丁；均声明不以 TBX 承载 |
| T097 | `results/disaster-recovery.md` | RTO ≤4 工作小时／RPO=0（默认目标，待用户确认）；git 远端／本地克隆／离线备份三级路径；演练步骤引用 T043 |
| T100 | `results/no-db-verification.md` | `cargo tree` 中 DB crate 0 命中；一级判据全部由 Rust 直接比对承担 |
| T101 | `results/reporting.md` | LaTeX 仅排版、Lean 仅离线评估，均不作判据；不入 CI |
| T105 | `results/volume-plan.md` | 条件任务：6.6 MiB／5.1 MiB、9,244／4,935 条，未达 20 MB／50,000 → **不适用** |

## 2 部分（1 项）

| 项 | 已做 | 缺口 |
| ---- | ---- | ---- |
| T091 | `baseline/termbase/schema/terms.rng`、`persons.rng`（RELAX NG，非规范性，含 id 模式与 descrip 枚举） | 本机无 `xmllint`／`jing`／`lxml`／`xmlschema`，V22“与 Rust 校验器同一组正反例对账”未执行；不称完成 |

## 3 阻塞待裁（1 项）

| 项 | 情况 | 需裁内容 |
| ---- | ---- | ---- |
| T098 | 跨机并发写策略未定；现行实践是“提交即推＋rebase，禁 force”，但无 ADR | 二选一：**单写者令牌** 或 **分支合并**。推荐分支合并（跨机令牌无法强制，现行纪律已按分支合并运行）；须用户裁定后另立 ADR |

## 4 未开始（7 项，代码类）

T087（`termbase export --style dca`）、T089（`termbase repair`／`rebuild`）、T090（proptest 三类 ≥10k）、T099（L0 直接判据层＋Merkle manifest）、T102（Merkle 实现）、T103（Merkle 规则测试）、T104（`check --inventory`／`--limits`）。

**原因（不是借口，是执行面事实）**：主树 `sep-core` 在并行会话中有未提交的 `termbase/*`、`task.rs` 改动，`cargo test` 无法编译（`m7/wp05.md` §T045 已记录）；上述 7 项均需在同一 crate 新增子命令或依赖，若叠加写入会与在途改动互相破坏，且无法编译验证。按“禁止在不可编译树上叠加新功能”的纪律，本批不写代码，待并行会话落定后另批执行（仍属 073-B4，不销号）。

## 5 代码批补充（2026-12-06，用户批准后）

主树 `sep-core` 落定可编译后，在同一批完成 7 个代码项与 T098：

| 项 | 实现 | 证据 |
| ---- | ---- | ---- |
| T104 | `termbase check --inventory`／`--limits`（白名单＋manifest 分卷分支；反例 exit 1） | `t104-inventory.md` |
| T087 | `termbase export --style dca`（termEntry／langSet；deterministic＋field_equivalent；二次导出 sha256 全等） | `t087-t089-report.md` |
| T089 | `termbase repair`／`rebuild`（git 恢复＋重校验；隔离树删 TBX 演练通过） | `t087-t089-report.md`、`t089-drill.txt` |
| T090 | proptest 折叠／序列化／往返各 10k（4 passed，12.22 s）；发现并登记 ẚ 两轮收敛边界（与 Python 一致） | `t090-t103-report.md` |
| T099／T102 | `sep merkle build/verify`（tree／flat／set；奇节点 promoted；改单文件定位） | `t090-t103-report.md` |
| T103 | proptest 排序／配对／奇节点各 10k（3 passed，3.97 s）；全量 9,675 文件／697 MB／819 ms（4 核） | `t103-full-timing.txt` |
| T098 | ADR-0119 分支合并（用户 2026-12-06 批准） | `rules/adr/0119-…md` |

**最终计数**：25 项＝完成 23（含 T098；T091 于 2026-12-06 补完 V22 对账）＋不适用 2（T086／T105）。B4 已全部闭合。

## 6 结论

- 25 项：完成 14、部分 1、阻塞待裁 1、不适用 2（T086／T105 条件任务）、未开始 7。
- 文档与台账类已闭合（标准基线、追踪矩阵、观察表、采购、模板、灾备、无库、报告层、数量预案）；代码类未动，原因与后续批次已登记。
- **不把“文档齐”写成“WP-07 完成”**；T087／T089／T090／T099／T102／T103／T104 与 T098 的裁定仍是 073-B4 的未闭合项。

## 2026-12-19 复核整改

- **§5 取代 §6 旧结论**：§5“代码批补充（2026-12-06）”是现行结论；§6“完成 14、部分 1、阻塞待裁 1、不适用 2、未开始 7”为 2026-12-05 历史快照，保留不改，但不再作为 B4 现状。最终计数：**25 项＝完成 23（含 T098；T091 已按 2026-12-06 证据补完 V22 对账）＋不适用 2（T086／T105 条件任务）**。
- **ADR 落点**：TBD-08 已落 **ADR-0129**（`rules/adr/0129-术语指纹算法与profile版本规则.md`，accepted，2026-12-19；索引已登记）。任务书原拟 0128，因 2026-12-19 并行整改已使用 0128（缺失本地条目链接按引用标题存否回退纯文字），按编号约定顺延为 0129；ADR 内容与 TBD-08 一致（SHA-256、长度前缀编码、字段序、Merkle 规则、`sortProfile v1`、profileVersion／指纹版本升版规则）。
- **标准基线 v2**：`results/standards/baseline.tsv` 升级为 v2（19 条，A 19／E 0，全部补官方 URL、精确发布日与检索日 2026-12-19，`clause_level` 仍全为“未取得”）；S03／S04 发布日由误填的 `A` 修正为 2022-07-08；S04／S03 现行 90.92 与 DIS 40.20（2026-11-27 启动）、S19 DIS 40.60（2026-12-08）、S01 URL 与 CD 30.99 已核对；原 E 级 11 条（S03–S10、S14、S16、S18）升 A。核验方式为 ISO 官方页经检索/代理复核（iso.org 直连 403，不声称直连）与 openstd.samr.gov.cn 官方页；边界见 `results/standards/README.md`。
- **traceability 复核更新**：`results/standards/traceability.md` 保持 57 行（FR 36＋NFR 21）与全部原 ID；FR-26／FR-31／FR-32／FR-34／FR-35／FR-36、NFR-17／18／21 已按 T087／T089／T091／T090／T102／T104 等证据改为 done／已验，末尾“未闭合项”更新为仅余外部采购／日历事项。本轮为逐行核对更新，未使用脚本重生成。
- **T091 口径**：§5 记 T091 于 2026-12-06 以 `lxml 6.2.1` 复跑 2 正 3 反一致（`t091-rng-report.md`）；2026-12-19 本轮未复跑，现行 `traceability.md` 记为 done（依据上述历史证据），**待主代理按现行表复跑确认**。
- 其他同步：`specs/069-tbx-standardization/tasks.md` 已按 B 组验收把 T028、T031–T037、T041–T050、T051–T053 置 `[x]` 并保留历史文本、行尾补完成日期／证据指针；T081 行“18 条”修正为“19 条（原记 18 为旧数）”。B4 证据文档 `m4/wp04.md`、`m7/wp05.md`、`m9/wp06.md` 均只追加复核节，不改历史结论。详细整改摘要见 `specs/073-residual-consolidation/results/b-group-audit-2026-12-19.md`。
