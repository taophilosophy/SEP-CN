# 083 任务清单（勾选摘要，rev 3）

> 083 是 073 的**子任务**，不计入 073 的执行单元（现行 124；原 119）。本表是工作勾选摘要；权威状态与证据见 `spec.md`、`plan.md`、`execution-log/`、`results/`。
> 计数快照：2026-12-29（`read-through.jsonl` 实测＋本节集合差复核）。**rev 3（2026-12-29 复核修订）**：① §3 日文条与 §2 册 2000639 重复列示同一 `item_id`，已改为指针、不再重复计数；② 未完成数由 191 校正为 **190**（葡文 186＋日文 1＋收口 3，其中收口的“逐批合并 issues”与“P17 完整评价”各计 1）；③ 新增 §1.1“已完成（早批）”——`read-through.jsonl` 中 66 条已完成记录（pt 31／weixin 24／zh 4／zzzx 7）原先不在任何清单里，按册补列并勾选，使清单与台账同集合。2026-12-26 收编时补读的 4 条葡文已补勾（全段通读、349 条 issues 已并入 `ref-errata.tsv`）。
> **权威状态源**：`baseline/xref/eval/read-through.jsonl`（逐条 `paras_read`／`paras_total`）；清单与台账须按 `item_id` 做双向集合差，差集不为空即视为清单欠账（2026-12-29 新增对账口径）。

## 1 已完成（勾选）

### 归档／准入／门禁
- [x] P0 裁定 Q1–Q7（2026-12-22）
- [x] P1 探查（SIF 42 册全量、philosophy.ru/brickofknowledge/Qoqnoos 军 pending）
- [x] P2/P3 试金石验收三件通过（pt cognitive-science／ja moral-responsibility／zh locke-personal-identity）
- [x] P4 批量归档：catalog 320（admitted 257／pending 50／rejected 13）
- [x] P5 接口与门禁：ADR-0132、README、`sep xref` CLI（list/lookup/show/audit）、`sep check xref` 29 门之一
- [x] Q8–Q20 裁定落文；Q21-B/Q22/Q23–Q28 裁定执行
- [x] P6 对齐 35 条 zh（align 3,836 行）＋ quality 377（review legacy）
- [x] P7 原文标准化 254/255（parser_rev 2026-12-24.4）＋ sentence-diff 245 片（164,492 句对）＋ scope 501 段
- [x] P8 三表交叉：lex 3,306／lex-tbx 3,311／冲突 47（交 073 写队列）
- [x] P9 去重：3 条 duplicate 以 rejected＋superseded_by 承载；pending/rejected 无 archive_path；refetch_policy 全量补齐
- [x] P10 机械准确层：accuracy-proxy 35 条（中文全覆盖）
- [x] P11 中文 35／35 全篇通读（5,855 段；788 条）
- [x] P12 非中文索引 222 条／61,948 段＋ratio-bands 分档
- [x] P14 Q21-B 四条按 src 重建对齐（education-philosophy/impartiality/qualia/metaphysics；`c5f6887e`）
- [x] P15 Q27 评分器＋60 条试算（ex 8／sss 7／ss 5／s 12／a 19／b 7／c 2；`c03c6df2`→`e22579c3`）
- [x] P16 F1 口径收口（quality 377 定稿、review 1,066 归档 legacy；`5d5a5ff1`）
- [x] P17 复核补缺口：N.T. 译注标记、非中文文献节文本直检（缺口 98→80／45→36；`e22579c3`）
- [x] P18 四件套：plan／tasks／execution-log（本批）
- [x] D1 §12.2 措辞对齐实现；D2 refetch_policy；D6 specs index rev 25；D7 两处 state 过期登记（flags 23）

### 1.1 已完成（早批；2026-12-29 补列）

以下 66 条在 `read-through.jsonl` 中已判 `paras_read=paras_total`（`status=complete`），但在 2026-12-29 前从未列入本清单；按 `item_id` 双向集合差检出，现补列并勾选。册名与 `item_id` 前缀即来源标识。

**pt-sif-ufpel-15514299**（1 条）

- [x] `pt-sif-ufpel-15514299__moral-responsibility`（426 段，reader `agent:ptx-e`，2026-12-24，issues 36）

**pt-sif-ufpel-15514438**（1 条）

- [x] `pt-sif-ufpel-15514438__evolution`（45 段，reader `agent:pt3-a`，2026-12-25，issues 21）

**pt-sif-ufpel-15521691**（1 条）

- [x] `pt-sif-ufpel-15521691__epistemology-latin-america`（202 段，reader `agent:ptx-e`，2026-12-24，issues 21）

