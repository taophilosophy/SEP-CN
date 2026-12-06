# D4 表头污染修复与 ① 项重跑

- 日期：2026-12-05
- 范围：`tools/term_relations.py` 的 `load_tables()` 与 `nonstub_docs()`；Rust `sep termbase relations` 为 A1.1 已修实现
- 依赖：A1.1（Rust 侧表头过滤与 ADR-0009 路径）
- 状态：完成

## 1 缺陷

旧 Python `load_tables()` 只过滤 `原文`／`term` 两个表头词，未过滤术语表的 `键`／`key`：

```python
or cells[0].casefold() in ("原文", "term")
```

后果（修复前实测，2026-12-05）：

| 项 | 修复前 | 说明 |
| ---- | ----: | ---- |
| 登记行 | 14,248 | 比真实行多 27；旧过滤器还误杀合法键 term 一行（见 §6.1） |
| ① 重名 | 28 组 | 多出「原文」← 27 个分节表头行的假组 |
| 报告首行词条数 | 0 | `nonstub_docs()` 仍扫旧根级 `[a-z1]/*.md`，ADR-0009 布局下零命中 |

表头行实测：`grep -c '^| 键 |' zh/shu-yu-biao.md` → **27**（A–Z 各分节表头）；人名表 0。按修正后的行定义，修复前 14,249、修复后 14,222，差 27，与假组行数闭合（term 键见 §6.1）。

## 2 修复

1. 表头过滤补齐 `键`／`key`（与 Rust `parse_table()` 同口径）：

```python
or cells[0].casefold() in ("键", "原文", "term", "key")
```

2. `nonstub_docs()` 改为 ADR-0009 的 `zh/[0-9a-z]/*.md`，并新增 `doc_letter_slug()` 统一解析词条路径；`load_en()` 与匿名段同步改用该函数（避免 `zh/a/x.md` 被误读为 `en/zh/...`）。

## 3 修复后复跑

命令：

```bash
python tools/term_relations.py
./sep-core/target/debug/sep.exe termbase relations --json
```

| 项 | Python 修复后 | Rust（A1.1） | 一致 |
| ---- | ----: | ----: | ---- |
| 登记行 | 14,222 | 14,222 | 是 |
| ① 重名 | 27 组 | 27 组 | 是 |
| ② 别名归并行 | 511 行 | 511 行 | 是 |
| ③ 一词多义 | 52 行 | 52 行 | 是 |
| 首行词条数 | 14 | 14 | 是 |

> 上表为当轮（2026-12-05/06）实测口径，两实现均含 43 行代码围栏示例；真实登记行与计数见 §5 补记（14,177／① 25／② 510／③ 50）。

Python 首行实测：`=== 术语关系审计 2026-12-06 | 词条 14 | 登记行 14220 ===`；① 首行为 `「Erlebnis」← Erlebnis[术语 L2646]；lived experience[术语 L4628]`，假组「原文」消失。

匿名段差异说明：Python 默认非存根 14 件产出 1,895 个候选；Rust 默认同口径 `anonymous=0` 是 `relations.rs` 的缓存键与 Python 不同的历史口径（A1.2 已用 `--all` 的 320,489 为全量口径）。此项不属 D4，不影响 ① 表头结论。

## 4 Rust 侧回归

`sep-core/src/termbase/relations.rs` 已有单测（A1.1 落地）：

- `table_header_is_not_a_row`
- `person_header_is_not_a_row`
- `all_docs_follows_zh_layout_not_root_legacy`
- `main_forms_split`
- `alias_row_keeps_all_forms`

命令与结果：

```bash
cargo test --locked --lib termbase::relations
# 7 passed（2026-12-06 增 fenced_format_examples_are_not_rows）
```

## 5 结论

- ① 项 27 组（28→27），表头污染 0。
- 报告首行词条数 14（不再为 0）。
- Python oracle 与 Rust 主实现在 ①／②／③ 与行数上完全一致。

> **2026-12-06 第二轮复核补记**：上表与结论为当轮口径。复核发现两解析器还把人名表“登记格式说明”代码围栏内的 43 行示例计入登记行（故当时记 14,222／14,220）。Rust／Python 解析器已补围栏跳过后，真实登记行 **14,177**，首行词条 14 不变；D3 并键后当前 ① 25／② 510／③ 50，两实现仍一致。表头污染 0 的 D4 结论不受影响。证据 `results/d-group-review-2.md`。

## 6.1 后续更正（合法键 `term`）

首版修复后实测 14,221/14,248，较真实行数各少 1：旧过滤把首列等于 `term` 的合法登记键（词项，L8421）当作表头误杀。已改为“只过滤 `键`，或旧式 `原文/term/key + 译法` 组合”，Rust 增单测 `term_key_is_not_a_header`，Python 同步。按修正口径：修复前 14,249、修复后 14,222（D3 两组合并后 14,220）。① 仍为 28→27，不受影响（term 行原文为“—”，只并入“—”组）。

## 6 口径注记（交 D3）

① 的代码口径是「第二列（术语表为原文、人名表为别名）同形 ↔ 多登记键」；报告标题沿用旧称「同一中文主形」，与实现不符。本次 27 组全部落在术语表（原文列），逐组结论与规范句见 D3；建议 D3 判例表使用准确表述，避免把「原文撞形」误记为「中文主形撞形」。
