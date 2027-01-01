//! 术语表导出／校验／迁移样本（自 Python 版迁移，T036／ADR-0086／ADR-0094；Python 版已于 T028 删除）。
//!
//! 源（只读，不推断）：`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`、`baseline/term-concepts.md`。
//! TBX-Core（GB/T 44227-2024 MOD ISO 30042:2019）。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::json;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const NS: &str = "urn:iso:std:iso:30042:ed-2";
const XML_LANG_NS: &str = "http://www.w3.org/XML/1998/namespace";
const EMPTY: [&str; 4] = ["", "—", "-", "－"];
// ADR-0144：`isolate` 为第四态（已裁定、译法已定、暂不启用）。
const STATUSES: [&str; 4] = ["candidate", "current", "isolate", "deprecated"];
const VIEWS: [&str; 2] = ["shu-yu", "ren-ming"];
const JA_SLUGS: [&str; 2] = ["japanese-aesthetics", "kokugaku-school"];

static DATE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap());
static IDENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^\w.-]+").unwrap());
static KANA_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u{3040}-\u{30ff}]").unwrap());
static CJK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u{3400}-\u{9fff}]").unwrap());
static ARABIC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u{0600}-\u{06ff}]").unwrap());
static DEVA_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u{0900}-\u{097f}]").unwrap());
static GREEK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u{0370}-\u{03ff}]").unwrap());
static CYRILLIC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u{0400}-\u{04ff}]").unwrap());
static HEBREW_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u{0590}-\u{05ff}]").unwrap());

#[derive(Clone, Default)]
struct Rec {
    key: String,
    id: String,
    source: String,
    target: String,
    definition: String,
    field: String,
    relation: String,
    source_ref: String,
    context: String,
    grammar: String,
    crossref: String,
    status: String,
    date: String,
    owner: String,
    view: String,
    section: String,
    order: i64,
    first: String,
    alias: String,
    nationality: String,
    life: String,
    source_lang: String,
}

fn base(key: &str, source: &str, target: &str) -> Rec {
    Rec {
        key: key.to_string(),
        source: source.to_string(),
        target: target.to_string(),
        status: "current".to_string(),
        owner: "术语员".to_string(),
        view: "shu-yu".to_string(),
        ..Default::default()
    }
}

impl Rec {
    fn get(&self, key: &str) -> &str {
        match key {
            "key" => &self.key,
            "definition" => &self.definition,
            "field" => &self.field,
            "relation" => &self.relation,
            "source_ref" => &self.source_ref,
            "context" => &self.context,
            "grammar" => &self.grammar,
            "crossref" => &self.crossref,
            "status" => &self.status,
            "date" => &self.date,
            "owner" => &self.owner,
            "view" => &self.view,
            "section" => &self.section,
            "first" => &self.first,
            "alias" => &self.alias,
            "nationality" => &self.nationality,
            "life" => &self.life,
            "source_lang" => &self.source_lang,
            _ => "",
        }
    }
}

#[derive(Clone, Default, Debug)]
struct Row {
    cells: Vec<(String, String)>,
    section: String,
    order: usize,
}

impl Row {
    fn get(&self, name: &str) -> String {
        self.cells
            .iter()
            .rev()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    }

    fn cell(&self, name: &str) -> String {
        let v = self.get(name);
        let v = v.trim();
        if EMPTY.contains(&v) {
            String::new()
        } else {
            v.to_string()
        }
    }

    fn col(&self, name: &str) -> String {
        if self.cells.iter().any(|(k, _)| k == name) {
            return self.cell(name);
        }
        if let Some((k, _)) = self.cells.iter().find(|(k, _)| k.starts_with(name)) {
            return self.cell(k);
        }
        String::new()
    }
}

fn default_header(path: &Path) -> Option<Vec<String>> {
    let name = path.file_name()?.to_string_lossy();
    let cols: &[&str] = match name.as_ref() {
        "shu-yu-biao.md" => &["键", "原文", "译法", "首现（slug 或书目）", "依据", "裁定日期"],
        "ren-ming-biao.md" => &[
            "原文",
            "别名",
            "译法",
            "籍属",
            "生卒",
            "首现（slug 或书目）",
            "依据",
            "裁定日期",
        ],
        "term-concepts.md" => &["键", "定义", "学科域", "概念关系", "依据", "裁定日期"],
        _ => return None,
    };
    Some(cols.iter().map(|s| s.to_string()).collect())
}

