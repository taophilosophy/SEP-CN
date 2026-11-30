#![allow(clippy::collapsible_if, clippy::too_many_arguments)]
//! 术语登记册门禁（064 T091；`tools/check_terms.py` 门禁面移植）。
//!
//! 覆盖：两表解析与自洽（废弃链／重复／译法混 slug／缺日期／同键异译）、
//! 非英语术语缺原文提醒、术语首现悬空。配对索引与 `--docs`／`--ledger` 生成侧
//! 仍由 Python 人读模式承担（见 `results/t091-terms-math.md` 边界说明）。

use crate::axis;
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

const DEPRECATED_MARK: &str = "已废弃";

static SLUG_TAIL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"；\s*[a-z][a-z0-9]*(?:-[a-z0-9]+)*\s*$").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static ARABIC_NAME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:ibn|bint|abu)\b|\bal-[a-z]").unwrap());
static PAREN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[（(]([^（）()]*)[）)]").unwrap());
static VARIANT_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[/／]").unwrap());
static MAIN_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[；;（(]").unwrap());
static FIRST_PATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([a-z])/([A-Za-z0-9][A-Za-z0-9_.-]*)$").unwrap());
static PAREN_REF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[（(]([A-Za-z0-9][A-Za-z0-9_.-]*)[）)]").unwrap());
static SUPPLEMENT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(.+)\.supplement$").unwrap());

const HEADER_WORDS: [&str; 17] = [
    "原文",
    "译法",
    "首现",
    "依据",
    "裁定日期",
    "人名",
    "文献",
    "条目",
    "term",
    "原文形态",
    "通行中文",
    "键",
    "出处",
    "日期",
    "英语",
    "中文",
    "—",
];
const ORIG_BLANK: [&str; 11] = ["", "—", "–", "--", "-", "－", "——", "n/a", "na", "无", "—"];
const ORIG_EDITORIAL_PAREN: [&str; 14] = [
    "competence（医疗与法律语境）",
    "yielding（虚空）",
    "anarchy（国际关系）",
    "token（令牌环语境）",
    "ontology (Leśniewski)",
    "proper function（普兰丁格认识论）",
    "chimera（生物医学语境）",
    "Gödel encoding",
    "Ł-modal system",
    "modal μ-calculus",
    "Great Learning（王阳明《大学问》）",
    "Löwenheim–Skolem–Tarski theorem",
    "On First Philosophy (al-Kindi)",
    "—",
];

static FOREIGN_WORDS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    include_str!("../data/foreign-words.txt")
        .lines()
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .collect()
});

#[derive(Debug, Clone)]
struct Row {
    term: String,
    orig: Option<String>,
    trans: String,
    first: String,
    #[allow(dead_code)]
    basis: String,
    date: String,
    line: usize,
}

#[derive(Debug, Serialize)]
struct OrigMissing {
    table: &'static str,
    term: String,
    line: usize,
}

#[derive(Debug, Serialize)]
struct Dangling {
    term: String,
    #[serde(rename = "ref")]
    reference: String,
    line: usize,
}

#[derive(Debug, Serialize)]
struct Report {
    registry_rows: usize,
    person_rows: usize,
    parse_warnings: Vec<String>,
    hard: Vec<String>,
    warnings: Vec<String>,
    orig_missing: Vec<OrigMissing>,
    dangling: Vec<Dangling>,
    exit: i32,
}

fn split_row(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|c| c.trim().to_string())
        .collect()
}

fn casefold(s: &str) -> String {
    s.to_lowercase().replace(['ß', 'ẞ'], "ss").replace('ς', "σ")
}

fn is_data_row(cells: &[String]) -> bool {
    if cells.len() < 2 || cells[0].is_empty() {
        return false;
    }
    let first = casefold(&cells[0]);
    if HEADER_WORDS.iter().any(|w| casefold(w) == first) {
        return false;
    }
    !cells[0].chars().all(|c| ":-— ".contains(c))
}

