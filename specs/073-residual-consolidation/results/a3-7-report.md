# 073-A3.7 历史 specs .py 冻结登记报告

> **2026-12-18 复核整改**：生成器已迁 Rust `sep audit py-manifest [--write]`（默认只读校验），`specs/073-residual-consolidation/bin/a3_7_manifest.py` 已 `git rm`；现 `git ls-files 'specs/**/*.py'` = 463 件，与 `py-history-manifest.tsv` 463 行逐行 0 差（Rust 输出与旧 Python 输出逐字节一致），无自指排除。`sep check python-zero` 白名单已移除生成器，实测 `specs_py=463`、`manifest_paths=463`、`specs_py_outside_frozen=[]`。下文为 2026-12-16 历史快照。

- 日期：2026-12-16
- 任务：073-A3.7（历史 specs .py 冻结登记；用户裁定：不迁 Rust、不进删除面）
- 状态：交付物已生成并通过复核；本会话未提交（按边界留主会话处理）。`rules/05/tools.md` 口径与 A3.6 退役不在本报告改动范围。
- 产出：
  - `specs/073-residual-consolidation/results/py-history-manifest.tsv`：463 行数据＋1 行表头，UTF-8、LF，sha256 `18d2525e835df0b5e61cb0540d3ea9f4de2bbfeb1488169e84221c500b398519`
  - `specs/073-residual-consolidation/bin/a3_7_manifest.py`：Python 3 标准库生成器，支持生成与 `--check`，重跑幂等
  - 本报告：`specs/073-residual-consolidation/results/a3-7-report.md`

## 1 清点口径与总数对账

### 1.1 实测总数

- 口径命令：`git ls-files 'specs/**/*.py'`（2026-12-16 本工作树测量，不含未跟踪文件）。
- 实测：**463 件**，全部形如 `specs/<规格>/bin/<文件>.py`，覆盖 43 个规格目录，路径无重复。
- 生成器自身 `specs/073-residual-consolidation/bin/a3_7_manifest.py` 在提交前未被跟踪，不计入上面的 463；其自指处理见 §2.6。

### 1.2 分类对账

| 类别 | 数量 | 口径 |
| ---- | ----: | ---- |
| `active-a3-6` | 13 | A3.6 点名的活跃证据脚本逐件匹配（清单见 §1.3） |
| `exempt-pdf` | 1 | `specs/035-entry-pdf/bin/entry_pdf.py`（随 PDF 链豁免） |
| `history` | 449 | 其余全部，含 058 的 177 件、021 的 46 件等 |
| **manifest 数据行合计** | **463** | 463＝13＋1＋449，0 漏登、0 多登、0 重复 |
| 生成器自身（显式排除） | 1 | 不属冻结历史件，也不在 A3.6／035 名单内；排除口径见 §2.6 |

核对式：`git ls-files 'specs/**/*.py'` 463 ＝ `active-a3-6` 13 ＋ `exempt-pdf` 1 ＋ `history` 449 ＋ 其他遗漏 0。**逐类差额 0。**

按规格分布前列：058 178（其中 history 177）、073 52（其中 history 48）、021 46、011 26、057 15、013 14、018 10、007 9。

### 1.3 A3.6 活跃 13 件（manifest 原样）

| 路径 | last_ref_date |
| ---- | ---- |
| `specs/013-person-attribution/bin/gnd_triage.py` | 2026-11-27 |
| `specs/039-md-standardization/bin/migrate_en_patches.py` | 2026-12-07 |
| `specs/044-b0b1-baseline/bin/b0_scan_all.py` | 2026-11-18 |
| `specs/058-term-full-reextraction/bin/term_collision_notes.py` | 2026-11-26 |
| `specs/059-toc-title-normalize/bin/recheck.py` | 2026-12-05 |
| `specs/060-six-axis-quality-gates/bin/nonlatin_scan.py` | 2026-12-08 |
| `specs/062-phase12-recheck/bin/phase12.py` | 2026-12-08 |
| `specs/070-full-rust-migration/bin/t013_check.py` | 2026-12-01 |
| `specs/073-residual-consolidation/bin/citations_ledger.py` | 2026-12-08 |
| `specs/073-residual-consolidation/bin/d7_check.py` | 2026-12-06 |
| `specs/073-residual-consolidation/bin/p11_reclass.py` | 2026-12-05 |
| `specs/073-residual-consolidation/bin/p11_triage.py` | 2026-12-04 |
| `specs/078-independent-security-audit/bin/audit.py` | 2026-12-08 |

