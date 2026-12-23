# 0114. `zh/jian-yi-shu` 注销：建议书按承接规格拆入 specs results

**状态**：accepted | **日期**：2026-12-05（权威＝用户当日指令“把根目录jian-yi-shu文件夹重命名，根据规则重新分配文件名和文件到适合的目录结构”，并在方案问询中裁定“拆入各自规格的 results”）

## 背景

`zh/jian-yi-shu/` 由 ADR-0067 登记为 `evidence/record`、`frozen: true` 的拼音命名域，职责写作“一次性交付物（建议书与附录），不入 SUMMARY，只减不增”。2026-12-05 复核发现两处错位：

* 工作区一度出现根级 `jian-yi-shu/`，`check_layout` L1 与 `check_junk` 同时报根目录未登记（退出码 1）；内容与 `zh/jian-yi-shu/` 为同一批 10 件。
* 这 10 件均为 2026-10-26 至 11-25 的**已实施**建议书／评估交付：目录分类核查（含附录 A）、目录容器规范（生成 `rules/layout.json` 与 ADR-0067）、节点重构／状态语义／大重置／总执行书（转正为 `rules/pipeline.json`、`rules/axioms.json`、`rules/journal-schema.json`，ADR-0068）、目录条目标题体例（specs/059 与 ADR-0078）。结论均已固化进规则与规格，原文只剩**决策输入凭证**价值。

按 ADR-0023 决策 3“批次工件与凭证 → `specs/<NNN>-*/bin|results/`”，以及 `layout.json` 对 `specs` 的“工程规格、契约、执行记录与凭证”定义，这批文件不属于中文内容根 `zh/`，应归入承接其结论的规格容器。

## 决策

1. **注销布局条目与冻结域**：从 `rules/layout.json` 删除 `zh/jian-yi-shu`（含 `index` 指针与 `frozen` 标记）；`rules/01` 目录职责表删该行，命名节把冻结拼音域收窄为 `zh/qian-yan/`、`zh/guan-yu/`、`zh/fang-fa-lun/`。ADR-0067 决策 7 中关于 `zh/jian-yi-shu` 的部分由本条取代，其余三域不变。
2. **按承接规格拆入 5 个容器的 `results/`**，内容零改，`git mv` 保历史；文件名按“英文主题-日期”重命名：

| 原路径（`zh/jian-yi-shu/`） | 归档路径 | 承接凭证 |
| ---- | ---- | ---- |
| `index.md` | `specs/056-mulu-entrywise-adjudication/results/catalog-audit-proposal-2026-10-26.md` | 逐条目分类研判（056） |
| `fu-lu-a.md` | `specs/056-mulu-entrywise-adjudication/results/catalog-audit-proposal-2026-10-26-appendix-a.md` | 同上（附录 A） |
| `mu-lu-fen-lei-gui-fan-jian-yi-shu.md` | `specs/064-flow-spec-audit/results/layout-container-proposal-2026-11-17.md` | 布局迁移（064 S16）／ADR-0067 |
| `layout-schema.json` | `specs/064-flow-spec-audit/results/layout-schema-draft-2026-11-17.json` | 同上（历史 schema 草案） |
| `jie-dian-zhong-gou.md` | `specs/042-progress-model-v2/results/node-restructure-2026-11-17.md` | 进度模型重建（042） |
| `zhu-xian-jie-dian-quan-biao.md` | `specs/042-progress-model-v2/results/node-inventory-2026-11-17.md` | 同上（节点全表） |
| `zhuang-tai-ji-yu-yi-fen-ceng-jian-yi-shu.md` | `specs/042-progress-model-v2/results/state-semantics-proposal-2026-11-17.md` | 同上（状态语义） |
| `yi-ci-da-zhong-zhi-jian-yi-shu.md` | `specs/042-progress-model-v2/results/global-reset-proposal-2026-11-17.md` | 同上（大重置） |
| `zong-zhi-xing-shu.md` | `specs/043-pipeline-axioms/results/master-execution-plan-2026-11-18.md` | 公理化验证（043） |
| `mu-lu-tiaomu-ti-li-gui-fan-jian-yi-shu.md` | `specs/059-toc-title-normalize/results/toc-title-style-proposal-2026-11-25.md` | 标题体例实施（059） |

