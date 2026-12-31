//! TBX-Core 记录、id、语言标签与确定性序列化（profile v2）。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use regex::Regex;
use roxmltree::{Document, Node};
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

/// XML 1.0 合法字符集（第五版 §2.2）：允许 #x9/#xA/#xD、#x20–#xD7FF、#xE000–#xFFFD、#x10000–#x10FFFF。
/// 控制字符与 U+FFFE／U+FFFF 非字符会令 TBX 不可解析，必须在写盘前拦截。
pub fn xml_char_ok(c: char) -> bool {
    matches!(c as u32, 0x9 | 0xA | 0xD | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x10000..=0x10FFFF)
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

const XML_LANG_NS: &str = "http://www.w3.org/XML/1998/namespace";

/// 只匹配无命名空间的普通属性（roxmltree 的 `attribute("id")` 会忽略前缀，
/// 可能把 `x:id` 也当作 `id`；此处显式要求 `namespace().is_none()`）。
fn attr_plain<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    node.attributes()
        .find(|a| a.namespace().is_none() && a.name() == name)
        .map(|a| a.value())
}

/// 元素全部文本内容（含多行与嵌套文本节点，实体已由 XML 解析器解码）。
fn node_text(node: Node<'_, '_>) -> String {
    let mut out = String::new();
    for d in node.descendants() {
        if d.is_text()
            && let Some(t) = d.text()
        {
            out.push_str(t);
        }
    }
    out
}

fn in_concept_entry(node: &Node<'_, '_>) -> bool {
    node.ancestors()
        .any(|a| a.is_element() && a.tag_name().name() == "conceptEntry")
}

fn parse_counts(text: &str) -> Option<HeaderCounts> {
    let mut h = HeaderCounts::default();
    let mut saw_part = false;
    for part in text.split(';') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (k, v) = part.split_once('=')?;
        let n: usize = v.trim().parse().ok()?;
        saw_part = true;
        match k.trim() {
            "entries" => h.entries = n,
            "keys_unique" => h.keys_unique = n,
            "owner_missing" => h.owner_missing = n,
            "basis_missing" => h.basis_missing = n,
            "und_lang" => h.und_lang = n,
            _ => {}
        }
    }
    if !saw_part {
        return None;
    }
    Some(h)
}

