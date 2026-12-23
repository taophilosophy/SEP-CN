# 073 A3.1：test_yuanwen 迁移映射（Python → Rust）

- 日期：2026-12-16
- 范围：`tools/tests/test_yuanwen.py`、`tools/tests/test_yuanwen_backslash.py` 的断言映射到 `sep-core/src/yuanwen.rs` 与 `sep-core/src/yuanwen/` 下测试。
- 实现改动：无（仅新增 `#[cfg(test)]` 测试，未改实现逻辑）。
- 结论：两文件实测共 **100** 例（`test_yuanwen.py` **92** 例，`test_yuanwen_backslash.py` **8** 例）；**3** 例由既有 Rust 测试等效覆盖，**96** 例新增 Rust 测试覆盖（其中 2 例同输入测试合并为 1 个 Rust 测试），全部断言等价并通过。

## 计数与统计

| 项 | 数量 |
| ---- | ----: |
| `test_yuanwen.py` 实测测试函数 | 92 |
| `test_yuanwen_backslash.py` 实测测试函数 | 8 |
| Python 测试合计 | 100 |
| 已有 Rust 测试等效覆盖 | 3 |
| 新增 Rust 测试 | 96 |
| 因同输入合并的 Python 测试对 | 1 对（2 例 → 1 个 Rust 测试） |
| 迁移前 `cargo test --lib yuanwen` 测试数 | 93 |
| 迁移后 `cargo test --lib yuanwen` 测试数 | 189 |
| 迁移后全库 `cargo test --locked --lib` | 1066 passed |

> 注：任务说明与 `a3-1-test-map.tsv` 第 78 行记 `test_yuanwen` 为 88 例、Rust 4 例；实读 `tools/tests/test_yuanwen.py` 为 **92** 个 `def test_`（`grep -c "    def test_"` 实测），`cargo test --lib yuanwen` 迁移前实为 **93** 例（含 `yuanwen/` 子模块既有测试 89 例＋`yuanwen.rs` 顶层 4 例）。以实测为准，建议主会话更新台账。

## 逐例映射：`tools/tests/test_yuanwen.py`

状态列：`新增`＝本次新增 Rust 测试；`既有`＝既有 Rust 测试等效覆盖（不重复新增）。

