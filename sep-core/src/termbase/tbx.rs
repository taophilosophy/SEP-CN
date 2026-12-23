//! TBX-Core 记录、id、语言标签与确定性序列化（profile v2）。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use regex::Regex;
use sha2::{Digest, Sha256};

pub const NS: &str = "urn:iso:std:iso:30042:ed-2";
pub const PROFILE_TERM: &str = "sep-cn/term";
pub const PROFILE_PERSON: &str = "sep-cn/person";
/// 073-F2：Q-T 准术语层，独立文件，上限 200 条（ADR-0118）。
pub const PROFILE_QUOTATION: &str = "sep-cn/quotation";
/// terms／persons 字段序未变，不 bump（profile v1 §6 变更程序）。
pub const PROFILE_VERSION: &str = "1";
/// 新增 quotation 类型引入 profileVersion=2，仅 quotations.tbx 使用。
pub const PROFILE_VERSION_QUOTATION: &str = "2";
pub const SORT_PROFILE: &str = "v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Terms,
    Persons,
    Quotations,
}

impl Kind {
    pub fn prefix(self) -> &'static str {
        match self {
            Kind::Terms => "t-",
            Kind::Persons => "p-",
            Kind::Quotations => "q-",
        }
    }

    pub fn profile(self) -> &'static str {
        match self {
            Kind::Terms => PROFILE_TERM,
            Kind::Persons => PROFILE_PERSON,
            Kind::Quotations => PROFILE_QUOTATION,
        }
    }

    pub fn view(self) -> &'static str {
        match self {
            Kind::Terms => "shu-yu",
            Kind::Persons => "ren-ming",
            Kind::Quotations => "quotation",
        }
    }

    pub fn file_name(self) -> &'static str {
        match self {
            Kind::Terms => "terms.tbx",
            Kind::Persons => "persons.tbx",
            Kind::Quotations => "quotations.tbx",
        }
    }

    pub fn source_desc(self) -> &'static str {
        match self {
            Kind::Terms => "SEP-CN 术语表（zh/shu-yu-biao.md＋baseline/term-concepts.md）",
            Kind::Persons => "SEP-CN 人名表（zh/ren-ming-biao.md）",
            Kind::Quotations => "SEP-CN 引文层（baseline/citations/citations.json Q-T 候选）",
        }
    }

    /// profileVersion：两表沿用 1；quotations 为 2（ADR-0118）。
    pub fn profile_version(self) -> &'static str {
        match self {
            Kind::Quotations => PROFILE_VERSION_QUOTATION,
            Kind::Terms | Kind::Persons => PROFILE_VERSION,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Record {
    pub id: String,
    pub key: String,
    /// Q-T 条目类型标记（profile v2：`descrip type="quotation"`）。
    pub quotation: String,
    pub former_id: String,
    pub source: String,
    pub target: String,
    pub source_lang: String,
    pub field: String,
    pub definition: String,
    pub relation: String,
    pub source_ref: String,
    pub context: String,
    pub grammar: String,
    pub crossref: String,
    pub status: String,
    pub date: String,
    pub owner: String,
    pub view: String,
    pub section: String,
    pub order: usize,
    pub first: String,
    pub alias: String,
    pub nationality: String,
    pub life: String,
}

impl Record {
    pub fn base(kind: Kind, key: &str, source: &str, target: &str) -> Self {
        Self {
            id: id_for(kind, key),
            key: key.to_string(),
            quotation: if kind == Kind::Quotations {
                "true".to_string()
            } else {
                String::new()
            },
            former_id: String::new(),
            source: source.to_string(),
            target: target.to_string(),
            source_lang: source_lang(source, ""),
            field: String::new(),
            definition: String::new(),
            relation: String::new(),
            source_ref: String::new(),
            context: String::new(),
            grammar: String::new(),
            crossref: String::new(),
            status: "current".to_string(),
            date: String::new(),
            owner: "术语员".to_string(),
            view: kind.view().to_string(),
            section: String::new(),
            order: 0,
            first: String::new(),
            alias: String::new(),
            nationality: String::new(),
            life: String::new(),
        }
    }
}

pub fn id_for(kind: Kind, key: &str) -> String {
    let digest = Sha256::digest(key.as_bytes());
    let hex = crate::hex_lower(digest);
    format!("{}{}", kind.prefix(), &hex[..16])
}

pub fn source_lang(source: &str, first: &str) -> String {
    let text = source.trim();
    if text.is_empty() || text == "—" {
        return "en".to_string();
    }
    if text.chars().any(|c| ('\u{3040}'..='\u{30ff}').contains(&c)) {
        return "ja".to_string();
    }
    if text.chars().any(|c| ('\u{3400}'..='\u{9fff}').contains(&c)) {
        if first.starts_with("japanese-aesthetics") || first.starts_with("kokugaku-school") {
            return "ja".to_string();
        }
        return "zh-Hant".to_string();
    }
    if text.chars().any(|c| ('\u{0600}'..='\u{06ff}').contains(&c)) {
        return "ar".to_string();
    }
    if text.chars().any(|c| ('\u{0900}'..='\u{097f}').contains(&c)) {
        return "sa".to_string();
    }
    if text.chars().any(|c| ('\u{0370}'..='\u{03ff}').contains(&c)) {
        return "el".to_string();
    }
    if text.chars().any(|c| ('\u{0400}'..='\u{04ff}').contains(&c)) {
        return "ru".to_string();
    }
    if text.chars().any(|c| ('\u{0590}'..='\u{05ff}').contains(&c)) {
        return "he".to_string();
    }
    if text.is_ascii() {
        return "en".to_string();
    }
    "und".to_string()
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[derive(Debug, Clone, Default)]
pub struct HeaderCounts {
    pub entries: usize,
    pub keys_unique: usize,
    pub owner_missing: usize,
    pub basis_missing: usize,
    pub und_lang: usize,
}

impl HeaderCounts {
    pub fn line(&self) -> String {
        format!(
            "entries={}; keys_unique={}; owner_missing={}; basis_missing={}; und_lang={}",
            self.entries, self.keys_unique, self.owner_missing, self.basis_missing, self.und_lang
        )
    }
}

pub fn counts(records: &[Record]) -> HeaderCounts {
    let mut keys = BTreeSet::new();
    let mut owner_missing = 0;
    let mut basis_missing = 0;
    let mut und_lang = 0;
    for r in records {
        keys.insert(r.key.clone());
        if r.owner.trim().is_empty() {
            owner_missing += 1;
        }
        if r.source_ref.trim().is_empty() {
            basis_missing += 1;
        }
        if r.source_lang == "und" {
            und_lang += 1;
        }
    }
    HeaderCounts {
        entries: records.len(),
        keys_unique: keys.len(),
        owner_missing,
        basis_missing,
        und_lang,
    }
}

pub(crate) fn sorted(records: &[Record]) -> Vec<&Record> {
    let mut refs: Vec<&Record> = records.iter().collect();
    refs.sort_by(|a, b| {
        a.section
            .as_bytes()
            .cmp(b.section.as_bytes())
            .then(a.order.cmp(&b.order))
            .then(a.id.cmp(&b.id))
    });
    refs
}

pub(crate) fn descrip_lines(rec: &Record) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = Vec::new();
    out.push(("key", rec.key.clone()));
    if !rec.quotation.is_empty() {
        out.push(("quotation", rec.quotation.clone()));
    }
    if !rec.former_id.is_empty() {
        out.push(("formerId", rec.former_id.clone()));
    }
    if !rec.field.is_empty() {
        out.push(("subjectField", rec.field.clone()));
    }
    if !rec.definition.is_empty() {
        out.push(("definition", rec.definition.clone()));
    }
    if !rec.relation.is_empty() {
        out.push(("relatedConcept", rec.relation.clone()));
    }
    if !rec.source_ref.is_empty() {
        out.push(("source", rec.source_ref.clone()));
    }
    if !rec.context.is_empty() {
        out.push(("context", rec.context.clone()));
    }
    if !rec.grammar.is_empty() {
        out.push(("grammar", rec.grammar.clone()));
    }
    if !rec.crossref.is_empty() {
        out.push(("crossReference", rec.crossref.clone()));
    }
    out.push(("status", rec.status.clone()));
    out.push(("date", rec.date.clone()));
    out.push(("owner", rec.owner.clone()));
    out.push(("view", rec.view.clone()));
    if !rec.section.is_empty() {
        out.push(("section", rec.section.clone()));
    }
    out.push(("order", rec.order.to_string()));
    if !rec.first.is_empty() {
        out.push(("firstOccurrence", rec.first.clone()));
    }
    if !rec.alias.is_empty() {
        out.push(("alias", rec.alias.clone()));
    }
    if !rec.nationality.is_empty() {
        out.push(("nationality", rec.nationality.clone()));
    }
    if !rec.life.is_empty() {
        out.push(("life", rec.life.clone()));
    }
    out
}

pub fn serialize(kind: Kind, records: &[Record], counts: &HeaderCounts) -> String {
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str(&format!(
        "<tbx xmlns=\"{}\" style=\"dct\" type=\"TBX-Core\" xml:lang=\"en\">\n",
        NS
    ));
    out.push_str("  <tbxHeader>\n");
    out.push_str(&format!(
        "    <fileDesc><sourceDesc><p>{}</p></sourceDesc></fileDesc>\n",
        escape(kind.source_desc())
    ));
    out.push_str(&format!(
        "    <encodingDesc><p>{}</p></encodingDesc>\n",
        escape(&counts.line())
    ));
    out.push_str(&format!("    <descrip type=\"profile\">{}</descrip>\n", kind.profile()));
    out.push_str(&format!(
        "    <descrip type=\"profileVersion\">{}</descrip>\n",
        kind.profile_version()
    ));
    out.push_str(&format!(
        "    <descrip type=\"sortProfile\">{}</descrip>\n",
        SORT_PROFILE
    ));
    out.push_str("  </tbxHeader>\n");
    out.push_str("  <text>\n    <body>\n");
    for rec in sorted(records) {
        out.push_str(&format!("      <conceptEntry id=\"{}\">\n", rec.id));
        for (typ, value) in descrip_lines(rec) {
            out.push_str(&format!(
                "        <descrip type=\"{}\">{}</descrip>\n",
                typ,
                escape(&value)
            ));
        }
        if !rec.source.is_empty() {
            let lang = if rec.source_lang.is_empty() {
                source_lang(&rec.source, &rec.first)
            } else {
                rec.source_lang.clone()
            };
            out.push_str(&format!(
                "        <langSec xml:lang=\"{}\"><termSec><term>{}</term></termSec></langSec>\n",
                lang,
                escape(&rec.source)
            ));
        }
        if !rec.target.is_empty() {
            out.push_str(&format!(
                "        <langSec xml:lang=\"zh-Hans\"><termSec><term>{}</term></termSec></langSec>\n",
                escape(&rec.target)
            ));
        }
        out.push_str("      </conceptEntry>\n");
    }
    out.push_str("    </body>\n  </text>\n</tbx>\n");
    out
}

#[derive(Debug, Clone)]
pub struct ParsedTbx {
    pub kind: Kind,
    /// 头部 `profileVersion` 声明；check 时与 kind.profile_version() 比对。
    pub version: String,
    pub header: HeaderCounts,
    pub records: Vec<Record>,
    pub raw: String,
}

fn attr(line: &str, name: &str) -> Option<String> {
    let needle = format!("{}=\"", name);
    let start = line.find(&needle)? + needle.len();
    let rest = &line[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn between(line: &str, open: &str, close: &str) -> Option<String> {
    let start = line.find(open)? + open.len();
    let rest = &line[start..];
    let end = rest.find(close)?;
    Some(rest[..end].to_string())
}

fn parse_counts(line: &str) -> Option<HeaderCounts> {
    let text = between(line, "<p>", "</p>")?;
    let mut h = HeaderCounts::default();
    for part in text.split(';') {
        let (k, v) = part.trim().split_once('=')?;
        let n: usize = v.trim().parse().ok()?;
        match k.trim() {
            "entries" => h.entries = n,
            "keys_unique" => h.keys_unique = n,
            "owner_missing" => h.owner_missing = n,
            "basis_missing" => h.basis_missing = n,
            "und_lang" => h.und_lang = n,
            _ => {}
        }
    }
    Some(h)
}

pub fn parse(path: &Path) -> Result<ParsedTbx, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    let mut kind: Option<Kind> = None;
    let mut version = String::new();
    let mut header: Option<HeaderCounts> = None;
    let mut records: Vec<Record> = Vec::new();
    let mut current: Option<Record> = None;
    let mut saw_root = false;

    for line in raw.lines() {
        let t = line.trim();
        if t.starts_with("<?xml") {
            continue;
        }
        if t.starts_with("<tbx ") {
            saw_root = true;
            if !t.contains(NS) || !t.contains("style=\"dct\"") || !t.contains("type=\"TBX-Core\"") {
                return Err("根元素缺少命名空间／style／type".to_string());
            }
            continue;
        }
        if t.starts_with("<encodingDesc>") {
            header = parse_counts(t);
            continue;
        }
        if t.starts_with("<descrip type=\"profile\">") {
            let v = between(t, ">", "</descrip>").unwrap_or_default();
            kind = match v.as_str() {
                PROFILE_TERM => Some(Kind::Terms),
                PROFILE_PERSON => Some(Kind::Persons),
                PROFILE_QUOTATION => Some(Kind::Quotations),
                other => return Err(format!("未知 profile: {}", other)),
            };
            continue;
        }
        if t.starts_with("<descrip type=\"profileVersion\">") {
            version = between(t, ">", "</descrip>").unwrap_or_default();
            continue;
        }
        if let Some(rest) = t.strip_prefix("<conceptEntry ") {
            if current.is_some() {
                return Err("conceptEntry 未闭合".to_string());
            }
            let id = attr(rest, "id").ok_or_else(|| "conceptEntry 缺 id".to_string())?;
            current = Some(Record {
                id,
                ..Default::default()
            });
            continue;
        }
        if t == "</conceptEntry>" {
            let rec = current.take().ok_or_else(|| "多余的 conceptEntry 结束".to_string())?;
            records.push(rec);
            continue;
        }
        if t.starts_with("<descrip ") {
            if current.is_none() {
                // 头部的 profile／profileVersion／sortProfile 声明
                continue;
            }
            let rec = current.as_mut().expect("current");
            let typ = attr(t, "type").ok_or_else(|| "descrip 缺 type".to_string())?;
            let value = between(t, ">", "</descrip>").unwrap_or_default();
            let value = unescape(&value);
            match typ.as_str() {
                "key" => rec.key = value,
                "quotation" => rec.quotation = value,
                "formerId" => rec.former_id = value,
                "subjectField" => rec.field = value,
                "definition" => rec.definition = value,
                "relatedConcept" => rec.relation = value,
                "source" => rec.source_ref = value,
                "context" => rec.context = value,
                "grammar" => rec.grammar = value,
                "crossReference" => rec.crossref = value,
                "status" => rec.status = value,
                "date" => rec.date = value,
                "owner" => rec.owner = value,
                "view" => rec.view = value,
                "section" => rec.section = value,
                "order" => rec.order = value.parse().map_err(|_| format!("order 非整数: {}", value))?,
                "firstOccurrence" => rec.first = value,
                "alias" => rec.alias = value,
                "nationality" => rec.nationality = value,
                "life" => rec.life = value,
                _ => return Err(format!("未登记 descrip type: {}", typ)),
            }
            continue;
        }
        if t.starts_with("<langSec ") {
            let rec = current.as_mut().ok_or_else(|| "langSec 在条目外".to_string())?;
            let lang = attr(t, "xml:lang").ok_or_else(|| "langSec 缺 xml:lang".to_string())?;
            let term = between(t, "<term>", "</term>").ok_or_else(|| "langSec 缺 term".to_string())?;
            let term = unescape(&term);
            if lang == "zh-Hans" {
                rec.target = term;
            } else {
                rec.source = term;
                rec.source_lang = lang;
            }
            continue;
        }
    }
    if current.is_some() {
        return Err("文件结束时 conceptEntry 未闭合".to_string());
    }
    if !saw_root {
        return Err("缺 tbx 根元素".to_string());
    }
    let kind = kind.ok_or_else(|| "缺 profile 声明".to_string())?;
    let header = header.ok_or_else(|| "缺 encodingDesc 计数摘要".to_string())?;
    Ok(ParsedTbx {
        kind,
        version,
        header,
        records,
        raw,
    })
}

pub fn validate(records: &[Record], kind: Kind) -> Vec<String> {
    let date_re = Regex::new(r"^\d{4}-\d{2}-\d{2}$").expect("date regex");
    let mut errors = Vec::new();
    if kind == Kind::Quotations && records.len() > 200 {
        errors.push(format!("Q-T 条目 {} 超过上限 200（ADR-0118）", records.len()));
    }
    let mut ids = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for rec in records {
        if rec.id.is_empty() {
            errors.push("缺 @id".to_string());
        } else if !ids.insert(rec.id.clone()) {
            errors.push(format!("重复 @id: {}", rec.id));
        }
        if rec.key.is_empty() {
            errors.push(format!("{} 缺 key", rec.id));
        } else if !keys.insert(rec.key.clone()) {
            errors.push(format!("重复 key: {}", rec.key));
        }
        if rec.source.is_empty() && rec.target.is_empty() {
            errors.push(format!("{} 缺 term", rec.id));
        }
        if !matches!(rec.status.as_str(), "candidate" | "current" | "deprecated") {
            errors.push(format!("{} status 非法: {}", rec.id, rec.status));
        }
        if !date_re.is_match(&rec.date) {
            errors.push(format!("{} date 非法: {}", rec.id, rec.date));
        }
        if rec.owner.trim().is_empty() {
            errors.push(format!("{} 缺 owner", rec.id));
        }
        if !(rec.section == "#" || (rec.section.len() == 1 && rec.section.as_bytes()[0].is_ascii_uppercase())) {
            errors.push(format!("{} section 非法: {}", rec.id, rec.section));
        }
        if rec.view != kind.view() {
            errors.push(format!("{} view 非法: {}", rec.id, rec.view));
        }
        let expect = id_for(kind, &rec.key);
        if rec.id != expect {
            errors.push(format!("{} id 与 key 不匹配（应为 {}）", rec.id, expect));
        }
        if kind == Kind::Quotations {
            if rec.status != "candidate" {
                errors.push(format!("{} Q-T 条目 status 须 candidate", rec.id));
            }
            for (name, value) in [
                ("definition", rec.definition.as_str()),
                ("subjectField", rec.field.as_str()),
                ("context", rec.context.as_str()),
            ] {
                if value.trim().is_empty() {
                    errors.push(format!("{} Q-T 条目缺 {}", rec.id, name));
                }
            }
            if rec.quotation.is_empty() {
                errors.push(format!("{} 缺 quotation 标记", rec.id));
            }
        }
    }
    errors
}

pub fn by_lang(records: &[Record]) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for r in records {
        *m.entry(r.source_lang.clone()).or_insert(0) += 1;
    }
    m
}

pub fn by_section(records: &[Record]) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for r in records {
        *m.entry(r.section.clone()).or_insert(0) += 1;
    }
    m
}

