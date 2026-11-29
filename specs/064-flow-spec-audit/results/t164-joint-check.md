# T164 stage_of 联调（063 CT3／CT8）

- 日期：2026-11-29
- 前置：T102 `tools/stage_of.py`；T100 `rules/naming.json` v2；T101 `check_stages` ST1–ST14
- 方法：逐件复算（1873 个 `kind=retranslate` 任务）＋状态映射全表核对＋阶段序核对；不以阶段视图自证，直接读 `tasks/*.json` 的 `state`。

## 1 CT3 派生确定性

| 项 | 结果 |
| ---- | ---- |
| 任务总数 | 1873 |
| 状态分布 | `cleared` 1862／`done` 10／`sg-02_checked` 1 |
| 未映射状态 | 0 |
| `null` 状态 | 仅 `pending`（063 CT3：null＝尚未进入阶段轨，不取最近前驱） |
| `state_stage_map` 值缺失 | 0（19 键全部指向在册阶段或 null） |
| 派生函数 | `stage_of(e) = μ(state(e))`，状态单值、μ 单值；同状态同阶段，无分支 |

逐件 `--all` 分布：`1.3.2=1862`、`4.2=1`、`4.3=10`；与按 `state` 聚合再经 μ 映射的结果逐项相等。

## 2 CT8 跃迁相容

| 操作 | 状态变 | 阶段变 | 复算 |
| ---- | ---- | ---- | ---- |
| `advance --step` | 是 | 是（下一站） | 16 个节点态＋`cleared`／`done` 的 next 均与阶段序一致；`sg-03_checked`／`done` 无下一站 |
| `reopen --clear` | →`cleared` | →1.3.2 | μ 静态映射，自动反映 |
| `reopen --upstream-sync` | →`cleared` | →1.3.2 | 同上 |
| `revert-state` | →目标态 | →目标阶段 | 同上 |
| `advance --unblock` | 否 | 否 | `stage_of` 只读 `state`，无状态写入路径 |
| `task_ops.py source-audit` | 否 | 否 | 同上 |

`stage_of.py` 不写盘、不改 tasks；CT8“无额外写入”成立。

## 3 与 063 的差异及回写

1. **063 §1.7 D10 注与 CT3 的表述张力**：§1.7 注说“无状态位节点……stage_of 以其最近前驱有状态节点的阶段号表示当前所在站”；CT3 说任务视图 `pending→null`，null 不是“最近前驱”。二者作用域不同：CT3 约束**任务视图**（slug），§1.7 注约束**节点视图**。实现据此分两条路径：
   - `stage_of <slug>`：严格按 CT3，`pending→null`，不取前驱；
   - `stage_of --node <id>`：节点无状态位时取最近前驱，输出 `derived_from` 与 `current_stage`，不伪造节点状态。
   已把该区分回写 063 §1.7 注（2026-11-29）。
2. **CT4 非节点子节不按执行序**：`stage_of` 的 next 只沿非预留阶段序推进，不把 1.2.1–1.2.8 的编号序当执行序；与 063 §1.6“编号序≠执行序”一致。
3. 无其他差异；未为迁就模型修改实现。

## 4 验证

```text
python tools/stage_of.py --all --json
{"by_stage":{"1.3.2":1862,"4.2":1,"4.3":10},"by_state":{"cleared":1862,"done":10,"sg-02_checked":1},"total":1873,"unmapped":[]}

python tools/check_stages.py
汇总：48 项，通过 48，失败 0
```
