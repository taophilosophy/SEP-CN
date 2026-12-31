# 083 — 多语种 SEP 译本对照归档任务书（2026-12-22）

* 编号：`specs/083-multilingual-xref-archive`；立项日期：2026-12-22；**状态**：**并入 073 执行**（2026-12-25 用户指令“083任务也合入073”）。保留本目录与正本（spec／plan／tasks／results／execution-log 均不迁移），承办方改由 073 会话；073 `tasks.md` 的 **J 组**只记指针与册分布统计（权威清单在本卡 `tasks.md`，勾选在本卡维护以避免双账；**J 组不计入 073 执行单元**；2026-12-27 校正未完成为 191）。此前状态沿革：执行中（用户 2026-12-22 18:17 批准 Q1–Q7；Q4 裁定“所有的都公开”；2026-12-23 并入 073 子任务、段落级 0 信任对齐全量 35 条；同日晚按用户 7 条指令扩展去重／原文标准化／元数据化／三表交叉／评价书；Q8–Q13 已裁定（Q13 改为机械全量＋全篇通读）；原文标准化全量 255 条落地；22:00 再裁定 Q14–Q20：非中文全篇通读、完整性分语种分档、缺陷只登记另建 `ref-errata.tsv`、评价书严格一版到位、非中文逐段判据、§16 口径更正、评价范围更正为 257 篇；22:40 收口 liberty（90 段／27 条）；23:00 重抓重建 aesthetic-judgment（128 段，body_defect 解除）；23:40 交付 sentence-diff（164,492 句对，254／257）与 scope（501 段排除）；23:55 差异表拆 245 片；2026-12-24 01:55 审美判断修目录重复并全篇通读（105 段／37 条）；02:10 洛克的道德哲学通读（129 段／17 条）；04:10 中文 35／35 通读收口；11:00 机械代理层 35 条；11:30 非中文索引与葡文分档；12:00 葡文第一批启动；14:00 完成 13 条；17:10 第二批 12 条／4,117 段／418 条（全 query）；rev 25）
* 交付物类型：研究结论＋方案＋待裁定问题（不含实施；实施须按批次另行批准）
* 承办：主会话（ADR-0034、ADR-0153；J 组只读通读切片按 ADR-0138 常设授权，草稿只写 `state/xref-readthrough/<item_id>/`，经 `sep slice verify-xref` 校验并逐条核对后由主代理单线程并账）
* 上位：项目宪法、`rules/08-intent-first.md`、`rules/04-translation-workflow.md`、`rules/03-terminology.md`、`rules/07-academic-norms.md`、ADR-0012、ADR-0034、ADR-0039、ADR-0042、ADR-0062、ADR-0126
* 关联事实源：`baseline/entries.json`（1,877 词条）、`rules/layout.json`、`rules/standards.json`

## 0 方向声明（rules/08 §1）

### 0.1 用户指令

> 我发现 sep 条目有大部分存在不同语言（日语、俄语、意大利语、法语等等）的译本，我认为可以作为翻译时的校对参考，即使版本有差距。但是需要排除本项目本身的译文和其他明显标注机器翻译的译文以及不符合学术要求的译文（标注了作者及其单位的视为合格，未标识的视为机器翻译为不合格，不采用）。你进行充分的研究探索，把这些资料统一格式进行归档便于校对交叉。以上形成任务书（编号多少？）。有问题问我，有建议提出。

补充指令（同日）：

> 可以用微信搜索引擎搜索公众号内容，中文期刊等等。

### 0.2 意图复述

把 SEP 词条已有的**他语种（及他译中文）学术译本**系统普查、按准入线筛除本项目自译／机翻／无学术署名者，再以统一格式归档，供本项目翻译与校对时作**平行参照**；即使译本所据 SEP 版本与当前底本有差距也接受，但版本差距必须显式记录。本轮交付**编号任务书**并回答编号、提出问题与建议，不直接开工归档。

### 0.3 目标

1. **建立来源账**：逐语种、逐来源登记 SEP 译本项目／期刊译文／出版社系列，附主持人、机构、译者与单位、规模、SEP 许可或授权证据、可达性。
2. **建立准入线**：把“译者／编者实名＋单位；无署名或机翻标注即不合格”写成可机检字段与人工裁定规则（含排除本项目、机翻、无单位、非学术来源）。
3. **定义统一归档格式**：目录位置、元数据 schema、正文规范化格式、版本钉、哈希、证据附件与去重规则；做到可检索、可校验、可幂等重放。
4. **用试金石验证**（rules/08 §10）：选 ≥3 个不同语种、不同载体（网页／期刊 PDF／书系）的来源做小样本，验证准入、抓取、规范化、分节对应与版权边界。
5. **接入校对流程**：明确外译本只是参照线索，英语底本仍是唯一正确性依据；给出查阅、记录、冲突处置的接口。

### 0.4 非目标

1. 不改 `zh/` 译文、`en/`、`html/`、`zh/SUMMARY.md` 与任何正文冻结面；不触发现有翻译阶段状态机。
2. 不把外译本、机翻或二次翻译写进中文正文；不以译本替代 `en/` 原文；不因外译本与中文不同而直接改中文。
3. 不运行机器翻译，不生成缺失语种的译文，不自动对齐到段落级。
4. 不做对外发布站点、全文检索站或公开转载；归档默认只服务内部校对。
5. 不纳入本项目自身译文（taophilosophy/SEP-CN、Rivensa/SEP-CN 及其镜像／分叉／衍生）。
6. 本轮只出任务书，不建目录、不抓取、不写代码、不改规则或布局登记。

### 0.5 验收判据（本轮任务书，二值）

1. 任务书落 `specs/083-multilingual-xref-archive/spec.md`，`specs/README.md` 由 `sep specs index` 重生成且包含 083。
2. 研究结论中每条来源均带：语种、名称、机构、人证（译者／编者与单位）、规模、许可／授权证据、本轮判定（合格候选／待核／排除）与证据 URL；未实测可达的显式标“待实测”。
3. 给出统一 schema 字段表、目录树、正文格式规则、排除原因码表、门禁四件套（谓词／预期量／幂等／回退）。
4. 给出 ≥3 件试金石清单及通过判据。
5. 列出待用户裁定问题，不把未定项写成已定事实。

### 0.6 作废条件

- 若把“作者及其单位”解释成 SEP 原文作者（原文作者每篇必有），则准入线失效，本任务书须重写（语义层）。
- 若归档方案允许未取得许可的译本全文进入公开仓并对外可见，则版权合规结论作废（合规层）。
- 若任何试金石来源在页面实测中查无译者／编者署名或单位，则该来源的“合格候选”判定作废，退回待核或排除（证据层）。
- 若后续发现本项目已有同主题归档，本任务书不另起炉灶，改为合并（结构层）。

### 0.7 约束与代价

- 仓库为公开 GitHub 仓（`taophilosophy/SEP-CN`）；外译本全文入公开仓等于再发布，可能超出 SEP 许可与译者／出版社版权。负面后果由仓主承担，故全文归档尺度必须由用户裁定（见 §6 Q4）。
- 外译本版本普遍滞后于当前英文底本；只能分节参照，不能当作同版逐句对照；误用风险由校对流程的“英语优先”规则兜底。
- 外译本可能自身含误译；若被当作权威依据会引入新错。本校对接口定位为“疑点探测”而非“正确性判据”。
- 本轮网络实测：`philosophy.ru`、`brickofknowledge.com` 在本环境不可达（HTTP 502／连接失败），其信息来自搜索引擎摘要、第三方立项页与维基页；标注“待实测”。

### 0.8 适用规范基线（rules/08 §13，筛查结论）

| 标准 | 用途 | 状态 |
| ---- | ---- | ---- |
| ISO 17100:2015（+Amd 1:2017） | 笔译服务与译者资质／校审分离；准入线“译者身份可核”参照 | 已登记（`rules/standards.json`） |
| ISO 18587:2017 | 机翻后编辑的披露与质量要素；用于识别“ChatGPT 翻译＋人工校对”仍属机翻 | 已登记 |
| ISO 8601-1:2019 | 抓取时间、出版日期字段格式 | 已登记 |
| ISO 15836-1:2017（Dublin Core） | 元数据字段设计参考（title/creator/contributor/date/language/source/rights） | **未登记**；仅设计参考，不声称符合，若正式采纳须先登记 |
| ISO 639-1／639-2 | 语言码（`ru`、`pt`、`ja`、`fa`、`tr`、`zh-Hans` 等） | 字段设计参考 |

* SEP 侧依据：SEP Terms of Use 与 Copyright Information（`https://plato.stanford.edu/info.html`，2026-12-22 抓取）；译本发布须以 SEP 许可或项目授权声明为证据。

## 1 本轮研究结论（2026-12-22 初步普查）

### 1.1 方法

