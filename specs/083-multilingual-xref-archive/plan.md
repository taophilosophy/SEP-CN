# 083 实施计划（plan）

> 配套：任务书 `spec.md`（rev 25）／清单 `tasks.md`／日志 `execution-log/`。
> 083 是 073 的**子任务**（`specs/073-residual-consolidation/ren-wu-shu-073.md` §13 登记），**不计入 073 的 119 单元**，不改变 073 的六道验收与判定权。

## 1 阶段总览（P0–P5，任务书 §4 原定）

| 阶段 | 内容 | 判据 | 产物 | 状态 |
| --- | --- | --- | --- | --- |
| P0 裁定 | 回答 §6 Q1–Q7，确认准入释义、他译纳入、版权分层、位置与编号 | 用户逐条批准 | `spec.md` §9 裁定表 | **完成**（2026-12-22 18:17，Q1–Q7 全批） |
| P1 全量探查 | 按语种建候选账（俄、葡、波斯、日、土、中他译；意法西德韩专项） | 候选账带来源/机构/人证/许可/证据 URL | `results/p1-2026-12-22.md`、`results/sif-audit-2026-12-22.json` | **完成**（SIF 42 册全量；philosophy.ru/brickofknowledge/Qoqnoos/Oöncül 留 pending） |
| P2 试金石 | 3–5 件跨语种跨载体样本：俄网页／葡 PDF／日期刊／波斯书目／中他译 | 每件：署名与单位、许可、版次、规范化、哈希、节级对应、疑点探测 | `results/p3-acceptance-2026-12-23.md` | **完成**（三件通过：pt cognitive-science、ja moral-responsibility、zh locke-personal-identity） |
| P3 试金石验收 | 每件逐项核对；样本不过即停（ADR-0039） | 来源与条目 `admitted`；规范化幂等；哈希可复算；0 违规；无版权越界 | 同上 | **完成** |
| P4 批量归档 | 按语种/来源分批抓取 | 每批先报数量与名单经批准 | `baseline/xref/catalog.jsonl`（320）、`texts/`（257）、`evidence/` | **完成**（SIF 230＋他译 88＋日 1＋…） |
| P5 接口与门禁 | 落地布局登记、ADR、`sep xref` CLI 与 `check xref` 门禁；校对使用规则 | `sep check xref` 0 违规；`--list-gates` 29 门含 `xref` | `rules/adr/0132-…`、`baseline/xref/README.md`、`sep-core/src/xref.rs` | **完成** |

## 2 扩展阶段（Q8–Q28 裁定后追加）

