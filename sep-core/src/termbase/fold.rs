//! 折叠三口径（与 `tools/register_lib.py` 逐例等价）：A 引号口径、B 键口径、C 排序口径。

use std::sync::LazyLock;

use regex::Regex;
use unicode_casefold::UnicodeCaseFold;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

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
    let s: String = s.chars().filter(|ch| canonical_combining_class(*ch) == 0).collect();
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

/// 前置装饰符（与 `tools/register_lib.py` 的 DECOR 同集）：书名号/引号/括号/
/// 星号/反引号/转写修饰符等；分节时逐个剥离并去掉紧随空白。
fn is_decor(c: char) -> bool {
    "《》〈〉「」『』“”‘’\"'`*\\_~([{（【［〔 \t\u{02bf}\u{02be}\u{02bb}\u{02bc}\u{2018}\u{2019}\u{0060}".contains(c)
}

fn fold_char(c: char) -> Option<&'static str> {
    Some(match c {
        'Ł' => "L",
        'ł' => "l",
        'Ø' => "O",
        'ø' => "o",
        'Đ' => "D",
        'đ' => "d",
        'Æ' => "A",
        'æ' => "a",
        'Œ' => "O",
        'œ' => "o",
        'ß' => "S",
        'Þ' => "T",
        'þ' => "t",
        'Ð' => "D",
        'ð' => "d",
        'ı' => "i",
        _ => return None,
    })
}

fn greek_bucket(c: char) -> Option<&'static str> {
    Some(match c {
        'α' => "A",
        'β' => "B",
        'γ' => "G",
        'δ' => "D",
        'ε' => "E",
        'ζ' => "Z",
        'η' => "E",
        'θ' => "T",
        'ι' => "I",
        'κ' => "K",
        'λ' => "L",
        'μ' => "M",
        'ν' => "N",
        'ξ' => "X",
        'ο' => "O",
        'π' => "P",
        'ρ' => "R",
        'σ' => "S",
        'ς' => "S",
        'τ' => "T",
        'υ' => "U",
        'φ' => "F",
        'χ' => "C",
        'ψ' => "Y",
        'ω' => "O",
        _ => return None,
    })
}

/// 首字母分节桶：A–Z 或 `#`（registry_azsort 分节；与 Python `bucket_of` 等价）。
pub fn bucket_of(key: &str) -> char {
    let mut s = key.trim();
    while let Some(c) = s.chars().next() {
        if !is_decor(c) {
            break;
        }
        s = s[c.len_utf8()..].trim_start();
    }
    let Some(c) = s.chars().next() else {
        return '#';
    };
    let base = c.to_string().nfd().next().unwrap_or(c);
    if base.is_ascii_alphabetic() {
        return base.to_ascii_uppercase();
    }
    if let Some(v) = fold_char(c) {
        return v.chars().next().unwrap_or('#');
    }
    if let Some(v) = greek_bucket(c) {
        return v.chars().next().unwrap_or('#');
    }
    '#'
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
    fn bucket_of_matches_register_lib() {
        assert_eq!(bucket_of("Ikhwān al-Ṣafāʾ"), 'I');
        assert_eq!(bucket_of("ʿAql"), 'A');
        assert_eq!(bucket_of("《论语》"), '#');
        assert_eq!(bucket_of("Łukasiewicz"), 'L');
        assert_eq!(bucket_of("α"), 'A');
        assert_eq!(bucket_of("ά"), '#');
        assert_eq!(bucket_of("123"), '#');
        assert_eq!(bucket_of(""), '#');
    }

    #[test]
    fn register_lib_folds_and_buckets_match_python() {
        // 073-A3.1：对齐 test_register_lib.py 的 TestFolds／TestBucket。
        for ch in ["ʾ", "ʿ", "’", "‘", "ʼ", "′", "`"] {
            let k = format!("al-Ṣafā{ch}");
            assert_eq!(norm_key(&k), format!("al-safa{ch}"));
            assert_eq!(norm_key_quote(&k), "al-safa'");
        }
        assert_eq!(norm_key("*Nō*"), "no");
        assert_eq!(fold_nfd("*Nō*"), "*no*");
        for s in ["A Priori", "  Ibn  SINA  ", "modus ponens"] {
            assert_eq!(norm_key(s), norm_key_quote(s));
            assert_eq!(norm_key(s), fold_nfd(s.trim()));
        }
        assert_eq!(norm_key("Ikhwān  al-ṢAFĀʾ"), "ikhwan al-safaʾ");
        assert_eq!(norm_key_quote("Ikhwān  al-ṢAFĀʾ"), "ikhwan al-safa'");
        assert_eq!(bucket_of("《Logic》"), 'L');
        assert_eq!(bucket_of("ʿilm"), 'I');
        assert_eq!(bucket_of("Łukasiewicz"), 'L');
        assert_eq!(bucket_of("Øhrstrøm"), 'O');
        assert_eq!(bucket_of("Æthelstan"), 'A');
        assert_eq!(bucket_of("ß"), 'S');
        assert_eq!(bucket_of("ω-consistency"), 'O');
        assert_eq!(bucket_of("φ"), 'F');
        assert_eq!(bucket_of("阿字观"), '#');
        assert_eq!(bucket_of("أبو بكر"), '#');
        assert_eq!(bucket_of("1/18thGerman-preKant"), '#');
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