fn parse_registry(path: &Path) -> (Vec<Row>, Vec<String>) {
    let mut rows = Vec::new();
    let mut warns = Vec::new();
    let Some(text) = axis::read_doc(path) else {
        return (rows, warns);
    };
    for (idx, line) in text.lines().enumerate() {
        if !line.starts_with('|') {
            continue;
        }
        let cells = split_row(line);
        if !is_data_row(&cells) {
            continue;
        }
        let lineno = idx + 1;
        let n = cells.len();
        if n >= 8 {
            let term = cells[0].clone();
            let orig = Some(cells[1].clone());
            let trans = cells[2].clone();
            let first = cells[5].clone();
            let basis = cells[6].clone();
            let date = cells[7].clone();
            if n > 8 {
                warns.push(format!(
                    "第 {lineno} 行 {n} 列（应为 8，已取前 8 列）：{term}"
                ));
            }
            if basis.is_empty() {
                warns.push(format!("缺依据列（告警）：{term}（第 {lineno} 行）"));
            }
            rows.push(Row {
                term,
                orig,
                trans,
                first,
                basis,
                date,
                line: lineno,
            });
        } else if n == 6 {
            let term = cells[0].clone();
            let basis = cells[4].clone();
            if basis.is_empty() {
                warns.push(format!("缺依据列（告警）：{term}（第 {lineno} 行）"));
            }
            rows.push(Row {
                term,
                orig: Some(cells[1].clone()),
                trans: cells[2].clone(),
                first: cells[3].clone(),
                basis,
                date: cells[5].clone(),
                line: lineno,
            });
        } else if n >= 5 {
            let term = cells[0].clone();
            let basis = cells[3].clone();
            if basis.is_empty() {
                warns.push(format!("缺依据列（告警）：{term}（第 {lineno} 行）"));
            }
            rows.push(Row {
                term,
                orig: None,
                trans: cells[1].clone(),
                first: cells.get(2).cloned().unwrap_or_default(),
                basis,
                date: cells[4].clone(),
                line: lineno,
            });
        } else if n == 4 {
            let term = cells[0].clone();
            warns.push(format!("缺依据列（告警）：{term}（第 {lineno} 行）"));
            rows.push(Row {
                term,
                orig: None,
                trans: cells[1].clone(),
                first: cells.get(2).cloned().unwrap_or_default(),
                basis: String::new(),
                date: cells[3].clone(),
                line: lineno,
            });
        } else {
            let term = cells[0].clone();
            warns.push(format!("第 {lineno} 行仅 {n} 列（应为 8）：{term}"));
            rows.push(Row {
                term,
                orig: None,
                trans: cells.get(1).cloned().unwrap_or_default(),
                first: cells.get(2).cloned().unwrap_or_default(),
                basis: String::new(),
                date: String::new(),
                line: lineno,
            });
        }
    }
    (rows, warns)
}

fn norm_key_quote(text: &str) -> String {
    let folded: String = text
        .replace('*', "")
        .trim()
        .chars()
        .map(|c| match c {
            'ʾ' | 'ʿ' | '’' | '‘' | 'ʼ' | '′' | '`' => '\'',
            _ => c,
        })
        .collect();
    let nfd: String = folded.nfd().collect();
    let stripped: String = nfd
        .chars()
        .filter(|c| canonical_combining_class(*c) == 0)
        .collect();
    casefold(&WS_RE.replace_all(&stripped, " "))
}

