//! Q 层引文台账生成器（自 `specs/073-residual-consolidation/bin/citations_ledger.py` 迁移；073-A3.6）。
//!
//! 正本 `baseline/citations/citations.json`，060 只读镜像
//! `specs/060-six-axis-quality-gates/results/q1-cite-ledger.md`。
//!
//! 口径：071-T056／q1-cite。扫描器复刻 `specs/060` 的 `nonlatin_scan.py` **2026-11-25
//! 07:17 之前**的判定逻辑（每个提示词按词表去重计 1 次），314 条基线的可复现口径；
//! 现行 `nonlatin_scan.py` 改为按出现次数累计，会另出 2,284 条，两者不可混读。
//!
//! 子命令：`scan` 只读摘要／`build` 生成更新正本（已有条目只刷新自动字段，保留人工
//! 字段）／`mirror` 从正本生成 060 镜像／`check` 校验字段、hash、枚举、count 与镜像 SHA。
//! UTF-8／LF；判官只读幂等。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const LEDGER_REL: &str = "baseline/citations/citations.json";
const MIRROR_REL: &str = "specs/060-six-axis-quality-gates/results/q1-cite-ledger.md";
const SCHEMA_ID: &str = "sep-cn/citations/v1";
const GENERATED_BY: &str = "sep audit citations build";
const SCAN_PROFILE: &str = "nonlatin-scan/pre-2026-11-25T0717 (dedup hint count)";

static QUOTE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[“]([^”\n]{3,500})[”]").expect("quote regex"));
static FENCE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?sm)^\s*```.*?^\s*```").expect("fence regex"));
static MATH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\$.*?\$\$|\$[^$\n]{1,400}\$").expect("math regex"));
static BIB_HEAD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?im)^#{1,3}\s*(?:References|Bibliography|Works Cited|参考文献)").expect("bib head regex")
});
static PAREN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\(([^)\[]{5,400})\)").expect("paren regex"));
static BRACKET_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[([^\[\]]{3,400})\]").expect("bracket regex"));
static URL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"https?://\S+").expect("url regex"));
static H2_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^##\s+(.+)$").expect("h2 regex"));
static GREEK_SPECIAL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\^\\=₂³]|\d\s*\^").expect("greek special regex"));
static DIACRITIC_RE: LazyLock<Regex> = LazyLock::new(|| {
    // 与 Python 版逐字符等价：U+00E0–U+00F6（除 U+00F7）、U+00F8–U+00FF 与下列扩展拉丁字母。
    Regex::new(
        r"[\u{00E0}-\u{00F6}\u{00F8}-\u{00FF}]|[\u{0100}-\u{010E}\u{0111}\u{0118}-\u{011B}\u{011E}-\u{011F}\u{0130}\u{0131}\u{0141}-\u{0143}\u{0145}\u{0146}\u{014C}\u{014D}\u{0150}\u{0151}\u{0158}-\u{015C}\u{0160}-\u{0164}\u{0169}\u{016E}-\u{0170}\u{017A}-\u{017C}\u{017E}\u{1EF8}]",
    )
    .expect("diacritic regex")
});
static LATIN_WORD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[A-Za-z\u{00C0}-\u{00FF}\u{0100}-\u{017F}]+").expect("latin word regex"));
static INITIAL_WORD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[A-Za-z\u{00C0}-\u{00FF}\u{0100}-\u{017F}\u{2019}'-]+").expect("initial word regex"));
static ENGLISH_WORD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[A-Za-z][A-Za-z\u{2019}'-]+").expect("english word regex"));
static SPACE2_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s{2,}").expect("space2 regex"));

const GERMAN_HINTS: &[&str] = &[
    "der", "die", "das", "und", "ist", "nicht", "von", "als", "ein", "eine", "sich", "auch", "werden", "wurde", "dass",
    "was", "mit",
];
const FRENCH_HINTS: &[&str] = &[
    "le", "la", "les", "des", "est", "que", "pour", "dans", "ne", "pas", "qui", "sur", "avec", "cela", "être",
    "l'esprit",
];
const ITALIAN_HINTS: &[&str] = &[
    "il", "lo", "gli", "della", "che", "non", "sono", "questa", "questo", "per", "come", "anche", "del", "delle",
];
const LATIN_LATIN_HINTS: &[&str] = &[
    "est", "non", "et", "in", "ad", "quod", "quae", "esse", "cum", "sed", "per", "sunt", "qui", "quid", "vel", "nec",
    "ita", "res", "anima", "Deus", "ens", "ratio", "naturae", "sciencia",
];
const SPANISH_HINTS: &[&str] = &["el", "los", "las", "del", "que", "por", "una", "sono", "está"];

const LATIN_HINTS: [(&str, &[&str]); 5] = [
    ("german", GERMAN_HINTS),
    ("french", FRENCH_HINTS),
    ("italian", ITALIAN_HINTS),
    ("latin", LATIN_LATIN_HINTS),
    ("spanish", SPANISH_HINTS),
];

static LATIN_HINTS_LOWER: LazyLock<Vec<(&'static str, Vec<String>)>> = LazyLock::new(|| {
    LATIN_HINTS
        .iter()
        .map(|(lang, hints)| (*lang, hints.iter().map(|h| h.to_lowercase()).collect()))
        .collect()
});

static ENGLISH_STOP: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    concat!(
        "the of and to a in that is are was were be been being it its as for with on by not this ",
        "these those which or from at an has have had he she they we you i his her their our your ",
        "there here what when who whom whose why how then so if but no yes all any some each every ",
        "into over under between through during before after above below can could may might must ",
        "shall should will would do does did done also only very just more most other another such ",
        "than one two three first second third new other same own s t don now"
    )
    .split_whitespace()
    .collect()
});

/// 自动派生字段；build 时可刷新。人工字段一律不覆盖。`quote_lang`／`origin_lang`
/// 仅在新条目或旧值为空时自动补填，已有非空值按人工改判保留；`suspect` 不在扫描行中，
/// 与其它人工字段一样保留。
const AUTO_FIELDS: [&str; 7] = ["loc", "anchor", "hash", "quote", "len", "words", "form"];

static ID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^c-.+-[0-9]{3}$").expect("id regex"));

fn register_of(lang: &str) -> &'static str {
    match lang {
        "greek" => "iso-843",
        "arabic" | "hebrew" => "iso-233",
        "devanagari" => "iast",
        "tibetan" => "wylie",
        "kana" => "iso-3602",
        _ => "—",
    }
}

fn sha16(s: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(s.as_bytes());
    let hex = crate::hex_lower(hasher.finalize());
    hex[..16].to_string()
}

fn count_char_range(text: &str, lo: char, hi: char) -> usize {
    text.chars().filter(|c| *c >= lo && *c <= hi).count()
}

/// 2026-11-25 07:17 前口径：每个提示词去重计 1 次。
pub fn lang_of(text: &str) -> &'static str {
    if count_char_range(text, '\u{0370}', '\u{03FF}') >= 2 {
        if GREEK_SPECIAL_RE.is_match(text) {
            return "none";
        }
        return "greek";
    }
    if count_char_range(text, '\u{0400}', '\u{04FF}') >= 2 {
        return "cyrillic";
    }
    if count_char_range(text, '\u{0590}', '\u{05FF}') >= 2 {
        return "hebrew";
    }
    if count_char_range(text, '\u{0600}', '\u{06FF}') >= 2 {
        return "arabic";
    }
    if count_char_range(text, '\u{0900}', '\u{097F}') >= 2 {
        return "devanagari";
    }
    if count_char_range(text, '\u{0F00}', '\u{0FFF}') >= 2 {
        return "tibetan";
    }
    if count_char_range(text, '\u{3040}', '\u{30FF}') >= 2 {
        return "kana";
    }
    let cjk = text
        .chars()
        .filter(|c| matches!(*c, '\u{4E00}'..='\u{9FFF}' | '\u{3400}'..='\u{4DBF}'))
        .count();
    if cjk >= 2 {
        if text.chars().any(|c| ('\u{3040}'..='\u{30FF}').contains(&c)) {
            return "japanese";
        }
        return "cjk";
    }

    let low = text.to_lowercase();
    let words: Vec<&str> = LATIN_WORD_RE.find_iter(&low).map(|m| m.as_str()).collect();
    if words.is_empty() {
        return "none";
    }
    let en_ratio = words.iter().filter(|w| ENGLISH_STOP.contains(**w)).count() as f64 / words.len().max(1) as f64;
    let word_set: HashSet<&str> = words.iter().copied().collect();

    let scored = || -> Vec<(usize, &'static str)> {
        let mut out = Vec::new();
        for (lang, hints) in LATIN_HINTS_LOWER.iter() {
            let hit = hints.iter().filter(|h| word_set.contains(h.as_str())).count();
            if hit > 0 {
                out.push((hit, *lang));
            }
        }
        out.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(a.1)));
        out
    };

    let sc = scored();
    if let Some((hit, lang)) = sc.first()
        && *hit >= 2
    {
        return lang;
    }
    if en_ratio >= 0.45 {
        return "none";
    }
    let sc = scored();
    if let Some((hit, lang)) = sc.first()
        && *hit >= 2
    {
        return lang;
    }
    if DIACRITIC_RE.is_match(text) {
        return "latin-diacritic";
    }
    if words.len() > 2 { "unclassified-latin" } else { "none" }
}

