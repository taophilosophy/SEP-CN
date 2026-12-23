# T173 评估者资格与校准模板（CP-S14-23）

- 日期：2026-11-28；**rev 2026-12-01（ADR-0103 单评默认）**
- 依据：ISO 5060:2024 §4；`rules/evaluator-registry.json`；`rules/qa-scorecard.json`
- 状态：**单评模板；双评可选；阈值待数据后设定（threshold_status=pending_data）**

## 1 资格表

| 角色 | 必填能力 | 独立性 | 校准 |
| ---- | ---- | ---- | ---- |
| evaluator | qualification／experience／domain／training | 不强制与译者分离；同人同源须披露（ADR-0103） | 单评；双评可选 |
| arbiter | 同上 | 可选；仅在采用双评且不一致时介入 | 可选 |

个人资格记录沿用 `tasks/<letter>/<slug>.json` 的 `competences[actor]`（T171），四项缺一不可。

## 2 单评记录字段

| 字段 | 说明 |
| ---- | ---- |
| slug | 被评词条 |
| scorecard_version | `rules/qa-scorecard.json` 的 version |
| evaluator | 评估者 actor |
| method | `single`；若采用双评写 `double` |
| sample | 抽样方案与段数／字数 |
| scores | 按同一评分卡逐项计分 |
| limitations | 单评局限、同源披露、未校准项 |
| disclosure | 是否同人／同源、是否与翻译或审校为同一 actor |
| conclusion | 采信分数与理由 |
| date | 评审计分日期 |
| arbiter | 可选；双评不一致时的第三人，无则填 `—` |

## 3 校准程序

1. 默认由一位评估者按评分卡评同一抽样；不强制第二人。
2. **必须**在 `limitations` 与 `disclosure` 记录单评事实、同源关系与样本范围；不得表述为“独立双评”或“统计一致性”。
3. 阈值（PT／APP）须由利益相关方或用户设定；未设定前记 `threshold_status=pending_data`，不得宣称“校准通过”。
4. 双评是可选增强：采用时两位评估者不互看结果，计算一致率；不一致交第三人仲裁。
5. 评估者不得评自己参与翻译的件；同人参与审校时须在 disclosure 如实记录。

## 4 记录位置

实际记录入 `results/qa/<slug>-<date>.json`（与评分卡证据同址）；本文件只定模板，不伪造校准数据。
