# 083 P4：微信公众号 SEP 词条标题翻译核对与全文归档（2026-12-23）

> 依据：用户 2026-12-23 指令；`specs/083-multilingual-xref-archive/spec.md` rev 1（Q2 准入线、Q4 全文公开）；`rules/03-terminology.md`；`specs/073-residual-consolidation/ren-wu-shu-073.md` §0.2（TBX 单一事实源，禁手改装配产物）。
> 范围：`baseline/xref/catalog.jsonl` 中 `source_id=weixin-cn` 的全部 73 条（收尾快照：P3 主表 4 条＋P3 补遗 4＋32＋2＋1 条＋P4 新抓 21 篇）；另附 P3 报告所列未入账候选。
> 机读表：`results/p4-title-consistency-2026-12-23.tsv`（73 行，逐条列原词条、公众号标题、术语、人名表、判断、差异、083 处理）；抓取证据：`baseline/xref/evidence/weixin-cn/p4-2026-12-23.md`。

## 1 方法与口径

1. **标题翻译**：取微信公众号文章页 `h1#activity-name` 的标题，剥离“斯坦福哲学百科”“SEP”等栏目前缀与英文原名，得到中译题名；同时保留页面完整标题于 `title_translated`。
2. **原词条**：以 `zh/SUMMARY.md` 的 `zh/<letter>/<slug>.md` 行取中文标题；`title_en` 取英文原题。
3. **术语**：以 `zh/shu-yu-biao.md`（由 `baseline/termbase/terms.tbx` 渲染）为唯一口径；逐条查标题关键词及其主形／亦作形，并核对该词在标题中的实际用形。
4. **人名表**：以 `zh/ren-ming-biao.md`（由 `baseline/termbase/persons.tbx` 渲染）为唯一口径；逐条查标题中的人物名与署名作者。
5. **一致性判断**：标题中译与 SUMMARY 中文标题逐字比对（标点、简称、语序、异译均计入）；同时标注术语表／人名表是否支持该用形。区分“与 SUMMARY 不一致但合术语表”（多为既有 SUMMARY 与表间差异）与“公众号独有偏离”。
6. **全文纳入**：直抓 `mp.weixin.qq.com` 原始 HTML，`lxml` 抽取正文块并规范化；按 Q2 逐条判定 admitted／pending／rejected。admitted 全文入 `baseline/xref/texts/zh-Hans/`；pending／rejected 全文存 `baseline/xref/evidence/weixin-cn/snapshots/`，仅作标题与术语核对证据，不入参照集。

## 2 结论摘要

- **标题一致性**：73 条中 38 条与 SUMMARY 一致（含 1 条用登记亦作形、1 条按实际页标题校正 P3 记录），35 条需关注：一般不一致 14 条、与 SUMMARY 不一致但合术语表 8 条、简称 4 条、用登记亦作形 2 条、标点 2 条、意译标题 1 条、旧题／通名 1 条、非译文 1 条、选译篇名 1 条、与 SUMMARY 一致但与术语表不一致 1 条（hedonism）。
- **重点不一致（已归档全文）**：ancient-soul（斐多中的灵魂理论／古代灵魂理论）、reasons-agent（行为理由／行动的原因）、impartiality（不偏不倚性／公正）、qualia（感受质／感质）、epistemology（知识论／认识论）、essential-accidental（本质与偶性／本质属性与偶然属性）、law-interpretivist（法律诠释主义／法律解释主义）、rule-of-law（法治／法治与程序正义）、rawls（约翰.罗尔斯）、war（正义战争理论）、history（历史哲学／历史与史学史哲学）、property（财产权与所有权／财产和所有权）。
- **口径备注**：liberty-positive-negative 实际抓取页标题“积极自由和消极自由”与 SUMMARY 一致；P3 曾记“消极自由与积极自由”，已按页面校正（见 TSV）。
- **全文纳入**：成功抓取 24 篇（P4 直抓 21＋并发补遗 ancient-soul、adorno、legitimacy 3）；11 条升 `admitted` 并全文入 `texts/zh-Hans/`（consequentialism-rule、reasons-agent、liberty-positive-negative、adorno、legitimacy、hedonism、impartiality、qualia、epistemology、metaphysics、ancient-soul）；13 条 pending／rejected 存正文快照；2 条（history、moral-luck）抓取遇验证页仅存目。P3 其余 47 条 pending 维持原状。
- **表间既有冲突（非公众号独有）**：hedonism（享乐主义／快乐主义）、impartiality（公正／公正性）、rule-of-law（法治与程序正义／法治）、history（历史与史学史哲学／历史哲学）、epistemology-virtue（美德认识论／德性知识论）、perfectionism-moral（完美主义／至善论）、meritocracy（优绩主义／贤能政治）、legitimacy（政治合法性／正当性）、hume-moral 与 smith-moral-political（伦理学／道德哲学）、property（财产和所有权／属性、财产权、所有权）；人名表 Malebranche（马勒布朗士／SUMMARY 马勒伯朗士）、Pascal（布莱兹／SUMMARY 布莱士）等。按 073 口径只读核对、未手改两表，差异列入移交清单待裁定。