/// 引文内自带英文对译：方括号或圆括号内 ≥3 个英文词，且须有英文功能词。
pub fn english_in_quote(quote: &str) -> String {
    for pat in [&*BRACKET_RE, &*PAREN_RE] {
        for caps in pat.captures_iter(quote) {
            let Some(m) = caps.get(1) else { continue };
            let inner = m.as_str().trim().to_string();
            let words: Vec<&str> = ENGLISH_WORD_RE.find_iter(&inner).map(|m| m.as_str()).collect();
            let stops = words
                .iter()
                .filter(|w| {
                    let lower = w.to_lowercase();
                    let trimmed = lower.trim_matches(|c| c == '\u{2019}' || c == '\'');
                    ENGLISH_STOP.contains(trimmed)
                })
                .count();
            if words.len() >= 3
                && stops >= 2
                && matches!(lang_of(&inner), "none" | "unclassified-latin" | "latin-diacritic")
            {
                return inner;
            }
        }
    }
    String::new()
}

fn normalize_newlines(s: &str) -> String {
    if !s.contains('\r') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push('\n');
        } else {
            out.push(c);
        }
    }
    out
}

fn read_text_lossy(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(normalize_newlines(&text))
}

fn read_text_strict(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    let text = String::from_utf8(bytes).map_err(|e| format!("{} 非 UTF-8：{e}", path.display()))?;
    Ok(normalize_newlines(&text))
}

fn is_py_line_break(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{001C}'
            | '\u{001D}'
            | '\u{001E}'
            | '\u{0085}'
            | '\u{2028}'
            | '\u{2029}'
    )
}

