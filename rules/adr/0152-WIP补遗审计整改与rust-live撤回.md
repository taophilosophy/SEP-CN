# 0152. WIP 补遗审计整改：rust-live 撤回、relations 多义判据、写计划日期与参考副本零 Python

accepted | 2026-12-31

## 背景

2026-12-31 对仓库内未提交 WIP（`rust_live` 接线、`relations.rs` 多义判据、`i_c_writeplan.js` 日期、参考副本）做只读审计，发现：

1. `rust-live` 被接入 `sep check --all` 与 CI 门禁矩阵，但矩阵作业只下载 `sep` 二进制、不装 Rust 工具链；`rust_live.rs` 注释称“无 cargo 跳过并告警”，实现却返回 `E_INPUT`。与 `rules/06-governance.md` 的 `--all` 纯只读约定冲突（审计 C-1）。
2. `relations.rs` 多义判据只保留“同键多行”，而 TBX 键唯一性硬校验使真实全库恒为 0，发现器失去召回（审计 C-2）。
3. `i_c_writeplan.js` 的 `DATE` 只解析 `--date` 空格形式，位置参数却支持 `--date=`，两种形式不一致（审计 M-1）。
4. 参考副本含 `scripts/` 与 `tests/` 下的 Python 文件及文档中的 Python 调用示例，触发宿主仓库零 Python 门禁（R-14／`python-zero`）。

## 决策

1. **撤回 `rust-live` 接线**：从 `checks/all.rs` 的 `jobs()` 与 `gates()` 移除 `rust-live`，保留独立子命令 `sep check rust-live`；修正注释为“无 cargo 显式返回 `E_INPUT`（exit 3），不静默跳过”。本地 `--all` 与 CI 矩阵门数恢复 31。
2. **恢复多义发现器召回**：`relations.rs` 判据改为“键名不含并列标记（`/`、`／`、`&`、`;`、`；`）且（同键多译法 或 同键多行且译法不同）”；排除并列键（113/147）假阳，保留单键多译法（约 34 行）与同键多行兜底；同步单测（`polysemy=3`，`poly-row` 与 `true-poly` 均计入）。
3. **写计划日期双形式**：`DATE` 同时支持 `--date YYYY-MM-DD` 与 `--date=YYYY-MM-DD`；缺省仍拒绝运行。
4. **参考副本零 Python**：`rules/reference/translation-methodology/` 移除 `scripts/` 与 `tests/`，README 等文档改为指向源仓命令（不再出现 `python` 调用）；宿主仓库 `python-zero` 恢复通过。
5. **补遗提交**：以上 WIP 整改与 `results/az/c/*.tsv`、`p13_*.js`、`d137_recheck.js` 一并复核后提交；`rust_live` 保持独立可用。

## 后果

- 正面：`sep check --all` 恢复纯只读语义且与 CI 矩阵同源；多义发现器恢复召回；日期参数一致；零 Python 门禁通过。
- 代价：多义判据恢复后候选数回升（约 34 行），需人审定性；`rust-live` 不再随 `--all` 自动运行，需本地显式调用或 CI `cargo test`。
- 回退：`git revert` 本批提交；`relations.rs` 回退到 2026-12-30 判据需同时回退单测。

> 编号注记：本 ADR 原提交信息（`81226c75`）误写为 ADR-0151；因远端并发已占用 0151，文件、索引与 CHANGELOG 均以 ADR-0152 为准。
