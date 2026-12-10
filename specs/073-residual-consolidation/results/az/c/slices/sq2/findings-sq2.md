# 片 2（sq2）裁定 findings

日期 2026-12-10｜件数 12｜入册 34｜counts 口径 deferred=328（未裁定条数：triage 与摘表外余量；另有 85 条已裁定为 C_deferred/reject，计入 adjudicated）｜待回源 0（B_check 均已留检索日期与来源名）

## 1 待回源

| slug | key | 原因 |
| --- | --- | --- |
| cambridge-platonists | john smith | persons.tbx 无此键；"John Smith" 同名歧义，须限定为剑桥的 John Smith（1616–1652）后再写入，本片 persons 行状态记"待核" |
| campanella | philos. realis／atheismus triumphatus／philosophia sensibus demonstrata | 拉丁书名汉译仅有通行直译，缺汉语学界固定译名凭证（工作行，不影响术语写入） |
| camus | ms | 引注缩写，正名 Le Mythe de Sisyphe；建议按正名登工作行，缩写作别名 |

## 2 类型纠偏（候选池 type 标注有误）

- `critical-theory / great refusal` 标 person → 实为理论名（马尔库塞用语），按术语登记。
- `color / color eliminativism` 等前批已纠；本片 `naive realist`、`color physicalist`、`realist primitivism`、`primitivist realism` 标 person → 实为立场持有者泛称或变体写法，不登记。
- `consciousness-intentionality / logical investigation` 标 person → 实为书名（Logical Investigations）且为单数截断；建议主代理按正名《逻辑研究》入工作行，故本片记 `reject_trunc`。
- `critical-theory / social research` 标 person → 实为刊物名《社会研究》，非条目。
- `camus / ms` 标 italic → 为引注缩写；`rebel camus` 系 rebel＋Camus 跨词拼接，前批 `<adjudication.tsv>` 判为《反抗者》属误，本片改判 `reject_fragment`。
- `cambridge-platonists / enchiridion ethicum`、`campanella / 三书名` 标 person → 实为书名，转工作行。

## 3 并键申请（formerId 由主代理执行，本片仅申请）

- color：`color experience` → `color experiences`（单数并入）；`irrealism` → `color irrealism`；`realist primitivism`／`primitivist realism` → `color primitivism`（词序变体）。
- consciousness-intentionality：`reductive intentionalist` → `reductive intentionalism`。
- computational-mind：`computational models` → `computational model`；`memory location` → `memory locations`；`formal syntactic` → `formal syntactic description`。
- ceteris-paribus：`exclusive cp-law` → `exclusive cp-laws`；`counterfactual supposition` → `counterfactual suppositions`；`caeteris paribus` → `ceteris paribus`。
- chemistry：`chemical reaction`／`chemical reactions` 择一；`chemical bonding` → `chemical bond`。
- consciousness：`conscious mental state` → `conscious mental states`。
- callicles-thrasymachus：`real ruler’`（尾随弯引号）→ `real ruler`。

## 4 疑似撞形（只标，不自行并键，交 D 组）

- color 的 `standard conditions`、已登记 `viewing conditions`、跨件已登记 `normal conditions`：三者语义邻接但语境分工未定，本片不登记 `standard conditions`。
- `conscious state` 已在 consciousness-intentionality 登记，consciousness 件同形候选不再重登（同一键、同一义，无需分行）。
- ceteris-paribus 的 `normality conditions`（常态条件）与 `normal conditions`（正常条件）相邻；本片按 Spohn 的 normality 语义登前者，请 D 组复核是否并键。
- `callicles-thrasymachus / superior man`（强者）与已登记 `immoralism`／`conventional justice` 同域不同义，不撞形；仅记备查。

## 5 低 freq 特批

- `consciousness-intentionality / higher-order perception` freq=4、files=2，按"跨件数≥2"入队并登记（高阶理论族术语）。
- 其余登记项 freq 均 ≥5（callicles-thrasymachus 三项为 5–6）。

## 6 未决

- color 82 行、consciousness-intentionality 74 行、computational-mind 65 行、ceteris-paribus 42 行、critical-theory 27 行、chemistry 25 行、consciousness 13 行未逐条裁定：摘表每件仅前 40 行，队列余量未落到可读候选上，全部计入 `deferred`，不伪造成已判。
- `ceteris-paribus / independent variables`：原文为 X-independent variables（对 X 独立的变量），非统计"自变量"，需另拟键后再裁。
- `consciousness / giulio tononi`：仅见本件，未达稳定身份门槛，暂不登记。

## 7 收工自检

1. 闭合：每件 `adjudicated + deferred + missing_concept = queue`；本片合计 134+328+0 = 462 = queue 合计（逐件见 `counts-sq2.tsv`，已脚本复算 0 错）。四态求和无法由本片输入复算（摘表仅 40 行/件，无逐件四态计数），以 queue 闭合替代校验；candidates 合计 40,460。
2. `concepts-sq2.tsv` 34 行 == `new_registered` 合计 34（color 4／consciousness-intentionality 4／computational-mind 5／ceteris-paribus 5／critical-theory 4／chemistry 5／consciousness 3／camus 1／callicles-thrasymachus 3）；`D_grade` 全为 D1（31）／D2（3）。
3. `subjectField` 34 条逐条比对 `tools/data/subject-fields.json` 的 `flat` 键，全部命中，自由文本 0。
4. `grade` 仅 A_direct／B_check／C_deferred／I_person／W_work；`exit` 仅 registered／deferred／person_line／work_line／reject_fragment／reject_trunc（verify 0 条）。已脚本校验。
5. 未写库、未提交：本片未调用任何 `sep termbase` 写命令，未改 `baseline/`、`zh/`、`en/`、`html/`、`tasks/term-pool.json`、`tasks/manifests/`，未 `git add/commit/push`，未调子代理。
