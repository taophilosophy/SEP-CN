//! 脚注定义（自 `tools/yuanwen.py::convert_notes` 迁移）。
//!
//! notes.html → `[^note-N]: …` 列表；按 `id="note-N"` 锚点切段，
//! 间隙裸内容（dl、表格、无 p 包装公式）原样保留。

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;

use super::extract_blocks_raw;
use super::inline::inline_to_md;
use super::render::{Ctx, render_blocks};
use super::{protect_cross_block_math, restore_cross_block_math, strip_closed_comments};
use crate::html_entities::unescape;
use crate::parser::{HEAD_RE, TAIL_RE};

static NOTE_ANCHOR_RE: LazyLock<Regex> = LazyLock::new(|| {
    // 定义块锚点：id/name 可为 note-*、supplement-*、*-noteN（SEP 各 supplement 变体）。
    // 另有 `<a id="note-N">N.</a>` 形态（common-knowledge 的 note-24 起），必须与
    // `<div id="note-N">` 同等切段，否则落在 gap 里被当普通正文丢掉定义。
    Regex::new(
        r#"(?i)(?:<(?:div|p|li|dt|dd)\b[^>]*\b(?:id|name)="(note-[A-Za-z0-9_-]+|supplement-[A-Za-z0-9_-]+|[A-Za-z0-9]+-note[A-Za-z0-9_-]*)"[^>]*>|<a\b[^>]*\bid="(note-[A-Za-z0-9_-]+)"[^>]*>)"#,
    )
    .unwrap()
});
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
static SUP_A_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)^\s*<a\b([^>]*)>\s*\d*\.?\s*</a>"#).unwrap());
static ATTR_NAME_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)\bname="([^"]+)""#).unwrap());
static ATTR_HREF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)\bhref="([^"]+)""#).unwrap());
static ATTR_ID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)\bid="([^"]+)""#).unwrap());
/// mark 段内出现 supplement 回链块的起点（`<p><a name/id=... href=...>`）。
static SUP_START_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<p\b[^>]*>\s*<a\b[^>]*\b(?:name|id)="[^"]+""#).unwrap());
static NOTE_DIV_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)<div\b[^>]*\bid="note-(\d+)""#).unwrap());
static ANY_ANCHOR_ATTR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)\b(?:id|name)="([^"]+)""#).unwrap());

/// 上游 notes.html 中任意锚点 → 所在脚注定义 `<div id="note-N">` 的 N。
///
/// 例：`evil/notes.html` 的 `<a name="alternate">` 位于 note-2 内，
/// `natural-deduction/notes.html` 的 `<div id="note24figa">` 位于 note-24 内。
/// 供补充件把 `notes.html#alternate` 这类子锚点归一到所属脚注，避免生成
/// 不存在的 `#fn-note-alternate`／`#fn-note-note24figa`。
pub fn anchor_footnote_map(html: &str) -> HashMap<String, u32> {
    let mut map = HashMap::new();
    let starts: Vec<(usize, u32)> = NOTE_DIV_RE
        .captures_iter(html)
        .filter_map(|c| {
            let m0 = c.get(0)?;
            let n = c.get(1)?.as_str().parse::<u32>().ok()?;
            Some((m0.start(), n))
        })
        .collect();
    for (i, (start, n)) in starts.iter().enumerate() {
        let end = starts.get(i + 1).map_or(html.len(), |(s, _)| *s);
        for c in ANY_ANCHOR_ATTR_RE.captures_iter(&html[*start..end]) {
            if let Some(attr) = c.get(1) {
                map.entry(attr.as_str().to_string()).or_insert(*n);
            }
        }
    }
    // 旧式 notes（如 logic-normative）没有 `<div id="note-N">` 包裹：
    // `<p id="origref13">` 紧接 `<a href="index.html#ref-12" id="note-12">`。
    // 未由 div 归属的任意锚点按文档顺序落到其后的首个 `note-N` 锚点。
    let attrs: Vec<(usize, String)> = ANY_ANCHOR_ATTR_RE
        .captures_iter(html)
        .filter_map(|c| {
            let m0 = c.get(0)?;
            let v = c.get(1)?.as_str().to_string();
            Some((m0.start(), v))
        })
        .collect();
    let note_targets: Vec<(usize, u32)> = attrs
        .iter()
        .filter_map(|(pos, v)| {
            let n = v.strip_prefix("note-")?.parse::<u32>().ok()?;
            Some((*pos, n))
        })
        .collect();
    for (pos, v) in &attrs {
        if map.contains_key(v) {
            continue;
        }
        if let Some((_, n)) = note_targets.iter().find(|(p, _)| p >= pos) {
            map.insert(v.clone(), *n);
        }
    }
    map
}

