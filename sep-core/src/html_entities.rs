//! HTML 实体解码（与 Python `html.unescape` 对齐；表为 html/ 冻结语料实测用到的
//! 243 个命名实体，数值引用按 CPython 规则处理）。
//!
//! 生成方式：扫描 `html/**/*.html` 的 `&name;` 并取 `html.unescape` 结果；语料冻结
//! （ADR-0062），新增词条若引入表外实体，按同一脚本补表。

use std::collections::HashMap;
use std::sync::LazyLock;

const ENTITIES: [(&str, char); 244] = [
    ("AElig", '\u{00C6}'),
    ("Aacute", '\u{00C1}'),
    ("Acirc", '\u{00C2}'),
    ("Agrave", '\u{00C0}'),
    ("Alpha", '\u{0391}'),
    ("Amacr", '\u{0100}'),
    ("Aring", '\u{00C5}'),
    ("Auml", '\u{00C4}'),
    ("Beta", '\u{0392}'),
    ("Ccedil", '\u{00C7}'),
    ("Chi", '\u{03A7}'),
    ("Dagger", '\u{2021}'),
    ("Delta", '\u{0394}'),
    ("Eacute", '\u{00C9}'),
    ("Ecirc", '\u{00CA}'),
    ("Egrave", '\u{00C8}'),
    ("Epsilon", '\u{0395}'),
    ("Eta", '\u{0397}'),
    ("Euml", '\u{00CB}'),
    ("Gamma", '\u{0393}'),
    ("Iacute", '\u{00CD}'),
    ("Icirc", '\u{00CE}'),
    ("Iota", '\u{0399}'),
    ("Kappa", '\u{039A}'),
    ("Lambda", '\u{039B}'),
    ("Mu", '\u{039C}'),
    ("Ntilde", '\u{00D1}'),
    ("Nu", '\u{039D}'),
    ("OElig", '\u{0152}'),
    ("Oacute", '\u{00D3}'),
    ("Ocirc", '\u{00D4}'),
    ("Omega", '\u{03A9}'),
    ("Omicron", '\u{039F}'),
    ("Oslash", '\u{00D8}'),
    ("Ouml", '\u{00D6}'),
    ("Phi", '\u{03A6}'),
    ("Pi", '\u{03A0}'),
    ("Prime", '\u{2033}'),
    ("Psi", '\u{03A8}'),
    ("Rho", '\u{03A1}'),
    ("Scaron", '\u{0160}'),
    ("Sigma", '\u{03A3}'),
    ("Tau", '\u{03A4}'),
    ("Theta", '\u{0398}'),
    ("Uacute", '\u{00DA}'),
    ("Upsilon", '\u{03A5}'),
    ("Uuml", '\u{00DC}'),
    ("Vdash", '\u{22A9}'),
    ("Xi", '\u{039E}'),
    ("Zeta", '\u{0396}'),
    ("aacute", '\u{00E1}'),
    ("abreve", '\u{0103}'),
    ("acirc", '\u{00E2}'),
    ("acute", '\u{00B4}'),
    ("aelig", '\u{00E6}'),
    ("agrave", '\u{00E0}'),
    ("alefsym", '\u{2135}'),
    ("alpha", '\u{03B1}'),
    ("amacr", '\u{0101}'),
    ("amp", '\u{0026}'),
    ("and", '\u{2227}'),
    ("ang", '\u{2220}'),
    ("aring", '\u{00E5}'),
    ("asymp", '\u{2248}'),
    ("atilde", '\u{00E3}'),
    ("auml", '\u{00E4}'),
    ("bdquo", '\u{201E}'),
    ("beta", '\u{03B2}'),
    ("brvbar", '\u{00A6}'),
    ("bull", '\u{2022}'),
    ("cacute", '\u{0107}'),
    ("cap", '\u{2229}'),
    ("ccaron", '\u{010D}'),
    ("ccedil", '\u{00E7}'),
    ("cedil", '\u{00B8}'),
    ("cent", '\u{00A2}'),
    ("chi", '\u{03C7}'),
    ("circ", '\u{02C6}'),
    ("cong", '\u{2245}'),
    ("copy", '\u{00A9}'),
    ("cup", '\u{222A}'),
    ("curren", '\u{00A4}'),
    ("dagger", '\u{2020}'),
    ("darr", '\u{2193}'),
    ("dash", '\u{2010}'),
    ("deg", '\u{00B0}'),
    ("delta", '\u{03B4}'),
    ("eacute", '\u{00E9}'),
    ("ecaron", '\u{011B}'),
    ("ecirc", '\u{00EA}'),
    ("egrave", '\u{00E8}'),
    ("emacr", '\u{0113}'),
    ("empty", '\u{2205}'),
    ("emsp", '\u{2003}'),
    ("ensp", '\u{2002}'),
    ("epsilon", '\u{03B5}'),
    ("equiv", '\u{2261}'),
    ("eta", '\u{03B7}'),
    ("eth", '\u{00F0}'),
    ("euml", '\u{00EB}'),
    ("euro", '\u{20AC}'),
    ("exist", '\u{2203}'),
    ("fnof", '\u{0192}'),
    ("forall", '\u{2200}'),
    ("frac12", '\u{00BD}'),
    ("frac13", '\u{2153}'),
    ("frac14", '\u{00BC}'),
    ("frac34", '\u{00BE}'),
    ("frasl", '\u{2044}'),
    ("gamma", '\u{03B3}'),
    ("ge", '\u{2265}'),
    ("gt", '\u{003E}'),
    ("hArr", '\u{21D4}'),
    ("harr", '\u{2194}'),
    ("hellip", '\u{2026}'),
    ("iacute", '\u{00ED}'),
    ("icirc", '\u{00EE}'),
    ("igrave", '\u{00EC}'),
    ("imacr", '\u{012B}'),
    ("image", '\u{2111}'),
    ("infin", '\u{221E}'),
    ("int", '\u{222B}'),
    ("iota", '\u{03B9}'),
    ("iquest", '\u{00BF}'),
    ("isin", '\u{2208}'),
    ("iuml", '\u{00EF}'),
    ("kappa", '\u{03BA}'),
    ("lArr", '\u{21D0}'),
    ("lambda", '\u{03BB}'),
    ("lang", '\u{27E8}'),
    ("langle", '\u{27E8}'),
    ("laquo", '\u{00AB}'),
    ("larr", '\u{2190}'),
    ("lceil", '\u{2308}'),
    ("ldquo", '\u{201C}'),
    ("le", '\u{2264}'),
    ("leftrightarrow", '\u{2194}'),
    ("lg", '\u{2276}'),
    ("lowast", '\u{2217}'),
    ("loz", '\u{25CA}'),
    ("lrm", '\u{200E}'),
    ("lsaquo", '\u{2039}'),
    ("lsquo", '\u{2018}'),
    ("lt", '\u{003C}'),
    ("macr", '\u{00AF}'),
    ("mdash", '\u{2014}'),
    ("micro", '\u{00B5}'),
    ("middot", '\u{00B7}'),
    ("minus", '\u{2212}'),
    ("mldr", '\u{2026}'),
    ("models", '\u{22A7}'),
    ("mu", '\u{03BC}'),
    ("nacute", '\u{0144}'),
    ("nbsp", '\u{00A0}'),
    ("ndash", '\u{2013}'),
    ("ne", '\u{2260}'),
    ("ni", '\u{220B}'),
    ("not", '\u{00AC}'),
    ("notin", '\u{2209}'),
    ("ntilde", '\u{00F1}'),
    ("nu", '\u{03BD}'),
    ("oacute", '\u{00F3}'),
    ("ocirc", '\u{00F4}'),
    ("oelig", '\u{0153}'),
    ("ograve", '\u{00F2}'),
    ("omacr", '\u{014D}'),
    ("omega", '\u{03C9}'),
    ("omicron", '\u{03BF}'),
    ("oplus", '\u{2295}'),
    ("or", '\u{2228}'),
    ("ordm", '\u{00BA}'),
    ("oslash", '\u{00F8}'),
    ("otilde", '\u{00F5}'),
    ("otimes", '\u{2297}'),
    ("ouml", '\u{00F6}'),
    ("para", '\u{00B6}'),
    ("part", '\u{2202}'),
    ("percnt", '\u{0025}'),
    ("permil", '\u{2030}'),
    ("perp", '\u{22A5}'),
    ("phi", '\u{03C6}'),
    ("pi", '\u{03C0}'),
    ("plusmn", '\u{00B1}'),
    ("pound", '\u{00A3}'),
    ("prime", '\u{2032}'),
    ("prod", '\u{220F}'),
    ("psi", '\u{03C8}'),
    ("quot", '\u{0022}'),
    ("rArr", '\u{21D2}'),
    ("radic", '\u{221A}'),
    ("rang", '\u{27E9}'),
    ("rangle", '\u{27E9}'),
    ("raquo", '\u{00BB}'),
    ("rarr", '\u{2192}'),
    ("rcaron", '\u{0159}'),
    ("rceil", '\u{2309}'),
    ("rdquo", '\u{201D}'),
    ("real", '\u{211C}'),
    ("rho", '\u{03C1}'),
    ("rlm", '\u{200F}'),
    ("rsaquo", '\u{203A}'),
    ("rsquo", '\u{2019}'),
    ("sacute", '\u{015B}'),
    ("sbquo", '\u{201A}'),
    ("scaron", '\u{0161}'),
    ("sdot", '\u{22C5}'),
    ("sect", '\u{00A7}'),
    ("shy", '\u{00AD}'),
    ("sigma", '\u{03C3}'),
    ("sigmaf", '\u{03C2}'),
    ("sim", '\u{223C}'),
    ("sub", '\u{2282}'),
    ("sube", '\u{2286}'),
    ("subseteq", '\u{2286}'),
    ("sum", '\u{2211}'),
    ("sup", '\u{2283}'),
    ("sup2", '\u{00B2}'),
    ("supe", '\u{2287}'),
    ("szlig", '\u{00DF}'),
    ("tau", '\u{03C4}'),
    ("there4", '\u{2234}'),
    ("theta", '\u{03B8}'),
    ("thinsp", '\u{2009}'),
    ("thorn", '\u{00FE}'),
    ("tilde", '\u{02DC}'),
    ("times", '\u{00D7}'),
    ("trade", '\u{2122}'),
    ("uacute", '\u{00FA}'),
    ("uarr", '\u{2191}'),
    ("ucirc", '\u{00FB}'),
    ("ugrave", '\u{00F9}'),
    ("umacr", '\u{016B}'),
    ("uml", '\u{00A8}'),
    ("upsilon", '\u{03C5}'),
    ("uuml", '\u{00FC}'),
    ("weierp", '\u{2118}'),
    ("xcap", '\u{22C2}'),
    ("xcup", '\u{22C3}'),
    ("xi", '\u{03BE}'),
    ("yacute", '\u{00FD}'),
    ("yen", '\u{00A5}'),
    ("yuml", '\u{00FF}'),
    ("zacute", '\u{017A}'),
    ("zeta", '\u{03B6}'),
];

