# 0107. CI 全 Rust 与重复工作流废除

**状态**：accepted | **日期**：2026-12-02

## 背景

2026-12-02 对 1.1／1.2／1.3 三条链的 CI 全量复核（实测双实现抓取、门禁运行历史、工作流接线）确认：现有 CI 的三链验收全部由 Python 实现承担；`rust.yml` 只做构建、单测（106 单元＋4 黄金）、clippy、cargo-deny，不跑任何链的端到端门。同时存在重复面：`uv-shadow.yml` 与 `checks.yml` 重复跑同一套 `check_all.py`；`render-artifact-audit.yml` 自 2026-11-29 入库后从未运行；`en-roundtrip.yml` 与 `checks.yml` 重复跑 divergence／fidelity／en-patches；`catalog-drift.yml` 的 G2–G5 与 `checks.yml` 的 `catalog-net` 重复。用户 2026-12-02 裁定：废除重复 CI，删除 Python CI，全线 Rust；非 Python CI 逐个评估，能迁 Rust 的迁，不能迁的保留。

## 决定

1. **目标态**：CI 的全部门禁命令一律由 `sep` 承担；工作流中不再出现 `setup-python`、`python tools/`、`uv`。
2. **先补后删**：逐门把 Python 判据移植为 Rust 子命令，与 Python 输出逐字节／逐字段对账并通过 CI 实跑后，删除对应 Python 步骤与脚本；全部门补齐前不得删除 Python CI（T041 前置）。
3. **废除重复**：删除 `uv-shadow.yml`（与 `checks.yml` 重复）；删除 `render-artifact-audit.yml`（从未运行，渲染残留检查改为 Rust 判据并入巡检或壳仓部署链）；`en-roundtrip.yml` 与 `checks.yml` 的同名门合并为一个 Rust 巡检（push 浅门＋定时深巡）；`catalog-drift.yml` 的 G1–G5 与 `checks.yml` 的 `catalog-net` 合并到同一 Rust 巡检。网络抓取仍为 CI 唯一例外（ADR-0069）。
4. **门禁矩阵单一事实源**：新增 `sep check --list-gates`（Rust 版 `check_all --list-gates`），`checks.yml` 的 `plan` 作业改为构建 `sep` 后读取该清单，矩阵作业执行 `sep check <gate>`；在齐备前维持 Python 矩阵。
5. **非 Python CI**：markdownlint／autocorrect／md-padding 评估改 bun 直跑（ADR-0014）；lychee（Rust 二进制）、CodeQL、Sonar、PDF、Auto-Assign 暂保留；无可迁移路径者逐项在 `rules/05` 注明理由。
6. **迁移清单与顺序**：1.1 补 `catalog-network`（五门）、`detect-updates`、`drift --assembly`；1.2 补 `divergence`、`en-patches`、`render-artifacts`、`roundtrip`／`reassemble`／`page-assemble`；1.3 补 `compare`、`task_ops` 全量、`journal`、`progress`、`stage_of`；另补 `layout`、`doc-shape`、`mulu`、`images`、`standards`、`standards-table`、`v2-checks`、`term-concepts`。每门以 Python 为 oracle 对账，样本不少于 3 件并含 1 件异常样本。

## 后果

- 迁移期双轨：Rust 门先入 `rust.yml` 冒烟与 `checks.yml`；Python 门保留至对账绿，门禁不减少。
- `rules/05/ci-workflows.md` 与 `specs/070` tasks 同步；删除工作流属破坏性动作，逐项记录对账证据。
- 已完成的第一个门：`sep check catalog-network --gate` 与 Python 五门对账，G1／G3／G4／G5 输出逐字段相等，G2 仅 `detail` 文案不同、`ok` 相同。
- 回退：删除的工作流可从 git 历史恢复；本 ADR 撤销须另立 ADR。