pub fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = path.file_name().and_then(|s| s.to_str()).unwrap_or("termbase.tbx");
    let tmp = path.with_file_name(format!(".{}.tmp-{}", file, std::process::id()));
    fs::write(&tmp, content.as_bytes())?;
    if fs::rename(&tmp, path).is_ok() {
        return Ok(());
    }
    if path.exists() {
        fs::remove_file(path)?;
        let r = fs::rename(&tmp, path);
        if r.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        return r;
    }
    let r = fs::rename(&tmp, path);
    if r.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_is_prefix_and_16_hex() {
        let id = id_for(Kind::Terms, "此在");
        assert!(id.starts_with("t-"));
        assert_eq!(id.len(), 18);
        assert!(id[2..].chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(id, id_for(Kind::Terms, "存在"));
        assert_eq!(id_for(Kind::Terms, "此在"), id);
    }

    #[test]
    fn lang_detection_matches_project_cases() {
        let cases = [
            ("阿闍梨", "kokugaku-school", "ja"),
            ("天照", "japanese-aesthetics", "ja"),
            ("سقراط", "islamic-philosophy", "ar"),
            ("शब्द", "kumaarila", "sa"),
            ("Abelard Peter", "abelard", "en"),
            ("Rāzī", "islamic-philosophy", "und"),
            ("仁", "confucius", "zh-Hant"),
        ];
        for (text, first, want) in cases {
            assert_eq!(source_lang(text, first), want, "{}", text);
        }
    }

    #[test]
    fn serialize_is_deterministic_and_orders_by_section_order() {
        let mut a = Record::base(Kind::Terms, "b", "B", "乙");
        a.section = "B".to_string();
        a.order = 0;
        a.date = "2026-12-01".to_string();
        a.source_ref = "ADR".to_string();
        let mut b = Record::base(Kind::Terms, "a", "A", "甲");
        b.section = "A".to_string();
        b.order = 1;
        b.date = "2026-12-01".to_string();
        b.source_ref = "ADR".to_string();
        let recs = vec![a, b];
        let c = counts(&recs);
        let x = serialize(Kind::Terms, &recs, &c);
        let y = serialize(Kind::Terms, &recs, &c);
        assert_eq!(x, y);
        let ia = x.find("id=\"t-").expect("entry");
        let ib = x.rfind("id=\"t-").expect("entry");
        assert!(ia < ib);
        assert!(x.contains("<descrip type=\"key\">a</descrip>"));
        assert!(x.contains("<descrip type=\"order\">1</descrip>"));
        assert!(x.ends_with("</tbx>\n"));
    }

    #[test]
    fn parse_roundtrips_serialized() {
        let mut r = Record::base(Kind::Terms, "此在", "Dasein", "此在");
        r.section = "A".to_string();
        r.order = 0;
        r.date = "2026-12-01".to_string();
        r.source_ref = "ADR & <x>".to_string();
        let recs = vec![r];
        let c = counts(&recs);
        let text = serialize(Kind::Terms, &recs, &c);
        let dir = std::env::temp_dir().join(format!("sep-tbx-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let p = dir.join("t.tbx");
        fs::write(&p, text.as_bytes()).expect("write");
        let parsed = parse(&p).expect("parse");
        assert_eq!(parsed.records.len(), 1);
        assert_eq!(parsed.records[0].source_ref, "ADR & <x>");
        assert_eq!(serialize(Kind::Terms, &parsed.records, &parsed.header), text);
    }

    #[test]
    fn quotations_cap_200() {
        let mut recs = Vec::new();
        for i in 0..201 {
            let mut r = Record::base(Kind::Quotations, &format!("key-{i}"), "src", "tgt");
            r.status = "candidate".to_string();
            r.definition = "定义".to_string();
            r.field = "形而上学与认识论.认识论".to_string();
            r.context = "语境".to_string();
            r.date = "2026-12-06".to_string();
            recs.push(r);
        }
        let errs = validate(&recs, Kind::Quotations);
        assert!(errs.iter().any(|e| e.contains("上限 200")), "{errs:?}");
    }

    #[test]
    fn profile_version_per_kind() {
        assert_eq!(Kind::Terms.profile_version(), "1");
        assert_eq!(Kind::Persons.profile_version(), "1");
        assert_eq!(Kind::Quotations.profile_version(), "2");
    }
}
