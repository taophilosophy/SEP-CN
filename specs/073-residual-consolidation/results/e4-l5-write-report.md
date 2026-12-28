# E4 L5 原文层逐条判定与写库报告（2026-12-28）

- 任务：073-E4 L5 `pool-l5.tsv` 中 `new_candidate` 2,748 条的逐条人工判定、去重、TBX 写库与池同步。
- 方法：用户 2026-12-28 当轮批准多子代理；12 个只读切片子代理（5 个 cjk 切片＋7 个非 cjk 切片）按 `state/e4-slices/INSTRUCTIONS.txt` 逐条判定；主代理归一（out-5 决策简写映射、缺失注记补默认）、复核、去重与写库。
- 产出：`results/e4-l5-report.md` 更新、本报告、`tasks/manifests/2026-12-28-e4-1.json`–`e4-12.json`；TBX 新增 376 条、概念层 +376 行。

## 1 判定口径

| 判定 | 含义 | 处置 |
| ---- | ---- | ---- |
| new | 确认的新术语，六要素齐备（key／原文／源语／译名／依据／首现） | 写入 terms.tbx ＋ 概念行 |
| existing | 与 TBX 既有概念相同／变体／异写 | 记 tbx_key，不新建 |
| person | 人名（含阿拉伯名、所有格人名、现代学者） | 交 I 组人名线，不写 TBX |
| work | 书名／篇名／期刊名 | 交 E2 书名线，不写 TBX |
| pool | 真实术语但译名／词形／语境待定 | 留池，记理由 |
| reject | 非术语（残片、搭配、虚词、功能字、垃圾） | 留池，记非术语理由 |

## 2 批次统计（去重后）

| 批次 | 切片输入 | 条数 | new | existing | person | work | pool＋reject |
| ---- | ---- | ----: | ----: | ----: | ----: | ----: | ----: |
| e4-1 | cjk | 222 | 87 | 40 | 22 | 19 | 54 |
| e4-2 | cjk | 222 | 61 | 19 | 23 | 34 | 85 |
| e4-3 | cjk | 222 | 53 | 12 | 25 | 35 | 97 |
| e4-4 | cjk | 222 | 74 | 16 | 42 | 32 | 58 |
| e4-5 | cjk | 220 | 68 | 12 | 38 | 32 | 70 |
| e4-6 | 非 cjk | 235 | 7 | 52 | 42 | 35 | 99 |
| e4-7 | 非 cjk | 235 | 12 | 38 | 84 | 41 | 60 |
| e4-8 | 非 cjk | 235 | 10 | 37 | 58 | 20 | 110 |
| e4-9 | 非 cjk | 235 | 2 | 21 | 58 | 26 | 128 |
| e4-10 | 非 cjk | 235 | 1 | 18 | 50 | 54 | 112 |
| e4-11 | 非 cjk | 235 | 1 | 35 | 48 | 39 | 112 |
| e4-12 | 非 cjk | 230 | 0 | 40 | 26 | 31 | 133 |
| **合计** | | **2,748** | **376** | **340** | **516** | **398** | **1,118**（pool 234＋reject 884） |

## 3 主代理归一与去重

- **决策简写归一**：e4-5 切片输出使用 `N/E/W/L/R/P` 单字母代码，统一映射为 `new/existing/work/pool/reject/person`；e4-6 缺尾列补空。
- **默认注记补齐**：非 new 行缺 `note` 时按判定补“人名：交 I 组人名线”“书名：交 E2 书名线”“留池：待核”“非术语：抽取残片／泛词”。
- **重复作品归并 7 组**（后者改 existing 映射至前者新建条）：
  1. `類`（lei）＋`Lèi`（lei）→ 保留 `lei`
  2. `列女`（lienü）＋`lienü`（lienü）→ 保留 `lienü`
  3. `刑名`＋`形名`（同 key xingming，法家异形）→ 保留 xingming（刑名）
  4. `始覺`＋`始覚`（同 key shijue）→ 保留 `shijue / shikaku`
  5. `無`＋`无`（wu non-being 简繁形）→ 保留 `wu (non-being)`
  6. `色`＋`rūpa`（佛典五蕴之色）→ 保留 `rūpa`（色（rūpa，…））
  7. `Yogācāra Svātantrika Madhyamaka`＋`Yogacārā-Svātantrika Madhyamaka` → 保留 `Yogācāra-Svātantrika-Madhyamaka / Yogācāra Svātantrika Madhyamaka`
