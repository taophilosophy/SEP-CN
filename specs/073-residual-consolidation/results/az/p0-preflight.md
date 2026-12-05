# I0 前置核验（P0）证据

- 日期：2026-12-05
- 状态：完成；I1–I27 可开工。
- 依据：`073-A0` 已签（用户 2026-12-05 签“可开工”并批准写库）；证据 `results/handoff-gate-074.md`。

## 1 基准钉（重钉并与 A0 比对）

| 项 | I0 实测 | A0 值 | 一致性 |
| ---- | ---- | ---- | ---- |
| HEAD | `d27f198abc592ff5b08612160d69e43a69e0353b` | 签注时 `24df55652` | 差异＝A0 签注提交（文档），代码／数据未变 |
| `terms.tbx` SHA-256 | `88e1138b6cee75b46d0fc6f857864e504312ae3da253284aaa3b507467fef8cf` | 同 | 一致 |
| `persons.tbx` SHA-256 | `7499449621d2f3a28c1323e9dede8ed680f81dd9f7066d230f63895ac76074bd` | 同 | 一致 |
| `term-pool.json` SHA-256 | `0fa2aac03e0a20aebfe24703acd4a9ff1b5812d164b74f9a2e659abf5e589007` | 同 | 一致 |
| `en/` 树对象 | `4d0c6ae8c0422bcde2345aa971c1de2870599589` | 同 | 一致 |
| `html/` 树对象 | `630a1a9508e73e867585e0676492227f93b9bfbb` | 同 | 一致 |
| `rustc -V` | `rustc 1.100.1 (20ddd0171 2026-11-25)` | 同 | 一致 |

结论：TBX／人名库／池／en／html／rustc 与 A0 完全一致；HEAD 仅前进到签注提交，无数据漂移。

## 2 样本：`japanese-aesthetics`（主文＋6 个 supplement）

抽取命令（只读临时缓存，未写主树）：

```bash
./sep-core/target/release/sep.exe termbase harvest --refresh \
  --docs j/japanese-aesthetics.md \
  --docs j/japanese-aesthetics.ginkakuji-kinkakuji.md \
  --docs j/japanese-aesthetics.ginkakuji.md \
  --docs j/japanese-aesthetics.late-spring.md \
  --docs j/japanese-aesthetics.ryoanji.md \
  --docs j/japanese-aesthetics.splashed-ink.md \
  --docs j/japanese-aesthetics.tokyo-story.md \
  --cache <tmp>/cache --pool <tmp>/pool.json --json
```

结果：

```text
files_processed=7  supplement_files=6  cache_written=7  pool_written=null
```

- 6 个点号件均被识别为 supplement；抽取源为原子全量，符合 A5.7。
- 缓存键：`j.japanese-aesthetics[.<base>].json`；临时目录不入库。

## 3 三源对账（候选 ↔ TBX ↔ 池）

脚本：`bin/i0_preflight.py`；产物 `results/az/i0-sample-three-source.tsv`。

```text
cache_keys=2347
registered=70
pool_unjudged=165
pool_rejected=5
new=2107
from_supplement_only=9
from_supplement_any=9
```

- 四态合计 2,347：registered 70／pool_unjudged 165／pool_rejected 5／new 2,107。
- 9 个候选只出现在 supplement 文件；`from_supplement` 可分离。
- 高频前 10：wabi／iki／sabi／splashed ink／tea ceremony／dry landscape／yūgen／splashed ink landscape／golden pavilion／wabicha。
- 说明：2,107 new 中绝大多数低于入池阈值或为长尾；本步只做样本对账，不做裁定。

## 4 一条概念行（临时树，测试行不入库）

临时树：`<tmp>/tree`（复制 `zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`、`baseline/term-concepts.md`）。

- 正例：追加 `i0-preflight-sample` 登记行（日期 2026-12-05）＋概念行（定义“一种用于 I0 前置核验的测试术语，属预检样本”；学科域取受控表 `科学、逻辑与数学.逻辑学与逻辑哲学`）。
  `sep check term-concepts --strict --since 2026-12-05 --root <tmp>` → **exit 0，missing_count=0**。
- 反例：删去概念行 → **exit 1，missing 仅 `i0-preflight-sample`**。
- 该测试行只存在于临时树，主树 TBX／概念层未写。

## 5 四跑（主树，只读）

| 命令 | 结果 |
| ---- | ---- |
| `sep check terms` | exit 0；registry_rows 9,243／person_rows 4,978；hard 0；dangling 0；132 条原文缺项提醒 |
| `sep check term-concepts --strict` | exit 0；missing_count 0 |
| `sep termbase relations --all` | exit 0；docs 1,889；collisions 27／aliases 511／polysemy 52；anonymous 320,489；cache_hits 1,889 |
| `sep termbase coverage` | exit 0；docs_checked 14；registry_rows 14,221；gaps 677（报告项） |
| `sep check terms --docs zh/j/japanese-aesthetics.md` | exit 0；misses 0／ripples 0 |

## 6 写队列与批准

- 本轮未写 `baseline/termbase/*.tbx`、`tasks/term-pool.json`、`zh/` 正文；临时缓存与临时树均在 `%TEMP%`。
- 无活动写锁；I 组写库批次已获用户批准（2026-12-05），写库仍须单线程、按波 manifest、按批提交。
- 当前工作树只有本 I0 证据与脚本未提交（随后提交）。

## 7 结论

A0 七条全绿且基准无漂移；样本含 6 个 supplement 的抽取、三源对账、1 条概念行正反例、四跑全部可跑。**I0 通过，I1–I27 可开工**；27 波按 `i-az-sweep.md` 顺序执行，波次 1（`c`）与其余波可由执行方并行准备，但写库单线程。
