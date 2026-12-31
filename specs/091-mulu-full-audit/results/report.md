# specs/091 mu-lu-s 全量评估报告（2026-12-31／2027-01-01）

## 1 覆盖与校验
- 条目：1877 条（mu-lu-s 全部链接行，= SUMMARY 1877 正式词条）。
- 切片：94 片（20 条/片，末片 17 条）；每片经 `sep catalog mulu-audit verify` 通过（0 error）。
- 台账：`results/ledger.tsv`（1877 行 × 15 列）；变动清单：`results/changes.tsv`（258 行）；人名表台账：`results/names-ledger.tsv`（315 行）。

## 2 裁定总表（条目级，1877 行）

| 维度 | KEEP | 变更 | HOLD |
| --- | --- | --- | --- |
| cls 分类 | 1850 | MOVE 11 | 16 |
| title 中文题名 | 1650 | CHANGE 211 | 16 |
| en 英文原题 | 1877 | CHANGE 0 | 0 |
| auth 作者栏 | 1873 | CHANGE 4 | 0 |

## 3 分类 MOVE（11 条，待批）

| seq | slug | 目标节 | 依据 |
| --- | --- | --- | --- |
| 141 | modality-medieval | 西方哲学史 > 中世纪哲学 > 中世纪哲学专题 > 形而上学 > 模态与未来偶然 | PP 史区；专题通论非司各脱专条，同组已有 medieval-futcont |
| 157 | nicole-oresme | 西方哲学史 > 中世纪哲学 > 中世纪晚期 > 牛津计算学派 > 布里丹与巴黎 | 奥雷斯姆属巴黎，非牛津计算成员，应归布里丹与巴黎 |
| 338 | shaftesbury | 西方哲学史 > 近代哲学 > 经验论 > 英国道德哲学与宗教哲学 > 道德感与理性主义伦理学 | 无 PP 映射；英国道德感学派创始人，现置苏格兰启蒙不合 |
| 438 | poincare | 科学、逻辑与数学 > 一般科学哲学 > 科学哲学史与学派 > 逻辑经验主义与先驱 | 庞加莱非维也纳学派成员，PP 归一般科学哲学；与迪昂同列先驱节 |
| 480 | addams-jane | 西方哲学史 > 现代哲学 > 实用主义与过程哲学 > 古典实用主义 | 超验主义为 19 世纪运动，亚当斯属美国实用主义传统 |
| 939 | rigid-designators | 形而上学与认识论 > 语言哲学 > 语义学 > 名称与指代 > 名称与指示词 | 严格指示词属指称语义，非意义与规则 |
| 1037 | intention | 形而上学与认识论 > 行动哲学 > 行动哲学与理由论 > 行动与能动性 > 行动与能动性概念 | 意图为行动哲学总论，非文化规范病理；与 Action、Agency 同节 |
| 1391 | lawphil-naturalism | 价值理论 > 法哲学 > 法概念论 > 法律本质与解释 > 法律的性质与解释 | 法治与界限无涉；条目属法哲学方法论，宜入法律的性质与解释 |
| 1502 | scholz | 科学、逻辑与数学 > 逻辑学与逻辑哲学 > 逻辑史与逻辑学家 > 逻辑学家 > 数理逻辑与基础 | 摘要：创办“数理逻辑与基础研究”学科与明斯特学派，非代数逻辑传统 |
| 1626 | wesley-salmon | 科学、逻辑与数学 > 一般科学哲学 > 科学哲学史与学派 | PP 归 20 世纪哲学史；本库科学哲学人物归科学哲学史与学派 |
| 1696 | computation-physicalsystems | 科学、逻辑与数学 > 计算与信息哲学 > 计算理论 > 计算模型与哲学 | PP 归计算与信息；条目属计算哲学，物理哲学专题失当 |

## 4 分类 HOLD（16 条，待用户裁定）