WebSearch（含微信公众号文章检索）、Yahoo Japan 检索、CiNii Research、OpenAlex、Zenodo API、维基百科 API、站内直抓、`site:` 定向检索。**SEP 官网本轮未检出集中译本索引页**（`/translations.html` 等 404；`info.html` 无译本清单），故不存在“查一处即全得”的入口，只能外部普查。

### 1.2 已核实的译本来源（按证据强度）

| 语种 | 来源／项目 | 主持与机构 | 译者／编者与单位（已核部分） | 规模 | SEP 许可／授权 | 本轮判定 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| 俄 | «Стэнфордская философская энциклопедия: переводы избранных статей»（philosophy.ru） | Moscow Center for Consciousness Studies（MSU 哲学系），联合 SPbSU、HSE、IF RAN；Templeton grant 57610（2015–2018，$199,990） | 主编 В. В. Волков、В. В. Васильев、М. О. Кедрова（据 ru.wikipedia）；逐篇译者待抓页核实 | 立项 50 篇；站内列表约 54 条 | 页面明示 "published with a permission of the Stanford Encyclopedia of Philosophy" | **合格候选（强）**；站点本环境不可达，待实测 |
| 俄 | brickofknowledge.com | 教育项目；逐篇 DOI | 译者／编辑逐篇待核（站点不可达） | 多篇（示例：Embodied Cognition、Human Organ Donation） | 与 SEP 有 licence agreement，逐篇 DOI | **待核**（许可强、人证待核） |
| 俄 | 单篇期刊译文（示例：Lamberov 2007《Статьи из SEP. Пояснения к переводу》） | UrFU 机构库 | Lev Dmitrievich Lamberov | 单篇／散篇 | 学术期刊 | **待核**（逐篇） |
| 葡 | Série Investigação Filosófica（SIF），NEPFil/UFPel | UFPel 哲学系；Templeton grant 62166（2021–2022，$93,911，负责人 Rodrigo Cid） | 各卷编辑／译者带单位（Zenodo 记录示例：Juliano do Carmo（UFPel）、Rodrigo Cid（UNIFAP）、UFRGS、UNICAMP 等） | 16 册计划；已出多册（2020–2026） | Zalta 授权（Templeton 立项页）；逐册 DOI | **合格候选（强）** |
| 波斯 | «دانشنامه فلسفه استنفورد»（Qoqnoos 出版社，德黑兰） | Qoqnoos Publishing；主编监修 马苏德·奥利亚（Masoud Olya） | 每册译者具名（示例：Siyyid Muhammad'ali Shamikhi）；**译者单位未逐册见到** | 书系约 68 册（第三方书目） | 出版说明称获 SEP 许可 | **待核**（译者单位需逐册核；按用户口径无单位即不合格） |
| 日 | 《早稻田法学》翻訳“道徳的責任”（Matthew Talbert，SEP 2022 秋） | 早稻田大学法学会（Waseda Law Review）；早稻田机构库 | 十河隼人（早稻田大学；researchmap 有档，职称待核） | 1 条目，分 3 回 | 学术期刊；许可待核 | **合格候选（单篇，证据较强）** |
| 土 | Öncül Analitik Felsefe（onculanalitikfelsefe.com） | 在线哲学期刊／编辑团队（2018 年创办） | 逐篇译者；单位待核 | SEP 分类下多篇 | 待核 | **待核** |
| 葡 | Estado da Arte（Estadão）SEP 栏目 | 媒体文化专栏 | 署名译者＋学术校者（示例：Fernanda Pio 译／Gabriele Cornelli 校；Gustavo Coelho 译／Jôndas Techio 校）；单位未逐篇标 | 多篇 | 待核 | **待核** |
| 中（他译） | 公众号／期刊单篇署名译文（示例：《自由主义》黄永灏，英国曼彻斯特大学政治学系；《女性主义道德心理学》译者安安，中国人民大学哲学院，校者陈竞之，麦吉尔大学哲学系） | 各公众号／期刊 | 逐篇实名＋单位可核 | 分散多篇 | 个别标“经作者授权” | **逐篇合格候选**（须逐篇审） |
| 中（他译） | “法哲学与政治哲学论坛”公众号 SEP 译介计划 | 公众号 | 列表 50+ 条目（在译／已推），逐篇译者单位未见 | 50+ 计划 | 待核 | **待核**（逐篇核，不得按项目整体放行） |

### 1.3 排除例与未证实项

| 对象 | 判定 | 依据 |
| ---- | ---- | ---- |
| `taophilosophy/SEP-CN`、`Rivensa/SEP-CN` 及镜像／分叉 | 排除：本项目 | GitHub 仓库自述与部署域 `taophilosophy.github.io`；用户指令排除 |
| 公众号《作为价值论的优先主义》：“翻译：ChatGPT；校对：王嘉佑，四川大学哲学系” | 排除：机翻 | 页面明示 ChatGPT 翻译；按 ISO 18587 披露口径与用户“明显标注机器翻译”排除，人工校对不洗白 |
| 个人博客／匿名译者（示例：yonosuke.net“翻訳ゲリラ”） | 排除：无单位 | 无译者学术单位署名，按用户口径视为不合格 |
| 意大利语、法语、西班牙语、德语、韩语成规模项目 | **本轮未证实** | 定向检索与 OpenAlex 仅见零星引用／单篇文章，未见项目页或书系；也可能以期刊单篇存在，列入 Phase 1 全量探测 |
| “大部分 SEP 条目都有译本” | **未获支持** | 以本轮可核实的合格候选计，俄（50+）、葡（十余册）、波斯（书系）合计仍远小于 1,877 词条；网络上的大量“译本”多为机翻或无署名，按准入线会被剔除 |

### 1.4 关键观察

1. 可成规模的来源都**不是** SEP 官方翻译，而是获 SEP 许可的第三方项目／出版系列：俄（MCCS）、葡（SIF/UFPel）、波斯（Qoqnoos）；其余多为学术期刊单篇（日）或署名公众号单篇（中）。
2. “是否有 SEP 许可”与“译者是否有学术单位”是两条独立证据，不可互相替代：波斯书系有许可但译者单位待核；公众号译文有译者单位但许可不明。
3. 版本差距普遍存在：俄／葡项目多据 2010 年代版本，日译标明 2022 秋版，中文公众号多标所据年份；归档必须记录“所据版次”，否则校对时会误当同版。

## 2 准入规则（提议，待裁定）

### 2.1 “标注了作者及其单位”的释义

* 本轮解释：指**译文的译者／编者（个人或署名团队）实名＋学术／机构单位**；不是 SEP 原文作者（原文作者与单位每篇必有，若以此为准则机翻页也会“合格”，与排除机翻的目的相悖）。
* **合格（admitted）**须同时满足：
  1. **人证**：译者或编者实名，且页面／版权页可核其学术或机构单位（大学、研究所、期刊、出版社、获认可学术项目）；
  2. **非机翻**：无 ChatGPT／DeepL／Google Translate／“机器翻译”“AI 翻译”等标注；机翻＋人工校对的仍判机翻（ISO 18587 口径）；
  3. **非本项目**：非 `taophilosophy/SEP-CN`、`Rivensa/SEP-CN` 及其镜像／分叉／衍生；
  4. **学术来源**：学术期刊、学术出版社、大学机构库、获 SEP 许可的学术项目；个人公众号／博客只有在逐篇满足 1、2 且有可核单位时才可入“参考级”；
  5. **可溯源**：有 URL、抓取日期、所据 SEP 版次（无则记 `edition_unknown`）、原始与规范化文本哈希、许可／授权证据。
* **不合格（rejected）**：无译者署名；匿名网名／仅“某公众号翻译组”；无单位；机翻或 AI 标注；本项目；纯转载无出处；无法核验且用户口径判定的。
* **待核（pending）**：项目级有许可／有主编单位，但单篇译者或单位尚未抓到；**不得**以 pending 身份进入“可引用参照”集合，只进候选账。

### 2.2 状态与原因码（机检字段）

`admission`: `admitted` | `pending` | `rejected`

`reason_code`（rejected 必填）：
`self_project`、`machine_translation`、`ai_translation`、`no_author`、`no_affiliation`、`anonymous`、`nonacademic`、`unreachable`、`copyright`、`duplicate`、`outdated_only`（仅存目）、`other`。

### 2.3 版本差距处理

* 每条译本记录 `sep_edition`（原文标注，如 "Fall 2022"）与 `edition_evidence`；未标则 `edition_unknown`。
* 对齐只到**节标题**级：按译本目录与当前 `en/` 小节标题建立 `section_map`；禁止假设段落一一对应。
* 校对引用须写明：译本 id＋节号＋所据版次；版本跨度大的（如据 2015 版对当前版）只用于术语与论证结构参照，不用于逐句对照。

## 3 归档方案（提议）

### 3.1 位置与版权分层