fn parse_rows(path: &Path) -> Result<Vec<Row>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("读取 {} 失败：{e}", path.display()))?;
    let mut header = default_header(path);
    let mut section = String::new();
    let mut out: Vec<Row> = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let lineno = idx + 1;
        if let Some(head) = line.strip_prefix("## ") {
            section = head.trim().to_string();
            continue;
        }
        let s = line.trim();
        if !s.starts_with('|') {
            continue;
        }
        let cells: Vec<String> = s.trim_matches('|').split('|').map(|c| c.trim().to_string()).collect();
        match &header {
            None => {
                header = Some(cells);
                continue;
            }
            Some(h) if &cells == h => continue,
            _ => {}
        }
        if cells.first().is_some_and(|c| c == "键" || c == "原文") {
            continue;
        }
        if cells.concat().chars().all(|c| "-: ".contains(c)) {
            continue;
        }
        let Some(h) = header.as_ref() else {
            continue;
        };
        if cells.len() != h.len() {
            return Err(format!(
                "{}:{lineno}: 表格列数不符（表头 {} 列，本行 {} 列）",
                path.display(),
                h.len(),
                cells.len()
            ));
        }
        let mut r = Row::default();
        for (k, v) in h.iter().cloned().zip(cells.iter().cloned()) {
            r.cells.push((k, v));
        }
        r.section = section.clone();
        r.order = out.len();
        out.push(r);
    }
    Ok(out)
}

fn source_lang(source: &str, first: &str) -> &'static str {
    let text = source.trim();
    if text.is_empty() || text == "—" {
        return "en";
    }
    if KANA_RE.is_match(text) {
        return "ja";
    }
    if CJK_RE.is_match(text) {
        if JA_SLUGS.iter().any(|s| first.starts_with(s)) {
            return "ja";
        }
        return "zh-Hant";
    }
    if ARABIC_RE.is_match(text) {
        return "ar";
    }
    if DEVA_RE.is_match(text) {
        return "sa";
    }
    if GREEK_RE.is_match(text) {
        return "el";
    }
    if CYRILLIC_RE.is_match(text) {
        return "ru";
    }
    if HEBREW_RE.is_match(text) {
        return "he";
    }
    if text.chars().all(|c| (c as u32) < 128) {
        return "en";
    }
    "und"
}

fn concepts(reg: &[Row], con: &[Row]) -> Result<Vec<Rec>, String> {
    let mut by: BTreeMap<String, Rec> = BTreeMap::new();
    for r in reg {
        let key = r.cell("键");
        if key.is_empty() {
            return Err(format!("术语表存在空键行: {:?}", r.cells));
        }
        if by.contains_key(&key) {
            return Err(format!("术语表键重复: {key}"));
        }
        let mut rec = base(&key, &r.cell("原文"), &r.cell("译法"));
        rec.source_ref = r.cell("依据");
        rec.first = r.col("首现");
        rec.date = r.cell("裁定日期");
        by.insert(key, rec);
    }
    for r in con {
        let key = r.cell("键");
        if key.is_empty() {
            continue;
        }
        let rec = by.entry(key.clone()).or_insert_with(|| base(&key, "", ""));
        let definition = r.cell("定义");
        let field = r.cell("学科域");
        let relation = r.cell("概念关系");
        let source_ref = r.cell("依据");
        let date = r.cell("裁定日期");
        if !definition.is_empty() {
            rec.definition = definition;
        }
        if !field.is_empty() {
            rec.field = field;
        }
        if !relation.is_empty() {
            rec.relation = relation;
        }
        if !source_ref.is_empty() {
            rec.source_ref = source_ref;
        }
        if !date.is_empty() {
            rec.date = date;
        }
    }
    Ok(by.into_values().collect())
}