**pt-sif-ufpel-15522402**（6 条）

- [x] `pt-sif-ufpel-15522402__cognitive-science`（138 段，reader `agent:pt2-d`，2026-12-24，issues 12）
- [x] `pt-sif-ufpel-15522402__computational-mind`（443 段，reader `agent:pt2-e`，2026-12-24，issues 38）
- [x] `pt-sif-ufpel-15522402__content-teleological`（278 段，reader `agent:pt2-d`，2026-12-24，issues 40）
- [x] `pt-sif-ufpel-15522402__embodied-cognition`（451 段，reader `agent:pt2-e`，2026-12-24，issues 41）
- [x] `pt-sif-ufpel-15522402__emotion`（517 段，reader `agent:pt2-f`，2026-12-24，issues 34）
- [x] `pt-sif-ufpel-15522402__modularity-mind`（181 段，reader `agent:pt2-d`，2026-12-24，issues 13）

**pt-sif-ufpel-15539871**（1 条）

- [x] `pt-sif-ufpel-15539871__aesthetic-judgment`（213 段，reader `agent:ptx-a`，2026-12-24，issues 26）

**pt-sif-ufpel-15540213**（9 条）

- [x] `pt-sif-ufpel-15540213__contextualism-epistemology`（388 段，reader `agent:pt2-a`，2026-12-24，issues 61）
- [x] `pt-sif-ufpel-15540213__disagreement`（361 段，reader `agent:pt2-a`，2026-12-24，issues 55）
- [x] `pt-sif-ufpel-15540213__epistemology-social`（322 段，reader `agent:ptx-d`，2026-12-24，issues 50）
- [x] `pt-sif-ufpel-15540213__ethics-belief`（308 段，reader `agent:pt2-c`，2026-12-24，issues 25）
- [x] `pt-sif-ufpel-15540213__evidence`（266 段，reader `agent:ptx-f`，2026-12-24，issues 34）
- [x] `pt-sif-ufpel-15540213__formal-belief`（373 段，reader `agent:pt2-b`，2026-12-24，issues 36）
- [x] `pt-sif-ufpel-15540213__knowledge-value`（312 段，reader `agent:pt2-c`，2026-12-24，issues 23）
- [x] `pt-sif-ufpel-15540213__testimony-episprob`（367 段，reader `agent:pt2-b`，2026-12-24，issues 40）
- [x] `pt-sif-ufpel-15540213__transmission-justification-warrant`（290 段，reader `agent:ptx-f`，2026-12-24，issues 45）

**pt-sif-ufpel-15540335**（1 条）

- [x] `pt-sif-ufpel-15540335__epistemology`（380 段，reader `agent:ptx-c`，2026-12-24，issues 27）

**pt-sif-ufpel-15547183**（1 条）

- [x] `pt-sif-ufpel-15547183__wang-yangming`（108 段，reader `agent:ptx-a`，2026-12-24，issues 25）

**pt-sif-ufpel-15616889**（1 条）

- [x] `pt-sif-ufpel-15616889__petitionary-prayer`（57 段，reader `agent:pt3-a`，2026-12-25，issues 22）

**pt-sif-ufpel-15616939**（1 条）

- [x] `pt-sif-ufpel-15616939__omnipresence`（59 段，reader `agent:pt3-b`，2026-12-25，issues 21）

**pt-sif-ufpel-15701142**（1 条）

- [x] `pt-sif-ufpel-15701142__epistemology-virtue`（339 段，reader `agent:ptx-d`，2026-12-24，issues 38）

**pt-sif-ufpel-15717680**（3 条）

- [x] `pt-sif-ufpel-15717680__feminist-bioethics`（78 段，reader `agent:pt3-c`，2026-12-25，issues 53）
- [x] `pt-sif-ufpel-15717680__libertarianism`（77 段，reader `agent:pt3-c`，2026-12-25，issues 56）
- [x] `pt-sif-ufpel-15717680__liberty-positive-negative`（73 段，reader `agent:ptx-a`，2026-12-24，issues 30）

**pt-sif-ufpel-15717818**（1 条）

- [x] `pt-sif-ufpel-15717818__necessary-sufficient`（66 段，reader `agent:pt3-b`，2026-12-25，issues 34）

**pt-sif-ufpel-17203290**（3 条）

- [x] `pt-sif-ufpel-17203290__mohism`（362 段，reader `agent:ptx-b`，2026-12-24，issues 30）
- [x] `pt-sif-ufpel-17203290__mohist-canons`（266 段，reader `agent:ptx-b`，2026-12-24，issues 26）
- [x] `pt-sif-ufpel-17203290__school-names`（330 段，reader `agent:ptx-c`，2026-12-24，issues 27）