* 位置建议：`baseline/xref/`（挂在既有 `baseline` 证据容器下，避免动根目录白名单；实施前须走 ADR 并登记 `rules/layout.json` 与 `writer`）。
* **版权分层（待用户裁定，见 §6 Q4）**：
  * **公开仓（推荐）**：只存 `sources.json`、`catalog.jsonl`、证据页快照（许可声明／署名截图片段及文本摘录，合理引用）、哈希、规范化方法；**不存未获再发布许可的译本全文**。
  * **全文镜像（私有／本地）**：规范化全文存本地私有缓存或私有仓，按 `catalog` 的 `archive_path` 与 SHA-256 校验；各机可重复抓取重建。若某来源明确开放许可（CC 等）或获授权，再评估移入公开仓。
  * **替代方案**：全量全文入公开仓——须先逐来源取得版权许可，否则不采用。

### 3.2 目录树（拟）

```
baseline/xref/
  README.md                     # 准入线、格式、使用规则
  sources.json                  # 来源账（项目／期刊／出版社）
  catalog.jsonl                 # 条目账（一条 = 一个 slug × 一个语种 × 一个来源）
  evidence/<source_id>/         # 许可声明、署名页、抓取快照（文本或截图）
  texts/<lang>/<slug>--<source_id>.md   # 仅在许可允许／私有镜像时存在
```

### 3.3 元数据字段（schema 草案）

**来源记录** `sep-cn-xref-source/1`：`id`、`lang`、`name`、`kind`（project/journal/book_series/article/wechat）、`url`、`host_institution`、`editors[] {name, affiliation, role}`、`translators_scope`、`sep_permission {status, evidence_url, quote}`、`license_note`、`admission`、`reason_code`、`evidence[]`、`notes`。

**条目记录** `sep-cn-xref-item/1`：`id`（`<source_id>__<lang>__<slug>`）、`source_id`、`lang`、`slug`、`title_translated`、`title_en`、`translator[] {name, affiliation}`、`editor[]`、`publication`（期刊／出版社／卷期／页码）、`published_date`、`sep_edition`、`edition_evidence`、`url`、`fetched_at`（ISO 8601）、`http_status`、`raw_sha256`、`norm_sha256`、`archive_path`、`extraction`（html/xhtml/pdf-text/manual）、`admission`、`reason_code`、`tier`（A 学术项目／B 学术期刊或出版社／C 署名单位公开译文）、`notes`。

**正文文件头**（`texts/.../*.md` 首行注释，机器可读、渲染不可见）：

```
<!-- sep-xref: {"schema":"sep-cn-xref-text/1","id":"...","lang":"ru","slug":"consciousness","source_id":"ru-philosophy-ru","sep_edition":"...","translator":"...","translator_affiliation":"...","retrieved":"2026-12-22","norm_sha256":"..."} -->
```

### 3.4 正文规范化（统一格式）

1. UTF-8 无 BOM、LF；文件末尾单换行。
2. 保留原文语种、标题层级、段落顺序、脚注编号；**不翻译、不改写、不删节**。
3. 去导航栏、广告、分享按钮、页脚版权模板；正文起于条目标题；抽取残留须在 `notes` 登记。
4. 数学式保留源标记并记录渲染方式；图片保留 alt／caption，缺图登记；表格转 Markdown 或保留文本表并注明。
5. 确定性规范化：同源重抓二次运行产生空 diff（幂等）；规范化前后各记 SHA-256。
6. 多来源同 slug：各自独立成条，不合并正文；`catalog` 以 `tier` 与 `published_date` 排序。

### 3.5 建议门禁（`sep check xref`／`sep xref audit` 四件套，rules/08 §14）

| 件 | 内容 |
| ---- | ---- |
| 机检谓词 | ① 每条 `admitted` 必须有非空 `translator[].name`、`translator[].affiliation`、`url`、`fetched_at`、`sep_edition`、`raw_sha256`、`norm_sha256`；② `rejected` 必有 `reason_code`；③ `texts/` 中每个文件都能在 `catalog` 找到且哈希一致、无孤立文件；④ `sources.json` 与 `catalog` 外键闭合；⑤ `lang` 属于 ISO 639 集合；⑥ 全库不得出现 `taophilosophy/SEP-CN` 或 `Rivensa/SEP-CN` 作为来源；⑦ admitted 的 `reason_code` 为空。 |
| 预期命中数 | 试金石阶段 3–5 条记录，违规 0；全量阶段违规 0（不达标即红）。 |
| 幂等证明 | 抓取／规范化与校验重复运行，`baseline/xref` 树无 diff；校验器只读。 |
| 一行回退 | `git revert <登记提交>`；或移除 `baseline/xref/` 并撤回 `rules/layout.json` 与 gate 注册各一行。 |

### 3.6 工具（拟，Rust，禁 Python）

* `sep xref lookup <slug>`：列出该词条已入库语种与 tier；
* `sep xref show <slug> --lang ru [--section N]`：打印规范化正文或路径；
* `sep xref list [--status admitted] [--lang]`；
* `sep xref audit`：门禁。
* 工具属实施项，须在试金石通过后另批；不先写工具。

## 4 实施阶段与试金石

| 阶段 | 内容 | 进入条件 |
| ---- | ---- | ---- |
| P0 裁定 | 回答 §6 问题，确认准入释义、中文他译是否纳入、版权分层、位置与编号 | 用户批准 |
| P1 全量探查 | 按语种建候选账（俄、葡、波斯、日、土、中他译；意／法／西／德／韩专项探测；含 CNKI／万方题录、CiNii、OpenAlex、出版社书目、公众号检索）；只登记与取证，不判准入 | P0 完成 |
| P2 试金石 | 3–5 件跨语种跨载体样本：①俄 philosophy.ru 一条（网页）；②葡 SIF 一册中一条（PDF/电子书）；③日 早稻田法学“道徳的責任”（期刊 PDF，3 回）；④可选：波斯 Qoqnoos 一册（纸书书目，验“有许可无译者单位”路径）；⑤可选：中文他译一条（公众号，验“有单位无许可”路径） | P1 出候选账后 |
| P3 试金石验收 | 每件：确认署名与单位证据、许可证据、所据版次、规范化文本、哈希、节级对应样例、一条“疑点探测”演练（在不改正文前提下，说明外译本能否暴露歧义） | P2 完成 |
| P4 批量归档 | 按语种／来源分批（每批先报数量与名单，批准后抓取）；先公开元数据、后私有全文镜像 | P3 通过 |
| P5 接口与门禁 | 落地布局登记、ADR、`sep xref` 最小命令与 `check` 门禁；写校对使用规则 | P4 首读或并行经批准 |

**试金石通过判据**：来源与条目均 `admitted`；正文规范化幂等；哈希可复算；节级对应样例可在不改 `zh/` 的前提下产出“术语／歧义对照记录”；无版权越界；门禁 0 违规。样本不过即停（ADR-0039）。

## 5 校对接口（拟定）

1. **查询**：校对某 slug 前跑 `sep xref lookup <slug>`；有 `admitted` 译本才可参照，`pending`／`rejected` 不展示为可用。
2. **定位**：只按节标题对应；记录 `xref:<item_id>@<section>`；不把译本段落当作 `en/` 对应段。
3. **用途**：①术语译法佐证（仅作线索，最终仍按 `rules/03` 依据档位查证）；②长难句歧义探测；③疑似漏译／错译的提示；④版本差异提示（所据旧版可能没有新节）。
4. **冲突处置**：外译本与 `en/` 冲突时以 `en/` 为准；若怀疑 `en/` 或 `html/` 自身有误，走 `baseline/en-errata/` 勘误流程，不得据外译本直接改中文。
5. **禁项**：不得整段抄译入正文（抄袭与版权风险）；不得以“某外译本如此译”替代术语查证凭证；不得在正文引用外译本。
6. **留痕**：校对待办／审校记录中可附 `xref_used`（item id＋节）；只作复核线索，不改变六道验收与判定权。

## 6 待用户裁定问题

* **Q1 编号**：本卡用 `specs/083-multilingual-xref-archive`（下一可用号 083；074／075 已销号不复用）。是否确认？
* **Q2 “作者及其单位”**：是否确认指**译者／编者实名＋单位**，不是 SEP 原文作者？项目级主编单位是否可代单篇译者单位（建议：不可代，单篇必须可核；否则 pending 不入参照集）？
* **Q3 中文他译**：是否纳入中文期刊／公众号署名译文（作为 `zh-Hans` 层，与本项目严格隔离）？建议纳入但逐篇同标准审；机翻标注（含 ChatGPT 翻译＋人工校对）一律排除。
* **Q4 版权与全文归档尺度**：公开仓只放元数据＋证据＋链接、全文入私有／本地镜像（建议）；还是先逐来源取许可后全文入公开仓？还是只存链接不存全文？
* **Q5 语种优先级与缺口**：建议先做俄、葡、日、波斯、中他译；意、法、西、德、韩列入 P1 专项探测。你在意／法见到的具体译本若有 URL／条目名，请提供，能大幅缩小探测面。
* **Q6 工具范围**：是否要 `sep xref` CLI（Rust，lookup/show/list/audit 四命令）？建议试金石通过后再立实施小批。
* **Q7 与现有规则接口**：外译本参照是否只写入审校记录（不改 `rules/04` 流程），还是要在 `rules/04` 增“平行译本参照”条款？建议先只读接口、试运行后再决定是否入规。

