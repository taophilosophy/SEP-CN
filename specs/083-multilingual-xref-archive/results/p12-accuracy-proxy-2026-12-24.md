# P12 机械准确代理层（中文 35 条，2026-12-24 11:00）

> 对应 §17/Q13 机械层：段覆盖率、数字／年份集合、术语／人名冲突、未译长串、比例异常。数据 `baseline/xref/eval/accuracy-proxy.jsonl`，逐条可复算；本层结论不与人工通读合并为单一「准确性分」。

## 1 方法

- 段覆盖：`align.jsonl` 的 `zh_first/zh_span` 并集 ÷ 正文段数（`seg_zh`）。
- 年份／数字：先从两侧文本剔除括注（圆括号／方括号／中文括号，迭代至稳定），再取年份（1500–2099）与数字（整数／小数／百分号）集合，算召回。
- 术语／人名冲突：`lex-tbx.jsonl` 的 `tbx-conflict-high`／`-low` 计数（高置信才进 flags）。
- 未译长串：中文正文中连续 ≥25 个拉丁字母的串（不含引文括注内的短名）。
- 比例异常：`len_ratio < 0.08` 或 `> 2.0` 的正文对齐行计数。

## 2 逐条指标

| item | 段 | 覆盖 | 年召回 | 数召回 | 长串 | 术语高 | 人名高 | 比例异常 | flags |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| adorno | 216 | 1.00 | 0.94 | 0.95 | 0 | 0 | 0 | 14 | ratio_outliers>10 |
| aesthetic-judgment | 105 | 1.00 | 0.21 | 0.38 | 0 | 0 | 0 | 4 | year_recall<0.9,number_recall<0.85 |
| al-farabi | 43 | 1.00 | 0.17 | 0.14 | 0 | 0 | 0 | 1 | year_recall<0.9,number_recall<0.85 |
| altruism | 143 | 0.81 | 0.75 | 0.96 | 0 | 0 | 0 | 1 | coverage<0.9,year_recall<0.9 |
| ancient-soul | 18 | 1.00 | 0.03 | 0.02 | 0 | 0 | 0 | 4 | year_recall<0.9,number_recall<0.85 |
| concepts | 125 | 1.00 | 1.00 | 0.14 | 0 | 0 | 0 | 4 | number_recall<0.85 |
| consequentialism-rule | 152 | 0.93 | 0.26 | 0.48 | 0 | 0 | 0 | 8 | year_recall<0.9,number_recall<0.85 |
| education-philosophy | 185 | 1.00 | 0.89 | 0.62 | 0 | 0 | 1 | 15 | year_recall<0.9,number_recall<0.85,ratio_outliers>10,tbx_conflict_high |
| epistemology | 327 | 1.00 | 1.00 | 1.00 | 0 | 1 | 0 | 67 | ratio_outliers>10,tbx_conflict_high |
| hedonism | 173 | 1.00 | 1.00 | 1.00 | 0 | 0 | 0 | 2 | — |
| impartiality | 410 | 1.00 | 1.00 | 1.00 | 0 | 0 | 0 | 6 | — |
| justice | 132 | 0.64 | 1.00 | 0.95 | 0 | 1 | 0 | 0 | coverage<0.9,tbx_conflict_high |
| legitimacy | 333 | 0.95 | 1.00 | 0.94 | 0 | 3 | 0 | 7 | tbx_conflict_high |
| liberty-positive-negative | 90 | 1.00 | 0.08 | 0.07 | 1 | 1 | 0 | 5 | year_recall<0.9,number_recall<0.85,tbx_conflict_high |
| locke-moral | 129 | 0.91 | 0.17 | 0.27 | 0 | 0 | 0 | 4 | year_recall<0.9,number_recall<0.85 |
| locke-personal-identity | 152 | 1.00 | 0.07 | 0.06 | 0 | 1 | 0 | 2 | year_recall<0.9,number_recall<0.85,tbx_conflict_high |
| locke-political | 72 | 1.00 | 0.02 | 0.02 | 0 | 0 | 0 | 0 | year_recall<0.9,number_recall<0.85 |
| meritocracy | 49 | 1.00 | 1.00 | 0.97 | 0 | 0 | 0 | 5 | — |
| metaphysics | 160 | 1.00 | 1.00 | 0.82 | 0 | 0 | 0 | 7 | number_recall<0.85 |
| mohism | 216 | 1.00 | 0.03 | 0.07 | 0 | 0 | 0 | 26 | year_recall<0.9,number_recall<0.85,ratio_outliers>10 |
| mohist-canons | 186 | 1.00 | 1.00 | 0.97 | 0 | 0 | 0 | 31 | ratio_outliers>10 |
| moral-dilemmas | 95 | 1.00 | 0.03 | 0.05 | 0 | 0 | 0 | 4 | year_recall<0.9,number_recall<0.85 |
| perfectionism-moral | 147 | 0.80 | 0.00 | 0.25 | 0 | 0 | 0 | 0 | coverage<0.9,year_recall<0.9,number_recall<0.85 |
| political-obligation | 241 | 1.00 | 1.00 | 0.96 | 0 | 1 | 0 | 5 | tbx_conflict_high |
| property | 185 | 0.96 | 0.33 | 0.58 | 0 | 2 | 0 | 8 | year_recall<0.9,number_recall<0.85,tbx_conflict_high |
| public-reason | 121 | 0.81 | 1.00 | 1.00 | 0 | 1 | 0 | 1 | coverage<0.9,tbx_conflict_high |
| qualia | 116 | 1.00 | 1.00 | 1.00 | 0 | 0 | 0 | 1 | — |
| rawls | 310 | 0.89 | 1.00 | 1.00 | 0 | 0 | 0 | 10 | coverage<0.9 |
| reasons-agent | 262 | 1.00 | 1.00 | 1.00 | 1 | 1 | 0 | 9 | tbx_conflict_high |
| rule-of-law | 207 | 1.00 | 1.00 | 1.00 | 0 | 0 | 0 | 13 | ratio_outliers>10 |
| school-names | 144 | 1.00 | 1.00 | 0.90 | 0 | 0 | 0 | 29 | ratio_outliers>10 |
| school-salamanca | 179 | 1.00 | 0.77 | 0.66 | 0 | 2 | 0 | 4 | year_recall<0.9,number_recall<0.85,tbx_conflict_high |
| time | 148 | 0.84 | 0.07 | 0.25 | 0 | 2 | 0 | 5 | coverage<0.9,year_recall<0.9,number_recall<0.85,tbx_conflict_high |
| toleration | 124 | 0.96 | 1.00 | 1.00 | 0 | 0 | 0 | 3 | — |
| wang-yangming | 134 | 1.00 | 1.00 | 1.00 | 0 | 1 | 0 | 7 | tbx_conflict_high |

