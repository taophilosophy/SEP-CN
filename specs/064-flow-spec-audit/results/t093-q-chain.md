# T093 q1–q6 六轴链编排

- 日期：2026-12-01
- 实现：`sep-core/src/checks/{logic,register,audit_chain}.rs`；命令 `sep audit --axis <q1..q6|all> [--serial]`
- 补足前置：q2 `logic_audit`、q4 `register_audit` 迁入 Rust（T090 四项＋本两项＝六轴齐）

## q2 logic（`tools/logic_audit.py`）

移植：句骨架（散句→`p-<slug>-NNNN`，强逻辑算子/并列密度判 `logic_bearing`）、算子配对初筛（all/some/no/not/if/unless/must/should/may 英中计数）、辖域初筛（否定＋量词同句相对顺序，strong/partial）、节/块对齐（`h2_sections`＋`prose_blocks`）、JSONL 骨架与 gate（覆盖率 ≥0.9、verdict 枚举）。
验证：全库 11 件 `--all --json` 与 Python 完整相等（292 条候选）；黄金 `logic_audit`。

## q4 register（`tools/register_audit.py`）

移植：古典残留 13 式、口语/网络词、第二人称“您”；节骨架与 issue 逐条 verdict；`--init` 合并人工字段、`--gate` 未定档/未处置。
验证：全库 11 件完整相等（31 条 issue）；黄金 `register_audit`。

## 链编排

- `--axis qN` 单轴、`--axis q1,q2,…` 任选、`--axis all` 六轴；每轴以 `--gate --all` 运行。
- 默认并行（rayon），`--serial` 显式串行；结果按 q1…q6 固定顺序收集，`axes` 数组含各轴 `exit_code`／`problems`／完整 `data`。
- 退出语义：任一轴非零 → 总退出 1；未知轴 → 2；轴实现缺失 → 3。
- 实测（本库 state/axis 现势）：串行／并行 `axes` 数组逐字段相等，`failed 4`（q1 18 项、q3 9 项、q5 5 项、q6 1 项 problems；q2/q4 通过），总退出 1；串行 0.81 s／并行 0.43 s。
- Rust 单测 `serial_and_parallel_axes_agree`；parity 测试 `test_audit_axis_serial_parallel`。

## 验证清单

```text
logic_audit／register_audit --all --json：Rust == Python
黄金 logic_audit／register_audit 回放通过
sep audit --axis all --serial  vs  默认并行：axes 相等、退出码相等
cargo test（含 serial_and_parallel_axes_agree）；clippy -D warnings -D unsafe_code
```

## 说明

- 轴内 `--init` 人工处置数据（state/axis）现状保留；链编排只读、不写状态、不代裁定。
- 非确定性排序：各轴内部已按路径/键/行号稳定排序；链只按固定轴序收集，不依赖线程完成顺序。