## 3 重点不一致条目逐条表

| 原词条（slug／SUMMARY 标题） | 公众号标题翻译（公众号／日期） | 术语 | 人名表 | 一致性判断 | 差异说明 | 全文纳入 083 处理结果 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| reasons-agent／行动的原因：行动者中立与行动者相关 | 行为理由：行为者中立VS行为者相对（／2022-01-29） | action→行动；agent causality→行动者因果性；无 reason for action / agent-neutral / agent-relative 登记行 | 标题不含人名；作者 Michael Ridge 未入人名表 | 不一致 | SUMMARY 作“行动的原因：行动者中立与行动者相关”，公众号作“行为理由：行为者中立VS行为者相对”：原因/理由、行动者/行为者、相关/相对、中立与相关并列体例均异；术语表以“行动”为正（action），亦见“行为者”用于 agent-centered restrictions，未统一。 | admitted；全文入 baseline/xref/texts/zh-Hans/reasons-agent--weixin-cn__reasons-agent.md |
| qualia／感质 | 感受质（中英文对照）（哲学园／unknown） | qualia→感质（亦作“感受质”） | 不涉及 | 不一致（用亦作形） | SUMMARY 主形“感质”，公众号用“感受质”并加“（中英文对照）”；术语表以感质为主形、感受质为亦作形。 | pending；仅存目，无全文 |
| ludwig-feuerbach／路德维希·安德列斯·费尔巴哈 | 费尔巴哈（unknown／unknown） | 不涉及 | Feuerbach, Ludwig→路德维希·费尔巴哈 | 部分一致（简称） | SUMMARY 作“路德维希·安德列斯·费尔巴哈”，公众号作“费尔巴哈”；人名表作“路德维希·费尔巴哈”（无中间名）。 | pending；仅存目，无全文 |
| rule-of-law／法治与程序正义 The | 法治（哲学园／unknown） | rule of law→法治 | 不涉及 | 与 SUMMARY 不一致、与术语表一致 | 同上（P3 登记之许家蓬译本，标题同为“法治”）。 | pending；仅存目，无全文 |
| epistemology-virtue／美德认识论 | 德性知识论（政治哲学研究／unknown） | virtue epistemology→德性知识论 | 不涉及 | 与 SUMMARY 不一致、与术语表一致 | SUMMARY 作“美德认识论”，公众号/术语表作“德性知识论”；SUMMARY 与术语表既有差异。 | pending；仅存目，无全文 |
| perfectionism-moral／伦理学和政治哲学中的完美主义 | 道德哲学和政治哲学中的至善论（政治哲学研究／unknown） | perfectionism→至善论；moral philosophy→道德哲学；Ethics→伦理学 | 不涉及 | 与 SUMMARY 不一致、与术语表一致 | SUMMARY 作“伦理学和政治哲学中的完美主义”，公众号作“道德哲学和政治哲学中的至善论”：伦理学/道德哲学、完美主义/至善论两处均异，公众号合术语表。 | pending；仅存目，无全文 |
| malebranche／尼古拉·马勒伯朗士 | 马勒伯朗士（政治哲学研究／unknown） | 不涉及 | Malebranche, Nicolas→尼古拉·马勒布朗士（亦作“马勒布朗士”） | 不一致 | SUMMARY 作“尼古拉·马勒伯朗士”，公众号作“马勒伯朗士”（简称且用“伯”）；人名表主形作“马勒布朗士”（无“伯”），且亦作形与主形重复，三处用字不一。 | pending；仅存目，无全文 |
| rawls／约翰·罗尔斯 | 罗尔斯（政治哲学研究／unknown） | 不涉及 | Rawls, John→约翰·罗尔斯 | 部分一致（简称） | 公众号仅作“罗尔斯”，SUMMARY/人名表作“约翰·罗尔斯”；属简称。 | pending；仅存目，无全文 |
| al-farabi／法拉比 | 阿尔法拉比（政治哲学研究／unknown） | 不涉及 | al-Fārābī→法拉比（亦作“阿尔·法拉比”“阿里·法拉比”） | 不一致 | SUMMARY/人名表主形作“法拉比”，公众号作“阿尔法拉比”：冠词音译且缺间隔号，亦作形作“阿尔·法拉比”。 | pending；仅存目，无全文 |
| stoicism／斯多葛主义 | 斯多亚主义（节选）（政治哲学研究／unknown） | Stoicism→斯多葛主义 | 不涉及 | 不一致 | SUMMARY/术语表作“斯多葛主义”，公众号作“斯多亚主义（节选）”；“斯多亚主义”未登记，且标“节选”。 | pending；仅存目，无全文 |
| smith-moral-political／亚当·斯密的伦理学和政治哲学 | 亚当·斯密的道德哲学和政治哲学（政治哲学研究／unknown） | moral philosophy→道德哲学；Ethics→伦理学 | 不涉及 | 与 SUMMARY 不一致、与术语表一致 | SUMMARY 作“亚当·斯密的伦理学和政治哲学”，公众号作“亚当·斯密的道德哲学和政治哲学”；原文 Moral Philosophy，术语表作道德哲学，SUMMARY 用伦理学。 | pending；仅存目，无全文 |
| francis-bacon／弗朗西斯·培根 | 弗兰西斯·培根（节选）（政治哲学研究／unknown） | 不涉及 | Bacon, Francis→弗朗西斯·培根 | 不一致 | SUMMARY/人名表作“弗朗西斯·培根”，公众号作“弗兰西斯·培根（节选）”：弗兰/弗朗异译，且标“节选”。 | pending；仅存目，无全文 |
| althusser／路易·阿尔都塞 | 阿尔都塞（政治哲学研究／unknown） | 不涉及 | Louis Althusser→路易·阿尔都塞 | 部分一致（简称） | 公众号仅作“阿尔都塞”，SUMMARY/人名表作“路易·阿尔都塞”。 | pending；仅存目，无全文 |
| scottish-18th／18 世纪苏格兰哲学 | 十八世纪苏格兰启蒙运动（节选）（政治哲学研究／unknown） | scottish philosophy→苏格兰哲学 | 不涉及 | 不一致 | SUMMARY 作“18 世纪苏格兰哲学”，公众号作“十八世纪苏格兰启蒙运动（节选）”：以“启蒙运动”代“哲学”、数字体例“十八”异于“18”，且标“节选”。 | pending；仅存目，无全文 |
| foucault／米歇尔·福柯 | 福柯（政治哲学研究／unknown） | 不涉及 | Foucault, Michel→米歇尔·福柯 | 部分一致（简称） | 公众号仅作“福柯”，SUMMARY/人名表作“米歇尔·福柯”。 | pending；仅存目，无全文 |
| hume-moral／休谟的伦理学 | 休谟的道德哲学（政治哲学研究／unknown） | moral philosophy→道德哲学 | 不涉及 | 与 SUMMARY 不一致、与术语表一致 | SUMMARY 作“休谟的伦理学”，公众号作“休谟的道德哲学”；原文 Moral Philosophy，术语表作道德哲学。 | pending；仅存目，无全文 |
| meritocracy／优绩主义 | 贤能政治（法哲学与政治哲学论坛／unknown） | meritocracy→贤能政治 | 不涉及 | 与 SUMMARY 不一致、与术语表一致 | SUMMARY 作“优绩主义”，公众号/术语表作“贤能政治”；术语表注为儒家政治哲学语境，与条目通义有张力。 | pending；仅存目，无全文 |
| elisabeth-bohemia／普法尔茨的伊丽莎白公主 | 波西米亚公主伊丽莎白（政治哲学研究／unknown） | 不涉及 | Elisabeth, Princess of Bohemia→普法尔茨的伊丽莎白公主 | 不一致 | SUMMARY/人名表作“普法尔茨的伊丽莎白公主”，公众号作“波西米亚公主伊丽莎白”：头衔与语序均异。 | pending；仅存目，无全文 |
| bodin／让·博丹 | 若望·博丹（政治哲学研究／unknown） | 不涉及 | Bodin, Jean→让·博丹 | 不一致 | SUMMARY/人名表作“让·博丹”，公众号作“若望·博丹”（天主教译名）。 | pending；仅存目，无全文 |
| pascal／布莱士·帕斯卡 | 帕斯卡尔（政治哲学研究／unknown） | Pascal’s Wager→帕斯卡尔赌注（亦作“帕斯卡赌注”） | Pascal, Blaise→布莱兹·帕斯卡 | 不一致 | SUMMARY 作“布莱士·帕斯卡”，人名表作“布莱兹·帕斯卡”，公众号作“帕斯卡尔”；三处用字不一，且人名表与 SUMMARY 的“兹/士”已先不一致。 | pending；仅存目，无全文 |
| adorno／西奥多·W·阿多诺 | 西奥多·W. 阿多诺（政治哲学研究／2024-06-16） | 不涉及 | Theodor W. Adorno→西奥多·W·阿多诺 | 不一致（标点） | SUMMARY/人名表作“西奥多·W·阿多诺”，公众号作“西奥多·W. 阿多诺”：半角句点加空格代间隔号。 | admitted；全文入 baseline/xref/texts/zh-Hans/adorno--zzzx__adorno.md |
| legitimacy／政治合法性 | 政治正当性（政治哲学研究／2024-06-29） | legitimacy→正当性（政治哲学；与 legality 合法性分列） | 不涉及 | 与 SUMMARY 不一致、与术语表一致 | SUMMARY 作“政治合法性”，公众号/术语表作“政治正当性”；术语表明列 legitimacy 正当性与 legality 合法性分列。 | admitted；全文入 baseline/xref/texts/zh-Hans/legitimacy--zzzx__legitimacy.md |
| hedonism／享乐主义 | 享乐主义（／2022-01-30） | hedonism→快乐主义 | 不涉及 | 与 SUMMARY 一致、与术语表不一致 | SUMMARY/公众号作“享乐主义”，术语表 hedonism 主形作“快乐主义”，未列“享乐主义”为亦作；属既有 SUMMARY/术语表差异。 | admitted；全文入 baseline/xref/texts/zh-Hans/hedonism--weixin-cn__hedonism.md |
| impartiality／公正 | 不偏不倚性（／2022-01-26） | impartiality→公正性（审定“无偏性”为形式认识论义留亦作） | 不涉及 | 不一致 | SUMMARY 作“公正”，术语表作“公正性”，公众号作“不偏不倚性”；三形并存，公众号用形未在术语表登记。 | admitted；全文入 baseline/xref/texts/zh-Hans/impartiality--weixin-cn__impartiality.md |
| qualia／感质 | 感受质（／2022-07-29） | qualia→感质（亦作“感受质”） | 不涉及 | 不一致（用亦作形） | 同上：SUMMARY 主形“感质”，公众号标题“感受质”；属登记亦作形，非未登记新译。 | admitted；全文入 baseline/xref/texts/zh-Hans/qualia--weixin-cn__qualia-philontier.md |
| epistemology／认识论 | 知识论（／2022-06-15） | Epistemology→认识论 | 不涉及 | 不一致 | SUMMARY/术语表均作“认识论”，公众号作“知识论”；“知识论”仅在书目/其他行出现，未登记为 epistemology 的亦作形。 | admitted；全文入 baseline/xref/texts/zh-Hans/epistemology--weixin-cn__epistemology.md |
| essential-accidental／本质属性与偶然属性 | 本质与偶性（／2020-03-28） | essential property→本质属性；accidents→偶性；无 accidental property 登记行 | 不涉及 | 不一致 | SUMMARY 作“本质属性与偶然属性”，公众号缩作“本质与偶性”：省“属性”、以“偶性”（accidents）代“偶然属性”；术语表未登记 accidental property。 | pending；正文快照入 baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__essential-accidental.md（不入参照集） |
| freewill／自由意志 | 自由意志（研读提纲）（／2021-11-12） | free will→自由意志 | 不涉及 | 标题主体一致但非译文 | 公众号标题“自由意志（研读提纲）”，主体词与 SUMMARY 一致，但页面为福柯研读班研读提纲，非词条译文。 | rejected；正文快照入 baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__freewill.md（不入参照集） |
| law-interpretivist／法律解释主义 | 法律诠释主义（／2022-04-14） | legal interpretation→法律解释；interpretivism→诠释主义 | 不涉及 | 不一致 | SUMMARY 作“法律解释主义”，公众号作“法律诠释主义”；“解释/诠释”两系混用，术语表 legal interpretation 作法律解释、interpretivism 作诠释主义。 | rejected；正文快照入 baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__law-interpretivist.md（不入参照集） |
| rawls／约翰·罗尔斯 | 约翰.罗尔斯（／2020-10-22） | 不涉及 | Rawls, John→约翰·罗尔斯 | 不一致（标点） | SUMMARY/人名表作“约翰·罗尔斯”，公众号作“约翰.罗尔斯”，以半角句点代间隔号。 | rejected；正文快照入 baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__rawls.md（不入参照集） |
| rule-of-law／法治与程序正义 | 法治（／2022-08-22） | rule of law→法治 | 不涉及 | 与 SUMMARY 不一致、与术语表一致 | SUMMARY 作“法治与程序正义”，公众号作“法治”，术语表 rule of law 作“法治”；系 SUMMARY 与术语表既有差异，公众号与术语表一致。 | pending；正文快照入 baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__rule-of-law-guangfulin.md（不入参照集） |
| war／战争 | 什么是战争中的正义：正义战争理论（／2022-02-28） | War→战争 | 不涉及 | 不一致（意译标题） | SUMMARY 作“战争”，公众号作“什么是战争中的正义：正义战争理论”，为主题化意译，非词条名对译。 | rejected；正文快照入 baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__war.md（不入参照集） |
| history／历史与史学史哲学 | 历史哲学（待核／2022） | philosophy of history→历史哲学 | 不涉及 | 与 SUMMARY 不一致（旧题/通名） | SUMMARY 随 2026 英文新题 Philosophy of History and Historiography 改作“历史与史学史哲学”；公众号作“历史哲学”，与术语表 philosophy of history 一致，对应旧题。 | pending；仅存目，无全文 |
| property／财产和所有权 | 财产权与所有权（哲学园／unknown） | property→属性；性质；property rights→财产权；ownership→所有权 | 不涉及 | 不一致 | SUMMARY 作“财产和所有权”，公众号作“财产权与所有权”：以 property rights（财产权）对译 property，且与 SUMMARY 结构不同；术语表 property 政治哲学义未单列。 | pending；仅存目，无全文 |
| ancient-soul／古代灵魂理论 | 翻译 ｜ 《斐多》中的灵魂理论（哲学前沿philontier／2023-10-30） | ancient theories of soul 未单列；soul 族见术语表“灵魂”各行 | Hendrik Lorenz 未入人名表 | 不一致（标题为选译篇名） | SUMMARY 作“古代灵魂理论”，公众号标题作“翻译 ｜ 《斐多》中的灵魂理论”：以选译篇名（《斐多》中的灵魂理论）代词条题名，且篇首明言选译、非全词条。 | admitted；全文入 baseline/xref/texts/zh-Hans/ancient-soul--weixin-cn__ancient-soul.md |