fn py_splitlines_keepends(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut iter = s.char_indices().peekable();
    while let Some((i, c)) = iter.next() {
        if is_py_line_break(c) {
            let mut end = i + c.len_utf8();
            if c == '\r'
                && let Some(&(j, '\n')) = iter.peek()
            {
                iter.next();
                end = j + 1;
            }
            out.push(&s[start..end]);
            start = end;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

fn py_splitlines(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut iter = s.char_indices().peekable();
    while let Some((i, c)) = iter.next() {
        if is_py_line_break(c) {
            out.push(&s[start..i]);
            let mut end = i + c.len_utf8();
            if c == '\r'
                && let Some(&(j, '\n')) = iter.peek()
            {
                iter.next();
                end = j + 1;
            }
            start = end;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

fn ledger_path(root: &Path) -> PathBuf {
    root.join(LEDGER_REL)
}

fn mirror_path(root: &Path) -> PathBuf {
    root.join(MIRROR_REL)
}

fn write_text(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建目录 {} 失败：{e}", parent.display()))?;
    }
    fs::write(path, text.as_bytes()).map_err(|e| format!("写 {} 失败：{e}", path.display()))
}

struct SourceFile {
    path: PathBuf,
    rel: String,
    slug: String,
    scope: &'static str,
}

fn source_files(root: &Path) -> Vec<SourceFile> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(root.join("en")) else {
        return out;
    };
    for ent in rd.flatten() {
        let dir = ent.path();
        if !dir.is_dir() {
            continue;
        }
        let Some(dname) = dir.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if dname.chars().count() != 1
            || !dname
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        {
            continue;
        }
        let Ok(files) = fs::read_dir(&dir) else {
            continue;
        };
        for f in files.flatten() {
            let path = f.path();
            let Some(fname) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if fname.starts_with('.') || !fname.ends_with(".md") || !path.is_file() {
                continue;
            }
            let stem = &fname[..fname.len() - 3];
            let scope = if stem.contains('.') { "supplement" } else { "main" };
            let rel = format!("en/{dname}/{fname}");
            let slug = stem.to_string();
            out.push(SourceFile { path, rel, slug, scope });
        }
    }
    out.sort_by(|a, b| a.rel.cmp(&b.rel));
    out
}

fn h2_at(txt: &str, pos: usize) -> String {
    let mut best = "";
    for caps in H2_RE.captures_iter(txt) {
        let Some(m) = caps.get(0) else { continue };
        if m.start() > pos {
            break;
        }
        if let Some(g) = caps.get(1) {
            best = g.as_str();
        }
    }
    best.trim().to_string()
}

fn find_from(hay: &str, needle: &str, start: usize) -> Option<usize> {
    if start > hay.len() {
        return None;
    }
    hay.get(start..).and_then(|tail| tail.find(needle).map(|i| start + i))
}

#[derive(Debug, Clone)]
struct Row {
    id: String,
    slug: String,
    scope: String,
    source_file: String,
    loc: String,
    anchor: String,
    quote: String,
    len: usize,
    words: usize,
    quote_lang: String,
    hash: String,
    form: String,
}

impl Row {
    /// 模拟 Python 行 dict：`scan` 产出的键集合；`suspect` 不在其中。
    fn field(&self, name: &str) -> Option<Value> {
        match name {
            "id" => Some(Value::String(self.id.clone())),
            "slug" => Some(Value::String(self.slug.clone())),
            "scope" => Some(Value::String(self.scope.clone())),
            "source_file" => Some(Value::String(self.source_file.clone())),
            "loc" => Some(Value::String(self.loc.clone())),
            "anchor" => Some(Value::String(self.anchor.clone())),
            "quote" => Some(Value::String(self.quote.clone())),
            "len" => Some(Value::from(self.len)),
            "words" => Some(Value::from(self.words)),
            "quote_lang" => Some(Value::String(self.quote_lang.clone())),
            "hash" => Some(Value::String(self.hash.clone())),
            "form" => Some(Value::String(self.form.clone())),
            _ => None,
        }
    }
}

fn scan_rows(files: &[SourceFile]) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for sf in files {
        let raw = read_text_lossy(&sf.path)?;
        let txt = FENCE_RE.replace_all(&raw, " ");
        let txt = MATH_RE.replace_all(&txt, " ");
        let body_end = BIB_HEAD_RE.find(&txt).map_or(txt.len(), |m| m.start());
        let body = &txt[..body_end];
        let mut cursor = 0usize;
        let mut per_file: HashMap<String, usize> = HashMap::new();
        for caps in QUOTE_RE.captures_iter(body) {
            let Some(mt1) = caps.get(1) else { continue };
            let s = URL_RE.replace_all(mt1.as_str(), " ");
            let s = s.trim().to_string();
            if s.chars().count() < 4 {
                continue;
            }
            let words_count = s.split_whitespace().count();
            let is_sent = s.chars().count() >= 40 && words_count >= 6;
            let lg = lang_of(&s);
            if !is_sent || matches!(lg, "none" | "unclassified-latin" | "latin-diacritic") {
                continue;
            }
            let mut pos = find_from(&raw, &s, cursor).or_else(|| raw.find(&s));
            let mut line = pos.map_or(0, |p| raw[..p].matches('\n').count() + 1);
            if line == 0 {
                let needle: String = s.chars().take(12).collect();
                let mut off = 0usize;
                for (i, ln) in py_splitlines_keepends(&raw).iter().enumerate() {
                    if let Some(idx) = ln.find(&needle) {
                        line = i + 1;
                        pos = Some(off + idx);
                        break;
                    }
                    off += ln.len();
                }
            }
            if line == 0 {
                let words: Vec<&str> = s.split_whitespace().take(8).collect();
                if !words.is_empty() {
                    let pat_str = words.iter().map(|w| regex::escape(w)).collect::<Vec<_>>().join(r"\s+");
                    if let Ok(pat) = Regex::new(&pat_str)
                        && let Some(m) = pat.find(&raw)
                    {
                        pos = Some(m.start());
                        line = raw[..m.start()].matches('\n').count() + 1;
                    }
                }
            }
            if line == 0 {
                let mut parts: Vec<&str> = SPACE2_RE.split(&s).filter(|p| p.trim().chars().count() >= 20).collect();
                parts.sort_by_key(|p| std::cmp::Reverse(p.chars().count()));
                'parts: for p in parts {
                    for cand in [p.to_string(), p.replace('*', "")] {
                        if let Some(idx) = raw.find(&cand) {
                            pos = Some(idx);
                            line = raw[..idx].matches('\n').count() + 1;
                            break 'parts;
                        }
                    }
                }
            }
            cursor = match pos {
                Some(p) => p + s.len(),
                None => cursor,
            };
            let slug = sf.slug.clone();
            let first_line = if line >= 1 {
                py_splitlines(&raw).get(line - 1).copied().unwrap_or("").trim_start()
            } else {
                ""
            };
            let form = if first_line.starts_with('>') { "block" } else { "inline" };
            let idx = {
                let count = per_file.entry(slug.clone()).or_insert(0);
                *count += 1;
                *count
            };
            let loc = match pos {
                Some(p) => format!("L{line} §{}", h2_at(&raw, p)),
                None => String::new(),
            };
            let anchor = match pos {
                Some(_) => format!("{}#L{}", sf.rel, line),
                None => sf.rel.clone(),
            };
            rows.push(Row {
                id: format!("c-{slug}-{idx:03}"),
                slug,
                scope: sf.scope.to_string(),
                source_file: sf.rel.clone(),
                loc,
                anchor,
                quote: s.clone(),
                len: s.chars().count(),
                words: words_count,
                quote_lang: lg.to_string(),
                hash: sha16(&s),
                form: form.to_string(),
            });
        }
    }
    Ok(rows)
}

fn scan(root: &Path) -> Result<(usize, Vec<Row>), String> {
    let files = source_files(root);
    let rows = scan_rows(&files)?;
    Ok((files.len(), rows))
}

fn initial_entry(row: &Row) -> Map<String, Value> {
    let lang = row.quote_lang.as_str();
    let quote = row.quote.as_str();
    let english = english_in_quote(quote);
    let lower = quote.to_lowercase();
    let words: Vec<&str> = INITIAL_WORD_RE.find_iter(&lower).map(|m| m.as_str()).collect();
    let en_ratio = words.iter().filter(|w| ENGLISH_STOP.contains(**w)).count() as f64 / words.len().max(1) as f64;
    let suspect = matches!(lang, "latin" | "german" | "french" | "italian" | "spanish") && en_ratio >= 0.35;
    // 新条目一律先以 pending／fail 入账，不因扫描启发式命中而放行；人工 B0 定性后再改判。
    let (source, note) = if !english.is_empty() {
        ("sep-inline", "B0：新候选待定性（检测到引文自带英文对译，核实前不放行）")
    } else {
        ("—", "B0：新候选待定性（pending；待人工裁定 disposition／verdict）")
    };
    let mut m = Map::new();
    m.insert("id".to_string(), Value::String(row.id.clone()));
    m.insert("loc".to_string(), Value::String(row.loc.clone()));
    m.insert(
        "form".to_string(),
        Value::String(if row.form.is_empty() {
            "inline".to_string()
        } else {
            row.form.clone()
        }),
    );
    m.insert("carrier".to_string(), Value::String("—".to_string()));
    m.insert("quote_lang".to_string(), Value::String(lang.to_string()));
    m.insert("origin_lang".to_string(), Value::String(lang.to_string()));
    m.insert("original".to_string(), Value::String(quote.to_string()));
    m.insert("original_status".to_string(), Value::String("present".to_string()));
    m.insert("english".to_string(), Value::String(english));
    m.insert("english_source".to_string(), Value::String(source.to_string()));
    m.insert(
        "register_system".to_string(),
        Value::String(register_of(lang).to_string()),
    );
    m.insert("anchor".to_string(), Value::String(row.anchor.clone()));
    m.insert("hash".to_string(), Value::String(row.hash.clone()));
    m.insert("verdict".to_string(), Value::String("fail".to_string()));
    m.insert("reviewer".to_string(), Value::String("b0-machine".to_string()));
    m.insert("note".to_string(), Value::String(note.to_string()));
    m.insert("batch".to_string(), Value::String("B0".to_string()));
    m.insert("suspect".to_string(), Value::Bool(suspect));
    m.insert("slug".to_string(), Value::String(row.slug.clone()));
    m.insert("scope".to_string(), Value::String(row.scope.clone()));
    m.insert("source_file".to_string(), Value::String(row.source_file.clone()));
    m.insert("quote".to_string(), Value::String(quote.to_string()));
    m.insert("len".to_string(), Value::from(row.len));
    m.insert("words".to_string(), Value::from(row.words));
    m.insert("disposition".to_string(), Value::String("pending".to_string()));
    m.insert("q_layer".to_string(), Value::Bool(false));
    m
}

fn load_ledger(root: &Path) -> Result<Option<Value>, String> {
    let path = ledger_path(root);
    if !path.exists() {
        return Ok(None);
    }
    let text = read_text_strict(&path)?;
    let doc: Value = serde_json::from_str(&text).map_err(|e| format!("正本非法 JSON {}: {e}", path.display()))?;
    Ok(Some(doc))
}

fn json_eq_py(old: Option<&Value>, new: &Value) -> bool {
    let Some(old) = old else { return false };
    match (old, new) {
        (Value::Number(a), Value::Number(b)) => {
            if let (Some(x), Some(y)) = (a.as_i64(), b.as_i64()) {
                return x == y;
            }
            if let (Some(x), Some(y)) = (a.as_u64(), b.as_u64()) {
                return x == y;
            }
            a.as_f64() == b.as_f64()
        }
        _ => old == new,
    }
}

fn make_doc(entries: Vec<Value>) -> Value {
    let count = entries.len();
    let mut doc = Map::new();
    doc.insert("schema".to_string(), Value::String(SCHEMA_ID.to_string()));
    doc.insert("generated_by".to_string(), Value::String(GENERATED_BY.to_string()));
    doc.insert("scan_profile".to_string(), Value::String(SCAN_PROFILE.to_string()));
    doc.insert("count".to_string(), Value::from(count));
    doc.insert("citations".to_string(), Value::Array(entries));
    Value::Object(doc)
}

fn dump_ledger(doc: &Value) -> String {
    let mut buf = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, formatter);
    doc.serialize(&mut ser).expect("serialize ledger");
    let mut out = String::from_utf8(buf).expect("ledger UTF-8");
    out.push('\n');
    out
}

struct BuildOutcome {
    entries: usize,
    drifted: Vec<String>,
    vanished: Vec<String>,
    refreshed: Vec<String>,
    admitted: Vec<String>,
}

fn has_text(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::String(s)) if !s.trim().is_empty())
}

fn set_if_changed(e: &mut Map<String, Value>, key: &str, new_val: Value) -> bool {
    let changed = !json_eq_py(e.get(key), &new_val);
    if changed {
        e.insert(key.to_string(), new_val);
    }
    changed
}

