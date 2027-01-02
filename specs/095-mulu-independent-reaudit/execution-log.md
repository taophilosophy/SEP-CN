# specs/095 执行日志

## 2027-01-01 立项与基点

- 用户 18:11 重发 2026-12-31 的同一指令；仓库现状：091 已于 2027-01-01 06:34 完成（提交 7ca6bdc0／412b8945／c25ec541／58ca8c9c，spec 状态「已完成」，门禁 33/33）。
- 开工：`sep sync pull`（fast-forward 到 `604e1c84`：复核续修九）；`git status` 干净；远程 CI 对 `604e1c84` 全绿（Rust 内核／门禁矩阵等）。
- 本机 `state/sep.exe` 构建于 16:19，落后于 HEAD（17:40 提交）→ 本机 `sep check --all` 一度 32/33（golden check_prose 红，属旧二进制），已按 HEAD 后台重建 `cargo build --release --locked`（构建中）。
- 用户提问环节选定：**新一轮独立全量复评**（新立 095 卡；不看 091 结论，以 091 写回后的现状为被评对象，独立重评 1877 条，再与 091 对照出漏网与误判；先报后改）。
- 用户 18:24 追加裁定（原话）：“允许多个子代理，且必须逐个联网查询”——当轮子代理授权（ADR-0034／ADR-0153）：多个子代理并行、只读评估、逐条联网；只写 `state/095/slices/`，主代理核验并账。

## 2027-01-01 工具与队列

- `sep catalog mulu-audit queue --out state/095 --batch-size 100`：1877 条 → 19 批（queue-b01..19.tsv）＋ mech.tsv（277 行：pp_major_h1 256／pp_missing 15／authors_catalog 6）。
- 扩展扫描（本地脚本 `state/095/scan.py`，不入库）：
  - 作者栏 vs authors_en（规范化“名 姓”后）：差异 3（seq 30 authors_en 空；769 Sanchez, Jr.；1461 Ásta 单名式）。
  - 题名与术语表主形候选（suspect_term.tsv）：554 条（含大量误命中，待筛）。
  - 非史区 H1 的 pp_minor→H2 映射不一致（suspect_minor.tsv）：217 条（多为本地细分差异，待人工判）。
  - 作者命中人名表 421 人次；未命中 2262（多数为无汉名的合著者，待核）。
- 切片：`state/095/q20/q20-01..94.tsv`（20 条/片）；人名切片 `state/095/n20/n20-01..16.tsv`（20 人/片，315 位作者）。
- 提示词模板：`results/prompt-slice.md`（条目切片）、`results/prompt-names.md`（人名切片）。

## 2027-01-01 子代理派发

- 试金石：`sq20-01`（seq 1–20）先行，人工核读质量后放量。授权原句见上。
- 可写面：`state/095/slices/sq20-NN/`、`state/095/slices/n20-NN/`；禁止面：其余全部（含 `state/091/`、`specs/091-mulu-full-audit/`）。
- 验收：`sep catalog mulu-audit verify state/095/slices/sq20-NN --input state/095/q20/q20-NN.tsv`；人名切片主代理脚本核对。

## 2027-01-01 切片进度与 091 对照口径

- 机检：`sep catalog mulu-audit verify` 对 `sq20-01..30` 全通过（30 片／600 条，`bad_rows=0`）；用户 20:07 所述 12 片（01–10、17–18，240 条）已扩展为 30 片。人名切片 `n20` 尚未派发（16 片待办）。
- **091 对照口径修正**：091 写回时迁移 11 条条目（如 ammonius/simplicius、modality-medieval 等），当前 `mu-lu-s` 的 seq 相对 091 台账已漂移（实测 69 条 seq 错位，如当前 seq 160 dietrich-freiberg 在 091 台账为 seq 161，当前 163 john-italos 在 091 为 164，当前 172 demonstration-medieval 在 091 为 174，当前 332 montesquieu 与 091 同）。`state/095/post.py` 的 seq 对齐已改为 **slug 对齐**；候选清单 `state/095/candidates-1-30.tsv`（29 条维度候选）按 slug 对照 091。
- 12 片（01–10、17–18）共 12 条非 KEEP 候选（全部 091 判 KEEP）：title CHANGE 6（42／57／75／117／185／332）、title HOLD 4（10／18／89／172）、cls HOLD 1（160）、cls MOVE 1（163）。已独立联网复核，逐条呈报用户待裁（先报后改，未写库）。
- 30 片新增候选 17 条（209／210／211／254／256／261／269／277／282／390／418／437／448／493／497／521／555），待第一轮 12 条处置后逐条呈报。

## 2027-01-01 第一批 12 条呈报与写回（用户批准）

