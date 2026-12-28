//! B3.2 结构账抽取（`specs/053-en-template-audit/bin/article_ledger.py` 迁 Rust）。
//!
//! 从 `html/<slug>/index.html`（补丁后视图）＋`en/<letter>/<slug>.md` 抽正文结构账，
//! 写 `baseline/en-template/article-ledger.json`。逐函数对照 Python 版，字段名、算序
//! 与判据同式（`article::build` 与 `reassemble` 均消费本账）。
//!
//! 说明：Python 版依赖已删的 `tools.yuanwen`（`SUP_MAP`/`SUB_MAP`/`GREEK_UNI` 与
//! `apply_en_patches`）；Rust 侧分别改调 `yuanwen::inline` 的表与 `yuanwen::patches`。

use super::ledger::{stash_nested, table_spans};
use super::page_layout::{B1, E1};
use crate::html_entities::unescape as html_unescape;
use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

const LEDGER_PATH: &str = "baseline/en-template/article-ledger.json";

// ---------------------------------------------------------------- regex 池

static HEAD_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?s)<h([2-6])((?:\s[^>]*)?)>(.*?)</h\1>").unwrap());
static BIB_HEAD_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?s)<h([2-6])([^>]*)>(.*?)</h\1>").unwrap());
static BIB_SCAN_H_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?s)<h([2-6])[^>]*>(.*?)</h\1>|<ul[^>]*>(.*?)</ul>").unwrap());
static GREEK_PAT: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r"\\([A-Za-z]+)|<(em|i)>\s*(?:&([A-Za-z]+);|([\u{0370}-\u{03ff}]))\s*</\2>").unwrap()
});
static ITAL_STAR_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?<![*\w])\*\s*([A-Za-z\u{0370}-\u{03ff}])\s*\*(?!\*)").unwrap());
static MATH_FORMS_RE: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(
        r"(?s)\\\(.*?\\\)|\\\[.*?\\\]|\\begin\{(align\*?|aligned|gather\*?|gathered|multline\*?|equation\*?|eqnarray\*?|displaymath)\}.*?\\end\{\1\}",
    )
    .unwrap()
});
static TOC_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="toc""#).unwrap());
static TOC_END_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r#"</div>\s*(?=<div id="main-text">)"#).unwrap());
static MAIN_TEXT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="main-text">"#).unwrap());
static H2_OR_DIV_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<h2\b|</div>").unwrap());
static ANY_H_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<h[1-6]\b").unwrap());
static BI_START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<h([2-6])[^>]*>|<ul[^>]*>|<ol[^>]*>|<table[^>]*>|<dl[^>]*>|<blockquote[^>]*>|<p>").unwrap()
});
static BLOCK_START_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)</?(?:ul|ol|li|p|table|div|h[2-6]|dl|blockquote)\b|<!--").unwrap());
static ENT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&(#[0-9]+|#[xX][0-9A-Fa-f]+|[A-Za-z][A-Za-z0-9]*);").unwrap());
static MD_DEF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\[\^([^\]\s]+)\]:(.*)$").unwrap());
static LINK_A_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)<a href="([^"]*)">(.*?)</a>"#).unwrap());
static BARE_FRAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9._-]+\.html#.+$").unwrap());
static MATH_INLINE_SPAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\\\(.*?\\\)|\\\[.*?\\\]").unwrap());
static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static DIGIT_BRACKET_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\d+\]").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
static BQ_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<blockquote\b[^>]*>").unwrap());
static H1_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<h1[\s>]").unwrap());
static I_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<i[\s>]").unwrap());
static EM_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<em[\s>]").unwrap());
static GREEK_ENT_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<em>\s*&[A-Za-z]+;\s*</em>").unwrap());
static GREEK_UNI_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<em>\s*[\u{0370}-\u{03ff}]\s*</em>").unwrap());
static GREEK_MACRO_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\(\\[A-Za-z]+\)").unwrap());
static NOTE_A_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<a\b[^>]*href="notes\.html#([^"]+)"[^>]*>(.*?)</a>"#).unwrap());
static SUP_PRE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<sup>\s*(\[)?$").unwrap());
static SUP_POST_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\])?\s*</sup>").unwrap());
static SUP_ENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"&sup([A-Za-z0-9]+);|&sub([A-Za-z0-9]+);").unwrap());
static SUP_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<sup>\s*([^<>]{1,3}?)\s*</sup>|<sub>\s*([^<>]{1,3}?)\s*</sub>").unwrap());
static ACAD_SCOPE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<div id="academic-tools">(.*?)</div>"#).unwrap());
static ACAD_TABLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<table[^>]*>(.*?)</table>").unwrap());
static ACAD_ROW_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<tr>\s*<td[^>]*>(.*?)</td>\s*<td[^>]*>").unwrap());
static ACAD_ICON_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"src="\.\./\.\./symbols/([^"]*)"\s+alt="([^"]*)""#).unwrap());
static REL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<div id="related-entries">.*?<p>(.*?)</p>"#).unwrap());
static REL_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*\|\s*").unwrap());
static REL_ITEM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)<!--<a href="([^"]*)">-->(.*?)<!--</a>-->|<a href="([^"]*)"[^>]*>(.*?)</a>"#).unwrap()
});
static REL_TRAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\|\s*$").unwrap());
static REL_LEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\|").unwrap());
static ACK_DIV_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="acknowledgments">"#).unwrap());
static ACK_H_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<h[2-4][^>]*>(?:\s*<a[^>]*>)?\s*Acknowl").unwrap());
static TABLE_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<table([^>]*)>").unwrap());
static TABLE_CLOSE_TAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</table\s*>\s*$").unwrap());
static TR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<tr[^>]*>(.*?)</tr>").unwrap());
static CELL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<t([hd])([^>]*)>(.*?)</t[hd]>").unwrap());
static COLSPAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"colspan="(\d+)""#).unwrap());
static THEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<thead>(.*?)</thead>").unwrap());
static TR_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<tr").unwrap());
static WRAP_P_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<p>\n(.*?)</p>").unwrap());
static WRAP_LI_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<li>(.*?)</li>").unwrap());
static DOLLAR_INLINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\\\((.*?)\\\)").unwrap());
static ANCHOR_WORD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z]{2,}").unwrap());
static ANCHOR_DROP_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)\\\[[\s\S]*?\\\]|\\\([\s\S]*?\\\)|\$\$[\s\S]*?\$\$|\$[^$\n]*\$|`[^`\n]*`|\[\^[^\]]*\]|<[^>]*>|&[A-Za-z#0-9]+;")
        .unwrap()
});
static LI_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<li([^>]*)>").unwrap());
static UL_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<ul([^>]*)>").unwrap());
static DL_PAIR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<dt([^>]*)>(.*?)</dt>\s*<dd([^>]*)>(.*?)</dd>").unwrap());
static YEAR4_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(1[6-9]\d\d|20\d\d)\b").unwrap());
static REFS_HEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^## References[^\n]*\n").unwrap());
static H2_HASH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^## ").unwrap());
static MD_H3_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{3,6})\s+(.*)$").unwrap());
static MD_LIST_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:[-*+]\s+|\d+[.]\s+)").unwrap());
static ID_ATTR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"id="([^"]*)""#).unwrap());
static HID_ID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bid="([^"]*)""#).unwrap());
static HID_NAME_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<a\s+name="([^"]*)""#).unwrap());
static HID_AID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<a\s+id="([^"]*)""#).unwrap());

fn blank_comments(s: &str) -> String {
    COMMENT_RE
        .replace_all(s, |c: &regex::Captures| " ".repeat(c[0].len()))
        .to_string()
}

fn strip_tags(s: &str) -> String {
    TAG_RE.replace_all(s, "").to_string()
}

fn norm_html(s: &str) -> String {
    WS_RE
        .replace_all(&html_unescape(&strip_tags(s)), " ")
        .trim()
        .to_string()
}

fn is_note_key(key: &str) -> bool {
    let Some(rest) = key.strip_prefix("note-") else {
        return false;
    };
    if rest.is_empty() || rest.chars().any(char::is_whitespace) {
        return false;
    }
    let b = rest.as_bytes();
    if b.len() >= 4 && b[..4].iter().all(u8::is_ascii_digit) {
        let y = &rest[..4];
        let four = y.starts_with("15")
            || y.starts_with("16")
            || y.starts_with("17")
            || y.starts_with("18")
            || y.starts_with("19")
            || y.starts_with("20");
        let boundary = b.len() == 4 || !(b[4].is_ascii_alphanumeric() || b[4] == b'_');
        if four && boundary {
            return false;
        }
    }
    true
}

fn sup_map_has_both_minus() -> bool {
    let s = crate::yuanwen::inline::sup_map();
    let b = crate::yuanwen::inline::sub_map();
    s.get(&'-') == Some(&'⁻') && s.get(&'−') == Some(&'⁻') && b.get(&'-') == Some(&'₋') && b.get(&'−') == Some(&'₋')
}

fn norm_md(s: &str) -> String {
    static LINK_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\[((?:[^\[\]]|\[[^\[\]]*\])*)\]\(((?:[^()\s]|\([^()]*\))*)\)").unwrap());
    static NOTE_REF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\^note-([^\]\s]+)\]").unwrap());
    static FOOT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\^[^\]\s]+\]").unwrap());
    static ESC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\(.)").unwrap());
    let mut t = s.replace("\\*", "\x01");
    t = LINK_RE.replace_all(&t, "$1").to_string();
    t = NOTE_REF_RE.replace_all(&t, "[$1]").to_string();
    t = FOOT_RE.replace_all(&t, "").to_string();
    t = t.replace('*', "");
    t = t.replace('\x01', "*");
    t = ESC_RE.replace_all(&t, "$1").to_string();
    let mut rev: HashMap<char, char> = HashMap::new();
    for (k, v) in crate::yuanwen::inline::sub_map() {
        rev.insert(*v, *k);
    }
    for (k, v) in crate::yuanwen::inline::sup_map() {
        rev.insert(*v, *k);
    }
    // Python 字典推导 `{v: k}`：同值多键时后出现的键获胜（SUP_MAP 中 '−' 在 '-' 后，
    // SUB_MAP 中同样）；HashMap 迭代无序，这里按 Python 序显式定值。
    if sup_map_has_both_minus() {
        rev.insert('⁻', '−');
        rev.insert('₋', '−');
    }
    if !rev.is_empty() {
        let mut out = String::with_capacity(t.len());
        let mut run: Vec<char> = Vec::new();
        for c in t.chars() {
            if rev.contains_key(&c) {
                run.push(c);
            } else {
                for r in run.drain(..) {
                    out.push(*rev.get(&r).unwrap_or(&r));
                }
                out.push(c);
            }
        }
        for r in run.drain(..) {
            out.push(*rev.get(&r).unwrap_or(&r));
        }
        t = out;
    }
    WS_RE.replace_all(&html_unescape(&t), " ").trim().to_string()
}

fn match_close(region: &str, start: usize, open_pat: &str, close_pat: &str) -> Option<(usize, usize)> {
    let combined = format!("(?i){open_pat}|{close_pat}");
    let re_open = Regex::new(&format!("(?i){open_pat}")).ok()?;
    let re = Regex::new(&combined).ok()?;
    let mut depth = 1i32;
    for m in re.find_iter(region) {
        if m.start() < start {
            continue;
        }
        if re_open.is_match(m.as_str()) {
            depth += 1;
        } else {
            depth -= 1;
            if depth == 0 {
                return Some((m.start(), m.end()));
            }
        }
    }
    None
}

fn cut_region(s: &str, start: &Regex, end: Option<&FancyRegex>) -> String {
    let Some(m1) = start.find(s) else {
        return s.to_string();
    };
    let tail = &s[m1.end()..];
    let cut = end.and_then(|ep| ep.find(tail).ok().flatten().map(|m| m.end()));
    match cut {
        Some(e) => format!("{}{}", &s[..m1.start()], &tail[e..]),
        None => format!("{}{}", &s[..m1.start()], tail),
    }
}

fn cut_doc_regions(art_inner: &str) -> String {
    static TOC_START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="toc""#).unwrap());
    static ACAD_START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="academic-tools""#).unwrap());
    static REL_START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="related-entries""#).unwrap());
    static DIV_CLOSE: LazyLock<FancyRegex> = LazyLock::new(|| FancyRegex::new(r"</div>").unwrap());
    let s = cut_region(art_inner, &TOC_START, Some(&TOC_END_RE));
    let s = cut_region(&s, &ACAD_START, Some(&DIV_CLOSE));
    cut_region(&s, &REL_START, Some(&DIV_CLOSE))
}

fn inner_article(t: &str) -> Option<String> {
    let i1 = t.find(B1)? + B1.len();
    let i2 = t.find(E1)?;
    if i2 < i1 {
        return None;
    }
    Some(t[i1..i2].to_string())
}

struct CharIndex {
    starts: Vec<usize>,
    chars: Vec<char>,
}

impl CharIndex {
    fn new(s: &str) -> Self {
        let mut starts = Vec::new();
        let mut chars = Vec::new();
        for (i, c) in s.char_indices() {
            starts.push(i);
            chars.push(c);
        }
        starts.push(s.len());
        Self { starts, chars }
    }
    fn char_pos(&self, byte_pos: usize) -> usize {
        self.starts.partition_point(|&x| x < byte_pos).min(self.chars.len())
    }
}

// --------------------------------------------------------------- 抽取函数

fn extract_entities(art_inner: &str) -> Map<String, Value> {
    let mut order: Vec<char> = Vec::new();
    let mut forms: HashMap<char, HashSet<String>> = HashMap::new();
    for m in ENT_RE.find_iter(art_inner) {
        let raw = m.as_str().to_string();
        let dec = html_unescape(&raw);
        let mut it = dec.chars();
        let Some(ch) = it.next() else { continue };
        if it.next().is_some() || (ch as u32) < 128 {
            continue;
        }
        if !forms.contains_key(&ch) {
            order.push(ch);
        }
        forms.entry(ch).or_default().insert(raw);
    }
    let stripped = ENT_RE.replace_all(art_inner, "").to_string();
    let mut out = Map::new();
    for ch in order {
        let fs = &forms[&ch];
        if fs.len() > 1 || stripped.contains(ch) {
            continue;
        }
        if let Some(form) = fs.iter().next() {
            out.insert(ch.to_string(), json!(form));
        }
    }
    out
}

fn wrap_width(art_inner: &str) -> Option<usize> {
    fn wrap_src(flat: &str, width: usize) -> String {
        let toks: Vec<&str> = flat.split(' ').collect();
        if toks.is_empty() {
            return String::new();
        }
        let mut lines: Vec<String> = Vec::new();
        let mut cur = toks[0].to_string();
        for tk in &toks[1..] {
            if cur.chars().count() + 1 + tk.chars().count() > width {
                lines.push(cur.clone());
                cur = tk.to_string();
            } else {
                cur.push(' ');
                cur.push_str(tk);
            }
        }
        lines.push(cur);
        lines.join("\n")
    }
    let mut samples: Vec<String> = Vec::new();
    for m in WRAP_P_RE.captures_iter(art_inner) {
        let inner = m.get(1).map_or("", |x| x.as_str());
        if inner.contains("<p>") {
            continue;
        }
        samples.push(inner.to_string());
    }
    for m in WRAP_LI_RE.captures_iter(art_inner) {
        let inner = m.get(1).map_or("", |x| x.as_str());
        if inner.contains("<li>") {
            continue;
        }
        samples.push(inner.to_string());
    }
    if samples.is_empty() {
        return None;
    }
    let flows: Vec<String> = samples.iter().map(|s| s.replace('\n', " ")).collect();
    let mut best_n = 0usize;
    let mut best_w: Option<usize> = None;
    for w in 60usize..85 {
        let n = samples
            .iter()
            .zip(flows.iter())
            .filter(|(s, fl)| &wrap_src(fl, w) == *s)
            .count();
        if n > best_n {
            best_n = n;
            best_w = Some(w);
        }
    }
    best_w
}

fn extract_math_forms(art_inner: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for m in MATH_FORMS_RE.find_iter(art_inner).flatten() {
        let s = m.as_str();
        if s.starts_with("\\(") {
            continue;
        }
        out.push(json!(if s.starts_with("\\[") { "br" } else { "naked" }));
    }
    out
}

fn dollar_blank(body: &str) -> String {
    let mut b = WS_RE.replace_all(body, "").to_string();
    b = b.replace("\\$", "\x00").replace('$', "\x00");
    use sha1::{Digest, Sha1};
    let h = Sha1::digest(b.as_bytes());
    let hex = crate::hex_lower(h);
    hex[..16.min(hex.len())].to_string()
}

fn extract_math_dollars(art_inner: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for m in DOLLAR_INLINE_RE.captures_iter(art_inner) {
        let body = m.get(1).map_or("", |x| x.as_str());
        if !body.contains('$') {
            continue;
        }
        let mut forms = String::new();
        let bytes = body.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i] == b'\\' && i + 1 < bytes.len() && bytes[i + 1] == b'$' {
                forms.push('b');
                i += 2;
                continue;
            }
            if bytes[i] == b'$' {
                forms.push('d');
            }
            i += 1;
        }
        out.push(json!([dollar_blank(body), forms]));
    }
    out
}

fn count_word(text: &str, needle: &str) -> usize {
    if needle.is_empty() {
        return 0;
    }
    let is_word = |c: char| c.is_ascii_alphanumeric();
    let mut n = 0usize;
    let mut offset = 0usize;
    while offset < text.len() {
        let Some(rel) = text[offset..].find(needle) else {
            break;
        };
        let abs = offset + rel;
        let prev = text[..abs].chars().next_back();
        let next = text[abs + needle.len()..].chars().next();
        let ok_prev = !prev.is_some_and(is_word);
        let ok_next = !next.is_some_and(is_word);
        if ok_prev && ok_next {
            n += 1;
            offset = abs + needle.len();
        } else {
            offset = abs + text[abs..].chars().next().map_or(1, char::len_utf8);
        }
    }
    n
}

fn extract_links(art_inner: &str, skip: &[String]) -> Vec<Value> {
    let mut s = cut_doc_regions(art_inner);
    s = blank_comments(&s);
    let mut out = Vec::new();
    for m in LINK_A_RE.captures_iter(&s) {
        let full = m.get(0).map_or("", |x| x.as_str());
        if skip.iter().any(|t| t.contains(full)) {
            continue;
        }
        let href = m.get(1).map_or("", |x| x.as_str());
        let inner = m.get(2).map_or("", |x| x.as_str());
        if href.starts_with("http://") || href.starts_with("https://") || href.starts_with("notes.html#") {
            continue;
        }
        let bare_frag = BARE_FRAG_RE.is_match(href);
        if !(href.starts_with("../") || href.starts_with('#') || bare_frag) {
            continue;
        }
        let text = html_unescape(&strip_tags(inner)).trim().to_string();
        if text.is_empty() {
            continue;
        }
        let mstart = m.get(0).map_or(0, |x| x.start());
        let mut prefix = html_unescape(&strip_tags(&s[..mstart]));
        prefix = MATH_INLINE_SPAN_RE.replace_all(&prefix, "").to_string();
        prefix = COMMENT_RE.replace_all(&prefix, " ").to_string();
        prefix = DIGIT_BRACKET_RE.replace_all(&prefix, "").to_string();
        let collapsed = WS_RE.replace_all(&prefix, " ").trim().to_lowercase();
        let words: Vec<&str> = if collapsed.is_empty() {
            Vec::new()
        } else {
            collapsed.split(' ').collect()
        };
        let lead = if words.is_empty() {
            String::new()
        } else if words.len() == 1 {
            words[0].to_string()
        } else {
            format!("{} {}", words[words.len() - 2], words[words.len() - 1])
        };
        out.push(json!({
            "text": text,
            "href": href,
            "nth": count_word(&prefix, &text),
            "lead": lead,
        }));
    }
    out
}

fn extract_bq(art_inner: &str) -> Option<Vec<Value>> {
    let mut s = cut_doc_regions(art_inner);
    s = blank_comments(&s);
    let mut out: Vec<Value> = Vec::new();
    let mut any = false;
    for m in BQ_OPEN_RE.find_iter(&s) {
        let after: String = s[m.end()..].chars().take(60).collect();
        let after = after.trim_start();
        if after.starts_with("<p") || after.starts_with("<table") {
            out.push(json!(0));
        } else {
            out.push(json!(1));
            any = true;
        }
    }
    if any { Some(out) } else { None }
}

fn extract_photo_pre_h1(art_inner: &str) -> Option<Value> {
    let s = blank_comments(art_inner);
    let m = H1_OPEN_RE.find(&s)?;
    if s[..m.start()].contains("<img") {
        Some(json!(1))
    } else {
        None
    }
}

fn extract_italics(art_inner: &str) -> Option<&'static str> {
    let n_i = I_TAG_RE.find_iter(art_inner).count();
    let n_em = EM_TAG_RE.find_iter(art_inner).count();
    if n_i > 0 && n_em == 0 { Some("i") } else { None }
}

fn extract_greek_form(art_inner: &str) -> Option<&'static str> {
    let n_ent = GREEK_ENT_TAG_RE.find_iter(art_inner).count();
    let n_uni = GREEK_UNI_TAG_RE.find_iter(art_inner).count();
    let n_macro = GREEK_MACRO_RE.find_iter(art_inner).count();
    if (n_ent > 0 || n_uni > 0) && n_macro == 0 {
        Some("em")
    } else {
        None
    }
}

fn extract_note_forms(art_inner: &str) -> Vec<Value> {
    let chars: Vec<char> = art_inner.chars().collect();
    let ci = CharIndex::new(art_inner);
    let mut out = Vec::new();
    for m in NOTE_A_RE.captures_iter(art_inner) {
        let frag = m.get(1).map_or("", |x| x.as_str());
        let inner = m.get(2).map_or("", |x| x.as_str());
        let key = frag.strip_prefix("note-").unwrap_or(frag);
        let ms = m.get(0).map_or(0, |x| x.start());
        let me = m.get(0).map_or(0, |x| x.end());
        let cs = ci.char_pos(ms);
        let ce = ci.char_pos(me);
        let pre: String = chars[cs.saturating_sub(40)..cs].iter().collect();
        let post: String = chars[ce..(ce + 24).min(chars.len())].iter().collect();
        let sup_m = SUP_PRE_RE.captures(&pre);
        let close_m = SUP_POST_RE.captures(&post);
        if let (Some(sm), Some(cm)) = (sup_m, close_m) {
            let sm_lb = sm.get(1).is_some();
            let cm_rb = cm.get(1).is_some();
            if sm_lb && cm_rb && inner.trim() == key {
                out.push(json!({"n": key, "form": Value::Null}));
            } else {
                let sm_start = sm.get(0).map_or(0, |x| x.start());
                let cm_end = cm.get(0).map_or(0, |x| x.end());
                let f0 = cs.saturating_sub(40) + pre[..sm_start].chars().count();
                let f1 = (ce + post[..cm_end].chars().count()).min(chars.len());
                let form: String = chars[f0..f1].iter().collect();
                out.push(json!({"n": key, "form": form}));
            }
        } else {
            // 散文型注释链（锚文含字母：`note 6`／`footnote 14`／`fn. 7`）：
            // C 的 fix_crossrefs 已把它归一为 `[^note-N]` 脚注引用，R 需按账还原
            // 原始锚片段（旧版跳过此形态，导致 R 回退成 `<sup>[N]</sup>`）。
            out.push(json!({"n": key, "form": m.get(0).map_or("", |x| x.as_str())}));
        }
    }
    out
}

fn extract_sup_pos(art_inner: &str) -> Map<String, Value> {
    let sup = crate::yuanwen::inline::sup_map();
    let sub = crate::yuanwen::inline::sub_map();
    let mut seq: Vec<(usize, char, &'static str)> = Vec::new();
    for m in SUP_ENT_RE.captures_iter(art_inner) {
        let (base, is_sup) = match (m.get(1), m.get(2)) {
            (Some(g), _) => (g.as_str(), true),
            (_, Some(g)) => (g.as_str(), false),
            _ => continue,
        };
        let mut cs = base.chars();
        let (Some(ch), None) = (cs.next(), cs.next()) else {
            continue;
        };
        let mapped = if is_sup { sup.get(&ch) } else { sub.get(&ch) };
        if let Some(cp) = mapped {
            seq.push((m.get(0).map_or(0, |x| x.start()), *cp, "ent"));
        }
    }
    for m in SUP_TAG_RE.captures_iter(art_inner) {
        let (base, is_sup) = match (m.get(1), m.get(2)) {
            (Some(g), _) => (g.as_str().trim(), true),
            (_, Some(g)) => (g.as_str().trim(), false),
            _ => continue,
        };
        let mut cs = base.chars();
        let (Some(ch), None) = (cs.next(), cs.next()) else {
            continue;
        };
        let mapped = if is_sup { sup.get(&ch) } else { sub.get(&ch) };
        if let Some(cp) = mapped {
            seq.push((m.get(0).map_or(0, |x| x.start()), *cp, "tag"));
        }
    }
    seq.sort_by_key(|x| x.0);
    let mut order: Vec<char> = Vec::new();
    let mut forms: HashMap<char, Vec<&'static str>> = HashMap::new();
    for (_, cp, form) in seq {
        if !forms.contains_key(&cp) {
            order.push(cp);
        }
        forms.entry(cp).or_default().push(form);
    }
    let mut out = Map::new();
    for cp in order {
        let f = &forms[&cp];
        if f.contains(&"ent") && f.contains(&"tag") {
            out.insert(cp.to_string(), json!(f));
        }
    }
    out
}

fn extract_acad_icons(art_inner: &str) -> Option<Vec<Value>> {
    let scope = ACAD_SCOPE_RE
        .captures(art_inner)
        .and_then(|c| c.get(1).map(|m| m.as_str()));
    let src = scope.unwrap_or(art_inner);
    let table = ACAD_TABLE_RE.captures(src)?;
    let inner = table.get(1).map_or("", |x| x.as_str());
    let mut icons = Vec::new();
    for m in ACAD_ROW_RE.captures_iter(inner) {
        let cell = m.get(1).map_or("", |x| x.as_str());
        if let Some(im) = ACAD_ICON_RE.captures(cell) {
            icons.push(json!([
                im.get(1).map_or("", |x| x.as_str()),
                im.get(2).map_or("", |x| x.as_str())
            ]));
        } else {
            icons.push(json!(["", ""]));
        }
    }
    Some(icons)
}

fn extract_tables(art_inner: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for (st, en) in table_spans(art_inner) {
        let block = &art_inner[st..en];
        let Some(cap) = TABLE_OPEN_RE.captures(block) else {
            continue;
        };
        let open_tag = cap.get(1).map_or("", |x| x.as_str()).to_string();
        let after = &block[cap.get(0).map_or(0, |x| x.end())..];
        let (inner, _) = stash_nested(after);
        let inner = TABLE_CLOSE_TAIL_RE.replace(&inner, "").to_string();
        let thead = inner.contains("<thead>");
        let tbody = inner.contains("<tbody>");
        let mut rows: Vec<Value> = Vec::new();
        for r in TR_RE.captures_iter(&inner) {
            let rbody = r.get(1).map_or("", |x| x.as_str());
            let mut cells: Vec<Value> = Vec::new();
            for c in CELL_RE.captures_iter(rbody) {
                let kind_ch = c.get(1).map_or("d", |x| x.as_str());
                let attrs = c.get(2).map_or("", |x| x.as_str());
                let body = c.get(3).map_or("", |x| x.as_str());
                let span: u64 = COLSPAN_RE
                    .captures(attrs)
                    .and_then(|x| x.get(1))
                    .and_then(|m| m.as_str().parse().ok())
                    .unwrap_or(1);
                let cleaned = body.replace("&nbsp;", "").replace("&#160;", "").replace("&#xa0;", "");
                let kind = if cleaned.trim().is_empty() { "x" } else { kind_ch };
                cells.push(json!([kind, span]));
            }
            rows.push(json!(cells));
        }
        let mut th_rows = 0usize;
        if let Some(tm) = THEAD_RE.captures(&inner)
            && let Some(g) = tm.get(1)
        {
            th_rows = TR_OPEN_RE.find_iter(g.as_str()).count();
        }
        out.push(json!({
            "attrs": open_tag,
            "thead": thead,
            "tbody": tbody,
            "thead_rows": th_rows,
            "rows": rows,
        }));
    }
    out
}

fn greek_name_map() -> HashMap<&'static str, char> {
    crate::yuanwen::inline::greek_uni().iter().copied().collect()
}

fn greek_rev() -> HashMap<char, Vec<&'static str>> {
    let mut rev: HashMap<char, Vec<&'static str>> = HashMap::new();
    for (name, cp) in crate::yuanwen::inline::greek_uni() {
        rev.entry(*cp).or_default().push(*name);
    }
    rev
}

fn extract_greek(art_inner: &str) -> Map<String, Value> {
    let name2cp = greek_name_map();
    let rev = greek_rev();
    let mut order: Vec<char> = Vec::new();
    let mut seq: HashMap<char, Vec<String>> = HashMap::new();
    for m in GREEK_PAT.captures_iter(art_inner).flatten() {
        let (cp, nm) = if let Some(g1) = m.get(1) {
            let name = g1.as_str().to_string();
            let Some(&cp) = name2cp.get(name.as_str()) else {
                continue;
            };
            (cp, name)
        } else {
            let cp = if let Some(g3) = m.get(3) {
                match name2cp.get(g3.as_str()) {
                    Some(c) => *c,
                    None => continue,
                }
            } else if let Some(g4) = m.get(4) {
                match g4.as_str().chars().next() {
                    Some(ch) => ch,
                    None => continue,
                }
            } else {
                continue;
            };
            (cp, "em".to_string())
        };
        if !seq.contains_key(&cp) {
            order.push(cp);
        }
        seq.entry(cp).or_default().push(nm);
    }
    let mut out = Map::new();
    for cp in order {
        let names = &seq[&cp];
        let names_rev = rev.get(&cp).map(Vec::as_slice).unwrap_or(&[]);
        let canon = names_rev.first().copied();
        if names_rev.len() > 1 || canon != Some(names[0].as_str()) || names.iter().any(|n| n == "em") {
            out.insert(cp.to_string(), json!(names));
        }
    }
    out
}

fn mask_md(md: &str) -> String {
    let mut out: Vec<char> = md.chars().collect();
    let n = out.len();
    let blank = |out: &mut Vec<char>, a: usize, b: usize| {
        for c in out.iter_mut().take(b.min(n)).skip(a) {
            if *c != '\n' {
                *c = ' ';
            }
        }
    };
    let mut i = 0usize;
    while i < n {
        if i + 2 < n && out[i] == '`' && out[i + 1] == '`' && out[i + 2] == '`' {
            let mut j = n;
            let mut k = i + 3;
            while k + 2 < n {
                if out[k] == '`' && out[k + 1] == '`' && out[k + 2] == '`' {
                    j = k + 3;
                    break;
                }
                k += 1;
            }
            blank(&mut out, i, j);
            i = j;
            continue;
        }
        if out[i] == '`' {
            let mut found = None;
            let mut j = i + 1;
            while j < n && out[j] != '\n' {
                if out[j] == '`' {
                    found = Some(j + 1);
                    break;
                }
                j += 1;
            }
            if let Some(j) = found {
                blank(&mut out, i, j);
                i = j;
                continue;
            }
        }
        if out[i] == '$' {
            if i + 1 < n && out[i + 1] == '$' {
                let mut found = None;
                let mut k = i + 2;
                while k + 1 < n {
                    if out[k] == '$' && out[k + 1] == '$' {
                        found = Some(k + 2);
                        break;
                    }
                    k += 1;
                }
                if let Some(j) = found {
                    blank(&mut out, i, j);
                    i = j;
                    continue;
                }
            } else {
                let mut found = None;
                let mut k = i + 1;
                while k < n && out[k] != '\n' {
                    if out[k] == '$' {
                        found = Some(k + 1);
                        break;
                    }
                    k += 1;
                }
                if let Some(j) = found {
                    blank(&mut out, i, j);
                    i = j;
                    continue;
                }
            }
        }
        i += 1;
    }
    out.into_iter().collect()
}

