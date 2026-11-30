#![allow(clippy::collapsible_if)]
//! `sep check fidelity`：html→en 转换保真（064 T081；ADR-0063 不变量 I2/I3）。
//!
//! 默认档 I2-lite 只查基线钉（md/source sha256）；`--deep` 走 I3 字母多重集比对。
//! 逐件独立，按 en 枚举序并行、按序收集，输出与 Python 版逐字对齐。

use crate::html_entities::unescape;
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

const ALT_MIN: usize = 40;
const MAX_SPAN: usize = 6000;
const SENTINEL: char = '\u{e000}';

static HEAD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<!--\s*BEGIN ARTICLE HTML\s*-->").unwrap());
static TAIL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<!--\s*END ARTICLE HTML\s*-->").unwrap());
static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static SCRIPT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<script\b.*?</script>").unwrap());
static STYLE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<style\b.*?</style>").unwrap());
static BLOCK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)</?(?:p|div|br|li|ul|ol|dl|dt|dd|h[1-6]|table|thead|tbody|tr|td|th|blockquote|pre|section|figure|figcaption|hr)\b[^>]*>",
    )
    .unwrap()
});
static SUP_MARK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)<sup[^>]*>\s*\[?\s*<a\b[^>]*>\s*[0-9]+[a-z]?[.]?\s*</a>\s*\]?\s*</sup>"#)
        .unwrap()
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
static SUPP_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^#\s+.*（supplement）\s*$|^>\s*（《.*》词条补充材料.*）\s*$").unwrap()
});
static CONV_NOTE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^>\s*原文参考文献已转为脚注引用.*$").unwrap());
static AUTHOR_LINE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^\*[^*\n]+\*\s*$").unwrap());
static FENCE_BODY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?ms)^```[^\n]*\n(.*?)^```").unwrap());
static TEX_IN_FENCE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\[A-Za-z]+|[${}]").unwrap());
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
static LINK_TEXT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[([^\]]*)\]\([^)]*\)").unwrap());
static HEADING_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^#+\s*").unwrap());
static QUOTE_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^>\s*").unwrap());
static BULLET_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^[*+-]\s+").unwrap());
static EMPHASIS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[*_]{1,3}").unwrap());
static IMG_ALT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"!\[([^\[\]]*)\]\([^()]*\)").unwrap());
static FOOT_DEF_PREFIX_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[\^[^\]]+\]:").unwrap());
static FOOT_MARK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\^[^\]]+\]").unwrap());
static REF_WORD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bReferences\b").unwrap());
static REF_WORD_LOWER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\breferences\b").unwrap());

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
    Some(format!("{:x}", hasher.finalize()))
}

fn load_baseline(root: &Path) -> HashMap<String, Value> {
    let path = root.join("baseline").join("entries.json");
    let Ok(text) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return HashMap::new();
    };
    value
        .get("entries")
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|rec| {
                    rec.get("slug")
                        .and_then(|s| s.as_str())
                        .map(|s| (s.to_string(), rec.clone()))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn iter_entries(
    root: &Path,
    only: Option<&str>,
    letter: Option<&str>,
    limit: Option<usize>,
) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    let en = root.join("en");
    let Ok(entries) = fs::read_dir(&en) else {
        return out;
    };
    let mut dirs: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|d| {
            d.chars().count() == 1
                && d.chars()
                    .all(|c| c.is_ascii_digit() || c.is_ascii_lowercase())
        })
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
            let slug = name.trim_end_matches(".md").to_string();
            if slug.contains('.') || only.is_some_and(|o| o != slug) {
                continue;
            }
            out.push((slug.clone(), dir_path.join(&name)));
            if limit.is_some_and(|n| out.len() >= n) {
                return out;
            }
        }
    }
    out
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
    let md_sha = yw
        .get("sha256")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    if relpath.exists() && !md_sha.is_empty() {
        if let Some(got) = sha256_file(relpath) {
            if got != md_sha {
                issues.push(Issue {
                    slug: slug.to_string(),
                    rule: "md-hand-edited",
                    detail: format!(
                        "md sha256 {} ≠ 登记 {}（产物被手改或未重转即改字）",
                        &got[..12.min(got.len())],
                        &md_sha[..12.min(md_sha.len())]
                    ),
                });
            }
        }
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
        COMMENT_RE
            .replace_all(&raw[region_start..region_end], " ")
            .to_string()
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
                let name_end = inner
                    .find(|c: char| !c.is_ascii_alphanumeric())
                    .unwrap_or(inner.len());
                let rest = &inner[name_end..];
                let rest = rest.strip_suffix('>').unwrap_or(rest);
                rest.is_empty() || rest == "/"
            };
            if has_eq || bare {
                " ".to_string()
            } else {
                m.to_string()
            }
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
    t = REF_WORD_LOWER_RE
        .replace_all(&t, "bibliography")
        .to_string();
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
        .map(|(c, n)| {
            if n > 1 {
                format!("{c}×{n}")
            } else {
                c.to_string()
            }
        })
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

