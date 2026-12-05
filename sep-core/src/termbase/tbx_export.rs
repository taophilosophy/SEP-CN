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
const STATUSES: [&str; 3] = ["candidate", "current", "deprecated"];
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

#[derive(Clone, Default)]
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

fn parse_rows(path: &Path) -> Vec<Row> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut header = default_header(path);
    let mut section = String::new();
    let mut out: Vec<Row> = Vec::new();
    for line in text.lines() {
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
        let mut r = Row::default();
        for (k, v) in header.iter().flatten().cloned().zip(cells.iter().cloned()) {
            r.cells.push((k, v));
        }
        r.section = section.clone();
        r.order = out.len();
        out.push(r);
    }
    out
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
    let mut out: Vec<String> = vec![
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>".to_string(),
        format!("<tbx xmlns=\"{NS}\" style=\"dct\" type=\"TBX-Core\" xml:lang=\"en\">"),
        "  <tbxHeader>".to_string(),
        "    <fileDesc><sourceDesc><p>SEP-CN 术语表（shu-yu-biao.md＋ren-ming-biao.md＋term-concepts.md）</p></sourceDesc></fileDesc>".to_string(),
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
                "        <langSec xml:lang=\"{lang}\"><termSec><term>{}</term></termSec></langSec>",
                xml_escape(&rec.source)
            ));
        }
        if !rec.target.is_empty() {
            out.push(format!(
                "        <langSec xml:lang=\"zh-Hans\"><termSec><term>{}</term></termSec></langSec>",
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

fn write_sample(out_tbx: &Path, views_dir: &Path, n: usize, reg: &Path, con: &Path, name: &Path) -> Vec<Rec> {
    let items = migrate_items(&parse_rows(reg), &parse_rows(con), &parse_rows(name), n);
    let _ = std::fs::write(out_tbx, render(&items));
    let _ = std::fs::create_dir_all(views_dir);
    for (view, fn_name) in [("shu-yu", "shu-yu-sample.md"), ("ren-ming", "ren-ming-sample.md")] {
        let body = render_view(&items, view);
        let title = format!(
            "# TBX 迁移样本视图：{view}\n\n> 由 `baseline/termbase-sample.tbx` 生成，仅供往返验收；不替代正式两表。\n\n"
        );
        let _ = std::fs::write(views_dir.join(fn_name), format!("{title}{body}"));
    }
    items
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

#[allow(clippy::too_many_arguments)]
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
        let sample_out_path = root.join(sample_out);
        let views_path = root.join(views);
        let items = write_sample(&sample_out_path, &views_path, sample_n, &reg, &con, &name);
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
    let items = match concepts(&parse_rows(&reg), &parse_rows(&con)) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("termbase.tbx", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_DATA_ERROR", e)]);
        }
    };
    let text = render(&items);
    if let Some(out) = out {
        let out_path = root.join(out);
        if let Err(e) = std::fs::write(&out_path, &text) {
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
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].source, "Dasein");
        assert_eq!(items[0].target, "此在");
        assert_eq!(validate(&items)["errors"].as_array().unwrap().len(), 0);
    }
}