/// 无分号也合法的 legacy 实体（CPython html5 表中不带 ';' 的键，限语料用到的）。
const LEGACY: [&str; 84] = [
    "AElig", "Aacute", "Acirc", "Agrave", "Aring", "Auml", "Ccedil", "Eacute", "Ecirc", "Egrave",
    "Euml", "Iacute", "Icirc", "Ntilde", "Oacute", "Ocirc", "Oslash", "Ouml", "Uacute", "Uuml",
    "aacute", "acirc", "acute", "aelig", "agrave", "amp", "aring", "atilde", "auml", "brvbar",
    "ccedil", "cedil", "cent", "copy", "curren", "deg", "eacute", "ecirc", "egrave", "eth", "euml",
    "frac12", "frac14", "frac34", "gt", "iacute", "icirc", "igrave", "iquest", "iuml", "laquo",
    "lt", "macr", "micro", "middot", "nbsp", "not", "ntilde", "oacute", "ocirc", "ograve", "ordm",
    "oslash", "otilde", "ouml", "para", "plusmn", "pound", "quot", "raquo", "sect", "shy", "sup2",
    "szlig", "thorn", "times", "uacute", "ucirc", "ugrave", "uml", "uuml", "yacute", "yen", "yuml",
];

static MAP: LazyLock<HashMap<&'static str, char>> =
    LazyLock::new(|| ENTITIES.iter().copied().collect());
