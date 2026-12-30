# 090 实施计划

## 阶段

1. **基线**：在隔离工作树（`audit090` 分支，基点 `origin/main`＝`7754b39c`）构建 release 二进制，复算 `sep check --all` 与 `sep golden --all`，记录工具链。
2. **审计**：四切片逐文件阅读 Rust／CI；Node 脚本清点 87 个 specs 目录（5,472 文件）并扫描 1,579 份 Markdown；089 台账逐条复核；问题入 `results/audit-2026-12-31.md` 台账。
3. **整改**：按 `spec.md` §2 的 W1–W5 包实施，先清理／缓存单源与 CI，再门禁与写入 fail-closed，最后六个 >2000 行模块拆分与可见性收窄。
4. **回归**：`cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo test --locked`、`cargo build --release --locked`、`sep check --all`、`sep golden --all`；工作流 YAML 解析；`cargo deny --locked`。
5. **交付**：审查 diff，按路径提交到 `origin/main`（fast-forward），核对远端 CI 各工作流结论，回填 `tasks.md` 与 `results/implementation-log.md`。

## 风险与回退

- 拆分为纯模块重排，不改函数逻辑；若编译／测试异常可按提交回退到单文件版本（备份与 git 历史保留）。
- 门禁收紧先评估存量数据：本轮新增 fail-closed 判据均在真库数据上实跑确认无存量违例；`term-concepts` 非法日期判据仅对缺失／非法日期的新登记行生效。
- 并发会话 WIP 文件未触碰；推送前 `fetch` 核对远端，仅 fast-forward 推送，不 force。