**weixin-cn**（24 条）

- [x] `weixin-cn__aesthetic-judgment`（105 段，reader `agent`，2026-12-24，issues 37）
- [x] `weixin-cn__altruism`（143 段，reader `agent:xref-f`，2026-12-24，issues 24）
- [x] `weixin-cn__ancient-soul`（18 段，reader `agent:xref-b`，2026-12-24，issues 12）
- [x] `weixin-cn__concepts`（125 段，reader `agent:xref-b`，2026-12-24，issues 19）
- [x] `weixin-cn__consequentialism-rule`（152 段，reader `agent`，2026-12-23，issues 12）
- [x] `weixin-cn__education-philosophy`（185 段，reader `agent:xref-e`，2026-12-24，issues 18）
- [x] `weixin-cn__epistemology`（327 段，reader `agent`，2026-12-23，issues 49）
- [x] `weixin-cn__hedonism`（173 段，reader `agent:xref-e`，2026-12-24，issues 19）
- [x] `weixin-cn__impartiality`（410 段，reader `agent:xref-a`，2026-12-24，issues 46）
- [x] `weixin-cn__justice`（162 段，reader `agent`，2026-12-23，issues 9）
- [x] `weixin-cn__liberty-positive-negative`（90 段，reader `agent`，2026-12-23，issues 27）
- [x] `weixin-cn__locke-moral`（129 段，reader `agent`，2026-12-24，issues 17）
- [x] `weixin-cn__locke-political`（72 段，reader `agent:xref-f`，2026-12-24，issues 18）
- [x] `weixin-cn__metaphysics`（160 段，reader `agent:xref-f`，2026-12-24，issues 30）
- [x] `weixin-cn__moral-dilemmas`（95 段，reader `agent`，2026-12-23，issues 7）
- [x] `weixin-cn__political-obligation`（241 段，reader `agent:xref-b`，2026-12-24，issues 30）
- [x] `weixin-cn__property`（185 段，reader `agent`，2026-12-23，issues 9）
- [x] `weixin-cn__qualia-philontier`（116 段，reader `agent:xref-d`，2026-12-24，issues 34）
- [x] `weixin-cn__reasons-agent`（262 段，reader `agent:xref-d`，2026-12-24，issues 36）
- [x] `weixin-cn__rule-of-law`（207 段，reader `agent:xref-e`，2026-12-24，issues 22）
- [x] `weixin-cn__school-salamanca`（179 段，reader `agent:xref-c`，2026-12-24，issues 24）
- [x] `weixin-cn__time`（148 段，reader `agent`，2026-12-23，issues 16）
- [x] `weixin-cn__toleration`（124 段，reader `agent:xref-f`，2026-12-24，issues 18）
- [x] `weixin-cn__wang-yangming`（134 段，reader `agent:xref-f`，2026-12-24，issues 20）

**zh-sif-ufpel-17203290**（3 条）

- [x] `zh-sif-ufpel-17203290__mohism`（216 段，reader `agent:xref-c`，2026-12-24，issues 27）
- [x] `zh-sif-ufpel-17203290__mohist-canons`（186 段，reader `agent:xref-c`，2026-12-24，issues 24）
- [x] `zh-sif-ufpel-17203290__school-names`（144 段，reader `agent:xref-c`，2026-12-24，issues 23）

**zh-thepaper-2024**（1 条）

- [x] `zh-thepaper-2024__locke-personal-identity`（152 段，reader `agent:xref-f`，2026-12-24，issues 20）

**zzzx**（7 条）

- [x] `zzzx__adorno`（216 段，reader `agent:xref-e`，2026-12-24，issues 22）
- [x] `zzzx__al-farabi`（43 段，reader `agent:xref-b`，2026-12-24，issues 16）
- [x] `zzzx__legitimacy`（333 段，reader `agent:xref-a`，2026-12-24，issues 24）
- [x] `zzzx__meritocracy`（49 段，reader `agent:xref-d`，2026-12-24，issues 37）
- [x] `zzzx__perfectionism-moral`（147 段，reader `agent`，2026-12-23，issues 10）
- [x] `zzzx__public-reason`（121 段，reader `agent:xref-b`，2026-12-24，issues 19）
- [x] `zzzx__rawls`（306 段，reader `agent`，2026-12-23，issues 13）

## 2 未完成：葡文通读（186 条，按语义册分组）

