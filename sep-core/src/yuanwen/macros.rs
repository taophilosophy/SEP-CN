//! local.js 宏表与 prooftree 规范化（自 `tools/yuanwen.py` 2026-12-10／12-11 改动迁移）。
//!
//! 背景：SEP 的 `html/<slug>/local.js` 定义 `tex.macros`（`\rA`、`\CPC`、`\turnstile`
//! 等）；站点不执行上游 JS。转换层只解析 `macros: { … }` 字面量并在数学体内展开，
//! 保留“零执行上游 JS”的边界。另含 bussproofs 4 的 `\Axiom$…$` → `\AxiomC{\(…\)}`
//! 规范化，以及 `\(…\)`／`\[…\]` 的平衡匹配（prooftree 内层公式判例）。

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::LazyLock;

static MACROS_KEY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bmacros\s*:").unwrap());
static PROOFTREE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)\\begin\{prooftree\}.*?\\end\{prooftree\}").unwrap());
static PROOFTREE_INF_RE: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(
        r"\\(Axiom|UnaryInf|BinaryInf|TrinaryInf|QuaternaryInf|QuinaryInf)(?![A-Za-z])\s*\$((?:\\.|[^$\\])*)\$",
    )
    .unwrap()
});

#[derive(Clone, Debug)]
pub struct MacroDef {
    pub definition: String,
    pub argc: usize,
}

pub type MacroTable = HashMap<String, MacroDef>;

thread_local! {
    /// 当前词条的活动宏表。`convert check-all` 以 rayon 按词条并行，
    /// 每件在单线程内完成渲染，thread-local 与 Python 的 `_ACTIVE_MACROS` 同语义。
    static ACTIVE: RefCell<Option<Rc<MacroTable>>> = const { RefCell::new(None) };
}

pub fn set_active(table: MacroTable) {
    ACTIVE.with(|v| *v.borrow_mut() = Some(Rc::new(table)));
}

pub fn active() -> Option<Rc<MacroTable>> {
    ACTIVE.with(|v| v.borrow().clone())
}

/// 读 `html/<slug>/local.js` 并解析宏表；缺件或解析失败返回空表（与 Python 同）。
pub fn load(root: &Path, slug: &str) -> MacroTable {
    if slug.is_empty()
        || slug.contains("..")
        || !slug
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-')
    {
        return MacroTable::new();
    }
    let path = root.join("html").join(slug).join("local.js");
    let Ok(canonical_root) = root.canonicalize() else {
        return MacroTable::new();
    };
    let Ok(canonical) = path.canonicalize() else {
        return MacroTable::new();
    };
    if !canonical.starts_with(&canonical_root) {
        return MacroTable::new();
    }
    match std::fs::read_to_string(&canonical) {
        Ok(text) => parse_macros_text(&text),
        Err(_) => MacroTable::new(),
    }
}

fn skip_js_ws(text: &[char], mut i: usize) -> usize {
    while i < text.len() {
        if matches!(text[i], ' ' | '\t' | '\r' | '\n') {
            i += 1;
        } else if text[i] == '/' && i + 1 < text.len() && text[i + 1] == '/' {
            let mut j = i + 2;
            while j < text.len() && text[j] != '\n' {
                j += 1;
            }
            i = if j < text.len() { j + 1 } else { text.len() };
        } else if text[i] == '/' && i + 1 < text.len() && text[i + 1] == '*' {
            let mut j = i + 2;
            while j + 1 < text.len() && !(text[j] == '*' && text[j + 1] == '/') {
                j += 1;
            }
            i = if j + 1 < text.len() { j + 2 } else { text.len() };
        } else {
            break;
        }
    }
    i
}

fn js_unquote(text: &[char], i: usize) -> Result<(String, usize), ()> {
    let quote = *text.get(i).ok_or(())?;
    if quote != '\'' && quote != '"' {
        return Err(());
    }
    let mut j = i + 1;
    let mut out = String::new();
    while j < text.len() {
        let ch = text[j];
        if ch == quote {
            return Ok((out, j + 1));
        }
        if ch == '\\' {
            if j + 1 >= text.len() {
                return Err(());
            }
            let nxt = text[j + 1];
            match nxt {
                'n' => {
                    out.push('\n');
                    j += 2;
                }
                't' => {
                    out.push('\t');
                    j += 2;
                }
                'r' => {
                    out.push('\r');
                    j += 2;
                }
                'u' => {
                    let hex: String = text.get(j + 2..j + 6).ok_or(())?.iter().collect();
                    let code = u32::from_str_radix(&hex, 16).map_err(|_| ())?;
                    out.push(char::from_u32(code).ok_or(())?);
                    j += 6;
                }
                _ => {
                    out.push(nxt);
                    j += 2;
                }
            }
            continue;
        }
        out.push(ch);
        j += 1;
    }
    Err(())
}

