# P6 段落级 0 信任对齐：全量结果与复核记录

- 日期：2026-12-23
- 任务：083（073 子任务，见 `specs/073-residual-consolidation/ren-wu-shu-073.md` §13）
- 范围：`catalog.jsonl` 中 `lang=zh-Hans` 且 `admitted` 的 **35 条**（原计划 3 条试点扩至全部）
- 底本：`en/<letter>/<slug>.md`（唯一正确性依据）
- 输出：`baseline/xref/align/{align,quality,quality-review,lex,lex-tbx}.jsonl`
- 复算：`python C:/Users/ykla/AppData/Local/Temp/wx083/{align_v2,review_q,tbxcmp2}.py`（脚本为过程工具，未入库；规则见 §7）

## 1 复核发现的正文结构缺陷（已修）

0 信任原则下先查译本自身质量。复核发现 **10 条**归档正文的段落结构在抽取阶段损坏，已全部修复并重算 `norm_sha256`：

| 条目 | 症状 | 处置 | 段落数 |
| ---- | ---- | ---- | ----: |
| consequentialism-rule | 全文压成 1 行（25,765 字） | 重抓原文，按 `p/section/li` 块重建 | 185 |
| reasons-agent | 同上（34,881 字） | 同上 | 270 |
| liberty-positive-negative | 同上（24,171 字） | 同上 | 104 |
| hedonism | 同上（28,992 字） | 同上 | 179 |
| impartiality | 同上（58,775 字） | 同上 | 413 |
| epistemology | 同上（44,227 字） | 同上 | 346 |
| metaphysics | 部分合并（单行 11,660 字） | 同上 | 184 |
| education-philosophy | 0 段（段落用单换行，未被 `\n\n` 切分） | 重抓原文重建 | 187 |
| meritocracy | 单块平文本 + 前半丢失（原文件两段正文只取到后段） | 拼接两段、按内联节标题与句读恢复 | 50 |
| mohism / mohist-canons / school-names | PDF 古籍引文按排版折行切成 ≤45 字碎片（318／220／240 段） | 合并碎片为整段（未改字句） | 218／186／146 |

另剥离 **35 段前置元信息**（刊载说明、译者行、「首次发表于」行、目录行），标 `mapping=front-matter`，不参与正文对齐——此前这类段落被当作正文首段，导致整条错位（justice 为例）。

## 2 对齐结果（35 条全量）

| 指标 | 数值 |
| ---- | ----: |
| 对齐行 | 4,611 |
| `mapping=one-to-one` | 2,145 |
| `mapping=merged`（中文合段） | 1,793 |
| `mapping=anchor`（术语括注锚定） | 638 |
| `mapping=front-matter` | 35 |
| `confidence=high` | 3,063 |
| `confidence=low` | 1,548 |

方法：
1. 英文底本按 `#` 切节，中文按编号标题（`\d(\.\d)*`，长度 ≤42 且无句号）切节；
2. 节配对优先按编号；编号命中率 <60% 或中文节数 < 英文节数 40% 时回退为**全文段序**；
3. 段配对用**术语括注锚定**（中文「（English）」的英文串在英文段中命中即锁定，单调递增），未锚定区间按剩余跨度比例分配；
4. `len_ratio = 中文字符 / 英文该跨度字符`，仅作**异常提示**，不作正确性判定。

## 3 质量标记与自动复核

`quality.jsonl` 共 **1,066** 条；`quality-review.jsonl` 逐条给出 `verdict`（不改原标记，独立存放）：

| 类型 | 条数 | 复核结论 |
| ---- | ----: | ---- |
| `ratio-low` | 622 | 合段效应 312／短段 85／**需人工 225** |
| `references-not-translated` | 157 | 接受省略（工具与文献节） |
| `ratio-high` | 129 | **需人工**（译注／衍文／合段） |
| `section-unmatched` | 70 | **需人工**（合节或漏节） |
| `section-extra` | 40 | **需人工**（中文多节或列表项误判） |
| `paragraph-count` | 31 | 合并，非漏译 |
| `no-zh-headings` | 16 | 结构确认（译本无编号节标题） |
| `coverage-partial` | 1 | 需人工（疑似选译） |

合计 **需人工复判 465 条**（`needs-human-*`），其余 601 条判为映射效应／接受省略／结构确认。**本轮不把任何 `ratio` 异常直接当漏译**，也不据此改 `zh/`。

抽样核对（原文与译文并列）暴露的真实问题类型：
- 结构错位（已由 front-matter 剥离修复）；
- 中文节少于英文节时，尾部 `Academic Tools／Related Entries` 未译（接受省略）；
- 中文一段合并英文 2–4 段（`merged`，常态）；
- 少数条目中文正文覆盖率显著低（如 `ancient-soul` 0.09，选译）。

## 4 词条候选与两表比对（交 073 写队列）

`lex.jsonl` **3,306** 条：person 2,136、term 894、toc 281；term 中 `zh_quality=clean` 415、`weak` 427（括注前为长句／否定短语的不可靠切片）。

与 `baseline/termbase/terms.tbx`（10,030 条）／`persons.tbx`（4,935 条）逐条比对，`lex-tbx.jsonl` 结论：

| verdict | term | person |
| ---- | ----: | ----: |
| `tbx-absent`（两表无此 key，新候选） | 778 | 2,105 |
| `tbx-consistent`（译法一致，含 TBX 别名） | 63 | 5 |
| `tbx-conflict-high`（译法冲突，切片可靠） | 17 | 1 |
| `tbx-conflict-low`（切片不可靠，仅供参考） | 36 | 2 |
| `lex-no-zh`（TBX 有译名，候选无中文） | — | 17 |
| `tbx-no-zh`（TBX 无中文译名） | — | 6 |

