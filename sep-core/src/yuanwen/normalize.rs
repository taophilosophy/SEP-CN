//! Markdown 格式归一（ADR-0121，2026-12-06）。
//!
//! 默认关闭，由 `sep convert entry --normalize` 显式启用；只做格式层：
//! MD004 列表符、MD009 行尾空白、MD012 连续空行、MD022 标题空行、
//! MD028 块引用空行、MD060 表格 compact 与分隔行对齐。
//!
//! 文字、数学与 HTML 块不在此层改写；I2／I3 仍由转换链保证。

use regex::Regex;
use std::sync::LazyLock;

static FENCE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(```+|~~~+)").unwrap());
static FENCE_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\s*)(```+|~~~+)(.*)$").unwrap());
static HEADING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^#{1,6}\s").unwrap());
static ORDERED_TEXT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\s*[*+-]\s+)(\d+)\.(\s+)").unwrap());
static LINK_LABEL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(!?\[)([^\[\]]*)(\]\([^)]*\))").unwrap());
static NESTED_LINK_LABEL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(!?\[)([ \t]*)(\[[^\]\n]+\])([ \t]*)(\]\([^)]*\))").unwrap());
static NESTED_EMPH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*\*\*([^*\n]+)\*\* \*\*\*").unwrap());
static NESTED_EMPH_SINGLE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*\*\*([^*\n]+)\*\* \*([^*\n])").unwrap());
static WORD_EMPH_SPACE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*([A-Za-zÀ-ÿ][^ *\n]{0,60}) \*(\?)").unwrap());
static MALFORMED_ANCHOR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<\s*href=“([^”\n]+)”>\s*([^<>\s]+)>?").unwrap());
static SPACED_AUTOLINK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<\s+(https?://)").unwrap());
static LINK_DEST_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\]\([^)]*\)").unwrap());
static REF_DEST_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^(\s*\[[^\]]+\]:\s+)(\S+)").unwrap());
static REF_DEF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s{0,3}\[([^\]]+)\]:\s").unwrap());
static CODE_SPAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`\n]*`").unwrap());
static HTML_SPAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>\n]*>").unwrap());
// `$` 与暂存占位符（STASH_OPEN/CLOSE）排除：裸链后紧跟数学（`https://…/$x$`）时
// 数学已被 stash_protected_spans 换成占位符，不得被吞进自动链接。
static BARE_URL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:https?://|www\.)[^\s<>$\[\]\x18\x19]+").unwrap());
static EMAIL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"[A-Za-z0-9.!#$%&'*+/=?^_`{|}~-]+@[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?(?:\.[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?)+",
    )
    .unwrap()
});
static HTML_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<\s*/?\s*(?:table|thead|tbody|tfoot|tr|td|th|caption|div)\b").unwrap());
static FOOTNOTE_NUM_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\[\^([^\]]+)\]:[ \t]+)(\d+)\.(\s|$)").unwrap());
static HR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:(?:\*[ \t]*){3,}|(?:-[ \t]*){3,}|(?:_[ \t]*){3,})$").unwrap());
static LIST_ITEM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\s*)(?:[*+-]|\d+[.)])(\s+)").unwrap());
static FOOTNOTE_LIST_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\[\^[^\]]+\]:)[ \t]+(\d+[.)])([ \t]+)(\S.*)$").unwrap());

fn fence_flags(lines: &[String]) -> Vec<bool> {
    let mut out = Vec::with_capacity(lines.len());
    let mut fence = false;
    let mut marker = String::new();
    for line in lines {
        if let Some(c) = FENCE_RE.captures(line) {
            let ch = c.get(1).map_or("", |m| m.as_str()).chars().next().unwrap_or('`');
            let m = ch.to_string();
            if !fence {
                fence = true;
                marker = m;
            } else if marker == m {
                fence = false;
                marker.clear();
            }
            out.push(true);
        } else {
            out.push(fence);
        }
    }
    out
}

/// 归一后的特殊表格是单行原始 HTML（`<table>…</table>`，可带 `> ` 块引用前缀）。
/// Markdown 规则不进入 HTML 块：避免在属性／文本里插入反斜杠、包裹裸链或改写 `@`。
fn is_html_table_line(line: &str) -> bool {
    let mut s = line.trim_start();
    loop {
        let t = s.trim_start();
        if let Some(rest) = t.strip_prefix('>') {
            s = rest;
            continue;
        }
        return t.get(..6).is_some_and(|h| h.eq_ignore_ascii_case("<table"));
    }
}

/// 数学跨度（字节区间）：`$$…$$`、`$…$`（`\$` 转义不闭合）、`\(…\)`、`\[…\]`。
/// 归一化层不改写数学，所有插入反斜杠 / 包裹裸链 / 转义 @ 的规则都须跳过这些区间。
fn math_ranges(s: &str) -> Vec<(usize, usize)> {
    let b = s.as_bytes();
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'\\' {
            if i + 1 < b.len() && (b[i + 1] == b'(' || b[i + 1] == b'[') {
                let close = if b[i + 1] == b'(' { b')' } else { b']' };
                let mut j = i + 2;
                while j + 1 < b.len() && !(b[j] == b'\\' && b[j + 1] == close) {
                    j += 1;
                }
                if j + 1 < b.len() && b[j] == b'\\' && b[j + 1] == close {
                    out.push((i, j + 2));
                    i = j + 2;
                    continue;
                }
            }
            i += if i + 1 < b.len() { 2 } else { 1 };
            continue;
        }
        if b[i] == b'$' {
            let mut m = 1usize;
            while i + m < b.len() && b[i + m] == b'$' {
                m += 1;
            }
            let mut j = i + m;
            let mut found = None;
            while j < b.len() {
                if b[j] == b'\\' {
                    j += 2;
                    continue;
                }
                if b[j] == b'$' {
                    let mut k = j;
                    while k < b.len() && b[k] == b'$' {
                        k += 1;
                    }
                    if k - j == m {
                        found = Some(k);
                        break;
                    }
                    j = k;
                    continue;
                }
                j += 1;
            }
            if let Some(end) = found {
                out.push((i, end));
                i = end;
                continue;
            }
            i += m;
            continue;
        }
        i += 1;
    }
    out
}

