# 073 B 组复核整改摘要（2026-12-19）

- 范围：073-B（B1–B5）对应 069 T028、T031–T037、T041–T050、T081–T105、T051–T053 的复核整改。
- 依据：2026-12-19 用户批准（全部批准）的 B 组整改方案；本摘要只记录本次实际修改与未完成项，不静默改写历史报告。
- 约束：不执行 git commit／push／checkout／reset／fetch；不改 `en/**`、`html/**`、`zh/**`、`ren-wu-shu-073.md`、`073/tasks.md`、`sep-core` 源码；不调用子代理；只改归属文件。

## 1 本次实际修改

| 对象 | 修改 | 结果／证据 |
| ---- | ---- | ---- |
| `specs/069-tbx-standardization/results/standards/baseline.tsv` | 升级 v2（头部 `#` 注释说明 2026-12-19 复核）；保留 S01–S19 共 19 条；补全每条官方 URL、精确发布日与检索日 2026-12-19；修正 S03／S04 `published` 由误填 `A` 为 2022-07-08；更新现行阶段；原 E 级 11 条升 A；`clause_level` 仍全为“未取得” | 文件 19 数据行、10 列；A 19／E 0；见 §2 |
| `specs/069-tbx-standardization/spec.md` | 仅同步 §3.1 标准表的版本状态、检索日与证据级（与 baseline.tsv v2 一致）；其余未动 | §3.1 共 19 行，全部 A；检索日 2026-12-19 |
| `specs/069-tbx-standardization/results/standards/README.md` | 更新为 v2：A/E 计数（A19／E0）、11 条升级名单、复核方法与边界、关键校正、历史 v1 注记 | 明确“不声称直连成功”、条款正文未取得 |
| `specs/069-tbx-standardization/results/standards/watch.md` | 按 2026-12-18 状态更新 6 个在研项，补检索日 2026-12-19 与来源 URL／项目号；记录变化 | S01 30.99；S03/S04 DIS 40.20（2026-11-27）；S19 40.60（2026-12-08）；PWI 704/1087 00.00（2026-06-01） |
| `specs/069-tbx-standardization/results/standards/tbd-confirmation.md` | TBD-08 改为已落 ADR-0129（说明原拟 0128、编号顺延）；加复核注记 | 设计层 8/8 无待裁不变 |
| `rules/adr/0129-术语指纹算法与profile版本规则.md` | 新建 accepted ADR：SHA-256、UTF-8 路径字节序、长度前缀编码、字段序、TBX 逻辑指纹 v1、Merkle 三形态、奇节点提升、64 KiB 流式、`sortProfile v1`、profileVersion／指纹版本升版与迁移、与 `rules/05/rust-engineering.md`／`baseline/termbase/tbx-profile.md`／069 §TBD-08 的引用关系 | 原拟 0128，因 0128 已被并行整改占用，顺延为 0129 |
| `rules/adr/README.md` | 索引追加 0129 一行 | 与 0128 并存，编号连续 |
| `specs/069-tbx-standardization/results/m8/b4-report.md` | 追加“2026-12-19 复核整改”节：明确 §5 取代 §6 旧结论；25 项＝23 完成／2 不适用；ADR-0129；traceability 更新；T091 口径；任务勾选同步 | 历史 §1–§6 保留不改 |
| `specs/069-tbx-standardization/tasks.md` | T028、T031–T037、T041–T050、T051–T053 置 `[x]` 并行尾追加完成日期／证据指针；T081“18 条”改“19 条（原记 18 为旧数）”；T086／T105 已 `[x]` 未改；历史文本保留 | T048／T050 行尾注明待主代理收口，不声称完成 |
| `specs/069-tbx-standardization/results/m4/wp04.md` | 追加复核节：T035 数据面已验；站点部署自 2026-12-16 起因 upstream anchors 红，待 A1 修复后补真实 run 证据；不写成通过 | 历史 T031–T037 保留 |
| `specs/069-tbx-standardization/results/m7/wp05.md` | 追加复核节：T048 暂记录待主代理以 Rust 本地 optional parity／CI 演练收口；T050 本地红项演练有历史证据、CI 侧待主代理演练收口 | 不声称已完成 |
| `specs/069-tbx-standardization/results/m9/wp06.md` | 追加复核节：现行 `sep check --all` 27/27 复核记录；CI run 50293553232（checks）与 50293553353（Rust）成功参考；TBD-08 落 ADR-0129 | CI run 经 `gh run view` 核对 |
| `specs/069-tbx-standardization/results/standards/traceability.md` | FR-26／31／32／34／35／36、NFR-17／18／21 的 `todo` 改 `done`；末尾未闭合项改“无”，注明仅余外部采购／日历事项与 T091 复跑；57 行／原 ID 保持 | 逐行核对更新，非脚本重生成 |
| `specs/073-residual-consolidation/results/b-group-audit-2026-12-19.md` | 本摘要新建 | 记录修改、核验与未完成项 |

