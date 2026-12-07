//! 引用建键与文内链接（自 `tools/yuanwen.py::build_cite_keys`／
//! `link_citations` 迁移）。
//!
//! 键取「首作者姓-年份[后缀]」，同键冲突加 `-2`；文内引用组后追加 `[^key]`。

use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

static SECTION_AUTHOR_1: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(?:Works|Writings|Publications|Books|Articles|Essays|Papers|Letters|Translations|Opera|Nachlass)\s+(?:by|of)\s+(.+?)\s*$",
    )
    .unwrap()
});
static SECTION_AUTHOR_2: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(.+?)[’']s\s+(?:[A-Za-z]+\s+){0,2}(?:Works|Writings|Publications|Books|Articles|Essays|Papers|Collected Works|Principal Works)$",
    )
    .unwrap()
});
static ABBR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[[^\]]{1,16}\]\s*").unwrap());
static NAME_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-ZÀ-ÿ][\p{Alphabetic}\p{N}_'’\-]*\.?").unwrap());
static INITIAL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-ZÀ-ÿ]\.?$").unwrap());
static APOS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"['’ʼ]").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static IMG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"!\[(?:[^\[\]]|\[[^\[\]]*\])*\]\((?:[^()\s]|\([^()]*\))*\)").unwrap());
/// 引用组内的行内链接：链接目标的 `(` 会让 `GROUP_PAREN_RE` 误判括号边界。
static LINK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[[^\[\]\n]*\]\([^()\n]*\)").unwrap());
static BARE_CITE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\(\s*\d{4}[a-e]?(?:(?:\s*[,;]\s*\d{4}[a-e]?)*)(?:\s*[,:]\s*\d+(?:\s*[–—-]\s*\d+)?)?\s*\)$").unwrap()
});
static GROUP_PAREN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\([^()]{0,300}?\)").unwrap());
static GROUP_BRACKET_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[[^()\[\]]{0,300}?\]").unwrap());
static APOS_CLASS: &str = "['’ʼ]";

/// 引用模式（原 `fancy_regex` lookaround 版改写）：姓名用 `regex` 库定位，
/// 词界（WB_START／WB_END／WB_NEXT_WORD）按 `pycompat::is_word` 手检，
/// 年份在姓名后 ≤60 字符窗口内逐位试配——与 Python 的 lazy 回溯等价
/// （Python 为 oracle；al-baghdadi 判例：`Martini … 2017b, Ajoun 2017`
/// 须越过首个 `2017b` 取后一个 `2017`）。
pub struct CitePat {
    name: Regex,
    year: Option<String>,
    want_word_after: bool,
}

fn boundary_before(s: &str, idx: usize) -> bool {
    s[..idx]
        .chars()
        .next_back()
        .is_none_or(|c| !super::pycompat::is_word(c))
}

fn boundary_after(s: &str, idx: usize) -> bool {
    s[idx..].chars().next().is_none_or(|c| !super::pycompat::is_word(c))
}

impl CitePat {
    fn new_pat(np: &str, year: &str, suffix: &str, want_word_after: bool) -> Option<Self> {
        let name = Regex::new(&format!("({np})")).ok()?;
        Some(Self {
            name,
            year: Some(format!("{year}{suffix}")),
            want_word_after,
        })
    }

    fn new_pre(np: &str) -> Option<Self> {
        let name = Regex::new(&format!("({np})")).ok()?;
        Some(Self {
            name,
            year: None,
            want_word_after: false,
        })
    }

    fn year_in_window(&self, s: &str, start: usize, year: &str) -> bool {
        let mut idx = start;
        for _ in 0..=60 {
            if s[idx..].starts_with(year) {
                let yen = idx + year.len();
                if boundary_before(s, idx) && boundary_after(s, yen) {
                    return true;
                }
            }
            let Some(c) = s[idx..].chars().next() else {
                break;
            };
            if matches!(c, ';' | '(' | ')' | '[' | ']') {
                break;
            }
            idx += c.len_utf8();
        }
        false
    }

    fn pre_tail_ok(&self, s: &str, start: usize) -> bool {
        let mut r = &s[start..];
        if let Some(x) = r.strip_prefix("’s").or_else(|| r.strip_prefix("'s")) {
            r = x;
        }
        r.chars().all(char::is_whitespace)
    }

