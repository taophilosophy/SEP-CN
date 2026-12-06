# markdownlint 3 件试金石（2026-12-06）

- 依据：ADR-0121（Markdown lint 中英共用规则面与 1.1／1.2／1.3 集成）
- 批准范围：用户 2026-12-06 只批 3 件试金石；**未写任何 `en/` 文件**，全部在临时副本上验证
- 原型：`normalize_proto.py`（临时，仅验证算法；待端口到 `sep-core` 转换器）
- 配置：`mdlint-strict-full.jsonc`，与根 `.markdownlint-cli2.jsonc` 同规则面；`MD026` 等已按用户裁定关闭的规则在正式配置中不计

## 1 选件与覆盖

| # | 文件 | 选它的理由 |
| ---: | ---- | ---- |
| 1 | `en/l/logic-dialogical.md` | 1,504 条，表格为主（MD060 1,423）；覆盖 MD004／MD022／MD058 |
| 2 | `en/n/nonwellfounded-set-theory.md` | 527 条，嵌套 HTML 表＋MD049／MD028；覆盖特殊表格与强调 |
| 3 | `en/a/aristotle-commentators.md` | 字面尖括号（`<the Academy>`、`<Aristotle>`）与转义样本 |

## 2 结果（Rust `sep convert entry --normalize`，默认关闭）

| 文件 | 归一前 | 归一后 | 残余 |
| ---- | ----: | ----: | ---- |
| `l/logic-dialogical.md` | 1,504 | 717 | MD060 705（空表头／colspan 特殊表格）、MD058 12 |
| `n/nonwellfounded-set-theory.md` | 527 | 107 | MD060 71（特殊表格）、MD049 36（字面下划线／下标） |
| `a/aristotle-commentators.md` | 18 | 2 | MD060 2（特殊表格） |

说明：Python 原型曾把空表头单元格按 1 dash 硬凑，得到 `logic-dialogical` 110 条；Rust 端口选择**不硬凑空表头**，因为表头宽度 0 与“分隔行至少一个 dash”不可同时满足，硬凑只是把错误推给下一列。空表头／colspan／嵌套 HTML 应走特殊表格 HTML 分支（MD033 关闭允许），不作为普通 pipe 表强求 MD060。

## 3 关键事实

1. **MD060 宽度算法**：官方 `lib/md060.mjs` 用 `string-width` 对**原始行前缀**计量，不是剥离 Markdown 后的渲染宽度；强调标记（`*`）、数学 `$`、反斜杠都计入。对齐分隔行时须按原始单元格宽度算 dash 数；正文行只需 compact（单元格两侧恰一个空格，空单元格 `| |`）。
2. **普通表格可全绿**：`logic-dialogical` 的普通 pipe 表在按原始宽度重算分隔行并 compact 后，MD060 大量消解；残余集中在空表头／colspan／嵌套 HTML。
3. **空表头无法满足 `aligned_delimiter`**：表头单元格宽度 0，而分隔行至少需一个 dash，管道不可能与表头对齐。此类表应作为**特殊表格**保留/转成 HTML（MD033 关闭允许），不能靠继续调 dash 数硬凑。
4. **MD049 属 inline 层**：残余 36 条为字面下划线／下标（如 `_{...}`）被当成强调；需在转换器 inline 转义或强调归一里处理，不能靠后处理表格解决。
5. **MD058**：普通表格前后空行可机械补；嵌套块引用的表格需保持 `>` 前缀，待转换器按上下文处理。

## 4 下一步

1. Rust 端口已完成：`sep convert entry --normalize` 默认关闭，3 件 dry-run 已跑；下一步在三件副本上 `--write` 验证并更新对应 baseline（仅 3 件，经用户批准）。
2. 特殊表格（空表头／colspan／嵌套 HTML）走 HTML 保留或转换器特殊表格分支，不用 MD060 硬凑。
3. MD049／MD001／MD029 等 inline／结构规则进转换器对应层；每项加单测。
4. 3 件全绿后再报批全量重转（ADR-0120）。

## 5 复现

- 原始副本：`<TEMP>/md-purity-audit/trials/`
- 原型与试跑脚本：`<TEMP>/md-purity-audit/normalize_proto.py`、`trial_run.py`
- lint 命令：`markdownlint-cli2 --config <strict-config> --no-globs <copy>`