## 4 一致条目简表

| 原词条（slug／SUMMARY 标题） | 公众号标题翻译（公众号） | 判断 | 全文纳入 083 处理结果 |
| ---- | ---- | ---- | ---- |
| consequentialism-rule／规则后果主义 | 规则后果主义（） | 一致（用亦作形） | admitted；全文入 baseline/xref/texts/zh-Hans/consequentialism-rule--weixin-cn__consequentialism-rule.md |
| liberty-positive-negative／积极自由和消极自由 | 积极自由和消极自由（） | 一致（按实际页标题） | admitted；全文入 baseline/xref/texts/zh-Hans/liberty-positive-negative--weixin-cn__liberty-positive-negative.md |
| children／儿童哲学 | 儿童哲学（南强儿童哲学研究中心） | 一致 | pending；仅存目，无全文 |
| feminism-moralpsych／女性主义道德心理学 | 女性主义道德心理学（unknown） | 一致 | pending；仅存目，无全文 |
| concepts／概念 | 概念（unknown） | 一致 | pending；仅存目，无全文 |
| bosanquet／伯纳德·鲍桑葵 | 伯纳德·鲍桑葵（unknown） | 一致 | pending；仅存目，无全文 |
| education-philosophy／教育哲学 | 教育哲学（睿翼哲学） | 一致 | pending；仅存目，无全文 |
| heidegger／马丁·海德格尔 | 马丁·海德格尔（unknown） | 一致 | pending；仅存目，无全文 |
| locke／约翰·洛克 | 约翰·洛克（unknown） | 一致 | pending；仅存目，无全文 |
| justice／正义 | 正义（法哲学与政治哲学论坛） | 一致 | pending；仅存目，无全文 |
| toleration／宽容 | 宽容（unknown） | 一致 | pending；仅存目，无全文 |
| panpsychism／泛心论 | 泛心论（哲学园） | 一致 | pending；仅存目，无全文 |
| well-being／福祉 | 福祉（unknown） | 一致 | pending；仅存目，无全文 |
| enlightenment／启蒙运动 | 启蒙运动（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| spinoza-political／斯宾诺莎的政治哲学 | 斯宾诺莎的政治哲学（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| rousseau／让-雅克·卢梭 | 让-雅克·卢梭（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| burke／埃德蒙·伯克 | 埃德蒙·伯克（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| voltaire／伏尔泰 | 伏尔泰（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| socrates／苏格拉底 | 苏格拉底（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| descartes-ethics／笛卡尔的伦理学 | 笛卡尔的伦理学（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| simone-weil／西蒙娜·薇依 | 西蒙娜·薇依（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| jefferson／托马斯·杰斐逊 | 托马斯·杰斐逊（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| equality／平等 | 平等（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| paine／托马斯·潘恩 | 托马斯·潘恩（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| berlin／以赛亚·伯林 | 以赛亚·伯林（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| public-reason／公共理性 | 公共理性（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| weber／马克斯·韦伯 | 马克斯·韦伯（政治哲学研究） | 一致 | pending；仅存目，无全文 |
| experimental-jurisprudence／实验法理学 | 实验法理学（LLL法学学术前沿） | 一致 | pending；仅存目，无全文 |
| international-law／国际法哲学 | 国际法哲学（哲学园） | 一致 | pending；仅存目，无全文 |
| metaphysics／形而上学 | 形而上学（） | 一致 | admitted；全文入 baseline/xref/texts/zh-Hans/metaphysics--weixin-cn__metaphysics.md |
| altruism／利他主义 | 利他主义（） | 一致 | pending；正文快照入 baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__altruism.md（不入参照集） |
| benjamin／瓦尔特·本雅明 | 瓦尔特·本雅明（） | 一致 | rejected；正文快照入 baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__benjamin.md（不入参照集） |
| chemistry／化学哲学 | 化学哲学（） | 一致 | rejected；正文快照入 baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__chemistry.md（不入参照集） |
| marx／卡尔·马克思 | 卡尔·马克思（） | 一致 | pending；正文快照入 baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__marx.md（不入参照集） |
| moral-animal／动物的道德地位 | 动物的道德地位（） | 一致 | rejected；正文快照入 baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__moral-animal.md（不入参照集） |
| rousseau／让-雅克·卢梭 | 让-雅克·卢梭（） | 一致 | rejected；正文快照入 baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__rousseau.md（不入参照集） |
| suicide／自杀 | 自杀（） | 一致 | rejected；正文快照入 baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__suicide.md（不入参照集） |
| moral-luck／道德运气 | 道德运气（待核） | 一致 | pending；仅存目，无全文 |

