# 工具目录

本目录是唯一入库的脚本目录，分两部分：**同步管线包** （specs/001 产物）与 **目录治理工具**。约定：Python 3 仅标准库；文件 UTF-8 无 BOM、LF；失败显式化、禁止静默跳过；退出码约定见各工具 docstring。使用与提交约定见 `rules/05/tools.md`。

## 同步管线包（specs/001-sep-sync-pipeline）

| 模块 | 职责 |
| ---- | ---- |
| `common.py` | 公共件：路径解析、JSON 读写校验、时间戳 |
| `fetch.py` | **已删（2026-12-16 A3.1）**：抓取传输层迁 Rust `http.rs`／`fetch.rs`（退避重试、逐请求留痕、失败显式化；请求间隔规则已于 2026-11-18 废除，ADR-0069）；`net_guard.py` 同批迁 `sep check net-guard` |
| `fetch_catalog.py` | **已删（2026-12-11 A0.0）**：全目录抓取（contents.html）与结构解析迁 `sep fetch catalog` |
| `fetch_entry.py` | **已删（2026-12-16 A3.1）**：单词条包抓取迁 `sep fetch entry`（正文、脚注、补充材料、图片、pubinfo） |
| `extract_text.py` / `parser.py` | 原始 HTML → 提取文本（含数学与上下标实体解码）；`extract_text.py` 已删（2026-12-16 A3.1），迁 `sep convert extract` |
| `yuanwen.py` | `yuanwen/` 英文原文对照文本管理 |
| `baseline_audit.py` | **已删（2026-12-15 A3.1）**：基线审计迁 `sep audit baseline`（对 `baseline/entries.json` 复算 SHA-256；依赖本地 `en/`，不进 CI） |
| `task_ops.py` | **已删（2026-12-15 A3.1）**：文档任务状态机迁 `sep task`（show / create / advance / clear / block / reopen 等；契约见 `specs/001-sep-sync-pipeline/contracts/cli.md`） |
| `sync_guard.py` | **已删（2026-12-16 A3.1）**：双机同步护栏迁 `sep sync pull|status`（ADR-0028；patch-identical 放行、其余判弃即事故；`status` 积压自查） |
| `tests/` | unittest 单元测试 + 金样本 fixtures（CI 门禁项） |

## 目录治理工具（CI 门禁项）

| 工具 | 职责 |
| ---- | ---- |
| `check_style.py` | **已删（2026-12-15 A3.1）**：体例检查迁 `sep check style`（curly-quotes、quote-spacing、bold-spacing、cjk-spacing、no-html、no-text-fence、no-asciiart、italic-cjk；`--connector-scan` 连接号形态告警） |
| `check_summary.py` | **已删（2026-12-15 A3.1）**：SUMMARY 结构审计与 H1 一致性迁 `sep check summary`（含 `--sync-headers`） |
| `check_mulu_s.py` | **已删（2026-12-11 A0.0）**：分类目录 ↔ SUMMARY 对应性检测迁 `sep check mulu`；坏链/路径错/标题不一致为硬错误（退出码 1），覆盖缺口与重复收录仅报告 |
| `check_terms.py` | **已删（2026-12-15 A3.1）**：术语一致性检查迁 `sep check terms`（登记册自洽硬错误、缺原文提醒、首现悬空、配对告警、`--docs` 核销、`--ledger`／`--check-ledger`） |
| `check_junk.py` | **已删（2026-12-14 A3.1）**：垃圾/产物入库门禁迁 `sep check junk`（ADR-0003 + ADR-0027）：扫描 git 跟踪清单，缓存、构建产物、系统杂物命中即退出码 1（`en/`、`html/` 已入库，不再判违规） |
| `clean.py` | **已删（2026-12-14 A3.1）**：本地垃圾清理迁 `sep clean`（默认／`--check` 只读列出目标；`--check --strict` 仅保护件缺失/越界退 1；`--go` 删除未跟踪缓存与临时文件） |
| `gen_en_summary.py` | **已删（2026-12-14 A3.1）**：生成英文空间目录 `en/SUMMARY-en.md`（ADR-0056）迁 `sep check gen-en-summary`（从 `zh/SUMMARY.md` 派生英文标题与相对路径，母词条占位行按 ADR-0057 §6 输出无链接分组行；`--check` 只校验不写回，`--no-groups` 为回退形态） |
| `progress.py` | **已删（2026-12-16 A3.1）**：从 SUMMARY/baseline/tasks 生成 `PROGRESS.md` 迁 `sep progress`（自动生成，不手改） |

## 快速命令

```sh
sep check style a/某词条.md                 # 译文体例预检
sep check summary                          # 目录结构审计（门禁）
sep check mulu                             # 分类目录对应性（门禁）
sep audit baseline [slug...]                # 基线完整性（需本地 en/ 原始物）
sep check junk                             # 垃圾/产物入库门禁
sep check terms                            # 术语一致性门禁（登记册自洽／首现／配对）
sep clean                                  # 本地垃圾只读清单（--check --strict 门禁档；--go 实删）
sep progress                                # 重新生成 PROGRESS.md
sep task show <slug>                        # 查任务状态
sep check --list-gates                     # 全部门禁清单（唯一事实源）
bunx markdownlint-cli2                       # lint（配置见 .markdownlint-cli2.jsonc；ADR-0014 只用 bunx）
```

## 约定

* 一工具一职责；新工具入库须在本 README 登记（规则见 `rules/06-governance.md`）。
* 工具全量清单与逐项职责以 `rules/05/tools.md` 为准；本文件只列常驻入口，避免两处清单漂移。
* 一次性脚本、临时日志放 `script/`（gitignore 草稿区），沉淀为正式工具时迁入本目录并补登记。
* 管线行为变更须同步 `rules/05/tools.md` 与 `specs/001-sep-sync-pipeline/contracts/cli.md`。
* 门禁项随 `.github/workflows/checks.yml` 在 push 时自动运行；`sep audit baseline` 因依赖本地原始物仅在本地执行。
