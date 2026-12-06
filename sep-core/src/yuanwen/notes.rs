//! 脚注定义（自 `tools/yuanwen.py::convert_notes` 迁移）。
//!
//! notes.html → `[^note-N]: …` 列表；按 `id="note-N"` 锚点切段，
//! 间隙裸内容（dl、表格、无 p 包装公式）原样保留。

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use std::sync::LazyLock;

use super::extract_blocks_raw;
use super::inline::inline_to_md;
use super::render::{Ctx, render_blocks};
use super::{protect_cross_block_math, restore_cross_block_math, strip_closed_comments};
use crate::html_entities::unescape;
use crate::parser::{HEAD_RE, TAIL_RE};

static NOTE_ANCHOR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<(?:a|div|p|li|dt|dd)\b[^>]*\bid="(note-[A-Za-z0-9_-]+)"[^>]*>"#).unwrap());
static NOTES_TITLE_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?is)<h[1-4][^>]*>(?:(?!</h[1-4]>).)*?</h[1-4]>").unwrap());
static BACKLINK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)<a\b[^>]*\bhref="index\.html#[^"]*"[^>]*>\s*(?:\d+\.?|\^)?\s*</a>"#).unwrap());
static ID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)\bid="(note-[A-Za-z0-9_-]+)""#).unwrap());
static NM_RE: LazyLock<Regex> = LazyLock::new(|| {
    // 兼容两种回链：`<a href="index.html#note-1">` 与 SEP 实际的
    // `<a name="complex" href="index.html#note-complex">`（name 在 href 前）。
    Regex::new(r#"(?i)^\s*<a\b[^>]*\bhref="index\.html#(note-[A-Za-z0-9_-]+)"[^>]*>\s*\d*\.?\s*</a>"#).unwrap()
});
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static NOTES_WORD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bnotes?\b").unwrap());

fn replace_first(re: &Regex, s: &str, repl: &str) -> String {
    match re.find(s) {
        Some(m) => format!("{}{}{}", &s[..m.start()], repl, &s[m.end()..]),
        None => s.to_string(),
    }
}

fn render_note_inner(inner: &str, slug: &str) -> String {
    let inner = replace_first(&BACKLINK_RE, inner, "");
    let mut ctx = Ctx::new(slug);
    render_blocks(&extract_blocks_raw(&inner), &mut ctx, false);
    ctx.out.join("\n").trim().to_string()
}

fn notes_gap_defs(gap: &str, slug: &str) -> Vec<String> {
    let mut out = Vec::new();
    for b in extract_blocks_raw(gap) {
        if b.ty == "p" {
            let txt = inline_to_md(&b.inner, Some(slug));
            if !txt.is_empty() {
                out.push(txt);
            }
        } else {
            let mut ctx = Ctx::new(slug);
            render_blocks(std::slice::from_ref(&b), &mut ctx, false);
            let body = ctx.out.join("\n").trim().to_string();
            if !body.is_empty() {
                out.push(body);
            }
        }
    }
    out
}

/// notes.html → `[^note-N]: …` 列表。
pub fn convert_notes(html: &str, slug: &str) -> Vec<String> {
    let article = match (HEAD_RE.find(html), TAIL_RE.find(html)) {
        (Some(m), Some(e)) if m.end() <= e.start() => html[m.end()..e.start()].to_string(),
        _ => html.to_string(),
    };
    let mut article = strip_closed_comments(&article);
    // 页首 500 字符内的 Notes 标题丢弃（避免双标题）。
    if let Ok(Some(m0)) = NOTES_TITLE_RE.find(&article)
        && m0.start() < 500
    {
        let htext = TAG_RE.replace_all(m0.as_str(), "");
        if NOTES_WORD_RE.is_match(&unescape(htext.as_ref())) {
            article = format!("{}{}", &article[..m0.start()], &article[m0.end()..]);
        }
    }
    let (article, stash) = protect_cross_block_math(&article);
    let mut defs: Vec<String> = Vec::new();
    let marks: Vec<(usize, String)> = NOTE_ANCHOR_RE
        .captures_iter(&article)
        .filter_map(|c| {
            let m = c.get(0)?;
            let key = c.get(1)?.as_str().to_string();
            Some((m.start(), key))
        })
        .collect();
    if !marks.is_empty() {
        let mut pos = 0usize;
        for (j, (start, key)) in marks.iter().enumerate() {
            let end = marks.get(j + 1).map_or(article.len(), |x| x.0);
            if *start < pos {
                continue;
            }
            let gap = &article[pos..*start];
            if !gap.trim().is_empty() {
                defs.extend(notes_gap_defs(gap, slug));
            }
            let body = render_note_inner(&article[*start..end], slug);
            if !body.is_empty() {
                defs.push(format!("[^note-{}]: {body}", key.strip_prefix("note-").unwrap_or(key)));
            }
            pos = end;
        }
        if article[pos..].trim().is_empty() {
            // no tail content
        } else {
            defs.extend(notes_gap_defs(&article[pos..], slug));
        }
    } else {
        for b in extract_blocks_raw(&article) {
            if b.ty == "p" {
                let inner = b.inner.as_str();
                if let Some(idm) = ID_RE.captures(inner) {
                    let key = idm.get(1).map_or("", |m| m.as_str());
                    let body = inline_to_md(&replace_first(&BACKLINK_RE, inner, ""), Some(slug));
                    if !body.is_empty() {
                        defs.push(format!("[^note-{}]: {body}", key.strip_prefix("note-").unwrap_or(key)));
                    }
                } else if let Some(nm) = NM_RE.find(inner) {
                    let caps = NM_RE.captures(inner).unwrap();
                    let key = caps.get(1).map_or("", |m| m.as_str());
                    let body = inline_to_md(&inner[nm.end()..], Some(slug));
                    defs.push(format!("[^note-{}]: {body}", key.strip_prefix("note-").unwrap_or(key)));
                } else {
                    let txt = inline_to_md(inner, Some(slug));
                    if !txt.is_empty() {
                        defs.push(txt);
                    }
                }
            } else {
                let mut ctx = Ctx::new(slug);
                render_blocks(std::slice::from_ref(&b), &mut ctx, false);
                let body = ctx.out.join("\n").trim().to_string();
                if !body.is_empty() {
                    defs.push(body);
                }
            }
        }
    }
    defs.into_iter().map(|d| restore_cross_block_math(&d, &stash)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchored_notes_and_backlink_stripped() {
        let html = r#"<!-- BEGIN ARTICLE HTML --><h2>Notes to X</h2>
<div id="note-1"><p><a href="index.html#ref-1">1.</a> First note.</p></div>
<div id="note-2"><p>Second <em>note</em>.</p></div><!-- END ARTICLE HTML -->"#;
        let defs = convert_notes(html, "x");
        assert_eq!(defs.len(), 2, "{defs:?}");
        assert_eq!(defs[0], "[^note-1]: First note.");
        assert_eq!(defs[1], "[^note-2]: Second *note*.");
    }

    #[test]
    fn sep_named_anchor_form_is_parsed() {
        // SEP 实际形态：name 在 href 前，href 指向 index.html#note-<key>。
        let html = r#"<!-- BEGIN ARTICLE HTML --><p>
 <a name="complex" href="index.html#note-complex">1.</a>
 The phrase &ldquo;doctrinal complex&rdquo; was used by Gilson.</p><!-- END ARTICLE HTML -->"#;
        let defs = convert_notes(html, "x");
        assert_eq!(defs.len(), 1, "{defs:?}");
        assert!(defs[0].starts_with("[^note-complex]: "), "{defs:?}");
        assert!(defs[0].contains("doctrinal complex"), "{defs:?}");
    }

    #[test]
    fn gap_defs_are_kept() {
        let html = r#"<!-- BEGIN ARTICLE HTML --><p>loose</p><div id="note-1"><p>a</p></div><!-- END ARTICLE HTML -->"#;
        let defs = convert_notes(html, "x");
        assert!(defs.iter().any(|d| d.contains("loose")), "{defs:?}");
    }
}