| # | Python 测试 | Rust 测试（模块全路径相对 `sep_core::yuanwen`） | 状态 |
| ---: | ---- | ---- | ---- |
| 1 | `TestInline.test_sub_sup_clean_text` | `inline::tests::sub_sup_clean_text` | 新增 |
| 2 | `TestInline.test_math_entities_decoded` | `inline::tests::math_entities_decoded` | 新增 |
| 3 | `TestInline.test_nested_inline_math_balanced` | `inline::tests::nested_inline_math_balanced` | 新增 |
| 4 | `TestInline.test_local_macros_expand` | `macros::tests::local_macros_expand` | 新增 |
| 5 | `TestInline.test_prooftree_commands_normalized` | `inline::tests::prooftree_commands_normalized` | 新增 |
| 6 | `TestInline.test_cross_block_nested_inline_math` | `tests::cross_block_nested_inline_math_restored` | 新增 |
| 7 | `TestInline.test_nested_math_in_env_no_sentinel_leak` | `inline::tests::nested_math_in_env_no_sentinel_leak` | 新增 |
| 8 | `TestInline.test_note_ref_prefixed_anchor` | `inline::tests::note_ref_prefixed_anchor` | 新增 |
| 9 | `TestInline.test_subsup_native_unicode` | `inline::tests::subsup_native_unicode` | 新增 |
| 10 | `TestInline.test_display_math_gap_block` | `render::tests::display_math_gap_block` | 新增 |
| 11 | `TestInline.test_note_ref_and_links` | `inline::tests::note_ref_and_links` | 新增 |
| 12 | `TestInline.test_em_with_trailing_star_escaped` | `inline::tests::em_with_trailing_star_escaped` | 新增 |
| 13 | `TestInline.test_em_with_attributes_keeps_italics` | `inline::tests::em_with_attributes_keeps_italics` | 新增 |
| 14 | `TestBlocks.test_preamble_rendered` | `render::tests::preamble_rendered` | 新增 |
| 15 | `TestBlocks.test_in_bib_resets_at_next_heading` | `render::tests::in_bib_resets_at_next_heading` | 新增 |
| 16 | `TestBlocks.test_bib_lead_in_sentence_stays_paragraph` | `render::tests::bib_lead_in_sentence_stays_paragraph` | 新增 |
| 17 | `TestCitations.test_acronym_krs` | `citations::tests::acronym_krs` | 新增 |
| 18 | `TestCitations.test_initials_filtered` | `citations::tests::initials_filtered` | 新增 |
| 19 | `TestCitations.test_yearless_entry_kept` | `citations::tests::yearless_entry_kept` | 新增 |
| 20 | `TestCitations.test_comma_style_citation_linked` | `citations::tests::comma_style_citation_linked` | 新增 |
| 21 | `TestCitations.test_group_with_several_citations` | `citations::tests::group_with_several_citations` | 新增 |
| 22 | `TestCitations.test_semicolon_blocks_cross_match` | `citations::tests::semicolon_blocks_cross_match` | 新增 |
| 23 | `TestCitations.test_name_outside_parens_linked` | `citations::tests::name_outside_parens_linked` | 新增 |
| 24 | `TestCitations.test_name_outside_parens_needs_year_only` | `citations::tests::name_outside_parens_needs_year_only` | 新增 |
| 25 | `TestCitations.test_bare_year_without_name_not_linked` | `citations::tests::bare_year_without_name_not_linked` | 新增 |
| 26 | `TestCitations.test_year_leading_entry_ignores_section_by_default` | `citations::tests::year_leading_entry_ignores_section_by_default` | 新增 |
| 27 | `TestCitations.test_year_leading_entry_section_author_when_section_free_off` | `citations::tests::year_leading_entry_section_author_when_section_free_off` | 新增 |
| 28 | `TestCitations.test_year_leading_entry_without_section_still_dropped` | `citations::tests::year_leading_entry_without_section_still_dropped` | 新增 |
| 29 | `TestCitations.test_name_outside_parens_with_page` | `citations::tests::name_outside_parens_with_page` | 新增 |
| 30 | `TestMathFidelity.test_extract_keeps_tagless_content` | `tests::extract_keeps_tagless_content` | 新增 |
| 31 | `TestMathFidelity.test_blockquote_keeps_gap_math_and_lists` | `render::tests::blockquote_keeps_gap_math_and_lists` | 新增 |
| 32 | `TestMathFidelity.test_figure_keeps_caption_formula` | `render::tests::figure_keeps_caption_formula` | 新增 |
| 33 | `TestMathFidelity.test_figure_caption_not_duplicated` | `render::tests::figure_caption_not_duplicated` | 新增 |
| 34 | `TestMathFidelity.test_h5_heading_rendered` | `render::tests::h5_heading_rendered` | 新增 |
| 35 | `TestMathFidelity.test_nested_table_cells_not_lost` | `render::tests::nested_table_cells_and_passthrough` | 新增（与 #48 合并） |
| 36 | `TestMathFidelity.test_cross_block_display_math` | `tests::cross_block_display_math_restored` | 新增 |
| 37 | `TestMathFidelity.test_pdf_comment_toggles_stripped` | `render::tests::pdf_comment_toggles_stripped` | 新增 |
| 38 | `TestAuditFixes20261113.test_em_boundary_spaces_moved_outside` | `inline::tests::em_boundary_spaces_moved_outside` | 新增 |
| 39 | `TestAuditFixes20261113.test_b_tag_bold_preserved` | `inline::tests::b_tag_bold_preserved` | 新增 |
| 40 | `TestAuditFixes20261113.test_blockquote_br_keeps_line_structure` | `render::tests::blockquote_br_keeps_line_structure` | 新增 |
| 41 | `TestAuditFixes20261113.test_blockquote_br_bare_text_lines` | `render::tests::blockquote_br_bare_text_lines` | 新增 |
| 42 | `TestAuditFixes20261113.test_br_keeps_nbsp_indentation` | `render::tests::br_keeps_nbsp_indentation` | 新增 |
| 43 | `TestAuditFixes20261113.test_br_outside_blockquote_unchanged` | `render::tests::br_outside_blockquote_unchanged` | 新增 |
| 44 | `TestAuditFixes20261113Late.test_uppercase_year_suffix_kept_in_key` | `citations::tests::uppercase_year_suffix_kept_in_key` | 新增 |
| 45 | `TestAuditFixes20261113Late.test_notes_page_title_dropped` | `notes::tests::anchored_notes_and_backlink_stripped` | 既有 |
| 46 | `TestGuardRails.test_double_escaped_entity_carried_once` | `inline::tests::double_escaped_entity_carried_once` | 新增 |
| 47 | `TestGuardRails.test_unclosed_p_does_not_swallow_sections` | `render::tests::unclosed_p_does_not_swallow_sections` | 新增 |
| 48 | `TestNestedTables20261114.test_nested_table_html_passthrough` | `render::tests::nested_table_cells_and_passthrough` | 新增（与 #35 合并） |
| 49 | `TestNestedTables20261114.test_nested_table_sanitized` | `table::tests::nested_table_sanitized` | 新增 |
| 50 | `TestNestedTables20261114.test_nested_table_img_src_rewritten` | `table::tests::nested_table_img_src_rewritten` | 新增 |
| 51 | `TestNestedTables20261114.test_li_table_indented_md_table` | `render::tests::li_table_indented_md_table` | 新增 |
| 52 | `TestNestedTables20261114.test_dd_table_emitted` | `render::tests::dd_table_emitted` | 新增 |
| 53 | `TestNestedTables20261114.test_table_to_md_accepts_full_table_html` | `table::tests::table_to_md_accepts_full_table_html` | 新增 |
| 54 | `TestNestedTables20261114.test_bib_li_table_kept` | `render::tests::bib_li_table_kept` | 新增 |
| 55 | `TestAdr0049ConverterRules.test_lone_greek_inline_to_text` | `inline::tests::lone_greek_inline_to_text` | 新增 |
| 56 | `TestAdr0049ConverterRules.test_c_deferred_stay_formula` | `inline::tests::c_deferred_stay_formula` | 新增 |
| 57 | `TestAdr0049ConverterRules.test_composite_and_primed_stay_formula` | `inline::tests::composite_and_primed_stay_formula` | 新增 |
| 58 | `TestAdr0049ConverterRules.test_display_math_untouched` | `inline::tests::display_math_untouched` | 新增 |
| 59 | `TestAdr0049ConverterRules.test_naked_env_wrapped` | `inline::tests::naked_env_wrapped` | 新增 |
| 60 | `TestAdr0049ConverterRules.test_env_already_in_display_delims_not_rewrapped` | `inline::tests::env_already_in_display_delims_not_rewrapped` | 新增 |
| 61 | `TestAdr0049ConverterRules.test_prose_with_env_and_inline` | `inline::tests::prose_with_env_and_inline` | 新增 |
| 62 | `TestNakedEnvGuard.test_already_delimited_with_space_untouched` | `tests::naked_env_delimited_with_space_untouched` | 新增 |
| 63 | `TestNakedEnvGuard.test_bare_env_wrapped` | `tests::naked_env_is_wrapped_only_outside_math` | 既有 |
| 64 | `TestNakedEnvGuard.test_already_delimited_adjacent_untouched` | `tests::naked_env_is_wrapped_only_outside_math` | 既有 |
| 65 | `TestNakedEnvGuard.test_no_double_dollar_created` | `tests::naked_env_gather_no_double_dollar` | 新增 |
| 66 | `TestNakedEnvGuard.test_env_inside_display_untouched` | `tests::naked_env_inside_display_untouched` | 新增 |
| 67 | `TestNakedEnvGuard.test_env_inside_inline_dollar_untouched` | `tests::naked_env_inside_inline_dollar_untouched` | 新增 |
| 68 | `TestNakedEnvGuard.test_bare_env_after_closed_display_wrapped` | `tests::naked_env_after_closed_display_wrapped` | 新增 |
| 69 | `TestTitleDedupeAndHashEscape20261117.test_same_text_body_h1_dropped` | `tests::same_text_body_h1_dropped` | 新增 |
| 70 | `TestTitleDedupeAndHashEscape20261117.test_different_text_h1_untouched` | `tests::different_text_h1_untouched` | 新增 |
| 71 | `TestTitleDedupeAndHashEscape20261117.test_single_h1_untouched` | `tests::single_h1_untouched` | 新增 |
| 72 | `TestTitleDedupeAndHashEscape20261117.test_fence_hash_not_counted` | `tests::fence_hash_not_counted` | 新增 |
| 73 | `TestTitleDedupeAndHashEscape20261117.test_dd_leading_hash_escaped` | `render::tests::dd_leading_hash_escaped` | 新增 |
| 74 | `TestTitleDedupeAndHashEscape20261117.test_year_leading_entries_kept_with_fallback` | `citations::tests::year_leading_entries_kept_with_fallback` | 新增 |
| 75 | `TestTitleDedupeAndHashEscape20261117.test_fallback_not_used_when_surnames_resolvable` | `citations::tests::fallback_not_used_when_surnames_resolvable` | 新增 |
| 76 | `TestTitleDedupeAndHashEscape20261117.test_hash_tight_no_space_escaped` | `render::tests::hash_tight_no_space_escaped` | 新增 |
| 77 | `TestTitleDedupeAndHashEscape20261117.test_escape_leading_hash_non_hash_untouched` | `render::tests::escape_leading_hash_non_hash_untouched` | 新增 |
| 78 | `TestTitleDedupeAndHashEscape20261117.test_continued_led_section_uses_fallback` | `citations::tests::continued_led_section_uses_fallback` | 新增 |
| 79 | `TestTitleDedupeAndHashEscape20261117.test_continued_led_section_uses_section_author` | `citations::tests::continued_led_section_uses_section_author` | 新增 |
| 80 | `TestTitleDedupeAndHashEscape20261117.test_abbrev_bare_name_kept_as_nd_entry` | `citations::tests::abbrev_bare_name_kept_as_nd_entry` | 新增 |
| 81 | `TestDlGaps.test_nested_dl_trailing_paragraphs_kept` | `render::tests::nested_dl_trailing_paragraphs_kept` | 新增 |
| 82 | `TestDlGaps.test_wellformed_dl_no_extra_output` | `render::tests::wellformed_dl_no_extra_output` | 新增 |
| 83 | `TestDlGaps.test_gap_with_nested_dt_not_duplicated` | `render::tests::gap_with_nested_dt_not_duplicated` | 新增 |
| 84 | `TestDlOptionalEndTags.test_unclosed_dt_keeps_text` | `render::tests::unclosed_dt_keeps_text` | 新增 |
| 85 | `TestDlOptionalEndTags.test_unclosed_dd_keeps_text` | `render::tests::unclosed_dd_keeps_text` | 新增 |
| 86 | `TestDlOptionalEndTags.test_wellformed_unchanged` | `render::tests::wellformed_dl_optional_tags_unchanged` | 新增 |
| 87 | `TestDlOptionalEndTags.test_nested_dl_body_untouched` | `render::tests::nested_dl_body_untouched` | 新增 |
| 88 | `TestConverterFixes20261125.test_table_last_cell_without_closing_td` | `table::tests::table_last_cell_without_closing_td` | 新增 |
| 89 | `TestConverterFixes20261125.test_textual_note_link_keeps_words` | `inline::tests::textual_note_link_keeps_words` | 新增 |
| 90 | `TestConverterFixes20261125.test_numeric_note_ref_stays_marker` | `inline::tests::numeric_note_ref_stays_marker` | 新增 |
| 91 | `TestConverterFixes20261125.test_supsub_span_unwrapped_before_emphasis_merge` | `inline::tests::supsub_span_unwrapped_before_emphasis_merge` | 新增 |
| 92 | `TestConverterFixes20261125.test_unbalanced_paren_in_url_percent_encoded` | `inline::tests::unbalanced_paren_in_url_percent_encoded` | 新增 |

