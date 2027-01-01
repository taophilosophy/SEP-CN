# specs/098 计划

1. 复核 `style.rs` 全部 9 个本地规则与 13 个 `Issue` 发射点，对照 v3.4.0 登记册 78 条逐一确定精确映射或留白理由。
2. 在 `Issue` 加 `#[serde(skip)]` 内部映射字段并在 `run` 信封组装处注入 `registry_rule` 与 `registry`；`prose.rs` 补齐 3 条跨表并更新旧测试断言。
3. 补跨表目标真实性单测与“计数/退出码/本地字段不变”单测，跑 fmt、clippy、test。
4. 跑三主样本＋非空样本试金石做前后剥离深度比对；核验并重录 `check_style` 黄金；同步 `tools.md`、`CHANGELOG.md` 与 ADR-0165。