## 7 主代理建议（非专业裁决，供裁定）

1. **先窄后宽**：先把俄、葡、日三件不同载体的试金石做扎实，再谈全量；不要在准入线未定时批量抓取。
2. **双层账**：来源账管许可与机构，条目账管译者与单位；两者分开才能识别“有许可无单位”（波斯）与“有单位无许可”（公众号）两类不合格。
3. **公开仓不带全文**：版权风险由仓主承担，且外译本质量参差；元数据＋证据＋哈希＋私有镜像足以支持校对，也便于日后获得许可再开放。
4. **不做自动对齐、不做机翻补缺**：只做节级人工对应；译本不是底本，只能当疑点探测器。
5. **中文他译单列 `zh-Hans`**：避免与本项目译文混为一谈；本项目译文以 `zh/` 与 git 历史为准，永久排除。

## 8 变更记录

* rev 0（2026-12-22）：初稿；完成首轮普查（俄、葡、波斯、日、土、中他译；意／法／西／德／韩未证实）；提出准入线、schema、目录、门禁四件套与试金石；待用户裁定 Q1–Q7。
* rev 1（2026-12-22）：用户裁定记录（见 §9）；开工 P1/P2；Q4 改为**全文全部公开**（用户承担版权风险）。
* rev 2（2026-12-22）：SIF 42 册全量抓取落地（230 条 SEP 记录；227 admitted＋3 pending）；新增 `pt-sif-ufpel-*`/`zh-sif-ufpel-17203290` 条目与来源。
* rev 3（2026-12-23）：P4 公众号标题一致性核对与全文归档：84 条 `weixin-cn` 条目逐条对照 `zh/SUMMARY.md`、`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`（49 一致／35 需关注）；19 条 admitted 全文入 `texts/zh-Hans/`，13 条 pending／rejected 存正文快照，2 条仅存目；报告 `results/p4-title-consistency-2026-12-23.md`（机读 `.tsv`）。
* rev 4（2026-12-23）：freewechat.com 镜像（PoW 后）抓取“哲学园”29 篇 SEP 译文，续补全文与快照：`weixin-cn` 88 条（29 admitted／49 pending／10 rejected）；较 rev 3 升 admitted 10 条（concepts、toleration、education-philosophy、rule-of-law、rawls、perfectionism-moral、locke-moral、political-obligation、aesthetic-judgment、time），新增快照 5 条（qualia、metaethics、reference-sina、justice、kant-transcendental-idealism）；88 条中 52 一致／36 需关注；并更正 kant-transcendental-idealism 一致性误判。
* rev 6（2026-12-23）：补证升级 `weixin-cn__justice`（范震亚单位：中国社会科学院哲学研究所）与 `weixin-cn__altruism`（王宝锋单位：中山大学哲学系博士后）为 admitted（`weixin-cn` 31 admitted／47 pending／10 rejected；全库 260 admitted／50 pending／10 rejected）；`qualia--weixin-cn__qualia-philontier`（哲学前沿philontier，林崧驰译）已确认在库；继续抓取剩余 pending：新增 freewechat 账号列表抓取（哲学前沿philontier、法哲学与政治哲学论坛、思考拉儿童哲学研究中心等）与站内/通用检索，未获新全文。
* rev 5（2026-12-23）：补 P3 试金石验收记录 `results/p3-acceptance-2026-12-23.md`（三件试金石通过）；`sep check quotes` 豁免 `baseline/xref/`（保留外译本原文引号），`sep check --all` 恢复全绿；修正本文件与 `specs/README.md` 的 rev 标注；继续 `weixin-cn` 全文抓取。
* rev 7–12（2026-12-23）：并入 073 子任务；段落级 0 信任对齐全量 35 条（v3–v3.3 迭代）；去重、原文标准化、元数据化、三表交叉、评价体系；过程见 `results/p6-*`、`p7-spec-revision-2026-12-23.md`、`p8-src-normalize-2026-12-23.md` 与 §11–§18。
* rev 26（2026-12-25 18:00）：**葡文第四批 4 条**（独立工作树 `083-wave`）：liberalism 83 段/115 条、feminism-femhist 88 段/114 条、creation-conservation 88 段/62 条、feminism-political 95 段/58 条（共 349 条，全 query／open）；台账 66→**70** 条（pt 31→35，段 13,931→14,285）、`ref-errata` 1,807→**2,156** 行、`issues` 1,836→**2,185** 行；`sep check xref` 0 违规。另：073 确认全库 Markdown 重排污染 `baseline/xref/texts/` 253 件（xref 602 违规），由 073 侧还原；085 待裁项记“接受退役，撤回取回”变更。证据 `results/p17-score-2026-12-25.md`。
* rev 25（2026-12-25 11:00）：Q27 评分复核修正——译注标记补葡语 `N.T.`／`N. T.`（9 条 pt 可救）、非中文文献节改文本直检（14 条可判）；缺口 `completeness` 98→80、`scholarly_note` 45→36；60 条重算 tier `ex 8／sss 7／ss 5／s 12／a 19／b 7／c 2`。同批完成葡文第三批 6 条（C 组 libertarianism 77 段/56 条、feminist-bioethics 78 段/53 条；A 组 evolution 45 段/21 条、petitionary-prayer 57 段/22 条；B 组 omnipresence 59 段/21 条、necessary-sufficient 66 段/34 条；均 query），台账 66 条、`ref-errata` 1,807 行、`flags` 23 条（新增 D7 两处 state 过期断点）。证据 `results/p17-score-2026-12-25.md`。Q23：补 `plan.md`／`tasks.md`／`execution-log/`（四日档）。
* rev 24（2026-12-24 21:50）：**Q26（Q21-B）收口**——新建 Rust `sep xref src-fetch`（按归档版次抓取／标准化／幂等／并发／失败显式登记）与 `sep xref align`（按 `src` 版次重建段落对齐／目录簇剥离／front-matter／`align_mode=src-edition`）；`metaphysics` 版次改判 `Fall 2021`（结构比对 Fall 2017–2022 一致且无 3.6，按 Q8 取 ≤发布时点最近归档），`Fall_2024` 起新增 3.6 Social Metaphysics；`src` 全量重抓 254/255 条（新抽取器 `2026-12-24.4`，修正目录剥离／`[LI]` 节标题／四季 URL 缩写），双向闭合 0 缺口 0 孤立、0 失败；四条按 `src` 重建（education-philosophy 52／impartiality 99／qualia 89／metaphysics 107 行），`len_ratio` 中位 0.513（与既有 `en/` 对齐 0.313 同量级）。实现期修正 10 处缺陷（归档 URL 大小写、季名未缩写、只认 `h2`、目录未剥离、幂等缺抽取器版本、计数被 `mem::take` 清空、串行抓取、目录簇判据两次失效、多进程写 manifest 冲突、`zh_chars` 整块累加）。证据 `results/p16-q26-2026-12-24.md`。
* rev 23（2026-12-24 17:10）：葡文第二批 12 条完成（4,117 段／418 条，全 query）；台账 60 条、`ref-errata` 1,592 行；新增 flags 4 条（formal-belief 公式符号、computational／embodied U+037E、disagreement 错指词条）；报告 `results/p15-pt-wave2-2026-12-24.md`。
* rev 22（2026-12-24 14:00）：葡文第一批 13 条完成（3,577 段／415 条，全 query）；新增 `flags.tsv` 5 条（wang/school-names 版次冲突、school-names 字符损坏、liberty 断词、aesthetic 重复导语）；报告 `results/p14-pt-wave1-2026-12-24.md`；`ref-errata` 1,174 行／48 条。
* rev 21（2026-12-24 12:00）：Q21 裁定 B（四条按 src 重建）；葡文第一批 6 代理启动（aesthetic-judgment、liberty、wang-yangming、mohism、mohist-canons、school-names、epistemology、epistemology-virtue、epistemology-social、moral-responsibility、epistemology-latin-america、evidence、transmission-justification-warrant 共 12 条／3,579 段）。
* rev 20（2026-12-24 11:30）：`align/para-index-nonzh.jsonl`（222 条／61,948 段）与 `eval/ratio-bands.json` 落地；pt 字符比 P50=1.268、满分带 1.144–1.412；ja 样本不足不设字符比维度；报告 `results/p13-nonzh-index-2026-12-24.md`。
* rev 19（2026-12-24 11:00）：`eval/accuracy-proxy.jsonl` 落地 35／257 条（覆盖、年份／数字召回、术语／人名冲突、未译长串、比例异常）；报告 `results/p12-accuracy-proxy-2026-12-24.md`；判读口径写明「低召回≠误译」。
* rev 18（2026-12-24 04:10）：ADR-0034 用户授权六代理并行通读余 24 条；主代理校验并入台账，中文 **35／35** complete、5,855 段、788 条（open 764）；`ref-errata` 764 行（073 646／083 修 117／en 1）；新增 `align/flags.tsv` 11 条版次与串稿异常；报告 `results/p11-readthrough-35-2026-12-24.md`。
* rev 17（2026-12-24 02:10）：`locke-moral` 全篇通读 129 段／17 条（结构 4：转载导航残留、节号与标题拆行、脚注 [2] 重复且 [3] 缺定义；术语 4：`nomologically` 两处误译「法理意义」、ethics of belief 误作「信仰伦理学」两处）；台账第 11 条；`ref-errata` 182 行。
* rev 16（2026-12-24 01:55）：aesthetic-judgment 重建版残留的目录标题块（22 行）并入 front-matter，正文由 128 段修至 105 段（正文 86＋标题 19）；重算 `norm_sha256`、重跑对齐（85 行，其余条目不变）；全篇通读 37 条，台账第 10 条。
* rev 15（2026-12-23 23:55）：按用户指令把 88 MB 的 `diff/sentence-diff.jsonl` 按文章拆为 `diff/items/<slug>.jsonl`（245 片，同文章多语种合一片）＋`diff/manifest.jsonl`，删除单体；`scope` 复算结果不变（501 段／1,576 句）。
* rev 14（2026-12-23 23:40）：liberty 收口；aesthetic-judgment 重抓重建（js_content 块级重建 128 段，目录移入 front，body_defect 解除）；交付 `sentence-diff` 与 `scope`；`sep check xref` 0 违规。
* rev 13（2026-12-23 22:10）：用户追加裁定 Q14–Q20 落文；§16 改写（非中文只排除三表交叉，句子差异照做）；§17.1 完整性改「中文阈值＋非中文分语种分档」；`read-through.jsonl` 升 `/2` 并复算（7 条齐、issue 计数与 TSV 对齐、补 moral-dilemmas）；评价范围按去重后 257 篇计。

