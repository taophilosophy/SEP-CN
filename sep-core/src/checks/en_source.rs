//! html 源文档本体审计（064 T092；`tools/en_source_audit.py` 移植）。
//! 页面真实性／typo 候选／死链与锚点／图片／公式／表格／结构；`--net` 活体检查
//! 走 `net_guard::fetch_public`（逐跳公网护栏），缓存 `state/link_cache.json`。

use crate::html_entities::unescape;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static SCRIPT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<script\b.*?</script>").unwrap());
static STYLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<style\b.*?</style>").unwrap());
static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static MATH_BLOCK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<math\b.*?</math>").unwrap());
static IMG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<img\b[^>]*>").unwrap());
static SRC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)src="([^"]+)""#).unwrap());
static HREF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)href="([^"]+)""#).unwrap());
static ID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\b(?:id|name)="([^"]+)""#).unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static HEADING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<h([1-6])\b").unwrap());
static TABLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<table\b.*?</table>").unwrap());
static EMPTY_P_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<p>(?:\s|&nbsp;|&#160;)*</p>").unwrap());
static DOI_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"doi:\S+").unwrap());
static EMAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z0-9._+-]+ *@ *[A-Za-z0-9. -]+").unwrap());
static WORD_DIGIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[A-Za-z]{2}[A-Za-z0-9=]*").unwrap());
static DOUBLED_WORD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[A-Za-z]{3,}\b").unwrap());
static DIGIT_FOR_LETTER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b\d{1,3}[sz]\b").unwrap());
static PP_NO_SPACE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bpp\.\d").unwrap());
static COMMA_NO_SPACE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[a-z],[a-z]").unwrap());
static SCHEME_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z][A-Za-z0-9+.-]*:").unwrap());

const MARKERS: [&str; 9] = [
    "attention required",
    "just a moment",
    "access denied",
    "request unsuccessful",
    "incapsula",
    "error 403",
    "error 404",
    "page not found",
    "too many requests",
];

#[derive(Debug, Serialize)]
struct Report {
    slug: String,
    hard: Vec<Value>,
    warn: Vec<Value>,
    info: usize,
    counts: BTreeMap<String, usize>,
    checked_at: String,
}

#[derive(Debug, Serialize)]
struct Summary {
    reports: Vec<Report>,
    slugs: usize,
    hard_total: usize,
    errors: usize,
}

pub fn utc_now_iso() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let sod = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        sod / 3600,
        (sod % 3600) / 60,
        sod % 60
    )
}

/// Howard Hinnant civil_from_days。
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn char_window(text: &str, start: usize, end: usize, pad: usize) -> String {
    let pre: String = text[..start]
        .chars()
        .rev()
        .take(pad)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let post: String = text[end..].chars().take(pad).collect();
    format!("{pre}{}{post}", &text[start..end]).trim().to_string()
}

