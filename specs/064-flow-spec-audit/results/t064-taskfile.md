# T064 `check_taskfile_invariant` 迁移

- 日期：2026-11-30
- 实现：`sep-core/src/checks/taskfile.rs`；命令 `sep check taskfile [--strict]`
- 判据：I1 `cleared` 但正文汉字 ≥50；I2 有正文但 journal 无 pass；`glossary-maintenance` 只查文档缺失；`zh-doc-missing`／`unreadable`
- 口径：H1 外汉字数（去 HTML 注释）；journal pass 节点集合；与 Python `body_cjk` 同口径

## 验证

```text
python tools/check_taskfile_invariant.py --strict --json
{"total": 0, "by_rule": {}, "violations": []}

sep --json --root . check taskfile --strict
{"by_rule": {}, "total": 0, "violations": []}   # data 与 Python 相等

python -m unittest tools.tests.test_rust_parity → 5 tests OK（含 taskfile）
cargo test → 13 passed
cargo clippy --all-targets -- -D warnings -D unsafe_code → 通过
```

## 安全约束

按用户 2026-11-30 全局要求，Rust 一律禁 `unsafe`：crate `#![forbid(unsafe_code)]`＋`Cargo.toml [lints.rust] unsafe_code = "forbid"`＋CI clippy `-D unsafe_code`；本模块无 unsafe。
