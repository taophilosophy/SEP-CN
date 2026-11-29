# T063 `check_summary` 迁移

- 日期：2026-11-30
- 实现：`sep-core/src/checks/summary.rs`；命令 `sep check summary`
- 判据：SUMMARY 结构（entries／nav groups／indent）、H1 与条目文字一致、别名片段完整标题、空分组硬错误、缺失文件／坏名／重复路径、孤儿统计
- 口径：与 `tools/check_summary.py --json` 的 `data` 逐项相等；Python 人读输出仍在；`--json` 走 stderr 分离

## 验证

```text
python tools/check_summary.py --json
{"entries": 1889, "nav_groups": 820, "hard": 0, "ok": true, ...}

sep --json --root . check summary
data == Python JSON（equal True）

python -m unittest tools.tests.test_rust_parity → 6 tests OK（含 summary）
cargo test → 15 passed
cargo clippy --all-targets -- -D warnings -D unsafe_code → 通过
```

## 动态字段

黄金案例把 `entries`／`nav_groups`／`orphans`／`frontmatter`／`near_empty` 标为动态（随翻译进度变化）；硬错误面（missing／bad_names／duplicates／h1_mismatch／alias_fragments／empty_nav_groups／unparsed／hard）为契约。

## 安全

本模块无 unsafe；crate 级 `forbid(unsafe_code)` 与 CI `-D unsafe_code` 生效。
