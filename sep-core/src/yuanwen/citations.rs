//! 引用建键与文内链接（自 `tools/yuanwen.py::build_cite_keys`／
//! `link_citations` 迁移）。
//!
//! 键取「首作者姓-年份[后缀]」，同键冲突加 `-2`；文内引用组后追加 `[^key]`。

use regex::Regex;
use std::collections::{BTreeMap, HashMap, HashSet};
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

fn escaped_at(bytes: &[u8], idx: usize) -> bool {
    let mut n = 0usize;
    let mut i = idx;
    while i > 0 && bytes[i - 1] == b'\\' {
        n += 1;
        i -= 1;
    }
    n % 2 == 1
}

fn next_char_len(s: &str, idx: usize) -> usize {
    s[idx..].chars().next().map_or(1, |c| c.len_utf8())
}

/// 数学跨度（字节区间）：`$$…$$`（可跨行）、`$…$`（同行，`\$` 不参与配对）、`\(…\)`／`\[…\]`。
/// `link_citations` 用它防止把 `[^key]` 写进公式内部；口径与主题侧 `wrap_math` 一致。
fn math_ranges(s: &str) -> Vec<(usize, usize)> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'\\' {
            // `\(`／`\[`：TeX 定界符（`\\(` 不算，反斜杠本身被转义）。
            if !escaped_at(b, i) && i + 1 < b.len() && (b[i + 1] == b'(' || b[i + 1] == b'[') {
                let close = if b[i + 1] == b'(' { b')' } else { b']' };
                let mut j = i + 2;
                let mut end = None;
                while j + 1 < b.len() {
                    if b[j] == b'\\' && b[j + 1] == close && !escaped_at(b, j) {
                        end = Some(j + 2);
                        break;
                    }
                    j += next_char_len(s, j);
                }
                if let Some(e) = end {
                    out.push((i, e));
                    i = e;
                    continue;
                }
            }
            // 跳过反斜杠与其后一字符，`\$` 不当作定界符。
            i += 1;
            if i < b.len() {
                i += next_char_len(s, i);
            }
            continue;
        }
        if b[i] == b'$' && !escaped_at(b, i) {
            if i + 1 < b.len() && b[i + 1] == b'$' {
                // 展示公式 `$$…$$`，可跨行。
                let mut j = i + 2;
                let mut end = None;
                while j < b.len() {
                    if b[j] == b'\\' {
                        j += 1;
                        if j < b.len() {
                            j += next_char_len(s, j);
                        }
                        continue;
                    }
                    if b[j] == b'$' && j + 1 < b.len() && b[j + 1] == b'$' && !escaped_at(b, j) {
                        end = Some(j + 2);
                        break;
                    }
                    j += next_char_len(s, j);
                }
                if let Some(e) = end {
                    out.push((i, e));
                    i = e;
                    continue;
                }
                i += 2;
                continue;
            }
            // 行内 `$…$`：闭合 `$` 必须在同一行。
            let mut j = i + 1;
            let mut end = None;
            while j < b.len() && b[j] != b'\n' {
                if b[j] == b'\\' {
                    j += 1;
                    if j < b.len() {
                        j += next_char_len(s, j);
                    }
                    continue;
                }
                if b[j] == b'$' {
                    if j + 1 < b.len() && b[j + 1] == b'$' {
                        j += 2;
                        continue;
                    }
                    if !escaped_at(b, j) {
                        end = Some(j + 1);
                        break;
                    }
                }
                j += next_char_len(s, j);
            }
            if let Some(e) = end
                && e > i + 2
            {
                out.push((i, e));
                i = e;
                continue;
            }
            i += 1;
            continue;
        }
        i += next_char_len(s, i);
    }
    out
}

