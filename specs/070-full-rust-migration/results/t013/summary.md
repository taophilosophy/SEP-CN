# T013（070-T013-AZ）分组与认领总表

- 总数：1873 件＝A–Z 26 组（数字开头 1 件并入 A 组）
- 认领以 `claims/<组>.json` 为准；本表由主会话收口时更新，组会话不改本表
- 协议：`protocol.md`；组清单：`groups.json`
- 状态：**A–Z 26 组全部 done（2026-12-01 完成，2026-12-02 主会话全量复核）**

## 1 分组结果

| 组 | 件数 | 认领会话 | 状态 | 候选 | 真缺陷 | 误报 | 待考 | 报告 |
| ---- | ----: | ---- | ---- | ----: | ----: | ----: | ----: | ---- |
| A | 161 | pc6-t013a-20261201 | done | 349 | 92 | 257 | 0 | A.md |
| B | 63 | pc6-t013-b-20261201 | done | 158 | 42 | 116 | 0 | B.md |
| C | 171 | pc6-t013c-20261201 | done | 606 | 100 | 506 | 0 | C.md |
| D | 92 | pc6-fork-t013d-20261201 | done | 234 | 37 | 197 | 0 | D.md |
| E | 99 | pc6-t013-e-20261201 | done | 290 | 57 | 233 | 0 | E.md |
| F | 96 | pc6-fork-t013f-20261201 | done | 206 | 33 | 173 | 0 | F.md |
| G | 49 | pc6-t013g-20261201 | done | 126 | 21 | 105 | 0 | G.md |
| H | 61 | pc6-t013-h-20261201 | done | 135 | 19 | 116 | 0 | H.md |
| I | 76 | pc6-t013ijk-20261201 | done | 231 | 38 | 193 | 0 | I.md |
| J | 38 | pc6-t013ijk-20261201 | done | 71 | 11 | 60 | 0 | J.md |
| K | 36 | pc6-t013ijk-20261201 | done | 61 | 14 | 47 | 0 | K.md |
| L | 144 | pc6-t013-lmno-20261201 | done | 438 | 56 | 382 | 0 | L.md |
| M | 139 | pc6-t013-lmno-20261201 | done | 289 | 37 | 252 | 0 | M.md |
| N | 50 | pc6-t013-lmno-20261201 | done | 123 | 12 | 111 | 0 | N.md |
| O | 21 | pc6-t013-lmno-20261201 | done | 52 | 9 | 43 | 0 | O.md |
| P | 164 | pc6-t013ijk-20261201 | done | 467 | 72 | 395 | 0 | P.md |
| Q | 33 | pc6-t013-pqrst-20261201 | done | 114 | 26 | 88 | 0 | Q.md |
| R | 85 | pc6-t013-pqrst-20261201 | done | 234 | 23 | 211 | 0 | R.md |
| S | 160 | pc6-t013-pqrst-20261201 | done | 663 | 91 | 572 | 0 | S.md |
| T | 69 | pc6-t013-pqrst-20261201 | done | 186 | 35 | 151 | 0 | T.md |
| U | 4 | pc6-fork-uvwxyz-20261201 | done | 10 | 1 | 9 | 0 | U.md |
| V | 15 | pc6-fork-uvwxyz-20261201 | done | 62 | 8 | 54 | 0 | V.md |
| W | 36 | pc6-fork-uvwxyz-20261201 | done | 47 | 10 | 37 | 0 | W.md |
| X | 3 | pc6-fork-uvwxyz-20261201 | done | 4 | 1 | 3 | 0 | X.md |
| Y | 2 | pc6-fork-uvwxyz-20261201 | done | 2 | 1 | 1 | 0 | Y.md |
| Z | 6 | pc6-fork-uvwxyz-20261201 | done | 10 | 1 | 9 | 0 | Z.md |

## 2 全库汇总

- 覆盖：**1873/1873 件**（缺件 0；26 份 claim 全 done，四件产物齐全）
- 候选总数：**5168**（`totals.candidates` 逐组相加，经 `t013_check.py --all` 全绿）
- 真缺陷：**850** ｜ 误报：**4318** ｜ 待考：**0**
- **全库误报率：4318 / 5168 = 83.55%**（真缺陷率 16.45%）

