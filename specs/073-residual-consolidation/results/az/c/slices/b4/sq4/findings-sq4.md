# sq4 切片裁定记（073-I-c 第二轮回扫 b4）

- 切片：sq4；件数 18（`state/ic-b4/slugs-4.txt` 全部）；队列行 366（`state/ic-b4/queue-4.tsv`，主代理按负载切分，含每件 freq 前 40 与余量）。
- 裁定：366/366 行全部有处置，0 行重复、0 行越出队列（对 `state/ic-b4/queue-4.tsv` 逐键比对已核）。
- 处置分布：registered 59、merge_request 38、person_line 22、work_line 3、reject_fragment 85、reject_trunc 35、deferred 124、verify 0。
- 概念行 59（D1 36／D2 23／D3 0／空壳 0；D 档按 A_direct→D1、B_check→D2 赋，B 档定义待主代理核定后或降级）；`subjectField` 全部取自 36 值受控表（实际用到 15 个值）；`relatedConcept` 目标键逐条回查 `baseline/termbase/terms.tbx`，0 缺失；定义 14–42 字，无“指…的术语／即…／又称…”与自指译名。
- 档位：A_direct 36／B_check 23／C_deferred 307。每件 registered 上限核过（最大 4；conditionals 2、contract-law 3、constructive-empiricism 1、cusanus 1 因余量不足或合格项不足未满）。
- 件状态：完成 14（ceteris-paribus、chinese-mind、chinese-room、civic-education、collective-intentionality、collingwood、conditionals、consequentialism-rule、contextualism-epistemology、continuity、contract-law、convention、constructive-empiricism、cusanus）；部分 4（causation-metaphysics 余 6／chance-randomness 余 196／computational-complexity 余 19／computational-mind 余 1，均因 round2 余量未裁尽）。逐件口径见 `counts-sq4.tsv` 的 status 列。
- 只读声明：未写 `baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`specs/`、`state/ic-b3/`；未调用 `sep termbase` 写命令（仅 grep／读 TBX 核键）；未跑 `cargo`／`rustc`；未提交；未再调子代理；中文引号只用 “”。
- 校验：四表均 UTF-8 无 BOM、LF；`adjudication` 8 列、`concepts` 6 列、`persons` 6 列、`counts` 8 列，全表 0 竖线、0 制表符溢出；counts 三口径闭合（queue 366＝adjudicated 242＋deferred 124；new_registered 59）。
- 与 b3 的关系：逐键比对 b3 全部 1,450 行裁定记录，本片 366 行与 b3 无一重复（0 行需标 already_adjudicated）；`chance-randomness` 的 `effective procedure` 系库内已有键、非 b3 裁定项，已按 deferred 记（非重复裁定）。
- 技术说明：本片对 authored 单引号统一改写为中文弯双引号 “”，英文所有格撇号（如 Susan’s）按 `keys` 与正文原样保留（与 b3 一致）；不得视为直角引号违规。

## 1 待回源（主代理须先核再写库）

1. **`short circuit`（causation-metaphysics:230）**：Hall 2004 命名个案（同一事件既引发又消解威胁）。汉语因果形而上学文献检索（2026-12-29）未见对口定译，本片取电路义“短路”。须核是否另有“短接”“短路因果”等约定。
2. **`early preemptive prevention` / `late preemptive prevention`（:152）**：库内 preemptive prevention 尚无中文主形（`terms.tbx` 该条 term 仍为英文），本片按 preemption＝抢先、prevention＝阻止 组合作“早期抢先式阻止”“后期抢先式阻止”。请先定 preemptive prevention 主形，再据此定两子类，避免族内构词漂移。
3. **`ceteris rectis`（ceteris-paribus:176）**：本片取“其他条件适当”，据 Schurz 2014 与華文哲學百科〈其餘條件相同定律〉转述 Cartwright 的“假設其餘條件適當”（2026-12-29 Exa 检索）。请核是否改取“其他条件正确”或径留拉丁原文。
4. **`vm-random sequences`（chance-randomness:128）**：库内已有 `von mises` 为 I_person（人名行）而无可组合主形；本片取“冯·米泽斯随机序列”。请核与 `place selection`、`admissible place selection` 族内用字（“冯·米泽斯”／“von Mises”）统一。
5. **`chance function`（:64）**：库内 objective chance 作“客观机遇”，本片循此取“机遇函数”。请核 chance 在算法随机性语境取“机遇”是否与 b3 已留池的 `deterministic chance` 一致。
6. **`space constructible`（computational-complexity:177）**：本片取“空间可构造”，未联网核到对口中文定译；请与 time constructible 一并定形（本轮二者只登记前者，后者留池）。
7. **`mode accounts`（collective-intentionality:124）**：汉语集体意向性文献未见定形（多作“模式论”“方式进路”），本片取“模式说明”。请核是否改取“模式论”以与 b3 已登记 `group agency` 群体能动性构词风格一致。
8. **`natural dao`（chinese-mind:41）、`shen`（:27）**：库内已有 `dao` 道、`tiandao` 天道、`gui-shen` 鬼神、`po` 魄；本片 `shen` 单字立键作“神”，与 `gui-shen` 鬼神并存。请核是否应并入 `gui-shen` 或另立“神（shen）”以避与神学义“神”撞形。
9. **`seeing god`（cusanus:145）**：拉丁 `visio Dei` 汉语译名分歧（“得见上帝”／“上帝之见”／“对神的直观”），本片取“得见上帝”，与 b3 已登记 `divine not-other` 神圣的“非他者”同属库萨神秘神学待核组。
10. **`natural laws`（collingwood:195）**：库内 `natural law / natural law theory` 为法学义“自然法”。本片立“自然规律”作自然科学义并标撞形异义，请确认分列而非并键（若并键，柯林武德此处的“自然规律”须另作说明）。
11. **`ramsey test`（conditionals:128）**：本片取“拉姆齐检验”。库内另有 `Ramsey Rule` 拉姆齐规则（决策论义），请核“检验”与“规则”两键是否需在释义中互相限定。
12. **`reasonable alternatives`（contract-law:191）**：与 b3 留池的 `reasonably reject`／`reasonable rejection` 属同一“reasonable＋”家族，请一并裁族内构词（合理替代方案／可合理拒斥性）。

## 2 类型纠偏（源侧 type 与实指不符，本片已按实指处置）

1. `chance-randomness` 的 `statistical tests`、`basic chance` 标 `person`，实为统计检验泛称与原理缩写语境，本片按泛称／截断处置。
2. `computational-complexity` 的 `emde boas` 标 `person`，实为人名（Peter van Emde Boas），转人行。
3. `computational-mind` 的 `mary loves`、`tyler burge`、`neural engineering` 标 `person`：前者为例证命题片段，次者为人名（转人行），末者为框架名（Neural Engineering Framework）。
4. `chinese-room` 的 `system reply`、`minds reply`、`chinese gym`、`scientific american`、`margaret boden` 等标 `person`：分别为回应名（并键 systems reply）、截断（Other Minds Reply）、场景名（已立键）、期刊名（转作品行）、人名（转人行）。
5. `convention` 的 `hunt stag`、`sophisticated bayesian` 标 `person`：前者为动词短语，后者为形容词短语。
6. `continuity` 的 `irrational numbers`、`transfer principle`、`lectiones geometricae` 标 `person`：前二者为数概念与原理（已入册），末者为书名（转作品行）。
7. `collective-intentionality` 的 `taj mahal`、`collective intentions`、`irreducibility claim` 标 `person`：依次为建筑名、概念（已入册）、论题名（已入册）。
8. `contextualism-epistemology` 的 `timothy williamson` 标 `person`：实为人名，转人行。
9. `chinese-mind` 的 `xiao yao` 标 `person`：实为篇名《逍遥游》，转作品行；`early chinese` 为截断。
10. `collingwood` 的 `cumnor group` 标 `person`：实为团体名（Cumnor Group），留池。
11. `civic-education` 的 `social studies`、`william damon` 标 `person`：前者为课程名，后者为人名（转人行）。
12. `causation-metaphysics` 的 `type influence` 标 `person`：实为 Gallow 四格术语之一，已入册。

## 3 并键申请（38 条，交主代理执行；本片不自行并键）

1. **截断并键至已成主形**：`initial subsequences`→initial subsequence；`chance functions`／`computable measures`→单数主形；`von mises-random`／`deterministic turing`／`descriptive complexity theory`／`simulator reply`→本轮主形；`coarse correlated`→coarse correlated equilibrium；`collective intentional`→collective intentionality；`ownership thesis`→individual ownership。
2. **异形／异拼**：`caeteris paribus`→ceteris paribus；`better best`→better best system；`counterfactual supposition`→counterfactual suppositions；`lange's stability theory`／`best systems account`／`comparative cp-law`→库内对应全形；`measure zero set`／`standard lebesgue measure`→measure zero／lebesgue measure；`church's thesis`→Church's thesis；`schnorr random`→schnorr randomness；`trial principle`→stable trial principle；`turing machine model`→turing machine；`edmonds thesis`→cobham-edmonds thesis；`network models`→neural network models；`supervene upon`→supervenience；`content-involving computationalists`→content-involving computationalism；`turing-style model`→turing-style computation；`chinese room scenario`／`room scenario`／`room thought experiment`→Chinese Room / Chinese Room argument（含 thought experiment 组合）；`system reply`→systems reply；`digital computers`→digital computer；`thought experiments`→thought experiment / Thought Experiments；`memory location`→memory locations；`collective intentional attitudes`→intentional attitudes（组合）；`individual ownership thesis`→individual ownership。
3. **描述性复数**：`token causal relations`（库内 token causation＋causal relation 已在，申请并键或留描述）。

## 4 疑似撞形（只标，不并键）

1. **神**：`shen`（chinese-mind，人身上的灵明之气）与神学义“神”（God）同形；本片按传统内语境立键并标疑似，交 073-D 裁。
2. **自然规律／自然法**：`natural laws`（collingwood，自然科学义）与库内 `natural law / natural law theory`（法学义“自然法”）同形异义，已在 basis 标撞形异义。
3. **收容／阻止**：`double prevention` 库内作“双重阻止”，`omission` 作“遗漏”，`preemptive prevention` 英文未定形——三者中译未成族，建议 073-D 一并规范。
4. **拉姆齐**：`ramsey test`（条件句，检验）与 `Ramsey Rule`（决策论，规则）、“ramsey sentence”（拉姆齐语句）三键同姓异指，已分列。
5. **mode**：`mode accounts`（集体意向性）与模态逻辑 `modal operators` 模态算子无涉，仅提示勿混。

## 5 未决

1. **cap 与余量的取舍**：`causation-metaphysics`（余 6）、`computational-mind`（余 1）、`computational-complexity`（余 19）、`chance-randomness`（余 196）四件仍未达“入队者 0 未判”。按 BRIEF §2 判据 2 每件 cap=4，本片已用满；余量须由下一轮（b5）或主代理按 `i-az-sweep.md` §10.1 再切。
2. **`conditionals` 仅入册 2 条**：队列 16 行中余项多为改例（red ball／black spot／i'll win）、已登记键（material implication、modal operators）或泛称，合格项不足 4，按“不凑数”留空。
3. **`contract-law` 3 条**、`constructive-empiricism`／`cusanus` 各 1 条：队列仅 4／1／1 行且无更多合格项，未满 cap 属正常。
4. **`chinese-room` 的 `paper machine`**：本片已从 A_direct 降级为 B_check（“纸机器”取图灵《计算机器与智能》中译通行用法，但未核到具体译本页码），主代理写库前须补一条五要素凭证，否则按 rules/03 留英文原词。
5. **`organizationally invariant` 词性**：键为形容词，本片译名取名词“组织不变性”（与库内 abstract computationalism 等 -ism 类名词形一致），定义按“特征”写；若主代理要求词性对齐，可改“组织不变的”并同步改定义。
6. **已在库键（非 b3 裁定）**：`effective procedure`、`twin oscar`、`computational system`、`digital computer`、`political participation` 五键 `terms.tbx` 已有，本片一律 exit=deferred 并在 basis 注明“库内已有，不重复入册”，未计入 registered。
