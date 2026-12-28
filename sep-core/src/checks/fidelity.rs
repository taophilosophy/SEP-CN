//! `sep check fidelity`：html→en 转换保真（064 T081；ADR-0063 不变量 I2/I3）。
//!
//! 默认档 I2-lite 只查基线钉（md/source sha256）；`--deep` 走 I3 字母多重集比对。
//! 逐件独立，按 en 枚举序并行、按序收集，输出与 Python 版逐字对齐。

use crate::html_entities::unescape;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

const ALT_MIN: usize = 40;
const MAX_SPAN: usize = 6000;
const SENTINEL: char = '\u{e000}';

static HEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<!--\s*BEGIN ARTICLE HTML\s*-->").unwrap());
static TAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<!--\s*END ARTICLE HTML\s*-->").unwrap());
static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static SCRIPT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<script\b.*?</script>").unwrap());
static STYLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<style\b.*?</style>").unwrap());
static BLOCK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)</?(?:p|div|br|li|ul|ol|dl|dt|dd|h[1-6]|table|thead|tbody|tr|td|th|blockquote|pre|section|figure|figcaption|hr)\b[^>]*>",
    )
    .unwrap()
});
static SUP_MARK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)<sup[^>]*>\s*\[?\s*<a\b[^>]*>\s*[0-9]+[a-z]?[.]?\s*</a>\s*\]?\s*</sup>"#).unwrap()
});
static ANCHOR_NUM_DOT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<a\b[^>]*>\s*[0-9]+[a-z]?\.\s*</a>"#).unwrap());
static ANCHOR_NUM_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<a\b[^>]*>\s*[0-9]+[a-z]?\s*</a>"#).unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static ALT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"alt="([^"]*)""#).unwrap());
static NOTES_H2_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<h2[^>]*>\s*Notes to[\s\S]{0,300}?</h2>").unwrap());
static DIV_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<div\b|</div\s*>").unwrap());
static SUPP_LINE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^#\s+.*（supplement）\s*$|^>\s*（《.*》词条补充材料.*）\s*$").unwrap());
static CONV_NOTE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^>\s*原文参考文献已转为脚注引用.*$").unwrap());
static AUTHOR_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\*[^*\n]+\*\s*$").unwrap());
static FENCE_BODY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?ms)^```[^\n]*\n(.*?)^```").unwrap());
static TEX_IN_FENCE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\[A-Za-z]+|[${}]").unwrap());
static CODE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").unwrap());
static MD_TAG_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)</?(?:",
        r"table|thead|tbody|tfoot|tr|td|th|div|span|img|a|p|br|em|i|b|strong|",
        r"ul|ol|li|dl|dt|dd|h[1-6]|sup|sub|math|semantics|annotation|caption|figure|",
        r"blockquote|pre|code|font|center|hr|col|colgroup|small|big|u|s",
        r")\b[^<>]*?>"
    ))
    .unwrap()
});
static MD_TARGET_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\((?:https?://(?:[^()]|\([^()]*\))*|mailto:[^()]*|[^()\s]*\.(?:md|html?|png|jpe?g|gif|svg|pdf|js|css)",
        r"(?:#[^()]*)?|#[^()]*|\.\.?/[^()]*)\)"
    ))
    .unwrap()
});
static LINK_TEXT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[([^\]]*)\]\([^)]*\)").unwrap());
static HEADING_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^#+\s*").unwrap());
static QUOTE_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^>\s*").unwrap());
static BULLET_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^[*+-]\s+").unwrap());
static EMPHASIS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[*_]{1,3}").unwrap());
static IMG_ALT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"!\[([^\[\]]*)\]\([^()]*\)").unwrap());
static FOOT_DEF_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\^[^\]]+\]:").unwrap());
static FOOT_MARK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\^[^\]]+\]").unwrap());
static REF_WORD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bReferences\b").unwrap());
static REF_WORD_LOWER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\breferences\b").unwrap());
static NOTE_HREF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)href="notes\.html#([A-Za-z0-9_-]+)""#).unwrap());
static NOTE_DEF_KEY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\[\^([^\]]+)\]:").unwrap());

const TITLE_ANNOT: [&str; 3] = ["（引用注释）", "（原文脚注，引自主文）", "（原文脚注）"];

#[derive(Debug, Clone, Serialize)]
struct Issue {
    slug: String,
    rule: &'static str,
    detail: String,
}

#[derive(Debug, Serialize)]
struct Report {
    schema: &'static str,
    checked: usize,
    deep_checked: usize,
    math_asymmetric: usize,
    issues: Vec<Issue>,
    issue_total: usize,
}

#[derive(Debug, Clone, Copy, Default)]
struct MathStats {
    spans: usize,
    oversize: usize,
    unclosed: usize,
}

fn read_text(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    Some(String::from_utf8_lossy(bytes).to_string())
}

fn sha256_file(path: &Path) -> Option<String> {
    let data = fs::read(path).ok()?;
    let mut hasher = Sha256::new();
    hasher.update(&data);
    Some(crate::hex_lower(hasher.finalize()))
}

fn load_baseline(root: &Path) -> Result<HashMap<String, Value>, String> {
    let path = root.join("baseline").join("entries.json");
    let text = fs::read_to_string(&path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let value: Value = serde_json::from_str(text).map_err(|e| format!("baseline/entries.json 非法：{e}"))?;
    let items = value
        .get("entries")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "baseline/entries.json 缺 entries 数组".to_string())?;
    Ok(items
        .iter()
        .filter_map(|rec| {
            rec.get("slug")
                .and_then(|s| s.as_str())
                .map(|s| (s.to_string(), rec.clone()))
        })
        .collect())
}

/// 一个受检对象：主文（`en/<letter>/<slug>.md`）或点号补充材料
/// （`en/<letter>/<slug>.<base>.md`）。`key` 是全库唯一显示名（主文＝slug，
/// 补充材料＝`<slug>.<base>`）。
#[derive(Debug, Clone)]
struct EntryRef {
    key: String,
    slug: String,
    base: Option<String>,
    relpath: PathBuf,
}

