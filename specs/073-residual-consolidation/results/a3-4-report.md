# 073-A3.4 CI 收口与红→绿演练报告

- 日期：2026-12-18
- 任务：073-A3.4（T055／T069：移除 `unittest` 门；CodeQL 去 `python`；CI 去 Python；红项演练；`sonar.yml` 去 Python 规则键；`create-pdf.yml` 豁免登记）
- 状态：**完成**。

## 1 CI 面改动（红侧→绿侧）

| 面 | 改前（`a1c9a40ac^` 可证） | 改后（当前树） |
| ---- | ---- | ---- |
| `checks.yml` | 有 `unittest` 过渡作业＋`Setup Python`（`matrix.key == 'unittest'`） | 门禁矩阵全部 `state/sep ...`；注释注明原 `unittest` 门随 ADR-0126 移除；`rg 'setup-python\|unittest' .github/workflows/checks.yml` 无命中 |
| `codeql.yml` | 语言矩阵含 `python`（`actions`／`javascript-typescript`／`python`；另注 `rust`） | 语言矩阵已移除 `python`；无 `python` 命中 |
| `sonar.yml` | 4 条 Python 规则排除键：`pythonsecurity:S8707`、`S6549`、`S8703`、`python:S5542` | 4 条均已移除（注释留 A3.4／ADR-0126 说明）；`rg 'python\|S8707\|S6549\|S8703\|S5542' .github/workflows/sonar.yml` 无规则命中 |
| `pyproject.toml`／`uv.lock`／`uv-shadow.yml` | 存在 | 均不存在（`.venv` 亦不在盘上／layout 登记已移除） |
| `create-pdf.yml` | 使用 `setup-python`＋`python mdconv.py` | **保留**（ADR-0107 §5 PDF 链豁免；单独登记于 `rules/05/ci-workflows.md` 与 `rules/05/rust-engineering.md` R7.2 白名单；`python-zero` 白名单 `.github/workflows/create-pdf.yml`） |

## 2 `unittest` 门移除与全 `sep` 矩阵

- `sep check --list-gates --json`：27 项，键集合＝`jobs()` 作业表（单测 `jobs_match_gates_exactly` 断言）；无 `unittest`；全部 `run` 以 `state/sep ` 开头。
- `checks.yml` 的 `plan` 作业构建 `sep` 后以 `sep check --list-gates --json` 展开矩阵（唯一事实源），新增 `python-zero` 自动纳入。

## 3 红→绿演练

### 3.1 反例门演练（实际运行，见 `results/a3-8-redgreen.md`）

| 状态 | 输入 | 退出码／输出 |
| ---- | ---- | ---- |
| 绿 | 空冻结清单＋无 `.py`＋无 Python 调用 | exit 0，`ok=true`，`active_ref_hits=0` |
| 红 1 | 新增 `tools/check_x.py` | exit 1，`tools_py=["tools/check_x.py"]` |
| 红 2 | 新增未冻结 `specs/foo/bin/oneoff.py` | exit 1，`specs_py_outside_frozen=["specs/foo/bin/oneoff.py"]` |
| 红 3 | 活跃文档出现 `python tools/old.py` | exit 1，`active_ref_hits=1` |
| 回绿 | 恢复干净状态 | exit 0，`ok=true` |

### 3.2 CI 红项修复演练（本轮 CI 结果驱动的真实红→绿）

- 远端上一轮（`3720191b5`，2026-12-17）失败项定位：
  - `Rust 内核` 格式检查红：`cargo fmt` 差额在 `cite.rs`／`measure.rs`／`toc_titles.rs` 等；本轮 `cargo fmt --check` 全绿（含 `checks/citations_ledger.rs`、`phase12.rs`、集成测试）。
  - `Markdown 格式` `lint-en` 红 2 项：`en/a/ayn-rand.md:278` MD034（裸 URL）、`en/c/continuum-hypothesis.md:584` MD029（空项 `5.` 未归一）。
- 根因均在转换归一器（`sep-core/src/yuanwen/normalize.rs`，非手改 `en/`）：
  1. 裸 URL 正则把 `)[^footnote]` 吞入匹配导致括号跨度保护提前返回；且尾随标点未保留。修法：URL 字符类排除 `[` `]`、剥离不成对右括号与尾随标点并保留 suffix（`<url>).`）；新增回归单测。
  2. 空有序项 `5.` 无尾随空格未命中列表归一（要求 `digits+1 < len`）。修法：允许行尾仅剩列表标点；新增回归单测。
- 全库重放确认影响面：`sep convert check-all --normalize` 初次复跑 69 个 issue（67 main＋2 supplement，涉及 68 slug）；经转换器逐件 `--write --normalize` 重写，`baseline/entries.json` 同步更新，`sep check en-lint --strict` 针对两 offender 复检通过；全部 1876＋547 件重放待 §4 复跑确认 0 差。
- 结论：`en/` 未手改，修在转换器；`en/` 变动 69 件（<1000 千文件审批线，见 ADR-0120）。

## 4 最终复跑与 CI 结果

- 本地复跑：`sep check --all` **27/27 通过**（`elapsed_ms=194932`，含 `python-zero`／`en-patches`／`fidelity`／`en-integrity`）；`sep golden --all` **53/53 通过**、`failed=0`；`cargo test --locked` 1179 passed、fmt／clippy 0；`sep convert check-all --normalize` 全库重放 **1876/1876 主件＋547/547 补充件零差**（`md_diff=0`、`supp_diff=0`）。
- 060-T1 遗留 golden 重录（本任务外的既有行为变更，不声称由 A3 引入）：`grammar_audit`（G-7 误报规则移除）、`measure_audit`（M-2／M-4／M-6 误报排除）、`qchain`（action.md measure items 1→0）按现行行为重录；`check_math` 归一回退性能优化（`unescape` 提至循环外，全库 2031s→126s，回归 600s 门内通过）。
- GitHub Actions（2026-12-18 联网复核 `gh run`）：`76b3c7f07` 的 checks run `50161453556` success，`2026-12-17T21:26:07Z→21:31:57Z` 5m50s，对照基线成功 run `50056105489`（5m34s）为 +4.8%（≤ +20% 验收线）；`01f555a8c` 的 checks run `50186661739` success（4m40s）、Rust 内核 run `50186661728` success（`23:49:25Z→23:59:29Z`）、format run `50186661733` success、Scorecard run `50186661670` success；最新复核时 HEAD `01f555a8c` 各工作流全绿。
