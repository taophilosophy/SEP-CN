# 070 T034：journal_migrate 迁 Rust（2026-12-02）

- 范围：`tools/journal_migrate.py` → `sep journal migrate [--go] [--report PATH]`。
- 实现：`sep-core/src/journal_migrate.rs`；一次性历史迁移，日常链路不使用。
- 安全差异：Python 默认写盘；Rust **默认干跑**，只有 `--go` 才清空并重写 `journal/**/*.ndjson`（保留 README.md）。

## 1 干跑对拍

```text
python tools/journal_migrate.py --dry-run --json <tmp>/jmig_py.json
sep --json --root . journal migrate --report <tmp>/jmig_rs.json
```

| 字段 | Python | Rust | 相等 |
| ---- | ----: | ----: | ---- |
| tasks | 1873 | 1873 | 是 |
| events | 3747 | 3747 | 是 |
| done | 11 | 11 | 是 |
| synthetic | 1873 | 1873 | 是 |
| done_slugs | 11 | 11 | 是（排序后逐项） |
| synthetic_slugs | 1873 | 1873 | 是（排序后逐项） |
| 退出码 | 1 | 1 | 是 |

退出码 1 的原因：W1 历史判据（事件 ≥4993、done ≥385、synthetic ≥766）在当前库不满足。当前 `tasks.steps` 已在 ADR-0081/0082 置空，journal 才是历史事实，本工具只对旧检出有意义。

## 2 边界

- 未在真实仓库执行 `--go`：会重写 1873 个 journal 文件。
- 临时夹具验证：`--go` 删除旧 `.ndjson`、保留 `README.md`、按 slug 字母目录写新事件；干跑不动任何 journal 文件。

## 3 单元测试

`cargo test journal_migrate` → **5 passed／0 failed**：step 映射（pass／revert-state／reopen／clear 跳过）、lock＋synthetic 派生、pass 不产 synthetic、干跑不动 journal、`--go` 重写且保留 README。

## 4 余项（T034）

`compare`／`detect_updates`／`task_ops`／`repair_loop`／`migrate_exec`。
