# 080 — sep-core 测试覆盖率补测（2026-12-15 立项）

* 编号：`specs/080-coverage-backfill`；立项日期：2026-12-15；**状态**：目标达成（第 1 波完成，见 `results/batch-01.md`；门限 46→52→56→60（2026-12-16 各级连续两次 CI 绿后上调）→70（2026-12-25，085 移交时上调）→**80**（2026-12-27，073-K2 连续两次 CI 绿后上调）；**≥80% 目标已达成**：本地 **80.67%**／CI **80.48%**〔2026-12-27，71,202 行，`results/k2-coverage.md`〕；余低覆盖模块与 B5 二期留作后续可选）
* 承办：待认领会话（ADR-0034 主代理单干）
* 上位：项目宪法、`rules/` 与 ADR；`rules/08-intent-first.md`（方向声明）、`rules/09-process-standard.md`（度量）
* 关联：`.github/workflows/rust.yml` 的 `coverage` 作业（2026-12-14 由用户批准接入，行覆盖门 46%）
* 定位：只做**测试补测与门限提升**，不改生产语义、不删既有测试、不触碰 `html/`／`en/` 冻结面

## 0 方向声明（rules/08 §1）

### 0.1 用户指令

> 提高代码质量和测试覆盖率到 CI。

### 0.2 意图复述

把 `sep-core` 的测试覆盖率从当前水平（CI Linux 实测行覆盖 46.13%、函数覆盖 49.78%）提高到能支撑重构与迁移的水平，并在 CI 中把门限逐级上调，使覆盖率的下降不可能悄悄合入。

### 0.3 目标

1. 对**零覆盖**模块补测：当前 0.00% 的模块见 §2 表 A。
2. 对**低于 25%** 的模块补测到 ≥ 40%，其余低于 45% 的模块补测到 ≥ 50%。
3. 全局行覆盖率：CI（Linux）从 46.13% 提升到 **≥ 60%**；门限按 46 → 52 → 56 → 60 四级上调，每级须连续两次 CI 绿后再升。
4. 每个补测批次留下**覆盖率前后对比**（`cargo llvm-cov report --summary-only` 的模块行），存 `results/`。
5. 补测中发现的真实缺陷单独登记（`results/defects.md`），不顺手混入测试提交。

### 0.4 非目标

1. 不追求 100% 覆盖；不为覆盖率写无断言的"跑一遍"测试（覆盖率是下限而不是目标）。
2. 不改被测代码的生产行为（确需可测性改造时单独出卡，并在 `results/refactors.md` 逐条登记理由）。
3. 不补 `bin/sep.rs` 的进程级 e2e（由现有 `golden` 与 CI 冒烟覆盖）。
4. 不以 `#[ignore]`、`cfg(test)` 排除或删断言的方式"提高"覆盖率。
5. 不把覆盖率门与既有 28 门禁混排（覆盖率是独立作业，见 `.github/workflows/rust.yml`）。

### 0.5 验收判据（rules/08 §4，二值可执行）

1. `cargo llvm-cov report --summary-only --fail-under-lines <当级门限>` 在 CI 退出 0，且日志中 TOTAL 行覆盖 ≥ 当级门限。
2. §2 表 A 的每个模块在 `cargo llvm-cov report --summary-only` 中行覆盖 ≥ 40%（或登记为不可测并说明理由）。
3. 每批提交附 `results/batch-NN.md`：批次范围、模块覆盖前后数字、新增测试数、发现的缺陷（若有）。
4. 新增测试全部通过 `cargo test --locked`、`cargo clippy --all-targets -- -D warnings -D unsafe_code`、`cargo fmt --all -- --check`。
5. 补测期间的覆盖率数字以 CI（Linux）为准；本地 Windows 数字仅作参考，两者差异在 `results/platform-note.md` 记录一次。

### 0.6 作废条件

1. **覆盖率高但测试无效**：新增测试全为"调用即通过"、无断言或断言恒真——该批次作废（语义留痕层：须人读测试体）。
2. **改行为换覆盖**：为便于测试而放宽生产断言或改协议——该批次作废。
3. **数字造假冒充**：以排除文件、`--ignore`、`cfg` 裁剪统计口径提高百分比——立即作废并回退。
4. **基准漂移**：补测期间 `Cargo.lock`／工具链变更导致数字不可比，须重钉基准后重跑。