fn check_registry_self(rows: &[Row]) -> (Vec<String>, Vec<String>) {
    let mut errors = Vec::new();
    let mut warns = Vec::new();
    let mut by_key: Vec<Vec<&Row>> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for row in rows {
        let key = norm_key_quote(&row.term);
        if let Some(&i) = index.get(&key) {
            by_key[i].push(row);
        } else {
            index.insert(key, by_key.len());
            by_key.push(vec![row]);
        }
    }
    for items in &by_key {
        let live: Vec<&&Row> = items
            .iter()
            .filter(|r| !r.trans.contains(DEPRECATED_MARK))
            .collect();
        let deprecated: Vec<&&Row> = items
            .iter()
            .filter(|r| r.trans.contains(DEPRECATED_MARK))
            .collect();
        if !deprecated.is_empty() && live.is_empty() {
            errors.push(format!(
                "废弃链断裂：{} 仅剩废弃行（第 {} 行），无有效新行",
                deprecated[0].term,
                deprecated
                    .iter()
                    .map(|r| r.line.to_string())
                    .collect::<Vec<_>>()
                    .join("/")
            ));
        }
        let mut seen: HashMap<(String, String), usize> = HashMap::new();
        for row in items {
            if row.date.trim().is_empty() || row.date.chars().all(|c| ":- ".contains(c)) {
                warns.push(format!(
                    "缺裁定日期（告警）：{}（第 {} 行）",
                    row.term, row.line
                ));
            }
            if SLUG_TAIL_RE.is_match(&row.trans) {
                errors.push(format!(
                    "译法列混入词条 slug：{}（第 {} 行）「{}」——slug 属词条列",
                    row.term,
                    row.line,
                    row.trans.trim()
                ));
            }
            let sig = (norm_key_quote(&row.term), row.trans.trim().to_string());
            if let Some(prev) = seen.get(&sig) {
                errors.push(format!(
                    "重复行：{}|{} 第 {} 行与第 {} 行重复",
                    row.term, row.trans, prev, row.line
                ));
            } else {
                seen.insert(sig, row.line);
            }
        }
        if live.len() > 1 {
            let mut mains = Vec::new();
            for row in &live {
                let main = MAIN_SPLIT_RE.split(&row.trans).next().unwrap_or("").trim();
                if !main.is_empty() {
                    mains.push(main.to_string());
                }
            }
            let mut dedup = Vec::new();
            for m in &mains {
                if !dedup.contains(m) {
                    dedup.push(m.clone());
                }
            }
            if dedup.len() > 1 {
                warns.push(format!(
                    "同键异译分立（告警）：{} 有 {} 行不同主形（{}），建议合并为亦作体例",
                    live[0].term,
                    live.len(),
                    dedup.join("、")
                ));
            }
        }
    }
    (errors, warns)
}

fn paren_norm(s: &str) -> String {
    s.replace('（', "(").replace('）', ")")
}

fn has_foreign_char(text: &str) -> bool {
    text.chars()
        .any(|c| (c as u32) > 127 && (c.is_alphabetic() || canonical_combining_class(c) != 0))
}

fn key_variants(term: &str) -> HashSet<String> {
    let mut out: HashSet<String> = HashSet::new();
    fn add(out: &mut HashSet<String>, s: &str) {
        let s = WS_RE
            .replace_all(s.trim(), " ")
            .replace('’', "'")
            .to_string();
        if s.is_empty() {
            return;
        }
        out.insert(casefold(&s));
        let bare: String = s
            .chars()
            .filter(|c| !matches!(c, '\'' | '\u{02bc}' | '`'))
            .collect();
        if bare != s {
            out.insert(casefold(&bare));
        }
    }
    add(&mut out, term);
    add(&mut out, &PAREN_RE.replace_all(term, " "));
    for c in PAREN_RE.captures_iter(term) {
        let inner = c.get(1).map(|x| x.as_str()).unwrap_or("");
        add(&mut out, inner);
        for v in VARIANT_SPLIT_RE.split(inner) {
            add(&mut out, v);
        }
    }
    let bases: Vec<String> = out.iter().cloned().collect();
    for base in bases {
        for v in VARIANT_SPLIT_RE.split(&base) {
            add(&mut out, v);
        }
    }
    out
}

fn is_non_english(term: &str) -> bool {
    if has_foreign_char(term) {
        return true;
    }
    if ARABIC_NAME_RE.is_match(&casefold(term)) {
        return true;
    }
    key_variants(term)
        .iter()
        .any(|v| FOREIGN_WORDS.contains(v.as_str()))
}

fn orig_missing(rows: &[Row]) -> Vec<(String, usize)> {
    let editorial: HashSet<String> = ORIG_EDITORIAL_PAREN
        .iter()
        .filter(|x| **x != "—")
        .map(|x| paren_norm(x))
        .collect();
    let mut out = Vec::new();
    for row in rows {
        let keep = match &row.orig {
            Some(orig) => !ORIG_BLANK.contains(&orig.trim()),
            None => false,
        };
        if keep {
            continue;
        }
        if editorial.contains(&paren_norm(&row.term)) {
            continue;
        }
        if is_non_english(&row.term) {
            out.push((row.term.clone(), row.line));
        }
    }
    out
}

