# A0.0 存量 Python 替换差异复核报告（2026-12-11）

> **历史快照（2026-12-11 执行）**：本报告数字为当时状态，不得再作当前证据。当前台账见 `specs/070-full-rust-migration/results/tool-inventory.json`（2026-12-15 A0.0b 刷新：盘上 131 件、已删 66 条）；4 件真实缺口已由 rev 14 清零、门禁已 27/27、golden 已 53/53。活跃文档死引用见 `results/a0-0b-deadrefs.tsv`。

- 任务：073-A0.0（A 组第一项、对件删除前置）。以**当前工作树 Python** 为 oracle，逐件重跑差异与 parity，禁抽样、禁引用旧报告；确认完全替代的当场 `git rm`。
- 结果：**完成审计与首轮删除**。`tools/*.py` 195→175（20 件 `git rm`）；缓删 1 件（`check_summary.py`，Rust 缺 `--sync-headers`）；发现并修复 2 组 Rust 老化（转换器 12-10/12-11 三项改动、format-closure 12-11 判据、catalog-network G2 口径）；发现 4 件真实 Rust 缺口（`logic_audit`／`punct_audit`／`register_audit`／`check_terms`），均有测试消费者，登记待修。
- 证据：`results/a0-0-inventory.tsv`、`a0-0-postport.tsv`、`a0-0-consumers.tsv`、`a0-0-python-rust-diff.tsv`、`a0-0-fc-parity.json`；本文。

## 1 清单口径

```text
git ls-files 'tools/*.py'              195（2026-12-11 开工）→ 175（本轮删除 20 件后）
  ├ 非测试 112：ported 92（在树）＋2（此前已删 check_tbx_quality／term_tbx）
  │              partial 5、missing 4（术语在线四件）、retire 13
  ├ golden 2（run_golden.py／fixtures/fake_tool.py）
  └ tests 81
台账外 4：check_citation_overlap.py、check_term_anchor.py（新增门，Rust 已承接）、
           tests/contained_io.py、tests/test_check_summary_counts.py
```

- 三分类：已替换未删 92＋台账外 2；无替换件 81＋术语在线 4；退役豁免 13；部分替换 5。
- 移植后改动（以批次 parity 日期为界）：已替换未删 35／92 件有改动；部分替换 3／5；退役 4／13；无替换件 29／85。变更主因：12-08 起 Mimosa 安全写路径加固（非语义）、12-10/12-11 转换器功能性改动、目录同步与门禁修正。

## 2 逐件处置（三选一）

### 2.1 已确认为完全替代并删除（20 件）

| 件 | 当前 parity 证据 |
| ---- | ---- |
| `build_term_pair_index.py` | `sep registry pair-index`：records 167,947／by_key 22,365／en 171,337／cn 124,796＋标准库 3,911，四部与 Python **深度全等** |
| `campaign.py` | `sep campaign status`：27 批／1,875／done 11／pct 0.6 一致（T068 19 步基线） |
| `check_all.py` | 27 门键集合与 `sep check --list-gates` 逐键相等；`test_check_all.py` 已迁 Rust 源（4/4 绿） |
| `check_catalog_network.py` | 五门与 Python 同；G2 口径差已修（Rust 改 `gen_en_summary --check`） |
| `check_mulu_s.py` | `sep check mulu`：broken／not_in_summary／title_diff／duplicates／empty／hard 全 0 |
| `check_render_artifacts.py` | 双端 pages 0／artifacts 0（当前无 dist） |
| `drift_scan.py` | `--limit 3` 双端 total 3／unchanged 2／changed 1（2026-12-11 联网） |
| `fetch_catalog.py` | golden `fetch_catalog_parse` 通过；`--snapshot-only` 由 `sep fetch catalog` 承接 |
| `journal_migrate.py` | dry-run 双端 tasks 1,875／events 3,751／done 11／synthetic 1,875 |
| `journal_view.py` | total 1,875／core_done 11／mandatory 11／saturate 0；node_count 16 项一致 |
| `replay_state.py` | done-not-evented 11／no-journal-evidence 1,864，类计数一致 |
| `roundtrip_drift.py` | 同 fresh／baseline 产物，JSON **逐字段全等**（changed false 等） |
| `spec_index.py` | 双端 `--check` 均 exit 1（同一不一致） |
| `standards_table.py` | 双端 `--check` exit 0（matches true／cited 90） |
| `summary_sync.py` | report：add 0／remove 0／mapped 1,875／verdict 路径一致 |
| `sync_official_snapshot.py` | 双端 changed false／written false |
| `term_coverage.py` | **Python 根级路径失效扫 0 件（无效 oracle）**；Rust 有效：14 词条／15,007 登记行／698 缺口。按“Python 改动无效”处置 |
| `term_relations.py` | 双端报告 416,142 字节**逐字节相等**（sha256 `c6f43b68…`） |
| `check_citation_overlap.py` | q_layer 75／hits 0／details 0 同；TBX 计数口径差（items 29,932 vs entries 14,966）登记 |
| `check_term_anchor.py` | total 10,030／zero_hit 76／threshold 2.0／ok true 同；rate 精度与字段名差异登记 |

