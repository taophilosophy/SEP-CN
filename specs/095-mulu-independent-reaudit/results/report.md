# specs/095 结果报告（mu-lu-s 第二轮独立全量复评）

- 生成日期：2027-01-02；基线 HEAD：`7602a2a6`

## 1 覆盖与守恒

- 词条台账 `results/ledger.tsv`：**1877 行**（seq 1..1877 无缺号；`missing=[]`）

- 人名台账 `results/names-ledger.tsv`：**315 位**（16 片；与 315 位作者集合闭合）

- 机检：`sep catalog mulu-audit verify` 对 94 片全通过（sq20-94 实为 17 行）；`state/095/verify_names.py` 对 16 片全通过（`no_web_rows` 空）

- 联网：逐条至少一次 WebSearch／WebFetch（94 片合计约 3,000 次联网调用；人名 16 片约 1,100 次），禁大众百科作依据

## 2 裁定分布

| 维度 | KEEP | CHANGE | MOVE | HOLD |
| ---- | ---- | ---- | ---- | ---- |
| cls | 1854 | 0 | 15 | 8 |
| title | 1800 | 53 | — | 24 |
| en | 1877 | 0 | — | — |
| auth | 1877 | 0 | — | — |

人名（315 位）：KEEP 242、CHANGE 58、HOLD 15

## 3 与 091 第一轮的差异

- 差异行 **344**：cls 50、title 290、auth 4（en 0）。slug 集合与 091 完全相同（无漏条、无增条），seq 已因 091 写回迁移而漂移，一律按 slug 对齐

- 差异性质：①091 判 KEEP 而本轮判 HOLD／改（新证据／新译名源出现）；②091 判 HOLD／改而本轮判 KEEP（091 过度改动或依据不足）；③两轮均判改但建议不同

## 4 写回累计（本会话，共 18 批提交）

- 题名：约 45 件；分类迁移／新节：约 15 件；节名：6 件；人名表：约 60 项；术语表：4 项（Animalism、empirical approaches、Kochen-Specker theorem、Church-Turing thesis）

- 同步：`zh/mu-lu-s.md` → `zh/SUMMARY.md`（含别名行）→ 词条 H1（`sep check summary --sync-headers`，残差恒 0）→ `baseline/mulu-map.json`（1877／1877）→ TBX 渲染两 MD

## 5 未决项

- HOLD 未改判者按用户裁定或维持现状处理，均已在 `state/095/rulings.tsv` 留痕；术语表 `Dutch Book Arguments` 嵌套引号已修；`1646 rationality-historicist`、`1876 johann-herbeb`（johann-herbart）等上游元数据漂移留待 `sep fetch catalog`／`sep compare` 分级处置

