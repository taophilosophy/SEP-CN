# 073-F3 交叠检查与 citation-overlap 门报告（2026-12-06）

> **历史快照（2026-12-06）**：以下 §1–§6 保留当时结项记录，不改写历史正文；2026-12-19 复核整改与现行 hash 口径见文末“2026-12-19 复核整改”节。历史 `tools/check_citation_overlap.py` 过渡路径已随历史脚本清理删除。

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

## 7 2026-12-19 复核整改

- **现行门禁口径**：2026-12-19 复核时点 `tbx_entries=14966`、`q_layer=75`、`hits=0` 成立（0 命中、退出 0）；原 §3 的 14,178 为 2026-12-06 历史快照数，保留不改。
- **hash 口径**：命中输出的 `hash` 改为直接取 Q 台账条目在 `baseline/citations/citations.json` 的 `hash`（F1 原文引文 SHA-256 前 16 位，与 F1 同一口径）；另增 `norm_hash`＝归一化（去斜体、标点、弯引号、空白并小写）后文本的 SHA-256 前 16 位，用于保留旧归一化比对值。两者分别输出，不再用归一化 hash 冒充 F1 hash。
- **历史路径**：§2 所记 Python 过渡兜底 `tools/check_citation_overlap.py` 已删除，现行仅 Rust `sep-core/src/checks/citation_overlap.rs`；本报告历史节不改写。
- **单测**：`citation_overlap.rs` 单测补 `hash` 与 F1 canonical 一致、`norm_hash` 为归一化 hash 的断言（本轮未执行 `cargo test`，待主代理统一验证）。
