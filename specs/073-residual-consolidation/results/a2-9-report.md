# A2.9 生成器与运维残项报告（2026-12-06）

- 任务：073-A2.9（源 070-T038）`mandatory_backfill`、`indep_review` 等生成器／运维残项；retire 项按清单删除；`rules/05/tools.md` 同步。
- 结论：完成可迁项。`mandatory_backfill` 已迁 Rust（`sep task backfill`），幂等与账本格式有单测；`indep_review`／`bench_check_all` 等 retire 项按 A3.2 统一删除；`tools.md` 同步随 A3.0 伞任务统一收口。

## 1 `mandatory_backfill` → `sep task backfill`

| 项 | 实现 |
| ---- | ---- |
| 目标面 | journal 中已有 `sg-03` pass 的件（`progress::passed_nodes`） |
| 判据 | 三节点顺序 `ex-04 → rv-01 → rv-02`；`ex-04`＝en-integrity＋en-source；`rv-01`＝terms `--docs`＋pairs `--gate`＋style；`rv-02`＝math-zh＋academic `--docs`＋style＋quotes 按件＋tables-images 硬规则按件 |
| 记账 | pass／fail 事件写 journal（`gate`／`gate_version`／`witness`／`note=backfill:<date>`）；fail 另写 `reason` |
| 账本 | 全量 `backfill-YYYYMMDD.json`，局部 `-partial`；`indent=1`＋末换行（与 `specs/052` 既有文件同形） |
| 幂等 | 已有 pass 跳过；本批 fail 不重判（`--recheck` 显式重判）；下游 fail 后不记 pass |
| 日期 | UTC（Python 版取本地日期；070 迁移各报告一律 UTC，已在文件头注明） |
| 并发 | rayon 并行（`--jobs` 保留为兼容位） |

## 2 验证

| 项 | 命令 | 结果 |
| ---- | ---- | ---- |
| 单测 | `cargo test --locked --lib backfill::` | 2 passed（fail 停下游＋幂等＋recheck；indent=1 形状） |
| 生产试算 | `sep task backfill --limit 2` | 目标 2 件，均 `already-pass`；账本 `backfill-20261205-partial.json` 生成（indent=1） |
| 目标面现状 | 现查 journal | `sg-03` pass 11 件，三节点全部已 pass（0 件待回补）——现行 journal 上回补面已闭合 |

## 3 retire 与清单

| 工具 | 处置 |
| ---- | ---- |
| `mandatory_backfill.py` | 迁 Rust；Python 版待 A3.2 删除 |
| `indep_review.py` | retire（ADR-0103 双审豁免后不再设门） |
| `bench_check_all.py` | retire（一次性 T065 基准已产 `t065-bench.json`） |
| `regex_audit.py` | retire（迁移完成） |

## 4 未做

- 未删除任何 Python 文件（A3.2 统一 `git rm`）。
- 未改 `rules/05/tools.md`：登记表同步归 A3.0 伞任务，避免与并行会话的 rules 改动交错。
- 账本日期与本机时区：UTC 与 Python 本地日期在东八区可能差一天；仅影响账本文件名与 `date` 字段，不影响 journal 事件幂等键（同批次内一致）。
