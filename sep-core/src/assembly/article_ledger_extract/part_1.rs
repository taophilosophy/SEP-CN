//! `assembly/article_ledger_extract.rs` 子模块 part_1（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) const LEDGER_PATH: &str = "baseline/en-template/article-ledger.json";

// ---------------------------------------------------------------- regex 池

pub(crate) static HEAD_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?s)<h([2-6])((?:\s[^>]*)?)>(.*?)</h\1>").unwrap());

pub(crate) static BIB_HEAD_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?s)<h([2-6])([^>]*)>(.*?)</h\1>").unwrap());

pub(crate) static BIB_SCAN_H_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?s)<h([2-6])[^>]*>(.*?)</h\1>|<ul[^>]*>(.*?)</ul>").unwrap());

pub(crate) static GREEK_PAT: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r"\\([A-Za-z]+)|<(em|i)>\s*(?:&([A-Za-z]+);|([\u{0370}-\u{03ff}]))\s*</\2>").unwrap()
});

pub(crate) static ITAL_STAR_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?<![*\w])\*\s*([A-Za-z\u{0370}-\u{03ff}])\s*\*(?!\*)").unwrap());

pub(crate) static MATH_FORMS_RE: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(
        r"(?s)\\\(.*?\\\)|\\\[.*?\\\]|\\begin\{(align\*?|aligned|gather\*?|gathered|multline\*?|equation\*?|eqnarray\*?|displaymath)\}.*?\\end\{\1\}",
    )
    .unwrap()
});

pub(crate) static TOC_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="toc""#).unwrap());

pub(crate) static TOC_END_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r#"</div>\s*(?=<div id="main-text">)"#).unwrap());

pub(crate) static MAIN_TEXT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="main-text">"#).unwrap());

pub(crate) static H2_OR_DIV_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<h2\b|</div>").unwrap());

pub(crate) static ANY_H_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<h[1-6]\b").unwrap());

pub(crate) static BI_START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<h([2-6])[^>]*>|<ul[^>]*>|<ol[^>]*>|<table[^>]*>|<dl[^>]*>|<blockquote[^>]*>|<p>").unwrap()
});

pub(crate) static BLOCK_START_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)</?(?:ul|ol|li|p|table|div|h[2-6]|dl|blockquote)\b|<!--").unwrap());

pub(crate) static ENT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&(#[0-9]+|#[xX][0-9A-Fa-f]+|[A-Za-z][A-Za-z0-9]*);").unwrap());

pub(crate) static MD_DEF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\[\^([^\]\s]+)\]:(.*)$").unwrap());

pub(crate) static LINK_A_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<a href="([^"]*)">(.*?)</a>"#).unwrap());

pub(crate) static BARE_FRAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9._-]+\.html#.+$").unwrap());

pub(crate) static MATH_INLINE_SPAN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\\\(.*?\\\)|\\\[.*?\\\]").unwrap());

pub(crate) static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());

pub(crate) static DIGIT_BRACKET_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\d+\]").unwrap());

pub(crate) static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

pub(crate) static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());

pub(crate) static BQ_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<blockquote\b[^>]*>").unwrap());

pub(crate) static H1_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<h1[\s>]").unwrap());

pub(crate) static I_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<i[\s>]").unwrap());

pub(crate) static EM_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<em[\s>]").unwrap());

pub(crate) static GREEK_ENT_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<em>\s*&[A-Za-z]+;\s*</em>").unwrap());

pub(crate) static GREEK_UNI_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<em>\s*[\u{0370}-\u{03ff}]\s*</em>").unwrap());

pub(crate) static GREEK_MACRO_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\(\\[A-Za-z]+\)").unwrap());

pub(crate) static NOTE_A_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<a\b[^>]*href="notes\.html#([^"]+)"[^>]*>(.*?)</a>"#).unwrap());