- 用户 20:30 裁定（原话）：“亚里士多德论不矛盾律还是亚里士多德论无矛盾律 ，其他的全部批准。”→ 42 取“不矛盾律”（合 terms.tbx principle of non-contradiction＝不矛盾律；无矛盾律仅见 mu-lu-s 节注，未入表），其余 11 条按主代理建议全部批准：6 改题名（42／57／75／117／185／332）、163 MOVE 至拜占庭新柏拉图主义、160 采用方案 A 在“中世纪晚期”下新设“科隆学派”节；10／18／89／172 维持现状。
- 写回：`zh/mu-lu-s.md`（6 题名＋2 分类迁移＋新节“科隆学派”＋删空节“莱茵兰神秘主义”）；`zh/SUMMARY.md`（6 题名＋别名行“实践理性——见中世纪的实践理性理论”）；词条 H1 6 件（a/aristotle-noncontradiction、d/diodorus-cronus、g/galen、a/aquinas-moral-political、p/practical-reason-med、m/montesquieu）；人名表 2 条（Diodorus Cronus 主形备注删旧题名；Montesquieu 塞贡达→塞孔达）走 `sep termbase set --kind persons`＋`sep termbase render --kind persons`；`sep catalog build-mulu` 重建 `baseline/mulu-map.json`。
- 记录：`results/changes-batch1.tsv`（8 条变动）。
- 门禁：按 HEAD（54ca4696）重建 `sep-core/target/release/sep.exe` 并复制 `state/sep.exe`；`sep check --all` 34/34 通过（含 golden，91.1 s）；`sep check mulu` hard_errors 0、title_diff 空、empty_sections 空；`sep check summary` hard 0、h1_mismatch 空、alias_fragments 空；`sep check toc-titles` 0 硬错；`sep check terms` exit 0。

## 2027-01-01 22:25 续轮：定位、授权与第二批 20 条候选呈报

- 用户 22:2x 重发同一指令（与 091／095 立项原话逐字相同）。基点：HEAD `ceab1015`（21:12），工作树干净；095 状态：已机检 38 片／760 条（sq20-01..31、33..36、38..40），缺 32、37、41–94 共 56 片；人名切片 16 片 315 人未开始；待呈报候选 20 条。
- 本轮提问与用户裁定（三问三答）：
  1. 本轮定位：**先只处理候选**（暂不续切片，先逐条呈报已产出候选并等裁定）。
  2. 子代理授权：**批准，按 095 口径**（多个子代理并行、逐条联网、只写 `state/095/slices/`，主代理核验并账；当轮有效，ADR-0034／0153）。本轮按裁定未派发，下轮续派须当轮再确认。
  3. 呈报节奏：**先呈报这 20 条**。
- 草稿修复：`state/095/slices/sq20-33/audit-sq20-33.tsv` 表头含 BOM 致 `sep catalog mulu-audit verify` 报 E_SLICE；主代理去 BOM 后复验通过（rows=20，bad_rows=0）。
- 主代理复核：20 条逐条回核当前 mu-lu-s 行号（091 写回后 seq 漂移，按 slug 重定位）、SUMMARY 别名行、terms.tbx／persons.tbx、en/ 原文 H1 与首段；对 HOLD 项与 H1 存疑项（novalis、levinas、pomponazzi、pascal-wager、physics-Rpcc、negritude、cugoano）另行联网复核。slice 原 basis 中凡以大众百科为主证者，一律改引术语表／人名表／SEP 原文／权威译本或学术刊物。
- 产出：`results/candidates-batch2.tsv`（20 条：CHANGE 11、HOLD 9；含主代理建议与连带同步项）。
- 主代理建议汇总：改 15 条（209／256／261／277／282／390／418／437／448／493／497／555／651／755／762），维持 3 条（210／269／521），维持题名＋改人名表 1 条（211），HOLD 改 1 条（254）。关联发现：660 descartes-ideas 与 256 同构（Theory of Ideas→观念论），建议同改，待用户裁定是否纳入。
- 状态：待用户逐条裁定；未写库；未派发子代理。

## 2027-01-01 22:5x 逐条裁定与第二批写回（用户批准）

