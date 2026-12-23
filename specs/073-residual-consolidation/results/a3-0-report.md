# 073-A3.0 Tier A＋B Python 清零与 `rules/05/tools.md` 同步报告

- 日期：2026-12-18
- 任务：073-A3.0（T068 伞任务：Tier A＋B 本地长期脚本全 Rust；`rules/05/tools.md` 同步；文档无 `python tools/`）
- 状态：**完成**。

## 1 判据与实测

| 判据 | 命令 | 实测 |
| ---- | ---- | ---- |
| 跟踪的 `tools` 下 Python 为 0 | `git ls-files 'tools/*.py' 'tools/**/*.py' \| wc -l` | 0（含 `tools/tests`；目录仅余 README、data、golden、fixtures） |
| 台账盘上计数为 0 | `jq '.counts' specs/070-full-rust-migration/results/tool-inventory.json` | `total=0, nontest=0, golden=0, tests=0, deleted=197` |
| 唯一账与 `rules/05/tools.md` 同步 | 读取 `rules/05/tools.md` 顶部迁移状态 | 顶部写“盘上 `tools/*.py` 0 件／台账已删 197 条”；历史登记表标注“历史登记；现存件以 `git ls-files 'tools/*.py'` 为准” |
| 活跃文档无旧 Python 工具命令 | `sep check python-zero` | `ok=true`、`active_ref_hits=[]`（白名单仅 ADR／历史 results／`create-pdf.yml`） |
| 防复发 | `sep check python-zero`（073-A3.8） | 已入 `--list-gates` 第 27 门，见 `results/a3-8-report.md` |

## 2 说明

- Tier A＋B 的逐件迁移与删除记录在 `tool-inventory.json`（197 条含日期／提交）、`a0-0-report.md`、`a2-3-report.md`、`a2-8` 的 ADR-0126 退役记录及各批 A3.1 批注。
- `tools/` 下不再有可执行 Python；`tools/tests/fixtures` 为测试夹具（非 `.py`），保留供 Rust 端到端用例消费。
