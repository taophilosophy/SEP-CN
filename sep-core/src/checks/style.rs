//! `sep check style`：体例检查（064 T082；宪法 VI / FR-015）。
//!
//! 逐行移植 `tools/check_style.py`。17 处 lookaround 按 T080 处置表保留原式，
//! 由 `fancy-regex` 执行；逐文件 rayon 并行、按输入序收集，issue 顺序与 Python 一致。

use crate::rule_registry::{REGISTRY_REL, RuleRegistry};
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use fancy_regex::Regex;
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const HAN: &str = r"\u4e00-\u9fff\u3400-\u4dbf";
const AFTER_PUNCT: &str = "，。、；：？！）】》”’…—（《,.!?)]}";

type CheckFileResult = Result<(Vec<Issue>, Vec<Issue>), String>;

static HTML_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"</?[a-zA-Z][^>]*>").unwrap());
static ASCIIART_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(?:xref|link):[^\s\[]*\[").unwrap());
static TEXT_FENCE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\s*```text\s*$").unwrap());
static CJK_GAP_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"(?<=[{HAN}])[A-Za-z0-9]|(?<=[A-Za-z0-9])[{HAN}]")).unwrap());
static EMPH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*\*[^*\n]+\*\*").unwrap());
static HEADING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{1,6})\s").unwrap());
static BIB_HEADING_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^#{1,6}\s*(?:参考文献|Bibliography|References（引用注释）)\s*$").unwrap());
static CJK_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"[{HAN}]")).unwrap());
static FN_DEF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\^[^\]]+\]:\s").unwrap());
static START_QUOTE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?<![\u4e00-\u9fff\w])['‘’](?=[^\W\d_])(?![\u4e00-\u9fff])").unwrap());
static CONNECTOR_URL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"https?://\S+").unwrap());
static CONNECTOR_MATH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\$.+?\$\$|\$[^$]+\$").unwrap());
static CONNECTOR_CITE_PRE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:\.\s*|第\s*)$").unwrap());
static CONNECTOR_CITE_POST_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:页码|页|行|卷|期|章|节|条)").unwrap());
static MATH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\$.+?\$\$|\$[^$]+\$").unwrap());
static MATH_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\$.+?\$\$|\$[^$\n]+?\$").unwrap());
static WORD_APOS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?<![\u4e00-\u9fff])[^\W\d_\u4e00-\u9fff]['‘’][^\W\d_\u4e00-\u9fff](?![\u4e00-\u9fff])").unwrap()
});
static POSSESSIVE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?<=[^\W\d_\u4e00-\u9fff])['‘’](?=\s+[^\W\d_\u4e00-\u9fff])").unwrap());
static FOOT_KEY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\^[^\]]*\]").unwrap());
static LINK_TARGET_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\]\([^)]*\)").unwrap());
static NOTATION_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[\!\[.*?\]\!\]|\\llbracket.*?\\rrbracket").unwrap());
static AYN_LEFT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?<=[^\W\d_\u4e00-\u9fff])[’'‘](?=[^\W\d_\u4e00-\u9fff])").unwrap());
static TAIL_APOS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?<=[^\W\d_\u4e00-\u9fff])[’'](?=\s*[0-9A-Za-z(（])").unwrap());
static QS_MASK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[\^[^\]]*\]|\]\([^)]*\)|\[[^\]\n]*\]\[[^\]\n]*\]").unwrap());
static QS_WORD_APOS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?<=[^\W\d_\u4e00-\u9fff])[’'](?=[^\W\d_\u4e00-\u9fff])").unwrap());
static QS_SPAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z0-9][‘“]|[’”][A-Za-z0-9]").unwrap());
static MULTIWORD_ITALIC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*[^*\n]+?\*").unwrap());
static SINGLEWORD_ITALIC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*([^* \x00]+)\*").unwrap());
static CJK_ITALIC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[一-鿿]").unwrap());

static CONNECTOR_PATTERNS: LazyLock<Vec<(Regex, &'static str, Option<&'static str>)>> = LazyLock::new(|| {
    vec![
        (
            Regex::new(r"\d[–―]\d{1,4}\s*年").unwrap(),
            "年代/年份区间连接号应为一字线「—」（U+2014）（GB/T 15834-2011 §4.13）",
            None,
        ),
        (
            Regex::new(r"\d[―]\d").unwrap(),
            "数字区间使用横杠（―，U+2015）：应改一字线「—」（U+2014）（GB/T 15834-2011 §4.13）",
            None,
        ),
        (
            Regex::new(r"\d[~]\d").unwrap(),
            "数值范围连接号应为浪纹线「～」（U+FF5E）或一字线「—」（GB/T 15834-2011 §4.13）",
            Some("punct.connector.tilde"),
        ),
        (
            Regex::new(r"\d{3,4}-\d{3,4}\s*年").unwrap(),
            "年代起止连接号应为一字线「—」（U+2014）；短横线仅限年月日简写如 2011-02-15（GB/T 15834-2011 §4.13/A.4.2）",
            Some("punct.connector.hyphen-range"),
        ),
        (
            Regex::new(r"(?<=[（(])\d{3,4}[–―-]\d{2,4}(?!\d)").unwrap(),
            "括注生卒年区间连接号应为一字线「—」（U+2014）（GB/T 15834-2011 §4.13）",
            None,
        ),
    ]
});

#[derive(Debug, Clone, Serialize)]
struct Issue {
    path: String,
    line: usize,
    rule: &'static str,
    detail: String,
    #[serde(skip)]
    registry_id: Option<&'static str>,
}

#[derive(Debug, Serialize)]
struct Report {
    files: usize,
    issues: Vec<Issue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    warnings: Option<Vec<Issue>>,
}

fn read_text(path: &Path) -> std::io::Result<String> {
    let bytes = fs::read(path)?;
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    Ok(String::from_utf8_lossy(bytes).to_string())
}

/// Python `str.splitlines()` 的切分面（\n、\r\n、\r、\v、\f、\x1c-\x1e、\x85、\u2028、\u2029）。
fn splitlines(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut iter = text.char_indices().peekable();
    while let Some((i, c)) = iter.next() {
        let break_len = match c {
            '\n' => 1,
            '\r' => {
                if matches!(iter.peek(), Some((_, '\n'))) {
                    iter.next();
                    2
                } else {
                    1
                }
            }
            '\u{000b}' | '\u{000c}' | '\u{001c}' | '\u{001d}' | '\u{001e}' | '\u{0085}' | '\u{2028}' | '\u{2029}' => {
                c.len_utf8()
            }
            _ => 0,
        };
        if break_len > 0 {
            out.push(&text[start..i]);
            start = i + break_len;
        }
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

fn mask_re(re: &Regex, text: &str, fill: char) -> String {
    let mut out = String::new();
    let mut last = 0;
    for m in re.find_iter(text).flatten() {
        out.push_str(&text[last..m.start()]);
        let n = text[m.start()..m.end()].chars().count();
        for _ in 0..n {
            out.push(fill);
        }
        last = m.end();
    }
    out.push_str(&text[last..]);
    out
}

fn replace_re(re: &Regex, text: &str, repl: &str) -> String {
    let mut out = String::new();
    let mut last = 0;
    for m in re.find_iter(text).flatten() {
        out.push_str(&text[last..m.start()]);
        out.push_str(repl);
        last = m.end();
    }
    out.push_str(&text[last..]);
    out
}

fn segments(line: &str) -> Vec<(bool, String)> {
    let parts: Vec<&str> = line.split('`').collect();
    let mut out = Vec::new();
    let mut text = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        if i % 2 == 0 {
            text.push(*p);
        } else {
            if !text.is_empty() {
                out.push((false, text.join("")));
                text.clear();
            }
            out.push((true, String::new()));
        }
    }
    if !text.is_empty() {
        out.push((false, text.join("")));
    }
    out
}

