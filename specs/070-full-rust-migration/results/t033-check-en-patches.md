# T033 `check_en_patches` 迁移证据（2026-12-02）

- 范围：`tools/check_en_patches.py` → `sep check en-patches`（`--strict`／`--slug`／`--dir`／`--no-git-check`／`--no-public`）
- 结论：当前补丁池与 Python 输出逐字段一致。

## 对照

| 字段 | Rust | Python |
| ---- | ----: | ----: |
| patches | 5 | 5 |
| checked | 5 | 5 |
| mismatch | 0 | 0 |
| admission_bad | 0 | 0 |
| index_bad | 0 | 0 |
| git_check_bad | 0 | 0 |
| public_candidates | 0 | 0 |
| 退出码 | 0 | 0 |

## 迁移内容

- C2 准入谓词：空白差（`blank`）／标记差（`tag`）／文字层（拒）。
- INDEX 一致性：id 集合与逐文件 sha256。
- `git apply --check` 逐补丁预演（可关）。
- 公共性探针：空白差补丁的最长新增 token 跨件扫描。
- `--slug` 单件过滤；`--dir` 自定义池目录。

## 检查

- `cargo test`：119 passed（单元）＋4 passed（golden）。
- `cargo clippy --all-targets -- -D warnings -D unsafe_code`：通过。
