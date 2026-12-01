# T032 yuanwen 迁移检查点：块切分与行内转换（2026-12-01）

- 范围：`tools/yuanwen.py` 的 `extract_blocks_raw`／`inline_to_md` 迁入 `sep-core/src/yuanwen.rs`＋`yuanwen/inline.rs`
- 入口：`sep convert blocks <slug>`、`sep convert inline <slug> --index N`、`sep convert inline-all <slug>`（调试／对照，不写盘）
- 结论：**检查点通过，T032 未完成**。表格、块渲染、脚注、书目、写回尚未迁移。

## 1 试金石对照（4 件）

| 件 | 块数 | 块序列 | 行内（非表格块） |
| ---- | ----: | ---- | ---- |
| action | 199 | 全等 | 全等 |
| habermas | 266 | 全等 | 全等 |
| newton-principia | 160 | 全等 | 全等 |
| digital-art | 102 | 全等 | 全等 |

对照方法：Python 侧走 `apply_en_patches → HEAD/TAIL 截取 → strip_closed_comments → protect_cross_block_math → extract_blocks_raw`；Rust 侧 `sep convert blocks`／`inline-all`；逐字段比较 `type`／`attrs`／`inner` 与 `inline_to_md` 文本。

表格层（`yuanwen/table.rs`）已接入行内占位：分表、消毒、`table_to_md`、单元格竖线转义。上述 4 件的引块内嵌“How to cite”表格在 `inline-all` 中已与 Python 全等；独立表格块由 `render_blocks` 分派后统一对照。

块渲染层（`yuanwen/render.rs`＋`list.rs`）已迁：h1–h6、pubinfo、preamble、p、blockquote、table、figure、ul／ol、dl、pre、书目容器；`sep convert render <slug>` 输出整篇 Markdown。上述 4 件与 Python `render_blocks` **逐字节全等**（含表格、列表、引块、书目容器）。

脚注层（`notes.rs`）、引用层（`citations.rs`）、补丁层（`patches.rs`）与完整 `convert_entry` 已迁：`sep convert entry <slug>` 输出标题、作者、正文、脚注、引用定义。上述 4 件与 Python `convert_entry` 的 dry-run 路径 **逐字节全等**（action 177,942 B／habermas 216,862 B／newton 164,810 B／digital-art 88,473 B；markers／defs／notes 计数全等）。

## 2 已知差异

- 补充材料（`*.html` 非 index／notes）与图片复制、`entries.json` 基线更新、`en/SUMMARY.md` 尚未迁移；当前 `convert entry` 默认 dry-run，`--write` 只写主 md。
- 全库 1873 件尚未逐件重放；下一步先扩样，再全量对拍。

## 3 构建与检查

- `cargo test`：39 passed／0 failed。
- `cargo clippy --all-targets -- -D warnings -D unsafe_code`：通过。
- 未跑全库；全库 I2／I3 重放待完整写回链路完成后执行。

## 4 下一步（T032 剩余）

1. `table_to_md`／`list_to_md`／`figure_to_md` 与 `render_blocks` 的块分派。
2. 脚注 `convert_notes`、书目建键与引用链接、补充材料。
3. `convert_entry` 写回 `en/<letter>/<slug>.md`、资产复制、`write_summary`。
4. 全库 1873 件 I2 字节＋I3 词元流重放，与钉存逐件对拍；再删 Python。
