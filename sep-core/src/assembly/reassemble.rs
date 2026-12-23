//! B3.1 逆向装配器 R（`specs/053-en-template-audit/bin/reassemble.py` 移植）。
//!
//! 收缩对 C∘R=id_md：R 只做 md→HTML 的右逆，求值交 `crate::yuanwen` 生产函数。
//! 与 Python 版逐字节对齐；歧义处按正文账（article-ledger）定位。
//!
//! 模块级可变状态在 Python 里是全局量，这里收进 [`Reassembler`]；入口
//! [`reassemble_article`] 每次新建实例，等价于 Python 的入口重置。

use crate::assembly::ledger::table_spans;
use crate::assembly::strutil::py_isspace;
use crate::yuanwen;
use regex::Regex;
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

static MD_HEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{1,6})\s+(.*?)\s*$").unwrap());
static MD_DEF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)^\[\^([^\]\s]+)\]:(.*)$").unwrap());
static MD_LIST_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\s*)([-*+]|\d+[.])(?:\s+(.*))?$").unwrap());
static OL_ITEM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d+)\.(?:\s+(.*))?$").unwrap());
static UL_ITEM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[-*+](?:\s+(.*))?$").unwrap());
static PUBINFO_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*\*First published[^*]*\*\*").unwrap());
static HEAD_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*#{1,6}\s").unwrap());
static AUTHOR_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\*[^*]+\*$").unwrap());
static CAPTION_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\*[^*\n]").unwrap());
static MK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?:>\s*)*\d+[.)] ").unwrap());
static MD_TEXT_LINK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[((?:[^\[\]]|\[[^\[\]]*\])*)\]\((?:[^()\s]|\([^()]*\))*\)").unwrap());
static LINK_SUB_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[((?:[^\[\]]|\[[^\[\]]*\])*)\]\(((?:[^()\s]|\([^()]*\))*)\)").unwrap());
static IMG_ASSETS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A\.\./assets/[A-Za-z0-9-]+/([A-Za-z0-9._%+-]+)\z").unwrap());
static NOTE_MD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\Anotes\.html#note-(.+)\z").unwrap());
static SLUG_MD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A([A-Za-z0-9_-]+)\.([A-Za-z0-9_-]+)\.md\z").unwrap());
static BARE_HTML_FRAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\A[A-Za-z0-9._-]+\.html#.+\z").unwrap());
static MD_URL_MD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\A[a-z0-9_-]+(\.[A-Za-z0-9_-]+)*\.md\z").unwrap());
static MD_URL_HTML_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\A[A-Za-z0-9._-]+\.html(#.+)?\z").unwrap());
static GREEK_WORD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\A[A-Za-z\u{0370}-\u{03FF}]+\z").unwrap());
static ITAL_SENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x15(\d+)\x15").unwrap());
static CAPTION_MD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\A\*(.+)\*\z").unwrap());
static STRIP_SUP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\A<sup>\s*\[(.*)\]\s*</sup>\z").unwrap());
static STAR3_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*\*\*([^*\n]+)\*\*\*").unwrap());
static STAR2_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*\*([^*\n]+)\*\*").unwrap());
static STAR1_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*([^*\n]+)\*").unwrap());
static NEST_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^>(?:\s|$)").unwrap());
static STRIP_IMG_SRC_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)(<img\b[^>]*\ssrc=")\.\./assets/[a-z0-9-]+/"#).unwrap());
static MATH_GREEK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\([A-Za-z]+)|[\u{0370}-\u{03FF}]").unwrap());
static CITE_ANY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\^[^\]]*\]").unwrap());
static VIS_NUM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\d+\]").unwrap());
static DOLLAR_SPAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$[^$]*\$").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static RAW_SPAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->|<[^<>\n]*>").unwrap());
static AUTOLINK_URI_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[A-Za-z][A-Za-z0-9+.-]{1,31}:[^\s<>]*\z").unwrap());
static AUTOLINK_WWW_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\Awww\.[^\s<>]+\z").unwrap());
static AUTOLINK_EMAIL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[A-Za-z0-9.!#$%&'*+/=?^_`{|}~-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)+\z").unwrap());
static RAW_HTML_TAG_RE: LazyLock<Regex> = LazyLock::new(|| {
    // 按 CommonMark 行内 HTML 标签文法：属性名须以 [A-Za-z_:] 开头、只能含
    // [A-Za-z0-9_.:-]，属性值须合法引号/无空白；不能用宽松的 `\s[^<>]*`，
    // 否则 `<this very thought won’t make me famous>`、`<an organ’s>` 这类
    // 含弯引号的字面文本会被误当标签吞掉（action／aristotle-psychology 判例）。
    Regex::new(
        r#"(?is)\A(?:[a-z][a-z0-9-]*(?:\s+[a-z_:][a-z0-9_.:-]*(?:\s*=\s*(?:[^"'=<>`\x00-\x20]+|'[^']*'|"[^"]*"))?)*\s*/?|/[a-z][a-z0-9-]*\s*)\z"#,
    )
    .unwrap()
});

fn html_escape_text(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// 行内原始 HTML（`<sub>`／`<em>`／`<br />`…）、HTML 注释与 CommonMark 自动链接
/// （`<https://…>`、`<www.…>`、`<a@b>`）先占位，转义后再原样还原。
///
/// en 归一后正文含大量原始行内 HTML 与自动链接；旧实现把全部 `<` 实体化，导致
/// B3.2 文字层多出 `<sub>`／`<https://…>` 字面。被反斜杠转义的 `\<`（奇数个 `\`）
/// 不是 HTML，保持原样交给后续转义。
/// 原始 HTML `<sup>`／`<sub>` 内文本：把会触发 C 侧 Unicode 上/下标折叠的字面字符
/// （SUP_MAP／SUB_MAP 的非 ASCII 键，如 π、α、γ）实体化为数字字符引用。原 HTML 里
/// 这些字符本以 `&pi;` 等实体存在，C 的 balanced_subsup 在实体解码前判定映射，故
/// 保留为 `<sup>π</sup>`；R 若直接输出字面字符，C 会折成 `ᵠ`（判例
/// sign-language-semantics、continuum-hypothesis、independence-large-cardinals）。
fn push_raw_text(out: &mut String, text: &str, map: Option<&HashMap<char, char>>, store: &mut Vec<String>) {
    let Some(map) = map else {
        out.push_str(text);
        return;
    };
    for c in text.chars() {
        if map.contains_key(&c) {
            out.push('\x1f');
            out.push_str(&store.len().to_string());
            out.push('\x1f');
            store.push(format!("&#{};", c as u32));
        } else {
            out.push(c);
        }
    }
}

fn stash_raw_html(s: &str, store: &mut Vec<String>) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last = 0usize;
    let bytes = s.as_bytes();
    let mut sup_depth = 0i32;
    let mut sub_depth = 0i32;
    for m in RAW_SPAN_RE.find_iter(s) {
        let start = m.start();
        let end = m.end();
        if start < last {
            continue;
        }
        let mut bs = 0usize;
        let mut k = start;
        while k > 0 && bytes[k - 1] == b'\\' {
            bs += 1;
            k -= 1;
        }
        if bs % 2 == 1 {
            continue;
        }
        let span = m.as_str();
        let mut replacement: Option<String> = None;
        let mut tag: Option<(char, i32)> = None;
        if span.starts_with("<!--") {
            replacement = Some(span.to_string());
        } else if let Some(inner) = span.strip_prefix('<').and_then(|x| x.strip_suffix('>')) {
            if (AUTOLINK_URI_RE.is_match(inner) || AUTOLINK_WWW_RE.is_match(inner) || AUTOLINK_EMAIL_RE.is_match(inner))
                && !inner.contains("](")
            {
                // CommonMark 自动链接（`<https://…>`／`<www.…>`／`<a@b>`）是 C 的
                // `normalize_bare_urls` 从纯文本 URL 包出的 md 形态；H0 中原文是文字
                // URL（无 `<a>`）。R 逆向必须还原为纯文字 URL 再交后续实体化，C 重放
                // 时再包回 `<…>`；若输出 `<a href>`，C 会转成 `[url](url)`，B3.1 破。
                // 含 `](` 的是 md 链接文字里的残尖括号（genotype-phenotype 判例），
                // 非自动链接，留给后续转义交给 LINK 规则处理。
                replacement = Some(html_escape_text(inner));
            } else if RAW_HTML_TAG_RE.is_match(inner) {
                replacement = Some(span.to_string());
                let t = inner.trim();
                let closing = t.starts_with('/');
                let body = t.trim_start_matches('/').trim_start();
                let name: String = body
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                    .collect();
                if !t.ends_with('/') {
                    if name.eq_ignore_ascii_case("sup") {
                        tag = Some(('p', if closing { -1 } else { 1 }));
                    } else if name.eq_ignore_ascii_case("sub") {
                        tag = Some(('b', if closing { -1 } else { 1 }));
                    }
                }
            }
        }
        if let Some(rep) = replacement {
            let map = if sub_depth > 0 {
                Some(crate::yuanwen::inline::sub_map())
            } else if sup_depth > 0 {
                Some(crate::yuanwen::inline::sup_map())
            } else {
                None
            };
            push_raw_text(&mut out, &s[last..start], map, store);
            out.push('\x1f');
            out.push_str(&store.len().to_string());
            out.push('\x1f');
            store.push(rep);
            if let Some((kind, delta)) = tag {
                if kind == 'p' {
                    sup_depth = (sup_depth + delta).max(0);
                } else {
                    sub_depth = (sub_depth + delta).max(0);
                }
            }
            last = end;
        }
    }
    let map = if sub_depth > 0 {
        Some(crate::yuanwen::inline::sub_map())
    } else if sup_depth > 0 {
        Some(crate::yuanwen::inline::sup_map())
    } else {
        None
    };
    push_raw_text(&mut out, &s[last..], map, store);
    out
}

fn collapse_body(body: &str, table: &crate::yuanwen::macros::MacroTable, uses: &[String], idx: &mut usize) -> String {
    if uses.is_empty() {
        crate::yuanwen::macros::collapse(body, table)
    } else {
        crate::yuanwen::macros::collapse_with_uses(body, table, uses, idx)
    }
}

/// 对数学定界符（`$…$`／`$$…$$`／`\(…\)`／`\[…\]`）内的宏做收拢。
///
/// en 归一后数学体里的 local.js 宏已展开，而冻结 html 保留宏名（`\XOR`、`\bfrac{1}{2}`）；
/// R 必须收拢才能与 H0 文字层相等。必须在实体化之前调用——`\mathbin{\&}` 的 `&` 一旦
/// 变成 `&amp;` 就与宏模板失配（action 判例）。`uses` 非空时按 html 侧使用序收拢。
fn collapse_math_spans(
    s: &str,
    table: &crate::yuanwen::macros::MacroTable,
    uses: &[String],
    use_idx: &mut usize,
) -> String {
    let chars = char_vec(s);
    let n = chars.len();
    let mut out = String::with_capacity(s.len());
    let mut i = 0usize;
    while i < n {
        let c = chars[i];
        if c == '\\' && i + 1 < n {
            let nxt = chars[i + 1];
            if nxt == '(' || nxt == '[' {
                let close = if nxt == '(' { ')' } else { ']' };
                let mut j = i + 2;
                let mut end = None;
                while j + 1 < n {
                    if chars[j] == '\\' && chars[j + 1] == close {
                        end = Some(j);
                        break;
                    }
                    j += 1;
                }
                if let Some(e) = end {
                    let body: String = chars[i + 2..e].iter().collect();
                    out.push('\\');
                    out.push(nxt);
                    out.push_str(&collapse_body(&body, table, uses, use_idx));
                    out.push('\\');
                    out.push(close);
                    i = e + 2;
                    continue;
                }
            }
            // 其它反斜杠转义（含 `\$`）原样成对输出
            out.push(c);
            out.push(nxt);
            i += 2;
            continue;
        }
        if c == '$' {
            if i + 1 < n && chars[i + 1] == '$' {
                if let Some(j) = display_end(&chars, i + 2) {
                    let body: String = chars[i + 2..j].iter().collect();
                    out.push_str("$$");
                    out.push_str(&collapse_body(&body, table, uses, use_idx));
                    out.push_str("$$");
                    i = j + 2;
                    continue;
                }
            } else if let Some(j) = inline_end(&chars, i + 1) {
                let body: String = chars[i + 1..j].iter().collect();
                out.push('$');
                out.push_str(&collapse_body(&body, table, uses, use_idx));
                out.push('$');
                i = j + 1;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

/// `&lt;`／`&gt;` 前的连续反斜杠折半（向下取整）：`\<` → `<`，`\\\<` → `\\<`
/// （转义符消失，成对反斜杠保留为字面）。与 `unescape_literal_angles` 的口径一致。
fn collapse_escaped_angles(s: &str) -> String {
    let chars = char_vec(s);
    let n = chars.len();
    let mut out = String::with_capacity(s.len());
    let mut i = 0usize;
    while i < n {
        if chars[i] != '\\' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n && chars[j] == '\\' {
            j += 1;
        }
        let count = j - i;
        let rest: String = chars[j..(j + 4).min(n)].iter().collect();
        if rest.starts_with("&lt;") || rest.starts_with("&gt;") {
            out.extend(std::iter::repeat_n('\\', count / 2));
        } else {
            out.extend(std::iter::repeat_n('\\', count));
        }
        i = j;
    }
    out
}

/// 链接文字内的 `\[`/`\]` 是 ADR-0122 的方括号转义，不是 `\[…\]` 数学定界符。
/// 在标签内就地换成控制符占位，避免被 `scan_stash_math` 收成显示公式。
fn stash_label_brackets(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last = 0usize;
    for m in LINK_SUB_RE.captures_iter(s) {
        let Some(lm) = m.get(1) else { continue };
        if lm.start() < last {
            continue;
        }
        out.push_str(&s[last..lm.start()]);
        out.push_str(&s[lm.start()..lm.end()].replace("\\[", "\x1c").replace("\\]", "\x1d"));
        last = lm.end();
    }
    if last < s.len() {
        out.push_str(&s[last..]);
    }
    out
}
static LEAD_BQ_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:>\s*)+").unwrap());
static LEAD_MARK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:\d+|[a-z]{1,3})[.)]|^[-+]").unwrap());

/// 记号内文 → H0 实体拼写（`reassemble.py` SUPSUB_ENT 同表）。
static SUPSUB_ENT: LazyLock<HashMap<char, &'static str>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    for (k, v) in [
        ('\u{00a9}', "&copy;"),
        ('\u{00b7}', "&middot;"),
        ('\u{00e8}', "&egrave;"),
        ('\u{0242}', "&#578;"),
        ('\u{0387}', "&#903;"),
        ('\u{0393}', "&Gamma;"),
        ('\u{0394}', "&Delta;"),
        ('\u{0398}', "&Theta;"),
        ('\u{03a0}', "&Pi;"),
        ('\u{03a6}', "&Phi;"),
        ('\u{03a9}', "&Omega;"),
        ('\u{03b1}', "&alpha;"),
        ('\u{03b2}', "&beta;"),
        ('\u{03b3}', "&gamma;"),
        ('\u{03b4}', "&delta;"),
        ('\u{03b7}', "&eta;"),
        ('\u{03b8}', "&theta;"),
        ('\u{03ba}', "&kappa;"),
        ('\u{03bb}', "&lambda;"),
        ('\u{03bc}', "&mu;"),
        ('\u{03bd}', "&nu;"),
        ('\u{03be}', "&xi;"),
        ('\u{03bf}', "&omicron;"),
        ('\u{03c0}', "&pi;"),
        ('\u{03c4}', "&tau;"),
        ('\u{03c6}', "&phi;"),
        ('\u{03c8}', "&psi;"),
        ('\u{03c9}', "&omega;"),
        ('\u{2009}', "&thinsp;"),
        ('\u{2013}', "&ndash;"),
        ('\u{201c}', "&ldquo;"),
        ('\u{2020}', "&dagger;"),
        ('\u{2032}', "&prime;"),
        ('\u{2033}', "&Prime;"),
        ('\u{2119}', "&#8473;"),
        ('\u{211d}', "&#8477;"),
        ('\u{2135}', "&alefsym;"),
        ('\u{2192}', "&rarr;"),
        ('\u{2203}', "&exist;"),
        ('\u{2208}', "&isin;"),
        ('\u{2212}', "&minus;"),
        ('\u{2217}', "&lowast;"),
        ('\u{221e}', "&infin;"),
        ('\u{2227}', "&and;"),
        ('\u{2228}', "&or;"),
        ('\u{227c}', "&#8828;"),
        ('\u{2283}', "&sup;"),
        ('\u{2295}', "&oplus;"),
        ('\u{2297}', "&otimes;"),
        ('\u{2298}', "&#8856;"),
        ('\u{2308}', "&lceil;"),
        ('\u{2309}', "&rceil;"),
        ('\u{25a1}', "&#9633;"),
        ('\u{25ca}', "&loz;"),
        ('\u{266f}', "&#9839;"),
        ('\u{29b8}', "&#10680;"),
    ] {
        m.insert(k, v);
    }
    m
});

