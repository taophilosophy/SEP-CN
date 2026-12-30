//! B3.2 正文段装配（`specs/053-en-template-audit/bin/article_build.py` 移植）。
//!
//! 散文文字只来自 md（经 R）；结构（区段、标题 id、文献分节、相关条目）只来自
//! 补集账。块身份在 Python 里用 `id(b)`，Rust 侧一律用 `rest` 下标。

use crate::assembly::ledger::{stash_nested, table_spans};
use crate::assembly::strutil::clen;
use regex::Regex;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

pub const PREFIX: &str = "\n\n\n<div id=\"aueditable\"><!--DO NOT MODIFY THIS LINE AND ABOVE-->\n\n";
pub const SUFFIX: &str = "</div><!-- #aueditable --><!--DO NOT MODIFY THIS LINE AND BELOW-->\n\n";

const TOC_FIXED: [(&str, &str); 4] = [
    ("Bib", "Bibliography"),
    ("Aca", "Academic Tools"),
    ("Oth", "Other Internet Resources"),
    ("Rel", "Related Entries"),
];
const ACAD_ROWS: [(&str, &str); 4] = [
    ("sepman-icon.jpg", "sep man icon"),
    ("sepman-icon.jpg", "sep man icon"),
    ("inpho.png", "inpho icon"),
    ("pp.gif", "phil papers icon"),
];
const REGION_HEADS: [(&str, &str); 4] = [
    ("Bibliography", "bibliography"),
    ("Academic Tools", "academic-tools"),
    ("Other Internet Resources", "other-internet-resources"),
    ("Related Entries", "related-entries"),
];

static BLOCK_OPEN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^<(?:p|ul|ol|blockquote|table|div|figure|dl|pre|h[1-6])\b").unwrap());
static ACK_HEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^Acknowl").unwrap());
static WRAP_TOKEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<a\b[^>]*>.*?</a>|<[^>]*>|[^<]+").unwrap());
static LEFT_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:^</[^>]*>)|(?:<[^>]*?/>)").unwrap());
static P_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<p>\n?(.*?)</p>").unwrap());
static LI_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<li>(.*?)</li>").unwrap());
static TABLE_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^<table([^>]*)>").unwrap());
static TABLE_CLOSE_TAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</table\s*>\s*$").unwrap());
static CAPTION_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<caption[^>]*>.*?</caption>").unwrap());
static TR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<tr[^>]*>(.*?)</tr>").unwrap());
static CELL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<t[hd][^>]*>(.*?)</t[hd]>").unwrap());
static LI_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<li([^>]*)>").unwrap());
static UL_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<ul([^>]*)>").unwrap());
static TOC_TAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)</div>\s*(.*)$").unwrap());
static TOC_SKIP_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)<(?:h[1-6]|p|blockquote|ul|ol|table|dl)[^>]*>.*?</(?:h[1-6]|p|blockquote|ul|ol|table|dl)>")
        .unwrap()
});
static ACAD_TR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<tr><td[^>]*>(.*?)</td><td[^>]*>(.*?)</td></tr>").unwrap());
static ACAD_TR2_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<tr>\s*<td>(.*?)</td>\s*<td>(.*?)</td>\s*</tr>").unwrap());
static ACAD_HREF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<a href="(https?://[^"]*)""#).unwrap());
static REL_P_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<p>(.*?)</p>").unwrap());
static REL_CMT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static REL_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
static REL_ENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"&[A-Za-z]+;|&#\d+;").unwrap());
static REL_WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\s|]+").unwrap());
static STRONG_EM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"</?(?:strong|em|b)>").unwrap());

fn head_of(block: &str) -> Option<(u8, String)> {
    // 手写等价 `^<h([1-6])(?:\s[^>]*)?>(.*?)</h\1>`（Rust regex 无反向引用）。
    let rest = block.strip_prefix("<h")?;
    let lv = rest.chars().next()?.to_digit(10)? as u8;
    if !(1..=6).contains(&lv) {
        return None;
    }
    let after_lv = &rest[1..];
    let gt = after_lv.find('>')?;
    let inner_start = 4 + gt;
    let close = format!("</h{lv}>");
    let end = block[inner_start..].find(&close)? + inner_start;
    Some((lv, block[inner_start..end].to_string()))
}

pub fn split_blocks(art: &str) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    let mut cur: Vec<&str> = Vec::new();
    let mut depth = 0i64;
    for ln in art.split('\n') {
        let s = ln.trim_start();
        if !cur.is_empty() && BLOCK_OPEN_RE.is_match(s) && depth <= 0 {
            blocks.push(cur.join("\n"));
            cur.clear();
        }
        if cur.is_empty() && ln.trim().is_empty() {
            continue;
        }
        cur.push(ln);
        for t in ["p", "ul", "ol", "blockquote", "table", "div", "figure", "dl", "pre"] {
            depth += ln.matches(&format!("<{t}")).count() as i64;
            depth -= ln.matches(&format!("</{t}")).count() as i64;
        }
        if depth <= 0 && !cur.is_empty() {
            depth = 0;
            blocks.push(cur.join("\n"));
            cur.clear();
        }
    }
    if !cur.is_empty() {
        blocks.push(cur.join("\n"));
    }
    blocks
}