fn build_ledger(root: &Path, admit: bool) -> Result<BuildOutcome, String> {
    let files = source_files(root);
    let rows = scan_rows(&files)?;
    let old = load_ledger(root)?;
    let mut oldmap: HashMap<String, Map<String, Value>> = HashMap::new();
    if let Some(doc) = &old
        && let Some(items) = doc.get("citations").and_then(Value::as_array)
    {
        for e in items {
            if let Some(obj) = e.as_object()
                && let Some(id) = obj.get("id").and_then(Value::as_str)
            {
                oldmap.insert(id.to_string(), obj.clone());
            }
        }
    }
    let mut admitted: Vec<String> = rows
        .iter()
        .filter(|row| !oldmap.contains_key(&row.id))
        .map(|row| row.id.clone())
        .collect();
    admitted.sort();
    admitted.dedup();
    if !admit && !admitted.is_empty() {
        return Err(format!(
            "扫描出现正本不存在的新条目 {} 条（未写盘；确认后加 --admit 以 pending 入账）：{}",
            admitted.len(),
            admitted.join("、")
        ));
    }
    let mut entries: Vec<Value> = Vec::new();
    let mut drifted: Vec<String> = Vec::new();
    let mut refreshed: Vec<String> = Vec::new();
    let mut row_ids = HashSet::new();
    for row in &rows {
        row_ids.insert(row.id.clone());
        if let Some(old_entry) = oldmap.get(&row.id) {
            let mut e = old_entry.clone();
            let mut entry_refreshed = false;
            for f in AUTO_FIELDS {
                if let Some(new_val) = row.field(f)
                    && set_if_changed(&mut e, f, new_val)
                {
                    entry_refreshed = true;
                    if f == "hash" {
                        drifted.push(row.id.clone());
                    }
                }
            }
            // quote_lang／origin_lang 属人工可改判字段：已有非空值一律保留，仅空值补填。
            if !has_text(e.get("quote_lang")) {
                let new_val = Value::String(row.quote_lang.clone());
                if set_if_changed(&mut e, "quote_lang", new_val) {
                    entry_refreshed = true;
                }
            }
            if !has_text(e.get("origin_lang")) {
                let origin = e
                    .get("quote_lang")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&row.quote_lang)
                    .to_string();
                if set_if_changed(&mut e, "origin_lang", Value::String(origin)) {
                    entry_refreshed = true;
                }
            }
            // 结构定位字段随扫描刷新（slug／scope／source_file）。
            for (key, value) in [
                ("slug", row.slug.clone()),
                ("scope", row.scope.clone()),
                ("source_file", row.source_file.clone()),
            ] {
                if set_if_changed(&mut e, key, Value::String(value)) {
                    entry_refreshed = true;
                }
            }
            if entry_refreshed {
                refreshed.push(row.id.clone());
            }
            entries.push(Value::Object(e));
        } else {
            entries.push(Value::Object(initial_entry(row)));
        }
    }
    let mut vanished: Vec<String> = oldmap.keys().filter(|id| !row_ids.contains(*id)).cloned().collect();
    vanished.sort();
    let doc = make_doc(entries);
    let entries_count = doc.get("count").and_then(Value::as_u64).unwrap_or(0) as usize;
    let text = dump_ledger(&doc);
    write_text(&ledger_path(root), &text)?;
    Ok(BuildOutcome {
        entries: entries_count,
        drifted,
        vanished,
        refreshed,
        admitted,
    })
}

fn ordered_counts<I, S>(items: I) -> Vec<(String, usize)>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut order: Vec<String> = Vec::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for item in items {
        let key = item.as_ref().to_string();
        if let Some(c) = counts.get_mut(&key) {
            *c += 1;
        } else {
            order.push(key.clone());
            counts.insert(key, 1);
        }
    }
    order
        .into_iter()
        .map(|k| {
            let c = counts[&k];
            (k, c)
        })
        .collect()
}

fn most_common(mut pairs: Vec<(String, usize)>) -> Vec<(String, usize)> {
    pairs.sort_by_key(|a| std::cmp::Reverse(a.1));
    pairs
}

fn pairs_to_object(pairs: &[(String, usize)]) -> Value {
    let mut m = Map::new();
    for (k, c) in pairs {
        m.insert(k.clone(), Value::from(*c));
    }
    Value::Object(m)
}

fn render_mirror(ledger_raw: &str, doc: &Value) -> Result<String, String> {
    let citations = doc
        .get("citations")
        .and_then(Value::as_array)
        .ok_or_else(|| "正本缺少 citations 数组".to_string())?;
    let count = doc.get("count").map(py_display).unwrap_or_else(|| "None".to_string());
    let mut langs = Vec::with_capacity(citations.len());
    let mut verdicts = Vec::with_capacity(citations.len());
    for e in citations {
        langs.push(entry_str(e, "quote_lang")?.to_string());
        verdicts.push(entry_str(e, "verdict")?.to_string());
    }
    let by = most_common(ordered_counts(langs.iter().map(String::as_str)));
    let vd = most_common(ordered_counts(verdicts.iter().map(String::as_str)));
    let suspect = citations.iter().filter(|e| is_truthy(e.get("suspect"))).count();
    let join_pairs = |pairs: &[(String, usize)]| -> String {
        pairs
            .iter()
            .map(|(k, v)| format!("{k} {v}"))
            .collect::<Vec<_>>()
            .join("；")
    };
    let sha = sha16(ledger_raw);
    let mut lines: Vec<String> = vec![
        "# q1 引文台账（060 只读镜像）".to_string(),
        String::new(),
        format!(
            "> 自动生成，勿手改。正本：`{LEDGER_REL}`（SHA-256 前 16：`{sha}`）。生成器：`sep audit citations mirror`。"
        ),
        "> 口径：071-T056／q1-cite；扫描复刻 2026-11-25 07:17 前 `nonlatin_scan.py` 的判定（每个提示词去重计 1 次），314 条基线可复现。".to_string(),
        String::new(),
        "## 汇总".to_string(),
        String::new(),
        "| 项 | 值 |".to_string(),
        "| ---- | ---- |".to_string(),
        format!("| 条数 | {count} |"),
        format!("| 语种 | {} |", join_pairs(&by)),
        format!("| 裁决 | {} |", join_pairs(&vd)),
        format!("| 疑似英文误判 | {suspect} |"),
        String::new(),
        "## 条目".to_string(),
        String::new(),
        "| id | 语种 | original_status | english_source | verdict | anchor | 引文 |".to_string(),
        "| ---- | ---- | ---- | ---- | ---- | ---- | ---- |".to_string(),
    ];
    for e in citations {
        let id = entry_str(e, "id")?;
        let quote_lang = entry_str(e, "quote_lang")?;
        let original_status = entry_str(e, "original_status")?;
        let english_source = entry_str(e, "english_source")?;
        let verdict = entry_str(e, "verdict")?;
        let anchor = entry_str(e, "anchor")?;
        let quote = entry_str(e, "quote")?;
        let mut q = quote.replace('|', "\\|").replace('\n', " ");
        if q.chars().count() > 80 {
            q = q.chars().take(77).collect::<String>() + "…";
        }
        lines.push(format!(
            "| {id} | {quote_lang} | {original_status} | {english_source} | {verdict} | {anchor} | {q} |"
        ));
    }
    let mut out = lines.join("\n");
    out.push('\n');
    Ok(out)
}

fn mirror_ledger(root: &Path) -> Result<(String, usize), String> {
    let path = ledger_path(root);
    let raw = read_text_strict(&path)?;
    let doc: Value = serde_json::from_str(&raw).map_err(|e| format!("正本非法 JSON {}: {e}", path.display()))?;
    let text = render_mirror(&raw, &doc)?;
    write_text(&mirror_path(root), &text)?;
    let count = doc.get("citations").and_then(Value::as_array).map_or(0, |a| a.len());
    Ok((sha16(&raw), count))
}

fn entry_str<'a>(e: &'a Value, key: &str) -> Result<&'a str, String> {
    e.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("条目缺字段或非字符串：{key}"))
}

fn is_truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        Some(Value::Object(m)) => !m.is_empty(),
    }
}

fn py_display(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => {
            if *b {
                "True".to_string()
            } else {
                "False".to_string()
            }
        }
        Value::Null => "None".to_string(),
        other => other.to_string(),
    }
}

const REQUIRED_FIELDS: [&str; 20] = [
    "id",
    "loc",
    "form",
    "carrier",
    "quote_lang",
    "origin_lang",
    "original",
    "original_status",
    "english",
    "english_source",
    "register_system",
    "anchor",
    "hash",
    "verdict",
    "reviewer",
    "disposition",
    "q_layer",
    "quote",
    "slug",
    "scope",
];

