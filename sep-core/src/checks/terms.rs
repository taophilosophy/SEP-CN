//! 术语登记册门禁与生成侧（064 T091；`tools/check_terms.py` 全量移植）。
//!
//! 覆盖：两表解析与自洽（废弃链／重复／译法混 slug／缺日期／同键异译）、
//! 非英语术语缺原文提醒、术语与人名首现悬空、人名缺籍属／生卒与 013 终态台账、
//! 审订引用配对与库名如实（ADR-0088）、`--docs` 定点核销、判读台账写入与闭合校验。

use crate::axis;
use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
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
static PERSON_TERMINAL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"终态|NOSOURCE").unwrap());
static PERSON_TERMINAL_SOFT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"不适用|无考|不传|未见|不详|留空|留白|无来源|无权威").unwrap());
static PERSON_PENDING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"待考|待补|待查|待核|待定").unwrap());
static YEAR_DIGITS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d{3,4}").unwrap());

// 表头词表：三份登记册（术语表／人名表／概念层）与夹具的全部列名。
//
// 2026-12-29 起本表只用于 [`is_header_row`] 的**整行**判定——单凭首格命中不再构成
// 表头（原判据会丢弃键恰为表头词的合法登记行，如 `term`／词项）。因此本表可随
// 各登记册新增列名安全扩充：整行须**全部**落在本表才判为表头，单格命中无副作用。
const HEADER_WORDS: [&str; 28] = [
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
    // 人名表八列（`zh/ren-ming-biao.md` 与 `tools/tests/fixtures/check_terms/persons_orig.md`）
    "别名",
    "籍属",
    "生卒",
    "生卒/鼎盛年",
    // 概念层（`baseline/term-concepts.md`）
    "定义",
    "学科域",
    "概念关系",
    // 术语表旧格式与补充列名
    "原文形态（补）",
    "译名",
    "来源",
    "首现（slug 或书目）",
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
    pub(crate) date: String,
    pub(crate) line: usize,
}

/// 供术语覆盖核验等消费方读取登记册行（与门禁同一解析口径）；
/// 读取失败按既有消费方契约返回空表（门禁路径见 [`parse_registry`] 的显式错误）。
pub(crate) fn registry_rows(path: &Path) -> Vec<Row> {
    parse_registry(path).map(|(rows, _)| rows).unwrap_or_default()
}

/// 人名表一行（籍属／生卒两列只在八列格式存在；旧格式为 None）。
#[derive(Debug, Clone)]
struct PersonRow {
    term: String,
    nation: Option<String>,
    years: Option<String>,
    first: String,
    basis: String,
    line: usize,
}

/// 人名表八列解析（`register_lib.parse_registry2_full` 同口径；告警由 `parse_registry` 出）。
fn parse_person(path: &Path) -> Result<Vec<PersonRow>, String> {
    let text = axis::read_doc(path).ok_or_else(|| format!("读取失败：{}", path.display()))?;
    let mut rows = Vec::new();
    let mut in_fence = false;
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        // 围栏代码块内是“登记格式说明”的示例行，不是登记行（与 parse_registry 同口径）。
        if in_fence || !line.starts_with('|') {
            continue;
        }
        let cells = split_row(line);
        if !is_data_row(&cells) {
            continue;
        }
        let lineno = idx + 1;
        let n = cells.len();
        let (term, nation, years, first, basis) = if n >= 8 {
            (
                cells[0].clone(),
                Some(cells[3].clone()),
                Some(cells[4].clone()),
                cells[5].clone(),
                cells[6].clone(),
            )
        } else if n == 6 {
            (cells[0].clone(), None, None, cells[3].clone(), cells[4].clone())
        } else if n >= 5 {
            (cells[0].clone(), None, None, cells[2].clone(), cells[3].clone())
        } else if n == 4 {
            (cells[0].clone(), None, None, cells[2].clone(), String::new())
        } else {
            (
                cells[0].clone(),
                None,
                None,
                cells.get(2).cloned().unwrap_or_default(),
                String::new(),
            )
        };
        rows.push(PersonRow {
            term,
            nation,
            years,
            first,
            basis,
            line: lineno,
        });
    }
    Ok(rows)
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
    // 首格是分隔格（---- 等）→ 不是登记行
    if cells[0].chars().all(|c| ":-— ".contains(c)) {
        return false;
    }
    // 表头判定改按「整行」（2026-12-29）：原判据只查首格是否 HEADER_WORDS，
    // 使登记键恰为表头词（如 `term`／词项）的合法行被静默丢弃（registry_rows
    // 比 TBX 少 1）。表头行的特征是**第 2 格起每格都是表头词／空／占位 `—`／
    // 分隔格**；真登记行的第 2 格通常是原文或占位 `—`、第 3 格是中文译名，
    // 不会整行落在表头词集合里，故可安全区分。
    !is_header_row(cells)
}

/// 表头行判定：首格为表头词，且第 2 格起每格都是表头词／空／占位／分隔格。
///
/// 与 [`is_data_row`] 配套；单独抽出便于单测直接断言两种行型的区分。
fn is_header_row(cells: &[String]) -> bool {
    if cells.len() < 2 {
        return false;
    }
    if !HEADER_WORDS.iter().any(|w| casefold(w) == casefold(&cells[0])) {
        return false;
    }
    cells[1..].iter().all(|c| {
        let t = c.trim();
        if t.is_empty() || t == "—" {
            return true;
        }
        if t.chars().all(|ch| ":- ".contains(ch)) {
            return true;
        }
        HEADER_WORDS.iter().any(|w| {
            let wf = casefold(w);
            let tf = casefold(t);
            tf == wf || tf.starts_with(&format!("{wf}（")) || tf.starts_with(&format!("{wf}("))
        })
    })
}

