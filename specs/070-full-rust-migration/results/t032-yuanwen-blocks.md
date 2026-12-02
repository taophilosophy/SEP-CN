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

脚注层（`notes.rs`）、引用层（`citations.rs`）、补丁层（`patches.rs`）与完整 `convert_entry` 已迁：`sep convert entry <slug>` 输出标题、作者、正文、脚注、引用定义、补充材料。上述 4 件与 Python `convert_entry` 的 dry-run 路径 **逐字节全等**（action 177,942 B／habermas 216,862 B／newton 164,810 B／digital-art 88,473 B；markers／defs／notes 计数全等）。

扩样 7 件（共 11 件）亦全等：

| 件 | 主 md 字节 | 引用标记／定义 | 脚注 |
| ---- | ----: | ---- | ----: |
| logic-preference | 90,378 | 64／67 | 0 |
| axiom-choice | 69,775 | 42／90 | 32 |
| japanese-aesthetics | 70,130 | 7／44 | 0 |
| kokugaku-school | 66,723 | 5／51 | 0 |
| abduction | 77,273 | 77／125 | 0（补充 1） |
| analysis | 72,702 | 2／39 | 0（补充 12） |
| ancient-soul | 82,572 | 40／59 | 0（补充 1） |

补充材料 `abduction` 1／`analysis` 12／`ancient-soul` 1 与 Python `convert_supplement` 全等。

## 2.1 全库重放（首轮）

`sep convert check-all`（1873 件，release，4 线程分块）首轮：

| 项 | 结果 |
| ---- | ---- |
| 主 md | 1814 等／59 差／0 缺 |
| 补充材料 | 0 等／545 差（写回多一个换行；已修） |
| 转换错误 | 0 |

59 件主 md 差异均定位到 Python 与 Rust 的 `\w`／`\b` 语义差：组合重音（`Bermu´dez`）与上标数字（`EI²`、`1995⁶`）导致引用键名不同。已新增 `pycompat.rs`：按 Python `\w = isalnum() + '_'` 实现词边界与年份扫描，替换引用建键与渲染层年份判定；抽样三件已复验全等。全库复跑结果见 §2.2。

## 2.2 全库重放（第二轮）

修复词边界与补充材料写回换行后复跑：

| 项 | 结果 |
| ---- | ---- |
| 主 md | 1830 等／43 差 |
| 补充材料 | 539 等／6 差 |
| 转换错误 | 0 |

43 件主 md 差异集中于希腊字母行内数学被多转义（`\\(\\lambda\\)`）；6 件补充材料同因。已修 `restore_math_value` 两处过度转义，并补 `greek_in_strong_keeps_single_backslash` 回归。43 件主 md 与 6 件补充材料逐件复验 **全部全等**；最终全库确认见 §2.3。

## 2.3 全库确认（差异闭环）

- 第二轮全库：主 md 1830 等／43 差，补充材料 539 等／6 差。
- 对 **全部 49 个差异件**逐件复验（`sep convert entry`＋Python dry-run 对照）：43 件主 md 与 6 件补充材料均转为全等。
- 未差异件在修复前后未触及；图片资产另行核验：`html/` 期望 1830 个，`en/assets` 缺 0／多 0／哈希差 0。

## 2.4 第三次全库与尾字符边界

- 第三次全库：主 md 1869 等／4 差；补充材料 545 等／0 差。
- 4 件差异（`al-kindi`／`forgiveness`／`ibn-rushd`／`radulphus-brito`）均为姓名尾字符为非词（`’`／`-`）时的 Python `\b` 规则：尾非词时须下一字符为词才算边界。按姓名尾字符生成 `(?!word)`／`(?=word)` 两种边界后，4 件逐件复验全等。

## 2.5 第四次全库（最终确认）

| 项 | 结果 |
| ---- | ---- |
| 件数 | 1873 |
| 主 md | **1873 等／0 差／0 缺** |
| 补充材料 | **545 等／0 差／0 缺／0 多** |
| 转换错误 | **0** |

结论：转换器链的 I2 字节等价在全库层面闭合；T032 余项仅为 `baseline/entries.json` 更新与删除 `tools/yuanwen.py`。

## 2.6 baseline 更新（update_baseline）

- `entry_slug --write` 写主 md／补充材料／资产后，计算 md sha256、源 `index.html` sha256、markers／defs／notes／supplements／images，更新 `baseline/entries.json`。
- 免抖动：嵌套 `yuanwen` 记录仅 `converted_at` 变化视为未变，不写盘、保留旧时间戳。
- 实跑 `sep convert entry action --write`：`baseline/entries.json` 写前写后 **4,803,232 字节逐字节相同**，`en/a/action.md` 无改动——Rust 计算结果与既有 Python 基线全等。
- 余项：删除 `tools/yuanwen.py`（与 T041 批量退役同批）。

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
