# 073 实施计划（rev 3，2026-12-10；含 074／075 并入）

- 依据：`spec.md` rev 3、`ren-wu-shu-073.md` rev 3、`tasks.md` rev 7、`i-az-sweep.md`；补遗见 `specs/076-073-supplement/`。
- 上位：宪法、`rules/`、ADR-0034、ADR-0039、ADR-0102、ADR-0106、ADR-0112、ADR-0113。
- 本文件只定顺序、批次、检查点与回退；任务文本与验收以任务书为准，不复制数字。

## 1 依赖图

```text
A1 ─┬─> A2.7 ─┬─> A0 ─> I0 ─> I1…I27 ─┬─> I28
A5.2–A5.4 ────┘                       ├─> I29–I33
A5.7 ─────────────────────────────────┘
A2 ─> A3.1 ─> A3.2 ─> A3.3 ─> A3.4 ─┬─> Z1
A4.1 ─> A4.2（对外发布需批准）        │
A4.3（4 周滚动）──────────────────────┘
B1 ─> B2 ─> B3 ─> B4 ─> B5 ───────────┐
C1／C2／C3 ───────────────────────────┤
D1 ─> D2；D4 ─> D3 ─> D5 ─> D6 ─> D7 ─┤
E1／E2／E4 ─> E5；E3 ─> F1 ─> F2 ─> F3 ┤
A5 ─> G1 ─> G2 ───────────────────────┤
H1 ─> H2／H3 ─> H4 ───────────────────┤
I34 ──────────────────────────────────┤
                                      ▼
Z1 ─> Z2 ─> Z3 ─> Z4 ─> Z5 ─> Z6 ─> Z7 ─> Z8
```

- **A0 是 I 组唯一硬门**；A0 未签，I 组不得开工。
- **B–H 并行面**：B（TBX）、C（064）、D（关系）、E（池）、F（引文）、G（重评）、H（P11）在各自 A 前置完成后可并行读取与起草；写 TBX 单线程。
- **Z 是唯一收尾面**：Z 依赖 A–I 全部与 I34 回传；Z 组内部串行。

## 2 并行分组

| 波次 | 可并行单元 | 串行约束 |
| ---- | ---- | ---- |
| P1 | A1／A2（部分）／A5（部分） | `termbase` 与 `checks` 共享面串行提交 |
| P2 | A3（等 A2）／A4（独立）／B／C／D／E／G1／H（等 A3.4） | 写 TBX 单线程；`zh/SUMMARY.md` 与 H 串行 |
| P3 | I 组 27 波 | 默认串行；只读抽取可按节并行，写库必须单线程 |
| P4 | Z 组 | 串行 |

**并行安全线**：
- 同一文件域只允许一个写者：`baseline/termbase/*.tbx`（A5／B／D／E／I）、`sep-core`（A2／A3／A4）、`zh/SUMMARY.md` 与 `sep check toc-titles` 复算面（原 `specs/059/recheck.py`，已迁 Rust；H）、CI（A3.4）。
- 读取可并行；写回必须经 manifest／写锁；同树串行提交。
- 不调用子代理（ADR-0034）；I 组交外部模型时仍守此约束。

## 3 批次

| 批 | 范围 | 出口判据 |
| ---- | ---- | ---- |
| P0 | 立卡 rev 2、074／075 销号、076 补遗四件套、索引 | 073 文件齐；074／075 删除；076 入库；`specs/README.md` 更新 |
| P1-A1 | A1.1–A1.10 | 关系／锚点／域／门禁／TSV 骨架／受控域表可跑 |
| P2-A2 | A2.1–A2.9 | 可迁项 parity；A0.0 复核＋对件删除（或消费者依赖登记）；T037 留项；term_harvest 可用 |
| P3-A5 | A5.1–A5.7 | 77 件账外 0 未判；bundle／发现／保真／compare／任务账／扩源可跑 |
| P4-A3 | A3.1–A3.4 | 77 测试＋2 golden 迁一件验一件删一件；195→0；25 门全 Rust；CI 无 Python；A3.2 只残项终验 |
| P5-A4 | A4.1–A4.4 | cli 拆分；release 首跑；4 周记录启动；mtime 保留期 |
| **GATE-A0** | A0 | 7 条全绿＋用户签“可开工” |
| P6-B | B1–B5 | 069 46 项清零或标阻塞 |
| P7-C | C1–C3 | 064 三项收口 |
| P8-D | D1–D7 | 52／27／511 三清单 0 未判 |
| P9-E | E1–E5 | 57,099 分层闭合 |
| P10-F | F1–F3 | 314／≤200／0 双登记 |
| P11-G | G1–G2 | 11 件重评；W8 回归 |
| P12-H | H1–H4 | P11 484 复算；新谓词 0 命中；075 无残留 |
| P13-I | I0＋27 波＋I28＋I29–I33＋I34 | 27／27 波；1,873 行；9,244 覆盖；人名终态 ≥767 |
| P14-Z | Z1–Z8 | 全量验证、文档、关闭、复算、提交 |
| P15-J（挂靠；不计入 121） | J 组＝083 并入执行（195 项葡文通读＋日文 1＋P17 完整评价＋逐批合并 issues） | **权威清单在 083 侧**（`specs/083-multilingual-xref-archive/tasks.md`），本卡 `tasks.md` J 组只记指针；每条须 `paras_read=paras_total`、写 issues TSV 并进 `ref-errata.tsv`；只读抽取可按册并行，写 `ref-errata.tsv` 单线程 |
| P16-085（挂靠；已移交 073） | 085 剩余：findings 清单、覆盖率升 ≥80%、剩余缺陷修复 | 已完成：CI fmt 拆独立 job＋golden 回放入 CI＋4 例 `retired`（`sep golden --all` 53／49／0／4 退役 exit 0）；交接记录 `results/085-handover-2026-12-25.md` |