### 0.7 约束与代价

- 补测会显著增加编译与 CI 时间；每批控制在可回退的单次提交范围。
- 负面后果由本卡承担；不触发既有门禁红。

### 0.8 适用规范基线（rules/08 §13）

| 文献 | 版本 | 落地条款 | 用途 |
| ---- | ---- | ---- | ---- |
| ISO/IEC/IEEE 29119-3:2021 | 现行 | 测试文档化（测试条件、用例、规程、结果） | 批次记录 `results/batch-NN.md` 的字段依据 |
| ISO/IEC/IEEE 29119-4:2021 | 现行 | 测试技术（结构覆盖：语句／分支／条件） | 选择"按模块行覆盖"作为结构覆盖判据 |
| ISO/IEC 25010:2023 | 现行 | 质量特性（可维护性、可测试性） | 覆盖率提升的目的锚 |
| ISO/IEC/IEEE 12207:2026 | 现行 | 验证过程（Verification Process） | 补测作为验证过程的实施活动 |

筛查结论：本卡属测试工程域，已登记标准中 29119 系列与 25010 直接适用；无新增偏离。

## 1 现状基线（2026-12-14 实测）

| 口径 | 行覆盖 | 函数覆盖 | 区域覆盖 |
| ---- | ---- | ---- | ---- |
| CI（Ubuntu，`cargo-llvm-cov 0.9.4`，rustc 1.100.1） | **46.13%**（35,151 未覆盖／65,249） | 49.78% | 46.94% |
| 本地（Windows 同套测试） | 51.75% | 55.93% | 52.66% |

平台差异成因未逐一定位；本卡以 CI 数字为准（门限所在平台）。

测试规模：`cargo test --locked` 524 项单测＋4 golden＋3 merkle proptest＋4 termbase proptest。

## 2 待补测模块

### 表 A：零覆盖（0.00%）

| 模块 | 行数（约） |
| ---- | ---- |
| `assembly/cli.rs` | 小 |
| `assembly/page.rs` | 小 |
| `catalog_bundle.rs` | 中 |
| `checks/catalog.rs` | 中 |
| `checks/catalog_network.rs` | 中 |
| `checks/doc_shape.rs` | 中 |
| `checks/mulu.rs` | 中 |
| `checks/standards.rs` | 中 |
| `checks/standards_table.rs` | 中 |
| `termbase/export.rs` | 中 |
| `termbase/extract.rs` | 中 |
| `termbase/inventory.rs` | 中 |
| `termbase/mod.rs` | 中（命令分派层，宜以 CLI 层测试覆盖） |
| `termbase/repair.rs` | 小 |

### 表 B：极低覆盖（< 25%）

| 模块 | 现状行覆盖 |
| ---- | ---- |
| `fetch/all.rs` | 5.93% |
| `fetch.rs` | 9.03% |
| `patch_pool.rs` | 6.19% |
| `summary_sync.rs` | 6.77% |
| `checks/summary.rs` | 8.24% |
| `http.rs` | 11.89% |
| `campaign.rs` | 11.90% |
| `checks/citation_overlap.rs` | 12.95% |
| `termbase/harvest.rs` | 13.30% |
| `checks/images.rs` | 14.45% |
| `termbase/analysis.rs` | 14.20% |
| `checks/roundtrip_drift.rs` | 14.71% |
| `rebuild_catalog.rs` | 14.95% |
| `termbase/audit.rs` | 15.27% |
| `merkle.rs` | 15.25% |
| `registry_azsort.rs` | 15.90% |
| `checks/gen_en_summary.rs` | 18.11% |
| `checks/taskfile.rs` | 19.81% |
| `termbase/coverage.rs` | 20.45% |
| `checks/tables_images.rs` | 20.68% |
| `yuanwen.rs` | 21.20% |
| `catalog_snapshot.rs` | 21.63% |
| `checks/layout.rs` | 22.94% |
| `lib.rs` | 24.25% |
| `fetch/entry.rs` | 25.35%（边界） |

### 表 C：偏低（25%–45%，按需补到 50%）

`checks/all.rs` 36.23%、`checks/biblio.rs` 40.24%、`checks/en_integrity.rs` 30.43%、`checks/en_source.rs` 25.60%、`checks/math.rs` 39.22%、`checks/net_guard.rs` 44.09%、`progress.rs` 26.44%、`termbase/relations.rs` 40.23%、`termbase/render.rs` 39.29%、`termbase/tbx_export.rs` 38.63%、`termbase/flow.rs` 30.75%