static GREEK_UNI_MAP: LazyLock<HashMap<&'static str, char>> =
    LazyLock::new(|| crate::yuanwen::inline::greek_uni().iter().copied().collect());

static GREEK_REV: LazyLock<HashMap<char, &'static str>> = LazyLock::new(|| {
    let mut m: HashMap<char, &'static str> = HashMap::new();
    for (name, cp) in crate::yuanwen::inline::greek_uni() {
        m.entry(*cp).or_insert(name);
    }
    m
});

const GREEK_C_DEFER: [&str; 5] = ["Delta", "mu", "Omega", "Sigma", "Lambda"];

fn rev_pref_ascii(mp: &HashMap<char, char>) -> HashMap<char, char> {
    let mut rev: HashMap<char, char> = HashMap::new();
    for (&k, &v) in mp {
        let better = match rev.get(&v) {
            None => true,
            Some(&cur) => (cur as u32) > 127 && (k as u32) < 128,
        };
        if better {
            rev.insert(v, k);
        }
    }
    rev
}

static SUP_REV: LazyLock<HashMap<char, char>> = LazyLock::new(|| rev_pref_ascii(crate::yuanwen::inline::sup_map()));
static SUB_REV: LazyLock<HashMap<char, char>> = LazyLock::new(|| rev_pref_ascii(crate::yuanwen::inline::sub_map()));

fn fullmatch(re: &Regex, s: &str) -> bool {
    re.find(s).is_some_and(|m| m.start() == 0 && m.end() == s.len())
}

fn byte_to_char(s: &str, b: usize) -> usize {
    s[..b].chars().count()
}

fn sha1_16(s: &str) -> String {
    let mut h = Sha1::new();
    h.update(s.as_bytes());
    let d = h.finalize();
    let hex: String = d.iter().map(|b| format!("{b:02x}")).collect();
    hex[..16].to_string()
}

fn char_vec(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn chars_to_string(v: &[char]) -> String {
    v.iter().collect()
}

// ------------------------------------------------------------ 扫描基础 ----

/// 去 md 记号后的可见串 + 位置映射（`reassemble.py::_stripped_map`）。
fn stripped_map(s: &str) -> (Vec<char>, Vec<usize>) {
    let chars = char_vec(s);
    let n = chars.len();
    let mut out: Vec<char> = Vec::new();
    let mut pos: Vec<usize> = Vec::new();
    let mut stack = 0usize;
    let mut i = 0usize;
    while i < n {
        if i + 1 < n && chars[i] == '[' && chars[i + 1] == '^' {
            let mut j = i + 2;
            while j < n && chars[j] != ']' {
                j += 1;
            }
            if j < n && !chars[i + 2..j].iter().any(|c| py_isspace(*c)) {
                i = j + 1;
                continue;
            }
        }
        if i + 1 < n && (chars[i] == '_' || chars[i] == '^') && chars[i + 1] == '{' {
            stack += 1;
            i += 2;
            continue;
        }
        let c = chars[i];
        if c == '}' && stack > 0 {
            stack -= 1;
            i += 1;
            continue;
        }
        if c == '*' || c == '\\' {
            i += 1;
            continue;
        }
        out.push(c);
        pos.push(i);
        i += 1;
    }
    (out, pos)
}

/// 词界出现位置（ASCII 字母数字为界，`_occ_positions` 同式）。
fn occ_positions(flat: &[char], t: &[char]) -> Vec<usize> {
    let mut out = Vec::new();
    if t.is_empty() || t.len() > flat.len() {
        return out;
    }
    for p in 0..=flat.len() - t.len() {
        if flat[p..p + t.len()] != *t {
            continue;
        }
        if p > 0 && flat[p - 1].is_ascii_alphanumeric() {
            continue;
        }
        if p + t.len() < flat.len() && flat[p + t.len()].is_ascii_alphanumeric() {
            continue;
        }
        out.push(p);
    }
    out
}

/// 锚文左侧最后两个词（小写；`_lead_ctx` 同式）。
fn lead_ctx(flat: &[char], i: usize) -> String {
    let pre: String = flat[..i].iter().collect();
    let pre = CITE_ANY_RE.replace_all(&pre, "");
    let pre = VIS_NUM_RE.replace_all(&pre, "");
    let pre = DOLLAR_SPAN_RE.replace_all(&pre, "");
    let pre = WS_RE.replace_all(&pre, " ").trim().to_lowercase();
    let pre = LEAD_BQ_RE.replace_all(&pre, "").to_string();
    let pre = LEAD_MARK_RE.replace_all(&pre, "").trim().to_string();
    let mut parts: Vec<&str> = if pre.is_empty() {
        Vec::new()
    } else {
        pre.split(' ').collect()
    };
    parts.retain(|w| w.chars().any(|c| c.is_ascii_alphabetic()));
    let tail: Vec<&str> = if parts.len() > 2 {
        parts[parts.len() - 2..].to_vec()
    } else {
        parts
    };
    tail.join(" ")
}

fn inline_end(chars: &[char], i: usize) -> Option<usize> {
    let n = chars.len();
    let mut j = i;
    while j < n {
        if chars[j] == '\\' {
            j += 2;
            continue;
        }
        if chars[j] == '$' {
            return Some(j);
        }
        j += 1;
    }
    None
}

fn display_end(chars: &[char], i: usize) -> Option<usize> {
    let n = chars.len();
    let mut j = i;
    while j < n {
        if chars[j] == '\\' {
            j += 2;
            continue;
        }
        if j + 1 < n && chars[j] == '$' && chars[j + 1] == '$' {
            return Some(j);
        }
        if chars[j] == '$' {
            let k = inline_end(chars, j + 1)?;
            if k + 1 < n && chars[k] == '$' && chars[k + 1] == '$' {
                return None;
            }
            j = k + 1;
            continue;
        }
        j += 1;
    }
    None
}

/// 行内数学区间（字符下标；`_math_spans` 同判据、不占有）。
fn math_spans(s: &str) -> Vec<(usize, usize)> {
    let chars = char_vec(s);
    let n = chars.len();
    let mut spans = Vec::new();
    let mut i = 0usize;
    while i < n {
        let c = chars[i];
        if c == '\\' && i + 1 < n {
            i += 2;
            continue;
        }
        if c != '$' {
            i += 1;
            continue;
        }
        if i + 1 < n && chars[i + 1] == '$' {
            if let Some(j) = display_end(&chars, i + 2) {
                spans.push((i, j + 2));
                i = j + 2;
                continue;
            }
        } else if let Some(j) = inline_end(&chars, i + 1) {
            spans.push((i, j + 1));
            i = j + 1;
            continue;
        }
        i += 1;
    }
    spans
}

#[derive(Clone)]
struct LinkRec {
    text: String,
    href: String,
    lead: String,
}

fn parse_links(v: Option<&Value>) -> Vec<LinkRec> {
    let mut out = Vec::new();
    for x in v.and_then(|v| v.as_array()).into_iter().flatten() {
        out.push(LinkRec {
            text: x.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            href: x.get("href").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            lead: x.get("lead").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        });
    }
    out
}

fn parse_note_forms(v: Option<&Value>) -> Option<Vec<(String, Option<String>)>> {
    let arr = v?.as_array()?;
    Some(
        arr.iter()
            .map(|x| {
                (
                    x.get("n").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    x.get("form").and_then(|v| v.as_str()).map(String::from),
                )
            })
            .collect(),
    )
}

fn parse_char_list_map(v: Option<&Value>) -> Option<HashMap<char, Vec<String>>> {
    let obj = v?.as_object()?;
    let mut m = HashMap::new();
    for (k, val) in obj {
        if let Some(c) = k.chars().next() {
            let list: Vec<String> = val
                .as_array()
                .map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect())
                .unwrap_or_default();
            m.insert(c, list);
        }
    }
    Some(m)
}

fn parse_char_str_map(v: Option<&Value>) -> Option<HashMap<char, String>> {
    let obj = v?.as_object()?;
    let mut m = HashMap::new();
    for (k, val) in obj {
        if let Some(c) = k.chars().next() {
            m.insert(c, val.as_str().unwrap_or("").to_string());
        }
    }
    Some(m)
}

fn parse_math_dollars(v: Option<&Value>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for x in v.and_then(|v| v.as_array()).into_iter().flatten() {
        if let Some(a) = x.as_array()
            && a.len() >= 2
        {
            out.push((
                a[0].as_str().unwrap_or("").to_string(),
                a[1].as_str().unwrap_or("").to_string(),
            ));
        }
    }
    out
}

// ------------------------------------------------------------ 段落装配 ----

/// 行内公式体内指纹（`_blank_dollars` 同式）。
fn blank_dollars(body: &str) -> String {
    let body = WS_RE.replace_all(body, "").to_string();
    let body = body.replace("\\$", "\x00").replace('$', "\x00");
    sha1_16(&body)
}

fn strip_sup_wrap(f: &str) -> String {
    STRIP_SUP_RE
        .captures(f)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
        .unwrap_or_else(|| f.to_string())
}

fn supsub_inner(x: &str, mp: Option<&HashMap<char, char>>) -> String {
    if !x.chars().any(|c| SUPSUB_ENT.contains_key(&c)) {
        if let Some(m) = mp
            && !x.is_empty()
            && x.chars().all(|c| m.contains_key(&c))
        {
            return x.chars().map(|c| format!("&#{};", c as u32)).collect();
        }
        return x.to_string();
    }
    x.chars()
        .map(|c| {
            SUPSUB_ENT
                .get(&c)
                .map(|s| s.to_string())
                .unwrap_or_else(|| c.to_string())
        })
        .collect()
}

/// `_{…}`/`^{…}` → 标签（平衡花括号，内层优先）。
fn replace_supsub(s: &str, lead: char, tag: &str, mp: &HashMap<char, char>) -> String {
    let chars = char_vec(s);
    let n = chars.len();
    let mut res = String::new();
    let mut i = 0usize;
    loop {
        let mut found = None;
        let mut k = i;
        while k + 1 < n {
            if chars[k] == lead && chars[k + 1] == '{' {
                found = Some(k);
                break;
            }
            k += 1;
        }
        let Some(j) = found else {
            res.push_str(&chars_to_string(&chars[i..]));
            break;
        };
        let mut p = j;
        while p > 0 && chars[p - 1].is_ascii_alphabetic() {
            p -= 1;
        }
        if p > 0 && chars[p - 1] == '\x12' && p < j {
            res.push_str(&chars_to_string(&chars[i..j + 2]));
            i = j + 2;
            continue;
        }
        let mut depth = 1i32;
        let mut k2 = j + 2;
        while k2 < n && depth > 0 {
            if chars[k2] == '{' {
                depth += 1;
            } else if chars[k2] == '}' {
                depth -= 1;
            }
            k2 += 1;
        }
        if depth > 0 {
            res.push_str(&chars_to_string(&chars[i..]));
            break;
        }
        let inner = chars_to_string(&chars[j + 2..k2 - 1]);
        res.push_str(&chars_to_string(&chars[i..j]));
        let inner2 = replace_supsub(&inner, lead, tag, mp);
        res.push_str(&format!("<{tag}>{}</{tag}>", supsub_inner(&inner2, Some(mp))));
        i = k2;
    }
    res
}

fn table_restore(
    tag: &str,
    table: Option<&crate::yuanwen::macros::MacroTable>,
    uses: &[String],
    use_idx: &mut usize,
) -> String {
    let tag = tag.replace("&#42;", "*");
    // `\\<` → `\<`（C 消毒逆序；正则 `\\\\(?=<)` 的 lookahead 手写）
    let chars = char_vec(&tag);
    let mut buf = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '\\' && i + 2 < chars.len() && chars[i + 1] == '\\' && chars[i + 2] == '<' {
            buf.push('\\');
            i += 2;
            continue;
        }
        buf.push(chars[i]);
        i += 1;
    }
    let tag = buf.replace("&#124;", "|");
    let tag = STRIP_IMG_SRC_RE.replace_all(&tag, "$1").to_string();
    // 原始 HTML 表格不走 inline_md_to_html，表内 `[^key]` 引注标记须在此剥除
    // （C 的 link_citations 会把标记插进表格单元格；note 标记保留待 note_ref 处理）。
    let tag = strip_cite_markers(&tag);
    unstash_math_tbl(&tag, table, uses, use_idx)
}

/// 表内 inline `$…$` 配对：遇 `<` 即停（不跨 `</td><td>` 配对）。
fn inline_end_tbl(chars: &[char], i: usize) -> Option<usize> {
    let n = chars.len();
    let mut j = i;
    while j < n {
        if chars[j] == '\\' {
            j += 2;
            continue;
        }
        if chars[j] == '<' {
            return None;
        }
        if chars[j] == '$' {
            return Some(j);
        }
        j += 1;
    }
    None
}

