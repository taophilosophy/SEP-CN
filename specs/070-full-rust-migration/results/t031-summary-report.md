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

## 下一步

`summary_sync` 写回命令：`apply-add`（含建桩与 `sep convert entry --write`）、`apply-remove`、`apply-rename`、`mu-lu-s-dedupe`、`migrate-plan`。
