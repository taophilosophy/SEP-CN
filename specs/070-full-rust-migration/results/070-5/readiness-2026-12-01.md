# 070-5 开工与阻塞审计（2026-12-01，刷新版）

- 组：**070-5 测试、删除与收口**（T040–T042、T060–T062）
- 结论：**门禁已全绿，但 T041／T042 仍被 196 件 Python 阻断；T060／T061／T062 等 070-2、070-3、T013 收齐**。T040 的盘点与黄金映射已完成。

## 1 当前基线

| 检查 | 结果 | 证据 |
| ---- | ---- | ---- |
| `cargo test` | **43 passed，0 failed** | `sep-core` 实跑 |
| `cargo clippy --all-targets -- -D warnings -D unsafe_code` | **PASS** | 实跑 |
| `cargo deny check` | ok | 实跑 |
| `python tools/check_all.py` | **25 项全绿** | 070-1／070-4 已修评分卡哈希与 `rules/04` |
| `python tools/check_doc_shape.py` | 0 issue | 069／070 `plan.md` 已补 |
| `git ls-files 'tools/*.py'` | **196** | 零 Python 未到 |
| 工具清单 | ported 30／partial 7／missing 70／retire 5 | `results/tool-inventory.json` |
| 黄金案例 | 31 件；Python 回放 29/31（`check_doc_size` 期望过期、`check_stages` 已随提交转绿） | 需重录 `check_doc_size` |

## 2 阻塞矩阵

| 任务 | 状态 | 阻塞原因 |
| ---- | ---- | ---- |
| T040 测试支撑 | **可推进** | 盘点与 [golden-map.md](golden-map.md) 已完成；Rust 黄金 runner 待接 `sep` 命令；全量替换待 070-3 端口 |
| T041 删除与退役 | **阻塞** | 196 件 `tools/*.py`；无对应 Rust 等价与测试前不得删除 |
| T042 零 Python 门禁 | **阻塞** | 依赖 T041 |
| T060 全量验证 | **部分可跑** | 本地四门已绿；但 070-2／070-3／T013 未收齐，不能作为最终验收 |
| T061 文档同步 | **阻塞** | 任务计数、工具状态、门禁数尚未定稿 |
| T062 收口 | **阻塞** | 070-2／070-3／T013 未完成 |

## 3 前置组现状（2026-12-01 刷新）

| 组 | 现状 |
| ---- | ---- |
| 070-1 064 治理与质量 | **已完成**（T006／T010–T012／T014／T019；commit `e27ac51c5`） |
| 070-2 069 TBX | 7 项均开（T020–T026） |
| 070-3 Rust 移植 | 进行中：T031–T039 未完成；196 件 Python；`sep-core/src/yuanwen.rs` 仍有未提交改动 |
| 070-4 CI／缓存／形态门 | **已完成**（T028／T051／T053；commit `45f1a5092`） |
| 070-T013-AZ | A–E 五组 `done`；G／H 报告已出但 claim 仍 `claimed`；F、P–T 已认领；I–O、U–Z 共 13 组未认领 |

T013 已完成五组合计：586 件、1,637 候选、真缺陷 328／误报 1,308／待考 1。

## 4 070-5 已完成

- [test-inventory.md](test-inventory.md)：81 件 Python 测试＋31 件黄金案例逐件映射（47 待移植／8 部分／25 可退／1 随 Python 退役）。
- [golden-map.md](golden-map.md)：31 件黄金案例到 `sep` 命令的映射与 envelope／动态字段／退出码比对口径。
- 本审计与 [closure-checklist.md](closure-checklist.md)。

## 5 恢复条件（按序）

1. 070-3 完成 T031–T039 并提交推送；`git ls-files 'tools/*.py'` 开始按批下降。
2. 070-2 完成 T020–T026；T013 A–Z 26 组全部 `done`。
3. 070-5 再按 T040→T041→T042→T060→T061→T062 执行；T040 先接已 ported 工具的 Rust 黄金回放，T041 按 `test-inventory.md` 分批删除，T060 以四门＋check_all 全绿为门。
