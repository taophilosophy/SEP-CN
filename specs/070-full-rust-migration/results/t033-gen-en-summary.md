# T033 `gen_en_summary` 迁移证据（2026-12-02）

- 范围：`tools/gen_en_summary.py` → `sep check gen-en-summary`（`--check`／`--verbose`／`--no-groups`／`--summary`／`--out`）
- 结论：生成结果与 Python `build()` 逐字节全等；`en/SUMMARY-en.md` 已是最新。

## 对照

| 项 | Rust | Python |
| ---- | ----: | ----: |
| 生成文本 | 与 `en/SUMMARY-en.md` 相等 | 与文件相等 |
| emitted | 1873 | 1873 |
| groups | 820 | 820 |
| skipped | 16 | 16 |
| `--check` | `up_to_date=true`，退出 0 | 最新 |

## 逻辑

- 只保留 `en/` 内存在的条目；`../`／`/` 目标跳过。
- 标题取最后一个汉字之后的英文部分；英文在前时取汉字之前（≥2 拉丁字母）。
- 母词条占位行统一输出无链接分组行；`--no-groups` 回退省略。
- 英文字段内顿号 `、` 归一为 `, `。

## 检查

- `cargo test`：109 passed（单元）＋4 passed（golden）。
- `cargo clippy --all-targets -- -D warnings -D unsafe_code`：通过。