## 9 用户裁定（2026-12-22 18:17）

| 项 | 用户裁定 | 落地 |
| ---- | ---- | ---- |
| Q1 编号 | 确认 083 | `specs/083-multilingual-xref-archive` |
| Q2 作者单位释义 | 同意：译者／编者实名＋单位；项目级主编单位不代单篇译者单位 | 准入线按此执行；`philosophy.ru` 因无逐篇译者署名与单位，本轮记 `pending`（有项目主编、无单篇译者） |
| Q3 中文他译 | 同意：纳入 `zh-Hans` 层，逐篇同标准审；机翻（含 ChatGPT 翻译＋人工校对）排除 | 本轮试点纳入澎湃／法哲学与政治哲学论坛《洛克论人格同一性》（译者周飞童，中国社会科学院大学哲学院） |
| Q4 版权与全文 | **所有的都公开**（与主代理建议相反：公开仓存全文） | 全部来源全文入公开仓 `baseline/xref/texts/`；每源记 `rights_note`；风险与撤回机制见 §9.1 |
| Q5 语种优先级 | 全批准：先俄、葡、日、波斯、中他译；意／法／西／德／韩入专项探测 | P1 已启动；本轮试点先落葡（SIF）、日（早稻田）、中他译（澎湃）三源 |
| Q6 工具 | 全批准：`sep xref` Rust CLI（lookup／show／list／audit） | 本轮实施最小四命令＋`sep check xref` 门禁 |
| Q7 规则接口 | 全批准：先只写入审校记录，不改 `rules/04`；试运行后再议入规 | 落 `baseline/xref/README.md` 使用规则；`rules/04` 不动 |

### 9.1 Q4 公开归档的合规声明（用户明示裁定）

* 用户 2026-12-22 明示“所有的都公开”，即外译本规范化全文入库公开仓 `taophilosophy/SEP-CN` 的 `baseline/xref/texts/`；本卡照此执行并留痕。
* 已登记 `rights_note`：葡 SIF 第 12 册为 CC BY 4.0；日 早稻田法学为机构库 open access（版权归早稻田大学法学会）；中 澎湃／法哲学与政治哲学论坛译文为媒体公开转载（译者周飞童，原载公众号，版权归原作者／译者／媒体）。
* 风险：公开仓再发布可能超出 SEP 许可与译者／出版社授权范围；如权利人来函，按 `baseline/xref/README.md` 的撤回程序单条移除（`git rm` 对应 text＋catalog 行，门禁不要求已删除条目存在）。
* 主代理建议（记录在案，不阻却执行）：公开仓仅存元数据＋链接；全文私存。该建议被用户 Q4 明确否决。

## 10 本轮执行记录（rev 1，2026-12-22）

### 10.1 已落地文件

- `rules/adr/0132-多语种译本对照归档与公开仓全文.md`（ADR 索引已登记）。
- `baseline/xref/README.md`（准入线、schema、校对使用规则、Q4 公开与撤回程序）。
- `baseline/xref/sources.json`：4 个来源（3 admitted＋1 pending：`ru-philosophy-ru`，因无逐篇译者，记 `no_author`）。
- `baseline/xref/catalog.jsonl`：9 条 admitted 条目：
  - 葡 `pt-sif-ufpel` 7 条（SIF 第 12 册：cognitive-science、computational-mind、content-teleological、modularity-mind、embodied-cognition、emotion、cognition-animal；逐篇署名 Tradução/Revisão 带单位；CC BY 4.0）。
  - 日 `ja-waseda-2024` 1 条（moral-responsibility，早稲田法学 3 回合卷；十河隼人译，単位据 researchmap：広島修道大学法学部准教授）。
  - 中他译 `zh-thepaper-2024` 1 条（locke-personal-identity；周飞童译，中国社会科学院大学哲学院；澎湃号转载“法哲学与政治哲学论坛”）。
- `baseline/xref/texts/` 9 个规范化正文（合计约 1.2 MB）；`baseline/xref/evidence/` 4 份署名／许可证据。
- `sep-core/src/xref.rs`：`sep xref list|lookup|show|audit`；`sep check xref` 门禁接入 `check --all` 与 `gates()`（门数 28→29）。

### 10.2 验收证据（本轮）

- `sep check xref`：`{"sources":4,"items":9,"counts":{"admitted_items":9,"admitted_sources":3,"pending_sources":1},"violations":[]}`，退出 0。
- `sep check layout`／`junk`／`doc-size`／`python-zero` 通过；`sep check --all` 29 项中 `xref` 通过，仅 `stages` 的既有未提交改动项（`ST5`，他人工作区改动）红，与本卡无关。
- `cargo test --locked --lib xref` 3 项通过；全量 `cargo test --locked` 1239 通过、1 失败（`assembly::reassemble` 既有工作区改动，与本卡无关）。
- `cargo clippy --all-targets -- -D warnings`：新增 `xref.rs` 0 告警；余 2 项报错来自他人未提交/未跟踪文件（`assembly/article_ledger_extract.rs`、`yuanwen/macros.rs`）。
- `sep xref lookup cognitive-science`、`sep xref show locke-personal-identity --lang zh-Hans --path-only`、`sep xref list --status admitted`（9 条）实测通过。

### 10.3 P1 续查（2026-12-22 晚）

- **葡 SIF 42 册已全量核完**（Zenodo `gpif2025` 社区）：42 册均 CC BY 4.0；237 篇；40 册有书内 SEP 授权声明；`Teologia II`（15616889）与 `Teologia III`（15616939）书内无授权声明；237 篇中 236 篇书内有可核译者单位，唯《Filosofia das Emoções》（15616460）第 1 篇译者 Flávio Williges 书内无单位待外部核；第 38 册（17203290）为葡中双语（葡 3 篇＋中 3 篇）。详见 `results/p1-2026-12-22.md` 与 `results/sif-audit-2026-12-22.json`。
- 其他 P1：philosophy.ru／brickofknowledge 维持 pending（无逐篇译者）；土耳其 Öncül Analitik Felsefe 有译者名无单位；波斯 Qoqnoos 官网 1–11 合集＋单册有译者名无单位；日 早稻田 1 条已入 pilot，CiNii 其余 19 条多为引文非译本；意／法／西／德／韩仍未证实成规模项目。

### 10.5 P2 落地（2026-12-22 晚）

- SIF 42 册全量落库：`catalog.jsonl` 232 条（SIF 230＝`pt-sif-ufpel` 227［224 admitted＋3 pending］＋`zh-sif-ufpel-17203290` 3 admitted；另有 ja 1、zh 1）；`texts/` 共 229 个 admitted 正文；`sep check xref` 0 违规。详见 `results/p2-sif-2026-12-22.md`。
- 计数修正：P1 237 → 230（去组织者名单误命中 1、IEP《Encarnação》非 SEP 1、第 30 册 11 个正文/补篇合并为 6 条减 5）。
- 3 条 pending：`15547043__xunzi`（Leandro Ferrari 无院校单位）、`19637924__affirmative-action`（Peri Alexander da Silveira）、`19637924__hate-speech`（Lucas Melchior）；不入参照集。
- 42 册 CC BY 4.0；40/42 书内有 SEP 授权；Teologia II/III（15616889/15616939）逐条 rights_note 标注。

