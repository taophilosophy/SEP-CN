# T050–T054 R3 迁移记录（B1 试金石批）

- 日期：2026-11-29
- 范围：`check_doc_size`／`check_junk`／`check_quotes`／`clean` 四项迁 Rust；`check_all` 编排切换＋Python 回退
- 原则：先黄金测试后切门禁；差异为空才声称等价（064 验收门第 2 条）

## 1 迁移实现

| 工具 | Rust 模块 | 契约 |
| ---- | ---- | ---- |
| `check_doc_size` | `sep-core/src/checks/doc_size.rs` | `scanned`／`limits`／`violations`；规则文件 300 行／30KB，其余 1000 行／100KB；豁免表与日报正则同 Python |
| `check_junk` | `junk.rs` | 21 条 PATTERNS；`rules/layout.json` 白名单＋`letter_dirs`；git 跟踪与工作区双向 |
| `check_quotes` | `quotes.rs` | U+300C/D/E/F、合并冲突标记；`en/`／`html/`／`specs/`／`.zcode/`／`node_modules/` 排除；日文正字法豁免 |
| `clean` | `clean.rs` | `--check/--strict/--go`；跳过目录与垃圾目录/文件；保护件缺失或越界退 1 |

四项均走统一输出层：`--json` envelope，退出码 0／1／2／3，告警不入失败码。

## 2 黄金对齐

Python 基线新增 `--json`：
- `tools/check_junk.py --json`、`tools/check_quotes.py --json`、`tools/clean.py --check --strict --json`；`check_doc_size.py --json` 已有。
- 案例：`tools/golden/cases/check_doc_size`、`check_junk`、`check_quotes`、`clean_check`；录制/回放均 `[OK]`。

Rust↔Python 逐项比较（`data` 去掉动态字段）：

```text
doc_size: violations equal True；limits equal True；scanned 967（动态）
junk:     equal True（tracked 动态）
quotes:   equal True（files 动态）
clean:    equal True（targets 动态）
```

`tools/tests/test_rust_parity.py`：4 tests OK（二进制缺失时 skip）。

## 3 check_all 切换（T054）

- 本地有 `sep-core/target/release/sep`：docsize／junk／quotes／clean 四项走 Rust。
- `--python-gates` 强制 Python 回退；CI 无二进制自动回退（GATES 表仍以 Python argv 生成矩阵）。
- 两路径实测：

```text
python tools/check_all.py --quiet           → 24 项，失败 0
python tools/check_all.py --python-gates --quiet → 24 项，失败 0
```

## 4 Rust 验证

```text
cargo fmt --all                          → 无 diff
cargo test                               → 11 passed
cargo clippy --all-targets -- -D warnings → 通过
cargo build --release                    → 通过
cargo deny check                         → advisories／bans／licenses／sources 全 ok
```

## 5 边界

- 四项的 Python 版保留（S2／S3 并存），`--python-gates` 与 CI 均可回退。
- 迁移以 `data` 等价为判据；stdout 人读文本未逐字对齐（Rust 输出 JSON envelope，Python 人读文本保留）。
- Rust 二进制未入 CI 主矩阵；CI 仍跑 Python，Rust 由 `rust.yml` 独立构建与测试。