fn ital_anchor(text: &str, pos_chars: usize, words: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let start = pos_chars.saturating_sub(220);
    let end = pos_chars.min(chars.len());
    let slice: String = chars[start..end].iter().collect();
    let pre = ANCHOR_DROP_RE.replace_all(&slice, " ").to_string();
    let all: Vec<&str> = ANCHOR_WORD_RE.find_iter(&pre).map(|m| m.as_str()).collect();
    let tail = if all.len() > words {
        &all[all.len() - words..]
    } else {
        &all[..]
    };
    tail.join(" ")
}

fn extract_greek_ital(art_inner: &str, md: Option<&str>, greek: &Map<String, Value>) -> Option<Map<String, Value>> {
    let md = md?;
    if greek.is_empty() {
        return None;
    }
    let name2cp = greek_name_map();
    let greek_chars: HashSet<char> = greek.keys().filter_map(|k| k.chars().next()).collect();
    let masked = mask_md(md);
    let masked_ci = CharIndex::new(&masked);
    let mut stars: Vec<(usize, char)> = Vec::new();
    for m in ITAL_STAR_RE.captures_iter(&masked).flatten() {
        let glyph = m.get(1).map_or("", |x| x.as_str());
        let Some(cp) = glyph.chars().next() else { continue };
        if greek_chars.contains(&cp) {
            let bstart = m.get(0).map_or(0, |x| x.start());
            stars.push((masked_ci.char_pos(bstart), cp));
        }
    }
    if stars.is_empty() {
        return None;
    }
    let need: HashSet<char> = stars.iter().map(|(_, cp)| *cp).collect();
    let ai_ci = CharIndex::new(art_inner);
    let mut occ: HashMap<char, Vec<(String, String)>> = HashMap::new();
    for m in GREEK_PAT.captures_iter(art_inner).flatten() {
        let (cp, nm) = if let Some(g1) = m.get(1) {
            let name = g1.as_str().to_string();
            let Some(&cp) = name2cp.get(name.as_str()) else {
                continue;
            };
            (cp, name)
        } else {
            let cp = if let Some(g3) = m.get(3) {
                match name2cp.get(g3.as_str()) {
                    Some(c) => *c,
                    None => continue,
                }
            } else if let Some(g4) = m.get(4) {
                match g4.as_str().chars().next() {
                    Some(ch) => ch,
                    None => continue,
                }
            } else {
                continue;
            };
            (cp, "em".to_string())
        };
        if !need.contains(&cp) {
            continue;
        }
        let pos = ai_ci.char_pos(m.get(0).map_or(0, |x| x.start()));
        let anchor = ital_anchor(art_inner, pos, 5);
        occ.entry(cp).or_default().push((nm, anchor));
    }
    let mut out: HashMap<char, Vec<Value>> = HashMap::new();
    let mut order: Vec<char> = Vec::new();
    let mut used: HashMap<char, HashSet<usize>> = HashMap::new();
    for (pos, cp) in stars {
        if !out.contains_key(&cp) {
            order.push(cp);
        }
        let key = ital_anchor(md, pos, 5);
        let mut picked: Value = Value::Null;
        if !key.is_empty()
            && let Some(cands) = occ.get(&cp)
        {
            let taken = used.entry(cp).or_default();
            for (idx, (nm, anchor)) in cands.iter().enumerate() {
                if !taken.contains(&idx) && anchor == &key {
                    picked = json!(nm);
                    taken.insert(idx);
                    break;
                }
            }
        }
        out.entry(cp).or_default().push(picked);
    }
    let mut res = Map::new();
    for cp in order {
        if let Some(v) = out.remove(&cp)
            && !v.is_empty()
        {
            res.insert(cp.to_string(), json!(v));
        }
    }
    if res.is_empty() { None } else { Some(res) }
}

