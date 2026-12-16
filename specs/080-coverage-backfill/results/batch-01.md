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

## 未完成（留待下一波）

- 仍低于 25% 的模块：`termbase::analysis`、`termbase::harvest`、`yuanwen.rs`、`lib.rs`、
  `fetch::all`（并行会话迁移中，避免共树冲突暂缓）。
- `assembly::cli` 仍约 25%（主体 `roundtrip`/`page` 需完整装配 fixture，留待 080-B5 二期）。
- 60% 门已达成（CI 68.15%）；本卡仍处执行中：余下 B5 二期与低覆盖模块补测继续。
