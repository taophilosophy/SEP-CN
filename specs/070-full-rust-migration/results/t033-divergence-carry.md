# 070 T033：divergence carry 迁 Rust（2026-12-03）

- 范围：`divergence.py carry` → `sep check divergence carry <path> --new <snapshot> [--merged <file>]`。
- `patch` 已按 `results/t033-divergence-patch-retire.md` 退役（原实现 `lineterm=""` 拼接损坏）。

## 1 流程（与 Python 对齐）

1. 读分歧账；路径须已登记；现文件 SHA-256 须等于 `local_sha256`（登记后未再改）。
2. 读新上游快照；若 SHA-256 等于 `upstream_sha256` → `unchanged`（退出 0）。
3. 原始字节：`base_snapshot` 优先，否则 `git show <base_commit>:<path>`。
4. 三方合并：`git merge-file -p -L local(<8>) -L base(<8>) -L upstream(<8>) ours base theirs`；
   冲突 >0 → 写 `script/tmp/carry-<slug>-<ts>.html`／`-ours`／`-theirs`，返回 `conflict`（退出 3）。
5. 干净：合并结果与本地一致 → 拒绝（可疑）；否则
   - 归档新上游快照 `specs/001-sep-sync-pipeline/results/upstream-snapshots/<slug>-<ts>.html`（已存在拒绝覆盖）；
   - 写合并件到目标路径；
   - `baseline/entries.json` 对应 `files[]` 的 `sha256`／`bytes` 前移；
   - 分歧账更新：`upstream_sha256`／`local_sha256`／`bytes`、去 `base_commit`、写 `base_snapshot`、追加 `history{event:carry,...}`；
   - 若合并结果 == 新上游：注销登记并写 tombstone（`carried-and-unregistered`）。
6. 账目写回沿用 `save_divergences`（schema／updated_at，indent 2、无末换行）。

## 2 端到端测试

临时 git 仓库：base `a\nb\nc\n` → 本地 `A\nb\nc\n`，新上游 `a\nb\nC\n`。

| 断言 | 结果 |
| ---- | ---- |
| 结果 | `carried` |
| 合并文件 | `A\nb\nC\n` |
| baseline `files[].sha256` | == 新上游 SHA-256 |
| 分歧账 `upstream_sha256`／`local_sha256` | 同步前移 |
| `base_snapshot` | 已写且文件存在 |
| `history[0].event` | `carry` |

另测：未登记路径拒绝、`base_snapshot` 原始字节读取、干净三方合并（不同行修改）。

## 3 单元测试

`cargo test divergence` → **23 passed／0 failed**（verify 17＋list/register/unregister 2＋carry 相关 4）。

## 4 收口

divergence 功能面：`verify`／`list`／`register`／`unregister`／`carry` 已迁；`patch` 退役。
`tools/divergence.py` 删除随 T041（仍被 T034 的 compare/detect 等旧链路间接引用时先切调用）。