### 1.4 分类疑义逐条

1. **“14 件活跃”与点名清单差 1 件**。任务书与 `tasks.md` 写“14 件”，但 A3.6 行逐一点名的可执行路径只有 13 个（4 个 073＋9 个其他规格）。实测 463 件只能分解为 13 活跃＋1 豁免＋449 历史。若把 035 豁免件并入“特殊 14 件”则自洽；若坚持活跃 14 件，则需指出第 14 个路径。本清单按点名路径实测分类，未猜补第 14 件。建议主会话在 `tasks.md`／执行记录口径中修正或注明。
2. **`specs/058-term-full-reextraction/bin/audit_fuzzy_basis.py` 与 `specs/073-residual-consolidation/bin/a1_basis_adoption.py`**：`execution-log/2026-12-16.md:79` 记两脚本仍引用已删的 `tools/term_pairing`，留 A3.6 处置；但两者不在 A3.6 点名的 13 件名单内，按本任务“除点名活跃与豁免外均为历史冻结件”的口径归入 `history`。需主会话在 A3.6 处置时明确其豁免/退役方式，避免与冻结口径冲突。
3. **`specs/013-person-attribution/bin/gnd_triage.py` 虽属活跃件，又被 `.github/SECURITY.md:30` 的 CodeQL 误报登记引用**。A3.6 退役该脚本时须同步处理该活跃文档引用（本清单仅登记，不改动）。

## 2 字段口径与实现说明

### 2.1 列定义

表头固定为：`path`、`sha256`、`spec`、`purpose`、`last_ref_date`、`category`。

- `path`：`git ls-files 'specs/**/*.py'` 输出的仓库相对路径，正斜杠，按字典序排序。
- `sha256`：对当前工作树文件按字节读取后计算（`Path.read_bytes()`），**不归一换行、不归一编码**。注意：`specs/060-six-axis-quality-gates/bin/trial.py` 工作树为 CRLF（206 处 CRLF）而其 Git blob 为 LF；manifest 按任务要求记录工作树字节哈希 `f713bbe463863f8f4ef32e08e7c0aa1be5106f358e894ab127084e5741bf747d`，在归一化为 LF 的 Linux 检出上重算该行会不同，跨平台复核需知悉此口径（见 §5）。
- `spec`：路径第二段，如 `058-term-full-reextraction`。
- `purpose`：模块 docstring 首个非空物理行；压缩连续空白为单空格；将直角引号改为弯引号（展示字段规范化，共 11 行命中）；超过 200 字符截断（实测最长 99 字符，0 行触发截断）。2 件无模块 docstring，记空字符串：`specs/005-translation-campaign/bin/gen_change_ledger.py`、`specs/011-translation-review/bin/mulu_sync.py`。
- `last_ref_date`：该路径在 Git 中最后一次变更的提交作者日期，口径等价于 `git log -1 --format=%as -- <path>`。生成器用单次 `git log --format=%as --name-only --no-renames -- specs/**/*.py` 聚合实现；已对全部 463 行与逐件 `git log -1 --format=%as -- <path>` 对拍，差异 0。全部 463 行非空，日期范围 2026-10-31 至 2026-12-14。
- `category`：`active-a3-6`（13）、`exempt-pdf`（1）、`history`（449）。

### 2.2 生成器行为

- `python specs/073-residual-consolidation/bin/a3_7_manifest.py`：读取 `git ls-files -z -- specs/**/*.py`，排除生成器自身路径，按路径排序生成 TSV；写入采用二进制 UTF-8＋固定 `\n`，无 CR、无 BOM、末尾换行。
- `python specs/073-residual-consolidation/bin/a3_7_manifest.py --check`：不写回，仅校验现有 manifest 与重算结果逐字节一致，一致退 0、不一致退 1。
- 幂等性：连续运行输出字节一致；`--check` 通过；从仓库外目录调用同样通过（仓库根由 `__file__` 解析）。
- 仅依赖 Python 3 标准库（`argparse`、`ast`、`hashlib`、`pathlib`、`re`、`subprocess`、`sys`、`warnings`），Windows／Linux 均可跑。

### 2.3 自指处理（生成器本身）

