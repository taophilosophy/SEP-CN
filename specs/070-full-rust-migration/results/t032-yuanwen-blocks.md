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

## 2 已知差异

- 唯一行内差异是文末“How to cite this entry”引块内嵌 `<table>`：Python 由 `table_to_md` 处理，Rust 行内暂未迁表格；按块类型跳过表格后，其余块全等。
- `article_of` 暂未应用 `baseline/en-patches/` 补丁；带补丁件需在块渲染接入补丁后重新对照。

## 3 构建与检查

- `cargo test`：39 passed／0 failed。
- `cargo clippy --all-targets -- -D warnings -D unsafe_code`：通过。
- 未跑全库；全库 I2／I3 重放待完整写回链路完成后执行。

## 4 下一步（T032 剩余）

1. `table_to_md`／`list_to_md`／`figure_to_md` 与 `render_blocks` 的块分派。
2. 脚注 `convert_notes`、书目建键与引用链接、补充材料。
3. `convert_entry` 写回 `en/<letter>/<slug>.md`、资产复制、`write_summary`。
4. 全库 1873 件 I2 字节＋I3 词元流重放，与钉存逐件对拍；再删 Python。