static LEGACY_SET: LazyLock<std::collections::HashSet<&'static str>> =
    LazyLock::new(|| LEGACY.iter().copied().collect());

/// CPython `html.unescape` 的 C1 区映射（Windows-1252）。
fn cp1252(cp: u32) -> Option<char> {
    let c = match cp {
        0x80 => '\u{20AC}',
        0x82 => '\u{201A}',
        0x83 => '\u{0192}',
        0x84 => '\u{201E}',
        0x85 => '\u{2026}',
        0x86 => '\u{2020}',
        0x87 => '\u{2021}',
        0x88 => '\u{02C6}',
        0x89 => '\u{2030}',
        0x8A => '\u{0160}',
        0x8B => '\u{2039}',
        0x8C => '\u{0152}',
        0x8E => '\u{017D}',
        0x91 => '\u{2018}',
        0x92 => '\u{2019}',
        0x93 => '\u{201C}',
        0x94 => '\u{201D}',
        0x95 => '\u{2022}',
        0x96 => '\u{2013}',
        0x97 => '\u{2014}',
        0x98 => '\u{02DC}',
        0x99 => '\u{2122}',
        0x9A => '\u{0161}',
        0x9B => '\u{203A}',
        0x9C => '\u{0153}',
        0x9E => '\u{017E}',
        0x9F => '\u{0178}',
        _ => return None,
    };
    Some(c)
}

