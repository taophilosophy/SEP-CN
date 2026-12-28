//! SEP HTML 结构解析（064 R5；`tools/parser.py` 移植）。
//! 词条块解析（正文/版本元数据/图表/脚注/补充材料/图片）、archinfo、contents.html 目录。

use crate::html_entities::unescape;
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;

pub(crate) static HEAD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<!--\s*BEGIN ARTICLE HTML\s*-->").unwrap());
pub(crate) static TAIL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<!--\s*END ARTICLE HTML\s*-->").unwrap());
static PUBINFO_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)First published\s+(?:\w{3},?\s+)?(\w{3} \d{1,2}, \d{4})(?:;\s*substantive revision\s+(?:\w{3},?\s+)?(\w{3} \d{1,2}, \d{4}))?",
    )
    .unwrap()
});
static SECNO_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d+(?:\.\d+)*)\.?\s+").unwrap());
static META_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<meta name="citation_title" content="([^"]*)""#).unwrap());
static FIG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<span class="figlabel">(Figure [^<]*)</span>"#).unwrap());
static NOTE_REF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<a href="notes\.html#([A-Za-z0-9_-]+)""#).unwrap());
// 直链补充材料：`href` 不一定是 `<a>` 的首属性（`axiom-choice` 判例），且可带
// `#fragment`（`logic-preference/figdesc.html#diagram1` 判例）。旧式
// `<a href="…html"` 两件都漏，A5.3 起按标签内任意位置匹配。
static SUPP_HREF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<a\b[^>]*\bhref="([a-z0-9][a-z0-9._-]*\.html)(?:#[^"]*)?""#).unwrap());
static STYLE_BLOCK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<style\b[^>]*>(.*?)</style\s*>").unwrap());
static CSS_URL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)url\(\s*(?:"([^"]*)"|'([^']*)'|([^'")\s]+))\s*\)"#).unwrap());
static HTML_PAGE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<h2|<html|<body|<!DOCTYPE").unwrap());
static PACKAGE_FILENAME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._-]*\.[A-Za-z0-9._-]+$").unwrap());
static ANY_COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static IMG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)<img[^>]*\ssrc="([^"]+)"[^>]*>"#).unwrap());
static ALT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)\salt="([^"]*)""#).unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static SEE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:\u{2014}|&mdash;|\u{2013})\s*see\b").unwrap());
static BEFORE_DASH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:^|\s)[\u{2014}\u{2013}]\s*$").unwrap());
static ENTRY_HREF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"entries/([^/"]+)/?$"#).unwrap());

#[derive(Debug, Clone)]
struct Token {
    tag: String,
    attrs: Vec<(String, String)>,
    end: bool,
    self_closing: bool,
    data: Option<String>,
}

fn parse_attrs(rest: &str) -> (Vec<(String, String)>, bool) {
    let chars: Vec<char> = rest.chars().collect();
    let mut i = 0usize;
    let mut attrs = Vec::new();
    let mut self_closing = false;
    while i < chars.len() {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        if chars[i] == '/' {
            self_closing = true;
            i += 1;
            continue;
        }
        if chars[i] == '>' {
            break;
        }
        let start = i;
        while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '=' && chars[i] != '>' && chars[i] != '/' {
            i += 1;
        }
        let name: String = chars[start..i].iter().collect::<String>().to_lowercase();
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < chars.len() && chars[i] == '=' {
            i += 1;
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            if i < chars.len() && (chars[i] == '"' || chars[i] == '\'') {
                let quote = chars[i];
                i += 1;
                let vs = i;
                while i < chars.len() && chars[i] != quote {
                    i += 1;
                }
                value = chars[vs..i].iter().collect();
                if i < chars.len() {
                    i += 1;
                }
            } else {
                let vs = i;
                while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '>' {
                    i += 1;
                }
                value = chars[vs..i].iter().collect();
            }
        }
        if !name.is_empty() {
            attrs.push((name, unescape(&value)));
        }
    }
    (attrs, self_closing)
}