## 逐例映射：`tools/tests/test_yuanwen_backslash.py`

| # | Python 测试 | Rust 测试（模块全路径相对 `sep_core::yuanwen`） | 状态 |
| ---: | ---- | ---- | ---- |
| 1 | `TestCitePrefixCollision.test_prefix_surname_does_not_match_longer_surname_group` | `citations::tests::prefix_surname_does_not_match_longer_surname_group` | 新增 |
| 2 | `TestCitePrefixCollision.test_direct_citation_still_matches` | `citations::tests::direct_citation_still_matches` | 新增 |
| 3 | `TestCitePrefixCollision.test_apostrophe_surname_unaffected` | `citations::tests::apostrophe_surname_unaffected` | 新增 |
| 4 | `TestBackslashBeforeTag.test_passthrough_backslash_doubled` | `table::tests::passthrough_backslash_doubled` | 新增 |
| 5 | `TestBackslashBeforeTag.test_passthrough_backslash_idempotent` | `table::tests::passthrough_backslash_idempotent` | 新增 |
| 6 | `TestBackslashBeforeTag.test_passthrough_latex_backslash_untouched` | `table::tests::passthrough_latex_backslash_untouched` | 新增 |
| 7 | `TestBackslashBeforeTag.test_passthrough_star_entity_escaped` | `table::tests::passthrough_star_entity_escaped` | 新增 |
| 8 | `TestBackslashBeforeTag.test_render_chain_no_orphan_close` | `inline::tests::render_chain_no_orphan_close` | 新增 |