fn ids_for(headings: &[(u8, String)], ledger: &Value) -> Vec<Option<String>> {
    let ids = ledger.get("hids").and_then(|v| v.as_array());
    let mut out = Vec::with_capacity(headings.len());
    for (i, _) in headings.iter().enumerate() {
        let id = ids
            .and_then(|a| a.get(i))
            .and_then(|o| o.get("id"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        out.push(id);
    }
    out
}

fn enc(text: &str, ledger: &Value) -> String {
    let Some(em) = ledger.get("entities").and_then(|v| v.as_object()) else {
        return text.to_string();
    };
    if em.is_empty() {
        return text.to_string();
    }
    let mut out = String::new();
    for c in text.chars() {
        match em.get(&c.to_string()).and_then(|v| v.as_str()) {
            Some(rep) => out.push_str(rep),
            None => out.push(c),
        }
    }
    out
}

fn toc_href(hid: Option<&str>) -> String {
    let Some(h) = hid else {
        return String::new();
    };
    if let Some(x) = h.strip_prefix("name:") {
        return x.to_string();
    }
    if let Some(x) = h.strip_prefix("aid:") {
        return x.to_string();
    }
    h.to_string()
}

fn left_tags(p: &str) -> (&str, &str) {
    let mut i = 0usize;
    loop {
        let rest = &p[i..];
        let Some(m) = LEFT_TAG_RE.find(rest) else {
            break;
        };
        if m.start() != 0 {
            break;
        }
        i += m.as_str().len();
    }
    (&p[..i], &p[i..])
}

pub fn wrap_html(s: &str, width: usize) -> String {
    if width == 0 {
        return s.to_string();
    }
    let toks: Vec<&str> = WRAP_TOKEN_RE.find_iter(s).map(|m| m.as_str()).collect();
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut pend = String::new();
    for tk in toks {
        if tk.starts_with('<') && !tk.starts_with("<a ") {
            pend.push_str(tk);
            continue;
        }
        let anchor = tk.starts_with("<a ");
        let words: Vec<&str> = if anchor { vec![tk] } else { tk.split(' ').collect() };
        for (idx, word) in words.iter().enumerate() {
            let brk = idx > 0 || anchor;
            if word.is_empty() {
                if brk {
                    cur.push_str(&pend);
                    cur.push(' ');
                    pend.clear();
                }
                continue;
            }
            if brk && !cur.is_empty() && !cur.ends_with(' ') {
                let (left, right) = left_tags(&pend);
                let trial = format!("{cur}{left}");
                if clen(&trial) + 1 + clen(right) + clen(word) > width {
                    lines.push(trial);
                    cur = format!("{right}{word}");
                    pend.clear();
                    continue;
                }
                cur = format!("{trial} {right}{word}");
                pend.clear();
                continue;
            }
            if brk && cur.ends_with(' ') {
                cur.push_str(&pend);
                cur.push(' ');
                cur.push_str(word);
                pend.clear();
                continue;
            }
            cur.push_str(&pend);
            cur.push_str(word);
            pend.clear();
        }
    }
    lines.push(format!("{cur}{pend}"));
    lines.join("\n")
}

pub fn wrap_article(html: &str, width: Option<usize>) -> String {
    let Some(width) = width.filter(|w| *w > 0) else {
        return html.to_string();
    };
    let cut = html.find("<div id=\"related-entries\">");
    if let Some(cut) = cut.filter(|c| *c > 0) {
        return format!("{}{}", wrap_article(&html[..cut], Some(width)), &html[cut..]);
    }
    let t = html.find("<div id=\"toc\">");
    if let Some(t) = t
        && let Some(e) = html[t..].find("</div>").map(|x| x + t)
    {
        let inner = &html[t + 4..e];
        if e > 0 && !inner.contains("<div") {
            let e2 = e + "</div>".len();
            return format!(
                "{}{}{}",
                wrap_article(&html[..t], Some(width)),
                &html[t..e2],
                wrap_article(&html[e2..], Some(width))
            );
        }
    }
    let html = P_RE
        .replace_all(html, |caps: &regex::Captures| {
            format!("<p>\n{}</p>", wrap_html(&caps[1], width))
        })
        .to_string();
    LI_RE
        .replace_all(&html, |caps: &regex::Captures| {
            format!("<li>{}</li>", wrap_html(&caps[1], width))
        })
        .to_string()
}

fn heading_tag(lv: u8, hid: Option<&str>, inner: &str) -> String {
    let Some(hid) = hid.filter(|h| !h.is_empty()) else {
        return format!("<h{lv}>{inner}</h{lv}>");
    };
    if let Some(x) = hid.strip_prefix("name:") {
        return format!("<h{lv}><a name=\"{x}\">{inner}</a></h{lv}>");
    }
    if let Some(x) = hid.strip_prefix("aid:") {
        return format!("<h{lv}><a id=\"{x}\">{inner}</a></h{lv}>");
    }
    format!("<h{lv} id=\"{hid}\">{inner}</h{lv}>")
}

fn render_tables(html: &str, ledger: &Value) -> String {
    let tbls = ledger.get("tables").and_then(|v| v.as_array());
    let Some(tbls) = tbls.filter(|t| !t.is_empty()) else {
        return html.to_string();
    };
    let mut idx = 0usize;

    fn render_block(block: &str, tbls: &[Value], idx: &mut usize) -> String {
        let Some(cap) = TABLE_OPEN_RE.captures(block) else {
            return block.to_string();
        };
        if *idx >= tbls.len() {
            return block.to_string();
        }
        let spec = &tbls[*idx];
        let attrs_end = cap.get(0).map(|m| m.end()).unwrap_or(0);
        let (mut inner, tstore) = stash_nested(&block[attrs_end..]);
        inner = TABLE_CLOSE_TAIL_RE.replace(&inner, "").to_string();
        let cap_html = CAPTION_RE
            .find(&inner)
            .map(|m| m.as_str().to_string())
            .unwrap_or_default();
        let rrows: Vec<Vec<String>> = TR_RE
            .captures_iter(&inner)
            .map(|r| CELL_RE.captures_iter(&r[1]).map(|c| c[1].to_string()).collect())
            .collect();
        let mut out = vec![format!(
            "<table{}>\n",
            spec.get("attrs").and_then(|v| v.as_str()).unwrap_or("")
        )];
        if !cap_html.is_empty() {
            out.push(format!("{cap_html}\n"));
        }
        let th_rows = spec.get("thead_rows").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let rows = spec.get("rows").and_then(|v| v.as_array()).cloned().unwrap_or_default();
        for (ri, row) in rows.iter().enumerate() {
            if ri == 0 && spec.get("thead").and_then(|v| v.as_bool()).unwrap_or(false) {
                out.push("<thead>\n".into());
            }
            if th_rows > 0 && ri == th_rows {
                out.push("</thead>\n".into());
            }
            if th_rows > 0 && ri == th_rows && spec.get("tbody").and_then(|v| v.as_bool()).unwrap_or(false) {
                out.push("<tbody>\n".into());
            }
            let rcells: &[String] = rrows.get(ri).map(|v| v.as_slice()).unwrap_or(&[]);
            let pool: Vec<&String> = rcells.iter().filter(|c| !c.trim().is_empty()).collect();
            let cells = row.as_array().cloned().unwrap_or_default();
            let n_nonx = cells
                .iter()
                .filter(|c| {
                    let k = c
                        .as_str()
                        .unwrap_or_else(|| c.get(0).and_then(|v| v.as_str()).unwrap_or(""));
                    k != "x"
                })
                .count();
            if pool.len() != n_nonx {
                return block.to_string();
            }
            *idx += 1;
            let mut pi = 0usize;
            let mut cs: Vec<String> = Vec::new();
            for cell in &cells {
                let (kind, span) = match cell {
                    Value::String(s) => (s.as_str(), 1usize),
                    other => (
                        other.get(0).and_then(|v| v.as_str()).unwrap_or(""),
                        other.get(1).and_then(|v| v.as_u64()).unwrap_or(1).max(1) as usize,
                    ),
                };
                let (content, tag) = if kind == "x" {
                    ("", "td")
                } else {
                    let c = pool.get(pi).map(|s| s.as_str()).unwrap_or("");
                    pi += 1;
                    (c, if kind == "h" { "th" } else { "td" })
                };
                let attr = if span > 1 {
                    format!(" colspan=\"{span}\"")
                } else {
                    String::new()
                };
                cs.push(format!("<{tag}{attr}>{content}</{tag}>"));
            }
            out.push(format!("<tr>{}</tr>\n", cs.concat()));
        }
        if th_rows > 0 && th_rows >= rows.len() {
            out.push("</thead>\n".into());
        }
        if spec.get("tbody").and_then(|v| v.as_bool()).unwrap_or(false) {
            out.push("</tbody>\n".into());
        }
        out.push("</table>".into());
        let mut res = out.concat();
        for (k, blk) in tstore.iter().enumerate() {
            res = res.replace(&format!("\x06T{k}\x06"), blk);
        }
        res
    }

    let spans = table_spans(html);
    if spans.is_empty() {
        return html.to_string();
    }
    let mut pieces: Vec<String> = Vec::new();
    let mut prev = 0usize;
    for (st, en) in spans {
        pieces.push(html[prev..st].to_string());
        pieces.push(render_block(&html[st..en], tbls, &mut idx));
        prev = en;
    }
    pieces.push(html[prev..].to_string());
    pieces.concat()
}

fn norm_txt(s: &str) -> String {
    let no_tag = REL_TAG_RE.replace_all(s, "");
    REL_WS_RE.replace_all(&no_tag, "").to_string()
}

#[derive(Clone, Copy, PartialEq)]
enum Region {
    Preamble,
    Main,
    Bib,
    Acad,
    Oth,
    Rel,
    Ack,
}

pub fn build(md_article_html: &str, ledger: &Value) -> Option<String> {
    let html = render_tables(md_article_html, ledger);
    let blocks = split_blocks(&html);
    if blocks.is_empty() {
        return None;
    }
    let mut title_inner: Option<String> = None;
    let mut pubinfo: Option<String> = None;
    let mut rest: Vec<String> = Vec::new();
    let mut pre: Vec<String> = Vec::new();
    for b in blocks {
        if title_inner.is_none() && b.starts_with("<h1>") {
            let inner = b.strip_prefix("<h1>").and_then(|s| s.strip_suffix("</h1>"))?;
            title_inner = Some(inner.to_string());
            continue;
        }
        if title_inner.is_none() {
            pre.push(b);
            continue;
        }
        if pubinfo.is_none() && b.starts_with("<div id=\"pubinfo\">") {
            let inner = b
                .strip_prefix("<div id=\"pubinfo\"><em>")
                .and_then(|s| s.strip_suffix("</em></div>"))?;
            pubinfo = Some(inner.to_string());
            continue;
        }
        rest.push(b);
    }
    let title_inner = title_inner?;
    let bib_names: HashSet<String> = ledger
        .get("bib_heads")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|h| h.get(1).and_then(|v| v.as_str()))
        .map(|x| REL_TAG_RE.replace_all(x, "").trim().to_string())
        .collect();
    let mut preamble: Vec<usize> = Vec::new();
    let mut main: Vec<usize> = Vec::new();
    let mut bib: Vec<usize> = Vec::new();
    let mut acad: Vec<usize> = Vec::new();
    let mut oth: Vec<usize> = Vec::new();
    let mut rel: Vec<usize> = Vec::new();
    let mut ack: Vec<usize> = Vec::new();
    let mut cur = Region::Preamble;
    for (i, b) in rest.iter().enumerate() {
        if let Some((lv, inner)) = head_of(b) {
            let txt = inner.trim();
            if lv == 2
                && let Some((_, key)) = REGION_HEADS.iter().find(|(name, _)| *name == txt)
            {
                cur = match *key {
                    "bibliography" => Region::Bib,
                    "academic-tools" => Region::Acad,
                    "other-internet-resources" => Region::Oth,
                    _ => Region::Rel,
                };
                match cur {
                    Region::Bib => bib.push(i),
                    Region::Acad => acad.push(i),
                    Region::Oth => oth.push(i),
                    _ => rel.push(i),
                }
                continue;
            }
            if cur == Region::Bib && lv >= 2 && bib_names.contains(txt) {
                bib.push(i);
                continue;
            }
            if (lv == 2 || lv == 3) && ACK_HEAD_RE.is_match(&STRONG_EM_RE.replace_all(txt, "")) {
                cur = Region::Ack;
                ack.push(i);
                continue;
            }
            if lv == 2 {
                cur = Region::Main;
                main.push(i);
                continue;
            }
            if lv == 3 && cur == Region::Preamble {
                cur = Region::Main;
                main.push(i);
                continue;
            }
            if lv == 3 && cur == Region::Bib {
                bib.push(i);
                continue;
            }
        }
        match cur {
            Region::Preamble => preamble.push(i),
            Region::Main => main.push(i),
            Region::Bib => bib.push(i),
            Region::Acad => acad.push(i),
            Region::Oth => oth.push(i),
            Region::Rel => rel.push(i),
            Region::Ack => ack.push(i),
        }
    }
    let mut heads: Vec<(u8, String)> = Vec::new();
    for b in &rest {
        if let Some(h) = head_of(b) {
            heads.push((h.0, h.1.trim().to_string()));
        }
    }
    let ids = ids_for(&heads, ledger);
    let mut hid_map: HashMap<usize, Option<String>> = HashMap::new();
    let mut id_iter = ids.into_iter();
    for (i, b) in rest.iter().enumerate() {
        if head_of(b).is_some() {
            hid_map.insert(i, id_iter.next().flatten());
        }
    }
    let mut out: Vec<String> = vec![PREFIX.to_string()];
    if !pre.is_empty() {
        out.push(pre.join("\n"));
    }
    out.push(format!("<h1>{title_inner}</h1>"));
    match pubinfo {
        Some(p) => out.push(format!("<div id=\"pubinfo\"><em>{p}</em></div>\n")),
        None => out.push("\n".to_string()),
    }
    let toc_block = ledger.get("toc_block").and_then(|v| v.as_str()).unwrap_or("");
    let mut skip_norms: Vec<String> = Vec::new();
    if !toc_block.is_empty()
        && let Some(m) = TOC_TAIL_RE.captures(toc_block)
        && let Some(tail) = m.get(1)
        && !tail.as_str().trim().is_empty()
    {
        for c in TOC_SKIP_RE.captures_iter(tail.as_str()) {
            if let Some(x) = c.get(0) {
                skip_norms.push(norm_txt(x.as_str()));
            }
        }
    }
    if !preamble.is_empty() {
        let mut body_blocks: Vec<&String> = preamble.iter().map(|i| &rest[*i]).collect();
        if !skip_norms.is_empty() {
            body_blocks.retain(|b| !skip_norms.contains(&norm_txt(b)));
        }
        let body = body_blocks.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n");
        let body = body.replacen("<p>", "<p>\n", 1);
        out.push(format!("\n<div id=\"preamble\">\n\n{body}\n</div> \n"));
    }
    let mut toc: Vec<String> = Vec::new();
    for (i, b) in rest.iter().enumerate() {
        let Some((lv, inner)) = head_of(b) else {
            continue;
        };
        let txt = inner.trim();
        if lv == 2 && REGION_HEADS.iter().any(|(name, _)| *name == txt) {
            break;
        }
        if lv == 2 {
            let hid = hid_map.get(&i).and_then(|x| x.as_deref()).unwrap_or("");
            toc.push(format!("\t<li><a href=\"#{}\">{txt}</a></li>", toc_href(Some(hid))));
        }
    }
    for (hid, txt) in TOC_FIXED {
        toc.push(format!("\t<li><a href=\"#{}\">{txt}</a></li>", toc_href(Some(hid))));
    }
    if !toc_block.is_empty() {
        out.push(format!("\n{toc_block}"));
    } else {
        out.push(format!(
            "\n<div id=\"toc\"><!--Entry Contents-->\n<ul>\n{}\n</ul>\n<!--Entry Contents-->\n\n<hr /></div>\n",
            toc.join("\n")
        ));
    }
    let mt = render_main(&main, &rest, &hid_map, &skip_norms);
    out.push(format!("<div id=\"main-text\">\n\n{mt}\n</div>\n"));
    let mut regions: Vec<(&str, Vec<usize>)> =
        vec![("bib", bib), ("acad", acad), ("oth", oth), ("rel", rel), ("ack", ack)];
    regions.sort_by_key(|(_, list)| list.first().copied().unwrap_or(usize::MAX));
    for (name, list) in regions {
        if list.is_empty() {
            continue;
        }
        match name {
            "bib" => out.push(render_bib(&list, &rest, &hid_map, ledger)),
            "acad" => out.push(render_acad(&list, &rest, &hid_map, ledger)),
            "oth" => out.push(render_other(&list, &rest, &hid_map)),
            "rel" => out.push(render_rel(&list, &rest, &hid_map, ledger)),
            _ => {
                let head = &rest[list[0]];
                let inner = list[1..]
                    .iter()
                    .map(|i| rest[*i].as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                let inner = inner.replacen("<p>", "<p>\n", 1);
                let (lv, txt) = head_of(head).expect("致谢标题");
                let hd = heading_tag(lv, hid_map.get(&list[0]).and_then(|x| x.as_deref()), txt.trim());
                if ledger.get("ack_div").and_then(|v| v.as_i64()).unwrap_or(1) == 0 {
                    out.push(format!("\n{hd}\n\n{inner}\n"));
                } else {
                    out.push(format!("\n<div id=\"acknowledgments\">\n\n{hd}\n\n{inner}\n</div> \n"));
                }
            }
        }
    }
    out.push(SUFFIX.to_string());
    Some(wrap_article(
        &out.concat(),
        ledger.get("wrap_width").and_then(|v| v.as_u64()).map(|x| x as usize),
    ))
}

fn render_main(main: &[usize], rest: &[String], hid: &HashMap<usize, Option<String>>, skip_norms: &[String]) -> String {
    let mut skip: Vec<String> = skip_norms.to_vec();
    let mut skipping = !skip.is_empty();
    let mut chunks: Vec<String> = Vec::new();
    for idx in main {
        let b = &rest[*idx];
        if skipping && !skip.is_empty() && norm_txt(b) == skip[0] {
            skip.remove(0);
            continue;
        }
        skipping = false;
        if let Some((lv, txt)) = head_of(b) {
            chunks.push(heading_tag(lv, hid.get(idx).and_then(|x| x.as_deref()), txt.trim()));
            continue;
        }
        if let Some(restp) = b.strip_prefix("<p>") {
            chunks.push(format!("<p>\n{restp}"));
            continue;
        }
        chunks.push(b.clone());
    }
    chunks.join("\n\n")
}

fn match_close(s: &str, start: usize, open: &str, close: &str) -> Option<(usize, usize)> {
    let re = Regex::new(&format!("(?i:{open}|{close})")).ok()?;
    let open_re = Regex::new(&format!("(?i:{open})")).ok()?;
    let mut depth = 1i64;
    for m in re.find_iter(s) {
        if m.start() < start {
            continue;
        }
        if open_re.is_match(m.as_str()) {
            depth += 1;
        } else {
            depth -= 1;
        }
        if depth == 0 {
            return Some((m.start(), m.end()));
        }
    }
    None
}

/// 嵌套列表递归深度上限；超限后剥标签扁平化，避免上游深层标签栈溢出（E-19）。
const MAX_FLAT_LI_DEPTH: usize = 100;

fn flat_li(html: &str) -> Vec<String> {
    let mut out = Vec::new();
    fn walk(inner: &str, out: &mut Vec<String>, depth: usize) {
        let mut pos = 0usize;
        for m in LI_OPEN_RE.captures_iter(inner) {
            let whole = m.get(0).unwrap();
            if whole.start() < pos {
                continue;
            }
            let (sub_end, nxt) = match match_close(inner, whole.end(), "<li[^>]*>", "</li>") {
                Some((st, en)) => (&inner[whole.end()..st], en),
                None => (&inner[whole.end()..], inner.len()),
            };
            let mut kids: Vec<&str> = Vec::new();
            let mut rest: Vec<&str> = Vec::new();
            let mut p = 0usize;
            for mu in UL_OPEN_RE.captures_iter(sub_end) {
                let uwhole = mu.get(0).unwrap();
                if uwhole.start() < p {
                    continue;
                }
                let Some((tu_st, tu_end)) = match_close(sub_end, uwhole.end(), "<ul[^>]*>", "</ul>") else {
                    continue;
                };
                kids.push(&sub_end[uwhole.end()..tu_st]);
                rest.push(&sub_end[p..uwhole.start()]);
                p = tu_end;
            }
            rest.push(&sub_end[p..]);
            out.push(rest.concat());
            if depth >= MAX_FLAT_LI_DEPTH {
                for k in kids {
                    let flat = REL_TAG_RE.replace_all(k, " ");
                    let flat = flat.split_whitespace().collect::<Vec<_>>().join(" ");
                    if !flat.is_empty() {
                        out.push(flat);
                    }
                }
            } else {
                for k in kids {
                    walk(k, out, depth + 1);
                }
            }
            pos = nxt;
        }
    }
    walk(html, &mut out, 0);
    out
}

fn p_inner(s: &str) -> String {
    let s = s.strip_prefix("<p>").unwrap_or(s);
    let s = s.strip_suffix("</p>").unwrap_or(s);
    s.to_string()
}

struct BibCtx<'a> {
    items: &'a [String],
    ids: &'a serde_json::Map<String, Value>,
    used: HashSet<usize>,
    cursor: i64,
}

impl BibCtx<'_> {
    fn next_free(&self, start: usize) -> usize {
        let mut j = start;
        while self.used.contains(&j) && j < self.items.len() {
            j += 1;
        }
        j
    }

    fn nodes_html(&mut self, nodes: &[Value]) -> String {
        let mut out: Vec<String> = Vec::new();
        for nd in nodes {
            let mut j = nd.get("i").and_then(|v| v.as_u64()).map(|x| x as usize);
            if j.is_none() || j.is_some_and(|x| self.used.contains(&x)) {
                let has_c = nd.get("c").is_some_and(|v| !v.is_null());
                let has_t = nd.get("t").and_then(|v| v.as_i64()).unwrap_or(0) != 0;
                if has_c && !has_t {
                    let c = nd.get("c").and_then(|v| v.as_array()).cloned().unwrap_or_default();
                    let inner = self.nodes_html(&c);
                    out.push(format!(
                        "<li>\n\n<ul {}>\n\n{inner}\n</ul>\n\n</li>",
                        nd.get("u").and_then(|v| v.as_str()).unwrap_or("")
                    ));
                    continue;
                }
                if nd.get("e").and_then(|v| v.as_i64()).unwrap_or(0) != 0 {
                    out.push("<li></li>".to_string());
                    continue;
                }
                j = Some(self.next_free((self.cursor + 1).max(0) as usize));
            }
            let j = j.unwrap_or(0);
            if j >= self.items.len() || self.used.contains(&j) {
                continue;
            }
            self.cursor = j as i64;
            self.used.insert(j);
            let content = self.items.get(j).map(|s| s.as_str()).unwrap_or("");
            let lid = self.ids.get(&j.to_string()).and_then(|v| v.as_str());
            let mut head = match lid {
                Some(id) => format!("<li id=\"{id}\">{content}"),
                None => format!("<li>{content}"),
            };
            if let Some(c) = nd.get("c").and_then(|v| v.as_array()) {
                let inner = self.nodes_html(c);
                head.push_str(&format!(
                    "\n\n<ul {}>\n\n{inner}\n</ul>\n\n</li>",
                    nd.get("u").and_then(|v| v.as_str()).unwrap_or("")
                ));
            } else {
                head.push_str("</li>");
            }
            out.push(head);
        }
        out.join("\n\n")
    }
}