- 用户指令「逐条问我」；20 条候选逐条提问并获裁定：改题 16 条（209／254／256／261／277／282／390／418／437／448／493／497／555／651／755／762）、维持 3 条（210／269／521）、维持题名＋改人名表 1 条（211）；连带事项 5 项均获准：① 660 同改「笛卡尔的观念理论」；② H3「道教」改名「道家与道教」；③ 节名改「杜波依斯与黑人精神」；④ terms.tbx 新增 Négritude＝黑人精神；⑤ persons.tbx 增补 Cugoano, Ottobah。
- 写回：`zh/mu-lu-s.md`（题名 17＋节名 2）、`zh/SUMMARY.md`（条目 17＋别名行 4：440／502／2414／2578）、词条 H1 17 件（`sep check summary --sync-headers`）、`baseline/mulu-map.json`（`sep catalog build-mulu`：rows 1877／links 1877）；`baseline/termbase/persons.tbx`（Pomponazzi 主形改「彼得罗·彭波那齐」＋源注；新增 Cugoano, Ottobah）、`baseline/termbase/terms.tbx`（新增 Négritude＝黑人精神，subjectField 哲学传统.非洲与非裔哲学，definition 已填）、`baseline/term-concepts.md`（Négritude 概念行）；`zh/ren-ming-biao.md`／`zh/shu-yu-biao.md` 由 `sep termbase render` 重渲。
- 过程纠错：Pomponazzi `--field source` 误改英文原词（TBX 里 basis 是 `source_ref`），已改回 `source`＝「Pomponazzi, Pietro」并改 `source_ref`；source 注中的「」触发 `check quotes`（10 处），改为“”后清零；Négritude 缺概念行触发 `check term-concepts`，补 `baseline/term-concepts.md` 行后 `--strict` 0 缺。
- 门禁：`sep check --all` 34/34 通过（含 golden）。变动清单：`results/changes-batch2.tsv`（22 行）；候选台账 `results/candidates-batch2.tsv` 已填 user_ruling。
- 注：工作树中 `sep-core/src/**.rs` 另有他会话未提交改动，本提交未 stage、未触碰。

### 子代理派发登记：095 剩余 56 片词条＋16 片人名（2027-01-01）