fn stash_math_spans(line: &str, store: &mut Vec<String>) -> String {
    let ranges = math_ranges(line);
    if ranges.is_empty() {
        return line.to_string();
    }
    let mut out = String::with_capacity(line.len() + ranges.len() * 4);
    let mut last = 0usize;
    for (start, end) in ranges {
        out.push_str(&line[last..start]);
        store.push(line[start..end].to_string());
        out.push(STASH_OPEN);
        out.push_str(&(store.len() - 1).to_string());
        out.push(STASH_CLOSE);
        last = end;
    }
    out.push_str(&line[last..]);
    out
}

fn strip_trailing_spaces(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if !fences[i] {
            let trimmed = line.trim_end_matches([' ', '\t']).len();
            line.truncate(trimmed);
        }
    }
}

fn normalize_list_markers(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] {
            continue;
        }
        // 跳过缩进与块引用前缀（> > ...），列表符可出现在引用块内。
        let bytes = line.as_bytes();
        let mut pos = 0usize;
        loop {
            while pos < bytes.len() && (bytes[pos] == b' ' || bytes[pos] == b'\t') {
                pos += 1;
            }
            if pos < bytes.len() && bytes[pos] == b'>' {
                pos += 1;
                continue;
            }
            break;
        }
        let rest = &line[pos..];
        if rest == "-" || rest.starts_with("- ") || rest.starts_with("-\t") {
            line.replace_range(pos..pos + 1, "*");
        }
        // 有序列表归一为全 `1.`：MD029 `one_or_ordered` 下，列表一旦被段落/空行
        // 打断，递增编号（`4.` 起头）即违规；全 1 与渲染编号一致，且与旧盘面
        // 历史形态相同（073-A2.3c 判例，2026-12-13）。
        let rest = &line[pos..];
        let digits = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
        let b = rest.as_bytes();
        let ol_digits = if digits > 0
            && digits < b.len()
            && (b[digits] == b'.' || b[digits] == b')')
            && (digits + 1 == b.len() || b[digits + 1] == b' ' || b[digits + 1] == b'\t')
        {
            Some(digits)
        } else {
            None
        };
        if let Some(d) = ol_digits {
            line.replace_range(pos..pos + d, "1");
        }
    }
}

fn normalize_link_labels(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] {
            continue;
        }
        *line = LINK_LABEL_RE
            .replace_all(line, |caps: &regex::Captures| {
                let pre = caps.get(1).map_or("", |m| m.as_str());
                let text = caps.get(2).map_or("", |m| m.as_str()).trim();
                let post = caps.get(3).map_or("", |m| m.as_str());
                format!("{pre}{text}{post}")
            })
            .to_string();
        *line = NESTED_LINK_LABEL_RE
            .replace_all(line, |caps: &regex::Captures| {
                format!(
                    "{}{}{}",
                    caps.get(1).map_or("", |m| m.as_str()),
                    caps.get(3).map_or("", |m| m.as_str()),
                    caps.get(5).map_or("", |m| m.as_str())
                )
            })
            .to_string();
    }
}

/// 暂存标记用不同的开／闭哨兵：若两端同为 `\x18`，相邻哨兵之间的原文数字
/// 可能拼出低序号模式，导致恢复顺序错乱。
const STASH_OPEN: char = '\x18';
const STASH_CLOSE: char = '\x19';

/// 暂存不应被裸 URL 规则触碰的片段：引用定义 URL、数学跨度、行内代码、
/// HTML 标签（含既有自动链接）与链接目标。返回（替换后的文本，暂存表）。
fn stash_protected_spans(line: &str) -> (String, Vec<String>) {
    let mut store: Vec<String> = Vec::new();
    let mut s = stash_math_spans(line, &mut store);
    s = REF_DEST_RE
        .replace_all(&s, |caps: &regex::Captures| {
            store.push(caps.get(2).unwrap().as_str().to_string());
            format!(
                "{}{}{}{}",
                caps.get(1).map_or("", |m| m.as_str()),
                STASH_OPEN,
                store.len() - 1,
                STASH_CLOSE
            )
        })
        .to_string();
    for re in [&*CODE_SPAN_RE, &*HTML_SPAN_RE] {
        s = re
            .replace_all(&s, |caps: &regex::Captures| {
                store.push(caps.get(0).unwrap().as_str().to_string());
                format!("{}{}{}", STASH_OPEN, store.len() - 1, STASH_CLOSE)
            })
            .to_string();
    }
    // 链接目标只暂存 `(url)`，保留前面的 `]`：引用式链接判定需要这个闭合括号。
    s = LINK_DEST_RE
        .replace_all(&s, |caps: &regex::Captures| {
            let whole = caps.get(0).unwrap().as_str();
            store.push(whole[1..].to_string());
            format!("]{}{}{}", STASH_OPEN, store.len() - 1, STASH_CLOSE)
        })
        .to_string();
    (s, store)
}