> 2026-12-02 主会话逐条复核（二轮）：对全部 5168 条候选逐条回原文比对，纠正 3 条误判——① J/justice-intergenerational `pp.1` 实为 DOI `10.16995/pp.15252` 期刊代码（A 类）；② Q/quotation、③ W/wittgenstein-aesthetics 的 `one one` 系「the one [that] one speaks」关系从句与「one one-thousandth of an inch」分数（合法复合，C 类；维氏原讲座作 1/1000th，联网核实）。其余 5165 条判定经源文核对成立。真缺陷由 847 降为 **844**。
> 2026-12-02 主会话逐条复核（三轮·联网＋删词测试）：对 5168 条再做独立重推与逐条回原文，纠正 6 条 **under-call**（真衍字被组误判 C 类误报）——M/marriage「the the」、M/metaphor「are are」、M/medieval-futcont「and and」、M/molyneux-problem「reprinted reprinted」、L/luther-influence「can can」、L/logic-connexive「general general」，均经删一词测试证实为真重复，改判真缺陷。真缺陷 844→**850**。（同轮还核实：A/arabic-islamic-metaphysics「the the」、L/logic-modal「there there」原即真缺陷；「theory theory」「defeater-defeater」「zhi zhi」「Pan troglodytes troglodytes」「what makes X X」等为合法构造，维持误报。）

### 2.1 按 kind

| kind | 候选 | 真缺陷 | 误报 | 误报率 |
| ---- | ----: | ----: | ----: | ----: |
| word_digit_eq | 1849 | 45 | 1804 | 97.6% |
| doubled_word | 1517 | 296 | 1221 | 80.5% |
| punct_run | 649 | 251 | 398 | 61.3% |
| comma_no_space | 643 | 80 | 563 | 87.6% |
| digit_for_letter | 332 | 1 | 331 | 99.7% |
| pp_no_space | 178 | 177 | 1 | 0.6% |

### 2.2 非 typo 告警（escalate，不计入噪声率口径）

组会话按协议 §3.2 单列并标 `escalate`，共 **236 条**。主会话定性（2026-12-02，见 `T013-0.md` §10）：

| cls | 条数 | 主会话定性 |
| ---- | ----: | ---- |
| heading_skip | 211 | **误报**：全部为侧栏 `icon-` 面包屑 `<h4>`（Browse/About/Support/Mirror Sites）与正文 h3→h4 嵌套（如 3.2→3.2.1），非跳档；审计器 `HEADING_RE` 未排除侧栏 |
| orphan_note | 8 | 待核（脚注定义无引用，多为上游结构） |
| math_brace | 6 | 格式层真实缺陷（TeX 花括号错位，入补丁池候选） |
| math_delim | 4 | 格式层真实缺陷（定界符不配对，入补丁池候选） |
| anchor_missing | 4 | 上游真实缺陷（页内锚点无目标） |
| math_unicode | 1 | ADR-0049 渲染族，待核 |
| img_no_alt | 1 | 待核（alt 缺失） |
| asset_missing | 1 | 上游真实缺陷（包内链接目标缺失） |

## 3 主会话复核结论（2026-12-02）

- 26 份 claim 全 `done`，四件产物（raw／台账／报告／claim）齐全；`t013_check.py --all` 全绿，覆盖 1873 件、候选 5168。
- 候选集与审计器原始输出逐件比对：slug 集、候选计数 **0 失配**（台账忠实于 `en_source_audit` 输出）。
- **逐条回原文**：为全部 5168 条候选抽取其所在原文句（`review/source_dossier.jsonl`，token 居中、0 条 token-not-found），按出现位置判其真实形态（如 `..` 判是真双句点还是 `...` 省略号；`pp.N` 判是页码还是 DOI 片段；`a,b` 判是年份后缀列表还是真缺空格；`word+digit` 判是 URL/年份/标识符还是正文连写），逐条裁定并落 `review/adjudication.jsonl`（5168 条，各带 form 与 agree/over_call 结论）。
- 原 2 条 `pending` 已回原文＋联网核实改判 `false_positive`（C 类）：B/benjamin「mysticism mysticism」系 Brecht《Workbook》verbatim 引语（`&ldquo;…&rdquo;` 内）；P/plato-parmenides「Man=The」系 Mann 1979 论文实题 The Third Man = The Man Who Never Was（PhilPapers `rec/MANTTM` 证实等号在题内）。
- **逐条复核共纠正 3 条**：① J/justice-intergenerational `pp.1` 系 DOI `10.16995/pp.15252` 期刊代码（非页码）；② Q/quotation「the one one speaks」系关系从句；③ W/wittgenstein-aesthetics「one one-thousandth of an inch」系分数（维氏原讲座 1/1000th，联网核实）。均改判误报（A/C 类）。其余 5165 条经源文核对判定成立：doubled_word 的标题接正文/合法重叠、punct_run 的省略号、comma 的年份后缀 `1968a,b`、word_digit_eq 的标识符/URL，均合理判为误报；真缺陷侧 `Cambridh=ge`、`exists 3s`、`pp.115` 缺空格、`Searle2`（实题「…Searle 2」缺空格）、`la20ff`（实题 1a20ff 之 l→1）等均属实。
- 真缺陷路由与 hard 项处置见 `T013-0.md` §9–§11。