fn ul(chunk: &[(Option<usize>, String)], ids: &serde_json::Map<String, Value>) -> String {
    let mut lis: Vec<String> = Vec::new();
    let mut prev: Option<usize> = None;
    for (j, c) in chunk {
        let j = match j {
            Some(x) => *x,
            None => prev.map(|x| x + 1).unwrap_or(0),
        };
        prev = Some(j);
        let lid = ids.get(&j.to_string()).and_then(|v| v.as_str());
        lis.push(match lid {
            Some(id) => format!("<li id=\"{id}\">{c}</li>"),
            None => format!("<li>{c}</li>"),
        });
    }
    format!("<ul class=\"hanging\">\n\n{}\n</ul>\n\n", lis.join("\n\n"))
}

fn render_bib(bib: &[usize], rest: &[String], hid_map: &HashMap<usize, Option<String>>, ledger: &Value) -> String {
    if bib.is_empty() {
        return String::new();
    }
    let rname = head_of(&rest[bib[0]])
        .map(|h| h.1.trim().to_string())
        .unwrap_or_default();
    let bh = ledger
        .get("bib_heads")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut skip_h: Option<usize> = None;
    let mut bh_sel: Option<&Value> = None;
    for (k, h) in bh.iter().enumerate() {
        if h.get(1).and_then(|v| v.as_str()).unwrap_or("").trim() == rname {
            skip_h = Some(k);
            bh_sel = Some(h);
            break;
        }
    }
    if bh_sel.is_none() && !bh.is_empty() {
        skip_h = Some(0);
        bh_sel = Some(&bh[0]);
    }
    let (hlv, hname, hhid) = match bh_sel {
        Some(h) => {
            let hlv = h.get(0).and_then(|v| v.as_u64()).unwrap_or(2).max(1) as u8;
            let hname = h.get(1).and_then(|v| v.as_str()).unwrap_or("").to_string();
            let hhid = h
                .get(2)
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            (hlv, hname, hhid)
        }
        None => (2u8, rname.clone(), Some("Bib".to_string())),
    };
    let mut parts: Vec<String> = vec![format!(
        "\n<div id=\"bibliography\">\n\n{}\n\n",
        heading_tag(hlv, hhid.as_deref(), &enc(&hname, ledger))
    )];
    let body: Vec<usize> = bib[1..].to_vec();
    let mut items: Vec<String> = Vec::new();
    for i in &body {
        if rest[*i].starts_with("<ul") {
            items.extend(flat_li(&rest[*i]));
        }
    }
    let subs: Vec<(u8, String, Option<String>)> = body
        .iter()
        .filter_map(|i| {
            let (lv, txt) = head_of(&rest[*i])?;
            Some((lv, txt.trim().to_string(), hid_map.get(i).and_then(|x| x.clone())))
        })
        .collect();
    let ps: Vec<&String> = body
        .iter()
        .map(|i| &rest[*i])
        .filter(|b| b.starts_with("<p>"))
        .collect();
    let counts: Vec<usize> = match ledger.get("bib_groups").and_then(|v| v.as_array()) {
        Some(a) => a.iter().map(|v| v.as_u64().unwrap_or(0) as usize).collect(),
        None => {
            if items.is_empty() {
                Vec::new()
            } else {
                vec![items.len()]
            }
        }
    };
    let ids = ledger
        .get("bib_ids")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();
    let empty_ids = serde_json::Map::new();
    let ids_ref = if ids.is_empty() { &empty_ids } else { &ids };
    let mut k = 0usize;
    let tree = ledger
        .get("bib_tree")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut ul_i = 0usize;
    if let Some(seq) = ledger.get("bib_seq").and_then(|v| v.as_array()) {
        let bh_arr = ledger
            .get("bib_heads")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let mut bhi = 0usize;
        let tables: Vec<&String> = body
            .iter()
            .map(|i| &rest[*i])
            .filter(|b| b.starts_with("<table"))
            .collect();
        let bqs: Vec<&String> = body
            .iter()
            .map(|i| &rest[*i])
            .filter(|b| b.starts_with("<blockquote"))
            .collect();
        let mut tb_i = 0usize;
        let mut ctx = BibCtx {
            items: &items,
            ids: ids_ref,
            used: HashSet::new(),
            cursor: -1,
        };
        for entry in seq {
            let kind = entry.get(0).and_then(|v| v.as_str()).unwrap_or("");
            let idxv = entry.get(1).cloned().unwrap_or(Value::Null);
            match kind {
                "h" => {
                    let mut lv = None;
                    let mut name: Option<String> = None;
                    let mut hid: Option<String> = None;
                    let pos = bhi;
                    if let Some(i) = idxv.as_u64().map(|x| x as usize)
                        && i < subs.len()
                    {
                        lv = Some(subs[i].0);
                        name = Some(subs[i].1.clone());
                        hid = subs[i].2.clone();
                    }
                    if bhi < bh_arr.len() {
                        let b = &bh_arr[bhi];
                        let arr = b.as_array().cloned().unwrap_or_default();
                        let l2 = arr.first().and_then(|v| v.as_u64()).map(|x| x as u8);
                        let t2 = arr.get(1).and_then(|v| v.as_str()).map(|s| s.to_string());
                        let i2 = arr.get(2).and_then(|v| v.as_str()).map(|s| s.to_string());
                        if let Some(x) = l2 {
                            lv = Some(x);
                        }
                        if let Some(x) = t2 {
                            name = Some(x);
                        }
                        if hid.is_none() && i2.is_some() {
                            hid = i2;
                        }
                    }
                    bhi += 1;
                    if (!bh_arr.is_empty() && skip_h.is_some_and(|s| pos <= s))
                        || (bh_arr.is_empty() && lv == Some(2) && name.as_deref() == Some("Bibliography"))
                    {
                        continue;
                    }
                    if let Some(n) = &name
                        && REGION_HEADS
                            .iter()
                            .any(|(rn, _)| *rn == REL_TAG_RE.replace_all(n, "").trim())
                    {
                        continue;
                    }
                    if let (Some(lv), Some(name)) = (lv, name)
                        && lv != 0
                        && !name.is_empty()
                    {
                        let bt = bh_arr
                            .get(bhi - 1)
                            .and_then(|b| b.as_array())
                            .and_then(|a| a.get(3))
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        let hname_enc = enc(&name, ledger);
                        if !bt.is_empty() {
                            parts.push(format!("{}{bt}", heading_tag(lv, hid.as_deref(), &hname_enc)));
                        } else {
                            parts.push(format!("{}\n\n", heading_tag(lv, hid.as_deref(), &hname_enc)));
                        }
                    }
                }
                "table" => {
                    if tb_i < tables.len() {
                        parts.push(format!("{}\n\n", tables[tb_i]));
                        tb_i += 1;
                    }
                }
                "p" => {
                    if let Some(i) = idxv.as_u64().map(|x| x as usize)
                        && i < ps.len()
                    {
                        parts.push(format!("{}\n\n", ps[i].replacen("<p>", "<p>\n", 1)));
                    }
                }
                "pd" => {
                    if let Some(i) = idxv.as_u64().map(|x| x as usize)
                        && i < items.len()
                    {
                        parts.push(format!("<p>\n{}</p>\n\n", items[i]));
                    }
                }
                "bq" => {
                    if let Some(i) = idxv.as_u64().map(|x| x as usize)
                        && i < bqs.len()
                    {
                        parts.push(format!("{}\n\n", bqs[i]));
                    }
                }
                "dl" => {
                    let dls = ledger
                        .get("bib_dl")
                        .and_then(|v| v.as_array())
                        .cloned()
                        .unwrap_or_default();
                    if let Some(i) = idxv.as_u64().map(|x| x as usize)
                        && i < dls.len()
                    {
                        let rec = &dls[i];
                        let mut rows: Vec<String> = Vec::new();
                        for pair in rec.get("pairs").and_then(|v| v.as_array()).into_iter().flatten() {
                            let pa = pair.as_array().cloned().unwrap_or_default();
                            let dt_i = pa.first().and_then(|v| v.as_u64()).map(|x| x as usize);
                            let dd_i = pa.get(1).and_then(|v| v.as_u64()).map(|x| x as usize);
                            let dt_a = pa.get(2).and_then(|v| v.as_str()).unwrap_or("");
                            let dd_a = pa.get(3).and_then(|v| v.as_str()).unwrap_or("");
                            let mut dt_in = dt_i
                                .filter(|x| *x < ps.len())
                                .map(|x| p_inner(ps[x]))
                                .unwrap_or_default();
                            let mut dd_in = dd_i
                                .filter(|x| *x < ps.len())
                                .map(|x| p_inner(ps[x]))
                                .unwrap_or_default();
                            if dd_in.is_empty()
                                && let Some(x) = pa.get(4).and_then(|v| v.as_u64()).map(|x| x as usize)
                                && x < items.len()
                            {
                                dd_in = items[x].clone();
                            }
                            if dt_in.is_empty() {
                                dt_in = String::new();
                            }
                            rows.push(format!("<dt{dt_a}>{dt_in}</dt>\n<dd{dd_a}>{dd_in}</dd>"));
                        }
                        if !rows.is_empty() {
                            parts.push(format!(
                                "<dl{}>\n{}\n</dl>\n\n",
                                rec.get("attrs").and_then(|v| v.as_str()).unwrap_or(""),
                                rows.join("\n")
                            ));
                        }
                    }
                }
                "ul" | "ol" => {
                    if kind == "ul" && !tree.is_empty() && ul_i < tree.len() {
                        let nodes = tree[ul_i]
                            .get("nodes")
                            .and_then(|v| v.as_array())
                            .cloned()
                            .unwrap_or_default();
                        ul_i += 1;
                        if !nodes.is_empty() {
                            let inner = ctx.nodes_html(&nodes);
                            parts.push(format!("<ul class=\"hanging\">\n\n{inner}\n</ul>\n\n"));
                            continue;
                        }
                    }
                    let chunk: Vec<(Option<usize>, String)> = match idxv.as_array() {
                        Some(a) => a
                            .iter()
                            .filter_map(|j| {
                                let n = j.as_u64()? as usize;
                                items.get(n).map(|c| (Some(n), c.clone()))
                            })
                            .collect(),
                        None => Vec::new(),
                    };
                    if !chunk.is_empty() {
                        if kind == "ol" {
                            let lis: Vec<String> = chunk
                                .iter()
                                .map(|(j, c)| {
                                    let lid = j.and_then(|x| ids_ref.get(&x.to_string())).and_then(|v| v.as_str());
                                    match lid {
                                        Some(id) => format!("<li id=\"{id}\">{c}</li>"),
                                        None => format!("<li>{c}</li>"),
                                    }
                                })
                                .collect();
                            parts.push(format!("<ol>\n\n{}\n</ol>\n\n", lis.join("\n\n")));
                        } else {
                            parts.push(ul(&chunk, ids_ref));
                        }
                    }
                }
                _ => {}
            }
        }
        parts.push("</div> \n".into());
        return parts.concat();
    }
    if subs.is_empty() && !items.is_empty() {
        let chunk: Vec<(Option<usize>, String)> = items.iter().enumerate().map(|(i, s)| (Some(i), s.clone())).collect();
        parts.push(ul(&chunk, ids_ref));
        k = items.len();
    }
    for (i, (lv, name, hid)) in subs.iter().enumerate() {
        let n = counts.get(i).copied().unwrap_or(0);
        let end = (k + n).min(items.len());
        let chunk: Vec<(Option<usize>, String)> = (k..end).map(|j| (Some(j), items[j].clone())).collect();
        k = end;
        parts.push(format!("{}\n\n", heading_tag(*lv, hid.as_deref(), name)));
        if !chunk.is_empty() {
            parts.push(ul(&chunk, ids_ref));
        }
    }
    if k < items.len() {
        let chunk: Vec<(Option<usize>, String)> = (k..items.len()).map(|j| (Some(j), items[j].clone())).collect();
        parts.push(ul(&chunk, ids_ref));
    }
    parts.push("</div> \n".into());
    parts.concat()
}