fn is_sha16_hex(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn validate_ledger(doc: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    let Some(citations) = doc.get("citations").and_then(Value::as_array) else {
        problems.push("正本缺少 citations 数组".to_string());
        return problems;
    };
    let mut ids: HashSet<String> = HashSet::new();
    for e in citations {
        let id = e.get("id").and_then(Value::as_str).unwrap_or("?").to_string();
        let id_display = e.get("id").map_or_else(|| "?".to_string(), py_display);
        for f in REQUIRED_FIELDS {
            if e.get(f).is_none() {
                problems.push(format!("{id_display}: 缺字段 {f}"));
            }
        }
        if let Some(v) = e.get("id") {
            let ok = v.as_str().is_some_and(|s| ID_RE.is_match(s));
            if !ok {
                problems.push(format!("{id_display}: id 非法"));
            }
        }
        for f in [
            "loc",
            "original",
            "english",
            "register_system",
            "anchor",
            "reviewer",
            "slug",
            "quote",
            "note",
            "batch",
            "source_file",
        ] {
            if e.get(f).is_some_and(|v| !v.is_string()) {
                problems.push(format!("{id}: 字段 {f} 类型非法（应为字符串）"));
            }
        }
        if e.get("form")
            .is_some_and(|v| !matches!(v.as_str(), Some("block" | "inline" | "note")))
        {
            problems.push(format!("{id}: form 非法"));
        }
        if e.get("carrier")
            .is_some_and(|v| !matches!(v.as_str(), Some("bilingual" | "zh+manifest" | "—")))
        {
            problems.push(format!("{id}: carrier 非法"));
        }
        if e.get("scope")
            .is_some_and(|v| !matches!(v.as_str(), Some("main" | "supplement")))
        {
            problems.push(format!("{id}: scope 非法"));
        }
        if let Some(v) = e.get("quote_lang") {
            match v.as_str() {
                Some(s) if s.trim().is_empty() || s == "—" => {
                    problems.push(format!("{id}: quote_lang 空"));
                }
                Some(s) if s.chars().count() < 2 => {
                    problems.push(format!("{id}: quote_lang 非法"));
                }
                Some(_) => {}
                None => problems.push(format!("{id}: quote_lang 非法")),
            }
        }
        if e.get("origin_lang")
            .is_some_and(|v| !matches!(v.as_str(), Some(s) if !s.trim().is_empty()))
        {
            problems.push(format!("{id}: origin_lang 非法"));
        }
        if let Some(v) = e.get("original_status")
            && !matches!(v.as_str(), Some("na" | "present" | "verifiable" | "unavailable"))
        {
            problems.push(format!("{id}: original_status 非法"));
        }
        if let Some(v) = e.get("english_source")
            && !matches!(
                v.as_str(),
                Some("self" | "sep-inline" | "sep-paraphrase" | "published" | "editorial" | "—")
            )
        {
            problems.push(format!("{id}: english_source 非法"));
        }
        let verdict = e.get("verdict").and_then(Value::as_str);
        if let Some(v) = e.get("verdict")
            && !matches!(v.as_str(), Some("pass" | "fail" | "waived"))
        {
            problems.push(format!("{id}: verdict 非法"));
        }
        match e.get("disposition") {
            None => {}
            Some(Value::String(d)) => match d.as_str() {
                "q" | "q_qt" | "book" | "mixed" | "english" => {}
                "pending" => problems.push(format!("{id}: disposition=pending（待 B0 人工定性）")),
                _ => problems.push(format!("{id}: disposition 非法")),
            },
            Some(_) => problems.push(format!("{id}: disposition 非法")),
        }
        match e.get("q_layer") {
            None => {}
            Some(Value::Bool(_)) => {}
            Some(_) => problems.push(format!("{id}: q_layer 类型非法（应为布尔）")),
        }
        if let (Some(d), Some(q)) = (
            e.get("disposition").and_then(Value::as_str),
            e.get("q_layer").and_then(Value::as_bool),
        ) {
            match d {
                "q" | "q_qt" if !q => problems.push(format!("{id}: q_layer 与 disposition 不一致（{d} 应为 true）")),
                "book" | "mixed" | "english" | "pending" if q => {
                    problems.push(format!("{id}: q_layer 与 disposition 不一致（{d} 应为 false）"))
                }
                _ => {}
            }
        }
        if e.get("suspect").is_some_and(|v| !v.is_boolean()) {
            problems.push(format!("{id}: suspect 类型非法（应为布尔）"));
        }
        for f in ["len", "words"] {
            if e.get(f).is_some_and(|v| v.as_i64().is_none() && v.as_u64().is_none()) {
                problems.push(format!("{id}: {f} 类型非法（应为整数）"));
            }
        }
        let ql_exempt = match e.get("quote_lang") {
            None | Some(Value::Null) => true,
            Some(Value::String(s)) => s == "en",
            _ => false,
        };
        if verdict == Some("pass") && !ql_exempt && !is_truthy(e.get("english")) {
            problems.push(format!("{id}: verdict=pass 但非英文引文缺 english"));
        }
        if !ids.insert(id.clone()) {
            problems.push(format!("{id}: id 重复"));
        }
        if let Some(v) = e.get("hash")
            && !v.as_str().is_some_and(is_sha16_hex)
        {
            problems.push(format!("{id}: hash 非法"));
        }
        match (e.get("quote").and_then(Value::as_str), e.get("hash")) {
            (Some(q), Some(hv)) => {
                if hv.as_str() != Some(sha16(q).as_str()) {
                    problems.push(format!("{id}: hash 不符（引文被改？）"));
                }
            }
            (None, Some(_)) => problems.push(format!("{id}: hash 不符（引文被改？）")),
            _ => {}
        }
    }
    let count_ok = match doc.get("count") {
        Some(Value::Number(n)) => {
            n.as_i64() == i64::try_from(citations.len()).ok()
                || n.as_u64() == u64::try_from(citations.len()).ok()
                || n.as_f64() == Some(citations.len() as f64)
        }
        _ => false,
    };
    if !count_ok {
        problems.push("count 与条目数不符".to_string());
    }
    problems
}

struct CheckOutcome {
    problems: Vec<String>,
    count: Option<usize>,
}

fn check_cmd(root: &Path) -> Result<CheckOutcome, String> {
    let path = ledger_path(root);
    let ledger_raw = if path.exists() {
        Some(read_text_strict(&path)?)
    } else {
        None
    };
    let doc = match &ledger_raw {
        Some(text) => Some(serde_json::from_str::<Value>(text).map_err(|e| format!("正本非法 JSON：{e}"))?),
        None => None,
    };
    let mut problems = match &doc {
        None => vec!["缺少正本 baseline/citations/citations.json".to_string()],
        Some(d) => validate_ledger(d),
    };
    let mirror = mirror_path(root);
    if !mirror.exists() {
        problems.push("缺 060 镜像".to_string());
    } else if let Some(raw) = &ledger_raw {
        let mtxt = read_text_strict(&mirror)?;
        if !mtxt.contains(&sha16(raw)) {
            problems.push("镜像未反映当前正本（SHA 不符），重跑 mirror".to_string());
        }
    }
    let count = doc
        .as_ref()
        .and_then(|d| d.get("citations").and_then(Value::as_array))
        .map(|a| a.len());
    Ok(CheckOutcome { problems, count })
}

pub fn run_scan(root: &Path) -> Envelope {
    match scan(root) {
        Ok((files, rows)) => {
            let by_lang = most_common(ordered_counts(rows.iter().map(|r| r.quote_lang.as_str())));
            let by_scope = ordered_counts(rows.iter().map(|r| r.scope.as_str()));
            Envelope::new("audit.citations.scan", EXIT_OK).with_data(json!({
                "files": files,
                "rows": rows.len(),
                "by_lang": pairs_to_object(&by_lang),
                "by_scope": pairs_to_object(&by_scope),
            }))
        }
        Err(e) => Envelope::new("audit.citations.scan", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("citations-ledger", e)]),
    }
}

#[cfg(test)]
pub fn run_build(root: &Path) -> Envelope {
    run_build_with_admit(root, false)
}

pub fn run_build_with_admit(root: &Path, admit: bool) -> Envelope {
    match build_ledger(root, admit) {
        Ok(out) => Envelope::new("audit.citations.build", EXIT_OK).with_data(json!({
            "entries": out.entries,
            "drifted": out.drifted,
            "vanished": out.vanished,
            "refreshed": out.refreshed,
            "admitted": out.admitted,
            "ledger": LEDGER_REL,
        })),
        Err(e) => Envelope::new("audit.citations.build", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("citations-ledger", e)]),
    }
}

pub fn run_mirror(root: &Path) -> Envelope {
    if !ledger_path(root).exists() {
        // ADR-0149 §5：非零 envelope 必须写 errors，`data.error` 不得唯一。
        return Envelope::new("audit.citations.mirror", EXIT_VIOLATION)
            .with_data(json!({
                "error": "缺少正本 baseline/citations/citations.json，先运行 build",
            }))
            .with_errors(vec![Diagnostic::error(
                "citations-ledger",
                "缺少正本 baseline/citations/citations.json，先运行 build",
            )]);
    }
    match mirror_ledger(root) {
        Ok((sha, count)) => Envelope::new("audit.citations.mirror", EXIT_OK).with_data(json!({
            "mirror": MIRROR_REL,
            "ledger_sha": sha,
            "entries": count,
        })),
        Err(e) => Envelope::new("audit.citations.mirror", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("citations-ledger", e)]),
    }
}

