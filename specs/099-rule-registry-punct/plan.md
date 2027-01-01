# specs/099 计划

1. 对照 `specs/060` `q6-punct.md` 的 `P-xx` 定义与 `punct.rs` 全部 15 个 `add()` 调用点及 `P-7` 字面量，确定逐发射点映射或不映射理由。
2. 为 `Issue` 加 `#[serde(skip)] registry_id` 并让 `add()` 接收映射参数；在 `run` 构造 stdout `payload` 阶段向 `samples` 注入 `registry_rule` 并附 `registry`，保持 `Manifest` 与 `--out` 完全不变。
3. 补单测（映射目标存在性、`Issue` 序列化无内部键、`--out` 无 `registry_rule`、运行 `data` 样本带映射 ID）。
4. 跑三主样本前后剥离深度比对；与 specs/097 正文整改一并核验重录 `punct_audit` 黄金并回填证据。
