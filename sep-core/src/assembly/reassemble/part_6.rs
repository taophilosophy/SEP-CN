//! `assembly/reassemble.rs` 子模块 part_6（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn split_pipe_cells(line: &str) -> Vec<String> {
    let chars = char_vec(line.trim());
    let mut parts: Vec<String> = Vec::new();
    let mut cur = String::new();
    for (idx, &c) in chars.iter().enumerate() {
        if c == '|' && (idx == 0 || chars[idx - 1] != '\\') {
            parts.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    parts.push(cur);
    if parts.first().is_some_and(|p| p.is_empty()) {
        parts.remove(0);
    }
    if parts.last().is_some_and(|p| p.is_empty()) {
        parts.pop();
    }
    parts.iter().map(|p| p.replace("\\|", "|")).collect()
}

pub(crate) fn is_pipe_sep(s: &str) -> bool {
    s.contains('-') && PIPE_SEP_RE.is_match(s.trim_matches('|'))
}

pub(crate) fn pipe_rows(body: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for ln in body.split('\n') {
        let s = ln.trim();
        if !s.starts_with('|') {
            continue;
        }
        if is_pipe_sep(s) {
            continue;
        }
        rows.push(split_pipe_cells(s));
    }
    rows
}

pub(crate) fn pipe_rows_collect(lines: &[String], mut i: usize) -> (Vec<Vec<String>>, usize, bool) {
    let mut rows = Vec::new();
    let mut saw = false;
    while i < lines.len() && lines[i].trim().starts_with('|') {
        let s = lines[i].trim();
        if is_pipe_sep(s) {
            saw = true;
        } else {
            rows.push(split_pipe_cells(s));
        }
        i += 1;
    }
    (rows, i, saw)
}

pub(crate) fn table_html(rows: &[Vec<String>], cap_md: Option<&str>, ra: &mut Reassembler) -> String {
    let mut trs = String::new();
    for r in rows {
        let cells: Vec<String> = r.iter().map(|c| ra.td(c)).collect();
        trs.push_str(&format!("<tr>{}</tr>", cells.concat()));
    }
    let cap = match cap_md {
        Some(c) => format!("<caption>{}</caption>", ra.inline_md_to_html(c)),
        None => String::new(),
    };
    format!("<table>{cap}{trs}</table>")
}

pub(crate) enum ListBlock {
    Table(Vec<Vec<String>>),
    Para(String),
}

pub(crate) struct ListItem {
    pub(crate) ordered: bool,
    pub(crate) text: String,
    pub(crate) blocks: Vec<ListBlock>,
}

pub(crate) fn indent_of(ln: &str) -> usize {
    ln.chars().count() - ln.trim_start().chars().count()
}

pub(crate) fn collect_list(lines: &[String], mut i: usize) -> (Vec<ListItem>, usize) {
    let mut items: Vec<ListItem> = Vec::new();
    let base_indent = indent_of(&lines[i]);
    while i < lines.len() {
        let ln = &lines[i];
        if ln.trim().is_empty() {
            let mut j = i;
            while j < lines.len() && lines[j].trim().is_empty() {
                j += 1;
            }
            if j < lines.len() && !items.is_empty() && indent_of(&lines[j]) > base_indent {
                let s2 = lines[j].trim().to_string();
                if s2.starts_with('|') {
                    let (rows, k, saw) = pipe_rows_collect(lines, j);
                    if saw && !rows.is_empty() {
                        items.last_mut().unwrap().blocks.push(ListBlock::Table(rows));
                        i = k;
                        continue;
                    }
                } else if !MD_LIST_RE.is_match(&lines[j]) {
                    items.last_mut().unwrap().blocks.push(ListBlock::Para(s2));
                    i = j + 1;
                    continue;
                }
            }
            break;
        }
        let Some(m) = MD_LIST_RE.captures(ln) else {
            break;
        };
        let ind = indent_of(ln);
        if ind < base_indent {
            break;
        }
        let marker = m.get(2).map(|x| x.as_str()).unwrap_or("");
        let ordered = marker.chars().next().is_some_and(|c| c.is_ascii_digit());
        items.push(ListItem {
            ordered,
            text: m.get(3).map(|x| x.as_str().to_string()).unwrap_or_default(),
            blocks: Vec::new(),
        });
        i += 1;
    }
    (items, i)
}

pub(crate) fn pubinfo_html(lines: &[String]) -> Option<String> {
    for ln in lines {
        let s = ln.trim();
        if s.starts_with("**First published") && s.ends_with("**") {
            return Some(format!("<div id=\"pubinfo\"><em>{}</em></div>", &s[2..s.len() - 2]));
        }
    }
    None
}

/// `^note-(?!1[5-9]\d\d\b|20\d\d\b)\S+$`（lookahead 手写）。
pub(crate) fn is_note_def_key(k: &str) -> bool {
    let Some(rest) = k.strip_prefix("note-") else {
        return false;
    };
    if rest.is_empty() || rest.chars().any(py_isspace) {
        return false;
    }
    let cs = char_vec(rest);
    if cs.len() >= 4
        && cs[0].is_ascii_digit()
        && cs[1].is_ascii_digit()
        && cs[2].is_ascii_digit()
        && cs[3].is_ascii_digit()
    {
        let y: u32 = cs[..4].iter().collect::<String>().parse().unwrap_or(0);
        let yearish = (1500..=1999).contains(&y) || (2000..=2099).contains(&y);
        let boundary = cs.get(4).is_none_or(|c| !c.is_alphanumeric() && *c != '_');
        if yearish && boundary {
            return false;
        }
    }
    true
}

pub(crate) fn is_block_start(ln: &str) -> bool {
    let s = ln.trim();
    s.is_empty()
        || s.starts_with('>')
        || s.starts_with('|')
        || MD_HEAD_RE.is_match(ln)
        || MD_DEF_RE.is_match(ln)
        || MD_LIST_RE.is_match(ln)
        || fullmatch(&PUBINFO_LINE_RE, s)
}

impl Reassembler {
    pub(crate) fn bib_ul_html(&mut self, defs: &[String]) -> String {
        let mut lis = String::new();
        for d in defs {
            lis.push_str(&format!("<li>{}</li>", self.inline_md_to_html(d)));
        }
        format!("<ul>{lis}</ul>")
    }

    pub(crate) fn list_html(&mut self, items: &[ListItem]) -> String {
        let tag = if items[0].ordered { "ol" } else { "ul" };
        let mut parts = String::new();
        for it in items {
            let mut body = self.inline_md_to_html(&it.text);
            for b in &it.blocks {
                match b {
                    ListBlock::Table(rows) => body.push_str(&table_html(rows, None, self)),
                    ListBlock::Para(p) => body.push_str(&self.inline_md_to_html(p)),
                }
            }
            parts.push_str(&format!("<li>{body}</li>"));
        }
        format!("<{tag}>{parts}</{tag}>")
    }

    /// md 全文 → 正文 HTML（`reassemble_article` 同式；title 恒 None）。
    pub fn run(&mut self, md: &str, authors: &[String], led: Option<&Value>) -> String {
        let authors: Vec<String> = authors.iter().filter(|a| !a.trim().is_empty()).cloned().collect();
        let get = |k: &str| led.and_then(|v| v.get(k));
        let greek = parse_char_list_map(get("greek"));
        let greek_ital = parse_char_list_map(get("greek_ital"));
        let (md2, names) = plan_ital_greek(md, greek.as_ref(), greek_ital.as_ref());
        self.ital_names = names;
        self.sup_pos = parse_char_list_map(get("sup_pos"));
        self.sup_idx.clear();
        self.bq = get("bq")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().map(|x| x.as_i64().unwrap_or(0)).collect());
        self.bq_idx = 0;
        self.pubinfo_done = false;
        self.photo_pre = get("photo_pre_h1")
            .map(|v| v.as_bool().unwrap_or(false) || v.as_i64().unwrap_or(0) != 0)
            .unwrap_or(false);
        self.caption_line.clear();
        self.greek = greek;
        self.greek_idx.clear();
        self.em = parse_char_str_map(get("entities"));
        self.note_forms = parse_note_forms(get("note_forms"));
        self.math_forms = get("math_forms")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect());
        self.math_dollars = parse_math_dollars(get("math_dollars"));
        self.math_idx = 0;
        self.links = parse_links(get("links"));
        self.links_used = vec![false; self.links.len()];
        self.link_idx = 0;
        self.note_idx = 0;
        self.note_seen.clear();
        self.macro_uses = get("macro_uses")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
            .unwrap_or_default();
        self.macro_use_idx = 0;
        self.ital = get("italics")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("em")
            .to_string();
        self.greek_form = get("greek_form").and_then(|v| v.as_str()).map(String::from);

        let mut lines: Vec<String> = md2.split('\n').map(String::from).collect();
        if self.photo_pre
            && let Some(k0) = lines.iter().position(|ln| ln.contains("!["))
        {
            let mut grp = vec![lines[k0].clone()];
            let mut j = k0 + 1;
            while j < lines.len() && lines[j].trim().is_empty() {
                j += 1;
            }
            let mut take = vec![k0];
            if j < lines.len()
                && lines[j].chars().count() <= 200
                && !lines[j].trim_start().starts_with('#')
                && !lines[j].trim_start().starts_with('|')
                && !fullmatch(&PUBINFO_LINE_RE, lines[j].trim())
                && !MD_LIST_RE.is_match(lines[j].trim())
            {
                grp.push(String::new());
                grp.push(lines[j].clone());
                take.push(j);
                self.caption_line = lines[j].clone();
            }
            let rest: Vec<String> = lines
                .iter()
                .enumerate()
                .filter(|(k, _)| !take.contains(k))
                .map(|(_, v)| v.clone())
                .collect();
            let mut newlines = grp;
            newlines.extend(rest);
            lines = newlines;
        }
        if !self.links.is_empty() {
            let mut infence = false;
            let mut new = Vec::with_capacity(lines.len());
            for ln in lines.drain(..) {
                if ln.trim_start().starts_with("```") {
                    infence = !infence;
                    new.push(ln);
                    continue;
                }
                if infence {
                    new.push(ln);
                } else {
                    new.push(self.restore_links(&ln));
                }
            }
            lines = new;
        }
        let mut bib_defs: Vec<String> = Vec::new();
        for ln in &lines {
            if let Some(c) = MD_DEF_RE.captures(ln) {
                let key = c.get(1).map(|m| m.as_str()).unwrap_or("");
                if !is_note_def_key(key) {
                    bib_defs.push(c.get(2).map(|m| m.as_str()).unwrap_or("").trim().to_string());
                }
            }
        }
        let mut bib_ul_emitted = false;
        let author_join = if authors.is_empty() {
            None
        } else {
            Some(format!("*{}*", authors.join(", ")))
        };
        let mut out: Vec<String> = Vec::new();
        let n = lines.len();
        let mut i = 0usize;
        while i < n {
            let ln = lines[i].clone();
            let stripped = ln.trim().to_string();
            if stripped.is_empty() {
                i += 1;
                continue;
            }
            if !self.pubinfo_done && fullmatch(&PUBINFO_LINE_RE, &stripped) {
                out.push(pubinfo_html(std::slice::from_ref(&stripped)).unwrap_or_default());
                self.pubinfo_done = true;
                i += 1;
                continue;
            }
            if fullmatch(&AUTHOR_LINE_RE, &stripped)
                && stripped != self.caption_line
                && (i <= 3 || author_join.as_ref().is_some_and(|j| *j == stripped))
            {
                i += 1;
                continue;
            }
            if let Some(m) = MD_HEAD_RE.captures(&ln) {
                let lv = m.get(1).map(|x| x.as_str().chars().count()).unwrap_or(1);
                let text = m.get(2).map(|x| x.as_str()).unwrap_or("").trim().to_string();
                if lv == 1 {
                    out.push(format!("<h1>{}</h1>", self.inline_md_to_html(&text)));
                    i += 1;
                    continue;
                }
                if text == "References（引用注释）" {
                    out.push("<h2>Bibliography</h2>".to_string());
                    i += 1;
                    let mut seen_note = false;
                    while i < n
                        && (lines[i].trim().is_empty()
                            || ((!seen_note) && (lines[i].starts_with("> ") || lines[i].trim() == ">")))
                    {
                        if lines[i].starts_with('>') {
                            seen_note = true;
                        }
                        i += 1;
                    }
                    while i < n {
                        let s2 = lines[i].trim().to_string();
                        if s2.is_empty() {
                            i += 1;
                            continue;
                        }
                        if s2.starts_with("> ") || s2 == ">" {
                            if s2.starts_with("> 原文参考文献已转为脚注引用") {
                                i += 1;
                                continue;
                            }
                            let mut q: Vec<String> = Vec::new();
                            while i < n && lines[i].starts_with('>') {
                                let seg = &lines[i][1..];
                                q.push(seg.strip_prefix(' ').unwrap_or(seg).to_string());
                                i += 1;
                            }
                            let bq = self.render_bq(&q, 0);
                            if !bq.is_empty() {
                                out.push(bq);
                            }
                            continue;
                        }
                        if let Some(mh) = MD_HEAD_RE.captures(&lines[i]) {
                            let lv2 = mh.get(1).map(|x| x.as_str().chars().count()).unwrap_or(1);
                            if lv2 <= 2 {
                                break;
                            }
                            let htxt = mh.get(2).map(|x| x.as_str()).unwrap_or("").trim().to_string();
                            if htxt == "References（引用注释）" {
                                out.push(format!("<h{lv2}>References</h{lv2}>"));
                                i += 1;
                                if !bib_defs.is_empty() && !bib_ul_emitted {
                                    out.push(self.bib_ul_html(&bib_defs));
                                    bib_ul_emitted = true;
                                }
                                continue;
                            }
                            out.push(format!("<h{lv2}>{}</h{lv2}>", self.inline_md_to_html(&htxt)));
                            i += 1;
                            continue;
                        }
                        if MD_DEF_RE.is_match(&lines[i]) {
                            i += 1;
                            continue;
                        }
                        if s2.starts_with('|') || MD_LIST_RE.is_match(&lines[i]) {
                            break;
                        }
                        out.push(format!("<p>{}</p>", self.inline_md_to_html(&s2)));
                        i += 1;
                    }
                    if !bib_defs.is_empty() && !bib_ul_emitted {
                        out.push(self.bib_ul_html(&bib_defs));
                        bib_ul_emitted = true;
                    }
                    continue;
                }
                if text.starts_with("Notes（原文脚注") {
                    i = n;
                    continue;
                }
                out.push(format!("<h{lv}>{}</h{lv}>", self.inline_md_to_html(&text)));
                i += 1;
                continue;
            }
            if stripped.starts_with('>') {
                let mut q: Vec<String> = Vec::new();
                while i < n && lines[i].starts_with('>') {
                    let seg = &lines[i][1..];
                    q.push(seg.strip_prefix(' ').unwrap_or(seg).to_string());
                    i += 1;
                }
                let bq = self.render_bq(&q, 0);
                if !bq.is_empty() {
                    out.push(bq);
                }
                continue;
            }
            if MD_DEF_RE.is_match(&ln) {
                i += 1;
                while i < n && !lines[i].trim().is_empty() {
                    i += 1;
                }
                continue;
            }
            if stripped.starts_with("```") {
                let mut j = i + 1;
                let mut buf: Vec<String> = Vec::new();
                while j < n && !lines[j].trim_start().starts_with("```") {
                    buf.push(lines[j].clone());
                    j += 1;
                }
                if j < n {
                    j += 1;
                }
                out.push(self.pre_html(&buf));
                i = j;
                continue;
            }
            if stripped.starts_with('|') {
                let start = i;
                let (rows, ni, saw_sep) = pipe_rows_collect(&lines, i);
                i = ni;
                if saw_sep {
                    out.push(table_html(&rows, None, self));
                } else {
                    let joined: Vec<&str> = lines[start..i].iter().map(|l| l.trim()).collect();
                    out.push(format!("<p>{}</p>", self.inline_md_to_html(&joined.join(" "))));
                }
                continue;
            }
            if MD_LIST_RE.is_match(&ln) {
                let (items, ni) = collect_list(&lines, i);
                i = ni;
                out.push(self.list_html(&items));
                continue;
            }
            let mut para = vec![stripped.clone()];
            i += 1;
            while i < n && !lines[i].trim().is_empty() && !is_block_start(&lines[i]) {
                para.push(lines[i].trim().to_string());
                i += 1;
            }
            let text = para.join(" ");
            let cap_ok = text.starts_with('*') && (!text.starts_with("**") || text.starts_with("***"));
            let cm = if cap_ok { CAPTION_MD_RE.captures(&text) } else { None };
            let mut j = i;
            while j < n && lines[j].trim().is_empty() {
                j += 1;
            }
            if let Some(cm) = cm
                && j < n
                && lines[j].trim_start().starts_with('|')
            {
                let cap = cm.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
                let (rows, ni, saw_sep) = pipe_rows_collect(&lines, j);
                i = ni;
                if saw_sep {
                    out.push(table_html(&rows, Some(&cap), self));
                    continue;
                }
                out.push(format!("<p>{}</p>", self.inline_md_to_html(&text)));
                let joined: Vec<&str> = lines[j..i].iter().map(|l| l.trim()).collect();
                out.push(format!("<p>{}</p>", self.inline_md_to_html(&joined.join(" "))));
                continue;
            }
            out.push(format!("<p>{}</p>", self.inline_md_to_html(&text)));
        }
        out.join("\n").replace("&#124;", "|")
    }
}
