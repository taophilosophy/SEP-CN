# specs/091 — mu-lu-s 全量评估（分类／题名／作者人名，联网逐条）

- 编号：`specs/091-mulu-full-audit`；立项日期：2026-12-31
- 状态：**已完成**（2027-01-01：评估 1877 行 → 用户批准 → 写回 → 门禁 33/33 全绿）
- 承办：主代理（ADR-0034）；**子代理只读切片当轮授权**（2026-12-31，见 §1 裁定 4）
- 上位：宪法、`rules/08-intent-first.md`、`rules/01-repository-structure.md`、`rules/03-terminology.md`、`rules/05/subagent-slice-contract.md`、ADR-0012、ADR-0022、ADR-0039、ADR-0078、ADR-0153

## 0 方向声明（rules/08 §1）

### 0.1 意图复述

用户 2026-12-31 指令（原话）：“不计成本代价，联网逐条评估目前mu-lu-s对词条的分类，词条本身、作者人名的翻译是否合理（同步到summary 及有关工具链），完成无遗漏，国际学术分类标准是什么？有问题问我，我乐意回答。有变动时，逐条呈报我，力求符合国内国际主流学术研究发现。”

转述：对 `zh/mu-lu-s.md` 全部 **1877 条链接行**逐条评估三件事——①分类归属是否合理；②词条题名（中文题名＋英文原题）是否合理；③作者人名（目录作者栏＋人名表）是否合理；评估须联网查证、无遗漏；变动同步到 `zh/SUMMARY.md` 与相关工具链；有变动逐条呈报，经批准后写回。

### 0.2 目标

1. **全量台账**：1877 行逐行含裁定（分类／题名／英文题／作者栏／人名表）＋依据＋凭证，无缺号。
2. **变动清单**：逐条列出现状→建议、依据、凭证，呈报用户。
3. **写回与同步**（批准后）：`zh/mu-lu-s.md` 写回 → `zh/SUMMARY.md` 同步 → 词条 H1 同步 → `baseline/mulu-map.json` 重建 → 黄金重录。
4. **分类标准答复**：给出国际学术分类标准调研结论（见 §0.6）。

### 0.3 非目标

- 不改 `en/`、`html/`（冻结面）；不重译正文；不动译文内容。
- 不改 1877 条之外的别名行（641）与占位母行（179）——不在 mu-lu-s 内。
- 不在评估阶段写库（先报后改，裁定 5）。
- 不推翻 055 已定案的六区语义（除用户裁定 6 允许改顶层结构外，其余骨架维持）。

### 0.4 验收判据

| 目标 | 判据（二值可执行） |
| ---- | ---- |
| 台账 | `results/ledger.tsv` 1877 行；`seq` 连续 1..1877 无缺号；每行五维裁定非空且枚举合法；`sep slice verify-mulu` 通过 |
| 守恒 | 写回后 `sep check mulu` 0 硬错；链接集合 1877 进=1877 出 |
| 同步 | `sep check toc-titles` 0；`sep check summary` 0；`sep catalog build-mulu` 重建；`sep check --all` 33/33；`sep golden --all` 通过 |
| 凭证 | 每处变动有可回源凭证（PP 类目页面／SEP 原文／权威译本／术语表／人名表） |
| 无遗漏 | 1877 条全覆盖，无 HOLD 未处置 |

### 0.5 作废条件

- 凭证不可回源（无法指出处）；
- 写回后门禁红且不可归因；
- 题名／作者栏改动未同步 H1／SUMMARY／golden；
- 分类改动无 PP 或本地学术共识凭证。

### 0.6 适用规范基线（rules/08 §13 筛查结论）

**国际学术分类标准（2026-12-31 联网核实）**：哲学学科无 ISO 级单一分类标准；主流口径五套，层次不同：

| 口径 | 结构 | 性质 |
| ---- | ---- | ---- |
| **PhilPapers taxonomy**（philpapers.org/browse） | 7 个一级簇（Metaphysics and Epistemology／Value Theory／Science, Logic, and Mathematics／History of Western Philosophy／Philosophical Traditions／Philosophy, Misc／Other Academic Areas）；5 级、约 2000 叶类；允许交叉分类（主归属＋非主归属） | 哲学共同体**事实标准**（分析哲学视角；作者自述 pragmatic） |
| **LCC** Class B（美国国会图书馆分类法） | B 哲学总论／BC 逻辑／BD 思辨哲学／BF 心理学／BH 美学／BJ 伦理学／BL–BX 宗教 | 图书馆分类 |
| **DDC** 100（杜威十进制） | 110 形而上学／120 认识论／160 哲学逻辑／170 伦理学／180 古代·中世纪·东方／190 现代西方 | 图书馆分类 |
| **中图法** B 类 | B0 哲学理论／B1 世界哲学／B2 中国哲学／B3–B7 各洲／B80 思维科学／B81 逻辑学／B82 伦理学／B83 美学／B84 心理学／B9 宗教 | 中国图书馆分类 |
| **统计口径** | UNESCO ISCED-F 2013 → **0223 Philosophy and ethics**；OECD Frascati FOS 2007 → **6.3 Philosophy, Ethics and Religion** | 教育／研发统计 |
| **中国学科目录** | 《研究生教育学科专业目录（2022）》0101 哲学（8 个二级学科：马克思主义哲学、中国哲学、外国哲学、逻辑学、伦理学、美学、宗教学、科学技术哲学）＋0151 应用伦理（专业学位） | 学位授予口径 |

