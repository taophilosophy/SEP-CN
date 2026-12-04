# 071 执行记录

## 2026-12-04 — T062 交叉评估

- 新增只读脚本 `bin/supplement_crosswalk.py`，三件试金石自检（`abduction/peirce.html` 为本包直链、`set-theory` 次级页被本包引用、全库存在 cross 边）通过。
- 产物 `results/supplement-crosswalk.{json,md}`：545 件次级页／245 词条包，body 509、chain 12、cross 17、shared 2、orphan 5、namesake 20、账外 77。
- 两件 shared：`goedel/incompleteness-hilbert.html`（`goedel-incompleteness`、`hilbert-program`）、`set-theory/basic-set-theory.html`（`set-theory-constructive`、`social-procedures`）。
- 中文侧：16 件点号文件（成篇 6／仅 H1 10），缺 529；已译 11 件中 4 件带次级页。
- 判定：shared 仅 2 件且有明确归属包，原子化不产生不可判定冲突；namesake 属同名不同物，不并条。

## 2026-12-04 — rev 2 与 ADR-0112

- 用户指令：supplement 与正文绑定为原子条目，1.1、2.3 及后续全流程一并处理，术语人名从 supplement 抽取，既有译件重评。
- 新增 `rules/adr/0112-supplement并入词条原子单位与阶段扩面.md`；`rules/11` §2／§3／§7 补口径；`specs/062` SOP 补 1.1 包内清单、1.2 抓取全量、1.3 建账分支；`specs/063` rev 9 补注（不改阶段号）。
- 071 增 §1.9 基线与 W8（T062–T071），状态升 rev 2。

## 2026-12-04 — 补遗

按实测复核后修补五类缺漏，不动已发布的 T040–T071 编号：

| 项 | 修补前 | 修补后 |
| ---- | ---- | ---- |
| §5 波次表 27 节计数 | 合计 1,830，多节偏离（`l` 108／`m` 100／`q` 14／`r` 115／`u` 19） | 按 `zh/<节>/*.md` 主件实测重算，合计 1,873；注记点号 16 件随原子不单列 |
| §5 波次顺序 | `a`→`c`→`p`→`s`… | `c`→`p`→`a`→`s`→`l`→`m`→`f`…（按新数排序） |
| T046 | 空号 | 补 W3 收口（多义／撞形／别名清单与 `rules/03` 判例表双向核对） |
| T052–T054 | 只有范围声明 | 展开 L2 人名（差集交接 W4）、L3 书名、L4 引文（转 Q 层）、L5 原文四层 |
| W1／W2 编号 | 27 波与 W2 无号，读者误判缺号 | 显式声明“波次以 `W1-<节>` 引用、不占任务号”“W2 为收口动作、验收并入 T059／T060” |
| DC-1／T061 的 ADR 引用 | 写“另立 ADR-0108” | 改为“0112 之后取号”，并注明 0108 已被 workspace 结构占用 |
| §1.1 资产数 | `en/` 2,372；`html/` 1,877 | `en/` 2,418（主件 1,873＋点号 545）；`html/` 1,873 词条包（一级目录 1,875） |

复核依据：`zh` 主件 1,873＋点号 16＝1,889；`en` 主件 1,873＋点号 545＝2,418；`html` 词条包 1,873，另 `_catalog`／`assets` 两个非词条目录；`terms.tbx` 9,244、`persons.tbx` 4,935 与 §1.2／§1.5 一致，未改。

SUMMARY 行数与目录主件数存在差异（行含别名与重复指向），本轮不改目录域，波次统一以目录主件为口径并已在 §5 注明；错位归 `check_summary`／`specs/055` 线另案。

## 未做（待批）

- W8 写库类：T063 账外 77 件补登、T064 `catalog.bundle`、T065–T067 工具改动、T068 任务账契约。
- 补译：529 件缺件随词条重译覆盖；已译 4 件优先（`imprecise-probabilities` 2 件、`axiom-choice` 1 件、`logic-preference` 的 `figdesc` 待定性）。
- 待裁：DC-1／DC-2／DC-3、T050 人名概念层、2 件 shared 归属句。
