//! `assembly/reassemble.rs` 子模块 part_4（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn strip_cite_markers(s: &str) -> String {
    let chars = char_vec(s);
    let n = chars.len();
    let mut out = String::new();
    let mut i = 0usize;
    while i < n {
        if i + 1 < n && chars[i] == '[' && chars[i + 1] == '^' {
            let is_note = i + 7 <= n && chars[i + 2..i + 7] == ['n', 'o', 't', 'e', '-'];
            if !is_note {
                let mut j = i + 2;
                while j < n && chars[j] != ']' && !py_isspace(chars[j]) {
                    j += 1;
                }
                if j < n && chars[j] == ']' && j > i + 2 {
                    i = j + 1;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

pub(crate) fn replace_unescaped_dollar(s: &str) -> String {
    let chars = char_vec(s);
    let mut out = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() && chars[i + 1] == '$' && (i == 0 || chars[i - 1] != '\\') {
            out.push('\x05');
            i += 2;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

pub(crate) fn scan_stash_math(s: &str, store: &mut Vec<String>) -> String {
    let chars = char_vec(s);
    let n = chars.len();
    let mut out = String::new();
    let mut i = 0usize;
    while i < n {
        let c = chars[i];
        if c == '\\' && i + 1 < n {
            out.push(chars[i]);
            out.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if c != '$' {
            out.push(c);
            i += 1;
            continue;
        }
        if i + 1 < n && chars[i + 1] == '$' {
            if let Some(j) = display_end(&chars, i + 2) {
                store.push(chars_to_string(&chars[i..j + 2]));
                out.push('\x02');
                out.push_str(&(store.len() - 1).to_string());
                out.push('\x02');
                i = j + 2;
                continue;
            }
        } else if let Some(j) = inline_end(&chars, i + 1) {
            store.push(chars_to_string(&chars[i..j + 1]));
            out.push('\x02');
            out.push_str(&(store.len() - 1).to_string());
            out.push('\x02');
            i = j + 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

pub(crate) fn stash_img(alt: &str, url: &str, store: &mut Vec<String>) -> String {
    let src = IMG_ASSETS_RE
        .captures(url)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
        .unwrap_or_else(|| url.to_string());
    store.push(format!("<img src=\"{src}\" alt=\"{alt}\" />"));
    format!("\x03{}\x03", store.len() - 1)
}

pub(crate) fn stash_imgs(s: &str, store: &mut Vec<String>) -> String {
    let chars = char_vec(s);
    let n = chars.len();
    let mut out = String::new();
    let mut i = 0usize;
    while i < n {
        let mut j = i;
        let mut found = None;
        while j + 1 < n {
            if chars[j] == '!' && chars[j + 1] == '[' {
                found = Some(j);
                break;
            }
            j += 1;
        }
        let Some(j) = found else {
            out.push_str(&chars_to_string(&chars[i..]));
            break;
        };
        let mut d = 1i32;
        let mut k = j + 2;
        while k < n && d != 0 {
            let c = chars[k];
            if c == '\\' {
                k += 2;
                continue;
            }
            if c == '[' {
                d += 1;
            } else if c == ']' {
                d -= 1;
            }
            k += 1;
        }
        let mut e: Option<usize> = None;
        if d == 0 && k < n && chars[k] == '(' {
            let mut q = k + 1;
            while q < n && chars[q] != ')' {
                q += 1;
            }
            if q < n {
                e = Some(q);
            }
        }
        let url = match e {
            Some(e) => chars_to_string(&chars[k + 1..e]),
            None => String::new(),
        };
        if e.is_none() || url.is_empty() || url.chars().any(py_isspace) {
            // 兜底：不平衡 alt（emotion 判例）——非贪婪取行内 `](url)`
            let mut e2 = j + 2;
            let mut done = false;
            while e2 + 1 < n {
                let c = chars[e2];
                if c == '\\' {
                    e2 += 2;
                    continue;
                }
                if c == '\n' {
                    break;
                }
                if c == ']' && chars[e2 + 1] == '(' {
                    let u = e2 + 2;
                    let mut ue = u;
                    while ue < n && chars[ue] != ')' && !py_isspace(chars[ue]) {
                        ue += 1;
                    }
                    if ue < n && chars[ue] == ')' && ue > u {
                        let alt = chars_to_string(&chars[j + 2..e2]);
                        let uurl = chars_to_string(&chars[u..ue]);
                        out.push_str(&chars_to_string(&chars[i..j]));
                        out.push_str(&stash_img(&alt, &uurl, store));
                        i = ue + 1;
                        done = true;
                    }
                    break;
                }
                e2 += 1;
            }
            if done {
                continue;
            }
            out.push_str(&chars_to_string(&chars[i..j + 2]));
            i = j + 2;
            continue;
        }
        out.push_str(&chars_to_string(&chars[i..j]));
        let alt = chars_to_string(&chars[j + 2..k - 1]);
        out.push_str(&stash_img(&alt, &url, store));
        i = e.unwrap() + 1;
    }
    out
}

pub(crate) fn is_md_url(url: &str) -> bool {
    url.starts_with("http:")
        || url.starts_with("https:")
        || url.starts_with("../")
        || url.starts_with('#')
        || url.starts_with("notes.html#")
        || MD_URL_MD_RE.is_match(url)
        || MD_URL_HTML_RE.is_match(url)
}

/// 转义标点占位符（`\_`→0x0b、`` \` ``→0x0c、`\[`/`\]`→0x1c/0x1d、`\@`→0x1e）：
/// 语义上是字面标点，空白判定与 trim 都不得把它们当空白（femapproach 判例）。
pub(crate) fn is_esc_placeholder(c: char) -> bool {
    matches!(c, '\u{0b}' | '\u{0c}' | '\u{1c}'..='\u{1f}')
}

pub(crate) fn ws_not_placeholder(c: char) -> bool {
    py_isspace(c) && !is_esc_placeholder(c)
}

impl Reassembler {
    pub(crate) fn note_ref(&mut self, n: &str, bare: bool) -> String {
        if let Some(forms) = self.note_forms.as_ref() {
            let k = self.note_idx;
            if k < forms.len() && forms[k].0 == n {
                self.note_idx = k + 1;
                if let Some(f) = &forms[k].1
                    && !f.is_empty()
                {
                    return if bare { strip_sup_wrap(f) } else { f.clone() };
                }
            } else if k < forms.len() {
                self.note_idx = k + 1;
            }
        }
        let anchor = format!("<a href=\"notes.html#note-{n}\">{n}</a>");
        if bare && self.note_forms.is_some() {
            return anchor;
        }
        format!("<sup>[{anchor}]</sup>")
    }

    pub(crate) fn link_replacement(&mut self, caps: &regex::Captures) -> String {
        let whole = caps.get(0).map(|m| m.as_str()).unwrap_or("");
        let t0 = caps.get(1).map(|m| m.as_str()).unwrap_or("");
        let url = caps.get(2).map(|m| m.as_str()).unwrap_or("");
        let t = t0.replace('\x06', "[").replace('\x07', "]");
        // 链接文字中的 CommonMark 自动链接（`[<https://…>](url)`，genotype-phenotype
        // 判例）按上文同律还原为文字 URL（去尖括号），否则 `<…>` 会被 HTML 解析吞掉。
        let t = RAW_SPAN_RE
            .replace_all(&t, |c: &regex::Captures| {
                let span = c.get(0).map(|m| m.as_str()).unwrap_or("");
                let inner = span.strip_prefix('<').and_then(|x| x.strip_suffix('>'));
                match inner {
                    Some(inner)
                        if AUTOLINK_URI_RE.is_match(inner)
                            || AUTOLINK_WWW_RE.is_match(inner)
                            || AUTOLINK_EMAIL_RE.is_match(inner) =>
                    {
                        html_escape_text(inner)
                    }
                    _ => span.to_string(),
                }
            })
            .to_string();
        if !is_md_url(url) {
            return whole.to_string();
        }
        if url.starts_with("http://") || url.starts_with("https://") {
            return format!("<a href=\"{url}\" target=\"other\">{t}</a>");
        }
        if let Some(c) = IMG_ASSETS_RE.captures(url)
            && let Some(f) = c.get(1)
        {
            return format!("<a href=\"{}\">{t}</a>", f.as_str());
        }
        if let Some(c) = NOTE_MD_RE.captures(url)
            && let Some(n) = c.get(1)
        {
            if let Some(forms) = self.note_forms.as_ref() {
                let k = self.note_idx;
                if k < forms.len() && forms[k].0 == n.as_str() {
                    self.note_idx = k + 1;
                }
            }
            return format!("<a href=\"{url}\">{t}</a>");
        }
        if let Some(c) = SLUG_MD_RE.captures(url)
            && let Some(base) = c.get(2)
        {
            return format!("<a href=\"{}.html\">{t}</a>", base.as_str());
        }
        if url.starts_with("../") || url.starts_with('#') {
            return format!("<a href=\"{url}\">{t}</a>");
        }
        if BARE_HTML_FRAG_RE.is_match(url) {
            return format!("<a href=\"{url}\">{t}</a>");
        }
        t
    }

    pub(crate) fn math_dollar_fix(&mut self, body: &str) -> String {
        if self.math_dollars.is_empty() || !body.contains("\\$") {
            return body.to_string();
        }
        let key = blank_dollars(body);
        let mut pat: Option<String> = None;
        if let Some(i) = self.math_dollars.iter().position(|(k, _)| *k == key) {
            pat = Some(self.math_dollars.remove(i).1);
        }
        let Some(pat) = pat else {
            return body.to_string();
        };
        let pc = char_vec(&pat);
        let chars = char_vec(body);
        let mut out = String::new();
        let mut i = 0usize;
        let mut j = 0usize;
        while i < chars.len() {
            if i + 1 < chars.len() && chars[i] == '\\' && chars[i + 1] == '$' {
                if j < pc.len() && pc[j] == 'd' {
                    out.push('$');
                } else {
                    out.push_str("\\$");
                }
                j += 1;
                i += 2;
                continue;
            }
            out.push(chars[i]);
            i += 1;
        }
        out
    }

    /// 转义标点占位符（`\_`→0x0b、`` \` ``→0x0c、`\[`/`\]`→0x1c/0x1d、`\@`→0x1e）：
    /// 语义上是字面标点，空白判定与 trim 都不得把它们当空白（femapproach 判例）。
    pub(crate) fn close_mark(
        &mut self,
        out: &mut Vec<String>,
        marks: &mut HashMap<&'static str, usize>,
        runs: &mut HashMap<usize, String>,
        kind: &'static str,
    ) {
        let start = marks.remove(kind).expect("未开标记");
        let content: String = out[start..].concat();
        out.truncate(start);
        runs.remove(&start);
        let cc = char_vec(&content);
        let mut split = cc.len();
        while split > 0 && ws_not_placeholder(cc[split - 1]) {
            split -= 1;
        }
        let trail = chars_to_string(&cc[split..]);
        let body = chars_to_string(&cc[..split]);
        let pad = if trail.is_empty() {
            String::new()
        } else {
            "&#32;".repeat(trail.chars().count())
        };
        if kind == "em" {
            out.push(self.em_render(&format!("{}{pad}", body.trim_matches(ws_not_placeholder))));
        } else {
            out.push(format!("<strong>{body}{pad}</strong>"));
        }
    }

    pub(crate) fn open_mark(
        out: &mut Vec<String>,
        marks: &mut HashMap<&'static str, usize>,
        runs: &mut HashMap<usize, String>,
        kind: &'static str,
    ) {
        let slot = out.len();
        marks.insert(kind, slot);
        out.push(String::new());
        runs.insert(slot, if kind == "strong" { "**" } else { "*" }.to_string());
    }

    pub(crate) fn star_parse(&mut self, s: &str) -> String {
        // re.split(r"(\*+)", s)：文本与星串交替，首项恒为文本（可空）
        let chars = char_vec(s);
        let n = chars.len();
        let mut parts: Vec<String> = Vec::new();
        let mut i = 0usize;
        while i < n {
            let mut text = String::new();
            while i < n && chars[i] != '*' {
                text.push(chars[i]);
                i += 1;
            }
            parts.push(text);
            if i < n {
                let st = i;
                while i < n && chars[i] == '*' {
                    i += 1;
                }
                parts.push(chars_to_string(&chars[st..i]));
            }
        }
        if parts.is_empty() {
            parts.push(String::new());
        }
        let trailing_stars = parts
            .last()
            .is_some_and(|p| !p.is_empty() && p.chars().all(|c| c == '*'));
        if trailing_stars {
            parts.push(String::new());
        }
        let mut out: Vec<String> = Vec::new();
        let mut marks: HashMap<&'static str, usize> = HashMap::new();
        let mut runs: HashMap<usize, String> = HashMap::new();
        let mut i = 0usize;
        while i < parts.len() {
            if i.is_multiple_of(2) {
                out.push(parts[i].clone());
                i += 1;
                continue;
            }
            let run = parts[i].clone();
            let before = parts[i - 1].clone();
            let after = parts.get(i + 1).cloned().unwrap_or_default();
            let bc = char_vec(&before);
            // 转义标点占位符（\_→\x0b、\`→\x0c、\[→\x1c、\]→\x1d、\@→\x1e）语义上是
            // 字面标点，不是空白；`py_isspace` 会把 0x0b/0x0c/0x1c-1f 当空白，
            // 导致 `*\_Meets…*` 的星号判不紧贴（femapproach 判例）。
            let star_space = ws_not_placeholder;
            let prev_tight = !before.is_empty()
                && (!star_space(*bc.last().unwrap())
                    || (bc.len() > 1
                        && !star_space(bc[bc.len() - 2])
                        && (marks.contains_key("em") || marks.contains_key("strong"))));
            let next_tight = !after.is_empty() && !star_space(after.chars().next().unwrap());
            let mut nn = run.chars().count();
            let nxt_run = parts.get(i + 2).cloned().unwrap_or_default();
            if nn == 2
                && prev_tight
                && marks.contains_key("em")
                && !marks.contains_key("strong")
                && nxt_run.chars().count() == 1
            {
                self.close_mark(&mut out, &mut marks, &mut runs, "em");
                Self::open_mark(&mut out, &mut marks, &mut runs, "em");
                i += 1;
                continue;
            }
            let can_open_st = nn >= 2 && next_tight && !marks.contains_key("strong");
            let can_open_em = nn >= 1 && next_tight && !marks.contains_key("em");
            let full_open =
                (nn == 1 && can_open_em) || (nn == 2 && can_open_st) || (nn == 3 && can_open_st && can_open_em);
            if full_open {
                if nn == 3 {
                    let slot = {
                        Self::open_mark(&mut out, &mut marks, &mut runs, "strong");
                        marks["strong"]
                    };
                    marks.insert("em", slot);
                    runs.insert(slot, "***".to_string());
                } else {
                    Self::open_mark(&mut out, &mut marks, &mut runs, if nn == 2 { "strong" } else { "em" });
                }
                i += 1;
                continue;
            }
            while nn > 0 && prev_tight {
                let inner: Option<&'static str> = if marks.contains_key("em") && marks.contains_key("strong") {
                    if marks["em"] == marks["strong"] {
                        Some(if nn >= 2 { "strong" } else { "em" })
                    } else if marks["em"] > marks["strong"] {
                        Some("em")
                    } else {
                        Some("strong")
                    }
                } else if marks.contains_key("em") {
                    Some("em")
                } else if marks.contains_key("strong") {
                    Some("strong")
                } else {
                    None
                };
                let Some(inner) = inner else { break };
                if inner == "strong" {
                    if nn < 2 {
                        if marks.contains_key("em") {
                            self.close_mark(&mut out, &mut marks, &mut runs, "em");
                            nn -= 1;
                            continue;
                        }
                        break;
                    }
                    self.close_mark(&mut out, &mut marks, &mut runs, "strong");
                    nn -= 2;
                } else {
                    self.close_mark(&mut out, &mut marks, &mut runs, "em");
                    nn -= 1;
                }
            }
            if nn >= 2 && next_tight && !marks.contains_key("strong") {
                Self::open_mark(&mut out, &mut marks, &mut runs, "strong");
                nn -= 2;
            } else if nn >= 1 && next_tight && !marks.contains_key("em") {
                Self::open_mark(&mut out, &mut marks, &mut runs, "em");
                nn -= 1;
            }
            if nn > 0 {
                out.push("*".repeat(nn));
            }
            i += 1;
        }
        for (slot, run) in runs {
            if slot < out.len() && out[slot].is_empty() {
                out[slot] = run;
            }
        }
        out.concat()
    }

    pub(crate) fn td(&mut self, cell: &str) -> String {
        format!("<td>{}</td>", self.inline_md_to_html(cell.trim()))
    }

    pub(crate) fn render_bq(&mut self, q: &[String], depth: usize) -> String {
        let mut bare_bq = 0i64;
        if let Some(bq) = self.bq.as_ref() {
            let i = self.bq_idx;
            if i < bq.len() {
                bare_bq = bq[i];
                self.bq_idx = i + 1;
            }
        }
        let lead_br = !q.is_empty() && q[0].trim().is_empty();
        let trail_br = !q.is_empty() && q[q.len() - 1].trim().is_empty();
        let mut blocks: Vec<Vec<String>> = Vec::new();
        let mut cur: Vec<String> = Vec::new();
        for line in q {
            if !line.trim().is_empty() {
                cur.push(line.clone());
            } else if !cur.is_empty() {
                blocks.push(std::mem::take(&mut cur));
            }
        }
        if !cur.is_empty() {
            blocks.push(cur);
        }
        let mut paras: Vec<(bool, Vec<String>)> = Vec::new();
        for block in blocks {
            let mut runs: Vec<(bool, Vec<String>)> = Vec::new();
            let mut rc: Vec<String> = Vec::new();
            let mut isnest: Option<bool> = None;
            for ln in block {
                let nst = NEST_RE.is_match(ln.trim_start());
                if isnest.is_none() || Some(nst) == isnest {
                    rc.push(ln);
                    isnest = Some(nst);
                } else {
                    runs.push((isnest.unwrap(), std::mem::take(&mut rc)));
                    rc.push(ln);
                    isnest = Some(nst);
                }
            }
            if !rc.is_empty() {
                runs.push((isnest.unwrap(), rc));
            }
            for (nst, run) in runs {
                if nst && depth < 4 {
                    let sub: Vec<String> = run
                        .iter()
                        .map(|ln| {
                            if NEST_RE.is_match(ln.trim_start()) {
                                NEST_RE.replacen(ln, 1, "").to_string()
                            } else {
                                ln.clone()
                            }
                        })
                        .collect();
                    paras.push((true, sub));
                } else {
                    paras.push((false, run));
                }
            }
        }
        if paras.is_empty() {
            return String::new();
        }
        if paras.len() == 1 && !paras[0].0 && paras[0].1[0].trim().starts_with('|') {
            let rows = pipe_rows(&paras[0].1.join("\n"));
            let mut trs = String::new();
            for r in &rows {
                let cells: Vec<String> = r.iter().map(|c| self.td(c)).collect();
                trs.push_str(&format!("<tr>{}</tr>", cells.concat()));
            }
            return format!("<blockquote><table>{trs}</table></blockquote>");
        }
        let mut inner = String::new();
        for (nested, p) in paras {
            if nested {
                inner.push_str(&self.render_bq(&p, depth + 1));
                continue;
            }
            if p.first().is_some_and(|x| x.trim().starts_with('|')) {
                let rows = pipe_rows(&p.join("\n"));
                let mut trs = String::new();
                for r in &rows {
                    let cells: Vec<String> = r.iter().map(|c| self.td(c)).collect();
                    trs.push_str(&format!("<tr>{}</tr>", cells.concat()));
                }
                inner.push_str(&format!("<table>{trs}</table>"));
            } else if !p.is_empty()
                && p.iter()
                    .filter(|x| !x.trim().is_empty())
                    .all(|x| OL_ITEM_RE.is_match(x.trim()))
            {
                let items: Vec<regex::Captures> = p
                    .iter()
                    .filter(|x| !x.trim().is_empty())
                    .filter_map(|x| OL_ITEM_RE.captures(x.trim()))
                    .collect();
                let first_num: i64 = items[0].get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
                if first_num == 1 {
                    let mut lis = String::new();
                    for m in &items {
                        let t = m.get(2).map(|x| x.as_str()).unwrap_or("");
                        lis.push_str(&format!("<li>{}</li>", self.inline_md_to_html(t)));
                    }
                    inner.push_str(&format!("<ol>{lis}</ol>"));
                } else {
                    let joined: Vec<String> = p.iter().map(|x| self.inline_md_to_html(x)).collect();
                    inner.push_str(&format!("<p>{}</p>", joined.join("<br>")));
                }
            } else if !p.is_empty()
                && p.iter()
                    .filter(|x| !x.trim().is_empty())
                    .all(|x| UL_ITEM_RE.is_match(x.trim()))
            {
                let mut lis = String::new();
                for x in p.iter().filter(|x| !x.trim().is_empty()) {
                    let t = UL_ITEM_RE
                        .captures(x.trim())
                        .and_then(|m| m.get(1).map(|g| g.as_str().to_string()))
                        .unwrap_or_default();
                    lis.push_str(&format!("<li>{}</li>", self.inline_md_to_html(&t)));
                }
                inner.push_str(&format!("<ul>{lis}</ul>"));
            } else if bare_bq != 0 {
                let parts: Vec<String> = p.iter().map(|x| self.inline_md_to_html(x)).collect();
                inner.push_str(&parts.join("<br />"));
            } else {
                let parts: Vec<String> = p.iter().map(|x| self.inline_md_to_html(x)).collect();
                inner.push_str(&format!("<p>{}</p>", parts.join("<br>")));
            }
        }
        if lead_br {
            if inner.starts_with("<p>") {
                inner = format!("<p><br />{}", &inner[3..]);
            } else if !(inner.starts_with("<ul") || inner.starts_with("<ol") || inner.starts_with("<table")) {
                // 前导空行紧贴容器时不得插裸 `<br />`：C 会把 `<br />` 与容器边界
                // 各自发一个 `>`，造成 4 连空行（qualia-inverted 判例）。
                inner = format!("<br />{inner}");
            }
        }
        if trail_br {
            if inner.ends_with("</p>") {
                inner = format!("{}<br /></p>", &inner[..inner.len() - 4]);
            } else {
                inner.push_str("<br />");
            }
        }
        format!("<blockquote>{inner}</blockquote>")
    }

    /// md 行内 → 行内 HTML（`inline_to_md` 的右逆；`_inline_md_to_html` 同式）。
    pub(crate) fn inline_md_to_html(&mut self, text: &str) -> String {
        // 嵌套表原样透传：按深度配平取顶层区间占位
        let mut tbl_store: Vec<String> = Vec::new();
        let spans = table_spans(text);
        tbl_store.extend(spans.iter().map(|(st, en)| text[*st..*en].to_string()));
        let mut s = text.to_string();
        for (k, (st, en)) in spans.iter().enumerate().rev() {
            s = format!("{}\x07T{k}\x07{}", &s[..*st], &s[*en..]);
        }
        let mut img_store: Vec<String> = Vec::new();
        let mut raw_store: Vec<String> = Vec::new();
        // 表格单元管道转义先行占位（H0 全库无 &#124; 字面）
        s = s.replace("&#124;", "\x1b");
        // 数学体里的已展开宏先收拢回宏名（必须在实体化之前）。只对带账（`macro_uses`
        // 非空）的装配生效：B3.1 判官无账，md 已是展开态，收拢只会在宏名后紧跟字母时
        // 产出不可展开的粘连名（`\bKa`／`\nearh`），令 C 重放不回原 md。
        if !self.macro_uses.is_empty()
            && let Some(table) = crate::yuanwen::macros::active()
        {
            let mut midx = self.macro_use_idx;
            s = collapse_math_spans(&s, &table, &self.macro_uses, &mut midx);
            self.macro_use_idx = midx;
        }
        // 行内原始 HTML／自动链接先占位透传；文本实体**不预先解码**，按源文本
        // 统一实体化（`&#58;` → `&amp;#58;`、`&dash;` → `&amp;dash;`），C 单趟
        // unescape 后精确还原 md 源形态（`plain_text_fallback` 的 `&#58;` 防自动
        // 链接即靠此往返；解码成字面 `:`／`‐` 会改写 md 且令 H0' 多出字面字符）。
        s = stash_raw_html(&s, &mut raw_store);
        s = s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        s = stash_imgs(&s, &mut img_store);
        // 引注标记剥除——link_citations 确定性重生成
        s = strip_cite_markers(&s);
        // 注释引用 → 站点原始形
        s = {
            let chars = char_vec(&s);
            let n = chars.len();
            let mut out = String::new();
            let mut i = 0usize;
            while i < n {
                let is_note = i + 7 <= n
                    && chars[i] == '['
                    && chars[i + 1] == '^'
                    && chars[i + 2..i + 7] == ['n', 'o', 't', 'e', '-'];
                if is_note {
                    let mut j = i + 7;
                    while j < n && chars[j] != ']' && !py_isspace(chars[j]) {
                        j += 1;
                    }
                    if j < n && chars[j] == ']' && j > i + 7 {
                        let key = chars_to_string(&chars[i + 7..j]);
                        let pre = chars_to_string(&chars[i.saturating_sub(3)..i]);
                        let post = chars_to_string(&chars[j + 1..(j + 3).min(n)]);
                        let is_bare = pre.ends_with("^{[") && post.starts_with("]}");
                        out.push_str(&self.note_ref(&key, is_bare));
                        i = j + 1;
                        continue;
                    }
                }
                out.push(chars[i]);
                i += 1;
            }
            out
        };
        // 链接文字内的 `\[`/`\]` 是 ADR-0122 的方括号转义，不是 `\[…\]` 数学；
        // 先按标签就地占位，避免被 scan_stash_math 误判为显示公式。
        s = stash_label_brackets(&s);
        // 数学先占位——TeX 内的 _{x}/^{x} 不得被 sub/sup 规则改写
        let mut math_store: Vec<String> = Vec::new();
        s = scan_stash_math(&s, &mut math_store);
        // 反斜杠转义的字面尖括号（`\<`／`\>`，ADR-0121 表示层）：奇数个反斜杠时
        // 末个反斜杠是转义符，应消失；偶数时每两个是字面反斜杠。此处已在 `&<>`
        // 实体化之后、反斜杠占位之前，只看 `&lt;`／`&gt;` 前的连续反斜杠。
        s = collapse_escaped_angles(&s);
        // 正文层字面星/美元/反斜杠占位（数学占位之后）
        s = s.replace("\\\\", "\x12");
        s = s.replace("\\*", "\x01");
        s = replace_unescaped_dollar(&s);
        s = s.replace("\\#", "\x13");
        s = s.replace("\\.", "\x18");
        s = s.replace("\\+", "\x19");
        s = s.replace("\\-", "\x1a");
        // 归一器转义的字面下划线 / 反引号（ADR-0121：MD049、MD038）先占位，
        // 免得被 sub/sup 与代码跨度规则误读；星号解析后还原为字面字符。
        s = s.replace("\\_", "\x0b");
        s = s.replace("\\`", "\x0c");
        // 数学已占位：余下的 `\[`／`\]` 是字面方括号转义，`\@` 是防邮箱转义。
        s = s.replace("\\[", "\x1c");
        s = s.replace("\\]", "\x1d");
        s = s.replace("\\@", "\x1e");
        // 原生上/下标 Unicode 字形 → <sup>/<sub>
        s = self.unsubsup(&s, &SUP_REV, "sup");
        s = self.unsubsup(&s, &SUB_REV, "sub");
        // 链接（分类还原；页内锚/index.html 链接 C 本就丢弃 → 纯文本）
        s = LINK_SUB_RE
            .replace_all(&s, |c: &regex::Captures| self.link_replacement(c))
            .to_string();
        // sub/sup 记号 → 标签
        s = replace_supsub(&s, '_', "sub", crate::yuanwen::inline::sub_map());
        s = replace_supsub(&s, '^', "sup", crate::yuanwen::inline::sup_map());
        // 强调／粗体
        s = self.star_parse(&s);
        // 实体策略（按件位）
        if let Some(policy) = self.em_policy() {
            s = encode_outside_math(&s, Some(policy));
        }
        // 数学占位还原（$x$ → \(x\)；$$x$$ → \[x\]）；宏收拢已在实体化前的
        // `collapse_math_spans` 完成（按账收拢，不能在此再无条件 collapse）。
        for (idx, val) in math_store.iter().enumerate() {
            let val = val.clone();
            let rep = if let Some(body) = val.strip_prefix("$$") {
                let body = &body[..body.len().saturating_sub(2)];
                let naked = self
                    .math_forms
                    .as_ref()
                    .and_then(|f| f.get(self.math_idx))
                    .is_some_and(|x| x == "naked");
                self.math_idx += 1;
                if naked {
                    body.to_string()
                } else {
                    format!("\\[{body}\\]")
                }
            } else {
                let body = self.math_dollar_fix(&val[1..val.len() - 1]);
                // C 的 `restore_math_value` 对不带边界空白的单希腊命令（`\(\phi\)`）
                // 输出 `*φ*` 而非 `$…$`；md 源用 `$…$` 形态，故 R 逆向时给该形态补边界
                // 空白（`\( \phi \)`），C 重放后仍得 `$\phi$`（A2.3e 行内裁白后新出口）。
                let greek_cmd = body
                    .strip_prefix('\\')
                    .filter(|name| !name.is_empty() && name.chars().all(|c| c.is_ascii_alphabetic()))
                    .and_then(Self::greek_cp)
                    .is_some();
                if greek_cmd {
                    format!(r"\( {} \)", body)
                } else {
                    format!(r"\({}\)", body)
                }
            };
            s = s.replace(&format!("\x02{idx}\x02"), &rep);
        }
        s = s.replace('\x01', "*");
        s = s.replace('\x05', "$");
        s = s.replace('\x12', "\\");
        s = s.replace('\x13', "#");
        s = s.replace('\x18', ".");
        s = s.replace('\x19', "+");
        s = s.replace('\x1a', "-");
        s = s.replace('\x0b', "_");
        s = s.replace('\x0c', "`");
        s = s.replace('\x1c', "[");
        s = s.replace('\x1d', "]");
        s = s.replace('\x1e', "@");
        for (idx, tag) in tbl_store.iter().enumerate() {
            let table = crate::yuanwen::macros::active();
            let mut midx = self.macro_use_idx;
            let restored = table_restore(tag, table.as_deref(), &self.macro_uses, &mut midx);
            self.macro_use_idx = midx;
            s = s.replace(&format!("\x07T{idx}\x07"), &restored);
        }
        for (idx, tag) in img_store.iter().enumerate() {
            s = s.replace(&format!("\x03{idx}\x03"), tag);
        }
        for (idx, raw) in raw_store.iter().enumerate() {
            s = s.replace(&format!("\x1f{idx}\x1f"), raw);
        }
        s = s.replace('\x1b', "|");
        // 斜体希腊哨兵兜底
        let names = self.ital_names.clone();
        let ital = self.ital.clone();
        s = ITAL_SENT_RE
            .replace_all(&s, |c: &regex::Captures| {
                let k: usize = c[1].parse().unwrap_or(usize::MAX);
                if k < names.len() {
                    let (glyph, name) = &names[k];
                    if name == "em" {
                        format!("<{ital}>{glyph}</{ital}>")
                    } else {
                        format!("{}\\{name}{}", "\\(", "\\)")
                    }
                } else {
                    c[0].to_string()
                }
            })
            .to_string();
        s
    }
}