fn first_targets(fs: &str) -> Vec<String> {
    let mut out = Vec::new();
    for c in PAREN_REF_RE.captures_iter(fs) {
        let r = c.get(1).map(|x| x.as_str()).unwrap_or("");
        if r.chars().any(|x| x.is_ascii_lowercase()) {
            out.push(r.to_string());
        }
    }
    let s = fs.trim();
    let slug_ok = {
        let mut chars = s.chars();
        let first = chars.next();
        first.is_some_and(|c| c.is_ascii_alphanumeric())
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
            && s.chars().any(|c| c.is_ascii_lowercase())
    };
    if slug_ok {
        out.push(s.to_string());
    } else if let Some(c) = FIRST_PATH_RE.captures(s) {
        out.push(c[2].to_string());
    }
    out
}

fn first_exists(root: &Path, reference: &str) -> bool {
    if let Some(c) = SUPPLEMENT_RE.captures(reference) {
        return root
            .join("html")
            .join(&c[1])
            .join("supplement.html")
            .is_file();
    }
    root.join("html").join(reference).is_dir()
}

fn term_dangling_first(root: &Path, rows: &[Row]) -> Vec<(String, String, usize)> {
    let mut bad = Vec::new();
    for row in rows {
        for reference in first_targets(&row.first) {
            if !first_exists(root, &reference) {
                bad.push((row.term.clone(), reference, row.line));
            }
        }
    }
    bad
}

pub fn run(root: &Path, registry: Option<&str>, registry2: Option<&str>) -> Envelope {
    let reg_path = match registry {
        Some(p) => root.join(p),
        None => root.join("zh").join("shu-yu-biao.md"),
    };
    let person_path = if registry.is_some() && registry2.is_none() {
        None
    } else {
        Some(match registry2 {
            Some(p) => root.join(p),
            None => root.join("zh").join("ren-ming-biao.md"),
        })
    };
    let mut tables: Vec<(&'static str, std::path::PathBuf, bool)> =
        vec![("登记册", reg_path, true)];
    if let Some(p) = person_path {
        tables.push(("人名表", p, false));
    }
    let mut report = Report {
        registry_rows: 0,
        person_rows: 0,
        parse_warnings: Vec::new(),
        hard: Vec::new(),
        warnings: Vec::new(),
        orig_missing: Vec::new(),
        dangling: Vec::new(),
        exit: 0,
    };
    for (label, path, warn_orig) in tables {
        let (rows, parse_warns) = parse_registry(&path);
        if warn_orig {
            report.registry_rows = rows.len();
        } else {
            report.person_rows = rows.len();
        }
        report
            .parse_warnings
            .extend(parse_warns.into_iter().map(|x| format!("{label} {x}")));
        let (errors, warns) = check_registry_self(&rows);
        report
            .hard
            .extend(errors.into_iter().map(|x| format!("{label} {x}")));
        report
            .warnings
            .extend(warns.into_iter().map(|x| format!("{label} {x}")));
        if warn_orig {
            for (term, line) in orig_missing(&rows) {
                report.warnings.push(format!(
                    "非英语术语缺原文（提醒）: {label} {term}（行 {line}）"
                ));
                report.orig_missing.push(OrigMissing {
                    table: label,
                    term,
                    line,
                });
            }
            let dangling = term_dangling_first(root, &rows);
            report.dangling = dangling
                .into_iter()
                .map(|(term, reference, line)| Dangling {
                    term,
                    reference,
                    line,
                })
                .collect();
        }
    }
    report.exit = if report.hard.is_empty() { 0 } else { 1 };
    let exit = if report.hard.is_empty() {
        EXIT_OK
    } else {
        EXIT_VIOLATION
    };
    let mut envelope = Envelope::new("check.terms", exit)
        .with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_TERMS",
            format!("{} 处登记册硬错误", report.hard.len()),
        )]);
    }
    envelope
}