fn parse_registry(path: &Path) -> Result<(Vec<Row>, Vec<String>), String> {
    let text = axis::read_doc(path).ok_or_else(|| format!("读取失败：{}", path.display()))?;
    let mut rows = Vec::new();
    let mut warns = Vec::new();
    let mut in_fence = false;
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        // 登记册末尾“登记格式说明”以代码围栏承载示例行；示例不是登记行
        // （与 `termbase/relations.rs::parse_table` 同口径，2026-12-29 修正）。
        if in_fence || !line.starts_with('|') {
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
    Ok((rows, warns))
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

/// 裸 slug 形状：首字符字母数字，其余字母数字或 `_ . -`，且至少含一个小写字母
/// （全大写者是「SUMMARY」一类标注词，不是词条名）。
fn is_slug_text(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
        && s.chars().any(|c| c.is_ascii_lowercase())
}

/// 首现悬空条目：（人名，首现值，行号，归一 slug）。
type PersonDangling = Vec<(String, String, usize, String)>;

/// 人名表「首现」列：悬空与非规范形（`<letter>/<slug>` 可解但应归一裸 slug）。
fn person_dangling_first(root: &Path, rows: &[PersonRow]) -> (PersonDangling, PersonDangling) {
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
enum LedgerKind {
    PerLine,
    Triage,
    Decisions,
}

/// 同前缀多份台账取文件名最新（YYYY-MM-DD 后缀字典序即时间序）。
fn latest_ledger(root: &Path, dir: &str, prefix: &str, suffix: &str) -> Option<PathBuf> {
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

fn default_terminal_ledgers(root: &Path) -> Vec<(PathBuf, LedgerKind)> {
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
fn load_terminal_keys(ledgers: &[(PathBuf, LedgerKind)]) -> HashMap<String, &'static str> {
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
struct Lack {
    term: String,
    line: usize,
    lack: String,
    terminal: bool,
    source: Option<String>,
}

fn person_lack(rows: &[PersonRow], keys: &HashMap<String, &'static str>) -> Vec<Lack> {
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

#[cfg(test)]
fn person_stats(lacks: &[Lack]) -> (usize, BTreeMap<String, usize>) {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0;
    for lack in lacks.iter().filter(|l| l.terminal) {
        total += 1;
        let key = lack.source.clone().unwrap_or_default();
        *counts.entry(key).or_insert(0) += 1;
    }
    (total, counts)
}

/// 写人名三清单：缺项报告、终态索引、首现悬空；返回（缺项数，终态数）。
fn write_person_reports(
    root: &Path,
    rows: &[PersonRow],
    keys: &HashMap<String, &'static str>,
) -> Result<(usize, usize), String> {
    let lacks = person_lack(rows, keys);
    let missing: Vec<&Lack> = lacks.iter().filter(|l| !l.terminal).collect();
    let terminal = lacks.len() - missing.len();
    let mut lines: Vec<String> = missing
        .iter()
        .map(|l| format!("{}\t{}\t{}", l.term, l.line, l.lack))
        .collect();
    lines.push(format!(
        "汇总\t{}\t人名缺籍属/生卒（已判终态 {} 条未计入）",
        missing.len(),
        terminal
    ));
    write_report(&root.join(TERM_PATHS.person_report), &lines)?;
    let index: Vec<String> = lacks
        .iter()
        .filter(|l| l.terminal)
        .map(|l| {
            format!(
                "{}\t{}\t{}\t{}",
                l.term,
                l.line,
                l.lack,
                l.source.clone().unwrap_or_default()
            )
        })
        .collect();
    let body = if index.is_empty() {
        String::new()
    } else {
        format!("{}\n", index.join("\n"))
    };
    atomic_write(&root.join(TERM_PATHS.person_terminal_index), &body)?;
    let (dangling, informal) = person_dangling_first(root, rows);
    let mut first: Vec<String> = dangling
        .iter()
        .map(|(t, v, n, canon)| format!("{t}\t{v}\t{n}\t{canon}"))
        .collect();
    first.push(format!("汇总\t{}\t人名首现悬空（ADR-0009 目录命名）", dangling.len()));
    first.extend(
        informal
            .iter()
            .map(|(t, v, n, canon)| format!("{t}\t{v}\t{n}\t应为 {canon}")),
    );
    first.push(format!(
        "汇总\t{}\t人名首现非规范形（<letter>/<slug>，宜归一裸 slug）",
        informal.len()
    ));
    write_report(&root.join(TERM_PATHS.person_first_report), &first)?;
    Ok((missing.len(), terminal))
}

/// 术语报告与台账落盘位置的单一配置源（路径随任务目录迁移时只改此表）。
#[derive(Debug, Clone, Copy)]
struct TermPaths {
    pair_report: &'static str,
    std_pair_report: &'static str,
    lib_report: &'static str,
    orig_report: &'static str,
    term_first_report: &'static str,
    person_report: &'static str,
    person_first_report: &'static str,
    person_terminal_index: &'static str,
    person_results_dir: &'static str,
}

const TERM_PATHS: TermPaths = TermPaths {
    pair_report: "specs/058-term-full-reextraction/results/term-pairing-warnings.txt",
    std_pair_report: "specs/058-term-full-reextraction/results/std-pairing-warnings.txt",
    lib_report: "specs/058-term-full-reextraction/results/citation-lib-warnings.txt",
    orig_report: "specs/008-terminology-campaign/results/orig-missing.txt",
    term_first_report: "specs/058-term-full-reextraction/results/term-dangling-first.txt",
    person_report: "specs/013-person-attribution/results/person-missing.txt",
    person_first_report: "specs/013-person-attribution/results/person-dangling-first.txt",
    person_terminal_index: "specs/013-person-attribution/results/person-terminal-2026-11-26.tsv",
    person_results_dir: "specs/013-person-attribution/results",
};

const LEDGER_SCHEMA: &str = "sep-cn-term-ledger/1";
const D_CLASSES: [&str; 6] = ["D1", "D2", "D3", "D4", "D5", "n/a"];
const LEDGER_EXITS: [&str; 3] = ["fix", "register", "exempt"];

/// 原子写报告（并发回补时目标句柄瞬时占用会失败，重试 60 次）；失败返回错误由调用方报出。
fn atomic_write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("建 {} 失败：{e}", parent.display()))?;
    }
    let tmp = PathBuf::from(format!("{}.{}.tmp", path.display(), std::process::id()));
    if let Err(e) = fs::write(&tmp, text) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("写 {} 失败：{e}", tmp.display()));
    }
    let mut last_err = None;
    for _ in 0..60 {
        match fs::rename(&tmp, path) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    }
    let _ = fs::remove_file(&tmp);
    Err(format!(
        "替换 {} 失败（已重试 60 次）：{}",
        path.display(),
        last_err.map(|e| e.to_string()).unwrap_or_default()
    ))
}

fn write_report(path: &Path, lines: &[String]) -> Result<(), String> {
    atomic_write(path, &format!("{}\n", lines.join("\n")))
}

/// ADR-0088：审定／标准库引用配对与库名如实（告警级，索引缺失即跳过）。
/// 返回（配对清单，库名清单，标准库清单），写盘由调用方按注入／回放状态决定。
fn audit_pairs(
    rows: &[Row],
    report: &mut Report,
    pair_path: &Path,
    std_path: &Path,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut pair_lines: Vec<String> = Vec::new();
    let mut lib_lines: Vec<String> = Vec::new();
    let mut std_lines: Vec<String> = Vec::new();
    if pair_path.is_file() {
        match crate::term_pairing::load_index(pair_path) {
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
                pair_lines = pair_bad
                    .iter()
                    .map(|(t, tr, v, n)| format!("{t}\t{tr}\t{v}\t{n}"))
                    .collect();
                pair_lines.push(format!("汇总\t{}\t审定引用无配对（ADR-0088）", pair_bad.len()));
                lib_lines = lib_bad.iter().map(|(m, n)| format!("{m}\t{n}")).collect();
                lib_lines.push(format!("汇总\t{}\t引证库名失实（ADR-0088 第 2 条）", lib_bad.len()));
            }
            Err(err) => report.warnings.push(format!("审定引用配对索引读取失败（跳过）：{err}")),
        }
    }
    if std_path.is_file() {
        match crate::term_pairing::load_index(std_path) {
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
                std_lines = std_bad
                    .iter()
                    .map(|(t, tr, v, n)| format!("{t}\t{tr}\t{v}\t{n}"))
                    .collect();
                std_lines.push(format!("汇总\t{}\t审定引用无配对（ADR-0088）", std_bad.len()));
            }
            Err(err) => report
                .warnings
                .push(format!("标准库引用配对索引读取失败（跳过）：{err}")),
        }
    }
    (pair_lines, lib_lines, std_lines)
}

fn write_pair_reports(
    root: &Path,
    pair: &[String],
    lib: &[String],
    std: &[String],
    pair_index: bool,
    std_index: bool,
) -> Result<(), String> {
    if pair_index || pair.len() > 1 {
        write_report(&root.join(TERM_PATHS.pair_report), pair)?;
        write_report(&root.join(TERM_PATHS.lib_report), lib)?;
    }
    if std_index || std.len() > 1 {
        write_report(&root.join(TERM_PATHS.std_pair_report), std)?;
    }
    Ok(())
}

/// 非英语术语缺原文与术语首现悬空清单（Python 人读模式同格式）。
fn write_reports(root: &Path, report: &Report) -> Result<(), String> {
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
    write_report(&root.join(TERM_PATHS.orig_report), &orig)?;
    let mut dangling: Vec<String> = report
        .dangling
        .iter()
        .map(|d| format!("{}\t{}\t{}", d.term, d.reference, d.line))
        .collect();
    dangling.push(format!(
        "汇总\t{}\t术语首现悬空（ADR-0009 目录命名／补编落 supplement.html）",
        report.dangling.len()
    ));
    write_report(&root.join(TERM_PATHS.term_first_report), &dangling)?;
    Ok(())
}

