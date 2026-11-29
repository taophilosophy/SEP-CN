# 067 实施计划

* 依据：`spec.md`（q2 辖域初筛与 Lean 离线仲裁）、`tasks.md`（T001–T004）；本文件只写技术路径与回退，不复制任务判据。
* 基线：`tools/logic_audit.py`、`tools/tests/test_logic_scope.py`、`rules/05/tools.md`；样本件 `zh/a/action.md`、`zh/a/axiom-choice.md`、`zh/l/logic-dynamic.md`、`zh/l/logic-preference.md`（均 done）。
* 卡钉：先按 `rules/08` §10 用 ≥3 件试金石跑规则，记录候选率与逐条回源定性；样本不过或候选率超作废线即停，不改代码。

## 步骤

1. **T001 规则**：在 `logic_audit` 增加英/中否定与量词模式，按同句相对顺序出 `L-3/4 scope` 候选（`strong`／`partial` 两级）；只比顺序，不作辖域判定。
2. **T001 试金石**：对 4 件跑候选，逐条回源定性；据实补量词表（如“任一”），复跑确认候选变化。
3. **T002 回归**：S 层结构变体必须出候选；T/M/E/F 层负例只留档、不设“应检出”断言，防止规则越界。
4. **T003 登记**：在 `rules/05/tools.md` 更新 `logic_audit.py` 条目，并登记 Lean 离线仲裁协议（二进制不入库、不进 CI）。
5. **T004 收口**：跑 `python tools/check_all.py`、`python tools/spec_index.py --check`、`python -m unittest tools.tests.test_logic_scope`；全绿后提交推送。

## 验收

* `python tools/logic_audit.py zh/a/action.md` 在存在顺序不一致句时输出 `L-3/4 scope` 候选；无则回归样例覆盖。
* 新增测试全绿；`check_all` 24 项全绿；试金石记录含候选率与逐条回源结论。

## 回退

删除 `logic_audit.py` 的 scope 模式与 `scope_candidates` 调用、删除 `tools/tests/test_logic_scope.py`、撤回 `rules/05/tools.md` 对应两条；不触碰正文与登记册数据，`git revert` 即可。
