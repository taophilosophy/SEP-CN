//! 行内 HTML → Markdown（自 `tools/yuanwen.py::inline_to_md` 迁移）。
//!
//! 与父模块的块切分共用占位符约定：`\x00N\x00` 数学、`\x14N\x14` 显示环境、
//! `\x07N\x07` 代码、`\x00TN\x00` 嵌套表（本阶段暂不处理嵌套表）。

use crate::html_entities::unescape;
use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use super::wrap_naked_envs;

thread_local! {
    /// 归一模式下，无法用 Unicode 下标/上标表示的 sub/sup 保留 HTML；
    /// 默认关闭以保持既有转换字节。
    static SUPSUB_HTML: Cell<bool> = const { Cell::new(false) };
    /// 写盘链上下文：Some(root) 时，本地缺失目标的 SEP 条目链接按 ADR-0128
    /// 逐个按引用标题判定；None 时保持旧行为（纯行内单测／旧夹具）。
    static LOCAL_ENTRY_ROOT: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    static LOCAL_TITLE_INDEX: RefCell<Option<(PathBuf, HashMap<String, String>)>> =
        const { RefCell::new(None) };
}

/// `entry_slug`／判官写盘链的作用域守卫；Drop 清除 thread-local 上下文。
pub struct LocalEntriesScope;

impl Drop for LocalEntriesScope {
    fn drop(&mut self) {
        LOCAL_ENTRY_ROOT.with(|r| *r.borrow_mut() = None);
    }
}

pub fn enter_local_entries(root: &Path) -> LocalEntriesScope {
    LOCAL_ENTRY_ROOT.with(|r| *r.borrow_mut() = Some(root.to_path_buf()));
    LocalEntriesScope
}

pub fn set_supsub_html(on: bool) {
    SUPSUB_HTML.with(|v| v.set(on));
}

fn supsub_html() -> bool {
    SUPSUB_HTML.with(Cell::get)
}

pub(crate) const BR_MARK: &str = "\x00BRL\x00";
const O_EM: char = '\x08';
const C_EM: char = '\x0e';
const O_ST: char = '\x0f';
const C_ST: char = '\x10';

static LOWER_SPAN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<span\s+class="lower"\s*>|</span\s*>"#).unwrap());
static MATH_SLOT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x00(\d+)\x00").unwrap());
static HREF_HTML_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-zA-Z0-9][a-zA-Z0-9._-]*\.html$").unwrap());

static SUP_MAP: LazyLock<HashMap<char, char>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    for (k, v) in [
        ('0', '⁰'),
        ('1', '¹'),
        ('2', '²'),
        ('3', '³'),
        ('4', '⁴'),
        ('5', '⁵'),
        ('6', '⁶'),
        ('7', '⁷'),
        ('8', '⁸'),
        ('9', '⁹'),
        ('+', '⁺'),
        ('-', '⁻'),
        ('−', '⁻'),
        ('=', '⁼'),
        ('(', '⁽'),
        (')', '⁾'),
        ('n', 'ⁿ'),
        ('i', 'ⁱ'),
        ('a', 'ᵃ'),
        ('b', 'ᵇ'),
        ('c', 'ᶜ'),
        ('d', 'ᵈ'),
        ('e', 'ᵉ'),
        ('f', 'ᶠ'),
        ('g', 'ᵍ'),
        ('h', 'ʰ'),
        ('j', 'ʲ'),
        ('k', 'ᵏ'),
        ('l', 'ˡ'),
        ('m', 'ᵐ'),
        ('o', 'ᵒ'),
        ('p', 'ᵖ'),
        ('r', 'ʳ'),
        ('s', 'ˢ'),
        ('t', 'ᵗ'),
        ('u', 'ᵘ'),
        ('v', 'ᵛ'),
        ('w', 'ʷ'),
        ('x', 'ˣ'),
        ('y', 'ʸ'),
        ('z', 'ᶻ'),
        ('A', 'ᴬ'),
        ('B', 'ᴮ'),
        ('D', 'ᴰ'),
        ('E', 'ᴱ'),
        ('G', 'ᴳ'),
        ('H', 'ᴴ'),
        ('I', 'ᴵ'),
        ('J', 'ᴶ'),
        ('K', 'ᴷ'),
        ('L', 'ᴸ'),
        ('M', 'ᴹ'),
        ('N', 'ᴺ'),
        ('O', 'ᴼ'),
        ('P', 'ᴾ'),
        ('R', 'ᴿ'),
        ('T', 'ᵀ'),
        ('U', 'ᵁ'),
        ('V', 'ⱽ'),
        ('W', 'ᵂ'),
        ('α', 'ᵅ'),
        ('β', 'ᵝ'),
        ('γ', 'ᵞ'),
        ('δ', 'ᵟ'),
        ('ε', 'ᵋ'),
        ('θ', 'ᶿ'),
        ('ι', 'ᶥ'),
        ('φ', 'ᶲ'),
        ('π', 'ᵠ'),
    ] {
        m.insert(k, v);
    }
    m
});

static SUB_MAP: LazyLock<HashMap<char, char>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    for (k, v) in [
        ('0', '₀'),
        ('1', '₁'),
        ('2', '₂'),
        ('3', '₃'),
        ('4', '₄'),
        ('5', '₅'),
        ('6', '₆'),
        ('7', '₇'),
        ('8', '₈'),
        ('9', '₉'),
        ('+', '₊'),
        ('-', '₋'),
        ('−', '₋'),
        ('=', '₌'),
        ('(', '₍'),
        (')', '₎'),
        ('a', 'ₐ'),
        ('e', 'ₑ'),
        ('h', 'ₕ'),
        ('i', 'ᵢ'),
        ('j', 'ⱼ'),
        ('k', 'ₖ'),
        ('l', 'ₗ'),
        ('m', 'ₘ'),
        ('n', 'ₙ'),
        ('o', 'ₒ'),
        ('p', 'ₚ'),
        ('r', 'ᵣ'),
        ('s', 'ₛ'),
        ('t', 'ₜ'),
        ('u', 'ᵤ'),
        ('v', 'ᵥ'),
        ('x', 'ₓ'),
        ('β', 'ᵦ'),
        ('γ', 'ᵧ'),
        ('ρ', 'ᵨ'),
        ('φ', 'ᵩ'),
        ('χ', 'ᵪ'),
    ] {
        m.insert(k, v);
    }
    m
});

static SUPSUB_REV: LazyLock<HashMap<char, char>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    for (k, v) in SUP_MAP.iter().chain(SUB_MAP.iter()) {
        m.insert(*v, *k);
    }
    m
});

static GREEK_UNI: LazyLock<Vec<(&'static str, char)>> = LazyLock::new(|| {
    vec![
        ("alpha", 'α'),
        ("beta", 'β'),
        ("gamma", 'γ'),
        ("delta", 'δ'),
        ("epsilon", 'ε'),
        ("varepsilon", 'ε'),
        ("zeta", 'ζ'),
        ("eta", 'η'),
        ("theta", 'θ'),
        ("iota", 'ι'),
        ("kappa", 'κ'),
        ("lambda", 'λ'),
        ("mu", 'μ'),
        ("nu", 'ν'),
        ("xi", 'ξ'),
        ("pi", 'π'),
        ("rho", 'ρ'),
        ("sigma", 'σ'),
        ("tau", 'τ'),
        ("phi", 'φ'),
        ("varphi", 'φ'),
        ("chi", 'χ'),
        ("psi", 'ψ'),
        ("omega", 'ω'),
        ("varpi", 'ϖ'),
        ("varrho", 'ϱ'),
        ("varsigma", 'ς'),
        ("vartheta", 'ϑ'),
        ("Gamma", 'Γ'),
        ("Delta", 'Δ'),
        ("Theta", 'Θ'),
        ("Lambda", 'Λ'),
        ("Xi", 'Ξ'),
        ("Pi", 'Π'),
        ("Sigma", 'Σ'),
        ("Upsilon", 'Υ'),
        ("Phi", 'Φ'),
        ("Psi", 'Ψ'),
        ("Omega", 'Ω'),
    ]
});
static GREEK_C_DEFER: [&str; 5] = ["Delta", "mu", "Omega", "Sigma", "Lambda"];

pub(crate) fn sup_map() -> &'static HashMap<char, char> {
    &SUP_MAP
}

pub(crate) fn sub_map() -> &'static HashMap<char, char> {
    &SUB_MAP
}

pub(crate) fn greek_uni() -> &'static [(&'static str, char)] {
    GREEK_UNI.as_slice()
}