| seq | slug | 依据 |
| --- | --- | --- |
| 84 | ammonius | SEP 述其执教亚历山大里亚，现簇挂普罗克洛斯（雅典学派）下，归节待定 |
| 165 | joane-petrizi | 格鲁吉亚新柏拉图主义者，归拜占庭亚里士多德主义不合，库内无对口节 |
| 171 | binarium | PP 归形而上学，现属逻辑节明显错位；库内形而上学下无对口节 |
| 213 | taurellus | 德意志路德宗哲学家，非意大利亚里士多德主义；无德意志子节可迁 |
| 317 | scottish-18th | 通论非里德专条，现挂里德下；上提苏格兰常识学派或移苏格兰启蒙待裁 |
| 323 | edwards | 北美清教神学家，非英国；近代哲学无美洲子节可迁 |
| 341 | mandeville | 英荷籍非苏格兰，归苏格兰启蒙存疑；无英国启蒙子节可迁 |
| 457 | james-ward | 沃德为多元论观念论者，非新实在论，最近子节存疑 |
| 513 | williams-dc | 威廉姆斯为美国哲学家，澳洲实在论节归属存疑，核心贡献为特普论 |
| 615 | kaspi-joseph | 摘要作约1280–1345，置15世纪不合；迁节或改节名待裁 |
| 616 | polqar | 摘要作13世纪末至14世纪初，置15世纪不合；迁节或改节名待裁 |
| 617 | abner-burgos | 摘要作约1260–1347，置15世纪不合；迁节或改节名待裁 |
| 771 | latinx | Latinx 属当代美国场域，置 19—20 世纪小节存疑 |
| 883 | epistemic-self-doubt | 涉高阶证据与认知规范，非社会议题，归节存疑 |
| 929 | truthlikeness | 似真性非形式或修正理论，宜真理总论节或科学哲学，存疑 |
| 1364 | cugoano | Cugoano 属 18 世纪废奴思想家，非补偿与政策；非裔哲学无对口节 |

## 5 中文题名 CHANGE（211 条，待批）