pub(crate) static SUP_PRE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<sup>\s*(\[)?$").unwrap());

pub(crate) static SUP_POST_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\])?\s*</sup>").unwrap());

pub(crate) static SUP_ENT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&sup([A-Za-z0-9]+);|&sub([A-Za-z0-9]+);").unwrap());

pub(crate) static SUP_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<sup>\s*([^<>]{1,3}?)\s*</sup>|<sub>\s*([^<>]{1,3}?)\s*</sub>").unwrap());

pub(crate) static ACAD_SCOPE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<div id="academic-tools">(.*?)</div>"#).unwrap());

pub(crate) static ACAD_TABLE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<table[^>]*>(.*?)</table>").unwrap());

pub(crate) static ACAD_ROW_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<tr>\s*<td[^>]*>(.*?)</td>\s*<td[^>]*>").unwrap());

pub(crate) static ACAD_ICON_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"src="\.\./\.\./symbols/([^"]*)"\s+alt="([^"]*)""#).unwrap());

pub(crate) static REL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<div id="related-entries">.*?<p>(.*?)</p>"#).unwrap());

pub(crate) static REL_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*\|\s*").unwrap());

pub(crate) static REL_ITEM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?s)<!--<a href="([^"]*)">-->(.*?)<!--</a>-->|<a href="([^"]*)"[^>]*>(.*?)</a>"#).unwrap()
});

pub(crate) static REL_TRAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\|\s*$").unwrap());

pub(crate) static REL_LEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\|").unwrap());

pub(crate) static ACK_DIV_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="acknowledgments">"#).unwrap());

pub(crate) static ACK_H_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<h[2-4][^>]*>(?:\s*<a[^>]*>)?\s*Acknowl").unwrap());

pub(crate) static TABLE_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<table([^>]*)>").unwrap());

pub(crate) static TABLE_CLOSE_TAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</table\s*>\s*$").unwrap());

pub(crate) static TR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<tr[^>]*>(.*?)</tr>").unwrap());

pub(crate) static CELL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<t([hd])([^>]*)>(.*?)</t[hd]>").unwrap());

pub(crate) static COLSPAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"colspan="(\d+)""#).unwrap());

pub(crate) static THEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<thead>(.*?)</thead>").unwrap());

pub(crate) static TR_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<tr").unwrap());

pub(crate) static WRAP_P_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<p>\n(.*?)</p>").unwrap());

pub(crate) static WRAP_LI_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<li>(.*?)</li>").unwrap());

pub(crate) static DOLLAR_INLINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\\\((.*?)\\\)").unwrap());

pub(crate) static ANCHOR_WORD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z]{2,}").unwrap());

