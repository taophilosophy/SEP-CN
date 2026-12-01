//! Python `re` 语义兼容：`\w` 与 `\b` 的 Unicode 口径。
//!
//! Python `\w` ≈ `char.isalnum() || '_'`（含 `²`、`⁶`，不含组合重音）；
//! Rust `regex` 的 `\w` 含 Mark，`\b` 随之不同。引用建键与年份识别统一走本模块。

/// Python `\w` 的单字符判定。
pub fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[derive(Debug, Clone)]
pub struct YearMatch {
    pub start: usize,
    pub year: String,
    pub suffix: String,
}

/// 按 Python `re.search(r'\b(1[6-9]\d\d|20\d\d)([a-eA-E]?)\b')` 找首个年份。
pub fn find_year(s: &str) -> Option<YearMatch> {
    let bytes = s.as_bytes();
    for (i, c) in s.char_indices() {
        if !c.is_ascii_digit() {
            continue;
        }
        if i > 0
            && let Some(prev) = s[..i].chars().next_back()
            && is_word(prev)
        {
            continue;
        }
        if i + 4 > bytes.len() || !bytes[i..i + 4].iter().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let y = &s[i..i + 4];
        let ok = (y.starts_with('1') && matches!(y.as_bytes()[1], b'6'..=b'9'))
            || y.starts_with("20");
        if !ok {
            continue;
        }
        let mut end = i + 4;
        let mut suffix = String::new();
        if let Some(ch) = s[end..].chars().next()
            && ch.is_ascii_alphabetic()
            && matches!(ch.to_ascii_lowercase(), 'a'..='e')
        {
            suffix.push(ch.to_ascii_lowercase());
            end += ch.len_utf8();
        }
        if let Some(after) = s[end..].chars().next()
            && is_word(after)
        {
            continue;
        }
        return Some(YearMatch {
            start: i,
            year: y.to_string(),
            suffix,
        });
    }
    None
}

/// Python `re.search(r'\b(1[6-9]\d\d|20\d\d)\b')` 是否命中（不带后缀）。
pub fn has_plain_year(s: &str) -> bool {
    let bytes = s.as_bytes();
    for (i, c) in s.char_indices() {
        if !c.is_ascii_digit() {
            continue;
        }
        if i > 0
            && let Some(prev) = s[..i].chars().next_back()
            && is_word(prev)
        {
            continue;
        }
        if i + 4 > bytes.len() || !bytes[i..i + 4].iter().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let y = &s[i..i + 4];
        let ok = (y.starts_with('1') && matches!(y.as_bytes()[1], b'6'..=b'9'))
            || y.starts_with("20");
        if !ok {
            continue;
        }
        if let Some(after) = s[i + 4..].chars().next()
            && is_word(after)
        {
            continue;
        }
        return true;
    }
    false
}

/// Python `(?<![\d])<year><suffix>\b` 是否命中。
pub fn contains_year_boundary(text: &str, year: &str, suffix: &str) -> bool {
    let needle = format!("{year}{suffix}");
    for (i, _) in text.match_indices(&needle) {
        if i > 0
            && let Some(prev) = text[..i].chars().next_back()
            && prev.is_ascii_digit()
        {
            continue;
        }
        let after = text[i + needle.len()..].chars().next();
        if after.is_none_or(|c| !is_word(c)) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_word_and_year() {
        assert!(is_word('²'));
        assert!(!is_word('\u{0301}'));
        assert_eq!(find_year("Gaye, 1995⁶, x").map(|m| m.year), None);
        assert_eq!(find_year("Gaye, 1995, x").map(|m| m.year), Some("1995".into()));
        assert!(contains_year_boundary("(1995a)", "1995", "a"));
        assert!(!contains_year_boundary("(1995a²)", "1995", "a"));
    }
}