fn migrate_items(reg: &[Row], con: &[Row], name: &[Row], limit: usize) -> Vec<Rec> {
    let con_by_key: HashMap<String, &Row> = con
        .iter()
        .filter(|r| !r.cell("键").is_empty())
        .map(|r| (r.cell("键"), r))
        .collect();
    let mut items = Vec::new();
    let mut n_term = 0usize;
    for r in reg {
        if n_term >= limit {
            break;
        }
        let key = r.cell("键");
        if key.is_empty() {
            continue;
        }
        let mut rec = base(&key, &r.cell("原文"), &r.cell("译法"));
        rec.source_ref = r.cell("依据");
        rec.first = r.col("首现");
        rec.date = r.cell("裁定日期");
        rec.view = "shu-yu".to_string();
        rec.section = r.section.clone();
        rec.order = r.order as i64;
        if let Some(c) = con_by_key.get(&key) {
            rec.definition = c.cell("定义");
            rec.field = c.cell("学科域");
            rec.relation = c.cell("概念关系");
        }
        items.push(rec);
        n_term += 1;
    }
    let mut n_name = 0usize;
    for r in name {
        if n_name >= limit {
            break;
        }
        let key = r.cell("原文");
        if key.is_empty() {
            continue;
        }
        let mut rec = base(&key, &key, &r.cell("译法"));
        rec.source_ref = r.cell("依据");
        rec.first = r.col("首现");
        rec.date = r.cell("裁定日期");
        rec.view = "ren-ming".to_string();
        rec.section = r.section.clone();
        rec.order = r.order as i64;
        rec.alias = r.cell("别名");
        rec.nationality = r.cell("籍属");
        rec.life = r.cell("生卒");
        rec.definition = "人名条目".to_string();
        rec.field = "人名".to_string();
        items.push(rec);
        n_name += 1;
    }
    items
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn quote_attr(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            '\t' => out.push_str("&#9;"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

fn ident(key: &str, used: &mut HashSet<String>) -> String {
    let mut b = IDENT_RE.replace_all(key, "-").trim_matches('-').to_string();
    if b.is_empty() {
        b = "entry".to_string();
    }
    if b.chars().next().is_some_and(char::is_numeric) {
        b = format!("k{b}");
    }
    let mut id = b.clone();
    let mut n = 2;
    while used.contains(&id) {
        id = format!("{b}-{n}");
        n += 1;
    }
    used.insert(id.clone());
    id
}

const DESCRIP: [(&str, &str); 17] = [
    ("subjectField", "field"),
    ("definition", "definition"),
    ("relatedConcept", "relation"),
    ("source", "source_ref"),
    ("context", "context"),
    ("grammar", "grammar"),
    ("crossReference", "crossref"),
    ("status", "status"),
    ("date", "date"),
    ("owner", "owner"),
    ("view", "view"),
    ("section", "section"),
    ("order", "order"),
    ("firstOccurrence", "first"),
    ("alias", "alias"),
    ("nationality", "nationality"),
    ("life", "life"),
];

fn render(items: &[Rec]) -> String {
    let mut keys_unique: HashSet<&str> = HashSet::new();
    for rec in items {
        keys_unique.insert(rec.key.as_str());
    }
    let owner_missing = items.iter().filter(|r| r.owner.trim().is_empty()).count();
    let basis_missing = items.iter().filter(|r| r.source_ref.trim().is_empty()).count();
    let und_lang = items
        .iter()
        .filter(|r| {
            let lang = if r.source_lang.trim().is_empty() {
                source_lang(&r.source, &r.first)
            } else {
                r.source_lang.trim()
            };
            lang == "und"
        })
        .count();
    let mut out: Vec<String> = vec![
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>".to_string(),
        format!("<tbx xmlns=\"{NS}\" style=\"dct\" type=\"TBX-Core\" xml:lang=\"en\">"),
        "  <tbxHeader>".to_string(),
        "    <fileDesc><sourceDesc><p>SEP-CN 术语表（shu-yu-biao.md＋ren-ming-biao.md＋term-concepts.md）</p></sourceDesc></fileDesc>".to_string(),
        format!(
            "    <encodingDesc><p>entries={}; keys_unique={}; owner_missing={}; basis_missing={}; und_lang={}</p></encodingDesc>",
            items.len(),
            keys_unique.len(),
            owner_missing,
            basis_missing,
            und_lang
        ),
        format!(
            "    <descrip type=\"profile\">{}</descrip>",
            crate::termbase::tbx::PROFILE_TERM
        ),
        format!(
            "    <descrip type=\"profileVersion\">{}</descrip>",
            crate::termbase::tbx::PROFILE_VERSION
        ),
        "  </tbxHeader>".to_string(),
        "  <text>".to_string(),
        "    <body>".to_string(),
    ];
    let mut used: HashSet<String> = HashSet::new();
    for rec in items {
        let id = if rec.id.is_empty() {
            ident(&rec.key, &mut used)
        } else {
            rec.id.clone()
        };
        out.push(format!("      <conceptEntry id={}>", quote_attr(&id)));
        if !rec.key.is_empty() {
            out.push(format!(
                "        <descrip type=\"key\">{}</descrip>",
                xml_escape(&rec.key)
            ));
        }
        for (typ, key) in DESCRIP {
            let val = if key == "order" {
                rec.order.to_string()
            } else {
                rec.get(key).trim().to_string()
            };
            if !val.is_empty() && !(typ == "order" && val == "0") {
                out.push(format!(
                    "        <descrip type=\"{typ}\">{}</descrip>",
                    xml_escape(&val)
                ));
            }
        }
        if !rec.source.is_empty() {
            let lang = if rec.source_lang.trim().is_empty() {
                source_lang(&rec.source, &rec.first).to_string()
            } else {
                rec.source_lang.trim().to_string()
            };
            out.push(format!(
                "        <langSec xml:lang={}><termSec><term>{}</term></termSec></langSec>",
                quote_attr(&lang),
                xml_escape(&rec.source)
            ));
        }
        if !rec.target.is_empty() {
            out.push(format!(
                "        <langSec xml:lang={}><termSec><term>{}</term></termSec></langSec>",
                quote_attr("zh-Hans"),
                xml_escape(&rec.target)
            ));
        }
        out.push("      </conceptEntry>".to_string());
    }
    out.extend(["    </body>".to_string(), "  </text>".to_string(), "</tbx>".to_string()]);
    format!("{}\n", out.join("\n"))
}

fn parse_tbx(path: &Path) -> Result<Vec<Rec>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let doc = roxmltree::Document::parse(&text).map_err(|e| e.to_string())?;
    let mut items = Vec::new();
    for ce in doc
        .root_element()
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "conceptEntry" && n.tag_name().namespace() == Some(NS))
    {
        let id = ce.attribute("id").unwrap_or("");
        let mut rec = base(id, "", "");
        rec.id = id.to_string();
        for d in ce
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "descrip" && n.tag_name().namespace() == Some(NS))
        {
            let typ = d.attribute("type").unwrap_or("");
            let val = d.text().unwrap_or("").trim().to_string();
            match typ {
                "subjectField" => rec.field = val,
                "definition" => rec.definition = val,
                "relatedConcept" => rec.relation = val,
                "source" => rec.source_ref = val,
                "context" => rec.context = val,
                "grammar" => rec.grammar = val,
                "crossReference" => rec.crossref = val,
                "status" => rec.status = val,
                "date" => rec.date = val,
                "owner" => rec.owner = val,
                "view" => rec.view = val,
                "section" => rec.section = val,
                "order" => rec.order = val.parse().unwrap_or(0),
                "firstOccurrence" => rec.first = val,
                "alias" => rec.alias = val,
                "nationality" => rec.nationality = val,
                "life" => rec.life = val,
                _ => {}
            }
        }
        for ls in ce
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "langSec" && n.tag_name().namespace() == Some(NS))
        {
            let term = ls
                .children()
                .find(|n| n.is_element() && n.tag_name().name() == "termSec" && n.tag_name().namespace() == Some(NS))
                .and_then(|ts| {
                    ts.children().find(|n| {
                        n.is_element() && n.tag_name().name() == "term" && n.tag_name().namespace() == Some(NS)
                    })
                });
            let Some(term) = term else { continue };
            let lang = ls.attribute((XML_LANG_NS, "lang")).unwrap_or("");
            if lang.starts_with("zh") {
                rec.target = term.text().unwrap_or("").trim().to_string();
            } else {
                rec.source = term.text().unwrap_or("").trim().to_string();
                rec.source_lang = lang.to_string();
            }
        }
        items.push(rec);
    }
    Ok(items)
}