static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static TAGLIKE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"</?[a-zA-Z][a-zA-Z0-9]*(?:[\s/>]|$)").unwrap());
static ENV_SPAN_RE: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(
        r"\\begin\{(align\*?|aligned|gather\*?|gathered|multline\*?|equation\*?|eqnarray\*?|displaymath)\}[\s\S]*?\\end\{\1\}",
    )
    .unwrap()
});
static NOTE_REF_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)<sup>\s*\[?\s*<a\s+href="notes\.html#(?P<ref>[A-Za-z0-9_-]+)"[^>]*>\s*[^<]*\s*</a>\s*\]?\s*</sup>"#,
    )
    .unwrap()
});
static LINK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)<a\b[^>]*href="(?P<href>[^"]*)"[^>]*>(?P<t>.*?)</a>"#).unwrap());
static QUOTED_TITLE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)(?:&ldquo;|&quot;|\x{201c})(.*?)(?:&rdquo;|&quot;|\x{201d})").unwrap());
static CODE_SRC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<code>([^<]*)</code>").unwrap());
static CODE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").unwrap());
static ESC_LIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>|[^<]+").unwrap());
static BR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<br\s*/?>").unwrap());
static SPAN_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</?span[^>]*>").unwrap());
static IMG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<img[^>]*>").unwrap());
static TAG_STRIP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[ \t\r\n\f\v]+").unwrap());
static WS_ENTITY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:[ \t\r\n\f\v\xa0\u2028\u2029]|&nbsp;?|&#160;|&#xa0;|&#8232;|&#8233;)").unwrap());
static EMPH_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<(/?)(em|i|strong|b)(?:\s[^>]*)?>").unwrap());
static EMPH_BLOCK_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?is)<(em|i|strong|b)\b[^>]*>.*?</\1>").unwrap());
static SUPSUB_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)<span\s+class="supsub"\s*>"#).unwrap());
static SPAN_SCAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<span\b[^>]*>|</span\s*>").unwrap());
static SUP_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<sup[^>]*>\s*\[?\s*$").unwrap());
static NUMISH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)^\[?\s*[A-Za-z]?\d+\.?\s*\]?$").unwrap());
static IMG_SRC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\ssrc="([^"]*)""#).unwrap());
static IMG_ALT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\salt="([^"]*)""#).unwrap());
static IMG_LOCAL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z0-9._%+-]+$").unwrap());
static PLAIN_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</?(?:font|span)\b[^>]*>").unwrap());
static SUB_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<sub[^>]*>").unwrap());
static SUB_CLOSE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</sub\s*>").unwrap());
static SUP_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<sup[^>]*>").unwrap());
static SUP_CLOSE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</sup\s*>").unwrap());
static EMPH_CLOSE_WS_RE: LazyLock<Regex> = LazyLock::new(|| {
    let ws = WS_ENTITY_RE.as_str();
    Regex::new(&format!(r"({ws}+)([{C_EM}{C_ST}])")).unwrap()
});
static EMPH_OPEN_WS_RE: LazyLock<Regex> = LazyLock::new(|| {
    let ws = WS_ENTITY_RE.as_str();
    Regex::new(&format!(r"([{O_EM}{O_ST}])({ws}+)")).unwrap()
});
static IMG_HTML_HREF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9._%+-]+\.(?:png|jpe?g|gif|svg|webp|pdf)$").unwrap());
static MATH_NAME_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\\([A-Za-z]+)$").unwrap());

fn esc_math_dollar(body: &str, display: bool) -> String {
    if display {
        let mut b = body.to_string();
        if b.starts_with('$') {
            b.insert(0, '\\');
        }
        if b.ends_with('$') && !b.ends_with("\\$") {
            b.pop();
            b.push_str("\\$");
        }
        return b;
    }
    let mut out = String::with_capacity(body.len());
    let mut prev = '\0';
    for c in body.chars() {
        if c == '$' && prev != '\\' {
            out.push('\\');
        }
        out.push(c);
        prev = c;
    }
    out
}

fn subsup_md(inner: &str, mapping: &HashMap<char, char>, marker: &str) -> String {
    let plain = PLAIN_TAG_RE.replace_all(inner, "").to_string();
    if !plain.is_empty() && plain.chars().all(|c| mapping.contains_key(&c)) {
        return plain.chars().map(|c| mapping[&c]).collect();
    }
    marker.replace("{}", inner).replace("%s", inner)
}

fn rewrite_supsub(mut s: String) -> String {
    let mut pos = 0usize;
    loop {
        let Some(m) = SUPSUB_OPEN_RE.find(&s[pos..]) else {
            return s;
        };
        let start = pos + m.start();
        let after = pos + m.end();
        let (close_start, close_end) = match_span_end(&s, after);
        let (Some(cs), Some(ce)) = (close_start, close_end) else {
            return s;
        };
        let inner = &s[after..cs];
        let rep = LOWER_SPAN_RE.replace_all(inner, "").to_string();
        let mut next = String::with_capacity(s.len());
        next.push_str(&s[..start]);
        next.push_str(&rep);
        next.push_str(&s[ce..]);
        s = next;
        pos = start + rep.len();
    }
}

fn match_span_end(s: &str, start: usize) -> (Option<usize>, Option<usize>) {
    let mut depth = 1i32;
    for m in SPAN_SCAN_RE.find_iter(&s[start..]) {
        let txt = m.as_str();
        depth += if txt.starts_with("</") { -1 } else { 1 };
        if depth == 0 {
            return (Some(start + m.start()), Some(start + m.end()));
        }
    }
    (None, None)
}

fn balanced_subsup(mut s: String, tag: &str) -> String {
    let mp = if tag == "sub" { &*SUB_MAP } else { &*SUP_MAP };
    let html_mode = supsub_html();
    let marker = if html_mode {
        if tag == "sub" { "\x16A%s\x16B" } else { "\x16C%s\x16D" }
    } else if tag == "sub" {
        "_{%s}"
    } else {
        "^{%s}"
    };
    let (op_re, cl_re): (&Regex, &Regex) = if tag == "sub" {
        (&*SUB_OPEN_RE, &*SUB_CLOSE_RE)
    } else {
        (&*SUP_OPEN_RE, &*SUP_CLOSE_RE)
    };
    loop {
        let Some(cm) = cl_re.find(&s) else {
            return s;
        };
        let Some(om) = op_re.find_iter(&s[..cm.start()]).last() else {
            return s;
        };
        let inner = &s[om.end()..cm.start()];
        let rep = subsup_md(inner, mp, marker);
        let mut next = String::with_capacity(s.len());
        next.push_str(&s[..om.start()]);
        next.push_str(&rep);
        next.push_str(&s[cm.end()..]);
        s = next;
    }
}

fn mark_math_in_emph(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last = 0usize;
    for cap in EMPH_BLOCK_RE.captures_iter(s).flatten() {
        let Some(m) = cap.get(0) else { continue };
        out.push_str(&s[last..m.start()]);
        let seg = m.as_str();
        out.push_str(&MATH_SLOT_RE.replace_all(seg, "\x15$1\x15"));
        last = m.end();
    }
    out.push_str(&s[last..]);
    out
}

struct EmphFrame {
    kind: char,
    slot: Option<usize>,
}

fn drop_multiline_emph(t: &str) -> String {
    let chars: Vec<char> = t.chars().collect();
    let mut res = String::with_capacity(t.len());
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == O_EM || c == O_ST {
            let close = if c == O_EM { C_EM } else { C_ST };
            if let Some(rel) = chars[i + 1..].iter().position(|&x| x == close) {
                let j = i + 1 + rel;
                let inner: String = chars[i + 1..j].iter().collect();
                if inner.contains(BR_MARK) {
                    res.push_str(&inner);
                    i = j + 1;
                    continue;
                }
            }
        }
        res.push(c);
        i += 1;
    }
    res
}

fn emph_tags_to_md(s: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut stack: Vec<EmphFrame> = Vec::new();
    let mut pos = 0usize;
    for m in EMPH_TAG_RE.find_iter(s) {
        if m.start() > pos {
            out.push(s[pos..m.start()].to_string());
        }
        let caps = EMPH_TAG_RE.captures(m.as_str()).unwrap();
        let name = caps.get(2).map_or("", |x| x.as_str()).to_lowercase();
        let kind = if name == "strong" || name == "b" { 's' } else { 'e' };
        if caps.get(1).is_some_and(|g| !g.as_str().is_empty()) {
            if let Some(hit) = stack.iter().rposition(|f| f.kind == kind) {
                while stack.len() > hit + 1 {
                    let f = stack.pop().unwrap();
                    if f.slot.is_some() {
                        out.push(if f.kind == 's' {
                            C_ST.to_string()
                        } else {
                            C_EM.to_string()
                        });
                    }
                }
                let f = stack.pop().unwrap();
                if f.slot.is_some() {
                    out.push(if f.kind == 's' {
                        C_ST.to_string()
                    } else {
                        C_EM.to_string()
                    });
                }
            }
        } else if stack.last().is_some_and(|f| f.kind == kind) {
            stack.push(EmphFrame { kind, slot: None });
        } else {
            out.push(if kind == 's' {
                O_ST.to_string()
            } else {
                O_EM.to_string()
            });
            stack.push(EmphFrame {
                kind,
                slot: Some(out.len() - 1),
            });
        }
        pos = m.end();
    }
    if pos < s.len() {
        out.push(s[pos..].to_string());
    }
    for f in &stack {
        if let Some(slot) = f.slot {
            out[slot] = String::new();
        }
    }
    let mut t = out.concat();
    t = EMPH_CLOSE_WS_RE.replace_all(&t, "$2$1").to_string();
    t = EMPH_OPEN_WS_RE.replace_all(&t, "$2$1").to_string();
    t = t.replace(&format!("{C_EM}{O_EM}"), "");
    t = t.replace(&format!("{C_ST}{O_ST}"), "");
    t = drop_multiline_emph(&t);
    t.replace(&format!("{O_EM}{C_EM}"), "")
        .replace(&format!("{O_ST}{C_ST}"), "")
}

fn is_emph_marker(c: char) -> bool {
    matches!(c, O_EM | C_EM | O_ST | C_ST)
}

fn is_flank_punct(c: char) -> bool {
    !c.is_alphanumeric() && !c.is_whitespace()
}

/// CommonMark 左/右可闭合判定（`*` 与 `**` 的定界符规则）。
fn left_flanking(prev: Option<char>, next: Option<char>) -> bool {
    let Some(next) = next else {
        return false;
    };
    if next.is_whitespace() {
        return false;
    }
    !(is_flank_punct(next) && prev.is_some_and(|p| !p.is_whitespace() && !is_flank_punct(p)))
}

fn right_flanking(prev: Option<char>, next: Option<char>) -> bool {
    let Some(prev) = prev else {
        return false;
    };
    if prev.is_whitespace() {
        return false;
    }
    !(is_flank_punct(prev) && next.is_some_and(|n| !n.is_whitespace() && !is_flank_punct(n)))
}

