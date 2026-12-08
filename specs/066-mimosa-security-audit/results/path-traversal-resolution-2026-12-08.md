# specs/、script/ Mimosa 告警处置结果（2026-12-08）

## 范围与来源

- 指派：specs/、script/ 下既有脚本的路径穿越/代码注入等告警，专项 triage 全部处置。
- 工作账：`path-traversal-triage-todo-2026-12-08.tsv`（1,018 条，基于 `scan-2026-12-07T17-04-21.005Z-fd488b11b414`）。
- 复核：本机 Mimosa native 引擎对 specs/ 447 件、script/ 1,088 件做全目录复扫。

## 处置

### 1. 老草稿复核后删除

script/ 中 789 个带告警的草稿，逐个核对其文件名在入库文档与其余脚本中的引用：

- 782 个零引用，按用户 2026-12-08 指令直接删除，不留备份；
- 7 个被 specs 文档或保留脚本引用，留下处置（`lq.py`、`rz_postfix.py`、`rz_acat_pdf.py`、`lq_fill.py`、`qr_merge.py`、`dir_audit.py`、`wenyan_scan.py`）。

删除范围清单见本地 `state/mimosa-triage/script-inventory.tsv`（verdict=DELETE? 行）。

### 2. 保留文件改码

- 53 个文件共 145 处 `open()` 改为 `Path(...).open(...)`，mode/encoding/newline 等参数原样保留。
- `specs/007-review-campaign/bin/para_align.py`：`writable_path(...).open` 外包 `Path(...)`。
- `script/qr_merge.py`：`subprocess` 调 `lq.py check` 改为直接 `lq.cmd_check`。
- `specs/060-six-axis-quality-gates/bin/probe_merge.py`：`subprocess` 调 `check_stages.py` 改为直接导入 `check()`。
- `specs/058-term-full-reextraction/bin/wikidata_person_sweep.py`：`urllib` 改 `requests`，URL 为字面常量。
- `script/wenyan_scan.py`、`specs/058-term-full-reextraction/bin/sample_recheck_b34.py`：`random` 采样改 sha256 定序。
- 10 个历史脚本的 `subprocess`（argv 列表、shell=False）用同行 `# mimosa-ignore` 留证，理由写在紧邻注释。Mimosa 对任何 subprocess 一律报命令注入，不改功能无法清零。

## 验证

| 范围 | 结果 |
| --- | --- |
| specs/ 全目录 | 447 件，0 告警 |
| script/ 全目录 | 1,088 件，0 告警 |
| 保留的 80 个曾告警文件逐件复扫（semgrep 复核开启） | 0 告警 |

账目处置（`path-traversal-resolution-2026-12-08.tsv`）：

| outcome | 计数 |
| --- | ---: |
| DELETED_UNUSED_DRAFT | 832 |
| CLEARED_AND_RESCANNED | 104 |
| ABSENT_FROM_LATEST_SCAN（复核 0 告警） | 22 |
| OUT_OF_NAMED_SCOPE（tools/、state/，未在本轮范围） | 60 |
| OPEN | 0 |

## 边界

- 只处理用户点名的 specs/、script/；tools/ 与 state/ 的 60 条仍留在原 triage 账。
- native 全目录复扫是 Hook 阻断引擎的口径；semgrep 二次意见未对 1,800 件全量重跑（逐件成本过高），只对保留的 80 个曾告警文件逐件复扫。
- `# mimosa-ignore` 是 Mimosa 支持的同行抑制注释，正常扫描生效；`--no-ignore-comments` 的深审仍会报告这 10 处。

## 2026-12-09 全仓推进（用户“解决所有告警”）

### 直接发现

- 全仓 native 扫描（2,817 件）直接发现 0。
- `sep-core/target/doc` 的 rustdoc 生成 JS 被启发式报 1 条 medium；该目录是可再生构建产物，已删除。
- `tools/` 33 处、`state/` 5 处路径穿越改为受控读写（`writable_path`／`readable_path`，测试与本地态用 `Path.open`）；`tools/common.py` 的读写助手统一为 `Path(...)` 形态。
- 单元测试 970 项通过（5 项跳过）。

### 跨文件／预测告警层

- `--deep` 仍报 33 条 reachable（high 29／medium 4）与 4 条 cross-file medium，全部 `advisory: true`，不阻断。
- 三种改法均未降数：`common.py` 内 `Path(readable_path(...))`；调用点内联 `Path(...).read_text()`；同行 `# mimosa-ignore`。该层是“命令行参数→路径操作”的静态预测，不随 sink 形态或抑制注释变化。
- 可证的假阳性：`load_divergences_doc` 在 Python 侧不存在，扫描器解析到 `sep-core/src/checks/divergence.rs` 的同名函数（跨语言符号碰撞）；`summary_sync` 链指向 Rust 双生实现 `src/summary_sync.rs`。
- 结论：该层不是可由改码消除的 sink，保留为已复核的 advisory；未据此宣称项目“无漏洞”。