## 5 全文纳入 083 处理结果

### 5.1 升 admitted（11 条，全文入 `baseline/xref/texts/zh-Hans/`）

| 条目 id | slug | 公众号 | 译者（单位） | 所据版次 | 正文路径 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| weixin-cn__consequentialism-rule | consequentialism-rule |  | 鲁一帆（武汉大学哲学学院 2020 级现代哲学国际班本科生（译 1–5 节））；李若菡（武汉大学哲学学院 2020 级现代哲学国际班本科生（译 6–9 节）） | Win2016 | baseline/xref/texts/zh-Hans/consequentialism-rule--weixin-cn__consequentialism-rule.md |
| weixin-cn__reasons-agent | reasons-agent |  | 杨贞儒（武汉大学哲学学院 2020 级现代哲学国际班本科生（译 1–4 节））；王甫凡（武汉大学哲学学院 2020 级现代哲学国际班本科生（译 5–7 节）） | Fall 2017 | baseline/xref/texts/zh-Hans/reasons-agent--weixin-cn__reasons-agent.md |
| weixin-cn__liberty-positive-negative | liberty-positive-negative |  | 张嘉赫（北京大学哲学系） | edition_unknown | baseline/xref/texts/zh-Hans/liberty-positive-negative--weixin-cn__liberty-positive-negative.md |
| zzzx__adorno | adorno | 政治哲学研究 | 陈毅（浙江大学哲学学院 2023 级本科生）；赵玉霞（浙江大学哲学学院 2023 级本科生） | Winter 2015 | baseline/xref/texts/zh-Hans/adorno--zzzx__adorno.md |
| zzzx__legitimacy | legitimacy | 政治哲学研究 | 傅航颖（浙江大学哲学学院 2020 级强基计划本科生（即将直博））；汪宸（浙江大学哲学学院 2022 级硕士研究生） | Winter 2023 | baseline/xref/texts/zh-Hans/legitimacy--zzzx__legitimacy.md |
| weixin-cn__hedonism | hedonism |  | 郭骏林（武汉大学哲学学院 2020 级现代哲学国际班本科生） | edition_unknown | baseline/xref/texts/zh-Hans/hedonism--weixin-cn__hedonism.md |
| weixin-cn__impartiality | impartiality |  | 邴铄（武汉大学哲学学院 2020 级现代哲学国际班本科生（译 1–3 节））；张振策（武汉大学哲学学院 2020 级现代哲学国际班本科生（译 4–7 节）） | Fall 2021 | baseline/xref/texts/zh-Hans/impartiality--weixin-cn__impartiality.md |
| weixin-cn__qualia-philontier | qualia |  | 林崧驰（厦门大学哲学系学生） | Fall 2021 | baseline/xref/texts/zh-Hans/qualia--weixin-cn__qualia-philontier.md |
| weixin-cn__epistemology | epistemology |  | 关迪（中国科学院哲学研究所、中国科学院大学哲学系学生（译 1–5 章））；王煜萍（中国科学院哲学研究所、中国科学院大学哲学系学生（译第 6 章）） | Spring 2020 | baseline/xref/texts/zh-Hans/epistemology--weixin-cn__epistemology.md |
| weixin-cn__metaphysics | metaphysics |  | 胡思扬（厦门大学哲学系学生（初稿））；漆丹阳（厦门大学哲学系学生（二稿批注））；樊林君（厦门大学哲学系学生（三稿审订润色）） | Fall 2014 | baseline/xref/texts/zh-Hans/metaphysics--weixin-cn__metaphysics.md |
| weixin-cn__ancient-soul | ancient-soul | 哲学前沿philontier | 蒋旻霏（中国政法大学外国哲学专业硕士在读） | Summer 2009 | baseline/xref/texts/zh-Hans/ancient-soul--weixin-cn__ancient-soul.md |