/// 解析 `macros: { … }` 的字面量；只接受字符串或 `[字符串, 数字]`，失败返回空表。
pub fn parse_macros_text(text: &str) -> MacroTable {
    let chars: Vec<char> = text.chars().collect();
    let Some(m) = MACROS_KEY_RE.find(text) else {
        return MacroTable::new();
    };
    // 正则给的是字节偏移；转为字符偏移（text[..m.end()] 必为字符边界）。
    let mut i = text[..m.end()].chars().count();
    i = skip_js_ws(&chars, i);
    if chars.get(i) != Some(&'{') {
        return MacroTable::new();
    }
    i += 1;
    let mut macros = MacroTable::new();
    loop {
        i = skip_js_ws(&chars, i);
        if i >= chars.len() || chars[i] == '}' {
            break;
        }
        let (key, ni) = if chars[i] == '\'' || chars[i] == '"' {
            match js_unquote(&chars, i) {
                Ok(v) => v,
                Err(_) => break,
            }
        } else {
            let mut j = i;
            while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_' || chars[j] == '$') {
                j += 1;
            }
            (chars[i..j].iter().collect(), j)
        };
        i = skip_js_ws(&chars, ni);
        if chars.get(i) != Some(&':') {
            break;
        }
        i = skip_js_ws(&chars, i + 1);
        if i < chars.len() && (chars[i] == '\'' || chars[i] == '"') {
            let Ok((value, ni)) = js_unquote(&chars, i) else {
                break;
            };
            i = ni;
            macros.insert(
                key,
                MacroDef {
                    definition: value,
                    argc: 0,
                },
            );
        } else if chars.get(i) == Some(&'[') {
            i = skip_js_ws(&chars, i + 1);
            if i >= chars.len() || (chars[i] != '\'' && chars[i] != '"') {
                break;
            }
            let Ok((value, ni)) = js_unquote(&chars, i) else {
                break;
            };
            i = skip_js_ws(&chars, ni);
            let mut argc = 0usize;
            if chars.get(i) == Some(&',') {
                i = skip_js_ws(&chars, i + 1);
                let mut j = i;
                while j < chars.len() && chars[j].is_ascii_digit() {
                    j += 1;
                }
                if j > i {
                    argc = chars[i..j].iter().collect::<String>().parse().unwrap_or(0);
                    i = j;
                }
                i = skip_js_ws(&chars, i);
            }
            if chars.get(i) != Some(&']') {
                break;
            }
            i += 1;
            macros.insert(
                key,
                MacroDef {
                    definition: value,
                    argc,
                },
            );
        } else {
            break;
        }
        i = skip_js_ws(&chars, i);
        if chars.get(i) == Some(&',') {
            i += 1;
        }
    }
    macros
}

fn brace_arg(text: &[char], i: usize) -> Option<(String, usize)> {
    if text.get(i) != Some(&'{') {
        return None;
    }
    let mut depth = 1usize;
    let mut j = i + 1;
    let mut out = String::new();
    while j < text.len() {
        let ch = text[j];
        if ch == '\\' && j + 1 < text.len() {
            out.push(ch);
            out.push(text[j + 1]);
            j += 2;
            continue;
        }
        if ch == '{' {
            depth += 1;
        } else if ch == '}' {
            depth -= 1;
            if depth == 0 {
                return Some((out, j + 1));
            }
        }
        out.push(ch);
        j += 1;
    }
    None
}

pub fn expand(tex: &str, macros: &MacroTable) -> String {
    expand_depth(tex, macros, 0)
}

