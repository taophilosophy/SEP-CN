# 作者栏与上游对账（2026-12-04）

**触发**：用户就 `于尔根·哈贝马斯 Jürgen Habermas (James Gordon Finlayson and Dafydd Huw Rees)` 的 `and` 问「为何有 and？格式不一致。全局复核」。全库按作者栏分隔符复核后（P13，见 `bin/recheck.py`），又以 `baseline/entries.json` 的 `authors` 数与标题作者栏项数对账 1,873 件，得 5 件疑点；用户指令「拉取上游数据验证」后逐件联网核。

**取证方式**：`curl --ssl-no-revoke`（Windows Schannel 撤销检查离线，见记忆基线）直取 `https://plato.stanford.edu/entries/<slug>/`，读取 `citation_author` 元数据与 `#article-copyright` 署名区；抓取时刻 2026-12-04 11:19–11:21（GMT+8）。原始件留 `state/live-check/`（本地态，不入库）。

| slug | 本地标题作者 | 上游 `citation_author` | 上游署名区 | 上游版本行 | 判定 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| justice-retributive | Alec Walen | Dahan-Katz, Leora；Walen, Alec | Leora Dahan-Katz、Alec Walen | rev. 2026-11-24 | **缺首位**，补 |
| porphyry | Eyjólfur Emilsson | Chiaradonna, Riccardo；Emilsson, Eyjólfur | Riccardo Chiaradonna、Eyjólfur Emilsson | rev. 2026-11-10 | **缺首位**，补 |
| self-knowledge | Brie Gertler | Gertler, Brie；Duncan, Matt | Brie Gertler、Matt Duncan | rev. 2026-11-14 | **缺次位**，补 |
| moral-epistemology-a-priori | Elijah Chudnoff | Chudnoff, Elijah | Elijah Chudnoff | First published 2026-11-26 | **标题正确**；本地钉与 baseline 为 2021 旧版（DePaul、Hicks），属钉过期 |
| plato-ethics-shorter | Paul Woodruff | （空） | Paul Woodruff | rev. 2022-12-18 | 上游 `citation_author` 元数据缺口；标题正确，不动 |

## 处置

1. 三件按上游补齐（given-name 序、顿号分隔、半角括号），走 `SUMMARY.md`→`--sync-headers`→`mu-lu-s.md`→`en/SUMMARY.md`（VitePress 配对镜像）→`gen_en_summary.py`→`baseline/mulu-map.json` 重建的同步链。
2. `moral-epistemology-a-priori` **不改**：原建议（改为 DePaul、Hicks）经联网否证——上游该 slug 已于 2026-11-26 换作者重发，标题仍为 *A Priorism in Moral Epistemology*，中文题与作者均与现行上游一致。真正的问题是**本地钉停在 2021 版**（`html/moral-epistemology-a-priori/index.html` 的版本行为「First published 2016-06-28; substantive revision 2021-05-12」），应走源侧重抓与基线更新，另案。
3. `plato-ethics-shorter` 不动：上游元数据缺口已复现（线上 `citation_author` 仍为空），署名区有 Woodruff。

## 遗留

- `baseline/entries.json` 该件仍为旧版两人作者，与线上不符；差集会在下一轮对账里再报，故记此备查。重抓须按 `rules/11` 源侧工序与 ADR-0062（`html/` 冻结、勘误走表）执行，不在本卡范围。