> 状态以 `baseline/xref/eval/read-through.jsonl` 为准；每条完成须 `paras_read=paras_total`、写 issues TSV 并进 `ref-errata.tsv`。

### 册 15540515（9 条／2255 段）

- [ ] `pt-sif-ufpel-15540515__chinese-phil-science`（176 段，Winter 2020）
- [ ] `pt-sif-ufpel-15540515__chinese-phil-medicine`（187 段，Winter 2020）
- [ ] `pt-sif-ufpel-15540515__chinese-social-political`（209 段，Spring 2017）
- [ ] `pt-sif-ufpel-15540515__comparphil-chiwes`（230 段，Summer 2022）
- [ ] `pt-sif-ufpel-15540515__chinese-epistemology`（244 段，Spring 2021）
- [ ] `pt-sif-ufpel-15540515__chinese-logic-language`（249 段，Spring 2021）
- [ ] `pt-sif-ufpel-15540515__chinese-metaphysics`（257 段，Summer 2019）
- [ ] `pt-sif-ufpel-15540515__emotions-chinese`（316 段，Winter 2021）
- [ ] `pt-sif-ufpel-15540515__ethics-chinese`（387 段，Summer 2021）

### 册 15454063（8 条／2406 段）

- [ ] `pt-sif-ufpel-15454063__scientific-discovery`（192 段，Summer 2018）
- [ ] `pt-sif-ufpel-15454063__abduction`（200 段，Summer 2017）
- [ ] `pt-sif-ufpel-15454063__simulations-science`（213 段，Winter 2019）
- [ ] `pt-sif-ufpel-15454063__scientific-representation`（314 段，Spring 2020）
- [ ] `pt-sif-ufpel-15454063__prediction-accommodation`（316 段，Fall 2018）
- [ ] `pt-sif-ufpel-15454063__scientific-explanation`（341 段，Winter 2019）
- [ ] `pt-sif-ufpel-15454063__models-science`（378 段，Spring 2020）
- [ ] `pt-sif-ufpel-15454063__science-mechanisms`（452 段，Summer 2019）

### 册 15717640（8 条／1994 段）

- [ ] `pt-sif-ufpel-15717640__feminism-metaphysics`（168 段，Summer 2023）
- [ ] `pt-sif-ufpel-15717640__feminism-self`（205 段，Winter 2016）
- [ ] `pt-sif-ufpel-15717640__feminism-aesthetics`（209 段，Winter 2017）
- [ ] `pt-sif-ufpel-15717640__feminist-social-epistemology`（212 段，Summer 2023）
- [ ] `pt-sif-ufpel-15717640__feminism-language`（214 段，Summer 2023）
- [ ] `pt-sif-ufpel-15717640__feminism-ethics`（221 段，Summer 2023）
- [ ] `pt-sif-ufpel-15717640__femapproach-analytic`（288 段，Spring 2021）
- [ ] `pt-sif-ufpel-15717640__femapproach-continental`（477 段，Winter 2020）

### 册 15514493（7 条／1740 段）

- [ ] `pt-sif-ufpel-15514493__moral-arguments-god`（151 段，Fall 2018）
- [ ] `pt-sif-ufpel-15514493__divine-freedom`（168 段，Winter 2021）
- [ ] `pt-sif-ufpel-15514493__divine-simplicity`（181 段，Spring 2019）
- [ ] `pt-sif-ufpel-15514493__atheism-agnosticism`（203 段，Summer 2022）
- [ ] `pt-sif-ufpel-15514493__teleological-arguments`（252 段，Spring 2022）
- [ ] `pt-sif-ufpel-15514493__skeptical-theism`（282 段，Spring 2022）
- [ ] `pt-sif-ufpel-15514493__philosophy-religion`（503 段，Winter 2021）

### 册 15540464（7 条／2114 段）

- [ ] `pt-sif-ufpel-15540464__moral-motivation`（187 段，Winter 2016）
- [ ] `pt-sif-ufpel-15540464__reasoning-moral`（195 段，Fall 2018）
- [ ] `pt-sif-ufpel-15540464__evolutionary-psychology`（203 段，Spring 2021）
- [ ] `pt-sif-ufpel-15540464__moral-sentimentalism`（361 段，Winter 2021）
- [ ] `pt-sif-ufpel-15540464__psychology-normative-cognition`（376 段，Spring 2021）
- [ ] `pt-sif-ufpel-15540464__experimental-moral`（376 段，Winter 2018）
- [ ] `pt-sif-ufpel-15540464__moral-psych-emp`（416 段，Spring 2020）

### 册 15547183（7 条／1581 段）