生成器路径 `specs/073-residual-consolidation/bin/a3_7_manifest.py` 位于 `specs/**/*.py` 匹配面内，但不在 A3.6 点名的 13 件内、不属 035 PDF 豁免，也不应伪造为 `history` 历史脚本；`category` 枚举亦无“生成器”值。处理方式与理由：

1. **显式排除口径**：manifest 域＝`git ls-files 'specs/**/*.py'` 减去生成器自身路径；脚本在 `list_specs_py()` 中固定剔除 `SELF_REL`。这样当前 463 行与 `git ls-files 'specs/**/*.py'` **逐行 0 差异**（生成器尚未跟踪）。
2. **提交后的稳定对账**：主会话提交生成器后，`git ls-files 'specs/**/*.py'` 为 464 行，其中 1 行是生成器自身；对账时两侧同时剔除该路径，仍为 463＝463、0 差异，口径稳定且不随提交状态改变。
3. **对 A3.8 的提示**：A3.8 的“`specs/**/*.py` ⊆ 冻结清单”须把生成器自身列入白名单或从匹配面排除（见 §5），否则会误报生成器未登记。
4. 未把生成器登记进 manifest：避免把工具当历史冻结件污染 449 计数，也不新增第 4 个 category 值。

## 3 抽样检查

以下样例同时核对 docstring、日期、类别与 SHA（SHA 另用 `sha256sum` 独立复核前 5 件，全部一致；日期另用 `git log -1 --format=%as -- <path>` 独立复核）：

| path | spec | purpose（截断展示） | last_ref_date | category | sha256 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| `specs/059-toc-title-normalize/bin/recheck.py` | 059-toc-title-normalize | specs/059 独立复算器（J6）：不复用 apply.py 的替换表，按原则谓词全量复扫。 | 2026-12-05 | active-a3-6 | `35c7b9acd5da43e4e0a916180f1601cf948993707ebeea30562636f4b9fbda50` |
| `specs/058-term-full-reextraction/bin/term_collision_notes.py` | 058-term-full-reextraction | 撞形记录机检（P1-10，2026-11-26）：把两登记册的“撞形”留痕与同译法多键组对上。 | 2026-11-26 | active-a3-6 | `5a74a7bdb55783b5bac928ec97898a0541c84564013880b13a67c275db682b98` |
| `specs/035-entry-pdf/bin/entry_pdf.py` | 035-entry-pdf | SEP Friends 版式仿排:词条中文 md -> 双栏横排 PDF(specs/035)。 | 2026-11-18 | exempt-pdf | `4f30630a038a0c248d839fea03e8f19422858fb79c5c6c1bfa355add3cf3376d` |
| `specs/073-residual-consolidation/bin/a3_1_import_map.py` | 073-residual-consolidation | 073-A3.1 测试脱钩清点：tools/tests 对 tools/*.py 的依赖面。 | 2026-12-14 | history | `c4425de2804529e0f6987a044fe531314cf0978b1e25d3816a95aa8e663542a0` |
| `specs/013-person-attribution/bin/gnd_triage.py` | 013-person-attribution | GND 候选池判定线（specs/013 两档收口，2026-11-26）。 | 2026-11-27 | active-a3-6 | `97c72aee2260159e4a19356352536b02adc705e80d137d2170107fd89ba21758` |
| `specs/005-translation-campaign/bin/gen_change_ledger.py` | 005-translation-campaign | （空：无模块 docstring） | 2026-11-06 | history | `18c8528f68c0d84eb3c661f6c00bff782eb272c0a9f3b673bd2b18b5d1c6beb8` |
| `specs/060-six-axis-quality-gates/bin/trial.py` | 060-six-axis-quality-gates | 试金石执行器（specs/060 T0 阶段；只生成清单与拦截报告，不代签 verdict）。 | 2026-12-07 | history | `f713bbe463863f8f4ef32e08e7c0aa1be5106f358e894ab127084e5741bf747d` |

全量自检结果：463 行均唯一；SHA-256 长度均 64，重算 0 不符；日期 0 空；类别计数 449／13／1；UTF-8 可解码、CR 字节 0、LF 464 行、末尾换行；manifest 内直角引号 0 处。

## 4 复核命令

在仓库根执行（Git Bash／Linux 同）：

```bash
# 1. 生成器自检（逐字节一致，退 0）
python specs/073-residual-consolidation/bin/a3_7_manifest.py --check

# 2. 行数与类别
wc -l specs/073-residual-consolidation/results/py-history-manifest.tsv   # 464 = 表头 1 + 数据 463
cut -f6 specs/073-residual-consolidation/results/py-history-manifest.tsv | tail -n +2 | sort | uniq -c

# 3. 逐行路径对账（当前，生成器尚未跟踪时 0 差异）
diff <(cut -f1 specs/073-residual-consolidation/results/py-history-manifest.tsv | tail -n +2 | sort) \
     <(git ls-files 'specs/**/*.py' | sort)