fn restore_spans(mut s: String, store: &[String]) -> String {
    // 暂存值本身可含更早的占位（如链接目标先暂存后再被外层规则整段暂存），
    // 由前向后单轮替换可能把早先已替换出的占位留在结果里：循环到不动点。
    for _ in 0..=store.len() {
        let mut changed = false;
        for (idx, v) in store.iter().enumerate() {
            let marker = format!("{STASH_OPEN}{idx}{STASH_CLOSE}");
            if s.contains(&marker) {
                s = s.replace(&marker, v);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    s
}

/// 非邮箱的孤立 `@`（书名中的 `Witness@...`）转义，避免被当作邮箱。
fn escape_stray_at(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 4);
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '<'
            && let Some(off) = chars[i..].iter().position(|c| *c == '>')
        {
            let end = i + off + 1;
            out.extend(&chars[i..end]);
            i = end;
            continue;
        }
        if chars[i] == '\\' && chars.get(i + 1) == Some(&'@') {
            out.push('\\');
            out.push('@');
            i += 2;
            continue;
        }
        if chars[i] == '@' {
            out.push('\\');
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// 上游转义失败的 `<a href=“URL”>URL>` 还原为合法自动链接 `<URL>`。
fn fix_malformed_anchors(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] || !line.contains("href=“") {
            continue;
        }
        *line = MALFORMED_ANCHOR_RE
            .replace_all(line, |caps: &regex::Captures| {
                let url = caps.get(1).map_or("", |m| m.as_str());
                let visible = caps.get(2).map_or("", |m| m.as_str());
                if url == visible {
                    format!("<{url}>")
                } else {
                    caps.get(0).map_or("", |m| m.as_str()).to_string()
                }
            })
            .to_string();
    }
}

fn fix_spaced_autolinks(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if !fences[i] && line.contains("< http") {
            *line = SPACED_AUTOLINK_RE.replace_all(line, "<$1").to_string();
        }
    }
}

/// 方括号跨度（字节偏移），用于避免把 `[说明: www.example.org]` 里的
/// 裸地址包成 `<www.example.org>]`——那不是自动链接，且会改变正文文字。
fn bracket_spans(s: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut stack = Vec::new();
    for (i, b) in s.bytes().enumerate() {
        match b {
            b'[' => stack.push(i),
            b']' => {
                if let Some(start) = stack.pop() {
                    spans.push((start, i + 1));
                }
            }
            _ => {}
        }
    }
    spans
}

fn normalize_bare_urls(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] || is_html_table_line(line) {
            continue;
        }
        let (stashed, store) = stash_protected_spans(line);
        let s = EMAIL_RE
            .replace_all(&stashed, |caps: &regex::Captures| {
                format!("<{}>", caps.get(0).unwrap().as_str())
            })
            .to_string();
        let spans = bracket_spans(&s);
        let s = BARE_URL_RE
            .replace_all(&s, |caps: &regex::Captures| {
                let m = caps.get(0).unwrap();
                // 链接文字 `[https://…](…)` 与方括号内裸地址：起点落在括号跨度内即视为
                // 受保护（旧判据要求 URL 整段落在 `[…]` 内，`[url](dest)` 的匹配会越过 `]`
                // 而被误包成 `<url](dest)>`，破坏链接）。
                if spans.iter().any(|(a, b)| m.start() < *b && m.end() > *a) {
                    return m.as_str().to_string();
                }
                // 行末标点／不成对的右括号留在自动链接外：`<url>).` 保留原文标点。
                let raw = m.as_str();
                let mut end = raw.trim_end_matches([',', ';', ':', '.', '!', '?']).len();
                loop {
                    if end > 0 && raw.as_bytes()[end - 1] == b')' {
                        let close = raw[..end].matches(')').count();
                        let open = raw[..end].matches('(').count();
                        if close > open {
                            end -= 1;
                            continue;
                        }
                    }
                    break;
                }
                let (url, suffix) = raw.split_at(end);
                format!("<{url}>{suffix}")
            })
            .to_string();
        let s = escape_stray_at(&s);
        *line = restore_spans(s, &store);
    }
}

fn is_md_punct(c: char) -> bool {
    !c.is_alphanumeric() && !c.is_whitespace()
}

/// CommonMark 的 `_` 定界符判定：只转义可能开启／闭合强调的下划线，
/// 词内下划线（如 `foo_bar`）保持原样，避免过度转义。
fn underscore_needs_escape(prev: Option<char>, next: Option<char>) -> bool {
    let prev_ws = prev.is_none_or(char::is_whitespace);
    let next_ws = next.is_none_or(char::is_whitespace);
    if prev_ws && next_ws {
        return true;
    }
    let prev_punct = prev.is_some_and(is_md_punct);
    let next_punct = next.is_some_and(is_md_punct);
    let left = !next_ws && (!next_punct || prev_ws || prev_punct);
    let right = !prev_ws && (!prev_punct || next_ws || next_punct);
    let can_open = left && (!right || prev_punct);
    let can_close = right && (!left || next_punct);
    can_open || can_close
}

/// 转义作为文字出现的下划线（MD049）。数学、行内代码、HTML 标签与链接目标内
/// 一律不动；已是 `\_` 的不重复转义。
fn normalize_ref_label(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// 未定义的引用式链接（`[文字][标签]`、`(文字)[标签]`）在上游是纯文字记法，
/// 转义第二个 `[`，避免 Markdown 当作引用链接（MD052／MD011）。
/// 已定义的引用、脚注序列 `[^a][^b]`、以及后续紧跟 `(` 的内联链接不动。
fn escape_undefined_refs(lines: &mut [String], fences: &[bool]) {
    let mut defs = std::collections::HashSet::new();
    for (i, line) in lines.iter().enumerate() {
        if fences[i] {
            continue;
        }
        if let Some(c) = REF_DEF_RE.captures(line)
            && let Some(label) = c.get(1)
        {
            defs.insert(normalize_ref_label(label.as_str()));
        }
    }
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] || !line.contains('[') || is_html_table_line(line) {
            continue;
        }
        let (stashed, store) = stash_protected_spans(line);
        let chars: Vec<char> = stashed.chars().collect();
        let mut out = String::with_capacity(stashed.len() + 8);
        let mut i = 0usize;
        while i < chars.len() {
            let prev = i.checked_sub(1).map(|k| chars[k]);
            let reversed = prev == Some(')');
            let adjacent = prev == Some(']');
            if chars[i] == '['
                && (reversed || adjacent)
                && let Some(off) = chars[i + 1..].iter().position(|c| *c == ']')
            {
                let close = i + 1 + off;
                let label: String = chars[i + 1..close].iter().collect();
                let after = chars.get(close + 1).copied();
                let skip = label.is_empty()
                    || label.starts_with('^')
                    || defs.contains(&normalize_ref_label(&label))
                    || (reversed && after == Some('('));
                if !skip {
                    out.push('\\');
                }
                out.push('[');
                i += 1;
                continue;
            }
            out.push(chars[i]);
            i += 1;
        }
        *line = restore_spans(out, &store);
    }
}