- [ ] `pt-sif-ufpel-15547183__song-ming-confucianism`（142 段，Summer 2023）
- [ ] `pt-sif-ufpel-15547183__han-dynasty`（168 段，Spring 2022）
- [ ] `pt-sif-ufpel-15547183__chinese-change`（198 段，Summer 2019）
- [ ] `pt-sif-ufpel-15547183__zhu-xi`（233 段，Summer 2023）
- [ ] `pt-sif-ufpel-15547183__neo-daoism`（250 段，Summer 2019）
- [ ] `pt-sif-ufpel-15547183__qing-philosophy`（252 段，Summer 2023）
- [ ] `pt-sif-ufpel-15547183__daoism-religion`（338 段，Summer 2023）

### 册 15453820（6 条／1794 段）

- [ ] `pt-sif-ufpel-15453820__pseudo-science`（213 段，Summer 2017）
- [ ] `pt-sif-ufpel-15453820__scientific-knowledge-social`（232 段，Summer 2019）
- [ ] `pt-sif-ufpel-15453820__scientific-method`（273 段，Summer 2016）
- [ ] `pt-sif-ufpel-15453820__technology`（337 段，Fall 2018）
- [ ] `pt-sif-ufpel-15453820__scientific-realism`（341 段，Summer 2017）
- [ ] `pt-sif-ufpel-15453820__scientific-objectivity`（398 段，Winter 2017）

### 册 15514438（6 条／1301 段）

- [ ] `pt-sif-ufpel-15514438__altruism-biological`（152 段，Summer 2020）
- [ ] `pt-sif-ufpel-15514438__evolution-cultural`（178 段，Summer 2020）
- [ ] `pt-sif-ufpel-15514438__sociobiology`（183 段，Spring 2018）
- [ ] `pt-sif-ufpel-15514438__adaptationism`（194 段，Spring 2017）
- [ ] `pt-sif-ufpel-15514438__darwinism`（258 段，Fall 2019）
- [ ] `pt-sif-ufpel-15514438__origin-descent`（336 段，Summer 2019）

### 册 15547043（6 条／1185 段）

- [ ] `pt-sif-ufpel-15547043__confucius`（106 段，Summer 2020）
- [ ] `pt-sif-ufpel-15547043__mencius`（144 段，Summer 2023）
- [ ] `pt-sif-ufpel-15547043__chinese-legalism`（179 段，Summer 2018）
- [ ] `pt-sif-ufpel-15547043__daoism`（221 段，Summer 2023）
- [ ] `pt-sif-ufpel-15547043__zhuangzi`（243 段，Summer 2023）
- [ ] `pt-sif-ufpel-15547043__laozi`（292 段，Winter 2018）

### 册 15571579（余 4 条／479 段）

- [x] `pt-sif-ufpel-15571579__feminism-femhist`（88 段，Summer 2023）——完成（2026-12-25 通读；114 条 issues 已并入 `ref-errata.tsv`）
- [x] `pt-sif-ufpel-15571579__feminism-political`（95 段，Summer 2023）——完成（2026-12-25 通读；58 条 issues 已并入 `ref-errata.tsv`）
- [ ] `pt-sif-ufpel-15571579__latinx`（107 段，Summer 2023）
- [ ] `pt-sif-ufpel-15571579__feminist-philosophy`（112 段，Summer 2023）
- [ ] `pt-sif-ufpel-15571579__feminism-environmental`（126 段，Summer 2023）
- [ ] `pt-sif-ufpel-15571579__feminism-latin-america`（134 段，Summer 2023）

### 册 15701043（6 条／2581 段）

- [ ] `pt-sif-ufpel-15701043__diagrams`（306 段，Winter 2021）
- [ ] `pt-sif-ufpel-15701043__bayes-theorem`（318 段，Winter 2021）
- [ ] `pt-sif-ufpel-15701043__set-theory`（323 段，Winter 2021）
- [ ] `pt-sif-ufpel-15701043__turing-machine`（474 段，Winter 2021）
- [ ] `pt-sif-ufpel-15701043__goedel-incompleteness`（523 段，Winter 2021）
- [ ] `pt-sif-ufpel-15701043__game-theory`（637 段，Winter 2021）

### 册 15514381（5 条／976 段）

- [ ] `pt-sif-ufpel-15514381__teleology-biology`（158 段，Fall 2019）
- [ ] `pt-sif-ufpel-15514381__species`（185 段，Fall 2017）
- [ ] `pt-sif-ufpel-15514381__natural-selection`（193 段，Winter 2019）
- [ ] `pt-sif-ufpel-15514381__creationism`（200 段，Winter 2018）
- [ ] `pt-sif-ufpel-15514381__biology-philosophy`（240 段，Summer 2020）

