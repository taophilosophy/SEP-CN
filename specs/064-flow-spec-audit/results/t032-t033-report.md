# T030–T034 Python 现代化记录

- 日期：2026-11-29
- 范围：`pyproject.toml`（requires-python `>=3.15`）、`uv.lock`、ruff format／check、mypy 四模块、uv 影子 CI
- 原则：每批单独提交、`check_all` 全绿、不以总豁免刷绿、保留 `python` 直跑回退

## T030 pyproject 与依赖分层

| 组 | 内容 |
| ---- | ---- |
| runtime | 无第三方依赖（`dependencies = []`） |
| optional `crawl` | cryptography、playwright（tl_crawler） |
| optional `pdf` | pymupdf、typst（entry_pdf） |
| optional `xml` | defusedxml（term_tbx；未装时回退 stdlib） |
| dev | ruff 0.17.6、mypy 2.4.1 |

验证：`UV_PROJECT_ENVIRONMENT=state/.venv-uvtest uv sync` 成功；`uv lock` 生成 `uv.lock`；`uv sync --frozen` 可回放。ADR-0098 登记根白名单三条。

## T031 ruff format 分批

| 批次 | 范围 | 文件数 | 提交 | 门禁 |
| ---- | ---- | ---- | ---- | ---- |
| 1 | lib 层（common／naming_lib／register_lib／axis_lib） | 4 | 4b436120f | 24/24 |
| 2 | tools/tests | 76 | 9218a8093 | 24/24 |
| 3 | tools 根层（排除并行在途 4 件） | 100 | c20f9aaf6 | 24/24 |

格式配置：line-length 120、quote-style double、LF；未全库一次格式化。

## T032 ruff check（E,F,W,I）

- 基线（format 后）：**203 项**，清单 `results/t032-ruff-baseline.txt`；format 前统计 369 项。
- 安全自动修复：**129 项**（I001／F401／F811／W605／E401），提交 4d659ee3c；修复后单测暴露 `check_terms` 再导出被误删，已恢复并加 `# noqa: F401` 说明。
- 手工修复：F821 2（`en_source_audit._resolve`→`_classify`；`repair_loop.load_json` 导入）、F841 9、E731 5、E741 42、E501/E402 的代码型条目；`check_stages` 的 ST 判据同步保持。
- 逐条豁免：**23 条**（E402 12：sys.path 注入后的 import；E501 11：长中文串／表行／XML 模板，折行会改变可读性或测试夹具）。均为行级 `# noqa`，无文件级或全局豁免。
- 最终：`ruff check tools --select E,F,W,I` → **All checks passed**。
- 范围说明：`specs/*/bin/` 402 个历史一次性脚本不在本次迁移面（LPR 只覆盖稳态工具链）；如需纳入另批。

## T033 mypy 四模块

- 宽松档：`mypy tools/{common,naming_lib,register_lib,axis_lib}.py` → **Success, no issues found in 4 source files**。
- 修项：`rows/warns/ids/names/states/aliases/cur/blocks` 类型标注；`load_json` 的 `last` 可能为 None。
- 严格档基线：`--strict` 37 项（多为 untyped def／no-untyped-call）；已登记为逐步收紧清单，不在本轮强行全注解。

## T034 uv 锁与影子 CI

- `uv.lock` 入库；CI 新增 `.github/workflows/uv-shadow.yml`（setup-uv v10.4.0 钉 SHA）；步骤：`uv sync --frozen` → `uv run python tools/check_all.py --quiet`。
- 主门禁矩阵仍用 `python` 直跑（回退路径保留）；影子绿后再评估切换。
- 本地：`UV_PROJECT_ENVIRONMENT=state/.venv-frozen uv sync --frozen` 成功，`uv run python tools/check_doc_size.py --json` 正常。

## 验证

```text
python tools/check_all.py --quiet      → 24 项，失败 0
uv tool run ruff check tools --select E,F,W,I → All checks passed!
uv tool run mypy tools/{common,naming_lib,register_lib,axis_lib}.py → Success
python -m unittest discover -s tools/tests → 903 tests OK (skipped=2)
```
