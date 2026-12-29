//! TBX-Core 记录、id、语言标签与确定性序列化（profile v2）。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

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

/// C-04：XML 属性值转义（含换行/制表符字符引用，与 tbx_export 同口径）。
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

fn valid_lang_tag(s: &str) -> bool {
    if s.is_empty() || s.len() > 64 {
        return false;
    }
    let mut parts = s.split('-');
    let Some(primary) = parts.next() else {
        return false;
    };
    if !(2..=8).contains(&primary.len()) || !primary.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    parts.all(|p| (1..=8).contains(&p.len()) && p.chars().all(|c| c.is_ascii_alphanumeric()))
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
        out.push_str(&format!("      <conceptEntry id={}>\n", quote_attr(&rec.id)));
        for (typ, value) in descrip_lines(rec) {
            out.push_str(&format!(
                "        <descrip type={}>{}</descrip>\n",
                quote_attr(typ),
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
                "        <langSec xml:lang={}><termSec><term>{}</term></termSec></langSec>\n",
                quote_attr(&lang),
                escape(&rec.source)
            ));
        }
        if !rec.target.is_empty() {
            out.push_str(&format!(
                "        <langSec xml:lang={}><termSec><term>{}</term></termSec></langSec>\n",
                quote_attr("zh-Hans"),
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
    Some(unescape(&rest[..end]))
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
        if !rec.source_lang.is_empty() && !valid_lang_tag(&rec.source_lang) {
            errors.push(format!("{} source_lang 非法: {}", rec.id, rec.source_lang));
        }
        // ADR-0144：状态四值——`isolate` 为「已裁定、译法已定、暂不启用」
        // （与 `deprecated`「旧译名弃用」区别在于从未使用；渲染表照常包含）。
        if !matches!(rec.status.as_str(), "candidate" | "current" | "isolate" | "deprecated") {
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
        // 2026-12-30 P1-2：persons 的 profile 固定字段必填。
        //
        // 依据：`baseline/termbase/tbx-person-profile.md` 规定人名条目固定
        // `subjectField=人名`、`definition=人名条目`（073-I32 已裁 B）。
        // 2026-12-29 新增的 25 位人名全部漏填，而 `termbase check --kind persons`
        // 当时不查这两字段故报绿——此处补为硬校验。
        if kind == Kind::Persons {
            if rec.field.trim() != "人名" {
                errors.push(format!(
                    "{} persons 的 subjectField 须为「人名」，实为「{}」",
                    rec.id, rec.field
                ));
            }
            if rec.definition.trim().is_empty() {
                errors.push(format!("{} persons 缺 definition（应为「人名条目」）", rec.id));
            }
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

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_sibling(path: &Path, tag: &str) -> PathBuf {
    let file = path.file_name().and_then(|s| s.to_str()).unwrap_or("termbase.tbx");
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    path.with_file_name(format!(".{file}.{tag}-{pid}-{seq}"))
}

fn fs_rename(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}

/// C-05：替换前保留原文件备份；二次 rename 失败必须恢复原文件，不得先删正本。
fn replace_file<R>(path: &Path, tmp: &Path, rename: &R) -> io::Result<()>
where
    R: Fn(&Path, &Path) -> io::Result<()>,
{
    match rename(tmp, path) {
        Ok(()) => Ok(()),
        Err(first) => {
            if !path.exists() {
                return Err(first);
            }
            let backup = temp_sibling(path, "bak");
            rename(path, &backup)?;
            match rename(tmp, path) {
                Ok(()) => {
                    let _ = fs::remove_file(&backup);
                    Ok(())
                }
                Err(e) => {
                    let _ = rename(&backup, path);
                    Err(e)
                }
            }
        }
    }
}

pub fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    if path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("目标路径是目录，拒绝覆盖：{}", path.display()),
        ));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = temp_sibling(path, "tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(content.as_bytes())?;
        f.sync_all()?;
    }
    let back = fs::read(&tmp)?;
    if back != content.as_bytes() {
        let _ = fs::remove_file(&tmp);
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "写入自校验失败：临时文件内容不符",
        ));
    }
    if let Err(e) = replace_file(path, &tmp, &fs_rename) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    let back = fs::read(path)?;
    if back != content.as_bytes() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "替换后自校验失败：文件内容不符",
        ));
    }
    Ok(())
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

    fn tbx_tmp(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sep-tbx-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// C-04：source_lang 非法语言标签必须校验报错。
    #[test]
    fn validate_rejects_invalid_source_lang() {
        let mut r = Record::base(Kind::Terms, "k", "src", "目标");
        r.section = "A".to_string();
        r.order = 0;
        r.date = "2026-12-01".to_string();
        r.source_ref = "ADR".to_string();
        r.source_lang = "en\"><x".to_string();
        let errs = validate(&[r], Kind::Terms);
        assert!(errs.iter().any(|e| e.contains("source_lang 非法")), "{errs:?}");
        for ok in ["en", "zh-Hant", "grc", "und", "pt-BR"] {
            let mut r = Record::base(Kind::Terms, "k", "src", "目标");
            r.section = "A".to_string();
            r.order = 0;
            r.date = "2026-12-01".to_string();
            r.source_ref = "ADR".to_string();
            r.source_lang = ok.to_string();
            assert!(validate(&[r], Kind::Terms).is_empty(), "合法语言标签被拒：{ok}");
        }
    }

    /// C-04：属性值必须转义，恶意 source_lang 不得写出非法 XML。
    #[test]
    fn serialize_escapes_attribute_values() {
        let mut r = Record::base(Kind::Terms, "k", "src", "目标");
        r.section = "A".to_string();
        r.order = 0;
        r.date = "2026-12-01".to_string();
        r.source_ref = "ADR".to_string();
        r.source_lang = "en\"><x".to_string();
        let recs = vec![r];
        let text = serialize(Kind::Terms, &recs, &counts(&recs));
        assert!(!text.contains("xml:lang=\"en\"><x\""), "{text}");
        assert!(text.contains("xml:lang=\"en&quot;&gt;&lt;x\""), "{text}");
        let dir = tbx_tmp("attr-escape");
        let p = dir.join("t.tbx");
        fs::write(&p, &text).unwrap();
        let parsed = parse(&p).expect("serialize 输出应可解析");
        assert_eq!(parsed.records[0].source_lang, "en\"><x");
        let _ = fs::remove_dir_all(&dir);
    }

    /// C-05：目标被目录占据时不得遗留临时文件，且原目录完好。
    #[test]
    fn write_atomic_directory_target_leaves_no_tmp() {
        let dir = tbx_tmp("write-dir");
        let target = dir.join("terms.tbx");
        fs::create_dir_all(&target).unwrap();
        let err = write_atomic(&target, "content").unwrap_err();
        assert!(err.to_string().contains("目录"), "{err}");
        assert!(target.is_dir());
        let leftovers: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.contains(".tmp-") || n.contains(".bak-"))
            .collect();
        assert!(leftovers.is_empty(), "不得遗留临时件：{leftovers:?}");
        let _ = fs::remove_dir_all(&dir);
    }

    /// C-05：二次 rename 失败必须恢复原文件，不得先删正本导致丢失。
    #[test]
    fn replace_file_restores_original_when_swap_fails() {
        let dir = tbx_tmp("replace-restore");
        let path = dir.join("t.tbx");
        let tmp = dir.join(".new.tmp");
        fs::write(&path, "old").unwrap();
        fs::write(&tmp, "new").unwrap();
        let rename = |from: &Path, to: &Path| -> io::Result<()> {
            if from == tmp.as_path() && to == path.as_path() {
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, "simulated"));
            }
            fs::rename(from, to)
        };
        assert!(replace_file(&path, &tmp, &rename).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "old", "原文件必须恢复");
        let _ = fs::remove_dir_all(&dir);
    }

    /// C-05：成功路径写入并清理临时件与备份。
    #[test]
    fn write_atomic_replaces_existing_and_cleans_temp() {
        let dir = tbx_tmp("write-ok");
        let path = dir.join("t.tbx");
        fs::write(&path, "old").unwrap();
        write_atomic(&path, "new-content").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "new-content");
        let leftovers: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.contains(".tmp-") || n.contains(".bak-"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        let _ = fs::remove_dir_all(&dir);
    }
}