/// 片段内是否已含 TeX 数学定界符（`\(`／`\)`／`\[`／`\]`）。
fn has_tex_delim(chars: &[char]) -> bool {
    let s = chars_to_string(chars);
    s.contains("\\(") || s.contains("\\)") || s.contains("\\[") || s.contains("\\]")
}

fn unstash_math_tbl(
    t: &str,
    table: Option<&crate::yuanwen::macros::MacroTable>,
    uses: &[String],
    use_idx: &mut usize,
) -> String {
    let chars = char_vec(t);
    let n = chars.len();
    let mut out = String::new();
    let mut i = 0usize;
    while i < n {
        if chars[i] == '\\' && i + 1 < n {
            out.push(chars[i]);
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if i + 1 < n && chars[i] == '$' && chars[i + 1] == '$' {
            if let Some(j) = display_end(&chars, i + 2) {
                let body: String = chars[i + 2..j].iter().collect();
                let body = match table {
                    Some(tb) => collapse_body(&body, tb, uses, use_idx),
                    None => body,
                };
                out.push_str("\\[");
                out.push_str(&body);
                out.push_str("\\]");
                i = j + 2;
                continue;
            }
            // 未闭合的 `$$…$`（dutch-book `\($1\)`→`$$1$` 判例）：上游是
            // 「行内数学体以字面 `$` 开头」，还原为 `\(` + 字面 `$` + 体 + `\)`，
            // C 再输出同一 `$`+体+`$` 形态。
            if let Some(j) = inline_end_tbl(&chars, i + 2) {
                out.push_str("\\(");
                out.push_str(&chars_to_string(&chars[i + 1..j]));
                out.push_str("\\)");
                i = j + 1;
                continue;
            }
            // 连闭合 `$` 都没有：两个 `$` 都是字面，整体保留。
            out.push_str("$$");
            i += 2;
            continue;
        } else if chars[i] == '$'
            && let Some(j) = inline_end_tbl(&chars, i + 1)
        {
            if has_tex_delim(&chars[i + 1..j]) {
                // 内层已有 `\(…\)`（epistemology-bayesian 判例）：原样留给 C 的
                // `$…$` 分支，避免转成嵌套/错配的 `\( … \)30`。
                out.push_str(&chars_to_string(&chars[i..=j]));
                i = j + 1;
                continue;
            }
            let body: String = chars[i + 1..j].iter().collect();
            let body = match table {
                Some(tb) => collapse_body(&body, tb, uses, use_idx),
                None => body,
            };
            out.push_str("\\(");
            out.push_str(&body);
            out.push_str("\\)");
            i = j + 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

// ------------------------------------------------------------ R 状态 ----

/// Python 版模块级全局态的等价物：一次 `reassemble_article` 的生命周期。
pub struct Reassembler {
    em: Option<HashMap<char, String>>,
    greek: Option<HashMap<char, Vec<String>>>,
    greek_idx: HashMap<char, usize>,
    links: Vec<LinkRec>,
    links_used: Vec<bool>,
    link_idx: usize,
    ital: String,
    greek_form: Option<String>,
    math_forms: Option<Vec<String>>,
    math_dollars: Vec<(String, String)>,
    math_idx: usize,
    ital_names: Vec<(char, String)>,
    sup_pos: Option<HashMap<char, Vec<String>>>,
    sup_idx: HashMap<(String, char), usize>,
    bq: Option<Vec<i64>>,
    bq_idx: usize,
    pubinfo_done: bool,
    photo_pre: bool,
    caption_line: String,
    note_forms: Option<Vec<(String, Option<String>)>>,
    note_idx: usize,
    note_seen: HashMap<String, usize>,
    macro_uses: Vec<String>,
    macro_use_idx: usize,
}

impl Default for Reassembler {
    fn default() -> Self {
        Self::new()
    }
}

impl Reassembler {
    pub fn new() -> Self {
        Self {
            em: None,
            greek: None,
            greek_idx: HashMap::new(),
            links: Vec::new(),
            links_used: Vec::new(),
            link_idx: 0,
            ital: "em".to_string(),
            greek_form: None,
            math_forms: None,
            math_dollars: Vec::new(),
            math_idx: 0,
            ital_names: Vec::new(),
            sup_pos: None,
            sup_idx: HashMap::new(),
            bq: None,
            bq_idx: 0,
            pubinfo_done: false,
            photo_pre: false,
            caption_line: String::new(),
            note_forms: None,
            note_idx: 0,
            note_seen: HashMap::new(),
            macro_uses: Vec::new(),
            macro_use_idx: 0,
        }
    }

    /// 未消费的内部链接账条目（`link_misses`）。
    pub fn link_misses(&self) -> Vec<(String, String)> {
        self.links
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.links_used.get(*i).copied().unwrap_or(false))
            .map(|(_, lk)| (lk.text.clone(), lk.href.clone()))
            .collect()
    }

    fn em_policy(&self) -> Option<&HashMap<char, String>> {
        self.em.as_ref().filter(|m| !m.is_empty())
    }

    fn restore_links(&mut self, line: &str) -> String {
        if self.links.is_empty() {
            return line.to_string();
        }
        if HEAD_LINE_RE.is_match(line) {
            return line.to_string();
        }
        let (flat, pos) = stripped_map(line);
        let chars = char_vec(line);
        let mut mdtxt: Vec<(usize, usize)> = Vec::new();
        for c in MD_TEXT_LINK_RE.captures_iter(line) {
            if let Some(g) = c.get(1) {
                mdtxt.push((byte_to_char(line, g.start()), byte_to_char(line, g.end())));
            }
        }
        let is_caption = CAPTION_LINE_RE.is_match(line);
        let mspans = math_spans(line);
        // 自动链接／裸 URL 文本不是链接补插位（URL 内的词如 libertarianism 会误命中）。
        let mut url_spans: Vec<(usize, usize)> = Vec::new();
        for m in RAW_SPAN_RE.find_iter(line) {
            let inner = m.as_str().strip_prefix('<').and_then(|x| x.strip_suffix('>'));
            if let Some(inner) = inner
                && (AUTOLINK_URI_RE.is_match(inner)
                    || AUTOLINK_WWW_RE.is_match(inner)
                    || AUTOLINK_EMAIL_RE.is_match(inner))
            {
                url_spans.push((byte_to_char(line, m.start()), byte_to_char(line, m.end())));
            }
        }
        let mk_end = MK_RE.find(line).map(|m| byte_to_char(line, m.end())).unwrap_or(0);
        let mut picks: Vec<(usize, usize, usize, LinkRec)> = Vec::new();
        let mut ceiling = 0usize;
        let mut j = self.link_idx;
        while j < self.links.len() {
            let lk = self.links[j].clone();
            let t = char_vec(&lk.text);
            if t.is_empty() {
                j += 1;
                continue;
            }
            let mut cands = occ_positions(&flat, &t);
            if cands.is_empty() && t.len() >= 2 && t[0].is_ascii_alphabetic() {
                let lead0 = &lk.lead;
                let lw = lead0.split(' ').next_back().unwrap_or("");
                if !lw.is_empty() && lw.chars().all(|c| c.is_ascii_alphabetic()) && !lw.is_empty() {
                    let lwchars = char_vec(lw);
                    let mut p = 0usize;
                    while p + t.len() <= flat.len() {
                        if flat[p..p + t.len()] != t[..] {
                            p += 1;
                            continue;
                        }
                        let q = p as isize - lwchars.len() as isize;
                        if q < 0 {
                            p += 1;
                            continue;
                        }
                        let q = q as usize;
                        let seg: String = flat[q..p].iter().collect::<String>().to_lowercase();
                        if seg != *lw {
                            p += 1;
                            continue;
                        }
                        if q > 0 && flat[q - 1].is_alphanumeric() {
                            p += 1;
                            continue;
                        }
                        let r = p + t.len();
                        if r < flat.len() && flat[r].is_alphanumeric() {
                            p += 1;
                            continue;
                        }
                        cands.push(p);
                        p += 1;
                    }
                }
            }
            let short = t.len() <= 3;
            let mut lwords: Vec<String> = Vec::new();
            if !lk.lead.is_empty() {
                let words: Vec<&str> = lk.lead.split(' ').collect();
                let selected: Vec<&str> = if short {
                    words
                } else {
                    words[words.len() - 1..].to_vec()
                };
                lwords = selected
                    .iter()
                    .filter(|w| w.chars().any(|c| c.is_ascii_alphabetic()))
                    .map(|s| s.to_string())
                    .collect();
            }
            if !lwords.is_empty() {
                let mut pref: Vec<usize> = Vec::new();
                for &c in &cands {
                    let ctx = lead_ctx(&flat, c);
                    let cw: Vec<&str> = if ctx.is_empty() {
                        Vec::new()
                    } else {
                        ctx.split(' ').collect()
                    };
                    if cw.is_empty() {
                        pref.push(c);
                        continue;
                    }
                    let nw = cw.len().min(lwords.len());
                    if cw[cw.len() - nw..] == lwords[lwords.len() - nw..] {
                        pref.push(c);
                    }
                }
                if !pref.is_empty() {
                    cands = pref;
                } else if short {
                    break;
                }
            }
            let mut found: Option<(usize, usize, usize, LinkRec, usize)> = None;
            let mut md_consumed = false;
            for cand in cands {
                if cand < ceiling {
                    continue;
                }
                if is_caption && cand == 0 && flat.get(t.len()).copied() == Some(':') {
                    continue;
                }
                let mut a0 = pos[cand];
                if mspans.iter().any(|&(s0, e0)| s0 <= a0 && a0 < e0) {
                    continue;
                }
                if a0 < mk_end {
                    continue;
                }
                let mut b0 = pos[cand + t.len() - 1] + 1;
                if url_spans.iter().any(|&(s0, e0)| s0 < b0 && a0 < e0) {
                    continue;
                }
                if mdtxt.iter().any(|&(s0, e0)| s0 < b0 && a0 < e0) {
                    // md 里已是链接（C 已转换）→ 本条账目已消费，游标前移。
                    md_consumed = true;
                    continue;
                }
                let mut ok = true;
                for _ in 0..4 {
                    let mut stars = 0usize;
                    for x in a0..b0 {
                        if chars[x] == '*' && (x == 0 || chars[x - 1] != '\\') {
                            stars += 1;
                        }
                    }
                    if stars.is_multiple_of(2) {
                        break;
                    }
                    if a0 > 0 && chars[a0 - 1] == '*' && (a0 < 2 || chars[a0 - 2] != '\\') {
                        a0 -= 1;
                    } else if b0 < chars.len() && chars[b0] == '*' && chars[b0 - 1] != '\\' {
                        b0 += 1;
                    } else {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    continue;
                }
                found = Some((a0, b0, j, lk.clone(), cand));
                break;
            }
            let Some((a0, b0, j0, lk0, st)) = found else {
                if md_consumed {
                    if j < self.links_used.len() {
                        self.links_used[j] = true;
                    }
                    j += 1;
                    continue;
                }
                break;
            };
            picks.push((a0, b0, j0, lk0));
            ceiling = st + t.len();
            j += 1;
        }
        self.link_idx = j;
        picks.sort_by_key(|a| std::cmp::Reverse(a.0));
        let mut line_chars = chars;
        for (a, b, idx, lk) in picks {
            let seg: String = line_chars[a..b]
                .iter()
                .map(|&c| match c {
                    '[' => '\x06',
                    ']' => '\x07',
                    other => other,
                })
                .collect();
            let repl = format!("[{seg}]({})", lk.href);
            let mut next: Vec<char> = Vec::with_capacity(line_chars.len() + repl.chars().count());
            next.extend_from_slice(&line_chars[..a]);
            next.extend(repl.chars());
            next.extend_from_slice(&line_chars[b..]);
            line_chars = next;
            if idx < self.links_used.len() {
                self.links_used[idx] = true;
            }
        }
        chars_to_string(&line_chars)
    }

    /// 连续同族上/下标字形段 → 单个 `<sup>`/`<sub>`（`_unsubsup` 同式）。
    fn unsubsup(&mut self, s: &str, rev: &HashMap<char, char>, tag: &str) -> String {
        if rev.is_empty() {
            return s.to_string();
        }
        let keep: HashSet<char> = self
            .em
            .as_ref()
            .map(|m| m.keys().copied().collect())
            .unwrap_or_default();
        let dual = self.sup_pos.as_ref();
        let mut rev2: HashMap<char, char> = HashMap::new();
        for (&c, &src) in rev {
            if !keep.contains(&c) || dual.is_some_and(|d| d.contains_key(&c)) {
                rev2.insert(c, src);
            }
        }
        if rev2.is_empty() {
            return s.to_string();
        }
        let chars = char_vec(s);
        let n = chars.len();
        let mut out = String::new();
        let mut i = 0usize;
        while i < n {
            if !rev2.contains_key(&chars[i]) {
                out.push(chars[i]);
                i += 1;
                continue;
            }
            let st = i;
            while i < n && rev2.contains_key(&chars[i]) {
                i += 1;
            }
            let mut outs = String::new();
            let mut buf = String::new();
            let flush = |buf: &mut String, outs: &mut String| {
                if !buf.is_empty() {
                    outs.push_str(&format!("<{tag}>{buf}</{tag}>"));
                    buf.clear();
                }
            };
            for &c in &chars[st..i] {
                if let Some(d) = dual.and_then(|d| d.get(&c)) {
                    let key = (tag.to_string(), c);
                    let k = *self.sup_idx.get(&key).unwrap_or(&0);
                    self.sup_idx.insert(key, k + 1);
                    if k < d.len() && d[k] == "ent" {
                        flush(&mut buf, &mut outs);
                        outs.push(c);
                        continue;
                    }
                    buf.push(*rev.get(&c).unwrap());
                    continue;
                }
                if keep.contains(&c) {
                    flush(&mut buf, &mut outs);
                    outs.push(c);
                    continue;
                }
                buf.push(*rev.get(&c).unwrap());
            }
            flush(&mut buf, &mut outs);
            out.push_str(&outs);
        }
        out
    }

    fn pre_html(&self, lines: &[String]) -> String {
        let mut parts = String::new();
        for ln in lines {
            if ln.is_empty() {
                parts.push('\n');
            } else {
                let t = ln.replace('<', "&lt;").replace('>', "&gt;");
                parts.push_str(&encode_outside_math(&t, self.em_policy()));
                parts.push_str("&#10;");
            }
        }
        format!("<pre>\n{parts}</pre>")
    }

    fn greek_cp(tok: &str) -> Option<char> {
        if let Some(&cp) = GREEK_UNI_MAP.get(tok) {
            return Some(cp);
        }
        let mut it = tok.chars();
        if let (Some(c), None) = (it.next(), it.next())
            && GREEK_REV.contains_key(&c)
        {
            return Some(c);
        }
        None
    }

    fn greek_next(&mut self, cp: char) -> Option<String> {
        if let Some(seq) = self.greek.as_ref().and_then(|g| g.get(&cp))
            && !seq.is_empty()
        {
            let i = *self.greek_idx.get(&cp).unwrap_or(&0);
            if i < seq.len() {
                self.greek_idx.insert(cp, i + 1);
                return Some(seq[i].clone());
            }
        }
        GREEK_REV.get(&cp).map(|s| s.to_string())
    }

    /// 孤立希腊斜体回写宏；其余包斜体（`_em` 同式）。
    fn em_render(&mut self, inner: &str) -> String {
        if let Some(m0) = ITAL_SENT_RE.captures(inner)
            && m0.get(0).is_some_and(|m| m.start() == 0 && m.end() == inner.len())
            && let Some(g) = m0.get(1)
            && let Ok(k) = g.as_str().parse::<usize>()
            && k < self.ital_names.len()
        {
            let (glyph, name) = self.ital_names[k].clone();
            if name == "em" {
                return format!("<{}>{}</{}>", self.ital, glyph, self.ital);
            }
            return format!("{}\\{name}{}", "\\(", "\\)");
        }
        if fullmatch(&GREEK_WORD_RE, inner)
            && inner.chars().count() == 1
            && !GREEK_C_DEFER.contains(&inner)
            && let Some(ch) = inner.chars().next()
            && GREEK_REV.contains_key(&ch)
        {
            if self.greek_form.as_deref() == Some("em") {
                return format!("<{}>{}</{}>", self.ital, inner, self.ital);
            }
            let name = self.greek_next(ch);
            return format!("{}\\{}{}", "\\(", name.unwrap_or_else(|| "None".to_string()), "\\)");
        }
        format!("<{}>{}</{}>", self.ital, inner, self.ital)
    }
}

fn strip_cite_markers(s: &str) -> String {
    let chars = char_vec(s);
    let n = chars.len();
    let mut out = String::new();
    let mut i = 0usize;
    while i < n {
        if i + 1 < n && chars[i] == '[' && chars[i + 1] == '^' {
            let is_note = i + 7 <= n && chars[i + 2..i + 7] == ['n', 'o', 't', 'e', '-'];
            if !is_note {
                let mut j = i + 2;
                while j < n && chars[j] != ']' && !py_isspace(chars[j]) {
                    j += 1;
                }
                if j < n && chars[j] == ']' && j > i + 2 {
                    i = j + 1;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn replace_unescaped_dollar(s: &str) -> String {
    let chars = char_vec(s);
    let mut out = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() && chars[i + 1] == '$' && (i == 0 || chars[i - 1] != '\\') {
            out.push('\x05');
            i += 2;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn scan_stash_math(s: &str, store: &mut Vec<String>) -> String {
    let chars = char_vec(s);
    let n = chars.len();
    let mut out = String::new();
    let mut i = 0usize;
    while i < n {
        let c = chars[i];
        if c == '\\' && i + 1 < n {
            out.push(chars[i]);
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if c != '$' {
            out.push(c);
            i += 1;
            continue;
        }
        if i + 1 < n && chars[i + 1] == '$' {
            if let Some(j) = display_end(&chars, i + 2) {
                store.push(chars_to_string(&chars[i..j + 2]));
                out.push('\x02');
                out.push_str(&(store.len() - 1).to_string());
                out.push('\x02');
                i = j + 2;
                continue;
            }
        } else if let Some(j) = inline_end(&chars, i + 1) {
            store.push(chars_to_string(&chars[i..j + 1]));
            out.push('\x02');
            out.push_str(&(store.len() - 1).to_string());
            out.push('\x02');
            i = j + 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn stash_img(alt: &str, url: &str, store: &mut Vec<String>) -> String {
    let src = IMG_ASSETS_RE
        .captures(url)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
        .unwrap_or_else(|| url.to_string());
    store.push(format!("<img src=\"{src}\" alt=\"{alt}\" />"));
    format!("\x03{}\x03", store.len() - 1)
}

fn stash_imgs(s: &str, store: &mut Vec<String>) -> String {
    let chars = char_vec(s);
    let n = chars.len();
    let mut out = String::new();
    let mut i = 0usize;
    while i < n {
        let mut j = i;
        let mut found = None;
        while j + 1 < n {
            if chars[j] == '!' && chars[j + 1] == '[' {
                found = Some(j);
                break;
            }
            j += 1;
        }
        let Some(j) = found else {
            out.push_str(&chars_to_string(&chars[i..]));
            break;
        };
        let mut d = 1i32;
        let mut k = j + 2;
        while k < n && d != 0 {
            let c = chars[k];
            if c == '\\' {
                k += 2;
                continue;
            }
            if c == '[' {
                d += 1;
            } else if c == ']' {
                d -= 1;
            }
            k += 1;
        }
        let mut e: Option<usize> = None;
        if d == 0 && k < n && chars[k] == '(' {
            let mut q = k + 1;
            while q < n && chars[q] != ')' {
                q += 1;
            }
            if q < n {
                e = Some(q);
            }
        }
        let url = match e {
            Some(e) => chars_to_string(&chars[k + 1..e]),
            None => String::new(),
        };
        if e.is_none() || url.is_empty() || url.chars().any(py_isspace) {
            // 兜底：不平衡 alt（emotion 判例）——非贪婪取行内 `](url)`
            let mut e2 = j + 2;
            let mut done = false;
            while e2 + 1 < n {
                let c = chars[e2];
                if c == '\\' {
                    e2 += 2;
                    continue;
                }
                if c == '\n' {
                    break;
                }
                if c == ']' && chars[e2 + 1] == '(' {
                    let u = e2 + 2;
                    let mut ue = u;
                    while ue < n && chars[ue] != ')' && !py_isspace(chars[ue]) {
                        ue += 1;
                    }
                    if ue < n && chars[ue] == ')' && ue > u {
                        let alt = chars_to_string(&chars[j + 2..e2]);
                        let uurl = chars_to_string(&chars[u..ue]);
                        out.push_str(&chars_to_string(&chars[i..j]));
                        out.push_str(&stash_img(&alt, &uurl, store));
                        i = ue + 1;
                        done = true;
                    }
                    break;
                }
                e2 += 1;
            }
            if done {
                continue;
            }
            out.push_str(&chars_to_string(&chars[i..j + 2]));
            i = j + 2;
            continue;
        }
        out.push_str(&chars_to_string(&chars[i..j]));
        let alt = chars_to_string(&chars[j + 2..k - 1]);
        out.push_str(&stash_img(&alt, &url, store));
        i = e.unwrap() + 1;
    }
    out
}

fn is_md_url(url: &str) -> bool {
    url.starts_with("http:")
        || url.starts_with("https:")
        || url.starts_with("../")
        || url.starts_with('#')
        || url.starts_with("notes.html#")
        || MD_URL_MD_RE.is_match(url)
        || MD_URL_HTML_RE.is_match(url)
}

/// 转义标点占位符（`\_`→0x0b、`` \` ``→0x0c、`\[`/`\]`→0x1c/0x1d、`\@`→0x1e）：
/// 语义上是字面标点，空白判定与 trim 都不得把它们当空白（femapproach 判例）。
fn is_esc_placeholder(c: char) -> bool {
    matches!(c, '\u{0b}' | '\u{0c}' | '\u{1c}'..='\u{1f}')
}

fn ws_not_placeholder(c: char) -> bool {
    py_isspace(c) && !is_esc_placeholder(c)
}

impl Reassembler {
    fn note_ref(&mut self, n: &str, bare: bool) -> String {
        if let Some(forms) = self.note_forms.as_ref() {
            let k = self.note_idx;
            if k < forms.len() && forms[k].0 == n {
                self.note_idx = k + 1;
                if let Some(f) = &forms[k].1
                    && !f.is_empty()
                {
                    return if bare { strip_sup_wrap(f) } else { f.clone() };
                }
            } else if k < forms.len() {
                self.note_idx = k + 1;
            }
        }
        let anchor = format!("<a href=\"notes.html#note-{n}\">{n}</a>");
        if bare && self.note_forms.is_some() {
            return anchor;
        }
        format!("<sup>[{anchor}]</sup>")
    }

    fn link_replacement(&mut self, caps: &regex::Captures) -> String {
        let whole = caps.get(0).map(|m| m.as_str()).unwrap_or("");
        let t0 = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let url = caps.get(2).map(|m| m.as_str()).unwrap_or("");
        let t = t0.replace('\x06', "[").replace('\x07', "]");
        // 链接文字中的 CommonMark 自动链接（`[<https://…>](url)`，genotype-phenotype
        // 判例）按上文同律还原为文字 URL（去尖括号），否则 `<…>` 会被 HTML 解析吞掉。
        let t = RAW_SPAN_RE
            .replace_all(&t, |c: &regex::Captures| {
                let span = c.get(0).map(|m| m.as_str()).unwrap_or("");
                let inner = span.strip_prefix('<').and_then(|x| x.strip_suffix('>'));
                match inner {
                    Some(inner)
                        if AUTOLINK_URI_RE.is_match(inner)
                            || AUTOLINK_WWW_RE.is_match(inner)
                            || AUTOLINK_EMAIL_RE.is_match(inner) =>
                    {
                        html_escape_text(inner)
                    }
                    _ => span.to_string(),
                }
            })
            .to_string();
        if !is_md_url(url) {
            return whole.to_string();
        }
        if url.starts_with("http://") || url.starts_with("https://") {
            return format!("<a href=\"{url}\" target=\"other\">{t}</a>");
        }
        if let Some(c) = IMG_ASSETS_RE.captures(url)
            && let Some(f) = c.get(1)
        {
            return format!("<a href=\"{}\">{t}</a>", f.as_str());
        }
        if let Some(c) = NOTE_MD_RE.captures(url)
            && let Some(n) = c.get(1)
        {
            if let Some(forms) = self.note_forms.as_ref() {
                let k = self.note_idx;
                if k < forms.len() && forms[k].0 == n.as_str() {
                    self.note_idx = k + 1;
                }
            }
            return format!("<a href=\"{url}\">{t}</a>");
        }
        if let Some(c) = SLUG_MD_RE.captures(url)
            && let Some(base) = c.get(2)
        {
            return format!("<a href=\"{}.html\">{t}</a>", base.as_str());
        }
        if url.starts_with("../") || url.starts_with('#') {
            return format!("<a href=\"{url}\">{t}</a>");
        }
        if BARE_HTML_FRAG_RE.is_match(url) {
            return format!("<a href=\"{url}\">{t}</a>");
        }
        t
    }

    fn math_dollar_fix(&mut self, body: &str) -> String {
        if self.math_dollars.is_empty() || !body.contains("\\$") {
            return body.to_string();
        }
        let key = blank_dollars(body);
        let mut pat: Option<String> = None;
        if let Some(i) = self.math_dollars.iter().position(|(k, _)| *k == key) {
            pat = Some(self.math_dollars.remove(i).1);
        }
        let Some(pat) = pat else {
            return body.to_string();
        };
        let pc = char_vec(&pat);
        let chars = char_vec(body);
        let mut out = String::new();
        let mut i = 0usize;
        let mut j = 0usize;
        while i < chars.len() {
            if i + 1 < chars.len() && chars[i] == '\\' && chars[i + 1] == '$' {
                if j < pc.len() && pc[j] == 'd' {
                    out.push('$');
                } else {
                    out.push_str("\\$");
                }
                j += 1;
                i += 2;
                continue;
            }
            out.push(chars[i]);
            i += 1;
        }
        out
    }

    /// 转义标点占位符（`\_`→0x0b、`` \` ``→0x0c、`\[`/`\]`→0x1c/0x1d、`\@`→0x1e）：
    /// 语义上是字面标点，空白判定与 trim 都不得把它们当空白（femapproach 判例）。
    fn close_mark(
        &mut self,
        out: &mut Vec<String>,
        marks: &mut HashMap<&'static str, usize>,
        runs: &mut HashMap<usize, String>,
        kind: &'static str,
    ) {
        let start = marks.remove(kind).expect("未开标记");
        let content: String = out[start..].concat();
        out.truncate(start);
        runs.remove(&start);
        let cc = char_vec(&content);
        let mut split = cc.len();
        while split > 0 && ws_not_placeholder(cc[split - 1]) {
            split -= 1;
        }
        let trail = chars_to_string(&cc[split..]);
        let body = chars_to_string(&cc[..split]);
        let pad = if trail.is_empty() {
            String::new()
        } else {
            "&#32;".repeat(trail.chars().count())
        };
        if kind == "em" {
            out.push(self.em_render(&format!("{}{pad}", body.trim_matches(ws_not_placeholder))));
        } else {
            out.push(format!("<strong>{body}{pad}</strong>"));
        }
    }

    fn open_mark(
        out: &mut Vec<String>,
        marks: &mut HashMap<&'static str, usize>,
        runs: &mut HashMap<usize, String>,
        kind: &'static str,
    ) {
        let slot = out.len();
        marks.insert(kind, slot);
        out.push(String::new());
        runs.insert(slot, if kind == "strong" { "**" } else { "*" }.to_string());
    }

    fn star_parse(&mut self, s: &str) -> String {
        // re.split(r"(\*+)", s)：文本与星串交替，首项恒为文本（可空）
        let chars = char_vec(s);
        let n = chars.len();
        let mut parts: Vec<String> = Vec::new();
        let mut i = 0usize;
        while i < n {
            let mut text = String::new();
            while i < n && chars[i] != '*' {
                text.push(chars[i]);
                i += 1;
            }
            parts.push(text);
            if i < n {
                let st = i;
                while i < n && chars[i] == '*' {
                    i += 1;
                }
                parts.push(chars_to_string(&chars[st..i]));
            }
        }
        if parts.is_empty() {
            parts.push(String::new());
        }
        let trailing_stars = parts
            .last()
            .is_some_and(|p| !p.is_empty() && p.chars().all(|c| c == '*'));
        if trailing_stars {
            parts.push(String::new());
        }
        let mut out: Vec<String> = Vec::new();
        let mut marks: HashMap<&'static str, usize> = HashMap::new();
        let mut runs: HashMap<usize, String> = HashMap::new();
        let mut i = 0usize;
        while i < parts.len() {
            if i.is_multiple_of(2) {
                out.push(parts[i].clone());
                i += 1;
                continue;
            }
            let run = parts[i].clone();
            let before = parts[i - 1].clone();
            let after = parts.get(i + 1).cloned().unwrap_or_default();
            let bc = char_vec(&before);
            // 转义标点占位符（\_→\x0b、\`→\x0c、\[→\x1c、\]→\x1d、\@→\x1e）语义上是
            // 字面标点，不是空白；`py_isspace` 会把 0x0b/0x0c/0x1c-1f 当空白，
            // 导致 `*\_Meets…*` 的星号判不紧贴（femapproach 判例）。
            let star_space = ws_not_placeholder;
            let prev_tight = !before.is_empty()
                && (!star_space(*bc.last().unwrap())
                    || (bc.len() > 1
                        && !star_space(bc[bc.len() - 2])
                        && (marks.contains_key("em") || marks.contains_key("strong"))));
            let next_tight = !after.is_empty() && !star_space(after.chars().next().unwrap());
            let mut nn = run.chars().count();
            let nxt_run = parts.get(i + 2).cloned().unwrap_or_default();
            if nn == 2
                && prev_tight
                && marks.contains_key("em")
                && !marks.contains_key("strong")
                && nxt_run.chars().count() == 1
            {
                self.close_mark(&mut out, &mut marks, &mut runs, "em");
                Self::open_mark(&mut out, &mut marks, &mut runs, "em");
                i += 1;
                continue;
            }
            let can_open_st = nn >= 2 && next_tight && !marks.contains_key("strong");
            let can_open_em = nn >= 1 && next_tight && !marks.contains_key("em");
            let full_open =
                (nn == 1 && can_open_em) || (nn == 2 && can_open_st) || (nn == 3 && can_open_st && can_open_em);
            if full_open {
                if nn == 3 {
                    let slot = {
                        Self::open_mark(&mut out, &mut marks, &mut runs, "strong");
                        marks["strong"]
                    };
                    marks.insert("em", slot);
                    runs.insert(slot, "***".to_string());
                } else {
                    Self::open_mark(&mut out, &mut marks, &mut runs, if nn == 2 { "strong" } else { "em" });
                }
                i += 1;
                continue;
            }
            while nn > 0 && prev_tight {
                let inner: Option<&'static str> = if marks.contains_key("em") && marks.contains_key("strong") {
                    if marks["em"] == marks["strong"] {
                        Some(if nn >= 2 { "strong" } else { "em" })
                    } else if marks["em"] > marks["strong"] {
                        Some("em")
                    } else {
                        Some("strong")
                    }
                } else if marks.contains_key("em") {
                    Some("em")
                } else if marks.contains_key("strong") {
                    Some("strong")
                } else {
                    None
                };
                let Some(inner) = inner else { break };
                if inner == "strong" {
                    if nn < 2 {
                        if marks.contains_key("em") {
                            self.close_mark(&mut out, &mut marks, &mut runs, "em");
                            nn -= 1;
                            continue;
                        }
                        break;
                    }
                    self.close_mark(&mut out, &mut marks, &mut runs, "strong");
                    nn -= 2;
                } else {
                    self.close_mark(&mut out, &mut marks, &mut runs, "em");
                    nn -= 1;
                }
            }
            if nn >= 2 && next_tight && !marks.contains_key("strong") {
                Self::open_mark(&mut out, &mut marks, &mut runs, "strong");
                nn -= 2;
            } else if nn >= 1 && next_tight && !marks.contains_key("em") {
                Self::open_mark(&mut out, &mut marks, &mut runs, "em");
                nn -= 1;
            }
            if nn > 0 {
                out.push("*".repeat(nn));
            }
            i += 1;
        }
        for (slot, run) in runs {
            if slot < out.len() && out[slot].is_empty() {
                out[slot] = run;
            }
        }
        out.concat()
    }

    fn td(&mut self, cell: &str) -> String {
        format!("<td>{}</td>", self.inline_md_to_html(cell.trim()))
    }

    fn render_bq(&mut self, q: &[String], depth: usize) -> String {
        let mut bare_bq = 0i64;
        if let Some(bq) = self.bq.as_ref() {
            let i = self.bq_idx;
            if i < bq.len() {
                bare_bq = bq[i];
                self.bq_idx = i + 1;
            }
        }
        let lead_br = !q.is_empty() && q[0].trim().is_empty();
        let trail_br = !q.is_empty() && q[q.len() - 1].trim().is_empty();
        let mut blocks: Vec<Vec<String>> = Vec::new();
        let mut cur: Vec<String> = Vec::new();
        for line in q {
            if !line.trim().is_empty() {
                cur.push(line.clone());
            } else if !cur.is_empty() {
                blocks.push(std::mem::take(&mut cur));
            }
        }
        if !cur.is_empty() {
            blocks.push(cur);
        }
        let mut paras: Vec<(bool, Vec<String>)> = Vec::new();
        for block in blocks {
            let mut runs: Vec<(bool, Vec<String>)> = Vec::new();
            let mut rc: Vec<String> = Vec::new();
            let mut isnest: Option<bool> = None;
            for ln in block {
                let nst = NEST_RE.is_match(ln.trim_start());
                if isnest.is_none() || Some(nst) == isnest {
                    rc.push(ln);
                    isnest = Some(nst);
                } else {
                    runs.push((isnest.unwrap(), std::mem::take(&mut rc)));
                    rc.push(ln);
                    isnest = Some(nst);
                }
            }
            if !rc.is_empty() {
                runs.push((isnest.unwrap(), rc));
            }
            for (nst, run) in runs {
                if nst && depth < 4 {
                    let sub: Vec<String> = run
                        .iter()
                        .map(|ln| {
                            if NEST_RE.is_match(ln.trim_start()) {
                                NEST_RE.replacen(ln, 1, "").to_string()
                            } else {
                                ln.clone()
                            }
                        })
                        .collect();
                    paras.push((true, sub));
                } else {
                    paras.push((false, run));
                }
            }
        }
        if paras.is_empty() {
            return String::new();
        }
        if paras.len() == 1 && !paras[0].0 && paras[0].1[0].trim().starts_with('|') {
            let rows = pipe_rows(&paras[0].1.join("\n"));
            let mut trs = String::new();
            for r in &rows {
                let cells: Vec<String> = r.iter().map(|c| self.td(c)).collect();
                trs.push_str(&format!("<tr>{}</tr>", cells.concat()));
            }
            return format!("<blockquote><table>{trs}</table></blockquote>");
        }
        let mut inner = String::new();
        for (nested, p) in paras {
            if nested {
                inner.push_str(&self.render_bq(&p, depth + 1));
                continue;
            }
            if p.first().is_some_and(|x| x.trim().starts_with('|')) {
                let rows = pipe_rows(&p.join("\n"));
                let mut trs = String::new();
                for r in &rows {
                    let cells: Vec<String> = r.iter().map(|c| self.td(c)).collect();
                    trs.push_str(&format!("<tr>{}</tr>", cells.concat()));
                }
                inner.push_str(&format!("<table>{trs}</table>"));
            } else if !p.is_empty()
                && p.iter()
                    .filter(|x| !x.trim().is_empty())
                    .all(|x| OL_ITEM_RE.is_match(x.trim()))
            {
                let items: Vec<regex::Captures> = p
                    .iter()
                    .filter(|x| !x.trim().is_empty())
                    .filter_map(|x| OL_ITEM_RE.captures(x.trim()))
                    .collect();
                let first_num: i64 = items[0].get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
                if first_num == 1 {
                    let mut lis = String::new();
                    for m in &items {
                        let t = m.get(2).map(|x| x.as_str()).unwrap_or("");
                        lis.push_str(&format!("<li>{}</li>", self.inline_md_to_html(t)));
                    }
                    inner.push_str(&format!("<ol>{lis}</ol>"));
                } else {
                    let joined: Vec<String> = p.iter().map(|x| self.inline_md_to_html(x)).collect();
                    inner.push_str(&format!("<p>{}</p>", joined.join("<br>")));
                }
            } else if !p.is_empty()
                && p.iter()
                    .filter(|x| !x.trim().is_empty())
                    .all(|x| UL_ITEM_RE.is_match(x.trim()))
            {
                let mut lis = String::new();
                for x in p.iter().filter(|x| !x.trim().is_empty()) {
                    let t = UL_ITEM_RE
                        .captures(x.trim())
                        .and_then(|m| m.get(1).map(|g| g.as_str().to_string()))
                        .unwrap_or_default();
                    lis.push_str(&format!("<li>{}</li>", self.inline_md_to_html(&t)));
                }
                inner.push_str(&format!("<ul>{lis}</ul>"));
            } else if bare_bq != 0 {
                let parts: Vec<String> = p.iter().map(|x| self.inline_md_to_html(x)).collect();
                inner.push_str(&parts.join("<br />"));
            } else {
                let parts: Vec<String> = p.iter().map(|x| self.inline_md_to_html(x)).collect();
                inner.push_str(&format!("<p>{}</p>", parts.join("<br>")));
            }
        }
        if lead_br {
            if inner.starts_with("<p>") {
                inner = format!("<p><br />{}", &inner[3..]);
            } else if !(inner.starts_with("<ul") || inner.starts_with("<ol") || inner.starts_with("<table")) {
                // 前导空行紧贴容器时不得插裸 `<br />`：C 会把 `<br />` 与容器边界
                // 各自发一个 `>`，造成 4 连空行（qualia-inverted 判例）。
                inner = format!("<br />{inner}");
            }
        }
        if trail_br {
            if inner.ends_with("</p>") {
                inner = format!("{}<br /></p>", &inner[..inner.len() - 4]);
            } else {
                inner.push_str("<br />");
            }
        }
        format!("<blockquote>{inner}</blockquote>")
    }

    /// md 行内 → 行内 HTML（`inline_to_md` 的右逆；`_inline_md_to_html` 同式）。
    fn inline_md_to_html(&mut self, text: &str) -> String {
        // 嵌套表原样透传：按深度配平取顶层区间占位
        let mut tbl_store: Vec<String> = Vec::new();
        let spans = table_spans(text);
        tbl_store.extend(spans.iter().map(|(st, en)| text[*st..*en].to_string()));
        let mut s = text.to_string();
        for (k, (st, en)) in spans.iter().enumerate().rev() {
            s = format!("{}\x07T{k}\x07{}", &s[..*st], &s[*en..]);
        }
        let mut img_store: Vec<String> = Vec::new();
        let mut raw_store: Vec<String> = Vec::new();
        // 表格单元管道转义先行占位（H0 全库无 &#124; 字面）
        s = s.replace("&#124;", "\x1b");
        // 数学体里的已展开宏先收拢回宏名（必须在实体化之前）。只对带账（`macro_uses`
        // 非空）的装配生效：B3.1 判官无账，md 已是展开态，收拢只会在宏名后紧跟字母时
        // 产出不可展开的粘连名（`\bKa`／`\nearh`），令 C 重放不回原 md。
        if !self.macro_uses.is_empty()
            && let Some(table) = crate::yuanwen::macros::active()
        {
            let mut midx = self.macro_use_idx;
            s = collapse_math_spans(&s, &table, &self.macro_uses, &mut midx);
            self.macro_use_idx = midx;
        }
        // 行内原始 HTML／自动链接先占位透传；文本实体**不预先解码**，按源文本
        // 统一实体化（`&#58;` → `&amp;#58;`、`&dash;` → `&amp;dash;`），C 单趟
        // unescape 后精确还原 md 源形态（`plain_text_fallback` 的 `&#58;` 防自动
        // 链接即靠此往返；解码成字面 `:`／`‐` 会改写 md 且令 H0' 多出字面字符）。
        s = stash_raw_html(&s, &mut raw_store);
        s = s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        s = stash_imgs(&s, &mut img_store);
        // 引注标记剥除——link_citations 确定性重生成
        s = strip_cite_markers(&s);
        // 注释引用 → 站点原始形
        s = {
            let chars = char_vec(&s);
            let n = chars.len();
            let mut out = String::new();
            let mut i = 0usize;
            while i < n {
                let is_note = i + 7 <= n
                    && chars[i] == '['
                    && chars[i + 1] == '^'
                    && chars[i + 2..i + 7] == ['n', 'o', 't', 'e', '-'];
                if is_note {
                    let mut j = i + 7;
                    while j < n && chars[j] != ']' && !py_isspace(chars[j]) {
                        j += 1;
                    }
                    if j < n && chars[j] == ']' && j > i + 7 {
                        let key = chars_to_string(&chars[i + 7..j]);
                        let pre = chars_to_string(&chars[i.saturating_sub(3)..i]);
                        let post = chars_to_string(&chars[j + 1..(j + 3).min(n)]);
                        let is_bare = pre.ends_with("^{[") && post.starts_with("]}");
                        out.push_str(&self.note_ref(&key, is_bare));
                        i = j + 1;
                        continue;
                    }
                }
                out.push(chars[i]);
                i += 1;
            }
            out
        };
        // 链接文字内的 `\[`/`\]` 是 ADR-0122 的方括号转义，不是 `\[…\]` 数学；
        // 先按标签就地占位，避免被 scan_stash_math 误判为显示公式。
        s = stash_label_brackets(&s);
        // 数学先占位——TeX 内的 _{x}/^{x} 不得被 sub/sup 规则改写
        let mut math_store: Vec<String> = Vec::new();
        s = scan_stash_math(&s, &mut math_store);
        // 反斜杠转义的字面尖括号（`\<`／`\>`，ADR-0121 表示层）：奇数个反斜杠时
        // 末个反斜杠是转义符，应消失；偶数时每两个是字面反斜杠。此处已在 `&<>`
        // 实体化之后、反斜杠占位之前，只看 `&lt;`／`&gt;` 前的连续反斜杠。
        s = collapse_escaped_angles(&s);
        // 正文层字面星/美元/反斜杠占位（数学占位之后）
        s = s.replace("\\\\", "\x12");
        s = s.replace("\\*", "\x01");
        s = replace_unescaped_dollar(&s);
        s = s.replace("\\#", "\x13");
        s = s.replace("\\.", "\x18");
        s = s.replace("\\+", "\x19");
        s = s.replace("\\-", "\x1a");
        // 归一器转义的字面下划线 / 反引号（ADR-0121：MD049、MD038）先占位，
        // 免得被 sub/sup 与代码跨度规则误读；星号解析后还原为字面字符。
        s = s.replace("\\_", "\x0b");
        s = s.replace("\\`", "\x0c");
        // 数学已占位：余下的 `\[`／`\]` 是字面方括号转义，`\@` 是防邮箱转义。
        s = s.replace("\\[", "\x1c");
        s = s.replace("\\]", "\x1d");
        s = s.replace("\\@", "\x1e");
        // 原生上/下标 Unicode 字形 → <sup>/<sub>
        s = self.unsubsup(&s, &SUP_REV, "sup");
        s = self.unsubsup(&s, &SUB_REV, "sub");
        // 链接（分类还原；页内锚/index.html 链接 C 本就丢弃 → 纯文本）
        s = LINK_SUB_RE
            .replace_all(&s, |c: &regex::Captures| self.link_replacement(c))
            .to_string();
        // sub/sup 记号 → 标签
        s = replace_supsub(&s, '_', "sub", crate::yuanwen::inline::sub_map());
        s = replace_supsub(&s, '^', "sup", crate::yuanwen::inline::sup_map());
        // 强调／粗体
        s = self.star_parse(&s);
        // 实体策略（按件位）
        if let Some(policy) = self.em_policy() {
            s = encode_outside_math(&s, Some(policy));
        }
        // 数学占位还原（$x$ → \(x\)；$$x$$ → \[x\]）；宏收拢已在实体化前的
        // `collapse_math_spans` 完成（按账收拢，不能在此再无条件 collapse）。
        for (idx, val) in math_store.iter().enumerate() {
            let val = val.clone();
            let rep = if let Some(body) = val.strip_prefix("$$") {
                let body = &body[..body.len().saturating_sub(2)];
                let naked = self
                    .math_forms
                    .as_ref()
                    .and_then(|f| f.get(self.math_idx))
                    .is_some_and(|x| x == "naked");
                self.math_idx += 1;
                if naked {
                    body.to_string()
                } else {
                    format!("\\[{body}\\]")
                }
            } else {
                let body = self.math_dollar_fix(&val[1..val.len() - 1]);
                // C 的 `restore_math_value` 对不带边界空白的单希腊命令（`\(\phi\)`）
                // 输出 `*φ*` 而非 `$…$`；md 源用 `$…$` 形态，故 R 逆向时给该形态补边界
                // 空白（`\( \phi \)`），C 重放后仍得 `$\phi$`（A2.3e 行内裁白后新出口）。
                let greek_cmd = body
                    .strip_prefix('\\')
                    .filter(|name| !name.is_empty() && name.chars().all(|c| c.is_ascii_alphabetic()))
                    .and_then(Self::greek_cp)
                    .is_some();
                if greek_cmd {
                    format!(r"\( {} \)", body)
                } else {
                    format!(r"\({}\)", body)
                }
            };
            s = s.replace(&format!("\x02{idx}\x02"), &rep);
        }
        s = s.replace('\x01', "*");
        s = s.replace('\x05', "$");
        s = s.replace('\x12', "\\");
        s = s.replace('\x13', "#");
        s = s.replace('\x18', ".");
        s = s.replace('\x19', "+");
        s = s.replace('\x1a', "-");
        s = s.replace('\x0b', "_");
        s = s.replace('\x0c', "`");
        s = s.replace('\x1c', "[");
        s = s.replace('\x1d', "]");
        s = s.replace('\x1e', "@");
        for (idx, tag) in tbl_store.iter().enumerate() {
            let table = crate::yuanwen::macros::active();
            let mut midx = self.macro_use_idx;
            let restored = table_restore(tag, table.as_deref(), &self.macro_uses, &mut midx);
            self.macro_use_idx = midx;
            s = s.replace(&format!("\x07T{idx}\x07"), &restored);
        }
        for (idx, tag) in img_store.iter().enumerate() {
            s = s.replace(&format!("\x03{idx}\x03"), tag);
        }
        for (idx, raw) in raw_store.iter().enumerate() {
            s = s.replace(&format!("\x1f{idx}\x1f"), raw);
        }
        s = s.replace('\x1b', "|");
        // 斜体希腊哨兵兜底
        let names = self.ital_names.clone();
        let ital = self.ital.clone();
        s = ITAL_SENT_RE
            .replace_all(&s, |c: &regex::Captures| {
                let k: usize = c[1].parse().unwrap_or(usize::MAX);
                if k < names.len() {
                    let (glyph, name) = &names[k];
                    if name == "em" {
                        format!("<{ital}>{glyph}</{ital}>")
                    } else {
                        format!("{}\\{name}{}", "\\(", "\\)")
                    }
                } else {
                    c[0].to_string()
                }
            })
            .to_string();
        s
    }
}

static PIPE_SEP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\s:|-]+$").unwrap());

fn split_pipe_cells(line: &str) -> Vec<String> {
    let chars = char_vec(line.trim());
    let mut parts: Vec<String> = Vec::new();
    let mut cur = String::new();
    for (idx, &c) in chars.iter().enumerate() {
        if c == '|' && (idx == 0 || chars[idx - 1] != '\\') {
            parts.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    parts.push(cur);
    if parts.first().is_some_and(|p| p.is_empty()) {
        parts.remove(0);
    }
    if parts.last().is_some_and(|p| p.is_empty()) {
        parts.pop();
    }
    parts.iter().map(|p| p.replace("\\|", "|")).collect()
}

fn is_pipe_sep(s: &str) -> bool {
    s.contains('-') && PIPE_SEP_RE.is_match(s.trim_matches('|'))
}

fn pipe_rows(body: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for ln in body.split('\n') {
        let s = ln.trim();
        if !s.starts_with('|') {
            continue;
        }
        if is_pipe_sep(s) {
            continue;
        }
        rows.push(split_pipe_cells(s));
    }
    rows
}

fn pipe_rows_collect(lines: &[String], mut i: usize) -> (Vec<Vec<String>>, usize, bool) {
    let mut rows = Vec::new();
    let mut saw = false;
    while i < lines.len() && lines[i].trim().starts_with('|') {
        let s = lines[i].trim();
        if is_pipe_sep(s) {
            saw = true;
        } else {
            rows.push(split_pipe_cells(s));
        }
        i += 1;
    }
    (rows, i, saw)
}

fn table_html(rows: &[Vec<String>], cap_md: Option<&str>, ra: &mut Reassembler) -> String {
    let mut trs = String::new();
    for r in rows {
        let cells: Vec<String> = r.iter().map(|c| ra.td(c)).collect();
        trs.push_str(&format!("<tr>{}</tr>", cells.concat()));
    }
    let cap = match cap_md {
        Some(c) => format!("<caption>{}</caption>", ra.inline_md_to_html(c)),
        None => String::new(),
    };
    format!("<table>{cap}{trs}</table>")
}

enum ListBlock {
    Table(Vec<Vec<String>>),
    Para(String),
}

struct ListItem {
    ordered: bool,
    text: String,
    blocks: Vec<ListBlock>,
}

fn indent_of(ln: &str) -> usize {
    ln.chars().count() - ln.trim_start().chars().count()
}

fn collect_list(lines: &[String], mut i: usize) -> (Vec<ListItem>, usize) {
    let mut items: Vec<ListItem> = Vec::new();
    let base_indent = indent_of(&lines[i]);
    while i < lines.len() {
        let ln = &lines[i];
        if ln.trim().is_empty() {
            let mut j = i;
            while j < lines.len() && lines[j].trim().is_empty() {
                j += 1;
            }
            if j < lines.len() && !items.is_empty() && indent_of(&lines[j]) > base_indent {
                let s2 = lines[j].trim().to_string();
                if s2.starts_with('|') {
                    let (rows, k, saw) = pipe_rows_collect(lines, j);
                    if saw && !rows.is_empty() {
                        items.last_mut().unwrap().blocks.push(ListBlock::Table(rows));
                        i = k;
                        continue;
                    }
                } else if !MD_LIST_RE.is_match(&lines[j]) {
                    items.last_mut().unwrap().blocks.push(ListBlock::Para(s2));
                    i = j + 1;
                    continue;
                }
            }
            break;
        }
        let Some(m) = MD_LIST_RE.captures(ln) else {
            break;
        };
        let ind = indent_of(ln);
        if ind < base_indent {
            break;
        }
        let marker = m.get(2).map(|x| x.as_str()).unwrap_or("");
        let ordered = marker.chars().next().is_some_and(|c| c.is_ascii_digit());
        items.push(ListItem {
            ordered,
            text: m.get(3).map(|x| x.as_str().to_string()).unwrap_or_default(),
            blocks: Vec::new(),
        });
        i += 1;
    }
    (items, i)
}

fn pubinfo_html(lines: &[String]) -> Option<String> {
    for ln in lines {
        let s = ln.trim();
        if s.starts_with("**First published") && s.ends_with("**") {
            return Some(format!("<div id=\"pubinfo\"><em>{}</em></div>", &s[2..s.len() - 2]));
        }
    }
    None
}

/// `^note-(?!1[5-9]\d\d\b|20\d\d\b)\S+$`（lookahead 手写）。
fn is_note_def_key(k: &str) -> bool {
    let Some(rest) = k.strip_prefix("note-") else {
        return false;
    };
    if rest.is_empty() || rest.chars().any(py_isspace) {
        return false;
    }
    let cs = char_vec(rest);
    if cs.len() >= 4
        && cs[0].is_ascii_digit()
        && cs[1].is_ascii_digit()
        && cs[2].is_ascii_digit()
        && cs[3].is_ascii_digit()
    {
        let y: u32 = cs[..4].iter().collect::<String>().parse().unwrap_or(0);
        let yearish = (1500..=1999).contains(&y) || (2000..=2099).contains(&y);
        let boundary = cs.get(4).is_none_or(|c| !c.is_alphanumeric() && *c != '_');
        if yearish && boundary {
            return false;
        }
    }
    true
}

pub(crate) fn is_block_start(ln: &str) -> bool {
    let s = ln.trim();
    s.is_empty()
        || s.starts_with('>')
        || s.starts_with('|')
        || MD_HEAD_RE.is_match(ln)
        || MD_DEF_RE.is_match(ln)
        || MD_LIST_RE.is_match(ln)
        || fullmatch(&PUBINFO_LINE_RE, s)
}

impl Reassembler {
    fn bib_ul_html(&mut self, defs: &[String]) -> String {
        let mut lis = String::new();
        for d in defs {
            lis.push_str(&format!("<li>{}</li>", self.inline_md_to_html(d)));
        }
        format!("<ul>{lis}</ul>")
    }

    fn list_html(&mut self, items: &[ListItem]) -> String {
        let tag = if items[0].ordered { "ol" } else { "ul" };
        let mut parts = String::new();
        for it in items {
            let mut body = self.inline_md_to_html(&it.text);
            for b in &it.blocks {
                match b {
                    ListBlock::Table(rows) => body.push_str(&table_html(rows, None, self)),
                    ListBlock::Para(p) => body.push_str(&self.inline_md_to_html(p)),
                }
            }
            parts.push_str(&format!("<li>{body}</li>"));
        }
        format!("<{tag}>{parts}</{tag}>")
    }

    /// md 全文 → 正文 HTML（`reassemble_article` 同式；title 恒 None）。
    pub fn run(&mut self, md: &str, authors: &[String], led: Option<&Value>) -> String {
        let authors: Vec<String> = authors.iter().filter(|a| !a.trim().is_empty()).cloned().collect();
        let get = |k: &str| led.and_then(|v| v.get(k));
        let greek = parse_char_list_map(get("greek"));
        let greek_ital = parse_char_list_map(get("greek_ital"));
        let (md2, names) = plan_ital_greek(md, greek.as_ref(), greek_ital.as_ref());
        self.ital_names = names;
        self.sup_pos = parse_char_list_map(get("sup_pos"));
        self.sup_idx.clear();
        self.bq = get("bq")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().map(|x| x.as_i64().unwrap_or(0)).collect());
        self.bq_idx = 0;
        self.pubinfo_done = false;
        self.photo_pre = get("photo_pre_h1")
            .map(|v| v.as_bool().unwrap_or(false) || v.as_i64().unwrap_or(0) != 0)
            .unwrap_or(false);
        self.caption_line.clear();
        self.greek = greek;
        self.greek_idx.clear();
        self.em = parse_char_str_map(get("entities"));
        self.note_forms = parse_note_forms(get("note_forms"));
        self.math_forms = get("math_forms")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect());
        self.math_dollars = parse_math_dollars(get("math_dollars"));
        self.math_idx = 0;
        self.links = parse_links(get("links"));
        self.links_used = vec![false; self.links.len()];
        self.link_idx = 0;
        self.note_idx = 0;
        self.note_seen.clear();
        self.macro_uses = get("macro_uses")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
            .unwrap_or_default();
        self.macro_use_idx = 0;
        self.ital = get("italics")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("em")
            .to_string();
        self.greek_form = get("greek_form").and_then(|v| v.as_str()).map(String::from);

        let mut lines: Vec<String> = md2.split('\n').map(String::from).collect();
        if self.photo_pre
            && let Some(k0) = lines.iter().position(|ln| ln.contains("!["))
        {
            let mut grp = vec![lines[k0].clone()];
            let mut j = k0 + 1;
            while j < lines.len() && lines[j].trim().is_empty() {
                j += 1;
            }
            let mut take = vec![k0];
            if j < lines.len()
                && lines[j].chars().count() <= 200
                && !lines[j].trim_start().starts_with('#')
                && !lines[j].trim_start().starts_with('|')
                && !fullmatch(&PUBINFO_LINE_RE, lines[j].trim())
                && !MD_LIST_RE.is_match(lines[j].trim())
            {
                grp.push(String::new());
                grp.push(lines[j].clone());
                take.push(j);
                self.caption_line = lines[j].clone();
            }
            let rest: Vec<String> = lines
                .iter()
                .enumerate()
                .filter(|(k, _)| !take.contains(k))
                .map(|(_, v)| v.clone())
                .collect();
            let mut newlines = grp;
            newlines.extend(rest);
            lines = newlines;
        }
        if !self.links.is_empty() {
            let mut infence = false;
            let mut new = Vec::with_capacity(lines.len());
            for ln in lines.drain(..) {
                if ln.trim_start().starts_with("```") {
                    infence = !infence;
                    new.push(ln);
                    continue;
                }
                if infence {
                    new.push(ln);
                } else {
                    new.push(self.restore_links(&ln));
                }
            }
            lines = new;
        }
        let mut bib_defs: Vec<String> = Vec::new();
        for ln in &lines {
            if let Some(c) = MD_DEF_RE.captures(ln) {
                let key = c.get(1).map(|m| m.as_str()).unwrap_or("");
                if !is_note_def_key(key) {
                    bib_defs.push(c.get(2).map(|m| m.as_str()).unwrap_or("").trim().to_string());
                }
            }
        }
        let mut bib_ul_emitted = false;
        let author_join = if authors.is_empty() {
            None
        } else {
            Some(format!("*{}*", authors.join(", ")))
        };
        let mut out: Vec<String> = Vec::new();
        let n = lines.len();
        let mut i = 0usize;
        while i < n {
            let ln = lines[i].clone();
            let stripped = ln.trim().to_string();
            if stripped.is_empty() {
                i += 1;
                continue;
            }
            if !self.pubinfo_done && fullmatch(&PUBINFO_LINE_RE, &stripped) {
                out.push(pubinfo_html(std::slice::from_ref(&stripped)).unwrap_or_default());
                self.pubinfo_done = true;
                i += 1;
                continue;
            }
            if fullmatch(&AUTHOR_LINE_RE, &stripped)
                && stripped != self.caption_line
                && (i <= 3 || author_join.as_ref().is_some_and(|j| *j == stripped))
            {
                i += 1;
                continue;
            }
            if let Some(m) = MD_HEAD_RE.captures(&ln) {
                let lv = m.get(1).map(|x| x.as_str().chars().count()).unwrap_or(1);
                let text = m.get(2).map(|x| x.as_str()).unwrap_or("").trim().to_string();
                if lv == 1 {
                    out.push(format!("<h1>{}</h1>", self.inline_md_to_html(&text)));
                    i += 1;
                    continue;
                }
                if text == "References（引用注释）" {
                    out.push("<h2>Bibliography</h2>".to_string());
                    i += 1;
                    let mut seen_note = false;
                    while i < n
                        && (lines[i].trim().is_empty()
                            || ((!seen_note) && (lines[i].starts_with("> ") || lines[i].trim() == ">")))
                    {
                        if lines[i].starts_with('>') {
                            seen_note = true;
                        }
                        i += 1;
                    }
                    while i < n {
                        let s2 = lines[i].trim().to_string();
                        if s2.is_empty() {
                            i += 1;
                            continue;
                        }
                        if s2.starts_with("> ") || s2 == ">" {
                            if s2.starts_with("> 原文参考文献已转为脚注引用") {
                                i += 1;
                                continue;
                            }
                            let mut q: Vec<String> = Vec::new();
                            while i < n && lines[i].starts_with('>') {
                                let seg = &lines[i][1..];
                                q.push(seg.strip_prefix(' ').unwrap_or(seg).to_string());
                                i += 1;
                            }
                            let bq = self.render_bq(&q, 0);
                            if !bq.is_empty() {
                                out.push(bq);
                            }
                            continue;
                        }
                        if let Some(mh) = MD_HEAD_RE.captures(&lines[i]) {
                            let lv2 = mh.get(1).map(|x| x.as_str().chars().count()).unwrap_or(1);
                            if lv2 <= 2 {
                                break;
                            }
                            let htxt = mh.get(2).map(|x| x.as_str()).unwrap_or("").trim().to_string();
                            if htxt == "References（引用注释）" {
                                out.push(format!("<h{lv2}>References</h{lv2}>"));
                                i += 1;
                                if !bib_defs.is_empty() && !bib_ul_emitted {
                                    out.push(self.bib_ul_html(&bib_defs));
                                    bib_ul_emitted = true;
                                }
                                continue;
                            }
                            out.push(format!("<h{lv2}>{}</h{lv2}>", self.inline_md_to_html(&htxt)));
                            i += 1;
                            continue;
                        }
                        if MD_DEF_RE.is_match(&lines[i]) {
                            i += 1;
                            continue;
                        }
                        if s2.starts_with('|') || MD_LIST_RE.is_match(&lines[i]) {
                            break;
                        }
                        out.push(format!("<p>{}</p>", self.inline_md_to_html(&s2)));
                        i += 1;
                    }
                    if !bib_defs.is_empty() && !bib_ul_emitted {
                        out.push(self.bib_ul_html(&bib_defs));
                        bib_ul_emitted = true;
                    }
                    continue;
                }
                if text.starts_with("Notes（原文脚注") {
                    i = n;
                    continue;
                }
                out.push(format!("<h{lv}>{}</h{lv}>", self.inline_md_to_html(&text)));
                i += 1;
                continue;
            }
            if stripped.starts_with('>') {
                let mut q: Vec<String> = Vec::new();
                while i < n && lines[i].starts_with('>') {
                    let seg = &lines[i][1..];
                    q.push(seg.strip_prefix(' ').unwrap_or(seg).to_string());
                    i += 1;
                }
                let bq = self.render_bq(&q, 0);
                if !bq.is_empty() {
                    out.push(bq);
                }
                continue;
            }
            if MD_DEF_RE.is_match(&ln) {
                i += 1;
                while i < n && !lines[i].trim().is_empty() {
                    i += 1;
                }
                continue;
            }
            if stripped.starts_with("```") {
                let mut j = i + 1;
                let mut buf: Vec<String> = Vec::new();
                while j < n && !lines[j].trim_start().starts_with("```") {
                    buf.push(lines[j].clone());
                    j += 1;
                }
                if j < n {
                    j += 1;
                }
                out.push(self.pre_html(&buf));
                i = j;
                continue;
            }
            if stripped.starts_with('|') {
                let start = i;
                let (rows, ni, saw_sep) = pipe_rows_collect(&lines, i);
                i = ni;
                if saw_sep {
                    out.push(table_html(&rows, None, self));
                } else {
                    let joined: Vec<&str> = lines[start..i].iter().map(|l| l.trim()).collect();
                    out.push(format!("<p>{}</p>", self.inline_md_to_html(&joined.join(" "))));
                }
                continue;
            }
            if MD_LIST_RE.is_match(&ln) {
                let (items, ni) = collect_list(&lines, i);
                i = ni;
                out.push(self.list_html(&items));
                continue;
            }
            let mut para = vec![stripped.clone()];
            i += 1;
            while i < n && !lines[i].trim().is_empty() && !is_block_start(&lines[i]) {
                para.push(lines[i].trim().to_string());
                i += 1;
            }
            let text = para.join(" ");
            let cap_ok = text.starts_with('*') && (!text.starts_with("**") || text.starts_with("***"));
            let cm = if cap_ok { CAPTION_MD_RE.captures(&text) } else { None };
            let mut j = i;
            while j < n && lines[j].trim().is_empty() {
                j += 1;
            }
            if let Some(cm) = cm
                && j < n
                && lines[j].trim_start().starts_with('|')
            {
                let cap = cm.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
                let (rows, ni, saw_sep) = pipe_rows_collect(&lines, j);
                i = ni;
                if saw_sep {
                    out.push(table_html(&rows, Some(&cap), self));
                    continue;
                }
                out.push(format!("<p>{}</p>", self.inline_md_to_html(&text)));
                let joined: Vec<&str> = lines[j..i].iter().map(|l| l.trim()).collect();
                out.push(format!("<p>{}</p>", self.inline_md_to_html(&joined.join(" "))));
                continue;
            }
            out.push(format!("<p>{}</p>", self.inline_md_to_html(&text)));
        }
        out.join("\n").replace("&#124;", "|")
    }
}

/// md 全文 → 正文 HTML（`assemble` 的 `ra.reassemble_article` 入口）。
pub fn reassemble_article(md: &str, authors: &[String], led: Option<&Value>) -> String {
    reassemble_with_misses(md, authors, led).0
}

/// 同 [`reassemble_article`]，并返回未消费的内部链接账条目（`link_misses`）。
pub fn reassemble_with_misses(md: &str, authors: &[String], led: Option<&Value>) -> (String, Vec<(String, String)>) {
    let mut ra = Reassembler::new();
    let html = ra.run(md, authors, led);
    let misses = ra.link_misses();
    (html, misses)
}

/// 同源求值：复刻 `convert_entry` 主链（`convert_from_parts` 同式）。
pub fn convert_from_parts(
    slug: &str,
    title: &str,
    authors: &[String],
    article_html: &str,
    notes_html: Option<&str>,
) -> String {
    let authors: Vec<&String> = authors.iter().filter(|a| !a.trim().is_empty()).collect();
    let article = yuanwen::strip_closed_comments(article_html);
    let (article, stash) = yuanwen::protect_cross_block_math(&article);
    let mut ctx = yuanwen::render::Ctx::new(slug);
    yuanwen::render::render_blocks(&yuanwen::extract_blocks_raw(&article), &mut ctx, false);
    let mut md = ctx.out.join("\n").trim().to_string();
    if !md.starts_with("# ") {
        md = format!("# {title}\n\n{md}");
    }
    md = yuanwen::drop_duplicate_h1(&md);
    if !authors.is_empty()
        && let Some(pos) = md.find("\n\n")
    {
        let joined: Vec<&str> = authors.iter().map(|s| s.as_str()).collect();
        md = format!("{}\n\n*{}*\n\n{}", &md[..pos], joined.join(", "), &md[pos + 2..]);
    }
    if let Some(nh) = notes_html {
        let note_defs = yuanwen::notes::convert_notes(nh, slug);
        if !note_defs.is_empty() {
            md.push_str("\n\n## Notes（原文脚注）\n\n");
            md.push_str(&note_defs.join("\n\n"));
        }
    }
    let keys = yuanwen::citations::build_cite_keys(&ctx.bib_entries, Some(slug), true);
    if !keys.is_empty() {
        let (linked, _markers, _used) = yuanwen::citations::link_citations(&md, &keys);
        md = linked;
        md.push_str("\n\n");
        md.push_str(
            &keys
                .iter()
                .map(|k| format!("[^{}]: {}", k.key, k.text))
                .collect::<Vec<_>>()
                .join("\n\n"),
        );
    }
    yuanwen::restore_cross_block_math(&md, &stash)
}

/// 文本层非 ASCII 按件实体策略回写；数学段与占位公式原样（`encode_outside_math`）。
fn encode_outside_math(s: &str, policy: Option<&HashMap<char, String>>) -> String {
    let Some(policy) = policy else {
        return s.to_string();
    };
    if policy.is_empty() {
        return s.to_string();
    }
    let chars = char_vec(s);
    let n = chars.len();
    let mut keep: Vec<String> = Vec::new();
    let mut out = String::new();
    let mut i = 0usize;
    while i < n {
        if chars[i] == '\\' && i + 1 < n && (chars[i + 1] == '(' || chars[i + 1] == '[') {
            let close = if chars[i + 1] == '(' { ')' } else { ']' };
            let mut k = i + 2;
            let mut end = None;
            while k < n {
                if chars[k] == close {
                    if k > i + 2 && chars[k - 1] == '\\' {
                        end = Some(k + 1);
                    }
                    break;
                }
                k += 1;
            }
            if let Some(e) = end {
                keep.push(chars_to_string(&chars[i..e]));
                out.push('\x04');
                out.push_str(&(keep.len() - 1).to_string());
                out.push('\x04');
                i = e;
                continue;
            }
        }
        if chars[i] == '\x02' {
            let mut k = i + 1;
            while k < n && chars[k].is_ascii_digit() {
                k += 1;
            }
            if k > i + 1 && k < n && chars[k] == '\x02' {
                keep.push(chars_to_string(&chars[i..=k]));
                out.push('\x04');
                out.push_str(&(keep.len() - 1).to_string());
                out.push('\x04');
                i = k + 1;
                continue;
            }
        }
        match policy.get(&chars[i]) {
            Some(v) => out.push_str(v),
            None => out.push(chars[i]),
        }
        i += 1;
    }
    for (i, v) in keep.iter().enumerate() {
        out = out.replace(&format!("\x04{i}\x04"), v);
    }
    out
}

/// 文档序预排斜体希腊宏名（`_plan_ital_greek` 同式）。
fn plan_ital_greek(
    md: &str,
    greek: Option<&HashMap<char, Vec<String>>>,
    greek_ital: Option<&HashMap<char, Vec<String>>>,
) -> (String, Vec<(char, String)>) {
    if greek.is_none() && greek_ital.is_none() {
        return (md.to_string(), Vec::new());
    }
    let chars = char_vec(md);
    let n = chars.len();
    let mut cnt: HashMap<char, usize> = HashMap::new();
    let mut ital_used: HashMap<char, usize> = HashMap::new();
    let mut names: Vec<(char, String)> = Vec::new();
    let mut out = String::new();
    let mut i = 0usize;
    while i < n {
        let c = chars[i];
        if i + 2 < n && chars[i] == '`' && chars[i + 1] == '`' && chars[i + 2] == '`' {
            let mut j = i + 3;
            let mut end = n;
            while j + 2 < n {
                if chars[j] == '`' && chars[j + 1] == '`' && chars[j + 2] == '`' {
                    end = j + 3;
                    break;
                }
                j += 1;
            }
            out.push_str(&chars_to_string(&chars[i..end]));
            i = end;
            continue;
        }
        if c == '`' {
            let mut k = i;
            while k < n && chars[k] == '`' {
                k += 1;
            }
            let run: String = chars[i..k].iter().collect();
            let run_len = k - i;
            let mut j = k;
            let mut end = n;
            while j + run_len <= n {
                if chars_to_string(&chars[j..j + run_len]) == run {
                    end = j + run_len;
                    break;
                }
                j += 1;
            }
            out.push_str(&chars_to_string(&chars[i..end]));
            i = end;
            continue;
        }
        if c == '\\' && i + 1 < n {
            out.push(chars[i]);
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if c == '$' {
            if i + 1 < n && chars[i + 1] == '$' {
                if let Some(j) = display_end(&chars, i + 2) {
                    let seg: String = chars[i + 2..j].iter().collect();
                    for m in MATH_GREEK_RE.find_iter(&seg) {
                        let tok = m.as_str().replace('\\', "");
                        if let Some(cp) = Reassembler::greek_cp(&tok) {
                            let k = *cnt.get(&cp).unwrap_or(&0);
                            cnt.insert(cp, k + 1);
                        }
                    }
                    out.push_str(&chars_to_string(&chars[i..j + 2]));
                    i = j + 2;
                    continue;
                }
            } else if let Some(j) = inline_end(&chars, i + 1) {
                let seg: String = chars[i + 1..j].iter().collect();
                for m in MATH_GREEK_RE.find_iter(&seg) {
                    let tok = m.as_str().replace('\\', "");
                    if let Some(cp) = Reassembler::greek_cp(&tok) {
                        let k = *cnt.get(&cp).unwrap_or(&0);
                        cnt.insert(cp, k + 1);
                    }
                }
                out.push_str(&chars_to_string(&chars[i..j + 1]));
                i = j + 1;
                continue;
            }
            out.push(c);
            i += 1;
            continue;
        }
        if c == '*' {
            let rest = chars_to_string(&chars[i..]);
            let mut matched = false;
            for re in [&*STAR3_PREFIX_RE, &*STAR2_PREFIX_RE] {
                if let Some(m) = re.find(&rest)
                    && m.start() == 0
                {
                    out.push_str(m.as_str());
                    i += m.as_str().chars().count();
                    matched = true;
                    break;
                }
            }
            if matched {
                continue;
            }
            if let Some(m) = STAR1_PREFIX_RE.captures(&rest)
                && m.get(0).is_some_and(|g| g.start() == 0)
            {
                let inner = m.get(1).map(|g| g.as_str().trim().to_string()).unwrap_or_default();
                let inner_chars: Vec<char> = inner.chars().collect();
                if inner_chars.len() == 1
                    && GREEK_REV.contains_key(&inner_chars[0])
                    && !GREEK_C_DEFER.contains(&inner.as_str())
                {
                    let cp = inner_chars[0];
                    let seq = greek.and_then(|g| g.get(&cp));
                    let k = *cnt.get(&cp).unwrap_or(&0);
                    cnt.insert(cp, k + 1);
                    let ilist = greek_ital.and_then(|g| g.get(&cp));
                    let k2 = *ital_used.get(&cp).unwrap_or(&0);
                    ital_used.insert(cp, k2 + 1);
                    let mut nm = ilist.and_then(|v| v.get(k2)).filter(|s| !s.is_empty()).cloned();
                    if nm.is_none() {
                        nm = seq
                            .and_then(|v| v.get(k))
                            .filter(|s| !s.is_empty())
                            .cloned()
                            .or_else(|| GREEK_REV.get(&cp).map(|s| s.to_string()));
                    }
                    if let Some(nm) = nm {
                        names.push((cp, nm));
                        out.push_str(&format!("*\x15{}\x15*", names.len() - 1));
                        i += m.get(0).map(|g| g.as_str().chars().count()).unwrap_or(0);
                        continue;
                    }
                }
                out.push_str(m.get(0).map(|g| g.as_str()).unwrap_or(""));
                i += m.get(0).map(|g| g.as_str().chars().count()).unwrap_or(0);
                continue;
            }
            out.push(c);
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    (out, names)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("仓库根")
            .to_path_buf()
    }

    fn read(p: &std::path::Path) -> String {
        std::fs::read_to_string(p).unwrap_or_else(|e| panic!("读 {} 失败：{e}", p.display()))
    }

    /// ADR-0122：Related Entries／条目交叉引用的目标串由转换链统一本地化，
    /// reassemble 的 Python parity 只比链接文字与文档结构，不比链接目标。
    fn strip_link_targets(s: &str) -> String {
        regex::Regex::new(r"\[([^\[\]]*)\]\([^)]*\)")
            .unwrap()
            .replace_all(s, "$1")
            .to_string()
    }

    /// 073-A2.3c：把奇数个反斜杠后的 `<`／`>` 还原为裸字符（`\<`→`<`，`\\<` 不动）。
    /// 用于把"字面尖括号转义"这一已批准表示层变更从 parity 判据中摘除。
    fn unescape_literal_angles(s: &str) -> String {
        let chars: Vec<char> = s.chars().collect();
        let mut out = String::with_capacity(s.len());
        let mut i = 0usize;
        while i < chars.len() {
            if chars[i] == '\\' {
                let mut j = i;
                while j < chars.len() && chars[j] == '\\' {
                    j += 1;
                }
                let n = j - i;
                if j < chars.len() && (chars[j] == '<' || chars[j] == '>') && n % 2 == 1 {
                    out.extend(std::iter::repeat_n('\\', n - 1));
                    out.push(chars[j]);
                    i = j + 1;
                    continue;
                }
                out.extend(std::iter::repeat_n('\\', n));
                i = j;
                continue;
            }
            out.push(chars[i]);
            i += 1;
        }
        out
    }

    /// 073-A2.3e：行内 `$…$` 边界空白归一（保留 TeX 控制空格 `\ `）。
    /// 把已批准的转换器边界裁白规则从 Python 夹具 parity 中摘除；其余差异照判。
    fn normalize_inline_math_ws(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for line in s.split_inclusive('\n') {
            let (body, nl) = match line.strip_suffix('\n') {
                Some(b) => (b, "\n"),
                None => (line, ""),
            };
            let b = body.as_bytes();
            let mut i = 0usize;
            let mut last = 0usize;
            while i < b.len() {
                if b[i] == b'\\' {
                    i += 1;
                    if i < b.len() {
                        i += body[i..].chars().next().map_or(1, |c| c.len_utf8());
                    }
                    continue;
                }
                if b[i] == b'$' && !(i + 1 < b.len() && b[i + 1] == b'$') {
                    let mut j = i + 1;
                    let mut close = None;
                    while j < b.len() {
                        if b[j] == b'\\' {
                            j += 1;
                            if j < b.len() {
                                j += body[j..].chars().next().map_or(1, |c| c.len_utf8());
                            }
                            continue;
                        }
                        if b[j] == b'$' {
                            close = Some(j);
                            break;
                        }
                        j += body[j..].chars().next().map_or(1, |c| c.len_utf8());
                    }
                    if let Some(c) = close {
                        out.push_str(&body[last..i + 1]);
                        out.push_str(crate::yuanwen::inline::trim_math_boundary_ws(&body[i + 1..c]));
                        out.push('$');
                        i = c + 1;
                        last = i;
                        continue;
                    }
                }
                i += body[i..].chars().next().map_or(1, |c| c.len_utf8());
            }
            out.push_str(&body[last..]);
            out.push_str(nl);
        }
        out
    }

    fn assert_same(label: &str, got: &str, want: &str) {
        let got = strip_link_targets(got);
        let want = strip_link_targets(want);
        if got == want {
            return;
        }
        let a = char_vec(&got);
        let b = char_vec(&want);
        let mut i = 0;
        while i < a.len() && i < b.len() && a[i] == b[i] {
            i += 1;
        }
        let ctx = |v: &[char]| -> String {
            let s = i.saturating_sub(50);
            let e = (i + 110).min(v.len());
            v[s..e].iter().collect()
        };
        panic!(
            "{label} 不等：len {} vs {}，首差 @{i}\nrust: {:?}\npython: {:?}",
            a.len(),
            b.len(),
            ctx(&a),
            ctx(&b)
        );
    }

    #[test]
    fn escaped_literal_angles_roundtrip() {
        let md = "# T\n\npast \\<propositions\\> cannot change\n";
        let html = reassemble_article(md, &[], None);
        assert!(html.contains("past &lt;propositions&gt; cannot"), "html={html}");
        let md2 = convert_from_parts("t", "T", &[], &html, None);
        assert_eq!(md2.trim_end(), md.trim_end(), "md2={md2}");
    }

    #[test]
    fn quote_leading_blank_and_container_roundtrip() {
        // qualia-inverted 判例：引块前导空行紧贴列表时，不得把 `<br />` 与容器
        // 边界各发一个 `>`；单/双空行在列表前都应保持原运行长。
        for md in ["# T\n\n> intro\n>\n> * x\n", "# T\n\n>\n> intro\n>\n> * x\n"] {
            let html = reassemble_article(md, &[], None);
            let md2 = convert_from_parts("t", "T", &[], &html, None);
            let md2 = crate::yuanwen::normalize::normalize_markdown(&md2);
            assert_eq!(md2.trim_end(), md.trim_end(), "md={md:?}\nhtml={html:?}");
        }
    }

    #[test]
    fn lone_marker_lines_roundtrip() {
        // 孤立行尾标记＝空列表项（en 盘面 `*`／`5.` 即此形）：R 认列表项，
        // C 回写标记，normalize 归一到 `*`／`1.`（dharmakiirti、continuum 判例）。
        for (md, want) in [
            ("# T\n\na\n", "# T\n\na\n"),
            ("# T\n\na\n\n*\n\nb\n", "# T\n\na\n\n*\n\nb\n"),
            ("# T\n\na\n\n1.\n\nb\n", "# T\n\na\n\n1.\n\nb\n"),
            // 引块内空行：单空行紧邻列表是规范形（双空行已在语料规范化中重转为单）。
            ("# T\n\n> a\n>\n> 1. b\n", "# T\n\n> a\n>\n> 1. b\n"),
            ("# T\n\n> a\n>\n> b\n", "# T\n\n> a\n>\n> b\n"),
        ] {
            let html = reassemble_article(md, &[], None);
            let md2 = convert_from_parts("t", "T", &[], &html, None);
            let md2 = crate::yuanwen::normalize::normalize_markdown(&md2);
            assert_eq!(md2.trim_end(), want.trim_end(), "md={md:?}\nhtml={html:?}\nmd2={md2:?}");
        }
        let md = "# T\n\na\n\n\\*\n\nb\n\n5\\.\n\nc\n";
        let html = reassemble_article(md, &[], None);
        let md2 = convert_from_parts("t", "T", &[], &html, None);
        assert_eq!(md2.trim_end(), md.trim_end(), "html={html}\nmd2={md2}");
    }

    #[test]
    fn math_ampersand_roundtrip() {
        let md = "# T\n\nSo we know $R^{+}(a,d)\\mathbin{\\&} Rdb$. Now since $R$ is 1-1.\n";
        let html = reassemble_article(md, &[], None);
        let md2 = convert_from_parts("t", "T", &[], &html, None);
        assert_eq!(md2.trim_end(), md.trim_end(), "md2={md2}");
        // 同段两处 `\&`（一处带方括号）是 frege-theorem 的失败形态。
        let md = "# T\n\nfrom $R^{*}(a,b)$ that $\\exists z[R^{+}(a,z)\\mathbin{\\&} Rzb]$. So call it ‘$d$’. So we know $R^{+}(a,d)\\mathbin{\\&} Rdb$. Done.\n";
        let html = reassemble_article(md, &[], None);
        let md2 = convert_from_parts("t", "T", &[], &html, None);
        assert_eq!(md2.trim_end(), md.trim_end(), "md2={md2}");
    }

    #[test]
    fn escaped_brackets_in_link_label_stay_literal() {
        let md = "# Alpha\n\n[Galen](../g/galen.md) | [Ibn Sina \\[Avicenna\\]](../i/ibn-sina.md)\n";
        let html = reassemble_article(md, &[], None);
        assert!(html.contains("Ibn Sina [Avicenna]"), "html={html}");
        assert!(!html.contains("$$Avicenna$$"), "html={html}");
    }

    #[test]
    fn escaped_punct_is_tight_for_emphasis() {
        // femapproach-prag-cont 判例：`*\_Meets_OncoMouse*` 的星号紧贴 `\_` 占位符。
        for md in [
            "# T\n\nx *\\_Meets_OncoMouse* y\n",
            "# T\n\nx *\\_A* y\n",
            "# T\n\nx *A* y\n",
            "# T\n\nx \\_A y\n",
        ] {
            let html = reassemble_article(md, &[], None);
            println!("MD {:?} -> {:?}", md, html);
        }
        let md = "# T\n\nx *\\_Meets_OncoMouse* y\n";
        let html = reassemble_article(md, &[], None);
        assert!(html.contains("<em>_Meets_OncoMouse</em>"), "html={html}");
    }

    #[test]
    fn table_literal_dollars_roundtrip() {
        // dutch-book 的 `$\$0$`（行内数学体内字面美元）与 epistemology-bayesian
        // 表内嵌套 `\(…\)` 的 `$…$`。
        for md in [
            "# T\n\n<table class=\"x\"> <tr> <td colspan=\"2\">$\\$0$</td> </tr> </table>\n",
            "# T\n\n<table class=\"x\"> <tr> <td></td> <th>buy “win $100 if \\(\\neg A\\) is true” at $30</th> </tr> </table>\n",
        ] {
            let html = reassemble_article(md, &[], None);
            crate::yuanwen::table::set_special_tables_html(true);
            let md2 = convert_from_parts("t", "T", &[], &html, None);
            crate::yuanwen::table::set_special_tables_html(false);
            let md2 = crate::yuanwen::normalize::normalize_markdown(&md2);
            assert_eq!(md2.trim_end(), md.trim_end(), "md={md:?}\nhtml={html:?}\nmd2={md2:?}");
        }
    }

    #[test]
    fn issue69_roundtrip_families() {
        // issue #69（2026-12-24）：自动链接还原文字 URL、实体不预解码、单希腊命令补边界
        // 空白、上下标内 ASCII 字符实体化；与全库 B3.1 1877/0 同型的最小回归。
        for md in [
            "# T\n\nsee <https://example.org/a> and <www.example.org>.\n",
            "# T\n\nURL = <https&#58;//example.org/x>.\n",
            "# T\n\nif a conclusion $\\phi$ follows.\n",
            "# T\n\nabout 10<sup>9</sup> bits and *x*<sup>−1</sup> = 0.\n",
            "# T\n\ncofinality <sup>cf(δ)</sup> is fixed.\n",
        ] {
            let html = reassemble_article(md, &[], None);
            crate::yuanwen::table::set_special_tables_html(true);
            crate::yuanwen::inline::set_supsub_html(true);
            let md2 = convert_from_parts("t", "T", &[], &html, None);
            crate::yuanwen::table::set_special_tables_html(false);
            crate::yuanwen::inline::set_supsub_html(false);
            let md2 = crate::yuanwen::normalize::normalize_markdown(&md2);
            assert_eq!(md2.trim_end(), md.trim_end(), "md={md:?}\nhtml={html:?}\nmd2={md2:?}");
        }
    }

    #[test]
    fn raw_special_table_keeps_attributes() {
        let md = "# Alpha\n\nCaption paragraph.\n\n<table class=\"smaller\"> <thead> <tr> <td></td> <th>H</th> </tr> </thead> <tbody> <tr> <td>a</td> <td>b</td> </tr> </tbody> </table>\n";
        let html = reassemble_article(md, &[], None);
        assert!(html.contains("<table class=\"smaller\">"), "html={html}");
        crate::yuanwen::table::set_special_tables_html(true);
        let md2 = convert_from_parts("alpha", "Alpha", &[], &html, None);
        crate::yuanwen::table::set_special_tables_html(false);
        assert!(md2.contains("<table class=\"smaller\">"), "md2={md2}");
    }

    #[test]
    fn reassemble_matches_python_fixtures() {
        let dir = repo_root().join("state").join("t056-ra-fixtures");
        if !dir.exists() {
            eprintln!("跳过：无 state/t056-ra-fixtures（本地生成，不入库）");
            return;
        }
        for slug in [
            "leucippus",
            "david",
            "evolution",
            "incommensurability",
            "algebra",
            "anaphora",
            "action",
            "feminist-science",
            "friedrich-lange",
            "nonwellfounded-set-theory",
            "plato-ethics",
            "realism",
        ] {
            let md0 = read(&dir.join(format!("{slug}.md0")));
            let meta: Value = serde_json::from_str(&read(&dir.join(format!("{slug}.meta.json")))).expect("meta");
            let authors: Vec<String> = meta["authors"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                .unwrap_or_default();
            let title = meta["title"].as_str().unwrap_or(slug);
            let notes_path = dir.join(format!("{slug}.notes.html"));
            let notes = if notes_path.exists() {
                Some(read(&notes_path))
            } else {
                None
            };
            let ledger: Value = serde_json::from_str(&read(&dir.join(format!("{slug}.ledger.json")))).expect("ledger");

            let got_plain = reassemble_article(&md0, &authors, None);
            let want_plain = read(&dir.join(format!("{slug}.article.plain.html")));
            assert_same(&format!("{slug} 无账正文"), &got_plain, &want_plain);
            let got_md2 = convert_from_parts(slug, title, &authors, &got_plain, notes.as_deref());
            // 073-A2.3c／A2.3e：夹具为 Python 历史输出（oracle 不可写，不重录）。本次规则
            // 使字面尖括号以 `\<`/`\>` 表示、行内 `$…$` 边界空白归一，两侧归一后再严格比。
            let want_md2 = normalize_inline_math_ws(&unescape_literal_angles(&read(
                &dir.join(format!("{slug}.md2.plain.txt")),
            )));
            assert_same(
                &format!("{slug} 无账 md2"),
                &normalize_inline_math_ws(&unescape_literal_angles(&got_md2)),
                &want_md2,
            );

            let got_led = reassemble_article(&md0, &authors, Some(&ledger));
            let want_led = read(&dir.join(format!("{slug}.article.led.html")));
            assert_same(&format!("{slug} 带账正文"), &got_led, &want_led);
            let got_md2 = convert_from_parts(slug, title, &authors, &got_led, notes.as_deref());
            let want_md2 = normalize_inline_math_ws(&unescape_literal_angles(&read(
                &dir.join(format!("{slug}.md2.led.txt")),
            )));
            assert_same(
                &format!("{slug} 带账 md2"),
                &normalize_inline_math_ws(&unescape_literal_angles(&got_md2)),
                &want_md2,
            );
        }
    }
}