### 10.6 P4 公众号标题核对与全文归档（2026-12-23）

- 范围：`catalog.jsonl` 中 `source_id=weixin-cn` 的全部 88 条（收尾快照；含 P3 主表、P3 补遗、P4 新抓、后续新浪转载、元宝检索与 freewechat 镜像新增）；逐条对照 SUMMARY 标题、术语表、人名表，产出 `results/p4-title-consistency-2026-12-23.md` 与 `.tsv`。
- 结论：52 条一致／36 条需关注（14 一般不一致、10 与 SUMMARY 不一致但合术语表、3 简称、2 亦作形、2 标点、1 意译、1 旧题、1 非译文、1 选译篇名、1 与 SUMMARY 一致但与术语表不一致）。
- 全文：直抓 21 篇 mp.weixin.qq.com 原文＋后续新浪转载/澎湃/元宝检索/freewechat 镜像补遗 26 篇（含 ancient-soul、adorno、legitimacy、wang-yangming、meritocracy、property、public-reason、moral-dilemmas、al-farabi、school-salamanca、locke-political、concepts、toleration、education-philosophy、rule-of-law、rawls、perfectionism-moral、locke-moral、political-obligation、aesthetic-judgment、time 等）；收尾快照 31 条 admitted（含补证升级的 justice、altruism），全文入 `texts/zh-Hans/`；16 条 pending／rejected 存 `evidence/weixin-cn/snapshots/`；2 条（history、moral-luck）遇验证页仅存目。`weixin-cn` 来源升 admitted（多号容器，单条仍逐条按 Q2）。
- 术语／人名：只读核对 TBX 渲染表，未手改 `zh/shu-yu-biao.md`／`zh/ren-ming-biao.md`、未写 TBX；既有表间冲突列入报告 §6 移交 073 写队列裁定。
- 证据：`baseline/xref/evidence/weixin-cn/p4-2026-12-23.md`；`sep check xref` 0 违规。

### 10.7 P3 验收补证与门禁修正（2026-12-23）

- P3 试金石验收：新增 `results/p3-acceptance-2026-12-23.md`，对 pt SIF `cognitive-science`、ja 早稻田 `moral-responsibility`、zh 澎湃 `locke-personal-identity` 三件逐项核对署名单位／许可／版次／规范化／哈希／节级对应，并记录疑点探测演练（日译本 `accountability` 在第 1、2 回分别作“説明可能性／清算可能性”）；结论：P3 通过；俄 `philosophy.ru`、波斯 Qoqnoos 未通过，留 P1。
- 门禁修正：`sep-core/src/checks/quotes.rs` 的排除前缀加入 `baseline/xref/`（Q4 归档须保留原语种用字，含日文「」），并补单测；`baseline/xref/README.md` §5 记明豁免。`sep check quotes` 0 命中，`sep check --all` 29/29 通过。
- 文档：本文件头部与 `specs/README.md` 的 rev 标注由 rev 1 校正为 rev 5。

### 10.8 全文抓取续行（2026-12-23）

- 升级：`weixin-cn__justice`（陆鹏杰、范震亚；范震亚单位经外部核证为中国社会科学院哲学研究所）与 `weixin-cn__altruism`（王宝锋；中山大学哲学系博士后）由 pending 升 admitted，快照转正文并删快照；全库 260 admitted／50 pending／10 rejected，`sep check xref` 0 违规。
- 新增抓取：freewechat 镜像账号列表抓取（哲学前沿philontier 14 篇、法哲学与政治哲学论坛 1473 篇、政治哲学研究 876 篇、法律思想 796 篇、思考拉儿童哲学研究中心 11 篇、教育学报 245 篇）并逐项匹配待抓标题；确认 `感受质`（哲学前沿philontier，2022-07-29，林崧驰译）即已在库之 `weixin-cn__qualia-philontier`；`哲学园` 国际法哲学镜像页为空页（无标题/正文）；康德先验观念论页正文为图片，未获文字全文。
- 检索结论：freewechat 站内搜索按账号名/译者名/标题词均未命中剩余 pending（children、feminism-moralpsych、bosanquet、panpsychism、well-being、experimental-jurisprudence、international-law、liberalism、ideology、heidegger、locke 等）；元宝 SearchPro（累计 199 次）与通用检索（含 site:mp.weixin.qq.com）仅见知乎/豆瓣/B 站等非公众号转译，未获公众号原文 URL。
- 维持 pending 的硬约束：zzzx 32 条（公众号「政治哲学研究」译文目录，无逐篇 URL）；feuerbach（译者无单位）；qualia（仅署“译者授权发布”，正文未署译者名）；metaethics、reference-sina（无译者署名）；kant-transcendental-idealism（仅图片）；essential-accidental、marx、rule-of-law-guangfulin（译者单位未核）；history、moral-luck（遇验证页且无译者）；schopenhauer（译者为中学教师，按 Q2 不入）；children 等 11 条无 URL/正文。

### 10.4 待续（P1 剩余）

- 俄：核 `philosophy.ru` 纸本版权页／逐篇译者页，`brickofknowledge` 文章级署名；日：其他期刊单篇；波斯：Qoqnoos 逐册译者单位；土：译者单位；中他译：期刊与公众号逐篇审（排除 ChatGPT/DeepL 标注）。
- 葡 SIF：P2 前逐篇落账（slug 映射／页码／译者单位结构化／所据 SEP 版次）；Teologia II/III 授权证据待补；Flávio Williges 单位待外部核；第 38 册中文 3 篇转 `zh-Hans` 层。
- 意／法／西／德／韩：专项探测（尚无成规模项目证据）。

## 11 并入 073：段落级 0 信任校对与术语/人名提取（rev 7，2026-12-23）

### 11.1 定位方式变更（用户 2026-12-23 指令）

- **原文链接非必要**：条目的定位符可以是「公众号名＋标题（＋发布日期）」。`url` 字段可写 `weixin://公众号/<号名>`；真实 `mp.weixin.qq.com` 链接在可得时仍优先记录。
- 正文可来自可核镜像（freewechat PoW 页、新浪／澎湃／网易转载页），仍须 `raw_sha256`＋`norm_sha256`；无正文者保持 pending。
- 该变更只放宽「定位」，不放宽「人证」（译者实名＋单位）与「非机翻」两条准入线。

### 11.2 0 信任原则

1. 先以 `en/<letter>/<slug>.md` 为**底本**按段落切分（`p_id = <slug>#s<节>.p<段>`）；译本段落只作对齐对象。
2. 译本「自带原文」（中英对照页）不豁免复核：须逐段核对所引英文与 `en/` 是否一致，版本差显式记 `sep_edition` 与差异。
3. 对齐先按节标题，再按段；中文常合并英文多段，记 `mapping=merged`，不据此判漏译。
4. 任何 🔴/🟡 标记均须对照 `en/` 原文人工复判后才可 `confirmed`；不得凭字数比例直接改 `zh/`。

### 11.3 中文译本质量检查（仅中文层）

- 检查项：漏译（整节／整段）、衍文、未译英文长串、术语前后不一致、人名译法冲突、数字与引文错误、语句不通。
- 非中文译本（葡、日、俄、波斯等）**不翻译**，只作术语、结构与歧义参照；不参与中文质量判定。

### 11.4 独立结构化存储

- `baseline/xref/align/align.jsonl`（`sep-cn-xref-align/1`）
- `baseline/xref/align/quality.jsonl`（`sep-cn-xref-quality/1`，🔴🟡⚪＋`status`）
- `baseline/xref/align/lex.jsonl`（`sep-cn-xref-lex/1`，term／person／toc）
- 字段与使用规则见 `baseline/xref/align/README.md`。

### 11.5 对 073 的接口

- 083 是 073 的**子任务**，登记于 `specs/073-.../ren-wu-shu-073.md` §13；不改变 073 的 119 单元计数。
- `lex.jsonl` 的 term／person／toc 候选与 `baseline/termbase/terms.tbx`、`persons.tbx` 的冲突，只提交 073 写队列裁定；083 不手改两表、不写 TBX。
- 083 只提供证据与候选，不改变 073 的六道验收与判定权。

### 11.6 试点与全量（rev 8）

- 首批 3 条（`moral-dilemmas`、`concepts`、`legitimacy`）：381 条对齐、337 条质量标记、662 条词条候选；报告 `results/p6-align-pilot-2026-12-23.md`。
- 全量 35 条中文 admitted：**4,611 行对齐**（one-to-one 2,145／merged 1,793／anchor 638／front-matter 35）、**1,066 条质量标记**、**1,066 条复核结论**、**3,306 条词条候选**、**3,306 条 TBX 比对**；报告 `results/p6-align-full-2026-12-23.md`。
- 复核另修 10 条正文结构缺陷（7 条单行合并、education-philosophy 0 段、meritocracy 丢前段、3 条 PDF 引文碎片），并剥离 35 段前置元信息；全部重算 `norm_sha256`，`sep check xref` 仍 0 违规。