# 4. 提交生成器之后的稳定口径（两侧同时排除生成器自身，0 差异）
diff <(cut -f1 specs/073-residual-consolidation/results/py-history-manifest.tsv | tail -n +2 | sort) \
     <(git ls-files 'specs/**/*.py' | grep -vxF 'specs/073-residual-consolidation/bin/a3_7_manifest.py' | sort)

# 5. 漏登反向核对（输出为空）
comm -23 <(git ls-files 'specs/**/*.py' | grep -vxF 'specs/073-residual-consolidation/bin/a3_7_manifest.py' | sort) \
         <(cut -f1 specs/073-residual-consolidation/results/py-history-manifest.tsv | tail -n +2 | sort)

# 6. 抽样式独立复核（SHA 与日期）
sha256sum specs/059-toc-title-normalize/bin/recheck.py
git log -1 --format=%as -- specs/059-toc-title-normalize/bin/recheck.py
```

## 5 遗留项与需主会话处理的事项

1. **`rules/05/tools.md` 写入口径（待主会话）**：本会话按边界未改 `rules/05/tools.md`。建议写入：A3.7 冻结清单落点 `specs/073-residual-consolidation/results/py-history-manifest.tsv`；生成器 `specs/073-residual-consolidation/bin/a3_7_manifest.py`；历史 specs .py 不迁 Rust、不进删除面、不得再被当活跃证据引用；禁止新增 specs .py（由 A3.8 零 Python 门兜底）；分类计数 449 history／13 active-a3-6／1 exempt-pdf；sha256 取工作树字节、日期取 `git log -1 --format=%as -- <path>`；生成器自身显式排除的口径与对账命令；提交后 `git ls-files` 464 行的解释。
2. **A3.6 待办**：13 件活跃脚本尚未逐件做“迁 `sep` 子命令／改 Rust 测试／转结果快照”处置，`results/a3-6-specs-scripts.tsv` 尚未产出（属 A3.6，不在本任务范围）。现有活跃文档引用需同步处理：`rules/01-repository-structure.md:106` 的 `recheck.py` 命令、`.github/SECURITY.md:30` 的 `gnd_triage.py` CodeQL 误报登记；ADR 中引用按 A3.5 历史豁免不改写。A3.6 删/迁后重跑本生成器即可刷新清单与计数。
3. **两条 A3.6 口径外但有断链的脚本**：`specs/058-term-full-reextraction/bin/audit_fuzzy_basis.py`、`specs/073-residual-consolidation/bin/a1_basis_adoption.py` 引用已删 `tools/term_pairing`，执行日志记“留 A3.6 处置”；本清单归 `history`，请主会话指定其冻结豁免或退役方式。
4. **A3.8 防复发门衔接**：实现 `sep check python-zero` 时，`specs/**/*.py ⊆ 冻结清单` 需把生成器自身（`specs/073-residual-consolidation/bin/a3_7_manifest.py`）纳入白名单或从判据匹配面排除，否则门会自指报红；同时可读取本 manifest 的 `path` 列作为冻结集合事实源。
5. **计数文字口径**：`tasks.md`／执行记录中 A3.6“14 件”与点名 13 件差 1，建议主会话按“13 活跃＋1 PDF 豁免＝14 特殊件，另 449 历史”表述统一（本任务未改 `tasks.md`／执行记录）。
6. **跨平台 SHA 边界**：`specs/060-six-axis-quality-gates/bin/trial.py` 工作树 CRLF、blob LF；本清单按要求记录工作树字节哈希。若要求 Windows／Linux 同表复算，请主会话裁定是否改为 blob 字节口径或先归一检出换行；当前未偏离任务要求的“工作树字节、不归一”。
7. **边界确认**：本会话未执行任何 `git add/commit/push/stash/checkout/reset`，未修改 `rules/05/tools.md`、`tasks.md`、execution-log、`tools/**`、`sep-core/**`；仅新增本报告、manifest 与生成脚本三件交付物。
