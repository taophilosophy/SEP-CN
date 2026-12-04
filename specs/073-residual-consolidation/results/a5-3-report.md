# A5.3 包内全量发现报告

- 任务：073-A5.3（源 071-T065；ADR-0112 决策 4）
- 日期：2026-12-05
- 结论：Rust 侧已实现本地包内全量发现与回归；本轮未执行联网补抓；77 件账外件仍归 A5.1。

## 1 实现位置

| 文件 | 位置 | 作用 |
| ---- | ---- | ---- |
| `sep-core/src/parser.rs` | `SUPP_HREF_RE`（第 30 行） | 修正直链解析：允许 `href` 不是 `<a>` 首属性、允许 `#fragment` |
| `sep-core/src/parser.rs` | `looks_like_html_page`（第 375 行） | 页面性判定，片段文件不参与闭包 |
| `sep-core/src/parser.rs` | `package_asset_refs`（第 384 行） | 抽取包内相对资产引用；剥注释、反解实体、剔除框架路径与外链 |
| `sep-core/src/fetch/entry.rs` | `PackageDiscovery`（第 245 行） | 发现结果结构：`existing/direct/notes/closure/referenced/missing/manifest` |
| `sep-core/src/fetch/entry.rs` | `walk_package_files`（第 256 行） | 递归枚举包内已有文件 |
| `sep-core/src/fetch/entry.rs` | `discover_package`（第 276 行） | 对全部现有 HTML 抽取引用并迭代到不动点，再与盘面取并集 |
| `sep-core/src/fetch/entry.rs` | `fetch_one`（第 444 行起） | 抓取清单接入：直链照旧抓取；notes/闭包缺件逐轮补抓并回登 `files[]` |

未改 `mod.rs`、`Cargo.toml`、CLI 分发；未改 Python `tools/fetch_entry.py`。

## 2 发现口径

抓取清单按 ADR-0112 决策 4 取并集：

```text
manifest = index.html 直链
         ∪ notes.html 引用
         ∪ 包内已有文件（递归枚举）
         ∪ 闭包补抓结果（对现有 HTML 迭代到不动点）
```

分列字段：

- `direct`：`index.html` 中的相对引用；
- `notes`：`notes.html` 中的相对引用；
- `closure`：其余现有 HTML 页中的相对引用；
- `existing`：盘面已有文件；
- `referenced`：全部引用并集；
- `missing`：引用已出现、盘面缺的补抓候选；
- `manifest`：`existing ∪ referenced`。

`fetch_one` 对 `missing` 中缺的 `.html` 逐轮补抓，直到无新件或达到 64 轮上限；抓回件以 `kind=supplement` 落入 `files[]`。

## 3 两件试金石实测

命令（仓库根）：

```bash
./sep-core/target/debug/sep.exe --json --root . fetch entry --parse-only html/axiom-choice/index.html
./sep-core/target/debug/sep.exe --json --root . fetch entry --parse-only html/logic-preference/index.html
```

输出摘要：

```json
{"ok": true, "supplements": ["choice-and-type-theory.html"], "notes_refs": 21}
{"ok": true, "supplements": ["figdesc.html"], "notes_refs": 0}
```

回归断言（`sep-core/src/fetch/entry.rs` 测试）：

- `discover_package_finds_direct_link_goldens`：两件均在 `manifest`，且在 `direct` 来源中。
- `parse_entry_real_goldens_find_supplements`：对真实 `index.html` 解析，`supplements` 分别含两件。

修正前两件均为 0，原因：

1. `axiom-choice` 的链接是 `<a name="ChoiceType" href="choice-and-type-theory.html">`，旧正则要求 `<a href="` 紧邻；
2. `logic-preference` 的链接是 `figdesc.html#diagram1`，旧正则要求 `.html` 后立即闭合引号。

## 4 chain／cross／shared／orphan 回归清单

分类总数取自 `specs/071-az-term-person-sweep/results/supplement-crosswalk.json`：chain 12、cross 17、shared 2、orphan 5。

回归测试 `discover_package_keeps_chain_files`、`discover_package_keeps_cross_shared_and_orphan` 覆盖的代表件：

| 类 | 文件 | 发现来源断言 |
| ---- | ---- | ---- |
| chain（notes） | `evil/alternate.html` | `manifest` 含；`notes` 含 |
| chain（notes） | `logic-conditionals/supplement.html` | `manifest` 含；`notes` 含 |
| chain（闭包） | `mohism/triads.html` | `manifest` 含；`closure` 含 |
| chain（闭包） | `nonwellfounded-set-theory/measurable-spaces.html` | `manifest` 含；`closure` 含 |
| cross（无包内入边） | `idiolects/appendix.html` | `manifest` 含；`existing` 含 |
| shared | `set-theory/basic-set-theory.html` | `manifest` 含；`direct` 含 |
| shared | `goedel/incompleteness-hilbert.html` | `manifest` 含；`direct` 含 |
| orphan | `aristotle-de-motu/figdesc.html` | `manifest` 含；`existing` 含 |

合成闭包测试 `discover_package_computes_missing_closure` 覆盖 `index → a.html → b.html（缺）` 与 `notes → n.html（缺）`，断言 `missing` 含 `b.html`、`n.html`，`manifest` 含三者。

## 5 测试命令与结果

```bash
cd sep-core
cargo test --locked --lib 'fetch::entry::tests'
# running 4 tests; test result: ok. 4 passed; 0 failed

cargo test --locked --lib 'parser::tests'
# running 3 tests; test result: ok. 3 passed; 0 failed

cargo test --locked
# running 328 tests; test result: ok. 328 passed; 0 failed
# golden: running 4 tests; test result: ok. 4 passed; 0 failed
```

说明：默认 `target/debug/sep.exe` 被并行会话占用时，全量测试使用隔离的 `CARGO_TARGET_DIR` 复跑，结果同上。

## 6 未决

1. **未执行联网补抓**：本轮只做本地发现函数与测试；`fetch_one` 的闭包补抓路径未跑网络，因此没有端到端抓取证据。
2. **77 件账外仍归 A5.1**：`discover_package` 已能把包内已有文件纳入 `manifest`，但既有 77 件未入 `files[]` 的补登仍由 A5.1 完成；本轮只保证新抓回的闭包件回登。
3. **非 HTML 缺件**：闭包中的图片、脚本等缺件会进入 `missing`，当前补抓循环只抓 `.html`；如需全资产补抓，另立后续任务。
4. **Python 入口未同步**：`tools/fetch_entry.py` 仍只扫 `index.html` 直链；Rust 侧发现口径已扩面，Python 退役／切换另行安排。