- 批准原句（逐字）：用户 2027-01-01 答问选「批准，按 095 口径（推荐）」（问：「按 ADR-0034／0153，子代理批准不跨轮继承，需本轮显式批准并写明范围。本轮是否批准派发只读评估子代理完成剩余 56 片词条（sq20-32、37、41–94）与 16 片人名（n20-01..16）？」）；呈报节奏选「分批量即时报」。
- 授权类型：当轮（ADR-0034／0153）
- 切片清单：词条 56 片｜输入 `state/095/q20/q20-NN.tsv`（20 行）｜输出 `state/095/slices/sq20-NN/audit-sq20-NN.tsv`＋`manifest-sq20-NN.json`；人名 16 片｜输入 `state/095/n20/n20-NN.tsv`（20 行，n20-16 为 15 行）｜输出 `state/095/slices/n20-NN/audit-n20-NN.tsv`＋`manifest-n20-NN.json`
- 允许代理类型：general-purpose（只读评估；联网用 WebSearch／WebFetch；只写本片草稿）
- 可写面：仅 `state/095/slices/sq20-NN/` 与 `state/095/slices/n20-NN/`（每片自己的目录）
- 禁止面：`baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`translations/`、`specs/`、`rules/`；不提交、不推送、不再扇出；禁读 `state/091/` 与 `specs/091-mulu-full-audit/`
- 并发策略：不设个数硬上限；资源自适应调度（先试金石 4 片：sq20-32、sq20-37、n20-01、n20-02；质量达标后逐步扩容，低内存暂停、熔断续跑）
- 验收命令：词条 `state/sep.exe catalog mulu-audit verify state/095/slices/sq20-NN --input state/095/q20/q20-NN.tsv`；人名 `python state/095/verify_names.py state/095/slices/n20-NN --input state/095/n20/n20-NN.tsv`
- 退回标准：契约校验失败、依据不符、禁用通道（大众百科作主证）、机械替换、越界写入、二次退回停用链路
- 复核人：主代理
- 回收记录（完成后补）：待各波次完成后登记

## 2027-01-02 第 1–4 波回收、逐条裁定与写回

- 回收与校验：`sq20-32`、`sq20-37`、`sq20-41..55`、`sq20-56..66` 逐片 `sep catalog mulu-audit verify` 通过（rows=20、bad_rows=0）；人名 `n20-01..04` 经 `state/095/verify_names.py` 通过（no_web_rows 空、key 闭合）。全部非 KEEP 候选逐条呈报，用户逐条裁定（台账 `state/095/rulings.tsv`，本地）。
- 写回（第 1–4 波已裁定项）：题名 12 件（al-khunaji、determinate-determinables、realism-about-metaphysics、doxastic-voluntarism、games-abstraction、russellian-monism、consciousness-unity、zombies、content-teleological、moral-psych-emp、altruism-empirical、wilhelm-wundt）；分类 4 件（al-qudat 移「伊本·阿拉比与苏非」；epistemology 上移「认识论总论」H3 直属；fechner、wilhelm-wundt 移「西方哲学史 > 现代哲学」H2 直属，删空节「人物」）；SUMMARY 条目与别名行同步；H1 经 `sep check summary --sync-headers`；`baseline/mulu-map.json` 重建。
- 人名表（persons.tbx）：King, Peter 拆分为作者条（1955– ，美国／加拿大）＋新增「King, Peter, 1st Baron King」（1669–1734，英国），并在 D3 撞形判例表 `specs/073-residual-consolidation/results/d3-collisions.tsv` 增组 345「彼得·金」豁免（异人）；Scholem 生年 1897→1892；Dasgupta 帕萨；Marion／Forster 补全名；Driver 茱莉亚·德莱夫；Hurka 托马斯·霍尔卡；Thomasson 艾米·托马森；Tiwald 田史丹；Gillon 布兰登·S. 吉伦；Parkes 格雷厄姆·帕克斯；Martini Bonadeo 切奇利娅；共 13 项，均经 `sep termbase set/add`＋`render`。
- 术语表（terms.tbx）：Animalism 主形改「动物主义（亦作“动物论”；心灵哲学）」＋源注，`render` 重渲。
- 门禁：`sep check --all` 35/35 通过（含 golden、collision-parity）。
- 注：工作树另有他会话并行改动（`sep-core/`、`.github/`、`rules/`、`specs/001`、`zh/d/digital-art.md` 等），本提交仅 stage 本会话相关路径。

## 2027-01-02 第 5–6 波裁定写回（第四批）

- 第 5–6 波非 KEEP 候选已逐条呈报、用户逐条裁定（台账 `state/095/rulings.tsv` 批 5，22 行）；本批写回：
  - 题名 14 件：reasons-internal-external（行动的理由：内在与外在）、concept-religion（宗教概念）、religious-pluralism（宗教多样性（多元论））、god-necessary-being（上帝与其他必然存在者）、moral-character-empirical（道德品格的经验进路）、morality-biology（道德与进化生物学）、personal-autonomy（个人自主性）、autonomy-moral（伦理学和政治哲学中的自主性）、legal-reas-interpret（法律推理中的解释与融贯）、feminism-argumentation（女性主义对论辩的观点）、feminism-autonomy（女性主义对自主性的观点）、sex-sexuality（性与性存在）、feminist-sex-markets（女性主义对性市场的观点）、lesniewski（斯坦尼斯瓦夫·莱斯涅夫斯基）。
  - 分类 5 件：god-ultimates 移「宗教哲学总论 > 宗教哲学总论 > 比较与现象学」；colonialism 移「全球正义与移民」H3 直属；law-ideology 移「法与相邻学科」H3 直属；feminism-femhist 移「女性主义专题 > 精神分析与历史」；reism 移「西方哲学史 > 现代哲学」H2 直属。
  - 节名 3 件：怀疑论式有神论→怀疑论有神论；政治义务与合法性→政治义务与正当性；合法性与公共证成→正当性与公共证成。
  - 术语表（terms.tbx）：empirical approaches 主形「经验主义研究」→「经验进路」＋源注补证，`sep termbase render --kind terms` 重渲 `zh/shu-yu-biao.md`。
  - SUMMARY 条目与别名行同步（含 3 处别名参照文本）；词条 H1 14 件经 `sep check summary --sync-headers`（residual 0）；`sep catalog build-mulu` 重建 `baseline/mulu-map.json`（rows 1877／links 1877）。
- 二进制：原 `state/sep.exe`（2027-01-02 00:18 构建）落后于 7961a1cb（style／punct 登记册下沉，golden 期望含 `registry_rule` 字段），`check golden` 报 2 例失败（check_style、punct_audit）；按 HEAD 重建 `sep-core` release 并复制 `state/sep.exe` 后复跑通过。
- 门禁：`sep check --all` 35/35 通过（含 golden、collision-parity）。

## 2027-01-02 第 7 波（sq20-77..94 续派）首批裁定与写回（第五批）

- 作者栏冲突裁定（1132 pragmatic-belief-god）：按用户裁定「维持 Jeff Jordan」——以词条页署名、`html/` 钉内 `citation_author`／`DC.creator` 元数据与 archinfo BibTeX 为准；archinfo 引文句含 Elizabeth Jackson 判为 SEP 自身元数据不一致，不写回。
- 题名 1 件：1562 logic-conditionals「条件逻辑」→「条件句逻辑」（依据：李小五《条件句逻辑》人民出版社 2003；术语表 conditional＝条件句）；1569 settheory-alternative 判 HOLD，用户裁定维持「替代性公理集合论」。
- 写回：`zh/mu-lu-s.md`、`zh/SUMMARY.md` 各 1 行；词条 H1 经 `sep check summary --sync-headers`（resolved 1、residual 0）；`sep catalog build-mulu` 重建（rows 1877／links 1877）；`sep check mulu` hard_errors 0、`sep check summary` hard 0。
- 台账：`state/095/rulings.tsv` 增批 5（1132 auth KEEP）与批 7（1562／1569）。

### 机检补录（2027-01-02）

- 本轮补齐 `sq20-67..71`、`sq20-80`、`sq20-33` 机检：`sep catalog mulu-audit verify` 全部 rows=20、bad_rows=0（sq20-33 原缺 manifest，已核验通过）。
- 已机检片数累计 76 片（sq20-01..76 除 32 见下，含 32、77..80 部分）；实际通过清单：01–31、33–36、38–76、80（共 75 片通过；sq20-32 已通过，sq20-77..79、81..94 待续）。

## 2027-01-02 第 7 波第二批裁定（sq20-77..83）

- 逐条呈报与裁定（台账 `state/095/rulings.tsv` 批 7 续行）：1522 logic-dynamic 移「非经典逻辑 > 模态与时态 > 模态与时态逻辑」（删空节「动态逻辑」）；1536 logic-justification 改「证成逻辑」并连改节名「确证、可证性与对话」→「证成、可证性与对话」；1554 situations-semantics 维持现位置；1572 continuum-hypothesis 改「连续统假设」（旧题名转别名）；1603 wesley-salmon 人名表改「韦斯利·萨尔蒙」；1619 prediction-accommodation 改「预测与容纳」（别名行同步）；1625 causal-explanation-science 改「科学解释的因果进路」（别名行同步）；1623 experimental-philosophy 维持现位置；1635 scientific-reduction 移「科学进步与革命 > 不可通约与统一」；1660 kochen-specker 括注「KS 定理」保留并写入术语表主形（用户裁定「把括注加入术语表」）；1570 nonwellfounded-set-theory 作者维持 Moss；1640 作者栏维持三栏（用户裁定「sep 页面是啥就是啥」），并补登人名表条「Alvarado, Ramon」（与人名表既有 Alvarado, José Tomás 为异人）。
- 写回：`zh/mu-lu-s.md`／`zh/SUMMARY.md`（题名 5、迁移 2、节名 1、别名 3）；H1 5 件经 `sep check summary --sync-headers`（residual 0）；`sep catalog build-mulu`（rows 1877／links 1877）；`baseline/termbase/persons.tbx` 改 Wesley Salmon 主形并新增 Alvarado, Ramon（entries 4962→4963）；`baseline/termbase/terms.tbx` 改 Kochen-Specker theorem 主形为「科亨-施佩克尔定理（KS 定理）」；`sep termbase render` 重渲两 MD。
- 门禁：`sep check --all` 35/35 通过（两次复跑均绿）。

### 1646 rationality-historicist 作者署名差异归因（用户问「为何没有刷新」）

- 实测：本地 `html/rationality-historicist/index.html` 139726 字节、sha256 `8706ea9266b94b5ce9e6f3858700fdbe805dfbeed109dab90c816dcb1f1d7655`；当场抓取线上 `https://plato.stanford.edu/entries/rationality-historicist/` 同为 139726 字节，页内 `article-copyright` 块仍为「Copyright © 2017 by Thomas Nickles」，`citation_author`／`DC.creator` 亦仅 Nickles。→ 本地钉与线上页**逐字节相同**，抓取未落后，`baseline/entries.json`（fetched_at 2026-11-25T03:31:08Z，authors=[Nickles, Thomas]，archive_edition Winter 2025）与之一致。
- 三人署名（Nickles、Sturm、Feest）仅出现于 SEP 元数据层：archinfo 引文行与 BibTeX `author` 字段，并标注 `[new author(s)]`；正文本页署名与版权行未改。与 1132 pragmatic-belief-god 同型（该条 archinfo 引文含 Elizabeth Jackson，页面署名与 BibTeX 仅 Jordan），属上游元数据自相矛盾，非本地抓取缺陷。
- 处置：auth 维持 KEEP，不写回；待 SEP 修正页面署名后由 `sep fetch catalog`／`sep compare` 检出并按 ADR-0151 分级处理。归档页 `archives/win2025/entries/rationality-historicist/` 正文末尾同样只署 Nickles（acknowledgments 提及 Matheson、Dallmann 为前版作者）。

