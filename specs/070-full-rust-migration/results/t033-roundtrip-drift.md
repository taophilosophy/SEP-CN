# T033 `roundtrip_drift` 迁移证据（2026-12-02）

- 范围：`tools/roundtrip_drift.py` → `sep check roundtrip-drift`
- 结论：无变动样例的 JSON 与 Markdown 报告与 Python 逐字节／逐字段全等。

## 对照

输入（同一文件作 fresh／baseline，页面扫描亦同）：

- `specs/053-en-template-audit/results/assembly-scan-all.json`
- `specs/053-en-template-audit/results/page-scan-all.json`
- `--fidelity 0`

| 项 | Rust | Python |
| ---- | ----: | ----: |
| changed | false | false |
| assembly | ok 1873／fail 0／skip 0 | 同 |
| page | rule_pool 1873／bad 0 | 同 |
| JSON 报告 | 与 Python 相等 | — |
| Markdown 报告 | 629 B，逐字节全等 | 629 B |

## 说明

- Python 的 `--json` 与 `sep` 全局 `--json` 冲突，Rust CLI 用 `--json-out`；Markdown 仍为 `--md`。
- 支持 `--divergence`／`--fidelity`／`--page`／`--page-baseline`／`--quiet`；`GITHUB_OUTPUT` 追加 `changed=…`。

## 检查

- `cargo test`：123 passed（单元）＋4 passed（golden）。
- `cargo clippy --all-targets -- -D warnings -D unsafe_code`：通过。
