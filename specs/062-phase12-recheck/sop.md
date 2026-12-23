# SOP：阶段 1.1（目录四方互转）与阶段 1.2（HTML 重抓·基线·补丁复核）

两类阶段的固定作业。命令可照抄复跑；退出码 0 为全绿。

> **2026-12-17 073-A3.6 迁移注记**：阶段 1.1／1.2 已全线切 Rust `sep`；下文出现的 `phase11.py`／`phase12.py` 及 `bin/*.py` 作为历史脚本名保留在流程说明中，不再作可执行命令（036/A3.7 冻结清单）。

> 九步与 stages 子节的映射见 specs/063 §1.6。

## 阶段 1.1 — 目录抓取与四方互转

**对象**：上游 `contents.html`（钉存）、`baseline/catalog.json`（含 `bundle` 包内清单）、`yuanwen/SUMMARY-en.md`、`SUMMARY.md`、`mu-lu-s.md` 及支撑账（`catalog-skeleton.json`、`catalog-residual.json`、`mulu-map.json`）。

> ADR-0112：词条为原子单位，1.1 的条目面不只目录行，还含包内次级页（supplement／appendix／figdesc／proofs）清单。

**一键**：

```bash
# 联网抓目录 + 全链复核（Rust，原 phase11.py 已冻结）
sep fetch catalog && sep catalog summary-report && sep fetch drift --latest \
  && sep catalog rebuild && sep check catalog-network --gate \
  && sep check gen-en-summary --check && sep check mulu && sep catalog snapshot
# 不联网，用最新钉存重放
sep catalog summary-report && sep fetch drift --latest \
  && sep catalog rebuild && sep check catalog-network --gate \
  && sep check gen-en-summary --check && sep check mulu && sep catalog snapshot
```

内部顺序固定：

1. `sep fetch catalog`：落 `en/_catalog/<ts>-contents.html`，重建 `baseline/catalog.json`（含各条目的 `bundle`：包内文件名与 sha256），输出 added／removed／renamed／alias_changed／bundle_changed。
2. `sep catalog summary-report`：裁决表（add／remove／mapped）。
3. `sep fetch drift --latest`：四方差集（10 项＋挂起集）＋“目录条目 ↔ bundle ↔ 盘面”三向差集（次级页增删在此可见）。
4. `sep catalog rebuild`：目录域 B3.2 装配 sha 全等。
5. `sep check catalog-network --gate`：G1–G5 五向重放。
6. `sep check gen-en-summary --check`：英文 TOC 镜像最新。
7. `sep check mulu`：mu-lu-s 六项（空节硬拦）。
8. `sep catalog snapshot`：官方快照三处一致。

**通过判据**：四差集为空（或逐条解释并建账）；G1–G5 全绿；装配 sha 全等；mulu 0 硬错；`bundle_changed` 逐条有出口（上游增删／本地残件／账外补登）。**漂移处置**：ADD／REMOVE／RENAME 走 `summary_sync` → 人工裁定 → `apply-*` → 重建池 → 复跑 G1–G5；次级页增删按 ADR-0112 决策 5 处理，不改词条号。

**证据**：`results/phase11-run.json`、`results/phase11-drift.{json,md}`。

## 阶段 1.2 — HTML 重抓、基线更新、补丁复核、进度报告

**一键**：

```bash
sep phase12 --fetch --config A
sep phase12 --no-fetch          # 只复核出报告
# 可选：--no-convert / --limit N / --only slug... / --rebuild-b3
# 原命令 python specs/062-phase12-recheck/bin/phase12.py 已随 073-A3.6 迁 Rust
```

流程：

