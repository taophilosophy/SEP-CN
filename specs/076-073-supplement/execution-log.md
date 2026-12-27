# 076 执行记录

## 2026-12-04 — 073 补遗：并入 074／075、并行性与完备性复核

用户指令：合并 074／075 到 073，创建对应补遗 specs 四件套，销号 074／075；计算 073 的并行性、完备性、无依赖性并补遗；给出先实施谁、并行谁、怎样收尾。

### 完成

1. **073 rev 2**：原 074 的 35 个执行单元进 073-I（I0–I34）；原 075 的 B1–B3＋收口进 073-H（H1–H4）；原 073-H 收尾改名 073-Z（Z1–Z8）。组序 A–I＋Z，最后一组 Z 为收尾。073 合计 108 个执行单元。
2. **销号**：删除 `specs/074-az-sweep-execution/` 与 `specs/075-alias-fragment-cleanup/`；075 的 `bin/triage.py` 与 `results/p11-*` 迁入 073；074 执行面压缩为 073 的 `i-az-sweep.md`。
3. **补遗四件套**：本目录 spec／tasks／plan／execution-log；分析报告 `results/parallelism-completeness-2026-12-04.md`。
4. **补遗项**：A0 增写锁条件；I0 前置核验；H1 P11 判据 ADR；H4 P11 收口；Z7 073 独立复算；076 本卡。
5. **实施顺序**：先 A1／A2.7／A5.2–A5.4／A5.7（解锁 A0）；A0 后 I 组与 B–H 并行；最后 Z1–Z8 串行收尾。

### 未做

- 未执行 073 任何任务；未迁移、未写库、未删 Python、未改 CI、未跑 27 波。
- 未重裁 DC-1／2／3、T050、shared、`bundle`、任务账、P11 判据。

### 待批

- 073-A 各批开工；073-I 写库批次；A4.2 release 对外发布；H1 P11 ADR。

## 2026-12-04 — 十项待裁裁定

用户逐项裁定：DC-1 A（扩 profile）、DC-2 C（正本＋镜像）、DC-3 12 词、T050 B（记例外）、P11 A（新硬门＋旧影子）、shared A（归属包含包）、bundle C（catalog 正本＋bundles 投影）、任务账 A（兼容＋全量回填＋移除）、TBD-00 销项、EP-05／EP-06 注销。

逐项理由见 `results/rulings-2026-12-04.md`；已同步 073 spec §6、任务书对应任务、tasks.md。

## 2026-12-28 — 复核补遗

用户指令“复核，补遗”。独立复算 073 当前计数（124／78／46；勾选 78／46 与计数表一致）、K2 升门（`--fail-under-lines 80`，CI run `52122954763` 80.48%）与 E2 b1–b6 写库（410 行：new 41／existing 60／deferred 309；TBX 10,071；pool-l3 755／19,235／150；term-pool new 56,689／L3 19,730／queued 3,523）；发现并补齐 b1 Grundgesetze 行 `source_orig`／`source_lang` 记录缺口及任务书／spec／`e2-l3-report.md`／README 进度注记（任务书 rev 41、spec rev 7、tasks rev 96）。复核报告 `specs/073-residual-consolidation/results/073-review-2026-12-28.md`；不改任务定义、验收判据与计数。