### 册 15521822（5 条／2340 段）

- [ ] `pt-sif-ufpel-15521822__game-ethics`（117 段，Winter 2017）
- [ ] `pt-sif-ufpel-15521822__ethics-business`（359 段，Fall 2017）
- [ ] `pt-sif-ufpel-15521822__decision-theory`（385 段，Winter 2020）
- [ ] `pt-sif-ufpel-15521822__social-choice`（458 段，Winter 2013）
- [ ] `pt-sif-ufpel-15521822__economics`（1021 段，Fall 2018）

### 册 15522084（5 条／1112 段）

- [ ] `pt-sif-ufpel-15522084__voting`（165 段，Winter 2020）
- [ ] `pt-sif-ufpel-15522084__risk`（175 段，Summer 2023）
- [ ] `pt-sif-ufpel-15522084__justice-climate`（221 段，Winter 2021）
- [ ] `pt-sif-ufpel-15522084__markets`（228 段，Summer 2023）
- [ ] `pt-sif-ufpel-15522084__money-finance`（323 段，Winter 2020）

### 册 15616742（5 条／1664 段）

- [ ] `pt-sif-ufpel-15616742__christiantheology-philosophy`（177 段，Fall 2021）
- [ ] `pt-sif-ufpel-15616742__faith`（190 段，Fall 2021）
- [ ] `pt-sif-ufpel-15616742__heaven-hell`（206 段，Spring 2022）
- [ ] `pt-sif-ufpel-15616742__divine-revelation`（318 段，Fall 2020）
- [ ] `pt-sif-ufpel-15616742__trinity`（773 段，Winter 2021）

### 册 15717723（5 条／1160 段）

- [ ] `pt-sif-ufpel-15717723__simone-weil`（197 段，Fall 2020）
- [ ] `pt-sif-ufpel-15717723__beauvoir`（198 段，Spring 2020）
- [ ] `pt-sif-ufpel-15717723__catharine-macaulay`（213 段，Fall 2018）
- [ ] `pt-sif-ufpel-15717723__arendt`（215 段，Fall 2019）
- [ ] `pt-sif-ufpel-15717723__stein`（337 段，Spring 2020）

### 册 17420071（5 条／1230 段）

- [ ] `pt-sif-ufpel-17420071__paradox-zeno`（148 段，Summer 2025）
- [ ] `pt-sif-ufpel-17420071__paradox-skolem`（253 段，Summer 2025）
- [ ] `pt-sif-ufpel-17420071__fitch-paradox`（271 段，Summer 2025）
- [ ] `pt-sif-ufpel-17420071__sorites-paradox`（273 段，Summer 2018）
- [ ] `pt-sif-ufpel-17420071__epistemic-paradoxes`（285 段，Winter 2023）

### 册 17420157（5 条／1773 段）

- [ ] `pt-sif-ufpel-17420157__russell-paradox`（142 段，Spring 2021）
- [ ] `pt-sif-ufpel-17420157__curry-paradox`（353 段，Winter 2021）
- [ ] `pt-sif-ufpel-17420157__self-reference`（383 段，Summer 2024）
- [ ] `pt-sif-ufpel-17420157__liar-paradox`（415 段，Summer 2025）
- [ ] `pt-sif-ufpel-17420157__paradoxes-contemporary-logic`（480 段，Summer 2025）

### 册 15514535（5 条／693 段）

- [ ] `pt-sif-ufpel-15514535__colonialism`（102 段，Winter 2017）
- [ ] `pt-sif-ufpel-15514535__liberalism-latin-america`（108 段，Summer 2021）
- [ ] `pt-sif-ufpel-15514535__liberation`（148 段，Winter 2016）
- [ ] `pt-sif-ufpel-15514535__latin-american-philosophy`（162 段，Fall 2013）
- [ ] `pt-sif-ufpel-15514535__latin-american-metaphilosophy`（173 段，Fall 2017）

### 册 15467771（4 条／1186 段）

- [ ] `pt-sif-ufpel-15467771__thomas-kuhn`（181 段，Winter 2018）
- [ ] `pt-sif-ufpel-15467771__popper`（273 段，Spring 2021）
- [ ] `pt-sif-ufpel-15467771__lakatos`（317 段，Summer 2021）
- [ ] `pt-sif-ufpel-15467771__feyerabend`（415 段，Fall 2020）

### 册 15514299（4 条／1250 段）