## 新增测试分布

| 文件 | 新增测试数 |
| ---- | ----: |
| `sep-core/src/yuanwen.rs` | 12 |
| `sep-core/src/yuanwen/inline.rs` | 25 |
| `sep-core/src/yuanwen/citations.rs` | 22 |
| `sep-core/src/yuanwen/render.rs` | 28 |
| `sep-core/src/yuanwen/table.rs` | 8 |
| `sep-core/src/yuanwen/macros.rs` | 1 |
| 合计 | 96 |

## Parity 缺口与断言差异

1. **`list_to_md` 有序列表编号与现行 Python 不一致（需主会话裁定）**：
   - Rust：`sep-core/src/yuanwen/list.rs` 的 `list_to_md` 对有序列表输出递增编号 `format!("{}. ", idx + 1)`，既有 Rust 测试 `list::tests::simple_ul_and_ol` 锁定 `"1. a\n2. b"`。
   - Python：`tools/yuanwen.py:1310` 现行实现为 `marker = '1. ' if ordered else '- '`（全部统一 `1. `，注释理由为 MD029 `one_or_ordered`，并称“与 Rust normalize 同规则”）。
   - 影响：直接调用 `list_to_md`（未经 `normalize_markdown`）时两实现输出不同；`test_yuanwen.py` 未覆盖有序列表输出，故本次不改实现、不照搬过时断言，登记待裁。若主会话确认以 Python 现行行为为准，需同步修改 `list.rs::list_to_md` 与既有 `simple_ul_and_ol` 期望。
