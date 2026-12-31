# 交换导出记录（模板）

> 用于 TBX／XLIFF／TMX 的导出、校验、回写与 round-trip 记录。规则见 [04-standards/09-exchange-formats.md](../../references/04-standards/09-exchange-formats.md)。执行期间放 `.work/`；含保密内容的导出文件不得入公开仓库。

## 1. 基本信息

| 字段 | 填写 |
| ---- | ---- |
| 项目 | |
| 格式 | TBX／XLIFF／TMX |
| 方言／版本 | 如 TBX-Basic、XLIFF 2.1（ISO 21720:2024）、TMX 1.4b |
| 语言对 | 源语 → 目标语（BCP 47） |
| 输入源 | 术语表／源映射／译文路径 |
| 输入哈希 | SHA-256 |
| 导出文件 | 路径 |
| 输出哈希 | SHA-256 |
| 工具与版本 | |
| 操作者 | |
| 日期 | YYYY-MM-DD |

## 2. 字段映射

| 本方法论字段 | 交换格式字段 | 映射说明 |
| ------------ | ------------ | -------- |
| 概念 ID | TBX `termEntry/@id` | |
| 源词／定译 | TBX `langSec/term` | |
| 状态 | TBX `administrativeStatus` | preferred／admitted／deprecated／forbidden |
| 依据 | TBX `source`／`context` | |
| 翻译单元 ID | XLIFF `unit/@id` | 与源映射一致 |
| 源段／目标段 | XLIFF `source`／`target` | |
| 审校意见 | XLIFF `note`／`its:locQualityIssues` | 七维＋严重度映射 |
| TM 条目 ID | TMX `tuid` | 建议用源段哈希 |
| 审校状态 | TMX `prop` | draft／reviewed／approved |

## 3. Round-trip 校验

| 检查项 | 结果 | 证据 |
| ------ | ---- | ---- |
| 身份：概念 ID／单元 ID 集合一致，无新增／丢失／重复 | pass／fail | |
| 内容：源段与目标段往返后语义一致 | pass／fail | |
| 标记：占位符、脚注、公式、链接计数与位置守恒 | pass／fail | |
| 状态：术语状态与审校状态合法；`preferred` 未被降级或误升 | pass／fail | |
| 幂等：同一输入二次导出哈希一致（或仅时间戳差异且已登记） | pass／fail | |
| 记录：格式、方言、版本、工具、输入哈希、输出哈希、校验结果、操作者、日期齐全 | pass／fail | |

六项校验与 [04-standards/09-exchange-formats.md](../../references/04-standards/09-exchange-formats.md) §6 一一对应；任一项失败即阻断，修复后重跑。校验脚本只读、离线；写回须经用户批准。

## 4. 回写记录（如适用）

| 字段 | 填写 |
| ---- | ---- |
| 回写来源 | 审校者／CAT 工具 |
| 回写范围 | 单元 ID 范围 |
| 回写前哈希 | |
| 回写后哈希 | |
| 重跑检查 | 术语／结构／Markdown／评分 |
| 结论 | pass／fail |

## 5. 结论

```text
结论：pass／conditional／fail
未决项：<...>
复核人：<姓名>
日期：<YYYY-MM-DD>
```