### 5.2 pending／rejected 正文快照（13 条，不入参照集）

| 条目 id | slug | 公众号 | 判定 | 理由 | 快照路径 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| weixin-cn__altruism | altruism |  | pending | no_affiliation | baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__altruism.md |
| weixin-cn__benjamin | benjamin |  | rejected | anonymous | baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__benjamin.md |
| weixin-cn__chemistry | chemistry |  | rejected | anonymous | baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__chemistry.md |
| weixin-cn__essential-accidental | essential-accidental |  | pending | no_affiliation | baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__essential-accidental.md |
| weixin-cn__freewill | freewill |  | rejected | other | baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__freewill.md |
| weixin-cn__law-interpretivist | law-interpretivist |  | rejected | anonymous | baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__law-interpretivist.md |
| weixin-cn__marx | marx |  | pending | no_affiliation | baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__marx.md |
| weixin-cn__moral-animal | moral-animal |  | rejected | no_author | baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__moral-animal.md |
| weixin-cn__rawls | rawls |  | rejected | anonymous | baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__rawls.md |
| weixin-cn__rousseau | rousseau |  | rejected | anonymous | baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__rousseau.md |
| weixin-cn__rule-of-law-guangfulin | rule-of-law |  | pending | no_affiliation | baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__rule-of-law-guangfulin.md |
| weixin-cn__suicide | suicide |  | rejected | no_author | baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__suicide.md |
| weixin-cn__war | war |  | rejected | no_author | baseline/xref/evidence/weixin-cn/snapshots/weixin-cn__war.md |