fn extract_toc(art_inner: &str) -> Option<String> {
    let m = TOC_OPEN_RE.find(art_inner)?;
    let tail = &art_inner[m.start()..];
    let end = MAIN_TEXT_RE.find(tail).map(|x| x.start())?;
    let mut toc = tail[..end].to_string();
    let mt = MAIN_TEXT_RE.find(art_inner)?;
    let after = &art_inner[mt.end()..];
    if let Some(hit) = H2_OR_DIV_RE.find(after) {
        let lead = &after[..hit.start()];
        if !lead.trim().is_empty() && lead.chars().count() <= 2000 && !ANY_H_RE.is_match(lead) {
            let flat = WS_RE.replace_all(&strip_tags(lead), "").to_string();
            let toc_flat = WS_RE.replace_all(&strip_tags(&toc), "").to_string();
            if !flat.is_empty() && !toc_flat.contains(&flat) {
                toc = format!("{}{}", toc.trim_end(), lead);
            }
        }
    }
    Some(toc)
}

// -------------------------------------------------------------- scan_bib 等

#[derive(Debug, Clone)]
enum Block {
    H(String),
    Ul(Vec<(String, String)>),
    Ol(Vec<(String, String)>),
    Table,
    Dl {
        attrs: String,
        pairs: Vec<(String, String, String, String)>,
    },
    Bq,
    P(String),
}

