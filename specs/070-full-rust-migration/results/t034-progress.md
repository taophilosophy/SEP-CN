# 070 T034：progress 迁 Rust（2026-12-02）

- 范围：`tools/progress.py` → `sep progress [--out PATH]`；默认生成 `zh/PROGRESS.md`。
- 实现：`sep-core/src/progress.rs`；复用 `journal::Registry` 与 `checks::taskfile` 的账实不变量判定。

## 1 生成物全库对拍

以同一仓库分别运行：

```text
python tools/progress.py --out <tmp>/prog_py.md
sep --json --root . progress --out <tmp>/prog_rs.md
```

比对结果：两侧均 **91 行**；除下列两行外逐行全等：

| 行 | Python | Rust | 说明 |
| ---- | ---- | ---- | ---- |
| 生成器标识 | `python tools/progress.py` | `sep progress` | 有意更新为 Rust 入口 |
| 生成时间 | 当前 UTC 分钟 | 当前 UTC 分钟 | 运行时刻不同 |

## 2 关键读数（本次对拍）

| 指标 | 值 |
| ---- | ----: |
| SUMMARY 正式词条 | 1873 |
| 别名词条 | 641 |
| 占位母词条 | 179 |
| 已建英文基线 | 1873 |
| 已建任务（journal 词条） | 1873 |
| 例行/维护任务 | 2 |
| 账外词条 | 0 |
| 骨架 | 1862（账内 1862／账外 0） |
| 有正文 | 11 |
| 账实不符 | 0 |
| 核心段完成 | 11 |
| 强制集完成 | 11 |
| 完整饱和 | 0 |
| 在途 | 0 |
| 未开工 | 1862 |
| 阻塞 | 0 |

## 3 口径要点

- SUMMARY 链接行的首段用 Python 同款子串判定（`top in LETTERS`），前言行（`qian-yan/…`、`mu-lu-s.md` 等）不计入正式词条；本轮初版按首字符判定多算 15 件，已修正。
- journal pass 事件经 naming.json 归一到 identifier；回补事件 `note: backfill:*` 单独计数。
- 骨架判定：去 HTML 注释、去首个 H1，剩余汉字 <50。
- 账实不变量调用已迁 Rust 的 `checks::taskfile`，不重复实现判据；失败时显示“判据未跑”。

## 4 单元测试

`cargo test progress` → **3 passed／0 failed**：反斜杠转义、SUMMARY 正式/别名/占位计数、骨架 50 字阈值。

## 5 余项（T034）

`compare`／`detect_updates`／`task_ops`／`journal_migrate`／`repair_loop`／`migrate_exec`。