fn expand_depth(tex: &str, macros: &MacroTable, depth: usize) -> String {
    if macros.is_empty() || depth > 8 || !tex.contains('\\') {
        return tex.to_string();
    }
    let chars: Vec<char> = tex.chars().collect();
    let mut out = String::with_capacity(tex.len());
    let mut i = 0usize;
    let n = chars.len();
    while i < n {
        if chars[i] != '\\' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        if i + 1 < n && chars[i + 1] == '\\' {
            out.push('\\');
            out.push('\\');
            i += 2;
            continue;
        }
        let mut j = i + 1;
        while j < n && chars[j].is_alphabetic() {
            j += 1;
        }
        let name: String = chars[i + 1..j].iter().collect();
        if !name.is_empty()
            && let Some(def) = macros.get(&name)
        {
            let mut k = j;
            let mut args: Vec<String> = Vec::new();
            let mut ok = true;
            for _ in 0..def.argc {
                while k < n && matches!(chars[k], ' ' | '\t' | '\r' | '\n') {
                    k += 1;
                }
                if k < n && chars[k] == '{' {
                    match brace_arg(&chars, k) {
                        Some((arg, k2)) => {
                            args.push(arg);
                            k = k2;
                        }
                        None => {
                            ok = false;
                            break;
                        }
                    }
                } else {
                    ok = false;
                    break;
                }
            }
            if ok {
                let mut repl = def.definition.clone();
                for (idx, arg) in args.iter().enumerate() {
                    repl = repl.replace(&format!("#{}", idx + 1), arg);
                }
                out.push_str(&expand_depth(&repl, macros, depth + 1));
                i = k;
                continue;
            }
        }
        out.push('\\');
        i += 1;
    }
    out
}

pub fn expand_active(tex: &str) -> String {
    match active() {
        Some(table) => expand(tex, &table),
        None => tex.to_string(),
    }
}

/// 反向收拢：把已展开的宏定义文本还原为 `\name`／`\name{arg}`（[`expand`] 的逆）。
///
/// 用于 B3.2 逆向装配：en 归一后的数学体里宏已展开，而冻结 `html/` 仍保留宏名
/// （`\XOR`、`\ket{…}` 等）；R(md) 必须收拢回宏名才能与 H0 文字层相等。
/// 定义先按 [`expand`] 展开嵌套宏并保留 `#n` 占位，再按展开模板做匹配替换。
pub fn collapse(tex: &str, macros: &MacroTable) -> String {
    if macros.is_empty() || !tex.contains('\\') {
        return tex.to_string();
    }
    let mut out = tex.to_string();
    for _ in 0..4 {
        let before = out.clone();
        out = collapse_once(&out, macros);
        if out == before {
            break;
        }
    }
    out
}

/// 按账收拢：`uses` 是 html 侧实际用到的宏名序列（文档序），只收拢账上出现的宏，
/// 且按出现序匹配模板——避免把字面 `\mathbf{P}` 误收成 `\P`（artificial-intelligence 判例）。
/// `idx` 是跨数学区间共享的游标；当前区间找不到下一个宏的展开形时留待后续区间。
pub fn collapse_with_uses(tex: &str, macros: &MacroTable, uses: &[String], idx: &mut usize) -> String {
    if macros.is_empty() || uses.is_empty() || !tex.contains('\\') {
        return tex.to_string();
    }
    let mut body = tex.to_string();
    let mut cursor = 0usize;
    while *idx < uses.len() {
        let name = &uses[*idx];
        let Some(def) = macros.get(name) else {
            *idx += 1;
            continue;
        };
        let templ = macro_template(name, def, macros);
        if templ.is_empty() || templ == format!("\\{name}") {
            *idx += 1;
            continue;
        }
        let hit = if def.argc == 0 {
            body[cursor..].find(&templ).map(|rel| {
                let pos = cursor + rel;
                let new_body = format!("{}\\{name}{}", &body[..pos], &body[pos + templ.len()..]);
                (new_body, pos)
            })
        } else {
            replace_next_arg(&body, &templ, name, def.argc, cursor)
        };
        match hit {
            Some((new_body, start)) => {
                body = new_body;
                cursor = start;
                *idx += 1;
            }
            None => break,
        }
    }
    body
}

fn macro_template(name: &str, def: &MacroDef, macros: &MacroTable) -> String {
    let argc = def.argc;
    let mut templ = def.definition.clone();
    for k in 1..=argc {
        templ = templ.replace(&format!("#{k}"), &format!("\x00{k}\x00"));
    }
    templ = expand_depth(&templ, macros, 0);
    for k in 1..=argc {
        templ = templ.replace(&format!("\x00{k}\x00"), &format!("#{k}"));
    }
    let _ = name;
    templ
}

fn arg_template_regex(templ: &str, argc: usize) -> Option<(Regex, Vec<usize>)> {
    let chars: Vec<char> = templ.chars().collect();
    let mut literals: Vec<String> = vec![String::new()];
    let mut groups: Vec<usize> = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '#' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 {
                let digits: String = chars[i + 1..j].iter().collect();
                let num: usize = digits.parse().unwrap_or(0);
                if (1..=argc).contains(&num) {
                    groups.push(num);
                    literals.push(String::new());
                    i = j;
                    continue;
                }
            }
        }
        if let Some(last) = literals.last_mut() {
            last.push(chars[i]);
        }
        i += 1;
    }
    if groups.is_empty() {
        return None;
    }
    let mut pattern = String::new();
    pattern.push_str(&regex::escape(&literals[0]));
    for (gi, _) in groups.iter().enumerate() {
        pattern.push_str("(.+?)");
        pattern.push_str(&regex::escape(&literals[gi + 1]));
    }
    Regex::new(&pattern).ok().map(|re| (re, groups))
}

