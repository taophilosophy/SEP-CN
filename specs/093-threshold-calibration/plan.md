# 093 实施计划

| 批次 | 内容 | 验收 |
| ---- | ---- | ---- |
| B1 | 立卡 `specs/093-threshold-calibration/`（spec／plan／tasks）并索引 | `sep specs index --check` 通过；`sep check doc-shape`／`doc-size` 通过 |
| B2 | 只读获取 LCMC 字符版（独立临时目录，不入库），解析 15 类 500 篇；读取 SEP-CN 11 篇完整译文 | 语料计数与路径入库 `results/calibration-2027-01-01.json` |
| B3 | 计算破折号（两口径）、`一个`、AI 词表 40 条分组命中与分位数，写结果与建议 | `results/calibration-2027-01-01.md`；三项建议均标明“未生效，待用户裁定” |
| B4 | 提交推送并核对三仓状态 | 仅提交本规格文件；三仓 clean 0/0 |

## 边界与依赖

* 不改 `rule-registry.json`、`ai-flavor-zh.tsv`、`check_output.py`、`rules/02-style.md`。
* LCMC 仅作研究统计，不把语料正文或抓取脚本入库；宿主 `sep check python-zero` 保持零 Python 新增。
* 校准结果供用户裁定；若批准阈值，另立变更并同步翻译方法论五处副本与版本。

## 回退

* 整批 `git revert` 本规格目录即可；不影响既有门禁与资产。
