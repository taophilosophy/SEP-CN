# 083 P3 试金石验收记录（2026-12-23）

> 依据：`specs/083-multilingual-xref-archive/spec.md` §4 试金石通过判据；ADR-0039；Q2 准入线、Q4 全文公开、Q7 只写入审校记录。
> 范围：P2 已落库的 3 件跨语种、跨载体试金石（葡 SIF 书系 PDF、日 早稲田法学 期刊 PDF、中他译 澎湃号网页）。逐件核对署名／单位证据、许可证据、所据版次、规范化文本与哈希、节级对应样例，并做一次“疑点探测”演练（不改 `zh/`）。

## 1 通过判据逐项核对

| 判据 | 葡 SIF | 日 早稻田 | 中他译 澎湃 |
| ---- | ---- | ---- | ---- |
| 来源与条目 admitted | 是（`pt-sif-ufpel`／`pt-sif-ufpel-15522402__cognitive-science`） | 是（`ja-waseda-2024`／`ja-waseda-2024__moral-responsibility`） | 是（`zh-thepaper-2024`／`zh-thepaper-2024__locke-personal-identity`） |
| 译者实名＋单位 | Eros Moreira de Carvalho（UFRGS）；审校 Sofia Stein（UNISINOS），书内逐篇署名 | 十河隼人；论文未印所属，单位据 researchmap（広島修道大学法学部 准教授，2026-12-22 抓取），已记入 `notes` 与 `evidence` | 周飞童（中国社会科学院大学哲学院 外国哲学专业博士研究生），正文开头署名 |
| 许可／权利 | Zenodo 15522402，CC BY 4.0；书内有 SEP 授权声明 | 早稲田大学リポジトリ open access；版权归早稲田大学法学会；许可状态按 Q4 记 `not_stated` 并公开 | 澎湃号转载“法哲学与政治哲学论坛”；按 Q4 全文公开，权利人异议即撤回 |
| 所据 SEP 版次 | Winter 2018（`https://plato.stanford.edu/archives/win2018/entries/cognitive-science/`） | Fall 2022（题名标“2022年秋”，对应 `archives/fall2022/entries/moral-responsibility/`） | `unknown (article states first published 2019-02-11)`，页面未标所据版次 |
| 正文规范化 | UTF-8 无 BOM＋LF；去页眉页码；保留节号与脚注编号 | 3 回合并；去页眉页码；保留节号与「」原文引号 | 保留原文段落、标题与脚注编号；未改写 |
| 哈希可复算 | `norm_sha256` 53586c97…53c746，复算一致 | `norm_sha256` 69ed4e96…3f028，复算一致 | `norm_sha256` e15dfb05…6032，复算一致 |
| 门禁 | `sep check xref` 0 违规 | 同左 | 同左 |

## 2 节级对应样例（只到节标题级，不做段落对齐）

### 2.1 葡 SIF：`cognitive-science`

| 英文底本（`en/c/cognitive-science.md`） | 葡译本（`texts/pt/cognitive-science--pt-sif-ufpel-15522402.md`） |
| ---- | ---- |
| 1. History | 1. História |
| 2. Methods | 2. Métodos |
| 3. Representation and Computation | 3. Representação e Computação |
| 4. Theoretical Approaches | 4. Abordagens Teóricas（4.1–4.9 逐节对应） |
| 5. Philosophical Relevance | 5. Relevância Filosófica（5.1–5.3 逐节对应） |

- 版本差：译本据 Winter 2018，当前英文底本为后续修订；只可用于术语与结构参照，不用于逐句对照。

### 2.2 日 早稻田：`moral-responsibility`

| 英文底本（`en/m/moral-responsibility.md`，Fall 2022） | 日译本（`texts/ja/moral-responsibility--ja-waseda-2024.md`） |
| ---- | ---- |
| 0. Introduction | 0 ．導入 |
| 1. Freedom, Responsibility, and Determinism | 1 ．自由・責任・決定論 |
| 2. Some Approaches to Moral Responsibility | 2 ．道徳的責任に対するいくつかのアプローチ |
| 3. Contemporary Debates | 3 ．現代の議論 |
| 3.1 The “Faces” of Responsibility | 3.1 責任の「諸相」 |
| 3.1.1 Attributability versus Accountability | 第1回：3.1.1 帰属可能性vs. 説明可能性；第2回：3.1.1 帰属可能性vs. 清算可能性 |

### 2.3 中他译：`locke-personal-identity`

| 英文底本（`en/l/locke-personal-identity.md`） | 中译本（`texts/zh-Hans/locke-personal-identity--zh-thepaper-2024.md`） |
| ---- | ---- |
| 1. Locke on Persons and Personal Identity: The Basics | 1.洛克论人格与人格同一性：基本方面 |
| 2. Locke on Persons: What’s Up for Debate | 2.洛克论人格：什么内容受到争论？ |
| 3. The Early Modern Reception of Locke’s Picture of Persons | 3.早期现代对洛克人格理论的回应 |
| 4. Locke’s Lasting Impact on the Personal Identity Debate | 4.洛克对关于人格同一性之争论的持久影响 |

- 版本差：译本页面仅标首版 2019-02-11，未标所据版次；当前 `en/` 标 substantive revision 2025-09-29。译本可用于术语与论证结构参照，不用于逐句对照。

## 3 疑点探测演练（不改 `zh/`）

1. **日译本内部术语不一致**：英文 `3.1.1 Attributability versus Accountability` 在日译第 1 回作“帰属可能性vs. 説明可能性”，第 2 回同一节作“帰属可能性vs. 清算可能性”。同一英文术语在同一译本内出现两种日译，可提示校对者：`accountability` 的中文定名需统一核对（`zh/` 如涉及此节，应回查术语表与既有译法）。仅作线索，不据此改 `zh/`。
2. **葡译本术语密度**：`4.3 Conceitos`、`4.6 Conexionismo`、`4.8 Bayesianismo` 等节标题对应英文 `Concepts`、`Connectionism`、`Bayesianism`；可作中译术语表“概念／联结主义／贝叶斯主义”用形的旁证线索，但最终仍按 `rules/03` 查证。
3. **中译本版本差**：译本未标版次且首版为 2019，当前英文底本已至 2025-09-29 修订；若中文正文引用该词条的新增段落，须以 `en/` 当前版为准，不能以译本缺省判断“原文没有”。

## 4 验收结论

三件试金石均满足：来源与条目 admitted；署名与单位、许可、版次可核或已显式记录；正文规范化幂等；哈希可复算；节级对应样例与疑点探测记录已产出；未改 `zh/`、`en/`、`html/`；无版权越界；`sep check xref` 0 违规。**P3 试金石验收通过**。俄 `philosophy.ru`（来源级 pending，无逐篇译者）与波斯 Qoqnoos（有许可无逐篇译者单位）未作为试金石通过，仍留 P1 待核。

## 5 证据

- `baseline/xref/catalog.jsonl` 上述 3 条 `admitted` 记录；
- `baseline/xref/evidence/pt-sif-ufpel/credit-and-license.md`、`baseline/xref/evidence/ja-waseda-2024/credit-and-source.md`、`baseline/xref/evidence/zh-thepaper-2024/credit-and-source.md`；
- `baseline/xref/README.md` §3 校对使用规则（Q7：只写入审校记录）。
