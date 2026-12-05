# 073-G2 W8 全量回归与收口（部分完成，未收口）

- 日期：2026-12-05
- 基点：HEAD `ae5f9daa3`（同树有 B／C／D／E／F／H 组并行会话的未提交改动 28 项）
- 执行：主会话（ADR-0034 主代理单干）
- 依赖：A5、G1；全量收口等 073-I。本轮只签可独立部分，**不把未回传项写成完成**。

## 1 四项验收逐项

| 验收项 | 结果 | 依据／阻塞 |
| ---- | ---- | ---- |
| `check_all` 全绿 | **未达成**（当前工作树 25／26 绿，ST5 红） | 红项为“marks 源文件零改写”：`specs/059-toc-title-normalize/bin/recheck.py` 等并行会话未提交改动（另有 `sep-core` 7 件、`specs/060`／`069` 新结果未提交）。HEAD `ae5f9daa3` 的 CI“仓库一致性门禁（矩阵）”为 success；待并行会话提交后本地复跑。**非 G 组缺陷。** |
| `check_yuanwen_fidelity`（含点号）0 issue | **达成** | `sep check fidelity`：`checked=2418`、`issue_total=0`、`math_asymmetric=0`（2026-12-05，HEAD `ae5f9daa3`）。 |
| `compare` 三分支用例通过 | **未达成，阻塞** | 属 A5.5（`compare` 增 `supplement-changed`；主文变＋补充变／仅补充变／仅共享件变 3 例），A5.5 未执行；`sep compare --help` 现只有 `--html`，无 supplement 分支。`results/supplement-compare-cases.md` 未产出。 |
| 77 件账外清零或全部登记缺省 | **未达成，阻塞** | 属 A5.1（T063 账外 77 件补登），A5.1 未执行；清单见 `specs/071-az-term-person-sweep/results/supplement-crosswalk.md`“盘有账无”节。 |

## 2 原子数／覆盖／缺口／重评结论／未决项

| 项 | 现状 | 来源 |
| ---- | ---- | ---- |
| 原子数 | 目录主件 1,873＋次级页 545（涉及 245 词条）；五类 body 509／chain 12／cross 17／shared 2／orphan 5 | A5.2／A5.3；`supplement-crosswalk.md` |
| 概念覆盖 | 9,244 条概念层**未回传**：I 组 27 波与 I28 未执行 | 073-I 未开工后的现状 |
| 缺口 | A0 coverage 677 缺口（12 件：655 术语／22 人名）已落 `results/a0-coverage-gaps.tsv`；I 组未回传，不重算 | A0 补遗 |
| 重评结论 | G1 完成：11 件 0 未判；japanese-aesthetics 6 件签原子完成；imprecise-probabilities 2 件占位、axiom-choice 缺 1 件、logic-preference figdesc 裁补译（共 4 个待译单元） | `results/supplement-recheck.md` |
| 未决项 | ① A5.1 77 件账外；② A5.5 compare 三分支；③ I 组 27 波／I28–I34 回传；④ 本地 ST5 待并行提交后复跑 | 本文件 §1 |

## 3 结论

- G2 **可独立部分完成**：fidelity 2,418 件 0 issue；G1 重评结论齐备；现状、缺口的既有证据已归集。
- G2 **不收口**：check_all 需待并行会话提交后复跑；compare 三分支、77 件账外、概念覆盖均等 A5.1／A5.5／073-I。按任务书“不把 073-I 未回传的项写成完成”，本文件不写“W8 完成”。
- 复跑顺序：并行会话提交 → `python tools/check_all.py` → A5.1／A5.5 → I1–I34 回传 → 更新本文件 §1、§2 并改 tasks.md G2 勾选。

## 4 复算命令

```bash
./sep-core/target/release/sep.exe check fidelity          # checked 2418 / issue_total 0
python tools/check_all.py                                  # 26 项；ST5 红为工作树未提交改动
./sep-core/target/release/sep.exe compare --help           # 无 supplement 分支（A5.5 未做）
```