- **拼音撞键加限定 3 组**：`履`／`旅`（lü → `lü (履, Treading)`／`lü (旅, Wanderer)`）；`比`／`賁`（bi → `bi (比, Holding Together)`／`bi (賁, Elegance)`）；`漸`／`蹇`（jian → `jian (漸, Gradual Advance)`／`jian (蹇, Adversity)`）。
- 保留 `本覺`（benjue，zh-Hant）与 `本覚`（hongaku，ja）为两条（跨语种用法，同译文已有先例如“心”四条）。
- **撞形豁免补记 10 条**（2026-12-28 CI 暴露未留痕，补于新写条 `source_ref`）：`tong yi`／同异（同形异义，与 `bhedābheda` 分义）、`metabolê`／变化、`jiaohua`／教化、`hongaku`／本觉（同形异语，与 `benjue` 分语）、`fenxi`／分析、`lei`／类、`jia (provisional positing)`／假、`liangzhi`／良知、`zhenxin`／真心（同形异语，与 `magokoro` 分语）、`yi (difference)`／异（以上除注明外均为同形异义）。

## 4 落盘与守恒

- **TBX**：`baseline/termbase/terms.tbx` 10,217 → **10,593**（+376），`entries=keys_unique=10593`；`sep termbase check --kind terms --idempotent` 通过；`render --kind terms` 重渲染 `zh/shu-yu-biao.md`，`render --check` up_to_date。
- **概念层**：`baseline/term-concepts.md` 追加 376 行；`sep check term-concepts --since 2026-12-01` missing 0（2026-12-28 日期概念行累计 564＝188 E2＋376 E4）。
- **`pool-l5.tsv`**：原五态 2,748 new_candidate／1,970 pool／228 person_like／164 work_like／184 registered → 终态 new_candidate 0／registered 900／person_like 744／work_like 562／pool 3,088（reject 884 与 pool 234 入 pool 并记非术语／留池理由）；合计 5,294。
- **`tasks/term-pool.json`**：L5 2,748 条 new_candidate 移出 status=new（376 published@2026-12-28、340 published@2026-12-28（登记行既存同步）、2032 rejected:E4 …），并补关 20 条 pool-l5 变体已归 registered 但池仍 queued 的候选（published@2026-12-28（登记行既存同步））；新增/变体后 new 53,166（L1 15,721／L2 8,325／L3 18,975／L4 7,619／L5 2,526），queued 0，triage 余 6 态。
- **测试与黄金**：`sep-core/tests/e4_l5.rs`（0／3,088／744／562／900／22）、`sep-core/tests/e5_pool.rs`（53,166；L5 2,526；triage 6 态、queued 0）、`tools/golden/cases/term_grade/expected.json`（53,166；A 9,888／B 31,690／C 3,263／P 8,325）同步。
- **manifest**：`tasks/manifests/2026-12-28-e4-1.json`–`e4-12.json`。

## 5 范围与边界

- 不改 `html/`、`en/`、`zh/` 译文正文；只动 TBX／概念层／池／证据／测试常数／文档。
- 判定以“宁可 pool，不可错 new”为原则；新登记均带依据与 2026-12-28 检索凭证；此为新术语登记，不是书目（书名在 E2 线）。
- E4 单元勾选完成；E 组 5／5；073 计数更新为 **124 单元／81 完成／43 剩余**（剩余 43＝A4.3 1＋G2 1＋H1 1＋I 31＋K3 1＋Z 8），任务书 rev 44、spec rev 10、tasks rev 99。