fn escape_literal_underscores(lines: &mut [String], fences: &[bool]) {
    for (li, line) in lines.iter_mut().enumerate() {
        if fences[li] || !line.contains('_') || is_html_table_line(line) {
            continue;
        }
        let chars: Vec<char> = line.chars().collect();
        let mut out = String::with_capacity(line.len() + 8);
        let mut i = 0usize;
        while i < chars.len() {
            let c = chars[i];
            if c == '`' || c == '$' {
                let mut n = 1usize;
                while i + n < chars.len() && chars[i + n] == c {
                    n += 1;
                }
                let mut close = None;
                let mut j = i + n;
                while j < chars.len() {
                    if chars[j] == c {
                        let mut m = 1usize;
                        while j + m < chars.len() && chars[j + m] == c {
                            m += 1;
                        }
                        if m == n {
                            close = Some(j + m);
                            break;
                        }
                        j += m;
                    } else {
                        j += 1;
                    }
                }
                if let Some(end) = close {
                    out.extend(&chars[i..end]);
                    i = end;
                } else {
                    out.extend(&chars[i..i + n]);
                    i += n;
                }
                continue;
            }
            if c == '<' {
                let tagish = chars
                    .get(i + 1)
                    .is_some_and(|n| n.is_ascii_alphabetic() || matches!(n, '/' | '!' | '?'));
                if tagish && let Some(off) = chars[i..].iter().position(|x| *x == '>') {
                    let end = i + off + 1;
                    out.extend(&chars[i..end]);
                    i = end;
                    continue;
                }
            }
            if c == ']' && chars.get(i + 1) == Some(&'(') {
                let mut depth = 1i32;
                let mut j = i + 2;
                while j < chars.len() {
                    match chars[j] {
                        '(' => depth += 1,
                        ')' => {
                            depth -= 1;
                            if depth == 0 {
                                j += 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                    j += 1;
                }
                out.extend(&chars[i..j]);
                i = j;
                continue;
            }
            if c == '\\' && chars.get(i + 1) == Some(&'_') {
                out.push('\\');
                out.push('_');
                i += 2;
                continue;
            }
            if c == '_' && underscore_needs_escape(i.checked_sub(1).map(|k| chars[k]), chars.get(i + 1).copied()) {
                out.push('\\');
            }
            out.push(c);
            i += 1;
        }
        *line = out;
    }
}

/// 上游把反引号当引号用（`` `If’and `Imply’ ``），内容带引号且两端有空格时
/// 不是代码，转义反引号以保留字面（MD038）。
fn escape_quote_backticks(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] || !line.contains('`') || is_html_table_line(line) {
            continue;
        }
        // 数学内反引号是 TeX 字符（如 `$R`y$`），不按引号转义。
        let mut mstore: Vec<String> = Vec::new();
        let stashed = stash_math_spans(line, &mut mstore);
        let chars: Vec<char> = stashed.chars().collect();
        let mut out = String::with_capacity(line.len() + 4);
        let mut k = 0usize;
        while k < chars.len() {
            if chars[k] != '`' || chars.get(k + 1) == Some(&'`') {
                out.push(chars[k]);
                k += 1;
                continue;
            }
            let Some(off) = chars[k + 1..].iter().position(|c| *c == '`') else {
                out.push('\\');
                out.push('`');
                k += 1;
                continue;
            };
            let end = k + 1 + off;
            let inner: String = chars[k + 1..end].iter().collect();
            let padded = inner.chars().next().is_some_and(char::is_whitespace)
                || inner.chars().next_back().is_some_and(char::is_whitespace);
            let quoted = inner.contains('\'') || inner.contains('’');
            if padded && quoted {
                out.push_str("\\`");
                out.push_str(&inner);
                out.push_str("\\`");
            } else {
                out.push('`');
                out.push_str(&inner);
                out.push('`');
            }
            k = end + 1;
        }
        *line = restore_spans(out, &mstore);
    }
}

/// 嵌套强调（`<em><strong>… </strong></em>`）转换后把空格留在定界符内，
/// 把空格移到强调之外；只处理三开二闭的确定形态（MD037）。
fn fix_emphasis_spaces(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] {
            continue;
        }
        let s = NESTED_EMPH_RE
            .replace_all(line, |caps: &regex::Captures| {
                format!("***{}*** **", caps.get(1).map_or("", |m| m.as_str()))
            })
            .to_string();
        let s = NESTED_EMPH_SINGLE_RE
            .replace_all(&s, |caps: &regex::Captures| {
                format!(
                    "***{}*** {}",
                    caps.get(1).map_or("", |m| m.as_str()),
                    caps.get(2).map_or("", |m| m.as_str())
                )
            })
            .to_string();
        *line = WORD_EMPH_SPACE_RE
            .replace_all(&s, |caps: &regex::Captures| {
                format!(
                    "*{}*{}",
                    caps.get(1).map_or("", |m| m.as_str()),
                    caps.get(2).map_or("", |m| m.as_str())
                )
            })
            .to_string();
    }
}

fn normalize_headings(lines: Vec<String>, fences: &[bool]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(lines.len() + 8);
    for (i, line) in lines.iter().enumerate() {
        if fences[i] || !HEADING_RE.is_match(line) {
            out.push(line.clone());
            continue;
        }
        if out.last().is_some_and(|l| !l.trim().is_empty()) {
            out.push(String::new());
        }
        out.push(line.clone());
        if i + 1 < lines.len() && !lines[i + 1].trim().is_empty() {
            out.push(String::new());
        }
    }
    out
}

fn collapse_blank_lines(lines: Vec<String>, fences: &[bool]) -> Vec<String> {
    let mut out = Vec::with_capacity(lines.len());
    let mut blank = false;
    for (i, line) in lines.iter().enumerate() {
        if fences[i] {
            out.push(line.clone());
            blank = false;
            continue;
        }
        if line.trim().is_empty() {
            if blank {
                continue;
            }
            blank = true;
        } else {
            blank = false;
        }
        out.push(line.clone());
    }
    out
}

fn normalize_heading_levels(lines: &mut [String], fences: &[bool]) {
    let mut last = 0usize;
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] || !HEADING_RE.is_match(line) {
            continue;
        }
        let level = line.chars().take_while(|c| *c == '#').count();
        if last > 0 && level > last + 1 {
            let text = line[level..].trim_start();
            *line = format!("{} {}", "#".repeat(last + 1), text);
            last += 1;
        } else {
            last = level;
        }
    }
}

fn escape_ordered_text(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] {
            continue;
        }
        if let Some(c) = ORDERED_TEXT_RE.captures(line) {
            let whole = c.get(0).unwrap().as_str();
            let new = format!(
                "{}{}\\.{}",
                c.get(1).map_or("", |m| m.as_str()),
                c.get(2).map_or("", |m| m.as_str()),
                c.get(3).map_or("", |m| m.as_str())
            );
            *line = line.replacen(whole, &new, 1);
        }
    }
}

