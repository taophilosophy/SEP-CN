# 067 任务书

- 上位：`spec.md`；编号 T001–T004；每任务独立收口，证据落 `results/`。

## T001 辖域顺序候选

- 范围：`tools/logic_audit.py`。新增英文/中文否定与量词模式、`scope_pattern()`、`scope_candidates()`；在块配对循环中调用。
- 判据：`Not all A are B` ↔ `所有 A 都不是 B` 出候选；`All A are not B` ↔ `所有 A 都不是 B` 不出。
- 证据：`results/t001-scope-rule.md`。

## T002 回归用例

- 范围：`tools/tests/test_logic_scope.py`（unittest）。
- 断言：S 层 6 个结构变体全部被判“不等价/出候选”；T/M/E/F 层负例以注释留档（检查器不覆盖，不设失败断言）。
- 判据：`python -m unittest tools.tests.test_logic_scope` 全绿。
- 证据：`results/t002-tests.md`。

## T003 Lean 离线仲裁登记

- 范围：`rules/05/tools.md`。更新 `logic_audit.py` 条目；新增“Lean 离线仲裁（按需）”条目，写明触发三信号、`lean_arbitration` 字段、不进管线。
- 判据：条目就位，与 `specs/067` D-3/D-4 一致。
- 证据：`results/t003-doc.md`。

## T004 门禁与收口

- 范围：`check_all.py`、`spec_index.py --check`、提交推送。
- 判据：门禁全绿；`git log origin/main..main` 为空。
- 证据：`results/t004-close.md`。