fn render_acad(acad: &[usize], rest: &[String], hid_map: &HashMap<usize, Option<String>>, ledger: &Value) -> String {
    if acad.is_empty() {
        return String::new();
    }
    let head = &rest[acad[0]];
    let mut rows: Vec<(String, String)> = Vec::new();
    for i in &acad[1..] {
        for r in ACAD_TR_RE.captures_iter(&rest[*i]) {
            let row = (r[1].to_string(), r[2].to_string());
            if !rows.contains(&row) {
                rows.push(row);
            }
        }
        for r in ACAD_TR2_RE.captures_iter(&rest[*i]) {
            let row = (r[1].to_string(), r[2].to_string());
            if !rows.contains(&row) {
                rows.push(row);
            }
        }
    }
    let icons: Vec<(String, String)> = match ledger.get("acad_icons").and_then(|v| v.as_array()) {
        Some(a) => a
            .iter()
            .map(|x| {
                (
                    x.get(0).and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    x.get(1).and_then(|v| v.as_str()).unwrap_or("").to_string(),
                )
            })
            .collect(),
        None => ACAD_ROWS.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
    };
    let (_, head_txt) = head_of(head).expect("学术工具标题");
    let mut out = vec![format!(
        "\n<div id=\"academic-tools\">\n{}\n\n<blockquote>\n<table class=\"vert-top\">\n",
        heading_tag(
            2,
            hid_map
                .get(&acad[0])
                .and_then(|x| x.as_deref())
                .filter(|s| !s.is_empty())
                .or(Some("Aca")),
            head_txt.trim()
        )
    )];
    for (i, (_cell1, cell2)) in rows.iter().enumerate() {
        let (icon, alt) = if i < icons.len() {
            (icons[i].0.clone(), icons[i].1.clone())
        } else if i < ACAD_ROWS.len() {
            (ACAD_ROWS[i].0.to_string(), ACAD_ROWS[i].1.to_string())
        } else {
            let last = ACAD_ROWS.len() - 1;
            (ACAD_ROWS[last].0.to_string(), ACAD_ROWS[last].1.to_string())
        };
        let cell2 = ACAD_HREF_RE
            .replace_all(cell2, "<a href=\"$1\" target=\"other\"")
            .to_string();
        if !icon.is_empty() {
            out.push(format!(
                "<tr>\n<td><img src=\"../../symbols/{icon}\" alt=\"{alt}\" /></td>\n<td>{cell2}</td>\n</tr>\n"
            ));
        } else {
            out.push(format!("<tr>\n<td></td>\n<td>{cell2}</td>\n</tr>\n"));
        }
    }
    out.push("</table>\n</blockquote>\n</div>\n".into());
    let tb = acad[1..].iter().find(|i| rest[**i].contains("<tr")).copied();
    let head_name = head_of(head)
        .map(|h| REL_TAG_RE.replace_all(h.1.trim(), "").trim().to_string())
        .unwrap_or_default();
    for i in &acad[1..] {
        if Some(*i) == tb || rest[*i].contains("<tr") {
            continue;
        }
        if let Some((_, txt)) = head_of(&rest[*i])
            && REL_TAG_RE.replace_all(txt.trim(), "").trim() == head_name
        {
            continue;
        }
        out.push(format!("\n{}\n", rest[*i]));
    }
    out.concat()
}