## 2 标准基线 v2 要点（2026-12-19）

- **计数**：19 条（S01–S19）；证据级 A 19／E 0；`clause_level` 全为“未取得”。v1（2026-12-05）A 8／E 11 的历史结论保留在 `README.md` 历史段，不改写。
- **S03／S04**：官方页发布日均为 2022-07-08（`published` 旧值误为 `A`）；S03 现行 90.92（2025-07-22），ISO/DIS 12620-1 第 2 版 40.20（2026-11-27 启动投票，`/standard/92577.html`）；S04 现行 90.92（2025-11-17），ISO/DIS 12620-2 第 2 版 40.20（2026-11-27 启动投票，`/standard/93356.html`）。
- **S01**：官方 URL 用 `https://www.iso.org/standard/62510.html`；现行 90.92，第 3 版为 ISO/CD 30042 30.99（2026-09-09，`/standard/90295.html`），尚未登记 DIS。
- **S19**：现行 90.92（2026-02-16）；ISO/IEC/IEEE DIS 29148 第 3 版 40.60（投票结束 2026-12-08，`/standard/94091.html`）。
- **其余精确化**：S01 2019-04-01；S05 2025-12-10；S06/S07 2019-11-12（90.93 2025-07-22）；S08 2023-01-09；S09 2024-10-31；S10 2026-05-28；S11 2022-07-05；S12 2019-09-24（90.93 2025-07-14）；S13 2011-04-20（90.93 2022-03-16）；S14 2007-11-06（90.93 2021-11-16）；S15 2016-04-07（90.92 2026-11-06）；S16 2022-10-05；S17 2023-11-15；S18 2008-12-03（90.93 2025-01-03）。
- **升级依据**：S03–S10、S14、S16、S18 共 11 条 E 级取得官方页，升 A；每条来源列注明官方页经检索/代理复核，不声称直连。

## 3 在线核验方法（诚实记录）

1. **ISO 官方页**：经检索/代理通道核对 iso.org 官方标准页与项目页的标题、状态、发布日、生命周期阶段（S01–S19 对应 `/standard/<id>.html`；检索结果内含官方页文本）。iso.org 直连返回 **403（Cloudflare 挑战页）**，本摘要与基线均只写“经检索/代理复核”，**不声称直连成功**。
2. **GB/T 44227-2024**：直接访问 `openstd.samr.gov.cn` 官方详情页 `https://openstd.samr.gov.cn/bzgk/std/newGbInfo?hcno=149AD94EA1C6DAB4CF478C5799C67B67`（HTTP 200），核对标准号、名称、状态“现行”、发布 2024-07-24、实施 2025-02-01；检索列表页同时见“采”标（MOD 采 ISO 30042:2019）。
3. **在研项目页**：S01 `/standard/90295.html`；S03 `/standard/92577.html`；S04 `/standard/93356.html`；S19 `/standard/94091.html`；ISO/PWI 704（项目号 94618）与 ISO/PWI 1087（项目号 94617）均为 00.00（提案收到 2026-06-01）。
4. **CI run**：`gh run view 50293553232` 与 `gh run view 50293553353` 现场核对：均 `conclusion=success`，HEAD `1ade999f6c28a9d88e8d0649348cd2a40b83702c`，2026-12-18；运行名分别为“仓库一致性门禁（矩阵）”与“Rust 内核（sep-core）”。
5. **现行门禁**：2026-12-18/19 审计记录 `sep check --all` 27/27；本轮未重复运行完整门禁与 `cargo build/test`，避免与主代理并行的 `sep` 进程冲突；只做只读文本／TSV／JSON 自检。

## 4 未完成项与边界（不隐瞒）