/// 等长遮蔽（`\x00` 填充），供脚注键/链接目标/指称括号使用。
fn mask_zero(re: &Regex, text: &str) -> String {
    mask_re(re, text, '\x00')
}

fn byte_to_char(text: &str, byte: usize) -> usize {
    text[..byte].chars().count()
}

/// CPython `repr(char)` 的选择规则（单引号内含 ' 时改用双引号）。
fn py_char_repr(c: char) -> String {
    match c {
        '\'' => "\"'\"".to_string(),
        '"' => "'\"'".to_string(),
        _ => format!("'{c}'"),
    }
}

/// 命中处前后各取 pad 个字符（避免按字节切在 CJK 中间）。
fn window(text: &str, start: usize, end: usize, pad: usize) -> String {
    let mut start = start.min(text.len());
    while start > 0 && !text.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = end.min(text.len());
    while end < text.len() && !text.is_char_boundary(end) {
        end += 1;
    }
    if start > end {
        start = end;
    }
    let pre: String = text[..start]
        .chars()
        .rev()
        .take(pad)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let post: String = text[end..].chars().take(pad).collect();
    format!("{pre}{}{post}", &text[start..end])
}

fn mask_start_quote(seg: &str) -> String {
    let mut chars: Vec<char> = seg.chars().collect();
    let matches: Vec<(usize, usize)> = START_QUOTE_RE
        .find_iter(seg)
        .flatten()
        .map(|m| (byte_to_char(seg, m.start()), byte_to_char(seg, m.end())))
        .collect();
    for (i, _) in matches {
        if chars.get(i) == Some(&'A') {
            continue;
        }
        if chars.get(i) == Some(&'\u{2018}')
            && let Some(close) = seg
                .chars()
                .enumerate()
                .skip(i + 1)
                .find(|(_, c)| *c == '\u{2019}')
                .map(|(k, _)| k)
            && chars.get(close) != Some(&'A')
        {
            chars[i] = 'A';
            chars[close] = 'A';
            continue;
        }
        chars[i] = 'A';
    }
    chars.into_iter().collect()
}

fn mask_notation_extra(seg: &str, left_ayn: bool) -> String {
    let mut s = mask_zero(&FOOT_KEY_RE, seg);
    s = mask_zero(&LINK_TARGET_RE, &s);
    s = mask_zero(&NOTATION_RE, &s);
    if left_ayn {
        s = mask_zero(&AYN_LEFT_RE, &s);
        s = mask_zero(&TAIL_APOS_RE, &s);
        return s;
    }
    let chars: Vec<char> = s.chars().collect();
    let mut out = chars.clone();
    let starts: Vec<usize> = TAIL_APOS_RE
        .find_iter(&s)
        .flatten()
        .map(|m| byte_to_char(&s, m.start()))
        .collect();
    for i in starts {
        let opens = chars[..i].iter().filter(|c| **c == '\u{2018}').count();
        let closes = chars[..i].iter().filter(|c| **c == '\u{2019}').count();
        if opens > closes {
            continue;
        }
        out[i] = '\x00';
    }
    out.into_iter().collect()
}

