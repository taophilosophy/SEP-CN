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

## 6. 阶段 C／D 完成（2026-12-03）

- 新增 `sep-core/src/assembly/reassemble.rs`（R 主体）、`page.rs`（B3.2 判官／建池）、`cli.rs`（`sep assemble`）；
  `sep assemble roundtrip|page` 等价 `reassemble.py`／`page_assemble.py`。
- 夹具 `state/t056-ra-fixtures`（12 件，本地不入库）：无账＋带账两口径的 R 输出与 `convert_from_parts`
  两遍 md2 逐字节相等（`cargo test assembly::reassemble`）。
- **全库 parity（Python oracle，`sec` 不计）**：
  - B3.1：Rust `1185 ok／688 fail／0 skipped`，与 Python **0 条字段差异**；耗时 6m20（Python 10m40，4 核并行）。
  - B3.2：Rust `1873 pool`，`page_bytes=236108340`、`pool_bytes=123168227`，与基线 **0 条字段差异**；耗时 1m43。
- 性能修复（顺带，T032 面；不改变 parity）：
  - `wrap_naked_envs` 逐字符调 fancy `ENV_SPAN_RE.find(rest)`（二次方）→ 仅当 `\begin{` 前缀才调（线性）；
    实测 `idealism` render 8.6s→0.18s、单件 convert 9.3s→1.1s。
  - `citations` 按键 fancy 编译（`habermas` keys 32.7s）→ `regex` 定位姓名＋词界手检＋年份窗口试配（0.3s）；
    `link_citations` 的组扫描同步改写（保持原 `(?<!\])…(?!\()` 语义）。
  - `base64` 由 `=0.22.1` 对齐到 `=0.23.1`（与 ureq 同版，`cargo deny check` bans 通过）。
- 删除：`reassemble.py`、`page_assemble.py`、`tools/tests/test_reassemble.py`；`en-roundtrip.yml` ③／③′ 切
  `sep assemble`，工作流不再出现 `python specs/053...`。
- **基线刷新**：`results/assembly-scan-all.json` 由旧「1873 ok」（B3.1 静默跳过期）替换为修复后全量实跑
  （1185 ok／688 fail，已知残差）；`results/page-scan-all.json` 逐字段不变。
- 路径口径：`--build` 的 H0 由 S16 前 `en/<slug>/index.html` 改为现行 `html/<slug>/index.html`（与 judge 一致）；
  B3.1 判官的 `notes.html` 仍按 Python 原样取 `en/<slug>/notes.html`（S16 前遗留、恒不存在），本轮为保逐字段
  parity 不改，随 B3.1 残差专项处置。
- 遗留（Tier C 留档，不修）：`gap_probe.py`／`oldpool_judge.py` 仍 import 已删的 `page_assemble.py`；
  `page_layout.py`／`article_build.py`／`assembly_pool.py`／`patch_codec.py` 按 Q1 A 留档，待 T041 退役。

## 7. 补遗（2026-12-03 同日）

- `en-roundtrip.yml` 全线 Rust：①`sep check divergence` ②`sep check fidelity --gate`
  ②′`sep check en-patches --strict` ④`sep check roundtrip-drift`；删除 `actions/setup-python`，
  工作流无任何 Python 调用。
- 对账（Python oracle；样本＝当前全库）：divergence `failures` 逐条相同（0）；fidelity 退出码 0＝0；
  en-patches 退出码 0＝0 且 `patches/checked/mismatch/admission_bad/index_bad/git_check_bad/public_candidates`
  相同；roundtrip-drift 报告去时间戳后逐字段相等（`changed=false`）。
- 调试计时桩（`SEP_T056_TIMING`）已移除；保留逐件慢日志（>5s）与每 50 件进度（stderr），与 Python 版诊断口径一致。



