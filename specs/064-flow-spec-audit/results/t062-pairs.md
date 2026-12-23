# T062 `check_pairs` 迁移

- 日期：2026-11-30
- 实现：`sep-core/src/checks/pairs.rs`；命令 `sep check pairs [--all] [--gate] [路径…]`
- 范围：12 条规则（bracket-pair／cite-authoryear／bib-duplicate／count-vs-source／dangling-link／pubinfo-form／ellipsis-form／tail-order／heading-number／h1-form／errata-apply／note-anchor）
- 体例硬档：tail-order／heading-number／h1-form／errata-apply／pubinfo-form／note-anchor；状态感知只对 ≥rv-01_checked 的件计硬错误

## 验证

```text
python tools/check_pairs.py --gate --all → files 1889；issues 3526；gate hard 0
sep --json --root . check pairs --all --gate → files 1889；issues 3526；gate 相等
逐条 (path,line,rule,detail) 集合完全相等

python -m unittest tools.tests.test_rust_parity → 9 tests OK（含 pairs）
cargo test → 17 passed
cargo clippy --all-targets -- -D warnings -D unsafe_code → 通过
```

## 实现要点

1. **跨平台路径统一**：Python `glob` 在 Windows 返回反斜杠，Rust 统一 `/`；`check_pairs.py` 输出前把 `os.sep` 归一为 `/`，使 Windows／Linux 与 Rust 同形。
2. **lookaround 改手写扫描**：省略号 `(?<!\.)\.{3}(?!\.)` 改为相邻字符判断；括号配对、锚点、链接等均为字符级扫描。
3. **译注跨度屏蔽**：平衡括号扫描把 `（译注：…）` 替换为等长空格，再查勘误落地。
4. **圈号域**：①–⑳／㉑–㉟／㊱–㊿ 连续映射；锚点前字符只认句末标点与右引号／右书名号／右括号。
5. **状态感知**：读 `tasks/<letter>/<slug>.json` 的 state，经 `naming.json` 的 `state_aliases` 归一。

## 边界

- 只读；不写任何文件。
- 与 Python 的 `detail` 文本逐条对齐（当前数据 3526/3526 全等）。
