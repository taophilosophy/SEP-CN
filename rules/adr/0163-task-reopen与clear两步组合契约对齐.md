# 0163. task reopen 与 task clear 两步组合契约对齐

accepted | 2027-01-01 | 依据：用户 2027-01-01“暂不推进073，先解决其他问题”（解决非 073 遗留问题） | 关联：ADR-0033、ADR-0050、ADR-0051、ADR-0151（本 ADR 仅修订其命令写法表述，不改分级判据与状态机语义）、ADR-0054

## 背景

现行 Rust CLI `sep task reopen`（`sep-core/src/cli/ops.rs` 的 `TaskCommand::Reopen`）只接受 `--reason`（必填）、`--actor`、`--upstream-sync`、`--en-lint-gate`，**没有 `--clear` 旗标**。传入 `--clear` 会被 clap 解析拒绝，输出 `E_USAGE` 并退出 2。

但多份活跃规范与入口文档仍写着 `reopen --clear` 与 `reopen --upstream-sync --clear`（`AGENTS.md` 两处、`rules/04` 表与 T6 步骤、`rules/README.md` 快速判例、`specs/001-sep-sync-pipeline/contracts/cli.md`、ADR-0151 处置表）。照文档执行会在上游 T6 全量重译流程第一步直接报错。此外 `rules/04` 第 19 行与第 160 行还残留“全部走上行链／在途件 `reopen --upstream-sync` 即置空”的旧二分表述，与 ADR-0151 的 T1–T6 分级处置（仅 T6 置空）不一致；`reopen --upstream-sync` 本身只把状态置为 `pending` 而不清空正文。

源码事实（`sep-core/src/task/part_2.rs`、`part_1.rs`）：

- `reopen`：无 `--upstream-sync` 时仅允许 `done` → `pending`；带 `--upstream-sync` 时仅允许在途件（拒 `pending`／`cleared`／`done` 与 blocked 件）→ `pending`；均追加 `reopen` step 并写 journal，不清空正文。
- `clear`：要求 `state == "pending"`、无 blockers、基线 `gate_passes` 通过，随后仅留 H1 并将 `state` 置为 `cleared`。单元测试 `reopen_then_clear_full_flow` 已锁定 `reopen` 后接 `clear` 的标准流程。

## 决策

1. **不新增 `--clear` 旗标、不改 Rust 代码**：保持 `reopen` 与 `clear` 各自的显式前置校验与原子写边界（最小回退面、避免两步非原子合并引入新的回滚语义）。
2. **统一命令映射（仅 T6 全量置空场景）**：
   - done 件 T6：`sep task reopen <slug> --actor <执行者> --reason <原因>` 成功后执行 `sep task clear <slug>`；
   - 在途件 T6：`sep task reopen <slug> --actor <执行者> --reason <原因> --upstream-sync`（四闸照常；可选 `--en-lint-gate`）成功后执行 `sep task clear <slug>`。
   - 两步之间失败则任务停 `pending`（正文尚未清空），排查原因后可续跑 `task clear`；禁止手工改 JSON `state`。
3. **同步活跃规范文本**：`AGENTS.md`、`rules/04-translation-workflow.md`、`rules/README.md`、`specs/001-sep-sync-pipeline/contracts/cli.md` 改为上述两步命令，并写明按 ADR-0151 先分级、T1–T5 不置空。历史 ADR（ADR-0050/0051/0151）与历史执行记录按只追加原则不改写，其命令写法以本 ADR 为现行解释。
4. 不影响质量返工中 ADR-0033 的“语体不合规置空返工”（其本就走 reopen→clear 两步）与非置空的 `revert-state` 回炉路径。

## 后果

- 正面：入口文档、全局规则与 `contracts/cli.md` 命令契约同当前 Rust 二进制完全一致，T6 上游流程不再因幽灵参数退出 2，同时消除与 ADR-0151 分级的表述冲突。
- 负面：两步非单事务，第二步失败时需重跑 `clear`（幂等性：第一次成功后已非 `pending`，重跑会前置报错，不会二次清空；若在首次成功前失败则正文未动，安全）。
- 回退：`git revert` 本批提交即可恢复文档旧文（但不建议，因旧文指向不存在的旗标）。
