//! `checks/terms.rs` 子模块 part_2（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn paren_norm(s: &str) -> String {
    s.replace('（', "(").replace('）', ")")
}

pub(crate) fn has_foreign_char(text: &str) -> bool {
    text.chars()
        .any(|c| (c as u32) > 127 && (c.is_alphabetic() || canonical_combining_class(c) != 0))
}

pub(crate) fn key_variants(term: &str) -> HashSet<String> {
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

pub(crate) fn is_non_english(term: &str) -> bool {
    if has_foreign_char(term) {
        return true;
    }
    if ARABIC_NAME_RE.is_match(&casefold(term)) {
        return true;
    }
    key_variants(term).iter().any(|v| FOREIGN_WORDS.contains(v.as_str()))
}

pub(crate) fn orig_missing(rows: &[Row]) -> Vec<(String, usize)> {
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

pub(crate) fn first_targets(fs: &str) -> Vec<String> {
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

pub(crate) fn first_exists(root: &Path, reference: &str) -> bool {
    if let Some(c) = SUPPLEMENT_RE.captures(reference) {
        let pkg = root.join("html").join(&c[1]);
        // 任意 <slug>.<base> 锚点；legacy `supplement.html` 保留兼容。
        return pkg.join(format!("{}.html", &c[2])).is_file() || pkg.join("supplement.html").is_file();
    }
    root.join("html").join(reference).is_dir()
}

pub(crate) fn term_dangling_first(root: &Path, rows: &[Row]) -> Vec<(String, String, usize)> {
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

/// 裸 slug 形状：首字符字母数字，其余字母数字或 `_ . -`，且至少含一个小写字母
/// （全大写者是「SUMMARY」一类标注词，不是词条名）。
pub(crate) fn is_slug_text(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
        && s.chars().any(|c| c.is_ascii_lowercase())
}

/// 首现悬空条目：（人名，首现值，行号，归一 slug）。
pub(crate) type PersonDangling = Vec<(String, String, usize, String)>;

/// 人名表「首现」列：悬空与非规范形（`<letter>/<slug>` 可解但应归一裸 slug）。
pub(crate) fn person_dangling_first(root: &Path, rows: &[PersonRow]) -> (PersonDangling, PersonDangling) {
    let html = root.join("html");
    let mut bad = Vec::new();
    let mut informal = Vec::new();
    for row in rows {
        for part in row.first.split(['；', ';']) {
            let p = part.trim();
            if p.is_empty() {
                continue;
            }
            if let Some(c) = FIRST_PATH_RE.captures(p) {
                let slug = c[2].to_string();
                if html.join(&slug).is_dir() {
                    informal.push((row.term.clone(), p.to_string(), row.line, slug));
                } else {
                    bad.push((row.term.clone(), p.to_string(), row.line, slug));
                }
                continue;
            }
            if is_slug_text(p) && !html.join(p).is_dir() {
                bad.push((row.term.clone(), p.to_string(), row.line, String::new()));
            }
        }
    }
    (bad, informal)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum LedgerKind {
    PerLine,
    Triage,
    Decisions,
}

/// 同前缀多份台账取文件名最新（YYYY-MM-DD 后缀字典序即时间序）。
pub(crate) fn latest_ledger(root: &Path, dir: &str, prefix: &str, suffix: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(root.join(dir)).ok()?;
    let mut hits: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            name.starts_with(prefix) && name.ends_with(suffix)
        })
        .collect();
    hits.sort();
    hits.pop()
}

pub(crate) fn default_terminal_ledgers(root: &Path) -> Vec<(PathBuf, LedgerKind)> {
    let mut out = Vec::new();
    if let Some(p) = latest_ledger(root, TERM_PATHS.person_results_dir, "per-line-adjudication-", ".jsonl") {
        out.push((p, LedgerKind::PerLine));
    }
    if let Some(p) = latest_ledger(root, TERM_PATHS.person_results_dir, "gnd-triage-", ".tsv") {
        out.push((p, LedgerKind::Triage));
    }
    if let Some(p) = latest_ledger(root, TERM_PATHS.person_results_dir, "gnd-review-decisions-", ".tsv") {
        out.push((p, LedgerKind::Decisions));
    }
    out
}

/// 013 已判终态的缺项人名（per-line NOSOURCE／GND none／驳回或未判且无生卒）。
pub(crate) fn load_terminal_keys(ledgers: &[(PathBuf, LedgerKind)]) -> HashMap<String, &'static str> {
    let mut out = HashMap::new();
    for (path, kind) in ledgers {
        let Ok(text) = fs::read_to_string(path) else {
            continue;
        };
        let mut lines = text.lines();
        match kind {
            LedgerKind::PerLine => {
                for line in lines {
                    let line = line.trim();
                    if line.is_empty() {
                        continue;
                    }
                    let Ok(row) = serde_json::from_str::<Value>(line) else {
                        continue;
                    };
                    if row.get("v").and_then(Value::as_str) == Some("NOSOURCE") {
                        let key = row.get("key").and_then(Value::as_str).unwrap_or("").trim();
                        out.entry(casefold(key)).or_insert("per-line");
                    }
                }
            }
            LedgerKind::Triage => {
                lines.next();
                for line in lines {
                    let cells: Vec<&str> = line.split('\t').collect();
                    if cells.len() >= 2 && cells[1].trim() == "none" {
                        out.entry(casefold(cells[0].trim())).or_insert("triage");
                    }
                }
            }
            LedgerKind::Decisions => {
                lines.next();
                for line in lines {
                    let cells: Vec<&str> = line.split('\t').collect();
                    if cells.len() < 8 {
                        continue;
                    }
                    let verdict = cells[6].trim();
                    let born = cells.get(2).copied().unwrap_or("");
                    let rejected = matches!(verdict, "驳回" | "同名驳回");
                    let undecided_without_life = verdict == "未判" && !YEAR_DIGITS_RE.is_match(born);
                    if rejected || undecided_without_life {
                        out.entry(casefold(cells[0].trim())).or_insert("decisions");
                    }
                }
            }
        }
    }
    out
}

#[derive(Debug)]
pub(crate) struct Lack {
    pub(crate) term: String,
    pub(crate) line: usize,
    pub(crate) lack: String,
    pub(crate) terminal: bool,
    pub(crate) source: Option<String>,
}

pub(crate) fn person_lack(rows: &[PersonRow], keys: &HashMap<String, &'static str>) -> Vec<Lack> {
    let mut out = Vec::new();
    for row in rows {
        let mut lack = Vec::new();
        if row.nation.as_ref().is_none_or(|x| ORIG_BLANK.contains(&x.trim())) {
            lack.push("籍属");
        }
        if row.years.as_ref().is_none_or(|x| ORIG_BLANK.contains(&x.trim())) {
            lack.push("生卒/鼎盛年");
        }
        if lack.is_empty() {
            continue;
        }
        let pending = PERSON_PENDING_RE.is_match(&row.basis);
        let mut source: Option<String> = None;
        if PERSON_TERMINAL_RE.is_match(&row.basis) || (PERSON_TERMINAL_SOFT_RE.is_match(&row.basis) && !pending) {
            source = Some("basis".to_string());
        }
        if source.is_none() && !pending {
            source = keys.get(&casefold(row.term.trim())).map(|s| (*s).to_string());
        }
        out.push(Lack {
            term: row.term.clone(),
            line: row.line,
            lack: lack.join("、"),
            terminal: source.is_some(),
            source,
        });
    }
    out
}
