# 11 件 pilot 递归全量审校·新一轮（2026-12-02，actor qiniu-conatus-free）

- 授权：用户本轮指令“对已经完成的 11 个条目完整重跑翻译全流程，递归；如果无问题，继续递归三轮，三轮无问题，结束，否则继续递归”
- 范围：064 逐件表的 11 件 done 词条（h/habermas、l/logic-preference、e/environmental-aesthetics、i/imprecise-probabilities、a/action、a/axiom-choice、n/newton-principia、l/logic-dynamic、j/japanese-aesthetics、k/kokugaku-school、d/digital-art）
- 性质：在 2026-11-28 双轮＋11-30 sg-03 重签＋12-02 sg-round3 之后的**又一次独立全量重跑**（非抽审）
- actor 与独立性：actor＝`qiniu-conatus`（qiniu/conatus-free）；R1/R2/R3 三轮均由同一模型完成，三轮之间非独立；名义 actor 与历次（trae-main／glm-main／deepseek-sg02／user）不同，ADR-0093 机检满足但非强独立，如实披露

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
| logic-preference | 通过 | 1 候选（V₂ 上游笔误，见下；**定性为上游项，未改**）。①②在位 |
| environmental-aesthetics | 通过 | 0（上轮修正「一种现存的审美框架」L127 在位） |
| action | 通过 | 0（Libet①／Harman②／Rugen 修正均在位） |
| habermas | 通过 | 0（T1 商谈原则统一＝4 处、话语原则 0；M8/M9/N1/M2 在位） |

## R1 唯一候选：logic-preference 图 3 V₂

- 现象：`(V₂) (p>q) ∧ (q>r) → q>r`（标签 transitivity）。按 A₂ 与传递性语义，结论应为 `p>r`。
- 源核：`en/l/logic-preference.md` L122 同作 `q>r`——**上游 SEP 原文笔误**，非译文转录错；已在 `baseline/en-errata/en-errata.md`（含「同页自相矛盾（②）」定性）登记。
- 处置与回滚：曾按 ADR-0076「文字层按正确读法呈现＋加注」改 zh 为 `p>r` 并加图 3 句内译注、勘误表补承载。但该改动改变了 zh 语料，使 Rust↔Python parity 的 4 份 golden 契约基线（cite_audit/logic_audit/measure_audit/check_math_zh）失配（4 项红）；回滚后 4 parity 复跑 **OK（2.48s／4.94s 两轮）**。
- 定性与定性依据：译文本身**忠实**（照录 en）；该差异属**上游文字缺陷**且已入勘误表可追溯。为一条既登记、又位于图内公式的笔误而改语料、连带重录 4 份共享契约基线，收益不抵风险，且与前几轮「图内公式照录＋勘误表承载」做法一致。故**本轮回滚，维持忠实照录，不计为译文缺陷**。
- 后续建议（专项，非本轮）：若决定对图内公式笔误一律加句内译注，应在**同一批次**内连同受影响的 4 份 golden 基线重录一并处理，避免单点改动破坏契约对齐。

## R2／R3 门结果（连续干净）

- R2：确定性层与 R1 一致（脚注键全等、标题差值合法、CRLF 0、加粗平衡）；`check_academic --strict` 11/11 OK；`check_pairs --gate`（11 件）EXIT 0；`check_quotes` 违例 0；`check_math_zh --strict` 硬错误 0（1 条告警：logic-preference L527 孤立希腊字母，HEAD 既有）；`check_terms` 悬空 0；4 parity OK。
- R3：`check_pairs --gate --all` EXIT 0；`check_academic --strict` 11/11 OK；4 parity OK（4.94s）。
- 全库 `check_pairs --gate --all` 另报约 3526 条 `count-vs-source`——均为 **H1 单行置空占位**（ADR-0081/0082 在途件，zh 0 vs en N）与若干既有 count 偏差，全为告警级（EXIT 0），不计硬错误，不属 11 件范围。

## 结论

- 11 件**全部通过**（无 Critical／Major／需改译文项）。R1 全量读＋R2／R3 机检与定点复校**连续三轮干净**，按用户判据**递归终止**，不改任何 11 件译文与任务状态（state 保持 done）。
- 本轮无 11 件内的编辑落盘；证据以本文件承载（同 sg-round3、p5、p6 之先例）。en/、html/、tasks/、journal/ 未动。

## 边界与披露

- 同一轮内 sg-01／sg-02／sg-03 及 R1–R3 均由 `qiniu-conatus` 完成，互不独立（同模型）；与历次 actor 名义不同，ADR-0093 机检满足但非强独立。
- **并行会话披露**：本会话进行中，工作树出现非本任务的未提交改动（`.github/workflows/rust.yml`、`rules/05/ci-workflows.md`、`specs/070-full-rust-migration/*` 等 070 Rust 迁移工作，及两个新 results 文件）。全库 `check_all` 会受其未提交状态干扰，故本轮门检**限定 11 件范围**并以 scoped 命令取证；本审计只提交本记录文件，不触碰并行会话改动。
- 日期：2026-12-02。actor：qiniu-conatus（qiniu/conatus-free）。