# 070-5 开工与阻塞审计（2026-12-01）

- 组：**070-5 测试、删除与收口**（T040–T042、T060–T062）
- 结论：**前置未满足，尚不能执行 T041／T042／T060／T061／T062**；T040 已完成测试盘点，Rust 测试支撑待端口完成。

## 1 当前基线

| 检查 | 结果 | 证据 |
| ---- | ---- | ---- |
| `cargo test` | 39 passed，0 failed | `sep-core` 本地实跑 |
| `cargo clippy --all-targets -- -D warnings -D unsafe_code` | **PASS**（070-3 已修掉 `yuanwen.rs` 的 7 个错误） | 本地实跑 |
| `cargo deny check` | ok（仅 license-not-encountered 警告） | 本地实跑 |
| `python tools/check_all.py` | **25 项，4 失败**：判据登记表一致性（工作区脏）、单体文件大小（`rules/04` 30,789 > 30,720）、流程 v2／管线单元测试（同一根因：`rules/qa-scorecard.json` 归档 sha256 不符，070-1 正在改） | 本地实跑 |
| `python tools/check_doc_shape.py` | 0 issue；`check_all` 已含形态门（25 项） | 070-4 已补 069／070 `plan.md` |
| `git ls-files 'tools/*.py'` | **196** | 零 Python 门禁远未到 |
| 工具清单 | ported 30／partial 7／missing 70／retire 5 | `results/tool-inventory.json` |
| 黄金案例 | 31 件（30 件目标已 ported、1 件 partial） | `tools/golden/cases/*/meta.json` |

## 2 阻塞矩阵

| 任务 | 状态 | 阻塞原因 |
| ---- | ---- | ---- |
| T040 测试支撑 | **部分可做** | 盘点已完成；Rust 黄金 runner 须等 070-3 端口与 clippy 转绿；82 件 unittest 中 47 件目标仍 missing、8 件 partial |
| T041 删除与退役 | **阻塞** | 196 件 `tools/*.py`；无对应 Rust 等价与测试前不得删除 |
| T042 零 Python 门禁 | **阻塞** | 依赖 T041 |
| T060 全量验证 | **阻塞** | clippy 已绿；check_all 仍 4 红（070-1 的评分卡哈希与 `rules/04` 超限、脏工作区导致 ST5、单测同源）；端口未齐 |
| T061 文档同步 | **阻塞** | 任务计数、工具状态、门禁数尚未定稿 |
| T062 收口 | **阻塞** | 070-1～4 与 T013 均未完成；064／069 剩余未清零 |

## 3 前置组现状（工作区观察，2026-12-01）

| 组 | 现状 |
| ---- | ---- |
| 070-1 | 进行中：`rules/qa-scorecard.json`、`rules/evaluator-registry.json`、`t173-calibration-template.md` 有未提交改动；T006 检查单已出 |
| 070-2 069 TBX | 7 项未动 |
| 070-3 Rust 移植 | 进行中：`sep-core/src/yuanwen.rs` 未提交；T031–T039 未完成；196 件 Python 仍在 |
| 070-4 CI／缓存／形态门 | 进行中：`rust.yml`、`rules/05`、`check_all.py` 有改动；`plan.md` 已补，形态门 0 issue |
| 070-T013-AZ | 进行中：`T013-0.md`、`schema.json`、`samples/` 已出；A–Z 未收齐 |

## 4 070-5 已完成

- `results/070-5/test-inventory.md`：81 件 Python 测试＋31 件黄金案例逐件映射到工具与 Rust 状态，给出 T040／T041 的退役约束。
  - 47 件测试目标仍 missing，8 件 partial，25 件可在 Rust 覆盖后退役，1 件随 Python 退役。

## 5 恢复条件（按序）

1. 070-3 完成 T031–T039 并提交推送（clippy 已绿，不再阻塞）。
2. 070-1 定稿评分卡并同步 `results/t174-archive-template.json` 的 sha256；同时把 `rules/04-translation-workflow.md` 压回 30,720 字节以内（当前 30,789，超 69 字节），使 `check_governance`／`check_doc_size` 转绿。
3. 070-2、070-4、T013 全部完成并推送。
4. 070-5 再按 T040→T041→T042→T060→T061→T062 执行；T040 先从已 ported 工具的测试替换开始，T041 按 `test-inventory.md` 的 keep／candidate 分批删除，T060 以 `cargo test`＋clippy＋deny＋check_all 全绿为门。