fn split_items(inner: &str) -> Vec<(String, String)> {
    let opens: Vec<(usize, usize, String)> = LI_OPEN_RE
        .captures_iter(inner)
        .map(|m| {
            (
                m.get(0).map_or(0, |x| x.start()),
                m.get(0).map_or(0, |x| x.end()),
                m.get(1).map_or("", |x| x.as_str()).to_string(),
            )
        })
        .collect();
    let mut out = Vec::new();
    let mut pos = 0usize;
    for (idx, (s, e, attrs)) in opens.iter().enumerate() {
        if *s < pos {
            continue;
        }
        let nxt = if idx + 1 < opens.len() {
            opens[idx + 1].0
        } else {
            inner.len()
        };
        let t = match_close(inner, *e, r"<li[^>]*>", r"</li>");
        let mut end = t.map(|(st, _)| st).unwrap_or(nxt);
        if end > nxt {
            let gap = &inner[*e..nxt];
            if gap.matches("<ul").count() <= gap.matches("</ul>").count() {
                end = nxt;
            }
        }
        out.push((attrs.clone(), inner[*e..end].to_string()));
        pos = match t {
            Some((st, en)) if end == st => en,
            _ => end,
        };
    }
    out
}

fn scan_bib(region: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < region.len() {
        let Some(cap) = BI_START.captures(&region[i..]) else {
            if !region[i..].trim().is_empty() {
                out.push(Block::P(region[i..].to_string()));
            }
            break;
        };
        let m = cap.get(0).expect("group 0");
        let mstart = i + m.start();
        let mend = i + m.end();
        if mstart > i && !region[i..mstart].trim().is_empty() {
            out.push(Block::P(region[i..mstart].to_string()));
        }
        let g = m.as_str();
        if let Some(g1) = cap.get(1) {
            let lv: u8 = g1.as_str().parse().unwrap_or(2);
            let close = format!("</h{lv}>");
            let e = region[mend..].find(&close).map(|x| mend + x).unwrap_or(region.len());
            out.push(Block::H(region[mend..e].to_string()));
            i = (e + close.len()).min(region.len());
        } else if g.starts_with("<ul") || g.starts_with("<ol") {
            let tag = if g.starts_with("<ol") { "ol" } else { "ul" };
            let open = format!("<{tag}[^>]*>");
            let close = format!("</{tag}>");
            let Some((cstart, cend)) = match_close(region, mend, &open, &close) else {
                break;
            };
            let items = split_items(&region[mend..cstart]);
            if tag == "ol" {
                out.push(Block::Ol(items));
            } else {
                out.push(Block::Ul(items));
            }
            i = cend;
        } else if g.starts_with("<table") {
            let Some((_, en)) = match_close(region, mend, r"<table[^>]*>", r"</table>") else {
                break;
            };
            out.push(Block::Table);
            i = en;
        } else if g.starts_with("<dl") {
            let Some((cstart, cend)) = match_close(region, mend, r"<dl[^>]*>", r"</dl>") else {
                break;
            };
            let inner = &region[mend..cstart];
            let pairs: Vec<(String, String, String, String)> = DL_PAIR_RE
                .captures_iter(inner)
                .map(|pm| {
                    (
                        pm.get(1).map_or("", |x| x.as_str()).to_string(),
                        pm.get(2).map_or("", |x| x.as_str()).to_string(),
                        pm.get(3).map_or("", |x| x.as_str()).to_string(),
                        pm.get(4).map_or("", |x| x.as_str()).to_string(),
                    )
                })
                .collect();
            let attrs = g[3..g.len().saturating_sub(1)].to_string();
            out.push(Block::Dl { attrs, pairs });
            i = cend;
        } else if g.starts_with("<blockquote") {
            let Some((_, en)) = match_close(region, mend, r"<blockquote[^>]*>", r"</blockquote>") else {
                break;
            };
            out.push(Block::Bq);
            i = en;
        } else {
            let e = region[mend..].find("</p>").map(|x| mend + x).unwrap_or(region.len());
            out.push(Block::P(region[mend..e].to_string()));
            i = (e + 4).min(region.len());
        }
    }
    out
}

