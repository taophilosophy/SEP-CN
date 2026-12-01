# 070-5 T040 Python 测试迁 Rust：首批（2026-12-02）

- 范围：6 件已完整移植工具的 Python 单测 → 对应 Rust 模块内 `#[cfg(test)]`。
- 结果：六模块合计 **35 个 Rust 测试（本轮新增 25）**；6 个对应黄金案例复绿。
- 处置：Python 测试文件保留至 T041 删除对应 `tools/*.py`；`check_all` 的 `unittest` 门仍跑 Python 实现。

## 1 逐件映射

| Python 测试 | Rust 落点 | Python 用例 | Rust 测试 | 覆盖说明 |
| ---- | ---- | ----: | ----: | ---- |
| `test_check_doc_size.py` | `checks/doc_size.rs` | 9 | 5 | 阈值与边界、规则专用阈值、豁免表、`scan` 行／字节计数；repo 门由黄金案例承担 |
| `test_check_quotes.py` | `checks/quotes.rs` | 6 | 8 | 直角引号计数、允许清单、排除前缀、合并冲突标记、setext 下划线 |
| `test_clean.py` | `checks/clean.rs` | 8 | 8 | 垃圾目录／文件分类、`collect`、`delete`、保护件；`--go --check` 用法错误由 clap 承担 |
| `test_check_junk.py` | `checks/junk.rs` | 7 | 7 | 根目录白名单、已入库／工作区散件、`__pycache__`、下划线脚手架、字母目录、layout 单一源 |
| `test_cite_audit.py` | `checks/cite.rs` | 4 | 4 | pubinfo／照录说明过滤、多行引块、块与行内去重、id 行序、hash |
| `test_en_source_audit.py` | `checks/en_source.rs` | 2 | 3 | `\[1em]` 行距不计 display、不配对定界符仍 hard |

一组 Rust 测试可覆盖多条同类 Python 用例，故两侧件数不要求一一相等。

## 2 生产代码的最小提取（行为不变）

| 模块 | 提取 | 黄金复核 |
| ---- | ---- | ---- |
| `doc_size` | `scan`、`over_limit` | `check_doc_size` pass |
| `quotes` | `scan_files`（排除前缀内聚到扫描函数） | `check_quotes` pass |
| `clean` | `collect`（顶层并行遍历） | `clean_check` pass |
| `junk` | `root_hits` | `check_junk` pass |
| `cite`／`en_source` | 无生产改动 | `cite_audit`／`en_source_audit` pass |

## 3 验证

```text
cargo test checks::doc_size   → 5 passed
cargo test checks::quotes     → 8 passed
cargo test checks::clean      → 8 passed
cargo test checks::junk       → 7 passed
cargo test checks::cite       → 4 passed
cargo test checks::en_source  → 3 passed
sep golden <6 案例>           → 6/6 passed
```

## 4 未完成

1. 其余 Python 测试仍按 `test-inventory.md` 的 keep／candidate 清单，待 070-3 端口后逐批迁移。
2. `python -m unittest` 仍是 `check_all` 第 25 门；待对应 Python 工具随 T041 删除后撤换。
3. `test_clean.py` 的 `main` 契约三例未逐字移植：`--go --check` 的退出码 2 由 clap 用法语义承担；`--check`／`--strict` 的返回码由 `sep clean` 集成路径与黄金案例覆盖。
