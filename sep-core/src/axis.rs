#![allow(clippy::collapsible_if)]
//! 六轴共享底座（064 R7；ADR-0079）。逐项移植 `tools/axis_lib.py`：
//! 保护域掩码（等字符数空白）、正文行/散句抽取、直引候选、语种判定、目标枚举。
//!
//! 所有位置以字符计（与 Python 一致）；Rust 内部仅在正则边界做字节↔字符换算。

use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const HAN: &str = r"\u4e00-\u9fff\u3400-\u4dbf";

static FENCE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?ms)^[ \t]*```.*?^[ \t]*```").unwrap());
static INLINE_CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`\n]*`").unwrap());
static MATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\$.*?\$\$|\$[^$\n]{1,400}\$").unwrap());
static URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"https?://\S+").unwrap());
static HTML_COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static BIB_HEAD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?im)^#{1,3}\s*(参考文献|References|Bibliography|Works Cited)").unwrap());
static HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s{0,3}#{1,6}\s").unwrap());
static TABLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\|").unwrap());
static LIST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(?:[*+-]|\d+[.)])\s").unwrap());
static FOOTDEF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\[\^[^\]]+\]:").unwrap());
static QUOTEBLOCK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*>").unwrap());
static H2_LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^##\s+.*$").unwrap());
static QUOTE_PAIR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[“]([^”\n]{2,600})[”]").unwrap());
static HAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!("[{HAN}]")).unwrap());
static KANA_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u3040-\u30ff]").unwrap());
static GREEK_MATH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\^\\=₂³]|\d\s*\^").unwrap());
static WORDS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-zÀ-ÿĀ-ſ]+").unwrap());
static DIACRITIC_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[àáâãäåæçèéêëìíîïðñòóôõöøùúûüýþÿĀāĂăĄąĆćĈĉĊċČčĎđĘęĚěĞğİıŁłŃŅņŌōŐőŘřŚŜśŠšŢţŤůŮŰũŸźŻżž]").unwrap()
});
static WHITESPACE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

const SCRIPT_RANGES: [&str; 8] = [
    "greek",
    "cyrillic",
    "hebrew",
    "arabic",
    "devanagari",
    "tibetan",
    "kana",
    "cjk",
];

fn count_script(text: &str, script: &str) -> usize {
    text.chars()
        .filter(|c| {
            let cp = *c as u32;
            match script {
                "greek" => (0x0370..=0x03ff).contains(&cp),
                "cyrillic" => (0x0400..=0x04ff).contains(&cp),
                "hebrew" => (0x0590..=0x05ff).contains(&cp),
                "arabic" => (0x0600..=0x06ff).contains(&cp),
                "devanagari" => (0x0900..=0x097f).contains(&cp),
                "tibetan" => (0x0f00..=0x0fff).contains(&cp),
                "kana" => (0x3040..=0x30ff).contains(&cp),
                "cjk" => (0x4e00..=0x9fff).contains(&cp) || (0x3400..=0x4dbf).contains(&cp),
                _ => false,
            }
        })
        .count()
}

const EN_STOP: &[&str] = &[
    "the", "of", "and", "to", "a", "in", "that", "is", "are", "was", "were", "be", "it", "its", "as", "for", "with",
    "on", "by", "not", "this", "these", "those", "which", "or", "from", "at", "an", "has", "have", "had", "he", "she",
    "they", "we", "you", "i", "his", "her", "their", "our", "your", "there", "here", "what", "when", "who", "whom",
    "whose", "why", "how", "then", "so", "if", "but", "no", "yes", "all", "any", "some", "each", "every", "into",
    "over", "under", "between", "through", "during", "before", "after", "above", "below", "can", "could", "may",
    "might", "must", "shall", "should", "will", "would", "do", "does", "did", "also", "only", "very", "just", "more",
    "most", "other", "another", "such", "than", "one", "two", "three", "first", "second", "third", "new", "same",
    "own", "s", "t", "don", "now",
];

