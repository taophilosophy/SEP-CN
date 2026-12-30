//! `checks/terms.rs` 子模块 part_1（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) const DEPRECATED_MARK: &str = "已废弃";

pub(crate) static SLUG_TAIL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"；\s*[a-z][a-z0-9]*(?:-[a-z0-9]+)*\s*$").unwrap());

pub(crate) static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

pub(crate) static ARABIC_NAME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:ibn|bint|abu)\b|\bal-[a-z]").unwrap());

pub(crate) static PAREN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[（(]([^（）()]*)[）)]").unwrap());

pub(crate) static VARIANT_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[/／]").unwrap());

pub(crate) static MAIN_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[；;（(]").unwrap());

pub(crate) static FIRST_PATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([a-z])/([A-Za-z0-9][A-Za-z0-9_.-]*)$").unwrap());

pub(crate) static PAREN_REF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[（(]([A-Za-z0-9][A-Za-z0-9_.-]*)[）)]").unwrap());

pub(crate) static SUPPLEMENT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([a-z0-9][a-z0-9-]*)\.([A-Za-z0-9][A-Za-z0-9_.-]*)$").unwrap());

pub(crate) static PERSON_TERMINAL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"终态|NOSOURCE").unwrap());

pub(crate) static PERSON_TERMINAL_SOFT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"不适用|无考|不传|未见|不详|留空|留白|无来源|无权威").unwrap());

pub(crate) static PERSON_PENDING_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"待考|待补|待查|待核|待定").unwrap());

pub(crate) static YEAR_DIGITS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d{3,4}").unwrap());

// 表头词表：三份登记册（术语表／人名表／概念层）与夹具的全部列名。
//
// 2026-12-29 起本表只用于 [`is_header_row`] 的**整行**判定——单凭首格命中不再构成
// 表头（原判据会丢弃键恰为表头词的合法登记行，如 `term`／词项）。因此本表可随
// 各登记册新增列名安全扩充：整行须**全部**落在本表才判为表头，单格命中无副作用。
pub(crate) const HEADER_WORDS: [&str; 28] = [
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

pub(crate) const ORIG_BLANK: [&str; 11] = ["", "—", "–", "--", "-", "－", "——", "n/a", "na", "无", "—"];

pub(crate) const ORIG_EDITORIAL_PAREN: [&str; 14] = [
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

pub(crate) static FOREIGN_WORDS: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    include_str!("../../data/foreign-words.txt")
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
pub(crate) struct PersonRow {
    pub(crate) term: String,
    pub(crate) nation: Option<String>,
    pub(crate) years: Option<String>,
    pub(crate) first: String,
    pub(crate) basis: String,
    pub(crate) line: usize,
}

/// 人名表八列解析（`register_lib.parse_registry2_full` 同口径；告警由 `parse_registry` 出）。
pub(crate) fn parse_person(path: &Path) -> Result<Vec<PersonRow>, String> {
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
pub(crate) struct OrigMissing {
    pub(crate) table: &'static str,
    pub(crate) term: String,
    pub(crate) line: usize,
}

#[derive(Debug, Serialize)]
pub(crate) struct Dangling {
    pub(crate) term: String,
    #[serde(rename = "ref")]
    pub(crate) reference: String,
    pub(crate) line: usize,
}

#[derive(Debug, Serialize)]
pub(crate) struct Report {
    pub(crate) registry_rows: usize,
    pub(crate) person_rows: usize,
    pub(crate) parse_warnings: Vec<String>,
    pub(crate) hard: Vec<String>,
    pub(crate) warnings: Vec<String>,
    pub(crate) orig_missing: Vec<OrigMissing>,
    pub(crate) dangling: Vec<Dangling>,
    pub(crate) exit: i32,
}

pub(crate) fn split_row(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|c| c.trim().to_string())
        .collect()
}

pub(crate) fn casefold(s: &str) -> String {
    s.to_lowercase().replace(['ß', 'ẞ'], "ss").replace('ς', "σ")
}

pub(crate) fn is_data_row(cells: &[String]) -> bool {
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
pub(crate) fn is_header_row(cells: &[String]) -> bool {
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

pub(crate) fn parse_registry(path: &Path) -> Result<(Vec<Row>, Vec<String>), String> {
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

pub(crate) fn norm_key_quote(text: &str) -> String {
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

pub(crate) fn check_registry_self(rows: &[Row]) -> (Vec<String>, Vec<String>) {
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