## 2027-01-02 第 7 波第三批（sq20-83..86 回收与 sq20-85 裁定写回）

- 机检：`sq20-83`、`sq20-85`、`sq20-86` 经 `sep catalog mulu-audit verify` 通过（rows=20、bad_rows=0）。`sq20-85` 初检报 80 项 E_SLICE（KEEP 维度的建议列填了“—”占位），主代理按契约清理占位（非 MOVE/CHANGE 的新值列必须留空）后复验通过；该片本身裁定无错。
- 逐条裁定（台账批 8）：1688 physics-structuralism 移「一般科学哲学 > 科学理论与模型 > 理论与模型」（PP 二级类＝General Philosophy of Science，模型论进路，与《科学理论的结构》同类）；1700 climate-science 由「专题与人物 > 气候科学」H4 上提为 H3「物理科学哲学 > 气候科学」（队列 PP 列 Value Theory／Normative Ethics 明显错位，按 en_title 与摘要判类）。
- 写回：`zh/mu-lu-s.md` 迁移 2 条并新建 H3「气候科学」节；`sep catalog build-mulu` 重建（rows 1877／links 1877）；`sep check --all` 35/35。
- sq20-83 两项观察处置：1660 kochen-specker 括注经用户裁定改为「把括注加入术语表」（terms.tbx 主形＝科亨-施佩克尔定理（KS 定理），已提交）；1646 rationality-historicist 作者维持 KEEP，归因见上节。
- sq20-86 全 20 条 KEEP（cls／title／en／auth 四项全维持），未产生写回项。

