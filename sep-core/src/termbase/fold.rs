//! 折叠三口径（与 `tools/register_lib.py` 逐例等价）：A 引号口径、B 键口径、C 排序口径。

use std::sync::LazyLock;

use regex::Regex;
use unicode_casefold::UnicodeCaseFold;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

static WS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").expect("空白正则"));

fn fold_quote(ch: char) -> char {
    match ch {
        '\u{02be}' | '\u{02bf}' | '\u{2019}' | '\u{2018}' | '\u{02bc}' | '\u{2032}' | '`' => '\'',
        _ => ch,
    }
}

fn normalize(text: &str, strip_star: bool, quotes: bool) -> String {
    let mut s = if strip_star {
        text.replace('*', "")
    } else {
        text.to_string()
    };
    if quotes {
        s = s.chars().map(fold_quote).collect();
    }
    let s = if strip_star { s.trim().to_string() } else { s };
    let s: String = s.nfd().collect();
    let s: String = s.chars().filter(|ch| !is_combining_mark(*ch)).collect();
    let s = WS.replace_all(&s, " ").to_string();
    let s = if strip_star { s } else { s.trim().to_string() };
    s.case_fold().collect()
}

/// A 口径：剥斜体标记与空白、引号类折叠、变音符折叠、casefold。
pub fn norm_key_quote(text: &str) -> String {
    normalize(text, true, true)
}

/// B 口径：剥斜体与空白、变音符折叠、casefold。
pub fn norm_key(text: &str) -> String {
    normalize(text, true, false)
}

/// C 口径：NFD 去组合符 → 空白归一 → strip → casefold（无引号/星号处理）。
pub fn fold_nfd(text: &str) -> String {
    normalize(text, false, false)
}

/// 三口径一次计算（报告与对账用）。
pub fn fold_variants(text: &str) -> (String, String, String) {
    (norm_key_quote(text), norm_key(text), fold_nfd(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_fold_to_ascii_apostrophe() {
        assert_eq!(norm_key_quote("Ikhwān al-Ṣafāʾ"), "ikhwan al-safa'");
        assert_eq!(norm_key_quote("Ikhwān al-Ṣafā’"), "ikhwan al-safa'");
    }

    #[test]
    fn diacritics_and_star_removed() {
        assert_eq!(norm_key("Rāzī"), "razi");
        assert_eq!(norm_key("*Being* and Time"), "being and time");
    }

    #[test]
    fn fold_nfd_keeps_quotes_but_removes_diacritics() {
        assert_eq!(fold_nfd("  Ṣafāʾ  "), "safaʾ");
    }

    #[test]
    fn whitespace_collapses() {
        assert_eq!(norm_key("  a\t\tb\n c "), "a b c");
        assert_eq!(fold_nfd("a \u{3000} b"), "a b");
    }

    #[test]
    fn fixture_matches_python_260_cases() {
        let raw = include_str!("../../tests/fixtures/fold-cases.json");
        let data: serde_json::Value = serde_json::from_str(raw).expect("fixture json");
        let cases = data["cases"].as_array().expect("cases");
        assert!(cases.len() >= 200, "fixture too small: {}", cases.len());
        let mut bad = Vec::new();
        for c in cases {
            let input = c["input"].as_str().expect("input");
            let want_q = c["norm_key_quote"].as_str().expect("quote");
            let want_k = c["norm_key"].as_str().expect("key");
            let want_n = c["fold_nfd"].as_str().expect("nfd");
            if norm_key_quote(input) != want_q {
                bad.push(format!(
                    "quote {:?}: {:?} != {:?}",
                    input,
                    norm_key_quote(input),
                    want_q
                ));
            }
            if norm_key(input) != want_k {
                bad.push(format!("key {:?}: {:?} != {:?}", input, norm_key(input), want_k));
            }
            if fold_nfd(input) != want_n {
                bad.push(format!("nfd {:?}: {:?} != {:?}", input, fold_nfd(input), want_n));
            }
        }
        assert!(
            bad.is_empty(),
            "fold parity failures ({}):\n{}",
            bad.len(),
            bad.join("\n")
        );
    }
}
