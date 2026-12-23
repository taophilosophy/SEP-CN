# 073-A3.6 specs 活跃证据脚本退役收口报告

- 日期：2026-12-18
- 任务：073-A3.6（13 个活跃脚本逐件迁 `sep` 子命令／改 Rust 测试／转结果快照；035 `entry_pdf` 随 PDF 豁免；活跃引用 0 或逐条豁免；清单与 `git ls-files 'specs/**/*.py'` 对账）
- 状态：**完成**。开工分析快照见 `results/a3-6-report.md`（2026-12-16）与 `results/a3-6-specs-scripts.tsv`（14 行推荐表）；最终逐件处置见 `results/a3-6-final-disposition.tsv`。

## 1 四类处置落盘

| 推荐 | 件数 | 最终处置 |
| ---- | ----: | ---- |
| `migrate-sep` | 4 | 039 `migrate_en_patches` → `sep check en-patches --refresh`（`yuanwen::patches`）；059 `recheck` → `sep check toc-titles`（`checks/toc_titles.rs` 6 测试）；062 `phase12` → `sep phase12`（`phase12.rs` 8 测试）；073 `citations_ledger` → `sep audit citations scan\|build\|mirror\|check`（`checks/citations_ledger.rs` 7 测试） |
| `rust-test` | 2 | 058 `term_collision_notes` → `sep-core/tests/term_collision_notes.rs`（6 passed）；073 `d7_check` → `sep-core/tests/d7_closure.rs`（5 passed） |
| `snapshot` | 7 | 013 `gnd_triage`、044 `b0_scan_all`、060 `nonlatin_scan`、070 `t013_check`、073 `p11_reclass`、073 `p11_triage`、078 `audit`：保留结果快照、脚本随 manifest 降 `history`、活跃文档改注“历史冻结脚本”或以 Rust 实况替代 |
| `exempt-pdf` | 1 | 035 `entry_pdf`：ADR-0107 §5 PDF 链豁免，manifest 保持 `exempt-pdf`，`create-pdf.yml`／spec 035 不改 |
| 合计 | **14** | 13 活跃＋1 PDF 豁免（无第 14 个活跃 `.py` 路径） |

## 2 清单对账与活跃引用

- `git ls-files 'specs/**/*.py'` = 464（含冻结清单生成器自身 `specs/073-residual-consolidation/bin/a3_7_manifest.py`）；清单 `results/py-history-manifest.tsv` = 463 数据行（生成器按 A3.7 口径显式排除，与工作树对账 0 差异）。
- 分类（A3.6 收口后）：`history=462`、`exempt-pdf=1`、`active-a3-6=0`；生成器 `--check` 输出 `OK 清单一致：463 行数据（history=462／active-a3-6=0／exempt-pdf=1）`。
- 活跃引用：`rg` 复核 13 个脚本名于 `rules/`／`baseline/`／`.github/`／`tasks/`／`specs/001.../contracts` 及非历史 specs：仅余“历史冻结脚本／已迁 Rust”的说明性路径注记（逐条有“073-A3.6 冻结／迁移”语境），无活跃可执行命令；`sep check python-zero` 实测 `active_ref_hits=[]`（`active-a3-6` 文件全部为冻结历史）。

## 3 关键证据

- `sep check toc-titles --json`：`ok=true`；`N_lines_SUMMARY=2790`、`N_lines_mulu=5280`、`N_entries=3777`、`N_alias=641`、`N_group=179`、`P11_legacy_shadow=373`。
- `sep audit citations check --json`：`ok=true`、`count=314`、`message="OK：正本 314 条，镜像与 SHA 一致"`；`scan` 2422 文件／316 行（基线口径与 `f1-report` 一致，ledger 仍 314 条；`build` 新增两条 B0 初始条目需人工补 `disposition`／`q_layer`，本轮不擅自改台账数据）。`baseline/citations/README.md`、`citations.json` 的 `generated_by` 与 `specs/060.../q1-cite-ledger.md` 镜像头已改用 Rust 生成器并 `mirror` 重生成。
- `sep check en-patches --strict`：绿；`--refresh` 单测 `refresh_index_rewrites_generated_index` 覆盖幂等与重写；`rules/05/patches.md` 已改指 `sep check en-patches --refresh`。
- `term_collision_notes.rs`：430 行撞形记录，分布 豁免 292／改定 44／处置 76／残余并键 18；真裸 0；未留痕 58 组基线断言；`terms.tpl.md` → `sep termbase render --check` 绿、`zh/shu-yu-biao.md` 已重渲染（10030 entries）。语义细节：原 Python `rec_kind` 先匹配“撞形处置”，`（YYYY-MM-DD 撞形处置）` 归“处置”（31 行依赖该顺序）；Rust 保留原顺序并用 fixture 固定。
- `d7_closure.rs`：判例表 27＝D3 清单 27；当前 relations ① 25 组；D1 50、D5 251、D6 336；逐行编号／撞形／出口一致；当前 collision 形态全部落在判例表集合内。`rules/03-terminology.md:104` 指针已改 `sep-core/tests/d7_closure.rs`。
- `phase12.rs`：`--fetch`／`--no-fetch`／`--config A|B`／`--limit`／`--only`／`--no-convert`／`--rebuild-b3`／`--out-dir`／`--no-write`；`--rebuild-b3` 仅 B3.1／B3.2 可全 Rust 重放，版面账／结构账生产未迁，显式 `W_B3_LEDGER` 告警（不静默跳过）；`--no-write` 不写任何文件；测试 8 例，不联网。

## 4 剩余边界（显式登记，不静默）

- `phase12 --rebuild-b3` 的 B 族版面账（`page_layout`）／结构账（`article_ledger`）生成器未纳入本轮 Rust 迁移（属 053 历史脚本线）；`phase12` 以 `W_B3_LEDGER` 告警跳过，其余四步（B3.1／B3.2 重建与终判）走 `sep assemble`。
- `citations_ledger build` 在 2026-12-18 时点全库扫描比 ledger 多 2 条候选（316 vs 314）；按 073-F1 口径不自动增补，待 B3 人工逐条定性（`baseline/citations/README.md` 已注 B3 editorial 23 待核）。
- 历史冻结脚本（462 件）不迁 Rust、不进删除面；新增 `.py` 由 `sep check python-zero` 拦红（A3.8）。