## 3 判读（重要）

1. **年份／数字召回低不等于误译**。译本普遍省略参考文献与文内引证年份，且部分条目所据版次早于 `src` 当前文本；低召回首先反映「引文未译／版次漂移」，须按 `issues/*.tsv` 与 `src` 复核后才可定性。16 条 `year_recall<0.9`、17 条 `number_recall<0.85` 均属提示级。
2. **覆盖 <0.9 的 6 条**（justice 0.64、perfectionism-moral 0.80、public-reason 0.81、altruism 0.81、time 0.84、rawls 0.89）源于合并行与 `unaligned` 段，不代表漏译；逐段人工判据已在通读单。
3. **术语高置信冲突 17 条／人名 1 条**，分布于 13 条；全部已在 `p6-lex-tbx-conflicts-2026-12-23.tsv` 与 `ref-errata` 登记，交 073 写队列裁定。
4. **比例异常集中在 SIF 双语卷**（mohism 26、mohist-canons 31、school-names 29）与 `epistemology` 67：前者因英中混排／拼音断裂，后者因粗粒度合并行，均已在对应 issues 说明。
5. **35 条均标 `refs_untranslated`**：文献节省略是这批公众号译文的共性，按 §17 完整性维度扣分而非按准确度扣分。

## 4 交付状态

- `eval/accuracy-proxy.jsonl`：**35／257 条**（中文全覆盖；葡文 221＋日文 1 待建）。
- 本层不生成「准确性分」；与人工层并列进入 §17 评分与分层名单。
