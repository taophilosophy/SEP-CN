# T056 试金石基准（B3.1／B3.2）

日期：2026-12-03。任务：`specs/053-en-template-audit/bin/reassemble.py`／`page_assemble.py` 迁 Rust。
本记录是 ADR-0039 要求的批次卡钉：试金石、基准值、作废条件。

## 1. 试金石（≥3）

| slug | 说明 | md SHA-256 | md_len |
| ---- | ---- | ---- | ---- |
| `leucippus` | 小件 | `97de1a433d1475a635cb4d6f02f735a05ec9d610dc33be51a8b0e2d8752c57a0` | 10988 |
| `david` | 中件 | `8150a9c114df9386f8c9f64d2942937a3d1c4bedd7bc220f3f4920b005451101` | 13176 |
| `evolution` | 中件 | `c17d710c6cfd2a045a169395a140edea22d1e36363195ec00d8fbba1045f9a36` | 19016 |
| `incommensurability` | 补丁件（P-001） | `27effd8a11cbb773e4d8f6598d3ba04fbd586d97a3e904add410e83b6e20b6fc` | 101840 |

B3.1 判据：`C(R(md)) == md` 逐字节（md 含末尾换行：脚本读取后 `rstrip("\n")`）。
B3.2 判据：`judge` 状态逐字段（slug／status／page_len／n_patches／pool_bytes）。

## 2. Python 基准输出

- B3.1（4 件）：`4 ok / 0 fail / 0 skipped`；负向 `--selftest` 绿。
- B3.2（4 件 judge）：`rule 0 / pool 4 / gap 0 / stale 0`；页 208000 B、池 80265 B（38.59%）。
  - 逐件 `n_patches`：`leucippus` 29、`david` 47、`evolution` 52、`incommensurability` 86。

## 3. 迁移前缺陷（已修）

`reassemble.py` 仍用 S16 迁移前的 `en/<slug>/index.html` 与 `yuanwen/<zh_doc>`；`page_assemble.py` 已在
71932cb41 改到 `html/` 与 `baseline.entries[*].yuanwen.md`。因此 B3.1 在 CI 中全部 `no en package`
静默跳过（基线 `results/assembly-scan-all.json` 仍是旧目录时代的 1873 ok）。本次先修路径，再以修复后
输出为 parity 目标。

## 4. 分阶段与作废条件

1. 阶段 A（已完成）：`strutil`／`difflib`（SequenceMatcher 等价）／`page_layout`／`patch_codec`／`assembly_pool`。
2. 阶段 B（已完成）：`article_build`＋`article_ledger` 的表块扫描／嵌套暂存；4 件试金石正文装配与 Python 逐字节相等。
3. 阶段 C：`reassemble`（R(md) 主体与 B3.1 判官）。
4. 阶段 D：`page_assemble` CLI、工作流切换、删两脚本与依赖模块。

作废条件：上述任一 Python 文件或 `baseline/en-template/*`、`baseline/entries.json`、`en/**.md` 在迁移期
有语义变更；出现即重跑本基准并更新哈希。

## 5. 路径修复后的全库现状（2026-12-03）

`reassemble.py --all` 实跑：`1873` 件，不动点 `1185`／失败 `688`／跳过 `0`。
失败首差集中在相关条目／文献区，指示 `baseline/en-template/article-ledger.json` 与当前 `en/**.md`
存在漂移（旧基线 `1873 ok` 产生于 S16 之前且此后 B3.1 一直静默跳过）。工作流切换 Rust 前须先由
本地会话按现行流程重生正文账并复核；本记录不擅自改基线。