static LATIN_HINTS: LazyLock<[(&str, &[&str]); 4]> = LazyLock::new(|| {
    [
        (
            "german",
            &[
                "der", "die", "das", "und", "ist", "nicht", "von", "als", "ein", "eine", "sich", "auch", "werden",
                "wurde", "dass", "mit",
            ],
        ),
        (
            "french",
            &[
                "le", "la", "les", "des", "est", "que", "pour", "dans", "ne", "pas", "qui", "sur", "avec", "cela",
                "être",
            ],
        ),
        (
            "italian",
            &[
                "il", "lo", "gli", "della", "che", "non", "sono", "questa", "questo", "per", "come", "anche", "del",
            ],
        ),
        (
            "latin",
            &[
                "est", "non", "et", "in", "ad", "quod", "quae", "esse", "cum", "sed", "per", "sunt", "qui", "quid",
                "vel", "nec", "anima", "deus", "ens", "ratio", "naturae",
            ],
        ),
    ]
});

pub fn read_doc(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    Some(String::from_utf8_lossy(bytes).to_string())
}

pub fn slug_of(path: &Path) -> String {
    path.file_stem()
        .map(|x| x.to_string_lossy().to_string())
        .unwrap_or_default()
}

pub fn target_paths(root: &Path, paths: Option<&[String]>) -> Vec<PathBuf> {
    if let Some(paths) = paths {
        return paths
            .iter()
            .map(|p| {
                let path = Path::new(p);
                if path.is_absolute() {
                    path.to_path_buf()
                } else {
                    root.join(path)
                }
            })
            .filter(|p| p.is_file())
            .collect();
    }
    let mut out = Vec::new();
    let zh = root.join("zh");
    let Ok(entries) = fs::read_dir(&zh) else {
        return out;
    };
    let mut letters: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && p.file_name().is_some_and(|n| {
                    let s = n.to_string_lossy();
                    s.chars().count() == 1 && s.chars().all(|c| c.is_ascii_digit() || c.is_ascii_lowercase())
                })
        })
        .collect();
    letters.sort();
    for dir in letters {
        let Ok(files) = fs::read_dir(&dir) else {
            continue;
        };
        let mut names: Vec<PathBuf> = files
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "md"))
            .collect();
        names.sort();
        for p in names {
            let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
            let stem = &name[..name.len().saturating_sub(3)];
            if stem.contains('.') {
                continue;
            }
            if fs::metadata(&p).map(|m| m.len()).unwrap_or(0) < 2048 {
                continue;
            }
            out.push(p);
        }
    }
    out
}

fn blank_chars(s: &str) -> String {
    s.chars().map(|c| if c == '\n' { '\n' } else { ' ' }).collect()
}

fn blank_re(re: &Regex, text: &str) -> String {
    let mut out = String::new();
    let mut last = 0;
    for m in re.find_iter(text) {
        out.push_str(&text[last..m.start()]);
        out.push_str(&blank_chars(&text[m.start()..m.end()]));
        last = m.end();
    }
    out.push_str(&text[last..]);
    out
}

pub fn protect(text: &str) -> String {
    let mut out = blank_re(&FENCE, text);
    out = blank_re(&HTML_COMMENT, &out);
    out = blank_re(&INLINE_CODE, &out);
    out = blank_re(&MATH, &out);
    out = blank_re(&URL, &out);
    if let Some(m) = BIB_HEAD.find(&out) {
        let tail = &out[m.start()..];
        out = format!("{}{}", &out[..m.start()], blank_chars(tail));
    }
    out
}

