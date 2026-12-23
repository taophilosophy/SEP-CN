# T176／EP-01 标准状态监测表

- 日期：2026-11-29
- 载体：`rules/standard-monitor.json`（6 项）；校验器 `tools/check_standard_monitor.py`；单测 `tools/tests/test_standard_monitor.py`
- 口径：只登记“在研／将变”标准；身份、版本与采纳状态仍以 `rules/standards.json` 为准；触发即建 A064/EP 记录并重评，不在本表直接改判据

## 监测项

| id | 标准 | 现状态 | 观察对象 | 触发 | 动作 | 责任人 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| M01 | ISO 17100 | 2015＋Amd1 现行 | Ed.2（AWI 20.00） | 40.60／50.00／60.60 或发布 | 重评 rules/04 笔译工序与角色 | 标准线 |
| M02 | ISO 18587 | 2017（90.92 修订中） | ISO/DIS 18587（non-human output） | DIS 阶段跃迁或发布（投票 2026-11-27 截止） | 重评 full PE 判据与混合场景边界 | 标准线 |
| M03 | ISO/IEC 25058 | TS 25058:2024（90.92） | AWI 25058 | 阶段跃迁或发布 | 重评 AI 质量度量来源 | AI 治理线 |
| M04 | ISO 999 | 1996 现行 | ISO/FDIS 999（50.00） | 60.60 或发布 | 重评索引／译名对照（低优先） | 出版线 |
| M05 | ISO 8000-2 | 2022 现行 | ISO/PRF 8000-2（50.00） | 60.60 或发布 | 重评 TBX 数据质量维度 | 术语线 |
| M06 | ISO 15489-1 | 2016（90.92） | 修订版 | 60.60 或发布 | 重评留存／归档判据 | 记录线 |

## 触发纪律

1. **18587 优先**：DIS 投票已截止，任一阶段跃迁（40.60／50.00／60.60）即触发 M02；发布前仍以 2017 版为锚。
2. 触发动作只做“重评”，不自动改判据；改判据须走 ADR 与 `rules/standards.json` 登记。
3. 每条监测项的证据位为 ISO 官方页；行业博客只作趋势参考，不写入 `rules/standards.json`。
4. 校验：`python tools/check_standard_monitor.py` 全绿；缺 trigger／owner／evidence 即红。

## 验证

```text
python tools/check_standard_monitor.py --json → {"issues": [], "ok": true}
python -m unittest tools.tests.test_standard_monitor → 2 tests OK
```
