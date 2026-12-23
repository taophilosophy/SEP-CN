# T097 灾难恢复（TBX 丢失或损坏）

- 日期：2026-12-05
- 责任：仓库所有者（回退决定人）；执行代理按 ADR-0117 操作。
- RTO／RPO（**默认目标，待用户确认**）：RTO ≤ 4 工作小时；RPO＝0（以已推送到 `origin/main` 的提交为恢复点，未推送的在途改动不在保障内）。

## 恢复路径（按优先级）

1. **git 远端**：`git clone` 或 `git fetch origin && git checkout origin/main -- baseline/termbase/ terms.tpl.md persons.tpl.md`。
2. **本地快照**：另一台机器/另一克隆的 `origin/main` 同步副本。
3. **离线备份**：仓库级备份（如外置盘）——现状未设定，登记为缺口，由用户在 TBD-07 采购批次外自行决定。

## 判据与演练步骤

1. 恢复后先 `sep termbase check --kind terms --idempotent`、`--kind persons --idempotent`，两库须通过。
2. 再 `sep termbase render --kind terms --check`、`--kind persons --check`，两 MD 须 `up_to_date`。
3. 演练记录：`results/m7/rollback-drill.txt`（2026-12-05，删 TBX 后由 git 快照恢复，parity 绿）。
4. 演练周期：随每次 release 复跑一次；失败即按 ADR-0117 触发回退。

> 未取得离线备份能力前，RPO 以远端为准；本项不把“未设离线备份”写成已覆盖。