1. **T048**：`check_all` 的 optional parity 已在 2026-12-05 登记，但**待主代理以 Rust 本地 optional parity ／ CI 演练收口**；本轮不声称完成。`tasks.md` 的 `[x]` 为整改状态记录，行尾与 `m7/wp05.md` 已注明待收口。
2. **T050**：本地红项演练有历史证据（`results/m7/red-drill.txt`）；**CI 侧红→绿演练待主代理以 CI 演练收口**，尚未取得真实演练 run；不声称完成 CI 演练。
3. **T035**：主仓数据面已验；**站点部署自 2026-12-16 起因 upstream anchors 红**，待 A1 修复后补真实 run 证据；不写成“站点构建已通过”。
4. **T091**：V22（lxml 2 正 3 反）为 2026-12-06 历史证据；2026-12-19 本轮未复跑，**待主代理按现行表复跑确认**。`traceability.md` FR-32 暂记 done 并已加注记。
5. **标准在线可重复访问限制**：iso.org 直连 403；本轮依赖检索/代理页面文本，页面内容可能随 ISO 更新而变；后续采购／版本切换前需按 `rules/10` 重检。未取得任何标准正文，`clause_level` 全为“未取得”，不得写条款号或宣称条款级符合。
6. **外部动作**：TBD-07 标准正文采购下单仍待用户；CI 分钟预算上限如用户需要另行设定。
7. **本轮未跑**：完整 `sep check --all`、`cargo test`／`cargo build` 未在本轮重跑（主代理已有 `sep` 进程；仅做只读自检）；`b4-report.md` 中 traceability 更新为逐行核对而非脚本重生成。
8. **未改的邻接文件**：`results/standards/secondary.md` 不在本次归属清单，其“8 条 A 级／11 条 E 级”为 v1 历史口径，未改动；现行口径以 `README.md` v2 与 `baseline.tsv` v2（A 19／E 0）为准。`clause-gap.md`（未取得正文→不适用）与 `procurement.md`（下单待用户）与 v2 一致，未改。

## 5 结论

B 组整改中可归属本会话的文件已按批准方案全部落地：标准基线 v2 与 spec §3.1 同步、watch／README／TBD-08 更新、ADR-0129 与索引、tasks 勾选与计数修正、B 组证据文档追加复核节、traceability 闭合、本摘要留痕。B4 的 25 项计数明确为 23 完成／2 不适用；B5 的现行 27/27 与 CI 成功 run 已记录。T048／T050、T091 复跑与标准在线访问限制按 §4 显式保留，不静默升级为“已完成”。

## 6 2026-12-19 执行收尾（主代理）

- **B2／T035 站点验证补证完成**：壳仓 `f428721` 部署 run **50439295205 success**（2026-12-19T03:44:24Z；Zola 构建 4,862 页、`sep-site-tools linkcheck public` `broken=0 ignored=29`、G29 中文硬门通过、deploy 成功），quality run **50439295170 success**；后续 sync 后部署 run 50454219347 亦 success。B2 由部分完成改回**完成**（任务表已同步补注）。
- **B5 现行门禁**：`sep check --all` 现为 **28/28**（新增 `toc-titles`），非 27/27；main CI `6f57726b7` 的 Rust／checks／format／sonar／CodeQL／Scorecard 全 success（2026-12-19）。
- **仍留项**：T048（Rust 本地 optional parity 等价，未实现；现由 `rust.yml` termbase 作业承担）、T050（真实 CI 红→绿演练未做）、T091 现行 TBX 上 RNG 复跑未做；B3 保持部分完成，其余 B1／B2／B4／B5 完成。
- 标准在线方法限制与采购待用户事项同 §4；`secondary.md` v1 历史口径未改。

## 7 2026-12-19 B3 收口（T048／T050／T091）

- **T048**：Rust `sep check termbase-parity` 落地（`termbase::local_parity`＋`CheckCommand::TermbaseParity`）；不入 `--list-gates`／CI 矩阵，缺 TBX 显式 skipped，齐全时两表 × (`check-idempotent`／`render-check`／`check-md`) 共 6 项。现行实跑 `status=ok`、6 项全绿；`--list-gates` 28 项无该命令；单测通过（缺件 skip）。
- **T050**：隔离 worktree 真实 CI 红→绿——红 run `50494477067`（`f25c9f545`）`termbase` 作业 `error[E_MD]` exit 1，checks `50494477037` 预期失败；revert 绿 run `50495969643`（`624d5d855`）全 job success，checks `50495969690` success。
- **T091**：现行 `terms.tbx` 10,030／`persons.tbx` 4,935 复跑 lxml 6.2.1：两正例 true、三反例 false 且 Rust exit 1，`consistent_all=true`。
- 状态更新：上述三项关闭；B3 10 项全闭合，B 组 5／5 完成。§4 第 1／2／4 项由本节取代（历史记录保留）；§4 第 3 项已由 §6 关闭；§4 第 5–8 项边界仍有效。