fn bib_region(art_inner: &str) -> Option<String> {
    static BIB_OPEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="bibliography">"#).unwrap());
    static DIV_OPEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<div[\s>]").unwrap());
    static BIBLIO_SIB: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^<div id="biblio[^"]*">"#).unwrap());
    let m0 = BIB_OPEN.find(art_inner)?;
    let (tstart, tend) = match_close(art_inner, m0.end(), r"<div[^>]*>", r"</div>")?;
    let mut inner = art_inner[m0.end()..tstart].to_string();
    let mut pos = tend;
    loop {
        let nxt = DIV_OPEN.find(&art_inner[pos..]).map(|x| pos + x.start());
        let seg_end = nxt.unwrap_or(art_inner.len());
        if BI_START.is_match(&art_inner[pos..seg_end]) {
            inner.push_str(&art_inner[pos..seg_end]);
        }
        if let Some(ne) = nxt {
            let s = &art_inner[seg_end..];
            if let Some(m) = BIBLIO_SIB.find(s) {
                let open_end = seg_end + m.end();
                if let Some((cstart, cend)) = match_close(art_inner, open_end, r"<div[^>]*>", r"</div>") {
                    let _ = cstart;
                    inner.push_str(&art_inner[seg_end..cend]);
                    pos = cend;
                    continue;
                }
            }
            let _ = ne;
        }
        break;
    }
    Some(COMMENT_RE.replace_all(&inner, "").to_string())
}

fn extract_bib_heads(region: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for m in BIB_HEAD_RE.captures_iter(region).flatten() {
        let lv: u64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(2);
        let attrs = m.get(2).map_or("", |x| x.as_str());
        let inner = m.get(3).map_or("", |x| x.as_str());
        let id = ID_ATTR_RE
            .captures(attrs)
            .and_then(|c| c.get(1))
            .map_or(Value::Null, |x| json!(x.as_str()));
        let mend = m.get(0).map_or(0, |x| x.end());
        let nx = BLOCK_START_RE.find(&region[mend..]).map(|x| mend + x.start());
        let tail = &region[mend..nx.unwrap_or(region.len())];
        let flat = WS_RE.replace_all(&html_unescape(&strip_tags(tail)), "").to_string();
        let mut rec: Vec<Value> = vec![json!(lv), json!(norm_html(inner)), id];
        if !flat.is_empty() {
            rec.push(json!(tail));
        }
        out.push(Value::Array(rec));
    }
    out
}

fn extract_bib_sections(region: &str) -> Vec<Value> {
    let mut sections: Vec<Value> = Vec::new();
    let mut pend: Option<u8> = None;
    let mut n = 0usize;
    for m in BIB_SCAN_H_RE.captures_iter(region).flatten() {
        if let Some(g1) = m.get(1) {
            if pend.is_some() {
                sections.push(json!([pend, n]));
            }
            pend = g1.as_str().parse().ok();
            n = 0;
        } else if let Some(g3) = m.get(3) {
            n += g3.as_str().matches("<li>").count();
        }
    }
    if pend.is_some() {
        sections.push(json!([pend, n]));
    }
    sections
}

fn md_defs(md: &str) -> Vec<String> {
    MD_DEF_RE
        .captures_iter(md)
        .filter_map(|c| {
            let key = c.get(1)?.as_str();
            if is_note_key(key) {
                return None;
            }
            Some(c.get(2)?.as_str().trim().to_string())
        })
        .collect()
}

fn match_def(vis: &str, defs_plain: &[String], used: &HashSet<usize>) -> Option<usize> {
    if vis.is_empty() {
        return None;
    }
    for (i, t) in defs_plain.iter().enumerate() {
        if !used.contains(&i) && t == vis {
            return Some(i);
        }
    }
    let k = 40usize;
    if vis.chars().count() >= k {
        let needle: String = vis.chars().take(k).collect();
        for (i, t) in defs_plain.iter().enumerate() {
            if !used.contains(&i) && t.chars().count() >= k {
                let pre: String = t.chars().take(k).collect();
                if pre == needle {
                    return Some(i);
                }
            }
        }
    }
    None
}

