# sq4 主代理版与切片终版分歧裁定（2026-12-29）

## 背景

sq4 切片在写 church 40 行后停滞约 25 分钟，经三次催办未续；主代理按 ADR-0034 常态接手余 48 行，于 `39bc9629` 提交。此后切片自行恢复并跑完完整 88 行版本（`adjudication-sq4.agent-final.tsv`，作为对照留档，不入账）。

## 两版差异

| 项 | 主代理版（入账） | 切片终版（对照） |
| ---- | ---- | ---- |
| registered | 4（church 4 条） | 8（另加 causal compatibilism／sensational property／non-instrumental value／physical phenomenon） |
| work_line | 4（collins 书名） | 0（并入 reject_trunc） |
| deferred／reject_fragment／reject_trunc | 32／33／5 | 30／25／11 |
| merge_request／person_line | 7／3 | 11／3 |

## 逐条裁定（四条新增登记均不入册）

1. **`causal compatibilism`（因果相容论）——驳回**。回源 `en/c/color.md` 全文检索 **零命中**；切片所引 `color:155` 实为 `relational theories of color`（关系论）语境。池侧本键属组合形误拼（应作 causal theory of color 或 compatibilism 分列），不构成本件术语，维持主代理判 `deferred`。
2. **`sensational property`（感觉性质）——驳回**。源文只有 `sensations of color`（`color:43`）与 Peacocke 的 “experientialist’s version”（`color:344`），无 sensational property 独立词形；属派生描述而非术语，维持 `deferred`。
3. **`non-instrumental value`（非工具性价值）——驳回**。价值论泛称，非本件（consciousness-intentionality）专门术语；按 b5 BRIEF §2.1「`termhood_ok` 且 freq≥5 或 files≥2 者裁定」的字面已过门槛，但术语性不足，维持 `deferred`。
4. **`physical phenomenon`（物理现象）——驳回**。源文为引文断片（`consciousness-intentionality:187`），池侧 `type=quoted` 已明示其为引文而非术语；维持 `reject_fragment`。

## 结论

- 入账维持主代理版：sq4 registered **4**（全部为 church 件，均已写库）、work_line 4、其余如 `slices/b5/sq4/adjudication-sq4.tsv`。
- 切片终版的四条新增登记**不采**，理由如上（三条术语性不足、一条源文零命中）；其 `work_line→reject_trunc` 合并亦不采——collins 件四条确为书名片段（`A Discourse concerning Ridicule`、`A Philosophical Inquiry Concerning Liberty` 等），按 BRIEF §2.7「书名分流」应记 `work_line`。
- 切片终版保留为 `adjudication-sq4.agent-final.tsv`（对照档，不计入任何账）。
- 分歧本身记入本条，供 073-D「切片交件与主代理复核口径」判例积累：**切片放宽入册标准时须经主代理回源复核**，尤其`type=person/quoted` 且仅单语境的组合形。