/// 掩码文本的行切分（与 Python `splitlines(True)` 等价，返回 (起始字符下标, 行内容不含换行)）。
fn masked_lines(masked: &str) -> Vec<(usize, String)> {
    let chars: Vec<char> = masked.chars().collect();
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < chars.len() {
        match chars[i] {
            '\n' => {
                out.push((start, chars[start..i].iter().collect()));
                start = i + 1;
                i += 1;
            }
            '\r' => {
                out.push((start, chars[start..i].iter().collect()));
                if i + 1 < chars.len() && chars[i + 1] == '\n' {
                    i += 1;
                }
                start = i + 1;
                i += 1;
            }
            '\u{000b}' | '\u{000c}' | '\u{001c}' | '\u{001d}' | '\u{001e}' | '\u{0085}' | '\u{2028}' | '\u{2029}' => {
                out.push((start, chars[start..i].iter().collect()));
                start = i + 1;
                i += 1;
            }
            _ => i += 1,
        }
    }
    if start < chars.len() {
        out.push((start, chars[start..].iter().collect()));
    }
    out
}

fn chars_slice(text: &str, start: usize, end: usize) -> String {
    text.chars().skip(start).take(end - start).collect()
}

fn is_structural(s: &str) -> bool {
    !s.trim().is_empty()
        && (HEADING.is_match(s)
            || TABLE.is_match(s)
            || LIST.is_match(s)
            || FOOTDEF.is_match(s)
            || QUOTEBLOCK.is_match(s))
}

/// 正文行：[(line_no, 起始字符下标, 原文行)]，跳过结构行。
pub fn prose_lines(text: &str) -> Vec<(usize, usize, String)> {
    let masked = protect(text);
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    for (idx, (start, line)) in masked_lines(&masked).into_iter().enumerate() {
        if line.trim().is_empty() || is_structural(&line) {
            continue;
        }
        let raw: String = chars[start..start + line.chars().count()].iter().collect();
        out.push((idx + 1, start, raw));
    }
    out
}

pub fn sentences(text: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    for (line_no, base, line) in prose_lines(text) {
        let masked = protect(&line);
        let mchars: Vec<char> = masked.chars().collect();
        let lchars: Vec<char> = line.chars().collect();
        let mut start = 0usize;
        for (j, ch) in mchars.iter().enumerate() {
            if matches!(ch, '。' | '；' | '！' | '？') {
                let sent: String = lchars[start..=j].iter().collect();
                let han = HAN_RE.find_iter(&sent).count();
                if han >= 6 {
                    out.push((line_no, base + start, sent));
                }
                start = j + 1;
            }
        }
        if start < lchars.len() {
            let sent: String = lchars[start..].iter().collect();
            let han = HAN_RE.find_iter(&sent).count();
            if han >= 6 {
                out.push((line_no, base + start, sent));
            }
        }
    }
    out
}

/// 直引候选：[(line_no, 起始字符下标, inner)]。
/// 按二级标题切节：[(标题, 节正文（含标题行）)]。
pub fn h2_sections(text: &str) -> Vec<(String, String)> {
    let masked = protect(text);
    let orig: Vec<char> = text.chars().collect();
    let lines = masked_lines(&masked);
    let marks: Vec<(usize, String)> = lines
        .iter()
        .filter_map(|(start, line)| H2_LINE.find(line).map(|m| (*start, m.as_str().trim().to_string())))
        .collect();
    let mut out = Vec::new();
    for (k, (pos, head)) in marks.iter().enumerate() {
        let end = marks.get(k + 1).map(|x| x.0).unwrap_or(orig.len());
        let body: String = orig[*pos..end.min(orig.len())].iter().collect();
        out.push((head.clone(), body));
    }
    out
}

/// 正文段落块：[(起始行号, 块文本)]；空行或结构行分块（跨行段落合并，列表符号剥除）。
pub fn prose_blocks(text: &str) -> Vec<(usize, String)> {
    let masked = protect(text);
    let mut blocks = Vec::new();
    let mut cur: Vec<String> = Vec::new();
    let mut start: Option<usize> = None;
    for (i, (_pos, line)) in masked_lines(&masked).into_iter().enumerate() {
        let structural = line.trim().is_empty()
            || HEADING.is_match(&line)
            || TABLE.is_match(&line)
            || FOOTDEF.is_match(&line)
            || QUOTEBLOCK.is_match(&line);
        if structural {
            if !cur.is_empty() {
                blocks.push((start.unwrap_or(i), cur.join("\n")));
                cur.clear();
                start = None;
            }
            continue;
        }
        let body = LIST.replace(&line, "").to_string();
        if start.is_none() {
            start = Some(i + 1);
        }
        cur.push(body);
    }
    if !cur.is_empty() {
        blocks.push((start.unwrap_or(1), cur.join("\n")));
    }
    blocks
}