fn py_repr(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
}

fn validate(items: &[Rec]) -> serde_json::Value {
    let mut errors: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for rec in items {
        let ident = rec.id.trim();
        let label = if ident.is_empty() { "<无 id>" } else { ident };
        if ident.is_empty() {
            errors.push("缺 conceptEntry/@id".to_string());
        } else if seen.contains(ident) {
            errors.push(format!("重复 conceptEntry/@id: {ident}"));
        }
        seen.insert(ident.to_string());
        if rec.source.trim().is_empty() && rec.target.trim().is_empty() {
            errors.push(format!("{label} 缺 term"));
        }
        let status = rec.status.trim();
        if !STATUSES.contains(&status) {
            errors.push(format!("{label} 状态非法: {}", py_repr(status)));
        }
        if !DATE_RE.is_match(rec.date.trim()) {
            errors.push(format!("{label} 日期缺失或非 YYYY-MM-DD"));
        }
        if rec.owner.trim().is_empty() {
            errors.push(format!("{label} 缺 owner"));
        }
        if !VIEWS.contains(&rec.view.as_str()) {
            errors.push(format!("{label} view 非法: {}", py_repr(&rec.view)));
        }
        if status == "current" && rec.definition.trim().is_empty() {
            warnings.push(format!("{label} 当前术语缺定义（2026-12-01 起新登记须补）"));
        }
    }
    json!({"errors": errors, "warnings": warnings, "count": items.len()})
}

fn render_view(items: &[Rec], view: &str) -> String {
    let cols: &[&str] = if view == "shu-yu" {
        &["键", "原文", "译法", "首现", "依据", "裁定日期"]
    } else {
        &["原文", "别名", "译法", "籍属", "生卒", "首现", "依据", "裁定日期"]
    };
    let mut picked: Vec<&Rec> = items.iter().filter(|r| r.view == view).collect();
    picked.sort_by(|a, b| (a.order, &a.key).cmp(&(b.order, &b.key)));
    let mut out = vec![
        format!("| {} |", cols.join(" | ")),
        format!("| {} |", vec!["---"; cols.len()].join(" | ")),
    ];
    for r in picked {
        let vals = |c: &str| -> String {
            let v = match c {
                "键" => &r.key,
                "原文" => &r.source,
                "别名" => &r.alias,
                "译法" => &r.target,
                "籍属" => &r.nationality,
                "生卒" => &r.life,
                "首现" => &r.first,
                "依据" => &r.source_ref,
                "裁定日期" => &r.date,
                _ => "",
            };
            if v.is_empty() {
                "—".to_string()
            } else {
                v.replace('|', "\\|")
            }
        };
        out.push(format!(
            "| {} |",
            cols.iter().map(|c| vals(c)).collect::<Vec<_>>().join(" | ")
        ));
    }
    format!("{}\n", out.join("\n"))
}