impl EntryRef {
    fn source_path(&self, root: &Path) -> PathBuf {
        let base = root.join("html").join(&self.slug);
        match &self.base {
            Some(b) => base.join(format!("{b}.html")),
            None => base.join("index.html"),
        }
    }

    fn md_name(&self) -> String {
        match &self.base {
            Some(b) => format!("{}.{}.md", self.slug, b),
            None => format!("{}.md", self.slug),
        }
    }
}

fn iter_entries(root: &Path, only: Option<&str>, letter: Option<&str>, limit: Option<usize>) -> Vec<EntryRef> {
    let mut out = Vec::new();
    let en = root.join("en");
    let Ok(entries) = fs::read_dir(&en) else {
        return out;
    };
    let mut dirs: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|d| d.chars().count() == 1 && d.chars().all(|c| c.is_ascii_digit() || c.is_ascii_lowercase()))
        .collect();
    dirs.sort();
    for dir in dirs {
        if letter.is_some_and(|l| l != dir) {
            continue;
        }
        let dir_path = en.join(&dir);
        let Ok(files) = fs::read_dir(&dir_path) else {
            continue;
        };
        let mut names: Vec<String> = files
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.ends_with(".md"))
            .collect();
        names.sort();
        for name in names {
            let stem = name.trim_end_matches(".md");
            let entry = match stem.split_once('.') {
                Some((slug, base)) if !slug.is_empty() && !base.is_empty() => EntryRef {
                    key: stem.to_string(),
                    slug: slug.to_string(),
                    base: Some(base.to_string()),
                    relpath: dir_path.join(&name),
                },
                Some(_) => continue,
                None => EntryRef {
                    key: stem.to_string(),
                    slug: stem.to_string(),
                    base: None,
                    relpath: dir_path.join(&name),
                },
            };
            if only.is_some_and(|o| o != entry.key) {
                continue;
            }
            out.push(entry);
            if limit.is_some_and(|n| out.len() >= n) {
                return out;
            }
        }
    }
    out
}