/// 嵌套书目树递归深度上限；超限后整棵子树按纯文本扁平叶节点收束（E-19）。
const MAX_BIB_TREE_DEPTH: usize = 100;

fn tree_nodes(inner: &str, md_plain: &[String], used: &mut HashSet<usize>) -> Vec<Value> {
    tree_nodes_depth(inner, md_plain, used, 0)
}

fn tree_nodes_depth(inner: &str, md_plain: &[String], used: &mut HashSet<usize>, depth: usize) -> Vec<Value> {
    if depth >= MAX_BIB_TREE_DEPTH {
        let flat = norm_html(inner);
        if flat.is_empty() {
            return Vec::new();
        }
        let mut node = Map::new();
        let mut idx = match_def(&flat, md_plain, used);
        if let Some(i) = idx {
            used.insert(i);
        } else {
            idx = None;
        }
        node.insert("i".into(), idx.map_or(Value::Null, |x| json!(x)));
        node.insert("t".into(), json!(1));
        return vec![Value::Object(node)];
    }
    let mut nodes = Vec::new();
    for (_attrs, sub) in split_items(inner) {
        let mut kids: Vec<(String, String)> = Vec::new();
        let mut rest = String::new();
        let mut pos = 0usize;
        for m in UL_OPEN_RE.captures_iter(&sub) {
            let mstart = m.get(0).map_or(0, |x| x.start());
            let mend = m.get(0).map_or(0, |x| x.end());
            if mstart < pos {
                continue;
            }
            let Some(t) = match_close(&sub, mend, r"<ul[^>]*>", r"</ul>") else {
                continue;
            };
            kids.push((
                m.get(1).map_or("", |x| x.as_str()).to_string(),
                sub[mend..t.0].to_string(),
            ));
            rest.push_str(&sub[pos..mstart]);
            pos = t.1;
        }
        rest.push_str(&sub[pos..]);
        let vis = norm_html(&rest);
        let mut idx = match_def(&vis, md_plain, used);
        if idx.is_none() && kids.is_empty() {
            idx = match_def(&norm_html(&sub), md_plain, used);
        }
        if let Some(i) = idx {
            used.insert(i);
        }
        let mut node = Map::new();
        node.insert("i".into(), idx.map_or(Value::Null, |x| json!(x)));
        if vis.is_empty() && kids.is_empty() {
            node.insert("e".into(), json!(1));
        }
        if !vis.is_empty() {
            node.insert("t".into(), json!(1));
        }
        for (attrs2, inner2) in kids {
            if !node.contains_key("u") {
                node.insert("u".into(), json!(attrs2.trim()));
            }
            let mut c = node.remove("c").and_then(|v| v.as_array().cloned()).unwrap_or_default();
            c.extend(tree_nodes_depth(&inner2, md_plain, used, depth + 1));
            node.insert("c".into(), json!(c));
        }
        nodes.push(Value::Object(node));
    }
    nodes
}

fn extract_bib_tree(region: &str, defs: &[String]) -> Option<Vec<Value>> {
    let md_plain: Vec<String> = defs.iter().map(|t| norm_md(t)).collect();
    let mut used: HashSet<usize> = HashSet::new();
    let mut uls: Vec<Value> = Vec::new();
    for blk in scan_bib(region) {
        let Block::Ul(items) = blk else {
            continue;
        };
        let raw: String = items.iter().map(|(a, b)| format!("<li{a}>{b}</li>")).collect();
        let nodes = tree_nodes(&raw, &md_plain, &mut used);
        uls.push(json!({"nodes": nodes}));
    }
    if uls.is_empty() { None } else { Some(uls) }
}