- 消费者：20 件均无 Python 测试导入；无 CI 调用；文档命令已同步（`rules/01`、`rules/03`、`rules/06`、`rules/README`、`rules/05/ci-workflows`、`AGENTS.md`、`contracts/cli.md`、`rules/05/tools.md`）。
- `test_check_all.py` 按“迁一件、验一件、删一件”迁到 `sep check --list-gates --json`（skipUnless 二进制），4/4 绿。

### 2.2 缓删（1 件）

| 件 | 原因 | 复评条件 |
| ---- | ---- | ---- |
| `check_summary.py` | Rust `sep check summary` 无 `--sync-headers`（H1 同步写回）；`rules/01`、`rules/README` 的改标题工作流依赖 | Rust 补 `--sync-headers`，或该工作流退役后删除 |

### 2.3 Rust 跟随修正（已修，删除仍待测试迁移）

| 件 | 发现的差异 | 处置与证据 |
| ---- | ---- | ---- |
| `yuanwen.py`／`parser.py`／`extract_text.py`／`check_yuanwen_fidelity.py` | 12-10／12-11 Python 三项功能性改动未镜像：① 平衡匹配嵌套 `\(…\)`（prooftree 内层公式）；② `\Axiom$…$`→`\AxiomC{\(…\)}` 规范化；③ local.js `macros` 解析与递归展开（含 `re.I`） | 已移植 `sep-core/src/yuanwen/macros.rs` 并接入跨块／行内／环境还原；`cargo test` 469 全绿；单件 `zhu-xi --normalize` 与 `en/` **逐字节全等**；`abduction` 同 |
| `check_format_closure.py` | 12-11 判据重写未镜像（只判已知实体缺分号、奇数反斜杠才算转义、围栏重置空行） | 已移植；全库 `en/` 2,424 件双端 issues **0／0**，`results/a0-0-fc-parity.json` |

- 转换器全库口径：`sep convert check-all --normalize` 主件 917／1,875、补充件 448／546 逐字节全等；其余差异集中在 12-08／12-11 由 Python 重生成、**未过归一**的件（`en/` 树为“12-07 全量归一＋12-11 Python 回写”混合态），以及 Rust 按 `rules/01` 对内层方括号做的 `\[`／`\]` 转义（Python 缺失，属 Python 侧不合规）。结论：Rust 功能缺口已补；**不得以当前混合态 en/ 作逐字节全等判据**；对件删除仍受 A3.1（`test_yuanwen`／`test_common` 消费者）与全量归一决策约束。
- 转换器自身验证：`macros.rs` 单测 4 例（宏字面量解析、参数／递归展开、平衡跨度、prooftree 规范化）；`cargo test --lib` 469 passed。

### 2.4 真实缺口（未修，登记；均有测试消费者）

| 件 | 当前证据（golden 以当前 Python 重录后） | 状态 |
| ---- | ---- | ---- |
| `logic_audit.py` | Rust candidates 42 vs Python 54；samples 偏移（`en` 字段不同） | 待修 |
| `punct_audit.py` | P-13 13 vs 17；issues 15 vs 19 | 待修 |
| `register_audit.py` | issues 6 vs 10；samples 偏移 | 待修 |
| `check_terms.py` | dangling 0 vs 15（`$.dangling` 长度差）；warnings 143 vs 132 | 待修（I 组门禁走 Rust，不阻塞 I） |

- 上述四件同时有 12-08／12-09 安全写路径改动（非语义）；缺口非安全改动所致，属迁移未完备。

### 2.5 非语义 Python 改动（登记，不触发 Rust 改动）