- [ ] `pt-sif-ufpel-15514299__laws-of-nature`（148 段，Winter 2020）
- [ ] `pt-sif-ufpel-15514299__causation-counterfactual`（262 段，Winter 2020）
- [ ] `pt-sif-ufpel-15514299__compatibilism`（306 段，Fall 2021）
- [ ] `pt-sif-ufpel-15514299__incompatibilism-arguments`（534 段，Fall 2018）

### 册 15521691（4 条／1597 段）

- [ ] `pt-sif-ufpel-15521691__arabic-islamic-influence`（239 段，Spring 2020）
- [ ] `pt-sif-ufpel-15521691__latin-american-analytic`（245 段，Winter 2018）
- [ ] `pt-sif-ufpel-15521691__skepticism-latin-america`（360 段，Spring 2016）
- [ ] `pt-sif-ufpel-15521691__phil-science-latin-america`（753 段，Spring 2020）

### 册 15571624（4 条／1363 段）

- [ ] `pt-sif-ufpel-15571624__categories`（190 段，Summer 2019）
- [ ] `pt-sif-ufpel-15571624__tropes`（340 段，Summer 2024）
- [ ] `pt-sif-ufpel-15571624__properties`（392 段，Summer 2020）
- [ ] `pt-sif-ufpel-15571624__object`（441 段，Fall 2008）

### 册 15616323（4 条／1334 段）

- [ ] `pt-sif-ufpel-15616323__logic-normative`（236 段，Winter 2022）
- [ ] `pt-sif-ufpel-15616323__rule-following`（268 段，Summer 2022）
- [ ] `pt-sif-ufpel-15616323__normativity-metaethics`（403 段，Summer 2025）
- [ ] `pt-sif-ufpel-15616323__meaning-normativity`（427 段，Summer 2025）

### 册 15616460（4 条／1050 段）

- [ ] `pt-sif-ufpel-15616460__concept-emotion-india`（117 段，Summer 2023）
- [ ] `pt-sif-ufpel-15616460__emotion-Christian-tradition`（118 段，Summer 2023）
- [ ] `pt-sif-ufpel-15616460__medieval-emotions`（199 段，Summer 2023）
- [ ] `pt-sif-ufpel-15616460__emotions-17th18th`（616 段，Summer 2021）

### 册 15700879（4 条／1297 段）

- [ ] `pt-sif-ufpel-15700879__socrates`（238 段，Spring 2020）
- [ ] `pt-sif-ufpel-15700879__aristotle-psychology`（252 段，Winter 2020）
- [ ] `pt-sif-ufpel-15700879__aristotle-ethics`（395 段，Summer 2018）
- [ ] `pt-sif-ufpel-15700879__proclus`（412 段，Fall 2020）

### 册 15700972（4 条／1830 段）

- [ ] `pt-sif-ufpel-15700972__memory-episprob`（174 段，Summer 2025）
- [ ] `pt-sif-ufpel-15700972__mental-imagery`（351 段，Summer 2025）
- [ ] `pt-sif-ufpel-15700972__memory`（544 段，Summer 2025）
- [ ] `pt-sif-ufpel-15700972__imagination`（761 段，Summer 2025）

### 册 15701142（4 条／1168 段）

- [ ] `pt-sif-ufpel-15701142__ethics-virtue`（224 段，Winter 2018）
- [ ] `pt-sif-ufpel-15701142__moral-character`（226 段，Summer 2019）
- [ ] `pt-sif-ufpel-15701142__moral-character-empirical`（330 段，Spring 2021）
- [ ] `pt-sif-ufpel-15701142__aristotle-ethics`（388 段，Summer 2018）

### 册 15717680（余 3 条／488 段）

- [x] `pt-sif-ufpel-15717680__liberalism`（83 段，Spring 2018）——完成（2026-12-25 通读；115 条 issues 已并入 `ref-errata.tsv`）
- [ ] `pt-sif-ufpel-15717680__democracy`（102 段，Summer 2021）
- [ ] `pt-sif-ufpel-15717680__ancient-political`（164 段，Winter 2018）
- [ ] `pt-sif-ufpel-15717680__medieval-political`（222 段，Winter 2019）

### 册 15717786（4 条／1972 段）

- [ ] `pt-sif-ufpel-15717786__logical-pluralism`（188 段，Summer 2021）
- [ ] `pt-sif-ufpel-15717786__logic-epistemic`（364 段，Summer 2019）
- [ ] `pt-sif-ufpel-15717786__logic-deontic`（563 段，Summer 2019）
- [ ] `pt-sif-ufpel-15717786__logic-temporal`（857 段，Summer 2019）