## 2027-01-02 第 8 批判定写回（sq20-84、sq20-87、人名 n20-05）

- sq20-84（20 条）机检通过；非 KEEP 3 项经裁定写回：1664 qm-everett 改「埃弗雷特式量子力学」（术语表 Everettian 形容词形）；1670 quantum-bayesian 改「量子贝叶斯式与实用主义的量子理论观点」（补齐 Views、并列形容词共修、和→与）；1674 qt-quantlog 移「量子力学与诠释 > 量子力学基础」（原置「量子信息与计算」主题不合）。H1 2 件经 `sep check summary --sync-headers`（synced 2、residual 0）；`sep catalog build-mulu`（rows 1877／links 1877）。
- sq20-87（20 条）机检通过，**四项裁定全 KEEP**，无写回项；其 basis 记录 1731 model-organisms 的 pp_major／pp_minor 自相矛盾（pp_minor 误记 Philosophy of Cognitive Science），按 SEP 正文明定属生物哲学，未据错映射判 MOVE。
- 人名切片 n20-05（20 位）经 `verify_names.py` 通过（no_web_rows 空）；3 项裁定写回 `persons.tbx`：Gyekye「夸梅·吉耶凯」→「夸梅·吉凯」；Smith, Plínio Junqueira「荣凯拉」→「容凯拉」；Moltmann, Friederike 由保留英文原名改「弗里德里克·莫尔特曼」（与 Jürgen Moltmann 分列，撞形门 345 组、undeclared 0）。`sep termbase render --kind persons` 重渲。
- 门禁：`sep check --all` 35/35（含 golden、collision-parity）。

## 2027-01-02 第 9 波（sq20-87..88 与 n20-05 收尾）

- sq20-88（20 条）机检：首检报 79 项 E_SLICE（KEEP 维度的建议列填占位「—」），主代理按契约清理后复验通过（rows=20、bad_rows=0）。非 KEEP 1 项：1750 innate-acquired 改「先天特征与获得性特征的区别」（「先天性」与术语表 apriority＝先天性撞形；「后天获得性」语义重复；《遗传学名词》第二版作「获得性性状」）。已写回 mu-lu-s／SUMMARY，H1 synced 1、residual 0，`sep catalog build-mulu` 重建，门禁 35/35。
- sq20-88 机检附注：1760 deductivism-mathematics 队列 pp_major 记为 Philosophy of Physical Science，与实际（数学哲学）不符，按条目主题判 KEEP 并记录疑点；animal-communication「动物交流」与行为学「动物通讯」并存，按哲学域口径维持。
- n20-05 三项人名已写入 persons.tbx 并重渲（见上节）。
- 累计机检切片：sq20-01..31、33..36、38..88（共 84 片），余 sq20-89、90、91、92..94 待回收；人名 n20-01..05 已过。

## 2027-01-02 第 10 波（sq20-89、90、91 与 n20-06）