fn extract_bib_indices(region: &str, defs_plain: &[String]) -> (Vec<Value>, HashMap<usize, String>) {
    let mut used: HashSet<usize> = HashSet::new();
    let mut ids: HashMap<usize, String> = HashMap::new();
    let mut sections: Vec<Value> = Vec::new();
    let mut cur: Option<Vec<Value>> = None;
    for blk in scan_bib(region) {
        match blk {
            Block::H(..) => {
                if let Some(c) = cur.take() {
                    sections.push(json!(c));
                }
                cur = Some(Vec::new());
            }
            Block::Ul(items) | Block::Ol(items) => {
                let c = cur.get_or_insert_with(Vec::new);
                for (attrs, inner) in items {
                    let vis = norm_html(&inner);
                    let idx = match_def(&vis, defs_plain, &used);
                    c.push(idx.map_or(Value::Null, |x| json!(x)));
                    if let Some(i) = idx {
                        used.insert(i);
                        if let Some(m) = ID_ATTR_RE.captures(&attrs) {
                            ids.insert(i, m.get(1).map_or("", |x| x.as_str()).to_string());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if let Some(c) = cur {
        sections.push(json!(c));
    }
    (sections, ids)
}

fn refs_prose(md: &str) -> (Vec<String>, Vec<String>) {
    let Some(reg) = REFS_HEAD_RE.find(md) else {
        return (Vec::new(), Vec::new());
    };
    let rest = &md[reg.end()..];
    let end = H2_HASH_RE.find(rest).map(|x| x.start()).unwrap_or(rest.len());
    let body = &rest[..end];
    let mut heads: Vec<String> = Vec::new();
    let mut prose: Vec<String> = Vec::new();
    for ln in body.split('\n') {
        let s2 = ln.trim();
        if s2.is_empty() || s2.starts_with('>') || MD_DEF_RE.is_match(ln) {
            continue;
        }
        if s2.starts_with('|') || MD_LIST_RE.is_match(s2) {
            continue;
        }
        if let Some(m) = MD_H3_RE.captures(s2) {
            heads.push(norm_md(m.get(2).map_or("", |x| x.as_str())));
            continue;
        }
        prose.push(norm_md(s2));
    }
    (heads, prose)
}

fn extract_bib_seq_full(region: &str, md: &str, bib_heads: &[Value]) -> (Option<Vec<Value>>, Vec<Value>) {
    if REFS_HEAD_RE.find(md).is_none() {
        return (None, Vec::new());
    }
    let (md_heads, md_prose) = refs_prose(md);
    let tails: HashSet<String> = bib_heads
        .iter()
        .filter_map(|h| h.as_array())
        .filter(|a| a.len() > 3)
        .filter_map(|a| a[3].as_str())
        .map(norm_html)
        .filter(|s| !s.is_empty())
        .collect();
    let defs_plain: Vec<String> = md_defs(md).iter().map(|t| norm_md(t)).collect();
    let mut used: HashSet<usize> = HashSet::new();
    let mut seq: Vec<Value> = Vec::new();
    let mut dls: Vec<Value> = Vec::new();
    let mut n_bq = 0usize;
    let mut hi = 0usize;
    let mut pi = 0usize;
    for blk in scan_bib(region) {
        match blk {
            Block::H(inner) => {
                let vis = norm_html(&inner);
                let idx = (hi..md_heads.len()).find(|&i| md_heads[i] == vis);
                if let Some(i) = idx {
                    hi = i + 1;
                }
                seq.push(json!(["h", idx.map_or(Value::Null, |x| json!(x))]));
            }
            Block::Ul(items) => {
                let mut ids = Vec::new();
                for (_, inner) in items {
                    let vis = norm_html(&inner);
                    let idx = match_def(&vis, &defs_plain, &used);
                    ids.push(idx.map_or(Value::Null, |x| json!(x)));
                    if let Some(i) = idx {
                        used.insert(i);
                    }
                }
                seq.push(json!(["ul", ids]));
            }
            Block::Ol(items) => {
                let mut ids = Vec::new();
                for (_, inner) in items {
                    let vis = norm_html(&inner);
                    let idx = match_def(&vis, &defs_plain, &used);
                    ids.push(idx.map_or(Value::Null, |x| json!(x)));
                    if let Some(i) = idx {
                        used.insert(i);
                    }
                }
                seq.push(json!(["ol", ids]));
            }
            Block::Table => seq.push(json!(["table", Value::Null])),
            Block::Bq => {
                seq.push(json!(["bq", n_bq]));
                n_bq += 1;
            }
            Block::Dl { attrs, pairs } => {
                let mut rec_pairs: Vec<Value> = Vec::new();
                let pi0 = pi;
                let mut ok = true;
                for (dt_attrs, dt_in, dd_attrs, dd_in) in &pairs {
                    let mut dti: Option<usize> = None;
                    let mut ddi: Option<usize> = None;
                    let mut ddef: Option<usize> = None;
                    let dtv = norm_html(dt_in);
                    if !dtv.is_empty() {
                        let f = (pi..md_prose.len()).find(|&i| md_prose[i] == dtv);
                        match f {
                            Some(i) => {
                                dti = Some(i);
                                pi = i + 1;
                            }
                            None => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    let ddv = norm_html(dd_in);
                    if !ddv.is_empty() {
                        let f = (pi..md_prose.len()).find(|&i| md_prose[i] == ddv);
                        if let Some(i) = f {
                            ddi = Some(i);
                            pi = i + 1;
                        } else {
                            if YEAR4_RE.is_match(&ddv) {
                                let fd = (0..defs_plain.len()).find(|&i| !used.contains(&i) && defs_plain[i] == ddv);
                                if let Some(i) = fd {
                                    ddef = Some(i);
                                    used.insert(i);
                                }
                            }
                            if ddef.is_none() {
                                ok = false;
                                break;
                            }
                        }
                    }
                    rec_pairs.push(json!([
                        dti.map_or(Value::Null, |x| json!(x)),
                        ddi.map_or(Value::Null, |x| json!(x)),
                        dt_attrs,
                        dd_attrs,
                        ddef.map_or(Value::Null, |x| json!(x)),
                    ]));
                }
                if ok && !rec_pairs.is_empty() {
                    dls.push(json!({"attrs": attrs, "pairs": rec_pairs}));
                    seq.push(json!(["dl", dls.len() - 1]));
                } else {
                    pi = pi0;
                    for (_da, dt_in, _a2, dd_in) in &pairs {
                        for txt in [dt_in.as_str(), dd_in.as_str()] {
                            let vis = norm_html(txt);
                            if vis.is_empty() {
                                continue;
                            }
                            let k = (pi..md_prose.len()).find(|&i| md_prose[i] == vis);
                            if let Some(k) = k {
                                pi = k + 1;
                                seq.push(json!(["p", k]));
                            }
                        }
                    }
                }
            }
            Block::P(inner) => {
                let vis = norm_html(&inner);
                if tails.contains(&vis) {
                    continue;
                }
                let idx = (pi..md_prose.len()).find(|&i| md_prose[i] == vis);
                if let Some(i) = idx {
                    pi = i + 1;
                    seq.push(json!(["p", i]));
                    continue;
                }
                let di = match_def(&vis, &defs_plain, &used);
                if let Some(i) = di {
                    used.insert(i);
                }
                seq.push(json!(["pd", di.map_or(Value::Null, |x| json!(x))]));
            }
        }
    }
    (Some(seq), dls)
}

fn rel_push(items: &mut Vec<Value>, mut item: Value, first: &mut bool, cur_sep: bool) {
    if cur_sep
        && *first
        && !items.is_empty()
        && let Some(o) = item.as_object_mut()
    {
        o.insert("sep".to_string(), json!(true));
    }
    if *first {
        *first = false;
    }
    items.push(item);
}

fn rel_push_text(items: &mut Vec<Value>, seg: &str, first: &mut bool, cur_sep: bool) {
    let seg = seg.trim();
    if !seg.is_empty() {
        rel_push(
            items,
            json!({"kind": "text", "text": html_unescape(&strip_tags(seg))}),
            first,
            cur_sep,
        );
    }
}

// ------------------------------------------------------------------ 总装

static MACRO_TOK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\([A-Za-z]+)").unwrap());
static SKIP_CODE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<(?:pre|code)\b[^>]*>.*?</(?:pre|code)>").unwrap());

/// html 侧数学体里实际用到的宏名（文档序）。R 按此账收拢已展开的宏，避免把
/// 字面 `\mathbf{P}` 误收成 `\P`（artificial-intelligence 判例）；跳过 `<pre>`／
/// `<code>` 内的区段（C 不转换其中数学）。
fn extract_macro_uses(art_inner: &str, macros: &crate::yuanwen::macros::MacroTable) -> Vec<String> {
    if macros.is_empty() {
        return Vec::new();
    }
    let skip: Vec<(usize, usize)> = SKIP_CODE_RE
        .find_iter(art_inner)
        .map(|m| (m.start(), m.end()))
        .collect();
    let mut out: Vec<String> = Vec::new();
    for (s, e) in crate::yuanwen::macros::math_spans(art_inner, false) {
        if skip.iter().any(|&(a, b)| s < b && e > a) {
            continue;
        }
        for m in MACRO_TOK_RE.captures_iter(&art_inner[s..e]) {
            let name = m.get(1).map_or("", |x| x.as_str());
            if macros.contains_key(name) {
                out.push(name.to_string());
            }
        }
    }
    out
}

#[allow(clippy::too_many_lines)]
fn extract(art_inner: &str, md: Option<&str>, macros: &crate::yuanwen::macros::MacroTable) -> Map<String, Value> {
    let mut led = Map::new();
    let mut heads: Vec<Value> = Vec::new();
    for m in HEAD_RE.captures_iter(art_inner).flatten() {
        let lv: u64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(2);
        let attrs = m.get(2).map_or("", |x| x.as_str());
        let inner = m.get(3).map_or("", |x| x.as_str());
        let txt = html_unescape(&strip_tags(inner)).trim().to_string();
        let id = if let Some(c) = HID_ID_RE.captures(attrs) {
            c.get(1).map_or("", |x| x.as_str()).to_string()
        } else if let Some(c) = HID_NAME_RE.captures(inner) {
            format!("name:{}", c.get(1).map_or("", |x| x.as_str()))
        } else if let Some(c) = HID_AID_RE.captures(inner) {
            format!("aid:{}", c.get(1).map_or("", |x| x.as_str()))
        } else {
            String::new()
        };
        heads.push(json!({"level": lv, "text": txt, "id": id}));
    }
    led.insert("hids".to_string(), json!(heads));
    let region = bib_region(art_inner);
    let mut bib_heads_val: Vec<Value> = Vec::new();
    if let Some(reg) = &region {
        bib_heads_val = extract_bib_heads(reg);
        let sections = extract_bib_sections(reg);
        let mut groups: Vec<usize> = Vec::new();
        for s in &sections {
            if let Some(a) = s.as_array()
                && let Some(n) = a.get(1).and_then(|v| v.as_u64())
            {
                groups.push(n as usize);
            }
        }
        led.insert("bib_heads".to_string(), json!(bib_heads_val));
        led.insert("bib_sections".to_string(), json!(sections));
        led.insert("bib_groups".to_string(), json!(groups));
        if let Some(md) = md {
            let defs = md_defs(md);
            let defs_plain: Vec<String> = defs.iter().map(|t| norm_md(t)).collect();
            let (idx, ids) = extract_bib_indices(reg, &defs_plain);
            led.insert("bib_indices".to_string(), json!(idx));
            if !ids.is_empty() {
                let mut m = Map::new();
                let mut keys: Vec<usize> = ids.keys().copied().collect();
                keys.sort();
                for k in keys {
                    m.insert(k.to_string(), json!(ids[&k]));
                }
                led.insert("bib_ids".to_string(), Value::Object(m));
            }
            let (seq, dls) = extract_bib_seq_full(reg, md, &bib_heads_val);
            if let Some(seq) = seq {
                led.insert("bib_seq".to_string(), json!(seq));
            }
            if !dls.is_empty() {
                led.insert("bib_dl".to_string(), json!(dls));
            }
            if let Some(tree) = extract_bib_tree(reg, &defs) {
                led.insert("bib_tree".to_string(), json!(tree));
            }
        }
    }
    if let Some(rel) = REL_RE.captures(art_inner) {
        let rel_inner = rel.get(1).map_or("", |x| x.as_str());
        let mut items: Vec<Value> = Vec::new();
        for part_raw in REL_SPLIT_RE.split(rel_inner) {
            let part = part_raw.trim();
            if part.is_empty() {
                continue;
            }
            let mut first = true;
            let cur_sep = !items.is_empty();
            let mut pos = 0usize;
            for m in REL_ITEM_RE.captures_iter(part) {
                let ms = m.get(0).map_or(0, |x| x.start());
                let me = m.get(0).map_or(0, |x| x.end());
                rel_push_text(&mut items, &part[pos..ms], &mut first, cur_sep);
                if let (Some(href), Some(txt)) = (m.get(1), m.get(2)) {
                    rel_push(
                        &mut items,
                        json!({
                            "kind": "dead",
                            "href": href.as_str(),
                            "text": html_unescape(&strip_tags(txt.as_str())),
                        }),
                        &mut first,
                        cur_sep,
                    );
                } else if let (Some(href), Some(txt)) = (m.get(3), m.get(4)) {
                    rel_push(
                        &mut items,
                        json!({
                            "kind": "a",
                            "href": href.as_str(),
                            "text": html_unescape(&strip_tags(txt.as_str())),
                        }),
                        &mut first,
                        cur_sep,
                    );
                }
                pos = me;
            }
            rel_push_text(&mut items, &part[pos..], &mut first, cur_sep);
        }
        led.insert("rel_items".to_string(), json!(items));
        led.insert("rel_trailing".to_string(), json!(REL_TRAIL_RE.is_match(rel_inner)));
        if REL_LEAD_RE.is_match(rel_inner) {
            led.insert("rel_lead".to_string(), json!(1));
        }
    }
    if ACK_DIV_RE.is_match(art_inner) {
        led.insert("ack_div".to_string(), json!(1));
    } else if ACK_H_RE.is_match(art_inner) {
        led.insert("ack_div".to_string(), json!(0));
    }
    if let Some(icons) = extract_acad_icons(art_inner) {
        led.insert("acad_icons".to_string(), json!(icons));
    }
    let tb = extract_tables(art_inner);
    if !tb.is_empty() {
        led.insert("tables".to_string(), json!(tb));
    }
    let gk = extract_greek(art_inner);
    let gk_opt = if gk.is_empty() { None } else { Some(gk) };
    if let Some(g) = &gk_opt {
        led.insert("greek".to_string(), Value::Object(g.clone()));
    }
    if let Some(g) = &gk_opt
        && let Some(gi) = extract_greek_ital(art_inner, md, g)
    {
        led.insert("greek_ital".to_string(), Value::Object(gi));
    }
    led.insert("entities".to_string(), Value::Object(extract_entities(art_inner)));
    let tails: Vec<String> = bib_heads_val
        .iter()
        .filter_map(|h| h.as_array())
        .filter(|a| a.len() > 3)
        .filter_map(|a| a[3].as_str().map(String::from))
        .collect();
    led.insert("links".to_string(), json!(extract_links(art_inner, &tails)));
    if let Some(it) = extract_italics(art_inner) {
        led.insert("italics".to_string(), json!(it));
    }
    if let Some(gf) = extract_greek_form(art_inner) {
        led.insert("greek_form".to_string(), json!(gf));
    }
    let nf = extract_note_forms(art_inner);
    if !nf.is_empty() {
        led.insert("note_forms".to_string(), json!(nf));
    }
    let sp = extract_sup_pos(art_inner);
    if !sp.is_empty() {
        led.insert("sup_pos".to_string(), Value::Object(sp));
    }
    if let Some(bq) = extract_bq(art_inner) {
        led.insert("bq".to_string(), json!(bq));
    }
    if let Some(pp) = extract_photo_pre_h1(art_inner) {
        led.insert("photo_pre_h1".to_string(), pp);
    }
    let mf = extract_math_forms(art_inner);
    if !mf.is_empty() {
        led.insert("math_forms".to_string(), json!(mf));
    }
    let mdol = extract_math_dollars(art_inner);
    if !mdol.is_empty() {
        led.insert("math_dollars".to_string(), json!(mdol));
    }
    if let Some(toc) = extract_toc(art_inner) {
        led.insert("toc_block".to_string(), json!(toc));
    }
    if let Some(w) = wrap_width(art_inner) {
        led.insert("wrap_width".to_string(), json!(w));
    }
    let mu = extract_macro_uses(art_inner, macros);
    if !mu.is_empty() {
        led.insert("macro_uses".to_string(), json!(mu));
    }
    led
}

fn to_indent1(value: &Value) -> Result<String, String> {
    let pretty = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let body = pretty
        .lines()
        .map(|line| {
            let spaces = line.len() - line.trim_start_matches(' ').len();
            format!("{}{}", " ".repeat(spaces / 2), line.trim_start())
        })
        .collect::<Vec<_>>()
        .join("\n");
    Ok(body + "\n")
}

fn canonical_root(root: &Path) -> Result<PathBuf, String> {
    root.canonicalize()
        .map_err(|e| format!("仓库根不可解析：{}（{e}）", root.display()))
}

/// 路径 canonicalize 后必须落在仓库根内（防 `..`／绝对路径／符号链接越界）。
fn ensure_within(root_canon: &Path, path: &Path) -> Result<PathBuf, String> {
    let canon = path
        .canonicalize()
        .map_err(|e| format!("路径不可解析：{}（{e}）", path.display()))?;
    if !canon.starts_with(root_canon) {
        return Err(format!("路径越界（须在仓库根内）：{}", path.display()));
    }
    Ok(canon)
}

/// 全量（或增量）抽结构账并写 `baseline/en-template/article-ledger.json`。
/// 返回（处理件数，总条目数）。
///
/// 非法 slug、落点越界、请求词条缺 html／缺 B1E1 标记／yuanwen.md 不可读时一律
/// 返回错误（不静默跳过、不以空结果覆写旧账）。
pub fn build(root: &Path, slugs: &[String], drop_slugs: &[String]) -> Result<(usize, usize), String> {
    if let Some(bad) = slugs
        .iter()
        .chain(drop_slugs.iter())
        .find(|s| !crate::slug::is_valid(s))
    {
        return Err(format!("非法 slug: {bad:?}"));
    }
    let root_canon = canonical_root(root)?;
    let entries_path = root.join("baseline").join("entries.json");
    let text =
        std::fs::read_to_string(&entries_path).map_err(|e| format!("读 {} 失败：{e}", entries_path.display()))?;
    let base: Value = serde_json::from_str(&text).map_err(|e| format!("baseline/entries.json 非法：{e}"))?;
    let mut md_by_slug: HashMap<String, String> = HashMap::new();
    let mut all_slugs: Vec<String> = Vec::new();
    for r in base.get("entries").and_then(|x| x.as_array()).into_iter().flatten() {
        let Some(slug) = r.get("slug").and_then(|x| x.as_str()) else {
            continue;
        };
        all_slugs.push(slug.to_string());
        if let Some(md) = r.get("yuanwen").and_then(|y| y.get("md")).and_then(|m| m.as_str()) {
            md_by_slug.insert(slug.to_string(), md.to_string());
        }
    }
    all_slugs.sort();
    let patches = crate::yuanwen::patches::load(root)?;
    let list: Vec<String> = if slugs.is_empty() {
        all_slugs
    } else {
        let mut v = slugs.to_vec();
        v.sort();
        v
    };
    let mut entries: Map<String, Value> = Map::new();
    let mut skipped: Vec<Value> = Vec::new();
    let mut processed = 0usize;
    for slug in &list {
        let html_path = root.join("html").join(slug).join("index.html");
        if !html_path.exists() {
            skipped.push(json!({"slug": slug, "reason": "html/<slug>/index.html 不存在"}));
            continue;
        }
        let html_canon = ensure_within(&root_canon, &html_path)?;
        let html0 =
            std::fs::read_to_string(&html_canon).map_err(|e| format!("读 {} 失败：{e}", html_path.display()))?;
        let html = crate::yuanwen::patches::apply(&patches, slug, html0, "index.html")
            .map_err(|e| format!("{slug}: 补丁应用失败：{e}"))?;
        if !html.contains(B1) || !html.contains(E1) {
            skipped.push(json!({"slug": slug, "reason": "html 缺正文标记 B1/E1"}));
            continue;
        }
        let Some(inner) = inner_article(&html) else {
            skipped.push(json!({"slug": slug, "reason": "正文标记区间非法（E1 在 B1 之前）"}));
            continue;
        };
        let Some(rel) = md_by_slug.get(slug) else {
            skipped.push(json!({"slug": slug, "reason": "baseline 无 yuanwen.md"}));
            continue;
        };
        let rel_path = Path::new(rel.as_str());
        if rel_path.is_absolute()
            || rel_path
                .components()
                .any(|c| matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_)))
        {
            return Err(format!("baseline yuanwen.md 路径越界：{rel}"));
        }
        let md_full = root.join(rel_path);
        if !md_full.exists() {
            skipped.push(json!({"slug": slug, "reason": format!("yuanwen.md 不存在：{rel}")}));
            continue;
        }
        let md_canon = ensure_within(&root_canon, &md_full)?;
        let md_text = match std::fs::read_to_string(&md_canon) {
            Ok(t) => t,
            Err(e) => {
                skipped.push(json!({"slug": slug, "reason": format!("yuanwen.md 不可读：{rel}（{e}）")}));
                continue;
            }
        };
        let macros = crate::yuanwen::macros::load(root, slug);
        let led = extract(&inner, Some(&md_text), &macros);
        entries.insert(slug.clone(), Value::Object(led));
        processed += 1;
    }
    if !skipped.is_empty() {
        let n = skipped.len();
        let detail = serde_json::to_string(&Value::Array(skipped)).unwrap_or_default();
        return Err(format!("结构账抽取有 {n} 件跳过（skipped，未写回）：{detail}"));
    }
    if slugs.is_empty() && entries.is_empty() {
        return Err("全量结构账抽取结果为 0 条，拒绝以空结果覆写既有结构账".to_string());
    }
    if !slugs.is_empty() {
        let existing_path = root.join(LEDGER_PATH);
        if existing_path.exists() {
            let existing_canon = ensure_within(&root_canon, &existing_path)?;
            let old_text = std::fs::read_to_string(&existing_canon).map_err(|e| e.to_string())?;
            let old: Value = serde_json::from_str(&old_text).map_err(|e| format!("读旧结构账失败：{e}"))?;
            let mut merged: Map<String, Value> = old
                .get("entries")
                .and_then(|x| x.as_object())
                .cloned()
                .unwrap_or_default();
            for s in drop_slugs {
                merged.remove(s);
            }
            for (k, v) in entries {
                merged.insert(k, v);
            }
            entries = merged;
        }
    }
    let payload = json!({
        "schema": "sep-cn-article-ledger/1",
        "generated_by": "sep assemble ledger（specs/053 bin/article_ledger.py 迁 Rust）",
        "note": "正文段结构补集：只承载结构（标题 id 形态/文献切分/链接目标/图标），禁含散文",
        "entries": Value::Object(entries),
    });
    let total = payload["entries"].as_object().map_or(0, |m| m.len());
    let out = root.join(LEDGER_PATH);
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        ensure_within(&root_canon, parent)?;
    }
    let out_target = if out.exists() {
        ensure_within(&root_canon, &out)?
    } else {
        out.clone()
    };
    let body = to_indent1(&payload)?;
    std::fs::write(&out_target, body.as_bytes()).map_err(|e| format!("写 {} 失败：{e}", out.display()))?;
    Ok((processed, total))
}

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
