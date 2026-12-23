# A0.0b 历史台账补全对账报告（2026-12-19）

- 范围：073-A0.0b 补遗；只补 `specs/070-full-rust-migration/results/tool-inventory.json` 的历史路径，不改 `en/`／`html/`／`zh/`、Rust 源码与任务书。
- 口径：**197→205**。补齐 8 个 2026-11-15 至 2026-12-04 间已删除的早期 `tools/*.py` 历史路径；`counts.total/nontest/golden/tests` 均 0、`counts.deleted=205`、`refresh.deleted_entries=205`、`generated=2026-12-19`。
- 结果：`git ls-files 'tools/*.py'` = **0 件**；`git log --all --diff-filter=A --name-only -- 'tools/*.py'` 历史路径全集 = **205**，与台账 205 条一一对应（comm 双向差集均空）。全部 205 条 `state="deleted"` 且 `path` 唯一；全部 `deleted_commit` 均可在 git 中解析为 commit。

## 1 补登清单（8 条）

| # | 路径 | 用途摘要 | 首次加入 | 删除提交 | 删除日期 | chain／batch／rust |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| 1 | `tools/_assemble_cordemoy.py` | 一次性装配 `tasks/c/cordemoy.ledger.yaml` → `c/cordemoy.md` | `42a5c234a`（2026-11-03） | `6bc9af59c` | 2026-11-15 | ops／T038／retire |
| 2 | `tools/check_citation_overlap.py` | citation-overlap 门禁（Python 过渡，073-F3） | `846b81955`（2026-12-06） | `c22cbcc01` | 2026-12-11 | check／T035／ported |
| 3 | `tools/check_term_anchor.py` | 锚点零命中率门禁（073-A1.9 临时入口） | `628cce74a`（2026-12-05） | `c22cbcc01` | 2026-12-11 | check／T035／ported |
| 4 | `tools/deploy_bump.py` | 壳仓 `docs` 指针前移并推送（ADR-0064 试行） | `83bfb0fd0`（2026-11-16） | `862669de1` | 2026-11-17 | ops／T038／retire |
| 5 | `tools/epoch_lib.py` | 进度纪元库（ADR-0081，ADR-0082 撤除） | `96cac3ccf`（2026-11-25） | `12407aff1` | 2026-11-25 | shared／T039／retire |
| 6 | `tools/fix_emphasis_spacing.py` | 强调星内空格批量修正（ADR-0019 配套） | `bf983f264`（2026-10-31） | `6bc9af59c` | 2026-11-15 | ops／T038／retire |
| 7 | `tools/tests/test_deploy_bump.py` | deploy_bump 单测（ADR-0064 时 7 例） | `83bfb0fd0`（2026-11-16） | `862669de1` | 2026-11-17 | test／T040／retire |
| 8 | `tools/tests/test_reassemble.py` | reassemble 单测（specs/053 B3.1） | `8c05f2122`（2026-11-26） | `604eb0a58` | 2026-12-04 | test／T040／ported |

- 台账共同字段：`state="deleted"`、`deps` 按模块名登记（`test_deploy_bump`→`deploy_bump`、`test_reassemble`→`reassemble`，其余空）、`notes` 标明首次加入／删除提交与“A0.0b 历史路径补登”。
- 删除日期分布（补全后）：2026-11-15 2、2026-11-17 2、2026-11-25 1、2026-12-04 1、2026-12-05 4、2026-12-11 20、2026-12-14 44、2026-12-15 63、2026-12-16 54、2026-12-17 14。

## 2 死引用现状（未改动）

- `specs/073-residual-consolidation/results/a0-0b-deadrefs.tsv`：表头 1 行＋**80 数据行／19 个文件**（2026-12-16 现状，未因本次补登变动）。
- `rules/05/tools.md` 顶部与 2026-12-15 A0.0b 行已把已删计数由 197 改为 205，并注明完整历史台账口径。
- `a0-0-report.md` 横幅保留原历史正文，仅把过期台账口径改为“历史快照；当前台账（2026-12-19 补全）0 件在盘／205 条已删”。

## 3 验证命令与实测

```sh
jq -e '.counts.deleted==205 and .counts.total==0 and .counts.nontest==0
  and .counts.golden==0 and .counts.tests==0
  and .refresh.deleted_entries==205 and (.entries|length)==205' \
  specs/070-full-rust-migration/results/tool-inventory.json
# → true

jq -r '.entries[].path' specs/070-full-rust-migration/results/tool-inventory.json \
  | sort -u | wc -l
# → 205（path 唯一；另 jq 统计 205 条 state 全为 deleted、必填字段缺失 0）

jq -r '.entries[].deleted_commit' specs/070-full-rust-migration/results/tool-inventory.json \
  | sort -u | while read c; do git rev-parse --verify --quiet "$c^{commit}" >/dev/null || echo "MISSING $c"; done
# → 无输出（全部删除提交存在）

git ls-files 'tools/*.py' | wc -l
# → 0

git log --all --diff-filter=A --name-only --format= -- 'tools/*.py' \
  | sed '/^$/d' | sort -u | wc -l
# → 205（与台账双向 comm 差集为空）
```

- 说明：本次用一次性只读核对（git + jq）完成，未改生成器；`tool-inventory.json` 的 `counts.rust`／`counts.batch` 维持原历史字段不动，`counts.deleted` 与 `refresh.deleted_entries` 同步为 205。
