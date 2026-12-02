# 070 T033：divergence patch 退役处置（2026-12-03）

## 判定

`divergence.py patch` 不迁 Rust，处置为 **retire**（T041 随 Python 版删除）。

依据：

1. **原实现输出损坏**：`cmd_patch()` 用
   `sys.stdout.writelines(difflib.unified_diff(..., lineterm=""))`。
   `lineterm=""` 使 diff 的每一行都不带换行，`writelines` 又不会补分隔符，
   实际输出是 `--- old+++ new@@ -1,3 +1,3 @@ a-b+x c` 这样的单行拼接，
   不能作为 unified diff 使用（Python 3.15 实测 `repr` 各行均无 `\n`）。
2. **无现役消费者**：`carry` 走 `git merge-file` 三方合并，不调用 `patch`；
   `register`／`verify`／`list` 亦不调用。仓库当前 0 条分歧登记。
3. 需要的“原始→本地 diff”可由 `git diff`／`git show` 临时取得，不必保留一个坏命令。

## 处置

- 不新增 `sep check divergence patch`；T041 删除 `tools/divergence.py` 时一并移除。
- `carry` 照常迁 Rust（上游同步的现役路径）。
- 复活条件：若未来需要机读 diff，按 ADR-0039 重新立卡，输出必须逐行带换行并给出
  `git apply` 往返样本；不得复用 `lineterm=""` 实现。

## 影响

- T033 的 divergence 面收口为 `verify`／`list`／`register`／`unregister`／`carry`。
