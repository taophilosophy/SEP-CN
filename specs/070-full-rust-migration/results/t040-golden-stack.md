# 070 T040：golden 进程内二次解析的栈修复（2026-12-02）

## 现象

`sep golden <case>` 在本轮新增 `compare`／`drift-scan` 等命令后出现
`thread 'main' has overflowed its stack`（exit 127）；`sep <case 对应命令> --json`
直接运行正常，单元测试内 `Cli::try_parse_from` 也正常。

## 根因

golden 回放器按设计在**进程内**以 `Cli::try_parse_from` 二次解析案例的
`sep_command`，再调 `crate::run`。clap 构建命令树的栈需求随命令数增长；
在 `main → run → golden::run → replay → parse_and_run` 的调用深度下，
Windows 主线程默认 1 MB 栈不足，溢出发生在 `try_parse_from` 内
（插桩确认：`parse_and_run` 入口有日志，解析后无日志）。

## 修复

`main` 改为在 16 MB 栈的线程上执行原 `run_main`：

```rust
std::thread::Builder::new()
    .stack_size(16 * 1024 * 1024)
    .spawn(run_main)
    .expect("启动主线程失败")
    .join()
    .unwrap_or_else(|_| StdExitCode::from(1))
```

不改 CLI 解法、不改 golden 的进程内回放语义；所有命令共享更大栈。

## 验证

- `sep --json golden fetch_entry_parse` → passed 1／failed 0，exit 0。
- 临时 selftest 案例（`sep_command: ["selftest"]`）→ passed 1／failed 0。
- `cargo test` → **178 passed／0 failed**＋golden 集成 4 passed。
- `cargo clippy --all-targets -- -D warnings -D unsafe_code` → 0。
- 新增回归单测 `parse_selftest_tokens_does_not_overflow`（clap 解析 `selftest --json`）。