/// 脚注定义首行以数字句点开头（`[^note-65]: 65. …`、`[^de-nd-23]: 30. …`）
/// 会被 Markdown 当成有序列表；下一行不是列表项时转义句点。
/// 真正的列表（`[^note-22]: 1. …` 且下一行 `1. …`）不受影响。
fn normalize_footnote_numbers(lines: &mut [String], fences: &[bool]) {
    for i in 0..lines.len() {
        if fences[i] {
            continue;
        }
        let next_is_list = lines.get(i + 1).is_some_and(|next| LIST_ITEM_RE.is_match(next));
        if next_is_list {
            continue;
        }
        let Some(c) = FOOTNOTE_NUM_RE.captures(&lines[i]) else {
            continue;
        };
        let whole = c.get(0).unwrap().as_str().to_string();
        let new = format!(
            "{}{}\\.{}",
            c.get(1).map_or("", |m| m.as_str()),
            c.get(3).map_or("", |m| m.as_str()),
            c.get(4).map_or("", |m| m.as_str())
        );
        lines[i] = lines[i].replacen(&whole, &new, 1);
    }
}

fn normalize_hr(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if !fences[i] && HR_RE.is_match(line) {
            *line = "---".to_string();
        }
    }
}

/// 脚注定义首行即有序列表（`[^x]: 1. …`）时，把列表下沉为缩进块，
/// 让 `[^x]:` 与列表之间出现空行（MD032），脚注归属仍由缩进维持。
fn normalize_footnote_lists(lines: Vec<String>, fences: &[bool]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(lines.len() + 4);
    let mut i = 0usize;
    while i < lines.len() {
        if !fences[i]
            && let Some(c) = FOOTNOTE_LIST_RE.captures(&lines[i])
        {
            let mut items = vec![format!(
                "    {}{}{}",
                c.get(2).map_or("", |m| m.as_str()),
                c.get(3).map_or(" ", |m| m.as_str()),
                c.get(4).map_or("", |m| m.as_str())
            )];
            let mut j = i + 1;
            while j < lines.len() && !fences[j] && !lines[j].trim().is_empty() && LIST_ITEM_RE.is_match(&lines[j]) {
                items.push(format!("    {}", lines[j].trim_start()));
                j += 1;
            }
            if j > i + 1 {
                out.push(c.get(1).map_or("", |m| m.as_str()).to_string());
                out.push(String::new());
                out.extend(items);
                i = j;
                continue;
            }
        }
        out.push(lines[i].clone());
        i += 1;
    }
    out
}

fn quote_stripped(line: &str) -> &str {
    let mut rest = line;
    loop {
        let t = rest.trim_start();
        if let Some(r) = t.strip_prefix('>') {
            rest = r;
        } else {
            return t;
        }
    }
}

fn is_list_line(line: &str) -> bool {
    LIST_ITEM_RE.is_match(quote_stripped(line))
}

/// 空行判定（含引块空行 `>`）：引块里的 `>` 空行与裸空行同义。
/// 列表前后已有空行时不再插裸空行；否则 `>` 被当正文行、再经 blockquote_blanks
/// 提升，形成双 `>`（B3.1 9 件假差、normalize 不幂等）。
fn is_blankish(line: &str) -> bool {
    line.trim().is_empty() || quote_stripped(line).trim().is_empty()
}

fn is_list_continuation(line: &str) -> bool {
    let rest = quote_stripped(line);
    !rest.trim().is_empty() && rest.starts_with("  ")
}

fn normalize_list_blanks(lines: Vec<String>, fences: &[bool]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(lines.len() + 8);
    let mut i = 0usize;
    while i < lines.len() {
        if fences[i] || !is_list_line(&lines[i]) {
            out.push(lines[i].clone());
            i += 1;
            continue;
        }
        if out.last().is_some_and(|l| !is_blankish(l) && !is_list_line(l)) {
            out.push(String::new());
        }
        while i < lines.len() && !fences[i] && (is_list_line(&lines[i]) || is_list_continuation(&lines[i])) {
            out.push(lines[i].clone());
            i += 1;
        }
        if i < lines.len() && !is_blankish(&lines[i]) && !is_list_line(&lines[i]) {
            out.push(String::new());
        }
    }
    out
}

fn table_pair(lines: &[String], i: usize) -> Option<String> {
    if i + 1 >= lines.len() {
        return None;
    }
    let (prefix, header) = split_row(&lines[i])?;
    let (dprefix, delimiter) = split_row(&lines[i + 1])?;
    (prefix == dprefix && is_delimiter(&delimiter) && header.len() == delimiter.len()).then_some(prefix)
}

fn normalize_table_blanks(lines: Vec<String>, fences: &[bool]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(lines.len() + 4);
    let mut i = 0usize;
    while i < lines.len() {
        if fences[i] || table_pair(&lines, i).is_none() {
            out.push(lines[i].clone());
            i += 1;
            continue;
        }
        let prefix = table_pair(&lines, i).unwrap_or_default();
        if out.last().is_some_and(|l| !l.trim().is_empty()) {
            out.push(String::new());
        }
        while i < lines.len() && !fences[i] {
            match split_row(&lines[i]) {
                Some((p, _)) if p == prefix => {
                    out.push(lines[i].clone());
                    i += 1;
                }
                _ => break,
            }
        }
        if i < lines.len() && !lines[i].trim().is_empty() {
            out.push(String::new());
        }
    }
    out
}

fn fenced_code_language(lines: &mut [String]) {
    let mut fence = false;
    let mut marker = String::new();
    for line in lines.iter_mut() {
        let Some(c) = FENCE_OPEN_RE.captures(line) else {
            continue;
        };
        let ch = c.get(2).map_or("", |m| m.as_str()).chars().next().unwrap_or('`');
        let m = ch.to_string();
        if !fence {
            if c.get(3).map_or("", |x| x.as_str()).trim().is_empty() {
                let prefix = c.get(1).map_or("", |x| x.as_str());
                let marks = c.get(2).map_or("", |x| x.as_str());
                *line = format!("{prefix}{marks}text");
            }
            fence = true;
            marker = m;
        } else if marker == m {
            fence = false;
            marker.clear();
        }
    }
}

fn normalize_blockquote_blanks(lines: &mut [String], fences: &[bool]) {
    for i in 1..lines.len().saturating_sub(1) {
        if fences[i] || !lines[i].trim().is_empty() {
            continue;
        }
        let prev = (0..i).rev().find_map(|k| {
            let t = lines[k].trim();
            if t.is_empty() { None } else { Some(lines[k].clone()) }
        });
        let next = (i + 1..lines.len()).find_map(|k| {
            let t = lines[k].trim();
            if t.is_empty() { None } else { Some(lines[k].clone()) }
        });
        if let (Some(p), Some(n)) = (prev, next)
            && p.trim_start().starts_with('>')
            && n.trim_start().starts_with('>')
        {
            lines[i] = ">".to_string();
        }
    }
}

