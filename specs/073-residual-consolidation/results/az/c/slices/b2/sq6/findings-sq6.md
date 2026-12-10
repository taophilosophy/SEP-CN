# b2／slice-6 裁定发现（sq6）

- 片：`slices/b2/slice-6.tsv`，27 件，cap=3；裁定 81 行，入册 75 条，概念 75 行，deferred 计 6 行（另按队列余量逐件计入 `counts.deferred`）。
- 未写库、未提交、未跑 `sep termbase audit`；只读查询仅取 `terms.tbx` 键表（grep 级）。

## 1 待回源

1. `causal-models`（原表标「待补」）：队列 67 项中约 57 项为正文燃气烤架例示变量（`flame`、`gas knob`、`meat cooked`、`gas connected`、`Suzy throws` 等），属例子赋值而非术语；本片仅取 3 条主名（causal model／Markov equivalence／structural counterfactuals），余项 deferred。回源需专门核该篇 supplement（`causal-models.do-calculus.md`、`.axiomatization.md`）中的 `d-separation`、`do-calculus` 一类形式术语。
2. `critical-theory` 余项多为截断短语（`School theorists`、`Frankfurt School critical`、`School critical`），系抽取窗口切分所致，回源宜重切而非另立新键。
3. `cudworth`：queue=4，其中 `tisu`（27）、`teim`（12）、`fw`（8）均为书名缩写（原文第 15 行明示），判碎片不登记；本片已用 3 行名额（含书名工作行），余 1 项未处理，回源宜整件重扫。

## 2 类型纠偏（候选池 person 误标，已按术语登记）

15 条：`systems reply`、`robot reply`、`virtual mind`、`marburg school`、`correct names`、`nurturing life`、`learned ignorance`、`analytical engine`、`difference engine`、`animal cognition`、`primitive recursion`、`incompleteness theorem`、`computational complexity`、`steady state`、`modern aristotelianism`；另 `intellectual system` 应为 W_work（书名），已转工作行。
反向无误标：被标 `italic`／`quoted` 的 `state self-consciousness`、`cell state`、`transition rule`、`climate system`、`internal variability` 等确为术语，按术语登记。

## 3 并键申请

本片无新增并键申请。`ancien régime`（conservatism，freq 7）已存在于 TBX（仅变音折叠差异），本片不重复入册，亦不需并键。

## 4 疑似撞形（不自行并键）

- `morally responsible`：`compatibilism`（64，短语）与 `cugoano`（5）同形；分别在两件作普通英文短语使用，取前者登记，后者判非术语，不构成真撞形，仅备注。
- `comparative cognition`（47／20）、`morgan’s canon`（7／5）、`animal cognition`（8，见 comparative-cognition 候选）：跨件同名，均只登记一次（登记件见 concepts 锚点），避免重复入册。
- `five agents`（chinese-phil-medicine，10）与 `wuxing`（10）同指五行，只登记 `wuxing`，`five agents` 不入册（防同义重复）。

## 5 低 freq 特批

无。入册最低 freq=5（`bayesian confirmation`、`communicative turn`、`third generation`、`cultural defense`、`theory laden`、`vacuum tubes`、`absolute maximum`、`intentional communication`），均满足 §10.1 入队线（freq≥5）。

## 6 未决

1. `conscientia`（consciousness-17th，10）：拉丁文兼指良知与意识，原文第 11 行明言其歧义；单一译法三证不足，本片作 C_deferred，请主代理裁定是否按「良知（道德意识）」入册并另立「意识」义项。
2. `third generation`：译名取「第三代批判理论」（文献亦作「批判理论第三期」），若主代理偏好后者，需同步改 basis 与 concepts。
3. `woodin cardinals`：辞典作「武丁基数」，网络常见「伍丁基数」；本片取辞典形，若库内已有拉丁形 `Woodin cardinal` 条目则改为并键而非新增。

## 7 说明

- 75 条入册的 `basis` 中，B_check（18 条）均留检索日期 2026-12-10 与来源名；A_direct（57 条）依据写「学界通行（域）」并声明「未标审定」，未冒用审定字样。
- `counts.deferred` 按队列余量填充（adjudicated + deferred + missing_concept == queue 逐件闭合），未伪造成已判。
