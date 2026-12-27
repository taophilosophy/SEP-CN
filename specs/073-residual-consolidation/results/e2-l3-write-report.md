# E2 L3 书名／刊名逐条裁定与写库报告（2026-12-28 起）

- 任务：073-E2 待办——`pool-l3.tsv` 中 `in_catalog` 1,165 条的逐条回源裁定、书名汉译与 TBX 登记。
- 用户裁定（2026-12-27 四问）：① 逐条回源裁定（非书名改判 deferred 并留理由；同步更新 pool-l3.tsv、报告与测试计数）；② 同批判定后写库；③ 同步更新 `tasks/term-pool.json` 的 status／triage；④ 分桶分批流水，先跑试金石批复核后再放量。
- 裁定记录正本：`results/e2-adjudication.tsv`（列：batch／key／freq／shape／decision／tbx_key／source_orig／source_lang／target_zh／basis／first／note）。
- 口径：F1 只登记正文实际用到的书名／刊名；F2 非书名（强调词、变量、缩写、术语概念、抽取残片）不入术语库，改判 deferred 并留理由；F3 同名多作者／歧义简称不强行归并，留池待按语境定；F4 译名须有可回源依据（中译本／学界通行汉译，联网检索后写入 basis 列）；F5 已由 TBX 既有条目覆盖的简称记 existing，不重复建条。

## 批次总览

| 批次 | 范围（按 freq 降序） | 裁定数 | new（新写 TBX） | existing（归并既有） | deferred（留池） | 状态 |
| ---- | ---- | ----: | ----: | ----: | ----: | ---- |
| b1 | 第 1–60 条 | 60 | 12 | 15 | 33 | 已落盘 |

## b1（第 1–60 条）结果

### 新写 TBX（12 条）

| pool key | TBX key | 原文（源语） | 译名 | 依据（节选） |
| ---- | ---- | ---- | ---- | ---- |
| Grundgesetze | Grundgesetze der Arithmetik / Basic Laws of Arithmetic / Grundgesetze | Grundgesetze der Arithmetik（de） | 《算术的基本规律》（亦作“算术的基本法则”） | 王路译《算术基础》译者序；商务印书馆《弗雷格哲学论著选辑》 |
| Statesman | Statesman | Πολιτικός（el） | 《政治家篇》（亦作“政治家”） | 王晓朝《柏拉图全集》；溥林希汉对照本《政治家》 |
| Mot An | De Motu Animalium | De motu animalium（la） | 《论动物的运动》 | 刘玮编译，北京大学出版社，2021 |
| Euthyphro | Euthyphro | Εὐθύφρων（el） | 《欧绪弗洛篇》（亦作“欧悌弗戎”） | 王晓朝《柏拉图全集》；溥林希汉对照本《欧悌弗戎》 |
| Periphyseon | Periphyseon | Periphyseon（la） | 《论自然的区分》 | 张柯、张荣《同一与差异》（《复旦学报》2009 年第 3 期）；拉丁别题 De divisione naturae |
| De trinitate | De trinitate (Augustine) | De trinitate（la） | 《论三位一体》 | 周伟驰译，商务印书馆汉译世界学术名著丛书，2018 |
| Convention | Convention | Convention（en） | 《约定论：一份哲学上的考量》 | 吕捷译，生活·读书·新知三联书店，2009；另有方钦译《惯例》（上海财经大学出版社，2021） |
| Policraticus | Policraticus | Policraticus（la） | 《论政府原理》（亦译《政治家书》） | 赵卓然《东岳论丛》2015；中国政法大学出版社 2003 年影印本 |
| Ion | Ion | Ἴων（el） | 《伊安篇》 | 王晓朝《柏拉图全集》 |
| Convivio | Convivio | Convivio（it） | 《飨宴》 | 吕同六译（1996）；《中华读书报》文铮《但丁在中国》 |
| Instauratio magna | Instauratio magna | Instauratio magna（la） | 《伟大的复兴》 | 张沛《培根的寓言》；澎湃新闻《培根：一个矛盾的人物》 |
| Crito | Crito | Κρίτων（el） | 《克里托篇》（亦作“克里同”） | 王晓朝《柏拉图全集》；溥林希汉对照本《克里同》 |

### 归并既有 TBX（15 条，不新建）

