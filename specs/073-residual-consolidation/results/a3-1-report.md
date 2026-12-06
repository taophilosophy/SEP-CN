# A3.1 测试迁移阶段报告（2026-12-06，第 1 批）

- 任务：073-A3.1（源 070-T040）77 个 `tools/tests/test_*.py`＋2 个 golden runner 迁 `cargo test`／`sep golden`；逐文件对拍。
- 本轮状态：**部分完成（第 1 批）**。产出 79 文件映射表；`pairs`／`terms` 两模块补齐 12 个规则级单测。其余模块待后续批次。

## 1 盘点

- Python 测试：79 个文件（inventory 的 81 含 `__init__.py` 与 golden runner）、970 个用例。
- Rust 现有：349 个 `#[test]`＋golden 31 例＋全库 parity 报告（yuanwen 1873／545、fidelity 2418、terms 五清单、en-integrity 2418 等）。
- 映射表：`results/a3-1-test-map.tsv`（79 行：test_file／py_cases／rust_module／rust_tests／coverage_basis／verdict）。
  - 可删（已有等价或随工具退役）：22
  - 需补关键（有全库／门禁覆盖，补代表用例即可）：11
  - 需补（Rust 单测为零或明显不足）：46

## 2 第 1 批（本轮）

| 模块 | 新增单测 | 对齐的 Python 用例 |
| ---- | ----: | ---- |
| `checks/pairs.rs` | 8（`pubinfo-form`、`bracket-pair`、`ellipsis-form` 六连点、`dangling-link`、`cite-authoryear`、书目重复、`h1-form`、`count-vs-source`） | `test_check_pairs_rules.py` 16 例的正反例 |
| `checks/terms.rs` | 4（废弃链断裂、缺裁定日期告警、译法列混 slug、重复行） | `test_check_terms.py` 的登记册自洽组 |
| `checks/style.rs` | 5（clean、`bold-spacing`、`no-html`、`no-text-fence`、词内撇号豁免） | `test_check_style.py` 的规则组 |
| `checks/layout.rs` | 5（单路径／多路径／字母占位／嵌套取头／L1 未声明根项） | `test_check_layout.py` 的表单元解析组 |
| `checks/images.rs` | 5（md／html／link 三通道提取、代码块与行内代码豁免） | `test_check_images.py` 的引用提取组 |
| `checks/en_integrity.rs` | 8（相对／父级相对／外链／plato 绝对／非 entries 站点路径／mailto 豁免／路径归一／双斜杠） | `test_en_integrity.py` 的引用解析组 |
| `checks/format_closure.rs` | 3（表有分隔行、实体转义、单空行＋末换行正例） | `test_format_closure.py` 的 `*_ok` 组 |
| `checks/math_zh.rs` | 8（C1／C2／C3／C5／C6／C7、clean、fenced 豁免） | `test_check_math_zh.py` 的 C1–C10 组 |
| 合计 | **46** | — |

验证：`cargo test --locked --lib checks::pairs` 10、`checks::terms` 7、`checks::style` 7、`checks::layout` 5、`checks::images` 5、`checks::en_integrity` 8、`checks::format_closure` 9、`checks::math_zh` 8，全过。

## 3 判定口径

- “可删”不等于用例数相等：`yuanwen`（88 例）由全库 1873＋545 逐字节重放覆盖，`fidelity`（29）由 2418 件 issue 0 覆盖，`term_pairing`（35）由五清单逐字节覆盖，`check_quotes`／`clean`／`divergence`／`mech_audit` 的 Rust 单测数已 ≥ Python 用例数。
- “需补关键”指有门禁全库跑或 parity 证据，但缺规则级正反例；补 3–6 个代表用例即可，不逐用例搬运。
- “需补”指无任何等价覆盖，须按模块补关键判据（优先 `academic`／`style`／`layout`／`images`／`math_zh`／`stages`／`en_integrity`／`en_patches_dir`／`v2`／`logic`）。
- 特殊删除：`cnki_query`（工具已 retire）、`common`（能力由 std 承接）、`rust_parity`（迁移期 oracle，失去对象）、`security_hardening`（测 Python 路径钳制）。

## 4 后续批次（未做）

1. 第 2 批：`academic`（20）、`style`（19）、`layout`（16）、`images`（16）规则级正反例。
2. 第 3 批：`en_integrity`（19）、`en_patches_dir`（19）、`format_closure`（17）、`math_zh`（12）、`stages`（13）、`v2`（3）。
3. 第 4 批：`task_ops`（38）、`adr0063`（39）、`yuanwen_fidelity`（29）的增量判据（现有 parity 之外的边界）。
4. 全部补完后：`cargo test` 总数复核（≥309＋新增）、`sep golden --all` 31/31，A3.1 方可勾选；随后 A3.2 删 Python。

## 5 证据

- `results/a3-1-test-map.tsv`（79 行全量映射）。
- 代码：`sep-core/src/checks/pairs.rs`、`sep-core/src/checks/terms.rs` 的 `#[cfg(test)]` 段。
- 命令与计数见 §2。