/// 摘要短显示：按字符截前 12 个，避免非 ASCII 基线值按字节切片落在字符中间 panic。
fn short_sha(s: &str) -> &str {
    match s.char_indices().nth(12) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

fn check_pins(slug: &str, relpath: &Path, baseline: &HashMap<String, Value>) -> Vec<Issue> {
    let Some(rec) = baseline.get(slug) else {
        return vec![Issue {
            slug: slug.to_string(),
            rule: "no-baseline",
            detail: "基线无该件记录".to_string(),
        }];
    };
    let yw = rec.get("yuanwen").cloned().unwrap_or(Value::Null);
    if !yw.is_object() || yw.as_object().is_none_or(|o| o.is_empty()) {
        return vec![Issue {
            slug: slug.to_string(),
            rule: "no-baseline",
            detail: "基线无 yuanwen 转换记录".to_string(),
        }];
    }
    let mut issues = Vec::new();
    let md_sha = yw.get("sha256").and_then(|v| v.as_str()).unwrap_or_default();
    if relpath.exists()
        && !md_sha.is_empty()
        && let Some(got) = sha256_file(relpath)
        && got != md_sha
    {
        issues.push(Issue {
            slug: slug.to_string(),
            rule: "md-hand-edited",
            detail: format!(
                "md sha256 {} ≠ 登记 {}（产物被手改或未重转即改字）",
                short_sha(&got),
                short_sha(md_sha)
            ),
        });
    }
    issues
}

fn strip_container(html: &str, marker: &str) -> String {
    let Some(i) = html.find(marker) else {
        return html.to_string();
    };
    let j = i + marker.len();
    let mut depth = 1i32;
    for m in DIV_TAG_RE.find_iter(&html[j..]) {
        if m.as_str().to_ascii_lowercase().starts_with("</") {
            depth -= 1;
        } else {
            depth += 1;
        }
        if depth == 0 {
            return format!("{}{}{}", &html[..i], " ", &html[j + m.end()..]);
        }
    }
    html[..i].to_string()
}

fn strip_math_ex(text: &str, dollars: bool) -> (String, MathStats) {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;
    let mut stats = MathStats::default();
    let mut openers: Vec<&str> = vec!["\\(", "\\[", "$$"];
    if dollars {
        openers.push("$");
    }
    while i < chars.len() {
        let mut opener: Option<&str> = None;
        for cand in &openers {
            let clen = cand.chars().count();
            if i + clen <= chars.len() && chars[i..i + clen].iter().copied().eq(cand.chars()) {
                opener = Some(cand);
                break;
            }
        }
        let escaped = i > 0 && chars[i - 1] == '\\';
        let opener = if escaped { None } else { opener };
        let Some(opener) = opener else {
            out.push(chars[i]);
            i += 1;
            continue;
        };
        let closer = match opener {
            "\\(" => "\\)",
            "\\[" => "\\]",
            "$$" => "$$",
            _ => "$",
        };
        let clen = closer.chars().count();
        let mut j = i + opener.chars().count();
        let mut found: Option<usize> = None;
        while j + clen <= chars.len() {
            let hit = chars[j..j + clen].iter().copied().eq(closer.chars());
            if hit && !(j > 0 && chars[j - 1] == '\\') {
                found = Some(j);
                break;
            }
            j += 1;
        }
        let Some(found) = found else {
            out.push(chars[i]);
            i += 1;
            stats.unclosed += 1;
            continue;
        };
        out.push(SENTINEL);
        stats.spans += 1;
        if found - i > MAX_SPAN {
            stats.oversize += 1;
        }
        i = found + clen;
    }
    (out, stats)
}

fn stream_from_text(text: &str) -> (String, MathStats) {
    let mut t = text.to_string();
    if let (Some(m), Some(e)) = (HEAD_RE.find(&t), TAIL_RE.find(&t)) {
        t = if m.end() <= e.start() {
            t[m.end()..e.start()].to_string()
        } else {
            String::new()
        };
    }
    t = strip_container(&t, "<div id=\"toc\"");
    t = COMMENT_RE.replace_all(&t, " ").to_string();
    t = SCRIPT_RE.replace_all(&t, " ").to_string();
    t = STYLE_RE.replace_all(&t, " ").to_string();
    t = BLOCK_RE.replace_all(&t, "\n").to_string();
    t = SUP_MARK_RE.replace_all(&t, " ").to_string();
    t = ANCHOR_NUM_DOT_RE.replace_all(&t, " ").to_string();
    t = ANCHOR_NUM_RE.replace_all(&t, " ").to_string();
    t = TAG_RE.replace_all(&t, "").to_string();
    t = unescape(&t);
    strip_math_ex(&t, false)
}

fn html_text(root: &Path, slug: &str) -> Option<(String, MathStats)> {
    let base = root.join("html").join(slug);
    let idx = base.join("index.html");
    if !idx.exists() {
        return None;
    }
    let raw = read_text(&idx)?;
    let (region_start, region_end) = match (HEAD_RE.find(&raw), TAIL_RE.find(&raw)) {
        (Some(m), Some(e)) => (m.end(), e.start()),
        _ => (0, raw.len()),
    };
    let region = if region_start <= region_end {
        COMMENT_RE.replace_all(&raw[region_start..region_end], " ").to_string()
    } else {
        String::new()
    };
    let mut alts: Vec<String> = ALT_RE
        .captures_iter(&region)
        .filter_map(|c| {
            let a = unescape(&c[1]);
            (a.chars().count() >= ALT_MIN).then_some(a)
        })
        .collect();
    let (mut text, mut stats) = stream_from_text(&raw);
    let notes_path = base.join("notes.html");
    if let Some(raw_notes) = read_text(&notes_path) {
        let raw_notes = NOTES_H2_RE.replace_all(&raw_notes, " Notes ").to_string();
        let nregion = COMMENT_RE.replace_all(&raw_notes, " ").to_string();
        alts.extend(ALT_RE.captures_iter(&nregion).filter_map(|c| {
            let a = unescape(&c[1]);
            (a.chars().count() >= ALT_MIN).then_some(a)
        }));
        let (t2, s2) = stream_from_text(&raw_notes);
        text.push('\n');
        text.push_str(&t2);
        stats.spans += s2.spans;
        stats.oversize += s2.oversize;
        stats.unclosed += s2.unclosed;
    }
    if !alts.is_empty() {
        text.push('\n');
        text.push_str(&alts.join("\n"));
    }
    Some((text, stats))
}

fn md_text(text: &str) -> (String, MathStats) {
    let mut t = text.to_string();
    t = SUPP_LINE_RE.replace_all(&t, " ").to_string();
    t = CONV_NOTE_RE.replace_all(&t, " ").to_string();
    // 作者行：仅 H1 之后、首个二级标题之前的首个整行 `*…*`
    let (head, sep, body) = match t.split_once("\n## ") {
        Some((h, b)) => (h.to_string(), "\n## ".to_string(), b.to_string()),
        None => (t.clone(), String::new(), String::new()),
    };
    let head = AUTHOR_LINE_RE.replace(&head, " ").to_string();
    t = format!("{head}{sep}{body}");
    t = FENCE_BODY_RE
        .replace_all(&t, |caps: &regex::Captures| {
            let body = &caps[1];
            if TEX_IN_FENCE_RE.is_match(body) {
                " ".to_string()
            } else {
                format!("\n{body}\n")
            }
        })
        .to_string();
    t = CODE_RE.replace_all(&t, " ").to_string();
    t = MD_TAG_RE
        .replace_all(&t, |caps: &regex::Captures| {
            let m = caps.get(0).map(|x| x.as_str()).unwrap_or("");
            let lower = m.to_ascii_lowercase();
            let has_eq = m.contains('=');
            let bare = {
                let inner = lower
                    .trim_start_matches("</")
                    .trim_start_matches('<')
                    .trim_start_matches('/');
                let name_end = inner.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(inner.len());
                let rest = &inner[name_end..];
                let rest = rest.strip_suffix('>').unwrap_or(rest);
                rest.is_empty() || rest == "/"
            };
            if has_eq || bare { " ".to_string() } else { m.to_string() }
        })
        .to_string();
    t = unescape(&t);
    let (mut t, stats) = strip_math_ex(&t, true);
    t = FOOT_DEF_PREFIX_RE.replace_all(&t, " ").to_string();
    t = FOOT_MARK_RE.replace_all(&t, " ").to_string();
    t = IMG_ALT_RE
        .replace_all(&t, |caps: &regex::Captures| {
            let alt = &caps[1];
            if alt.chars().count() >= ALT_MIN {
                format!(" {alt} ")
            } else {
                " ".to_string()
            }
        })
        .to_string();
    t = MD_TARGET_RE.replace_all(&t, " ").to_string();
    t = LINK_TEXT_RE.replace_all(&t, "$1").to_string();
    for a in TITLE_ANNOT {
        t = t.replace(a, " ");
    }
    t = HEADING_PREFIX_RE.replace_all(&t, " ").to_string();
    t = QUOTE_PREFIX_RE.replace_all(&t, " ").to_string();
    t = BULLET_PREFIX_RE.replace_all(&t, " ").to_string();
    t = EMPHASIS_RE.replace_all(&t, "").to_string();
    t = t.replace(['{', '}'], "").replace('|', " ");
    (t, stats)
}

fn tokens(text: &str) -> Vec<String> {
    let normalized: String = text.nfkd().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in normalized.chars() {
        let cp = ch as u32;
        let allowed = ch.is_ascii_alphanumeric()
            || (0x00C0..=0x024F).contains(&cp)
            || (0x0370..=0x03FF).contains(&cp)
            || (0x0400..=0x04FF).contains(&cp)
            || (0x4E00..=0x9FFF).contains(&cp);
        if allowed {
            cur.push(ch);
        } else if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out.into_iter()
        .map(|w| match w.to_lowercase().as_str() {
            "references" | "bibliography" => "bibliography".to_string(),
            _ => w,
        })
        .collect()
}

fn chars(text: &str) -> Vec<char> {
    let mut t = REF_WORD_RE.replace_all(text, "Bibliography").to_string();
    t = REF_WORD_LOWER_RE.replace_all(&t, "bibliography").to_string();
    let normalized: String = t.nfkd().collect();
    normalized
        .chars()
        .filter(|c| c.is_alphabetic() && canonical_combining_class(*c) == 0)
        .collect()
}

fn digit_count(text: &str) -> i64 {
    let normalized: String = text.nfkd().collect();
    normalized.chars().filter(|c| c.is_numeric()).count() as i64
}

/// 保序计数：首次出现顺序即 Python Counter 的插入序。
fn ordered_counts(items: Vec<char>) -> Vec<(char, usize)> {
    let mut order: Vec<char> = Vec::new();
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in items {
        let entry = counts.entry(c).or_insert(0);
        if *entry == 0 {
            order.push(c);
        }
        *entry += 1;
    }
    order.into_iter().map(|c| (c, counts[&c])).collect()
}

fn render_multiset(counts: &[(char, usize)]) -> String {
    let mut sorted = counts.to_vec();
    sorted.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    sorted
        .into_iter()
        .take(12)
        .map(|(c, n)| if n > 1 { format!("{c}×{n}") } else { c.to_string() })
        .collect()
}

fn word_diff(a: &str, b: &str) -> String {
    let ca_items = token_counts(tokens(a));
    let cb_items = token_counts(tokens(b));
    let ca: HashMap<String, usize> = ca_items.iter().cloned().collect();
    let cb: HashMap<String, usize> = cb_items.iter().cloned().collect();
    let miss: Vec<(String, usize)> = ca_items
        .iter()
        .filter(|(w, n)| cb.get(w).copied().unwrap_or(0) < *n)
        .map(|(w, n)| (w.clone(), n - cb.get(w).copied().unwrap_or(0)))
        .collect();
    let extra: Vec<(String, usize)> = cb_items
        .iter()
        .filter(|(w, n)| ca.get(w).copied().unwrap_or(0) < *n)
        .map(|(w, n)| (w.clone(), n - ca.get(w).copied().unwrap_or(0)))
        .collect();
    if miss.is_empty() && extra.is_empty() {
        return String::new();
    }
    let fmt = |c: &[(String, usize)]| -> String {
        let mut sorted = c.to_vec();
        sorted.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        sorted
            .into_iter()
            .take(5)
            .map(|(w, n)| if n > 1 { format!("{w}×{n}") } else { w })
            .collect::<Vec<_>>()
            .join("、")
    };
    format!("词元 缺[{}] 多[{}]", fmt(&miss), fmt(&extra))
}

fn token_counts(items: Vec<String>) -> Vec<(String, usize)> {
    let mut order: Vec<String> = Vec::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for w in items {
        let entry = counts.entry(w.clone()).or_insert(0);
        if *entry == 0 {
            order.push(w);
        }
        *entry += 1;
    }
    order
        .into_iter()
        .map(|w| {
            let n = counts[&w];
            (w, n)
        })
        .collect()
}

fn multiset_diff(a: &str, b: &str) -> Option<(usize, usize, String, String, String)> {
    let ca = ordered_counts(chars(a));
    let cb = ordered_counts(chars(b));
    let ca_map: HashMap<char, usize> = ca.iter().copied().collect();
    let cb_map: HashMap<char, usize> = cb.iter().copied().collect();
    let miss: Vec<(char, usize)> = ca
        .iter()
        .filter(|(c, n)| cb_map.get(c).copied().unwrap_or(0) < *n)
        .map(|(c, n)| (*c, n - cb_map.get(c).copied().unwrap_or(0)))
        .collect();
    let extra: Vec<(char, usize)> = cb
        .iter()
        .filter(|(c, n)| ca_map.get(c).copied().unwrap_or(0) < *n)
        .map(|(c, n)| (*c, n - ca_map.get(c).copied().unwrap_or(0)))
        .collect();
    if miss.is_empty() && extra.is_empty() {
        return None;
    }
    let n_missing: usize = miss.iter().map(|(_, n)| n).sum();
    let n_extra: usize = extra.iter().map(|(_, n)| n).sum();
    Some((
        n_missing,
        n_extra,
        render_multiset(&miss),
        render_multiset(&extra),
        word_diff(a, b),
    ))
}

/// I2-lite（点号件）：登记面沿用父词条的 `yuanwen.supplements`，源钉沿用
/// `files[].sha256`（`html/<slug>/<base>.html`）。补充材料暂无独立的 md sha 登记，
/// md 侧的手改由 I3（`--deep`）文字流判据兜底，不新造字段。
fn check_supplement_pins(entry: &EntryRef, root: &Path, baseline: &HashMap<String, Value>) -> Vec<Issue> {
    let Some(rec) = baseline.get(&entry.slug) else {
        return vec![Issue {
            slug: entry.key.clone(),
            rule: "no-baseline",
            detail: format!("基线无父词条记录 {}", entry.slug),
        }];
    };
    let yw = rec.get("yuanwen").cloned().unwrap_or(Value::Null);
    if !yw.is_object() || yw.as_object().is_none_or(|o| o.is_empty()) {
        return vec![Issue {
            slug: entry.key.clone(),
            rule: "no-baseline",
            detail: format!("基线无父词条 yuanwen 转换记录 {}", entry.slug),
        }];
    }
    let md_name = entry.md_name();
    let registered = yw
        .get("supplements")
        .and_then(|v| v.as_array())
        .is_some_and(|items| items.iter().any(|x| x.as_str() == Some(md_name.as_str())));
    if !registered {
        return vec![Issue {
            slug: entry.key.clone(),
            rule: "no-baseline",
            detail: format!("基线 yuanwen.supplements 未登记 {md_name}"),
        }];
    }
    let mut issues = Vec::new();
    let base = entry.base.as_deref().unwrap_or_default();
    let src_rel = format!("html/{}/{base}.html", entry.slug);
    let src_sha = rec
        .get("files")
        .and_then(|v| v.as_array())
        .and_then(|items| {
            items
                .iter()
                .find(|f| f.get("path").and_then(|p| p.as_str()) == Some(src_rel.as_str()))
        })
        .and_then(|f| f.get("sha256"))
        .and_then(|s| s.as_str())
        .unwrap_or_default()
        .to_string();
    let src_path = entry.source_path(root);
    if src_path.exists()
        && !src_sha.is_empty()
        && let Some(got) = sha256_file(&src_path)
        && got != src_sha
    {
        issues.push(Issue {
            slug: entry.key.clone(),
            rule: "source-drift",
            detail: format!(
                "html {base}.html sha256 {} ≠ 登记 {}（源变未重转）",
                short_sha(&got),
                short_sha(&src_sha)
            ),
        });
    }
    issues
}

/// 补充材料的源流：`html/<slug>/<base>.html` 正文 + 长 alt；转换器若把主文
/// notes.html 的脚注定义追加到 md 尾部（`[^note-…]`），这里按同一口径把对应
/// 定义体并入源流，避免把合法的“Notes 归位”误判为丢字。
fn supplement_html_text(root: &Path, entry: &EntryRef) -> Option<(String, MathStats)> {
    let base = entry.base.as_deref()?;
    let path = root.join("html").join(&entry.slug).join(format!("{base}.html"));
    let raw = read_text(&path)?;
    let (region_start, region_end) = match (HEAD_RE.find(&raw), TAIL_RE.find(&raw)) {
        (Some(m), Some(e)) => (m.end(), e.start()),
        _ => (0, raw.len()),
    };
    let region = if region_start <= region_end {
        COMMENT_RE.replace_all(&raw[region_start..region_end], " ").to_string()
    } else {
        String::new()
    };
    let alts: Vec<String> = ALT_RE
        .captures_iter(&region)
        .filter_map(|c| {
            let a = unescape(&c[1]);
            (a.chars().count() >= ALT_MIN).then_some(a)
        })
        .collect();
    let (mut text, mut stats) = stream_from_text(&raw);
    if !alts.is_empty() {
        text.push('\n');
        text.push_str(&alts.join("\n"));
    }
    let notes_path = root.join("html").join(&entry.slug).join("notes.html");
    if let Some(notes_raw) = read_text(&notes_path) {
        let visible = COMMENT_RE.replace_all(&raw, " ");
        let mut wanted: HashSet<String> = HashSet::new();
        for c in NOTE_HREF_RE.captures_iter(&visible) {
            let frag = &c[1];
            wanted.insert(if frag.starts_with("note-") {
                frag.to_string()
            } else {
                format!("note-{frag}")
            });
        }
        if !wanted.is_empty() {
            let defs = crate::yuanwen::notes::convert_notes(&notes_raw, &entry.slug);
            let selected: Vec<String> = defs
                .into_iter()
                .filter(|d| {
                    NOTE_DEF_KEY_RE
                        .captures(d)
                        .and_then(|c| c.get(1))
                        .is_some_and(|m| wanted.contains(m.as_str()))
                })
                .collect();
            if !selected.is_empty() {
                // 转换器在追加脚注定义前固定写一节题
                // `## Notes（原文脚注，引自主文）`；整块按 md 规范化，使定义体内
                // 的整行强调不被 AUTHOR_LINE_RE 误当作者行（note-33 判例）。
                let block = format!("\n## Notes（原文脚注，引自主文）\n\n{}", selected.join("\n\n"));
                let (norm, ns) = md_text(&block);
                text.push('\n');
                text.push_str(&norm);
                stats.spans += ns.spans;
                stats.oversize += ns.oversize;
                stats.unclosed += ns.unclosed;
            }
        }
    }
    Some((text, stats))
}

fn source_html_text(root: &Path, entry: &EntryRef) -> Option<(String, MathStats)> {
    match &entry.base {
        Some(_) => supplement_html_text(root, entry),
        None => html_text(root, &entry.slug),
    }
}

fn check_entry(
    root: &Path,
    entry: &EntryRef,
    baseline: &HashMap<String, Value>,
    deep: bool,
) -> (Vec<Issue>, bool, bool) {
    let mut issues = if entry.base.is_some() {
        check_supplement_pins(entry, root, baseline)
    } else {
        check_pins(&entry.key, &entry.relpath, baseline)
    };
    // 主文源钉核对：html/<slug>/index.html（补充材料源钉见 check_supplement_pins）
    if entry.base.is_none()
        && let Some(rec) = baseline.get(&entry.key)
        && let Some(yw) = rec.get("yuanwen")
    {
        let src_sha = yw.get("source_sha256").and_then(|v| v.as_str()).unwrap_or_default();
        let src_path = root.join("html").join(&entry.key).join("index.html");
        if src_path.exists()
            && !src_sha.is_empty()
            && let Some(got) = sha256_file(&src_path)
            && got != src_sha
        {
            issues.push(Issue {
                slug: entry.key.clone(),
                rule: "source-drift",
                detail: format!(
                    "html index.html sha256 {} ≠ 登记 {}（源变未重转）",
                    short_sha(&got),
                    short_sha(src_sha)
                ),
            });
        }
    }
    if !deep {
        return (issues, false, false);
    }
    let Some((a, st_a)) = source_html_text(root, entry) else {
        return (issues, false, false);
    };
    let Some(raw) = read_text(&entry.relpath) else {
        return (issues, false, false);
    };
    let (b, st_b) = md_text(&raw);
    let asym =
        st_a.spans != st_b.spans || st_a.oversize > 0 || st_b.oversize > 0 || st_a.unclosed > 0 || st_b.unclosed > 0;
    if let Some((n_missing, n_extra, missing, extra, _words)) = multiset_diff(&a, &b) {
        let dd = digit_count(&a) - digit_count(&b);
        if !asym {
            issues.push(Issue {
                slug: entry.key.clone(),
                rule: "text-stream-diff",
                detail: format!("缺 {n_missing} 字母“{missing}”；多 {n_extra}“{extra}”；数字差 {dd:+}（软信号）"),
            });
        } else {
            issues.push(Issue {
                slug: entry.key.clone(),
                rule: "math-asymmetric-diff",
                detail: format!(
                    "跨度 html {}(超{}/缺{}) / md {}(超{}/缺{}) 不对称；字母差 缺{} 多{}（判据不适用，审计档）",
                    st_a.spans,
                    st_a.oversize,
                    st_a.unclosed,
                    st_b.spans,
                    st_b.oversize,
                    st_b.unclosed,
                    n_missing,
                    n_extra
                ),
            });
        }
    }
    (issues, true, asym)
}

pub fn run(
    root: &Path,
    slug: Option<&str>,
    letter: Option<&str>,
    limit: Option<usize>,
    deep: bool,
    gate: bool,
    dump: bool,
) -> Envelope {
    let entries = iter_entries(root, slug, letter, limit);
    if dump {
        if slug.is_none() {
            return Envelope::new("check.fidelity", 2)
                .with_errors(vec![Diagnostic::error("E_INPUT", "--dump 需配 --slug")]);
        }
        let Some(entry) = entries.first() else {
            return Envelope::new("check.fidelity", 2).with_errors(vec![Diagnostic::error("E_INPUT", "en 侧缺失")]);
        };
        let Some((a, sa)) = source_html_text(root, entry) else {
            return Envelope::new("check.fidelity", 2).with_errors(vec![Diagnostic::error("E_INPUT", "html 侧缺失")]);
        };
        let b = read_text(&entry.relpath).map(|raw| md_text(&raw).0).unwrap_or_default();
        return Envelope::new("check.fidelity", EXIT_OK).with_data(json!({
            "dump": true,
            "slug": entry.key,
            "a": a,
            "b": b,
            "sa": [sa.spans, sa.oversize, sa.unclosed],
        }));
    }
    let baseline = match load_baseline(root) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.fidelity", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_DATA", e)]);
        }
    };
    let results: Vec<(Vec<Issue>, bool, bool)> = entries
        .par_iter()
        .map(|entry| check_entry(root, entry, &baseline, deep))
        .collect();
    let mut issues = Vec::new();
    let mut deep_checked = 0usize;
    let mut math_asymmetric = 0usize;
    for (file_issues, deep_done, asym) in results {
        issues.extend(file_issues);
        if deep_done {
            deep_checked += 1;
        }
        if asym {
            math_asymmetric += 1;
        }
    }
    let issue_total = issues.len();
    // 全部受检件都无基线记录（如 baseline/entries.json 为空表）等于一件未核，不得假绿。
    let all_unverified =
        !entries.is_empty() && issues.len() == entries.len() && issues.iter().all(|i| i.rule == "no-baseline");
    let blocking = all_unverified || issues.iter().any(|i| i.rule != "no-baseline");
    let exit = if gate && blocking { EXIT_VIOLATION } else { EXIT_OK };
    let report = Report {
        schema: "sep-cn-yuanwen-fidelity/1",
        checked: entries.len(),
        deep_checked,
        math_asymmetric,
        issues: issues.into_iter().take(400).collect(),
        issue_total,
    };
    let mut envelope =
        Envelope::new("check.fidelity", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_FIDELITY",
            format!("{issue_total} 项转换保真问题"),
        )]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("sep-core 应有仓库父目录")
            .to_path_buf()
    }

    fn check_one(root: &Path, key: &str, deep: bool) -> (Vec<Issue>, bool, bool) {
        let entries = iter_entries(root, Some(key), None, None);
        assert_eq!(entries.len(), 1, "应恰好枚举到 {key}：{entries:?}");
        let baseline = load_baseline(root).expect("仓库基线应可读");
        check_entry(root, &entries[0], &baseline, deep)
    }

    #[test]
    fn math_spans_are_balanced_on_simple_cases() {
        let (t, s) = strip_math_ex("a\\(x\\)b", true);
        assert_eq!(t, format!("a{SENTINEL}b"));
        assert_eq!(s.spans, 1);
    }

    #[test]
    fn tokens_alias_references() {
        assert_eq!(tokens("References Bibliography"), vec!["bibliography"; 2]);
    }

    #[test]
    fn iter_entries_includes_dotted_supplements() {
        let entries = iter_entries(&repo_root(), Some("abduction.peirce"), None, None);
        assert_eq!(entries.len(), 1);
        let entry = &entries[0];
        assert_eq!(entry.slug, "abduction");
        assert_eq!(entry.base.as_deref(), Some("peirce"));
        assert_eq!(entry.md_name(), "abduction.peirce.md");
        assert!(entry.source_path(&repo_root()).is_file());
    }

    /// A5.4 回归：body（本包 index 直链）。
    #[test]
    fn supplement_body_regression_is_clean() {
        let root = repo_root();
        let (issues, deep_done, _) = check_one(&root, "abduction.peirce", true);
        assert!(deep_done, "body 件应完成 I3 深判");
        assert!(issues.is_empty(), "abduction.peirce 不应有保真问题：{issues:?}");
    }

    /// A5.4 回归：chain（仅被 notes.html 引用）。
    #[test]
    fn supplement_chain_regression_is_clean() {
        let root = repo_root();
        let (issues, deep_done, _) = check_one(&root, "evil.alternate", true);
        assert!(deep_done, "chain 件应完成 I3 深判");
        assert!(issues.is_empty(), "evil.alternate 不应有保真问题：{issues:?}");
    }

    /// A5.4 回归：shared（两件均归包含包；数学跨度不对称属既有审计档，
    /// 但不得出现 text-stream-diff）。
    #[test]
    fn supplement_shared_regression_is_checked() {
        let root = repo_root();
        for key in ["goedel.incompleteness-hilbert", "set-theory.basic-set-theory"] {
            let (issues, deep_done, _) = check_one(&root, key, true);
            assert!(deep_done, "{key} 应完成 I3 深判");
            assert!(
                issues.iter().all(|i| i.rule != "text-stream-diff"),
                "{key} 不应有文字流差异：{issues:?}"
            );
            assert!(
                issues.iter().all(|i| i.rule == "math-asymmetric-diff"),
                "{key} 的告警只能是既有数学审计档：{issues:?}"
            );
        }
    }

    struct TempRoot(PathBuf);

    impl TempRoot {
        fn new(tag: &str) -> Self {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let path = std::env::temp_dir().join(format!("sep-fidelity-{tag}-{}-{nanos}", std::process::id()));
            fs::create_dir_all(&path).expect("建临时根");
            Self(path)
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn write_text(path: &Path, text: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("建父目录");
        }
        let mut f = fs::File::create(path).expect("写文件");
        f.write_all(text.as_bytes()).expect("写内容");
    }

    /// A5.4 反例：点号文件 md 与源文字流不一致，`--gate --deep` 必须红。
    #[test]
    fn supplement_mismatch_turns_red() {
        let tmp = TempRoot::new("mismatch");
        let root = &tmp.0;
        let html = "<!-- BEGIN ARTICLE HTML --><p>Alpha beta gamma.</p><!-- END ARTICLE HTML -->";
        write_text(&root.join("html").join("pkg").join("s1.html"), html);
        let md = "Alpha beta delta.";
        write_text(&root.join("en").join("t").join("pkg.s1.md"), md);
        let src_sha = sha256_file(&root.join("html").join("pkg").join("s1.html")).expect("源 sha");
        let baseline = json!({
            "schema": "sep-cn-baseline/1",
            "entries": [{
                "slug": "pkg",
                "files": [{
                    "path": "html/pkg/s1.html",
                    "sha256": src_sha,
                    "bytes": html.len(),
                    "kind": "supplement"
                }],
                "yuanwen": {
                    "md": "en/t/pkg.md",
                    "sha256": "0000000000000000000000000000000000000000000000000000000000000000",
                    "source_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
                    "supplements": ["pkg.s1.md"]
                }
            }]
        });
        write_text(
            &root.join("baseline").join("entries.json"),
            &serde_json::to_string_pretty(&baseline).expect("序列化基线"),
        );
        let env = run(root, Some("pkg.s1"), None, None, true, true, false);
        assert_ne!(env.exit_code, EXIT_OK, "失配反例应被 --gate --deep 拦住");
        let data = env.data.as_object().expect("报告对象");
        assert_eq!(data.get("checked").and_then(|v| v.as_u64()), Some(1));
        assert_eq!(data.get("deep_checked").and_then(|v| v.as_u64()), Some(1));
        let issues = data.get("issues").and_then(|v| v.as_array()).expect("issues");
        assert!(
            issues
                .iter()
                .any(|i| i.get("rule").and_then(|r| r.as_str()) == Some("text-stream-diff")),
            "应报 text-stream-diff：{issues:?}"
        );
    }

    /// A-01 回归：baseline 缺失、坏 JSON、缺 entries 数组都必须显式数据错误，不得静默按空表通过。
    #[test]
    fn missing_or_invalid_baseline_is_data_error() {
        for (tag, content) in [
            ("missing", None),
            ("bad-json", Some("{not json")),
            ("no-entries", Some("{}")),
        ] {
            let tmp = TempRoot::new(tag);
            let root = &tmp.0;
            write_text(&root.join("en").join("a").join("x.md"), "# X\n");
            if let Some(text) = content {
                write_text(&root.join("baseline").join("entries.json"), text);
            }
            let env = run(root, None, None, None, false, true, false);
            assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{tag} 应判数据错误，不得假绿");
            assert!(
                env.errors.iter().any(|e| e.code == "E_DATA"),
                "{tag} 应带 E_DATA：{:?}",
                env.errors
            );
        }
    }

    #[test]
    fn non_ascii_baseline_sha_does_not_panic() {
        // A-23 回归：基线 sha 若被填写为非 ASCII 串，定长字节切片会落在字符中间 panic。
        let tmp = TempRoot::new("utf8-sha");
        let root = &tmp.0;
        let rel = root.join("en").join("t").join("pkg.md");
        write_text(&rel, "# T\n");
        let md_sha = "a中中中中";
        let mut baseline = HashMap::new();
        baseline.insert(
            "pkg".to_string(),
            json!({
                "slug": "pkg",
                "yuanwen": {"md": "en/t/pkg.md", "sha256": md_sha}
            }),
        );
        let issues = check_pins("pkg", &rel, &baseline);
        let hit = issues
            .iter()
            .find(|i| i.rule == "md-hand-edited")
            .expect("应报 md-hand-edited");
        assert!(hit.detail.contains(md_sha), "{}", hit.detail);
        // 超过 12 字符的多字节串按字符截断。
        let long = "中".repeat(13);
        assert_eq!(short_sha(&long), "中".repeat(12));
        assert_eq!(short_sha(md_sha), md_sha);
    }

    /// A-01 回归：baseline 为空表而 en 有件时，`--gate` 不得放行（全部条目未核即阻断）。
    #[test]
    fn empty_baseline_with_entries_blocks_gate() {
        let tmp = TempRoot::new("empty-baseline");
        let root = &tmp.0;
        write_text(&root.join("en").join("a").join("x.md"), "# X\n");
        write_text(&root.join("baseline").join("entries.json"), r#"{"entries": []}"#);
        let env = run(root, None, None, None, false, true, false);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "空基线加 en 有件时 gate 必须判红");
        let issues = env.data.get("issues").and_then(|v| v.as_array()).expect("issues");
        assert!(!issues.is_empty(), "应逐件报 no-baseline：{issues:?}");
        for issue in issues {
            let rule = issue.get("rule").and_then(|r| r.as_str());
            assert_eq!(rule, Some("no-baseline"), "应逐件报 no-baseline：{issue:?}");
        }
        // 非 gate 档保持只报告、不改退出码。
        let report = run(root, None, None, None, false, false, false);
        assert_eq!(report.exit_code, EXIT_OK);
    }

    #[test]
    fn strip_math_ex_spans_and_sentinel() {
        for input in [r"a \(x+y\) b", r"a \(\mathbf{Fx}\) b", "a $$x\n+y$$ b"] {
            let (t, s) = strip_math_ex(input, true);
            assert_eq!(s.spans, 1, "{input}");
            assert_eq!(s.oversize, 0, "{input}");
            assert_eq!(s.unclosed, 0, "{input}");
            assert_eq!(t, format!("a {SENTINEL} b"), "{input}");
        }
        let (t, s) = strip_math_ex(r"\(f(\left(x\right))\)", true);
        assert_eq!(s.spans, 1);
        assert_eq!(t, SENTINEL.to_string());
    }

    #[test]
    fn strip_math_ex_escaped_unclosed_oversize() {
        let (t, s) = strip_math_ex(r"价格 \$5 与 \$7", true);
        assert_eq!((s.spans, s.oversize, s.unclosed), (0, 0, 0));
        assert!(t.contains('5'), "{t}");
        let (_t, s) = strip_math_ex("a $x b", true);
        assert_eq!((s.spans, s.unclosed), (0, 1));
        let body = "q".repeat(7000);
        let (_t, s) = strip_math_ex(&format!("${body}$ tail"), true);
        assert_eq!((s.spans, s.oversize), (1, 1));
    }

    #[test]
    fn strip_math_ex_symmetry_and_wrapper() {
        let (_ta, sa) = strip_math_ex(r"\(x\) and \(y\)", true);
        let (_tb, sb) = strip_math_ex("$x and y$", true);
        assert_eq!(sa.spans, 2);
        assert_eq!(sb.spans, 1);
        assert_ne!(sa.spans, sb.spans);
        assert_eq!(strip_math_ex(r"\(x\)", true).0, SENTINEL.to_string());
        assert_eq!(strip_math_ex(r"\(\alpha\)", true).0, SENTINEL.to_string());
        let (_t, s) = strip_math_ex(r"\(a\) b \(c\)", true);
        assert_eq!(s.spans, 2);
    }

    #[test]
    fn md_text_url_and_asset_targets_stripped() {
        let t = md_text("[[[F] available online](https://founders.archives.gov/doc-1)]\n").0;
        assert!(!t.contains("https") && !t.contains("founders"), "{t}");
        assert!(t.contains("available online"), "{t}");
        let t = md_text("[x](https://en.wikipedia.org/wiki/Foo_(bar))\n").0;
        assert!(!t.contains("wikipedia") && !t.contains("bar"), "{t}");
        let t = md_text("![long enough description text for the figure here](assets/a/b1.png)\n").0;
        assert!(!t.contains("assets") && !t.contains("b1"), "{t}");
    }

    #[test]
    fn md_text_html_fragments_and_entities() {
        let t = md_text("<table><tr><td>alpha</td><td>beta</td></tr></table>\n").0;
        assert!(t.contains("alpha") && t.contains("beta"), "{t}");
        for tag in ["table", "tr", "td"] {
            assert!(!t.contains(tag), "{tag} in {t}");
        }
        let t = md_text("a&nbsp;b\n").0;
        assert!(!t.contains("nbsp"), "{t}");
        let t = md_text("<table><tr><td colspan=\"2\">cell</td></tr></table>\n").0;
        assert!(t.contains("cell"), "{t}");
        for tag in ["table", "tr", "td", "colspan"] {
            assert!(!t.contains(tag), "{tag} in {t}");
        }
    }

    #[test]
    fn md_text_alt_threshold_and_angle_prose() {
        let t = md_text("![icon](a.png) ![a figure description that is long enough to count](b.png)\n").0;
        assert!(!t.contains("icon"), "{t}");
        assert!(t.contains("figure description"), "{t}");
        let t = md_text("<I will go to the store in virtue of this thought>\n").0;
        assert!(t.contains("store") && t.contains("virtue"), "{t}");
    }

    #[test]
    fn md_text_marker_parenthetical_and_fences() {
        let t = md_text("见前文[^walhof-2022](on many of the topics, see also the chapters)\n").0;
        assert!(t.contains("chapters") && t.contains("topics"), "{t}");
        let t = md_text("```\n<clause>\n<noun>freeway</noun>\n```\n").0;
        assert!(t.contains("freeway"), "{t}");
        let t = md_text("```\n\\begin{array}{c} x \\end{array}\n```\n").0;
        assert!(!t.contains("begin"), "{t}");
    }

    #[test]
    fn iter_entries_scope_dirs_and_filters() {
        let tmp = TempRoot::new("scope");
        let root = &tmp.0;
        write_text(&root.join("en").join("a").join("abduction.md"), "# t\n");
        write_text(&root.join("en").join("1").join("18thGerman-preKant.md"), "# t\n");
        write_text(&root.join("en").join("a").join("abduction.notes.md"), "# s\n");
        fs::create_dir_all(root.join("en").join("ab")).expect("容器目录");
        let keys = |only: Option<&str>| -> Vec<String> {
            iter_entries(root, only, None, None)
                .into_iter()
                .map(|e| e.key)
                .collect()
        };
        let all = keys(None);
        assert!(all.contains(&"18thGerman-preKant".to_string()), "{all:?}");
        assert!(all.contains(&"abduction".to_string()), "{all:?}");
        assert!(all.contains(&"abduction.notes".to_string()), "{all:?}");
        assert!(!all.contains(&"ab".to_string()), "{all:?}");
        assert_eq!(keys(Some("18thGerman-preKant")), vec!["18thGerman-preKant"]);
        let dotted = iter_entries(root, Some("abduction.notes"), None, None);
        assert_eq!(dotted.len(), 1);
        assert!(dotted[0].relpath.to_string_lossy().ends_with("abduction.notes.md"));
    }

    #[test]
    fn adr0063_fidelity_multiset_cases() {
        assert_eq!(multiset_diff("alpha beta gamma", "gamma beta alpha"), None);
        let d = multiset_diff(
            "Bertrand Russell preamble text",
            "Bertrand Russell Bertrand Russell preamble text",
        )
        .expect("重复题名应报差");
        assert_eq!(d.0, 0);
        assert!(d.1 > 0);
        assert!(d.4.contains("Bertrand"), "{d:?}");
        let d = multiset_diff("the mean of the nature", "the mean of nature").expect("丢字应报差");
        assert_eq!(d.0, 3);
        assert_eq!(chars("G₁"), chars("G1"));
        assert_eq!(digit_count("G1"), 1);
        assert_eq!(multiset_diff("G1 model", "G₁ model"), None);
        assert_eq!(digit_count("a1b22"), 3);
        assert_eq!(chars("φψ").len(), 2);
    }
}
