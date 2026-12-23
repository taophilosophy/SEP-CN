# 070-5 T040 Rust 黄金回放器（2026-12-02）

- 任务：T040 测试支撑的前半段——把 `tools/golden` 的 31 件契约案例接到 Rust 回放器；`tools/tests` 全量迁移仍待 070-3 端口。
- 实现：`sep-core/src/golden.rs`＋`sep golden` 子命令；`sep-core/tests/golden.rs` 集成测试。
- 机器契约：各案例 `meta.json` 的 `sep_command`（`sep` argv，不含 `--json`）；缺项即“未映射”，`--check-map` 报红。
- 比对：进程内走与 CLI 相同的 clap 解析和 `run` 调度；比对 `envelope.data` 与 `envelope.exit_code`，剔除 `dynamic_fields`；stderr 不比对（理由见 `golden-map.md` §2）。

## 1 实现要点

| 项 | 落点 |
| ---- | ---- |
| CLI 子命令 | `sep golden [<case>] [--all] [--list] [--check-map]` |
| 案例发现 | `tools/golden/cases/*/meta.json`，按名排序 |
| 映射校验 | `sep golden --check-map`：缺 `sep_command` 或 meta 不可读即 exit 1 |
| 回放 | `Cli::try_parse_from(["sep", ...sep_command, "--json"])` → `crate::run` |
| 比对 | canonical-json 深度比较；`dynamic_fields`（含 `a[].b`）双侧剔除；浮点按 `float_tolerance` |
| 拒绝项 | `sep_command` 含 `--json`／`--root`、递归 `golden`、非 `canonical-json` 模式、带 `env`，均显式失败 |
| 超时 | 事后判定（超过 meta `timeout` 即红）；进程内不能中断，已在 `golden-map.md` 登记 |

## 2 实跑

```text
cargo test                                    → 66 passed（含 golden 单元测试 8 件）
cargo test --test golden                      → 4 passed
sep golden --check-map --json                 → cases 31 / mapped 31 / unmapped []
sep golden --all --json                       → cases 31 / passed 31 / failed 0（debug 约 90 s）
```

单案例冒烟（冻结输入，进集成测试）：

```text
sep golden fetch_entry_parse --json           → passed 1 / failed 0
```

## 3 首轮回放暴露并处置的两处差异

| 案例 | 差异 | 处置 |
| ---- | ---- | ---- |
| `check_stages` | 43 处 `results[].detail` 文案不同（Python repr 单引号／`无` 占位 vs Rust 点号细节） | 按 064 T060 口径登记 `results.[].detail` 为动态字段；`code／name／ok` 与计数仍逐项比对 |
| `check_catalog` | `gates[1].detail` 前缀与路径分隔符不同 | 按 064 T061 口径登记 `gates[].detail` 为动态字段；`ok` 与数值／列表仍逐项比对 |

两处均非新差异：064 迁移报告已明确“detail 文本不逐字对齐”，Golden 元数据此前未登记。本轮把口径落到 `meta.json` 的 `dynamic_fields`，回放由 29/31 转 31/31。

## 4 未完成（仍属 T040）

1. `tools/tests` 81 件 Python 测试的 Rust 等价层：依赖 070-3 的 T031–T039 端口；`test-inventory.md` 已逐件标注 keep／候选。
2. `python -m unittest` 仍是 `check_all` 第 25 项门禁；待对应 Rust 测试齐备后按批撤换。
3. 全量 31 例回放未进每次 `cargo test`：案例期望绑定当前仓库内容（条目计数、术语统计等），内容演进后需按录制纪律重录；作为 T060 显式门运行。
