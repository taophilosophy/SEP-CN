# 073-I-c 第三轮回扫（b5）sq4 切片只读裁定 findings

- 切片：`sq4`，4 件（church 40 行／collins 10／color 20／consciousness-intentionality 18），共 88 行。
- 交件形态：**church 前 40 行由切片交件（2026-12-29）**；collins／color／consciousness-intentionality 三件 48 行及本文件其余五件均由**主代理直裁补齐**（切片在 40 行后停滞约 25 分钟无增量落盘，经三次催办仍未续，按 ADR-0034 常态化由主会话接手，不延后整体进度）。
- 日期：2026-12-29。裁定口径照 `state/b5/BRIEF-b5.md` §2。

## 1 裁定与出口

| 项 | 值 |
| ---- | ---- |
| 裁定行 | 88（与 `state/b5/queue-4.tsv` 88 行逐行同序、键集合无缺无增） |
| registered | 4（church：`turing’s analysis`／`complex name`／`informal meta-language`／`church’s type theory`）＋0（collins／color／consciousness-intentionality） |
| 出口分布 | deferred 32／reject_fragment 33／merge_request 7／registered 4／reject_trunc 4／work_line 4／person_line 3 |
| 件状态 | 4 件全部「完成」（本片队列已裁尽） |

## 2 待回源与核证

1. `turing’s analysis`（图灵分析，B_check）：SEP church-turing §4.3.1 标题即 Turing's analysis，汉语可计算性文献作“图灵的分析”；未标审定，写库前须再核一词形（“图灵的分析”与“图灵分析”）。
2. `complex name`（复合名称，B_check）：与库内 `complex concepts`（复合概念）平行定名；丘奇语义学语境义（指称由结构成分确定），汉语逻辑文献未见辞书配对条目。
3. `informal meta-language`（非形式元语言，B_check）：与库内 `metalanguage`／`object language` 配套；汉语逻辑文献多作“非形式元语言”，仍属拟译。
4. `church’s type theory`（丘奇类型论，A_direct）：与词条 `zh/t/type-theory-church.md`（Church’s Type Theory）题名一致，属既定形沿用。

## 3 并键申请（7 条，目标键均已在册）

见 `state/b5/sq4/findings-sq4.md` 所列及 `adjudication-sq4.tsv` 中 exit=`merge_request` 的 7 行（church 6 条＋color 1 条），由主代理统一并键。

## 4 疑似撞形（只记不并）

1. `standard viewing` 与库内 `standard viewing conditions`＝标准观察条件（zh/shu-yu-biao.md:9790）——本片已按截短形判 `reject_trunc`，不另立。
2. `unique blue`／`unique green` 与库内 `unique hues`＝独特色相——属分项实例，不另立（判 `deferred` 留池复核是否需分项键）。
3. `primitivist view`／`relational view` 与库内 `color primitivism`／`relational theories`——同族称谓形，判 `deferred`。

## 5 人名

`George Berkeley`（乔治·贝克莱，1685–1753）、`Richard Bentley`（理查德·本特利，1662–1742，池原拼写误作 Bently）已落 `persons-sq4.tsv`，status=`pending` 待入 `baseline/termbase/persons.tbx` 时复核。church 件的 `Alonzo Church` 已在册，不重复。

## 6 类型误标（池侧）

队列把 `causal compatibilism`、`dual referent`、`human free` 标为 `type=person`，均为池侧误标（本片按实际判 `deferred`／`reject_fragment`），建议回写池 `type` 字段。

## 7 未决

- color 件的 `sensational property`、`object constancy`、`presentation`、`visual stimulus` 判 `deferred` 留池；是否另立须回源并核汉语通行译法。
- consciousness-intentionality 件除引文断片外未见本件专门术语，18 行中 14 行为 `reject_fragment`。