SEP 本身**无公开分类体系**（055 实测：词条页与搜索页无 category 字段，只有字母序目录与 Related Entries）。

**主锚（用户裁定 3）**：PhilPapers taxonomy；LCC B／DDC 100／中图法 B／学科目录／ISCED-F 交叉校验。

**仓内规范**：ADR-0078（目录条目标题体例：中文题＋半角空格＋英文原题＋半角括号作者栏；作者栏顿号分隔）、`rules/03`（译名依据档位：权威源→权威译本→学界惯例；禁维基）、ADR-0012、ADR-0022（现代学者人名：有通行汉名者汉名＋首现括注，无则保留英文）、ADR-0039（卡钉与作废条件）。

## 1 用户裁定（2026-12-31，八项，逐条呈报后落纸）

| # | 问题 | 裁定 |
| --- | --- | --- |
| 1 | 「词条本身」的评估口径 | **中文题名＋英文原题** |
| 2 | 「作者人名」的评估口径 | **目录作者栏＋人名表**（作者栏与上游一致性；人名表作者译名合理性） |
| 3 | 分类锚点 | **PhilPapers 主锚＋交叉校验**（LCC B／DDC 100／中图法 B／学科目录／ISCED-F） |
| 4 | 子代理授权（ADR-0034／0153） | **批准只读切片扇出**（当轮授权；只写 `state/`，主代理核对并账） |
| 5 | 评估与写回节奏 | **先报后改**（先出台账＋变动清单，批准后写回） |
| 6 | 分类可动结构范围 | **可改顶层结构**（H1/H2 区名、断代骨架、增设/合并顶层区均可，需凭证） |
| 7 | 是否新立 spec 卡 | **新立 091 卡** |
| 8 | 人名表（persons.tbx）本轮是否可改 | **可改**（走 `sep termbase set/add`＋`render`，联网留凭证） |

## 2 范围与规模（2026-12-31 实测）

- mu-lu-s 链接行 **1877** 条（＝SUMMARY 1877 正式词条）；641 别名行、179 占位母行不在 mu-lu-s。
- 五个 H1 区：西方哲学史 598／哲学传统 181／形而上学与认识论 387／价值理论 323／科学、逻辑与数学 388；H1–H6 标题 1243 个。
- 作者栏 1877/1877 有作者，全部英文原名（0 条中文）；去重作者 2246 人；人名表 5029 行命中 315 人（196 汉名／119 保留英文），1931 人未入表。
- 英文题名 1877/1877 与 `baseline/entries.json` 一致（17 条含 `\[…\]` 转义，去转义后相等）。
- 中文题名 1877/1877 有中文题，无重复。
- 作者栏 vs 上游：与 en 页 **5 处**不一致，与 catalog 快照 **10 处**不一致（详见 §3 机械扫描）。
- PP 映射（specs/010 TSV）覆盖 1881 行；当前 15 条无 PP 映射（inquiry、bessarion、ibn-gabirol、novalis、lukacs、shaftesbury、taxation、bioethics-moral-reasoning、art-ethical-value、privacy-health、cardano、croce、pseudo-scotus、ibn-arabi-school、gianfrancesco-pico）。

## 3 方法与工具

- 队列：`state/091/queue-b<N>.tsv`（由 `sep catalog mulu-audit queue` 生成；含节路径、PP 类目、en 首段摘要、Related Entries）。
- 切片：`state/091/slices/sq<N>/audit-sq<N>.tsv`（子代理只写 `state/`）。
- 校验：`sep slice verify-mulu <片目录> --input <队列>`。
- 合并：`results/ledger.tsv`（1877 行）、`results/changes.tsv`（变动清单）。
- 工具：`sep-core/src/mulu_audit.rs`（新，Rust，禁 unsafe）。

## 4 卡钉基准与作废条件（ADR-0039）

- **卡钉**：链接集合守恒 1877 进=1877 出、零重复零丢失；台账 1877 行无缺号；`check mulu`／`check toc-titles`／`check summary` 0 硬错；`check --all` 33/33。
- **作废条件**：守恒破坏且无法机械修复；写回后结构性红不可归因；凭证不可回源。
- **试金石**：先跑 1 片（b01 前 60 条）人工核读，质量达标再放量。

## 5 评估结果（2027-01-01）

- 台账 `results/ledger.tsv` 1877 行；变动清单 `results/changes.tsv` 258 行；报告 `results/report.md`；人名表台账 `results/names-ledger.tsv` 315 行。
- 裁定：cls KEEP 1850／MOVE 11／HOLD 16；title KEEP 1650／CHANGE 211／HOLD 16；en KEEP 1877；auth KEEP 1873／CHANGE 4；人名表 KEEP 282／CHANGE 20／HOLD 13。
- 切片：94 片（20 条/片，末片 17 条），逐片 `sep catalog mulu-audit verify` 通过。
- 下一步：用户批准后写回（mu-lu-s 行迁移／题名改定／作者栏补人 → SUMMARY／H1／mulu-map／golden 同步 → 门禁复绿）。
- HOLD 45 条（2027-01-01 复核后处置，详见 execution-log 同日节）：cls 16 条全部 MOVE；title 7 改＋1 保留（1751 改判保留原题）；人名表 13 条（4 改译名、9 修籍属／生卒／依据）；另占位母行 3 条与别名 2 行同步，改名节 4 处、新节 3 处；全部写回后 `sep check --all` 33/33 通过。
