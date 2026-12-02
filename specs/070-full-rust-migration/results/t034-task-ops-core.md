# 070 T034：task_ops 核心迁 Rust（2026-12-02）

- 范围：`tools/task_ops.py` 的 9 个子命令迁入 `sep task`：
  `show`／`create`／`advance`／`clear`／`reopen`／`block`／`revert-state`／`source-audit`／`competence`。
- 实现：`sep-core/src/task.rs`；ORDER／STEPS 由 `rules/pipeline.json`＋`rules/naming.json` 派生（不硬编码）；
  journal 双写复用 `journal::step_to_event`＋`append_event`（只追加）。

## 1 task_plan 决策对拍（验收项）

以 Python `task_ops.ORDER／STEPS／expected_prev` 与 `sep task plan` 同源输出对拍：

| 项 | Python | Rust | 结果 |
| ---- | ----: | ----: | ---- |
| ORDER（retranslate） | 19 | 19 | 逐项全等 |
| STEPS（alias／name／identifier→state） | 56 | 56 | 整对象全等 |
| expected_prev（56 步） | 56 | 56 | 整对象全等 |

命令：

```text
python -c "from tools import task_ops; ..."   # 输出 order/steps/expected_prev
sep --json --root . task plan
```

## 2 序列化字节对拍（验收项）

取真实任务 `tasks/a/action.json`，在临时树执行 `sep task block action --reason parity-test` 落盘，再与
Python `json.dumps(task, ensure_ascii=False, indent=2)` 比较：

| 项 | 结果 |
| ---- | ---- |
| 字节数 | 12698 vs 12698 |
| 逐字节 | **全等** |
| 末换行 | 均无 |

同时修正 `task::to_pretty`：原实现多写一个 `\n`，与 `common.write_json_verified` 不一致；
新增单测 `to_pretty_matches_python_indent2_without_trailing_newline` 锁定。

## 3 门禁接线

| Python 门 | Rust 落点 |
| ---- | ---- |
| `_project_spec_gate` | 16 字段非空＋risk/pe 枚举＋translation_mode 一致性（纯 JSON） |
| `_pe_gate` | llm-pe 的 level／light_basis／system／disclosure／evidence 关键词 |
| `_review_competence_gate` | task.competences[actor] 四字段 |
| `_axis_gate`（rv-03..08） | `checks::cite／logic／grammar／register／measure／punct` 的 gate 面 |
| `_term_gate` | `checks::terms` 登记册自洽（见残项 2） |
| `_style_gate` | `checks::pairs --gate`＋`checks::style` |
| `_audit_gate` / `_academic_gate` | `checks::math_zh`（默认/严格）＋`style`／`checks::academic --strict` |
| `_source_gate` | `checks::en_integrity`＋`checks::en_source` |
| `_review_independence_gate` / `_audit_independence_gate` | ADR-0103 全项目豁免，Python 亦为 no-op；Rust 不设硬门 |

## 4 单元测试

`cargo test task::` → **6 passed／0 failed**：
ORDER/STEPS 派生、跳步拒绝＋advance 写状态与 journal、block/competence、source-audit 前置、
`to_pretty` 字节格式、create 的 spec/version_pin/zh_doc 与重复建账拒绝。

## 5 残项（T034 仍不勾选）

1. `create` 的 project_spec 覆盖 flags 未接（当前只落 16 字段默认值）；`find_zh_doc` 仅一、二级匹配，
   三级英文标题匹配未实现。
2. `_term_gate` 目前跑登记册自洽（`sep check terms`），未实现 Python `--docs <zh_doc>` 定点档。
3. 错误码映射未细化：Python TaskNotFound=1／Usage=2／Precondition=3；Rust `task` 统一 `EXIT_DATA_ERROR=3`。
4. `tools/task_ops.py` 删除须待上述三项收口（T041）。

上述残项不影响 `task_plan` 决策与序列化两项验收结论。
