# T081 `check_yuanwen_fidelity` 迁移

- 日期：2026-11-30
- 实现：`sep-core/src/checks/fidelity.rs`；命令 `sep check fidelity [--slug X] [--letter a] [--limit N] [--deep] [--gate]`
- 依赖：`unicode-normalization`（NFKD）；`sep-core/src/html_entities.rs`（HTML 实体解码）

## 口径

1. **I2-lite（默认）**：按 `baseline/entries.json` 的 `yuanwen.sha256`／`source_sha256` 交叉核对 `en/<letter>/<slug>.md` 与 `html/<slug>/index.html`，产出 `md-hand-edited`／`source-drift`／`no-baseline`。
2. **I3（`--deep`）**：html 正文流（含 notes.html 与长 alt）与 md 侧各自抽字母多重集（NFKD、去组合记号），比对多重集差异；数学跨度按哨兵剥离并统计 `spans/oversize/unclosed`，不对称时归 `math-asymmetric-diff` 软信号。
3. **门禁**：`--gate` 只拦 `no-baseline` 以外的规则（与 Python 一致）。

## 实现要点

- HTML 实体：按 `html/`＋`en/` 冻结语料实测的 244 个命名实体建表；无分号形态只认 CPython html5 的 legacy 键（`&amp` 解码、`&and` 原样），数值引用含 CPython 的 C1 重映射与非法码位替换。
- 正则全部 `LazyLock` 预编译；逐件并行（rayon），按 `en/` 枚举序收集，issue 顺序与 Python 逐条一致。
- 数学跨度算法逐行移植：转义感知、`MAX_SPAN=6000`、未闭合 opener 按字面计 `unclosed`。
- 诊断字段（缺/多字母、数字差、跨度统计）逐字符对齐 Python 的 Counter 首次出现序与 `×N` 渲染。

## 验证

```text
sep check fidelity → data 与 Python 逐字段相等（黄金 check_fidelity）
sep check fidelity --deep --letter a --limit 10 → 逐字段相等（黄金 check_fidelity_deep）
全库深档：check=fidelity --deep（1873 件）
  Rust:  checked 1873 / deep 1873 / math_asymmetric 256 / issue_total 280
  Python: checked 1873 / deep 1873 / math_asymmetric 256 / issue_total 280
  完整 JSON 相等（含 252 math-asymmetric-diff 与 28 text-stream-diff 的 slug、规则、明细）
Rust 全库深档墙钟：10.2 s（本机，并行）
python -m unittest tools.tests.test_rust_parity（fidelity 两测）→ OK
cargo test → 21 passed；clippy -D warnings -D unsafe_code → 通过
```

## 说明

- 任务书写「全库 1873 件零差异」按迁移口径落实为 **Rust 与 Python 全库零差异**；Python 基线自身登记的 28 件 `text-stream-diff` 与 252 件 `math-asymmetric-diff` 属既有审计结论，不在本任务清除范围。
- `--dump`（隐藏参数）留作逐件中间流对拍工具，不参与门禁。