## 3 方法与批次顺序

优先序：**判据内核 > 转换器 > 登记表 > 抓取／站点辅助**。理由：判据内核的缺陷会污染全库判定，抓取类缺陷只影响单次抓取。

| 批次 | 范围 | 目标 |
| ---- | ---- | ---- |
| B1 | 表 A 的 `checks/*`（catalog、catalog_network、doc_shape、mulu、standards、standards_table） | 各 ≥ 40% |
| B2 | 表 A 的 `termbase/*`（export、extract、inventory、repair、mod） | 各 ≥ 40% |
| B3 | 表 B 的判据类（checks/summary、images、citation_overlap、roundtrip_drift、gen_en_summary、taskfile、tables_images、layout） | 各 ≥ 40% |
| B4 | 表 B 的转换器与登记表（yuanwen.rs、termbase/harvest、analysis、audit、coverage、rebuild_catalog） | 各 ≥ 40% |
| B5 | 表 B 的抓取与辅助（fetch.rs、fetch/all、fetch/entry、http.rs、patch_pool.rs、summary_sync.rs、merkle.rs、registry_azsort.rs、campaign.rs、catalog_bundle.rs、catalog_snapshot.rs、lib.rs） | 各 ≥ 40% |
| B6 | 表 C 收口＋全局门限上调至 52% | TOTAL ≥ 52% |
| B7 | 全局门限 56% | TOTAL ≥ 56% |
| B8 | 全局门限 60% | TOTAL ≥ 60% |

每批完成即提交（中文一行信息），并附 `results/batch-NN.md`。

### 3.1 补测手法（避免无效测试）

1. **纯函数优先**：解析、归一、渲染、判据类函数直接用输入→输出断言，黄金样例取自 `tools/golden/cases/` 或 `en/` 真实片段（只读）。
2. **文件系统行为**：用 `std::env::temp_dir()` 下唯一目录（pid＋原子序号＋纳秒），测后清理；禁止写仓库内路径。
3. **命令分派层**：以 `Envelope` 的 `exit_code`／`data`／`errors` 断言，不测 stdout 文本。
4. **网络类**（`fetch`、`http`）：只测离线分支（URL 校验、退避计算、错误分类）；真实请求不入单测，走既有离线黄金边界。
5. **不得**为覆盖而 mock 掉被测逻辑本身。

### 3.2 已知不可测项登记

需在 `results/untestable.md` 登记并给出理由（例：纯平台适配、仅进程级 e2e 可覆盖）。登记后不计入表 A 的 40% 要求。

## 4 门限上调机制

CI 作业 `.github/workflows/rust.yml` → `coverage` → `cargo llvm-cov report --summary-only --fail-under-lines <N>`：

1. 每次上调须有**连续两次** CI 绿（避免抖动误判）。
2. 上调与补测批次同一提交或紧随其后，不单独发"只调门限"的空提交。
3. 门限值写入该作业注释（含实测数字与日期），保持可追溯。

## 5 交付物

| 交付物 | 位置 |
| ---- | ---- |
| 本卡 | `specs/080-coverage-backfill/spec.md` |
| 批次记录 | `specs/080-coverage-backfill/results/batch-NN.md` |
| 缺陷登记 | `specs/080-coverage-backfill/results/defects.md` |
| 不可测登记 | `specs/080-coverage-backfill/results/untestable.md` |
| 平台差异说明 | `specs/080-coverage-backfill/results/platform-note.md` |
| 最终报告 | `specs/080-coverage-backfill/results/report.md` |

## 6 风险与缓解

| 风险 | 缓解 |
| ---- | ---- |
| 为覆盖率写无效测试 | §0.6 作废条件 1；批次记录须列新增测试的断言要点 |
| 补测掩盖真实缺陷 | 补测发现的缺陷单列 `defects.md`，不混入测试提交 |
| CI 时间膨胀 | 每批限制新增测试数量；必要时按模块分片（`cargo test <filter>`） |
| 平台覆盖率口径分歧 | 以 CI Linux 为准，`platform-note.md` 记录一次 |
| 与 073 并行会话冲突 | 本卡只改 `sep-core/src/**` 的 `#[cfg(test)]` 块与 `results/`；不触碰 `specs/073-*` |