冲突清单 `p6-lex-tbx-conflicts-2026-12-23.tsv`（47 行）。**高置信度 18 条**中，经人工复看，真冲突 11 条（其余 7 条为句子片段误切片）：

| 词条 | 译文用词 | TBX 现行 | 判定 |
| ---- | ---- | ---- | ---- |
| Nel Noddings | 奈尔·诺丁斯 | 内尔·诺丁斯 | 人名译法不一致 |
| morally responsible | 负道德责任 | 负有道德责任 | 术语不统一 |
| obligation | 责任 | 义务 | 义务／责任混用 |
| political obligation | 政治责任 | 政治义务 | 同上（条目主题词） |
| league of nations | 国家联盟 | 国联 | 专名通行译法 |
| utilitarianism | 效益主义 | 功利主义 | 两派译名并存，需裁定 |
| Luminosity | 透明性 | 发光性 | 知识论术语 |
| property | 财产权／财产 | 属性｜性质 | key 多义，需分义项 |
| entity | 本体 | 实体 | 形而上学用语 |
| abstract objects | 抽象实体 | 抽象对象 | 术语 |
| a reference frame | 参照系 | 参考系 | 术语 |

处置：**083 不改两表、不写 TBX**；以上交 073 写队列裁定（见 §6）。

## 5 残余与边界

- 对齐是**启发式**：`merged`／比例分配的存在意味着 `p_id` 不是严格句对句映射；交叉校对时须以 `en_sha256` 定位原文段，而不是仅凭 `p_id`。
- 465 条 `needs-human-*` 尚未逐条人工定论；其中 `ratio-low` 225 条最可能藏真漏译，建议按「条目 × 连续区间」批量复判（连续多条同节更可能是合节而非漏译）。
- `coverage-partial` 仅 1 条（ancient-soul），其余条目中文字符比 0.17–0.51，属正常压缩＋未译文献节，不判选译。
- 非中文译本（pt／ja／ru）**不参与**中文质量判定，只作结构与术语参照。

## 6 交 073 的接口（不写库）

| 交付 | 位置 | 073 动作 |
| ---- | ---- | ---- |
| 术语／人名冲突 | `results/p6-lex-tbx-conflicts-2026-12-23.tsv`（47 行） | 写队列逐条裁定；`tbx-conflict-high` 优先 |
| 新候选（absent） | `align/lex-tbx.jsonl`（2,883 条） | 按 073 入册门槛过滤，不合者留池 |
| 质量问题 | `align/quality-review.jsonl`（465 条需人工） | 校对队列按条目领单 |
| 目录候选 | `align/lex.jsonl` `kind=toc`（281 条） | 与 `zh/SUMMARY.md` 对照 |

## 7 复算口径

- `align.jsonl` 每行双 SHA-256（英文跨度／中文段），可逐行复算；
- `quality.jsonl` 依据 `align.jsonl` 的 `len_ratio`／`en_span`／`en_chars`／`zh_chars`，阈值：`ratio<0.08 且 en≥200 且 zh<25` 记 `ratio-low`；`ratio>1.15 且 en≥120` 记 `ratio-high`；
- `quality-review.jsonl` 的 `verdict` 规则见文件内 `basis` 字段（逐条留依据）；
- `lex-tbx.jsonl` 的 key 归一化：小写、去冠词、去括注；TBX 别名解析「亦作」「又作」「或译」与「；」多值。

## 8 口径更正（2026-12-25，F1 收口）

**本报告 §3 的「`quality.jsonl` 共 1,066 条」是笔误**，实际是两层不同的表：

| 表 | 行数 | 含义 |
| --- | ---: | --- |
| `align/quality.jsonl` | **377** | 质量标记本体（🟡／⚪，六类） |
| `align/quality-review.jsonl` | **1,066** | 上述标记的逐条复核结论（`mapping-merged`／`needs-human-*` 等） |

两表是「标记 → 复核」的派生关系，不是同一批数据的两份副本。§3 的 1,066 应读作 review 层行数。

### 8.1 为什么不重算 `quality.jsonl`

2026-12-25 为把 `quality` 统一到当前阈值口径，新增 `sep xref align --quality-only`（Rust，已过单测），但**与原 377 条无法逐条等价**——旧生成脚本（`p6-align-full` 执行期的临时脚本，未入库）对三处细节未完整文档化：

1. 中文译文常**一行一段**（非空行分段）；
2. 中文节标题点号后**可无空格**（`1.心理享乐主义`）；
3. 通篇无编号节标题的译本（`aesthetic-judgment`、`ancient-soul` 等纯段落译文）如何处理节级判定。

9 轮反推仍未收敛（新产 394 条，`paragraph-count` 39 vs 原 4；`section-unmatched` 36 vs 原 19），故按用户 2026-12-25 裁定**停止重算**：

- `quality.jsonl` 保持原 **377** 条为唯一现行口径（§17「结构可对齐性」维度据此）；
- `quality-review.jsonl` 归档为 `quality-review-legacy-2026-12-24.jsonl`（1,066 行，保留为历史复核凭证）；
- `align --quality-only` 保留为工具能力（代码与单测在库），**本轮不用于改写数据**。

> 教训：质量标记的口径规则必须与生成脚本同批入库，否则重对齐后无法复算。
> 本次反推 9 轮的根因即「口径只在临时脚本里」。
