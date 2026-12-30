//! B3.2 结构账抽取（`specs/053-en-template-audit/bin/article_ledger.py` 迁 Rust）。
//!
//! 从 `html/<slug>/index.html`（补丁后视图）＋`en/<letter>/<slug>.md` 抽正文结构账，
//! 写 `baseline/en-template/article-ledger.json`。逐函数对照 Python 版，字段名、算序
//! 与判据同式（`article::build` 与 `reassemble` 均消费本账）。
//!
//! 说明：Python 版依赖已删的 `tools.yuanwen`（`SUP_MAP`/`SUB_MAP`/`GREEK_UNI` 与
//! `apply_en_patches`）；Rust 侧分别改调 `yuanwen::inline` 的表与 `yuanwen::patches`。

// 由原单文件按 ADR-0147（>2000 行模块拆分）拆分为子模块；行为与 crate 内路径不变。
use super::ledger::{stash_nested, table_spans};
use super::page_layout::{B1, E1};
use crate::html_entities::unescape as html_unescape;
use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

mod part_1;
mod part_2;
mod part_3;
mod part_4;
pub(crate) use part_1::*;
pub(crate) use part_2::*;
pub(crate) use part_3::*;
pub(crate) use part_4::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_key_excludes_year_notes() {
        assert!(is_note_key("note-4"));
        assert!(is_note_key("note-complex"));
        assert!(!is_note_key("note-2005"));
        assert!(!is_note_key("note-1831"));
        assert!(!is_note_key("note-"));
    }

    #[test]
    fn to_indent1_matches_python_shape() {
        let s = to_indent1(&json!({"a": [1, {"b": 2}]})).unwrap();
        assert_eq!(s, "{\n \"a\": [\n  1,\n  {\n   \"b\": 2\n  }\n ]\n}\n");
    }

    #[test]
    fn entities_and_links_smoke() {
        let html = r#"<p>See <a href="../a/alpha/">Alpha</a> and &alpha; and &alpha;.</p>"#;
        let ent = extract_entities(html);
        assert!(ent.contains_key("α"));
        let md = "# T\n\nSee [Alpha](../a/alpha.md).\n";
        let led = extract(html, Some(md), &crate::yuanwen::macros::MacroTable::new());
        let links = led.get("links").and_then(|v| v.as_array()).unwrap();
        assert_eq!(links.len(), 1);
        assert_eq!(links[0]["href"], "../a/alpha/");
        assert_eq!(links[0]["text"], "Alpha");
    }

    // ---- K2 覆盖率补测（2026-12-27）：helper 级 + bib 级 + extract 综合样本 ----

    #[test]
    fn k2_misc_text_helpers() {
        let s = "<p>a<!-- hidden -->b</p>";
        let b = blank_comments(s);
        assert_eq!(b.len(), s.len());
        assert!(!b.contains("hidden"));
        assert_eq!(strip_tags("<b>x</b> y"), "x y");
        assert_eq!(norm_html("<p>A &amp; <b>B</b></p>\n"), "A & B");
        assert!(sup_map_has_both_minus());
        assert!(is_note_key("note-complex"));
        assert!(!is_note_key("note-2005"));
        assert!(is_note_key("note-20050"));
        assert!(!is_note_key("note-"));
        assert!(!is_note_key("notex"));
        assert!(!is_note_key("note-a b"));
    }

    #[test]
    fn k2_norm_md_forms() {
        assert_eq!(norm_md("[Alpha](../a/alpha.md)"), "Alpha");
        assert_eq!(norm_md("x[^note-3]y"), "x[3]y");
        assert_eq!(norm_md("x[^abc]y"), "xy");
        assert_eq!(norm_md("\\*not italic\\*"), "*not italic*");
        assert_eq!(norm_md("a *b* c"), "a b c");
        assert_eq!(norm_md("a\\_b"), "a_b");
        assert_eq!(norm_md("&amp;"), "&");
        assert_eq!(norm_md("x²"), "x2");
        assert_eq!(norm_md("a\n  b"), "a b");
    }

    #[test]
    fn k2_match_close_and_cut_region() {
        assert_eq!(match_close("a(b(c))e", 2, r"\(", r"\)"), Some((6, 7)));
        assert!(match_close("a(b(c)e", 2, r"\(", r"\)").is_none());
        let s = "A<start>B<end>C";
        let start = Regex::new("<start>").unwrap();
        let end = FancyRegex::new("<end>").unwrap();
        assert_eq!(cut_region(s, &start, Some(&end)), "AC");
        assert_eq!(cut_region(s, &start, None), "AB<end>C");
        let none = Regex::new("<nomatch>").unwrap();
        assert_eq!(cut_region(s, &none, None), s);
    }

    #[test]
    fn k2_cut_doc_regions_and_chars() {
        let s = r#"<div id="toc">T</div><div id="main-text">M</div><div id="academic-tools">A</div><div id="related-entries">R</div>"#;
        let out = cut_doc_regions(s);
        assert!(out.contains("M"));
        assert!(!out.contains("A"));
        assert!(!out.contains("R"));
        let ci = CharIndex::new("aé中z");
        assert_eq!(ci.char_pos(0), 0);
        assert_eq!(ci.char_pos(1), 1);
        assert_eq!(ci.char_pos(3), 2);
        assert_eq!(ci.char_pos(6), 3);
        assert_eq!(ci.char_pos(7), 4);
    }

    #[test]
    fn k2_inner_article() {
        let t = format!("xx{}body{}yy", B1, E1);
        assert_eq!(inner_article(&t).as_deref(), Some("body"));
        let bad = format!("{}{}", E1, B1);
        assert!(inner_article(&bad).is_none());
        assert!(inner_article("no markers").is_none());
    }

    #[test]
    fn k2_extract_entities() {
        let m = extract_entities("&alpha;");
        assert_eq!(m.get("α"), Some(&json!("&alpha;")));
        assert!(extract_entities("&alpha; α").is_empty());
        assert!(extract_entities("&alpha; &#945;").is_empty());
        assert!(extract_entities("&amp; plain").is_empty());
    }

    #[test]
    fn k2_wrap_width_and_math_forms() {
        let a = "a".repeat(30);
        let b = "b".repeat(30);
        let c = "c".repeat(30);
        let inner = format!("<p>\n{} {}\n{}</p>", a, b, c);
        assert_eq!(wrap_width(&inner), Some(61));
        assert!(wrap_width("<p>no newline</p>").is_none());
        let forms = extract_math_forms(r"\(x\) \[y\] \begin{align}a\end{align}");
        assert_eq!(forms, vec![json!("br"), json!("naked")]);
        assert!(extract_math_forms(r"\(x\)").is_empty());
    }

    #[test]
    fn k2_dollar_math_and_count_word() {
        assert_eq!(dollar_blank("a $ b"), dollar_blank("a$b"));
        assert_eq!(dollar_blank("a $ b").len(), 16);
        assert_ne!(dollar_blank("a$b"), dollar_blank("a$c"));
        let v = extract_math_dollars(r"\(a $x$ b\)");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0][1], "dd");
        let v2 = extract_math_dollars(r"\(a \$ b\)");
        assert_eq!(v2[0][1], "b");
        assert!(extract_math_dollars(r"\(a b\)").is_empty());
        assert_eq!(count_word("the cat the the", "the"), 3);
        assert_eq!(count_word("then the", "the"), 1);
        assert_eq!(count_word("theatre", "the"), 0);
        assert_eq!(count_word("x", ""), 0);
    }

    #[test]
    fn k2_links_bq_photo_italics_greek_forms() {
        let h = r#"<p>See <a href="../a/alpha/">Alpha</a> and <a href="https://example.com">x</a>.</p>"#;
        let v = extract_links(h, &[]);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0]["text"], "Alpha");
        assert_eq!(v[0]["href"], "../a/alpha/");
        assert_eq!(v[0]["lead"], "see");
        assert_eq!(v[0]["nth"], 0);
        let skip = vec!["<a href=\"../a/alpha/\">Alpha</a>".to_string()];
        assert!(extract_links(h, &skip).is_empty());

        assert_eq!(extract_bq("<blockquote><p>x</p></blockquote>"), None);
        assert_eq!(extract_bq("<blockquote>text</blockquote>"), Some(vec![json!(1)]));
        assert_eq!(extract_bq("<blockquote><table></table></blockquote>"), None);

        assert_eq!(extract_photo_pre_h1(r#"<img src="x"><h1>T</h1>"#), Some(json!(1)));
        assert_eq!(extract_photo_pre_h1("<h1>T</h1><img>"), None);
        assert_eq!(extract_photo_pre_h1("<p>no h1</p>"), None);

        assert_eq!(extract_italics("<i>x</i>"), Some("i"));
        assert_eq!(extract_italics("<i>x</i><em>y</em>"), None);
        assert_eq!(extract_italics("<p>none</p>"), None);

        assert_eq!(extract_greek_form("<em>&alpha;</em>"), Some("em"));
        assert_eq!(extract_greek_form("<em>α</em>"), Some("em"));
        assert_eq!(extract_greek_form(r"<em>&alpha;</em> (\alpha)"), None);
        assert_eq!(extract_greek_form("plain"), None);
    }

    #[test]
    fn k2_note_forms_and_sup_pos() {
        let a = extract_note_forms(r#"x<sup>[<a href="notes.html#note-3">3</a>]</sup>y"#);
        assert_eq!(a.len(), 1);
        assert_eq!(a[0], json!({"n": "3", "form": Value::Null}));
        let b = extract_note_forms(r#"<sup><a href="notes.html#note-4">4</a></sup>"#);
        assert_eq!(b.len(), 1);
        assert!(b[0]["form"].as_str().unwrap().contains("note-4"));
        let c = extract_note_forms(r#"<a href="notes.html#note-7">note 7</a>"#);
        assert_eq!(c[0]["n"], "7");
        assert!(c[0]["form"].as_str().unwrap().contains("note 7"));

        let sp = extract_sup_pos("&sup2; and <sup>2</sup> then <sup>3</sup>");
        assert_eq!(sp.get("²"), Some(&json!(["ent", "tag"])));
        assert!(!sp.contains_key("³"));
    }

    #[test]
    fn k2_acad_icons_and_tables() {
        let html = r#"<div id="academic-tools"><table><tr><td>a<img src="../../symbols/sepman-icon.jpg" alt="sep man icon"/></td><td>b</td></tr><tr><td>x</td><td>y</td></tr></table></div>"#;
        let icons = extract_acad_icons(html).unwrap();
        assert_eq!(icons.len(), 2);
        assert_eq!(icons[0], json!(["sepman-icon.jpg", "sep man icon"]));
        assert_eq!(icons[1], json!(["", ""]));

        let tbl = r#"<table class="t"><thead><tr><th>A</th><th>B</th></tr></thead><tbody><tr><td>1</td><td colspan="2">2</td></tr><tr><td>&nbsp;</td><td></td></tr></tbody></table>"#;
        let t = extract_tables(tbl);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0]["thead"], json!(true));
        assert_eq!(t[0]["tbody"], json!(true));
        assert_eq!(t[0]["thead_rows"], json!(1));
        let rows = t[0]["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0][0], json!(["h", 1]));
        assert_eq!(rows[1][1], json!(["d", 2]));
        assert_eq!(rows[2][0], json!(["x", 1]));
        assert_eq!(rows[2][1], json!(["x", 1]));
    }

    #[test]
    fn k2_greek_and_masking() {
        let g = extract_greek(r"\varepsilon <em>&beta;</em> <em>γ</em>");
        assert_eq!(g.get("β"), Some(&json!(["em"])));
        assert_eq!(g.get("γ"), Some(&json!(["em"])));
        assert!(g.contains_key("ε"));
        let masked = mask_md("a `code` $x$ b");
        assert_eq!(masked.len(), "a `code` $x$ b".len());
        assert!(!masked.contains("code"));
        assert!(!masked.contains('x'));
        assert!(masked.contains('a') && masked.contains('b'));
        let masked2 = mask_md("a $$y$$ b\n```\nz\n```");
        assert!(!masked2.contains('y'));
        assert!(!masked2.contains('z'));
        let anchor = ital_anchor("one two three four five six seven", 33, 2);
        assert_eq!(anchor, "six seven");
    }

    #[test]
    fn k2_bib_helpers() {
        let heads = extract_bib_heads(r#"<h3 id="x">Books</h3> see also<p>t</p>"#);
        assert_eq!(heads.len(), 1);
        assert_eq!(heads[0][0], json!(3));
        assert_eq!(heads[0][1], json!("Books"));
        assert_eq!(heads[0][2], json!("x"));
        assert!(heads[0].as_array().unwrap().len() >= 4);

        let sections = extract_bib_sections("<h3>A</h3><ul><li>1</li><li>2</li></ul><h4>B</h4><ul><li>3</li></ul>");
        assert_eq!(sections, vec![json!([3, 2]), json!([4, 1])]);

        let defs = md_defs("x[^note-1]: n\n[^a]: Ref A\n");
        assert_eq!(defs, vec!["Ref A".to_string()]);
        let plain = vec!["alpha".to_string(), "beta".to_string()];
        let mut used = HashSet::new();
        assert_eq!(match_def("beta", &plain, &used), Some(1));
        used.insert(1);
        assert_eq!(match_def("beta", &plain, &used), None);
        let long = "x".repeat(45);
        let defs2 = vec![format!("{long} tail"), "other".to_string()];
        assert_eq!(match_def(&long, &defs2, &HashSet::new()), Some(0));

        let items = split_items(r#"<li class="x">one</li><li>two</li>"#);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].0, r#" class="x""#);
        assert_eq!(items[0].1, "one");
        assert_eq!(items[1].1, "two");

        let blocks = scan_bib(
            r#"<p>intro</p><h3>Books</h3><ul><li>Item one</li><li>Item two</li></ul><dl><dt>T</dt><dd>D</dd></dl><table><tr><td>x</td></tr></table><blockquote>q</blockquote>"#,
        );
        assert_eq!(blocks.len(), 6);
        assert!(matches!(blocks[0], Block::P(_)));
        assert!(matches!(blocks[1], Block::H(_)));
        assert!(matches!(blocks[2], Block::Ul(_)));
        assert!(matches!(blocks[3], Block::Dl { .. }));
        assert!(matches!(blocks[4], Block::Table));
        assert!(matches!(blocks[5], Block::Bq));
    }

    #[test]
    fn tree_nodes_depth_is_bounded() {
        fn max_depth(nodes: &[Value], depth: usize) -> usize {
            nodes
                .iter()
                .map(|n| {
                    n.get("c")
                        .and_then(|c| c.as_array())
                        .map_or(depth, |kids| max_depth(kids, depth + 1))
                })
                .max()
                .unwrap_or(depth)
        }
        let depth = MAX_BIB_TREE_DEPTH + 50;
        let mut html = String::new();
        for _ in 0..depth {
            html.push_str("<li>x<ul>");
        }
        for _ in 0..depth {
            html.push_str("</ul></li>");
        }
        let mut used = HashSet::new();
        let nodes = tree_nodes(&html, &[], &mut used);
        assert!(max_depth(&nodes, 1) <= MAX_BIB_TREE_DEPTH + 2);
    }

    #[test]
    fn k2_bib_tree_indices_seq_prose() {
        let region = "<h3>Works</h3><ul><li>Book A</li><li>Book B</li></ul>";
        let defs = vec!["Book A".to_string(), "Book B".to_string()];
        let (idx, ids) = extract_bib_indices(region, &defs);
        assert_eq!(idx, vec![json!([0, 1])]);
        assert!(ids.is_empty());

        let tree = extract_bib_tree("<ul><li>Book A<ul><li>Book B</li></ul></li></ul>", &defs).unwrap();
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0]["nodes"][0]["i"], json!(0));
        assert_eq!(tree[0]["nodes"][0]["c"][0]["i"], json!(1));

        let md = "## References\n\n### Works\n\nSome prose\n- list item\n[^note-1]: x\n[^a]: Book A\n\n## Next\n";
        let (heads, prose) = refs_prose(md);
        assert_eq!(heads, vec!["Works".to_string()]);
        assert_eq!(prose, vec!["Some prose".to_string()]);

        let (seq, dls) = extract_bib_seq_full(region, md, &[]);
        let seq = seq.unwrap();
        assert_eq!(seq[0], json!(["h", 0]));
        assert_eq!(seq[1], json!(["ul", [0, null]]));
        assert!(dls.is_empty());
        let (none_seq, empty_dls) = extract_bib_seq_full(region, "no references heading", &[]);
        assert!(none_seq.is_none());
        assert!(empty_dls.is_empty());
    }

    #[test]
    fn k2_extract_full_smoke() {
        let html = r##"<h2 id="s1">Section</h2><p>Text \alpha and <em>&beta;</em>; see <a href="../a/alpha/">Alpha</a>.</p><p><a href="#frag">frag</a></p><div id="related-entries"><p>See | <a href="../b/beta/">Beta</a> |</p></div><div id="acknowledgments">ack</div>##"##;
        let md = "# T\n\nSome *ε* and *α* text.\n";
        let led = extract(html, Some(md), &crate::yuanwen::macros::MacroTable::new());
        assert!(led.contains_key("hids"));
        assert!(led.contains_key("entities"));
        assert!(led.contains_key("links"));
        assert!(led.contains_key("rel_items"));
        assert_eq!(led.get("rel_trailing"), Some(&json!(true)));
        assert_eq!(led.get("ack_div"), Some(&json!(1)));
        let hids = led["hids"].as_array().unwrap();
        assert_eq!(hids[0]["id"], "s1");
        let items = led["rel_items"].as_array().unwrap();
        assert!(items.iter().any(|it| it["kind"] == "a" && it["href"] == "../b/beta/"));
    }

    // ---- K3 第二批：路径越界／Unicode 数学切片／静默兜底 ----

    fn k3_temp(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-artledger-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("mkdir");
        root
    }

    fn k3_write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
        std::fs::write(&p, content).expect("write");
    }

    fn k3_patches(root: &Path) {
        k3_write(root, "baseline/en-patches/INDEX.json", "{}");
    }

    fn k3_entry_html() -> String {
        format!("{B1}<h2 id=\"s1\">S</h2><p>text</p>{E1}")
    }

    #[test]
    fn k3_extract_math_dollars_handles_unicode_bodies() {
        // 旧实现按字节下标切 &str，body 含非 ASCII 时在字符中间 panic
        let v = extract_math_dollars(r"\(α$\)");
        assert_eq!(v.len(), 1);
        assert_eq!(v[0][1], "d");
        let v2 = extract_math_dollars(r"\(α\$ β$\)");
        assert_eq!(v2.len(), 1);
        assert_eq!(v2[0][1], "bd");
    }

    #[test]
    fn k3_build_rejects_invalid_slugs_and_path_traversal() {
        let root = k3_temp("slug");
        k3_patches(&root);
        k3_write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [{"slug": "alpha", "yuanwen": {"md": "en/a/alpha.md"}}]}).to_string(),
        );
        k3_write(&root, "en/a/alpha.md", "# Alpha\n");
        k3_write(&root, "html/alpha/index.html", &k3_entry_html());
        for bad in ["../outside", "a/b", "a\\b", "-lead", "", "/tmp/x"] {
            assert!(build(&root, &[bad.to_string()], &[]).is_err(), "slug {bad:?}");
            assert!(build(&root, &[], &[bad.to_string()]).is_err(), "drop {bad:?}");
        }
        assert!(!root.join("baseline/en-template/article-ledger.json").exists());
        // baseline yuanwen.md 指向仓库外（绝对路径）须报错，即使外部文件真实存在
        let outside_md = std::env::temp_dir().join(format!("sep-artledger-outside-{}.md", std::process::id()));
        std::fs::write(&outside_md, "# outside\n").expect("write");
        k3_write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [{"slug": "alpha", "yuanwen": {"md": outside_md.to_string_lossy().to_string()}}]})
                .to_string(),
        );
        let err = build(&root, &["alpha".to_string()], &[]).expect_err("越界 md 应报错");
        assert!(err.contains("越界"), "{err}");
        let _ = std::fs::remove_file(&outside_md);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn k3_build_reports_skips_and_refuses_empty_full_overwrite() {
        let root = k3_temp("skip");
        k3_patches(&root);
        // 全量且无任何可处理条目：拒绝以空结果覆写旧账
        k3_write(&root, "baseline/entries.json", r#"{"entries": []}"#);
        k3_write(
            &root,
            "baseline/en-template/article-ledger.json",
            r#"{"entries":{"keep":{"hids":[]}}}"#,
        );
        let err = build(&root, &[], &[]).expect_err("空全量应报错");
        assert!(err.contains("拒绝"), "{err}");
        assert!(
            std::fs::read_to_string(root.join("baseline/en-template/article-ledger.json"))
                .expect("read")
                .contains("keep")
        );

        // 请求 slug 缺失／无标记／md 不可读 → Err 且不写回（旧账保持）
        k3_write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [
                {"slug": "alpha", "yuanwen": {"md": "en/a/alpha.md"}},
                {"slug": "nomark", "yuanwen": {"md": "en/a/nomark.md"}},
                {"slug": "nomd", "yuanwen": {"md": "en/a/nomd.md"}}
            ]})
            .to_string(),
        );
        k3_write(&root, "html/alpha/index.html", &k3_entry_html());
        k3_write(&root, "en/a/alpha.md", "# Alpha\n");
        k3_write(&root, "html/nomark/index.html", "<p>no markers</p>");
        k3_write(&root, "en/a/nomark.md", "# NoMark\n");
        k3_write(&root, "html/nomd/index.html", &k3_entry_html());

        let err = build(&root, &["bogus".to_string()], &[]).expect_err("缺 html 应报错");
        assert!(err.contains("跳过") && err.contains("bogus"), "{err}");
        let err = build(&root, &["nomark".to_string()], &[]).expect_err("缺标记应报错");
        assert!(err.contains("B1/E1"), "{err}");
        let err = build(&root, &["nomd".to_string()], &[]).expect_err("md 缺失应报错");
        assert!(err.contains("yuanwen.md"), "{err}");
        assert!(
            std::fs::read_to_string(root.join("baseline/en-template/article-ledger.json"))
                .expect("read")
                .contains("keep")
        );

        // 有效条目：成功写回并把新条目并入旧账
        let (processed, total) = build(&root, &["alpha".to_string()], &[]).expect("valid build");
        assert_eq!(processed, 1);
        assert_eq!(total, 2, "旧账 keep + 新 alpha");
        let text = std::fs::read_to_string(root.join("baseline/en-template/article-ledger.json")).expect("read");
        assert!(text.contains("\"alpha\"") && text.contains("\"keep\""), "{text}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