fn emph_finish(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut stack: Vec<(usize, char)> = Vec::new();
    let mut pairs: Vec<(usize, usize, char)> = Vec::new();
    for (i, &c) in chars.iter().enumerate() {
        match c {
            O_ST | O_EM => stack.push((i, c)),
            C_ST | C_EM => {
                let want = if c == C_ST { O_ST } else { O_EM };
                if let Some(pos) = stack.iter().rposition(|&(_, k)| k == want) {
                    let (open, kind) = stack.remove(pos);
                    pairs.push((open, i, kind));
                }
            }
            _ => {}
        }
    }
    let visible = |idx: usize, forward: bool| -> Option<char> {
        if forward {
            chars
                .get(idx + 1..)
                .and_then(|rest| rest.iter().copied().find(|c| !is_emph_marker(*c)))
        } else {
            chars
                .get(..idx)
                .and_then(|rest| rest.iter().rev().copied().find(|c| !is_emph_marker(*c)))
        }
    };
    let mut html = vec![false; chars.len()];
    for &(open, close, kind) in &pairs {
        let prev_o = visible(open, false);
        let next_o = visible(open, true);
        let prev_c = visible(close, false);
        let next_c = visible(close, true);
        // 仅处理强强调（`**`）：扫描门禁命中 `6**.1.**`、`1**/P**` 等邻接不合法形态；
        // 单星 `*` 在既有 en 语料里大量使用且与 CommonMark 严格侧翼规则存在历史差异，
        // 不动它以免扩大语料改写面（sign-language-semantics 判例）。
        if kind == O_ST {
            let open_ok = left_flanking(prev_o, next_o);
            let close_ok = right_flanking(prev_c, next_c);
            if !open_ok || !close_ok {
                html[open] = true;
                html[close] = true;
            }
        }
    }
    let mut out = String::with_capacity(s.len());
    for (i, &c) in chars.iter().enumerate() {
        match c {
            O_ST => out.push_str(if html[i] { "<strong>" } else { "**" }),
            C_ST => out.push_str(if html[i] { "</strong>" } else { "**" }),
            O_EM => out.push_str(if html[i] { "<em>" } else { "*" }),
            C_EM => out.push_str(if html[i] { "</em>" } else { "*" }),
            _ => out.push(c),
        }
    }
    out
}

fn esc_lit(seg: &str) -> String {
    if seg.starts_with('<') {
        return seg.to_string();
    }
    let mut t = seg.replace('\\', "\\\\");
    t = t.replace('*', "\\*");
    t.replace('$', "\\$")
}

/// 文本层字面标签转义（073-A2.3c）：`unescape` 后成 CommonMark 标签形态、
/// 非白名单的 `<…>`（上游 `&lt;…&gt;` 实体写的字面尖括号）两端加反斜杠，
/// 渲染为字面文本而非被当 HTML 吞掉。判据与 `checks::en_lint` 同源。
pub(crate) fn escape_literal_tags(s: &str) -> String {
    let spans = crate::checks::en_lint::literal_tag_spans(s);
    if spans.is_empty() {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + spans.len() * 2);
    let mut last = 0usize;
    for r in spans {
        out.push_str(&s[last..r.start]);
        let tag = &s[r.clone()];
        // 前导反斜杠为奇数时 `<` 已被转义，不重复加（`\\<` 偶数个则仍裸）。
        let lead = s[..r.start].chars().rev().take_while(|c| *c == '\\').count();
        if lead % 2 == 0 {
            out.push('\\');
        }
        out.push_str(&tag[..tag.len() - 1]);
        out.push_str("\\>");
        last = r.end;
    }
    out.push_str(&s[last..]);
    out
}

fn noteref_ref(ref_: &str) -> String {
    ref_.strip_prefix("note-").unwrap_or(ref_).to_string()
}

fn entry_letter(slug: &str) -> String {
    let first = slug.chars().next().unwrap_or('1');
    if first.is_ascii_alphabetic() {
        first.to_ascii_lowercase().to_string()
    } else {
        "1".to_string()
    }
}

fn local_entry_link(slug: &str) -> String {
    format!("../{}/{slug}.md", entry_letter(slug))
}

fn valid_entry_slug(slug: &str) -> bool {
    crate::slug::is_valid(slug)
}

fn normalize_entry_slug(slug: &str) -> String {
    // SEP 旧 URL 大小写不敏感；本地 en/ 主条目名实测全小写开头（0 个大写开头）。
    // 首字母大写时整体转小写（Langer/Moore/Psychologism 判例）；数字开头的
    // 18thGerman-preKant 保留原大小写。
    match slug.chars().next() {
        Some(c) if c.is_ascii_uppercase() => slug.to_ascii_lowercase(),
        _ => slug.to_string(),
    }
}

fn entry_slug_from_href(href: &str) -> Option<String> {
    let no_frag = href.split('#').next().unwrap_or(href);
    let path = no_frag.trim_end_matches('/');
    let rel = path.strip_prefix("../")?;
    if rel.contains('/') || rel == "assets" || !valid_entry_slug(rel) {
        return None;
    }
    Some(normalize_entry_slug(rel))
}

fn entry_slug_from_absolute(href: &str) -> Option<String> {
    let no_frag = href.split('#').next().unwrap_or(href);
    let rest = no_frag
        .strip_prefix("https://plato.stanford.edu")
        .or_else(|| no_frag.strip_prefix("http://plato.stanford.edu"))?;
    // 归档版 URL 仍按 ADR-0128 处理：本地目标存在时本地化、缺失时逐个回退纯文字；
    // 但旧归档锚点不得带入当前页（见 link_replace 的 !archived 条件）。
    let (rest, archived) = match rest.strip_prefix("/archives/") {
        Some(after) => (after.split_once('/').map(|(_, r)| r)?, true),
        None => (rest, false),
    };
    let rest = if archived {
        rest.strip_prefix("entries/")?
    } else {
        rest.strip_prefix("/entries/")?
    };
    let slug = rest.trim_end_matches('/');
    if slug == "assets" || !valid_entry_slug(slug) {
        return None;
    }
    Some(normalize_entry_slug(slug))
}

fn is_archived_entry_href(href: &str) -> bool {
    let no_frag = href.split('#').next().unwrap_or(href);
    no_frag
        .strip_prefix("https://plato.stanford.edu")
        .or_else(|| no_frag.strip_prefix("http://plato.stanford.edu"))
        .is_some_and(|r| r.starts_with("/archives/"))
}

/// 归档版 SEP 条目 URL 的 slug（ADR-0128：仅在本地缺目标且处于写盘上下文时参与判定）。
fn archived_entry_slug(href: &str) -> Option<String> {
    let no_frag = href.split('#').next().unwrap_or(href);
    let rest = no_frag
        .strip_prefix("https://plato.stanford.edu")
        .or_else(|| no_frag.strip_prefix("http://plato.stanford.edu"))?;
    let rest = rest.strip_prefix("/archives/")?;
    let (_edition, after) = rest.split_once('/')?;
    let slug = after.strip_prefix("entries/")?.trim_end_matches('/');
    if slug == "assets" || !valid_entry_slug(slug) {
        return None;
    }
    Some(normalize_entry_slug(slug))
}

/// 显示文字本身是 SEP 档案/条目 URL 时取其 slug（用于上游 href 与显示 URL 不一致的判例）。
fn display_url_entry_slug(text: &str) -> Option<String> {
    let t = text.trim();
    let rest = t
        .strip_prefix("https://plato.stanford.edu")
        .or_else(|| t.strip_prefix("http://plato.stanford.edu"))?;
    let rest = match rest.strip_prefix("/archives/") {
        Some(a) => a.split_once('/').map(|(_, r)| r)?,
        None => rest,
    };
    let slug = rest.strip_prefix("/entries/")?.trim_end_matches('/');
    if slug == "assets" || !valid_entry_slug(slug) {
        return None;
    }
    Some(normalize_entry_slug(slug))
}

/// 写盘上下文下判断本地条目是否存在；无上下文返回 None（保持旧行为）。
fn local_entry_exists(slug: &str) -> Option<bool> {
    LOCAL_ENTRY_ROOT.with(|cell| {
        cell.borrow().as_ref().map(|root| {
            root.join("en")
                .join(entry_letter(slug))
                .join(format!("{slug}.md"))
                .is_file()
        })
    })
}

/// 标题归一比较（忽略大小写、重音无关标点与空白）；只用于 ADR-0128 标题存在性判断。
fn norm_title(s: &str) -> String {
    let mut out = String::new();
    let mut sep = false;
    for ch in s.chars() {
        if ch.is_alphanumeric() {
            if sep && !out.is_empty() {
                out.push(' ');
            }
            sep = false;
            out.extend(ch.to_lowercase());
        } else {
            sep = true;
        }
    }
    out
}

/// `baseline/entries.json` 的 `title → slug` 索引（按 root 缓存于本线程，仅在缺失链接判定时加载）。
fn local_title_lookup(title: &str) -> Option<String> {
    let root = LOCAL_ENTRY_ROOT.with(|r| r.borrow().clone())?;
    let key = norm_title(title);
    if key.is_empty() {
        return None;
    }
    LOCAL_TITLE_INDEX.with(|cell| {
        let mut c = cell.borrow_mut();
        let stale = !matches!(c.as_ref(), Some((p, _)) if p == &root);
        if stale {
            let mut map: HashMap<String, String> = HashMap::new();
            if let Ok(text) = std::fs::read_to_string(root.join("baseline").join("entries.json"))
                && let Ok(v) = serde_json::from_str::<serde_json::Value>(&text)
                && let Some(entries) = v.get("entries").and_then(|e| e.as_array())
            {
                for e in entries {
                    if let (Some(t), Some(s)) = (
                        e.get("title").and_then(|x| x.as_str()),
                        e.get("slug").and_then(|x| x.as_str()),
                    ) {
                        map.entry(norm_title(t)).or_insert_with(|| s.to_string());
                    }
                }
            }
            *c = Some((root.clone(), map));
        }
        c.as_ref().and_then(|(_, m)| m.get(&key).cloned())
    })
}

fn plain_link_title(text: &str) -> String {
    let stripped = TAG_STRIP_RE.replace_all(text, "");
    unescape(&stripped).trim().to_string()
}

