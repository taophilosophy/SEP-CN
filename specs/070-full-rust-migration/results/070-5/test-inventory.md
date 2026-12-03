# 070-5 T040 测试与黄金案例盘点（2026-12-01）

- 来源：`tools/tests/test_*.py` 81 件（另 `__init__.py` 1 件）；`tools/golden/cases/*/meta.json` 31 件；`results/tool-inventory.json`
- 用途：确定 T040 的可迁移面与 T041 的退役批次；不改变任何测试或工具

## 1 Python 测试分布

| 处置 | 件数 |
| ---- | ----: |
| keep（待移植） | 47 |
| keep（部分移植） | 8 |
| candidate（Rust 覆盖后可退） | 25 |
| retire（随 Python 退役） | 1 |

## 2 逐文件盘点

| 测试 | 目标模块 | 现状 | 处置 |
| ---- | ---- | ---- | ---- |
| `test_adr0063.py` | en_patch_lib | missing | keep（待移植） |
| `test_axis_gap_cases.py` | axis_lib、cite_audit、grammar_audit、logic_audit、measure_audit、punct_audit、register_audit | partial/ported/ported/ported/ported/ported/ported | keep（部分移植） |
| `test_biblio_audit.py` | biblio_audit | missing | keep（待移植） |
| `test_catalog_drift.py` | catalog_drift、detect_updates、parser | ported/missing/ported | keep（待移植） |
| `test_check_academic.py` | check_academic | ported | candidate（Rust 覆盖后可退） |
| `test_check_all.py` | check_all | partial | keep（部分移植） |
| `test_check_doc_size.py` | check_doc_size | ported | candidate（Rust 覆盖后可退） |
| `test_check_images.py` | check_images | missing | keep（待移植） |
| `test_check_junk.py` | check_junk | ported | candidate（Rust 覆盖后可退） |
| `test_check_layout.py` | check_layout | missing | keep（待移植） |
| `test_check_math.py` | check_math | missing | keep（待移植） |
| `test_check_math_zh.py` | check_math_zh | ported | candidate（Rust 覆盖后可退） |
| `test_check_pairs_rules.py` | check_pairs | ported | candidate（Rust 覆盖后可退） |
| `test_check_prose.py` | check_prose、common | partial/partial | keep（部分移植） |
| `test_check_quotes.py` | check_quotes | ported | candidate（Rust 覆盖后可退） |
| `test_check_stages.py` | check_stages、naming_lib | ported/missing | keep（待移植） |
| `test_check_style.py` | check_style、common | ported/partial | keep（部分移植） |
| `test_check_summary_headers.py` | check_summary_headers | unknown | candidate（Rust 覆盖后可退） |
| `test_check_summary_nav.py` | check_summary_nav | unknown | candidate（Rust 覆盖后可退） |
| `test_check_tables_images.py` | check_tables_images | missing | keep（待移植） |
| `test_check_taskfile_invariant.py` | check_taskfile_invariant | ported | candidate（Rust 覆盖后可退） |
| `test_check_terms.py` | check_terms、term_pairing | ported/missing | keep（待移植） |
| `test_check_terms_person_terminal.py` | check_terms | ported | candidate（Rust 覆盖后可退） |
| `test_check_v2.py` | check_v2 | missing | keep（待移植） |
| `test_cite_audit.py` | cite_audit | ported | candidate（Rust 覆盖后可退） |
| `test_clean.py` | clean | ported | candidate（Rust 覆盖后可退） |
| `test_cnki_query.py` | cnki_query | retire | retire（随 Python 退役） |
| `test_common.py` | common、extract_text、parser | partial/ported/ported | keep（部分移植） |
| `test_compare.py` | compare | missing | keep（待移植） |
| `test_divergence.py` | divergence | missing | keep（待移植） |
| `test_doc_shape.py` | check_doc_shape | missing | keep（待移植） |
| `test_en_integrity.py` | en_integrity | ported | candidate（Rust 覆盖后可退） |
| `test_en_patch_pool.py` | en_patch_lib | missing | keep（待移植） |
| `test_en_patch_reverse.py` | common、en_patch_lib、yuanwen | partial/missing/missing | keep（待移植） |
| `test_en_patches_dir.py` | en_patches_dir | unknown | candidate（Rust 覆盖后可退） |
| `test_en_source_audit.py` | en_source_audit | ported | candidate（Rust 覆盖后可退） |
| `test_fetch_all.py` | fetch_all、fetch_entry | partial/ported | keep（部分移植） |
| `test_fetch_audit.py` | common、fetch_audit | partial/ported | keep（部分移植） |
| `test_fetch_entry.py` | fetch_entry、journal_lib | ported/missing | keep（待移植） |
| `test_format_closure.py` | check_format_closure | missing | keep（待移植） |
| `test_gen_en_summary.py` | gen_en_summary | missing | keep（待移植） |
| `test_golden.py` | golden | unknown | candidate（Rust 覆盖后可退） |
| `test_governance.py` | check_governance | missing | keep（待移植） |
| `test_greek_style.py` | check_math_zh、check_pairs | ported/ported | candidate（Rust 覆盖后可退） |
| `test_logic_scope.py` | logic_audit | ported | candidate（Rust 覆盖后可退） |
| `test_mandatory_backfill.py` | mandatory_backfill | missing | keep（待移植） |
| `test_measure_audit.py` | measure_audit | ported | candidate（Rust 覆盖后可退） |
| `test_mech_audit.py` | mech_audit | missing | keep（待移植） |
| `test_model_registry.py` | check_model_registry | missing | keep（待移植） |
| `test_naming.py` | check_stages、naming_lib | ported/missing | keep（待移植） |
| `test_patch_codec.py` | patch_codec | unknown | candidate（Rust 覆盖后可退） |
| `test_progress.py` | progress | missing | keep（待移植） |
| `test_punct_audit.py` | punct_audit | ported | candidate（Rust 覆盖后可退） |
| `test_qa_sample.py` | qa_sample | missing | keep（待移植） |
| `test_qa_scorecard.py` | check_qa_scorecard | missing | keep（待移植） |
| `test_reassemble.py` | reassemble | ported | retired（T056：Rust parity 测试覆盖，2026-12-03 删） |
| `test_rebuild_catalog.py` | common、parser、rebuild_catalog | partial/ported/missing | keep（待移植） |
| `test_register_audit.py` | register_audit | ported | candidate（Rust 覆盖后可退） |
| `test_register_lib.py` | check_terms、cnki_query、register_lib、registry_azsort | ported/retire/missing/missing | keep（待移植） |
| `test_registry_azsort.py` | registry_azsort | missing | keep（待移植） |
| `test_risk_matrix.py` | check_risk_matrix | missing | keep（待移植） |
| `test_rust_parity.py` | rust_parity | unknown | candidate（Rust 覆盖后可退） |
| `test_security_hardening.py` | cnki_query、common、en_source_audit、fetch、net_guard | retire/partial/ported/partial/missing | keep（待移植） |
| `test_six_axis.py` | axis_lib、cite_audit、grammar_audit、logic_audit、measure_audit、punct_audit、qchain、register_audit、task_ops | partial/ported/ported/ported/ported/ported/missing/ported/partial | keep（待移植） |
| `test_stage_of.py` | stage_of | missing | keep（待移植） |
| `test_standard_monitor.py` | check_standard_monitor | missing | keep（待移植） |
| `test_sync_guard.py` | sync_guard | missing | keep（待移植） |
| `test_t175.py` | check_t175 | missing | keep（待移植） |
| `test_task_ops.py` | common | partial | keep（部分移植） |
| `test_tbx_quality.py` | check_tbx_quality、term_tbx | missing/missing | keep（待移植） |
| `test_term_audit.py` | term_audit | missing | keep（待移植） |
| `test_term_concepts.py` | check_term_concepts | missing | keep（待移植） |
| `test_term_flow_quotes.py` | term_flow | missing | keep（待移植） |
| `test_term_grade.py` | term_grade | missing | keep（待移植） |
| `test_term_harvest.py` | term_harvest | missing | keep（待移植） |
| `test_term_pairing.py` | term_pairing | missing | keep（待移植） |
| `test_term_prescreen.py` | check_term_pool、term_prescreen | missing/missing | keep（待移植） |
| `test_term_tbx.py` | term_tbx | missing | keep（待移植） |
| `test_yuanwen.py` | yuanwen | missing | keep（待移植） |
| `test_yuanwen_backslash.py` | yuanwen | missing | keep（待移植） |
| `test_yuanwen_fidelity.py` | check_yuanwen_fidelity | ported | candidate（Rust 覆盖后可退） |