fn tokenize(html: &str) -> Vec<Token> {
    let chars: Vec<char> = html.chars().collect();
    let n = chars.len();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < n {
        if chars[i] != '<' {
            let start = i;
            while i < n && chars[i] != '<' {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            out.push(Token {
                tag: String::new(),
                attrs: Vec::new(),
                end: false,
                self_closing: false,
                data: Some(unescape(&text)),
            });
            continue;
        }
        if i + 3 < n && chars[i + 1] == '!' && chars[i + 2] == '-' && chars[i + 3] == '-' {
            i += 4;
            while i + 2 < n && !(chars[i] == '-' && chars[i + 1] == '-' && chars[i + 2] == '>') {
                i += 1;
            }
            i = (i + 3).min(n);
            continue;
        }
        if i + 1 < n && (chars[i + 1] == '!' || chars[i + 1] == '?') {
            while i < n && chars[i] != '>' {
                i += 1;
            }
            i = (i + 1).min(n);
            continue;
        }
        if i + 1 < n && chars[i + 1] == '/' {
            let mut j = i + 2;
            let start = j;
            while j < n && !chars[j].is_whitespace() && chars[j] != '>' {
                j += 1;
            }
            let tag: String = chars[start..j].iter().collect::<String>().to_lowercase();
            while j < n && chars[j] != '>' {
                j += 1;
            }
            out.push(Token {
                tag,
                attrs: Vec::new(),
                end: true,
                self_closing: false,
                data: None,
            });
            i = (j + 1).min(n);
            continue;
        }
        let mut j = i + 1;
        let start = j;
        while j < n && !chars[j].is_whitespace() && chars[j] != '>' && chars[j] != '/' {
            j += 1;
        }
        let tag: String = chars[start..j].iter().collect::<String>().to_lowercase();
        let rest_start = j;
        while j < n && chars[j] != '>' {
            j += 1;
        }
        let rest: String = chars[rest_start..j.min(n)].iter().collect();
        let (attrs, self_closing) = parse_attrs(&rest);
        let tag_l = tag.clone();
        out.push(Token {
            tag,
            attrs,
            end: false,
            self_closing,
            data: None,
        });
        i = (j + 1).min(n);
        if tag_l == "script" || tag_l == "style" {
            let needle = format!("</{tag_l}");
            // 逐字符 ASCII 小写以保持与原文 1:1 的字符数（`to_lowercase` 对个别字符会扩增）。
            let lower: String = chars[i..].iter().map(|c| c.to_ascii_lowercase()).collect();
            if let Some(pos) = lower.find(&needle) {
                let end_start = (i + lower[..pos].chars().count()).min(n);
                let text: String = chars[i..end_start].iter().collect();
                out.push(Token {
                    tag: String::new(),
                    attrs: Vec::new(),
                    end: false,
                    self_closing: false,
                    data: Some(unescape(&text)),
                });
                // 跳到结束标签之后
                let mut k = end_start;
                while k < n && chars[k] != '>' {
                    k += 1;
                }
                out.push(Token {
                    tag: tag_l.clone(),
                    attrs: Vec::new(),
                    end: true,
                    self_closing: false,
                    data: None,
                });
                i = (k + 1).min(n);
            }
        }
    }
    out
}

struct Block {
    btype: String,
    attrs_id: Option<String>,
    parts: Vec<String>,
    div_depth: i32,
    anchor: Option<String>,
}

struct BlockParser {
    blocks: Vec<Value>,
    cur: Option<Block>,
    in_figure: bool,
    in_figlabel: bool,
    figlabel_parts: Vec<String>,
}

impl BlockParser {
    fn new() -> Self {
        Self {
            blocks: Vec::new(),
            cur: None,
            in_figure: false,
            in_figlabel: false,
            figlabel_parts: Vec::new(),
        }
    }

    fn open(&mut self, btype: &str, attrs: &[(String, String)]) {
        let id = attrs.iter().find(|(k, _)| k == "id").map(|(_, v)| v.clone());
        self.cur = Some(Block {
            btype: btype.to_string(),
            attrs_id: id.clone(),
            parts: Vec::new(),
            div_depth: 0,
            anchor: id,
        });
    }

    fn close(&mut self) {
        let Some(cur) = self.cur.take() else { return };
        let joined = cur.parts.join("");
        let text = WS_RE.replace_all(&joined, " ").trim().to_string();
        if ["h2", "h3", "h4"].contains(&cur.btype.as_str()) {
            let section = SECNO_RE
                .captures(&text)
                .map(|c| c[1].to_string())
                .map(Value::String)
                .unwrap_or(Value::Null);
            self.blocks.push(json!({
                "type": cur.btype,
                "section": section,
                "anchor": cur.anchor,
                "text": text,
            }));
        } else if cur.btype == "pubinfo" {
            if let Some(c) = PUBINFO_RE.captures(&text) {
                self.blocks.push(json!({
                    "type": "pubinfo",
                    "first_published": c.get(1).map(|m| m.as_str()),
                    "substantive_revision": c.get(2).map(|m| m.as_str()),
                }));
            }
        } else if cur.btype == "table" {
            self.blocks
                .push(json!({"type": "table", "text": text, "anchor": cur.anchor}));
        } else if !text.is_empty() {
            self.blocks
                .push(json!({"type": cur.btype, "text": text, "anchor": cur.anchor}));
        }
        let _ = cur.attrs_id;
    }

    fn start(&mut self, tag: &str, attrs: &[(String, String)], self_closing: bool) {
        let attr = |k: &str| attrs.iter().find(|(x, _)| x == k).map(|(_, v)| v.clone());
        if let Some(cur) = self.cur.as_mut() {
            if tag == "div" {
                cur.div_depth += 1;
            } else if tag == "a" {
                if let Some(id) = attr("id")
                    && cur.anchor.is_none()
                {
                    cur.anchor = Some(id);
                }
            } else if tag == "img" {
                cur.parts.push(" ".to_string());
            }
            let _ = self_closing;
            return;
        }
        if [
            "h1",
            "h2",
            "h3",
            "h4",
            "p",
            "blockquote",
            "table",
            "li",
            "dt",
            "dd",
            "pre",
        ]
        .contains(&tag)
        {
            self.open(tag, attrs);
        } else if tag == "div" {
            let ident = attr("id").unwrap_or_default();
            let cls = attr("class").unwrap_or_default();
            if ident == "pubinfo" {
                self.open("pubinfo", attrs);
            } else if cls.contains("figure") {
                self.in_figure = true;
            }
        } else if tag == "span" && attr("class").unwrap_or_default().contains("figlabel") {
            self.in_figlabel = true;
            self.figlabel_parts.clear();
        }
        if tag == "img" && self_closing && self.in_figure {
            self.blocks.push(json!({
                "type": "img",
                "src": attr("src").unwrap_or_default(),
                "alt": attr("alt").unwrap_or_default(),
            }));
        }
    }

    fn end(&mut self, tag: &str) {
        if let Some(cur) = self.cur.as_mut() {
            if tag == "div" {
                cur.div_depth -= 1;
                if cur.div_depth < 0 {
                    self.close();
                }
            } else if tag == cur.btype && cur.btype != "pubinfo" {
                self.close();
            }
        } else if self.in_figure && tag == "div" {
            self.in_figure = false;
        }
    }

    fn data(&mut self, text: &str) {
        if let Some(cur) = self.cur.as_mut() {
            cur.parts.push(text.to_string());
        } else if self.in_figlabel {
            self.figlabel_parts.push(text.to_string());
        }
    }
}

/// 页面性判定（`fetch_audit.referenced_assets` 同口径）：片段文件不参与闭包。
pub fn looks_like_html_page(text: &str) -> bool {
    HTML_PAGE_RE.is_match(text)
}

/// 词条包内的相对资产引用（`fetch_audit.referenced_assets` 的 Rust 版）。
///
/// 浏览器语义：先剥 HTML 注释（注释掉的引用不构成抓取义务），再对属性值做实体
/// 反解（SEP 混淆邮箱形如 `m&#97;ilto:…`）。属性按词法器解析，单／双引号与无引号
/// 皆可，并覆盖 `src`／`href`／`poster`／`data`／`background`、`srcset` 候选与
/// `style`／`<style>` 中的 CSS `url()`。只收目录内裸文件名；`../../` 等
/// 站点框架、外链、锚点残留一律排除；`index.html` 是包自身不入闭包。
pub fn package_asset_refs(html_text: &str) -> Vec<String> {
    let visible = ANY_COMMENT_RE.replace_all(html_text, " ");
    let mut refs: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for tok in tokenize(&visible) {
        if tok.end {
            continue;
        }
        for (name, value) in &tok.attrs {
            match name.as_str() {
                "src" | "href" | "poster" | "data" | "background" => collect_asset_candidate(value, &mut refs),
                "srcset" => {
                    for part in value.split(',') {
                        if let Some(url) = part.split_whitespace().next() {
                            collect_asset_candidate(url, &mut refs);
                        }
                    }
                }
                "style" => collect_css_urls(value, &mut refs),
                _ => {}
            }
        }
    }
    for c in STYLE_BLOCK_RE.captures_iter(&visible) {
        collect_css_urls(&c[1], &mut refs);
    }
    refs.into_iter().collect()
}

fn collect_asset_candidate(raw: &str, refs: &mut std::collections::BTreeSet<String>) {
    let src = raw
        .split('#')
        .next()
        .unwrap_or("")
        .split('?')
        .next()
        .unwrap_or("")
        .to_string();
    if src.is_empty() || src.contains('/') {
        return;
    }
    if src.starts_with("http") || src.starts_with('.') || src.starts_with("mailto:") || src.starts_with("javascript:") {
        return;
    }
    if !PACKAGE_FILENAME_RE.is_match(&src) {
        return;
    }
    if src == "index.html" {
        return;
    }
    refs.insert(src);
}

fn collect_css_urls(css: &str, refs: &mut std::collections::BTreeSet<String>) {
    for c in CSS_URL_RE.captures_iter(css) {
        let raw = c
            .get(1)
            .or_else(|| c.get(2))
            .or_else(|| c.get(3))
            .map(|m| m.as_str())
            .unwrap_or("");
        collect_asset_candidate(&unescape(raw), refs);
    }
}

pub fn parse_entry(html_text: &str) -> Value {
    let (article, in_article) = match (HEAD_RE.find(html_text), TAIL_RE.find(html_text)) {
        (Some(m), Some(e)) if m.end() <= e.start() => (&html_text[m.end()..e.start()], true),
        _ => (html_text, false),
    };
    let mut bp = BlockParser::new();
    for tok in tokenize(article) {
        if let Some(data) = &tok.data {
            bp.data(data);
        } else if tok.end {
            bp.end(&tok.tag);
        } else if tok.self_closing || tok.tag == "img" {
            bp.start(&tok.tag, &tok.attrs, tok.self_closing);
        } else {
            bp.start(&tok.tag, &tok.attrs, false);
        }
    }
    while bp.cur.is_some() {
        // Python HTMLParser.close() 不合成结束标签；未闭合块保持未产出。
        bp.cur = None;
    }
    let mut blocks = bp.blocks;
    let figlabels: Vec<String> = FIG_RE.captures_iter(article).map(|c| c[1].trim().to_string()).collect();
    let mut it = figlabels.into_iter();
    for b in blocks.iter_mut() {
        if b.get("type").and_then(|x| x.as_str()) == Some("img") {
            if let Some(label) = it.next() {
                b["figlabel"] = json!(label);
            } else {
                break;
            }
        }
    }
    let mut notes_refs: Vec<String> = NOTE_REF_RE
        .captures_iter(article)
        .map(|c| c[1].to_string())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    notes_refs.sort();
    let mut supplements: Vec<String> = SUPP_HREF_RE
        .captures_iter(article)
        .map(|c| c[1].to_string())
        .filter(|h| h != "index.html" && h != "notes.html")
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    supplements.sort();
    let mut images = Vec::new();
    for c in IMG_RE.captures_iter(article) {
        let src = c[1].to_string();
        if src.starts_with("../") || src.starts_with("http:") || src.starts_with("https:") || src.starts_with('/') {
            continue;
        }
        let alt = ALT_RE
            .captures(c.get(0).map(|m| m.as_str()).unwrap_or(""))
            .map(|a| a[1].to_string())
            .unwrap_or_default();
        images.push(json!({"src": src, "alt": alt}));
    }
    let title = META_RE.captures(html_text).map(|c| unescape(&c[1]));
    let authors: Vec<Value> = Regex::new(r#"<meta name="citation_author" content="([^"]*)""#)
        .unwrap()
        .captures_iter(html_text)
        .map(|c| json!(unescape(&c[1])))
        .collect();
    json!({
        "in_article_markers": in_article,
        "title": title,
        "authors": authors,
        "blocks": blocks,
        "notes_refs": notes_refs,
        "supplements": supplements,
        "images": images,
    })
}

pub fn parse_archinfo(html_text: &str) -> Value {
    let stripped = Regex::new(r"<[^>]+>").unwrap().replace_all(html_text, " ").to_string();
    let text = WS_RE.replace_all(&stripped, " ").to_string();
    let mut latest_edition: Option<String> = None;
    let mut latest_change_type: Option<String> = None;
    let mut pending: Option<String> = None;
    let m = Regex::new(r"following archive edition:\s*((Spring|Summer|Fall|Winter) \d{4})\s*\(([^)]*)\)")
        .unwrap()
        .captures(&text);
    if let Some(c) = &m {
        latest_edition = Some(c[1].to_string());
        latest_change_type = Some(c[3].trim().to_string());
    }
    let pm = Regex::new(r"latest version of the entry[^()]*\(([^)]*)\)\s*is not yet archived")
        .unwrap()
        .captures(&text);
    if let Some(c) = pm {
        pending = Some(c[1].trim().to_string());
    }
    let mut history = Vec::new();
    for hm in Regex::new(r"((Spring|Summer|Fall|Winter) \d{4})\s*\(([^)]*)\)")
        .unwrap()
        .captures_iter(&text)
    {
        if Some(hm[1].to_string()) != latest_edition {
            history.push(json!({"edition": hm[1].to_string(), "change_type": hm[3].trim().to_string()}));
        }
    }
    json!({
        "latest_edition": latest_edition,
        "latest_change_type": latest_change_type,
        "pending_change_type": pending,
        "history": history,
    })
}

struct LiFrame {
    frozen: bool,
    slug: Option<String>,
    strong: Vec<String>,
    linktext: Vec<String>,
    post: Vec<String>,
    raw: Vec<String>,
    saw_a: bool,
    in_a: bool,
    in_strong: bool,
    doc_order: usize,
}

struct CatalogParser {
    items: Vec<Value>,
    alias_rows: Vec<Value>,
    cluster_mothers: Vec<Value>,
    doc_seq: usize,
    depth: usize,
    stack: Vec<LiFrame>,
}

impl CatalogParser {
    fn new() -> Self {
        Self {
            items: Vec::new(),
            alias_rows: Vec::new(),
            cluster_mothers: Vec::new(),
            doc_seq: 0,
            depth: 0,
            stack: Vec::new(),
        }
    }

    fn start(&mut self, tag: &str, attrs: &[(String, String)]) {
        if tag == "ul" {
            self.depth += 1;
            if let Some(top) = self.stack.last_mut() {
                top.frozen = true;
            }
        } else if tag == "li" {
            self.doc_seq += 1;
            self.stack.push(LiFrame {
                frozen: false,
                slug: None,
                strong: Vec::new(),
                linktext: Vec::new(),
                post: Vec::new(),
                raw: Vec::new(),
                saw_a: false,
                in_a: false,
                in_strong: false,
                doc_order: self.doc_seq - 1,
            });
        } else if tag == "a" {
            if let Some(fr) = self.stack.last_mut()
                && !fr.frozen
            {
                fr.saw_a = true;
                if fr.slug.is_none() {
                    let href = attrs
                        .iter()
                        .find(|(k, _)| k == "href")
                        .map(|(_, v)| v.clone())
                        .unwrap_or_default();
                    if let Some(c) = ENTRY_HREF_RE.captures(&href) {
                        let slug = c[1].to_string();
                        if crate::slug::is_valid(&slug) {
                            fr.slug = Some(slug);
                            fr.in_a = true;
                        }
                    }
                }
            }
        } else if tag == "strong"
            && let Some(fr) = self.stack.last_mut()
            && fr.in_a
        {
            fr.in_strong = true;
        }
    }

    fn end(&mut self, tag: &str) {
        if tag == "a" {
            if let Some(fr) = self.stack.last_mut()
                && fr.in_a
            {
                fr.in_a = false;
                fr.in_strong = false;
            }
        } else if tag == "strong" {
            if let Some(fr) = self.stack.last_mut() {
                fr.in_strong = false;
            }
        } else if tag == "ul" {
            self.depth = self.depth.saturating_sub(1);
        } else if tag == "li"
            && let Some(fr) = self.stack.pop()
        {
            self.finish(fr);
        }
    }

    fn data(&mut self, text: &str) {
        for fr in self.stack.iter_mut() {
            if fr.frozen {
                continue;
            }
            fr.raw.push(text.to_string());
            if fr.in_a {
                fr.linktext.push(text.to_string());
                if fr.in_strong {
                    fr.strong.push(text.to_string());
                }
            } else if fr.slug.is_some() {
                fr.post.push(text.to_string());
            }
        }
    }

    fn finish(&mut self, fr: LiFrame) {
        let doc_order = fr.doc_order;
        let Some(slug) = fr.slug.clone() else {
            if !fr.saw_a {
                let label = fr.raw.join("").trim().to_string();
                if !label.is_empty() {
                    self.cluster_mothers.push(json!({
                        "label": label,
                        "level": self.depth,
                        "doc_order": doc_order,
                    }));
                }
            }
            return;
        };
        let raw = fr.raw.join("");
        let linktext = fr.linktext.join("").trim().to_string();
        let title_raw = fr.strong.join("").trim().to_string();
        let title = if title_raw.is_empty() {
            linktext.clone()
        } else {
            title_raw
        };
        if SEE_RE.is_match(&raw) {
            let low = raw.to_lowercase();
            let i = low
                .find("see")
                .map(|byte| low[..byte].chars().count())
                .unwrap_or(usize::MAX);
            let before = if i != usize::MAX {
                let prefix: String = raw.chars().take(i).collect();
                BEFORE_DASH_RE.replace(&prefix, "").trim().to_string()
            } else {
                title.clone()
            };
            self.alias_rows.push(json!({
                "slug": slug,
                "label": if before.is_empty() { title } else { before },
                "href_text": linktext,
                "level": self.depth,
                "doc_order": doc_order,
            }));
        } else {
            let authors = fr
                .post
                .join("")
                .trim()
                .trim_matches(|c| c == '(' || c == ')' || c == ' ')
                .trim()
                .to_string();
            let authors_v = if authors.is_empty() { json!([]) } else { json!(authors) };
            self.items.push(json!({
                "slug": slug,
                "title": title,
                "authors": authors_v,
                "alias_of": Value::Null,
                "level": self.depth,
                "doc_order": doc_order,
                "has_children": fr.frozen,
            }));
        }
    }
}

pub fn parse_catalog(html_text: &str) -> Vec<Value> {
    let full = parse_catalog_full(html_text);
    let mut by_slug: std::collections::BTreeMap<String, Value> = std::collections::BTreeMap::new();
    if let Some(items) = full.get("items").and_then(|x| x.as_array()) {
        for it in items {
            if it.get("alias_of").is_some_and(|a| !a.is_null()) {
                continue;
            }
            if let Some(slug) = it.get("slug").and_then(|s| s.as_str()) {
                by_slug.insert(slug.to_string(), it.clone());
            }
        }
    }
    let mut standalone: std::collections::BTreeMap<String, Value> = std::collections::BTreeMap::new();
    if let Some(rows) = full.get("alias_rows").and_then(|x| x.as_array()) {
        for ar in rows {
            let Some(tgt) = ar.get("slug").and_then(|s| s.as_str()) else {
                continue;
            };
            if let Some(rec) = by_slug.get_mut(tgt) {
                let mut aliases = rec
                    .get("aliases")
                    .and_then(|a| a.as_array())
                    .cloned()
                    .unwrap_or_default();
                aliases.push(ar.get("label").cloned().unwrap_or(Value::Null));
                rec["aliases"] = json!(aliases);
            } else {
                standalone.entry(tgt.to_string()).or_insert_with(|| {
                    json!({
                        "slug": tgt,
                        "title": ar.get("label"),
                        "authors": [],
                        "alias_of": tgt,
                        "level": ar.get("level"),
                    })
                });
            }
        }
    }
    let mut out: Vec<Value> = by_slug.into_values().collect();
    out.extend(standalone.into_values());
    out.sort_by_key(|it| it.get("slug").and_then(|s| s.as_str()).unwrap_or("").to_string());
    out
}

pub fn parse_catalog_full(html_text: &str) -> Value {
    let mut p = CatalogParser::new();
    for tok in tokenize(html_text) {
        if let Some(data) = &tok.data {
            p.data(data);
        } else if tok.end {
            p.end(&tok.tag);
        } else {
            p.start(&tok.tag, &tok.attrs);
        }
    }
    while let Some(fr) = p.stack.pop() {
        p.finish(fr);
    }
    json!({
        "items": p.items,
        "alias_rows": p.alias_rows,
        "cluster_mothers": p.cluster_mothers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_and_style_end_tag_scan_keeps_original_offsets() {
        for tag in ["script", "style"] {
            let payload = "İ".repeat(10);
            let html = format!("<{tag}>{payload}</{tag}><p>ok</p>");
            let tokens = tokenize(&html);
            assert!(
                tokens.iter().any(|t| t.data.as_deref() == Some(payload.as_str())),
                "{tag}: 文本块应原样保留: {tokens:?}"
            );
            assert!(
                tokens.iter().any(|t| t.tag == tag && t.end),
                "{tag}: 应产出结束标签: {tokens:?}"
            );
            assert!(
                tokens.iter().any(|t| t.data.as_deref() == Some("ok")),
                "{tag}: 结束标签后文本应继续解析: {tokens:?}"
            );
        }
    }

    #[test]
    fn parse_archinfo_pending_after_freeze() {
        // 冻结后修订：只说「is not yet archived」，无 archive edition 行。
        let html = r#"<p>The latest version of the entry "<i>Johann Georg Hamann</i>"
            (substantive content change) is not yet archived and may change before it is archived</p>"#;
        let ai = parse_archinfo(html);
        assert!(ai["latest_edition"].is_null());
        assert_eq!(ai["pending_change_type"], "substantive content change");
    }

    #[test]
    fn parse_archinfo_archived_edition() {
        let html = "<p>This is a file in the archives of the Stanford Encyclopedia of \
                    Philosophy. Please note that the following archive edition: \
                    Summer 2025 (substantive content change) is the most recent.</p>";
        let ai = parse_archinfo(html);
        assert_eq!(ai["latest_edition"], "Summer 2025");
        assert_eq!(ai["latest_change_type"], "substantive content change");
        assert!(ai["pending_change_type"].is_null());
    }

    #[test]
    fn supplement_links_accept_attribute_order_and_fragment() {
        // axiom-choice 判例：href 不是 <a> 的首属性。
        let html = r#"<a name="ChoiceType" href="choice-and-type-theory.html">The Axiom</a>"#;
        let entry = parse_entry(html);
        assert_eq!(entry["supplements"], json!(["choice-and-type-theory.html"]));

        // logic-preference 判例：直链带 #fragment。
        let html = r#"<a href="figdesc.html#diagram1">extended description</a>"#;
        let entry = parse_entry(html);
        assert_eq!(entry["supplements"], json!(["figdesc.html"]));
    }

    #[test]
    fn parse_entry_real_goldens_find_supplements() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("sep-core 应有仓库父目录");
        for (rel, expected) in [
            ("html/axiom-choice/index.html", "choice-and-type-theory.html"),
            ("html/logic-preference/index.html", "figdesc.html"),
        ] {
            let html = std::fs::read_to_string(root.join(rel)).expect("读试金石");
            let entry = parse_entry(&html);
            let supplements = entry["supplements"].as_array().expect("supplements 数组");
            assert!(
                supplements.iter().any(|s| s.as_str() == Some(expected)),
                "{rel} 应发现 {expected}；实得 {supplements:?}"
            );
        }
    }

    #[test]
    fn package_asset_refs_keep_local_files_only() {
        let html = r#"
            <a href="s1.html#frag">s1</a>
            <img src="fig1.svg">
            <a href="../../contents.html">framework</a>
            <a href="https://example.org/x.html">external</a>
            <a href="mailto:a@example.org">mail</a>
            <a href="index.html">self</a>
            <!-- <a href="commented.html">comment</a> -->
        "#;
        let refs = package_asset_refs(html);
        assert_eq!(refs, vec!["fig1.svg".to_string(), "s1.html".to_string()]);
    }

    // 073-A3.1：对齐 `test_fetch_audit.py` 的引用闭包语义。

    #[test]
    fn package_asset_refs_bare_assets_and_media() {
        let html = r#"<p><img src="fig1.png"><script src="local.js"><a href="notes.html"><a href="sound.au"><embed src="movie.qt"></p>"#;
        let refs: std::collections::BTreeSet<String> = package_asset_refs(html).into_iter().collect();
        let want: std::collections::BTreeSet<String> = ["fig1.png", "local.js", "notes.html", "sound.au", "movie.qt"]
            .into_iter()
            .map(str::to_string)
            .collect();
        assert_eq!(refs, want);
    }

    #[test]
    fn package_asset_refs_comments_entities_framework_excluded() {
        let html = r#"<!-- <img src="ghost.png"> --><a href="m&#97;ilto:a@b.c">mail</a><a href="../../js/sep.js">site</a><a href="https://x.org/y">ext</a><a href="index.html">self</a><a href="supp.html?q=1#s">supp</a>"#;
        assert_eq!(package_asset_refs(html), vec!["supp.html".to_string()]);
    }

    #[test]
    fn package_asset_refs_junk_shape_excluded() {
        let html = r#"<a href="&nbsp;">n</a><a href="m&x">junk</a><a href="plainword">w</a>"#;
        assert!(package_asset_refs(html).is_empty(), "{:?}", package_asset_refs(html));
    }

    #[test]
    fn package_asset_refs_single_quotes_srcset_and_css_url() {
        let html = r#"
            <img src='single.png'>
            <link rel="stylesheet" href='style.css'>
            <img srcset='a.png 1x, b.png 2x'>
            <div style="background: url('bg.png')"></div>
            <style>.x { background-image: url(css.png); }</style>
            <video poster='poster.jpg'></video>
            <object data='movie.swf'></object>
            <img src=plain.png>
            <!-- <img src='ghost.png'> -->
            <a href="../../site.html">framework</a>
        "#;
        let refs = package_asset_refs(html);
        let want: Vec<String> = [
            "a.png",
            "b.png",
            "bg.png",
            "css.png",
            "movie.swf",
            "plain.png",
            "poster.jpg",
            "single.png",
            "style.css",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        assert_eq!(refs, want);
    }

    // 073-A3.1：对齐 `test_common.py` 的 TestParser／TestCatalog。

    fn repo_root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("仓库根")
            .to_path_buf()
    }

    fn fixture(name: &str) -> String {
        let p = repo_root().join("tools/tests/fixtures").join(name);
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("读夹具 {} 失败: {e}", p.display()))
    }

    fn latest_catalog_snapshot() -> Option<String> {
        let dir = repo_root().join("html/_catalog");
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
            .ok()?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| s.ends_with("-contents.html"))
            })
            .collect();
        files.sort();
        files.last().and_then(|p| std::fs::read_to_string(p).ok())
    }

    #[test]
    fn parse_entry_fixtures_match_python_contract() {
        let e = parse_entry(&fixture("entry-set-theory.html"));
        assert_eq!(e["in_article_markers"], true);
        let supp = e["supplements"].as_array().expect("supplements");
        assert!(
            supp.iter().any(|s| s.as_str() == Some("basic-set-theory.html")),
            "{supp:?}"
        );
        let blocks = e["blocks"].as_array().expect("blocks");
        let pubinfo: Vec<_> = blocks.iter().filter(|b| b["type"] == "pubinfo").collect();
        assert_eq!(pubinfo.len(), 1);
        assert!(!pubinfo[0]["first_published"].is_null());
        let h2 = blocks.iter().filter(|b| b["type"] == "h2").count();
        assert!(h2 > 10, "{h2}");

        let e = parse_entry(&fixture("entry-bayes-theorem.html"));
        assert!(e["notes_refs"].as_array().expect("notes_refs").len() >= 16);
        let tables = e["blocks"]
            .as_array()
            .expect("blocks")
            .iter()
            .filter(|b| b["type"] == "table")
            .count();
        assert!(tables >= 3, "{tables}");

        let e = parse_entry(&fixture("entry-bell-theorem.html"));
        let imgs: Vec<_> = e["blocks"]
            .as_array()
            .expect("blocks")
            .iter()
            .filter(|b| b["type"] == "img")
            .collect();
        assert!(imgs.iter().any(|i| i["src"].as_str() == Some("image1.jpg")), "{imgs:?}");
        assert!(
            imgs.iter().any(|i| i
                .get("figlabel")
                .and_then(|v| v.as_str())
                .is_some_and(|s| s.contains("Figure 1"))),
            "{imgs:?}"
        );

        let e = parse_entry(&fixture("arch-anaxagoras-fall2026.html"));
        let pubinfo: Vec<_> = e["blocks"]
            .as_array()
            .expect("blocks")
            .iter()
            .filter(|b| b["type"] == "pubinfo")
            .collect();
        assert_eq!(pubinfo.len(), 1);
        assert_eq!(pubinfo[0]["first_published"], "Aug 22, 2007");
        assert_eq!(pubinfo[0]["substantive_revision"], "Aug 9, 2026");

        let e = parse_entry(&fixture("entry-logic-classical.html"));
        let text: String = e["blocks"]
            .as_array()
            .expect("blocks")
            .iter()
            .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
            .collect::<Vec<_>>()
            .join(" ");
        assert!(text.matches("\\(").count() > 1000, "{}", text.matches("\\(").count());

        let ai = parse_archinfo(&fixture("archinfo-anaxagoras.html"));
        assert_eq!(ai["latest_edition"], "Fall 2026");
        assert!(
            ai["history"]
                .as_array()
                .expect("history")
                .iter()
                .any(|h| h["edition"] == "Winter 2019"),
            "{ai}"
        );
    }

    #[test]
    fn parse_catalog_nested_fixture_matches_python() {
        let html = "<ul>\
            <li> <a href=\"entries/parent/\"><strong>parent</strong></a> (P Author)\
             <ul>\
             <li> <a href=\"entries/parent-first/\"><strong>first</strong></a> (F Author) </li>\
             <li> <a href=\"entries/parent-second/\"><strong><em>Second</em> title </strong></a> (S Author) </li>\
             </ul></li>\
            <li> <a href=\"entries/solo/\"><strong>solo</strong></a> (So Author) </li>\
            <li> alias-one &mdash; see <a href=\"entries/parent/\"><strong>parent</strong></a> </li>\
            <li> ghost &mdash; see <a href=\"entries/ghost-target/\"><strong>ghost target</strong></a> </li>\
            </ul>";
        let items = parse_catalog(html);
        let by: std::collections::HashMap<&str, &Value> = items
            .iter()
            .filter_map(|i| i["slug"].as_str().map(|s| (s, i)))
            .collect();
        assert!(by.contains_key("parent-first"), "{by:?}");
        assert_eq!(by["parent-first"]["authors"], "F Author");
        assert_eq!(by["parent-second"]["title"], "Second title");
        assert_eq!(by["parent"]["level"], 1);
        assert_eq!(by["parent-first"]["level"], 2);
        assert!(
            by["parent"]["aliases"]
                .as_array()
                .is_some_and(|a| a.iter().any(|x| x.as_str() == Some("alias-one"))),
            "{:?}",
            by["parent"]
        );
        assert!(!by["ghost-target"]["alias_of"].is_null());
        assert_eq!(by["ghost-target"]["title"], "ghost");
        let normal = items.iter().filter(|i| i["alias_of"].is_null()).count();
        assert_eq!(normal, 4, "{items:?}");
    }

    #[test]
    fn parse_catalog_full_doc_order_matches_python() {
        let html = "<ul>\
            <li> mother-label <ul>\
             <li> <a href=\"entries/child/\"><strong>child</strong></a> (C Author) </li>\
             </ul></li>\
            <li> <a href=\"entries/cluster-head/\"><strong>cluster head</strong></a> (H Author)\
             <ul>\
             <li> <a href=\"entries/sub/\"><strong>sub</strong></a> </li>\
             </ul></li>\
            <li> old-name &mdash; see <a href=\"entries/child/\"><strong>child</strong></a> </li>\
            <li> <a href=\"entries/tail/\"><strong>tail</strong></a> (T Author) </li>\
            </ul>";
        let full = parse_catalog_full(html);
        let mut by_doc: Vec<&Value> = full["items"].as_array().expect("items").iter().collect();
        by_doc.sort_by_key(|i| i["doc_order"].as_u64().unwrap_or(0));
        let slugs: Vec<&str> = by_doc.iter().filter_map(|i| i["slug"].as_str()).collect();
        assert_eq!(slugs, vec!["child", "cluster-head", "sub", "tail"]);
        let orders: Vec<u64> = by_doc.iter().filter_map(|i| i["doc_order"].as_u64()).collect();
        assert_eq!(orders, vec![1, 2, 3, 5]);
        assert_eq!(by_doc[0]["has_children"], false);
        assert_eq!(by_doc[1]["has_children"], true);
        assert_eq!(by_doc[3]["has_children"], false);
        assert_eq!(
            full["cluster_mothers"],
            json!([{"label": "mother-label", "level": 1, "doc_order": 0}])
        );
        let alias_rows = full["alias_rows"].as_array().expect("alias_rows");
        assert_eq!(alias_rows.len(), 1);
        assert_eq!(alias_rows[0]["slug"], "child");
        assert_eq!(alias_rows[0]["label"], "old-name");
        assert_eq!(alias_rows[0]["href_text"], "child");
        assert_eq!(alias_rows[0]["doc_order"], 4);
        let legacy = parse_catalog(html);
        let child = legacy.iter().find(|i| i["slug"] == "child").expect("child");
        assert!(
            child["aliases"]
                .as_array()
                .is_some_and(|a| a.iter().any(|x| x.as_str() == Some("old-name"))),
            "{child:?}"
        );
    }

    #[test]
    fn parse_catalog_latest_snapshot_matches_python_contract() {
        let Some(html) = latest_catalog_snapshot() else {
            return;
        };
        let items = parse_catalog(&html);
        let normal = items.iter().filter(|i| i["alias_of"].is_null()).count();
        let alias = items
            .iter()
            .map(|i| i["aliases"].as_array().map_or(0, Vec::len))
            .sum::<usize>()
            + items.iter().filter(|i| !i["alias_of"].is_null()).count();
        assert!(normal > 1800, "正常词条数异常: {normal}");
        assert!(alias > 300, "别名词条数异常: {alias}");
        let by: std::collections::HashMap<&str, &Value> = items
            .iter()
            .filter_map(|i| i["slug"].as_str().map(|s| (s, i)))
            .collect();
        assert_eq!(by["abduction"]["authors"], "Igor Douven");
        assert!(
            by["weakness-will"]["aliases"]
                .as_array()
                .is_some_and(|a| a.iter().any(|x| x.as_str() == Some("akrasia"))),
            "{:?}",
            by["weakness-will"]
        );
        for slug in [
            "altruism-biological",
            "kant-reason",
            "shared-agency",
            "arabic-islamic-liar",
            "aristotle-de-motu",
            "newton-principia",
        ] {
            let it = by
                .get(slug)
                .unwrap_or_else(|| panic!("曾被吞没的集群首子词条缺失: {slug}"));
            assert!(it["alias_of"].is_null(), "{slug} 应为正常词条");
        }
    }

    #[test]
    fn parse_catalog_full_latest_snapshot_page_order() {
        let Some(html) = latest_catalog_snapshot() else {
            return;
        };
        let full = parse_catalog_full(&html);
        let re = Regex::new(r#"href="entries/([^"]+)/">"#).unwrap();
        let page_seq: Vec<String> = html
            .split('\n')
            .filter(|ln| ln.contains("<strong>") && !ln.contains(" &mdash; see "))
            .filter_map(|ln| re.captures(ln).map(|c| c[1].to_string()))
            .collect();
        let mut items = full["items"].as_array().expect("items").clone();
        items.sort_by_key(|i| i["doc_order"].as_u64().unwrap_or(0));
        let acc_seq: Vec<String> = items
            .iter()
            .filter_map(|i| i["slug"].as_str().map(str::to_string))
            .collect();
        assert_eq!(acc_seq, page_seq);
        let page_alias = html
            .split('\n')
            .filter(|ln| {
                (ln.contains(" &mdash; see ") || ln.contains(" &ndash; see ")) && ln.contains("href=\"entries/")
            })
            .count();
        assert_eq!(full["alias_rows"].as_array().expect("alias_rows").len(), page_alias);
    }
}