/// 脚注引用里 URL 前最近一个引号标题（`“Heritability,”` 等）；只在 URL 型链接的标题回退用。
fn quoted_title_before(s_before: &str) -> Option<String> {
    let caps = QUOTED_TITLE_RE.captures_iter(s_before).last()?;
    let raw = caps.get(1)?.as_str();
    let stripped = TAG_STRIP_RE.replace_all(raw, "");
    let title = unescape(&stripped).trim().to_string();
    if title.is_empty() { None } else { Some(title) }
}

/// ADR-0128 缺失本地目标的逐个判定：引用标题对应本地现存条目才改指其本地链接；
/// 否则返回 None，由调用方退回纯文字。自指（候选即当前词条）也返回 None。
fn resolve_missing_local_target(target: &str, text: &str, s_before: &str, current: Option<&str>) -> Option<String> {
    let is_url = text.trim_start().starts_with("http://") || text.trim_start().starts_with("https://");
    let mut found: Option<String> = None;
    if is_url {
        if let Some(slug) = display_url_entry_slug(text)
            && slug != target
            && local_entry_exists(&slug) == Some(true)
        {
            found = Some(slug);
        }
        if found.is_none()
            && let Some(q) = quoted_title_before(s_before)
            && let Some(slug) = local_title_lookup(&q)
        {
            found = Some(slug);
        }
    } else {
        let plain = plain_link_title(text);
        if let Some(slug) = local_title_lookup(&plain) {
            found = Some(slug);
        }
    }
    let cand = found?;
    if Some(cand.as_str()) == current {
        return None;
    }
    if local_entry_exists(&cand) == Some(true) {
        Some(cand)
    } else {
        None
    }
}

/// 退回纯文字（不链接）：保留原显示文字；URL 文本把冒号换成 `&#58;` 实体，阻止
/// CommonMark 自动链接与 `normalize_bare_urls` 二次包成 `<url>`；实体在 B3.1 往返
/// （R 把 `&` 实体化为 `&amp;`，C 单趟 unescape）下保持等值（占位符末尾还原）。
fn plain_text_fallback(text: &str) -> String {
    let safe = text.replace('[', "\x17A").replace(']', "\x17B");
    let trimmed = safe.trim_start();
    if (trimmed.starts_with("http://") || trimmed.starts_with("https://"))
        && let Some(pos) = safe.find(':')
    {
        return format!("{}{}{}", &safe[..pos], "\x17C", &safe[pos + 1..]);
    }
    safe
}

fn link_replace(m: &str, s_before: &str, slug: Option<&str>) -> String {
    let caps = LINK_RE.captures(m).unwrap();
    let href = caps.name("href").map_or("", |x| x.as_str()).trim().to_string();
    let text = caps.name("t").map_or("", |x| x.as_str()).to_string();
    // 链接文字本身是自动链接（`[<https://…>](…)`）时不能嵌套 `<…>`：
    // CommonMark 禁止链接内再嵌自动链接，会退化成字面文本（genotype-phenotype 判例）。
    let text = if let Some(rest) = text.strip_prefix("&lt;").or_else(|| text.strip_prefix('<'))
        && rest.contains("://")
    {
        rest.strip_suffix("&gt;")
            .or_else(|| rest.strip_suffix('>'))
            .unwrap_or(rest)
            .to_string()
    } else {
        text
    };
    if href.starts_with('#') || href == "index.html" || href.starts_with("index.html#") {
        return text;
    }
    if let Some(rest) = href.strip_prefix("notes.html#") {
        let ref_ = noteref_ref(rest.split('&').next().unwrap_or(""));
        if ref_.is_empty() {
            return text;
        }
        let plain = TAG_STRIP_RE.replace_all(&text, "").trim().to_string();
        let pre_chars: Vec<char> = s_before.chars().collect();
        let pre: String = pre_chars[pre_chars.len().saturating_sub(24)..].iter().collect();
        let in_sup = SUP_PREFIX_RE.is_match(&pre);
        let mut numish = plain.replace("^{", "").replace("_{", "").replace('}', "");
        numish = numish.chars().map(|c| *SUPSUB_REV.get(&c).unwrap_or(&c)).collect();
        if !plain.is_empty() && !in_sup && !NUMISH_RE.is_match(&numish) {
            return format!("[{text}](notes.html#note-{ref_})");
        }
        return format!("[^note-{ref_}]");
    }
    // SEP 条目交叉引用：Related Entries 的 ../<slug>/ 与当前版绝对 URL
    // 统一指向本地 en/<letter>/<slug>.md；归档版 URL 按 ADR-0128 逐个判定，
    // 本地化时丢弃旧归档 fragment（否则成为当前页死锚）。
    let archived_entry = is_archived_entry_href(&href);
    let mut sep_target = entry_slug_from_href(&href).or_else(|| entry_slug_from_absolute(&href));
    if sep_target.is_none()
        && let Some(arch) = archived_entry_slug(&href)
        && local_entry_exists(&arch) == Some(false)
    {
        sep_target = Some(arch);
    }
    if let Some(target) = sep_target {
        let target = match local_entry_exists(&target) {
            Some(false) => match resolve_missing_local_target(&target, &text, s_before, slug) {
                Some(resolved) => resolved,
                None => return plain_text_fallback(&text),
            },
            _ => target,
        };
        // Related Entries 的显示文字常含 [= ...] 内层方括号；按 rules/01 必须转义，
        // 否则 Markdown 在第一个 ] 处断链。用占位符避开后续 esc_lit 的反斜杠加倍，
        // 在 inline_to_md 末尾还原为 \[ / \]。
        let mut safe = text.replace('[', "\x17A").replace(']', "\x17B");
        // 链接文字本身是自动链接（`[<https://…>](local)`）时不能嵌套 `<…>`：
        // CommonMark 禁止链接内再嵌自动链接，会退化成字面文本（genotype-phenotype 判例）。
        let trimmed = safe.trim();
        if trimmed.starts_with('<') && trimmed.contains("://") {
            let stripped = trimmed.strip_prefix('<').unwrap_or(trimmed);
            let stripped = stripped.strip_suffix('>').unwrap_or(stripped);
            safe = stripped.to_string();
        }
        // 锚点随链接保留（上游 #KolmCompRand／#HaltProbEnts 等）；归档版 URL
        // 指向旧版本锚点，本地化到当前页时不得携带（ADR-0128）。
        let mut url = local_entry_link(&target);
        if !archived_entry
            && let Some((_, anchor)) = href.split_once('#')
            && !anchor.is_empty()
        {
            url.push('#');
            url.push_str(anchor);
        }
        return format!("[{safe}]({url})");
    }
    if let Some(slug) = slug
        && IMG_HTML_HREF_RE.is_match(&href)
    {
        return format!("[{text}](../assets/{slug}/{href})");
    }
    if let Some(slug) = slug
        && HREF_HTML_RE.is_match(&href)
    {
        let base = &href[..href.len() - 5];
        return format!("[{text}]({slug}.{base}.md)");
    }
    if href.starts_with("http:") || href.starts_with("https:") {
        let mut h = href;
        if h.matches(')').count() != h.matches('(').count() {
            h = h.replace('(', "%28").replace(')', "%29");
        }
        return format!("[{text}]({h})");
    }
    // 本地 en 交叉引用（ADR-0122 的 `../<letter>/<slug>.md`，可带锚点）：
    // 是语料内的合法链接，原样保留；丢了它往返就不动。
    if href.split('#').next().is_some_and(|p| p.ends_with(".md")) {
        return format!("[{text}]({href})");
    }
    text
}

/// 透传 HTML 表格与残留链接的兜底修正（normalize 模式用；幂等）。
///
/// normalize 会把特殊表格保留为原始 HTML，表格里的 `<a href>` 不经过
/// `link_replace`；这里对最终 md 统一处理：
/// - `notes.html#note-N`：本件有同名脚注定义 → 同页（`href="#note-N"`／`[^note-N]`）；
///   否则若给 `cross_page`（补充件）→ 跨页 `../<letter>/<slug>.md#fn-note-N`；
///   （跨页目标是 Markdown 脚注定义，Zola `bottom_footnotes` 渲染 id 为 `fn-note-N`，
///   实测 `public/en/l/levinas/index.html`；同页 HTML 表格内的 `#note-N` 判例见下。）
/// - `href="../<slug>/"` / `]( ../<slug>/ )` → `../<letter>/<slug>.md`；
/// - `href="../<letter>/<Name>.md"` 首字母大写按 `normalize_entry_slug` 归一。
///
/// 注：Zola（pulldown-cmark）脚注定义 id 为 `note-N`（实测 2026-12-14），
/// 曾误写 `fn-note-N` 造成表格内死锚（073-A2.3d 判例）。
#[cfg(test)]
pub fn fix_crossrefs(md: &str, cross_page: Option<&str>) -> String {
    fix_crossrefs_with_anchors(md, cross_page, &HashMap::new())
}