fn arg_replacement(caps: &regex::Captures, groups: &[usize], name: &str, argc: usize) -> Option<String> {
    let mut vals: Vec<Option<&str>> = vec![None; argc + 1];
    for (gi, num) in groups.iter().enumerate() {
        let v = caps.get(gi + 1).map_or("", |m| m.as_str());
        match vals[*num] {
            Some(prev) if prev != v => return None,
            _ => vals[*num] = Some(v),
        }
    }
    if vals[1..].iter().any(Option::is_none) {
        return None;
    }
    let mut rep = format!("\\{name}");
    for v in &vals[1..] {
        rep.push('{');
        rep.push_str(v.unwrap_or(""));
        rep.push('}');
    }
    if rep == caps[0] { None } else { Some(rep) }
}

fn replace_next_arg(body: &str, templ: &str, name: &str, argc: usize, cursor: usize) -> Option<(String, usize)> {
    let (re, groups) = arg_template_regex(templ, argc)?;
    let mut offset = cursor;
    while offset <= body.len() && body.is_char_boundary(offset) {
        let caps = re.captures(&body[offset..])?;
        let m = caps.get(0)?;
        let start = offset + m.start();
        if let Some(rep) = arg_replacement(&caps, &groups, name, argc) {
            let new_body = format!("{}{}{}", &body[..start], rep, &body[offset + m.end()..]);
            return Some((new_body, start));
        }
        let ch_len = body[offset + m.start()..].chars().next()?.len_utf8();
        offset = offset + m.start() + ch_len;
    }
    None
}

fn collapse_once(tex: &str, macros: &MacroTable) -> String {
    let mut items: Vec<(String, String, usize)> = Vec::new();
    for (name, def) in macros {
        let templ = macro_template(name, def, macros);
        if templ.is_empty() || templ == format!("\\{name}") {
            continue;
        }
        items.push((templ, name.clone(), def.argc));
    }
    // 长模板先替换，避免短模板吃掉长模板的前缀。
    items.sort_by_key(|a| std::cmp::Reverse(a.0.len()));
    let mut out = tex.to_string();
    for (templ, name, argc) in items {
        if argc == 0 {
            let rep = format!("\\{name}");
            if out.contains(&templ) {
                out = out.replace(&templ, &rep);
            }
        } else {
            out = collapse_arg_template(&out, &templ, &name, argc);
        }
    }
    out
}

fn collapse_arg_template(tex: &str, templ: &str, name: &str, argc: usize) -> String {
    let Some((re, groups)) = arg_template_regex(templ, argc) else {
        return tex.to_string();
    };
    re.replace_all(tex, |caps: &regex::Captures| {
        arg_replacement(caps, &groups, name, argc).unwrap_or_else(|| caps[0].to_string())
    })
    .to_string()
}

/// `\Axiom$…$` → `\AxiomC{\(…\)}`（只在 prooftree 环境内；已是 `…C` 的不动）。
pub fn normalize_prooftree(text: &str) -> String {
    PROOFTREE_RE
        .replace_all(text, |caps: &regex::Captures<'_>| {
            let block = caps.get(0).map_or("", |m| m.as_str());
            PROOFTREE_INF_RE
                .replace_all(block, |caps: &fancy_regex::Captures<'_, str>| {
                    let name = caps.get(1).map_or("", |m| m.as_str());
                    let body = caps.get(2).map_or("", |m| m.as_str());
                    format!("\\{name}C{{\\({body}\\)}}")
                })
                .to_string()
        })
        .to_string()
}

/// 平衡匹配 `\(…\)`／`\[…\]`；跳过 `\\(`（TeX 换行，不是定界符）。
fn math_span_end(s: &str, i: usize, opener: &str, closer: &str) -> Option<usize> {
    if !s[i..].starts_with(opener) {
        return None;
    }
    if i > 0 && s.as_bytes()[i - 1] == b'\\' {
        return None;
    }
    let mut depth = 1usize;
    let mut j = i + opener.len();
    while j < s.len() {
        if s[j..].starts_with(opener) && (j == 0 || s.as_bytes()[j - 1] != b'\\') {
            depth += 1;
            j += opener.len();
            continue;
        }
        if s[j..].starts_with(closer) && (j == 0 || s.as_bytes()[j - 1] != b'\\') {
            depth -= 1;
            j += closer.len();
            if depth == 0 {
                return Some(j);
            }
            continue;
        }
        let ch = s[j..].chars().next()?;
        j += ch.len_utf8();
    }
    None
}