fn numeric(cp: u32) -> char {
    if (0x80..=0x9F).contains(&cp) {
        return cp1252(cp).unwrap_or('\u{FFFD}');
    }
    if cp == 0
        || cp > 0x10FFFF
        || (0xD800..=0xDFFF).contains(&cp)
        || (0xFDD0..=0xFDEF).contains(&cp)
        || (cp & 0xFFFE) == 0xFFFE
    {
        return '\u{FFFD}';
    }
    char::from_u32(cp).unwrap_or('\u{FFFD}')
}

/// 解码 HTML 实体与数值引用；未识别的 `&…` 原样保留（同 CPython 语义）。
pub fn unescape(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '&' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        // &#123; / &#x1F; / 命名实体
        if i + 1 < chars.len() && chars[i + 1] == '#' {
            let (hex, start) =
                if i + 2 < chars.len() && (chars[i + 2] == 'x' || chars[i + 2] == 'X') {
                    (true, i + 3)
                } else {
                    (false, i + 2)
                };
            let mut j = start;
            while j < chars.len()
                && if hex {
                    chars[j].is_ascii_hexdigit()
                } else {
                    chars[j].is_ascii_digit()
                }
            {
                j += 1;
            }
            if j > start {
                let digits: String = chars[start..j].iter().collect();
                if let Ok(cp) = u32::from_str_radix(&digits, if hex { 16 } else { 10 }) {
                    let semi = j < chars.len() && chars[j] == ';';
                    out.push(numeric(cp));
                    i = j + usize::from(semi);
                    continue;
                }
            }
            out.push('&');
            i += 1;
            continue;
        }
        // 命名实体：字母开头，最多 32 字符；按 CPython 最长前缀回退。
        let mut j = i + 1;
        let max = (i + 1 + 32).min(chars.len());
        while j < max && (chars[j].is_ascii_alphanumeric() || chars[j] == '.' || chars[j] == '-') {
            j += 1;
        }
        let name: String = chars[i + 1..j].iter().collect();
        let semi = j < chars.len() && chars[j] == ';';
        if !name.is_empty() {
            let mut matched = false;
            let full_ok = if semi {
                MAP.contains_key(name.as_str())
            } else {
                LEGACY_SET.contains(name.as_str())
            };
            if full_ok && let Some(c) = MAP.get(name.as_str()) {
                out.push(*c);
                i = j + usize::from(semi);
                matched = true;
            }
            if !matched {
                for k in (2..name.len()).rev() {
                    if LEGACY_SET.contains(&name[..k])
                        && let Some(c) = MAP.get(&name[..k])
                    {
                        out.push(*c);
                        out.push_str(&name[k..]);
                        if semi {
                            out.push(';');
                        }
                        i = j + usize::from(semi);
                        matched = true;
                        break;
                    }
                }
            }
            if matched {
                continue;
            }
            out.push('&');
            i += 1;
            continue;
        }
        out.push('&');
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_and_numeric() {
        assert_eq!(unescape("a&nbsp;b"), "a\u{00A0}b");
        assert_eq!(unescape("&#8212;"), "\u{2014}");
        assert_eq!(unescape("&#x2014;"), "\u{2014}");
        assert_eq!(unescape("&unknown;"), "&unknown;");
        assert_eq!(unescape("&amp;lt;"), "&lt;");
        assert_eq!(unescape("&and;"), "\u{2227}");
        assert_eq!(unescape("&and"), "&and");
        assert_eq!(unescape("&lg;"), "\u{2276}");
        assert_eq!(unescape("&notit;"), "\u{00AC}it;");
    }
}
