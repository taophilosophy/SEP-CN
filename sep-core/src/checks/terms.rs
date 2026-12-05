#![allow(clippy::collapsible_if, clippy::too_many_arguments)]
//! 术语登记册门禁（064 T091；`tools/check_terms.py` 门禁面移植）。
//!
//! 覆盖：两表解析与自洽（废弃链／重复／译法混 slug／缺日期／同键异译）、
//! 非英语术语缺原文提醒、术语首现悬空、审订引用配对与库名如实（ADR-0088）。
//! `--docs`／`--ledger` 人读生成侧仍由 Python 承担（见 `results/t091-terms-math.md`）。

use crate::axis;
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::json;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

const DEPRECATED_MARK: &str = "已废弃";

static SLUG_TAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"；\s*[a-z][a-z0-9]*(?:-[a-z0-9]+)*\s*$").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static ARABIC_NAME_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(?:ibn|bint|abu)\b|\bal-[a-z]").unwrap());
static PAREN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[（(]([^（）()]*)[）)]").unwrap());
static VARIANT_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[/／]").unwrap());
static MAIN_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[；;（(]").unwrap());
static FIRST_PATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([a-z])/([A-Za-z0-9][A-Za-z0-9_.-]*)$").unwrap());
static PAREN_REF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[（(]([A-Za-z0-9][A-Za-z0-9_.-]*)[）)]").unwrap());
static SUPPLEMENT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([a-z0-9][a-z0-9-]*)\.([A-Za-z0-9][A-Za-z0-9_.-]*)$").unwrap());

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
pub(crate) struct Row {
    pub(crate) term: String,
    pub(crate) orig: Option<String>,
    pub(crate) trans: String,
    pub(crate) first: String,
    pub(crate) basis: String,
    #[allow(dead_code)]
    pub(crate) date: String,
    pub(crate) line: usize,
}

/// 供术语覆盖核验等消费方读取登记册行（与门禁同一解析口径）。
pub(crate) fn registry_rows(path: &Path) -> Vec<Row> {
    parse_registry(path).0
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
                warns.push(format!("第 {lineno} 行 {n} 列（应为 8，已取前 8 列）：{term}"));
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
    let stripped: String = nfd.chars().filter(|c| canonical_combining_class(*c) == 0).collect();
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
        let live: Vec<&&Row> = items.iter().filter(|r| !r.trans.contains(DEPRECATED_MARK)).collect();
        let deprecated: Vec<&&Row> = items.iter().filter(|r| r.trans.contains(DEPRECATED_MARK)).collect();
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
                warns.push(format!("缺裁定日期（告警）：{}（第 {} 行）", row.term, row.line));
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
        let s = WS_RE.replace_all(s.trim(), " ").replace('’', "'").to_string();
        if s.is_empty() {
            return;
        }
        out.insert(casefold(&s));
        let bare: String = s.chars().filter(|c| !matches!(c, '\'' | '\u{02bc}' | '`')).collect();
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
    key_variants(term).iter().any(|v| FOREIGN_WORDS.contains(v.as_str()))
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
        let pkg = root.join("html").join(&c[1]);
        // 任意 <slug>.<base> 锚点；legacy `supplement.html` 保留兼容。
        return pkg.join(format!("{}.html", &c[2])).is_file() || pkg.join("supplement.html").is_file();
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

const PAIR_REPORT: &str = "specs/058-term-full-reextraction/results/term-pairing-warnings.txt";
const STD_PAIR_REPORT: &str = "specs/058-term-full-reextraction/results/std-pairing-warnings.txt";
const LIB_REPORT: &str = "specs/058-term-full-reextraction/results/citation-lib-warnings.txt";
const ORIG_REPORT: &str = "specs/008-terminology-campaign/results/orig-missing.txt";
const TERM_FIRST_REPORT: &str = "specs/058-term-full-reextraction/results/term-dangling-first.txt";

fn write_report(path: &Path, lines: &[String]) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, format!("{}\n", lines.join("\n")));
}