### 11.7 质量标记口径（rev 8）

- 不再自动发 🔴；所有结构／比例异常一律 🟡，复核结论另存 `quality-review.jsonl`。
- `ratio` 异常只作提示：`ratio-low` 记 `en≥200 且 zh<25 且 ratio<0.08`；`ratio-high` 记 `ratio>1.15 且 en≥120`。
- 复核结论分 `mapping-merged`／`mapping-short-para`／`accepted-omission`／`confirmed-structure`（不必重复劳动）与 `needs-human-*`（进人工队列）。全量需人工 465 条。

### 11.8 与两表的比对（rev 8）

- `lex-tbx.jsonl`：key 归一化（小写、去冠词、去括注），解析 TBX 的「亦作／又作／或译」别名与「；」多值；`zh_quality=weak` 的切片不参与冲突判定。
- 结论：absent 2,883、consistent 68、conflict-high 18、conflict-low 38、lex-no-zh 17、tbx-no-zh 6。
- 冲突清单 `results/p6-lex-tbx-conflicts-2026-12-23.tsv`（47 行）交 073 写队列；083 不改两表、不写 TBX。

## 12 去重：同译者同一译文只留一份（2026-12-23 用户指令）

### 12.1 判据

同一 `slug`、译者集合相同、正文归一化后相似度 ≥0.95，判定为重复（转载、重刊、合集重复收录）。

### 12.2 保留规则（canonical）

1. 所据 SEP 版次明确且更新者优先；
2. 版次相同或均未知时，首次归档者优先（`fetched_at` 早）；
3. 双语卷（同一册含中／葡两半）优先于单语册；
4. 其余记 `admission=rejected` ＋ `reason_code=duplicate` ＋ `superseded_by`（指向 canonical 的 `id`）＋ `superseded_note`：`archive_path` 置空、删除正文、保留 `url`／`raw_sha256`／`norm_sha256`／`publication`，**不再参与校对与评价**；`refetch_policy=deny`。`superseded` 不是合法 `admission` 值（三态只有 admitted／pending／rejected）。

### 12.3 已识别重复（2026-12-23 勘察）

| slug | 译者 | 重复条目 | 处置 |
| ---- | ---- | ---- | ---- |
| `mohism` | Eduardo Vichi Antunes | `pt-sif-ufpel-15547043__mohism`／`pt-sif-ufpel-17203290__mohism` | 后者（双语册）canonical，前者 superseded |
| `mohist-canons` | Gustavo Fiorello | 同上两册 | 同上 |
| `school-names` | Eduardo Vichi Antunes | 同上两册 | 同上 |

其余 6 个「同 slug 多 admitted」为不同语种／不同译者，不属重复。

### 12.4 验收

`catalog.jsonl` 无「同 slug＋同译者集合」的重复 `admitted`；`superseded` 条目无 `archive_path`；`sep check xref` 增 `duplicate` 校验项（同 slug＋同译者集合出现两次 admitted 即红）。

实现口径（2026-12-25 核对）：`admission` 只有三态，去重条目以 `rejected` 承载，`superseded_by` 指向保留条目；`sep check xref` 的 `duplicate` 谓词按“同 slug ＋ 同译者集合出现两次 admitted”判红。

## 13 合格译文：SEP 原文版本标准化与句子级差异（2.1）

### 13.1 原文取源与版次

- 取源：`https://plato.stanford.edu/archives/<edition>/entries/<slug>/`（`edition` 取 `sep_edition`；未标版次者按 §18 Q8 裁定处理）。
- 版次证据优先级：译文题注所引 `archives/…` URL ＞ 译者说明 ＞ `sep_edition` 字段 ＞ 推定（须标 `edition_inferred=true`）。

### 13.2 清洗与归一化（存 `baseline/xref/src/<edition>/<slug>.jsonl`）

- 清洗：去导航／页眉页脚／「About SEP」／搜索框／版权横幅；保留正文、Notes、Bibliography、Related Entries，按 `role=body|note|bib|related` 分类。
- 归一化：HTML 实体解码、软连字符（U+00AD）删除、`&nbsp;` 转空格、连续空白折叠、弯引号统一、破折号统一、脚注标记统一为 `[n]`、数学与斜体保留原字符。
- 结构化：`{"schema":"sep-cn-xref-src/1","slug","edition","p_id","role","order","text","sha256"}`；段级一行，`p_id=<edition>/<slug>#<role>.pNN`。
- **删除未清洗原文**：raw HTML 只在内存中存在，落盘即删；仅保留 `raw_sha256`、`url`、`fetched_at`、`http_status` 于 `src/manifest.jsonl`（否则无法复算与追责）。

### 13.3 与既有底本逐句比较

- 句子切分：英文按 `[.!?]` ＋缩写／编号／书名保护；中文按 `[。！？]` ＋引号保护。
- 比较对象：`src/<edition>/<slug>.jsonl`（译文所据版次）与 `en/<letter>/<slug>.md`（当前工作底本）。
- 输出**按文章分片**：`baseline/xref/diff/items/<slug>.jsonl`（同一篇文章的多语种／多版次存一个文件），行式 `{"slug","item_id","edition","sent_id","src_text","en_text","verdict":"same|changed|only-src|only-en","sim","src_p","en_line"}`；`sim` 为归一化后字符级相似度，≥0.92 判 `same`。分片清单 `diff/manifest.jsonl`（`slug/path/items/editions/sents/bytes/sha256`）为唯一索引。
- 差异处置：`only-src`／`changed` 对应的译文句子写 `align/scope.jsonl`，`proofread_scope=excluded`，理由 `edition-mismatch`；**不参与**以 `en/` 为底本的校对。评审如需，只能以 `src/<edition>` 为底本另行校对。
- **交付状态（rev 14，2026-12-23 23:40）**：`diff/sentence-diff.jsonl` 164,492 句对，覆盖 254／257 条（3 条缺口显式登记）；`align/scope.jsonl` 501 段／31 条，段落级排除，覆盖 1,631 个 `changed` 句。口径与限制见 `results/p10-sentence-diff-2026-12-23.md`。

### 13.4 验收

- 每条 `admitted` 且有明确版次的条目，`src/` 有对应结构化文件与 manifest 记录；
- `diff/items/<slug>.jsonl`＋`diff/manifest.jsonl` 覆盖全部可比条目，`scope.jsonl` 的 excluded 句可从分片复算；
- 仓库无未清洗 raw HTML（`git ls-files | grep -E '\.html$' | grep xref` 为空）。

## 14 不合格译文：仅留元数据（2.2）

- 对象：`pending`／`rejected` 条目。
- 保留：`id`／`source_id`／`slug`／`title`／`translator`／`publication`／`url`／`reason_code`／`fetched_at`／`raw_sha256`／`norm_sha256`／`admission`。
- 删除：正文文件（`texts/` 下非 admitted）、正文快照（`evidence/*/snapshots/*.md|*.html|*.json`）。
- 防复发：`catalog.jsonl` 置 `refetch_policy=deny`（`rejected` 永久；`pending` 需用户逐条批准方可再抓）。
- 验收：`pending`／`rejected` 无 `archive_path`；`snapshots/` 目录为空或已删；`refetch_policy` 字段齐全。

## 15 三表与目录交叉复核（限中文）

### 15.1 抽取（`lex.jsonl` 扩充）

| 类 | 抽取法 | 字段 |
| ---- | ---- | ---- |
| 术语 | 「中文（English）」括注对；高频复现译名（≥2 次且英文原形可锚定） | `kind=term`、`zh`、`en_candidate`、`zh_quality` |
| 人名 | 括注对（首字母大写 2–3 词）；中文译名与拉丁串同段邻近 | `kind=person` |
| 目录 | 节标题译文 ↔ `en` 节标题；译本自带目录行 | `kind=toc` |

### 15.2 比对

- 术语 ↔ `baseline/termbase/terms.tbx`；人名 ↔ `persons.tbx`；目录 ↔ `en` 节标题与 `zh/SUMMARY.md`／`zh/mu-lu-s.md` 分类。
- 结论四态：`consistent`／`conflict`／`absent`（新候选）／`table-missing`（表无中文名）。
- 输出 `align/lex-tbx.jsonl`（已有）与新增 `align/toc-crosswalk.jsonl`。

### 15.3 边界

- 仅 `lang=zh-Hans`；非中文不参与（§16）。
- 083 **不写 TBX**、不改 `zh/shu-yu-biao.md`／`zh/ren-ming-biao.md`／`zh/SUMMARY.md`；冲突只交 073 写队列。

## 16 非中文译本边界

`pt`／`ja` 等：不翻译为中文；**不参与术语表、人名表、目录的三表交叉复核（§15 限中文）**；其余环节一律参与——§12 去重、§13 原文标准化与句子级差异（比较对象是 `src/<edition>` 与 `en/`，两者均为英文，与译本语种无关）、§17 评价（非中文不设术语／人名维度，完整性按语种分档）。