fn write_sample(
    out_tbx: &Path,
    views_dir: &Path,
    n: usize,
    reg: &[Row],
    con: &[Row],
    name: &[Row],
) -> Result<Vec<Rec>, String> {
    let items = migrate_items(reg, con, name, n);
    let mut errors: Vec<String> = Vec::new();
    if let Err(e) = crate::atomic_file::write_atomic_str(out_tbx, &render(&items)) {
        errors.push(format!("写 {} 失败：{e}", out_tbx.display()));
    }
    match std::fs::create_dir_all(views_dir) {
        Ok(()) => {
            for (view, fn_name) in [("shu-yu", "shu-yu-sample.md"), ("ren-ming", "ren-ming-sample.md")] {
                let body = render_view(&items, view);
                let title = format!(
                    "# TBX 迁移样本视图：{view}\n\n> 由 `baseline/termbase-sample.tbx` 生成，仅供往返验收；不替代正式两表。\n\n"
                );
                let out = views_dir.join(fn_name);
                if let Err(e) = crate::atomic_file::write_atomic_str(&out, &format!("{title}{body}")) {
                    errors.push(format!("写 {} 失败：{e}", out.display()));
                }
            }
        }
        Err(e) => errors.push(format!("建 {} 失败：{e}", views_dir.display())),
    }
    if errors.is_empty() {
        Ok(items)
    } else {
        Err(errors.join("；"))
    }
}

fn rel_display(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

fn missing(p: &Path) -> Envelope {
    Envelope::new("termbase.tbx", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
        "E_INPUT_MISSING",
        format!("输入缺失: {}", p.display()),
    )])
}