| pool key | 对应 TBX 既有条目 |
| ---- | ---- |
| Principia | Principia (Newton)／Principia Mathematica／Principia Ethica（依语境） |
| Essay | An Essay Concerning Human Understanding |
| Treatise | Treatise of Human Nature / A Treatise of Human Nature |
| Tractatus | Tractatus Logico-Philosophicus / Tractatus |
| Critique | Critique of Pure Reason／Critique of Practical Reason／Critique of Judgment（依语境） |
| De Interpretatione | On Interpretation |
| Guide | Guide of the Perplexed / Guide for the Perplexed |
| De Caelo | On the Heavens |
| De civitate dei | City of God |
| Rhet | Rhetoric |
| Confessiones | Confessions (Augustine) |
| Prior | Prior Analytics |
| Incoherence | Incoherence of the Philosophers |
| Book of Letters | Kitāb al-ḥurūf（《字母之书》；alias Book of Letters；target 补《问学录》；原误建重复条已 `termbase merge` 并键，formerId `t-52d2065eba8ccc24`） |
| Elementatio theologica | Elements of Theology |

### 改判 deferred／留池（33 条）

- 非书名（变量／强调词／术语概念／符号）：`Pr`、`Pi`、`Th`、`Brahman`、`Essential`、`Entscheidungsproblem`、`Indirect`、`Bian`、`Yu`、`Flame`、`PHerc`、`Gs`、`Assume`、`Everything`、`Naturphilosophie`、`Logoi`、`Logica`（共 17 条）。
- 歧义简称／同名多作：`Meditations`、`Quodlibet`、`Enquiry`、`Essays`、`Letter`、`Letters`、`Dialogues`、`Discourses`、`Obras`（共 9 条）。
- 缩写／期刊名／无通行汉译：`Quodl`、`Dialogos`、`Erkenntnis`、`Met`、`Tiqqun`、`Acad`、`Dialectica`（共 7 条）。

### 落盘与守恒

- TBX：`baseline/termbase/terms.tbx` 10,030 → **10,042** 条（新增 13 后核对发现既有 `Kitāb al-ḥurūf`→《字母之书》同书，`sep termbase merge` 并键并入（formerId `t-52d2065eba8ccc24`），并 `set` 补 target《问学录》与 alias `Book of Letters`；净增 12）；`entries=10042; keys_unique=10042; owner_missing=0; basis_missing=0`；`sep termbase check --kind terms --idempotent` 通过；`sep termbase render --kind terms` 重渲染 `zh/shu-yu-biao.md`（+12 行），`render --check` up_to_date。
- 概念层：`baseline/term-concepts.md` 追加 13 行（12 新条目＋Kitāb al-ḥurūf 并键补行），`sep check term-concepts --since 2026-12-01` missing_count 0。
- golden：`term_grade` 期望计数随池更新（57,039／A 11,554／B 33,318／C 3,842／P 8,325），`check_term_concepts` 随概念行补齐而绿。
- `pool-l3.tsv`：in_catalog 1,165 → 1,105；deferred 18,926 → 18,959；registered 49 → 76（60＝12＋15＋33 已逐行核对）。
- `tasks/term-pool.json`：b1 60 条移出 `status=new`（12 `published@2026-12-28`、15 `published@2026-12-28（登记行既存同步）`、33 `rejected:E2 <类>`），移除 layer／triage；`new` 57,099 → 57,039（L3 20,140 → 20,080；queued 3,933 → 3,873）。
- 测试计数同步：`sep-core/tests/e2_l3.rs`（1,105／18,959／76）、`sep-core/tests/e5_pool.rs`（57,039／L3 20,080／queued 3,873）。
- manifest：`tasks/manifests/2026-12-28-e2-b1.json`。

### 待续

- 余 1,105 条按同一口径分批裁定；每批落 `e2-adjudication.tsv`＋manifest，更新池与测试计数，并复核门禁。

## b1 门禁与复核

- `cargo test --locked`：全量 1,312 passed／0 failed（含 `e2_l3`、`e4_l5`、`e5_pool`、`d7_closure`）。
- `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`：0 告警；`cargo fmt --check`：0；`cargo deny` 未变依赖（未新增 crate）。
- `sep check --all`：**30／30**（含 `golden` 门 53 例全过；`term_grade` 期望计数与 `check_term_concepts` 概念行已随本次数据同步）；`sep termbase check --kind terms --idempotent` 与 `termbase render --check` 通过。
- 生成物：`sep check terms` 刷新 `specs/008-terminology-campaign/results/orig-missing.txt` 行号；`baseline/termbase/audit.jsonl` 记 `termbase merge` 审计 1 行。