2. **`test_year_leading_entries_kept_with_fallback` 的无效断言未搬**：原 Python 末句 `assertNotIn("pats-hit", str(keys_fb[0]))` 检查的是字符串 `"pats-hit"`，该标记并不存在于数据结构（属无效装饰性断言）。Rust 测试已保留全部有效断言（3 个键名与无 fallback 时仅 1 键），未复制该无效断言。
3. **`test_subsup_native_unicode` 的 `x<sup>2</sup>` → `x²` 断言未重复搬**：既有 `inline::tests::sup_sub_native_chars` 已覆盖同一行为；新测试保留该 Python 测试其余全部断言（含 `(x<sup>2</sup>)<sup>−1/2</sup>` 上下文断言）。
4. **同输入合并**：Python `test_nested_table_cells_not_lost`（#35）与 `test_nested_table_html_passthrough`（#48）使用同一 HTML，已合并为 `render::tests::nested_table_cells_and_passthrough`，覆盖两例断言并集。
5. **既有等效覆盖说明**：
   - `test_notes_page_title_dropped` 由既有 `notes::tests::anchored_notes_and_backlink_stripped` 覆盖：后者使用 `<h2>Notes to X</h2>` 并要求定义数恰为 2、首条精确等于 `[^note-1]: First note.`，标题若未丢弃会多出一条定义而非通过。
   - `TestNakedEnvGuard.test_bare_env_wrapped` 与 `test_already_delimited_adjacent_untouched` 由既有 `tests::naked_env_is_wrapped_only_outside_math` 覆盖（分别断言裸环境包裹与已带 `$$` 环境原样）；其余 5 例新增。
6. **测试数台账差异**：任务说明与 `a3-1-test-map.tsv` 记 `test_yuanwen` 88 例、Rust 4 例；实测 Python 92 例、迁移前 `cargo test --lib yuanwen` 93 例。已在本报告按实测记录。

## 验证命令与结果

在 `C:\Users\ykla\Documents\SEP-CN\sep-core` 执行：

| 命令 | 结果 |
| ---- | ---- |
| `cargo test --locked --lib yuanwen --quiet` | 189 passed; 0 failed; 0 ignored |
| `cargo test --locked --lib --quiet` | 1066 passed; 0 failed; 0 ignored（88.16s） |
| `rustfmt --edition 2024 --check src/yuanwen.rs src/yuanwen/inline.rs src/yuanwen/citations.rs src/yuanwen/table.rs src/yuanwen/render.rs src/yuanwen/macros.rs` | 通过（无输出） |
| `cargo clippy --lib --locked -- -D warnings -D unsafe_code` | 通过（Finished，无告警） |

未执行任何 `git add`／`commit`／`push`／`stash`／`checkout`／`reset`。