### 册 18776708（4 条／953 段）

- [ ] `pt-sif-ufpel-18776708__afterlife`（174 段，Spring 2023）
- [ ] `pt-sif-ufpel-18776708__identity-personal`（202 段，Winter 2024）
- [ ] `pt-sif-ufpel-18776708__life`（269 段，Winter 2025）
- [ ] `pt-sif-ufpel-18776708__death`（308 段，Winter 2024）

### 册 19637924（4 条／1006 段）

- [ ] `pt-sif-ufpel-19637924__black-reparations`（155 段，Spring 2022）
- [ ] `pt-sif-ufpel-19637924__discrimination`（213 段，Winter 2020）
- [ ] `pt-sif-ufpel-19637924__race`（250 段，Summer 2023）
- [ ] `pt-sif-ufpel-19637924__critical-phil-race`（388 段，Spring 2026）

### 册 15539871（3 条／481 段）

- [ ] `pt-sif-ufpel-15539871__art-definition`（148 段，Fall 2018）
- [ ] `pt-sif-ufpel-15539871__beauty`（156 段，Winter 2017）
- [ ] `pt-sif-ufpel-15539871__aesthetic-concept`（177 段，Winter 2020）

### 册 15540335（3 条／486 段）

- [ ] `pt-sif-ufpel-15540335__incommensurability`（139 段，Spring 2009）
- [ ] `pt-sif-ufpel-15540335__closure-epistemic`（173 段，Winter 2018）
- [ ] `pt-sif-ufpel-15540335__theoretical-terms-science`（174 段，Summer 2020）

### 册 15547312（3 条／834 段）

- [ ] `pt-sif-ufpel-15547312__buddhism-chan`（231 段，Summer 2022）
- [ ] `pt-sif-ufpel-15547312__buddhism-huayan`（289 段，Winter 2019）
- [ ] `pt-sif-ufpel-15547312__buddhism-tiantai`（314 段，Summer 2022）

### 册 15616889（余 2 条／511 段）

- [x] `pt-sif-ufpel-15616889__creation-conservation`（88 段，Summer 2024）——完成（2026-12-25 通读；62 条 issues 已并入 `ref-errata.tsv`）
- [ ] `pt-sif-ufpel-15616889__sin-christian`（249 段，Winter 2010）
- [ ] `pt-sif-ufpel-15616889__free-will-foreknowledge`（262 段，Summer 2024）

### 册 15616939（3 条／351 段）

- [ ] `pt-sif-ufpel-15616939__concepts-god`（85 段，unknown）
- [ ] `pt-sif-ufpel-15616939__omniscience`（117 段，Summer 2024）
- [ ] `pt-sif-ufpel-15616939__god-necessary-being`（149 段，Summer 2024）

### 册 15701797（3 条／751 段）

- [ ] `pt-sif-ufpel-15701797__logic-modal`（159 段，Spring 2013）
- [ ] `pt-sif-ufpel-15701797__logic-classical`（263 段，Spring 2018）
- [ ] `pt-sif-ufpel-15701797__aristotle-logic`（329 段，Spring 2012）

### 册 15717818（3 条／599 段）

- [ ] `pt-sif-ufpel-15717818__reference`（154 段，Spring 2019）
- [ ] `pt-sif-ufpel-15717818__causation-metaphysics`（197 段，Summer 2020）
- [ ] `pt-sif-ufpel-15717818__consciousness`（248 段，Summer 2011）

### 册 2000639（1 条／1960 段）

- [ ] `ja-waseda-2024__moral-responsibility`（1960 段，Fall 2022）

### 册 15522402（1 条／673 段）

- [ ] `pt-sif-ufpel-15522402__cognition-animal`（673 段，Summer 2016）

## 3 未完成：日文 1 条

> 本条已在 §2 册 `2000639` 列出（同一 `item_id`，勿重复计数）。2026-12-29 复核发现重复列示，未完成数按**不同条目**计为 190（葡文 186＋日文 1＋收口 3），本节只留指针。

- 见 §2 “册 2000639”：`ja-waseda-2024__moral-responsibility`（1960 段，Fall 2022）

## 4 未完成：收口

- [ ] P17 完整评价：全 257 条通读完成后一次生成 `score.jsonl`（257）＋`评价书.pdf`（Q17 一版到位）
- [ ] 葡文 186 条＋日文 1 条全篇通读（合计 **187** 条不同条目）
- [ ] 合并第四批起的 issues 进 `ref-errata.tsv`（逐批）

