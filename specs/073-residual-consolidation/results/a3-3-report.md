# 073-A3.3 零 Python 门禁与 CI 覆盖报告

- 日期：2026-12-18
- 任务：073-A3.3（T042：`sep check`／`fetch`／`audit`／`termbase` 覆盖原命令；`git ls-files 'tools/*.py'` 为空；CI 绿）
- 状态：**完成**。

## 1 判据与实测

| 判据 | 命令／证据 | 实测 |
| ---- | ---- | ---- |
| `tools` Python 为空 | `git ls-files 'tools/*.py' 'tools/**/*.py' \| wc -l` | 0 |
| 命令域覆盖 | `sep --help`／`sep check --help`／`sep fetch --help`／`sep audit --help`／`sep termbase --help` | 子命令域名齐全；原 `tools/*.py` 能力已由 `sep` 子命令承接（逐件映射见 `tool-inventory.json` 与 `rules/05/tools.md` 历史表删件注记） |
| 门禁矩阵 | `sep check --list-gates --json` | 27 门，全部 `state/sep ...`（含新增 `python-zero`） |
| 全库门禁 | `sep check --all` | 27/27 通过（见 §2 最终复跑） |
| golden | `sep golden --all` | 53/53 通过、0 failed |
| Rust 测试与静态检查 | `cargo test --locked`；`cargo clippy --locked --all-targets -- -D warnings -D unsafe_code`；`cargo fmt --check` | 1179 passed／0 failed；fmt 0；clippy 0 |
| CI 工作流面 | `.github/workflows/checks.yml` | 矩阵全部 `state/sep ...`，无 `setup-python`／`unittest`；唯一 `setup-python` 为 `create-pdf.yml`（ADR-0107 §5 豁免，见 `a3-4-report.md`） |

## 2 最终复跑

- `sep check --all`：提交前预跑 27 门中 26 门通过，唯一失败为 `stages` ST5（marks 源文件存在未提交改动）；**提交后复跑 27/27 通过、failed=0**（耗时 194,932 ms；含 `python-zero`／`en-patches`／`fidelity`／`en-integrity`）。
- GitHub Actions 最终结果：以本轮提交推送后 `checks.yml` 等矩阵运行为准（`a3-4-report.md` 记录 run 号与时长）。

## 3 说明

- 本任务为 A0.0／A2／A3.1 之后的终验汇总，不重复列逐件删件细节；逐件证据在 `tool-inventory.json`、`a0-0-report.md` 与 `tasks.md` 修订记录。