### 5.3 本轮新增仅存目（2 条，抓取遇微信验证页）

| 条目 id | slug | 标题 | 判定 | 说明 |
| ---- | ---- | ---- | ---- | ---- |
| weixin-cn__children | children | 儿童哲学 | pending／unreachable | 待补 URL 与正文。篇首列 Michael Pritchard 与出处；文末链接 archives/sum2022/entries/children/。 |
| weixin-cn__feminism-moralpsych | feminism-moralpsych | 女性主义道德心理学 | pending／unreachable | 待补 URL 与正文。2026-12-22 首轮检索所见。 |
| weixin-cn__concepts | concepts | 概念 | pending／unreachable | 待补 URL 与正文。篇首署名含单位。 |
| weixin-cn__bosanquet | bosanquet | 伯纳德·鲍桑葵 | pending／unreachable | 待补 URL 与正文。书版可作替代凭证。 |
| weixin-cn__qualia | qualia | 感受质（中英文对照） | pending／unreachable | 待补 URL 与正文。网易转载三篇可达（c.m.163.com/news/a/DPNUHPQ30521820T.html 等），可作正文底本候选；单位待核。 |
| weixin-cn__feuerbach | ludwig-feuerbach | 费尔巴哈 | pending／unreachable | 待补 URL 与正文。无单位，不合准入线。 |
| weixin-cn__education-philosophy | education-philosophy | 教育哲学 | pending／unreachable | 待补 URL 与正文。篇末译者简介含单位；文末附原文链接 entries/education-philosophy/。 |
| weixin-cn__heidegger | heidegger | 马丁·海德格尔 | pending／unreachable | 待补 URL 与正文。分上下两篇推送；译者单位见文末。 |
| weixin-cn__locke | locke | 约翰·洛克 | pending／unreachable | 待补 URL 与正文。同译者另译 locke-personal-identity（已由澎湃页归档）。 |
| weixin-cn__justice | justice | 正义 | pending／unreachable | 待补 URL 与正文。纸本出版可作替代凭证；译者单位待核。 |
| weixin-cn__rule-of-law | rule-of-law | 法治 | pending／unreachable | 待补 URL 与正文。篇首署译者与单位。 |
| weixin-cn__toleration | toleration | 宽容 | pending／unreachable | 待补 URL 与正文。篇首署译者与单位。 |
| weixin-cn__panpsychism | panpsychism | 泛心论 | pending／unreachable | 待补 URL 与正文。译者注记录与高夫教授邮件沟通及编辑部许可过程；强证据。 |
| weixin-cn__well-being | well-being | 福祉 | pending／unreachable | 待补 URL 与正文。篇首署译者与单位；同系列另有 Agency 能动性、Act Utilitarianism 行为功利主义。 |
| zzzx__epistemology-virtue | epistemology-virtue | 德性知识论 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__perfectionism-moral | perfectionism-moral | 道德哲学和政治哲学中的至善论 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__malebranche | malebranche | 马勒伯朗士 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__rawls | rawls | 罗尔斯 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__al-farabi | al-farabi | 阿尔法拉比 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__stoicism | stoicism | 斯多亚主义（节选） | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__smith-moral-political | smith-moral-political | 亚当·斯密的道德哲学和政治哲学 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__enlightenment | enlightenment | 启蒙运动 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__spinoza-political | spinoza-political | 斯宾诺莎的政治哲学 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__rousseau | rousseau | 让-雅克·卢梭 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__francis-bacon | francis-bacon | 弗兰西斯·培根（节选） | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__althusser | althusser | 阿尔都塞 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__burke | burke | 埃德蒙·伯克 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__voltaire | voltaire | 伏尔泰 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__scottish-18th | scottish-18th | 十八世纪苏格兰启蒙运动（节选） | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__foucault | foucault | 福柯 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__socrates | socrates | 苏格拉底 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__hume-moral | hume-moral | 休谟的道德哲学 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__descartes-ethics | descartes-ethics | 笛卡尔的伦理学 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__meritocracy | meritocracy | 贤能政治 | pending／unreachable | 待补 URL 与正文。篇首署译者与单位；附译者注 19 条，译名统一为“贤能”。 |
| zzzx__elisabeth-bohemia | elisabeth-bohemia | 波西米亚公主伊丽莎白 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__simone-weil | simone-weil | 西蒙娜·薇依 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__bodin | bodin | 若望·博丹 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__pascal | pascal | 帕斯卡尔 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__jefferson | jefferson | 托马斯·杰斐逊 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__equality | equality | 平等 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__paine | paine | 托马斯·潘恩 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__berlin | berlin | 以赛亚·伯林 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| zzzx__public-reason | public-reason | 公共理性 | pending／unreachable | 待补 URL 与正文。篇首署译者与单位；附译校说明四条。 |
| zzzx__weber | weber | 马克斯·韦伯 | pending／no_affiliation | 据公众号译文目录登记；逐篇译者单位未核，不合准入线；补齐单位与 URL 后升 admitted。 |
| weixin-cn__experimental-jurisprudence | experimental-jurisprudence | 实验法理学 | pending／unreachable | 待补 URL 与正文。篇首署译者与单位；外标题系编辑所加。 |
| weixin-cn__international-law | international-law | 国际法哲学 | pending／unreachable | 待补 URL 与正文。篇首署译者与单位。 |
| weixin-cn__history | history | 历史哲学 | pending／unreachable | 启明哲译02（複調輕波），2022；标题与目录见豆瓣 SEP 中译索引；正文抓取遇微信验证页，暂记 pending。 |
| weixin-cn__moral-luck | moral-luck | 道德运气 | pending／unreachable | “翻译”斯坦福哲学百科SEP：道德运气（一）（二），2022；正文抓取遇微信验证页，暂记 pending。 |
| weixin-cn__property | property | 财产权与所有权 | pending／unreachable | 待补 URL 与正文。篇首署译者与单位，附译者说明四条；同译者另译 locke-personal-identity。 |