    fn is_match(&self, s: &str) -> bool {
        let mut pos = 0usize;
        while pos < s.len() {
            let Some(caps) = self.name.captures_at(s, pos) else {
                break;
            };
            let Some(m) = caps.get(0) else { break };
            let mut ok = boundary_before(s, m.start());
            if ok {
                if let Some(year) = &self.year {
                    let after_word = s[m.end()..].chars().next().is_some_and(super::pycompat::is_word);
                    if after_word != self.want_word_after {
                        ok = false;
                    } else {
                        ok = self.year_in_window(s, m.end(), year);
                    }
                } else {
                    ok = self.pre_tail_ok(s, m.end());
                }
            }
            if ok {
                return true;
            }
            let adv = s[m.start()..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            pos = m.start() + adv;
        }
        false
    }
}

pub struct CiteKey {
    pub key: String,
    pub pats: Vec<CitePat>,
    pub pre: Vec<CitePat>,
    pub year: Option<String>,
    pub suffix: String,
    pub text: String,
}

fn section_author(section: &str) -> String {
    for re in [&*SECTION_AUTHOR_1, &*SECTION_AUTHOR_2] {
        if let Some(m) = re.captures(section)
            && let Some(g) = m.get(1)
        {
            let name = TAG_RE
                .replace_all(g.as_str(), "")
                .trim_matches(' ')
                .trim_matches('.')
                .to_string();
            let toks: Vec<&str> = name.split_whitespace().collect();
            if let Some(last) = toks.last() {
                return last.trim_matches(&['.', ','][..]).to_string();
            }
        }
    }
    String::new()
}

fn apos_fold(s: &str) -> String {
    APOS_RE.replace_all(s, "’").to_string()
}

fn name_pattern(name: &str) -> String {
    regex::escape(name).replace('’', APOS_CLASS)
}

/// 文献条目 → 引用键（section_free 默认开，键名可由 md 确定性复算）。
pub fn build_cite_keys(
    entry_texts: &[(String, String)],
    fallback_author: Option<&str>,
    section_free: bool,
) -> Vec<CiteKey> {
    let mut keys = Vec::new();
    let mut prev_surnames: Vec<String> = Vec::new();
    let mut prev_section: Option<String> = None;
    let mut seen: HashMap<String, usize> = HashMap::new();
    let excluded = ["and", "the", "in", "on", "eds", "ed", "review", "of"];
    for (raw, section) in entry_texts {
        let section = section.as_str();
        let text = WS_RE.replace_all(raw, " ").trim().to_string();
        if text.is_empty() {
            continue;
        }
        let abbr = ABBR_RE.find(&text);
        let scan = abbr.map_or(text.as_str(), |m| {
            if m.end() < text.len() {
                &text[m.end()..]
            } else {
                text.as_str()
            }
        });
        if prev_section.as_deref() != Some(section) {
            if !section_free {
                prev_surnames.clear();
            }
            prev_section = Some(section.to_string());
        }
        let continued = scan.starts_with("–––") || scan.starts_with("———");
        let ym = super::pycompat::find_year(scan);
        let (year, suffix) = match &ym {
            Some(m) => (Some(m.year.clone()), m.suffix.clone()),
            None => (None, String::new()),
        };
        let mut surnames: Vec<String>;
        if continued {
            surnames = prev_surnames.clone();
            if surnames.is_empty() && !section.is_empty() && !section_free {
                let sec = section_author(section);
                if !sec.is_empty() {
                    surnames = vec![sec];
                }
            }
            if surnames.is_empty()
                && let Some(fb) = fallback_author
            {
                surnames = vec![fb.to_string()];
            }
            if surnames.is_empty() {
                continue;
            }
        } else {
            let scan_chars: Vec<char> = scan.chars().collect();
            let scan_to = match &ym {
                Some(m) => scan[..m.start].chars().count(),
                None => scan_chars.len().min(120),
            };
            let head: String = scan_chars[..scan_to].iter().collect();
            surnames = NAME_RE
                .find_iter(&head)
                .map(|m| m.as_str().to_string())
                .filter(|t| {
                    let t2 = t.trim_end_matches('.');
                    !INITIAL_RE.is_match(t) && !excluded.contains(&t2.to_lowercase().as_str())
                })
                .map(|t| t.trim_end_matches('.').to_string())
                .collect();
            if surnames.is_empty() && !section_free {
                let sec = section_author(section);
                if !sec.is_empty() {
                    surnames = vec![sec];
                }
            }
            if surnames.is_empty() && !section_free {
                surnames = prev_surnames.clone();
            }
            if surnames.is_empty()
                && let Some(fb) = fallback_author
            {
                surnames = vec![fb.to_string()];
            }
            if surnames.is_empty() {
                continue;
            }
        }
        prev_surnames = surnames.clone();
        let first = apos_fold(&surnames[0]);
        let joined = apos_fold(&surnames.join(" "));
        let acronym = if surnames.len() >= 2 {
            apos_fold(&surnames.iter().filter_map(|s| s.chars().next()).collect::<String>())
        } else {
            String::new()
        };
        let base = format!("{}-{}{}", first, year.as_deref().unwrap_or("nd"), suffix).to_lowercase();
        let n = seen.entry(base.clone()).or_insert(0);
        *n += 1;
        let key = if *n == 1 { base.clone() } else { format!("{base}-{n}") };
        let mut pats = Vec::new();
        let mut pre = Vec::new();
        if let Some(y) = year.as_deref() {
            for name in [&joined, &first, &acronym] {
                if name.is_empty() || name.chars().count() < 3 {
                    continue;
                }
                let np = name_pattern(name);
                let name_ends_word = name.chars().last().is_some_and(super::pycompat::is_word);
                if let Some(re) = CitePat::new_pat(&np, y, &suffix, !name_ends_word) {
                    pats.push(re);
                }
                if let Some(re) = CitePat::new_pre(&np) {
                    pre.push(re);
                }
            }
        }
        keys.push(CiteKey {
            key,
            pats,
            pre,
            year: year.clone(),
            suffix: suffix.clone(),
            text,
        });
    }
    keys
}

fn safe_start(s: &str, idx: usize, back: usize) -> usize {
    let mut start = idx.saturating_sub(back);
    while start > 0 && !s.is_char_boundary(start) {
        start -= 1;
    }
    start
}

fn bracket_ok(s: &str, start: usize, end: usize) -> bool {
    let prev = s[..start].chars().next_back();
    let next = s[end..].chars().next();
    prev != Some(']') && next != Some('(')
}

/// 引用组扫描（原 `(?<!\])…(?!\()` 的手检等价版）：圆括号组直收，方括号组
/// 校验左右邻；被拒的方括号从下一字符继续搜，避免吞掉其内层候选。
fn find_groups(s: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < s.len() {
        let p = GROUP_PAREN_RE.find_at(s, pos);
        let b = GROUP_BRACKET_RE.find_at(s, pos);
        match (p, b) {
            (None, None) => break,
            (Some(pm), None) => {
                out.push((pm.start(), pm.end()));
                pos = pm.end();
            }
            (None, Some(bm)) => {
                if bracket_ok(s, bm.start(), bm.end()) {
                    out.push((bm.start(), bm.end()));
                    pos = bm.end();
                } else {
                    pos = bm.start() + 1;
                }
            }
            (Some(pm), Some(bm)) => {
                if pm.start() <= bm.start() {
                    out.push((pm.start(), pm.end()));
                    pos = pm.end();
                } else if bracket_ok(s, bm.start(), bm.end()) {
                    out.push((bm.start(), bm.end()));
                    pos = bm.end();
                } else {
                    pos = bm.start() + 1;
                }
            }
        }
    }
    out
}

/// 文内引用组后追加 `[^key]`；返回 (新文本, 追加数, 命中 key 集)。
pub fn link_citations(md_text: &str, keys: &[CiteKey]) -> (String, usize, HashSet<String>) {
    let mut imgs: Vec<String> = Vec::new();
    let stashed = IMG_RE
        .replace_all(md_text, |caps: &regex::Captures| {
            imgs.push(caps.get(0).unwrap().as_str().to_string());
            format!("\x04IMG{}\x04", imgs.len() - 1)
        })
        .to_string();
    let mut links: Vec<String> = Vec::new();
    let stashed = LINK_RE
        .replace_all(&stashed, |caps: &regex::Captures| {
            links.push(caps.get(0).unwrap().as_str().to_string());
            format!("\x04LINK{}\x04", links.len() - 1)
        })
        .to_string();
    let mut used: HashSet<String> = HashSet::new();
    let mut count = 0usize;
    let mut out = String::with_capacity(stashed.len());
    let mut last = 0usize;
    for (gs, ge) in find_groups(&stashed) {
        out.push_str(&stashed[last..gs]);
        let group = &stashed[gs..ge];
        let mut hits: Vec<String> = Vec::new();
        for k in keys {
            if k.pats.iter().any(|p| p.is_match(group)) {
                hits.push(k.key.clone());
            }
        }
        if hits.is_empty() && BARE_CITE_RE.is_match(group) {
            let pre_txt = &stashed[safe_start(&stashed, gs, 90)..gs];
            if !pre_txt.is_empty() {
                for k in keys {
                    let Some(year) = k.year.as_deref() else { continue };
                    if !super::pycompat::contains_year_boundary(group, year, &k.suffix) {
                        continue;
                    }
                    if k.pre.iter().any(|p| p.is_match(pre_txt)) {
                        hits.push(k.key.clone());
                    }
                }
            }
        }
        out.push_str(group);
        if !hits.is_empty() {
            count += hits.len();
            for h in &hits {
                used.insert(h.clone());
            }
            for h in hits {
                out.push_str(&format!("[^{h}]"));
            }
        }
        last = ge;
    }
    out.push_str(&stashed[last..]);
    for (i, t) in links.iter().enumerate() {
        out = out.replace(&format!("\x04LINK{i}\x04"), t);
    }
    for (i, t) in imgs.iter().enumerate() {
        out = out.replace(&format!("\x04IMG{i}\x04"), t);
    }
    (out, count, used)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(t: &str) -> (String, String) {
        (t.to_string(), String::new())
    }

    #[test]
    fn key_and_marker() {
        let keys = build_cite_keys(
            &[entry("Davidson, Donald. 1963. Actions, Reasons, and Causes.")],
            Some("x"),
            true,
        );
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].key, "davidson-1963");
        let (md, n, _) = link_citations("See (Davidson 1963).", &keys);
        assert_eq!(n, 1);
        assert_eq!(md, "See (Davidson 1963)[^davidson-1963].");
    }

    #[test]
    fn duplicate_key_gets_suffix() {
        let keys = build_cite_keys(
            &[entry("Smith, A. 2000. One."), entry("Smith, B. 2000. Two.")],
            Some("x"),
            true,
        );
        assert_eq!(keys[0].key, "smith-2000");
        assert_eq!(keys[1].key, "smith-2000-2");
    }
}
