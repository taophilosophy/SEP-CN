# 073-A3.8 零 Python 防复发门报告

> **2026-12-18 复核整改**：已移除 `GENERATOR` 硬编码白名单；清单生成器迁 Rust `sep audit py-manifest` 并删除 `a3_7_manifest.py`，现 `git ls-files 'specs/**/*.py'` 463 与清单 463 行严格相等；实测 `specs_py=463`、`manifest_paths=463`、`specs_py_outside_frozen=[]`、`active_ref_hits=[]`、`ok=true`。初版 464／463 记录见 Git 历史。

- 日期：2026-12-18
- 任务：073-A3.8（新增 `sep check python-zero`；`tools/*.py`=0、`specs/**/*.py` ⊆ 冻结清单、活跃文档 Python 引用 0；白名单 ADR／历史 results／`create-pdf`；计入 `--list-gates`；规则禁止新增 `.py`）
- 状态：**完成**。

## 1 实现

- 判据模块：`sep-core/src/checks/python_zero.rs`；调用 `git ls-files -z` 取跟踪面（非仅工作树，防未入库绕过），读冻结清单 `specs/073-residual-consolidation/results/py-history-manifest.tsv` 第一列，构造白名单 `allowed = frozen`（无生成器白名单；原 `specs/073-residual-consolidation/bin/a3_7_manifest.py` 已迁 Rust `sep audit py-manifest` 并删除）。
- 三条判据：
  1. `tools/**/*.py` 必须为空（含 `tools/tests` 与嵌套）；
  2. `specs/**/*.py` 全部 ⊆ 冻结清单；
  3. 活跃文档（根文档、`rules/**`、`tasks/README.md`、`tools/**`、`journal/README.md`、`baseline/**`、`.github/**`、`specs/001.../contracts/**`，排除 ADR／历史 results／results-full／execution-log／`create-pdf.yml`）不得出现 Python 调用形态：`python … .py`、`python -m …`、`uv run … python`。
- 白名单（输出可见）：`rules/adr/**`、`**/results/**`、`**/results-full/**`、`**/execution-log/**`、`.github/workflows/create-pdf.yml`。
- 接线：`sep-core/src/checks/mod.rs` 注册模块；`sep-core/src/cli/check.rs` 新增 `CheckCommand::PythonZero`；`sep-core/src/checks/all.rs` 的 `jobs()` 与 `gates()` 同步加入 `python-zero`（门禁描述“零 Python 防复发（073-A3.8；ADR-0126）”，命令 `state/sep check python-zero`）；`--all` 作业表与 `--list-gates` 键集合单测 `jobs_match_gates_exactly` 保持相等；CI 的 `checks.yml` 从 `--list-gates` 自动展开，自动纳入。
- 规则落字：`rules/05/rust-engineering.md` R8.4 明写“禁止新增 Python 脚本——`tools/**/*.py` 出现即红、`specs/**/*.py` 必须 ⊆ 冻结清单、活跃文档不得出现 Python 调用”。

## 2 单测（5 例）

`sep-core/src/checks/python_zero.rs` 内 `#[cfg(test)]`：

1. `clean_tree_passes`：干净夹具绿；
2. `tools_py_counterexample_is_red`：`tools/check_x.py` 红；
3. `unfrozen_spec_py_counterexample_is_red`：未冻结 `specs/999-new/bin/oneoff.py` 红；
4. `active_doc_python_invocation_counterexample_is_red`：活跃文档 `python tools/old.py` 红，ADR／历史 results／`create-pdf.yml` 不误报；
5. `python_dash_m_and_uv_run_detected`：`python -m` 与 `uv run … python` 检出，无调用文本不误报。

## 3 红→绿演练与真实仓库

- 演练日志：`results/a3-8-redgreen.md`（临时独立 git 仓实跑）。绿灯基线 exit 0；反例 1 `tools/check_x.py` exit 1 `tools_py=["tools/check_x.py"]`；反例 2 `specs/foo/bin/oneoff.py` exit 1 `specs_py_outside_frozen=[...]`；反例 3 活跃文档调用 exit 1 `active_ref_hits=1`；恢复后回绿 exit 0。
- 真实仓库：`sep check --root . python-zero --json` → `ok=true`、`exit_code=0`、`tools_py=[]`、`specs_py=463`、`specs_py_outside_frozen=[]`、`manifest_paths=463`、`active_ref_hits=[]`。
- `--list-gates --json`：27 门，`python-zero` 在列，全部 `run` 为 `state/sep …`；`jobs_match_gates_exactly` 通过。

## 4 清单联动

- `sep check python-zero` 不修改清单；冻结清单由 `sep audit py-manifest [--write]` 生成／校验，当前 `--check` 0 差异（463 数据行＝history 462＋exempt-pdf 1＋active-a3-6 0，与 `git ls-files 'specs/**/*.py'` 463 行严格 ⊆）。新增 `.py` 的合法路径只有补清单（且须走 ADR），否则该门直接红。