- P1–P2 可并行读取；P3 依赖 A1／A2.7／A5；P4 依赖 A3.1；P6–P12 可在 A0 前后按各自前置启动；P13 等 A0；P14 等 P3–P13。A0.0 为删除前置，其结论先于任何对件 `git rm`。
- 写库类（A5／B／D／E／I）不得同时写 TBX；按 manifest 队列串行。

## 4 检查点

| 检查点 | 判据 | 红则 |
| ---- | ---- | ---- |
| A0.0 | “已替换未删”件 0 未复核；当前 parity＋消费者清单 | 回 A0.0 补；未复核件不得删 |
| A0 | 7 条全绿；基准钉；用户签 | I 组不开工；回 A 组补 |
| A2.7 | term_harvest 五路 parity；≥3 试金石 | I 组不开工；回 T036 |
| A3.2 | `git ls-files 'tools/*.py'` 为空；对件删除已随 A2／A3.1 完成或登记消费者依赖 | 回查未删净件与对件 parity 证据；不得为清零删未验收件 |
| A5.7 | 抽取扩源＋`from_supplement`＋锚点泛化 | I 组不开工；回 A5 |
| B1／B3／B5 | render parity／三次 parity／收口 | 不回退已切换；先回退演练 |
| D7 | ①②③ 0 未判 | 回 D1–D6 |
| E5 | 57,099 闭合 | 回 E1–E4 |
| F3 | 0 双登记；门可红可绿 | 回 F1／F2 |
| G2 | W8 四项全过 | 回 A5／G1 |
| H4 | `triage --check` 484；`check_summary` 硬 0；075 无残留 | 回 H1–H3 |
| I34 | 27／27 波；1,873 行；回传八项 | 回对应波；Z 不收口 |
| Z3 | 064／069／070／074／075 无未解释残留 | 不关闭 070 |
| Z7 | 独立复算全过；无未解释红项 | 不提交；回对应组 |

## 5 证据与独立复算

- 每组落 `results/<组>-*`；I 组落 `results/az/`、`tasks/manifests/`、`results/az-handback.md`；H 组落 `results/p11-*`；补遗落 `specs/076-073-supplement/results/`。
- 代码类：`cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo deny check`、`cargo fmt --check`、`cargo doc`。
- 内容类：TSV／diff／门禁输出／render 校验；数字给口径与日期。
- Z7 对基线、映射、各组验收、I 组回传、H 组 P11 做独立复算；不以卡内互证代替事实源（ADR-0039 §11）。

## 6 回退

| 风险 | 回退 |
| ---- | ---- |
| A 组代码改动破坏 CLI | 单批提交回退；`sep golden --all` 31/31＋`cargo test` 全绿再合 |
| 删 Python 超前 | 先补后删（ADR-0107）；A0.0 以当前 Python 复核＋对件验收全等即删（2026-12-10 裁定）；仍有消费者随迁移完成即删；保留 parity 分支；按单件提交 `git revert` |
| TBX 写回破坏登记册 | 按 B3 回退演练；`formerId`＋旧行保留；TBX／MD 双产物 |
| I 组写库冲突 | 并行只到 manifest；写库单线程；冲突即停 |
| P11 判据改错 | ADR 先行；`sep check toc-titles`（原 `recheck.py` 已迁 Rust）可按原谓词回退；旧谓词 484 逐条 class 保留 |
| 引文台账误建 | 独立目录，删除不影响 TBX；DC-2 未定不写 |
| 4 周净构未满 | 标“进行中”，不得宣称完成；Z1 只认记录 |
| release 首跑失败 | 失败即停；不降级 SPDX 版本；不伪造附件 |
| 标准虚标 | 只写“候选”；`sep check standards` 红即回退 |

## 7 完成判据

- 073 `spec.md` §0.3 全表满足；`tasks.md` 全部勾选或逐条标阻塞。
- A0 已签；I34 回传验收；A–I 各组 0 未解释红项；H4 P11 收口。
- `git ls-files 'tools/*.py'` 为空；`sep check --list-gates` 25 门全 Rust；`cargo test`／`clippy`／`deny`／`fmt`／`doc` 全绿；黄金 31/31。
- 069 46 项、064 3 项、070 30 项、071 36 项、074 35 单元、075 3 批次全部完成或显式留项。
- Z7 独立复算通过；`git log origin/main..main` 为空；工作树干净；CI 绿。