fn render_other(oth: &[usize], rest: &[String], hid_map: &HashMap<usize, Option<String>>) -> String {
    if oth.is_empty() {
        return String::new();
    }
    let head = &rest[oth[0]];
    let body = oth[1..]
        .iter()
        .map(|i| rest[*i].as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let body = body.replacen("<p>", "<p>\n", 1);
    let (_, txt) = head_of(head).expect("OIR 标题");
    format!(
        "\n<div id=\"other-internet-resources\">\n\n{}\n\n{body}\n</div>\n",
        heading_tag(
            2,
            hid_map
                .get(&oth[0])
                .and_then(|x| x.as_deref())
                .filter(|s| !s.is_empty())
                .or(Some("Oth")),
            txt.trim()
        )
    )
}

fn rel_flat(x: &str) -> String {
    let no_cmt = REL_CMT_RE.replace_all(x, "");
    let no_tag = REL_TAG_RE.replace_all(&no_cmt, "").to_string();
    let no_ent = REL_ENT_RE.replace_all(&no_tag, "").to_string();
    REL_WS_RE.replace_all(&no_ent, "").to_string()
}

fn render_rel(rel: &[usize], rest: &[String], hid_map: &HashMap<usize, Option<String>>, ledger: &Value) -> String {
    if rel.is_empty() {
        return String::new();
    }
    let head = &rest[rel[0]];
    let body = rel[1..]
        .iter()
        .map(|i| rest[*i].as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let inner = REL_P_RE
        .captures(&body)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_else(|| body.clone());
    let items = ledger.get("rel_items").and_then(|v| v.as_array());
    let mut para: String;
    if let Some(items) = items.filter(|i| !i.is_empty()) {
        let trailing = ledger.get("rel_trailing").and_then(|v| v.as_bool()).unwrap_or(false);
        let has_sep = items.iter().any(|it| it.get("sep").is_some());
        let mut lines: Vec<String> = Vec::new();
        for (i, it) in items.iter().enumerate() {
            let txt = enc(it.get("text").and_then(|v| v.as_str()).unwrap_or(""), ledger);
            let nxt = if has_sep {
                (i + 1 < items.len() && items[i + 1].get("sep").and_then(|v| v.as_bool()).unwrap_or(false))
                    || (i == items.len() - 1 && trailing)
            } else {
                i < items.len() - 1 || trailing
            };
            let sep = if nxt { " |" } else { "" };
            let kind = it.get("kind").and_then(|v| v.as_str()).unwrap_or("");
            if kind == "dead" {
                lines.push(format!(
                    " <!--<a href=\"{}\">-->{txt}<!--</a>-->{sep}",
                    it.get("href").and_then(|v| v.as_str()).unwrap_or("")
                ));
            } else if kind == "a" {
                lines.push(format!(
                    " <a href=\"{}\">{txt}</a>{sep}",
                    it.get("href").and_then(|v| v.as_str()).unwrap_or("")
                ));
            } else {
                lines.push(format!("{txt}{sep}"));
            }
        }
        para = lines.join("\n");
        if ledger.get("rel_lead").is_some_and(|v| match v {
            Value::Bool(b) => *b,
            Value::Number(n) => n.as_i64().unwrap_or(0) != 0,
            Value::String(s) => !s.is_empty(),
            Value::Array(a) => !a.is_empty(),
            Value::Object(o) => !o.is_empty(),
            Value::Null => false,
        }) {
            para = format!(
                " |\n{}",
                if para.starts_with(' ') {
                    para
                } else {
                    format!(" {para}")
                }
            );
        }
    } else {
        para = inner.trim().to_string();
    }
    let (_, txt) = head_of(head).expect("相关条目标题");
    let mut out = format!(
        "\n<div id=\"related-entries\">\n\n{}\n\n<p>\n{para}\n\n</p>\n</div>\n",
        heading_tag(
            2,
            hid_map
                .get(&rel[0])
                .and_then(|x| x.as_deref())
                .filter(|s| !s.is_empty())
                .or(Some("Rel")),
            txt.trim()
        )
    );
    let para_flat = rel_flat(&para);
    for i in &rel[1..] {
        let b = &rest[*i];
        let bf = rel_flat(b);
        if !bf.is_empty() && para_flat.contains(&bf) {
            continue;
        }
        out.push_str(&format!("\n{b}\n"));
    }
    out
}

/// 正文块 id 形态（供后续 page_assemble 诊断）。
pub fn block_era_id(text: &str) -> String {
    crate::assembly::page_layout::era_id(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_blocks_keeps_adjacent_blocks() {
        let art = "<h2>Bibliography</h2>\n<p>a</p>\n<ul><li>b</li></ul>";
        let blocks = split_blocks(art);
        assert_eq!(blocks.len(), 3, "{blocks:?}");
    }

    #[test]
    fn head_parse() {
        assert_eq!(head_of("<h2 id=\"x\">T</h2>"), Some((2, "T".to_string())));
        assert_eq!(head_of("<p>x</p>"), None);
    }

    #[test]
    fn flat_li_nested() {
        let html = "<ul><li>a<ul><li>b</li></ul></li><li>c</li></ul>";
        assert_eq!(flat_li(html), vec!["a".to_string(), "b".to_string(), "c".to_string()]);
    }

    #[test]
    fn flat_li_depth_is_bounded_and_flattened() {
        let depth = MAX_FLAT_LI_DEPTH + 50;
        let mut html = String::new();
        for _ in 0..depth {
            html.push_str("<ul><li>x");
        }
        for _ in 0..depth {
            html.push_str("</li></ul>");
        }
        let out = flat_li(&html);
        assert!(out.iter().any(|s| s.contains('x')), "超限仍应保留文本");
        assert!(
            out.len() <= MAX_FLAT_LI_DEPTH + 2,
            "嵌套超过深度上限后应扁平化，不得继续递归（got {}）",
            out.len()
        );
    }

    #[test]
    fn heading_id_forms() {
        assert_eq!(heading_tag(2, None, "T"), "<h2>T</h2>");
        assert_eq!(heading_tag(2, Some("Bib"), "T"), "<h2 id=\"Bib\">T</h2>");
        assert_eq!(heading_tag(2, Some("name:x"), "T"), "<h2><a name=\"x\">T</a></h2>");
    }

    #[test]
    fn minimal_build() {
        let html =
            "<h1>Title</h1>\n<div id=\"pubinfo\"><em>First published X</em></div>\n<h2 id=\"h\">Sec</h2>\n<p>Body</p>";
        let ledger = serde_json::json!({"hids": [{"id": "h"}], "wrap_width": 0, "ack_div": 1});
        let out = build(html, &ledger).expect("build");
        assert!(out.contains("<h1>Title</h1>"));
        assert!(out.contains("<div id=\"pubinfo\"><em>First published X</em></div>"));
        assert!(out.contains("<div id=\"main-text\">"));
        assert!(out.contains("<h2 id=\"h\">Sec</h2>"));
    }

    #[test]
    fn malformed_h1_or_pubinfo_returns_none_instead_of_panicking() {
        let ledger = serde_json::json!({"hids": [], "wrap_width": 0, "ack_div": 1});
        // 裸 <h1>（len=4）与未闭合 <h1>x：旧实现 b[4..b.len()-5] 下溢/越界 panic。
        assert_eq!(build("<h1>", &ledger), None);
        assert_eq!(build("<h1>x", &ledger), None);
        // 未闭合或非 <em> 包裹的 pubinfo 块：旧实现固定前缀/后缀切片 panic。
        assert_eq!(build("<h1>T</h1>\n<div id=\"pubinfo\">", &ledger), None);
        assert_eq!(build("<h1>T</h1>\n<div id=\"pubinfo\">x</div>", &ledger), None);
        // 合法 h1 + pubinfo 仍可构建。
        assert!(build("<h1>T</h1>\n<div id=\"pubinfo\"><em>P</em></div>", &ledger).is_some());
    }
}