fn strip_math_delims(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        let escaped = i > 0 && chars[i - 1] == '\\';
        if !escaped && chars[i] == '\\' && i + 1 < chars.len() && (chars[i + 1] == '(' || chars[i + 1] == '[') {
            let (close, opener_len) = if chars[i + 1] == '(' { (")", 2) } else { ("]", 2) };
            let mut j = i + opener_len;
            let mut found = None;
            while j + 1 < chars.len() {
                if chars[j] == '\\' && chars[j + 1].to_string() == close {
                    found = Some(j);
                    break;
                }
                j += 1;
            }
            if let Some(f) = found {
                out.push(' ');
                i = f + 2;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn text_nodes(raw: &str) -> String {
    let mut t = SCRIPT_RE.replace_all(raw, " ").to_string();
    t = STYLE_RE.replace_all(&t, " ").to_string();
    t = COMMENT_RE.replace_all(&t, " ").to_string();
    t = MATH_BLOCK_RE.replace_all(&t, " ").to_string();
    t = strip_math_delims(&t);
    t = TAG_RE.replace_all(&t, " ").to_string();
    t = unescape(&t);
    t = DOI_RE.replace_all(&t, " ").to_string();
    t = EMAIL_RE.replace_all(&t, " ").to_string();
    t
}

fn normalize_path(path: &str) -> String {
    let trailing = path.ends_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(seg),
        }
    }
    let mut out = format!("/{}", parts.join("/"));
    if trailing && !out.ends_with('/') {
        out.push('/');
    }
    out
}

/// 引用分类：(scope, target, frag)；scope ∈ fragment/entry/site/external。
fn classify(src: &str, slug: &str) -> (&'static str, Option<String>, Option<String>) {
    let s = unescape(src).trim().to_string();
    let (path_part, frag) = match s.split_once('#') {
        Some((a, b)) => (a.to_string(), Some(b.to_string())),
        None => (s.clone(), None),
    };
    if path_part.is_empty() {
        return ("fragment", None, frag);
    }
    let no_query = path_part.split('?').next().unwrap_or("").to_string();
    if no_query.starts_with("http://") || no_query.starts_with("https://") {
        let after = no_query.split("://").nth(1).unwrap_or("");
        let host = after.split('/').next().unwrap_or("");
        if host != "plato.stanford.edu" {
            return ("external", Some(no_query.clone()), frag);
        }
        let path = after.strip_prefix(host).unwrap_or("");
        return classify_path(path, frag);
    }
    if no_query.contains("://") {
        return ("site", None, frag);
    }
    if SCHEME_RE.is_match(&no_query) {
        return ("site", None, frag);
    }
    if no_query.to_lowercase().starts_with("mailto:")
        || no_query.to_lowercase().starts_with("javascript:")
        || no_query.to_lowercase().starts_with("tel:")
        || no_query.to_lowercase().starts_with("data:")
    {
        return ("site", None, frag);
    }
    let joined = if no_query.starts_with('/') {
        normalize_path(&no_query)
    } else {
        normalize_path(&format!("/entries/{slug}/{no_query}"))
    };
    classify_path(&joined, frag)
}

fn classify_path(path: &str, frag: Option<String>) -> (&'static str, Option<String>, Option<String>) {
    let norm = normalize_path(path);
    if let Some(rest) = norm.strip_prefix("/entries/") {
        return ("entry", Some(rest.to_string()), frag);
    }
    ("site", None, frag)
}

fn entry_target(slug: &str, rest: &str, catalog: Option<&HashSet<String>>) -> (String, Option<String>) {
    let first = rest.split('/').next().unwrap_or("");
    if first.is_empty() {
        return (slug.to_string(), None);
    }
    if first == slug {
        let sub = rest[first.len()..].trim_start_matches('/');
        return (
            slug.to_string(),
            if sub.is_empty() { None } else { Some(sub.to_string()) },
        );
    }
    if catalog.is_some_and(|c| c.contains(first)) || rest.ends_with('/') {
        return (first.to_string(), None);
    }
    (slug.to_string(), Some(rest.to_string()))
}

fn check_page(raw: &str, hard: &mut Vec<Value>) {
    let low = raw.to_lowercase();
    if !low.contains("</html>") {
        hard.push(json!({"class": "truncation", "msg": "缺少 </html>，疑似截断"}));
    }
    let head: String = low.chars().take(4000).collect();
    for m in MARKERS {
        if head.contains(m) {
            hard.push(json!({"class": "error_page", "msg": format!("命中错误页/风控页标记: {m}")}));
            break;
        }
    }
}

fn check_typo(text: &str, warn: &mut Vec<Value>) {
    let mut cands: Vec<Value> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for m in WORD_DIGIT_RE.find_iter(text) {
        let tok = m.as_str();
        if !tok.chars().any(|c| c.is_ascii_lowercase()) {
            continue;
        }
        let tok = tok.trim_end_matches('=');
        if !tok.chars().any(|c| c.is_ascii_digit() || c == '=') {
            continue;
        }
        if seen.insert(tok.to_string()) {
            cands.push(json!({"kind": "word_digit_eq", "token": tok, "cls": "typo_candidate", "ctx": char_window(text, m.start(), m.end(), 40)}));
        }
    }
    let words: Vec<(usize, usize, String)> = DOUBLED_WORD_RE
        .find_iter(text)
        .map(|m| (m.start(), m.end(), m.as_str().to_string()))
        .collect();
    let mut wi = 0usize;
    while wi + 1 < words.len() {
        let (s1, e1, w1) = &words[wi];
        let (s2, e2, w2) = &words[wi + 1];
        let mut matched = false;
        if w1.to_lowercase() == w2.to_lowercase()
            && !["that", "had", "very"].contains(&w1.to_lowercase().as_str())
            && *e1 < *s2
            && text[*e1..*s2].chars().all(|c| c.is_whitespace())
        {
            cands.push(json!({"kind": "doubled_word", "token": &text[*s1..*e2], "cls": "typo_candidate", "ctx": char_window(text, *s1, *e2, 40)}));
            matched = true;
        }
        wi += if matched { 2 } else { 1 };
    }
    for m in DIGIT_FOR_LETTER_RE.find_iter(text) {
        cands.push(json!({"kind": "digit_for_letter", "token": m.as_str(), "cls": "typo_candidate", "ctx": char_window(text, m.start(), m.end(), 40)}));
    }
    for m in PP_NO_SPACE_RE.find_iter(text) {
        cands.push(json!({"kind": "pp_no_space", "token": m.as_str(), "cls": "typo_candidate", "ctx": char_window(text, m.start(), m.end(), 40)}));
    }
    for m in COMMA_NO_SPACE_RE.find_iter(text) {
        cands.push(json!({"kind": "comma_no_space", "token": m.as_str(), "cls": "typo_candidate", "ctx": char_window(text, m.start(), m.end(), 40)}));
    }
    let chars: Vec<char> = text.chars().collect();
    let mut ci = 0usize;
    while ci < chars.len() {
        if chars[ci] == ',' {
            let mut j = ci;
            while j < chars.len() && chars[j] == ',' {
                j += 1;
            }
            if j - ci >= 2 {
                let start: usize = chars[..ci].iter().map(|c| c.len_utf8()).sum();
                let end: usize = chars[..j].iter().map(|c| c.len_utf8()).sum();
                cands.push(json!({"kind": "punct_run", "token": &text[start..end], "cls": "typo_candidate", "ctx": char_window(text, start, end, 40)}));
            }
            ci = j;
            continue;
        }
        if chars[ci] == ';' && ci + 1 < chars.len() && chars[ci + 1] == ';' {
            let start: usize = chars[..ci].iter().map(|c| c.len_utf8()).sum();
            let end = start + 2;
            cands.push(json!({"kind": "punct_run", "token": &text[start..end], "cls": "typo_candidate", "ctx": char_window(text, start, end, 40)}));
            ci += 2;
            continue;
        }
        if chars[ci] == '.' {
            let mut j = ci;
            while j < chars.len() && chars[j] == '.' {
                j += 1;
            }
            if j - ci >= 2 {
                // Python `\.\.(?!\.)`：dot run 的末两个点起匹配。
                let start: usize = chars[..j - 2].iter().map(|c| c.len_utf8()).sum();
                let end: usize = chars[..j].iter().map(|c| c.len_utf8()).sum();
                cands.push(json!({"kind": "punct_run", "token": "..", "cls": "typo_candidate", "ctx": char_window(text, start, end, 40)}));
            }
            ci = j;
            continue;
        }
        ci += 1;
    }
    let total = cands.len();
    for c in cands.into_iter().take(80) {
        warn.push(c);
    }
    if total > 80 {
        warn.push(json!({"cls": "typo_candidate", "kind": "truncated", "msg": format!("候选 {total} 条仅记 80 条，全量见原文扫描")}));
    }
}

fn check_links(
    root: &Path,
    raw: &str,
    slug: &str,
    ids: &HashSet<String>,
    catalog: Option<&HashSet<String>>,
    lower: &HashSet<String>,
    hard: &mut Vec<Value>,
    counts: &mut BTreeMap<String, usize>,
) -> Vec<String> {
    let body = COMMENT_RE.replace_all(raw, " ").to_string();
    let mut entry_counts: HashMap<String, usize> = HashMap::new();
    let mut external = Vec::new();
    for c in HREF_RE.captures_iter(&body) {
        let href = unescape(c.get(1).map(|x| x.as_str()).unwrap_or("")).trim().to_string();
        if href.is_empty() || href == "#" {
            continue;
        }
        let (scope, target, frag) = classify(&href, slug);
        if scope == "fragment" {
            if let Some(f) = frag
                && !ids.contains(&f)
            {
                hard.push(json!({"class": "anchor_missing", "msg": "页内锚点无目标", "href": href}));
            }
            continue;
        }
        if scope == "entry" {
            let (slug2, sub) = entry_target(slug, target.as_deref().unwrap_or(""), catalog);
            if let Some(sub) = sub {
                if !root.join("html").join(slug).join(&sub).exists() {
                    hard.push(json!({"class": "asset_missing", "msg": format!("包内链接目标缺失: {href}")}));
                }
                continue;
            }
            if catalog.is_some() && slug2 != slug && !lower.contains(&slug2.to_lowercase()) {
                hard.push(json!({"class": "entry_link_bad", "msg": format!("站内词条链接不在目录: {href}（catalog 可能过期，先 fetch_catalog）")}));
            }
            *entry_counts.entry(slug2).or_insert(0) += 1;
        } else if scope == "external"
            && let Some(t) = target
        {
            external.push(t);
        }
    }
    counts.insert("entry_links".to_string(), entry_counts.values().sum());
    counts.insert("external_links".to_string(), external.len());
    external
}

fn check_images(root: &Path, raw: &str, slug: &str, hard: &mut Vec<Value>, warn: &mut Vec<Value>) {
    for tag in IMG_RE.find_iter(raw) {
        let tag_s = tag.as_str();
        let Some(c) = SRC_RE.captures(tag_s) else {
            hard.push(json!({"class": "img_no_src", "msg": format!("img 无 src: {}", tag_s.chars().take(120).collect::<String>())}));
            continue;
        };
        let src = c.get(1).map(|x| x.as_str()).unwrap_or("");
        let (scope, target, _frag) = classify(src, slug);
        if scope == "entry"
            && let Some(t) = target
            && !t.trim_end_matches('/').contains('/')
            && !root.join("html").join(slug).join(&t).exists()
        {
            hard.push(json!({"class": "asset_missing", "msg": format!("图片不在包内: {src}")}));
        }
        if !tag_s.contains("alt=") {
            warn.push(json!({"cls": "img_no_alt", "msg": "img 缺 alt", "src": src}));
        }
    }
}

fn count_delims(raw: &str, opener: &str) -> usize {
    let chars: Vec<char> = raw.chars().collect();
    let needle: Vec<char> = opener.chars().collect();
    let mut n = 0usize;
    let mut i = 0usize;
    while i + needle.len() <= chars.len() {
        if chars[i..i + needle.len()] == needle[..] && !(i > 0 && chars[i - 1] == '\\') {
            n += 1;
            i += needle.len();
        } else {
            i += 1;
        }
    }
    n
}

fn check_math(raw: &str, hard: &mut Vec<Value>, warn: &mut Vec<Value>, counts: &mut BTreeMap<String, usize>) {
    let n_open_i = raw.matches("\\(").count();
    let n_close_i = raw.matches("\\)").count();
    let n_open_d = count_delims(raw, "\\[");
    let n_close_d = count_delims(raw, "\\]");
    counts.insert("math_inline".to_string(), n_open_i);
    counts.insert("math_display".to_string(), n_open_d);
    if n_open_i != n_close_i {
        hard.push(json!({"class": "math_delim", "msg": format!("\\( {n_open_i} 处与 \\) {n_close_i} 处不配对")}));
    }
    if n_open_d != n_close_d {
        hard.push(json!({"class": "math_delim", "msg": format!("\\[ {n_open_d} 处与 \\] {n_close_d} 处不配对")}));
    }
    let re = Regex::new(r"(?s)\\\(.*?\\\)|\\\[.*?\\\]").unwrap();
    for m in re.find_iter(raw) {
        let mut depth = 0i32;
        let chars: Vec<char> = m.as_str().chars().collect();
        let mut i = 0usize;
        let mut bad = false;
        while i < chars.len() {
            let c = chars[i];
            if c == '\\' {
                i += 2;
                continue;
            }
            if c == '{' {
                depth += 1;
            } else if c == '}' {
                depth -= 1;
                if depth < 0 {
                    bad = true;
                    break;
                }
            }
            i += 1;
        }
        if bad || depth != 0 {
            hard.push(json!({"class": "math_brace", "msg": format!("TeX 花括号不平衡: {}", m.as_str().chars().take(100).collect::<String>())}));
        }
    }
    let n_uni = Regex::new(r"\\unicode\b|\\char\b").unwrap().find_iter(raw).count();
    if n_uni > 0 {
        warn.push(json!({"cls": "math_unicode", "msg": format!("\\unicode/\\char 共 {n_uni} 处（ADR-0049 渲染问题族，逐处核对）")}));
    }
}

fn check_tables(raw: &str, hard: &mut Vec<Value>, info: &mut Vec<Value>, counts: &mut BTreeMap<String, usize>) {
    let tables: Vec<&str> = TABLE_RE.find_iter(raw).map(|m| m.as_str()).collect();
    counts.insert("tables".to_string(), tables.len());
    let tr_re = Regex::new(r"(?i)<tr[\s>]").unwrap();
    for t in tables {
        if !tr_re.is_match(t) {
            hard.push(json!({"class": "table_no_row", "msg": format!("table 无 <tr>: {}", t.chars().take(100).collect::<String>())}));
        }
        if t.len() > 7 && TABLE_RE.is_match(&t[7..]) {
            info.push(json!({"cls": "nested_table", "msg": "嵌套 table（核对转换透传）"}));
        }
    }
}

fn check_structure(raw: &str, ids: &HashSet<String>, warn: &mut Vec<Value>, counts: &mut BTreeMap<String, usize>) {
    let heads: Vec<i32> = HEADING_RE
        .captures_iter(raw)
        .filter_map(|c| c.get(1).and_then(|m| m.as_str().parse().ok()))
        .collect();
    counts.insert("headings".to_string(), heads.len());
    for pair in heads.windows(2) {
        if pair[1] > pair[0] + 1 {
            warn.push(json!({"cls": "heading_skip", "msg": format!("标题层级跳档 h{}→h{}", pair[0], pair[1])}));
        }
    }
    if EMPTY_P_RE.is_match(raw) {
        let n = EMPTY_P_RE.find_iter(raw).count();
        warn.push(json!({"cls": "empty_paragraph", "msg": format!("存在空段落 <p></p>（共 {n} 处）")}));
    }
    let mut refs = HashSet::new();
    for c in HREF_RE.captures_iter(raw) {
        let h = unescape(c.get(1).map(|x| x.as_str()).unwrap_or(""));
        if let Some(f) = h.strip_prefix('#') {
            refs.insert(f.to_string());
        }
    }
    let mut orphans: Vec<&String> = ids
        .iter()
        .filter(|i| {
            (i.starts_with("note-") || i.starts_with("note_") || i.starts_with("fn-") || i.starts_with("fn_"))
                && !refs.contains(*i)
        })
        .collect();
    orphans.sort();
    if !orphans.is_empty() {
        let ids_v: Vec<&String> = orphans.into_iter().take(40).collect();
        warn.push(json!({"cls": "orphan_note", "msg": "无引用的 note/fn 定义", "ids": ids_v}));
    }
}

/// 外链状态缓存 TTL（天）：过期条目重新探测（ADR-0111 失效条件；089 SEP-008）。
const LINK_CACHE_TTL_DAYS: i64 = 7;

fn load_link_cache(path: &Path) -> serde_json::Map<String, Value> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn save_link_cache(path: &Path, cache: &serde_json::Map<String, Value>) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("建缓存目录失败：{e}"))?;
    }
    let text = serde_json::to_string_pretty(&Value::Object(cache.clone())).map_err(|e| e.to_string())?;
    crate::atomic_file::write_atomic_str(path, &format!("{text}\n")).map_err(|e| e.to_string())
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (i64::from(m) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn parse_iso_secs(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' || b[19] != b'Z'
    {
        return None;
    }
    let num = |a: usize, z: usize| s.get(a..z)?.parse::<i64>().ok();
    let (y, m, d) = (num(0, 4)?, num(5, 7)? as u32, num(8, 10)? as u32);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let (hh, mm, ss) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    Some(days_from_civil(y, m, d) * 86_400 + hh * 3600 + mm * 60 + ss)
}

fn cache_entry_fresh(entry: &Value, now_secs: i64) -> bool {
    // net_error 不入缓存（临时断网不得永久冒充死链）；其余按 checked_at 判 TTL。
    if entry.get("status").and_then(Value::as_str) == Some("net_error") {
        return false;
    }
    let Some(checked) = entry.get("checked_at").and_then(Value::as_str).and_then(parse_iso_secs) else {
        return false;
    };
    let age = now_secs.saturating_sub(checked);
    (0..=LINK_CACHE_TTL_DAYS * 86_400).contains(&age)
}

enum LinkProbe {
    Status(u16),
    Blocked(String),
    Dead,
}

fn probe_link(url: &str) -> LinkProbe {
    for attempt in 0..3 {
        let result = match crate::checks::net_guard::fetch_public(url, "HEAD", 30) {
            Ok(r) if r.status == 405 => crate::checks::net_guard::fetch_public(url, "GET", 30),
            other => other,
        };
        match result {
            Ok(r) => return LinkProbe::Status(r.status),
            Err(crate::checks::net_guard::FetchError::Blocked(err)) => return LinkProbe::Blocked(err),
            Err(crate::checks::net_guard::FetchError::Network(_)) => {}
        }
        if attempt < 2 {
            std::thread::sleep(Duration::from_secs(2 * (attempt as u64 + 1)));
        }
    }
    LinkProbe::Dead
}

fn status_alive(status: &Value) -> bool {
    matches!(status.as_u64(), Some(200 | 301 | 302 | 303 | 307 | 308 | 999))
}

/// 外链活体检查：URL 级缓存＋退避；死链 warn（登记不修），护栏拒绝单列 blocked。
fn net_check(
    root: &Path,
    external: &[String],
    warn: &mut Vec<Value>,
    counts: &mut BTreeMap<String, usize>,
    refresh: bool,
) {
    let cache_path = root.join("state").join("link_cache.json");
    let mut cache = load_link_cache(&cache_path);
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let mut dirty = false;
    let mut urls: Vec<&str> = external.iter().map(|s| s.as_str()).collect();
    urls.sort_unstable();
    urls.dedup();
    let mut dead: Vec<Value> = Vec::new();
    let mut blocked: Vec<Value> = Vec::new();
    let mut checked = 0usize;
    for url in urls {
        let lower = url.to_lowercase();
        if !lower.starts_with("http://") && !lower.starts_with("https://") {
            continue;
        }
        if let Err(err) = crate::checks::net_guard::validate_public_url(url) {
            blocked.push(json!({"url": url, "status": "blocked", "error": err}));
            continue;
        }
        let cached = if refresh {
            None
        } else {
            cache
                .get(url)
                .filter(|r| cache_entry_fresh(r, now_secs))
                .map(|r| r.get("status").cloned().unwrap_or(Value::Null))
        };
        let status = match cached {
            Some(s) => s,
            None => match probe_link(url) {
                LinkProbe::Status(code) => {
                    let v = json!(code);
                    cache.insert(url.to_string(), json!({"status": v, "checked_at": utc_now_iso()}));
                    dirty = true;
                    checked += 1;
                    v
                }
                LinkProbe::Blocked(err) => {
                    blocked.push(json!({"url": url, "status": "blocked", "error": err}));
                    continue;
                }
                LinkProbe::Dead => {
                    // 三次退避仍网络失败：不计入永久缓存（下次照常重试），只记本次告警。
                    checked += 1;
                    json!("net_error")
                }
            },
        };
        if !status_alive(&status) {
            dead.push(json!({"url": url, "status": status}));
        }
    }
    if dirty && let Err(err) = save_link_cache(&cache_path, &cache) {
        warn.push(json!({"cls": "link_cache_write_failed", "msg": "外链缓存写入失败", "error": err}));
    }
    counts.insert("net_checked".to_string(), checked);
    for d in dead {
        warn.push(json!({
            "cls": "dead_link",
            "url": d["url"],
            "status": d["status"],
            "note": "登记不修（上游时效，不属缺陷面；ADR-0062）",
        }));
    }
    for b in blocked {
        warn.push(json!({
            "cls": "blocked_url",
            "url": b["url"],
            "status": b["status"],
            "error": b["error"],
            "note": "安全护栏拒绝：非公网或非 http(s) 目标，不发起请求",
        }));
    }
}

fn audit_slug(
    root: &Path,
    slug: &str,
    catalog: &HashSet<String>,
    lower: &HashSet<String>,
    net: bool,
    net_refresh: bool,
) -> Option<Report> {
    let path = root.join("html").join(slug).join("index.html");
    let Ok(raw) = fs::read_to_string(&path) else {
        return None;
    };
    // Python 文本模式通用换行：CRLF/CR → LF。
    let raw = raw.replace("\r\n", "\n").replace('\r', "\n");
    let mut hard = Vec::new();
    let mut warn = Vec::new();
    let mut info = Vec::new();
    let mut counts = BTreeMap::new();
    check_page(&raw, &mut hard);
    let ids: HashSet<String> = ID_RE
        .captures_iter(&raw)
        .filter_map(|c| c.get(1).map(|m| unescape(m.as_str())))
        .collect();
    let external = check_links(root, &raw, slug, &ids, Some(catalog), lower, &mut hard, &mut counts);
    check_images(root, &raw, slug, &mut hard, &mut warn);
    check_math(&raw, &mut hard, &mut warn, &mut counts);
    check_tables(&raw, &mut hard, &mut info, &mut counts);
    check_structure(&raw, &ids, &mut warn, &mut counts);
    check_typo(&text_nodes(&raw), &mut warn);
    if net {
        net_check(root, &external, &mut warn, &mut counts, net_refresh);
    }
    Some(Report {
        slug: slug.to_string(),
        hard,
        warn,
        info: info.len(),
        counts,
        checked_at: utc_now_iso(),
    })
}

fn load_catalog(root: &Path) -> Result<HashSet<String>, String> {
    let path = root.join("baseline").join("entries.json");
    let bytes = fs::read(&path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    let text = String::from_utf8_lossy(bytes);
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("解析 {} 失败：{e}", path.display()))?;
    let entries = v
        .get("entries")
        .and_then(|x| x.as_array())
        .ok_or_else(|| format!("{} 缺 entries 数组", path.display()))?;
    Ok(entries
        .iter()
        .filter_map(|e| e.get("slug").and_then(|s| s.as_str()).map(|s| s.to_string()))
        .collect())
}

pub fn run(root: &Path, all: bool, net: bool, net_refresh: bool, slugs: &[String]) -> Envelope {
    let mut targets: Vec<String> = if all {
        let mut v = Vec::new();
        if let Ok(entries) = fs::read_dir(root.join("html")) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() && p.join("index.html").exists() {
                    v.push(e.file_name().to_string_lossy().to_string());
                }
            }
        }
        v.sort();
        v
    } else {
        slugs.to_vec()
    };
    if targets.is_empty() {
        return Envelope::new("check.en-source", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "给 <slug> 或 --all")]);
    }
    let catalog = match load_catalog(root) {
        Ok(c) => c,
        Err(err) => {
            return Envelope::new("check.en-source", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_CATALOG", err)]);
        }
    };
    let lower: HashSet<String> = catalog.iter().map(|s| s.to_lowercase()).collect();
    let mut reports = Vec::new();
    let mut errors = 0usize;
    let mut hard_total = 0usize;
    for slug in targets.drain(..) {
        match audit_slug(root, &slug, &catalog, &lower, net, net_refresh) {
            Some(rep) => {
                hard_total += rep.hard.len();
                reports.push(rep);
            }
            None => errors += 1,
        }
    }
    let exit = if hard_total > 0 {
        EXIT_VIOLATION
    } else if errors > 0 {
        2
    } else {
        EXIT_OK
    };
    let summary = Summary {
        slugs: reports.len(),
        hard_total,
        errors,
        reports,
    };
    let mut envelope =
        Envelope::new("check.en-source", exit).with_data(serde_json::to_value(&summary).unwrap_or(json!({})));
    if hard_total > 0 {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_EN_SOURCE", format!("{hard_total} 处硬问题"))]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubled_word_across_newline() {
        let mut warn = Vec::new();
        check_typo("Karyn Lai and Wai\nWai Chiu (eds.)", &mut warn);
        assert!(
            warn.iter()
                .any(|w| w.get("kind").and_then(|k| k.as_str()) == Some("doubled_word")),
            "{warn:?}"
        );
    }

    #[test]
    fn line_break_is_not_display_math() {
        let raw = r"\[x\] \begin{align} a \\[1em] b \end{align}";
        let mut hard = Vec::new();
        let mut warn = Vec::new();
        let mut counts = BTreeMap::new();
        check_math(raw, &mut hard, &mut warn, &mut counts);
        assert_eq!(counts.get("math_display"), Some(&1));
        assert!(hard.is_empty(), "{hard:?}");
    }

    #[test]
    fn unbalanced_display_is_hard() {
        let raw = r"\[x";
        let mut hard = Vec::new();
        let mut warn = Vec::new();
        let mut counts = BTreeMap::new();
        check_math(raw, &mut hard, &mut warn, &mut counts);
        assert!(
            hard.iter()
                .any(|h| h.get("class").and_then(|c| c.as_str()) == Some("math_delim")),
            "{hard:?}"
        );
    }

    #[test]
    fn blocked_url_is_not_net_checked() {
        let root = std::env::temp_dir().join(format!("sep-en-source-{}-blocked", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("state")).unwrap();
        let mut warn = Vec::new();
        let mut counts = BTreeMap::new();
        net_check(
            &root,
            &["http://127.0.0.1/x".to_string()],
            &mut warn,
            &mut counts,
            false,
        );
        assert_eq!(warn[0]["cls"], "blocked_url", "{warn:?}");
        assert_eq!(counts.get("net_checked").copied().unwrap_or(0), 0);
        let _ = fs::remove_dir_all(&root);
    }

    // ---- K2 覆盖率补测（2026-12-27） ----

    #[test]
    fn k2_time_and_text_helpers() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        let now = utc_now_iso();
        assert!(now.len() == 20 && now.ends_with('Z'), "{now}");
        assert_eq!(char_window("abcdef", 2, 4, 1), "bcde");
        let stripped = strip_math_delims(r"a \(x\) b \[y\] c");
        assert!(!stripped.contains("\\(") && !stripped.contains("\\["));
        assert_eq!(strip_math_delims(r"a \(x b"), r"a \(x b");
        let t = text_nodes("<script>js</script><style>css</style><!--c--><p>Hello &amp; world</p>");
        assert!(t.contains("Hello & world"), "{t}");
        assert!(!t.contains("js") && !t.contains("css"));
        assert_eq!(normalize_path("/a/b/../c/"), "/a/c/");
        assert_eq!(normalize_path("a/./b"), "/a/b");
    }

    #[test]
    fn k2_classify_and_targets() {
        assert_eq!(
            classify("https://example.org/x", "demo"),
            ("external", Some("https://example.org/x".to_string()), None)
        );
        assert_eq!(
            classify("https://plato.stanford.edu/entries/demo/#s1", "demo"),
            ("entry", Some("demo/".to_string()), Some("s1".to_string()))
        );
        assert_eq!(classify("#frag", "demo"), ("fragment", None, Some("frag".to_string())));
        let (sc, tgt, frag) = classify("notes.html#note-1", "demo");
        assert_eq!(sc, "entry");
        assert_eq!(tgt.as_deref(), Some("demo/notes.html"));
        assert_eq!(frag.as_deref(), Some("note-1"));
        assert_eq!(classify("mailto:a@b.c", "demo").0, "site");
        assert_eq!(classify("javascript:void(0)", "demo").0, "site");
        assert_eq!(classify("ftp://x/y", "demo").0, "site");
        let cat: HashSet<String> = ["other".to_string()].into_iter().collect();
        assert_eq!(entry_target("demo", "other/frag/", Some(&cat)).0, "other");
        assert_eq!(
            entry_target("demo", "demo/sub.html", Some(&cat)),
            ("demo".to_string(), Some("sub.html".to_string()))
        );
        assert_eq!(
            entry_target("demo", "zzz", Some(&cat)),
            ("demo".to_string(), Some("zzz".to_string()))
        );
        assert_eq!(entry_target("demo", "", None), ("demo".to_string(), None));
    }

    #[test]
    fn k2_check_page_typo_math_tables_structure() {
        let mut hard = Vec::new();
        check_page("<html><body>x", &mut hard);
        assert_eq!(hard[0]["class"], "truncation");
        let mut hard = Vec::new();
        check_page("<html>Just a moment</body></html>", &mut hard);
        assert!(hard.iter().any(|h| h["class"] == "error_page"));
        let mut hard = Vec::new();
        check_page("<html><body><p>ok</p></body></html>", &mut hard);
        assert!(hard.is_empty());

        let mut warn = Vec::new();
        check_typo("word 1s pp.12 x,y foo,, and the the end", &mut warn);
        let kinds: HashSet<String> = warn
            .iter()
            .filter_map(|w| w.get("kind").and_then(|k| k.as_str()).map(str::to_string))
            .collect();
        assert!(kinds.contains("pp_no_space"), "{warn:?}");
        assert!(kinds.contains("comma_no_space"), "{warn:?}");
        assert!(kinds.contains("punct_run"), "{warn:?}");
        assert!(kinds.contains("doubled_word"), "{warn:?}");
        assert!(kinds.contains("digit_for_letter"), "{warn:?}");

        let mut hard = Vec::new();
        let mut warn = Vec::new();
        let mut counts = BTreeMap::new();
        check_math(r"\(a {b\) \unicode \]", &mut hard, &mut warn, &mut counts);
        let cls: HashSet<String> = hard
            .iter()
            .filter_map(|h| h.get("class").and_then(|c| c.as_str()).map(str::to_string))
            .collect();
        assert!(cls.contains("math_brace"), "{hard:?}");
        assert!(cls.contains("math_delim"), "{hard:?}");
        assert!(warn.iter().any(|w| w["cls"] == "math_unicode"));

        let mut hard = Vec::new();
        let mut info = Vec::new();
        let mut counts = BTreeMap::new();
        check_tables("<table><tr><td>x</td></tr></table>", &mut hard, &mut info, &mut counts);
        assert_eq!(counts.get("tables"), Some(&1));
        assert!(hard.is_empty());
        check_tables("<table></table>", &mut hard, &mut info, &mut counts);
        assert!(hard.iter().any(|h| h["class"] == "table_no_row"));
        check_tables(
            "<table><tr><td><table><tr><td>y</td></tr></table></td></tr></table>",
            &mut hard,
            &mut info,
            &mut counts,
        );
        assert!(info.iter().any(|i| i["cls"] == "nested_table"));

        let mut warn = Vec::new();
        let mut counts = BTreeMap::new();
        let ids: HashSet<String> = ["note-1".to_string()].into_iter().collect();
        check_structure("<h2>A</h2><h4>B</h4><p></p><p>x</p>", &ids, &mut warn, &mut counts);
        let wcls: HashSet<String> = warn
            .iter()
            .filter_map(|w| w.get("cls").and_then(|c| c.as_str()).map(str::to_string))
            .collect();
        assert!(wcls.contains("heading_skip"), "{warn:?}");
        assert!(wcls.contains("empty_paragraph"), "{warn:?}");
        assert!(wcls.contains("orphan_note"), "{warn:?}");
        let mut warn = Vec::new();
        check_structure(
            "<h2>A</h2><p><a href=\"#note-1\">n</a></p>",
            &ids,
            &mut warn,
            &mut counts,
        );
        assert!(!warn.iter().any(|w| w["cls"] == "orphan_note"));
    }

    #[test]
    fn k2_links_images_and_cache() {
        let root = std::env::temp_dir().join(format!("sep-en-source-{}-k2", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("html/demo")).unwrap();
        fs::write(root.join("html/demo/sub.html"), "x").unwrap();
        fs::write(root.join("html/demo/pic.png"), "x").unwrap();
        let raw = r##"<a href="#nope">x</a><a href="sub.html">s</a><a href="missing.html">m</a><a href="/entries/other/">o</a><a href="https://example.org/page">e</a>"##;
        let ids: HashSet<String> = HashSet::new();
        let catalog: HashSet<String> = ["other", "demo"].iter().map(|s| s.to_string()).collect();
        let lower: HashSet<String> = catalog.iter().map(|s| s.to_lowercase()).collect();
        let mut hard = Vec::new();
        let mut counts = BTreeMap::new();
        let ext = check_links(&root, raw, "demo", &ids, Some(&catalog), &lower, &mut hard, &mut counts);
        assert_eq!(ext.len(), 1);
        assert_eq!(counts.get("external_links"), Some(&1));
        assert_eq!(counts.get("entry_links"), Some(&1));
        let cls: Vec<&str> = hard
            .iter()
            .filter_map(|h| h.get("class").and_then(|c| c.as_str()))
            .collect();
        assert!(cls.contains(&"anchor_missing"), "{hard:?}");
        assert!(cls.contains(&"asset_missing"), "{hard:?}");
        let mut hard = Vec::new();
        let mut warn = Vec::new();
        check_images(
            &root,
            "<img src=\"pic.png\" alt=\"x\"><img src=\"/entries/nope.png\" alt=\"y\"><img>",
            "demo",
            &mut hard,
            &mut warn,
        );
        assert!(hard.iter().any(|h| h["class"] == "asset_missing"));
        assert!(hard.iter().any(|h| h["class"] == "img_no_src"));
        let cache_path = root.join("state/link_cache.json");
        let mut cache = serde_json::Map::new();
        let now = utc_now_iso();
        cache.insert(
            "https://example.org/dead".into(),
            json!({"status": 404, "checked_at": now}),
        );
        cache.insert(
            "https://example.org/alive".into(),
            json!({"status": 200, "checked_at": now}),
        );
        save_link_cache(&cache_path, &cache).expect("save cache");
        let loaded = load_link_cache(&cache_path);
        assert_eq!(loaded.len(), 2);
        let mut warn = Vec::new();
        let mut counts = BTreeMap::new();
        net_check(
            &root,
            &[
                "https://example.org/dead".to_string(),
                "https://example.org/alive".to_string(),
            ],
            &mut warn,
            &mut counts,
            false,
        );
        assert!(warn.iter().any(|w| w["cls"] == "dead_link"));
        assert!(status_alive(&json!(200)));
        assert!(!status_alive(&json!(404)));
        assert!(!status_alive(&json!("net_error")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn k2_audit_slug_and_run() {
        let root = std::env::temp_dir().join(format!("sep-en-source-{}-run", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("html/demo")).unwrap();
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::write(
            root.join("html/demo/index.html"),
            "<html><body><h2 id=\"s1\">T</h2><p>Hello</p></body></html>",
        )
        .unwrap();
        fs::write(
            root.join("baseline/entries.json"),
            "{\"entries\":[{\"slug\":\"demo\"}]}",
        )
        .unwrap();
        let env = run(&root, false, false, false, &["demo".to_string()]);
        assert_eq!(env.exit_code, EXIT_OK, "{env:?}");
        assert_eq!(env.data["slugs"], 1);
        let env = run(&root, true, false, false, &[]);
        assert_eq!(env.exit_code, EXIT_OK);
        let env = run(&root, false, false, false, &[]);
        assert_eq!(env.exit_code, 2);
        let env = run(&root, false, false, false, &["no-such-slug".to_string()]);
        assert_eq!(env.exit_code, 2);
        assert_eq!(env.data["errors"], 1);
        let cat = load_catalog(&root).unwrap();
        assert!(cat.contains("demo"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn k3_missing_or_invalid_catalog_is_data_error() {
        let root = std::env::temp_dir().join(format!("sep-en-source-{}-catalog", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("html/demo")).unwrap();
        fs::write(root.join("html/demo/index.html"), "<html><body><p>ok</p></body></html>").unwrap();
        let env = run(&root, false, false, false, &["demo".to_string()]);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{env:?}");
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_CATALOG" && e.message.contains("entries.json")),
            "{:?}",
            env.errors
        );
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::write(root.join("baseline/entries.json"), "{broken").unwrap();
        let env = run(&root, false, false, false, &["demo".to_string()]);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_CATALOG" && e.message.contains("解析")),
            "{:?}",
            env.errors
        );
        fs::write(root.join("baseline/entries.json"), "{\"entries\": {}}").unwrap();
        let env = run(&root, false, false, false, &["demo".to_string()]);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_CATALOG" && e.message.contains("entries")),
            "{:?}",
            env.errors
        );
        let _ = fs::remove_dir_all(&root);
    }
}