fn display_width(s: &str) -> usize {
    s.chars()
        .map(|c| {
            let o = c as u32;
            let zero = o == 0x00AD
                || (0x0300..=0x036F).contains(&o)
                || (0x200B..=0x200F).contains(&o)
                || (0xFE00..=0xFE0F).contains(&o);
            if zero {
                return 0;
            }
            let wide = (0x1100..=0x115F).contains(&o)
                || (0x2E80..=0xA4CF).contains(&o)
                || (0xAC00..=0xD7A3).contains(&o)
                || (0xF900..=0xFAFF).contains(&o)
                || (0xFE10..=0xFE19).contains(&o)
                || (0xFE30..=0xFE6F).contains(&o)
                || (0xFF00..=0xFF60).contains(&o)
                || (0xFFE0..=0xFFE6).contains(&o)
                || (0x1F300..=0x1FAFF).contains(&o);
            if wide { 2 } else { 1 }
        })
        .sum()
}

/// 拆 pipe 行 → (前缀, 单元格)；前缀保留块引用与缩进。
fn split_row(line: &str) -> Option<(String, Vec<String>)> {
    let bytes = line.as_bytes();
    let mut idx = 0usize;
    loop {
        while idx < bytes.len() && (bytes[idx] == b' ' || bytes[idx] == b'\t') {
            idx += 1;
        }
        if idx < bytes.len() && bytes[idx] == b'>' {
            idx += 1;
            continue;
        }
        break;
    }
    let prefix = line[..idx].to_string();
    let rest = line[idx..].trim_end();
    if !rest.starts_with('|') {
        return None;
    }
    let body = rest.strip_suffix('|')?.strip_prefix('|')?;
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut chars = body.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            cur.push(ch);
            if let Some(n) = chars.next() {
                cur.push(n);
            }
        } else if ch == '|' {
            cells.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    cells.push(cur.trim().to_string());
    Some((prefix, cells))
}

fn is_delimiter(cells: &[String]) -> bool {
    !cells.is_empty()
        && cells.iter().all(|c| {
            let t = c.trim();
            let t = t.strip_prefix(':').unwrap_or(t);
            let t = t.strip_suffix(':').unwrap_or(t);
            !t.is_empty() && t.chars().all(|x| x == '-')
        })
}

fn render_row(prefix: &str, cells: &[String]) -> String {
    let mut s = String::from(prefix);
    s.push('|');
    for cell in cells {
        if cell.is_empty() {
            s.push_str(" |");
        } else {
            s.push(' ');
            s.push_str(cell);
            s.push_str(" |");
        }
    }
    s
}