- 机检：`sq20-89`、`sq20-90`、`sq20-91` 均通过（rows=20、bad_rows=0），契约占位零处（子代理已按新约束执行）。
- sq20-89 裁定写回：1764 mathematics-constructive 改「构造性数学」；1778 dutch-book **仅改分类**（用户裁定），移「数学哲学 > 概率与统计 > 概率解释」，题名维持「荷兰赌论证」；1780 mathematical-practice 改「数学实践哲学」；1765 mathematics-inconsistent 三轮检索（中文、微信渠道、英文）均无权威定译，用户裁定末轮「用英语在微信搜索引擎」，仍只得上游英文名 Inconsistent Mathematics 与豆瓣原书条目，最终维持「不一致数学」并记存疑。
- sq20-90：20 条中仅 1797 church-turing 判 title HOLD——术语表作「邱奇-图灵论题」而人名表作「阿隆佐·丘奇」，库内 SUMMARY 472／473 行亦「丘奇」「邱奇」并存；未单方改音译，留后续统一处置（本轮未写回）。
- sq20-91 裁定写回：1805 chinese-room 改「中文屋论证」（术语表主形）；1820 turing-machine 由「计算史与人物 > 阿兰·图灵」子条目移「计算理论 > 可计算性与复杂度」。
- n20-06：`verify_names.py` 通过（KEEP 14／CHANGE 5／HOLD 1）；5 项 CHANGE 写回 persons.tbx（Smith → 尼古拉斯·史密斯；Fumerton → 理查德·富莫尔顿；Pritchard → 邓肯·普理查德；Douven → 伊戈尔·杜文；Vanderschraaf → 彼得·范德施拉夫）；Korcz 维持「基思·艾伦·科尔奇」（波兰语 cz→奇，用户裁定）。
- 术语表缺陷修正：`Dutch Book Arguments` 主形嵌套引号错乱（「大弃赌论证（亦作“大弃赌论证（亦作“荷兰赌（论证）”“荷兰赌论证”）”）」）修为「大弃赌论证（亦作“荷兰赌（论证）”“荷兰赌论证”）」，`shu-yu-biao.md` 同源行同步。
- 门禁：`sep check --all` 35/35。

## 2027-01-02 第 11 波（sq20-92 回收与写回）

- 机检：`sq20-92` 通过（rows=20、bad_rows=0，子代理已按新契约零占位）。
- 裁定写回：1827 ethics-ai 改「人工智能与机器人伦理」（上海交大社《人工智能伦理引论》杜严勇 2023、《机器人伦理学2.0》著录；并列连词「和」→「与」）；1823 information-biological 移「生物哲学 > 细胞、分子与微生物 > 细胞与分子生物学」（PP Siblings 全为生物哲学类，consc.net 分类表列于 Philosophy of Biology 下）。
- 过程纠错：迁移后原「计算与信息哲学 > 计算史与专题 > 生物信息」节变空，触发 `check mulu` 空节硬错（1 项，第 5126 行）；已删该空节标题并重跑，`hard_errors 0`、`empty_sections 0`。
- 门禁：`sep check --all` 35/35（含 golden、collision-parity）。

## 2027-01-02 第 12 波（sq20-93、sq20-94 与 n20-07）

- 机检：`sq20-93`（20 行）、`sq20-94`（**17 行**，末片队列实为 17 条，子代理按实际行数产出）均通过，bad_rows=0。至此 **词条切片 sq20-01..94 全部机检通过**（1877 条全覆盖）。
- sq20-93 唯一非 KEEP：1854 disability 判 HOLD，用户裁定移「价值理论 > 应用伦理学 > 残疾与歧视 > 残疾理论与正义」（原置「医学哲学 > 正义与残疾 > 残疾与福祉」；PP 记 Philosophy of Biology 属跨类噪声）。已写回并重建，`check mulu` hard 0、empty 0。
- sq20-94：17 条四维全 KEEP，无写回项；记录两处上游漂移：1876 johann-herbart 上游 archinfo 三人署名（Kim、Landerer、Huemer）而本地 en 仅 Kim（待 `sep compare`）；1876 cls 的 pp_minor＝Logic and Philosophy of Logic 属跨列噪声。
- n20-07：`verify_names.py` 通过（KEEP 18／CHANGE 1／HOLD 1）；写回 persons.tbx 三项——Goff, Philip 改「菲利普·高夫」（上海文艺社 2024《伽利略的错误》署「菲利普·高夫」）；Wansing, Heinrich 用户裁定取「海因里希·万辛」（人大社 2023《逻辑全能问题研究》作“万星”，《科学技术哲学研究》作“万辛”，《重庆理工大学学报》作“万森”）；Visser, Albert life 由 1913–1982（误取荷兰作家 Ab Visser）更正为 1950–（Utrecht 大学 Catalogus professorum）。
- 门禁：`sep check --all` 35/35。

## 2027-01-02 第 13–18 波：人名切片 n20-08..16 收尾与音译统一

