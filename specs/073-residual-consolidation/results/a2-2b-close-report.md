# A2.2b 收口报告（2026-12-13）

- 任务：073-A2.2b（1.1 lint 门）。
- 结论：**完成**。门面口径修正＋`apply-add` 硬红开关落地＋e2e 全绿；余项两条均待 ADR，见 §4。

## 1 口径修正（任务书文字 vs 代码事实）

任务书原列三条“重建受影响 `en/` 件”路径：`apply-add`／`rebuild_catalog`／`summary_sync`。实查后修正：

| 命令 | 实况 | 证据 |
| ---- | ---- | ---- |
| `apply-add` | 经 `yuanwen::entry_slug` 写 `en/<字母>/<slug>.md` 与补充件，**唯一写 `en/` 的路径** | `summary_sync.rs::apply_add` 第 632 行调用 |
| `rebuild_catalog` | 只写 `baseline/catalog-skeleton.json`／`catalog-residual.json`，全程不碰 `en/` | Rust 版 `rebuild_catalog.rs` 仅 `write_json_verified(skel/resid)`；Python 原版 `tools/rebuild_catalog.py` 文件头注释“oracle 只读，不写回 en/_catalog/” |
| `summary_sync` 其余子命令 | report 只读；remove／rename／mu-lu-s-dedupe 写 `zh/` 与 baseline，不写 `en/` | `summary_sync.rs` 各函数写盘目标 |

定性：**不是 Rust 移植缺口**（Python 原版同样不写 en），是任务书文字错误。按单一事实源原则修弱势方——任务书 A2.2b 行与 `tasks.md` 同步改为“写 `en/` 命令面＝`apply-add`”。

## 2 门实现

- `summary_sync::apply_add` 增 `en_lint_gate: bool`：转换用 `entry_slug` 后，调 `en_lint::lint_slugs(root, &[slug], en_lint_gate)` 对**现盘**复检（主件＋补充件，与 1.3 门同一函数、同一判据）。
- `data.en_gate` 携带报告；默认只报告（缺失链接入 `missing`，退出码 0）。
- `sep catalog summary-add … --en-lint-gate` 时 `status=fail` → `EXIT_VIOLATION`（退 1）。选 1 不选 3：本命令 0＝成功、2＝输入缺失、3＝数据错误，1 空闲，且与 `sep check en-lint` 判红同值。
- 门只读：不写、不改 `en/` 正文。

## 3 验证

- e2e：`python specs/073-residual-consolidation/bin/a2_2b_e2e.py` → **12/12**。
  - 绿例：干净 html → `status=pass`、无 gate／有 gate 均退 0。
  - 红例：html 含 `../nonexistent/` → en 件生成 `](../n/nonexistent.md)`；无 gate 退 0 且 `missing` 非空（逐条入报告）；`--en-lint-gate` 退 1、`status=fail`。
  - 夹具要点：`baseline/en-patches/INDEX.json`（`{"patches": []}`）是转换器硬前置，缺目录与缺 INDEX 均报 `E_ENTRY`。
- `cargo test --locked --lib`：495 passed。
- `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`：0。
- `cargo fmt --all -- --check`：0。

## 4 余项（待 ADR，不擅自处理）

1. **HTML 纯度 113 处**：上游 `&lt;…&gt;` 解码后的字面尖括号；回转义触发 `reassemble` parity 失败（破坏 ADR-0062 的 I2/I3 等值），须先立 ADR 定“表示层是否允许偏离原文字符流”。与 A2.3b 留项同一批。
2. **`rules/pipeline.json` markdownlint 登记仍 `warn`**：与 2026-12-08 升硬门的既有裁定不一致，待 ADR 修正登记值。