/// 只有指向**其他 html 文件**的回链才是 supplement 回链；`index.html#ref-*`／
/// `index.html#note-*` 是本 mark 块内的回链，不能切分掉。
fn is_cross_file_backlink(tag: &str) -> bool {
    let lower = tag.to_ascii_lowercase();
    let Some(pos) = lower.find("href=\"") else {
        return false;
    };
    let rest = &lower[pos + 6..];
    let Some(end) = rest.find('"') else {
        return false;
    };
    let href = &rest[..end];
    href.contains(".html#") && !href.starts_with("index.html#")
}

/// supplement notes.html 的回链形态：`<a name="sup1" href="正文.html#note-1">`
/// 或 `<a id="supp4-note1" href="...">`；定义键取 name／id，不是 href 锚点。
fn supplement_note_link(inner: &str) -> Option<(String, usize)> {
    let caps = SUP_A_RE.captures(inner)?;
    let whole = caps.get(0)?;
    let attrs = caps.get(1).map_or("", |m| m.as_str());
    let label = ATTR_NAME_RE
        .captures(attrs)
        .or_else(|| ATTR_ID_RE.captures(attrs))?
        .get(1)?
        .as_str();
    let href = ATTR_HREF_RE.captures(attrs)?.get(1)?.as_str();
    if href.to_ascii_lowercase().starts_with("index.html#note-") {
        return None;
    }
    let key = label.strip_prefix("note-").unwrap_or(label);
    Some((key.to_string(), whole.end()))
}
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
            // 主件 marks 之间的 gap 也可能承载 supplement 回链（id="note-*" 与
            // name="sup1" 混排）：仍按键生成定义，不能降级为普通正文。
            if let Some((key, end)) = supplement_note_link(&b.inner) {
                let body = inline_to_md(&b.inner[end..], Some(slug));
                if !body.is_empty() {
                    out.push(format!("[^note-{key}]: {body}"));
                }
                continue;
            }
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
            let key = c.get(1).or_else(|| c.get(2))?.as_str().to_string();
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
            // 最后一个 mark 的 end 可能一直延伸到文末，把后续 supplement 回链块
            // 一并吞入；按回链起点切分，尾部仍走 gap 解析。
            let seg = &article[*start..end];
            let supp_pos = SUP_START_RE
                .find(seg)
                .filter(|m| is_cross_file_backlink(&seg[m.start()..]))
                .map(|m| m.start());
            let (note_seg, tail_seg) = match supp_pos {
                Some(p) => (&seg[..p], Some(&seg[p..])),
                None => (seg, None),
            };
            let body = render_note_inner(note_seg, slug);
            if !body.is_empty() {
                defs.push(format!("[^note-{}]: {body}", key.strip_prefix("note-").unwrap_or(key)));
            }
            if let Some(tail) = tail_seg {
                defs.extend(notes_gap_defs(tail, slug));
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
                } else if let Some((key, end)) = supplement_note_link(inner) {
                    let body = inline_to_md(&inner[end..], Some(slug));
                    defs.push(format!("[^note-{key}]: {body}"));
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
    fn supplement_named_anchor_form_is_parsed() {
        // supplement notes.html：href 指正文 #note-N，name 是引用键（sup1）。
        let html = r#"<!-- BEGIN ARTICLE HTML --><p>
 <a href="choice-and-type-theory.html#note-1" name="sup1">1.</a>
 Dependent types were actually first studied in the late 1960s.</p><!-- END ARTICLE HTML -->"#;
        let defs = convert_notes(html, "x");
        assert_eq!(defs.len(), 1, "{defs:?}");
        assert!(defs[0].starts_with("[^note-sup1]: "), "{defs:?}");
        assert!(defs[0].contains("Dependent types"), "{defs:?}");
    }

    #[test]
    fn index_ref_backlink_is_not_split() {
        // natural-deduction 形态：mark 段内的 index.html#ref 回链不能被当 supplement 切走。
        let html = r#"<!-- BEGIN ARTICLE HTML --><div id="note-24"><p><a href="index.html#ref-24" id="int2cl">24.</a> Body text.</p></div><!-- END ARTICLE HTML -->"#;
        let defs = convert_notes(html, "x");
        assert_eq!(defs.len(), 1, "{defs:?}");
        assert!(defs[0].starts_with("[^note-24]: "), "{defs:?}");
        assert!(defs[0].contains("Body text"), "{defs:?}");
    }

    #[test]
    fn div_name_and_supplement_id_marks() {
        let html = r#"<!-- BEGIN ARTICLE HTML --><div name="note-1"><p>a</p></div><div id="supplement-4"><p>b</p></div><!-- END ARTICLE HTML -->"#;
        let defs = convert_notes(html, "x");
        assert!(defs.iter().any(|d| d.starts_with("[^note-1]: ")), "{defs:?}");
        assert!(defs.iter().any(|d| d.starts_with("[^note-supplement-4]: ")), "{defs:?}");
    }

    #[test]
    fn anchor_id_supplement_link() {
        let html = r#"<!-- BEGIN ARTICLE HTML --><div id="note-1"><p>main</p></div><p>
<a href="content-mathematics.html#note-supp4-1" id="supp4-note1">1.</a> Godel note.</p><!-- END ARTICLE HTML -->"#;
        let defs = convert_notes(html, "x");
        assert!(defs.iter().any(|d| d.starts_with("[^note-supp4-note1]: ")), "{defs:?}");
    }

    #[test]
    fn sup_href_variant() {
        let html = r#"<!-- BEGIN ARTICLE HTML --><p>
 <a href="supplement.html#supnote-1" name="sup1">1</a> geometry note.</p><!-- END ARTICLE HTML -->"#;
        let defs = convert_notes(html, "x");
        assert!(defs.iter().any(|d| d.starts_with("[^note-sup1]: ")), "{defs:?}");
    }

    #[test]
    fn gap_supplement_links_become_defs() {
        // 主件 id="note-*" marks 与 supplement name= 回链混排：后者在 gap 里也要成定义。
        let html = r#"<!-- BEGIN ARTICLE HTML --><div id="note-1"><p>main</p></div><p>
 <a name="A2-1" href="app2.html#note-A2-1">1.</a> Appendix note.</p><!-- END ARTICLE HTML -->"#;
        let defs = convert_notes(html, "x");
        assert!(defs.iter().any(|d| d.starts_with("[^note-1]: ")), "{defs:?}");
        assert!(defs.iter().any(|d| d.starts_with("[^note-A2-1]: ")), "{defs:?}");
    }

    #[test]
    fn arbitrary_anchor_maps_to_enclosing_note() {
        let html = r#"<div id="note-2"><p>See <a href="alternate.html" name="alternate">alt</a></p></div>
<div id="note-24"><p>x</p><div id="note24figa"><p>fig</p></div></div>"#;
        let map = anchor_footnote_map(html);
        assert_eq!(map.get("alternate"), Some(&2));
        assert_eq!(map.get("note24figa"), Some(&24));
    }

    #[test]
    fn gap_defs_are_kept() {
        let html = r#"<!-- BEGIN ARTICLE HTML --><p>loose</p><div id="note-1"><p>a</p></div><!-- END ARTICLE HTML -->"#;
        let defs = convert_notes(html, "x");
        assert!(defs.iter().any(|d| d.contains("loose")), "{defs:?}");
    }
}
