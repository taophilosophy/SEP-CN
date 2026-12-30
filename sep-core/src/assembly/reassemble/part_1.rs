//! `assembly/reassemble.rs` 子模块 part_1（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) static MD_HEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{1,6})\s+(.*?)\s*$").unwrap());

pub(crate) static MD_DEF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)^\[\^([^\]\s]+)\]:(.*)$").unwrap());

pub(crate) static MD_LIST_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*)([-*+]|\d+[.])(?:\s+(.*))?$").unwrap());

pub(crate) static OL_ITEM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d+)\.(?:\s+(.*))?$").unwrap());

pub(crate) static UL_ITEM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[-*+](?:\s+(.*))?$").unwrap());

pub(crate) static PUBINFO_LINE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\*\*First published[^*]*\*\*").unwrap());

pub(crate) static HEAD_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*#{1,6}\s").unwrap());

pub(crate) static AUTHOR_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\*[^*]+\*$").unwrap());

pub(crate) static CAPTION_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\*[^*\n]").unwrap());

pub(crate) static MK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?:>\s*)*\d+[.)] ").unwrap());

pub(crate) static MD_TEXT_LINK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[((?:[^\[\]]|\[[^\[\]]*\])*)\]\((?:[^()\s]|\([^()]*\))*\)").unwrap());

pub(crate) static LINK_SUB_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[((?:[^\[\]]|\[[^\[\]]*\])*)\]\(((?:[^()\s]|\([^()]*\))*)\)").unwrap());

pub(crate) static IMG_ASSETS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A\.\./assets/[A-Za-z0-9-]+/([A-Za-z0-9._%+-]+)\z").unwrap());

pub(crate) static NOTE_MD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\Anotes\.html#note-(.+)\z").unwrap());

pub(crate) static SLUG_MD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A([A-Za-z0-9_-]+)\.([A-Za-z0-9_-]+)\.md\z").unwrap());

pub(crate) static BARE_HTML_FRAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[A-Za-z0-9._-]+\.html#.+\z").unwrap());

pub(crate) static MD_URL_MD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[a-z0-9_-]+(\.[A-Za-z0-9_-]+)*\.md\z").unwrap());

pub(crate) static MD_URL_HTML_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[A-Za-z0-9._-]+\.html(#.+)?\z").unwrap());

pub(crate) static GREEK_WORD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[A-Za-z\u{0370}-\u{03FF}]+\z").unwrap());

pub(crate) static ITAL_SENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x15(\d+)\x15").unwrap());

pub(crate) static CAPTION_MD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)\A\*(.+)\*\z").unwrap());

pub(crate) static STRIP_SUP_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\A<sup>\s*\[(.*)\]\s*</sup>\z").unwrap());

pub(crate) static STAR3_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*\*\*([^*\n]+)\*\*\*").unwrap());

pub(crate) static STAR2_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*\*([^*\n]+)\*\*").unwrap());

pub(crate) static STAR1_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\*([^*\n]+)\*").unwrap());

pub(crate) static NEST_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^>(?:\s|$)").unwrap());

pub(crate) static STRIP_IMG_SRC_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)(<img\b[^>]*\ssrc=")\.\./assets/[a-z0-9-]+/"#).unwrap());

pub(crate) static MATH_GREEK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\\([A-Za-z]+)|[\u{0370}-\u{03FF}]").unwrap());

pub(crate) static CITE_ANY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\^[^\]]*\]").unwrap());

pub(crate) static VIS_NUM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\d+\]").unwrap());

pub(crate) static DOLLAR_SPAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$[^$]*\$").unwrap());

pub(crate) static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

pub(crate) static RAW_SPAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->|<[^<>\n]*>").unwrap());

pub(crate) static AUTOLINK_URI_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[A-Za-z][A-Za-z0-9+.-]{1,31}:[^\s<>]*\z").unwrap());

pub(crate) static AUTOLINK_WWW_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\Awww\.[^\s<>]+\z").unwrap());