- 机检：`n20-08..16` 全部经 `state/095/verify_names.py` 通过（no_web_rows 空、key 闭合、KEEP/HOLD 行 new_translation 留空）。**人名 16 片（315 位）全部完成**。
- 写回 persons.tbx：n20-08（纳内、R. 杰伊·华莱士、泰伊）；n20-10（范·罗伊恩、卢坡尔、彼得·琼斯、布洛克，另 Daniel Bell 身份更正为「贝淡宁／加拿大／1964–」——原记社会学家 Daniel Bell 1919–2011 属异人）；n20-09（大卫·亨特、J. L. 雪兰伯格）；n20-12（斯穆茨、珍妮弗·索尔、朱丽叶·肯尼迪、科普兰）；n20-11（迪特里希、肖伊尔曼、莱斯利·格林、萨特韦尔、凯·斯皮克曼、阿瑟·李普斯坦）；n20-15（帕索、拉蒂凯宁、柯立文、普拉特）；n20-16（皮斯、詹妮弗·霍金斯、法登、斯蒂芬·威尔金森、利斯特）；n20-13（沃伦斯基、夏皮罗、阿洛尼、帕森斯、约翰·L. 贝尔、加森、莱斯托、巴尔塔格、马雷斯、韦纳宁、魏达格、林内博）；n20-14（莫特盖特、塞基伯格、M. Randall Holmes 补全名、莫斯、寇易、朗基诺）。
- 维持/存疑：Thagard「保罗·萨加德」、Carlson「艾伦·卡尔森」维持（用户裁定）；Jennifer Saul「珍妮弗」与 Jennifer Hawkins「詹妮弗」首字各自尊重来源（用户裁定）。
- 音译统一（用户裁定）：church-turing「邱奇」→「丘奇」，同步术语表 `Church-Turing thesis` 主形、SUMMARY 条目与别名行、词条 H1；`Church's thesis` 主形本已作「丘奇论题」。
- 字段更正（用户批准）：Joyce, James（决策论学者）life 由 1882–1941（文学家数据）改为「—」。
- 门禁：`sep check --all` 35/35（含 golden、collision-parity）。

## 2027-01-02 095 收官

- 覆盖：词条 94 片（1877 条）、人名 16 片（315 位）全部机检通过；并账 `results/ledger.tsv`（1877 行、seq 1..1877 无缺号、无重复）、`results/names-ledger.tsv`（315 位闭合）、`results/diff-vs-091.tsv`（344 行差异）、`results/report.md`。
- 裁定分布：cls KEEP 1854／MOVE 15／HOLD 8；title KEEP 1800／CHANGE 53／HOLD 24；en KEEP 1877；auth KEEP 1877；人名 KEEP 242／CHANGE 58／HOLD 15。
- 写回：本会话共 18 批提交（第 1–18 批），门禁恒 35/35；18 批含题名约 45 件、迁移／新节约 15 件、节名 6 件、人名约 60 项、术语 4 项。
- 未决／留痕：HOLD 项按用户裁定或维持现状，全部登记 `state/095/rulings.tsv`；上游元数据漂移（1646 rationality-historicist 三人署名、1876 johann-herbart）留待 `sep fetch catalog`／`sep compare` 分级处置。

## 2027-01-02 上游同步（sep fetch catalog／sep compare）实跑

- `sep fetch catalog`：抓取官方目录页，快照 `html/_catalog/20270102T095700Z-contents.html`（307803 字节，与 20261230T222040Z 快照**逐字节相同**）；entries 1877、aliases 653；`new_vs_baseline` 四项（added／removed／renamed／alias_changed）全空。
- `sep fetch drift --latest`：catalog 六项（added／removed／renamed／authors_changed／alias_added／alias_removed）全空；local 四项（upstream_missing_in_summary／summary_only_upstream／upstream_missing_in_mulu／mulu_only_upstream）全空；`changed=false`。
- `sep compare rationality-historicist johann-herbart`：两条均 `changed=false`（英文源与原始网页钉 sha256 一致）。证实 095 记录的「上游 archinfo／BibTeX 元数据署名漂移」不影响正文与本地钉，无 T6 全量置空触发条件（ADR-0151 分级结果为 T0／无变更）。
- 基线落地：`sep catalog snapshot --write`（`official-snapshot.json` fetched_at → 2027-01-02 09:57:00 UTC）；`sep catalog rebuild --build`（skeleton fixed_rows 952、residual 194、exact 2523）；`sep catalog summary-report`（add 0／remove 0／mapped 1877，verdict 刷新）。
- 黄金重录（ADR-0135）：`catalog_drift` 与 `check_catalog` 期望中的快照名 20261230T222040Z → 20270102T095700Z（1＋2 处），`check_catalog` G5 `baseline_fetched_at` 同步（1 处）；`sep check golden` 49/49（含 47 active）。
- 门禁：`sep check --all` 35/35（含 golden、collision-parity）。
