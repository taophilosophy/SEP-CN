# 070-5 开工与阻塞审计（2026-12-01，2026-12-02 刷新）

- 组：**070-5 测试、删除与收口**（T040–T042、T060–T062）
- 结论：**T040 的 Rust 黄金回放器已落地并 31/31 全绿；T041／T042 仍被 196 件 Python 阻断；T060／T061／T062 等 070-2、070-3 收齐**。T013 已收口（26 组 done）。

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
| 黄金案例 | **31/31 全绿（Rust 回放）** | `sep golden --all`；证据 `t040-golden-runner.md` |

## 2 阻塞矩阵

| 任务 | 状态 | 阻塞原因 |
| ---- | ---- | ---- |
| T040 测试支撑 | **部分完成** | Rust 黄金回放器已落地（31/31）；`tools/tests` 81 件仍待 070-3 端口后迁移 |
| T041 删除与退役 | **阻塞** | 196 件 `tools/*.py`；无对应 Rust 等价与测试前不得删除 |
| T042 零 Python 门禁 | **阻塞** | 依赖 T041 |
| T060 全量验证 | **部分可跑** | 本地四门已绿；但 070-2／070-3 未收齐，不能作为最终验收 |
| T061 文档同步 | **阻塞** | 任务计数、工具状态、门禁数尚未定稿 |
| T062 收口 | **阻塞** | 070-2／070-3／T013 未完成 |

## 3 前置组现状（2026-12-01 刷新）

| 组 | 现状 |
| ---- | ---- |
| 070-1 064 治理与质量 | **已完成**（T006／T010–T012／T014／T019；commit `e27ac51c5`） |
| 070-2 069 TBX | 7 项均开（T020–T026） |
| 070-3 Rust 移植 | 进行中：T031 目录链在迁（`rebuild_catalog` 开发中）；T032 全库转换已全等，余删 Python；196 件 Python |
| 070-4 CI／缓存／形态门 | **已完成**（T028／T051／T053；commit `45f1a5092`） |
| 070-T013-AZ | **已完成**：26 组全 `done`，1873/1873 覆盖；T013／T013-0 已勾选（2026-12-02） |

T013 最终汇总：1,873 件、候选 5,168、真缺陷 844／误报 4,324／待考 0，误报率 83.67%。

## 4 070-5 已完成

- [test-inventory.md](test-inventory.md)：81 件 Python 测试＋31 件黄金案例逐件映射（47 待移植／8 部分／25 可退／1 随 Python 退役）。
- [golden-map.md](golden-map.md)：31 件黄金案例到 `sep` 命令的映射与 envelope／动态字段／退出码比对口径（2026-12-02 改为机器契约 `meta.sep_command`）。
- [t040-golden-runner.md](t040-golden-runner.md)：`sep golden` 回放器＋集成测试；31/31 全绿。
- [t040-test-migration.md](t040-test-migration.md)：首批 6 件 Python 测试迁 Rust（35 passed，新增 25）。
- 本审计与 [closure-checklist.md](closure-checklist.md)。

## 5 恢复条件（按序）

1. 070-3 完成 T031–T039 并提交推送；`git ls-files 'tools/*.py'` 开始按批下降。
2. 070-2 完成 T020–T026。
3. 070-5 再按 T040→T041→T042→T060→T061→T062 执行；T040 余 `tools/tests` 迁移，T041 按 `test-inventory.md` 分批删除，T060 以四门＋check_all 全绿＋`sep golden --all` 为门。
