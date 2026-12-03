# 070 T038：wipe_history／wipe_translations 退役处置（2026-12-03）

## 判定

`tools/wipe_history.py`／`tools/wipe_translations.py` 不迁 Rust，处置为 **retire**（T041 删除）。

依据：

1. **一次性授权且已执行**：ADR-0081（2026-11-25 全库置空）明确执行器为
   `wipe_translations.py`；ADR-0082（置空翻译历史）明确执行器为 `wipe_history.py`，
   报告落 `specs/060-*/results/wipe-history-2026-11-25.json`。两者均已完成全量执行。
2. **破坏性**：正文截为 H1、`tasks.steps` 清空、journal 归零、六轴工单删除；重跑会再次
   销毁过程凭证。按 ADR-0039，重跑必须先立卡、给备份与回退方案。
3. **无日常链路**：不属于 `check_all` 门禁、workflow、`rules/05` 常规工具表；只在 ADR
   历史与一次性执行记录中出现。

## 处置

- `tool-inventory.json` 两件标 `retire`；T041 删除。
- 不提供 Rust 等价命令，避免误触发；若未来需要“置空”能力，须新立 ADR，要求干跑
  默认、备份快照与逐项报告，不得复用本实现。
- 不改变当前 journal／tasks／正文任何数据。

## 影响

- T038 剩余：`registry_azsort`／`mandatory_backfill`／`mech_audit`／`sync_guard`／`qchain`／
  `indep_review` 等。