/// ADR-0088：审定／标准库引用配对与库名如实（告警级，索引缺失即跳过）。
fn audit_pairs(root: &Path, rows: &[Row], report: &mut Report) {
    let pair_path = root.join(crate::term_pairing::INDEX_PATH);
    let std_path = root.join(crate::term_pairing::STD_INDEX_PATH);
    if pair_path.is_file() {
        match crate::term_pairing::load_index(&pair_path) {
            Ok(index) => {
                let mut pair_bad: Vec<(String, String, &'static str, usize)> = Vec::new();
                for row in rows {
                    if crate::term_pairing::explicit_citation(&row.trans) {
                        continue;
                    }
                    let claim = crate::term_pairing::claim_text(&row.trans, &row.basis);
                    if !crate::term_pairing::needs_pairing(&claim) {
                        continue;
                    }
                    let v = crate::term_pairing::classify_row(&row.term, &row.trans, &row.basis, &index);
                    if v != "pair" {
                        pair_bad.push((row.term.clone(), row.trans.clone(), v, row.line));
                    }
                }
                for (term, trans, v, line) in pair_bad.iter().take(10) {
                    report
                        .warnings
                        .push(format!("审定引用无配对（告警）: {term}「{trans}」档 {v}（行 {line}）"));
                }
                if pair_bad.len() > 10 {
                    report
                        .warnings
                        .push(format!("…（其余 {} 条见清单）", pair_bad.len() - 10));
                }
                let mut lib_bad: Vec<(String, usize)> = Vec::new();
                for row in rows {
                    for msg in crate::term_pairing::audit_citation_libs(&index, &row.term, &row.basis) {
                        lib_bad.push((msg, row.line));
                    }
                }
                for (msg, line) in lib_bad.iter().take(10) {
                    report
                        .warnings
                        .push(format!("引证库名失实（告警）: {msg}（行 {line}）"));
                }
                if lib_bad.len() > 10 {
                    report
                        .warnings
                        .push(format!("…（其余 {} 条见清单）", lib_bad.len() - 10));
                }
                let mut pair_lines: Vec<String> = pair_bad
                    .iter()
                    .map(|(t, tr, v, n)| format!("{t}\t{tr}\t{v}\t{n}"))
                    .collect();
                pair_lines.push(format!("汇总\t{}\t审定引用无配对（ADR-0088）", pair_bad.len()));
                let mut lib_lines: Vec<String> = lib_bad.iter().map(|(m, n)| format!("{m}\t{n}")).collect();
                lib_lines.push(format!("汇总\t{}\t引证库名失实（ADR-0088 第 2 条）", lib_bad.len()));
                write_report(&root.join(PAIR_REPORT), &pair_lines);
                write_report(&root.join(LIB_REPORT), &lib_lines);
            }
            Err(err) => report.warnings.push(format!("审定引用配对索引读取失败（跳过）：{err}")),
        }
    }
    if std_path.is_file() {
        match crate::term_pairing::load_index(&std_path) {
            Ok(index) => {
                let mut std_bad: Vec<(String, String, &'static str, usize)> = Vec::new();
                for row in rows {
                    let claim = crate::term_pairing::claim_text(&row.trans, &row.basis);
                    if !crate::term_pairing::needs_std_pairing(&claim) {
                        continue;
                    }
                    let v = crate::term_pairing::classify_std_row(&row.term, &row.trans, &row.basis, &index);
                    if v != "pair" {
                        std_bad.push((row.term.clone(), row.trans.clone(), v, row.line));
                    }
                }
                for (term, trans, v, line) in std_bad.iter().take(10) {
                    report.warnings.push(format!(
                        "标准库引用无配对（告警）: {term}「{trans}」档 {v}（行 {line}）"
                    ));
                }
                if std_bad.len() > 10 {
                    report
                        .warnings
                        .push(format!("…（其余 {} 条见清单）", std_bad.len() - 10));
                }
                let mut std_lines: Vec<String> = std_bad
                    .iter()
                    .map(|(t, tr, v, n)| format!("{t}\t{tr}\t{v}\t{n}"))
                    .collect();
                std_lines.push(format!("汇总\t{}\t审定引用无配对（ADR-0088）", std_bad.len()));
                write_report(&root.join(STD_PAIR_REPORT), &std_lines);
            }
            Err(err) => report
                .warnings
                .push(format!("标准库引用配对索引读取失败（跳过）：{err}")),
        }
    }
}

/// 非英语术语缺原文与术语首现悬空清单（Python 人读模式同格式）。
fn write_reports(root: &Path, report: &Report) {
    let mut orig: Vec<String> = report
        .orig_missing
        .iter()
        .map(|e| format!("{}\t{}\t{}", e.table, e.term, e.line))
        .collect();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for e in &report.orig_missing {
        *counts.entry(e.table).or_insert(0) += 1;
    }
    let detail = counts
        .iter()
        .map(|(k, v)| format!("{k} {v}"))
        .collect::<Vec<_>>()
        .join(" + ");
    let suffix = if detail.is_empty() {
        String::new()
    } else {
        format!("（{detail}）")
    };
    orig.push(format!("汇总\t{}\t非英语术语缺原文{suffix}", report.orig_missing.len()));
    write_report(&root.join(ORIG_REPORT), &orig);
    let mut dangling: Vec<String> = report
        .dangling
        .iter()
        .map(|d| format!("{}\t{}\t{}", d.term, d.reference, d.line))
        .collect();
    dangling.push(format!(
        "汇总\t{}\t术语首现悬空（ADR-0009 目录命名／补编落 supplement.html）",
        report.dangling.len()
    ));
    write_report(&root.join(TERM_FIRST_REPORT), &dangling);
}

pub fn run(
    root: &Path,
    registry: Option<&str>,
    registry2: Option<&str>,
    docs: &[String],
    ledger: Option<&str>,
) -> Envelope {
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
    let mut tables: Vec<(&'static str, std::path::PathBuf, bool)> = vec![("登记册", reg_path, true)];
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
    let mut reg_rows: Vec<Row> = Vec::new();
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
        report.hard.extend(errors.into_iter().map(|x| format!("{label} {x}")));
        report
            .warnings
            .extend(warns.into_iter().map(|x| format!("{label} {x}")));
        if warn_orig {
            for (term, line) in orig_missing(&rows) {
                report
                    .warnings
                    .push(format!("非英语术语缺原文（提醒）: {label} {term}（行 {line}）"));
                report.orig_missing.push(OrigMissing {
                    table: label,
                    term,
                    line,
                });
            }
            let dangling = term_dangling_first(root, &rows);
            report.dangling = dangling
                .into_iter()
                .map(|(term, reference, line)| Dangling { term, reference, line })
                .collect();
            reg_rows = rows.clone();
        }
    }
    if !docs.is_empty() {
        // 定点档仍须保留登记册自洽硬错误（与 Python `check_terms.py --docs` 同判：
        // 硬错误退出 1，定点缺译法等只告警不拦）。
        let mut envelope = run_docs(root, &reg_rows, docs, ledger);
        if let Some(data) = envelope.data.as_object_mut() {
            data.insert("hard".into(), json!(report.hard.len()));
        }
        if !report.hard.is_empty() {
            envelope.exit_code = EXIT_VIOLATION;
            envelope = envelope.with_errors(vec![Diagnostic::error(
                "E_TERMS",
                format!("{} 处登记册硬错误", report.hard.len()),
            )]);
        }
        return envelope;
    }
    // ADR-0088 审定／标准库引用配对与库名如实（告警级；索引缺失即跳过）。
    audit_pairs(root, &reg_rows, &mut report);
    write_reports(root, &report);
    report.exit = if report.hard.is_empty() { 0 } else { 1 };
    let exit = if report.hard.is_empty() {
        EXIT_OK
    } else {
        EXIT_VIOLATION
    };
    let mut envelope = Envelope::new("check.terms", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_TERMS",
            format!("{} 处登记册硬错误", report.hard.len()),
        )]);
    }
    envelope
}