> 口径澄清（Q19，2026-12-23）：非中文排除的是**词汇／术语／目录三表**的交叉，不是原文比对与句子差异。此前将 §16 读作「非中文不参与句子差异」属误读，已按用户裁定更正。

## 17 综合评价体系与评价书

### 17.1 维度与权重（满分 100，全部可复算）

| 维度 | 权重 | 量化口径 |
| ---- | ----: | ---- |
| 来源可靠性 | 25 | 译者实名＋单位（10）、SEP 许可或学术期刊（8）、许可／授权明确（4）、URL 可核（3） |
| 完整性 | 20 | 中文：中英字符比（正文段，0.18–0.55 满分，偏离线性扣分）、节覆盖率、文献节是否译；非中文：译文／英文原文字符比按语种分档（`eval/ratio-bands.json`，各语种以 3–5 条样本校准并留论证）、节覆盖率、文献节是否译 |
| 术语一致性 | 15 | 与 `terms.tbx` 冲突率（`clean` 切片），0 冲突满分 |
| 人名一致性 | 10 | 与 `persons.tbx` 冲突率 |
| 结构可对齐性 | 10 | `confidence=high` 占比、`anchor` 占比 |
| 译注与学术规范 | 10 | 译者注／术语对照／无 AI 标注／无删节声明缺失 |
| 底本可核性 | 10 | 版次明确（5）、`src/` 原文可得（5） |

- 总分 = Σ(权重×维度得分)。人工项（准确性抽检）单列 `accuracy_not_scored`，不混入总分，避免主观污染。
- 层级：`ex≥95`｜`sss 90–94`｜`ss 85–89`｜`s 80–84`｜`a 75–79`｜`b 70–74`｜`c 60–69`｜`d 50–59`｜`e 40–49`｜`f<40`。

### 17.2 输出

- `baseline/xref/eval/score.jsonl`（条目级，含各维度分与依据字段）、`eval/source-score.jsonl`（来源级汇总）。
- `specs/083-…/results/eval-report-2026-12-23.md`（人类可读结论）。
- **`specs/083-…/results/评价书.pdf`**：封面、方法与口径、全库汇总、分层名单、来源对比、异常与改进项；由 Chrome 无头打印生成（`chrome --headless --print-to-pdf`），HTML 母版一并入库。

### 17.3 验收

- 逐条可复算（每维度给公式与数据源）；分层名单与 `score.jsonl` 一致；PDF 与 HTML 母版同源同版。

### 17.4 非中文条目的可算权重归一（Q23 裁定，2026-12-25）

§16 划定非中文不参与术语／人名／目录三表交叉，故七维中有**三维对非中文结构性不可算**：

| 维度 | 权重 | 非中文为何不可算 |
| --- | ---: | --- |
| 结构可对齐性 | 10 | `align.jsonl` 仅中文 35 条有段落对齐（非中文只做 `para-index-nonzh` 索引） |
| 术语一致性 | 15 | §16 不做 TBX 交叉 |
| 人名一致性 | 10 | 同上 |

因此非中文条目**按可算权重归一**（葡文当前可算 65 分权重）：

- `score.jsonl` 每行同时给 `total`（原始分，未归一）、`scored_weight`（该条可算权重之和）与 `normalized_total = total / scored_weight × 100`；
- **分层（十级）用 `normalized_total`**，`total` 保留供反算与跨语种对照；
- 中文 35 条可算权重为 100，`normalized_total == total`，不受此条影响；
- 日文样本仅 1 条（`moral-responsibility`），完整性按 §18 Q15 只计「节覆盖率＋文献节」，字符比维度不设；
- 每个不可算维度记 `score=0` 并进 `unscored`，`missing` 字段必须写明「为何不可算」（如「§16 边界：非中文不做 TBX 交叉」），**禁止静默记 0**（§17.3 逐条可复算）。

> 实测依据：2026-12-25 对已通读 60 条试算，`structure` 缺 60/60、`terminology`／`persons` 各缺 25/25（葡文部分），`scored_weight` 为 65（葡文）／100（中文）；60 条 `total` 49.0–84.52，分层 `ex 8／sss 7／ss 5／s 12／a 19／b 7／c 2`，见 `baseline/xref/eval/score.jsonl`。
>
> 同日复核修正两项实现缺口（Q27 复核）：① 译注标记集漏葡语通行缩写 `N.T.`／`N. T.`（22 条 pt 缺口里 9 条文本确有 `N.T.:` 译注）；② 非中文「文献节是否已译」原只查 `quality.jsonl`（仅中文 35 条有标记）而整项不可算，改由译文文本直检 `Referências`／`Bibliografia`／`References`（25 条里 14 条可判）。修正后缺口：`completeness` 98→80 条次、`scholarly_note` 45→36 条次。

## 18 裁定记录（Q8–Q11，2026-12-23 用户答复）

- **Q8 版次未知**：按**译文发布时间＋文内信息**推断（题注 `archives/…` URL ＞ 译者说明所引版次 ＞ 文内「首版／修订」日期 ＞ 发布时点对应的最近归档版次），推定结果标 `edition_inferred=true` 与 `edition_basis`；不得简单套用「最新版」。
- **Q9 去重保留**：按 §12.2（版次明确且新者优先 → 首归档者 → 双语卷优先）；本轮 3 组均取双语卷 17203290 为 canonical。
- **Q10 原文证据**：raw HTML 不落盘，`src/manifest.jsonl` 记 `raw_sha256`／`url`／`fetched_at`／`http_status`／`bytes`，可复算、可追责。
- **Q11 评价范围**：260 条全评；分层名单分**中文榜（35）**与**非中文榜（225）**，非中文不设术语／人名维度。
- **Q12 标准化范围**（追加裁定）：**全部 260 条**做原文标准化与句子差异，不抽样。
- **Q13 准确性口径**（追加裁定，2026-12-23 19:10 用户改判）：**机械全量代理＋全篇人工通读**，禁止抽查。
  - 机械层：段覆盖率、数字／年份集合、术语／人名冲突率、未译长串、比例异常，逐条出 `eval/accuracy-proxy.jsonl`。
  - 人工层：每条译文全篇通读一轮（不是抽段），逐段留判据，产 `eval/read-through.jsonl` 与 `eval/issues/<item_id>.tsv`；`reader`、`date`、`paras_read`、`verdict`（`ok|query|changed`）齐全，支持断点续跑。
  - 两层结论分别列示，不合并为单一「准确性分」；人工层未完成的条目标 `read_through=incomplete`，不得进入最终分层名单。
- **Q14 非中文准确层**（2026-12-23 22:00 用户答复）：**全篇人工通读**，与中文同标准；260 条全做，不因语种豁免。
- **Q15 非中文完整性口径**（同上）：**按语言分档阈值**。中文沿用 0.18–0.55；pt／ja 各以 3–5 条样本校准字符比区间，写 `eval/ratio-bands.json` 并留校准论证；不得直接套用中英阈值。
- **Q16 内容缺陷处置**（同上）：归档文本**保持原样不改**（内容层不修订）；缺陷只登记于 `eval/issues/<item_id>.tsv`，并另建跨条目 `eval/ref-errata.tsv` 交 073 勘误体系，交叉校对引用缺陷句时按表避让或降权。
- **Q17 评价书节奏**（同上）：**严格一版到位**——待全部 257 条（见 Q20 计数更正）通读与评分完成后，一次生成 `评价书.pdf`；期间只出 md 阶段报告，不出半成品 PDF。
- **Q18 非中文通读判据粒度**（同上）：**逐段，同中文标准**；每段一条判据，产 `read-through/<slug>.md` 与 `issues/<item_id>.tsv`，`paras_read` 须等于该条正文段数。
- **Q19 §16 口径澄清**（同上，纠正 AI 误读）：非中文不参与的是**术语表／人名表／目录三表交叉**；§13 句子级差异照做（`src/<edition>` 与 `en/` 均为英文，与译本语种无关）。§16 已据此改写。
- **Q21 对齐口径**（2026-12-24 11:20 用户裁定：按其要求的「最佳建议」执行，即 **B**）：`education-philosophy`、`impartiality`、`qualia`、`metaphysics` 四条改用 `src/<edition>` 重建段落级映射，标 `align_mode=src-edition`；其余 31 条维持 `en/` 映射。重建后须按新 `p_id` 重映射对应 issues。
- **Q22 计数口径（建议，待确认）**：归档与通读按**篇 257**，评分逐篇；榜单与评价书按**词条 248**（同词条多篇取最高分入榜，另一篇列作对照译本）。
- **Q20 评价范围计数更正**（2026-12-23 22:10，据 `results/dedup-2026-12-23.md` 复算）：catalog admitted 260 篇为去重前口径；按 §12 去重后实际入库 **257 篇 = 中文 35 ＋ 葡文 221 ＋ 日文 1**，非中文 **222 篇**。评价与通读范围以 257 篇为准，Q11 的「225」按此更正。