3. **活引用同步**（断链清零）：
   * `rules/layout.json`、`rules/01-repository-structure.md`：注销登记（见决策 1）。
   * `tools/check_doc_size.py`、`sep-core/src/checks/doc_size.rs`：`SCAN_DIRS` 删 `jian-yi-shu`（归档件仍在 `specs` 扫描面内，单体治理不豁免）。
   * `tools/check_academic.py`、`sep-core/src/checks/academic.rs`：`EXCLUDE_DIRS` 删 `jian-yi-shu`（`specs` 本就在排除面内）。
   * `tools/rebuild_dir.py`：`JUNK_PREFIXES` 与中文侧排除元组删 `jian-yi-shu`。
   * `tools/tests/test_rust_parity.py`、`tools/golden/cases/check_style/meta.json`、`tools/golden/cases/check_style/expected.json`：样式样本改指新路径。
   * `tools/golden/cases/check_summary/expected.json`：orphan 由 29 降为 20（删 9 个 `jian-yi-shu/*.md`）。
   * `specs/043-pipeline-axioms/spec.md`、`specs/059-toc-title-normalize/spec.md`：上位／互认指针改为新路径并注明归档来源。
4. **历史引用不改**：ADR-0004/0007/0015/0067/0068/0076/0078 的路径、`specs/016` 执行记录、`specs/001/dir-rebuild/` 与 `specs/007/results/` 历史扫描件、`specs/064` 的任务书与迁移计划、`zh/qian-yan/` 项目日志、`specs/003` FR-001 的排除目录清单，均按“ADR 与执行记录只追加”保留原样；它们的旧路径是轨迹，不是活指针。

## 替代方案

* **新建 `specs/077-*` 归档容器集中存放**：整体性强、引用面集中，但需要为一组已完结的凭证新立一张规格卡，且 10 件分别属于 042／043／056／059／064 五条已完成工程线，集中归档反而切断“建议书 → 实施卡”的就近关系；用户裁定不取。
* **根级保留并改名 `proposal-archive/`**：需在 `rules/layout.json` 新增根级条目并立 ADR 例外，与 ADR-0023“散件归 specs”的根目录收敛方向相抵。
* **恢复 `zh/jian-yi-shu/` 原位**：不满足“重命名并重新分配”的指令目标，且把工程凭证继续混在中文内容根，后续仍会被误当内容目录扫描。

## 后果

* `rules/layout.json` 条目减 1，根目录与 `zh/` 的契约面同步收窄；`check_layout` L1–L4 与 `check_junk` 复算应全绿。
* 归档件落在 `specs` 扫描面内，`check_doc_size` 继续对其实施单体治理；`check_academic` 因 `specs` 在排除面内不受影响。
* 样式黄金与 Rust/Python parity 样本改用新路径，比对内容不变（文件文字未改）。
* `specs/043-pipeline-axioms/bin/verify_pipeline.py` 的默认 `--plan` 已同步新路径。该脚本对 2026-11-18 总执行书求值仍报 9 项历史漂移（文档记 28 公理／16 节点，现行 `rules/axioms.json` 33 公理、`pipeline.json` 22 节点）；这是快照与现行事实的差异，移动未改其文字，不在本条处理。
* 回退：按决策 2 的映射表反向 `git mv`，并恢复 `layout.json` 条目与 `rules/01` 两处文字、检查器排除项、golden 样本路径；无内容数据损失。

## 参考

* ADR-0023（根目录白名单与散件归置）、ADR-0067（目录布局单一源与容器规范）、ADR-0068（日志为事实、状态为视图）、ADR-0092（文档形态三分）
* `specs/042-progress-model-v2/spec.md`、`specs/043-pipeline-axioms/spec.md`、`specs/056-mulu-entrywise-adjudication/spec.md`、`specs/059-toc-title-normalize/spec.md`、`specs/064-flow-spec-audit/spec.md`
