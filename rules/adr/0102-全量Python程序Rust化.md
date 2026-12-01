# 0102. 全量 Python 程序 Rust 化（含 1.1／1.2／1.3 与转换器）

**状态**：accepted | **日期**：2026-12-01

## 背景

064 的 LPR-3 与 §12 工具评级把 `yuanwen`／`parser` 等 D 级转换器列为“强制留 Python”，B/C 级工具默认留 Python；069 又把 TBX 工具链收敛到 Rust。2026-12-01 用户裁定：

1. 本项目**所有长期 Python**（以 `tools/*.py` 为范围）都要按 Rust 要求重写；
2. 翻译流程 **1.1、1.2、1.3 的全部 Python** 都要按 Rust 重写；
3. 用户明确选择“包含转换器（全链无 Python）”。

这与 064 LPR-3 第 3 条反例、§12 的 C/D 级判断正面冲突，必须以新 ADR 取代相应条款，否则执行会处于自相矛盾状态。

## 决定

1. **目标态**：`tools/*.py` 生产程序与 `tools/tests` 测试支撑全部由 `sep-core`（Rust）承担；1.1 目录抓取与四方互转、1.2 HTML 重抓·基线·补丁复核、1.3 上游同步与建账交割三条链无 Python 运行时依赖。
2. **范围**：`tools/` 下全部 `.py`（含 `yuanwen.py`／`parser.py`／`term_tbx.py`／browser 抓取器）；站点 Bun 与 `node_modules` 不在本决定内。
3. **Rust 要求**：`#![forbid(unsafe_code)]`；能并发则并发、能多线程则多线程；确定性输出；每批迁移必须过黄金／差分／性质测试与正则语义审计，Python 版在 parity 通过前只作 oracle。
4. **取代**：064 LPR-3 的“D 级转换器禁迁”、§12 评级对迁移范围的限制、§13.1 反例第 3 条；064/069 未完成任务并入 070 执行。
5. **例外**：仅保留“Python 作为迁移期 oracle／测试对拍”的临时角色；每批删除对应 Python 后不得回流。最终 `git ls-files 'tools/*.py'` 为空（`__init__.py` 亦删除）。

## 备选与取舍

| 备选 | 不选原因 |
| ---- | ---- |
| 仅迁 A 级（064 原方案） | 用户 2026-12-01 明确要求全部 `tools/*.py` |
| 转换器留 Python | 用户明确选择“包含转换器，全链无 Python”；I2/I3 锁由 Rust 重放与金样本承接 |
| 混合双运行时 | 长期维护两套语义与 CI，违背单一事实源 |

## 后果

- 工作量与语义风险显著上升；`yuanwen`／`parser` 的 Unicode、HTML、正则回退语义须逐条重放。
- 064 的“迁移收益”论述不再适用；070 以 parity 与删除 Python 为验收，不以性能为唯一理由。
- `pyproject.toml`／`uv` 的 Python 工具链在最终批次后退役；测试改用 Rust `cargo test`（或保留最小 Python 测试直至删除）。
- 与 069 的 TBX 全 Rust 目标一致；070 合并执行。

## 试金石（≥3）

1. `yuanwen`／`parser` 对 3 件样本（含公式、脚注、书目）字节 parity；
2. 1.1 最新快照四方重建与钉存全等；
3. 1.3 `task_plan` 二次序列化字节一致；
4. 删 Python 后 `cargo test`＋黄金＋`check_all` 全绿。

样本不过即停，先归因再扩量（ADR-0039）。
