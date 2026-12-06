# 073-F3 交叠检查与 citation-overlap 门报告（2026-12-06）

## 1 判据

同一片段同一 hash 不得在 Q 台账与 TBX 双登记（071-T058）。实现口径：

- **对象**：Q 台账 `baseline/citations/citations.json` 中 `q_layer=true` 的 75 条引文；TBX 三表（`terms.tbx`／`persons.tbx`／`quotations.tbx`）的 `key` 与 `source`。
- **比对**：两边归一化（去斜体标记、标点、弯引号、空白，统一小写）后**完全相等**才算双登记。
- **不计 context**：Q-T 的 `context` 按 ADR-0118 承载原句全文，属语境内嵌，不是独立登记；只比 `key`／`source`。
- **按条目去重**：同一条目的 key 与 source 同时命中只记 1 处（避免同一片段重复计数）。
- 0 命中退出 0，任一命中退出 1；Q 台账缺失或不可解析退出 2（fail-closed）。

## 2 实现

| 面 | 位置 | 说明 |
| ---- | ---- | ---- |
| Rust 门 | `sep-core/src/checks/citation_overlap.rs` | 主实现；`sep check citation-overlap` |
| 门注册 | `checks/all.rs` 的 `jobs()`／`gates()` | 第 27 门，键 `citation-overlap`；`sep check --all` 与 `--list-gates` 同步 |
| CLI | `sep-core/src/lib.rs` `CheckCommand::CitationOverlap` | 分派到 checks |
| Python 过渡 | `tools/check_citation_overlap.py` | CI 无二进制时回退；`check_all.py` 的 `GATES`／`SEP_ARGS` 同步 |
| 单测 | `citation_overlap::tests::norm_strips_markup_and_case` | 归一化回归 |

`sep check --list-gates` 输出 27 门，末四项为 `term-concepts`／`term-anchor`／`citation-overlap`／`unittest`。

## 3 绿门（正本）

```
sep check citation-overlap
{"q_layer": 75, "tbx_entries": 14178, "hits": 0, "details": []}
exit 0
```

Python 兜底同口径：`q_layer=75 tbx_items=28356 hits=0 exit=0`（Python 按 descrip 计项，Rust 按条目计）。

## 4 红演练（临时树，不动正本）

在 `%TEMP%/f3-red` 建副本树（citations.json＋三表），把 `quotations.tbx` 的 key／source 改为 Q 台账 `c-bessarion-001` 的整句 `sic volo eum manere donec veniam, quid ad te?`：

```
sep --root <temp> check citation-overlap
{"q_layer": 75, "tbx_entries": 14178, "hits": 1, ...}
exit 1
```

Python 兜底同树：`hits=1 exit=1`。红绿可判，正本未动。

## 5 验收对照

| 验收 | 结果 |
| ---- | ---- |
| 0 双登记 | 正本 0 命中 |
| 门可红可绿 | 绿 0／exit 0；红 1／exit 1（临时树） |
| `check_all` 门计数 | 26 → 27（`citation-overlap`；Rust `sep check --list-gates` 与 Python `GATES` 同键） |
| 同一片段同一 hash | 归一化完全相等；hash 口径与 F1 台账一致（SHA-256 前 16，F1 内部校验） |

## 6 证据

- `sep-core/src/checks/citation_overlap.rs`、`tools/check_citation_overlap.py`
- `sep check --list-gates`（27 门）
- 绿／红命令输出见本报告 §3–§4
