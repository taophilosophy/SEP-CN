# 0098. Python 项目根文件（pyproject.toml／uv.lock）

状态：superseded（0126，2026-12-17：Python 面清零后 `pyproject.toml`／`uv.lock`／`.venv` 退役；见 ADR-0126 补记）　日期：2026-11-29（064 R1 T030／T034）

## 背景

ADR-0023 规定根目录只放白名单条目，新增根级条目须走 ADR。064 迁移轨 T030 要求建 `pyproject.toml`（requires-python `>=3.15`、runtime／dev／optional 分层），T034 要求 `uv.lock` 锁文件与影子 CI。二者都是 Python 项目根文件，不落在既有任何根条目内；`tools/` 是脚本目录，不是打包根。

## 决策

1. **允许两个根文件**：
   - `pyproject.toml`：项目元数据＋工具配置。`requires-python = ">=3.15"`；`dependencies = []`（运行时只用标准库）；可选组 `crawl`（cryptography／playwright）、`pdf`（pymupdf／typst）、`xml`（defusedxml）；dev 组 `ruff`／`mypy`。`[tool.uv] package = false`：本项目不打包，只作虚拟项目。
   - `uv.lock`：由 `uv lock` 生成，随依赖变更提交，不手改；CI 以 `uv sync --frozen` 回放。
2. **`.venv/` 为本地运行态**：`tracked: false`，不入库；等价于 `node_modules`，可随时删除重装。
3. **根白名单登记**：`rules/layout.json` 增三条（`pyproject.toml`／`uv.lock`／`.venv`），版本升 v2；`check_junk` 与 `check_layout` 由该文件生成白名单，不另写例外。
4. **依赖纪律**：运行时零第三方依赖；抓取／PDF／XML 依赖只进可选组，调用点按需 import 并在缺依赖时显式失败（`term_tbx` 已有 `defusedxml`→stdlib 回退）。新增运行时依赖须走 ADR。
5. **供应链**：`[tool.uv] exclude-newer = "7 days"`，避免解析刚发布的包。

## 后果

* 正面：Python 工具链有可复现的依赖锁与最低解释器版本；CI 可用 `uv sync --frozen` 影子验证；根白名单不再对项目元数据开任意口子。
* 代价：根目录多两个受控文件；`uv.lock` 随 dev 依赖更新产生 diff；`ruff`／`mypy` 版本由锁文件固定。
* 回退：删除 `pyproject.toml`／`uv.lock` 并回退 `layout.json` 三条；`python` 直跑路径不受影响（T034 要求保留）。

## 验证

- `UV_PROJECT_ENVIRONMENT=state/.venv-uvtest uv sync` 成功（16 包解析、7 包装入）。
- `uv tool run mypy tools/{common,naming_lib,register_lib,axis_lib}.py`：Success，4 source files。
- `python tools/check_layout.py`、`python tools/check_junk.py`：根白名单 37→40 条后全绿。