fn connector_line(path: &str, lineno: usize, line: &str, warnings: &mut Vec<Issue>) {
    for (is_code, seg) in segments(line) {
        if is_code || seg.is_empty() {
            continue;
        }
        let seg = replace_re(&CONNECTOR_URL_RE, &seg, "\x00");
        let seg = replace_re(&CONNECTOR_MATH_RE, &seg, "\x00");
        for (pat, msg, conn_registry_id) in CONNECTOR_PATTERNS.iter() {
            for m in pat.find_iter(&seg).flatten() {
                let left_raw = &seg[..m.start()];
                let left = {
                    static TRAIL_DIGITS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+\s*$").unwrap());
                    TRAIL_DIGITS.replace(left_raw, "").to_string()
                };
                let pre: String = left
                    .chars()
                    .rev()
                    .take(16)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                let post_raw: String = seg[m.end()..].chars().take(6).collect();
                static LEAD_DIGITS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+").unwrap());
                let post = LEAD_DIGITS.replace(&post_raw, "").to_string();
                if CONNECTOR_CITE_PRE_RE.is_match(&pre).unwrap_or(false)
                    || CONNECTOR_CITE_POST_RE.is_match(&post).unwrap_or(false)
                {
                    continue;
                }
                warnings.push(Issue {
                    path: path.to_string(),
                    line: lineno,
                    rule: "connector-form",
                    registry_id: *conn_registry_id,
                    detail: format!("{msg}: {}", window(&seg, m.start(), m.end(), 8)),
                });
            }
        }
    }
}

/// 单行检查（测试与独立调用用）：引号配对状态以本行起止，结束时不配对即报。
#[cfg(test)]
fn check_line(path: &str, lineno: usize, line: &str, issues: &mut Vec<Issue>) {
    let mut parity = [0i32; 2];
    check_line_tracked(path, lineno, line, issues, &mut parity);
    report_unbalanced(path, lineno, &mut parity, issues, line);
}

/// 跨行引号配对状态（089 SEP-041）：`[双引号, 单引号]` 深度跨行保持，不再逐行误报合法跨行引文。
fn report_unbalanced(path: &str, lineno: usize, parity: &mut [i32; 2], issues: &mut Vec<Issue>, sample: &str) {
    let pairs = [('\u{201c}', '\u{201d}'), ('\u{2018}', '\u{2019}')];
    for (idx, (lo, hi)) in pairs.into_iter().enumerate() {
        let depth = parity[idx];
        if depth != 0 {
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "curly-quotes",
                registry_id: Some("punct.quote.paired"),
                detail: format!(
                    "引号不成对（{lo}…{hi} 差 {depth}）: {}",
                    sample.trim().chars().take(40).collect::<String>()
                ),
            });
            parity[idx] = 0;
        }
    }
}

fn quote_char_registry_id(ch: char) -> Option<&'static str> {
    if ch == '\'' {
        Some("punct.quote.ascii-single")
    } else {
        Some("punct.quote.curly")
    }
}

