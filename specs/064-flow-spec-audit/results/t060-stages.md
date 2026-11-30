# T060 `check_stages` 迁移

- 日期：2026-11-30
- 实现：`sep-core/src/checks/stages.rs`；命令 `sep check stages`
- 范围：S1–S7＋ST1–ST14，共 48 项
- 口径：Rust 输出的 `code／name／ok` 与 Python `--json` 逐项相等；`total/passed/failed` 相等；新增点号细节文本不逐字对齐

## 验证

```text
python tools/check_stages.py --json → 48 项，passed 48
sep --json --root . check stages  → 48 项，failed 0；shape 全等
python -m unittest tools.tests.test_rust_parity → 7 tests OK（含 stages）
cargo test → 15 passed
cargo clippy --all-targets -- -D warnings -D unsafe_code → 通过
```

## 反例试金石

沿用 `specs/063-stage-naming/results/s7-probe.json` 与 `tools/tests/test_check_stages.py`：
- ex-04 改 1.2.4 → ST4 红；
- tr-03 改 2.4 → ST3 红；
- tasks 植入 1.2.3 → ST8 红。

Rust 侧的行为一致性由 48 项 shape 对齐与上述 Python 反例共同覆盖；S7 的命名词表校验按 naming v2 实现（id/name/state/aliases/预留/阶段轨基数）。

## 安全

本模块无 unsafe；crate `forbid(unsafe_code)` 与 CI `-D unsafe_code` 生效。
