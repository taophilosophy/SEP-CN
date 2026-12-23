# T175 G5 检查单（CP-S14-35）

- 日期：2026-11-30（P3 重签／P5／P6／基线回填）
- 判据：T170–T175 完成、11 件 pilot 基线、规则卡差异表；三项齐全才可扩量
- 当前结论：**G5 通过（内部 pilot 边界）**；扩量前须补测 2 项工时指标（见 §限制）

| 项 | 判据 | 当前状态 | 证据 |
| ---- | ---- | ---- | ---- |
| 1. T170–T175 | 六个工作包全部收口 | **是**（T170–T174 已完成；T175＝T313–T317 本批收口） | `tasks.md`、`t170-review.md` … `t175-review.md` |
| 2. 11 件 pilot 基线 | 11 件均过 P0–P6 并有记录与基线 | **是**（P0／P1／P2 完成；P3 sg-01／sg-02 全量＋sg-03 2026-11-30 修正后重签 11/11；P4 11/11 首算；P5 编校 11/11；P6 内部发布预演 11/11；基线 `pilot_measured`，5/8 有值、2 项工时 null 有理由） | `results/pilot/README.md`、`sg01-*.md`、`sg02-*.md`、`sg03-resign-2026-11-30.md`、`score-*.json`、`p5-2026-11-30.md`、`p6-2026-11-30.md`、`archive-*.json`、`rules/metrics-baseline.json` |
| 3. 规则卡差异表 | 六源均有差异、落点、优先级，无悬空 | **是**（6 源 18 项；P1 5 项已同步） | `t175-rule-sync.md` |

## 本轮收口记录

1. **P3 重签**：用户 2026-11-30“继续，批准授权”；11 件 sg-03 以 `user` 重签，覆盖 45 项修正后文本；`competences.user` 四字段已登记（角色为交付验收，不冒充语言审校）；记录 `sg03-resign-2026-11-30.md`。
2. **P5 编校**：八项逐件记录；copyedit／figures／notes／references／pubinfo／attribution 通过；proofs／index 在内部 pilot 为 n/a 附理由；newton-principia 3 幅图 alt 已补；开放 queries 0。
3. **P6 预演**：11 件 release sign-off＋八类归档 manifest；`check_governance --archive` 11/11 `ok:true`；内部边界，不发布。
4. **P1 差异已同步（2026-11-28）**：rules/04 评分卡与 P5–P7 指针、rules/05 工具表、`check_v2.py` 入 `check_all`、specs/061 缺口状态均已有落点与证据；P1 待办为 0。

## 限制（扩量前须补）

- `pe_hours` 与 `cycle_cost` 无工时记录，基线 null；不得设阈值，也不得声称“编辑距离＝省力”。
- `reviewer_consistency` 仅按 Critical／Major 层一致（0 对 0）；Minor 为串行审校，不是独立双评。
- P6 是内部预演，不是公开发布；公开发布仍需版本钉复核、公开边界评审与 post-publication 流程。

**放行规则**：第 1–3 项满足且证据可复核，G5 改“通过”；本结论只覆盖内部 pilot，不构成扩量授权。扩量须另行补测工时指标并经用户裁定。