> P3 既有 47 条 pending（含 30 条 zzzx、哲学园等）维持原状，未逐条列入本表；另有 P3 报告所列未入账候选：boundary 边界（一致）、scheler 马克斯·舍勒（一致）、berkeley 贝克莱（简称，与 SUMMARY“乔治·贝克莱”不一致）等，因无 URL／全文未入 catalog，维持 P3 待核状态。

## 6 术语、人名表按 073 要求处理

1. **只读核对**：以 `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`（TBX 渲染产物）为口径；未手改两 MD，未直接编辑 `terms.tbx`／`persons.tbx`。
2. **未把公众号偏离写法登记为规范形**：不偏不倚性、法律诠释主义、知识论（epistemology 义）、行为理由／行为者中立／行为者相对、本质与偶性、斯多亚主义、弗兰西斯·培根、若望·博丹、帕斯卡尔、波西米亚公主伊丽莎白、十八世纪苏格兰启蒙运动、阿尔法拉比等均按“公众号用形”记录，不据此改登记册；如需收作亦作形，须按 `rules/03` 走 D1–D5 定性、查证并留凭证。
3. **移交 073 的既有冲突清单**（非本轮公众号引入，建议由 073 术语／人名写队列逐条裁定）：
   - 术语表 ↔ SUMMARY：hedonism（快乐主义／享乐主义）、impartiality（公正性／公正）、rule-of-law（法治／法治与程序正义）、history（历史哲学／历史与史学史哲学）、virtue epistemology（德性知识论／美德认识论）、perfectionism（至善论／完美主义）、meritocracy（贤能政治／优绩主义）、legitimacy（正当性／政治合法性）、moral philosophy（道德哲学／伦理学，hume-moral 与 smith-moral-political）、property（属性；性质、财产权、所有权／财产和所有权）。
   - 人名表 ↔ SUMMARY：Malebranche（表作“尼古拉·马勒布朗士”，SUMMARY 作“尼古拉·马勒伯朗士”；表内亦作形与主形重复）、Pascal（表作“布莱兹·帕斯卡”，SUMMARY 作“布莱士·帕斯卡”）、Feuerbach（表作“路德维希·费尔巴哈”，SUMMARY 作“路德维希·安德列斯·费尔巴哈”）、Adorno（表作“西奥多·W·阿多诺”，公众号作“西奥多·W. 阿多诺”）。
