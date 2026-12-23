# T177／EP-02 术语库深化

- 日期：2026-11-29
- 载体：`rules/tbx-profile.json`（项目剖面）；`tools/check_tbx_quality.py`（数据质量校验）；`tools/tests/test_tbx_quality.py`
- 边界：两表仍是术语事实源；TBX 是由两表生成的交换视图，不反向改写；不建第二事实源

## 1 标准对齐

| 标准 | 落点 |
| ---- | ---- |
| ISO 30042:2019（TBX） | 现用 TBX-Core 子集；`conceptEntry`＋`descrip`＋`langSec/termSec` |
| ISO 26162-1/-2/-4:2019 | 库设计／计算机应用／质量管理三维；本剖面按“设计—生成—质量”分工 |
| GB/T 13725-2019 | 术语库建设原则；字段必填与来源可溯 |
| ISO 8000-2:2022／ISO/IEC 25012 | 数据质量维度：完整性、一致性、来源可溯；不设数值 KPI |
| ISO 26162-4 | 库质量管理作为校验判据来源（非认证） |

## 2 字段与质量维度

- 必填：`id`／`term`／`status`／`source`／`date`／`owner`。
- 条件必填：`status=current` 且登记日期 ≥ 2026-12-01 时须有 `definition`（沿用 T172 规则）。
- 质量维度：
  - **完整性**：必填字段非空；
  - **唯一性**：id 唯一；中文主形重复告警（同形不同义须拆条注域）；
  - **一致性**：status ∈ {current, deprecated, candidate}；date 为 `YYYY-MM-DD`；
  - **来源**：source 非空；凭证日期不晚于登记日期（人工核对）；
  - **时效**：current 新登记须有定义。

## 3 抽取研究结论入流程

ACM 2026 术语抽取综述与 SAGE 2025 工具综述的共同结论：抽取质量依赖语料与人工审定，LLM 抽取只产候选。落地为 `candidate → review → register → use → change` 五步；LLM 不得自审（rules/03、T172 硬规则）。

## 4 验证

```text
python tools/check_tbx_quality.py --json
{"count": 10, "errors": [], "ok": true, "profile": "sep-cn-tbx-profile/1", "warnings": []}

python -m unittest tools.tests.test_tbx_quality → 3 tests OK
```

- 样本往返：`tools/term_tbx.py` 的 migrate／parse 仍可往返；本卡只加质量校验，不改生成器。
- 两表仍为事实源；TBX 样本不参与正文校验。
