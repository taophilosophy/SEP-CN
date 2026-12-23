# A1.1／A1.2 证据：路径与表头修复、全量关系审计

- 日期：2026-12-05
- 范围：`sep termbase relations`／`coverage` 的路径与表头修复；`relations --all` 全量分节 TSV
- 状态：完成（A1.1、A1.2）

## A1.1 修复与回归

| 项 | 处理 | 证据 |
| ---- | ---- | ---- |
| 路径漂移 | 词条扫描按 ADR-0009 `zh/<letter>/<slug>.md`；`all_docs()` 只收 `zh/` 下单字符字母／数字目录 | `cargo test --locked --lib termbase::relations`：`all_docs_follows_zh_layout_not_root_legacy` 通过（`zh/a/x.md` 命中、根级 `a/legacy.md` 不收） |
| 表头污染 | `parse_table()` 首列过滤 `键／原文／term／key` 与分隔行；两表列语义保持 Python 审计口径（第二列） | `table_header_is_not_a_row`、`person_header_is_not_a_row` 通过；默认 ① 重名由 28 组降为 **27 组**，表头污染组消失 |
| 别名链 | 第二列多形按 `／；、;，` 拆分，归并行保留全部变体 | `main_forms_split`、`alias_row_keeps_all_forms` 通过 |
| 单测总数 | relations 模块 6 项全绿 | `cargo test --locked --lib termbase::relations` → 6 passed |

默认（非存根）审计：

```text
docs=14  rows=14221  collisions=27  aliases=511  polysemy=52  anonymous=0
```

与 071 基线一致：① 27 组（28→27，去掉表头污染）、② 511 归并行、③ 52 多义行。

## A1.2 全量 `--all` 与分节 TSV

命令：

```bash
./sep-core/target/debug/sep.exe termbase relations --all --tsv \
  --out specs/073-residual-consolidation/results/a1-relations-all.tsv --json
```

输出（2026-12-05，实测 43 秒）：

```text
docs=1889  rows=14221  collisions=27  aliases=511  polysemy=52
anonymous=320489  cache_hits=1889  tsv_rows=321079
```

- 词条口径：1,889 件＝主件 1,873＋点号次级页 16；不再被 `>10 非空行` 阈值滤掉。
- TSV 列：`section  key  table  line  target  forms  detail`；分节 `collision` 27、`alias` 511、`polysemy` 52、`anonymous` 320,489。
- 文件 20 MB（初版因“—”（无原文）撞形组逐键重复整组清单达 4.7 GB；已改为每组一行并截断长字段）。
- 匿名段为只读报告，不写库；其候选来自 `harvest-cache`（2,420 件，2026-12-05 补全）。

## 备注

- Python `tools/term_relations.py` 的 `nonstub_docs()` 仍是旧根级路径；按 A1.1 只作 oracle，不作门禁。Rust 为主实现。
- A1.1 未改变第二列语义（术语表为原文、人名表为别名），以保持 071／D4 的 27 组基线；中文主形口径的扩修不在 A1.1 范围。