约 30 件在 parity 后仅做写路径加固（`writable_path`／`contained_path`／Path 化／Mimosa 告警收口）：`axis_lib`、`campaign`、`check_images`、`check_summary`、`check_tables_images`、`check_terms`、`common`、`compare`、`divergence`、`en_source_audit`、`fetch`、`fetch_entry`、`gen_en_summary`、`grammar_audit`、`journal_migrate`、`logic_audit`、`measure_audit`、`mech_audit`、`progress`、`punct_audit`、`register_audit`、`registry_azsort`、`spec_index`、`standards_table`、`summary_sync`、`term_flow`、`term_grade`、`term_harvest`、`term_prescreen`、`check_layout`。Rust 侧路径钳制（`under`／`contained_path`）已存在；合法写路径行为不变。

### 2.6 部分替换（5 件）

| 件 | 处置 |
| ---- | ---- |
| `fetch.py` | 函数库（无 CLI），能力由 `http.rs`／`fetch.rs` 承接；`test_security_hardening` 消费，随 A3.1 |
| `fetch_all.py` | `sep fetch --all` dry-run／resume 全等（A2.2）；golden `fetch_all_dryrun` 通过；无测试直连，但被 `fetch_entry` 等链式使用，随 A3.1 |
| `task_ops.py` | A2.5 三项残项＋错误码 1-2-3 已收口；测试消费，随 A3.1 |
| `term_harvest.py` | A2.7 全库 2,420／2,420 深度全等；测试消费，随 A3.1 |
| `check_all.py` | 已由 Rust 承接并删除（见 §2.1） |

## 3 消费者核查

- Python 测试传递闭包：77 个 `tools/*` 模块被 81 个测试文件直接或间接导入；本批删除的 20 件均不在闭包内。
- CI：`.github/workflows/*.yml` 无 `python tools/` 调用；Python 面仅 `unittest` 门（A3.4 移除）与 PDF 链（ADR-0107 §5 豁免）。
- 被留 Python 工具对 20 件的引用均为文档字符串／报告文案（非 import、非 subprocess），已随文档改写为 Rust 命令。
- 文档命令已同步：`AGENTS.md`、`rules/01`、`rules/03`、`rules/06`、`rules/README`、`rules/05/ci-workflows`、`rules/05/tools.md`、`specs/001-sep-sync-pipeline/contracts/cli.md`；ADR 历史记录不改写。

## 4 复核命令（可复算）

```sh
python specs/073-residual-consolidation/bin/a0_0_inventory.py      # 清单＋变更史＋消费者
python specs/073-residual-consolidation/bin/a0_0_report.py          # 处置 TSV（本文件同批）
python specs/073-residual-consolidation/bin/a0_0_fc_parity.py      # format-closure 全库
sep convert check-all --normalize --json                            # 转换器归一全库
sep check catalog-network --gate --json                             # G1–G5
sep registry pair-index --out <tmp> --std-out <tmp>                 # 索引四部
python tools/term_relations.py --out <tmp>                          # 与 sep termbase relations 对拍
python tools/golden/run_golden.py --record <case>                   # 6 例陈旧 golden 重录
sep golden --all --json
sep check --all --json
cargo test --locked／clippy／deny／fmt
```

- 重录的 6 例：`catalog_drift`、`check_catalog`、`check_pairs`、`fetch_audit`、`check_math_zh_en`、`check_terms`（当前 Python oracle；`check_terms` 重录后仍红，已登记缺口）。
- 未引用移植期旧 parity 报告作当前证据；每件均有本轮命令或当前文件 SHA 对移植基线 SHA 的对照（`a0-0-inventory.tsv` 的 `changed_since_parity`）。
- 终验（2026-12-11）：`sep check --all` 27 门 **26 绿**（唯一红 `unittest` 的 `test_terms_parity`，即上述 check_terms 缺口）；`sep golden --all` 31 例 **27 绿 4 红**（四件缺口）；`cargo test --locked --lib` 469 passed；`clippy -D warnings -D unsafe_code` 0；`fmt --check` 0；`cargo deny check` ok（MPL-2.0 未匹配额度为提示）。

## 5 未做与下一步

- `check_summary.py` 缓删；Rust 需补 `--sync-headers` 或退役该工作流。
- 四件真实缺口待修（logic／punct／register audit、check_terms）；修复后按 rev 3 立即删除。
- 转换器对件删除待 A3.1（测试迁移）＋全量归一决策；本轮只补 Rust 功能，不写 `en/`。
- A2.2／A2.3／A2.4 的 Python 对件（fetch/fetch_all、yuanwen 四件、aux 九件）仍有测试消费者，删除随 A3.1；其 parity 状态维持报告结论。
- 未改 `tool-inventory.json`（070 历史账）；删除台账以 `a0-0-python-rust-diff.tsv` 与本报告为准，A3.0 伞任务统一回写。
