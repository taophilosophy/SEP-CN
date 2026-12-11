# A2.5b（1.3 lint 门）增量报告（2026-12-12）

- 任务：073-A2.5b（1.3 lint 门）首增量；用户 2026-12-11 批准多子代理（只读探查），本报告为主代理落码结果。
- 状态：**部分完成**。`compare`／`detect-updates`／`task reopen --upstream-sync` 已接共享 `en_lint`，默认只报告不改退出码；三条命令的端到端红绿用例与硬红开关留下一增量。

## 1 本增量改动

| 命令 | 受影响件取法 | 数据字段 | 退出码 |
| ---- | ---- | ---- | ---- |
| `sep compare <slug>... [--html P]` | 逐 slug 比较，`rc==1`（有变更）的 slug 收集后查现盘 `en/<letter>/<slug>.md`＋`<slug>.*.md` | `data.en_gate` | 不变（有变更仍 1） |
| `sep detect-updates` | `queue[].slug` 中本地有 en 件的复检 | `data.en_gate` | 不变（0） |
| `sep task reopen <slug> --upstream-sync` | 仅上游同步分支复检该 slug 的 en 件 | 返回对象上的 `en_gate` | 不变（0／1／2／3） |

- 共享 `checks::en_lint::lint_slugs(root, slugs, strict)`：扫 `en/<letter>/` 实际目录（不按首字符猜），汇总主件＋补充件；无件返回 `status: skipped`，避免“无对象”假绿。
- `en_gate` 形状：`{status: pass|fail|skipped, files, issues[], missing[], anchors_unverified, strict, pass}`。
- 默认不致红（仓规：告警不改退出码）；硬红留 `--en-lint-gate` 开关（未做）。
- 单测：`lint_slugs` 主件＋补充件（`files=2`、MD004 命中、`status=fail`）与无件 `skipped` 两例；`cargo test --locked --lib` 479 passed。

## 2 关键事实（子代理探查＋复核）

1. **三条命令都不写 `en/`**：任务书“触发 en 变更后跑 lint”的前提在代码里不成立；1.3 门必须自定义“受影响件”。本增量取“现盘 en 件”，真正写后校验由 1.1／1.2 的 `entry_slug` 内联承担。
2. **compare 的 1 已被“有变更”占用**：硬红不能再用 1，建议 compare 用 3（Precondition 档）、detect-updates 用 1、reopen 用 3；待开关实现时定。
3. **`reopen` 普通质量返工与 en 无关**（ADR-0051 R1）：仅 `--upstream-sync`（R2/R3）对应 en 变更，故只在分支内复检。
4. **ADR-0122 旧底数过期**：262 处／132 slug → 现 30 处／19 目标（`results/a2-5b-known-missing.tsv`）。
5. **环境陷阱**：本机 shell `grep` 是 ugrep 包装，2,421 个文件参数会 “Argument list too long” 返回空；验收脚本用 Python 或 `command grep`。

## 3 未做（下一增量）

- 三条命令各一个可红可绿 e2e（临时树：compare 用改一段的 `--html` 夹具；detect-updates 用 `--new-html`＋`--feed`；reopen 复用 `task.rs:1236` 的 setup）。
- `--en-lint-gate` 硬红开关与退出码映射（compare 3／detect-updates 1／reopen 3）。
- 缺失目标“新缺失才红”的已知基线加载（现只报告）。
- MD060 与跨页锚点解析（与 A2.3b 共用）。
- golden 案例（MD004／MD022／MD049／MD060、相对／绝对／归档链接）。

## 4 证据

- `cargo test --locked --lib`：479 passed（`en_lint` 10 例）。
- `clippy -D warnings -D unsafe_code`：0；`fmt --check`：0。
- `results/a2-5b-known-missing.tsv`：30 处／19 目标。