pub fn fix_crossrefs_with_anchors(md: &str, cross_page: Option<&str>, anchors: &HashMap<String, u32>) -> String {
    static HREF_NOTES: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"href="notes\.html#(note-[A-Za-z0-9_-]+)""#).unwrap());
    static MD_NOTES: LazyLock<Regex> = LazyLock::new(|| {
        // 整条链接（含显示文字）：`[note 10](notes.html#note-10)` → `[^note-10]`。
        // 转脚注引用而非 fragment 链接：渲染器自生成回链，markdownlint 的
        // MD051（link-fragments）不以裸 fragment 判无效（073-A2.3c 判例）。
        // 链接文字允许一层嵌套方括号（上游 `<sup>[3]</sup>` 生成的 `[<sup>[3]</sup>]`）。
        Regex::new(r"\[((?:[^\[\]]|\[[^\[\]]*\])*)\]\(notes\.html#(note-[A-Za-z0-9_-]+)\)").unwrap()
    });
    static HREF_REL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"href="\.\./([A-Za-z0-9][A-Za-z0-9_-]*)/?(#[^"]*)?""#).unwrap());
    static MD_REL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\]\(\.\./([A-Za-z0-9][A-Za-z0-9_-]*)/?(#[^)]*)?\)").unwrap());
    static HREF_CASE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"href="\.\./([A-Za-z0-9])/([A-Za-z0-9._-]+\.md)""#).unwrap());

    let has_note = |ref_: &str| md.contains(&format!("[^{ref_}]:"));
    // 跨页基底（补充件 → 主件）；None（主件）时无定义即保留原样。
    let cross = |r: &str| -> Option<String> { cross_page.map(|s| format!("../{}/{s}.md#fn-{r}", entry_letter(s))) };
    // 上游 notes.html 任意子锚点（alternate、note24figa…）归属到脚注定义 N。
    // 输入 r 可能已由 link_replace 加过 `note-` 前缀（note-alternate／note-note24figa）。
    let mapped_ref = |r: &str| -> String {
        let cand = r.strip_prefix("note-").unwrap_or(r);
        anchors.get(cand).map_or_else(|| r.to_string(), |n| format!("note-{n}"))
    };
    let out = HREF_NOTES.replace_all(md, |caps: &regex::Captures<'_>| {
        let raw = &caps[1];
        let mapped = mapped_ref(raw);
        let r = mapped.as_str();
        if has_note(r) {
            format!("href=\"#{r}\"")
        } else if let Some(url) = cross(r) {
            format!("href=\"{url}\"")
        } else {
            caps[0].to_string()
        }
    });
    let out = MD_NOTES.replace_all(&out, |caps: &regex::Captures<'_>| {
        let text = &caps[1];
        let raw = &caps[2];
        let mapped = mapped_ref(raw);
        let r = mapped.as_str();
        if has_note(r) {
            format!("[^{r}]")
        } else if let Some(url) = cross(r) {
            format!("[{text}]({url})")
        } else {
            caps[0].to_string()
        }
    });
    let out = HREF_REL.replace_all(&out, |caps: &regex::Captures<'_>| {
        let raw = &caps[1];
        if raw == "assets" {
            return caps[0].to_string();
        }
        let slug = normalize_entry_slug(raw);
        let anchor = caps.get(2).map_or("", |m| m.as_str());
        format!("href=\"../{}/{slug}.md{anchor}\"", entry_letter(&slug))
    });
    let out = MD_REL.replace_all(&out, |caps: &regex::Captures<'_>| {
        let raw = &caps[1];
        if raw == "assets" {
            return caps[0].to_string();
        }
        let slug = normalize_entry_slug(raw);
        let anchor = caps.get(2).map_or("", |m| m.as_str());
        format!("](../{}/{slug}.md{anchor})", entry_letter(&slug))
    });
    HREF_CASE
        .replace_all(&out, |caps: &regex::Captures<'_>| {
            let letter = &caps[1];
            let name = &caps[2];
            let stem = name.trim_end_matches(".md");
            let fixed = normalize_entry_slug(stem);
            if fixed == stem {
                caps[0].to_string()
            } else {
                format!("href=\"../{letter}/{fixed}.md\"")
            }
        })
        .to_string()
}

fn img_replace(tag: &str, slug: Option<&str>) -> String {
    let Some(sm) = IMG_SRC_RE.captures(tag) else {
        return String::new();
    };
    let src = unescape(sm.get(1).map_or("", |x| x.as_str())).trim().to_string();
    let alt = IMG_ALT_RE
        .captures(tag)
        .map(|c| unescape(c.get(1).map_or("", |x| x.as_str())))
        .unwrap_or_default();
    // alt 文本里的方括号（emotion `[south]`、epistemology-visual-thinking `[[…]]`）
    // 会提前闭合 `![…]`，必须转义，否则整张图退化成字面文本。
    let alt = alt.replace('[', "\\[").replace(']', "\\]");
    if let Some(slug) = slug
        && IMG_LOCAL_RE.is_match(&src)
    {
        return format!("![{alt}](../assets/{slug}/{src})");
    }
    if src.starts_with("http://") || src.starts_with("https://") {
        return format!("![{alt}]({src})");
    }
    String::new()
}

fn greek_of(name: &str) -> Option<char> {
    GREEK_UNI.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
}

/// 宏展开后的数学空白归一：只把空白串折成一个空格，**不 trim**。
/// 初次转换时宏模板自带空格与源空格叠加会产出双空格；不在展开后折一次，
/// 往返时已展开文本首次经过折叠即变单空格（B3.1 logic-manyvalued 等 7 件）。
/// 不能在折叠层 trim：展示公式以单空格开头（`\( \begin…`）；行内 `$…$` 的边界空白
/// 在发射点由 [`trim_math_boundary_ws`] 单独裁掉（CommonMark/Pandoc 行内数学语法要求）。
fn fold_math_ws(s: &str) -> String {
    WS_RE.replace_all(s, " ").to_string()
}

/// 行内 `$…$` 数学体边界空白归一：裁掉首尾 ASCII 空白，但保留 TeX 控制空格 `\ ` 的尾随空格。
/// 若把 `\ ` 的空格裁掉会留下尾随反斜杠，把闭合 `$` 转义成 `\$`（判例
/// computational-complexity 的 `\(\sc{TSP}) \ \)`、logic-dynamic 的 `\leftrightarrow\ `）。
/// 表格路径的数学体可能带换行，故按 ASCII 空白裁（表格消毒随后会把换行压成空格）。
pub(crate) fn trim_math_boundary_ws(body: &str) -> &str {
    let bytes = body.as_bytes();
    let mut start = 0usize;
    while start < bytes.len() && bytes[start].is_ascii_whitespace() {
        start += 1;
    }
    let mut end = bytes.len();
    while end > start && bytes[end - 1].is_ascii_whitespace() {
        end -= 1;
    }
    if end > start && bytes[end - 1] == b'\\' && end < bytes.len() {
        end += 1;
    }
    &body[start..end]
}

fn restore_math_value(val: &str, idx: usize, s: &str) -> String {
    let v = WS_RE.replace_all(&unescape(val), " ").trim().to_string();
    if v.starts_with("\\(") && v.ends_with("\\)") {
        let body = fold_math_ws(&esc_math_dollar(
            &super::macros::expand_active(&v[2..v.len() - 2]),
            false,
        ));
        if body.trim().is_empty() {
            return r"\(\)".to_string();
        }
        if let Some(caps) = MATH_NAME_RE.captures(&body) {
            let name = caps.get(1).unwrap().as_str();
            if let Some(ch) = greek_of(name)
                && !GREEK_C_DEFER.contains(&name)
            {
                let key = format!("\x00{idx}\x00");
                let p = s.find(&key);
                let prev_c = p.and_then(|p| s[..p].chars().next_back()).unwrap_or('\0');
                let after = p.and_then(|p| s[p + key.len()..].chars().next()).unwrap_or('\0');
                if s.contains(&format!("\x15{idx}\x15")) || prev_c == '*' || after == '*' {
                    return format!("\\(\\{name}\\)");
                }
                return format!("*{ch}*");
            }
        }
        // 行内 `$…$` 首尾空白无语义：裁掉以免 `$ …$` 在 Markdown 数学语法与站点
        // wrap_math 中被误判（上游 `\( \Box \)`／`\( {\bf B}p,\)` 判例）。
        return format!("${}$", trim_math_boundary_ws(&body));
    }
    if v.starts_with("\\[") && v.ends_with("\\]") {
        return format!(
            "$${}$$",
            fold_math_ws(&esc_math_dollar(
                &super::macros::expand_active(&v[2..v.len() - 2]),
                true
            ))
        );
    }
    v
}

