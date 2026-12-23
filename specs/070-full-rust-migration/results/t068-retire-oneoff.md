# 070 T068：migrate_state_names／bench_check_all 退役处置（2026-12-04）

## 判定

`tools/migrate_state_names.py` 与 `tools/bench_check_all.py` 不迁 Rust，处置为 **retire**（T041 删除）。

## migrate_state_names.py

依据：

1. **一次性迁移且已完成**：ADR-0080 的状态名迁移；报告
   `specs/060-six-axis-quality-gates/results/state-migration.json` 在库。
2. **当前零待迁移**：2026-12-04 干跑 `条目 1873｜待迁移 0｜已是新名 1873`，退出码 0。
3. **稳态能力另有承接**：旧名归一由 `rules/naming.json` 的 `state_aliases` 与
   `sep task`／`journal::Registry.normalize_state` 在读侧完成；无需再设一次性写库工具。

处置：`tool-inventory.json` 标 `retire`；不改 tasks／journal 任何数据；若未来再次
需要批量改状态名，须新立 ADR 并按“先算后写、逐条回读”重建执行器。

## bench_check_all.py

依据：

1. **一次性基准且已产出**：T065 度量 `sep check --all` 与等效 Python 八门；
   结果 `specs/064-flow-spec-audit/results/t065-bench.json` 在库。
2. **Python 侧对象将被删除**：基准的对照半是 `PY_GATES` 所列 Python 检查器，T041
   删除后基准失去对照对象，无法再运行。
3. **平台绑定**：`ctypes` 读 `PeakWorkingSetSize`，仅 Windows；不具跨平台价值。
4. **后续度量另有口径**：CI 时长与缓存命中见 `results/ci-rustification.md` 与
   `checks.yml` job summary；二进制体积见 `results/t065-bloat.md`。

处置：`tool-inventory.json` 标 `retire`；不提供 Rust 等价命令；性能跟踪沿用 CI 时长
与体积报告，不复制一次性基准实现。

## 影响

- 非测试账：`retire` 11→13，`missing` 9→7。
- T041 删除清单增两件。