fn check_line_tracked(path: &str, lineno: usize, line: &str, issues: &mut Vec<Issue>, parity: &mut [i32; 2]) {
    for (is_code, seg) in segments(line) {
        if is_code || seg.is_empty() {
            continue;
        }
        let stripped = replace_re(&WORD_APOS_RE, &seg, "AA");
        let stripped = replace_re(&POSSESSIVE_RE, &stripped, "A");
        let stripped = mask_start_quote(&stripped);
        let stripped = mask_notation_extra(&stripped, false);
        let stripped = mask_re(&MATH_RE, &stripped, '\x00');
        for ch in stripped.chars() {
            if "\"''｢｣＂＇「」『』".contains(ch) {
                issues.push(Issue {
                    path: path.to_string(),
                    line: lineno,
                    rule: "curly-quotes",
                    registry_id: quote_char_registry_id(ch),
                    detail: format!(
                        "非法引号字符 {}: {}",
                        py_char_repr(ch),
                        seg.trim().chars().take(40).collect::<String>()
                    ),
                });
            }
        }
        // quote-spacing
        let qs = mask_zero(&QS_MASK_RE, &seg);
        let qs = mask_zero(&QS_WORD_APOS_RE, &qs);
        let qs = mask_notation_extra(&qs, true);
        for m in QS_SPAN_RE.find_iter(&qs).flatten() {
            let matched = &qs[m.start()..m.end()];
            let second = matched.chars().nth(1).unwrap_or(' ');
            let close = qs[m.end()..].find('\u{2019}');
            let open = qs[..m.start()].rfind('\u{2018}');
            // 与 Python 的字符距离口径对齐
            let start_char = qs[..m.start()].chars().count();
            let span = if second == '\u{2018}' {
                close.is_some_and(|c| qs[m.end()..m.end() + c].chars().count() > 2)
            } else {
                // Python `rfind` 无命中返回 -1，`m.start() - (-1) > 2` 等价 start_char > 1。
                match open {
                    Some(o) => qs[o..m.start()].chars().count() > 2,
                    None => start_char > 1,
                }
            };
            if span {
                issues.push(Issue {
                    path: path.to_string(),
                    line: lineno,
                    rule: "quote-spacing",
                    registry_id: None,
                    detail: format!(
                        "引号与西文/数字之间缺半角空格: …{}…",
                        window(&qs, m.start(), m.end(), 8)
                    ),
                });
            }
        }
        for (idx, (lo, hi)) in [('\u{201c}', '\u{201d}'), ('\u{2018}', '\u{2019}')]
            .into_iter()
            .enumerate()
        {
            let depth = &mut parity[idx];
            for ch in stripped.chars() {
                if ch == lo {
                    *depth += 1;
                } else if ch == hi {
                    *depth -= 1;
                    if *depth < 0 {
                        issues.push(Issue {
                            path: path.to_string(),
                            line: lineno,
                            rule: "curly-quotes",
                            registry_id: Some("punct.quote.paired"),
                            detail: format!("右引号先于左引号: {}", seg.trim().chars().take(40).collect::<String>()),
                        });
                        *depth = 0;
                    }
                }
            }
        }
        // italic-cjk
        let bold_masked = mask_re(&EMPH_RE, &seg, '\x00');
        let math_masked = mask_re(&MATH_RE, &bold_masked, '\x00');
        let multi_masked = replace_if_space(&MULTIWORD_ITALIC_RE, &math_masked);
        for m in SINGLEWORD_ITALIC_RE.find_iter(&multi_masked).flatten() {
            let t2 = &multi_masked[m.start() + 1..m.end() - 1];
            if t2.starts_with('）') || t2.ends_with('（') {
                continue;
            }
            if CJK_ITALIC_RE.is_match(t2).unwrap_or(false) {
                issues.push(Issue {
                    path: path.to_string(),
                    line: lineno,
                    rule: "italic-cjk",
                    registry_id: None,
                    detail: format!(
                        "中文强调不应使用斜体，应改为加粗: *{}*",
                        t2.chars().take(30).collect::<String>()
                    ),
                });
            }
        }
        // bold-spacing
        let math_spans: Vec<(usize, usize)> = MATH_LINE_RE
            .find_iter(&seg)
            .flatten()
            .map(|m| (m.start(), m.end()))
            .collect();
        for m in EMPH_RE.find_iter(&seg).flatten() {
            let (start, end) = (m.start(), m.end());
            if math_spans
                .iter()
                .any(|(s, e)| (*s <= start && start < *e) || (*s < end && end - 1 < *e))
            {
                continue;
            }
            let before = if start > 0 {
                seg[..start].chars().next_back()
            } else {
                None
            };
            let after = seg[end..].chars().next();
            if let Some(b) = before
                && !" \t".contains(b)
                && !"（“‘【《—…，。、；：？！）】》”’".contains(b)
            {
                let s0 = seg[..start]
                    .chars()
                    .rev()
                    .take(8)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect::<String>();
                issues.push(Issue {
                    path: path.to_string(),
                    line: lineno,
                    rule: "bold-spacing",
                    registry_id: None,
                    detail: format!(
                        "** 前缺空格: …{}",
                        format!("{s0}{}", &seg[start..end]).chars().take(30).collect::<String>()
                    ),
                });
            }
            if let Some(a) = after
                && !" \t".contains(a)
                && !AFTER_PUNCT.contains(a)
            {
                let tail: String = seg[start..].chars().take(seg[start..end].chars().count() + 8).collect();
                let last30: String = tail
                    .chars()
                    .rev()
                    .take(30)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                issues.push(Issue {
                    path: path.to_string(),
                    line: lineno,
                    rule: "bold-spacing",
                    registry_id: None,
                    detail: format!("** 后缺空格: {last30}…"),
                });
            }
        }
        // cjk-spacing
        for m in CJK_GAP_RE.find_iter(&seg).flatten() {
            let start_char = byte_to_char(&seg, m.start());
            let end_char = byte_to_char(&seg, m.end());
            let from = start_char.saturating_sub(6);
            let to = (end_char + 6).min(seg.chars().count());
            let snippet: String = seg.chars().skip(from).take(to - from).collect();
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "cjk-spacing",
                registry_id: Some("space.cjk-latin"),
                detail: format!("中西文之间缺空格: …{snippet}…"),
            });
        }
        // no-html / no-asciiart
        for m in HTML_RE.find_iter(&seg).flatten() {
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "no-html",
                registry_id: None,
                detail: seg[m.start()..m.end()].chars().take(40).collect(),
            });
        }
        for m in ASCIIART_RE.find_iter(&seg).flatten() {
            issues.push(Issue {
                path: path.to_string(),
                line: lineno,
                rule: "no-asciiart",
                registry_id: None,
                detail: seg[m.start()..m.end()].chars().take(40).collect(),
            });
        }
    }
    if TEXT_FENCE_RE.is_match(line).unwrap_or(false) {
        issues.push(Issue {
            path: path.to_string(),
            line: lineno,
            rule: "no-text-fence",
            registry_id: None,
            detail: "禁止 text 语言标注".to_string(),
        });
    }
}