fn data_error(msg: String) -> Envelope {
    Envelope::new("termbase.tbx", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_DATA_ERROR", msg)])
}

pub fn run(
    root: &Path,
    registry: Option<&str>,
    concepts_path: Option<&str>,
    names: Option<&str>,
    out: Option<&str>,
    check: Option<&str>,
    sample_out: Option<&str>,
    sample_views: Option<&str>,
    sample_n: usize,
) -> Envelope {
    let reg: PathBuf = registry.map_or_else(|| root.join("zh/shu-yu-biao.md"), |p| root.join(p));
    let con: PathBuf = concepts_path.map_or_else(|| root.join("baseline/term-concepts.md"), |p| root.join(p));
    let name: PathBuf = names.map_or_else(|| root.join("zh/ren-ming-biao.md"), |p| root.join(p));
    if let Some(check_path) = check {
        let p = root.join(check_path);
        if !p.is_file() {
            return missing(&p);
        }
        let items = match parse_tbx(&p) {
            Ok(v) => v,
            Err(e) => {
                return Envelope::new("termbase.tbx", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_DATA_ERROR", e)]);
            }
        };
        let result = validate(&items);
        let errors = result["errors"].as_array().map_or(0, Vec::len);
        let mut env =
            Envelope::new("termbase.tbx", if errors == 0 { EXIT_OK } else { EXIT_VIOLATION }).with_data(result);
        if errors > 0 {
            env = env.with_errors(vec![Diagnostic::error(
                "E_TBX_INVALID",
                format!("TBX 校验失败：{errors} 项"),
            )]);
        }
        return env;
    }
    if let Some(sample_out) = sample_out {
        let Some(views) = sample_views else {
            return Envelope::new("termbase.tbx", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_INPUT_MISSING",
                "--sample-out 须同时给 --sample-views",
            )]);
        };
        for p in [&reg, &con, &name] {
            if !p.is_file() {
                return missing(p);
            }
        }
        let reg_rows = match parse_rows(&reg) {
            Ok(v) => v,
            Err(e) => return data_error(e),
        };
        let con_rows = match parse_rows(&con) {
            Ok(v) => v,
            Err(e) => return data_error(e),
        };
        let name_rows = match parse_rows(&name) {
            Ok(v) => v,
            Err(e) => return data_error(e),
        };
        let sample_out_path = root.join(sample_out);
        let views_path = root.join(views);
        let items = match write_sample(
            &sample_out_path,
            &views_path,
            sample_n,
            &reg_rows,
            &con_rows,
            &name_rows,
        ) {
            Ok(v) => v,
            Err(e) => {
                return Envelope::new("termbase.tbx", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_WRITE", e)]);
            }
        };
        return Envelope::new("termbase.tbx", EXIT_OK).with_data(json!({
            "items": items.len(),
            "out": rel_display(root, &sample_out_path),
            "views": rel_display(root, &views_path),
        }));
    }
    for p in [&reg, &con] {
        if !p.is_file() {
            return missing(p);
        }
    }
    let reg_rows = match parse_rows(&reg) {
        Ok(v) => v,
        Err(e) => return data_error(e),
    };
    let con_rows = match parse_rows(&con) {
        Ok(v) => v,
        Err(e) => return data_error(e),
    };
    let items = match concepts(&reg_rows, &con_rows) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("termbase.tbx", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_DATA_ERROR", e)]);
        }
    };
    let text = render(&items);
    if let Some(out) = out {
        let out_path = root.join(out);
        if let Err(e) = crate::atomic_file::write_atomic_str(&out_path, &text) {
            return Envelope::new("termbase.tbx", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_DATA_ERROR", e.to_string())]);
        }
        Envelope::new("termbase.tbx", EXIT_OK).with_data(json!({
            "items": items.len(),
            "out": rel_display(root, &out_path),
        }))
    } else {
        Envelope::new("termbase.tbx", EXIT_OK).with_data(json!({
            "items": items.len(),
            "text": text,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_lang_routes_by_script() {
        assert_eq!(source_lang("Dasein", ""), "en");
        assert_eq!(source_lang("—", ""), "en");
        assert_eq!(source_lang("物自体", ""), "zh-Hant");
        assert_eq!(source_lang("物自体", "japanese-aesthetics"), "ja");
        assert_eq!(source_lang("κατηγορία", ""), "el");
        assert_eq!(source_lang("存在", ""), "zh-Hant");
    }

    #[test]
    fn ident_sanitizes_and_dedupes() {
        let mut used = HashSet::new();
        assert_eq!(ident("a b/c", &mut used), "a-b-c");
        used.insert("a-b-c".to_string());
        assert_eq!(ident("a b/c", &mut used), "a-b-c-2");
        assert_eq!(ident("123", &mut HashSet::new()), "k123");
    }

    #[test]
    fn render_and_validate_roundtrip() {
        let mut rec = base("Key", "Dasein", "此在");
        rec.definition = "定义".to_string();
        rec.date = "2026-12-01".to_string();
        let text = render(&[rec]);
        assert!(text.contains("<descrip type=\"definition\">定义</descrip>"));
        assert!(text.contains("<langSec xml:lang=\"en\">"));
        let dir = std::env::temp_dir().join(format!("sep-tbx-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.tbx");
        std::fs::write(&p, &text).unwrap();
        let items = parse_tbx(&p).unwrap();
        let main = crate::termbase::tbx::parse(&p).expect("主 TBX 解析器应接受兼容导出");
        assert_eq!(main.records.len(), 1);
        assert_eq!(main.records[0].key, "Key");
        assert_eq!(main.records[0].source_ref, "");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].source, "Dasein");
        assert_eq!(items[0].target, "此在");
        assert_eq!(validate(&items)["errors"].as_array().unwrap().len(), 0);
    }

    // ---- 080 补遗：tbx_export 解析／校验／导出／样本 ----

    fn tbx_write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(p, content).unwrap();
    }

    const TBX_REG: &str = "## A\n\n| 键 | 原文 | 译法 | 首现（slug 或书目） | 依据 | 裁定日期 |\n| ---- | ---- | ---- | ---- | ---- | ---- |\n| Alpha | Dasein | 此在 | a/demo | ADR | 2026-12-01 |\n| Beta | — | 乙 | b/demo | ADR | 2026-12-02 |\n| Gamma | GammaSrc | 伽马 | g/demo | ADR | 2026-12-04 |\n";
    const TBX_CON: &str = "| 键 | 定义 | 学科域 | 概念关系 | 依据 | 裁定日期 |\n| ---- | ---- | ---- | ---- | ---- | ---- |\n| Alpha | 定义A | 本体论 | 相关 Beta | 依据A | 2026-12-03 |\n| Gamma | 定义G | 认识论 | — | 依据G | 2026-12-04 |\n";
    const TBX_REN: &str = "## A\n\n| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现（slug 或书目） | 依据 | 裁定日期 |\n| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |\n| Abelard | 阿伯 | 阿伯拉尔 | 法国 | 1079-1142 | demo | ADR | 2026-12-05 |\n";

    fn tbx_root(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-tbxexp-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        tbx_write(&root, "zh/shu-yu-biao.md", TBX_REG);
        tbx_write(&root, "baseline/term-concepts.md", TBX_CON);
        tbx_write(&root, "zh/ren-ming-biao.md", TBX_REN);
        root
    }

    #[test]
    fn parse_rows_reports_missing_files_and_column_mismatches() {
        // C-22 回归：读失败曾返回空表；列数不符曾静默截断／补空。
        let root = tbx_root("parse-err");
        let err = parse_rows(&root.join("zh/not-there.md")).unwrap_err();
        assert!(err.contains("读取"), "{err}");

        tbx_write(
            &root,
            "zh/few-cols.md",
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| ---- | ---- | ---- | ---- | ---- | ---- |\n| A | a | 甲 | x | 依据 |\n",
        );
        let err = parse_rows(&root.join("zh/few-cols.md")).unwrap_err();
        assert!(err.contains("列数") && err.contains("6") && err.contains("5"), "{err}");

        tbx_write(
            &root,
            "zh/extra-cols.md",
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| ---- | ---- | ---- | ---- | ---- | ---- |\n| A | a | 甲 | x | 依据 | 2026-12-01 | 多余 |\n",
        );
        let err = parse_rows(&root.join("zh/extra-cols.md")).unwrap_err();
        assert!(err.contains("列数") && err.contains("7"), "{err}");

        // 主路径：列数不符必须显式数据错误，不得静默导出残缺 TBX。
        tbx_write(
            &root,
            "zh/shu-yu-biao.md",
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| ---- | ---- | ---- | ---- | ---- | ---- |\n| Alpha | Dasein | 此在 |\n",
        );
        let env = run(&root, None, None, None, None, None, None, None, 0);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_DATA_ERROR"), "{:?}", env.errors);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn escape_and_attr_helpers() {
        assert_eq!(xml_escape("a<b&c>d"), "a&lt;b&amp;c&gt;d");
        assert_eq!(quote_attr("a\"b\nc\td\re&f"), "\"a&quot;b&#10;c&#9;d&#13;e&amp;f\"");
        assert_eq!(py_repr("a'b\\c"), "'a\\'b\\\\c'");
    }

    #[test]
    fn parse_rows_and_concepts_merge_concept_fields() {
        let root = tbx_root("concepts");
        let reg = parse_rows(&root.join("zh/shu-yu-biao.md")).unwrap();
        let con = parse_rows(&root.join("baseline/term-concepts.md")).unwrap();
        assert_eq!(reg.len(), 3);
        assert_eq!(reg[0].section, "A");
        assert_eq!(con.len(), 2);
        let items = concepts(&reg, &con).unwrap();
        assert_eq!(items.len(), 3);
        assert_eq!(reg.len(), 3);
        let alpha = items.iter().find(|r| r.key == "Alpha").unwrap();
        assert_eq!(alpha.source, "Dasein");
        assert_eq!(alpha.target, "此在");
        assert_eq!(alpha.definition, "定义A");
        assert_eq!(alpha.field, "本体论");
        assert_eq!(alpha.relation, "相关 Beta");
        assert_eq!(alpha.date, "2026-12-03", "概念表非空日期应覆盖登记日期");
        assert_eq!(alpha.source_ref, "依据A");
        assert_eq!(alpha.first, "a/demo");
        let beta = items.iter().find(|r| r.key == "Beta").unwrap();
        assert_eq!(beta.source, "", "空占位符 — 归一为空");
        assert_eq!(beta.date, "2026-12-02");
        let gamma = items.iter().find(|r| r.key == "Gamma").unwrap();
        assert_eq!(gamma.definition, "定义G");
        assert_eq!(gamma.source, "GammaSrc");
        // 重复键／空键错误分支
        let dup = [Row::default(), Row::default()].map(|_| {
            let mut r = Row::default();
            r.cells.push(("键".to_string(), "Alpha".to_string()));
            r
        });
        assert!(concepts(&dup, &[]).err().unwrap_or_default().contains("键重复"));
        let mut empty = Row::default();
        empty.cells.push(("键".to_string(), " ".to_string()));
        assert!(concepts(&[empty], &[]).err().unwrap_or_default().contains("空键行"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn migrate_items_limits_and_maps_views() {
        let root = tbx_root("migrate");
        let reg = parse_rows(&root.join("zh/shu-yu-biao.md")).unwrap();
        let con = parse_rows(&root.join("baseline/term-concepts.md")).unwrap();
        let name = parse_rows(&root.join("zh/ren-ming-biao.md")).unwrap();
        let items = migrate_items(&reg, &con, &name, 10);
        assert_eq!(items.len(), 4);
        let a = items.iter().find(|r| r.key == "Alpha").unwrap();
        assert_eq!(a.view, "shu-yu");
        assert_eq!(a.section, "A");
        assert_eq!(a.definition, "定义A");
        let p = items.iter().find(|r| r.key == "Abelard").unwrap();
        assert_eq!(p.view, "ren-ming");
        assert_eq!(p.alias, "阿伯");
        assert_eq!(p.nationality, "法国");
        assert_eq!(p.life, "1079-1142");
        assert_eq!(p.definition, "人名条目");
        assert_eq!(p.field, "人名");
        // limit=1 每类各取 1 条
        let limited = migrate_items(&reg, &con, &name, 1);
        assert_eq!(limited.len(), 2);
        assert_eq!(limited[0].key, "Alpha");
        assert_eq!(limited[1].key, "Abelard");
        assert!(migrate_items(&reg, &con, &name, 0).is_empty());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn render_view_formats_and_escapes_cells() {
        let mut a = base("K1", "", "A|B");
        a.date = "2026-12-01".to_string();
        a.first = "demo".to_string();
        let mut p = base("P", "Abelard", "阿伯拉尔");
        p.view = "ren-ming".to_string();
        p.alias = "阿伯".to_string();
        p.date = "2026-12-02".to_string();
        let shu = render_view(&[a, p.clone()], "shu-yu");
        assert!(
            shu.starts_with("| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |"),
            "{shu}"
        );
        assert!(shu.contains("| K1 | — | A\\|B | demo | — | 2026-12-01 |"), "{shu}");
        assert!(!shu.contains("Abelard"), "{shu}");
        let ren = render_view(&[p], "ren-ming");
        assert!(
            ren.starts_with("| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现 | 依据 | 裁定日期 |"),
            "{ren}"
        );
        assert!(
            ren.contains("| Abelard | 阿伯 | 阿伯拉尔 | — | — | — | — | 2026-12-02 |"),
            "{ren}"
        );
    }

    #[test]
    fn validate_reports_errors_and_warnings() {
        let mut bad = base("", "", "");
        bad.status = "weird".to_string();
        bad.view = "bad".to_string();
        bad.date = "2026/12/01".to_string();
        bad.owner.clear();
        let res = validate(&[bad]);
        let errs = res["errors"].as_array().unwrap();
        let all = errs
            .iter()
            .map(|v| v.as_str().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("|");
        for needle in [
            "缺 conceptEntry/@id",
            "缺 term",
            "状态非法",
            "日期缺失",
            "缺 owner",
            "view 非法",
        ] {
            assert!(all.contains(needle), "缺 {needle}: {all}");
        }
        let mut cur = base("K", "S", "T");
        cur.id = "K".to_string();
        cur.date = "2026-12-01".to_string();
        let res = validate(&[cur.clone(), cur]);
        assert!(
            res["errors"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v.as_str().unwrap_or("").contains("重复 conceptEntry/@id"))
        );
        assert!(
            res["warnings"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v.as_str().unwrap_or("").contains("缺定义"))
        );
    }

    #[test]
    fn run_export_check_and_sample_paths() {
        let root = tbx_root("run");
        // 导出为文本（不写盘）
        let env = run(&root, None, None, None, None, None, None, None, 0);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["items"], 3);
        let text = env.data["text"].as_str().unwrap();
        assert!(
            text.contains("<tbx") && text.contains("conceptEntry"),
            "{}",
            &text[..200.min(text.len())]
        );
        // 写盘（out 父目录需已存在）
        std::fs::create_dir_all(root.join("out")).unwrap();
        let env = run(&root, None, None, None, Some("out/terms.tbx"), None, None, None, 0);
        assert_eq!(env.data["out"], "out/terms.tbx");
        assert!(root.join("out/terms.tbx").is_file());
        // 校验：缺文件 / 坏 XML / 好文件 / 违规文件
        let env = run(&root, None, None, None, None, Some("nope.tbx"), None, None, 0);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        tbx_write(&root, "badxml.tbx", "<not-xml");
        let env = run(&root, None, None, None, None, Some("badxml.tbx"), None, None, 0);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        let env = run(&root, None, None, None, None, Some("out/terms.tbx"), None, None, 0);
        assert_eq!(env.exit_code, EXIT_OK, "{:?} data={}", env.errors, env.data);
        let bad_tbx = text.replace("type=\"status\">current", "type=\"status\">weird");
        tbx_write(&root, "bad-status.tbx", &bad_tbx);
        let env = run(&root, None, None, None, None, Some("bad-status.tbx"), None, None, 0);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert!(env.errors.iter().any(|e| e.code == "E_TBX_INVALID"));
        // 样本：缺 --sample-views
        let env = run(&root, None, None, None, None, None, Some("sample.tbx"), None, 1);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        let env = run(
            &root,
            None,
            None,
            None,
            None,
            None,
            Some("sample.tbx"),
            Some("views"),
            1,
        );
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["items"], 2);
        assert!(root.join("sample.tbx").is_file());
        assert!(root.join("views/shu-yu-sample.md").is_file());
        assert!(root.join("views/ren-ming-sample.md").is_file());
        // 缺登记册
        std::fs::remove_file(root.join("zh/shu-yu-biao.md")).unwrap();
        let env = run(&root, None, None, None, None, None, None, None, 0);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        // 重复键 → 数据错误
        tbx_write(
            &root,
            "zh/shu-yu-biao.md",
            &format!("{TBX_REG}| Alpha | — | 重 | a/demo | ADR | 2026-12-01 |\n"),
        );
        let env = run(&root, None, None, None, None, None, None, None, 0);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn sample_write_failures_return_e_write() {
        // 目标路径被目录占位 → 原子写替换失败必须显式报 E_WRITE，不得静默 EXIT_OK
        let root = tbx_root("sample-write-fail");
        std::fs::create_dir_all(root.join("blocked/sample.tbx")).unwrap();
        let env = run(
            &root,
            None,
            None,
            None,
            None,
            None,
            Some("blocked/sample.tbx"),
            Some("views"),
            1,
        );
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_WRITE"), "{:?}", env.errors);
        // 视图目录被普通文件占位 → create_dir_all 失败同样显式报 E_WRITE
        let root2 = tbx_root("sample-views-fail");
        tbx_write(&root2, "views", "not a directory");
        let env = run(
            &root2,
            None,
            None,
            None,
            None,
            None,
            Some("sample.tbx"),
            Some("views"),
            1,
        );
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_WRITE"), "{:?}", env.errors);
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_dir_all(&root2).ok();
    }
}