/// 显式请求写入那 8 个已入库术语报告的环境变量。
const WRITE_REPORTS_ENV: &str = "SEP_TERMS_WRITE_REPORTS";

fn write_reports_flag_value(value: Option<&str>) -> bool {
    value.is_some_and(|v| v.trim() == "1")
}

/// 默认只读：`sep check terms` 与 `sep check --all` 不得覆写/重生成 specs 下已跟踪的
/// 8 个入库报告文件（历史门禁每次跑都会重写这 8 件，污染工作区并触发 diff 噪音）。
/// 仅当 `SEP_TERMS_WRITE_REPORTS=1` 时显式写报告。
///
/// 后续接线建议（`cli/check.rs` 当前为 WIP，本提交不动它）：为 `sep check terms` 增加
/// 显式 `--write` 旗标，由 `cli/check.rs` 在设置该环境变量（或以后给 `Options` 增字段——
/// 但必须先与 WIP `cli/check.rs` 字面量构造点同步改，否则编译失败）时打开写报告路径。
pub(crate) fn reports_write_enabled() -> bool {
    write_reports_flag_value(std::env::var(WRITE_REPORTS_ENV).ok().as_deref())
}

/// 写齐全部术语清单；任一件落盘失败即返回错误（调用方转 EXIT_DATA_ERROR 并输出诊断）。
#[allow(clippy::too_many_arguments)]
fn write_all_reports(
    root: &Path,
    report: &Report,
    pair: &[String],
    lib: &[String],
    std: &[String],
    pair_index: bool,
    std_index: bool,
    person_rows: Option<&[PersonRow]>,
) -> Result<(), String> {
    write_reports(root, report)?;
    write_pair_reports(root, pair, lib, std, pair_index, std_index)?;
    if let Some(rows) = person_rows {
        let keys = load_terminal_keys(&default_terminal_ledgers(root));
        write_person_reports(root, rows, &keys)?;
    }
    Ok(())
}

/// 命令行选项（`registry` 注入即密闭模式：不写清单、不读默认索引之外的人名报表）。
pub struct Options<'a> {
    pub registry: Option<&'a str>,
    pub registry2: Option<&'a str>,
    pub docs: &'a [String],
    pub ledger: Option<&'a str>,
    pub pair_index: Option<&'a str>,
    pub std_index: Option<&'a str>,
}

pub fn run(
    root: &Path,
    registry: Option<&str>,
    registry2: Option<&str>,
    docs: &[String],
    ledger: Option<&str>,
) -> Envelope {
    run_opts(
        root,
        &Options {
            registry,
            registry2,
            docs,
            ledger,
            pair_index: None,
            std_index: None,
        },
    )
}