fn replace_if_space(re: &Regex, text: &str) -> String {
    let mut out = String::new();
    let mut last = 0;
    for m in re.find_iter(text).flatten() {
        out.push_str(&text[last..m.start()]);
        let matched = &text[m.start()..m.end()];
        if matched.contains(' ') {
            for _ in 0..matched.chars().count() {
                out.push('\x00');
            }
        } else {
            out.push_str(matched);
        }
        last = m.end();
    }
    out.push_str(&text[last..]);
    out
}

fn check_file(path: &str, root: &Path, connector: bool) -> Result<(Vec<Issue>, Vec<Issue>), String> {
    let mut issues = Vec::new();
    let mut warnings = Vec::new();
    let text = read_text(&root.join(path)).map_err(|e| format!("读取 {path} 失败：{e}"))?;
    let mut fence_open = false;
    let mut in_bib = false;
    let mut bib_lvl = 0usize;
    let mut parity = [0i32; 2];
    let mut last_line = String::new();
    let mut last_lineno = 0usize;
    for (i, line) in splitlines(&text).into_iter().enumerate() {
        let lineno = i + 1;
        if line.trim_start().starts_with("```") {
            fence_open = !fence_open;
            if !fence_open {
                continue;
            }
            if TEXT_FENCE_RE.is_match(line).unwrap_or(false) {
                issues.push(Issue {
                    path: path.to_string(),
                    line: lineno,
                    rule: "no-text-fence",
                    registry_id: None,
                    detail: "禁止 text 语言标注".to_string(),
                });
            }
            continue;
        }
        if let Some(c) = HEADING_RE.captures(line).ok().flatten() {
            let lvl = c.get(1).map(|m| m.as_str().len()).unwrap_or(0);
            if BIB_HEADING_RE.is_match(line).unwrap_or(false) {
                in_bib = true;
                bib_lvl = lvl;
            } else if !(in_bib && lvl > bib_lvl) {
                in_bib = false;
            }
        }
        if fence_open {
            continue;
        }
        if line.trim_start().starts_with("![") {
            continue;
        }
        if in_bib && !CJK_LINE_RE.is_match(line).unwrap_or(false) {
            continue;
        }
        if FN_DEF_RE.is_match(line).unwrap_or(false) {
            continue;
        }
        if connector && !in_bib {
            connector_line(path, lineno, line, &mut warnings);
        }
        check_line_tracked(path, lineno, line, &mut issues, &mut parity);
        last_line = line.to_string();
        last_lineno = lineno;
    }
    report_unbalanced(path, last_lineno, &mut parity, &mut issues, &last_line);
    Ok((issues, warnings))
}

fn collect_md(path: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if path.is_dir() {
        let rd = fs::read_dir(path).map_err(|e| format!("读取目录 {} 失败：{e}", path.display()))?;
        let mut entries: Vec<PathBuf> = Vec::new();
        for entry in rd {
            let entry = entry.map_err(|e| format!("读取目录项 {} 失败：{e}", path.display()))?;
            entries.push(entry.path());
        }
        entries.sort();
        for p in entries {
            if p.is_dir() {
                collect_md(&p, out)?;
            } else if p.extension().is_some_and(|e| e == "md") {
                out.push(p);
            }
        }
    } else if path.exists() {
        out.push(path.to_path_buf());
    }
    Ok(())
}

fn issue_to_json(it: &Issue) -> serde_json::Value {
    let mut v = serde_json::to_value(it).unwrap_or_else(|_| json!({}));
    if let Some(id) = it.registry_id {
        v["registry_rule"] = json!(id);
    }
    v
}

pub fn run(root: &Path, paths: &[String], connector: bool) -> Envelope {
    if paths.is_empty() {
        return Envelope::new("check.style", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "用法: sep check style <路径>...")]);
    }
    let mut files: Vec<String> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    let mut collect_errors: Vec<String> = Vec::new();
    for raw in paths {
        let p = if Path::new(raw).is_absolute() {
            PathBuf::from(raw)
        } else {
            root.join(raw)
        };
        if !p.exists() {
            missing.push(raw.clone());
            continue;
        }
        let before = files.len();
        let mut collected = Vec::new();
        if let Err(e) = collect_md(&p, &mut collected) {
            collect_errors.push(e);
            continue;
        }
        for f in collected {
            let rel = f
                .strip_prefix(root)
                .map(|x| x.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| f.to_string_lossy().replace('\\', "/"));
            files.push(rel);
        }
        if files.len() == before && p.is_file() {
            files.push(raw.replace('\\', "/"));
        }
    }
    if !missing.is_empty() || !collect_errors.is_empty() {
        let mut errors: Vec<Diagnostic> = missing
            .iter()
            .map(|p| Diagnostic::error("E_INPUT_MISSING", format!("找不到文件：{p}")))
            .collect();
        errors.extend(collect_errors.into_iter().map(|e| Diagnostic::error("E_READ", e)));
        return Envelope::new("check.style", EXIT_INPUT_MISSING).with_errors(errors);
    }
    check_paths(root, files, connector)
}

