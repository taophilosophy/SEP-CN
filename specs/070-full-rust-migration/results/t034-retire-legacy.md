# 070 T034：repair_loop／migrate_exec 退役处置（2026-12-02）

## 判定

| 工具 | 现状 | 依据 |
| ---- | ---- | ---- |
| `tools/repair_loop.py` | 2026-10-27 一次性布局修复工具，留档 | `rules/05/tools.md` 第 70 行“断链递归修复（2026-10-27 一次性工具，留档）” |
| `tools/migrate_exec.py` | 已废弃留档；拼音 slug 布局在 ADR-0007/0008 后已不存在 | 文件头“【已废弃 2026-10-27】”；`rules/05/tools.md` 第 78 行；ADR-0008 第 7 条、ADR-0066 负面清单 |

## 处置

- **不迁 Rust**：二者的目标布局与输入已不存在，迁移只会复制死代码。
- **退役（retire）**：随 T041 删除对应 `tools/*.py` 与测试；`tool-inventory` 的 T034 批次口径相应改为 retire。
- T034 的实际 Rust 迁移面：`compare`、`task_ops`（其余 7 件已完成；`task_ops` 已部分覆盖 show／clear／reopen）。
- 复活条件：若未来重新引入旧布局迁移需求，须先按 ADR-0039 立卡、给出输入样本与回退方案，不得直接复用本文件。

## 影响

- T041 删除清单增加 2 件；T042 的 `git ls-files 'tools/*.py'` 归零不受阻。
- 不改变任何现有数据、journal 或任务状态。