fn check_entry(
    root: &Path,
    slug: &str,
    relpath: &Path,
    baseline: &HashMap<String, Value>,
    deep: bool,
) -> (Vec<Issue>, bool, bool) {
    let mut issues = check_pins(slug, relpath, baseline);
    // 源钉核对：html/<slug>/index.html
    if let Some(rec) = baseline.get(slug) {
        if let Some(yw) = rec.get("yuanwen") {
            let src_sha = yw
                .get("source_sha256")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            let src_path = root.join("html").join(slug).join("index.html");
            if src_path.exists() && !src_sha.is_empty() {
                if let Some(got) = sha256_file(&src_path) {
                    if got != src_sha {
                        issues.push(Issue {
                            slug: slug.to_string(),
                            rule: "source-drift",
                            detail: format!(
                                "html index.html sha256 {} ≠ 登记 {}（源变未重转）",
                                &got[..12.min(got.len())],
                                &src_sha[..12.min(src_sha.len())]
                            ),
                        });
                    }
                }
            }
        }
    }
    if !deep {
        return (issues, false, false);
    }
    let Some((a, st_a)) = html_text(root, slug) else {
        return (issues, false, false);
    };
    let Some(raw) = read_text(relpath) else {
        return (issues, false, false);
    };
    let (b, st_b) = md_text(&raw);
    let asym = st_a.spans != st_b.spans
        || st_a.oversize > 0
        || st_b.oversize > 0
        || st_a.unclosed > 0
        || st_b.unclosed > 0;
    if let Some((n_missing, n_extra, missing, extra, _words)) = multiset_diff(&a, &b) {
        let dd = digit_count(&a) - digit_count(&b);
        if !asym {
            issues.push(Issue {
                slug: slug.to_string(),
                rule: "text-stream-diff",
                detail: format!(
                    "缺 {n_missing} 字母「{missing}」；多 {n_extra}「{extra}」；数字差 {dd:+}（软信号）"
                ),
            });
        } else {
            issues.push(Issue {
                slug: slug.to_string(),
                rule: "math-asymmetric-diff",
                detail: format!(
                    "跨度 html {}(超{}/缺{}) / md {}(超{}/缺{}) 不对称；字母差 缺{} 多{}（判据不适用，审计档）",
                    st_a.spans, st_a.oversize, st_a.unclosed,
                    st_b.spans, st_b.oversize, st_b.unclosed,
                    n_missing, n_extra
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
    let baseline = load_baseline(root);
    let entries = iter_entries(root, slug, letter, limit);
    if dump {
        let Some(slug) = slug else {
            return Envelope::new("check.fidelity", 2)
                .with_errors(vec![Diagnostic::error("E_INPUT", "--dump 需配 --slug")]);
        };
        let Some((a, sa)) = html_text(root, slug) else {
            return Envelope::new("check.fidelity", 2)
                .with_errors(vec![Diagnostic::error("E_INPUT", "html 侧缺失")]);
        };
        let Some((_slug, relpath)) = entries.first() else {
            return Envelope::new("check.fidelity", 2)
                .with_errors(vec![Diagnostic::error("E_INPUT", "en 侧缺失")]);
        };
        let b = read_text(relpath)
            .map(|raw| md_text(&raw).0)
            .unwrap_or_default();
        return Envelope::new("check.fidelity", EXIT_OK).with_data(json!({
            "dump": true,
            "slug": slug,
            "a": a,
            "b": b,
            "sa": [sa.spans, sa.oversize, sa.unclosed],
        }));
    }
    let results: Vec<(Vec<Issue>, bool, bool)> = entries
        .par_iter()
        .map(|(slug, relpath)| check_entry(root, slug, relpath, &baseline, deep))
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
    let blocking = issues.iter().any(|i| i.rule != "no-baseline");
    let exit = if gate && blocking {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    let report = Report {
        schema: "sep-cn-yuanwen-fidelity/1",
        checked: entries.len(),
        deep_checked,
        math_asymmetric,
        issues: issues.into_iter().take(400).collect(),
        issue_total,
    };
    let mut envelope = Envelope::new("check.fidelity", exit)
        .with_data(serde_json::to_value(&report).unwrap_or(json!({})));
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
}
