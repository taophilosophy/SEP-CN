# 090 任务清单

| ID | 任务 | 状态 | 证据/落点 |
| --- | --- | --- | --- |
| T01 | 方向确认与用户裁定 D1–D10 | 完成 | `spec.md` §0.5 |
| T02 | 隔离工作树与基线复算（build／check --all／golden） | 完成 | `results/implementation-log.md` |
| T03 | Rust 核心／检查器／术语·转换·抓取／CI 四切片只读审计 | 完成 | `results/audit-2026-12-31.md` §1 |
| T04 | 文档与全量 specs 扫描（1,579 md＋89 目录清点） | 完成 | 同上 §2 |
| T05 | 089 台账 64 条复核 | 完成 | 同上 §3 |
| T06 | W1 清理／缓存策略落地与单测 | 完成 | `rules/clean-policy.json`、`clean.rs`、`junk.rs` |
| T07 | W2 CI／构建／发布／格式工作流整改 | 完成 | `.github/workflows/*`、`Cargo.toml` |
| T08 | W3 门禁与写入 fail-closed 整改 | 完成 | 台账状态“已修”条目 |
| T09 | W4 规则／ADR／根文档修订 | 完成 | ADR-0147、`rules/05/*`、`CHANGELOG.md` 等 |
| T10 | W5 >2000 行模块拆分与 `pub(crate)` 收窄 | 完成 | 6 个模块拆为目录；`results/implementation-log.md` §2 |
| T11 | 回归（fmt／clippy／test／build／golden／check --all） | 完成 | `results/implementation-log.md` §3（test 全过、31/31 门、49/49 黄金） |
| T12 | 提交、推送、远端 CI 验证 | 完成 | `a3489400`／`8e9e4652`／`499c121f` 已推；CI 六项全绿见 `results/implementation-log.md` §4 |
| T13 | 第一批残余收口（SEP-012／037／004／051／054／055，ADR-0161） | 完成 | `fb724ff8`／`ab3979af`／`abc23b58` 已推；`results/implementation-log.md` §8、`results/audit-2026-12-31.md` §5 |