| 阶段 | 内容 | 判据 | 产物 | 状态 |
| --- | --- | --- | --- | --- |
| P6 段落对齐 | 中文 35 条按 `en/` 段落级 0 信任对齐＋质量标记 | `align.jsonl` 每行双 SHA-256 可复算 | `align/align.jsonl`（3,805→3,836）、`quality.jsonl` 377、`quality-review` 1,066→legacy | **完成**（详见 `p6-align-full`） |
| P7 原文标准化与句子差异 | 按译本所据版次抓 SEP 归档、清洗归一、与 `en/` 逐句比 | §13.4：`src/` 有对应结构化文件；`diff` 覆盖；`scope` 可复算 | `src/*/*.jsonl`（254/255）、`src/manifest.jsonl`、`diff/items/`（245 片，164,492 句对）、`align/scope.jsonl` 501 段 | **完成**（`p8`/`p10` 报告） |
| P8 三表交叉 | 术语/人名/目录候选与 `terms.tbx`、`persons.tbx`、`SUMMARY.md` 比对 | 只交 073 写队列、不写 TBX | `align/lex.jsonl` 3,306、`lex-tbx.jsonl` 3,311、`p6-lex-tbx-conflicts.tsv` 47 | **完成** |
| P9 去重与不合格清理 | 同译者同译文只留一份；pending/rejected 只留元数据＋`refetch_policy` | `catalog` 无 admitted 重复；非 admitted 无 `archive_path` | `catalog.jsonl` 320（admitted 257/pending 50/rejected 13 含 3 duplicate） | **完成**（`dedup-2026-12-23.md`、`purged.tsv`） |
| P10 机械准确层 | 段覆盖、数字年份、术语/人名冲突、未译长串、比例异常 | 35 条中文逐条可复算 | `eval/accuracy-proxy.jsonl` 35 行 | **完成**（`p12`） |
| P11 中文全篇通读 | 35/35 逐段全篇通读（`paras_read = paras_total`） | 60 份台账、1,621→1,738 条 issues 闭合 ref-errata | `eval/read-through.jsonl`、`eval/issues/*.tsv`、`ref-errata.tsv` | **完成**（中文 35/35，5,855 段） |
| P12 非中文索引与分档 | `para-index-nonzh.jsonl`（222 条 61,948 段）、`ratio-bands.json` | 校准论证留档 | `align/para-index-nonzh.jsonl`、`eval/ratio-bands.json` | **完成**（`p13`） |
| P13 葡文通读 | 按册分批逐段全篇通读（Q18 逐段判据） | 每批 `paras_read=paras_total`、issues 进 ref-errata | `p14`（13 条）、`p15`（12 条）、第三批 6 条（A/B/C 组）、第四批 4 条（liberalism 等） | **进行中 35/221**（余 186 条） |
| P14 Q21-B 四条按 src 重建对齐 | education-philosophy／impartiality／qualia／metaphysics 改用 `src` 版次 | 新 `align_mode=src-edition`；`len_ratio` 与 `en/` 同量级 | `sep xref src-fetch`／`align` 两子命令、`results/p16-q26-2026-12-24.md` | **完成**（`c5f6887e`／`72be4e30`） |
| P15 Q27 评分器与 60 条试算 | §17 七维评分；先 60 条验证公式可复算 | 每维 `basis`＋`missing` 显式；分层用 `normalized_total`（§17.4） | `sep xref score`、`eval/score.jsonl`、`spec.md` §17.4、`results/p17-score-2026-12-25.md` | **完成**（60 条：ex 8／sss 7／ss 5／s 12／a 19／b 7／c 2） |
| P16 质量口径收口（F1） | `quality.jsonl` 377 与 `quality-review.jsonl` 1,066 两层澄清 | 保持 377 为唯一现行口径；旧 review 归档 legacy | `p6-align-full` §8、`quality-review-legacy-2026-12-24.jsonl` | **完成**（`5d5a5ff1`） |
| P17 完整评价（Q17 一版到位） | 全 257 条通读完成后一次生成 `score.jsonl`＋评价书 PDF | 分层名单与 `score.jsonl` 一致；PDF 与 HTML 母版同源同版 | `eval/score.jsonl`（257）、`results/评价书.pdf` | **未开始**（须待 191 条通读完成） |
| P18 四件套收口 | 补 plan／tasks／execution-log | 三件落盘 | 本文件、`tasks.md`、`execution-log/` | **完成**（2026-12-25） |

## 3 依赖关系

```
P0 裁定 → P1 探查 → P2/P3 试金石 → P4 批量归档 → P5 接口门禁
                                      ↓
        P6 对齐 + P7 标准化/句差 + P8 三表 + P9 去重 → P10 机械层
                                      ↓
        P11 中文通读(完成) ──→ P13 葡文通读(31/221) ──→ P17 完整评价书
        P12 非中文索引 ─┘                │
        P14 Q21-B 四条重建 ──→ P15 评分器/试算 ──→ P17
```

## 4 约束（不变）

- 非目标：不改 `zh/`、`en/`、`html/`、`zh/SUMMARY.md` 与正文冻结面；不运行机翻；不自动对齐。
- 边界：083 不手改两表、不写 TBX；外译本不得抄入正文或以译本替代 `en/`。
- 版次纪律：译本所据版次显式记录；跨版次只按节标题对应；冲突以 `en/` 为准（勘误走 `en-errata`）。
- 校验：`sep check xref` 0 违规、`sep check --all` 29/29、`cargo test --lib xref::tests` 15/15。

## 5 现行计数快照（2026-12-25）

| 项 | 数 |
| --- | ---: |
| catalog 总记录 | 320（admitted 257／pending 50／rejected 13） |
| admitted 按语种 | zh-Hans 35／pt 221／ja 1（去重后 248 词条） |
| src 标准化（新抽取器 2026-12-24.4） | 254/255（1 条 unknown） |
| 句差 | 245 片／164,492 句对（254/257） |
| scope 排除 | 501 段／31 条 |
| 质量标记 | 377（六类）；review 1,066 归档 legacy |
| 通读 | **70/257**（中文 35/35＋葡文 35/221；段 13,549→14,285） |
| issues | 2,185 行；`ref-errata` 2,156 行（073-errata 1,888／083-repair 267／en-errata 1） |
| score 试算 | 60 条（`normalized_total` 分层） |
