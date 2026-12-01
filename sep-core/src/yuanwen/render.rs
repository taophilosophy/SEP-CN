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

static REF_HEAD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(references|bibliography)$").unwrap());
static BR_LINE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[ \t\r\n\f\v]*<br\s*/?>[ \t\r\n\f\v]*").unwrap());
static KEEP_OPEN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<(table|ul|ol|dl|pre)\b").unwrap());
static FIGLABEL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)<span class="figlabel">(.*?)</span>"#).unwrap());
static DT_DD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<dt[^>]*>(.*?)</dt>|<dd[^>]*>(.*?)</dd>").unwrap()
});
static P_SPLIT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)</?p\b[^>]*>").unwrap());
static DL_STRIP_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)</?(?:dl|dt|dd)\b[^>]*>").unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static BOLD_ONLY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\*\*[^*]+\*\*$").unwrap());
static LIST_LINE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:[-*+]|\d+[.)])\s").unwrap());
static BLANK_RUN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n{2,}").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static LI_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<li[^>]*>").unwrap());
static LI_TAIL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)</li>\s*$").unwrap());
static NESTED_LIST_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<ul[^>]*>.*</ul>|<ol[^>]*>.*</ol>").unwrap());
static GAP_DT_DD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<(?:dt|dd)\b").unwrap());
static OUTER_LIST_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^<(?:ul|ol)[^>]*>|</(?:ul|ol)>\s*$").unwrap());
static DL_DT_RE: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r"(?is)<dt([^>]*)>((?:(?!</?(?:dt|dd)\b).)*?)(?=<dd\b|</dl>|\z)").unwrap()
});
static DL_DD_RE: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r"(?is)<dd([^>]*)>((?:(?!</?(?:dt|dd)\b).)*?)(?=</dl>|\z)").unwrap()
});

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
        let tag = caps
            .get(1)
            .map_or("", |x| x.as_str())
            .to_lowercase();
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

fn rewrite_fancy(s: &str, re: &FancyRegex, build: impl Fn(&fancy_regex::Captures) -> String) -> String {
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
        body = body.replace(&format!("\x17{i}\x17"), &format!("*{lab}*"));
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
                    if trimmed.ends_with(':')
                        || trimmed.ends_with('：')
                        || BOLD_ONLY_RE.is_match(text.trim())
                    {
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
                if !body.is_empty() {
                    ctx.out.push(String::new());
                    for ln in body.split('\n') {
                        let mut line = ln.to_string();
                        if line.starts_with(' ')
                            && !line.trim().is_empty()
                            && !LIST_LINE_RE.is_match(&line)
                        {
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
                ctx.out.push(table_to_md(inner, Some(&ctx.slug)));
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
                    ctx.out
                        .push(list_to_md(&stripped, t == "ol", Some(&ctx.slug), 0));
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
}