1. **抓取前快照**：`baseline/entries.json` 复制到 `results/entries-before.json`。
2. **全量重抓**：`tools/fetch_all.py --config A`（16 路）。抓取清单＝`index` 直链 ∪ `notes` 引用 ∪ 包内既有文件 ∪ 闭包补抓（ADR-0112 决策 4），chain 挂接的次级页不得漏；补抓件同步回登 `files[]`。上游未变件走 `unchanged`：不写盘、不动钉账（ADR-0045），仍执行转换；有未搬运分歧且上游已变时自动拒抓。
3. **差集**：按 `slug → {path: sha256}` 比较前后，输出 changed／added／removed。
   * `bin/en_delta.py`：把磁盘变化按**可见文本**判为 `new`／`layout`（逐字等值，仅换行、标签属性、注释、模板重排）／`tokens`（词元多重集等值）／`text`（实质改动）。
   * `bin/entry_meta_delta.py`：比较 `title`／`authors`／`pubinfo`／`archive_edition`，`substantive_revision` 变更是上游修订的硬信号。
   * 处置：`layout` 不建账（钉前移照常）；`text` 出清单走 `compare.py` → 置空待译（ADR-0050/0068）；`new` 走建账；`tokens` 人工核。
4. **补丁复核**（三判定）：
   * 有效＝命中数等于 `expect`（补丁仍必要且可用）；
   * 已修复＝命中 0 且 replace 已存在（上游已修，补丁可退役，走 ADR-0085 升档流程第 3、4 步）；
   * 失配＝其余（上游漂移或补丁失效，转换层硬失败，须人工裁定）。
   一致性由 `check_en_patches --strict` 的 INDEX／C2 准入／`git apply --check` 三面承载。
   * 补丁按头部 `file` 限定作用文件（index.html／notes.html／supplement）；转换器与 `en_integrity` 都按文件取补丁。
5. **I2 转换保真**：`check_yuanwen_fidelity --gate`（md ≡ convert(H1)）。ADR-0112 决策 6 生效后，判据面含点号文件，映射为 `html/<slug>/<base>.html ↔ en/<letter>/<slug>.<base>.md`。
6. **B 族账本刷新**（`--rebuild-b3`；en/ 有实质变化时必做，否则 B3.2 把陈旧账报成 gap）：
   `page_layout.py`（版权年／site_year／era）→ `article_ledger.py --slugs <变更清单> [--drop <陈旧 slug>]`（rel_items／hids）→ `reassemble.py --all --out results/assembly-scan-all.json`（B3.1）→ `page_assemble.py --all --build`（池重建）→ `page_assemble.py --all`（终判）。
   全库重跑结构账极慢（1873 件约数小时），日常只刷 `--slugs` 变更集并合并。
7. **进度**：钉账词条、资产分类、yuanwen 文件数、B3.1／B3.2 基线计数（读现成 JSON）。

**通过判据**：补丁 `mismatch=0`、`admission_bad=0`、`index_bad=0`；I2 issue 0。差集非空不自动判失败——逐条给出出口（建账、补丁、勘误、例外）。

**失败处理**：抓取失败逐件登记（禁静默跳过）；补丁失配先回 `en/` 核对上游仍是原文，再决定退役／改写／登记例外。

**证据**：`results/phase12-run.json`、`results/phase12-report.md`、`results/entries-before.json`。

## 与既有线的分工

* 目录域判据归 specs/054（G1–G5），正文域归 specs/053（B3.1／B3.2）；本 SOP 只做编排与报告，不新立判据。
* 上游漂移转译任务：本 SOP 只出清单与建议，建账走 specs/001 `compare.py`。主件未变、仅次级页变时，`compare` 以 `supplement-changed` 出清单（ADR-0112 决策 7）；只由归属包建账，shared 的引用包不重复建账。
* 抓取节律：ADR-0069 已废除强制间隔；用户 2026-11-25 再次确认不限速。重试退避、逐请求留痕、禁静默跳过三条不变。

## 频次与收口

* 阶段 1.1：目录变动或每周一次；阶段 1.2：月一次或上游批量修订后。
* 收口：两报告入库、`check_all` 全绿（除他人在途红项并注明归因）、提交即推。
