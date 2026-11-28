# sg-02 全量复审记录：l/logic-dynamic（pilot 复跑）

- 日期：2026-11-28
- actor：`deepseek-sg02`（DeepSeek-V4.1-Flash；名义独立满足 ADR-0093；与初译 `trae-main` 同底层模型，已披露）；未改文
- 对照源：`en/l/logic-dynamic.md` 重点句回源

## 1 全量范围与四维复审

- zh 正文 L1–463 全量重读（导论＋§1–§5＋尾节）；两张证明表（5 行、(A5) 5 行、合成 6 行、迭代 13 行）与语义定义列表逐项核过。
- **逻辑链**：引言（DL→PDL→霍尔→变体）→§2 定义（句法语义→公理化→可判定性）→§3 结构化程序（霍尔→PDL→完全正确性）→§4 四变体→§5 结论；与导言 L19–25 的节次预告对应。通过。
- **指代**：逐处核过无歧义。通过。
- **跨节呼应**：L391／L395→3.3、L432→4.3、L393→4.2——指向正确。通过。
- **段落衔接**：总体顺畅；L428–L430 一处断裂（见 N1）。

## 2 sg-01 移交项复判

| 项 | 复判 | 依据 |
| ---- | ---- | ---- |
| M1"托尼·霍尔"增译 | **采纳** | en 仅 "Hoare [1969]"（L5）；改"霍尔 [1969]" |
| E1 Lange 年份（en 正文 2006 vs 引用 2005） | **确认移交** | 引用键年份族，轻；zh 照录 |

## 3 sg-02 新发现

| # | 位置 | 问题 | 建议 |
| ---- | ---- | ---- | ---- |
| N1 | L428／L430 | **句法断裂**："但一般而言，我们有"独立成段，紧接空行后另起一段"而 $\models\langle\alpha\rangle A\wedge\langle\beta\rangle A\rightarrow\langle\alpha\cap\beta\rangle A$ 并不成立。"——两句连读不通，语句不完整（en 为一句） | 合并为一段："但一般而言，$\models\langle\alpha\rangle A\wedge\langle\beta\rangle A\rightarrow\langle\alpha\cap\beta\rangle A$ 并不成立。" |
| N2 | L43 | "重复 *α* 有限但**非确定地确定**的次数"——"确定地确定"叠字（en "finitely but nondeterministically many times"） | 改"有限但非确定地重复的次数" |

## 4 结论

- sg-02 全量复审：**通过**。问题单无 Critical／Major。
- sg-01 移交 2 项：采纳 1、确认移交 1。
- 新增 N1（衔接断裂，Minor 偏上，建议 rv-01 优先修正）、N2（叠字，Minor），均移交。
- 未改文；与 sg-01 结论一致（独立复核）。
