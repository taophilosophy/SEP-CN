# 070 T033：rebuild_dir 退役处置（2026-12-02）

## 判定

`tools/rebuild_dir.py` 不迁 Rust，处置为 **retire**（T041 删除）。

依据：

1. **现役 `check` 已坏**：实测 `python tools/rebuild_dir.py check` 输出
   `broken links=3772 ; snapshot entries without en mirror=0 / 1873`。
   根因：`cmd_check()` 用 `os.path.join(ROOT, *p.split("/"))` 直接把 SUMMARY
   的相对路径拼到仓库根；而 `zh/SUMMARY.md`／`zh/mu-lu-s.md` 的链接路径是相对于
   `zh/` 的（如 `a/action.md`），应拼 `ROOT/zh/`。当前实现把几乎全部链接误报为断链。
2. **其余子命令为遗留/一次性**：`rules/05/tools.md` 第 69 行明确
   “`toletters` 为 ADR-0009 一次性迁移；rebuild/stubs/yuanwen 遗留废弃（specs/040 F-26）”。
3. **结构核验已有现役门禁**：`sep check layout`（目录布局）、`sep check mulu`
   （分类目录对应性）、`sep check summary`（SUMMARY 结构）覆盖实际需求。

## 处置

- 撤回本轮试写的 `checks/rebuild_dir.rs` 与 `sep check mirror-coverage` 接线，
  不发布一个复制坏口径的新命令。
- `tool-inventory.json` 中 `tools/rebuild_dir.py` 标 `retire`。
- T041 删除该文件；T042 的 `git ls-files 'tools/*.py'` 归零不受影响。
- 复活条件：若未来需要镜像覆盖核验，按 ADR-0039 重新立卡，先修 `zh/` 路径口径
  并给出正例/反例样本，不得直接复用本工具。

## 影响

- T033 剩余收敛为：`patch_pack` 与 divergence 的 `register`／`carry`／`patch`／`list`。
- 不改变任何现有数据或门禁结果。