pub fn inline_to_md(html: &str, slug: Option<&str>) -> String {
    if html.is_empty() {
        return String::new();
    }
    let mut s = COMMENT_RE.replace_all(html, "").to_string();
    s = rewrite_supsub(s);
    s = NOTE_REF_RE
        .replace_all(&s, |caps: &regex::Captures| {
            let r = caps.name("ref").map_or("", |x| x.as_str());
            format!("[^note-{}]", noteref_ref(r))
        })
        .to_string();
    // 嵌套表占位：消毒后原样 HTML 透传（与 Python `_stash_inline_tables` 同序）。
    let (stashed, tstore) = super::table::stash_inline_tables(&s, slug);
    s = stashed;
    s = balanced_subsup(s, "sub");
    s = balanced_subsup(s, "sup");

    let mut store: Vec<String> = Vec::new();
    // 平衡匹配 `\(…\)`／`\[…\]`（prooftree 内层公式判例），与 Python `iter_math_spans` 同序。
    let mut math_stashed = String::with_capacity(s.len());
    let mut last_math = 0usize;
    for (start, end) in super::macros::math_spans(&s, true) {
        math_stashed.push_str(&s[last_math..start]);
        let span = &s[start..end];
        // 护栏（D16）：含标签的 \(…\) 是未配对定界符，按普通文本走标签管线。
        if TAGLIKE_RE.is_match(span) {
            math_stashed.push_str(span);
        } else {
            store.push(span.to_string());
            math_stashed.push_str(&format!("\x00{}\x00", store.len() - 1));
        }
        last_math = end;
    }
    math_stashed.push_str(&s[last_math..]);
    s = math_stashed;
    let mut env_store: Vec<String> = Vec::new();
    s = ENV_SPAN_RE
        .replace_all(&s, |caps: &fancy_regex::Captures<'_, str>| {
            env_store.push(caps.get(0).unwrap().as_str().to_string());
            format!("\x14{}\x14", env_store.len() - 1)
        })
        .to_string();

    // 链接：逐条替换，保留 Python 对 `s` 前缀的读取（<sup> 判定）。
    let mut out = String::with_capacity(s.len());
    let mut last = 0usize;
    for cap in LINK_RE.captures_iter(&s) {
        let m = cap.get(0).unwrap();
        out.push_str(&s[last..m.start()]);
        out.push_str(&link_replace(m.as_str(), &s[..m.start()], slug));
        last = m.end();
    }
    out.push_str(&s[last..]);
    s = out;

    s = CODE_SRC_RE.replace_all(&s, "`$1`").to_string();
    s = mark_math_in_emph(&s);
    s = emph_tags_to_md(&s);

    let mut cstore: Vec<String> = Vec::new();
    s = CODE_RE
        .replace_all(&s, |caps: &regex::Captures| {
            cstore.push(caps.get(0).unwrap().as_str().to_string());
            format!("\x07{}\x07", cstore.len() - 1)
        })
        .to_string();

    s = ESC_LIT_RE
        .replace_all(&s, |caps: &regex::Captures| esc_lit(caps.get(0).unwrap().as_str()))
        .to_string();
    for (i, v) in cstore.iter().enumerate() {
        s = s.replace(&format!("\x07{i}\x07"), v);
    }
    s = BR_RE.replace_all(&s, " ").to_string();
    s = SPAN_TAG_RE.replace_all(&s, "").to_string();
    s = IMG_RE
        .replace_all(&s, |caps: &regex::Captures| {
            img_replace(caps.get(0).unwrap().as_str(), slug)
        })
        .to_string();
    s = TAG_STRIP_RE.replace_all(&s, "").to_string();
    s = unescape(&s);
    s = WS_RE.replace_all(&s, " ").trim().to_string();
    // 定界符邻接不合法时 `emph_finish` 会改用 `<b>`/`<i>`；必须在 TAG_STRIP_RE 之后
    // 生成，否则会被当上游残留标签剥掉。
    s = emph_finish(&s);
    // 073-A2.3c：真标签此前已被 TAG_STRIP_RE 剥除，此处的 `<…>` 均来自上游实体
    // （`&lt;…&gt;` 的字面尖括号），转反斜杠以免被 CommonMark 当 HTML 吞掉。
    s = escape_literal_tags(&s);

    for (idx, val) in store.iter().enumerate() {
        let v = restore_math_value(val, idx, &s);
        s = s.replace(&format!("\x00{idx}\x00"), &v);
        s = s.replace(&format!("\x15{idx}\x15"), &v);
    }
    for (idx, val) in env_store.iter().enumerate() {
        let v = WS_RE.replace_all(&unescape(val), " ").trim().to_string();
        s = s.replace(
            &format!("\x14{idx}\x14"),
            &format!("$${}$$", fold_math_ws(&super::macros::expand_active(&v))),
        );
    }
    for (idx, val) in store.iter().enumerate() {
        let key = format!("\x00{idx}\x00");
        if !s.contains(&key) {
            continue;
        }
        let v = WS_RE.replace_all(&unescape(val), " ").trim().to_string();
        let v = if v.starts_with("\\(") && v.ends_with("\\)") {
            let body = fold_math_ws(&esc_math_dollar(
                &super::macros::expand_active(&v[2..v.len() - 2]),
                false,
            ));
            if body.trim().is_empty() {
                r"\(\)".to_string()
            } else {
                format!("\\({body}\\)")
            }
        } else if v.starts_with("\\[") && v.ends_with("\\]") {
            format!(
                "$${}$$",
                fold_math_ws(&esc_math_dollar(
                    &super::macros::expand_active(&v[2..v.len() - 2]),
                    true
                ))
            )
        } else {
            v
        };
        s = s.replace(&key, &v);
    }
    s = wrap_naked_envs(&s);
    if supsub_html() {
        s = s
            .replace("\x16A", "<sub>")
            .replace("\x16B", "</sub>")
            .replace("\x16C", "<sup>")
            .replace("\x16D", "</sup>");
    }
    s = s
        .replace("\x17A", "\\[")
        .replace("\x17B", "\\]")
        .replace("\x17C", "&#58;");
    for (i, v) in tstore.iter().enumerate() {
        // 嵌套表段原样还原：不解码、不归一（HTML 段不参与 markdown 处理）。
        s = s.replace(&format!("\x00T{i}\x00"), v);
    }
    super::macros::normalize_prooftree(&s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_and_emph() {
        assert_eq!(inline_to_md("Hello <em>world</em>", None), "Hello *world*");
    }

    #[test]
    fn inline_math_and_greek() {
        assert_eq!(inline_to_md(r"值 \(x+1\) 与 \(\phi\)", None), "值 $x+1$ 与 *φ*");
    }

    #[test]
    fn greek_in_strong_keeps_single_backslash() {
        assert_eq!(inline_to_md(r"<strong>\(\lambda\)</strong>", None), r"**\(\lambda\)**");
    }

    #[test]
    fn related_relative_link_localized() {
        assert_eq!(
            inline_to_md("<a href=\"../shared-agency/\">agency: shared</a>", Some("action")),
            "[agency: shared](../s/shared-agency.md)"
        );
    }

    #[test]
    fn local_md_link_kept() {
        // 判官往返（logic-ai 判例）：R 还原的 `../<letter>/<slug>.md` 链接不得降为纯文本。
        assert_eq!(
            inline_to_md(
                "<a href=\"../l/logic-nonmonotonic.md\">https://plato.stanford.edu/archives/win2012/entries/logic-nonmonotonic/</a>",
                Some("logic-ai")
            ),
            "[https://plato.stanford.edu/archives/win2012/entries/logic-nonmonotonic/](../l/logic-nonmonotonic.md)"
        );
        assert_eq!(
            inline_to_md("<a href=\"../a/alpha.md#sec-2\">Alpha</a>", None),
            "[Alpha](../a/alpha.md#sec-2)"
        );
    }

    #[test]
    fn related_absolute_link_localized() {
        assert_eq!(
            inline_to_md(
                "<a href=\"https://plato.stanford.edu/entries/church/\">Church, Alonzo</a>",
                Some("propositions")
            ),
            "[Church, Alonzo](../c/church.md)"
        );
    }

    #[test]
    fn related_link_text_brackets_escaped() {
        assert_eq!(
            inline_to_md("<a href=\"../episteme-techne/\">x [= y]</a>", Some("action")),
            "[x \\[= y\\]](../e/episteme-techne.md)"
        );
    }

    #[test]
    fn archived_entry_link_localized_without_fragment() {
        assert_eq!(
            inline_to_md(
                "<a href=\"https://plato.stanford.edu/archives/win2018/entries/experimental-moral/\">experimental moral</a>",
                Some("x")
            ),
            "[experimental moral](../e/experimental-moral.md)"
        );
        // 旧归档页锚点（sum2012/#OthIssDir）本地化时不得带入当前页（避免死锚）。
        assert_eq!(
            inline_to_md(
                "<a href=\"https://plato.stanford.edu/archives/sum2012/entries/femapproach-analytic/#OthIssDir\">archived version</a>",
                Some("femapproach-analytic")
            ),
            "[archived version](../f/femapproach-analytic.md)"
        );
    }

    #[test]
    fn notes_arbitrary_anchor_maps_to_enclosing_footnote() {
        let mut anchors = HashMap::new();
        anchors.insert("alternate".to_string(), 2u32);
        anchors.insert("note24figa".to_string(), 24u32);
        assert_eq!(
            fix_crossrefs_with_anchors(
                "see [Return](../e/evil.md#fn-note-alternate) and [Figures](../n/natural-deduction.md#fn-note-note24figa)",
                None,
                &anchors
            ),
            "see [Return](../e/evil.md#fn-note-alternate) and [Figures](../n/natural-deduction.md#fn-note-note24figa)"
        );
        assert_eq!(
            fix_crossrefs_with_anchors(
                "see [Return](notes.html#note-alternate) and [Figures](notes.html#note-note24figa)",
                Some("evil"),
                &anchors
            ),
            "see [Return](../e/evil.md#fn-note-2) and [Figures](../e/evil.md#fn-note-24)"
        );
        assert_eq!(
            fix_crossrefs_with_anchors(
                "see [Return](notes.html#note-alternate)\n\n[^note-2]: x",
                None,
                &anchors
            ),
            "see [^note-2]\n\n[^note-2]: x"
        );
    }

    #[test]
    fn sup_sub_native_chars() {
        assert_eq!(inline_to_md("x<sup>2</sup> and H<sub>2</sub>O", None), "x² and H₂O");
    }

    #[test]
    fn sup_sub_html_in_normalize_mode() {
        set_supsub_html(true);
        let out = inline_to_md("V<sub>α</sub>", None);
        set_supsub_html(false);
        assert_eq!(out, "V<sub>α</sub>");
    }

    #[test]
    fn literal_angle_brackets_escaped() {
        // 上游 `&lt;…&gt;` 实体：解码后成标签形态，两端加反斜杠，渲染为字面尖括号
        assert_eq!(inline_to_md("&lt;life&gt;", None), r"\<life\>");
        assert_eq!(
            inline_to_md("&lt;Socrates was wise&gt;", None),
            r"\<Socrates was wise\>"
        );
        // 不匹配 CommonMark 标签语法（属性名含撇号）：按字面渲染，无需转义
        assert_eq!(inline_to_md("&lt;this won’t&gt;", None), "<this won’t>");
        // 白名单标签不进转义路径（真 `<sub>` 由 supsub 处理，见上两例）
        assert_eq!(
            crate::checks::en_lint::literal_tag_spans("<sub>x</sub> <life>"),
            vec![13..19]
        );
    }

    #[test]
    fn notes_link_becomes_footnote_ref() {
        // 同名脚注定义存在：整链接转脚注引用（markdownlint MD051 不判裸 fragment）
        let md = "see [note 10](notes.html#note-10) below\n\n[^note-10]: def";
        assert_eq!(fix_crossrefs(md, None), "see [^note-10] below\n\n[^note-10]: def");
        // 无定义：保留原样，避免悬空
        let md2 = "see [note 3](notes.html#note-3)";
        assert_eq!(fix_crossrefs(md2, None), md2);
        // 上游 `<sup>[3]</sup>` 产生的嵌套方括号链接文字也要转脚注引用
        let md3 = "see [<sup>[3]</sup>](notes.html#note-3)\n\n[^note-3]: def";
        assert_eq!(fix_crossrefs(md3, None), "see [^note-3]\n\n[^note-3]: def");
    }

    #[test]
    fn notes_link_cross_page_for_supplement() {
        // 补充件（本件无定义）：转跨页链接，锚点用 Zola 脚注定义 id `fn-note-N`
        let md = "see [note 12](notes.html#note-12)";
        assert_eq!(
            fix_crossrefs(md, Some("levinas")),
            "see [note 12](../l/levinas.md#fn-note-12)"
        );
        // 本件自带定义时仍转同页脚注引用
        let md2 = "see [note 12](notes.html#note-12)\n\n[^note-12]: x";
        assert_eq!(fix_crossrefs(md2, Some("levinas")), "see [^note-12]\n\n[^note-12]: x");
        // HTML 表格内 href：本件定义 → `#note-N`（曾误写 `#fn-note-N`，死锚）
        let md3 = "<a href=\"notes.html#note-3\">3</a>\n\n[^note-3]: y";
        assert_eq!(fix_crossrefs(md3, None), "<a href=\"#note-3\">3</a>\n\n[^note-3]: y");
        // HTML 表格内 href + 补充件无定义 → 跨页 href（目标为脚注定义 id fn-note-3）
        let md4 = "<a href=\"notes.html#note-3\">3</a>";
        assert_eq!(
            fix_crossrefs(md4, Some("levinas")),
            "<a href=\"../l/levinas.md#fn-note-3\">3</a>"
        );
    }

    #[test]
    fn sub_sup_clean_text() {
        // 对齐 Python test_sub_sup_clean_text
        assert_eq!(inline_to_md("P<sub>H</sub>(E)", None), "P_{H}(E)");
        assert_eq!(inline_to_md("3<sup>rd</sup> century", None), "3ʳᵈ century");
        assert_eq!(inline_to_md("V<sub>alpha</sub>", None), "Vₐₗₚₕₐ");
        assert!(!inline_to_md("V<sub>alpha</sub>", None).contains("<sub>"));
    }

    #[test]
    fn math_entities_decoded() {
        // 对齐 Python test_math_entities_decoded
        let out = inline_to_md(r"\(\beta &lt; \alpha\)", None);
        assert!(!out.contains("&lt;"), "{out}");
        assert!(out.contains("$\\beta < \\alpha$"), "{out}");
    }

    #[test]
    fn inline_math_trims_boundary_whitespace() {
        // 上游 `\( \Box \)`／`\( {\bf B}p,\)` 渲染后不得带 `$ ` 前导空格。
        assert_eq!(inline_to_md(r"\( \Box \)", None), r"$\Box$");
        assert_eq!(inline_to_md(r"\( {\bf B}p,\)", None), r"${\bf B}p,$");
        assert_eq!(inline_to_md(r"\( \phi \)", None), r"$\phi$");
        // 尾随 `\ ` 是 TeX 控制空格，必须保留，否则反斜杠会转义闭合 `$`。
        assert_eq!(inline_to_md(r"\( \sc{TSP} \ \)", None), r"$\sc{TSP} \ $");
        // 展示公式保持原有空白口径，不在此处改写。
        assert_eq!(inline_to_md(r"\[ x \]", None), "$$ x $$");
    }

    #[test]
    fn nested_inline_math_balanced() {
        // 对齐 Python test_nested_inline_math_balanced
        let src =
            r"\(\begin{prooftree} \AxiomC{\(\rA\supset\rB\)}\AxiomC{\(\rA\)}\BinaryInfC{\(\rB\)} \end{prooftree}\)";
        let out = inline_to_md(src, None);
        assert_eq!(out, format!("${}$", &src[2..src.len() - 2]));
        assert_eq!(out.matches('$').count(), 2);
        assert_eq!(crate::yuanwen::macros::math_spans(src, true), vec![(0, src.len())]);
    }

    #[test]
    fn prooftree_commands_normalized() {
        // 对齐 Python test_prooftree_commands_normalized
        let src = r"$$\begin{prooftree} \Axiom$A$ \UnaryInf$B$ \end{prooftree}$$";
        let out = inline_to_md(src, None);
        assert!(out.contains(r"\AxiomC{\(A\)}"), "{out}");
        assert!(out.contains(r"\UnaryInfC{\(B\)}"), "{out}");
        assert!(!out.contains(r"\Axiom$"), "{out}");
        assert_eq!(
            crate::yuanwen::macros::normalize_prooftree(r"\AxiomC{\(A\)}"),
            r"\AxiomC{\(A\)}"
        );
    }

    #[test]
    fn nested_math_in_env_no_sentinel_leak() {
        // 对齐 Python test_nested_math_in_env_no_sentinel_leak
        let html =
            r"\begin{align} \cM \vDash_{v} \forall fX & \mbox{for every \(f\)-variant \(w\) of \(v\)} \end{align}";
        let out = inline_to_md(html, None);
        assert!(!out.contains('\x00'), "{out}");
        assert!(out.contains(r"\(f\)-variant \(w\)"), "{out}");
        assert!(!out.contains("$f$"), "{out}");
    }

    #[test]
    fn note_ref_prefixed_anchor() {
        // 对齐 Python test_note_ref_prefixed_anchor
        let out = inline_to_md(
            r#"x<sup>[<a href="notes.html#note-8" id="ref-8">8</a>]</sup>"#,
            Some("s"),
        );
        assert_eq!(out, "x[^note-8]");
        assert!(!out.contains("note-note"));
    }

    #[test]
    fn subsup_native_unicode() {
        // 对齐 Python test_subsup_native_unicode（x² 已由 sup_sub_native_chars 覆盖）
        assert_eq!(inline_to_md("u(a<sub>1</sub>)", None), "u(a₁)");
        assert_eq!(inline_to_md("S<sub>x</sub>", None), "Sₓ");
        assert_eq!(inline_to_md("v<sub>max</sub>", None), "vₘₐₓ");
        assert_eq!(inline_to_md("X<sup>T</sup>", None), "Xᵀ");
        assert_eq!(inline_to_md("E<sup>−1</sup>", None), "E⁻¹");
        assert_eq!(inline_to_md("E<sub>q</sub>", None), "E_{q}");
        assert_eq!(inline_to_md("a<sup>⊥</sup>", None), "a^{⊥}");
        assert_eq!(inline_to_md("(x<sup>2</sup>)<sup>−1/2</sup>", None), "(x²)^{−1/2}");
        assert_eq!(inline_to_md("<sub><i>x</i></sub>", None), "_{*x*}");
    }

    #[test]
    fn note_ref_and_links() {
        // 对齐 Python test_note_ref_and_links
        let out = inline_to_md(r#"x<sup>[<a href="notes.html#1">1</a>]</sup>"#, Some("s"));
        assert_eq!(out, "x[^note-1]");
        let out = inline_to_md(r#"<a href="basic.html">Supp</a>"#, Some("q"));
        assert_eq!(out, "[Supp](q.basic.md)");
        let out = inline_to_md(r#"<a href="../other/">o</a>"#, None);
        assert_eq!(out, "[o](../o/other.md)");
    }

    #[test]
    fn em_with_trailing_star_escaped() {
        // 对齐 Python test_em_with_trailing_star_escaped
        assert_eq!(inline_to_md("<em>W*</em>", None), "*W\\**");
        assert_eq!(inline_to_md("<em>L**</em>", None), "*L\\*\\**");
        assert_eq!(
            inline_to_md("laws, <em>L*</em>, of nature", None),
            "laws, *L\\**, of nature"
        );
        assert_eq!(inline_to_md("<em>abductive </em>ones", None), "*abductive* ones");
    }

    #[test]
    fn em_with_attributes_keeps_italics() {
        // 对齐 Python test_em_with_attributes_keeps_italics
        assert_eq!(
            inline_to_md(r#"<em lang="zh-Latn-pinyin">dao</em> 道"#, None),
            "*dao* 道"
        );
        assert_eq!(
            inline_to_md(r#"<em style="text-indent:-2em">The Variation</em>, two volumes"#, None),
            "*The Variation*, two volumes"
        );
    }

    #[test]
    fn em_boundary_spaces_moved_outside() {
        // 对齐 Python test_em_boundary_spaces_moved_outside
        assert_eq!(inline_to_md("<em>abductive </em>ones", None), "*abductive* ones");
        assert_eq!(inline_to_md("a<em> x</em>b", None), "a *x*b");
        assert_eq!(inline_to_md("<strong>word </strong>next", None), "**word** next");
        assert_eq!(inline_to_md("<em>x</em>", None), "*x*");
        assert_eq!(inline_to_md("a<em> </em>b", None), "a b");
    }

    #[test]
    fn macro_expanded_math_ws_folded() {
        // qm-collapse 判例：宏模板自带空格 + 源空格叠加成双空格，展开后须再归一。
        crate::yuanwen::macros::set_active(crate::yuanwen::macros::parse_macros_text(
            r#"macros: { near: "\\ \\mathrm{near}\\ " }"#,
        ));
        let got = inline_to_md(r"a \(\near t\) b", None);
        // 清空活动宏表，避免污染其它测试线程。
        crate::yuanwen::macros::set_active(crate::yuanwen::macros::parse_macros_text(""));
        assert_eq!(got, r"a $\ \mathrm{near}\ t$ b", "{got}");
    }

    #[test]
    fn b_tag_bold_preserved() {
        // 对齐 Python test_b_tag_bold_preserved
        assert_eq!(
            inline_to_md("Peirce, C. S. [<b>CP</b>]", None),
            "Peirce, C. S. [**CP**]"
        );
        assert_eq!(inline_to_md("<b>P</b>(<em>H</em>)", None), "**P**(*H*)");
        assert_eq!(inline_to_md("<b><em>x</em>+1</b>", None), "***x*+1**");
        assert_eq!(inline_to_md("<em>a<em>b</em>c</em>", None), "*abc*");
        assert_eq!(inline_to_md("<strong>a<strong>b</strong>c</strong>", None), "**abc**");
        assert_eq!(inline_to_md("a<em>b", None), "ab");
        assert_eq!(inline_to_md("a</em>b", None), "ab");
    }

    #[test]
    fn double_escaped_entity_carried_once() {
        // 对齐 Python test_double_escaped_entity_carried_once
        let out = inline_to_md("the author&rsquo;s &amp;rsquo; note", None);
        assert!(!out.contains("&amp;"), "{out}");
        assert!(out.contains("&rsquo;"), "{out}");
    }

    #[test]
    fn lone_greek_inline_to_text() {
        // 对齐 Python test_lone_greek_inline_to_text
        assert_eq!(inline_to_md(r"\(\omega\)-路径", None), "*ω*-路径");
        assert_eq!(
            inline_to_md(r"解释 \(\omega\) 与 \(\varphi\) 的距离", None),
            "解释 *ω* 与 *φ* 的距离"
        );
        assert_eq!(inline_to_md(r"\(\phi\) 与 \(\varphi\) 同归", None), "*φ* 与 *φ* 同归");
    }

    #[test]
    fn c_deferred_stay_formula() {
        // 对齐 Python test_c_deferred_stay_formula
        assert_eq!(inline_to_md(r"\(\mu\)-演算", None), r"$\mu$-演算");
        assert_eq!(inline_to_md(r"有限字母表 \(\Sigma\)", None), r"有限字母表 $\Sigma$");
        assert_eq!(inline_to_md(r"状态集 \(\Omega\)", None), r"状态集 $\Omega$");
    }

    #[test]
    fn composite_and_primed_stay_formula() {
        // 对齐 Python test_composite_and_primed_stay_formula
        assert_eq!(
            inline_to_md(r"\(\neg\varphi\) 与 \(\varphi \in A\)", None),
            r"$\neg\varphi$ 与 $\varphi \in A$"
        );
        assert_eq!(
            inline_to_md(r"则 \(\omega'\) 取距 \(\omega\) 最近的那个", None),
            r"则 $\omega'$ 取距 *ω* 最近的那个"
        );
        assert_eq!(
            inline_to_md(r"\(\alpha_1\) 换成 \(\alpha\)", None),
            r"$\alpha_1$ 换成 *α*"
        );
    }

    #[test]
    fn display_math_untouched() {
        // 对齐 Python test_display_math_untouched
        assert_eq!(inline_to_md(r"\[\omega\]", None), r"$$\omega$$");
    }

    #[test]
    fn naked_env_wrapped() {
        // 对齐 Python test_naked_env_wrapped
        let src = r"\begin{align}
f_{1}(\{0\}) &amp;= 0 \\
f_{1}(\{1\}) &amp;= 1
\end{align}";
        let expect = r"$$\begin{align} f_{1}(\{0\}) &= 0 \\ f_{1}(\{1\}) &= 1 \end{align}$$";
        assert_eq!(inline_to_md(src, None), expect);
    }

    #[test]
    fn env_already_in_display_delims_not_rewrapped() {
        // 对齐 Python test_env_already_in_display_delims_not_rewrapped
        assert_eq!(
            inline_to_md(r"\[\begin{align} x &= 1 \end{align}\]", None),
            r"$$\begin{align} x &= 1 \end{align}$$"
        );
        assert_eq!(
            inline_to_md(r"$$\begin{align} x &= 1 \end{align}$$", None),
            r"$$\begin{align} x &= 1 \end{align}$$"
        );
    }

    #[test]
    fn prose_with_env_and_inline() {
        // 对齐 Python test_prose_with_env_and_inline
        let src = r"若 \(\Delta\) 为算子，则 \begin{gather} a \\ b \end{gather} 成立";
        let out = inline_to_md(src, None);
        assert!(out.contains(r"$\Delta$"), "{out}");
        assert!(out.contains("$$\\begin{gather}"), "{out}");
    }

    #[test]
    fn textual_note_link_keeps_words() {
        // 对齐 Python test_textual_note_link_keeps_words
        let out = inline_to_md("see\n <a href=\"notes.html#note-6\">note 6</a>.", None);
        assert!(out.contains("[note 6](notes.html#note-6)"), "{out}");
    }

    #[test]
    fn numeric_note_ref_stays_marker() {
        // 对齐 Python test_numeric_note_ref_stays_marker
        let out = inline_to_md(r#"x.<a href="notes.html#note-3" id="ref-3"><sup>[3]</sup></a>"#, None);
        assert!(out.contains("[^note-3]"), "{out}");
        assert!(!out.contains("notes.html#note-3)"), "{out}");
    }

    #[test]
    fn supsub_span_unwrapped_before_emphasis_merge() {
        // 对齐 Python test_supsub_span_unwrapped_before_emphasis_merge
        let out = inline_to_md(
            r#"<em>a</em><span class="supsub"><em>n</em><span class="lower">1</span></span>"#,
            None,
        );
        assert_eq!(out, "*an*1");
    }

    #[test]
    fn unbalanced_paren_in_url_percent_encoded() {
        // 对齐 Python test_unbalanced_paren_in_url_percent_encoded
        let out = inline_to_md(r#"<a href="https://e.org/x?f=1%27)">Zedler</a>, v."#, None);
        assert!(out.contains("%27%29)"), "{out}");
    }

    #[test]
    fn render_chain_no_orphan_close() {
        // 对齐 Python test_render_chain_no_orphan_close
        let html = "<table><tr><td>outer</td><td>inner<table><tr><td><em>B</em>\\<em>A</em></td></tr></table></td></tr></table>";
        let text = inline_to_md(html, Some("t"));
        assert!(text.contains(r"\\<em>A</em>"), "{text}");
        assert_eq!(text.matches("<em>").count(), text.matches("</em>").count());
    }

    fn temp_link_root(tag: &str, entries: &[(&str, &str)], en_files: &[&str]) -> std::path::PathBuf {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-inline-links-{tag}-{}-{nanos}-{n}", std::process::id()));
        std::fs::create_dir_all(root.join("baseline")).unwrap();
        let arr: Vec<serde_json::Value> = entries
            .iter()
            .map(|(s, t)| serde_json::json!({"slug": s, "title": t}))
            .collect();
        std::fs::write(
            root.join("baseline/entries.json"),
            serde_json::json!({"entries": arr}).to_string(),
        )
        .unwrap();
        for rel in en_files {
            let p = root.join(rel);
            if let Some(parent) = p.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(p, "# x\n").unwrap();
        }
        root
    }

    #[test]
    fn missing_entry_link_falls_back_to_plain_text() {
        // ADR-0128：引用标题不在本地条目表 → 退回纯文字；URL 文本以 &#58; 防自动链接。
        let root = temp_link_root("plain", &[("qm-modal", "The Modal Logic of Quantum Mechanics")], &[]);
        let out = {
            let _scope = enter_local_entries(&root);
            inline_to_md(
                "URL = &lt;<a href=\"https://plato.stanford.edu/archives/sum2018/entries/actualism/\">https://plato.stanford.edu/archives/sum2018/entries/actualism/</a>&gt;.",
                Some("qm-modal"),
            )
        };
        assert_eq!(
            out, "URL = <https&#58;//plato.stanford.edu/archives/sum2018/entries/actualism/>.",
            "{out}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_entry_link_resolves_local_title_from_citation() {
        // 引用标题 Heritability 对应本地现存条目的 title → 改指本地 heritability。
        let root = temp_link_root(
            "quote",
            &[
                ("structure-scientific-theories", "Structure of Scientific Theories"),
                ("heritability", "Heritability"),
            ],
            &["en/h/heritability.md"],
        );
        let out = {
            let _scope = enter_local_entries(&root);
            inline_to_md(
                "&ldquo;Heritability,&rdquo; URL = &lt;<a href=\"https://plato.stanford.edu/archives/spr2014/entries/heredity/\">https://plato.stanford.edu/archives/spr2014/entries/heredity/</a>&gt;.",
                Some("structure-scientific-theories"),
            )
        };
        assert_eq!(
            out,
            "“Heritability,” URL = <[https://plato.stanford.edu/archives/spr2014/entries/heredity/](../h/heritability.md)>.",
            "{out}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_entry_link_resolves_display_url_slug() {
        // 上游 href 指向 ethics-computer、显示 URL 是 ethics-internet-research：按显示 URL 的本地条目。
        let root = temp_link_root(
            "display",
            &[
                ("ethics-social-networking", "Ethics of Social Networking"),
                ("ethics-internet-research", "Internet Research Ethics"),
            ],
            &["en/e/ethics-internet-research.md"],
        );
        let out = {
            let _scope = enter_local_entries(&root);
            inline_to_md(
                "&ldquo;Internet Research Ethics,&rdquo; URL=&lt;<a href=\"https://plato.stanford.edu/archives/spr2011/entries/ethics-computer/\">https://plato.stanford.edu/archives/spr2015/entries/ethics-internet-research/</a>&gt;",
                Some("ethics-social-networking"),
            )
        };
        assert_eq!(
            out,
            "“Internet Research Ethics,” URL=<[https://plato.stanford.edu/archives/spr2015/entries/ethics-internet-research/](../e/ethics-internet-research.md)>",
            "{out}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_entry_title_matching_self_falls_back_to_text() {
        // heritability 的 Editor's Note 指向前条 heredity；同名候选即本页，自链无意义 → 纯文字。
        let root = temp_link_root("self", &[("heritability", "Heritability")], &["en/h/heritability.md"]);
        let out = {
            let _scope = enter_local_entries(&root);
            inline_to_md(
                "<a href=\"https://plato.stanford.edu/archives/win2023/entries/heredity/\">Heritability</a>",
                Some("heritability"),
            )
        };
        assert_eq!(out, "Heritability", "{out}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn existing_local_entry_still_localized_under_scope() {
        let root = temp_link_root("exists", &[("alpha", "Alpha"), ("beta", "Beta")], &["en/a/alpha.md"]);
        let out = {
            let _scope = enter_local_entries(&root);
            inline_to_md(
                "<a href=\"https://plato.stanford.edu/entries/alpha/\">Alpha</a>",
                Some("beta"),
            )
        };
        assert_eq!(out, "[Alpha](../a/alpha.md)", "{out}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
