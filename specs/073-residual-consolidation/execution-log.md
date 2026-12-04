# 073 执行记录

## 2026-12-04 — 立卡、合并与基线

用户指令：合并 070 剩余任务与 071 任务到 073 任务书及其 specs；先计算 070 剩余任务实际进度；把 073 拆为 073-A、B、C……组，A 为所有必要前提，最后字母为收尾／全量复核／结束补遗；把大量耗费 token 的 AZ 遍历抽取术语人名任务单独独立处理，交其他模型执行。

本轮完成：

1. **070 实际进度复算**：`results/baseline-2026-12-04.md`。任务级 60 项＝完成 30／部分 17／未开始 12／留项 1；`tools/*.py` 195 件（非测试 112＝ported 85／partial 9／missing 5／retire 13；测试 81；golden 2）；Rust 测试 309 passed／4 suites；25 门＝24 Rust＋1 Python；069 74 项完成 28；064 13 项完成 10；W6 8 项完成 2。
2. **改判**：T056 由“部分”改判“完成”——阶段 C／D 已于 2026-12-03 完成，`reassemble.py`／`page_assemble.py` 已删，`en-roundtrip.yml` 无 Python；余 6 个 Tier C 依赖脚本随 T041 退役。故 070 未完成由 31 项修正为 30 项。
3. **071 实际进度复算**：编号任务 42 项完成 1（T062）；27 波 0；34 批 0 批完整完成；已交付 crosswalk 与 25 项审计，未建 `results/az/`、`baseline/citations/`、`tools/data/subject-fields.json`、2026-12 波次 manifest。
4. **合并映射**：070 未完成 30 项、071 未完成 36 项进 073；071 的 T047–T050、T052、W1 27 波、W2 收口进 074。映射表见 `spec.md` §2；任务正文见 `ren-wu-shu-073.md`。
5. **分组**：A 必要前提（A0 交付门＋A1 071 W0＋A2 Rust 工具残项＋A3 测试／删 Python／CI＋A4 工程治理＋A5 supplement 工具与账目）；B 069 TBX；C 064 残项；D 关系；E 候选池；F 引文；G 补充材料重评；H 收尾（H1–H8）。
6. **外交付**：新建 `specs/074-az-sweep-execution/`，含 27 波、W2、W4、T052、回传契约与 token 控制；073-A0 为其硬门。

本轮未做：任何迁移、写库、删除、CI 变更、074 执行。工作树中的并行会话未提交改动未触碰、未计入本卡完成度。

## 2026-12-04 — rev 2：并入 074／075 并销号

用户指令：合并 074／075 到 073，创建对应补遗 specs 四件套，销号 074／075；计算 073 的并行性、完备性、无依赖性并补遗；给出先实施谁、并行谁、怎样收尾。

本轮完成：

1. **并入 074**：原 074 的 35 个执行单元全部进 073-I（I0 前置、I1–I27 27 波、I28 W2、I29–I33 W4、I34 回传）；执行面压缩为 `i-az-sweep.md`；074 目录删除（销号），git history 保留。
2. **并入 075**：原 075 的 B1–B3＋收口进 073-H（H1–H4）；H0（484 条分诊＋L257 修复）已完成，证据迁入 `bin/p11_triage.py` 与 `results/p11-*`；075 目录删除（销号）。
3. **重排收尾**：原 073-H（收尾）改名 073-Z（Z1–Z8）；组序为 A–I＋Z，最后一组 Z 是收尾、全量复核与结束补遗。073 合计 **108** 个执行单元。
4. **补遗四件套**：新建 `specs/076-073-supplement/`（spec／tasks／plan／execution-log）＋ `results/parallelism-completeness-2026-12-04.md`，记录并入映射、并行性、完备性、依赖闭合、补遗项与实施顺序。
5. **销号**：`specs/074-az-sweep-execution/`、`specs/075-alias-fragment-cleanup/` 删除；`specs/README.md` 不再列 074／075；071 头注改指 073（含 I 组）。

本轮未做：任何迁移、写库、删 Python、CI 变更、27 波执行；只做卡、映射、销号与补遗分析。

## 2026-12-04 — 十项待裁裁定

用户逐项裁定（详见 `specs/076-073-supplement/results/rulings-2026-12-04.md`）：

- DC-1 **A**：扩 TBX profile v2，`quotation` 类型，≤200 条，另立 ADR。
- DC-2 **C**：`baseline/citations/` 正本＋`specs/060` q1-cite 只读镜像。
- DC-3 **12 词**。
- T050 **B**：人名条目无概念层，profile 登记例外；4,935 条占位串不改。
- P11 **A**：新谓词硬门 0 命中＋旧 P11 影子一个发布周期。
- shared **A**：归属包含包（goedel／set-theory），引用包只留跨包链接。
- bundle **C**：`baseline/catalog.json` 正本＋`baseline/bundles.json` 只读投影。
- 任务账 **A**：兼容层＋全量回填 1,873 件＋验证后移除 `zh_doc`。
- TBD-00 **销项**：确认无此需求。
- EP-05／EP-06 **注销**（2026-12-04）：用户决定不再执行；保留历史阻塞记录与 schema，不作为 070／073 欠账。

以上裁定已写入 073 spec §6、任务书对应任务与 076 补遗；执行前仍须按批批准开工／写库／release／ADR。

## 待批

- 073-A 各批开工批准；073-I 写库批次批准；A4.2 release 对外发布批准；H1 P11 判据 ADR 批准。
- DC-1／DC-2／DC-3、T050、shared 归属句、`bundle` 落点、任务账契约仍待裁。
- T037 术语在线四件待有效会话恢复后复评；A4.3 的 4 周净构需日历时间。