pub fn quotes(text: &str) -> Vec<(usize, usize, String)> {
    let masked = protect(text);
    let mut out = Vec::new();
    for c in QUOTE_PAIR.captures_iter(&masked) {
        let Some(g) = c.get(1) else { continue };
        let start = masked[..g.start()].chars().count();
        let end = start + masked[g.start()..g.end()].chars().count();
        let inner = chars_slice(text, start, end);
        let line_no = masked[..g.start()].matches('\n').count() + 1;
        out.push((line_no, start, inner));
    }
    out
}

pub fn lang_of(text: &str) -> &'static str {
    for name in SCRIPT_RANGES {
        if count_script(text, name) >= 2 {
            if name == "greek" && GREEK_MATH_RE.is_match(text) {
                return "none";
            }
            if name == "cjk" && KANA_RE.is_match(text) {
                return "japanese";
            }
            return name;
        }
    }
    let lower = text.to_lowercase();
    let words: Vec<&str> = WORDS_RE.find_iter(&lower).map(|m| m.as_str()).collect();
    if words.is_empty() {
        return "none";
    }
    let stop = words.iter().filter(|w| EN_STOP.contains(w)).count();
    let ratio = stop as f64 / words.len().max(1) as f64;
    let mut scored: Vec<(usize, &str)> = LATIN_HINTS
        .iter()
        .map(|(k, hints)| {
            let n = hints.iter().map(|h| words.iter().filter(|w| *w == h).count()).sum();
            (n, *k)
        })
        .collect();
    scored.sort_by(|a, b| b.cmp(a));
    if let Some((n, k)) = scored.first() {
        if *n >= 2 {
            return k;
        }
    }
    if ratio >= 0.45 {
        return "none";
    }
    if DIACRITIC_RE.is_match(text) {
        "diacritic"
    } else {
        "unclassified-latin"
    }
}

pub fn bcp47(lang: &str) -> &'static str {
    match lang {
        "cjk" => "zh",
        "kana" | "japanese" => "ja",
        "greek" => "grc",
        "cyrillic" => "ru",
        "hebrew" => "he",
        "arabic" => "ar",
        "devanagari" => "sa",
        "tibetan" => "bo",
        "german" => "de",
        "french" => "fr",
        "italian" => "it",
        "latin" => "la",
        "none" | "unclassified-latin" => "en",
        "diacritic" => "unclassified",
        _ => "unknown",
    }
}

pub fn snippet(s: &str, n: usize) -> String {
    let flat = WHITESPACE_RE.replace_all(s, " ").trim().to_string();
    if flat.chars().count() <= n {
        flat
    } else {
        format!("{}…", flat.chars().take(n).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protect_masks_code_math_url_with_equal_length() {
        let text = "正文$公式$。`code`\n\n```\nblock\n```\n\nhttps://x.y 收尾。";
        let masked = protect(text);
        assert!(!masked.contains("公式"));
        assert!(!masked.contains("code"));
        assert!(!masked.contains("block"));
        assert!(!masked.contains("https"));
        assert_eq!(masked.chars().count(), text.chars().count());
    }

    #[test]
    fn lang_of_detects_none_german_greek_and_transliteration() {
        assert_eq!(lang_of("the spirit of the age"), "none");
        assert_eq!(lang_of("der Geist der Zeit"), "german");
        assert_eq!(lang_of("ἡ ψυχὴ ἀθάνατος"), "greek");
        let lang = lang_of("dharma svabhāva");
        let tag = bcp47(lang);
        assert!(matches!(tag, "en" | "unclassified"), "lang={lang} tag={tag}");
    }
}
