# T182／EP-07 AI 治理增强

- 日期：2026-11-29
- 载体：`rules/ai-governance.json` 增 `framework_2025` 块（不影响既有 risk_register／regression）
- 依据：ISO/IEC 42005:2025、5338:2023／5339:2024、TS 25058:2024＋AWI 25058、42006:2025

## 1 影响评估三阶段（42005）

| 阶段 | 时点 | 记录 | 责任人 |
| ---- | ---- | ---- | ---- |
| 规划 | 新模型／新数据类别／提示重大变更前 | `results/ai-impact/<date>.md` | ai-steward |
| 部署前 | 进入 tr-02 或切换模型前 | 同上（补风险、缓解、残余风险） | ai-steward |
| 部署后 | 首次批量或模型变更后 | 同上（补回归结果与事件） | ai-steward |

与既有 `impact_assessment` 合并使用，不另立第二本账。

## 2 生命周期位（5338／5339）

`baseline/model-registry.json#lifecycle` 按六位补记：数据／模型开发／部署／持续学习／更新／退役。退役模型保留 id 与日期，不复用。

## 3 度量来源（25058）

- 现行为 ISO/IEC TS 25058:2024（90.92 修订中）；AWI 25058 在研（监测 M03）。
- 只作“度量来源候选”；阈值仍须先测基线再定，禁止预设 KPI（T174 既有纪律）。

## 4 生态事实（42006）

ISO/IEC 42006:2025 是 AIMS 审核／认证机构要求；本项目**不申请认证、不承诺认证**，只登记生态事实，避免对外表述失实。

## 5 验证

```text
python -c "json.load(open('rules/ai-governance.json'))" → ok
python tools/check_governance.py → ok: true
```

- 风险登记、模型变更回归、供应商条款、事件处理四节未改；新增块只补 42005／5338／25058／42006 的落点。