| seq | slug | 建议题名 | 依据 |
| --- | --- | --- | --- |
| 12 | anaxagoras | 阿那克萨戈拉 | 人名表主形“阿那克萨戈拉”，“阿那克萨哥拉”仅列亦作 |
| 19 | callicles-thrasymachus | 卡利克勒斯和色拉叙马霍斯 | 人名表主形“色拉叙马霍斯”，“塞拉西马柯”仅列亦作 |
| 26 | plato-theaetetus | 柏拉图论《泰阿泰德篇》中的知识 | en 作 Knowledge 非 Epistemology，语序欧化 |
| 29 | plato-ethics-politics | 柏拉图在《理想国》中的伦理学和政治学 | 语序欧化，宜与 plato-sophstate 同式 |
| 35 | plato-myths | 柏拉图的神话 | 术语表 Myths 作“神话”，旧译“秘所思”已废弃 |
| 39 | aristotle-categories | 亚里士多德的《范畴篇》 | 术语表 Categories 作《范畴篇》，且与 category-theory 撞名 |
| 43 | aristotle-causality | 亚里士多德论因果性 | 术语表 causality 作“因果性”，宜与“亚里士多德论数学”同式 |
| 48 | aristotle-de-motu | 亚里士多德的《论动物的运动》 | 术语表 De Motu Animalium 作《论动物的运动》 |
| 50 | aristotle-politics | 亚里士多德的政治理论 | en 为 Political Theory，术语表作“政治理论” |
| 53 | aristotle-text | 亚里士多德全集的文本传承 | 术语表 corpus aristotelicum 作“亚里士多德全集” |
| 55 | theophrastus | 特奥弗拉斯托斯 | 人名表主形“特奥弗拉斯托斯”，题名用异译“泰奥弗拉斯特” |
| 69 | antiochus-ascalon | 阿斯卡隆的安提奥科斯 | 人名表作“阿斯卡隆的安提奥科斯”，题名“安提库斯”不符 |
| 72 | sextus-empiricus | 塞克斯都·恩披里柯 | 人名表主形“塞克斯都·恩披里柯”，“恩披里克”仅列亦作 |
| 74 | alexander-aphrodisias | 阿弗罗狄西亚的亚历山大 | 人名表主形“阿弗罗狄西亚的亚历山大”，“阿芙罗蒂西亚”仅列亦作 |
| 92 | episteme-techne | 知识与技艺 | 术语表 epistêmê=知识、technê=技艺，“技术”已删 |
| 102 | scottus-eriugena | 约翰·司各脱·爱留根纳 | 人名表主形“约翰·司各脱·爱留根纳”，题名“约翰内斯·司各特”不合 |
| 106 | universals-medieval | 中世纪的共相问题 | 术语表 problem of universals 条明示旧译“普遍性问题”不采 |
| 118 | giles | 罗马的吉莱斯 | 人名表主形“罗马的吉莱斯”，“罗马的吉尔斯”仅列亦作 |
| 127 | radulphus-brito | 拉杜尔夫·布里托 | 与人名表冲突：表作“拉杜尔夫·布里托” |
| 136 | philip-chancellor | 菲利普校长 | 与人名表冲突：表作“菲利普校长” |
| 139 | robert-kilwardby | 罗伯特·基尔沃德比 | 与人名表冲突：表作“罗伯特·基尔沃德比” |
| 150 | autrecourt | 奥特勒库尔的尼古拉 | 人名表主形“奥特勒库尔的尼古拉”，现题错译 |
| 159 | fitzralph | 理查德·菲茨拉尔夫 | 人名表主形“理查德·菲茨拉尔夫”，现题“腓”字误 |
| 160 | meister-eckhart | 艾克哈特大师 | 人名表主形“艾克哈特大师”，现题作“埃克哈特” |
| 161 | dietrich-freiberg | 弗赖贝格的迪特里希 | 人名表主形“弗赖贝格的迪特里希”，现题用德式名 |
| 163 | philoponus | 约翰·菲洛波努斯 | 人名表主形“菲洛波努斯”，现题用亦作形“菲洛波诺斯” |
| 169 | obligationes | 中世纪的义务论辩理论 | 术语表 obligationes＝义务论辩（2026-11-21 裁定）；现题作“义务理论” |
| 170 | sophismata | 诡辩题 | 术语表 sophismata＝诡辩题（单数 sophisma＝诡辩句）；现题“诡辩”失准 |
| 172 | consequence-medieval | 中世纪的推论理论 | 术语表 consequentia＝推论、consequence＝后承；“结果”误译 |
| 179 | transcendentals-medieval | 中世纪的超越属性理论 | 术语表 transcendentals＝超越属性；现题“超越”失准 |
| 182 | medieval-futcont | 中世纪的未来偶然事件理论 | 术语表 future contingents 作“未来偶然事件” |
| 197 | lefevre-etaples | 雅克·勒费弗尔·戴塔普勒 | 人名表主形“雅克·勒费弗尔·戴塔普勒”，题名“勒菲弗”冲突 |
| 219 | luther-influence | 路德对哲学的影响 | 与“莱布尼茨对康德的影响”体例一致，语义明确 |
| 223 | della-porta | 焦万巴蒂斯塔·德拉·波尔塔 | 人名表主形“焦万巴蒂斯塔·德拉·波尔塔”，题名不符 |
| 224 | campanella | 托马索·康帕内拉 | 人名表主形“托马索·康帕内拉”，题名用“托马斯” |
| 246 | clauberg | 约翰内斯·克劳贝格 | 人名表主形“克劳贝格”，现题“克劳伯格”不合 |
| 253 | pascal | 布莱兹·帕斯卡 | 人名表主形“布莱兹·帕斯卡”，现题“布莱士”不合 |
| 256 | malebranche-ideas | 马勒伯朗士的观念论与在上帝中看见 | “Vision in God”误作“上帝的视觉”，术语表作“在上帝中看见” |
| 260 | francois-barre | 弗朗索瓦·普兰·德·拉巴尔 | 人名表作“普兰·德·拉巴尔”，现题脱间隔号 |
| 303 | locke-moral | 洛克的道德哲学 | 术语表 moral philosophy＝道德哲学，康德／杜威题式一致 |
| 311 | hume-moral | 休谟的道德哲学 | 术语表 moral philosophy＝道德哲学，康德／杜威题式一致 |
| 319 | butler-moral | 约瑟夫·巴特勒的道德哲学 | 术语表 moral philosophy＝道德哲学，巴特勒人名表一致 |
| 336 | du-bos | 让-巴蒂斯特·杜博 | 人名表主形“让-巴蒂斯特·杜博”，题名作“杜博斯” |
| 340 | smith-moral-political | 亚当·斯密的道德与政治哲学 | rules/03：moral 作定语译“道德”，同霍布斯题式 |
| 345 | pufendorf | 塞缪尔·普芬道夫 | en 题已改人名题，人名表作“塞缪尔·普芬道夫” |
| 357 | analytic-synthetic | 分析—综合区分 | 术语表作“分析—综合区分”，现题不符 |
| 360 | apriori | 先天证成与先天知识 | 术语表 a priori＝先天，先验属 transcendental |
| 362 | kant-transcendental-idealism | 康德的先验观念论 | 术语表 transcendental idealism＝先验观念论 |
| 364 | kant-hume-causality | 康德和休谟论因果性 | 术语表 causality＝因果性，与 sq20-01 同式 |
| 390 | novalis | 格奥尔格·弗里德里希·菲利普·冯·哈登贝格（诺瓦利斯） | en 题名无 Freiherr，名序应为弗里德里希·菲利普 |
| 391 | schiller | 弗里德里希·席勒 | en 题名为 Friedrich Schiller，人名表主形弗里德里希·席勒 |
| 397 | nietzsche-moral-political | 尼采的道德与政治哲学 | rules/03：moral 作定语译道德，同康德、霍布斯题式 |
| 407 | ludwig-feuerbach | 路德维希·安德烈亚斯·费尔巴哈 | 中名 Andreas 库内通作“安德烈亚斯” |
| 417 | mill | 约翰·斯图尔特·密尔 | 人名表／术语表作“密尔”，本条用“穆勒” |
| 418 | mill-moral-political | 密尔的伦理学和政治哲学 | 人名表作“密尔”，题名用“穆勒”不一致 |
| 433 | hempel | 卡尔·G·亨佩尔 | 人名表主形“卡尔·G. 亨佩尔”，题名用亦作形“亨普尔” |
| 436 | reichenbach | 汉斯·赖欣巴哈 | 人名表主形“汉斯·赖欣巴哈”，题名作“赖兴巴赫” |
| 437 | physics-Rpcc | 汉斯·赖欣巴哈的共同原因原理 | 人名表主形“汉斯·赖欣巴哈”；术语表审定作“共因原理” |
| 438 | poincare | 昂利·庞加莱 | 人名表主形“昂利·庞加莱”，题名作“亨利” |
| 460 | whitehead | 阿尔弗雷德·诺思·怀特海 | 人名表主形“阿尔弗雷德·诺思·怀特海”，今题为异译 |
| 478 | thoreau | 亨利·大卫·梭罗 | 人名表主形“亨利·大卫·梭罗”，题名用“戴维”形 |
| 483 | santayana | 乔治·桑塔亚那 | 人名表主形“乔治·桑塔亚那”，题名“桑塔亚纳”不合 |
| 488 | frege-theorem | 弗雷格定理与算术的基础 | en 为 Foundations for Arithmetic（算术的基础），非书名《算术基础》 |
| 506 | stebbing | 苏珊·斯特宾 | 人名表主形“苏珊·斯特宾”，题名用“斯泰宾” |
| 508 | ruth-barcan-marcus | 露丝·巴坎·马库斯 | 人名表主形“露丝·巴坎·马库斯”，题名作“巴肯” |
| 516 | quine | 威拉德·范·奥曼·蒯因 | 人名表主形“威拉德·范·奥曼·蒯因”，题名作“冯·奥曼” |
| 533 | austin-jl | 约翰·朗肖·奥斯汀 | 人名表主形“奥斯汀”，与法学家“约翰·奥斯丁”分立 |
| 535 | grice | 保罗·格赖斯 | 人名表主形“保罗·格赖斯”，题名与 SUMMARY 用“格莱斯” |
| 548 | stein | 艾迪特·施泰因 | 人名表主形“艾迪特·施泰因”，“埃迪特”仅列亦作 |
| 610 | tibbon | 塞缪尔·伊本·提本 | 与人名表“塞缪尔·伊本·提本”冲突，题作用“撒母耳” |
| 612 | gersonides | 格森尼德 | 与人名表“格森尼德”冲突，题作用“吉尔松尼德” |
| 623 | rosenzweig | 弗朗茨·罗森茨维格 | 人名表作“罗森茨维格”，题名“威格”与单一事实源冲突 |
| 658 | chinese-change | 中国哲学中的变化（《易经》） | 非通行语序；与同组“中国哲学中的X”同式 |
| 683 | gangesa | 甘格沙 | 人名表定名“甘格沙”，题名作“甘吉沙”冲突 |
| 686 | sriharsa | 室利诃奢 | 人名表定名“室利诃奢”，题名作“曷利沙”冲突 |
| 750 | arabic-islamic-influence | 阿拉伯和伊斯兰哲学对拉丁西方的影响 | 术语表 Latin West＝拉丁西方，旧译“西方拉丁世界”已废弃 |
| 754 | akan-person | 阿肯哲学中的人格 | 术语表 Akan 作“阿肯（人）”，阿坎为异形 |
| 771 | latinx | 拉丁裔哲学 | 与术语表 latin philosophy＝拉丁哲学 撞形，应指美国拉丁裔 |
| 781 | metaphysical-explanation | 形而上学说明 | 术语表 metaphysical explanation 作“形而上学说明” |
| 783 | idealism | 唯心论 | 术语表 idealism 作“唯心论；观念论”，非“唯心主义” |
| 792 | sortals | 种类词 | 术语表 Sortals 作“种类词”（FLAG 裁定同族） |
| 798 | nonexistent-objects | 不存在对象 | 术语表 nonexistent object 作“不存在对象” |
| 812 | problem-of-many | 多一问题 | 术语表 problem of the many＝多一问题，现题未对齐 |
| 813 | metaphysics-massexpress | 物质名词表达的形而上学 | 术语表 mass expression＝物质名词表达，现题混同 mass noun |
| 818 | determinate-determinables | 可确定物与确定物 | en 序 Determinables 在前，现题倒置 |
| 838 | causation-metaphysics | 因果的形而上学 | 原题 Metaphysics of Causation 宜作“因果的形而上学” |
| 862 | spacetime-bebecome | 现代物理学中的存在与生成 | becoming 通行译生成（杨国荣、维基哲学条目）；现题“变化”失准 |
| 864 | spacetime-theories-classical | 空间与运动的绝对论与关系论：经典理论 | 术语表 absolutism＝绝对论、relationalism＝关系论 |
| 865 | spacetime-theories | 空间与运动的绝对论与关系论：后牛顿理论 | 术语表 absolutism＝绝对论、relationalism＝关系论 |
| 873 | possibilism-actualism | 可能论与现实主义辩论 | 术语表 possibilism＝可能论、actualism＝现实主义 |
| 878 | justep-coherence | 认知证成的融贯论 | 术语表 epistemic justification＝认知证成 |
| 879 | justep-foundational | 认知证成的基础主义理论 | 术语表 epistemic justification＝认知证成 |
| 880 | justep-intext | 认知证成的内在主义与外在主义观念 | 术语表 epistemic justification＝认知证成 |
| 883 | epistemic-self-doubt | 认知上的自我怀疑 | 术语表 epistemic＝认知的、self-doubt＝自我怀疑 |
| 886 | knowledge-how | 知道如何 | 术语表 knowing how＝知道如何，现题为释义 |
| 894 | contextualism-epistemology | 认知语境主义 | 术语表 contextualism＝语境主义、epistemic＝认知的 |
| 904 | epistemology-virtue | 德性知识论 | 术语表 virtue epistemology＝德性知识论，现题不合 |
| 913 | transmission-justification-warrant | 证成与保证的传递 | 术语表 justification＝证成、warrant＝保证（勿译担保） |
| 930 | linguistics | 语言学哲学 | en 为 Philosophy of Linguistics，现题误作语言哲学 |
| 949 | indexicals | 索引词 | 术语表 indexical 注称索引词、本质索引词同族；指代词非通行 |
| 953 | montague-semantics | 蒙塔古语义学 | 人名表作理查德·蒙塔古、术语表蒙塔古语法；现题冲突 |
| 959 | tense-aspect | 时态与体貌 | 术语表 Aspect＝体（体貌），旧译体态易与 posture 混 |
| 963 | self-reference | 自我指涉与悖论 | en 题含 and Paradox，中题漏译后半 |
| 981 | attention | 注意 | 术语表 attention＝注意，题名作“注意力” |
| 988 | consciousness-representational | 意识的表征理论 | 与“意识的高阶理论”同式，表征理论修饰意识 |
| 995 | dreams-dreaming | 梦与做梦 | Dreaming 为动名词，题作“梦境”失准 |
| 1002 | perception-contents | 知觉的内容 | 术语表 perception＝知觉、知觉内容，现题“感知”不合 |
| 1003 | perception-disjunctive | 知觉的析取理论 | 术语表 perception＝知觉，现题“感知”不合 |
| 1005 | perception-justification | 知觉经验与知觉证成 | 术语表 justification 认识论语境作“证成”，现题“辩护”不合 |
| 1023 | content-narrow | 窄内容 | 术语表 narrow content 主形作“窄内容”，狭义仅列亦作 |
| 1061 | empathy | 共情 | 术语表 empathy 作“共情”，题名“同理心”冲突 |
| 1069 | incompatibilism-theories | 自由意志的不相容论（非决定性）理论 | 术语表 Incompatibilism 仅收“不相容论” |
| 1070 | decision-theory | 决策论 | 术语表 decision theory 作“决策论”，题名作“理论” |
| 1071 | decision-causal | 因果决策论 | 术语表 Causal Decision Theory 作“因果决策论” |
| 1072 | rationality-normative-utility | 理性选择的规范理论：期望效用 | 术语表 expected utility 作“期望效用”；预期效用另有所指 |
| 1073 | rationality-normative-nonutility | 理性选择的规范理论：期望效用的替代理论 | 术语表 expected utility 作“期望效用”；预期效用另有所指 |
| 1074 | decision-theory-descriptive | 描述性决策论 | 术语表 decision theory 作“决策论”，题名用“决策理论” |
| 1107 | reasons-agent | 行动的理由：行动者中立与行动者相关 | 同节两条均作“行动的理由”，理由论宜用“理由” |
| 1109 | reasons-just-vs-expl | 行动的理由：辩护、动机、解释 | 术语表 Justification 行动语境作“辩护”，现题“正当性”不合 |
| 1118 | panentheism | 万有在神论 | 术语表 panentheism＝万有在神论，现题“超泛神论”冲突 |
| 1124 | skeptical-theism | 怀疑论有神论 | 术语表 skeptical theism＝怀疑论有神论 |
| 1128 | afterlife | 死后生命 | 术语表主形死后生命（亦作“来世”） |
| 1137 | perfect-goodness | 完美善 | 术语表 perfect goodness＝完美善 |
| 1138 | immutability | 不可变性 | 术语表撞形改定 immutability＝不可变性 |
| 1145 | divine-freedom | 神圣自由 | 术语表 divine freedom＝神圣自由 |
| 1146 | divine-revelation | 启示 | 术语表 revelation＝启示，现题神启非表内形 |
| 1168 | consequentializing | 后果主义化 | 现题误译；术语表 consequentialism＝后果论（亦作后果主义） |
| 1171 | ethics-deontological | 义务论伦理学 | 术语表 Deontology＝义务论；deontological＝义务论的 |
| 1174 | moral-character | 道德品格 | 术语表 moral character＝道德品格，现题“道德品质”冲突 |
| 1175 | moral-character-empirical | 道德品格的经验主义研究 | 术语表 moral character＝道德品格，现题“品质”冲突 |
| 1199 | moral-epistemology-a-priori | 道德认识论中的先天主义 | 术语表 a priori＝先天，先验属 transcendental，题名冲突 |
| 1200 | intuitionism-ethics | 伦理直觉主义 | 术语表 ethical intuitionism 定名伦理直觉主义，题名冲突 |
| 1203 | moral-particularism-generalism | 道德特殊主义与道德通则主义 | 术语表 generalism＝通则主义、universalism＝普遍主义，现题误作“普遍主义” |
| 1221 | principle-beneficence | 应用伦理学中的行善原则 | 术语表 beneficence＝行善（亦作“有利”），有益非登记形 |
| 1238 | personal-relationship-goods | 人际关系善 | goods 指关系善，术语表 relationship goods＝关系善 |
| 1260 | value-incommensurable | 不可通约的价值 | Incommensurable 为形容词，现题“性价值”语义倒置 |
| 1264 | hedonism | 快乐主义 | 术语表 hedonism 作“快乐主义”，题名“享乐主义”冲突 |
| 1269 | perfectionism-moral | 伦理学和政治哲学中的至善论 | 术语表 perfectionism 作“至善论”，题名“完美主义”冲突 |
| 1285 | meritocracy | 贤能政治 | 术语表 meritocracy＝贤能政治，题名“优绩主义”冲突 |
| 1298 | needs | 道德与政治哲学中的需要 | 术语表 basic needs＝基本需要；政治哲学通行“需要” |
| 1309 | impartiality | 公正性 | 术语表 impartiality＝公正性，现题“公正”缺性字 |
| 1313 | disability-critical | 批判残障理论 | 术语表 Critical Disability Theory 作批判残障理论 |
| 1316 | capability-approach | 可行能力进路 | 术语表 capability approach＝可行能力进路，现题截短 |
| 1337 | legitimacy | 政治正当性 | 术语表 legitimacy＝正当性（与 legality 合法性分列） |
| 1339 | citizenship | 公民身份 | 术语表 citizenship＝公民身份，现题“公民”不合 |
| 1350 | international-justice | 国际分配正义 | 术语表 international＝国际，现名与全球分配正义混淆 |
| 1387 | legal-rights | 法定权利 | 术语表 legal rights 作“法定权利” |
| 1389 | rule-of-law | 法治 | 术语表 rule of law 作“法治”；题名多出“与程序正义” |
| 1393 | legal-reas-interpret | 法律推理中的解释与连贯 | in Legal Reasoning 应作“法律推理中”，与先例条体例一致 |
| 1395 | legal-probabilism | 法律概率主义 | 摘要为概率论应用；术语表 probability 作“概率” |
| 1407 | justice-retributive | 报应正义 | 术语表 retributive justice＝报应正义，题名与之冲突 |
| 1411 | aesthetic-concept | 审美的概念 | the aesthetic 为名词“审美”，非学科美学 |
| 1434 | hist-westphilmusic-to-1800 | 西方音乐哲学史：古代至 1800 年 | 题名截断，缺“1800 年” |
| 1441 | beardsley-aesthetics | 比尔兹利的美学 | 人名表主形“门罗·比尔兹利”，题名“比厄斯利”不合 |
| 1446 | paradox-suspense | 悬念悖论 | 术语表主形“悬念悖论”，题名用亦作形“悬疑悖论” |
| 1481 | feminism-objectification | 女性主义视角下的对象化 | 术语表 objectification＝对象化，物化属 reification |
| 1486 | sex-sexuality | 性与性特质 | “全性”非通行词，sexuality 通译性特质 |
| 1490 | tarski | 阿尔弗雷德·塔尔斯基 | 人名表只作塔尔斯基；本库 Alfred 统一作阿尔弗雷德 |
| 1493 | church | 阿隆佐·丘奇 | 人名表主形作丘奇，题名用邱 |
| 1504 | lvov-warsaw | 利沃夫—华沙学派 | 术语表主形“利沃夫—华沙学派”，“华沙学派”仅列亦作 |
| 1505 | lukasiewicz | 扬·卢卡西维茨 | 人名表主形“扬·卢卡西维茨”，现题名用旧译“武卡谢维奇” |
| 1511 | conditionals | 直陈条件句 | 术语表作“直陈条件句”，现题名脱“句”字 |
| 1519 | square | 传统对当方阵 | 术语表主形“对当方阵”，“逻辑方阵”仅列亦作 |
| 1521 | necessary-sufficient | 充分必要条件 | 术语表定名“充分必要条件”（亦作充要条件） |
| 1526 | logic-temporal | 时态逻辑 | 术语表定名“时态逻辑”（审定名词库） |
| 1529 | future-contingents | 未来偶然事件 | 术语表定名“未来偶然事件”（本词条用通名） |
| 1530 | phil-multimodallogic | 多模态逻辑的哲学面向 | aspects 误译为“方向”，应为“面向” |
| 1549 | plural-quant | 复数量化 | 术语表 plural logic＝复数逻辑；中文文献作复数量化 |
| 1553 | logic-games | 逻辑与博弈 | 术语表博弈语义族作博弈；节名亦作博弈 |
| 1554 | logics-for-games | 分析博弈的逻辑 | 术语表博弈语义族作博弈；节名亦作博弈 |
| 1555 | logic-power-games | 博弈中权力的推理 | en 题名已改，旧译据旧题直译 |
| 1556 | situations-semantics | 自然语言语义学中的情境 | in 语义宜作“语义学中的情境”，题缺“中” |
| 1557 | typelogical-grammar | 类型逻辑语法 | 中文文献通行类型逻辑语法（TLG），现题漏逻辑 |
| 1567 | counterfactuals | 反事实条件句 | 术语表作反事实条件句，单用反事实歧义 |
| 1569 | settheory-early | 集合论的早期发展 | 前缀与题名重复，宜去集合论：前缀 |
| 1573 | set-theory-constructive | 集合论：构造性与直觉主义的 ZF | 术语表 constructive 作构造性；原题含 ZF 漏译 |
| 1575 | independence-large-cardinals | 独立性与大基数 | 原题词序 Independence 在前，宜直译 |
| 1585 | logic-combinatory | 组合子逻辑 | 术语表 combinatory logic＝组合子逻辑，现题不合；节名同待改 |
| 1590 | boolalg-math | 布尔代数的数学 | 术语表 Boolean algebra＝布尔代数，现题混作逻辑代数 |
| 1596 | infinite-regress | 无穷倒退论证 | 术语表主形“无穷倒退”，“无限倒退”仅列亦作；节名同待改 |
| 1599 | paradoxes-contemporary-logic | 悖论与当代逻辑 | contemporary 库内通译“当代”，现题作“现代” |
| 1615 | diagrams | 图表与图表推理 | 题名截短，失 Diagrammatical Reasoning，宜补全 |
| 1619 | prediction-accommodation | 预测与顺应 | 术语表 accommodation 主形“顺应”（亦作容纳），“迁就”非通行 |
| 1628 | ceteris-paribus | 其他条件不变定律 | 术语表 ceteris paribus laws＝其他条件不变定律，题漏“定” |
| 1631 | realism-theory-change | 实在论与科学中的理论变革 | 题失 en 中 in Science 限定，实在论非科学实在论 |
| 1635 | science-theory-observation | 科学中的理论与观察 | 题漏“的”，同组题式作“科学中的X” |
| 1636 | scientific-reduction | 科学还原 | 术语表 reduction＝还原，题增“论”成还原论 |
| 1640 | laws-of-nature | 自然律 | 术语表 laws of nature＝自然律，题作自然法则不合 |
| 1641 | simulations-science | 科学中的计算机仿真 | 术语表 computer simulation＝计算机仿真 |
| 1642 | agent-modeling-philscience | 科学哲学中基于主体的建模 | 术语表 agent-based modeling＝基于主体的建模 |
| 1643 | physics-experiment | 物理学中的实验 | 题名宜作“物理学中的实验”，与测量条对式 |
| 1647 | rationality-historicist | 科学合理性的历史主义理论 | 术语表 rationality＝合理性；题名漏 Theories |
| 1680 | ergodic-hierarchy | 遍历层级 | 术语表 ergodic hierarchy＝遍历层级，题名“层次”与之冲突 |
| 1684 | equivME | 质能等价性 | 术语表 mass-energy equivalence＝质能等价性，现题缺“性” |
| 1687 | physics-interrelate | 物理学中的理论间关系 | 术语表 intertheoretic reduction＝理论间还原，宜作理论间 |
| 1725 | genotype-phenotype | 基因型/表型的区别 | 术语表 phenotype 作“表型”，“表现型”非主形 |
| 1736 | conservation-biology | 保护生物学 | 术语表 conservation biology 作“保护生物学”，题名用“保育” |
| 1742 | systems-synthetic-biology | 系统生物学与合成生物学哲学 | 术语表 systems biology＝系统生物学，现题缺“学”字 |
| 1748 | biology-experiment | 生物学中的实验 | In Biology 宜作“生物学中的”，与还原论条同式 |
| 1763 | infinity | 无穷 | 术语表 infinity＝无穷（审定名词库·数学哲学），与节名“无穷与连续”一致 |
| 1775 | chance-randomness | 机遇与随机性 | 术语表 objective chance＝客观机遇；外部译本作机遇与随机性 |
| 1794 | comparative-cognition | 比较认知中的方法 | 术语表作“比较认知”，“比较认知学方法”非通行 |
| 1806 | learning-formal | 形式学习理论 | 清华哲学系课程与期刊均作“形式学习理论” |
| 1809 | reasoning-defeasible | 可废止推理 | 术语表 defeasible reasoning 主形“可废止推理” |
| 1812 | information-semantic | 信息的语义概念 | 语序欧化，宜作“信息的语义概念” |
| 1816 | formal-belief | 信念的形式化表示 | Representation 术语表族作“表示”，“表述”非其义 |
| 1818 | turing | 阿兰·图灵 | 人名表主形“阿兰·图灵”，题名作“艾伦” |
| 1848 | gametes-donation-sale | 人类卵子和精子的捐赠与买卖 | 术语表 gamete donation＝配子捐赠，题名“捐献”冲突 |
| 1851 | justice-healthcareaccess | 医疗保健的公正与可及性 | access 通行作“可及性”，术语表 accessibility＝可及性 |
| 1866 | holism-social | 社会科学中的方法论整体主义 | 术语表 methodological holism＝方法论整体主义，语序倒置 |
| 1870 | history | 历史哲学与史学哲学 | historiography＝史学，非“史学史”；库内“史学哲学”通行 |