/// 真 XML 解析入口：用 `roxmltree` 构建 DOM，截断/未闭合/非良构 XML 一律报错，
/// 属性按精确名字匹配，文本实体与数字字符引用由解析器解码。
pub fn parse(path: &Path) -> Result<ParsedTbx, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    let doc = Document::parse(&raw).map_err(|e| format!("TBX XML 不可解析: {e}"))?;
    let root = doc.root_element();
    if root.tag_name().name() != "tbx" {
        return Err("缺 tbx 根元素".to_string());
    }
    if root.tag_name().namespace() != Some(NS)
        || attr_plain(root, "style") != Some("dct")
        || attr_plain(root, "type") != Some("TBX-Core")
    {
        return Err("根元素缺少命名空间／style／type".to_string());
    }

    let mut kind: Option<Kind> = None;
    let mut version = String::new();
    let mut header: Option<HeaderCounts> = None;
    for node in root.descendants().filter(|n| n.is_element()) {
        match node.tag_name().name() {
            "encodingDesc" if !in_concept_entry(&node) => {
                let text = node
                    .children()
                    .find(|n| n.is_element() && n.tag_name().name() == "p")
                    .map(node_text)
                    .unwrap_or_default();
                header = parse_counts(&text);
            }
            "descrip" if !in_concept_entry(&node) => match attr_plain(node, "type") {
                Some("profile") => {
                    let v = node_text(node).trim().to_string();
                    kind = match v.as_str() {
                        PROFILE_TERM => Some(Kind::Terms),
                        PROFILE_PERSON => Some(Kind::Persons),
                        PROFILE_QUOTATION => Some(Kind::Quotations),
                        other => return Err(format!("未知 profile: {}", other)),
                    };
                }
                Some("profileVersion") => {
                    version = node_text(node).trim().to_string();
                }
                _ => {}
            },
            _ => {}
        }
    }

    // 条目位于 body 下；兼容旧结构直接挂在 root 下。
    let mut entries: Vec<Node<'_, '_>> = Vec::new();
    let mut saw_body = false;
    for node in root
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "body" && !in_concept_entry(n))
    {
        saw_body = true;
        for ch in node
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "conceptEntry")
        {
            entries.push(ch);
        }
    }
    if !saw_body {
        for ch in root
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "conceptEntry")
        {
            entries.push(ch);
        }
    }

    let mut records: Vec<Record> = Vec::with_capacity(entries.len());
    for entry in entries {
        let id = attr_plain(entry, "id").ok_or_else(|| "conceptEntry 缺 id".to_string())?;
        let mut rec = Record {
            id: id.to_string(),
            ..Default::default()
        };
        let mut source_lang_seen = false;
        for child in entry.children().filter(|n| n.is_element()) {
            match child.tag_name().name() {
                "descrip" => {
                    let typ = attr_plain(child, "type").ok_or_else(|| "descrip 缺 type".to_string())?;
                    let value = node_text(child);
                    match typ {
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
                        "order" => rec.order = value.trim().parse().map_err(|_| format!("order 非整数: {}", value))?,
                        "firstOccurrence" => rec.first = value,
                        "alias" => rec.alias = value,
                        "nationality" => rec.nationality = value,
                        "life" => rec.life = value,
                        _ => return Err(format!("未登记 descrip type: {}", typ)),
                    }
                }
                "langSec" => {
                    let lang = child
                        .attribute((XML_LANG_NS, "lang"))
                        .ok_or_else(|| "langSec 缺 xml:lang".to_string())?;
                    let term = child
                        .descendants()
                        .find(|n| n.is_element() && n.tag_name().name() == "term")
                        .ok_or_else(|| "langSec 缺 term".to_string())?;
                    let term = node_text(term);
                    if lang == "zh-Hans" {
                        if !rec.target.is_empty() {
                            return Err(format!("{} 重复 zh-Hans langSec（target 不唯一）", rec.id));
                        }
                        rec.target = term;
                    } else {
                        if source_lang_seen {
                            return Err(format!(
                                "{} 多个非 zh-Hans langSec（{} 与 {}），源语言不唯一",
                                rec.id, rec.source_lang, lang
                            ));
                        }
                        source_lang_seen = true;
                        rec.source = term;
                        rec.source_lang = lang.to_string();
                    }
                }
                // 对齐旧实现：未知子元素忽略，仅 descrip／langSec 参与字段抽取。
                _ => {}
            }
        }
        records.push(rec);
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
        for (name, value) in [
            ("id", rec.id.as_str()),
            ("key", rec.key.as_str()),
            ("quotation", rec.quotation.as_str()),
            ("former_id", rec.former_id.as_str()),
            ("source", rec.source.as_str()),
            ("target", rec.target.as_str()),
            ("source_lang", rec.source_lang.as_str()),
            ("source_ref", rec.source_ref.as_str()),
            ("definition", rec.definition.as_str()),
            ("field", rec.field.as_str()),
            ("relation", rec.relation.as_str()),
            ("grammar", rec.grammar.as_str()),
            ("crossref", rec.crossref.as_str()),
            ("context", rec.context.as_str()),
            ("status", rec.status.as_str()),
            ("date", rec.date.as_str()),
            ("owner", rec.owner.as_str()),
            ("view", rec.view.as_str()),
            ("section", rec.section.as_str()),
            ("alias", rec.alias.as_str()),
            ("nationality", rec.nationality.as_str()),
            ("life", rec.life.as_str()),
            ("first", rec.first.as_str()),
        ] {
            if let Some(bad) = value.chars().find(|c| !xml_char_ok(*c)) {
                errors.push(format!("{} {} 含 XML 1.0 非法字符 U+{:04X}", rec.id, name, bad as u32));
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

#[allow(dead_code)] // 测试用失败回滚夹具（write_atomic 已委托 atomic_file）
static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[allow(dead_code)] // 测试用失败回滚夹具（write_atomic 已委托 atomic_file）
fn temp_sibling(path: &Path, tag: &str) -> PathBuf {
    let file = path.file_name().and_then(|s| s.to_str()).unwrap_or("termbase.tbx");
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    path.with_file_name(format!(".{file}.{tag}-{pid}-{seq}"))
}

#[allow(dead_code)] // 测试用失败回滚夹具（write_atomic 已委托 atomic_file）
fn fs_rename(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}

/// C-05：替换前保留原文件备份；二次 rename 失败必须恢复原文件，不得先删正本。
#[allow(dead_code)] // 测试用失败回滚夹具（write_atomic 已委托 atomic_file）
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
    // 统一委托 crate::atomic_file：唯一临时名 create_new＋sync_all＋拒绝符号链接/重解析点目标。
    crate::atomic_file::write_atomic_str(path, content)?;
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

    // ===== GT-16：真 XML 解析（roxmltree）替代逐行刮削 =====

    use std::sync::atomic::AtomicU32;

    static TMP_SEQ: AtomicU32 = AtomicU32::new(0);

    /// 测试用 RAII 临时目录（std::env::temp_dir 下唯一子目录，Drop 清理）。
    struct TestDir(PathBuf);

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn test_dir(tag: &str) -> TestDir {
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sep-tbx-{tag}-{}-{seq}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        TestDir(dir)
    }

    fn minimal_tbx(profile: &str, version: &str, entries: &str) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<tbx xmlns=\"{NS}\" style=\"dct\" type=\"TBX-Core\" xml:lang=\"en\">\n  <tbxHeader>\n    <encodingDesc><p>entries=0; keys_unique=0; owner_missing=0; basis_missing=0; und_lang=0</p></encodingDesc>\n    <descrip type=\"profile\">{profile}</descrip>\n    <descrip type=\"profileVersion\">{version}</descrip>\n  </tbxHeader>\n  <text>\n    <body>\n{entries}\n    </body>\n  </text>\n</tbx>\n"
        )
    }

    fn parse_text(dir: &TestDir, tag: &str, text: &str) -> Result<ParsedTbx, String> {
        let p = dir.0.join(format!("{tag}.tbx"));
        fs::write(&p, text).unwrap();
        parse(&p)
    }

    /// 截断/未闭合的 XML 必须报错（旧实现删掉三行闭合标签仍 exit 0）。
    #[test]
    fn parse_rejects_truncated_and_unclosed_xml() {
        let dir = test_dir("truncated");
        let entry = "      <conceptEntry id=\"t-1\">\n        <descrip type=\"key\">k</descrip>\n      </conceptEntry>";
        let good = minimal_tbx(PROFILE_TERM, "1", entry);
        assert!(parse_text(&dir, "good", &good).is_ok());
        // 删尾部闭合标签
        let cut_body: String = good
            .rsplit_once("    </body>")
            .map(|(head, _)| format!("{head}</tbx>\n"))
            .expect("body close");
        assert!(parse_text(&dir, "cut1", &cut_body).is_err(), "截断 body 尾部必须报错");
        let cut_tbx = good.strip_suffix("</tbx>\n").unwrap();
        assert!(parse_text(&dir, "cut2", cut_tbx).is_err(), "缺 </tbx> 必须报错");
        let cut_all = good.split("    </body>").next().unwrap().to_string();
        assert!(parse_text(&dir, "cut3", &cut_all).is_err(), "删掉三行闭合标签必须报错");
        let unclosed_entry = minimal_tbx(
            PROFILE_TERM,
            "1",
            "      <conceptEntry id=\"t-1\"><descrip type=\"key\">k</descrip>",
        );
        assert!(
            parse_text(&dir, "cut4", &unclosed_entry).is_err(),
            "未闭合 conceptEntry 必须报错"
        );
    }

    /// 字段内多行文本必须完整保留，不得截断成首行。
    #[test]
    fn parse_preserves_multiline_field_text() {
        let dir = test_dir("multiline");
        let entry = "      <conceptEntry id=\"t-1\">\n        <descrip type=\"key\">k</descrip>\n        <descrip type=\"definition\">第一行\n第二行\n第三行</descrip>\n      </conceptEntry>";
        let p = parse_text(&dir, "ml", &minimal_tbx(PROFILE_TERM, "1", entry)).expect("parse");
        assert_eq!(p.records.len(), 1);
        assert_eq!(p.records[0].key, "k");
        assert_eq!(p.records[0].definition, "第一行\n第二行\n第三行");
    }

    /// `x-id` 是独立属性名，不得冒充 `id`；带前缀的 `x:id` 同样不得混同。
    #[test]
    fn parse_does_not_mix_x_id_with_id() {
        let dir = test_dir("x-id");
        let entry = "      <conceptEntry x-id=\"wrong\" id=\"right\">\n        <descrip type=\"key\">k</descrip>\n      </conceptEntry>";
        let p = parse_text(&dir, "a", &minimal_tbx(PROFILE_TERM, "1", entry)).expect("parse");
        assert_eq!(p.records[0].id, "right");
        let entry2 = "      <conceptEntry id=\"right\" x-id=\"wrong\">\n        <descrip type=\"key\">k</descrip>\n      </conceptEntry>";
        let p2 = parse_text(&dir, "b", &minimal_tbx(PROFILE_TERM, "1", entry2)).expect("parse");
        assert_eq!(p2.records[0].id, "right");
        // 只有 x-id 时必须报缺 id
        let entry3 =
            "      <conceptEntry x-id=\"wrong\">\n        <descrip type=\"key\">k</descrip>\n      </conceptEntry>";
        let e3 = parse_text(&dir, "c", &minimal_tbx(PROFILE_TERM, "1", entry3));
        assert!(e3.is_err(), "{e3:?}");
        // 带命名空间的 x:id 也不得被当作无命名空间的 id
        let entry4 = "      <conceptEntry xmlns:x=\"urn:example:x\" x:id=\"wrong\" id=\"right\">\n        <descrip type=\"key\">k</descrip>\n      </conceptEntry>";
        let p4 = parse_text(&dir, "d", &minimal_tbx(PROFILE_TERM, "1", entry4)).expect("parse");
        assert_eq!(p4.records[0].id, "right");
    }

    /// XML 实体与数字字符引用必须正确解码，写回时再转义。
    #[test]
    fn parse_decodes_entities_and_char_refs() {
        let dir = test_dir("entities");
        let entry = "      <conceptEntry id=\"t-1\">\n        <descrip type=\"key\">A &amp; B</descrip>\n        <descrip type=\"definition\">&lt;tag&gt; &quot;q&quot; &apos;s&apos; &#x4E2D;&#25991; &#38;</descrip>\n        <langSec xml:lang=\"en\"><termSec><term>X &amp; Y &lt;z&gt;</term></termSec></langSec>\n      </conceptEntry>";
        let p = parse_text(&dir, "e", &minimal_tbx(PROFILE_TERM, "1", entry)).expect("parse");
        let r = &p.records[0];
        assert_eq!(r.key, "A & B");
        assert_eq!(r.definition, "<tag> \"q\" 's' 中文 &");
        assert_eq!(r.source, "X & Y <z>");
        assert_eq!(r.source_lang, "en");
    }

    /// 不同 xml:lang 的 langSec 各自归位：zh-Hans → target，其余 → source/source_lang。
    #[test]
    fn parse_routes_lang_secs_by_xml_lang() {
        let dir = test_dir("langsec");
        let entry = "      <conceptEntry id=\"t-1\">\n        <descrip type=\"key\">k</descrip>\n        <langSec xml:lang=\"zh-Hans\"><termSec><term>中文译名</term></termSec></langSec>\n        <langSec xml:lang=\"ja\"><termSec><term>日本語</term></termSec></langSec>\n      </conceptEntry>";
        let p = parse_text(&dir, "l", &minimal_tbx(PROFILE_PERSON, "1", entry)).expect("parse");
        let r = &p.records[0];
        assert_eq!(r.source, "日本語");
        assert_eq!(r.source_lang, "ja");
        assert_eq!(r.target, "中文译名");
        assert_eq!(r.id, "t-1");
        // 缺 xml:lang 与缺 term 都必须报错
        let no_lang = "      <conceptEntry id=\"t-1\">\n        <langSec><termSec><term>x</term></termSec></langSec>\n      </conceptEntry>";
        assert!(parse_text(&dir, "nol", &minimal_tbx(PROFILE_TERM, "1", no_lang)).is_err());
        let no_term = "      <conceptEntry id=\"t-1\">\n        <langSec xml:lang=\"en\"><termSec></termSec></langSec>\n      </conceptEntry>";
        assert!(parse_text(&dir, "not", &minimal_tbx(PROFILE_TERM, "1", no_term)).is_err());
    }

    #[test]
    fn parse_rejects_bad_root_and_unknown_descrip_type() {
        let dir = test_dir("badroot");
        let bad_root = format!("<notTbx xmlns=\"{NS}\" style=\"dct\" type=\"TBX-Core\"></notTbx>");
        assert_eq!(parse_text(&dir, "root", &bad_root).unwrap_err(), "缺 tbx 根元素");
        let no_style = format!("<tbx xmlns=\"{NS}\" type=\"TBX-Core\"></tbx>");
        assert!(parse_text(&dir, "style", &no_style).unwrap_err().contains("根元素缺少"));
        let entry = "      <conceptEntry id=\"t-1\"><descrip type=\"bogus\">x</descrip></conceptEntry>";
        let e = parse_text(&dir, "typ", &minimal_tbx(PROFILE_TERM, "1", entry)).unwrap_err();
        assert!(e.contains("未登记 descrip type: bogus"), "{e}");
        let bad_order = "      <conceptEntry id=\"t-1\"><descrip type=\"order\">abc</descrip></conceptEntry>";
        let e2 = parse_text(&dir, "ord", &minimal_tbx(PROFILE_TERM, "1", bad_order)).unwrap_err();
        assert!(e2.contains("order 非整数"), "{e2}");
    }

    // ----- 旧逐行刮削实现副本（仅测试做真实数据新旧比对） -----

    fn legacy_attr(line: &str, name: &str) -> Option<String> {
        let needle = format!("{}=\"", name);
        let start = line.find(&needle)? + needle.len();
        let rest = &line[start..];
        let end = rest.find('"')?;
        Some(unescape(&rest[..end]))
    }

    fn legacy_between(line: &str, open: &str, close: &str) -> Option<String> {
        let start = line.find(open)? + open.len();
        let rest = &line[start..];
        let end = rest.find(close)?;
        Some(rest[..end].to_string())
    }

    fn legacy_parse_counts(line: &str) -> Option<HeaderCounts> {
        let text = legacy_between(line, "<p>", "</p>")?;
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

    #[allow(dead_code)]
    fn parse_legacy_for_diff(path: &Path) -> Result<ParsedTbx, String> {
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
                header = legacy_parse_counts(t);
                continue;
            }
            if t.starts_with("<descrip type=\"profile\">") {
                let v = legacy_between(t, ">", "</descrip>").unwrap_or_default();
                kind = match v.as_str() {
                    PROFILE_TERM => Some(Kind::Terms),
                    PROFILE_PERSON => Some(Kind::Persons),
                    PROFILE_QUOTATION => Some(Kind::Quotations),
                    other => return Err(format!("未知 profile: {}", other)),
                };
                continue;
            }
            if t.starts_with("<descrip type=\"profileVersion\">") {
                version = legacy_between(t, ">", "</descrip>").unwrap_or_default();
                continue;
            }
            if let Some(rest) = t.strip_prefix("<conceptEntry ") {
                if current.is_some() {
                    return Err("conceptEntry 未闭合".to_string());
                }
                let id = legacy_attr(rest, "id").ok_or_else(|| "conceptEntry 缺 id".to_string())?;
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
                    continue;
                }
                let rec = current.as_mut().expect("current");
                let typ = legacy_attr(t, "type").ok_or_else(|| "descrip 缺 type".to_string())?;
                let value = legacy_between(t, ">", "</descrip>").unwrap_or_default();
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
                let lang = legacy_attr(t, "xml:lang").ok_or_else(|| "langSec 缺 xml:lang".to_string())?;
                let term = legacy_between(t, "<term>", "</term>").ok_or_else(|| "langSec 缺 term".to_string())?;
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

    fn record_fields(r: &Record) -> Vec<(&'static str, String)> {
        vec![
            ("id", r.id.clone()),
            ("key", r.key.clone()),
            ("quotation", r.quotation.clone()),
            ("former_id", r.former_id.clone()),
            ("source", r.source.clone()),
            ("target", r.target.clone()),
            ("source_lang", r.source_lang.clone()),
            ("field", r.field.clone()),
            ("definition", r.definition.clone()),
            ("relation", r.relation.clone()),
            ("source_ref", r.source_ref.clone()),
            ("context", r.context.clone()),
            ("grammar", r.grammar.clone()),
            ("crossref", r.crossref.clone()),
            ("status", r.status.clone()),
            ("date", r.date.clone()),
            ("owner", r.owner.clone()),
            ("view", r.view.clone()),
            ("section", r.section.clone()),
            ("order", r.order.to_string()),
            ("first", r.first.clone()),
            ("alias", r.alias.clone()),
            ("nationality", r.nationality.clone()),
            ("life", r.life.clone()),
        ]
    }

    fn baseline_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("baseline")
            .join("termbase")
    }

    /// 硬验收：真实 TBX 上新旧解析结果逐字段零漂移，且 parse→serialize 字节回归原文件。
    #[test]
    fn baseline_tbx_new_parser_zero_drift_vs_legacy() {
        for name in ["terms.tbx", "persons.tbx", "quotations.tbx"] {
            let path = baseline_dir().join(name);
            if !path.exists() {
                panic!("缺基线文件：{}", path.display());
            }
            let new = parse(&path).unwrap_or_else(|e| panic!("{name} 新解析失败：{e}"));
            let old = parse_legacy_for_diff(&path).unwrap_or_else(|e| panic!("{name} 旧解析失败：{e}"));
            assert_eq!(new.kind, old.kind, "{name} kind");
            assert_eq!(new.version, old.version, "{name} version");
            assert_eq!(new.header.line(), old.header.line(), "{name} header");
            assert_eq!(new.records.len(), old.records.len(), "{name} 条目数");
            let new_keys: BTreeSet<&str> = new.records.iter().map(|r| r.key.as_str()).collect();
            let old_keys: BTreeSet<&str> = old.records.iter().map(|r| r.key.as_str()).collect();
            assert_eq!(new_keys, old_keys, "{name} 键集合");
            let mut diffs: Vec<String> = Vec::new();
            for (a, b) in new.records.iter().zip(old.records.iter()) {
                let fa = record_fields(a);
                let fb = record_fields(b);
                for ((name_a, va), (_, vb)) in fa.iter().zip(fb.iter()) {
                    if va != vb {
                        diffs.push(format!("id={} {name_a}: 新={va:?} 旧={vb:?}", a.id));
                    }
                }
            }
            assert!(
                diffs.is_empty(),
                "{name} 新旧解析差异 {} 处，前 20：{:#?}",
                diffs.len(),
                &diffs[..diffs.len().min(20)]
            );
            let out = serialize(new.kind, &new.records, &new.header);
            assert_eq!(out, new.raw, "{name} parse→serialize 应与原文件字节一致");
        }
    }
}
