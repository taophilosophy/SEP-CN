# A2.3 转换链收口复核报告（2026-12-06）

- 任务：073-A2.3（源 070-T032）转换链残项：`baseline/entries.json` 更新；全库 1,873＋545 全等；无 Python 调用。
- 依据：`specs/070-full-rust-migration/results/t032-yuanwen-blocks.md` §2.5（第四次全库）与 §2.6（baseline 更新）。
- 结论：完成。本轮复跑全库重放 1873/1873＋545/545 全等、0 错误；`entries` 更新免抖动复验字节相同。余项仅“删 `tools/yuanwen.py` 等 4 件”，归 A3.2 统一退役。

## 1 全库重放（本轮实跑）

| 项 | 结果 |
| ---- | ----: |
| 主 md | 1873 等／0 差／0 缺 |
| 补充材料 | 545 等／0 差／0 缺／0 多 |
| 转换错误 | 0 |
| issues | `[]` |

命令：`sep convert check-all`（release）。与 T032 §2.5 的第四次全库结论一致，差异闭环保持。

## 2 entries 更新可复算（免抖动）

- 写前钉：`baseline/entries.json` sha256 `4a64a370…`、`en/a/action.md` `4644f82a…`。
- 实跑 `sep convert entry action --write`。
- 写后复算：两文件 sha256 **完全相同**，`written=true`（`en/a/action.md` 无内容变化，`entries` 的嵌套 `yuanwen` 记录仅 `converted_at` 变化视为未变，不写盘）。
- 结论：Rust 的 baseline 更新与既有 Python 基线全等，且免抖动逻辑生效（本轮 A5.1 新增的 77 条 files[] 不受影响）。

## 3 无 Python 调用

- `sep convert check-all`／`sep convert entry --write` 全链 Rust；工具清单中 `extract_text.py`／`parser.py`／`yuanwen.py` 均为 `ported`，仅作 oracle 留档。

## 4 余项（交 A3.2）

- 删除 `tools/extract_text.py`、`tools/parser.py`、`tools/yuanwen.py`、`tools/check_yuanwen_fidelity.py`（4 件 `ported`），与 T041 批量退役同批；本轮不删，避免与并行会话的测试编译互相干扰。
