# 073-A0 I 组开工门（交付门）证据

- 日期：2026-12-05
- 结论：**条件 1–7 全绿；用户 2026-12-05 签“可开工”并批准 I 组写库批次，A0 签门完成**。
- 代码／数据基点：`628cce74a969582940a4e99d53423a9a62fdd6e1`（073-A0 前置落地提交）
- 补遗收口提交：`dc0d39cb3`（coverage 账本、A1.3／A1.4 复核、A5.4 Python oracle）
- 签注时 HEAD：`24df55652`（并行会话 release／ignore 提交；不触 A0 保护路径）

## 基准钉

| 项 | 值 |
| ---- | ---- |
| HEAD | `24df55652`（签注时；补遗收口 `dc0d39cb3`；代码／数据基点 `628cce74a`） |
| `terms.tbx` SHA-256 | `88e1138b6cee75b46d0fc6f857864e504312ae3da253284aaa3b507467fef8cf` |
| `persons.tbx` SHA-256 | `7499449621d2f3a28c1323e9dede8ed680f81dd9f7066d230f63895ac76074bd` |
| `term-pool.json` SHA-256 | `0fa2aac03e0a20aebfe24703acd4a9ff1b5812d164b74f9a2e659abf5e589007` |
| `en/` 树对象 | `4d0c6ae8c0422bcde2345aa971c1de2870599589` |
| `html/` 树对象 | `630a1a9508e73e867585e0676492227f93b9bfbb` |
| `rustc -V` | `rustc 1.100.1 (20ddd0171 2026-11-25)` |
| 日期 | 2026-12-05 |

## 条件 1：A1 完成

A1.1–A1.10 全部完成，逐项证据：

| 任务 | 结果 | 证据 |
| ---- | ---- | ---- |
| A1.1 | 路径与表头修复；3 回归绿；① 28→27 | `results/a1-1-1-2-report.md` |
| A1.2 | 1,889 件全跑；分节 TSV 321,079 行 | `results/a1-relations-all.tsv`、`a1-1-1-2-report.md` |
| A1.3 | 四档 1,622／270／5,375／1,977＝9,244；058 1,446 行对账；071 的 83 行残差已定性（无行级证据，不硬凑） | `results/a1-basis-tier-2026-12-04.tsv`、`a1-058-reconcile.tsv`、`a1-3-4-report.md` |
| A1.4 | 1,622 行三态；pair 842／en-only 6／cn-only 57／tw-only 13／none 704；51.91%（正称 887 子集 94.81%；首段之后 652 子集 88.19%） | `results/a1-adoption-2026-12-04.tsv`、`a1-adoption-positive-2026-12-04.tsv`、`a1-adoption-postfirst-2026-12-04.tsv` |
| A1.5 | valid 3,747／parsed 1,828／rebuild_hit 3,593／zero_hit 76；五样本全命中 | `results/anchor-map.tsv`、`anchor-none.tsv`、`a1-5-6-report.md` |
| A1.6 | 9,244 行；8,940 有域、304 未定；36 个二级分区 | `results/domain-draft.tsv`、`a1-5-6-report.md` |
| A1.7 | 生产模板修复后门真实解析；10 条全过、缺概念行反例退出 1 | `results/a1-7-gate-live.md`、`a1-7-live/` |
| A1.8 | 27 个 TSV、1,873 行；逐节与 071 全等 | `results/az/`、`a1-8-wave-ledger.md` |
| A1.9 | `term-anchor` 门接线；76/9,244＝0.82%＜2.0% 绿；0.5% 红演练退出 1 | `results/a1-9-report.md` |
| A1.10 | 5 个一级域／36 个二级分区／36 flat 键；36/36 校验绿 | `tools/data/subject-fields.json`、`a1-10-subject-fields.md` |

## 条件 2：A2.7 完成

- `term_harvest` 多语种提取引擎与缓存迁 Rust：`sep termbase harvest`。
- 全库 parity：**2,420/2,420 文件，counts／forms／types 深度相等，0 差异**（Python oracle `tools/term_harvest.py`，临时 cache/pool，不写主树）。
- `termhood_ok` 守卫保持：280 例夹具全等。
- `check terms --docs` 定点已迁：Rust 与 Python 在 `zh/a/abduction.md` 上均 13 处缺译法、退出 0。
- 证据：`results/a2-7-report.md`。

## 条件 3：A5.2–A5.4、A5.7 完成

| 任务 | 结果 | 证据 |
| ---- | ---- | ---- |
| A5.2 | `catalog.json` 1,873 项 `bundle`；`bundles.json` 投影；二次写入 SHA 全等；G1–G5 全绿 | `results/a5-2-report.md` |
| A5.3 | 包内全量发现；axiom-choice／logic-preference 试金石通过；chain／cross／shared／orphan 回归 | `results/a5-3-report.md` |
| A5.4 | 点号文件纳入 I2／I3；3 回归＋1 反例；`check fidelity` 2,418 件 issue 0 | `results/a5-4-report.md` |
| A5.7 | 抽取含点号 545 件；任意 `<slug>.<base>` 锚点＋单测；主文优先、补充副锚 | `results/a5-7-report.md` |