pub fn run_opts(root: &Path, opts: &Options) -> Envelope {
    if opts.ledger.is_some() && opts.docs.is_empty() {
        return Envelope::new("check.terms", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_USAGE",
            "--ledger 仅在 --docs 模式可用（先给台账路径，再给 --docs <词条>…）",
        )]);
    }
    let injected = opts.registry.is_some();
    let reg_path = match opts.registry {
        Some(p) => root.join(p),
        None => root.join("zh").join("shu-yu-biao.md"),
    };
    let person_path = if injected && opts.registry2.is_none() {
        None
    } else {
        Some(match opts.registry2 {
            Some(p) => root.join(p),
            None => root.join("zh").join("ren-ming-biao.md"),
        })
    };
    let mut tables: Vec<(&'static str, PathBuf, bool)> = vec![("登记册", reg_path, true)];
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
    let mut person_rows: Vec<PersonRow> = Vec::new();
    let mut person_loaded = false;
    for (label, path, warn_orig) in tables {
        let (rows, parse_warns) = match parse_registry(&path) {
            Ok(parsed) => parsed,
            Err(err) => {
                return Envelope::new("check.terms", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                    "E_INPUT_MISSING",
                    format!("{label}缺失或不可读：{err}"),
                )]);
            }
        };
        if warn_orig {
            report.registry_rows = rows.len();
        } else {
            report.person_rows = rows.len();
            person_loaded = true;
            person_rows = match parse_person(&path) {
                Ok(parsed) => parsed,
                Err(err) => {
                    return Envelope::new("check.terms", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                        "E_INPUT_MISSING",
                        format!("{label}缺失或不可读：{err}"),
                    )]);
                }
            };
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
    if !opts.docs.is_empty() {
        // 定点档仍须保留登记册自洽硬错误：硬错误退出 1，定点缺译法等只告警不拦。
        let mut envelope = run_docs(root, &reg_rows, opts.docs, opts.ledger);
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
    let pair_path = match opts.pair_index {
        Some(p) => root.join(p),
        None => root.join(crate::term_pairing::INDEX_PATH),
    };
    let std_path = match opts.std_index {
        Some(p) => root.join(p),
        None => root.join(crate::term_pairing::STD_INDEX_PATH),
    };
    let (pair_lines, lib_lines, std_lines) = audit_pairs(&reg_rows, &mut report, &pair_path, &std_path);
    // 注入模式与 golden 回放不写清单（Python `injected` 同判；回放只验 stdout 视图）；
    // 默认只读：仅 `SEP_TERMS_WRITE_REPORTS=1` 显式开启时才写这 8 个入库报告。
    if !injected && !crate::golden::replaying() && reports_write_enabled() {
        let person = person_loaded.then_some(person_rows.as_slice());
        if let Err(err) = write_all_reports(
            root,
            &report,
            &pair_lines,
            &lib_lines,
            &std_lines,
            pair_path.is_file(),
            std_path.is_file(),
            person,
        ) {
            return Envelope::new("check.terms", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_TERMS_WRITE",
                format!("写术语报告失败：{err}"),
            )]);
        }
    }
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
            .filter(|s| {
                s.chars().count() > 1
                    && s.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            })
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
                ledger_rows.push(ledger_row(d, &row.term, &row.trans, &variants, &head, "missing"));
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
                ledger_rows.push(ledger_row(d, &row.term, &row.trans, &found, &head, "ripple"));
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
        let body = json!({
            "schema": LEDGER_SCHEMA,
            "at": crate::checks::en_source::utc_now_iso(),
            "docs": docs,
            "rows": ledger_rows,
        });
        let text = match serde_json::to_string_pretty(&body) {
            Ok(t) => format!("{t}\n"),
            Err(e) => {
                return Envelope::new("check.terms.docs", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                    "E_TERMS_LEDGER",
                    format!("台账序列化失败：{e}"),
                )]);
            }
        };
        if let Err(e) = atomic_write(&path, &text) {
            return Envelope::new("check.terms.docs", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_TERMS_LEDGER", format!("写台账失败：{e}"))]);
        }
        ledger_path = json!(p);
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

/// 台账行骨架：事实字段填好，判读字段留空（specs/031 FR-1）。
fn ledger_row(doc: &str, term: &str, trans: &str, variants: &[String], head: &str, status: &str) -> Value {
    let mut variants = variants.to_vec();
    variants.sort();
    json!({
        "doc": doc,
        "term": term,
        "translation": trans,
        "variants": variants,
        "head": head,
        "status": status,
        "d_class": "",
        "exit": "",
        "evidence": "",
        "source": "",
        "reviewer": "",
    })
}

/// 台账闭合校验（specs/031 FR-2）：D 类／三出口／处置依据／查证凭证／复核人。
pub fn check_ledger(root: &Path, path: &str) -> Envelope {
    let target = if Path::new(path).is_absolute() {
        PathBuf::from(path)
    } else {
        root.join(path)
    };
    let text = match fs::read_to_string(&target) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("check.terms.ledger", EXIT_VIOLATION).with_errors(vec![Diagnostic::error(
                "E_LEDGER_UNREADABLE",
                format!("台账不可读: {path}（{e}）"),
            )]);
        }
    };
    let data: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.terms.ledger", EXIT_VIOLATION).with_errors(vec![Diagnostic::error(
                "E_LEDGER_UNREADABLE",
                format!("台账不可读: {path}（{e}）"),
            )]);
        }
    };
    let mut errs: Vec<String> = Vec::new();
    if data.get("schema").and_then(Value::as_str) != Some(LEDGER_SCHEMA) {
        errs.push(format!("schema 应为 {LEDGER_SCHEMA}"));
    }
    let rows = data.get("rows").and_then(Value::as_array).cloned().unwrap_or_default();
    if data.get("rows").and_then(Value::as_array).is_none() {
        errs.push("rows 缺失或不是列表".to_string());
    }
    let cell =
        |row: &Value, key: &str| -> String { row.get(key).and_then(Value::as_str).unwrap_or("").trim().to_string() };
    for (idx, row) in rows.iter().enumerate() {
        if !row.is_object() {
            errs.push(format!("第 {} 行不是对象", idx + 1));
            continue;
        }
        let term = cell(row, "term");
        let doc = cell(row, "doc");
        let d_class = cell(row, "d_class");
        let exit_ = cell(row, "exit");
        let evidence = cell(row, "evidence");
        let source = cell(row, "source");
        let reviewer = cell(row, "reviewer");
        let tag = format!(
            "第 {} 行（{} → {}）",
            idx + 1,
            if term.is_empty() { "?" } else { &term },
            if doc.is_empty() { "?" } else { &doc }
        );
        if term.is_empty() || doc.is_empty() {
            errs.push(format!("{tag} 缺 term/doc"));
        }
        if !D_CLASSES.contains(&d_class.as_str()) {
            errs.push(format!(
                "{tag} d_class 须为 {} 之一（现为 {d_class:?}）",
                D_CLASSES.join("/")
            ));
        }
        if !LEDGER_EXITS.contains(&exit_.as_str()) {
            errs.push(format!(
                "{tag} exit 须为 {} 之一（现为 {exit_:?}）",
                LEDGER_EXITS.join("/")
            ));
        }
        if evidence.is_empty() {
            errs.push(format!("{tag} 缺 evidence（处置依据）"));
        }
        if matches!(d_class.as_str(), "D3" | "D4" | "D5") && source.is_empty() {
            errs.push(format!("{tag} D3–D5 须填 source（来源+条目/URL+日期）"));
        }
        if exit_ == "exempt" && reviewer.is_empty() {
            errs.push(format!("{tag} 豁免须填 reviewer（复核人）"));
        }
    }
    let mut envelope = Envelope::new(
        "check.terms.ledger",
        if errs.is_empty() { EXIT_OK } else { EXIT_VIOLATION },
    )
    .with_data(json!({"rows": rows.len(), "violations": errs.len()}));
    if !errs.is_empty() {
        envelope = envelope.with_errors(
            errs.into_iter()
                .map(|e| Diagnostic::error("E_LEDGER", format!("台账违例: {e}")))
                .collect(),
        );
    }
    envelope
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
        std::fs::write(
            root.join("zh/ren-ming-biao.md"),
            "| 人名 | 原文 | 通行中文 | 首现 | 依据 | 日期 |\n",
        )
        .unwrap();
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

    #[test]
    fn missing_registry_is_input_missing_not_green() {
        let root = temp_root("missing-registry");
        put(
            &root.join("zh/ren-ming-biao.md"),
            "| 人名 | 原文 | 通行中文 | 首现 | 依据 | 日期 |\n",
        );
        let env = run(&root, None, None, &[], None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(
            env.errors.iter().any(|e| e.code == "E_INPUT_MISSING"),
            "{:?}",
            env.errors
        );
        assert!(error_text(&env).contains("登记册"), "{}", error_text(&env));
        assert!(!root.join("specs").exists(), "缺登记册不得继续写报告");
        fs_cleanup(&root);
    }

    #[test]
    fn missing_person_table_is_input_missing_not_green() {
        let root = temp_root("missing-person");
        put(
            &root.join("zh/shu-yu-biao.md"),
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n",
        );
        let env = run(&root, None, None, &[], None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(
            env.errors.iter().any(|e| e.code == "E_INPUT_MISSING"),
            "{:?}",
            env.errors
        );
        assert!(error_text(&env).contains("人名表"), "{}", error_text(&env));
        assert!(!root.join("specs").exists(), "缺人名表不得继续写报告");
        fs_cleanup(&root);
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

    // 073-A3.1：对齐 `test_check_terms.py` 与 `test_check_terms_person_terminal.py`。

    const FIX: &str = "tools/tests/fixtures/check_terms";

    fn repo_root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap_or(std::path::Path::new("."))
            .to_path_buf()
    }

    fn fix(name: &str) -> String {
        format!("{FIX}/{name}")
    }

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("sep-terms-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    fn put(path: &Path, text: &str) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, text).unwrap();
    }

    fn list(data: &Value, key: &str) -> Vec<String> {
        data[key]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default()
    }

    fn joined(data: &Value, key: &str) -> String {
        list(data, key).join("\n")
    }

    fn error_text(env: &Envelope) -> String {
        env.errors
            .iter()
            .map(|d| d.message.clone())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn fixture_gate_hard_and_warnings() {
        let repo = repo_root();
        let env = run(&repo, Some(&fix("registry.md")), None, &[], None);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let hard = joined(&env.data, "hard");
        assert!(hard.contains("废弃链断裂：brokenchain"), "{hard}");
        assert!(hard.contains("重复行：dupterms|重复译法"), "{hard}");
        let warnings = joined(&env.data, "warnings");
        assert!(warnings.contains("缺裁定日期（告警）：nodate"), "{warnings}");
        assert!(joined(&env.data, "parse_warnings").contains("缺依据列（告警）：abductive reasoning"));
        assert!(!warnings.contains("词汇表"));
        assert_eq!(env.data["person_rows"], 0, "注入单表模式应跳过人名表");
    }

    #[test]
    fn five_column_registry_parsing() {
        let repo = repo_root();
        let env = run(&repo, Some(&fix("registry5.md")), None, &[], None);
        let w = format!(
            "{}\n{}",
            joined(&env.data, "parse_warnings"),
            joined(&env.data, "warnings")
        );
        assert!(!w.contains("缺裁定日期（告警）：dialetheism"), "{w}");
        assert!(!w.contains("缺依据列（告警）：dialetheism"), "{w}");
        assert!(w.contains("缺依据列（告警）：oldcol"), "{w}");
        assert!(!w.contains("缺裁定日期（告警）：oldcol"), "{w}");
        assert!(w.contains("仅 3 列"), "{w}");
    }

    #[test]
    fn register_lib_parse_cases_match_python() {
        // 073-A3.1：对齐 test_register_lib.py 的 TestParse／TestConsumerAliases 解析组。
        let root = temp_root("regparse");
        let six = root.join("six.md");
        put(&six, "| a priori | a priori | 先天 | x | 学界惯例 | 2026-11-01 |\n");
        let (rows, warns) = parse_registry(&six).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].term, "a priori");
        assert_eq!(rows[0].orig.as_deref(), Some("a priori"));
        assert_eq!(rows[0].trans, "先天");
        assert_eq!(rows[0].first, "x");
        assert_eq!(rows[0].basis, "学界惯例");
        assert_eq!(rows[0].date, "2026-11-01");
        assert!(warns.is_empty(), "{warns:?}");
        let eight = root.join("eight.md");
        put(
            &eight,
            "| Abelard Peter | — | 阿伯拉尔 | 法国 | 1079–1142 | y | 依据 | 2026-11-02 |\n",
        );
        let persons = parse_person(&eight).unwrap();
        assert_eq!(persons.len(), 1);
        assert_eq!(persons[0].term, "Abelard Peter");
        assert_eq!(persons[0].nation.as_deref(), Some("法国"));
        assert_eq!(persons[0].years.as_deref(), Some("1079–1142"));
        assert_eq!(persons[0].first, "y");
        assert_eq!(persons[0].basis, "依据");
        assert_eq!(persons[0].line, 1);
        let missing = root.join("missing.md");
        put(&missing, "| k | — | 译 | x |  | 2026-11-03 |\n");
        let (_rows, warns) = parse_registry(&missing).unwrap();
        assert_eq!(warns.len(), 1);
        assert!(warns[0].contains("缺依据列"), "{warns:?}");
        let header = root.join("header.md");
        put(&header, "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n");
        let (rows, warns) = parse_registry(&header).unwrap();
        assert!(rows.is_empty());
        assert!(warns.is_empty());
        // 2026-12-29 回归：登记键恰为表头词（`term`／词项）时，必须仍计入登记行。
        // 原判据只查首格是否 HEADER_WORDS，会把该行当表头静默丢弃
        // （现象：registry_rows 11,209 而 terms.tbx 11,210，差恰为 1）。
        let term_key = root.join("term-key.md");
        put(
            &term_key,
            "| term | — | 词项 | 首现（william-jevons） | 学界通行（逻辑学标准译名） | 2026-11-07 |\n",
        );
        let (rows, warns) = parse_registry(&term_key).unwrap();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].term, "term");
        assert_eq!(rows[0].trans, "词项");
        assert!(warns.is_empty(), "{warns:?}");
        // 同形的六列真表头仍必须被丢弃（首格为 `键`，其余各格为表头词）。
        assert!(!is_data_row(&[
            "键".to_string(),
            "原文".to_string(),
            "译法".to_string()
        ]));
        // 其余表头词作键时也要计入（覆盖 HEADER_WORDS 全表口径）。
        for w in ["原文", "译法", "人名", "文献", "条目"] {
            let p = root.join(format!("hdrkey-{w}.md"));
            put(&p, &format!("| {w} | — | 译形 | s | 依据 | 2026-11-07 |\n"));
            let (rows, _) = parse_registry(&p).unwrap();
            assert_eq!(rows.len(), 1, "表头词作键必须计入：{w}");
        }
        let doc = root.join("doc.md");
        put(
            &doc,
            "# 术语表\n\n| k1 | — | 译一 | s1 | 依据 | 2026-11-04 |\n| k2 | — | 译二 | s2 | 依据 | 2026-11-05 |\n",
        );
        let (rows, _) = parse_registry(&doc).unwrap();
        assert_eq!(
            rows.iter().map(|r| r.term.as_str()).collect::<Vec<_>>(),
            vec!["k1", "k2"]
        );
        let fenced = root.join("fenced.md");
        put(
            &fenced,
            "# 人名表\n\n| 真行 | — | 真译 | 德国 | 1900–1980 | s1 | 依据 | 2026-12-29 |\n\n## 登记格式说明\n\n```\n| 真行 | — | 真译 | 德国 | 1900–1980 | s9 | 示例 | 2026-11-10 |\n```\n",
        );
        // 围栏内示例行不是登记行：不得与真行构成“重复行”硬错误（2026-12-29 修正）。
        let (rows, warns) = parse_registry(&fenced).unwrap();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!(warns.is_empty(), "{warns:?}");
        let (hard, _) = check_registry_self(&rows);
        assert!(hard.is_empty(), "{hard:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn person_table_exempt_from_orig_warning() {
        let repo = repo_root();
        let env = run(
            &repo,
            Some(&fix("registry.md")),
            Some(&fix("persons_orig.md")),
            &[],
            None,
        );
        assert_eq!(env.data["person_rows"], 2);
        let orig = env.data["orig_missing"].as_array().cloned().unwrap_or_default();
        assert!(
            orig.iter().all(|e| e["table"] != "人名表"),
            "人名表不应计入缺原文：{orig:?}"
        );
    }

    #[test]
    fn editorial_paren_whitelist_ignores_width() {
        let rows = vec![
            row("anarchy(国际关系)", "—", "无政府状态", "2026-01-01", 1),
            row("anarchy（国际关系）", "—", "无政府状态", "2026-01-01", 2),
        ];
        assert!(orig_missing(&rows).is_empty());
    }

    #[test]
    fn slug_fixture_gate_is_hard() {
        let repo = repo_root();
        let env = run(&repo, Some(&fix("registry_slug.md")), None, &[], None);
        let hard = joined(&env.data, "hard");
        assert!(hard.contains("译法列混入词条 slug：deductive system"), "{hard}");
        assert!(!hard.contains("译法列混入词条 slug：modus ponens"), "{hard}");
        assert_eq!(env.exit_code, EXIT_VIOLATION);
    }

    #[test]
    fn injected_mode_writes_no_reports() {
        let repo = repo_root();
        let root = temp_root("injected-nowrite");
        std::fs::copy(repo.join(FIX).join("registry5.md"), root.join("reg.md")).unwrap();
        let env = run(&root, Some("reg.md"), None, &[], None);
        assert_eq!(env.exit_code, EXIT_OK, "{}", error_text(&env));
        assert!(!root.join("specs").exists(), "注入模式不得写报告清单");
    }

    fn ledger_root(tag: &str) -> std::path::PathBuf {
        let root = temp_root(tag);
        std::fs::copy(repo_root().join(FIX).join("ledger_registry.md"), root.join("reg.md")).unwrap();
        put(
            &root.join("demo.md"),
            "# 演示\n\n本段只写平均二字，不含其他登记译法。\n",
        );
        root
    }

    fn run_ledger(root: &Path) -> Envelope {
        let docs = vec!["demo.md".to_string()];
        run_opts(
            root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &docs,
                ledger: Some("ledger.json"),
                pair_index: Some("missing-pair.json.gz"),
                std_index: Some("missing-std.json.gz"),
            },
        )
    }

    #[test]
    fn ledger_written_with_facts_and_blank_judgement() {
        let root = ledger_root("ledger");
        let env = run_ledger(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{}", error_text(&env));
        let data: Value = serde_json::from_str(&std::fs::read_to_string(root.join("ledger.json")).unwrap()).unwrap();
        assert_eq!(data["schema"], LEDGER_SCHEMA);
        let rows = data["rows"].as_array().cloned().unwrap_or_default();
        assert_eq!(rows.len(), 3);
        let by_term = |t: &str| rows.iter().find(|r| r["term"] == t).cloned().unwrap();
        assert_eq!(by_term("modus ponens")["status"], "missing");
        assert_eq!(by_term("nohit-term")["status"], "missing");
        assert_eq!(by_term("isonomia")["status"], "ripple");
        for r in &rows {
            for key in ["d_class", "exit", "evidence", "source", "reviewer"] {
                assert_eq!(r[key], "", "判读字段应留空：{key}");
            }
            assert!(r["variants"].is_array());
        }
        assert!(env.data["ledger"].as_str().unwrap_or("").contains("ledger.json"));
        fs_cleanup(&root);
    }

    #[test]
    fn ledger_requires_docs_mode() {
        let root = ledger_root("ledger-usage");
        let env = run_opts(
            &root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &[],
                ledger: Some("ledger.json"),
                pair_index: None,
                std_index: None,
            },
        );
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        assert!(
            error_text(&env).contains("仅在 --docs 模式可用"),
            "{}",
            error_text(&env)
        );
        fs_cleanup(&root);
    }

    #[test]
    fn ledger_write_failure_is_data_error_not_silent_ok() {
        let root = ledger_root("ledger-fail");
        // 台账父路径被普通文件占据：原子写无法建目录，须显式报错而非静默留空。
        put(&root.join("blocker"), "x\n");
        let docs = vec!["demo.md".to_string()];
        let env = run_opts(
            &root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &docs,
                ledger: Some("blocker/ledger.json"),
                pair_index: Some("missing-pair.json.gz"),
                std_index: Some("missing-std.json.gz"),
            },
        );
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{}", error_text(&env));
        assert!(
            env.errors.iter().any(|e| e.code == "E_TERMS_LEDGER"),
            "{:?}",
            env.errors
        );
        assert!(error_text(&env).contains("写台账失败"), "{}", error_text(&env));
        assert!(!root.join("blocker/ledger.json").exists());
        fs_cleanup(&root);
    }

    #[test]
    fn check_ledger_rejects_unfilled_rows() {
        let root = ledger_root("ledger-check");
        assert_eq!(run_ledger(&root).exit_code, EXIT_OK);
        let env = check_ledger(&root, "ledger.json");
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let text = error_text(&env);
        assert!(text.contains("d_class 须为"), "{text}");
        assert!(text.contains("exit 须为"), "{text}");
        assert!(text.contains("缺 evidence"), "{text}");
        fs_cleanup(&root);
    }

    #[test]
    fn check_ledger_accepts_closed_ledger() {
        let root = ledger_root("ledger-closed");
        assert_eq!(run_ledger(&root).exit_code, EXIT_OK);
        let mut data: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("ledger.json")).unwrap()).unwrap();
        for r in data["rows"].as_array_mut().unwrap() {
            r["d_class"] = json!("D2");
            r["exit"] = json!("fix");
            r["evidence"] = json!("回源核对：该概念未出现，按 D2 记不适用");
        }
        put(&root.join("ledger.json"), &serde_json::to_string(&data).unwrap());
        let env = check_ledger(&root, "ledger.json");
        assert_eq!(env.exit_code, EXIT_OK, "{}", error_text(&env));
        assert_eq!(env.data["violations"], 0);
        fs_cleanup(&root);
    }

    #[test]
    fn check_ledger_requires_source_and_reviewer() {
        let root = ledger_root("ledger-source");
        assert_eq!(run_ledger(&root).exit_code, EXIT_OK);
        let mut data: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("ledger.json")).unwrap()).unwrap();
        {
            let rows = data["rows"].as_array_mut().unwrap();
            rows[0]["d_class"] = json!("D4");
            rows[0]["exit"] = json!("register");
            rows[0]["evidence"] = json!("新分行登记");
            rows[1]["d_class"] = json!("D1");
            rows[1]["exit"] = json!("exempt");
            rows[1]["evidence"] = json!("登记错，保留英文");
        }
        put(&root.join("ledger.json"), &serde_json::to_string(&data).unwrap());
        let text = error_text(&check_ledger(&root, "ledger.json"));
        assert!(text.contains("D3–D5 须填 source"), "{text}");
        assert!(text.contains("豁免须填 reviewer"), "{text}");
        fs_cleanup(&root);
    }

    #[test]
    fn check_ledger_unreadable_file() {
        let root = temp_root("ledger-missing");
        let env = check_ledger(&root, "nope.json");
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert!(error_text(&env).contains("台账不可读"), "{}", error_text(&env));
        fs_cleanup(&root);
    }

    #[test]
    fn letter_prefix_firstseen_not_matched_by_suffix() {
        let root = temp_root("letter-prefix");
        put(
            &root.join("reg.md"),
            "# 测试登记册\n\n## 术语\n\n| 原文 | 译法 | 首现 | 裁定日期 |\n\
             | ---- | ---- | ---- | -------- |\n\
             | scholemterm | 绝不会出现的译法 | s/scholem 首译 | 2026-11-15 |\n",
        );
        put(&root.join("as.md"), "# 任意\n\n正文不含该译法。\n");
        let docs = vec!["as.md".to_string()];
        let env = run_opts(
            &root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &docs,
                ledger: None,
                pair_index: Some("missing-pair.json.gz"),
                std_index: Some("missing-std.json.gz"),
            },
        );
        assert_eq!(env.exit_code, EXIT_OK, "{}", error_text(&env));
        assert_eq!(env.data["misses"], 0, "单字母字头不得以 endswith('s.md') 误配");
        fs_cleanup(&root);
    }

    fn save_test_index(root: &Path, name: &str, records: &[Value]) -> String {
        let cache = root.join("cache");
        for (i, rec) in records.iter().enumerate() {
            put(&cache.join(format!("k{i}.json")), &json!({"hits": [rec]}).to_string());
        }
        let mut files: Vec<std::path::PathBuf> =
            std::fs::read_dir(&cache).unwrap().flatten().map(|e| e.path()).collect();
        files.sort();
        let index = crate::term_pairing::build_index(&files, None);
        crate::term_pairing::save_index(&index, &root.join(name)).unwrap();
        name.to_string()
    }

    #[test]
    fn pair_gate_matched_unmatched_negative() {
        let root = temp_root("pairgate");
        put(
            &root.join("reg.md"),
            "# 测试登记册\n\n| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n\
             | --- | --- | --- | --- | --- | --- |\n\
             | halting problem | — | 停机问题 | test | 审定名词库（termonline-all，凭证 2026-11-23） | 2026-11-23 |\n\
             | knowing how | — | 知道如何 | test | 审定名词库（termonline-all，凭证 2026-11-23） | 2026-11-23 |\n\
             | negative case | — | 反证形 | test | 审定库无对口条目（2026-11-26 界面复核：未审定） | 2026-11-26 |\n",
        );
        let pair = save_test_index(
            &root,
            "pair.json.gz",
            &[json!({"standard": "自然辩证法名词", "cn": "停机问题", "en": "halting problem", "code": "03.662"})],
        );
        let env = run_opts(
            &root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &[],
                ledger: None,
                pair_index: Some(&pair),
                std_index: Some("missing-std.json.gz"),
            },
        );
        let w = joined(&env.data, "warnings");
        assert!(w.contains("审定引用无配对（告警）: knowing how"), "{w}");
        assert!(!w.contains("halting problem"), "{w}");
        assert!(!w.contains("negative case"), "{w}");
        assert_eq!(env.exit_code, EXIT_OK, "配对告警不得升为硬错误");
        fs_cleanup(&root);
    }

    #[test]
    fn std_pair_gate_matched_unmatched_negative() {
        let root = temp_root("stdgate");
        put(
            &root.join("reg.md"),
            "# 测试登记册\n\n| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n\
             | --- | --- | --- | --- | --- | --- |\n\
             | scada system | — | 数据采集系统 | test | 知网系查证在案（termonline-standard GB 标准库凭证 2026-10-28） | 2026-10-28 |\n\
             | noise term | — | 噪声项 | test | 知网系查证在案（termonline-standard GB 标准库凭证 2026-10-28） | 2026-10-28 |\n\
             | negative std | — | 反证标 | test | 知网系查证无收录（GB 标准库凭证在案 2026-10-28） | 2026-10-28 |\n",
        );
        let std = save_test_index(
            &root,
            "std.json.gz",
            &[
                json!({"standard": "国家标准 工业自动化 术语", "cn": "数据采集系统", "en": "SCADA system", "code": "GB/T 1"}),
            ],
        );
        let env = run_opts(
            &root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &[],
                ledger: None,
                pair_index: Some("missing-pair.json.gz"),
                std_index: Some(&std),
            },
        );
        let w = joined(&env.data, "warnings");
        assert!(w.contains("标准库引用无配对（告警）: noise term"), "{w}");
        assert!(!w.contains("scada system"), "{w}");
        assert!(!w.contains("negative std"), "{w}");
        assert_eq!(env.exit_code, EXIT_OK);
        fs_cleanup(&root);
    }

    #[test]
    fn lib_honesty_gate_warns_mislabel_only() {
        let root = temp_root("libgate");
        put(
            &root.join("reg.md"),
            "# 测试登记册\n\n| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n\
             | --- | --- | --- | --- | --- | --- |\n\
             | abnormality | — | 异常 | test | 审定作“畸形”（解剖与组织胚胎学名词） | 2026-11-26 |\n\
             | hermeneutics | — | 诠释学 | test | 审定作“诠释学”（自然辩证法名词） | 2026-11-26 |\n",
        );
        let pair = save_test_index(
            &root,
            "pair.json.gz",
            &[
                json!({"standard": "海峡两岸解剖与组织胚胎学名词", "cn": "畸形", "en": "malformation", "code": ""}),
                json!({"standard": "自然辩证法名词", "cn": "诠释学", "en": "hermeneutics", "code": "03.001"}),
            ],
        );
        let env = run_opts(
            &root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &[],
                ledger: None,
                pair_index: Some(&pair),
                std_index: Some("missing-std.json.gz"),
            },
        );
        let w = joined(&env.data, "warnings");
        assert!(w.contains("引证库名失实（告警）: abnormality"), "{w}");
        assert!(!w.contains("hermeneutics："), "库名如实不得误报：{w}");
        assert_eq!(env.exit_code, EXIT_OK);
        fs_cleanup(&root);
    }

    fn person_row(
        term: &str,
        nation: Option<&str>,
        years: Option<&str>,
        first: &str,
        basis: &str,
        line: usize,
    ) -> PersonRow {
        PersonRow {
            term: term.to_string(),
            nation: nation.map(str::to_string),
            years: years.map(str::to_string),
            first: first.to_string(),
            basis: basis.to_string(),
            line,
        }
    }

    fn html_root(tag: &str) -> std::path::PathBuf {
        let root = temp_root(tag);
        std::fs::create_dir_all(root.join("html/croce")).unwrap();
        root
    }

    #[test]
    fn person_dangling_slug_and_path_forms() {
        let root = html_root("person-dangling");
        let rows = vec![person_row("X", Some("—"), Some("—"), "no-such-entry-xyz", "b", 1)];
        let (bad, informal) = person_dangling_first(&root, &rows);
        assert_eq!(
            bad,
            vec![("X".to_string(), "no-such-entry-xyz".to_string(), 1, String::new())]
        );
        assert!(informal.is_empty());
        let rows = vec![person_row("A", Some("—"), Some("—"), "c/croce", "b", 5)];
        let (bad, informal) = person_dangling_first(&root, &rows);
        assert!(bad.is_empty());
        assert_eq!(
            informal,
            vec![("A".to_string(), "c/croce".to_string(), 5, "croce".to_string())]
        );
        fs_cleanup(&root);
    }

    #[test]
    fn person_dangling_prose_and_uppercase_skipped() {
        let root = html_root("person-prose");
        let rows = vec![
            person_row("Y", Some("—"), Some("—"), "语料回收（全目录）", "b", 2),
            person_row("Z", Some("—"), Some("—"), "—", "b", 3),
            person_row("W", Some("—"), Some("—"), "SUMMARY 定名（b/croce.md）", "b", 4),
            person_row("D", Some("—"), Some("—"), "SUMMARY", "b", 8),
        ];
        assert_eq!(person_dangling_first(&root, &rows), (Vec::new(), Vec::new()));
        fs_cleanup(&root);
    }

    #[test]
    fn person_dangling_letter_path_unknown_and_semicolon_list() {
        let root = html_root("person-path");
        let rows = vec![person_row("B", Some("—"), Some("—"), "f/no-such-entry-xyz", "b", 6)];
        let (bad, _) = person_dangling_first(&root, &rows);
        assert_eq!(
            bad,
            vec![(
                "B".to_string(),
                "f/no-such-entry-xyz".to_string(),
                6,
                "no-such-entry-xyz".to_string()
            )]
        );
        let rows = vec![person_row(
            "C",
            Some("—"),
            Some("—"),
            "c/croce；语料回收（全目录）",
            "b",
            7,
        )];
        let (bad, informal) = person_dangling_first(&root, &rows);
        assert!(bad.is_empty());
        assert_eq!(
            informal,
            vec![("C".to_string(), "c/croce".to_string(), 7, "croce".to_string())]
        );
        fs_cleanup(&root);
    }

    fn term_row(fs: &str) -> Row {
        Row {
            term: "t".to_string(),
            orig: Some("t".to_string()),
            trans: "t".to_string(),
            first: fs.to_string(),
            basis: "b".to_string(),
            date: "2026-01-01".to_string(),
            line: 1,
        }
    }

    #[test]
    fn term_dangling_bare_and_supplement_forms() {
        let root = html_root("term-dangling");
        put(&root.join("html/geometry-19th/supplement.html"), "<html></html>");
        assert!(term_dangling_first(&root, &[term_row("croce")]).is_empty());
        assert_eq!(
            term_dangling_first(&root, &[term_row("no-such-entry-xyz")]),
            vec![("t".to_string(), "no-such-entry-xyz".to_string(), 1)]
        );
        assert!(term_dangling_first(&root, &[term_row("geometry-19th.supplement")]).is_empty());
        assert_eq!(
            term_dangling_first(&root, &[term_row("no-such-entry-xyz.supplement")]),
            vec![("t".to_string(), "no-such-entry-xyz.supplement".to_string(), 1)]
        );
        fs_cleanup(&root);
    }

    #[test]
    fn term_dangling_paren_and_prose() {
        let root = html_root("term-paren");
        assert_eq!(
            term_dangling_first(&root, &[term_row("首现（no-such-entry-xyz）")]),
            vec![("t".to_string(), "no-such-entry-xyz".to_string(), 1)]
        );
        assert!(term_dangling_first(&root, &[term_row("语料回收（全目录）")]).is_empty());
        assert!(term_dangling_first(&root, &[term_row("SUMMARY 定名（b/croce.md）")]).is_empty());
        fs_cleanup(&root);
    }

    #[test]
    fn report_write_creates_overwrites_and_leaves_no_tmp() {
        let root = temp_root("report-write");
        let path = root.join("sub/report.txt");
        write_report(&path, &["a".to_string(), "b".to_string()]).expect("write");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "a\nb\n");
        write_report(&path, &["new".to_string()]).expect("write");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new\n");
        let leftovers: Vec<String> = std::fs::read_dir(root.join("sub"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        fs_cleanup(&root);
    }

    #[test]
    fn atomic_write_surfaces_parent_error_instead_of_silent_return() {
        let root = temp_root("atomic-fail");
        put(&root.join("blocker"), "x\n");
        let err = atomic_write(&root.join("blocker/report.txt"), "body\n").expect_err("父路径是文件应报错");
        assert!(err.contains("建") || err.contains("blocker"), "{err}");
        write_report(&root.join("blocker/report.txt"), &["a".to_string()]).expect_err("写报告应传播错误");
        fs_cleanup(&root);
    }

    #[test]
    fn write_reports_failure_surfaces_error() {
        let root = temp_root("report-fail");
        put(
            &root.join("zh/shu-yu-biao.md"),
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n|---|---|---|---|---|---|\n",
        );
        put(
            &root.join("zh/ren-ming-biao.md"),
            "| 人名 | 原文 | 通行中文 | 首现 | 依据 | 日期 |\n|---|---|---|---|---|---|\n",
        );
        // specs 落点是普通文件 → 报告目录无法建立，写盘必须显式报错而非静默成功。
        put(&root.join("specs"), "blocker\n");
        let report = Report {
            registry_rows: 0,
            person_rows: 0,
            parse_warnings: Vec::new(),
            hard: Vec::new(),
            warnings: Vec::new(),
            orig_missing: Vec::new(),
            dangling: Vec::new(),
            exit: 0,
        };
        let err = write_all_reports(&root, &report, &[], &[], &[], false, false, None).unwrap_err();
        assert!(!err.is_empty(), "写报告失败必须返回非空错误");
        // 默认路径只读：即使 specs 不是目录也照常跑完检查而不写盘。
        let env = run(&root, None, None, &[], None);
        assert_eq!(env.exit_code, EXIT_OK, "{}", error_text(&env));
        assert_eq!(std::fs::read_to_string(root.join("specs")).unwrap(), "blocker\n");
        fs_cleanup(&root);
    }

    #[test]
    fn default_run_is_read_only_and_leaves_tracked_reports_intact() {
        let root = temp_root("default-ro");
        put(
            &root.join("zh/shu-yu-biao.md"),
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n|---|---|---|---|---|---|\n",
        );
        put(
            &root.join("zh/ren-ming-biao.md"),
            "| 人名 | 原文 | 通行中文 | 首现 | 依据 | 日期 |\n|---|---|---|---|---|---|\n",
        );
        let sentinels = [
            TERM_PATHS.pair_report,
            TERM_PATHS.std_pair_report,
            TERM_PATHS.lib_report,
            TERM_PATHS.orig_report,
            TERM_PATHS.term_first_report,
            TERM_PATHS.person_report,
            TERM_PATHS.person_first_report,
            TERM_PATHS.person_terminal_index,
        ];
        for p in sentinels {
            put(&root.join(p), "sentinel-keep\n");
        }
        let env = run(&root, None, None, &[], None);
        assert_eq!(env.exit_code, EXIT_OK, "{}", error_text(&env));
        for p in sentinels {
            assert_eq!(
                std::fs::read_to_string(root.join(p)).unwrap(),
                "sentinel-keep\n",
                "默认运行不得改写报告 {p}"
            );
        }
        fs_cleanup(&root);
    }

    #[test]
    fn write_reports_env_flag_only_accepts_one() {
        assert!(write_reports_flag_value(Some("1")));
        assert!(write_reports_flag_value(Some(" 1 ")));
        assert!(!write_reports_flag_value(Some("true")));
        assert!(!write_reports_flag_value(Some("0")));
        assert!(!write_reports_flag_value(None));
    }

    #[test]
    fn report_paths_are_centralized_and_resolve_in_repo() {
        let paths = [
            TERM_PATHS.pair_report,
            TERM_PATHS.std_pair_report,
            TERM_PATHS.lib_report,
            TERM_PATHS.orig_report,
            TERM_PATHS.term_first_report,
            TERM_PATHS.person_report,
            TERM_PATHS.person_first_report,
            TERM_PATHS.person_terminal_index,
            TERM_PATHS.person_results_dir,
        ];
        for p in paths {
            assert!(p.starts_with("specs/"), "{p}");
            assert!(!p.contains(".."), "{p}");
        }
        let unique: HashSet<&str> = paths.into_iter().collect();
        assert_eq!(unique.len(), paths.len(), "报告路径不得重复登记");
        let root = repo_root();
        for p in paths {
            assert!(root.join(p).exists(), "报告路径落点缺失：{p}");
        }
    }

    #[test]
    fn parse_person_reads_nation_and_years() {
        let rows = parse_person(&repo_root().join(FIX).join("persons_orig.md")).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].nation.as_deref(), Some("中亚／伊斯兰哲学"));
        assert_eq!(rows[0].years.as_deref(), Some("c. 872–950"));
        assert_eq!(rows[0].first, "al-farabi");
        assert_eq!(rows[1].term, "Ibn Sīnā");
    }

    fn terminal_rows() -> Vec<PersonRow> {
        vec![
            person_row("Filled", Some("德国"), Some("1900–1990"), "首现", "凭证", 1),
            person_row(
                "SoftTerminal",
                Some("—"),
                Some("—"),
                "首现",
                "查无权威源，留空并登记",
                2,
            ),
            person_row("Pending", Some("—"), Some("—"), "首现", "留白待考", 3),
            person_row("HardTerminal", Some("—"), Some("—"), "首现", "终态：013 B 档", 4),
            person_row("HalfMissing", Some("法国"), Some("—"), "首现", "凭证", 5),
            person_row("BlankTerminal", Some("—"), Some("—"), "首现", "生卒留白（生年无考）", 6),
            person_row("LedgerOnly", Some("—"), Some("—"), "首现", "凭证", 7),
        ]
    }

    #[test]
    fn person_terminal_pending_kept_and_stats_split() {
        let rows = terminal_rows();
        let lacks = person_lack(&rows, &HashMap::new());
        let missing: Vec<&str> = lacks.iter().filter(|l| !l.terminal).map(|l| l.term.as_str()).collect();
        assert_eq!(missing, vec!["Pending", "HalfMissing", "LedgerOnly"]);
        let (total, by) = person_stats(&lacks);
        assert_eq!(total, 3);
        assert_eq!(by.get("basis"), Some(&3));
    }

    #[test]
    fn person_terminal_nosource_ledger_exempts_but_pending_wins() {
        let root = temp_root("person-nosource");
        let path = root.join("per-line.jsonl");
        put(
            &path,
            "{\"key\": \"LedgerOnly\", \"v\": \"NOSOURCE\"}\n{\"key\": \"Pending\", \"v\": \"NOSOURCE\"}\n",
        );
        let keys = load_terminal_keys(&[(path, LedgerKind::PerLine)]);
        let lacks = person_lack(&terminal_rows(), &keys);
        let missing: Vec<&str> = lacks.iter().filter(|l| !l.terminal).map(|l| l.term.as_str()).collect();
        assert_eq!(missing, vec!["Pending", "HalfMissing"]);
        fs_cleanup(&root);
    }

    #[test]
    fn person_terminal_gnd_none_and_reject_ledgers() {
        let root = temp_root("person-gnd");
        let tri = root.join("triage.tsv");
        put(&tri, "键\tverdict\t理由\t候选\nLedgerOnly\tnone\t查无\t-\n");
        let dec = root.join("decisions.tsv");
        put(
            &dec,
            "键\t候选名\t生卒\t出生地\t职业\tGND\t判定\t理由\nHalfMissing\t某某\t\t\t\t\t同名驳回\t同名异人\n",
        );
        let keys = load_terminal_keys(&[(tri, LedgerKind::Triage), (dec, LedgerKind::Decisions)]);
        let lacks = person_lack(&terminal_rows(), &keys);
        let missing: Vec<&str> = lacks.iter().filter(|l| !l.terminal).map(|l| l.term.as_str()).collect();
        assert_eq!(missing, vec!["Pending"]);
        fs_cleanup(&root);
    }

    #[test]
    fn person_terminal_index_written() {
        let root = temp_root("person-index");
        let (missing, terminal) =
            write_person_reports(&root, &terminal_rows(), &HashMap::new()).expect("write reports");
        assert_eq!((missing, terminal), (3, 3));
        let text = std::fs::read_to_string(root.join(TERM_PATHS.person_terminal_index)).unwrap();
        assert!(text.contains("SoftTerminal"));
        assert!(text.contains("BlankTerminal"));
        assert!(text.contains("basis"));
        assert!(!text.contains("Pending"));
        let report = std::fs::read_to_string(root.join(TERM_PATHS.person_report)).unwrap();
        assert!(report.contains("汇总\t3\t人名缺籍属/生卒（已判终态 3 条未计入）"));
        fs_cleanup(&root);
    }

    #[test]
    fn latest_ledger_picks_latest_by_date_suffix() {
        let root = temp_root("latest-ledger");
        let dir = root.join(TERM_PATHS.person_results_dir);
        for name in [
            "gnd-triage-2026-11-26.tsv",
            "gnd-triage-2026-12-03.tsv",
            "gnd-triage-2026-11-30.tsv",
        ] {
            put(&dir.join(name), "x\n");
        }
        let latest = latest_ledger(&root, TERM_PATHS.person_results_dir, "gnd-triage-", ".tsv").unwrap();
        assert_eq!(
            latest.file_name().unwrap().to_string_lossy(),
            "gnd-triage-2026-12-03.tsv"
        );
        let empty = temp_root("latest-empty");
        assert!(latest_ledger(&empty, TERM_PATHS.person_results_dir, "gnd-triage-", ".tsv").is_none());
        fs_cleanup(&root);
        fs_cleanup(&empty);
    }
}
