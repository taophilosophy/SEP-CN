# T038 mech_audit 迁移与收尾（2026-12-03）

- 任务：070 T038「生成器／运维」中的 `mech_audit`；P1 收尾（含 `compare` 的 `matching_blocks` 重构）
- 结论：`sep mech-audit` 落地，四件真实词条与 Python 原器**逐字节全等**；13 项 Rust 单测、11 项 Python 原器单测全绿；未删 Python（待 T041）

## 1 改动

| 文件 | 改动 |
| ---- | ---- |
| `sep-core/src/mech_audit.rs` | 新增 `sep mech-audit`：`-U0` diff 配对、去标点分类、`cur_lineno` 定位、JSON 写出；13 单测 |
| `sep-core/src/compare.rs` | `matching_blocks` 参数化 `autojunk`；新增 `matching_blocks_autojunk`／`opcodes_autojunk`，原 `opcodes`（autojunk=False）不变 |
| `sep-core/src/main.rs` | 注册 `MechAudit` 子命令与模块 |
| `tools/mech_audit.py` | 两处修正：① 路径优先 `zh/`（见 §2）；② 输出显式 LF |
| `results/tool-inventory.json` | `mech_audit`→ported（batch T038）；`compare`→ported（原漏记）；计数 58／7／36／11 |

## 2 迁移中发现并修正的原器回归

1. **误审 `en/`**：2026-11-27 S16 互换后，`git ls-files '**/<slug>.md'` 先返回 `en/<letter>/<slug>.md`；原器取首行，实际审英文镜像（仅初始提交），所有词条恒为 0 候选。Python 与 Rust 均改为**优先 `zh/`**；无 `zh/` 时回退首行。
2. **CRLF**：Python 在 Windows 默认文本模式写 `\r\n`，与仓内 UTF-8/LF 口径及 Rust 版不一致；显式 `newline="\n"`。
3. **autojunk 口径**：Python `SequenceMatcher(None, a, b)` 默认 `autojunk=True`（b 长 ≥200 时 popular 元素不作锚点）；`compare.py` 用 `autojunk=False`。Rust 复用同一 `matching_blocks` 会偏离，故参数化并仅在 `mech_audit` 用 True。单测 `autojunk_filters_popular_elements` 固定该差异。

以上均属修正原器缺陷／对齐 Python 默认，不改变分类语义；`tools/mech_audit.py` 的两处修正已在源码注释标明日期与原因。

## 3 逐字节 parity

命令：

```
python tools/mech_audit.py action logic-preference digital-art newton-principia --out state/mech-parity-py.json
sep mech-audit action logic-preference digital-art newton-principia --out state/mech-parity-rs.json
cmp state/mech-parity-py.json state/mech-parity-rs.json
```

| 词条 | pure | conn | susp |
| ---- | ----: | ----: | ----: |
| action | 6 | 86 | 8 |
| logic-preference | 1 | 24 | 6 |
| digital-art | 3 | 20 | 0 |
| newton-principia | 6 | 29 | 3 |
| **合计** | **16** | **159** | **17** |

结果：**BYTE-EQUAL**（192 条 spot，含 `old`／`new` 全文、`why`、`cur_lineno`、`cur_line`、字段顺序与缩进）。

补充口径：
- `action --marker —` → BYTE-EQUAL；
- `logic-preference --since 2026-11-20` → BYTE-EQUAL；
- 未知 slug：两版均退出 0、写 `[]`，BYTE-EQUAL；
- 无 slug：两版均退出 2。

## 4 测试与门禁

| 检查 | 结果 |
| ---- | ---- |
| `cargo test --locked` | **208 passed＋4 golden passed，0 failed** |
| `cargo test mech_audit` | 13 passed |
| `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` | PASS |
| `cargo deny check` | advisories／bans／licenses／sources 全 ok |
| `python -m unittest tools.tests.test_mech_audit` | 11 passed |

Rust 单测覆盖：分类三档（pure／conn／susp／none／空串）、diff 配对（hunk／文件头）、`zh/` 优先、autojunk、无 slug 退出码、临时 git 仓库端到端（初始＋标点提交→1 条 pure，`cur_lineno=[1]`，`path=zh/a/demo.md`）。

## 5 未做与后续

- **未删** `tools/mech_audit.py` 与 `tools/tests/test_mech_audit.py`；按 T041 逐批删除。
- **原器 `ins`／`del` 口径缺陷（保留同构，未修）**：`classify` 的 `ins` 取 `a[i1:i2]`（insert 时 i1==i2，恒空），`del` 仅取 delete 段的 `b[j1:j2]`；故 `why` 的 `ins=` 恒为空，`conn` 的“增删 ≤4 字”实际只约束删除段。修正会改变分类口径并需重跑全量候选，须另立任务，不与迁移混做。
- `sep check --all` 仍未覆盖 mech-audit（非门禁项，不属 T055）。
- `tool-inventory.md`（2026-12-01 生成）未重生成，统计仍为旧值；以 `tool-inventory.json` 为准（tasks.md T030 明示）。
- 工作树另留 T038 其余项：`bench_check_all`／`campaign`／`mandatory_backfill`／`sync_guard`。
