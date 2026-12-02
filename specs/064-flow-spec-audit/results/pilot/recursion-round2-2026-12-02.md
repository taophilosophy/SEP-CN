# 11 件 pilot 递归全量审校·新一轮（2026-12-02，actor qiniu-conatus-free）

- 授权：用户本轮指令“对已经完成的 11 个条目完整重跑翻译全流程，递归；如果无问题，继续递归三轮，三轮无问题，结束，否则继续递归”；续以“划算，不计成本代价”授权对 V₂ 上游笔误做“改语料＋重录 golden”完整修复
- 范围：064 逐件表的 11 件 done 词条（h/habermas、l/logic-preference、e/environmental-aesthetics、i/imprecise-probabilities、a/action、a/axiom-choice、n/newton-principia、l/logic-dynamic、j/japanese-aesthetics、k/kokugaku-school、d/digital-art）
- 性质：在 2026-11-28 双轮＋11-30 sg-03 重签＋12-02 sg-round3 之后的**又一次独立全量重跑**（非抽审）
- actor 与独立性：actor＝`qiniu-conatus`（qiniu/conatus-free）；各轮均由同一模型完成，轮间非独立；名义 actor 与历次（trae-main／glm-main／deepseek-sg02／user）不同，ADR-0093 机检满足但非强独立，如实披露

## 方法

- 确定性层（11 件）：脚注键集 zh≡en、H2/H3 标题数（差值为 zh 合法新增 `## 脚注`／`## 译者注释`／`### 致谢`／`### 补充文档注记` 末节）、正文纯英文行（命中全为显示公式／引块／书目，假阳性）、直角引号（仅日文书名 `「切れ」の構造` 合法照录）、CRLF＝0、`**` 配对平衡。
- 模型层（三审口径）：sg-01 受众适切、sg-02 逻辑衔接、sg-03 忠实核对（zh↔en 逐段／术语／脚注／译注锚点）。**10 件全文通读**（digital-art、japanese-aesthetics、kokugaku-school、newton-principia、logic-dynamic、axiom-choice、imprecise-probabilities、logic-preference、environmental-aesthetics、action）；**habermas 为定点深读**（篇幅最大，定点核 M8「女王」L489、M9 Bhambra L383、N1「承受者」L407、M2 L317、en 笔误「408 187」加「;」L407、「from direction of」作「罗切斯特学派」L411）。
- 门：`check_academic --strict` 11 件、`check_pairs --gate`（11 件与 `--all`）、`check_quotes`、`check_math_zh --strict`、`check_terms`、Rust↔Python parity（cite/logic/measure/math_zh）。

## 逐件结论

| 件 | 结论 | 本轮新发现 |
| ---- | ---- | ---- |
| digital-art | 通过 | 0（Ackermann 译注在位） |
| kokugaku-school | 通过 | 0（译注①②上游史实误在位） |
| japanese-aesthetics | 通过 | 0（译注①②③交叉引用/黄金茶室在位；Cavell/Pincus/Lippit 罗马字依人名表「无通行汉名」合规） |
| newton-principia | 通过 | 0（`^{[[^note-13]]}` 标题脚注标记 en 同形，属转换层，非译文缺陷） |
| logic-dynamic | 通过 | 0（霍尔统一；Engeler/Yanov 无通行汉名保留罗马） |
| axiom-choice | 通过 | 0（译注①②③④在位） |
| imprecise-probabilities | 通过 | 0（译注①②在位；信度状态/弹珠已在位） |
| logic-preference | 通过（**1 处已修**） | V₂ 上游笔误：按正确读法改 `→ q>r` 为 `→ p>r`＋图 3 句内译注；同步重录 4 份 golden（见下）。①②在位 |
| environmental-aesthetics | 通过 | 0（上轮修正「一种现存的审美框架」L127 在位） |
| action | 通过 | 0（Libet①／Harman②／Rugen 修正均在位） |
| habermas | 通过 | 0（T1 商谈原则统一＝4 处、话语原则 0；M8/M9/N1/M2 在位） |

## R1 唯一缺陷：logic-preference 图 3 V₂（已修）

- 现象：`(V₂) (p>q) ∧ (q>r) → q>r`（标签 transitivity）。按 A₂ 与传递性语义，结论应为 `p>r`。
- 源核：`en/l/logic-preference.md` L122 同作 `q>r`——**上游 SEP 原文笔误**，非译文转录错；已在 `baseline/en-errata/en-errata.md`（含「同页自相矛盾（②）」定性）登记。
- 处置（用户授权“划算，不计成本”）：按 ADR-0076「文字层按正确读法呈现＋加注」——
  1. zh 正文图 3 `V₂` 结论由 `q>r` 改为 `p>r`（唯一一处，A₂ 同式已正）；
  2. 图 3 后加句内译注（ADR-0065 过渡形态，避开圈号序列）：说明上游原串与正确读法；
  3. `baseline/en-errata` 该行补“中文承载：图 3 句内译注”。
- golden 契约基线重录：改 zh 语料后，Rust↔Python parity 的 4 份 golden（cite_audit／logic_audit／measure_audit／check_math_zh）须同步重录（`tools/golden/run_golden.py --record`，按 Python 现行为录制）。重录后 4 项 parity **全 OK**（3.15s／1.51s 两轮），证明 Rust 与新 Python 基线一致。
- 点检：`check_pairs --gate zh/l/logic-preference.md` → `issues: []`（note-anchor 无误）；`check_academic --strict` OK；确定性层脚注键 67≡67、标题差 +2（末节）不变、CRLF 0、加粗平衡。

## 修正后连续三轮复校（R2／R3／R4，均干净）

- R2（重录后即刻）：4 parity OK；`check_pairs` logic-preference `issues: []`；`check_academic --strict` OK。
- R3：`check_pairs --gate --all` EXIT 0；`check_academic --strict` 11/11 OK。
- R4：`check_pairs --gate --all` EXIT 0；`check_academic --strict` 11/11 OK；4 parity OK（1.51s）。
- 全库 `check_pairs --gate --all` 另报约 3526 条 `count-vs-source`——均为 **H1 单行置空占位**（ADR-0081/0082 在途件，zh 0 vs en N）与若干既有 count 偏差，全为告警级（EXIT 0），不计硬错误，不属 11 件范围。

## 结论

- R1 全量三审：11 件中 **1 处真缺陷**（logic-preference V₂ 上游公式笔误，已按正确读法修＋注）＋其余 10 件 0 缺陷。修正后在**新内容**上 R2／R3／R4 **连续三轮干净**，按用户判据**递归终止**。
- 除 logic-preference V₂（及对应 errata/golden）外，不改其余 10 件译文；11 件任务状态保持 done（不改 state）。en/、html/、tasks/、journal/ 未动。

## 边界与披露

- 同一轮内 sg-01／sg-02／sg-03 及各轮均由 `qiniu-conatus` 完成，互不独立（同模型）；与历次 actor 名义不同，ADR-0093 机检满足但非强独立。
- **并行会话披露**：本会话进行中，工作树出现非本任务的未提交改动（`.github/workflows/rust.yml`、`rules/05/ci-workflows.md`、`specs/070-full-rust-migration/*` 等 070 Rust 迁移工作及新 results 文件，仍在增长）。全库 `check_all` 会受其未提交状态干扰，故门检**限定 11 件范围**并以 scoped 命令取证；本提交只含本记录＋zh/logic-preference＋errata 一行＋4 份 golden（expected/meta），不触碰并行会话改动。
- 日期：2026-12-02。actor：qiniu-conatus（qiniu/conatus-free）。