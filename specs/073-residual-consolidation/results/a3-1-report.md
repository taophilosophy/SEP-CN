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
| `task.rs` | 5（`project_spec_gate` 缺项／枚举、`pe_gate` 字段与 evidence 关键词、light_basis、`competence_gate` 四字段） | `test_task_ops.py` 的门禁函数组 |
| `checks/pairs.rs`（第 2 批附加） | 5（点号式 ok、裸数字、跳号、尾序正典、脚注非末位） | `test_adr0063.py` 的编号与尾序组 |
| `checks/academic.rs` | 3（复用 `fixtures/check_academic` 端到端：硬错误组、结构告警不升硬、strict 升硬） | `test_check_academic.py` 的核心三组 |
| `yuanwen/patches.rs` | 3（origin 必填与值域、blank／tag／text 准入、probe_key 粘连 token 与 markup 差） | `test_en_patches_dir.py` 的 origin／准入／探针组 |
| `checks/stages.rs` | 3（真实仓库 naming 自洽、非法 identifier 拒绝、pipeline 48 项全绿） | `test_check_stages.py` 的 pipeline／naming 组 |
| 合计 | **65** | — |

**行为修复**：`check_heading_number` 补“非 `N. ` 的二级数字标题”分支——原 Rust 实现对裸数字（`## 1 一`）静默放过，与 Python `test_bare_number_rejected` 不一致；本轮按 Python 语义补齐并加测试。

验证：`cargo test --locked --lib` → 415 passed；各模块计数见上。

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