/// `--all`（门禁模式，089 SEP-012／ADR-0161）：作用域与 `pairs --all` 同为
/// `zh/<单字符字母或数字>/**` 词条集合（复用 `pairs::collect_all` 的 IO fail-closed 收集），
/// 自动排除生成物（PROGRESS／术语表）与说明／日志非词条目录。空集拒绝假绿。
pub fn run_all(root: &Path) -> Envelope {
    let files = match crate::checks::pairs::collect_all(root) {
        Ok(f) => f,
        Err(e) => {
            return Envelope::new("check.style", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_READ", e)]);
        }
    };
    if files.is_empty() {
        return Envelope::new("check.style", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_DATA_EMPTY", "zh 词条集合为空，拒绝空集判绿")]);
    }
    check_paths(root, files, false)
}

fn check_paths(root: &Path, files: Vec<String>, connector: bool) -> Envelope {
    let results: Vec<CheckFileResult> = files.par_iter().map(|f| check_file(f, root, connector)).collect();
    let mut issues = Vec::new();
    let mut warnings = Vec::new();
    let mut read_errors = Vec::new();
    for result in &results {
        match result {
            Ok((file_issues, file_warnings)) => {
                issues.extend(file_issues.clone());
                warnings.extend(file_warnings.clone());
            }
            Err(e) => read_errors.push(e.clone()),
        }
    }
    if !read_errors.is_empty() {
        // ADR-0149：E_READ（IO 读取失败）属数据／环境错误，归 EXIT_DATA_ERROR(3) 而非输入缺失 2。
        return Envelope::new("check.style", EXIT_DATA_ERROR).with_errors(
            read_errors
                .into_iter()
                .map(|e| Diagnostic::error("E_READ", e))
                .collect(),
        );
    }
    let nfiles = files.len();
    let exit = if issues.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    let issue_values: Vec<serde_json::Value> = issues.iter().map(issue_to_json).collect();
    let warning_values: Vec<serde_json::Value> = warnings.iter().map(issue_to_json).collect();
    let registry_found = RuleRegistry::load(root, None).is_ok();
    let report = Report {
        files: nfiles,
        issues: issues.clone(),
        warnings: connector.then_some(warnings),
    };
    let mut report_val = serde_json::to_value(&report).unwrap_or(json!({}));
    report_val["issues"] = serde_json::Value::Array(issue_values);
    if connector {
        report_val["warnings"] = serde_json::Value::Array(warning_values);
    }
    report_val["registry"] = json!({
        "path": REGISTRY_REL,
        "found": registry_found,
    });
    let mut envelope = Envelope::new("check.style", exit).with_data(report_val);
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_STYLE",
            format!("{} 处体例问题", issues.len()),
        )]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitlines_matches_python() {
        assert_eq!(splitlines("a\r\nb\rc\nd"), vec!["a", "b", "c", "d"]);
        assert_eq!(splitlines("a\u{2028}b"), vec!["a", "b"]);
    }

    #[test]
    fn straight_quote_is_flagged() {
        let mut issues = Vec::new();
        check_line("x", 1, "这是\"直引号\"。", &mut issues);
        assert!(issues.iter().any(|i| i.rule == "curly-quotes"));
    }

    // 073-A3.1：对齐 `test_check_style.py` 的规则级正反例。

    #[test]
    fn clean_chinese_has_no_issues() {
        let mut issues = Vec::new();
        check_line("x", 1, "现代汉语学术书面语，术语按登记表落地。", &mut issues);
        assert!(issues.is_empty(), "{issues:?}");
    }

    #[test]
    fn bold_inner_spaces_flagged() {
        // 判据是“汉字紧贴 **”（`bold-spacing`），与 Python `test_bold_spacing` 同输入。
        let mut issues = Vec::new();
        check_line("x", 1, "汉字**加粗**紧贴。", &mut issues);
        assert!(issues.iter().any(|i| i.rule == "bold-spacing"), "{issues:?}");
    }

    #[test]
    fn html_residue_flagged() {
        let mut issues = Vec::new();
        check_line("x", 1, "文本<b>粗</b>。", &mut issues);
        assert!(issues.iter().any(|i| i.rule == "no-html"), "{issues:?}");
    }

    #[test]
    fn text_fence_flagged() {
        let mut issues = Vec::new();
        check_line("x", 1, "```text", &mut issues);
        assert!(issues.iter().any(|i| i.rule == "no-text-fence"), "{issues:?}");
    }

    #[test]
    fn apostrophe_in_word_allowed() {
        let mut issues = Vec::new();
        check_line("x", 1, "don't 与 O’Connor。", &mut issues);
        assert!(!issues.iter().any(|i| i.rule == "curly-quotes"), "{issues:?}");
    }

    /// 073-A3.1：对齐 `test_check_style.py` 的文件级正反例。
    fn file_issues(tag: &str, text: &str) -> Vec<&'static str> {
        let root = std::env::temp_dir().join(format!("sep-style-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("t.md"), text).unwrap();
        let (issues, _warnings) = check_file("t.md", &root, false).expect("check_file 应可读");
        let _ = std::fs::remove_dir_all(&root);
        issues.into_iter().map(|i| i.rule).collect()
    }

    #[test]
    fn fixture_clean_chinese() {
        let rules = file_issues("clean", "# 标题\n\n这是“引号”和 **加粗** 以及 SEP 词条的空格。\n");
        assert!(rules.is_empty(), "{rules:?}");
    }

    #[test]
    fn crlf_bold_at_eol_not_flagged() {
        let rules = file_issues(
            "crlf",
            "## T\n\n**首次发表于 2004 年 8 月 3 日。**\r\n\r\n正文一段。\r\n",
        );
        assert!(rules.is_empty(), "{rules:?}");
    }

    #[test]
    fn bold_after_closing_quote_allowed() {
        let rules = file_issues("bold-quote", "他说“……为真”**之前** 就已出现。\n");
        assert!(rules.is_empty(), "{rules:?}");
    }

    #[test]
    fn uncurly_pair_flagged() {
        assert!(file_issues("uncurly", "他说“你好。\n").contains(&"curly-quotes"));
    }

    #[test]
    fn cjk_spacing_flagged() {
        assert!(file_issues("cjk", "使用SEP词条。\n").contains(&"cjk-spacing"));
    }

    #[test]
    fn asciiart_flagged() {
        assert!(file_issues("asciiart", "见 xref:other[链接]。\n").contains(&"no-asciiart"));
    }

    #[test]
    fn code_block_and_inline_code_exempt() {
        let rules = file_issues(
            "code",
            "```sh\nls -l \"路径\"\n```\n\n正文引用 `ls -l \"x\"` 保持原样。\n",
        );
        assert!(rules.is_empty(), "{rules:?}");
    }

    #[test]
    fn footnote_key_apostrophe_not_quote() {
        assert!(file_issues("fnkey", "见 Zhmud 1989[^zhmud’-1989]。\n").is_empty());
    }

    #[test]
    fn transliteration_apostrophe_before_digit() {
        assert!(file_issues("translit-digit", "校勘本见 Zakariyya’ 1962 年版。\n").is_empty());
    }

    #[test]
    fn transliteration_apostrophe_in_h1() {
        assert!(file_issues("translit-h1", "# 精诚兄弟社 Ikhwān al-Safā’ (Carmela Baffioni)\n").is_empty());
    }

    #[test]
    fn ayn_inside_latin_not_quote_spacing() {
        assert!(file_issues("ayn", "即（*me-ha-he‘der*）之义。\n").is_empty());
    }

    #[test]
    fn denotation_brackets_are_notation() {
        assert!(file_issues("denotation", "条目 $P(i_2 \\mid [\\![$‘two’$]\\!]) = ⅓$ 高于备选。\n").is_empty());
    }

    #[test]
    fn quoted_latin_word_pair_not_split() {
        assert!(file_issues("latin-pair", "因此，‘ate’（吃）和 ‘left’（离开）都算。\n").is_empty());
    }

    #[test]
    fn real_unpaired_quote_still_flagged() {
        assert!(file_issues("unpaired", "观点：有一种‘义务’……去做事情”。").contains(&"curly-quotes"));
    }

    #[test]
    fn multiline_quote_pair_is_not_flagged() {
        // 089 SEP-041：合法跨行引文不应逐行误报。
        let rules = file_issues(
            "multiline-quote",
            "他说“第一行没有闭合\n第二行仍然在里面”。正文继续。\n",
        );
        assert!(rules.is_empty(), "{rules:?}");
    }

    #[test]
    fn multiline_unclosed_quote_is_flagged_at_file_end() {
        let rules = file_issues("multiline-unclosed", "他说“第一行\n第二行仍然没有闭合。\n");
        assert!(rules.contains(&"curly-quotes"), "{rules:?}");
    }

    /// B-49：显式路径不存在必须输入缺失，不得空集判净。
    #[test]
    fn missing_explicit_path_is_input_missing() {
        let env = run(Path::new("."), &["definitely/not/here.md".to_string()], false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{env:?}");
        assert!(
            env.errors.iter().any(|e| e.code == "E_INPUT_MISSING"),
            "{:?}",
            env.errors
        );
    }

    #[test]
    fn run_all_scans_letter_dirs_only_and_flags_style_issues() {
        let root = std::env::temp_dir().join(format!("sep-style-all-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("zh/a")).unwrap();
        std::fs::create_dir_all(root.join("zh/guan-yu")).unwrap();
        std::fs::write(root.join("zh/SUMMARY.md"), "中文“未配对\n").unwrap();
        std::fs::write(root.join("zh/PROGRESS.md"), "生成物“未配对\n").unwrap();
        std::fs::write(root.join("zh/guan-yu/about.md"), "说明页“未配对\n").unwrap();
        std::fs::write(root.join("zh/a/clean.md"), "# 干净词条\n\n正文使用 SEP 术语。\n").unwrap();

        let clean = run_all(&root);
        assert_eq!(
            clean.exit_code, EXIT_OK,
            "非词条目录与生成物不应纳入 style --all：{:?}",
            clean.errors
        );
        assert_eq!(clean.data["files"], 1);

        std::fs::write(root.join("zh/a/bad.md"), "正文有未闭合“引号\n").unwrap();
        let bad = run_all(&root);
        assert_eq!(bad.exit_code, EXIT_VIOLATION, "{bad:?}");
        assert_eq!(bad.data["files"], 2);
        assert!(bad.errors.iter().any(|e| e.code == "E_STYLE"));

        // 空词条集合拒绝空集假绿（数据错误 3）
        let empty = std::env::temp_dir().join(format!("sep-style-empty-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(&empty).unwrap();
        let none = run_all(&empty);
        assert_eq!(none.exit_code, EXIT_DATA_ERROR);
        assert!(!none.errors.is_empty());

        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&empty);
    }

    /// B-49：显式存在的空目录仍是合法空集合，按既有契约退出 0。
    #[test]
    fn existing_empty_directory_is_ok() {
        let root = std::env::temp_dir().join(format!("sep-style-empty-dir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let env = run(&root, &[".".to_string()], false);
        assert_eq!(env.exit_code, EXIT_OK, "{env:?}");
        assert_eq!(env.data["files"], 0);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// B-50：文件存在但读取失败（用目录占位触发 I/O 错误）必须显式报错，不得判净。
    #[test]
    fn unreadable_file_is_error_not_clean() {
        let root = std::env::temp_dir().join(format!("sep-style-unreadable-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("not-a-file.md")).unwrap();
        let err = check_file("not-a-file.md", &root, false).expect_err("读取目录应失败");
        assert!(err.contains("读取"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// N5：quote-spacing 的窗口必须按遮蔽串取字节，且不能切在中文引号中间。
    #[test]
    fn window_handles_char_boundaries_and_quote_spacing_uses_masked_text() {
        let s = "右“引号”与x相邻";
        assert!(window(s, 0, s.len(), 8).contains('引'));
        let mut issues = Vec::new();
        let mut parity = [0i32; 2];
        check_line_tracked(
            "zh/x/demo.md",
            1,
            "前置中文“引号”紧贴x以及后文。",
            &mut issues,
            &mut parity,
        );
        report_unbalanced("zh/x/demo.md", 1, &mut parity, &mut issues, "末行");
    }
    #[test]
    fn registry_crosswalk_targets_exist_in_repo_registry() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        let registry = RuleRegistry::load(&root, None).expect("读取仓库规则登记册失败");
        let mut collected = Vec::new();
        for sample in [
            "他说\"直引号\"。",
            "他说‘左单引号。",
            "他说“你好。”未闭合。",
            "右引号”先到。",
            "汉字English 混排",
            "汉字**加粗**紧贴",
            "*中文斜体*",
            "<b>标签</b>",
            "xref:foo[链接]",
            "```text",
        ] {
            let mut issues = Vec::new();
            check_line("t.md", 1, sample, &mut issues);
            for it in &issues {
                if let Some(id) = it.registry_id {
                    collected.push(id);
                }
            }
        }
        let mut warns = Vec::new();
        connector_line("t.md", 1, "范围 12~34 与 1920-1930 年。", &mut warns);
        for it in &warns {
            if let Some(id) = it.registry_id {
                collected.push(id);
            }
        }
        assert!(!collected.is_empty(), "应采集到已映射 registry_id");
        for id in collected {
            assert!(registry.find(id).is_some(), "跨表目标不在登记册：{id}");
        }
        // 明确保留不映射的本地规则：quote-spacing（SEP-CN 偏离①）与 no-text-fence（与 W_FENCE_LANG 方向相反）
        let mut q_issues = Vec::new();
        check_line("t.md", 1, "他说“abc” test 混在一起。", &mut q_issues);
        assert!(
            q_issues
                .iter()
                .all(|i| i.rule != "quote-spacing" || i.registry_id.is_none())
        );
    }

    #[test]
    fn run_adds_registry_rule_without_changing_counts_or_exit() {
        let dir = std::env::temp_dir().join(format!("sep-style-reg-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("rules/reference/translation-methodology/assets/rules")).unwrap();
        fs::write(
            dir.join("rules/reference/translation-methodology/assets/rules/rule-registry.json"),
            r#"{"rules":[{"id":"space.cjk-latin"},{"id":"punct.quote.curly"}]}"#,
        )
        .unwrap();
        fs::write(dir.join("a.md"), "# 标题\n\n汉字English 和\"直引号\"，以及正常中文。\n").unwrap();
        let paths = vec!["a.md".to_string()];
        let base = check_file("a.md", &dir, false).expect("check_file 成功").0;
        let env = run(&dir, &paths, false);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let arr = env.data["issues"].as_array().expect("issues 数组");
        assert_eq!(arr.len(), base.len(), "issue 数量不变");
        assert_eq!(env.data["registry"]["found"], json!(true));
        let cjk = arr
            .iter()
            .find(|v| v["rule"] == json!("cjk-spacing"))
            .expect("有 cjk-spacing");
        assert_eq!(cjk["registry_rule"], json!("space.cjk-latin"));
        // 逐字段核对本地字段未变
        for (v, b) in arr.iter().zip(base.iter()) {
            assert_eq!(v["path"], json!(b.path));
            assert_eq!(v["line"], json!(b.line));
            assert_eq!(v["rule"], json!(b.rule));
            assert_eq!(v["detail"], json!(b.detail));
        }
        // 缺登记册时 found=false，行为仍不变
        let dir2 = std::env::temp_dir().join(format!("sep-style-noreg-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir2);
        fs::create_dir_all(&dir2).unwrap();
        fs::write(dir2.join("a.md"), "# 标题\n\n汉字English 混排。\n").unwrap();
        let env2 = run(&dir2, &["a.md".to_string()], false);
        assert_eq!(env2.data["registry"]["found"], json!(false));
        assert_eq!(env2.exit_code, EXIT_VIOLATION);
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&dir2);
    }
}