## 条件 4：命令面可用

| 命令 | 结果 | 结论 |
| ---- | ---- | ---- |
| `sep check terms` | `registry_rows=9243 person_rows=4978 hard=0 dangling=0`；132 条原文缺项提醒 | 绿 |
| `sep check term-concepts --strict` | `missing_count=0`，退出 0 | 绿 |
| `sep termbase relations --all` | `docs=1889 collisions=27 aliases=511 polysemy=52 anonymous=320489 cache_hits=1889` | 绿（只读报告） |
| `sep termbase coverage` | `docs_checked=14 gaps=677`，退出 0 | 绿（677 为报告缺口，非硬错误；已登记） |
| `sep termbase flow --dry-run`（样本 rowspec） | `skipped=8 missing=[] published=0 dry_run=true wrote=false`，退出 0 | 绿 |
| `sep termbase render --check` | `up_to_date=true entries=9244` | 绿 |

补充：`python tools/check_all.py` 2026-12-05 **26 项、失败 0、全绿**（含 `term-anchor`）；`cargo test --locked` 329 passed；`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 绿；`cargo fmt --check` 绿；`cargo deny check` 绿。

## 条件 5：基准钉

见上表“基准钉”。`en/` 与 `html/` 树对象为提交 `628cce74a` 的树标识；TBX／池 SHA-256 未变。

## 条件 6：写冲突清零

- 本轮**未写** `baseline/termbase/*.tbx`、`tasks/term-pool.json`、`zh/ren-ming-biao.md`、任务账；`harvest` 默认干跑，`--write` 未用于主树。
- 唯一 TBX 侧改动为 `baseline/termbase/terms.tpl.md` 的 A 节表头位置修复及其渲染产物 `zh/shu-yu-biao.md`；不涉及条目数据。
- 3 个子代理均已结束；其写入仅限 `specs/073-residual-consolidation/{bin,results}/` 与 `tools/{check_term_anchor.py,data/subject-fields.json}`。
- 并行会话仅涉 `specs/072-zola-site` 与 `.github/workflows/release.yml`，未触碰 A0 保护路径；无活动写锁／写队列。

## 条件 7：用户批准（已签）

I 组可开工；写库批次已获批准（写库单线程，按批提交）。

签注：

- [x] 用户签“可开工”：**签可开工**（日期：2026-12-05）
- [x] 用户批准 I 组写库批次：**批准写库**（日期：2026-12-05）

## 补遗收口（A0 前置内部）

1. **coverage 677 缺口**：已落 `results/a0-coverage-gaps.tsv`（表头＋677 行，655 术语／22 人名）与 `results/a0-coverage-report.md`；分布于 12 件已译词条（14 件中 2 件零缺口），交 I0 逐波核销，不在 A0 内改译文。
2. **A1.3 四档**：按“审定档只收首段含审定／术语在线”修订后为 1,622／270／5,375／1,977＝9,244；138 行 std_only 全部落其他／专名（其首段只有“知网系查证无收录”等 3 种形态，均不含学界／通行／译本），因此不能解释 071 的 83 行残差。071 未留行级集合／脚本，83 行无法逐条定位；已在 `a1-3-4-report.md` 写明复核路径，未硬凑。
3. **A1.4 补遗**：主 population 1,622（pair 842／51.91%）；正称 887（pair 841／94.81%）；否认 735（pair 1／0.14%）；首段之后 652（pair 575／88.19%，主形 52.91%）入 `a1-adoption-postfirst-2026-12-04.tsv`；4 行“不采／非同概念”清单与 60 行“只写译本”清单已入报告 §5.7–§5.8。四个分母分别标注，禁止与 18.6% 混读。
4. **A5.4 Python oracle**：`tools/check_yuanwen_fidelity.py` 已扩到点号件，`--gate` 实测 `checked=2418 issue_total=0`；`check_all` 在本地有二进制时 fidelity／term-anchor 走 Rust；golden `check_fidelity` 已更新为 2,418；Python 单测 978 通过（skip 2）。
5. **A5.4 13 条 text-stream**：已落 `results/a5-4-text-stream-diffs.tsv` 并定性——7 条为判据假阳性（字母数字 marker／裸 URL／实体标签／非 marker notes 链接），6 条为真缺文（References 或 note 定义未转换）。前者交判据修复、后者交 A2.3 转换链回炉；`--gate` 仍 issue 0，不阻塞 A0。
6. **A5.3 联网补抓**：A5.3 只做本地发现与测试；77 件账外补登属 A5.1，不在 A0 前置内。