fn run_docs(root: &Path, rows: &[Row], docs: &[String], ledger: Option<&str>) -> Envelope {
    use crate::termbase::coverage::translations;
    let mut misses = 0usize;
    let mut ripples = 0usize;
    let mut warnings: Vec<Diagnostic> = Vec::new();
    let mut ledger_rows: Vec<serde_json::Value> = Vec::new();
    let mut body_cache: HashMap<std::path::PathBuf, String> = HashMap::new();
    for row in rows {
        let slugs: Vec<String> = row
            .first
            .split(|c| "（()）/,、".contains(c))
            .map(str::trim)
            .filter(|s| s.chars().count() > 1 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
            .map(str::to_string)
            .collect();
        if slugs.is_empty() {
            continue;
        }
        for d in docs {
            let matched = slugs
                .iter()
                .any(|s| d.ends_with(&format!("{s}.md")) || d.contains(&format!("/{s}/")));
            if !matched {
                continue;
            }
            let path = if Path::new(d).is_absolute() {
                std::path::PathBuf::from(d)
            } else {
                let p = root.join(d);
                if p.is_file() { p } else { root.join("zh").join(d) }
            };
            let body = body_cache
                .entry(path.clone())
                .or_insert_with(|| std::fs::read_to_string(&path).unwrap_or_default())
                .clone();
            let vs = translations(&row.trans);
            let head = row.trans.split('（').next().unwrap_or("").trim().to_string();
            let mut found: Vec<String> = vs
                .iter()
                .filter(|v| !v.is_empty() && body.contains(v.as_str()))
                .cloned()
                .collect();
            found.sort();
            if found.is_empty() {
                misses += 1;
                let mut variants: Vec<String> = vs.iter().cloned().collect();
                variants.sort();
                let msg = format!(
                    "正文缺登记译法（告警）: {} 的「{}」未见于 {}",
                    row.term,
                    variants.join("／"),
                    d
                );
                warnings.push(Diagnostic::warn("TERM_DOC_MISS", msg));
                ledger_rows.push(json!({
                    "doc": d,
                    "term": row.term,
                    "trans": row.trans,
                    "variants": variants,
                    "head": head,
                    "state": "missing",
                }));
            } else if row.trans.contains("亦作") && !head.is_empty() && vs.contains(&head) && !found.contains(&head) {
                ripples += 1;
                warnings.push(Diagnostic::warn(
                    "TERM_DOC_RIPPLE",
                    format!(
                        "正文主译待对齐（涟漪）: {} 于 {} 用「{}」，主译「{}」未落地",
                        row.term,
                        d,
                        found.join("／"),
                        head
                    ),
                ));
                ledger_rows.push(json!({
                    "doc": d,
                    "term": row.term,
                    "trans": row.trans,
                    "variants": found,
                    "head": head,
                    "state": "ripple",
                }));
            }
        }
    }
    let mut ledger_path = serde_json::Value::Null;
    if let Some(p) = ledger {
        let path = if Path::new(p).is_absolute() {
            std::path::PathBuf::from(p)
        } else {
            root.join(p)
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let body = json!({"docs": docs, "rows": ledger_rows});
        if std::fs::write(
            &path,
            format!("{}\n", serde_json::to_string_pretty(&body).unwrap_or_default()),
        )
        .is_ok()
        {
            ledger_path = json!(p);
        }
    }
    Envelope::new("check.terms.docs", EXIT_OK)
        .with_warnings(warnings)
        .with_data(json!({
            "docs": docs.len(),
            "misses": misses,
            "ripples": ripples,
            "note": "定点核销缺译法只告警；退出码由登记册自洽硬错误决定",
            "ledger": ledger_path,
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supplement_anchor_accepts_any_base() {
        let c = SUPPLEMENT_RE.captures("abduction.peirce").unwrap();
        assert_eq!(&c[1], "abduction");
        assert_eq!(&c[2], "peirce");
        let c = SUPPLEMENT_RE.captures("goedel.incompleteness-hilbert").unwrap();
        assert_eq!(&c[1], "goedel");
        assert_eq!(&c[2], "incompleteness-hilbert");
        assert!(SUPPLEMENT_RE.is_match("logic-preference.figdesc"));
        assert!(SUPPLEMENT_RE.is_match("legacy.supplement"));
        assert!(!SUPPLEMENT_RE.is_match("abduction"));
    }

    fn docs_fixture(tag: &str, table: &str, body: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("sep-terms-docs-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("zh/aa")).unwrap();
        std::fs::write(root.join("zh/shu-yu-biao.md"), table).unwrap();
        std::fs::write(root.join("zh/aa/aa.md"), body).unwrap();
        root
    }

    #[test]
    fn docs_mode_keeps_registry_hard_errors() {
        // 同键同译法重复 = 硬错误；定点档不得因只看单文件而放行。
        let table = "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n\
                     |---|---|---|---|---|---|\n\
                     | 甲 | alpha | 甲 | aa/aa.md | 审定 | 2026-01-01 |\n\
                     | 甲 | alpha | 甲 | aa/aa.md | 审定 | 2026-01-01 |\n";
        let root = docs_fixture("hard", table, "# A\n\n甲\n");
        let env = run(&root, None, None, &["zh/aa/aa.md".to_string()], None);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.errors);
        assert_eq!(env.data["docs"], 1);
        assert!(env.data["hard"].as_u64().unwrap_or(0) >= 1);
        fs_cleanup(&root);
    }

    #[test]
    fn docs_mode_warns_without_failing() {
        // 无硬错误：定点译法未落地只记 misses，退出码 0（与 Python `--docs` 同判）。
        let table = "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n\
                     |---|---|---|---|---|---|\n\
                     | 乙 | beta | 乙 | aa/aa.md | 审定 | 2026-01-01 |\n";
        let root = docs_fixture("warn", table, "# A\n\nalpha\n");
        let env = run(&root, None, None, &["zh/aa/aa.md".to_string()], None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["docs"], 1);
        assert_eq!(env.data["misses"], 1);
        fs_cleanup(&root);
    }

    fn fs_cleanup(root: &std::path::Path) {
        let _ = std::fs::remove_dir_all(root);
    }

    // 073-A3.1：对齐 `test_check_terms.py` 的登记册自洽规则（函数级）。

    fn row(term: &str, orig: &str, trans: &str, date: &str, line: usize) -> Row {
        Row {
            term: term.to_string(),
            orig: Some(orig.to_string()),
            trans: trans.to_string(),
            first: "a/alpha.md".to_string(),
            basis: "审定".to_string(),
            date: date.to_string(),
            line,
        }
    }

    #[test]
    fn deprecated_chain_broken_is_hard() {
        let rows = vec![row("甲", "alpha", "甲（已废弃）", "2026-01-01", 3)];
        let (errors, _) = check_registry_self(&rows);
        assert!(errors.iter().any(|e| e.contains("废弃链断裂")), "{errors:?}");
    }

    #[test]
    fn missing_date_is_warning_not_hard() {
        let rows = vec![row("乙", "beta", "乙", "", 3)];
        let (errors, warns) = check_registry_self(&rows);
        assert!(errors.is_empty(), "{errors:?}");
        assert!(warns.iter().any(|w| w.contains("缺裁定日期")), "{warns:?}");
    }

    #[test]
    fn slug_in_translation_column_is_hard() {
        let rows = vec![row("丙", "gamma", "丙；gamma", "2026-01-01", 3)];
        let (errors, _) = check_registry_self(&rows);
        assert!(errors.iter().any(|e| e.contains("slug")), "{errors:?}");
    }

    #[test]
    fn duplicate_rows_are_hard() {
        let rows = vec![
            row("丁", "delta", "丁", "2026-01-01", 3),
            row("丁", "delta", "丁", "2026-01-01", 4),
        ];
        let (errors, _) = check_registry_self(&rows);
        assert!(errors.iter().any(|e| e.contains("重复行")), "{errors:?}");
    }
}