pub(crate) static ANCHOR_DROP_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)\\\[[\s\S]*?\\\]|\\\([\s\S]*?\\\)|\$\$[\s\S]*?\$\$|\$[^$\n]*\$|`[^`\n]*`|\[\^[^\]]*\]|<[^>]*>|&[A-Za-z#0-9]+;")
        .unwrap()
});

pub(crate) static LI_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<li([^>]*)>").unwrap());

pub(crate) static UL_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<ul([^>]*)>").unwrap());

pub(crate) static DL_PAIR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<dt([^>]*)>(.*?)</dt>\s*<dd([^>]*)>(.*?)</dd>").unwrap());

pub(crate) static YEAR4_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(1[6-9]\d\d|20\d\d)\b").unwrap());

pub(crate) static REFS_HEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^## References[^\n]*\n").unwrap());

pub(crate) static H2_HASH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^## ").unwrap());

pub(crate) static MD_H3_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{3,6})\s+(.*)$").unwrap());

pub(crate) static MD_LIST_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:[-*+]\s+|\d+[.]\s+)").unwrap());

pub(crate) static ID_ATTR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"id="([^"]*)""#).unwrap());

pub(crate) static HID_ID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bid="([^"]*)""#).unwrap());

pub(crate) static HID_NAME_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<a\s+name="([^"]*)""#).unwrap());

pub(crate) static HID_AID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<a\s+id="([^"]*)""#).unwrap());

pub(crate) fn blank_comments(s: &str) -> String {
    COMMENT_RE
        .replace_all(s, |c: &regex::Captures| " ".repeat(c[0].len()))
        .to_string()
}

pub(crate) fn strip_tags(s: &str) -> String {
    TAG_RE.replace_all(s, "").to_string()
}

pub(crate) fn norm_html(s: &str) -> String {
    WS_RE
        .replace_all(&html_unescape(&strip_tags(s)), " ")
        .trim()
        .to_string()
}

pub(crate) fn is_note_key(key: &str) -> bool {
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

pub(crate) fn sup_map_has_both_minus() -> bool {
    let s = crate::yuanwen::inline::sup_map();
    let b = crate::yuanwen::inline::sub_map();
    s.get(&'-') == Some(&'⁻') && s.get(&'−') == Some(&'⁻') && b.get(&'-') == Some(&'₋') && b.get(&'−') == Some(&'₋')
}

pub(crate) fn norm_md(s: &str) -> String {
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

pub(crate) fn match_close(region: &str, start: usize, open_pat: &str, close_pat: &str) -> Option<(usize, usize)> {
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

pub(crate) fn cut_region(s: &str, start: &Regex, end: Option<&FancyRegex>) -> String {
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

pub(crate) fn cut_doc_regions(art_inner: &str) -> String {
    static TOC_START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="toc""#).unwrap());
    static ACAD_START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="academic-tools""#).unwrap());
    static REL_START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="related-entries""#).unwrap());
    static DIV_CLOSE: LazyLock<FancyRegex> = LazyLock::new(|| FancyRegex::new(r"</div>").unwrap());
    let s = cut_region(art_inner, &TOC_START, Some(&TOC_END_RE));
    let s = cut_region(&s, &ACAD_START, Some(&DIV_CLOSE));
    cut_region(&s, &REL_START, Some(&DIV_CLOSE))
}

pub(crate) fn inner_article(t: &str) -> Option<String> {
    let i1 = t.find(B1)? + B1.len();
    let i2 = t.find(E1)?;
    if i2 < i1 {
        return None;
    }
    Some(t[i1..i2].to_string())
}

pub(crate) struct CharIndex {
    pub(crate) starts: Vec<usize>,
    pub(crate) chars: Vec<char>,
}

impl CharIndex {
    pub(crate) fn new(s: &str) -> Self {
        let mut starts = Vec::new();
        let mut chars = Vec::new();
        for (i, c) in s.char_indices() {
            starts.push(i);
            chars.push(c);
        }
        starts.push(s.len());
        Self { starts, chars }
    }
    pub(crate) fn char_pos(&self, byte_pos: usize) -> usize {
        self.starts.partition_point(|&x| x < byte_pos).min(self.chars.len())
    }
}

// --------------------------------------------------------------- 抽取函数

pub(crate) fn extract_entities(art_inner: &str) -> Map<String, Value> {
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

pub(crate) fn wrap_width(art_inner: &str) -> Option<usize> {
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

pub(crate) fn extract_math_forms(art_inner: &str) -> Vec<Value> {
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

pub(crate) fn dollar_blank(body: &str) -> String {
    let mut b = WS_RE.replace_all(body, "").to_string();
    b = b.replace("\\$", "\x00").replace('$', "\x00");
    use sha1::{Digest, Sha1};
    let h = Sha1::digest(b.as_bytes());
    let hex = crate::hex_lower(h);
    hex[..16.min(hex.len())].to_string()
}

pub(crate) fn extract_math_dollars(art_inner: &str) -> Vec<Value> {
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

pub(crate) fn count_word(text: &str, needle: &str) -> usize {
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

pub(crate) fn extract_links(art_inner: &str, skip: &[String]) -> Vec<Value> {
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