## 3 黄金案例

| 案例 | 目标工具 | 现状 | 模式 |
| ---- | ---- | ---- | ---- |
| `catalog_drift` | `catalog_drift.py` | ported | canonical-json |
| `check_academic` | `check_academic.py` | ported | canonical-json |
| `check_academic_strict` | `check_academic.py` | ported | canonical-json |
| `check_catalog` | `check_catalog_network.py` | ported | canonical-json |
| `check_doc_size` | `check_doc_size.py` | ported | canonical-json |
| `check_fidelity` | `check_yuanwen_fidelity.py` | ported | canonical-json |
| `check_fidelity_deep` | `check_yuanwen_fidelity.py` | ported | canonical-json |
| `check_junk` | `check_junk.py` | ported | canonical-json |
| `check_math_zh` | `check_math_zh.py` | ported | canonical-json |
| `check_math_zh_en` | `check_math_zh.py` | ported | canonical-json |
| `check_pairs` | `check_pairs.py` | ported | canonical-json |
| `check_quotes` | `check_quotes.py` | ported | canonical-json |
| `check_stages` | `check_stages.py` | ported | canonical-json |
| `check_style` | `check_style.py` | ported | canonical-json |
| `check_summary` | `check_summary.py` | ported | canonical-json |
| `check_taskfile` | `check_taskfile_invariant.py` | ported | canonical-json |
| `check_terms` | `check_terms.py` | ported | canonical-json |
| `check_terms_fixture` | `check_terms.py` | ported | canonical-json |
| `cite_audit` | `cite_audit.py` | ported | canonical-json |
| `clean_check` | `clean.py` | ported | canonical-json |
| `en_integrity` | `en_integrity.py` | ported | canonical-json |
| `en_source_audit` | `en_source_audit.py` | ported | canonical-json |
| `fetch_all_dryrun` | `fetch_all.py` | partial | canonical-json |
| `fetch_audit` | `fetch_audit.py` | ported | canonical-json |
| `fetch_catalog_parse` | `fetch_catalog.py` | ported | canonical-json |
| `fetch_entry_parse` | `fetch_entry.py` | ported | canonical-json |
| `grammar_audit` | `grammar_audit.py` | ported | canonical-json |
| `logic_audit` | `logic_audit.py` | ported | canonical-json |
| `measure_audit` | `measure_audit.py` | ported | canonical-json |
| `punct_audit` | `punct_audit.py` | ported | canonical-json |
| `register_audit` | `register_audit.py` | ported | canonical-json |

## 4 对 T040／T041 的约束

- 只要仍有 `missing`／`partial` 工具，`python -m unittest` 不能撤出门禁；T040 只能做盘点、Rust 测试骨架与已 ported 工具的测试替换。
- 黄金案例仍以 Python 命令录制；Rust 黄金 runner 须按案例逐一映射到 `sep` 等价命令，未 ported 的案例不得先行删除。
- T041 删除 `tools/*.py` 必须等对应 Rust 测试与黄金回放同时存在；否则 unittest 覆盖会净减。

## 5 2026-12-02 首批迁移

`test_check_doc_size.py`、`test_check_quotes.py`、`test_clean.py`、`test_check_junk.py`、`test_cite_audit.py`、`test_en_source_audit.py` 六件已落 Rust 模块内测试，六模块合计 35 passed（新增 25），对应 6 个黄金案例复绿。Python 文件暂留：`check_all` 的 `unittest` 门仍在跑 Python 实现，待 T041 删除对应工具时一并退役。详见 [t040-test-migration.md](t040-test-migration.md)。
