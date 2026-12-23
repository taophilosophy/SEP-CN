# T031 `summary_sync report` 迁移证据（2026-12-02）

- 范围：`tools/summary_sync.py::report` → `sep catalog summary-report`
- 结论：裁决表与 Python 一致；T031 余 `apply-add`／`apply-remove`／`apply-rename`／`mu-lu-s-dedupe`／`migrate-plan`。

## 对照

| 项 | Python | Rust |
| ---- | ----: | ----: |
| add | 0 | 0 |
| remove | 0 | 0 |
| mapped | 1873 | 1873 |

- `catalog-verdict.json` 的 `add`／`remove`／`mapped` 数组与计数全等（`generated_at` 除外）。
- 三级匹配（精确路径／同名文件／英文标题全词唯一命中）与标题反查歧义规则已迁；当前目录无 ADD／REMOVE 候选。

## 检查

- `cargo test`：70 passed（单元）＋4 passed（golden）。
- `cargo clippy --all-targets -- -D warnings -D unsafe_code`：通过。
- 新增单测：`english_of` 提取、`slug_file` 清洗。

## 写回命令

| 命令 | 对照结果 |
| ---- | ---- |
| `migrate-plan` | 5 条 rename 计划与 Python 全等（phase2 cluster children 0） |
| `mu-lu-s-dedupe` | 0 重复，与 Python 全等 |
| `apply-remove`（dry-run） | summary_line／delete_file 全等；引用扫描 65 项，集合全等（Python `\` vs Rust `/` 仅分隔符） |
| `apply-rename`（dry-run） | old／new 全等；链接扫描 65 项，集合全等（同上分隔符） |

`apply-add`／`apply-remove --yes`／`apply-rename --yes` 已实现；`apply-add` 未在真实树执行（会写 SUMMARY／stub／baseline 并触发转换），留待实际新增词条时验收。

## 下一步

`summary_sync` 全命令已 Rust 化；删 `tools/summary_sync.py` 前需完成一次真实 `apply-add`／`apply-rename` 演练。之后 T031 可收口。
