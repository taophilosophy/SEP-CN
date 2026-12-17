# 073-A3.2 残项收口与终验报告

- 日期：2026-12-18
- 任务：073-A3.2（T041：13 retire＋6 Tier C＋`pyproject.toml`／`uv.lock`／`uv-shadow.yml` 链路；终验 `git ls-files 'tools/*.py'` 为空；未删净件逐件列原因）
- 状态：**完成**。

## 1 终验判据

| 判据 | 命令 | 实测 |
| ---- | ---- | ---- |
| `tools` 下 Python 为空 | `git ls-files 'tools/*.py' 'tools/**/*.py' \| wc -l` | 0 |
| 台账删除闭合 | `jq '.counts' specs/070-full-rust-migration/results/tool-inventory.json` | `total=0, nontest=0, golden=0, tests=0, deleted=197` |
| retire 13 件已删 | `jq` 检查 `tools/__init__.py`／`cnki_query.py`／`register_lib.py`／`termonline_token.py`／`tl_browser_batch.py`／`tl_crawler.py`／`tl_jwt_crawl.py` 等 | `state="deleted"`、`deleted_commit="2442fe7e6"`（2026-12-17 ADR-0126 退役）；无未删净件 |
| Tier C 6 件 | `tool-inventory.json` 中 T056 链相关条目 | 全部 `state="deleted"`（随 A3.1／A2.8 批次删除，逐件提交见台账） |
| uv 链路退役 | `ls pyproject.toml uv.lock .venv`；`ls .github/workflows` | 三者均不存在；`uv-shadow.yml` 已是历史（现行 12 个工作流无 `uv-shadow.yml`） |
| `unittest` 门移除 | `sep check --list-gates --json` | 27 门无 `unittest`，全 `state/sep` |
| 结构／布局门 | `sep check layout`／`junk` | 绿（`layout.json` v4 已移除 `pyproject.toml`／`uv.lock`／`.venv` 登记） |

## 2 说明

- 13 retire＋6 Tier C 的删除用 `git rm`，未有 `git add -f` 复带入；删除日期与提交逐条存 `tool-inventory.json` 的 `deleted_commit`／`deleted_date`。
- `tools/__init__.py` 最后删除后，原 CI `unittest` 过渡门随 ADR-0126 移除（A3.4）。
- 未删净件：0；`tools/tests/fixtures` 非 Python，属测试数据保留面。