pub fn run_check(root: &Path) -> Envelope {
    match check_cmd(root) {
        Ok(out) => {
            let ok = out.problems.is_empty();
            let code = if ok { EXIT_OK } else { EXIT_VIOLATION };
            let count = out.count;
            let message = if ok {
                format!("OK：正本 {} 条，镜像与 SHA 一致", count.unwrap_or(0))
            } else {
                format!("共 {} 项", out.problems.len())
            };
            let diags: Vec<Diagnostic> = out
                .problems
                .iter()
                .map(|p| Diagnostic::error("citations-ledger", p.clone()))
                .collect();
            let mut env = Envelope::new("audit.citations.check", code).with_data(json!({
                "ok": ok,
                "count": count,
                "problems": out.problems,
                "message": message,
            }));
            if !ok {
                env = env.with_errors(diags);
            }
            env
        }
        Err(e) => Envelope::new("audit.citations.check", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("citations-ledger", e)]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DE_QUOTE: &str = "Die Natur ist nicht das, was wir sehen und glauben, sondern das, was wir tun.";
    const DE_QUOTE2: &str = "Über die Natur ist nicht das, was wir sehen und glauben, denn die Welt ist groß.";

    fn tmp(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-cit-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("mkdir root");
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("mkdir parent");
        }
        fs::write(&p, content.as_bytes()).expect("write fixture");
    }

    fn reload(root: &Path) -> Value {
        let text = fs::read_to_string(ledger_path(root)).expect("read ledger");
        serde_json::from_str(&text).expect("parse ledger")
    }

    fn save(root: &Path, doc: &Value) {
        write_text(&ledger_path(root), &dump_ledger(doc)).expect("write ledger");
    }

    #[test]
    fn lang_of_scripts_and_latin_hints() {
        assert_eq!(lang_of("Die Natur ist nicht das, was wir sehen und glauben"), "german");
        assert_eq!(lang_of("λέγει ο ανθρωπος την ψυχην"), "greek");
        assert_eq!(lang_of("anima est ens et ratio naturae"), "latin");
        assert_eq!(lang_of("道可道非常道"), "cjk");
        assert_eq!(lang_of("道の道"), "japanese");
        assert_eq!(lang_of("これはこれ"), "kana");
        assert_eq!(lang_of("λόγος ^2 εστι"), "none");
        assert_eq!(lang_of("über"), "latin-diacritic");
        assert_eq!(lang_of("the nature of being is here"), "none");
    }

    #[test]
    fn english_in_quote_detects_inline_translation() {
        assert_eq!(
            english_in_quote("Die Natur [the nature of being is here] ist"),
            "the nature of being is here"
        );
        let q = "(the nature of being is here) [the truth of being is here]";
        assert_eq!(english_in_quote(q), "the truth of being is here");
        assert_eq!(english_in_quote("Die Natur (is it) ist"), "");
        assert_eq!(english_in_quote("Die Natur (nature being entities exist) ist"), "");
        assert_eq!(english_in_quote("Die Natur (die Natur ist nicht das) ist"), "");
    }

    #[test]
    fn scan_small_fixture_matches_python_rules() {
        let root = tmp("scan");
        write(
            &root,
            "en/a/alpha.md",
            &format!("# Alpha\n\n## Section One\n\n> “{DE_QUOTE}”\n\nZweiter Satz: “{DE_QUOTE2}”\n"),
        );
        write(
            &root,
            "en/b/beta.extra.md",
            "# Beta\n\nSome prose “Nur die Natur ist nicht das, was wir wirklich sehen und glauben.” end.\n",
        );
        write(
            &root,
            "en/c/gamma.md",
            &format!(
                "# Gamma\n\n“{DE_QUOTE}”\n\n$“{DE_QUOTE}”$\n\n```text\n“{DE_QUOTE}”\n```\n\n## References\n\n“{DE_QUOTE}”\n"
            ),
        );
        write(
            &root,
            "en/d/delta.md",
            "# Delta\n\n## Links\n\n> “Die Natur ist nicht das, was wir sehen https://example.com/a/very/long/path und glauben, sondern das, was wir tun.”\n",
        );

        let (files, rows) = scan(&root).expect("scan fixture");
        assert_eq!(files, 4);
        assert_eq!(rows.len(), 5);

        let a1 = rows.iter().find(|r| r.id == "c-alpha-001").expect("alpha-001");
        assert_eq!(a1.quote, DE_QUOTE);
        assert_eq!(a1.loc, "L5 §Section One");
        assert_eq!(a1.anchor, "en/a/alpha.md#L5");
        assert_eq!(a1.form, "block");
        assert_eq!(a1.scope, "main");
        assert_eq!(a1.slug, "alpha");
        assert_eq!(a1.source_file, "en/a/alpha.md");
        assert_eq!(a1.quote_lang, "german");
        assert_eq!(a1.len, DE_QUOTE.chars().count());
        assert_eq!(a1.words, DE_QUOTE.split_whitespace().count());
        assert_eq!(a1.hash, sha16(DE_QUOTE));

        let a2 = rows.iter().find(|r| r.id == "c-alpha-002").expect("alpha-002");
        assert_eq!(a2.quote, DE_QUOTE2);
        assert_eq!(a2.loc, "L7 §Section One");
        assert_eq!(a2.form, "inline");
        assert_eq!(a2.quote_lang, "german");

        let b1 = rows
            .iter()
            .find(|r| r.id == "c-beta.extra-001")
            .expect("beta.extra-001");
        assert_eq!(b1.scope, "supplement");
        assert_eq!(b1.slug, "beta.extra");
        assert_eq!(b1.loc, "L3 §");
        assert_eq!(b1.form, "inline");
        assert_eq!(b1.anchor, "en/b/beta.extra.md#L3");

        let gamma: Vec<&Row> = rows.iter().filter(|r| r.slug == "gamma").collect();
        assert_eq!(gamma.len(), 1);
        assert_eq!(gamma[0].id, "c-gamma-001");
        assert_eq!(gamma[0].loc, "L3 §");
        assert_eq!(gamma[0].anchor, "en/c/gamma.md#L3");

        let d1 = rows.iter().find(|r| r.slug == "delta").expect("delta");
        assert_eq!(d1.loc, "L5 §Links");
        assert_eq!(d1.form, "block");
        assert_eq!(d1.anchor, "en/d/delta.md#L5");
        assert_eq!(
            d1.quote,
            "Die Natur ist nicht das, was wir sehen   und glauben, sondern das, was wir tun."
        );
        assert_eq!(d1.quote_lang, "german");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn source_files_includes_digit_letter_dirs() {
        let root = tmp("digit-dir");
        write(&root, "en/1/18thGerman-preKant.md", "# X\n");
        write(&root, "en/a/alpha.md", "# A\n");
        write(&root, "en/ab/skip.md", "# Skip\n");
        write(&root, "en/\u{e9}/accent.md", "# Accent\n");
        let files = source_files(&root);
        let rels: Vec<&str> = files.iter().map(|f| f.rel.as_str()).collect();
        assert_eq!(rels, vec!["en/1/18thGerman-preKant.md", "en/a/alpha.md"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn build_preserves_manual_fields_and_is_idempotent() {
        let root = tmp("build");
        write(
            &root,
            "en/a/alpha.md",
            &format!("# Alpha\n\n## Sec\n\n> “{DE_QUOTE}”\n"),
        );
        write(&root, "en/b/beta.md", &format!("# Beta\n\nInline “{DE_QUOTE2}” end.\n"));
        let old = r#"{
 "schema": "sep-cn/citations/v1",
 "generated_by": "specs/073-residual-consolidation/bin/citations_ledger.py",
 "scan_profile": "nonlatin-scan/pre-2026-11-25T0717 (dedup hint count)",
 "count": 2,
 "citations": [
  {
   "id": "c-alpha-001",
   "loc": "L1 §stale",
   "form": "inline",
   "carrier": "bilingual",
   "quote_lang": "french",
   "origin_lang": "german",
   "original": "old quote",
   "original_status": "present",
   "english": "manual english",
   "english_source": "published",
   "register_system": "—",
   "anchor": "en/a/alpha.md#L1",
   "hash": "0000000000000000",
   "verdict": "pass",
   "reviewer": "zcode-b0",
   "note": "人工说明",
   "batch": "B0",
   "suspect": true,
   "slug": "oldslug",
   "scope": "supplement",
   "source_file": "en/old.md",
   "quote": "old quote",
   "len": 1,
   "words": 1,
   "disposition": "q",
   "q_layer": true
  },
  {
   "id": "c-gone-001"
  }
 ]
}
"#;
        write(&root, LEDGER_REL, old);

        let env = run_build_with_admit(&root, true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["entries"], 2);
        assert_eq!(env.data["drifted"], json!(["c-alpha-001"]));
        assert_eq!(env.data["vanished"], json!(["c-gone-001"]));
        assert_eq!(env.data["refreshed"], json!(["c-alpha-001"]));
        assert_eq!(env.data["admitted"], json!(["c-beta-001"]));

        let text1 = fs::read_to_string(ledger_path(&root)).expect("read built ledger");
        assert!(text1.ends_with('\n'));
        assert!(text1.contains("\n \"schema\": \"sep-cn/citations/v1\",\n"));
        assert!(text1.contains("\n  {\n   \"id\": \"c-alpha-001\",\n"));
        assert!(text1.contains("人工说明"));
        let doc: Value = serde_json::from_str(&text1).expect("parse built");
        let top_keys: Vec<&str> = doc.as_object().expect("obj").keys().map(String::as_str).collect();
        assert_eq!(
            top_keys,
            ["schema", "generated_by", "scan_profile", "count", "citations"]
        );
        assert_eq!(doc["generated_by"], "sep audit citations build");
        assert_eq!(doc["count"], 2);

        let c0 = &doc["citations"][0];
        let c0_keys: Vec<&str> = c0.as_object().expect("obj").keys().map(String::as_str).collect();
        assert_eq!(
            c0_keys,
            [
                "id",
                "loc",
                "form",
                "carrier",
                "quote_lang",
                "origin_lang",
                "original",
                "original_status",
                "english",
                "english_source",
                "register_system",
                "anchor",
                "hash",
                "verdict",
                "reviewer",
                "note",
                "batch",
                "suspect",
                "slug",
                "scope",
                "source_file",
                "quote",
                "len",
                "words",
                "disposition",
                "q_layer"
            ]
        );
        // 人工字段保留
        assert_eq!(c0["carrier"], "bilingual");
        assert_eq!(c0["origin_lang"], "german");
        assert_eq!(c0["original"], "old quote");
        assert_eq!(c0["original_status"], "present");
        assert_eq!(c0["english"], "manual english");
        assert_eq!(c0["english_source"], "published");
        assert_eq!(c0["verdict"], "pass");
        assert_eq!(c0["reviewer"], "zcode-b0");
        assert_eq!(c0["note"], "人工说明");
        assert_eq!(c0["batch"], "B0");
        assert_eq!(c0["suspect"], true);
        assert_eq!(c0["disposition"], "q");
        assert_eq!(c0["q_layer"], true);
        // 自动字段刷新 + slug/scope/source_file 写回；quote_lang／origin_lang 人工值保留
        assert_eq!(c0["loc"], "L5 §Sec");
        assert_eq!(c0["form"], "block");
        assert_eq!(c0["quote_lang"], "french");
        assert_eq!(c0["anchor"], "en/a/alpha.md#L5");
        assert_eq!(c0["hash"], sha16(DE_QUOTE));
        assert_eq!(c0["quote"], DE_QUOTE);
        assert_eq!(c0["len"], DE_QUOTE.chars().count());
        assert_eq!(c0["words"], DE_QUOTE.split_whitespace().count());
        assert_eq!(c0["slug"], "alpha");
        assert_eq!(c0["scope"], "main");
        assert_eq!(c0["source_file"], "en/a/alpha.md");

        let c1 = &doc["citations"][1];
        let c1_keys: Vec<&str> = c1.as_object().expect("obj").keys().map(String::as_str).collect();
        assert_eq!(
            c1_keys,
            [
                "id",
                "loc",
                "form",
                "carrier",
                "quote_lang",
                "origin_lang",
                "original",
                "original_status",
                "english",
                "english_source",
                "register_system",
                "anchor",
                "hash",
                "verdict",
                "reviewer",
                "note",
                "batch",
                "suspect",
                "slug",
                "scope",
                "source_file",
                "quote",
                "len",
                "words",
                "disposition",
                "q_layer"
            ]
        );
        assert_eq!(c1["id"], "c-beta-001");
        assert_eq!(c1["loc"], "L3 §");
        assert_eq!(c1["form"], "inline");
        assert_eq!(c1["carrier"], "—");
        assert_eq!(c1["quote_lang"], "german");
        assert_eq!(c1["origin_lang"], "german");
        assert_eq!(c1["original"], DE_QUOTE2);
        assert_eq!(c1["original_status"], "present");
        assert_eq!(c1["english"], "");
        assert_eq!(c1["english_source"], "—");
        assert_eq!(c1["register_system"], "—");
        assert_eq!(c1["anchor"], "en/b/beta.md#L3");
        assert_eq!(c1["hash"], sha16(DE_QUOTE2));
        assert_eq!(c1["verdict"], "fail");
        assert_eq!(c1["reviewer"], "b0-machine");
        assert_eq!(
            c1["note"],
            "B0：新候选待定性（pending；待人工裁定 disposition／verdict）"
        );
        assert_eq!(c1["batch"], "B0");
        assert_eq!(c1["suspect"], false);
        assert_eq!(c1["slug"], "beta");
        assert_eq!(c1["scope"], "main");
        assert_eq!(c1["source_file"], "en/b/beta.md");
        assert_eq!(c1["quote"], DE_QUOTE2);
        assert_eq!(c1["len"], DE_QUOTE2.chars().count());
        assert_eq!(c1["words"], DE_QUOTE2.split_whitespace().count());
        assert_eq!(c1["disposition"], "pending");
        assert_eq!(c1["q_layer"], false);

        // 二次 build 字节一致、无漂移（已无新增 ID，默认 build 放行）
        let env2 = run_build(&root);
        assert_eq!(env2.exit_code, EXIT_OK, "{:?}", env2.errors);
        assert_eq!(env2.data["drifted"], json!([]));
        assert_eq!(env2.data["vanished"], json!([]));
        assert_eq!(env2.data["refreshed"], json!([]));
        assert_eq!(env2.data["admitted"], json!([]));
        let text2 = fs::read_to_string(ledger_path(&root)).expect("read built ledger 2");
        assert_eq!(text1, text2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn build_fail_closed_rejects_new_ids_unless_admit() {
        let root = tmp("fail-closed");
        write(
            &root,
            "en/a/alpha.md",
            &format!("# Alpha\n\n## Sec\n\n> “{DE_QUOTE}”\n"),
        );
        let env = run_build(&root);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        assert!(
            env.errors
                .iter()
                .any(|e| e.message.contains("c-alpha-001") && e.message.contains("--admit")),
            "{:?}",
            env.errors
        );
        assert!(!ledger_path(&root).exists());

        let old = r#"{
 "schema": "sep-cn/citations/v1",
 "generated_by": "fixture",
 "scan_profile": "fixture",
 "count": 0,
 "citations": []
}"#;
        write(&root, LEDGER_REL, old);
        let env = run_build(&root);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        assert!(env.errors.iter().any(|e| e.message.contains("c-alpha-001")));
        assert_eq!(fs::read_to_string(ledger_path(&root)).expect("read old ledger"), old);

        let env = run_build_with_admit(&root, true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["entries"], 1);
        assert_eq!(env.data["admitted"], json!(["c-alpha-001"]));
        let doc = reload(&root);
        let entry = &doc["citations"][0];
        assert_eq!(entry["disposition"], "pending");
        assert_eq!(entry["q_layer"], false);
        assert_eq!(entry["verdict"], "fail");
        for f in REQUIRED_FIELDS {
            assert!(entry.get(f).is_some(), "新条目缺必填字段 {f}");
        }
        assert_eq!(run_mirror(&root).exit_code, EXIT_OK);
        let env = run_check(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["ok"], false);
        assert_eq!(
            env.data["problems"],
            json!(["c-alpha-001: disposition=pending（待 B0 人工定性）"])
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_schema_required_fields_are_reported() {
        let root = tmp("required");
        write(
            &root,
            "en/a/alpha.md",
            &format!("# Alpha\n\n## Sec\n\n> “{DE_QUOTE}”\n"),
        );
        assert_eq!(run_build_with_admit(&root, true).exit_code, EXIT_OK);
        let mut doc = reload(&root);
        doc["citations"][0]["disposition"] = json!("q");
        doc["citations"][0]["q_layer"] = json!(true);
        assert!(validate_ledger(&doc).is_empty(), "{:?}", validate_ledger(&doc));
        for f in REQUIRED_FIELDS {
            let mut broken = doc.clone();
            broken["citations"][0].as_object_mut().expect("obj").remove(f);
            let problems = validate_ledger(&broken);
            assert!(
                problems.iter().any(|p| p.contains(&format!("缺字段 {f}"))),
                "缺 {f} 未报：{problems:?}"
            );
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn pending_and_q_layer_consistency_are_enforced() {
        let root = tmp("consistency");
        write(
            &root,
            "en/a/alpha.md",
            &format!("# Alpha\n\n## Sec\n\n> “{DE_QUOTE}”\n"),
        );
        assert_eq!(run_build_with_admit(&root, true).exit_code, EXIT_OK);
        let mut doc = reload(&root);
        assert_eq!(
            validate_ledger(&doc),
            vec!["c-alpha-001: disposition=pending（待 B0 人工定性）".to_string()]
        );
        doc["citations"][0]["q_layer"] = json!(true);
        let problems = validate_ledger(&doc);
        assert!(
            problems
                .iter()
                .any(|p| p.contains("q_layer 与 disposition 不一致（pending 应为 false）")),
            "{problems:?}"
        );
        doc["citations"][0]["disposition"] = json!("q");
        doc["citations"][0]["q_layer"] = json!(false);
        let problems = validate_ledger(&doc);
        assert!(
            problems
                .iter()
                .any(|p| p.contains("q_layer 与 disposition 不一致（q 应为 true）")),
            "{problems:?}"
        );
        doc["citations"][0]["q_layer"] = json!(true);
        assert!(validate_ledger(&doc).is_empty(), "{:?}", validate_ledger(&doc));
        doc["citations"][0]["disposition"] = json!("english");
        let problems = validate_ledger(&doc);
        assert!(
            problems
                .iter()
                .any(|p| p.contains("q_layer 与 disposition 不一致（english 应为 false）")),
            "{problems:?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn mirror_and_check_roundtrip() {
        let root = tmp("mirror");
        let quote = "Die Natur | ist nicht das, was wir sehen und glauben, sondern das, was wir wirklich tun und lassen wollen.";
        write(
            &root,
            "en/a/alpha.md",
            &format!("# Alpha\n\n## Mirror\n\n> “{quote}”\n"),
        );
        assert_eq!(run_build_with_admit(&root, true).exit_code, EXIT_OK);
        let mut doc = reload(&root);
        doc["citations"][0]["disposition"] = json!("q");
        doc["citations"][0]["q_layer"] = json!(true);
        save(&root, &doc);
        let env = run_mirror(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let ledger_text = fs::read_to_string(ledger_path(&root)).expect("ledger");
        let sha = sha16(&ledger_text);
        let mirror_text = fs::read_to_string(mirror_path(&root)).expect("mirror");
        assert!(mirror_text.starts_with("# q1 引文台账（060 只读镜像）\n\n> 自动生成，勿手改。正本：`baseline/citations/citations.json`（SHA-256 前 16："));
        assert!(mirror_text.contains(&format!("`{sha}`")));
        assert!(mirror_text.contains("生成器：`sep audit citations mirror`。"));
        assert!(mirror_text.contains("| 条数 | 1 |"));
        assert!(mirror_text.contains("| 语种 | german 1 |"));
        assert!(mirror_text.contains("| 裁决 | fail 1 |"));
        assert!(mirror_text.contains("| 疑似英文误判 | 0 |"));
        let mut q = quote.replace('|', "\\|").replace('\n', " ");
        if q.chars().count() > 80 {
            q = q.chars().take(77).collect::<String>() + "…";
        }
        assert_eq!(q.chars().count(), 78);
        assert!(mirror_text.contains(&format!(
            "| c-alpha-001 | german | present | — | fail | en/a/alpha.md#L5 | {q} |"
        )));

        let env = run_check(&root);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["ok"], true);
        assert_eq!(env.data["count"], 1);
        assert_eq!(env.data["problems"], json!([]));
        assert_eq!(env.data["message"], "OK：正本 1 条，镜像与 SHA 一致");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn check_rejects_invalid_ledger_and_mirror() {
        let root = tmp("check-neg");
        let quote =
            "Die Natur ist nicht das, was wir sehen und glauben, sondern das, was wir wirklich tun und lassen wollen.";
        write(&root, "en/a/alpha.md", &format!("# Alpha\n\n## Sec\n\n> “{quote}”\n"));
        assert_eq!(run_build_with_admit(&root, true).exit_code, EXIT_OK);
        let mut doc = reload(&root);
        doc["citations"][0]["disposition"] = json!("q");
        doc["citations"][0]["q_layer"] = json!(true);
        save(&root, &doc);
        assert_eq!(run_mirror(&root).exit_code, EXIT_OK);
        assert_eq!(run_check(&root).exit_code, EXIT_OK);

        // 镜像陈旧（正本仅追加换行，字段仍合法）
        let base_text = fs::read_to_string(ledger_path(&root)).expect("ledger");
        fs::write(ledger_path(&root), format!("{base_text}\n")).expect("append newline");
        let env = run_check(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(
            env.data["problems"],
            json!(["镜像未反映当前正本（SHA 不符），重跑 mirror"])
        );
        assert_eq!(env.data["message"], "共 1 项");
        assert_eq!(run_mirror(&root).exit_code, EXIT_OK);
        assert_eq!(run_check(&root).exit_code, EXIT_OK);

        let base = reload(&root);

        // hash 不符（引文被改，镜像已同步）
        let mut doc = base.clone();
        doc["citations"][0]["quote"] = json!("changed quote");
        save(&root, &doc);
        assert_eq!(run_mirror(&root).exit_code, EXIT_OK);
        let env = run_check(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["problems"], json!(["c-alpha-001: hash 不符（引文被改？）"]));

        // 枚举非法
        let mut doc = base.clone();
        doc["citations"][0]["english_source"] = json!("bogus");
        save(&root, &doc);
        assert_eq!(run_mirror(&root).exit_code, EXIT_OK);
        let env = run_check(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["problems"], json!(["c-alpha-001: english_source 非法"]));

        // count 不符
        let mut doc = base.clone();
        doc["count"] = json!(99);
        save(&root, &doc);
        assert_eq!(run_mirror(&root).exit_code, EXIT_OK);
        let env = run_check(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["problems"], json!(["count 与条目数不符"]));

        // 缺必填字段
        let mut doc = base.clone();
        doc["citations"][0].as_object_mut().expect("obj").remove("reviewer");
        save(&root, &doc);
        assert_eq!(run_mirror(&root).exit_code, EXIT_OK);
        let env = run_check(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["problems"], json!(["c-alpha-001: 缺字段 reviewer"]));

        // verdict=pass 但非英文引文缺 english
        let mut doc = base.clone();
        doc["citations"][0]["verdict"] = json!("pass");
        save(&root, &doc);
        assert_eq!(run_mirror(&root).exit_code, EXIT_OK);
        let env = run_check(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(
            env.data["problems"],
            json!(["c-alpha-001: verdict=pass 但非英文引文缺 english"])
        );

        // 缺镜像
        save(&root, &base);
        assert_eq!(run_mirror(&root).exit_code, EXIT_OK);
        fs::remove_file(mirror_path(&root)).expect("remove mirror");
        let env = run_check(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["problems"], json!(["缺 060 镜像"]));
        assert!(!env.errors.is_empty(), "ADR-0149 §5：非零 check 须写 errors");

        // 缺正本正反例
        let empty = tmp("check-empty");
        let env = run_mirror(&empty);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(
            env.data["error"],
            "缺少正本 baseline/citations/citations.json，先运行 build"
        );
        assert!(!env.errors.is_empty(), "ADR-0149 §5：data.error 不得唯一");
        let env = run_check(&empty);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(
            env.data["problems"],
            json!(["缺少正本 baseline/citations/citations.json", "缺 060 镜像"])
        );
        assert!(!env.errors.is_empty(), "ADR-0149 §5：非零 errors 非空");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&empty);
    }

    #[test]
    fn ledger_dump_matches_python_indent_one_format() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("repo root");
        let path = root.join(LEDGER_REL);
        let text = fs::read_to_string(&path).expect("read repo ledger");
        let doc: Value = serde_json::from_str(&text).expect("parse repo ledger");
        assert_eq!(dump_ledger(&doc), normalize_newlines(&text));
    }
}