fn normalize_tables(lines: &mut [String], fences: &[bool]) {
    let mut i = 0usize;
    while i + 1 < lines.len() {
        if fences[i] || fences[i + 1] {
            i += 1;
            continue;
        }
        let Some((prefix, header)) = split_row(&lines[i]) else {
            i += 1;
            continue;
        };
        let Some((dprefix, delimiter)) = split_row(&lines[i + 1]) else {
            i += 1;
            continue;
        };
        if prefix != dprefix || !is_delimiter(&delimiter) || header.len() != delimiter.len() {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < lines.len() && !fences[j] {
            match split_row(&lines[j]) {
                Some((p, _)) if p == prefix => j += 1,
                _ => break,
            }
        }
        // 特殊表格（嵌套 HTML／标签）留给转换器的 HTML 分支，不在此改。
        // 不能用裸 `<` 判断：数学里的 β<λ 会误伤整张表。
        if lines[i..j].iter().any(|l| HTML_TAG_RE.is_match(l)) {
            i = j;
            continue;
        }
        let widths: Vec<usize> = header.iter().map(|c| display_width(c)).collect();
        let aligned: Vec<String> = widths
            .iter()
            .zip(delimiter.iter())
            .map(|(w, d)| {
                let left = d.starts_with(':');
                let right = d.ends_with(':');
                let colons = usize::from(left) + usize::from(right);
                let n = (*w).saturating_sub(colons).max(1);
                format!(
                    "{}{}{}",
                    if left { ":" } else { "" },
                    "-".repeat(n),
                    if right { ":" } else { "" }
                )
            })
            .collect();
        for (k, line) in lines.iter_mut().enumerate().take(j).skip(i) {
            if let Some((p, cells)) = split_row(line) {
                *line = render_row(&p, if k == i + 1 { &aligned } else { &cells });
            }
        }
        i = j;
    }
}

/// 入口：返回不带末尾换行的 Markdown；写盘方负责补单个换行。
pub fn normalize_markdown(input: &str) -> String {
    let mut lines: Vec<String> = input.lines().map(ToString::to_string).collect();
    let fences = fence_flags(&lines);
    strip_trailing_spaces(&mut lines, &fences);
    normalize_list_markers(&mut lines, &fences);
    normalize_link_labels(&mut lines, &fences);
    fix_malformed_anchors(&mut lines, &fences);
    fix_spaced_autolinks(&mut lines, &fences);
    normalize_bare_urls(&mut lines, &fences);
    escape_undefined_refs(&mut lines, &fences);
    normalize_footnote_numbers(&mut lines, &fences);
    escape_literal_underscores(&mut lines, &fences);
    escape_quote_backticks(&mut lines, &fences);
    fix_emphasis_spaces(&mut lines, &fences);
    normalize_hr(&mut lines, &fences);
    normalize_heading_levels(&mut lines, &fences);
    escape_ordered_text(&mut lines, &fences);
    lines = normalize_footnote_lists(lines, &fences);
    fenced_code_language(&mut lines);
    let fences = fence_flags(&lines);
    lines = normalize_headings(lines, &fences);
    let fences = fence_flags(&lines);
    lines = normalize_list_blanks(lines, &fences);
    let fences = fence_flags(&lines);
    normalize_blockquote_blanks(&mut lines, &fences);
    normalize_tables(&mut lines, &fences);
    let fences = fence_flags(&lines);
    lines = normalize_table_blanks(lines, &fences);
    let fences = fence_flags(&lines);
    normalize_blockquote_blanks(&mut lines, &fences);
    let fences = fence_flags(&lines);
    lines = collapse_blank_lines(lines, &fences);
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_marker_to_asterisk() {
        assert_eq!(normalize_markdown("- a\n  - b\n"), "* a\n  * b");
    }

    #[test]
    fn ordered_list_markers_become_one() {
        // MD029 one_or_ordered：列表被段落打断时递增编号违规，统一为全 1
        assert_eq!(
            normalize_markdown("1. a\n2. b\n   3) c\n10.\tt\n"),
            "1. a\n1. b\n   1) c\n1.\tt"
        );
        // 正文里的年份等非列表形态不动
        assert_eq!(normalize_markdown("in 2020. Text"), "in 2020. Text");
        // 空项标记（仅 `N.` 无尾随空格）同样是列表项，必须归一（MD029）
        assert_eq!(
            normalize_markdown("1.\n\n1. a\n\n5.\n\n1. b"),
            "1.\n\n1. a\n\n1.\n\n1. b"
        );
    }

    #[test]
    fn heading_gets_blank_lines() {
        assert_eq!(normalize_markdown("# T\ntext"), "# T\n\ntext");
    }

    #[test]
    fn table_compact_and_delimiter_aligned() {
        let input = "| *Statement* | B |\n| --- | --- |\n| x | y |";
        let out = normalize_markdown(input);
        assert_eq!(out, "| *Statement* | B |\n| ----------- | - |\n| x | y |");
    }

    #[test]
    fn table_empty_cell_compact() {
        let input = "| A | B |\n| --- | --- |\n|   |   |";
        let out = normalize_markdown(input);
        assert_eq!(out, "| A | B |\n| - | - |\n| | |");
    }

    #[test]
    fn blockquote_table_aligned() {
        let input = "> | *V*₀ | = | ∅ |\n> | --- | --- | --- |\n> | *V*_{α+1} | = | ℘*V*_{α} |";
        let out = normalize_markdown(input);
        assert_eq!(
            out,
            "> | *V*₀ | = | ∅ |\n> | ---- | - | - |\n> | *V*\\_{α+1} | = | ℘*V*\\_{α} |"
        );
    }

    #[test]
    fn links_keep_their_brackets() {
        let out = normalize_markdown("[text](https://example.org/a_b) and https://example.org/c");
        assert_eq!(out, "[text](https://example.org/a_b) and <https://example.org/c>");
    }

    #[test]
    fn urls_in_html_attributes_are_not_wrapped() {
        let out = normalize_markdown("<a href=\"https://example.org/x\">x</a>");
        assert_eq!(out, "<a href=\"https://example.org/x\">x</a>");
    }

    #[test]
    fn bare_url_keeps_trailing_punctuation_and_footnote() {
        let out =
            normalize_markdown("(Benson 1989; https://www.libertarianism.org/topics/law-merchant)[^benson-1989].");
        assert_eq!(
            out,
            "(Benson 1989; <https://www.libertarianism.org/topics/law-merchant>)[^benson-1989]."
        );
        let out = normalize_markdown("See https://en.wikipedia.org/wiki/Foo_(bar), ok.");
        assert_eq!(out, "See <https://en.wikipedia.org/wiki/Foo_(bar)>, ok.");
    }

    #[test]
    fn literal_underscores_escaped_but_not_intraword() {
        let out = normalize_markdown("“_p_, _q_” and foo_bar and $x_i$");
        assert_eq!(out, "“\\_p\\_, \\_q\\_” and foo_bar and $x_i$");
    }

    #[test]
    fn footnote_year_not_a_list() {
        let out = normalize_markdown("[^ayer-1962]: 1962. Title.");
        assert_eq!(out, "[^ayer-1962]: 1962\\. Title.");
        let out = normalize_markdown("[^note-65]: 65. Text.");
        assert_eq!(out, "[^note-65]: 65\\. Text.");
    }

    #[test]
    fn footnote_inline_list_gets_blank_line() {
        let out = normalize_markdown("[^n]: 1. a\n1. b\n\nAfter.");
        assert_eq!(out, "[^n]:\n\n    1. a\n    1. b\n\nAfter.");
    }

    #[test]
    fn table_gets_blank_lines() {
        let out = normalize_markdown("before\n| A | B |\n| --- | --- |\n| 1 | 2 |\nafter");
        assert_eq!(out, "before\n\n| A | B |\n| - | - |\n| 1 | 2 |\n\nafter");
    }

    #[test]
    fn talbert_malformed_angle_span() {
        let input = "[^talbert-2022]: Talbert, Matthew, 2022. URL = < href=“https://plato.stanford.edu/archives/win2016/entries/moral-responsibility/”>https://plato.stanford.edu/archives/win2016/entries/moral-responsibility/>.";
        let out = normalize_markdown(input);
        assert!(!out.contains("href="), "{out}");
        assert_eq!(out.matches("<https://").count(), 1, "{out}");
    }

    #[test]
    fn www_and_email_become_autolinks() {
        let out = normalize_markdown("see www.example.org and a@b.org");
        assert_eq!(out, "see <www.example.org> and <a@b.org>");
    }

    #[test]
    fn quote_blank_adjacent_to_list_is_idempotent() {
        // B3.1 9 件残差（sellars、ibn-gabirol 等）：`>` 空行紧邻列表时不得再插空行。
        for src in [
            "# T\n\n> a\n>\n> 1. b\n",
            "# T\n\n> a\n>\n>\n> 1. b\n",
            "# T\n\n> (God)\n>\n> 1. a\n>\n> (Earth)\n",
        ] {
            assert_eq!(
                normalize_markdown(src).trim_end(),
                src.trim_end(),
                "src={src:?}"
            );
        }
    }

    #[test]
    fn bare_url_stops_before_math() {
        // logic-ai 判例：裸链后紧贴 `$\rangle$.`，旧正则把公式吞进 `<…>`。
        let out = normalize_markdown("URL https://example.org/x$\\rangle$.");
        assert_eq!(out, "URL <https://example.org/x>$\\rangle$.");
    }

    #[test]
    fn undefined_reference_and_reversed_link_escaped() {
        let out = normalize_markdown("(墨子)[The Mozi] and [a][b]");
        assert_eq!(out, "(墨子)\\[The Mozi] and [a]\\[b]");
    }

    #[test]
    fn indented_table_delimiter_aligned() {
        let input = "   | A | B |\n   | --- | --- |\n   | 1 | 2 |";
        let out = normalize_markdown(input);
        assert_eq!(out, "   | A | B |\n   | - | - |\n   | 1 | 2 |");
    }

    #[test]
    fn defined_refs_and_footnotes_left_alone() {
        let out = normalize_markdown("[a][b] [^x][^y]\n\n[b]: https://example.org");
        assert!(out.contains("[a][b]"), "{out}");
        assert!(out.contains("[^x][^y]"), "{out}");
    }

    #[test]
    fn spaced_autolink_fixed() {
        let out = normalize_markdown("see < https://example.org/>.");
        assert_eq!(out, "see <https://example.org/>.");
    }

    #[test]
    fn soft_hyphen_counts_zero_width() {
        let input = "| Dimen\u{00AD}sions | A |\n| --- | --- |\n| 1 | 2 |";
        let out = normalize_markdown(input);
        assert_eq!(out, "| Dimen\u{00AD}sions | A |\n| ---------- | - |\n| 1 | 2 |");
    }
    #[test]
    fn blockquote_table_after_paragraph() {
        let input = "**The cumulative hierarchy**. There is a unique operation taking ordinals α to sets *V*_{α} such that\n\n> | *V*₀ | = | ∅ |\n> | --- | --- | --- |\n> | *V*_{α+1} | = | ℘*V*_{α} |\n> | *V*_{λ} | = | ∪_{β<λ} *V*_{β} for λ a limit ordinal |\n\n**The *ZFC* axioms**.";
        let out = normalize_markdown(input);
        assert!(out.contains("> | ---- | - | - |"), "{out}");
    }

    #[test]
    fn table_direct_after_paragraph() {
        let mut lines: Vec<String> = vec![
            "**The cumulative hierarchy**. There is a unique operation taking ordinals α to sets *V*_{α} such that"
                .into(),
            "".into(),
            "> | *V*₀ | = | ∅ |".into(),
            "> | --- | --- | --- |".into(),
            "> | *V*_{α+1} | = | ℘*V*_{α} |".into(),
        ];
        let fences = fence_flags(&lines);
        normalize_tables(&mut lines, &fences);
        assert_eq!(lines[3], "> | ---- | - | - |");
    }

    #[test]
    fn steps_keep_table_delimiter_until_tables() {
        let input = "**The cumulative hierarchy**. There is a unique operation taking ordinals α to sets *V*_{α} such that\n\n> | *V*₀ | = | ∅ |\n> | --- | --- | --- |\n> | *V*_{α+1} | = | ℘*V*_{α} |";
        let mut lines: Vec<String> = input.lines().map(ToString::to_string).collect();
        let fences = fence_flags(&lines);
        strip_trailing_spaces(&mut lines, &fences);
        assert_eq!(lines[3], "> | --- | --- | --- |");
        normalize_list_markers(&mut lines, &fences);
        assert_eq!(lines[3], "> | --- | --- | --- |");
        let fences = fence_flags(&lines);
        lines = normalize_headings(lines, &fences);
        assert_eq!(lines[3], "> | --- | --- | --- |");
        let fences = fence_flags(&lines);
        normalize_blockquote_blanks(&mut lines, &fences);
        assert_eq!(lines[3], "> | --- | --- | --- |");
        let fences = fence_flags(&lines);
        normalize_tables(&mut lines, &fences);
        assert_eq!(lines[3], "> | ---- | - | - |");
    }

    #[test]
    fn heading_levels_clamped() {
        assert_eq!(normalize_markdown("# T\n\n#### Sub"), "# T\n\n## Sub");
    }

    #[test]
    fn ordered_text_escaped() {
        assert_eq!(normalize_markdown("- 1. a"), "* 1\\. a");
    }

    #[test]
    fn fence_language_added() {
        assert_eq!(normalize_markdown("```\nx\n```"), "```text\nx\n```");
    }

    #[test]
    fn idempotent() {
        let input = "# T\ntext\n\n- a\n\n| A | B |\n| --- | --- |\n| x | y |\n";
        let once = normalize_markdown(input);
        assert_eq!(once, normalize_markdown(&once));
    }

    #[test]
    fn bare_url_in_brackets_untouched() {
        assert_eq!(
            normalize_markdown("note [available on line: www.example.org]"),
            "note [available on line: www.example.org]"
        );
        assert_eq!(normalize_markdown("see www.example.org"), "see <www.example.org>");
    }

    #[test]
    fn bare_url_in_link_label_untouched() {
        // 链接文字本身是裸 URL（`<a href=URL>URL</a>` 转换产物）不得再包 `<…>`。
        let link = "[https://example.org/x](https://example.org/x)";
        assert_eq!(normalize_markdown(link), link);
        assert_eq!(
            normalize_markdown("[http://a.example/f](https://web.archive.org/x)"),
            "[http://a.example/f](https://web.archive.org/x)"
        );
        assert_eq!(
            normalize_markdown("see https://example.org/x"),
            "see <https://example.org/x>"
        );
    }

    #[test]
    fn normalize_keeps_math_and_html_table_untouched() {
        // 数学内的 `[`、反引号、`@` 不得触发引用／引号／@ 转义。
        assert_eq!(normalize_markdown("$(a)[b]$"), "$(a)[b]$");
        assert_eq!(normalize_markdown("$$ (a+|b)[c] $$"), "$$ (a+|b)[c] $$");
        assert_eq!(normalize_markdown("$ R`y $"), "$ R`y $");
        assert_eq!(normalize_markdown("$w_@$"), "$w_@$");
        assert_eq!(normalize_markdown("$\\mathtt{@_a p}$"), "$\\mathtt{@_a p}$");
        // 原始 HTML 表格行（归一后单行）整行不改写。
        let html = "<table> <tr> <td>P(H)[<b>LR</b>(H, E) - 1]</td> <td>$w_@$</td> <td>\\\\(x\\\\)</td> </tr> </table>";
        assert_eq!(normalize_markdown(html), html);
    }

    #[test]
    fn url_label_in_footnote_line_untouched() {
        let line = "* Andrew, A., 2022, “Genotype/Phenotype”, URL = [https://plato.stanford.edu/archives/fall2026/entries/genotype-phenotype/](../g/genotype-phenotype.md).";
        assert_eq!(normalize_markdown(line), line);
    }

    #[test]
    fn footnote_definition_leading_math_keeps_brackets() {
        // 脚注定义首 token 为数学时，`REF_DEST_RE` 不得先截断数学跨度。
        let line = "[^note-21]: $\\textrm{Trans}(\\varphi )[u]$ is defined by induction.";
        assert_eq!(normalize_markdown(line), line);
        assert_eq!(normalize_markdown("[^x]: $a$ b"), "[^x]: $a$ b");
    }
}
