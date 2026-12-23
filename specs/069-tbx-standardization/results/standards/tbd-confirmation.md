# TBD-01—TBD-08 状态确认（T083）

- 日期：2026-12-05
- 依据：069 spec §11 rev 8“八项全部定案”；2026-12-04 用户裁定（DC-1／DC-2／DC-3 等）与该表一致。

| ID | 状态 | 生效裁定 | 落点 |
| ---- | ---- | ---- | ---- |
| TBD-01 | 定案（默认假设确认） | DCT canonical，DCA 确定性投影；`termbase export --style dca` | T087（代码待做） |
| TBD-02 | 定案 | 人名 TBX 为正式项目 profile 并版本化 | 机器侧 profile 已存在；`tbx-person-profile.md` 见 T088 |
| TBD-03 | 定案 | `section`／`order` 入 TBX；折叠键不入库；`sortProfile=v1` | `tbx.rs` 头已写 |
| TBD-04 | 定案 | 废弃五库，Rust 直接比对＋Merkle | T099／T102 |
| TBD-05 | 定案 | 不设手改逃生口；`repair`／`rebuild` | T089（代码待做） |
| TBD-06 | 定案 | CI 跑三件样本（G10／G11／G13） | T047 已接线 |
| TBD-07 | 定案（设计层）；动作待用户 | 采购标准正文，先中文后 ISO | T092 清单已出；**下单动作仍待用户** |
| TBD-08 | 定案 | 单独立 ADR 固定指纹算法（SHA-256＋长度前缀编码＋字段序）、Merkle 规则、`sortProfile v1` 与 profile 版本策略 | **已落 ADR-0129**（2026-12-19，accepted；原拟 0128，因 0128 已由 2026-12-19 并行整改占用，按编号顺延；`rules/adr/0129-术语指纹算法与profile版本规则.md`） |

结论：设计层 8／8 无待裁；唯一外部动作是 TBD-07 采购下单与 CI 分钟预算上限（用户动作）。本项不再向用户逐项询问。

> 2026-12-19 复核整改注记：TBD-08 的 ADR 已落盘并登记索引；编号说明见 ADR-0129 首段与 `specs/073-residual-consolidation/results/b-group-audit-2026-12-19.md`。历史记录中“待 B4 代码项一并出 ADR”已由本次整改闭合。
