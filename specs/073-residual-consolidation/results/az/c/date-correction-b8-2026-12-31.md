# b8 写库日期更正记录（2026-12-31）

- 依据：2026-12-31 审计 M-2／ADR-0152；b8 批次实际于 2026-12-30 写库，原 `writeplan-b8-2026-12-29.tsv` 的 `date` 列误记 2026-12-29，TBX 30 条登记日期随之错记一天。
- 处置：以 `sep termbase set --field date --value 2026-12-30 --date 2026-12-31 --reason "b8 写库日期错记一天更正（ADR-0152）"` 逐键更正 `baseline/termbase/terms.tbx`（29 键；其中 1 键已有 12-30 记录，合计 30 行）；`source` 列中的“检索 2026-12-29”为查证日期，保留不改。
- 复核：`sep termbase check --kind terms --idempotent`、`sep termbase render --kind terms`、`render --check`、`check-md --kind terms` 均通过；`zh/shu-yu-biao.md` 已同步重渲染。
- 原始计划文件 `writeplan-b8-2026-12-29.tsv` 保留为历史凭证；本记录为其日期更正依据。