pub(crate) static AUTOLINK_EMAIL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[A-Za-z0-9.!#$%&'*+/=?^_`{|}~-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)+\z").unwrap());

pub(crate) static RAW_HTML_TAG_RE: LazyLock<Regex> = LazyLock::new(|| {
    // 按 CommonMark 行内 HTML 标签文法：属性名须以 [A-Za-z_:] 开头、只能含
    // [A-Za-z0-9_.:-]，属性值须合法引号/无空白；不能用宽松的 `\s[^<>]*`，
    // 否则 `<this very thought won’t make me famous>`、`<an organ’s>` 这类
    // 含弯引号的字面文本会被误当标签吞掉（action／aristotle-psychology 判例）。
    Regex::new(
        r#"(?is)\A(?:[a-z][a-z0-9-]*(?:\s+[a-z_:][a-z0-9_.:-]*(?:\s*=\s*(?:[^"'=<>`\x00-\x20]+|'[^']*'|"[^"]*"))?)*\s*/?|/[a-z][a-z0-9-]*\s*)\z"#,
    )
    .unwrap()
});

pub(crate) fn html_escape_text(s: &str) -> String {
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
pub(crate) fn push_raw_text(out: &mut String, text: &str, map: Option<&HashMap<char, char>>, store: &mut Vec<String>) {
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

pub(crate) fn stash_raw_html(s: &str, store: &mut Vec<String>) -> String {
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

pub(crate) fn collapse_body(
    body: &str,
    table: &crate::yuanwen::macros::MacroTable,
    uses: &[String],
    idx: &mut usize,
) -> String {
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
pub(crate) fn collapse_math_spans(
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
pub(crate) fn collapse_escaped_angles(s: &str) -> String {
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
pub(crate) fn stash_label_brackets(s: &str) -> String {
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

pub(crate) static LEAD_BQ_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:>\s*)+").unwrap());

pub(crate) static LEAD_MARK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:\d+|[a-z]{1,3})[.)]|^[-+]").unwrap());

/// 记号内文 → H0 实体拼写（`reassemble.py` SUPSUB_ENT 同表）。
pub(crate) static SUPSUB_ENT: LazyLock<HashMap<char, &'static str>> = LazyLock::new(|| {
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

pub(crate) static GREEK_UNI_MAP: LazyLock<HashMap<&'static str, char>> =
    LazyLock::new(|| crate::yuanwen::inline::greek_uni().iter().copied().collect());

pub(crate) static GREEK_REV: LazyLock<HashMap<char, &'static str>> = LazyLock::new(|| {
    let mut m: HashMap<char, &'static str> = HashMap::new();
    for (name, cp) in crate::yuanwen::inline::greek_uni() {
        m.entry(*cp).or_insert(name);
    }
    m
});

pub(crate) const GREEK_C_DEFER: [&str; 5] = ["Delta", "mu", "Omega", "Sigma", "Lambda"];

pub(crate) fn rev_pref_ascii(mp: &HashMap<char, char>) -> HashMap<char, char> {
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

pub(crate) static SUP_REV: LazyLock<HashMap<char, char>> =
    LazyLock::new(|| rev_pref_ascii(crate::yuanwen::inline::sup_map()));

pub(crate) static SUB_REV: LazyLock<HashMap<char, char>> =
    LazyLock::new(|| rev_pref_ascii(crate::yuanwen::inline::sub_map()));

pub(crate) fn fullmatch(re: &Regex, s: &str) -> bool {
    re.find(s).is_some_and(|m| m.start() == 0 && m.end() == s.len())
}

pub(crate) fn byte_to_char(s: &str, b: usize) -> usize {
    s[..b].chars().count()
}

pub(crate) fn sha1_16(s: &str) -> String {
    let mut h = Sha1::new();
    h.update(s.as_bytes());
    let d = h.finalize();
    let hex: String = d.iter().map(|b| format!("{b:02x}")).collect();
    hex[..16].to_string()
}
