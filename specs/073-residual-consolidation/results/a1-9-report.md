# A1.9 证据：term-anchor 门接线

- 日期：2026-12-05
- 范围：`check_all` 与 `sep check --all` 增锚点零命中率门；阈值由 A1.5 实测确定
- 状态：完成（A1.9）

## 实现

- Rust 主实现：`sep-core/src/checks/term_anchor.rs`；命令 `sep check term-anchor [--threshold N]`。
- Python 临时入口：`tools/check_term_anchor.py`（A3.4 迁移后删除；供当前 `tools/check_all.py` 矩阵使用）。
- 判据：读 `baseline/termbase/terms.tbx` 条目总数与 `results/anchor-none.tsv` 零命中行数；`rate=zero/total`；`rate > threshold` 即红。
- 只统计零命中行，不惩罚 valid／parsed／rebuild_hit 锚点（“不误伤既有 3,760 有效锚点”）。

## 阈值

A1.5 实测：`zero_hit=76 / total=9244 = 0.82%`。取 **2.0%** 为门禁阈值（留约 1.2 个百分点余量；低于 071 的 3,290 无锚点规模，因为反查已重建大部分）。

## 绿／红演练

```text
$ ./sep-core/target/debug/sep.exe check term-anchor --threshold 2.0 --json
exit 0  total=9244 zero_hit=76 rate_pct=0.822 threshold_pct=2.0

$ ./sep-core/target/debug/sep.exe check term-anchor --threshold 0.5 --json
exit 1（零命中率 0.82% 超阈值 0.50%）

$ python -I tools/check_term_anchor.py --threshold 2.0
term-anchor：零命中 76/9244＝0.82%，阈值 2.00% → 绿
```

## 接线

- `tools/check_all.py` GATES 增 `term-anchor`，`--list-gates` 现为 **26 项**。
- `sep check --list-gates` 同集 26 项（Rust 矩阵）。
- `sep check --all` jobs 增 `term-anchor`。
- 2026-12-05 全量 `python tools/check_all.py`：**26 项，失败 0，全绿**（含本门）。

## 备注

- 若 `anchor-none.tsv` 缺失，门禁返回 `EXIT_DATA_ERROR` 并提示先跑 `sep termbase anchors`，不以“没看见”代合规。
- Python 入口与 Rust 主实现读同一 TBX／同一 TSV，阈值参数一致。