/// 按出现顺序返回数学跨度 `(start, end)`；`dollar=true` 时先认 `$$…$$`。
pub fn math_spans(s: &str, dollar: bool) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut i = 0usize;
    let n = s.len();
    while i < n {
        if dollar
            && s[i..].starts_with("$$")
            && let Some(rel) = s[i + 2..].find("$$")
        {
            let j = i + 2 + rel;
            out.push((i, j + 2));
            i = j + 2;
            continue;
        }
        let mut matched = false;
        for (opener, closer) in [("\\[", "\\]"), ("\\(", "\\)")] {
            if let Some(end) = math_span_end(s, i, opener, closer) {
                out.push((i, end));
                i = end;
                matched = true;
                break;
            }
        }
        if matched {
            continue;
        }
        let ch = s[i..].chars().next().expect("非空串的字符");
        i += ch.len_utf8();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_macro_literals() {
        let text = r#"window.MathJax = { tex: { macros: { rA: "\\mathbb{A}", CPC: ["\\mathsf{CPC}", 1], turnstile: "\\vdash" } } };"#;
        let m = parse_macros_text(text);
        assert_eq!(m["rA"].definition, r"\mathbb{A}");
        assert_eq!(m["CPC"].argc, 1);
        assert_eq!(m["turnstile"].definition, r"\vdash");
    }

    #[test]
    fn expand_with_args_and_recursion() {
        let text = r#"macros: { a: "\\alpha", b: ["\\beta{#1}", 1], c: "\\b{x}" }"#;
        let m = parse_macros_text(text);
        assert_eq!(expand(r"\a + \b{y} + \c", &m), r"\alpha + \beta{y} + \beta{x}");
    }

    #[test]
    fn nested_math_spans_are_balanced() {
        let s = r"前 \(\AxiomC{\(x\)}\) 后";
        let spans = math_spans(s, true);
        assert_eq!(spans.len(), 1);
        assert_eq!(&s[spans[0].0..spans[0].1], r"\(\AxiomC{\(x\)}\)");
        assert!(math_spans(r"\\(a\)", true).is_empty());
    }

    #[test]
    fn prooftree_normalized() {
        let s = r"\begin{prooftree}\Axiom$p$ \UnaryInf$q$\end{prooftree}";
        assert_eq!(
            normalize_prooftree(s),
            r"\begin{prooftree}\AxiomC{\(p\)} \UnaryInfC{\(q\)}\end{prooftree}"
        );
    }

    #[test]
    fn local_macros_expand() {
        // 对齐 Python test_local_macros_expand
        let text = r#"
        window.MathJax = {
            TeX: { Macros: {
                rA: "\\text{A}",
                turnstile: ['\\mathbin{\\scriptsize #1}', 1],
            } }
        };
        "#;
        let macros = parse_macros_text(text);
        assert_eq!(macros["rA"].definition, r"\text{A}");
        assert_eq!(macros["rA"].argc, 0);
        assert_eq!(macros["turnstile"].definition, r"\mathbin{\scriptsize #1}");
        assert_eq!(macros["turnstile"].argc, 1);
        assert_eq!(expand(r"\rA", &macros), r"\text{A}");
        assert_eq!(expand(r"\turnstile{\CPC}", &macros), r"\mathbin{\scriptsize \CPC}");
    }

    #[test]
    fn collapse_reverses_expand() {
        let text = r#"
        window.MathJax = { TeX: { Macros: {
            amp: "\\mathbin{\\&}",
            bfrac: ["{^{#1}\\unicode{x2044}_{#2}}", 2],
            ket: ["{\\lvert #1 \\rangle}", 1],
        } } };
        "#;
        let macros = parse_macros_text(text);
        assert_eq!(collapse(r"A \mathbin{\&} B", &macros), r"A \amp B");
        assert_eq!(collapse(r"{^{1}\unicode{x2044}_{2}}", &macros), r"\bfrac{1}{2}");
        assert_eq!(collapse(r"{\lvert \psi_1 \rangle}", &macros), r"\ket{\psi_1}");
        // 展开→收拢往返
        assert_eq!(
            collapse(&expand(r"\bfrac{2}{3} \amp", &macros), &macros),
            r"\bfrac{2}{3} \amp"
        );
    }
}
