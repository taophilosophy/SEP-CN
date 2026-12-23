//! 块渲染（自 `tools/yuanwen.py::Ctx`／`_escape_leading_hash`／
//! `_split_br_lines`／`render_blocks`／`figure_to_md` 迁移）。
//!
//! 书目区（in_bib）只积累条目，不直接发段；引用建键在后续阶段。

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use std::sync::LazyLock;

use super::RawBlock;
use super::inline::{BR_MARK, inline_to_md};
use super::list::list_to_md;
use super::table::{split_tables, table_to_md};
use crate::html_entities::unescape;

static REF_HEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(references|bibliography)$").unwrap());
static BR_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[ \t\r\n\f\v]*<br\s*/?>[ \t\r\n\f\v]*").unwrap());
static KEEP_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<(table|ul|ol|dl|pre)\b").unwrap());
static FIGLABEL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)<span class="figlabel">(.*?)</span>"#).unwrap());
static DT_DD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<dt[^>]*>(.*?)</dt>|<dd[^>]*>(.*?)</dd>").unwrap());
static P_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</?p\b[^>]*>").unwrap());
static DL_STRIP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</?(?:dl|dt|dd)\b[^>]*>").unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static BOLD_ONLY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\*\*[^*]+\*\*$").unwrap());
static LIST_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?:[-*+]|\d+[.)])\s").unwrap());
static BLANK_RUN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n{2,}").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static LI_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<li[^>]*>").unwrap());
static LI_TAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</li>\s*$").unwrap());
static NESTED_LIST_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<ul[^>]*>.*</ul>|<ol[^>]*>.*</ol>").unwrap());
static GAP_DT_DD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<(?:dt|dd)\b").unwrap());
static OUTER_LIST_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^<(?:ul|ol)[^>]*>|</(?:ul|ol)>\s*$").unwrap());
static DL_DT_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?is)<dt([^>]*)>((?:(?!</?(?:dt|dd)\b).)*?)(?=<dd\b|</dl>|\z)").unwrap());
static DL_DD_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?is)<dd([^>]*)>((?:(?!</?(?:dt|dd)\b).)*?)(?=</dl>|\z)").unwrap());

pub struct Ctx {
    pub slug: String,
    pub out: Vec<String>,
    pub in_bib: bool,
    pub bib_lvl: usize,
    pub bib_section: String,
    pub bib_entries: Vec<(String, String)>,
}

impl Ctx {
    pub fn new(slug: &str) -> Self {
        Self {
            slug: slug.to_string(),
            out: Vec::new(),
            in_bib: false,
            bib_lvl: 0,
            bib_section: String::new(),
            bib_entries: Vec::new(),
        }
    }
}

fn escape_leading_hash(text: &str) -> String {
    if text.starts_with('#') || text.starts_with("- ") || text.starts_with("+ ") {
        return format!("\\{text}");
    }
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i > 0 && i < bytes.len() && bytes[i] == b'.' {
        let after = bytes.get(i + 1).copied();
        if after.is_none_or(|c| c.is_ascii_whitespace()) {
            return format!("{}\\.{}", &text[..i], &text[i + 1..]);
        }
    }
    text.to_string()
}

fn container_end(inner: &str, start: usize, tag: &str) -> usize {
    let pat = format!(r"(?i)<(/?){}\b", regex::escape(tag));
    let Ok(re) = Regex::new(&pat) else {
        return inner.len();
    };
    let mut depth = 0i32;
    for m in re.captures_iter(&inner[start..]) {
        let full = m.get(0).unwrap();
        let closing = m.get(1).is_some_and(|g| !g.as_str().is_empty());
        depth += if closing { -1 } else { 1 };
        if depth == 0 {
            let close_pat = format!(r"(?i)</{}\s*>", regex::escape(tag));
            if let Ok(close_re) = Regex::new(&close_pat)
                && let Some(cm) = close_re.find(&inner[start + full.start()..])
            {
                return start + full.start() + cm.end();
            }
            return start + full.end();
        }
    }
    inner.len()
}

