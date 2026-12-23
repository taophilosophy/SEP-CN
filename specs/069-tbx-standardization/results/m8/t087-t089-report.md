# T087 DCA 投影与 T089 repair／rebuild

- 日期：2026-12-06（073-B4 代码批）
- 实现：`sep-core/src/termbase/export.rs`、`sep-core/src/termbase/repair.rs`；`tbx.rs` 的 `sorted`／`descrip_lines` 放宽为 `pub(crate)` 供两风格复用。

## T087 `termbase export --style dca`（FR-26／V21）

- 命令：`sep termbase export --kind terms --style dca [--out PATH] [--check]`。
- 结构：根 `style="dca"`；条目 `termEntry`；语种 `langSet/tig/term`；`descrip` 序复用 DCT 的 `descrip_lines`（两风格字段集合按构造等价）。
- 实跑：terms 9,242 条，`sha256=421b3360c0d4f176c1f63b316d15485a859b8785b11256638413043db78206a3`；`deterministic=true`、`field_equivalent=true`（`langSet` 数＝非空 source＋target 数）。
- 二次导出：两个 `--out` 文件 SHA-256 全等（`421b3360…`），清理后不留运行态文件。
- `--style` 只接受 `dca`；`--out` 拒绝 `..` 与越出仓库根；`--check` 只校验不写。

## T089 `termbase repair`／`rebuild`（FR-31）

- `repair --kind terms|persons [--dry-run]`：`git checkout HEAD -- baseline/termbase/<file>` 恢复后跑 `check`；`--dry-run` 只报告当前状态与将执行命令。
- `rebuild --kind … [--dry-run]`：由 TBX 调 `render` 全量重建两 MD；`--dry-run` 只报告。
- 隔离 worktree 实跑（`results/m8/t089-drill.txt`）：
  * 删 `terms.tbx` → `repair`：`git_ok=true`、`check_ok=true`（9,242 条）；
  * `rebuild` 退出 0，重建 `zh/shu-yu-biao.md` SHA-256 `0729ff58…`，与 HEAD 提交态 MD **一致**。
- **安全边界**：`repair` 会丢弃工作树中未提交的 TBX 写入（恢复自 HEAD）。实测只在隔离 worktree 执行；主树有并行会话未提交写库时**不得**直接跑 `repair` 非 dry-run。

## 未覆盖

- DCA→DCT 的回读往返未实现（V21 只要求字段集合等价与二次导出字节一致，已满足）；如后续需要互转，另立任务。
