# 070 T034：compare 迁 Rust（2026-12-02）

- 范围：`tools/compare.py` → `sep compare <slug>... [--html PATH]`。
- 实现：`sep-core/src/compare.rs`；含 `difflib.SequenceMatcher(None, a, b, autojunk=False)` 的匹配块／opcodes 等价移植。

## 1 端到端对拍

样本：`slug=action`，以 `html/action/index.html` 为底、在首段追加一句 `Extra upstream sentence for compare parity.`，存 `script/tmp/action_modified.html`；两侧均用 `--html` 跳过抓取。

| 字段 | Python | Rust | 相等 |
| ---- | ---- | ---- | ---- |
| slug | action | action | 是 |
| changed | true | true | 是 |
| sections_changed | 1 | 1 | 是 |
| changes 数组 | 2 条（intro removed＋added） | 同 | **逐项全等** |
| changes_file | specs/001-sep-sync-pipeline/compare/action.json | 同 | 是 |
| new_snapshot | `script\tmp\action_modified.html` | `script/tmp/action_modified.html` | 仅分隔符不同（Rust 统一 `/`） |
| 退出码 | 1 | 1 | 是 |

`zh_doc`／`zh_section`／`zh_line` 映射逐条一致（本样本两节均“节未找到”，因为导言不对应 `##` 标题）。对拍后已删除 `compare/action.json` 与临时快照。

## 2 口径

- 节解析：`BEGIN/END ARTICLE HTML` 切片、`h2 > a[id]` 锚与标题、首 h2 前导言伪节、`<p>` 段落＋表格/列表整块。
- 快速无变更：新快照 SHA-256 与 `files[kind=main].sha256` 相等即返回 `changed:false`。
- 原始基准：本地 `html/<slug>/index.html` 与钉一致则直接用；否则经分歧账 `base_commit` 回 `git show`；无登记即报错（ADR-0045）。
- 变更映射：`## 标题` 归一后互相包含匹配；存根（非空行 ≤10）与“节未找到”两档文案照 Python。
- 写回：有变更时写 `specs/001-sep-sync-pipeline/compare/<slug>.json`（indent 1＋末换行），并回填 `changes_file`。

## 3 单元测试

`cargo test compare` → **4 passed／0 failed**：替换／插入／删除 opcodes、导言＋两节解析、added/removed/moved/modified、中文节定位与无 zh_doc 文案。

## 4 余项（T034）

`task_ops` 一件；其验收为 `task_plan` 决策逐条一致＋二次序列化字节一致、journal 只追加。