fn split_br_lines(inner: &str) -> String {
    let mut out = String::with_capacity(inner.len());
    let mut last = 0usize;
    let mut pos = 0usize;
    while let Some(caps) = KEEP_OPEN_RE.captures_at(inner, pos) {
        let m = caps.get(0).unwrap();
        let tag = caps.get(1).map_or("", |x| x.as_str()).to_lowercase();
        let stop = container_end(inner, m.start(), &tag);
        out.push_str(&BR_LINE_RE.replace_all(&inner[last..m.start()], BR_MARK));
        out.push_str(&inner[m.start()..stop]);
        last = stop;
        pos = stop;
        if stop <= m.start() {
            break;
        }
    }
    out.push_str(&BR_LINE_RE.replace_all(&inner[last..], BR_MARK));
    out
}

fn rewrite_fancy(s: &str, re: &FancyRegex, build: impl Fn(&fancy_regex::Captures<'_, str>) -> String) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last = 0usize;
    for cap in re.captures_iter(s).flatten() {
        let Some(m) = cap.get(0) else { continue };
        out.push_str(&s[last..m.start()]);
        out.push_str(&build(&cap));
        last = m.end();
    }
    out.push_str(&s[last..]);
    out
}

fn close_dl_optional_end(inner: &str) -> String {
    let inner = rewrite_fancy(inner, &DL_DT_RE, |c| {
        let a = c.get(1).map_or("", |m| m.as_str());
        let b = c.get(2).map_or("", |m| m.as_str());
        format!("<dt{a}>{b}</dt>")
    });
    rewrite_fancy(&inner, &DL_DD_RE, |c| {
        let a = c.get(1).map_or("", |m| m.as_str());
        let b = c.get(2).map_or("", |m| m.as_str());
        format!("<dd{a}>{b}</dd>")
    })
}

fn strip_outer_list_once(inner: &str) -> String {
    if let Some(m) = OUTER_LIST_TAG_RE.find(inner) {
        format!("{}{}", &inner[..m.start()], &inner[m.end()..])
    } else {
        inner.to_string()
    }
}

fn emit_gap(gap: &str, ctx: &mut Ctx) {
    if gap.trim().is_empty() || GAP_DT_DD_RE.is_match(gap) {
        return;
    }
    for part in P_SPLIT_RE.split(gap) {
        let stripped = DL_STRIP_RE.replace_all(part, " ");
        let mut text = inline_to_md(&stripped, Some(&ctx.slug));
        text = WS_RE.replace_all(&text, " ").trim().to_string();
        if text.is_empty() {
            continue;
        }
        if ctx.in_bib {
            ctx.bib_entries.push((text, ctx.bib_section.clone()));
        } else {
            ctx.out.push(String::new());
            ctx.out.push(escape_leading_hash(&text));
        }
    }
}

fn render_dl(inner: &str, ctx: &mut Ctx) {
    let inner = close_dl_optional_end(inner);
    let mut pos = 0usize;
    for dm in DT_DD_RE.captures_iter(&inner) {
        let m = dm.get(0).unwrap();
        emit_gap(&inner[pos..m.start()], ctx);
        pos = m.end();
        if let Some(dt) = dm.get(1) {
            let dtext = inline_to_md(dt.as_str(), Some(&ctx.slug)).trim().to_string();
            if !dtext.is_empty() {
                ctx.out.push(String::new());
                if dtext.contains('*') {
                    ctx.out.push(dtext);
                } else {
                    ctx.out.push(format!("**{dtext}**"));
                }
            }
            continue;
        }
        let Some(dd) = dm.get(2) else { continue };
        let segs = split_tables(dd.as_str());
        if !segs.iter().any(|(is_t, _)| *is_t) {
            let txt = inline_to_md(dd.as_str(), Some(&ctx.slug));
            if txt.is_empty() {
                continue;
            }
            if ctx.in_bib && super::pycompat::has_plain_year(&txt) {
                ctx.bib_entries.push((txt, ctx.bib_section.clone()));
            } else {
                ctx.out.push(String::new());
                ctx.out.push(escape_leading_hash(&txt));
            }
            continue;
        }
        for (is_t, chunk) in segs {
            if is_t {
                ctx.out.push(String::new());
                ctx.out.push(table_to_md(&chunk, Some(&ctx.slug)));
            } else {
                let txt = inline_to_md(&chunk, Some(&ctx.slug));
                if txt.is_empty() {
                    continue;
                }
                if ctx.in_bib && super::pycompat::has_plain_year(&txt) {
                    ctx.bib_entries.push((txt, ctx.bib_section.clone()));
                } else {
                    ctx.out.push(String::new());
                    ctx.out.push(escape_leading_hash(&txt));
                }
            }
        }
    }
    emit_gap(&inner[pos..], ctx);
}

fn figure_to_md(inner: &str, slug: &str) -> String {
    let mut cap = String::new();
    if let Some(g) = FIGLABEL_RE
        .captures(inner)
        .and_then(|fl| fl.get(1).map(|m| m.as_str().to_string()))
    {
        cap = inline_to_md(&g, Some(slug));
    }
    let mut labels: Vec<String> = Vec::new();
    let replaced = FIGLABEL_RE
        .replace_all(inner, |caps: &regex::Captures| {
            let lab = caps.get(1).map_or("", |m| m.as_str());
            labels.push(inline_to_md(lab, Some(slug)));
            format!("\x17{}\x17", labels.len() - 1)
        })
        .to_string();
    let mut sub = Ctx::new(slug);
    render_blocks(&super::extract_blocks_raw(&replaced), &mut sub, false);
    let mut body = sub.out.join("\n").trim().to_string();
    for (i, lab) in labels.iter().enumerate() {
        let mark = format!("\x17{i}\x17");
        // 标签占位符落在原始 HTML 表格行内时，表格已按 `*`→`&#42;` 消毒
        // （table.rs sanitize_table_html）；标签星号须同形，否则往返时
        // R 的 table_restore 解成 `*`、C 再消毒成 `&#42;`（zeno-elea 判例）。
        let mut lines: Vec<String> = body.split('\n').map(str::to_string).collect();
        for line in &mut lines {
            if line.contains(&mark) {
                let rep = if line.contains("<table") {
                    format!("&#42;{lab}&#42;")
                } else {
                    format!("*{lab}*")
                };
                *line = line.replace(&mark, &rep);
            }
        }
        body = lines.join("\n");
    }
    let mut out = Vec::new();
    if !cap.is_empty() && !body.contains(&cap) {
        out.push(format!("*{cap}*"));
    }
    if !body.is_empty() {
        out.push(body);
    }
    out.join("\n\n")
}

/// 块序列 → 行序列（与 Python `render_blocks` 同分派）。
pub fn render_blocks(blocks: &[RawBlock], ctx: &mut Ctx, bib_container: bool) {
    for b in blocks {
        let t = b.ty.as_str();
        let inner = b.inner.as_str();
        match t {
            "h1" => ctx.out.push(format!("# {}", inline_to_md(inner, Some(&ctx.slug)))),
            "h2" | "h3" | "h4" | "h5" | "h6" => {
                let text = inline_to_md(inner, Some(&ctx.slug));
                let level = match t {
                    "h2" => 2,
                    "h3" => 3,
                    "h4" => 4,
                    "h5" => 5,
                    _ => 6,
                };
                let hashes = "#".repeat(level);
                if REF_HEAD_RE.is_match(&text) {
                    ctx.in_bib = true;
                    ctx.bib_lvl = level;
                    ctx.out.push(String::new());
                    ctx.out.push(format!("{hashes} References（引用注释）"));
                    ctx.out.push(String::new());
                    ctx.out.push(
                        "> 原文参考文献已转为脚注引用：文内“作者-年份”引用组后附 [^key] 标记，完整条目见本文末脚注定义。"
                            .to_string(),
                    );
                } else {
                    if !(ctx.in_bib && (bib_container || level > ctx.bib_lvl)) {
                        ctx.in_bib = false;
                    } else if ctx.in_bib {
                        ctx.bib_section = text.clone();
                    }
                    ctx.out.push(String::new());
                    ctx.out.push(format!("{hashes} {text}"));
                }
            }
            "pubinfo" => {
                let text = inline_to_md(inner, Some(&ctx.slug));
                if !text.is_empty() {
                    ctx.out.push(format!("*{text}*"));
                }
            }
            "preamble" => {
                render_blocks(&super::extract_blocks_raw(inner), ctx, bib_container);
            }
            "p" => {
                let text = inline_to_md(inner, Some(&ctx.slug));
                if text.is_empty() {
                    continue;
                }
                if ctx.in_bib {
                    let trimmed = text.trim_end();
                    if trimmed.ends_with(':') || trimmed.ends_with('：') || BOLD_ONLY_RE.is_match(text.trim()) {
                        ctx.out.push(String::new());
                        ctx.out.push(escape_leading_hash(&text));
                    } else if super::pycompat::has_plain_year(&text) {
                        ctx.bib_entries.push((text, ctx.bib_section.clone()));
                    } else {
                        ctx.out.push(String::new());
                        ctx.out.push(escape_leading_hash(&text));
                    }
                } else {
                    ctx.out.push(String::new());
                    ctx.out.push(escape_leading_hash(&text));
                }
            }
            "blockquote" => {
                let mut sub = Ctx::new(&ctx.slug);
                let prepared = split_br_lines(inner);
                render_blocks(&super::extract_blocks_raw(&prepared), &mut sub, false);
                let body = sub.out.join("\n").trim().replace(BR_MARK, "\n");
                let body = BLANK_RUN_RE.replace_all(&body, "\n\n").to_string();
                // 引块末尾的空行不承载内容（`<br />` 收尾/尾空段）：落盘不写尾部 `>`。
                // 否则 R 侧尾 `<br />` 与 C 块边界各发一个 `>`（logic-informal 判例）。
                let body = body.trim_end_matches('\n').to_string();
                if !body.is_empty() {
                    ctx.out.push(String::new());
                    for ln in body.split('\n') {
                        let mut line = ln.to_string();
                        if line.starts_with(' ') && !line.trim().is_empty() && !LIST_LINE_RE.is_match(&line) {
                            line = line.trim_start().to_string();
                        }
                        if line.trim().is_empty() {
                            ctx.out.push(">".to_string());
                        } else {
                            ctx.out.push(format!("> {line}"));
                        }
                    }
                }
            }
            "table" => {
                ctx.out.push(String::new());
                // 还原开标签属性（class/id）：方表分支按 inner 生成 `<table>` 会丢属性，
                // 特殊表保留 HTML 时属性必须原样（B3.1 往返不动点，sign-language-semantics 判例）。
                ctx.out.push(table_to_md(
                    &format!("<table{}>{inner}</table>", b.attrs),
                    Some(&ctx.slug),
                ));
            }
            "figure" => {
                ctx.out.push(String::new());
                ctx.out.push(figure_to_md(inner, &ctx.slug));
            }
            "ul" | "ol" => {
                if ctx.in_bib {
                    for it in LI_SPLIT_RE.split(inner).skip(1) {
                        let it = LI_TAIL_RE.replace(it.trim(), "");
                        let it = NESTED_LIST_RE.replace_all(&it, "");
                        let text = inline_to_md(&it, Some(&ctx.slug));
                        if !text.is_empty() {
                            ctx.bib_entries.push((text, ctx.bib_section.clone()));
                        }
                    }
                } else {
                    ctx.out.push(String::new());
                    let stripped = strip_outer_list_once(inner);
                    ctx.out.push(list_to_md(&stripped, t == "ol", Some(&ctx.slug), 0));
                }
            }
            "dl" => render_dl(inner, ctx),
            "pre" => {
                let code = unescape(&TAG_RE.replace_all(inner, ""));
                ctx.out.push(String::new());
                ctx.out.push(format!("```\n{}\n```", code.trim_matches('\n')));
            }
            "bib-container" => {
                render_blocks(&super::extract_blocks_raw(inner), ctx, true);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(ty: &str, inner: &str) -> RawBlock {
        RawBlock {
            ty: ty.to_string(),
            attrs: String::new(),
            inner: inner.to_string(),
        }
    }

    #[test]
    fn heading_and_paragraph() {
        let mut ctx = Ctx::new("x");
        render_blocks(&[block("h2", "Title"), block("p", "Body")], &mut ctx, false);
        assert_eq!(ctx.out, vec!["", "## Title", "", "Body"]);
    }

    #[test]
    fn blockquote_lines_and_br() {
        let mut ctx = Ctx::new("x");
        render_blocks(&[block("blockquote", "<p>a<br/>b</p>")], &mut ctx, false);
        assert_eq!(ctx.out, vec!["", "> a", "> b"]);
    }

    #[test]
    fn list_dispatch() {
        let mut ctx = Ctx::new("x");
        render_blocks(&[block("ul", "<ul><li>a</li><li>b</li></ul>")], &mut ctx, false);
        assert_eq!(ctx.out, vec!["", "- a\n- b"]);
    }

    #[test]
    fn leading_hash_escaped() {
        assert_eq!(escape_leading_hash("# x"), "\\# x");
        assert_eq!(escape_leading_hash("1. x"), "1\\. x");
        assert_eq!(escape_leading_hash("1.x"), "1.x");
    }

    #[test]
    fn escape_leading_hash_non_hash_untouched() {
        // 对齐 Python test_escape_leading_hash_non_hash_untouched
        assert_eq!(escape_leading_hash("普通正文"), "普通正文");
        assert_eq!(escape_leading_hash(""), "");
    }

    fn render_html(html: &str, slug: &str) -> String {
        let mut ctx = Ctx::new(slug);
        render_blocks(&crate::yuanwen::extract_blocks_raw(html), &mut ctx, false);
        ctx.out.join("\n")
    }

    #[test]
    fn preamble_rendered() {
        // 对齐 Python test_preamble_rendered
        let blocks =
            crate::yuanwen::extract_blocks_raw(r#"<div id="preamble"><p>Intro paragraph here.</p></div><p>body</p>"#);
        let mut ctx = Ctx::new("t");
        render_blocks(&blocks, &mut ctx, false);
        let text = ctx.out.join("\n");
        assert!(text.contains("Intro paragraph here."), "{text}");
    }

    #[test]
    fn in_bib_resets_at_next_heading() {
        // 对齐 Python test_in_bib_resets_at_next_heading
        let html = concat!(
            "<h2><a id=\"Bib\">Bibliography</a></h2>",
            "<ul><li>Entry One 2001, Book.</li></ul>",
            "<h2>Other Internet Resources</h2>",
            "<p>[Please contact the author.]</p>",
            "<h2>Related Entries</h2>",
            "<p>related stuff here</p>",
        );
        let blocks = crate::yuanwen::extract_blocks_raw(html);
        let mut ctx = Ctx::new("t");
        render_blocks(&blocks, &mut ctx, false);
        let text = ctx.out.join("\n");
        assert!(text.contains("Please contact the author"), "{text}");
        assert!(text.contains("related stuff here"), "{text}");
        let entries: Vec<&str> = ctx
            .bib_entries
            .iter()
            .filter(|(t, _)| t.contains("Entry One"))
            .map(|(t, _)| t.as_str())
            .collect();
        assert_eq!(entries, vec!["Entry One 2001, Book."]);
    }

    #[test]
    fn bib_lead_in_sentence_stays_paragraph() {
        // 对齐 Python test_bib_lead_in_sentence_stays_paragraph
        let html = concat!(
            "<h2>Bibliography</h2>",
            "<h3>More Readings</h3>",
            "<p>Among standard treatments, see Quine 1982 and in:</p>",
            "<ul><li>Buss, Samuel R., 1998, Proof Theory.</li></ul>",
        );
        let blocks = crate::yuanwen::extract_blocks_raw(html);
        let mut ctx = Ctx::new("t");
        render_blocks(&blocks, &mut ctx, false);
        let text = ctx.out.join("\n");
        assert!(text.contains("Among standard treatments"), "{text}");
        assert!(
            ctx.bib_entries.iter().all(|(t, _)| !t.contains("Among")),
            "{:?}",
            ctx.bib_entries
        );
        let entries: Vec<&str> = ctx
            .bib_entries
            .iter()
            .filter(|(t, _)| t.contains("Buss"))
            .map(|(t, _)| t.as_str())
            .collect();
        assert_eq!(entries, vec!["Buss, Samuel R., 1998, Proof Theory."]);
    }

    #[test]
    fn display_math_gap_block() {
        // 对齐 Python test_display_math_gap_block
        let blocks = crate::yuanwen::extract_blocks_raw("<p>text before</p> \\[\\tag{27} x = y\\] <p>after</p>");
        let kinds = blocks.iter().filter(|b| b.ty == "p").count();
        assert_eq!(kinds, 3);
        let mut ctx = Ctx::new("t");
        render_blocks(&blocks, &mut ctx, false);
        assert!(ctx.out.join("\n").contains("tag{27}"));
    }

    #[test]
    fn blockquote_keeps_gap_math_and_lists() {
        // 对齐 Python test_blockquote_keeps_gap_math_and_lists
        let html = r"<p>given by</p>\[\tau_1 = x\]<p>after</p><ul><li>plain li with \(y\)</li></ul>";
        let text = render_html(html, "t");
        assert!(text.contains(r"$$\tau_1 = x$$"), "{text}");
        assert!(text.contains("plain li with $y$"), "{text}");
    }

    #[test]
    fn figure_keeps_caption_formula() {
        // 对齐 Python test_figure_keeps_caption_formula
        let html = r#"<div class="figure"><table><tr><td>\(a\)</td></tr></table><p><span class="figlabel">Table 2:</span> a \(2 \times 2\) table</p></div>"#;
        let text = render_html(html, "t");
        assert!(text.contains(r"2 \times 2"), "{text}");
    }

    #[test]
    fn figure_caption_not_duplicated() {
        // 对齐 Python test_figure_caption_not_duplicated
        let html = r#"<div class="figure" id="f1"><p><strong>Theory A</strong></p><p class="center"><span class="figlabel">Figure 1.</span></p></div>"#;
        let text = render_html(html, "t");
        assert_eq!(text.matches("Figure 1.").count(), 1, "{text}");
        assert!(text.find("Theory A") < text.find("Figure 1."), "{text}");
    }

    #[test]
    fn h5_heading_rendered() {
        // 对齐 Python test_h5_heading_rendered
        let html = "<h4>2.1 x</h4><p>body</p><h5>Bundle theory</h5><p>y</p>";
        let text = render_html(html, "t");
        assert!(text.contains("##### Bundle theory"), "{text}");
    }

    #[test]
    fn nested_table_cells_and_passthrough() {
        // 对齐 Python test_nested_table_cells_not_lost 与 test_nested_table_html_passthrough
        let html = concat!(
            "<table><tr><td>outer</td>",
            "<td>inner<table><tr><td>x</td><td>y</td></tr></table></td>",
            "<td>\\(z\\)</td></tr></table>",
        );
        let text = render_html(html, "t");
        assert!(text.contains("outer"), "{text}");
        assert!(text.contains('x'), "{text}");
        assert!(text.contains("$z$"), "{text}");
        assert!(text.contains("<table>"), "{text}");
        assert!(!text.contains("（嵌套表："), "{text}");
    }

    #[test]
    fn pdf_comment_toggles_stripped() {
        // 对齐 Python test_pdf_comment_toggles_stripped
        let html = concat!(
            "<div class=\"figure\">",
            "<!--pdf include <table id=\"x\"><tr><td>pdf</td></tr></table> pdf include-->",
            "<p>caption \\(c\\)</p></div>",
        );
        let text = render_html(&crate::yuanwen::strip_closed_comments(html), "t");
        assert!(text.contains("$c$"), "{text}");
        assert!(!text.contains("pdf"), "{text}");
    }

    #[test]
    fn blockquote_br_keeps_line_structure() {
        // 对齐 Python test_blockquote_br_keeps_line_structure
        let html = concat!(
            "<blockquote><p>All <i>A</i>s are <i>B</i>s.<br />",
            "<i>a</i> is an <i>A</i>.<br />Hence, <i>a</i> is a <i>B</i>.</p></blockquote>",
        );
        let text = render_html(html, "t");
        assert!(
            text.contains("> All *A*s are *B*s.\n> *a* is an *A*.\n> Hence, *a* is a *B*."),
            "{text}"
        );
    }

    #[test]
    fn blockquote_br_bare_text_lines() {
        // 对齐 Python test_blockquote_br_bare_text_lines
        let html = "<blockquote>96 per cent speak Dutch and French.<br />Louise is Flemish.</blockquote>";
        let text = render_html(html, "t");
        assert!(
            text.contains("> 96 per cent speak Dutch and French.\n> Louise is Flemish."),
            "{text}"
        );
    }

    #[test]
    fn br_keeps_nbsp_indentation() {
        // 对齐 Python test_br_keeps_nbsp_indentation
        let html = "<blockquote><p>line one,&nbsp;&nbsp;Thou<br />&nbsp;&nbsp;next line</p></blockquote>";
        let text = render_html(html, "t");
        assert!(
            text.contains("> line one,\u{00a0}\u{00a0}Thou\n> \u{00a0}\u{00a0}next line"),
            "{text}"
        );
    }

    #[test]
    fn br_outside_blockquote_unchanged() {
        // 对齐 Python test_br_outside_blockquote_unchanged
        assert_eq!(inline_to_md("a<br />b", None), "a b");
        let html = "<blockquote><ul><li>a<br />b</li></ul></blockquote>";
        let text = render_html(html, "t");
        assert!(text.contains("- a b"), "{text}");
    }

    #[test]
    fn unclosed_p_does_not_swallow_sections() {
        // 对齐 Python test_unclosed_p_does_not_swallow_sections
        let html = concat!(
            "<p>para without close.",
            "<h2><a id=\"s1\">1. First Section</a></h2>",
            "<p>section one body.</p>",
            "<h2><a id=\"s2\">2. Second Section</a></h2>",
            "<p>section two body.</p>",
        );
        let text = render_html(html, "t");
        assert!(text.contains("para without close."), "{text}");
        assert!(text.contains("section one body."), "{text}");
        assert!(text.contains("section two body."), "{text}");
    }

    #[test]
    fn li_table_indented_md_table() {
        // 对齐 Python test_li_table_indented_md_table
        let html = concat!(
            "<ul><li>rule text",
            "<table><tr><td>a</td><td>b</td></tr>",
            "<tr><td>1</td><td>2</td></tr></table>",
            "trailing</li></ul>",
        );
        let text = render_html(html, "t");
        assert!(text.contains("- rule text"), "{text}");
        assert!(text.contains("\n  | a | b |"), "{text}");
        assert!(text.contains("\n  | --- | --- |"), "{text}");
        assert!(text.contains("\n\n  trailing"), "{text}");
        assert!(!text.contains("<table"), "{text}");
    }

    #[test]
    fn dd_table_emitted() {
        // 对齐 Python test_dd_table_emitted
        let html = "<dl><dt>term</dt><dd>def text<table><tr><td>x</td></tr></table>after</dd></dl>";
        let text = render_html(html, "t");
        assert!(text.contains("def text"), "{text}");
        assert!(text.contains("| x |"), "{text}");
        assert!(!text.contains("<table"), "{text}");
    }

    #[test]
    fn bib_li_table_kept() {
        // 对齐 Python test_bib_li_table_kept
        let html = concat!(
            "<h2>References</h2><ul><li>Author, <i>Book</i>",
            "<table><tr><td>(a)</td><td>edition one</td></tr></table></li></ul>",
        );
        let blocks = crate::yuanwen::extract_blocks_raw(html);
        let mut ctx = Ctx::new("t");
        render_blocks(&blocks, &mut ctx, false);
        let keys = crate::yuanwen::citations::build_cite_keys(&ctx.bib_entries, Some("t"), true);
        assert!(
            keys.iter().any(|k| k.text.contains("<table>")),
            "{:?}",
            keys.iter().map(|k| &k.text).collect::<Vec<_>>()
        );
    }

    #[test]
    fn dd_leading_hash_escaped() {
        // 对齐 Python test_dd_leading_hash_escaped
        let html = r#"<dl class="sentag"><dt>b.</dt><dd># Absolument! Et elle ira.</dd></dl>"#;
        let text = render_html(html, "disjunction");
        assert!(text.contains(r"\# Absolument! Et elle ira."), "{text}");
    }

    #[test]
    fn hash_tight_no_space_escaped() {
        // 对齐 Python test_hash_tight_no_space_escaped
        let html = "<p>#Absolument! Et ils étudient même les deux.</p>";
        let text = render_html(html, "disjunction");
        assert!(text.contains(r"\#Absolument"), "{text}");
    }

    #[test]
    fn nested_dl_trailing_paragraphs_kept() {
        // 对齐 Python test_nested_dl_trailing_paragraphs_kept
        let inner = concat!(
            "<dd>Coincidental conditional: two interpretations:",
            "<dl class=\"sentag\"><dt>(i)</dt><dd>weak reading.</dd>",
            "<dt>(ii)</dt><dd>strong reading, merely coinciding.</dd></dl>",
            "</dd></dl><p>In neither case is there any implicative relation.</p>",
            "<p>Avicenna used both definitions of coincidental conditionals.</p></dd>",
            "<dt>(2)</dt><dd>Disjunctive conditional.</dd>",
        );
        let mut ctx = Ctx::new("probe");
        render_blocks(&[block("dl", inner)], &mut ctx, false);
        let out = ctx.out.join("\n");
        assert!(
            out.contains("In neither case is there any implicative relation"),
            "{out}"
        );
        assert!(out.contains("Avicenna used both definitions"), "{out}");
        assert!(out.contains("Disjunctive conditional"), "{out}");
    }

    #[test]
    fn wellformed_dl_no_extra_output() {
        // 对齐 Python test_wellformed_dl_no_extra_output
        let mut ctx = Ctx::new("probe");
        render_blocks(&[block("dl", "<dt>term</dt><dd>definition</dd>")], &mut ctx, false);
        let out = ctx.out.join("\n");
        assert!(!out.contains("定义"), "{out}");
        assert_eq!(out.matches("**term**").count(), 1, "{out}");
        assert_eq!(out.matches("definition").count(), 1, "{out}");
    }

    #[test]
    fn gap_with_nested_dt_not_duplicated() {
        // 对齐 Python test_gap_with_nested_dt_not_duplicated
        let inner = "<dd>a<dl><dt>x</dt><dd>b</dd></dl></dd><dt>orphan</dt><dd>c</dd>";
        let mut ctx = Ctx::new("probe");
        render_blocks(&[block("dl", inner)], &mut ctx, false);
        let out = ctx.out.join("\n");
        assert_eq!(out.matches("orphan").count(), 1, "{out}");
    }

    #[test]
    fn unclosed_dt_keeps_text() {
        // 对齐 Python test_unclosed_dt_keeps_text
        let html =
            "<dl class=\"sentag tag3em\">\n<dt id=\"ex1\">(1)\n<dd>John is down by the bank of the river.</dd>\n</dl>";
        let out = render_html(html, "probe");
        assert!(out.contains("**(1)**"), "{out}");
        assert!(out.contains("John is down by the bank of the river."), "{out}");
    }

    #[test]
    fn unclosed_dd_keeps_text() {
        // 对齐 Python test_unclosed_dd_keeps_text
        let html =
            "<dl class=\"sentag tag4em\">\n<dt>(2)</dt>\n<dd>We control \\(X\\) if we have a reasonable chance.\n</dl>";
        let out = render_html(html, "probe");
        assert!(out.contains("**(2)**"), "{out}");
        assert!(out.contains("reasonable chance"), "{out}");
    }

    #[test]
    fn wellformed_dl_optional_tags_unchanged() {
        // 对齐 Python test_wellformed_unchanged
        let out = render_html("<dl><dt>(a)</dt><dd>alpha</dd></dl>", "probe");
        assert_eq!(out.matches("**(a)**").count(), 1, "{out}");
        assert_eq!(out.matches("alpha").count(), 1, "{out}");
    }

    #[test]
    fn nested_dl_body_untouched() {
        // 对齐 Python test_nested_dl_body_untouched
        let html = "<dl><dt>A</dt><dd>outer<dl><dt>B</dt><dd>inner</dd></dl>tail</dd></dl>";
        let out = render_html(html, "probe");
        assert!(out.contains("outer"), "{out}");
        assert!(out.contains("inner"), "{out}");
        assert!(out.contains("tail"), "{out}");
    }

    #[test]
    fn blockquote_trailing_blank_not_emitted() {
        // logic-informal 判例：引块以 `<br />` 收尾时不落盘尾部 `>`。
        let out = render_html("<blockquote><p>a</p><br /></blockquote>", "t");
        assert!(out.contains("> a"), "{out}");
        assert!(!out.trim_end().ends_with('>'), "{out}");
    }

    #[test]
    fn figlabel_inside_table_uses_entity_stars() {
        // zeno-elea 判例：figlabel 落在 figure 内的原始 HTML 表格行内，
        // 星号须与表格消毒同形（`&#42;`）。
        let html = "<div class=\"figure\"><table class=\"cellpad-small-dense\"><tr><td><table><tr><td>x</td></tr></table><p class=\"center\"><span class=\"figlabel\">Diagram 2</span></p></td></tr></table></div>";
        let out = render_html(html, "probe");
        assert!(out.contains("&#42;Diagram 2&#42;"), "{out}");
        assert!(!out.contains("*Diagram 2*"), "{out}");
    }
}
