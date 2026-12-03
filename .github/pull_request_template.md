## 变更

<!-- 说明改了什么、为什么改；关联任务号或 ADR。 -->

## 影响面

- [ ] 译文／体例
- [ ] Rust 工具或门禁
- [ ] CI／发布
- [ ] 文档／治理
- [ ] 依赖／供应链

## 证据

- [ ] `python tools/check_all.py`（或相关 `sep check <gate>`）
- [ ] `cargo test --locked`
- [ ] `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`
- [ ] `cargo deny check`
- [ ] `sep golden --all`（涉及 `sep` 行为时）
- [ ] 涉及标准时：`sep check standards` 与 `sep check standards-table --check`

## 约束确认

- [ ] 未手改 `html/`；`en/` 与原始钉一致（如涉及源侧）
- [ ] 未写“未核证即符合某标准”
- [ ] 破坏性动作已先干跑并留证据