## 6 中文题名 HOLD（16 条，待用户裁定）

| seq | slug | 依据 |
| --- | --- | --- |
| 5 | zeno-elea | 人名表主形“埃利亚的芝诺”，术语表／SUMMARY 用“爱利亚”，两表冲突 |
| 198 | ramus | 人名表主形“皮埃尔·德·拉梅（拉米斯）”，SUMMARY 用“彼得吕斯·拉米斯” |
| 255 | malebranche | 人名表作“马勒布朗士”（亦作重复），通行“马勒伯朗士”，冲突待裁 |
| 361 | innateness-history | 术语表 innateness＝天赋性，与 SUMMARY 先天组冲突待裁 |
| 443 | heinrich-rickert | 人名表作“Rickert（无通行汉名）”，与标题“李凯尔特”冲突待裁 |
| 505 | emily-elizabeth-constance-jones | 人名表无条目；Constance 惯译“康斯坦丝”，“茨”为地名形，待核 |
| 567 | rosenstock-huessy | 人名表无条目，“胡絮”音译非常见形，待核 |
| 599 | philo | 人名表作“亚历山大的斐洛”，本条作“亚历山大里亚的斐洛”，异形待裁 |
| 677 | ratnakirti | 人名表记 Ratnakīrti 保留梵文，题名用“宝称”冲突待核 |
| 1032 | innateness-cognition | 术语表 innateness＝天赋性，与 SUMMARY 先天组冲突待裁 |
| 1033 | innateness-language | 术语表 innateness＝天赋性，与 SUMMARY 先天组冲突待裁 |
| 1159 | process-theism | en 作 Process Theism；术语表仅收 process theology＝过程神学，疑宜作过程有神论 |
| 1450 | femapproach-continental | 题增“哲学”，且“欧陆”与术语表“大陆哲学”不合，待裁 |
| 1606 | lakatos | 人名表作“伊姆雷·拉卡托什”，题名“拉卡托斯”通行，异译待裁 |
| 1609 | fleck | 人名表作“路德维希·弗莱克”，通行形“路德维克”，冲突待裁 |
| 1751 | innate-acquired | 术语表 innateness＝天赋性，与 SUMMARY 先天组冲突待裁 |

## 7 作者栏 CHANGE（4 条，待批）

| seq | slug | 新作者栏 | 依据 |
| --- | --- | --- | --- |
| 888 | understanding | Stephen Grimm、Kareem Khalifa | en 修订版署 Grimm、Khalifa 两人，现栏缺一人 |
| 1042 | folkpsych-simulation | Luca Barlassina、Shannon Spaulding、Robert M. Gordon | authors 缺 Shannon Spaulding，与 authors_en 不一致 |
| 1162 | emotion-Christian-tradition | Robert Roberts、Adam Pelser | authors 缺 Adam Pelser，与 authors_en 不一致 |
| 1868 | social-procedures | Jan van Eijck、Rineke (L.C.) Verbrugge、Dominik Klein | authors 缺 Klein，authors_en 与目录均列三人 |

## 8 英文原题
1877/1877 与 upstream title 一致（en/ H1 及 baseline entries.json），0 CHANGE。

## 9 人名表作者评估（315 位作者）

| 裁定 | 数 |
| --- | --- |
| KEEP | 282 |
| CHANGE | 20 |
| HOLD | 13 |

CHANGE 与 HOLD 明细见 `results/names-changes.tsv`。