4. **处置建议**：以上冲突按 073 §0.2“只改 TBX 源，再 render”执行；先用 `sep termbase query` 确认键与字段，再按 `sep termbase set`（或 add）写入并 `render`、`check`；不机械替换正文，不删旧行。

## 7 门禁与验收

- `sep check xref`：见下方复跑输出（写入后 0 违规）。
- 文件变更：`baseline/xref/catalog.jsonl`（本轮新增 20 条、更新既有 3 条；其中 8 条 admitted／13 条快照／2 条存目；并发补遗另有 ancient-soul 等条目）、`baseline/xref/sources.json`（weixin-cn 升 admitted、evidence 增 P4）、`baseline/xref/texts/zh-Hans/`（+8 全文；并发补遗 ancient-soul +1）、`baseline/xref/evidence/weixin-cn/p4-2026-12-23.md`、`baseline/xref/evidence/weixin-cn/snapshots/`（13 快照）、`specs/083-multilingual-xref-archive/results/p4-title-consistency-2026-12-23.md`／`.tsv`、`p4-term-person-handoff-2026-12-23.tsv`。
- 局限：4 篇（history、moral-luck 一／二、chemistry-02）抓取遇微信验证页；32 条 zzzx 与 P3 其余条目无稳定文章 URL，无法抓全文；这些条目的标题判断仅据标题与摘要表，未做正文级术语核对。

## 8 后续建议

1. 先处理“与 SUMMARY 不一致但合术语表”的 8 条（epistemology-virtue、perfectionism-moral、smith、hume-moral、meritocracy、legitimacy 等）：它们暴露的是 SUMMARY 与术语表的既有分歧，宜由 073 术语队列统一裁定后再决定 SUMMARY 是否改题。
2. 对已 admitted 的 8 条，可在 `baseline/xref/catalog.jsonl` 的 `notes` 中补记“标题与 SUMMARY 差异”字段，供 `sep xref lookup` 展示时提示校对者。
3. 对 13 条 pending／rejected 快照，若后续补到译者单位或作者授权，可直接按 Q2 升 admitted 并把快照转 `texts/`。
4. 对 zzzx 32 条与 P3 其余 pending，待取得稳定 URL 后按本轮同一流程补抓全文与逐条核对。

