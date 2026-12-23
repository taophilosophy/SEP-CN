# 080 覆盖率补测 · 第 1 波记录（2026-12-15/16）

## 范围

本波覆盖 `checks/*` 与 `termbase/*` 的零覆盖／极低覆盖模块，以及若干辅助模块；均只新增
`#[cfg(test)]` 测试，不改生产语义（例外：`catalog_network::find_zh_doc` 精确分支的切片
缺陷修正，见 §4）。

| 批次 | 模块 | 新增用例 |
| ---- | ---- | ---- |
| B1 | `checks::standards`／`checks::standards_table`／`checks::mulu` | 19 |
| B2 | `termbase::export`／`inventory`／`repair`／`extract`／`mod`（分发） | 13＋2 |
| B3 | `checks::catalog`／`checks::catalog_network` | 11 |
| B3 | `checks::citation_overlap`／`checks::term_anchor`／`checks::gen_en_summary`／`checks::images`／`checks::roundtrip_drift` | 13＋5＋3＋4＋3 |
| B5（部分） | `catalog_bundle`／`assembly::cli`／`assembly::page`／`merkle`／`patch_pool`／`summary_sync`／`termbase::coverage`／`termbase::audit`／`campaign`／`catalog_snapshot` | 5＋4＋8＋5＋3＋7＋6＋4＋3＋4 |

合计新增单测约 130 例（`cargo test --locked`：962 passed）。

## 覆盖率

| 时点 | 本地（Windows）行覆盖 | CI（Linux）行覆盖 |
| ---- | ---- | ---- |
| 本波开工前 | 51.75% | 46.13% |
| 第一轮（B1/B2）后 | 57.81% | — |
| 第二轮（B3 起）后 | 61.17% → 66.58% → 70.28% → 70.59% | 61.70%（52% 门运行时实测） |
| 本波收口 | **73.60%**（行 56,821 中 14,385 未覆盖） | **70.22%**（60% 门运行时实测；56,821 行中 16,924 未覆盖） |

## 补遗（2026-12-16 A4.1 拆分后）

并行会话把 `cli/` 按域拆为 `check/fetch/term/catalog/journal/ops` 六个文件（`lib.rs` 1911→63 行）。
拆分后新增零覆盖面，本波补 `journal/term/catalog/check` 四域的分发测试共 4 例
（含 `wrong_domain` 兜底、各域典型命令的空根退出码），保证重构不导致覆盖率倒退。
其余 `cli/ops.rs`（22%）、`cli/fetch.rs`（20%）与 `fetch/all.rs`（6%）属抓取栈迁移面，
待并行会话落地后补。

## 门限

- 46% → 52%（2026-12-15，连续两次 CI 绿后上调；CI 实测 61.70%）。
- 52% → 56%（2026-12-16，连续两次 CI 绿后上调）。
- 56% → 60%（2026-12-16，连续两次 CI 绿后上调；080 终级目标，运行结果见 CI）。

## 缺陷

1. `checks::catalog_network::find_zh_doc` 精确匹配分支错误：原实现按 `[..]` 截取链接文字
   （返回形如 `Alpha](a/alpha.m`），与 Python `re.search(...).group(1)` 不符。已改为截取
   路径段，并补用例覆盖三级匹配。该函数只被 G4 的 `is_none()` 消费，历史判定未受影响。

## 补遗（2026-12-17）

| 模块 | 新增用例 | 覆盖路径 |
| ---- | ----: | ---- |
| `termbase::harvest` | 10 | 门限表、`clean_topic`、缓存往返、登记键（术语表＋人名表＋候选池）、文档收集、docs 模式／refresh、补充件计数、dry-run、全库 scope |
| `fetch::all` | 4 | 配置校验、空清单、resume 跳过、日志与检查点落盘 |
| `assembly::cli` | 8 | 判官 skip 四分支、真实件（无笔记／有笔记）、roundtrip 计数与写出、TRIAL 缺省、selftest 两分支、page gap／全库／build-pool |
| `yuanwen` | 7 | `div_kind`、`find_close`、缺失链接、sha 向量、调试入口、entry 写盘、convert all、SUMMARY 生成 |
| `assembly::reassemble` | 4 | 转义尖括号、数学内 `&`、链接标签内方括号、特殊表属性 |
| `yuanwen::normalize`／`citations`／`patches` | 6 | 裸链不吞数学、链接作者名引用、标记幂等、INDEX 重生成 |
| `termbase::flow` | 4 | 缺／坏输入分支、插入＋池 publish＋dry-run、缺锚点／二分失败不写盘、中文主形告警；修 `bisect_insert` 跳表头缺陷 |
| `termbase::relations` | 3 | 四节报告＋TSV／Markdown 写出＋绝对路径、all／nonstub 选择、`tsv_cell` 截断与 slug 助手 |
| `summary_sync` | 6 | `mu_lu_s_dedupe`、`migrate_plan`（改名＋cluster 计数）、`apply_remove` 干跑／执行、`apply_rename` 干跑引用、`apply_add` 写盘与守卫 |
| `termbase::tbx_export` | 6 | 转义助手、`parse_rows`/`concepts` 合并与错误、`migrate_items` 限流与视图映射、`render_view` 转义、`validate` 错误／告警、`run` 导出／校验／样本路径 |
| `checks::biblio` | 3 | 标题归一、单件分析与探针、`run` 汇总／`--all`／用法错误 |

`cargo test --locked` 当前 **1,222 passed／0 failed**（lib；另集成 4＋6＋5＋3＋4＋6 例全过，2026-12-20 复核轮；含并行批次新增）。

本地覆盖率终态复测（2026-12-19，树干净，`cargo llvm-cov --lib --summary-only`，无跳过）：

| 指标 | 覆盖 | 未覆盖 | 比例 |
| ---- | ----: | ----: | ----: |
| 行 | 64,194 | 13,089 | **79.61%** |
| 区域 | 91,344 | 19,437 | 78.72% |
| 函数 | — | — | 80.19% |

较上一波本地 73.60% 提升 6.01 个百分点（`termbase::harvest`／`yuanwen`／`assembly::cli`／`termbase::flow` 98.89%／`termbase::relations` 97.93%／`summary_sync` 72.64%／`termbase::tbx_export` 93.90%／`checks::biblio` 98.72%）。CI 侧终态实测（`46d855e93` 的 coverage 作业）：行 **75.32%**（62,145 行／15,336 未覆盖）、区域 74.54%、函数 75.55%；仍以 `cargo llvm-cov report --fail-under-lines 60` 为硬门。`sep check --all` 终态 27/27 全绿（2026-12-19）。

## 未完成（留待下一波）

- 仍低于 25% 的模块：`termbase::analysis`、`lib.rs`（其余本轮已补模块：`harvest`／`yuanwen`／`fetch::all`／`assembly::cli` 已复测）。
- `assembly::cli` 本轮已补 8 例。
- 卡仍处执行中：余下 B5 二期与低覆盖模块补测继续。