/// 原样 HTML 表格区间（`<table …>` 到 `</table>`，大小写不敏感）。
///
/// Markdown 不会解析 HTML 块内部的 `[^key]`，在表格里追加脚注引用只会留下字面
/// `[^key]`（computational-complexity 等 13 页判例），故跳过这些区间。
fn html_table_ranges(s: &str) -> Vec<(usize, usize)> {
    let lower = s.to_ascii_lowercase();
    let mut ranges = Vec::new();
    let mut from = 0usize;
    while let Some(p) = lower[from..].find("<table") {
        let start = from + p;
        let Some(q) = lower[start..].find("</table>") else {
            break;
        };
        let end = start + q + "</table>".len();
        ranges.push((start, end));
        from = end;
    }
    ranges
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
    let math = math_ranges(&stashed);
    let tables = html_table_ranges(&stashed);
    let mut insertions: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let mut used: HashSet<String> = HashSet::new();
    let mut count = 0usize;
    for (gs, ge) in find_groups(&stashed) {
        let group = &stashed[gs..ge];
        let mut hits: Vec<String> = Vec::new();
        for k in keys {
            if k.pats.iter().any(|p| p.is_match(group)) {
                hits.push(k.key.clone());
            }
        }
        if hits.is_empty() && BARE_CITE_RE.is_match(group) {
            let pre_raw = &stashed[safe_start(&stashed, gs, 90)..gs];
            // 链接先于本规则暂存：作者名若是行内链接（`[Strawson](../s/strawson.md) (1962)`），
            // 前文只剩占位符，姓氏判据会漏配。匹配前把占位符换回链接文字。
            let mut pre_txt = pre_raw.to_string();
            for (i, t) in links.iter().enumerate() {
                let marker = format!("\x04LINK{i}\x04");
                if pre_txt.contains(&marker) {
                    let label = t
                        .strip_prefix('[')
                        .and_then(|x| x.split_once("]("))
                        .map(|(l, _)| l.to_string())
                        .unwrap_or_default();
                    pre_txt = pre_txt.replace(&marker, &label);
                }
            }
            if !pre_txt.is_empty() {
                for k in keys {
                    let Some(year) = k.year.as_deref() else { continue };
                    if !super::pycompat::contains_year_boundary(group, year, &k.suffix) {
                        continue;
                    }
                    if k.pre.iter().any(|p| p.is_match(&pre_txt)) {
                        hits.push(k.key.clone());
                    }
                }
            }
        }
        if hits.is_empty() {
            continue;
        }
        // 组尾落在数学跨度内：若整组也在同一跨度内（公式里的 `(1992)` 等记号），跳过；
        // 若组起于数学外、止于数学内（上游把 `)` 写进 `\(…\)`，如 `$\text{EA})$`），
        // 把标记挪到该跨度之后，绝不写进公式内部。组尾在数学外则按原位追加
        // （判例 truth-values：`\((T\)-\(F\)` 使组起点落在数学内，但引用组延伸到数学外）。
        let insert_at = match math.iter().find(|&&(a, b)| ge > a && ge < b) {
            Some(&(a, b)) => {
                if gs > a && gs < b {
                    continue;
                }
                b
            }
            None => ge,
        };
        // 原样 HTML 表格内部不追加：Markdown 不解析 HTML 块里的 `[^key]`。
        if tables.iter().any(|&(a, b)| insert_at >= a && insert_at <= b) {
            continue;
        }
        // 幂等：紧跟插入位置的既有标记序列里已有的键不重复插入（原样 HTML 表格等）。
        let after = &stashed[insert_at..];
        let mut existing: Vec<&str> = Vec::new();
        let mut rest = after;
        while let Some(r) = rest.strip_prefix("[^")
            && let Some((k, tail)) = r.split_once(']')
        {
            existing.push(k);
            rest = tail;
        }
        for h in hits {
            if existing.contains(&h.as_str()) {
                continue;
            }
            let slot = insertions.entry(insert_at).or_default();
            if slot.contains(&h) {
                continue;
            }
            slot.push(h.clone());
            used.insert(h);
            count += 1;
        }
    }
    let mut out = String::with_capacity(stashed.len() + count * 8);
    let mut last = 0usize;
    for (pos, markers) in &insertions {
        let pos = (*pos).max(last);
        out.push_str(&stashed[last..pos]);
        for h in markers {
            out.push_str(&format!("[^{h}]"));
        }
        last = pos;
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
    fn existing_marker_not_duplicated() {
        let keys = build_cite_keys(
            &[entry("Davidson, Donald. 1963. Actions, Reasons, and Causes.")],
            Some("x"),
            true,
        );
        let (md, n, _) = link_citations("See (Davidson 1963)[^davidson-1963].", &keys);
        assert_eq!(n, 0);
        assert_eq!(md, "See (Davidson 1963)[^davidson-1963].");
    }

    #[test]
    fn linked_author_name_still_matches() {
        // mental-causation 判例：作者名是行内链接时，前文只剩链接占位符。
        let keys = build_cite_keys(
            &[entry("Strawson, P. F. 1962. Freedom and Resentment.")],
            Some("x"),
            true,
        );
        let (md, n, _) = link_citations("what [Strawson](../s/strawson.md) (1962) calls", &keys);
        assert_eq!(n, 1);
        assert!(md.contains("(1962)[^strawson-1962]"), "{md}");
        assert!(md.contains("[Strawson](../s/strawson.md)"), "{md}");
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

    #[test]
    fn acronym_krs() {
        // 对齐 Python test_acronym_krs
        let keys = build_cite_keys(
            &[entry(
                "Kirk, G. S., Raven, J. E. and Schofield, M., (eds.), 1983, The Presocratic Philosophers.",
            )],
            None,
            true,
        );
        let (new, _n, _used) = link_citations("(Guthrie 1962, 341; KRS 1983, 339)", &keys);
        assert!(new.contains("[^kirk-1983]"), "{new}");
    }

    #[test]
    fn initials_filtered() {
        // 对齐 Python test_initials_filtered
        let keys = build_cite_keys(
            &[entry("Zhmud, L., 2012a, Pythagoras and the Early Pythagoreans.")],
            None,
            true,
        );
        assert_eq!(keys[0].key, "zhmud-2012a");
        assert!(keys[0].pats.iter().any(|p| p.name.as_str().contains("Zhmud")));
    }

    #[test]
    fn yearless_entry_kept() {
        // 对齐 Python test_yearless_entry_kept
        let keys = build_cite_keys(
            &[entry(
                "Leibniz, G.W., Sämtliche Schriften und Briefe, Berlin: Akademie Verlag; abbreviated [A].",
            )],
            None,
            true,
        );
        assert_eq!(keys.len(), 1);
        assert!(keys[0].key.starts_with("leibniz-nd"));
        assert!(keys[0].pats.is_empty());
    }

    #[test]
    fn comma_style_citation_linked() {
        // 对齐 Python test_comma_style_citation_linked
        let keys = build_cite_keys(
            &[entry("Opoku, K. A., 1978, West African Traditional Religion.")],
            None,
            true,
        );
        let (new, n, _used) = link_citations("(Opoku, 1978: 152)", &keys);
        assert!(new.contains("[^opoku-1978]"), "{new}");
        assert_eq!(n, 1);
    }

    #[test]
    fn group_with_several_citations() {
        // 对齐 Python test_group_with_several_citations
        let keys = build_cite_keys(
            &[
                entry("Gbadegesin, Segun, 1991, African Philosophy."),
                entry("Opoku, K. A., 1978, West African Traditional Religion."),
            ],
            None,
            true,
        );
        let (new, n, _used) = link_citations("(Gbadegesin, 1991: 45; Opoku 1978: 152)", &keys);
        assert!(new.contains("[^gbadegesin-1991]"), "{new}");
        assert!(new.contains("[^opoku-1978]"), "{new}");
        assert_eq!(n, 2);
    }

    #[test]
    fn semicolon_blocks_cross_match() {
        // 对齐 Python test_semicolon_blocks_cross_match
        let keys = build_cite_keys(&[entry("Smith, A., 1990, Book One.")], None, true);
        let (_new, n, _used) = link_citations("(Smith, 1990; Jones, 1991)", &keys);
        assert_eq!(n, 1);
        let (_new2, n2, _used2) = link_citations("(Smith, 1999; Jones, 1991)", &keys);
        assert_eq!(n2, 0);
    }

    #[test]
    fn name_outside_parens_linked() {
        // 对齐 Python test_name_outside_parens_linked
        let keys = build_cite_keys(&[entry("van der Kuijp, Leonard W.J., 1989, Review.")], None, true);
        let (new, n, _used) = link_citations("Following van der Kuijp (1989) one can", &keys);
        assert!(new.contains("(1989)[^kuijp-1989]"), "{new}");
        assert_eq!(n, 1);
    }

    #[test]
    fn name_outside_parens_needs_year_only() {
        // 对齐 Python test_name_outside_parens_needs_year_only
        let keys = build_cite_keys(&[entry("Smith, A., 1990, Book One.")], None, true);
        let (_new, n, _used) = link_citations("Smith (as everyone agrees, 1990) said", &keys);
        assert_eq!(n, 0);
    }

    #[test]
    fn bare_year_without_name_not_linked() {
        // 对齐 Python test_bare_year_without_name_not_linked
        let keys = build_cite_keys(&[entry("Smith, A., 1990, Book One.")], None, true);
        let (_new, n, _used) = link_citations("He wrote in (1990) that Smith agreed", &keys);
        assert_eq!(n, 0);
    }

    #[test]
    fn year_leading_entry_ignores_section_by_default() {
        // 对齐 Python test_year_leading_entry_ignores_section_by_default
        let item = (
            "1913, “On the constitution of atoms and molecules,”".to_string(),
            "Works by Bohr".to_string(),
        );
        let keys = build_cite_keys(std::slice::from_ref(&item), None, true);
        assert!(keys.is_empty());
        let keys = build_cite_keys(std::slice::from_ref(&item), Some("bohr-correspondence"), true);
        assert_eq!(keys[0].key, "bohr-correspondence-1913");
    }

    #[test]
    fn year_leading_entry_section_author_when_section_free_off() {
        // 对齐 Python test_year_leading_entry_section_author_when_section_free_off
        let item = (
            "1913, “On the constitution of atoms and molecules,”".to_string(),
            "Works by Bohr".to_string(),
        );
        let keys = build_cite_keys(&[item], None, false);
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].key, "bohr-1913");
        let (new, n, _used) = link_citations("(Bohr 1913, p. 4)", &keys);
        assert!(new.contains("[^bohr-1913]"), "{new}");
        assert_eq!(n, 1);
        let item = (
            "1946, “A Functional Calculus of First Order”".to_string(),
            "Ruth Barcan Marcus’s Works".to_string(),
        );
        let keys = build_cite_keys(&[item], None, false);
        assert_eq!(keys[0].key, "marcus-1946");
    }

    #[test]
    fn year_leading_entry_without_section_still_dropped() {
        // 对齐 Python test_year_leading_entry_without_section_still_dropped
        let keys = build_cite_keys(
            &[entry("1913, “On the constitution of atoms and molecules,”")],
            None,
            true,
        );
        assert!(keys.is_empty());
    }

    #[test]
    fn name_outside_parens_with_page() {
        // 对齐 Python test_name_outside_parens_with_page
        let keys = build_cite_keys(&[entry("Lazarus, R. S., 1991, Emotion and Adaptation.")], None, true);
        let (new, n, _used) = link_citations("(see Lazarus (1991, 122) for the list)", &keys);
        assert!(new.contains("(1991, 122)[^lazarus-1991]"), "{new}");
        assert_eq!(n, 1);
    }

    #[test]
    fn uppercase_year_suffix_kept_in_key() {
        // 对齐 Python test_uppercase_year_suffix_kept_in_key
        let keys = build_cite_keys(
            &[entry(
                "Gethin, R., 1992A, The Buddhist Path to Awakening, Leiden: Brill.",
            )],
            None,
            true,
        );
        assert_eq!(keys[0].key, "gethin-1992a");
        let keys = build_cite_keys(
            &[entry("Cox, C., 2004B, “Mainstream Buddhist Schools,” in Encyclopedia.")],
            None,
            true,
        );
        assert_eq!(keys[0].key, "cox-2004b");
    }

    #[test]
    fn year_leading_entries_kept_with_fallback() {
        // 对齐 Python test_year_leading_entries_kept_with_fallback
        let entries = [
            entry("1936a, *La Transcendance de l’ego*, Paris: J. Vrin."),
            entry("1936b [2012], *L’imagination*, Paris: F. Alcan."),
            entry("Sartre, Jean-Paul, 1943, *L’être et le néant*, Paris: Gallimard."),
        ];
        let keys = build_cite_keys(&entries, None, true);
        assert_eq!(keys.len(), 1);
        let keys_fb = build_cite_keys(&entries, Some("sartre"), true);
        assert_eq!(keys_fb.len(), 3);
        assert_eq!(keys_fb[0].key, "sartre-1936a");
        assert_eq!(keys_fb[1].key, "sartre-1936b");
        assert_eq!(keys_fb[2].key, "sartre-1943");
    }

    #[test]
    fn fallback_not_used_when_surnames_resolvable() {
        // 对齐 Python test_fallback_not_used_when_surnames_resolvable
        let entries = [
            entry("Sartre, Jean-Paul, 1943, *L’être et le néant*."),
            entry("1936a, *La Transcendance de l’ego*."),
        ];
        let keys = build_cite_keys(&entries, Some("sartre"), true);
        assert_eq!(
            keys.iter().map(|k| k.key.as_str()).collect::<Vec<_>>(),
            vec!["sartre-1943", "sartre-1936a"]
        );
        assert!(!keys[1].pats.is_empty());
    }

    #[test]
    fn continued_led_section_uses_fallback() {
        // 对齐 Python test_continued_led_section_uses_fallback
        let keys = build_cite_keys(
            &[entry("———, 1976, Ta’liqat fi Kitab Bari Arminiyas.")],
            Some("ibn-bajja"),
            true,
        );
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].key, "ibn-bajja-1976");
        assert!(keys[0].text.contains("Ta’liqat"));
    }

    #[test]
    fn continued_led_section_uses_section_author() {
        // 对齐 Python test_continued_led_section_uses_section_author
        let item = ("———, 1934, Atomic Theory.".to_string(), "Works by Bohr".to_string());
        let keys = build_cite_keys(&[item], Some("bohr"), true);
        assert_eq!(keys[0].key, "bohr-1934");
    }

    #[test]
    fn abbrev_bare_name_kept_as_nd_entry() {
        // 对齐 Python test_abbrev_bare_name_kept_as_nd_entry
        let keys = build_cite_keys(&[entry("Descartes, René"), entry("Leibniz, G. W.")], None, true);
        assert_eq!(
            keys.iter().map(|k| k.key.as_str()).collect::<Vec<_>>(),
            vec!["descartes-nd", "leibniz-nd"]
        );
        assert!(keys.iter().all(|k| k.pats.is_empty() && k.pre.is_empty()));
        assert_eq!(keys[0].text, "Descartes, René");
    }

    #[test]
    fn prefix_surname_does_not_match_longer_surname_group() {
        // 对齐 Python test_prefix_surname_does_not_match_longer_surname_group
        let keys = build_cite_keys(
            &[
                entry("Clark, Philip, 2010, “Aspects, Guises, Species and Knowing”, *Journal of Philosophy*."),
                entry("Clarke, Randolph, 2010, “Omissions”, between others."),
                entry("Clarke, Randolph, 2014, “Omissions: A Reply”, somewhere."),
            ],
            None,
            true,
        );
        assert!(keys.iter().any(|k| k.key == "clark-2010"));
        let (new, _count, _used) = link_citations("This follows Clarke (Clarke 2010; 2014).", &keys);
        assert!(!new.contains("[^clark-2010]"), "{new}");
        assert!(new.contains("[^clarke-2010]"), "{new}");
        assert!(!new.contains("[^clarke-2014]"), "{new}");
    }

    #[test]
    fn direct_citation_still_matches() {
        // 对齐 Python test_direct_citation_still_matches
        let keys = build_cite_keys(
            &[
                entry("Clark, Philip, 2010, “Aspects, Guises, Species and Knowing”, *Journal of Philosophy*."),
                entry("Clarke, Randolph, 2010, “Omissions”, between others."),
                entry("Clarke, Randolph, 2014, “Omissions: A Reply”, somewhere."),
            ],
            None,
            true,
        );
        let (new, _count, _used) = link_citations(
            "The guise of the good (Tenenbaum 2007; Clark 2010; Schafer 2013).",
            &keys,
        );
        assert!(new.contains("[^clark-2010]"), "{new}");
    }

    #[test]
    fn apostrophe_surname_unaffected() {
        // 对齐 Python test_apostrophe_surname_unaffected
        let keys = build_cite_keys(&[entry("O'Brien, Robert, 2007, “Do”.")], None, true);
        let (new, _count, _used) = link_citations("as argued (O’Brien 2007: 5).", &keys);
        assert!(new.contains("[^o’brien-2007]"), "{new}");
    }

    #[test]
    fn citation_group_closing_inside_math_moves_marker_after_math() {
        // 判例 chance-randomness／hilbert-program：上游把右括号写进 \(…\)，渲染后组止于 $…$ 内。
        let keys = build_cite_keys(
            &[entry(
                "Matsumoto, Makoto and Takuji Nishimura, 1998, ‘Mersenne twister’.",
            )],
            None,
            true,
        );
        let src = "(e.g., the ‘Mersenne twister’ of Matsumoto and Nishimura 1998 has a period of $2^{19937} - 1)$.";
        let (md, n, used) = link_citations(src, &keys);
        assert_eq!(n, 1);
        assert_eq!(
            md,
            "(e.g., the ‘Mersenne twister’ of Matsumoto and Nishimura 1998 has a period of $2^{19937} - 1)$[^matsumoto-1998]."
        );
        assert!(used.contains("matsumoto-1998"));
        // 幂等：标记已在数学跨度之后时不重复插入。
        let (again, n2, _) = link_citations(&md, &keys);
        assert_eq!(n2, 0);
        assert_eq!(again, md);
    }

    #[test]
    fn citation_inside_display_math_not_linked() {
        // 判例 ramsey-economics：`\tag*{Cline (1992)}` 在 $$…$$ 内部，不得注入标记。
        let keys = build_cite_keys(
            &[entry("Cline, W.R., 1992, The Economics of Global Warming.")],
            None,
            true,
        );
        let src = "$$\\begin{align} \\tag*{Cline (1992)} \\sigma = 1.5 \\end{align}$$";
        let (md, n, used) = link_citations(src, &keys);
        assert_eq!(n, 0);
        assert_eq!(md, src);
        assert!(used.is_empty());
    }

    #[test]
    fn citation_group_spanning_out_of_inline_math_still_links() {
        // 判例 truth-values：`\((T\)-\(F\)` 使引用组起点落在数学跨度内，但组延伸到数学外。
        let keys = build_cite_keys(
            &[entry(
                "Karpenko, Alexander, 1983, ‘Factor semantics for n-valued logics’.",
            )],
            None,
            true,
        );
        let src = "truth values $(T$-$F$ sequences, see Karpenko 1983).";
        let (md, n, used) = link_citations(src, &keys);
        assert_eq!(n, 1);
        assert_eq!(
            md,
            "truth values $(T$-$F$ sequences, see Karpenko 1983)[^karpenko-1983]."
        );
        assert!(used.contains("karpenko-1983"));
    }

    #[test]
    fn escaped_dollars_do_not_hide_following_citation() {
        // `\$$1$M` 的 `\$` 是字面美元；第二个 `$` 起才是 $1$，后面的引用组仍正常链接。
        let keys = build_cite_keys(&[entry("Smith, A., 1990, Book One.")], None, true);
        let (md, n, _) = link_citations("price \\$$1$M per unit (Smith 1990).", &keys);
        assert_eq!(n, 1);
        assert_eq!(md, "price \\$$1$M per unit (Smith 1990)[^smith-1990].");
    }
}
