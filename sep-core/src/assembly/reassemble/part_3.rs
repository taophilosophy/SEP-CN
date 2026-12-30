//! `assembly/reassemble.rs` 子模块 part_3（ADR-0147 拆分；行为不变）。
use super::*;

// ------------------------------------------------------------ R 状态 ----

/// Python 版模块级全局态的等价物：一次 `reassemble_article` 的生命周期。
pub(crate) struct Reassembler {
    pub(crate) em: Option<HashMap<char, String>>,
    pub(crate) greek: Option<HashMap<char, Vec<String>>>,
    pub(crate) greek_idx: HashMap<char, usize>,
    pub(crate) links: Vec<LinkRec>,
    pub(crate) links_used: Vec<bool>,
    pub(crate) link_idx: usize,
    pub(crate) ital: String,
    pub(crate) greek_form: Option<String>,
    pub(crate) math_forms: Option<Vec<String>>,
    pub(crate) math_dollars: Vec<(String, String)>,
    pub(crate) math_idx: usize,
    pub(crate) ital_names: Vec<(char, String)>,
    pub(crate) sup_pos: Option<HashMap<char, Vec<String>>>,
    pub(crate) sup_idx: HashMap<(String, char), usize>,
    pub(crate) bq: Option<Vec<i64>>,
    pub(crate) bq_idx: usize,
    pub(crate) pubinfo_done: bool,
    pub(crate) photo_pre: bool,
    pub(crate) caption_line: String,
    pub(crate) note_forms: Option<Vec<(String, Option<String>)>>,
    pub(crate) note_idx: usize,
    pub(crate) note_seen: HashMap<String, usize>,
    pub(crate) macro_uses: Vec<String>,
    pub(crate) macro_use_idx: usize,
}

impl Default for Reassembler {
    fn default() -> Self {
        Self::new()
    }
}

impl Reassembler {
    pub fn new() -> Self {
        Self {
            em: None,
            greek: None,
            greek_idx: HashMap::new(),
            links: Vec::new(),
            links_used: Vec::new(),
            link_idx: 0,
            ital: "em".to_string(),
            greek_form: None,
            math_forms: None,
            math_dollars: Vec::new(),
            math_idx: 0,
            ital_names: Vec::new(),
            sup_pos: None,
            sup_idx: HashMap::new(),
            bq: None,
            bq_idx: 0,
            pubinfo_done: false,
            photo_pre: false,
            caption_line: String::new(),
            note_forms: None,
            note_idx: 0,
            note_seen: HashMap::new(),
            macro_uses: Vec::new(),
            macro_use_idx: 0,
        }
    }

    /// 未消费的内部链接账条目（`link_misses`）。
    pub fn link_misses(&self) -> Vec<(String, String)> {
        self.links
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.links_used.get(*i).copied().unwrap_or(false))
            .map(|(_, lk)| (lk.text.clone(), lk.href.clone()))
            .collect()
    }

    pub(crate) fn em_policy(&self) -> Option<&HashMap<char, String>> {
        self.em.as_ref().filter(|m| !m.is_empty())
    }

    pub(crate) fn restore_links(&mut self, line: &str) -> String {
        if self.links.is_empty() {
            return line.to_string();
        }
        if HEAD_LINE_RE.is_match(line) {
            return line.to_string();
        }
        let (flat, pos) = stripped_map(line);
        let chars = char_vec(line);
        let mut mdtxt: Vec<(usize, usize)> = Vec::new();
        for c in MD_TEXT_LINK_RE.captures_iter(line) {
            if let Some(g) = c.get(1) {
                mdtxt.push((byte_to_char(line, g.start()), byte_to_char(line, g.end())));
            }
        }
        let is_caption = CAPTION_LINE_RE.is_match(line);
        let mspans = math_spans(line);
        // 自动链接／裸 URL 文本不是链接补插位（URL 内的词如 libertarianism 会误命中）。
        let mut url_spans: Vec<(usize, usize)> = Vec::new();
        for m in RAW_SPAN_RE.find_iter(line) {
            let inner = m.as_str().strip_prefix('<').and_then(|x| x.strip_suffix('>'));
            if let Some(inner) = inner
                && (AUTOLINK_URI_RE.is_match(inner)
                    || AUTOLINK_WWW_RE.is_match(inner)
                    || AUTOLINK_EMAIL_RE.is_match(inner))
            {
                url_spans.push((byte_to_char(line, m.start()), byte_to_char(line, m.end())));
            }
        }
        let mk_end = MK_RE.find(line).map(|m| byte_to_char(line, m.end())).unwrap_or(0);
        let mut picks: Vec<(usize, usize, usize, LinkRec)> = Vec::new();
        let mut ceiling = 0usize;
        let mut j = self.link_idx;
        while j < self.links.len() {
            let lk = self.links[j].clone();
            let t = char_vec(&lk.text);
            if t.is_empty() {
                j += 1;
                continue;
            }
            let mut cands = occ_positions(&flat, &t);
            if cands.is_empty() && t.len() >= 2 && t[0].is_ascii_alphabetic() {
                let lead0 = &lk.lead;
                let lw = lead0.split(' ').next_back().unwrap_or("");
                if !lw.is_empty() && lw.chars().all(|c| c.is_ascii_alphabetic()) && !lw.is_empty() {
                    let lwchars = char_vec(lw);
                    let mut p = 0usize;
                    while p + t.len() <= flat.len() {
                        if flat[p..p + t.len()] != t[..] {
                            p += 1;
                            continue;
                        }
                        let q = p as isize - lwchars.len() as isize;
                        if q < 0 {
                            p += 1;
                            continue;
                        }
                        let q = q as usize;
                        let seg: String = flat[q..p].iter().collect::<String>().to_lowercase();
                        if seg != *lw {
                            p += 1;
                            continue;
                        }
                        if q > 0 && flat[q - 1].is_alphanumeric() {
                            p += 1;
                            continue;
                        }
                        let r = p + t.len();
                        if r < flat.len() && flat[r].is_alphanumeric() {
                            p += 1;
                            continue;
                        }
                        cands.push(p);
                        p += 1;
                    }
                }
            }
            let short = t.len() <= 3;
            let mut lwords: Vec<String> = Vec::new();
            if !lk.lead.is_empty() {
                let words: Vec<&str> = lk.lead.split(' ').collect();
                let selected: Vec<&str> = if short {
                    words
                } else {
                    words[words.len() - 1..].to_vec()
                };
                lwords = selected
                    .iter()
                    .filter(|w| w.chars().any(|c| c.is_ascii_alphabetic()))
                    .map(|s| s.to_string())
                    .collect();
            }
            if !lwords.is_empty() {
                let mut pref: Vec<usize> = Vec::new();
                for &c in &cands {
                    let ctx = lead_ctx(&flat, c);
                    let cw: Vec<&str> = if ctx.is_empty() {
                        Vec::new()
                    } else {
                        ctx.split(' ').collect()
                    };
                    if cw.is_empty() {
                        pref.push(c);
                        continue;
                    }
                    let nw = cw.len().min(lwords.len());
                    if cw[cw.len() - nw..] == lwords[lwords.len() - nw..] {
                        pref.push(c);
                    }
                }
                if !pref.is_empty() {
                    cands = pref;
                } else if short {
                    break;
                }
            }
            let mut found: Option<(usize, usize, usize, LinkRec, usize)> = None;
            let mut md_consumed = false;
            for cand in cands {
                if cand < ceiling {
                    continue;
                }
                if is_caption && cand == 0 && flat.get(t.len()).copied() == Some(':') {
                    continue;
                }
                let mut a0 = pos[cand];
                if mspans.iter().any(|&(s0, e0)| s0 <= a0 && a0 < e0) {
                    continue;
                }
                if a0 < mk_end {
                    continue;
                }
                let mut b0 = pos[cand + t.len() - 1] + 1;
                if url_spans.iter().any(|&(s0, e0)| s0 < b0 && a0 < e0) {
                    continue;
                }
                if mdtxt.iter().any(|&(s0, e0)| s0 < b0 && a0 < e0) {
                    // md 里已是链接（C 已转换）→ 本条账目已消费，游标前移。
                    md_consumed = true;
                    continue;
                }
                let mut ok = true;
                for _ in 0..4 {
                    let mut stars = 0usize;
                    for x in a0..b0 {
                        if chars[x] == '*' && (x == 0 || chars[x - 1] != '\\') {
                            stars += 1;
                        }
                    }
                    if stars.is_multiple_of(2) {
                        break;
                    }
                    if a0 > 0 && chars[a0 - 1] == '*' && (a0 < 2 || chars[a0 - 2] != '\\') {
                        a0 -= 1;
                    } else if b0 < chars.len() && chars[b0] == '*' && chars[b0 - 1] != '\\' {
                        b0 += 1;
                    } else {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    continue;
                }
                found = Some((a0, b0, j, lk.clone(), cand));
                break;
            }
            let Some((a0, b0, j0, lk0, st)) = found else {
                if md_consumed {
                    if j < self.links_used.len() {
                        self.links_used[j] = true;
                    }
                    j += 1;
                    continue;
                }
                break;
            };
            picks.push((a0, b0, j0, lk0));
            ceiling = st + t.len();
            j += 1;
        }
        self.link_idx = j;
        picks.sort_by_key(|a| std::cmp::Reverse(a.0));
        let mut line_chars = chars;
        for (a, b, idx, lk) in picks {
            let seg: String = line_chars[a..b]
                .iter()
                .map(|&c| match c {
                    '[' => '\x06',
                    ']' => '\x07',
                    other => other,
                })
                .collect();
            let repl = format!("[{seg}]({})", lk.href);
            let mut next: Vec<char> = Vec::with_capacity(line_chars.len() + repl.chars().count());
            next.extend_from_slice(&line_chars[..a]);
            next.extend(repl.chars());
            next.extend_from_slice(&line_chars[b..]);
            line_chars = next;
            if idx < self.links_used.len() {
                self.links_used[idx] = true;
            }
        }
        chars_to_string(&line_chars)
    }

    /// 连续同族上/下标字形段 → 单个 `<sup>`/`<sub>`（`_unsubsup` 同式）。
    pub(crate) fn unsubsup(&mut self, s: &str, rev: &HashMap<char, char>, tag: &str) -> String {
        if rev.is_empty() {
            return s.to_string();
        }
        let keep: HashSet<char> = self
            .em
            .as_ref()
            .map(|m| m.keys().copied().collect())
            .unwrap_or_default();
        let dual = self.sup_pos.as_ref();
        let mut rev2: HashMap<char, char> = HashMap::new();
        for (&c, &src) in rev {
            if !keep.contains(&c) || dual.is_some_and(|d| d.contains_key(&c)) {
                rev2.insert(c, src);
            }
        }
        if rev2.is_empty() {
            return s.to_string();
        }
        let chars = char_vec(s);
        let n = chars.len();
        let mut out = String::new();
        let mut i = 0usize;
        while i < n {
            if !rev2.contains_key(&chars[i]) {
                out.push(chars[i]);
                i += 1;
                continue;
            }
            let st = i;
            while i < n && rev2.contains_key(&chars[i]) {
                i += 1;
            }
            let mut outs = String::new();
            let mut buf = String::new();
            let flush = |buf: &mut String, outs: &mut String| {
                if !buf.is_empty() {
                    outs.push_str(&format!("<{tag}>{buf}</{tag}>"));
                    buf.clear();
                }
            };
            for &c in &chars[st..i] {
                if let Some(d) = dual.and_then(|d| d.get(&c)) {
                    let key = (tag.to_string(), c);
                    let k = *self.sup_idx.get(&key).unwrap_or(&0);
                    self.sup_idx.insert(key, k + 1);
                    if k < d.len() && d[k] == "ent" {
                        flush(&mut buf, &mut outs);
                        outs.push(c);
                        continue;
                    }
                    buf.push(*rev.get(&c).unwrap());
                    continue;
                }
                if keep.contains(&c) {
                    flush(&mut buf, &mut outs);
                    outs.push(c);
                    continue;
                }
                buf.push(*rev.get(&c).unwrap());
            }
            flush(&mut buf, &mut outs);
            out.push_str(&outs);
        }
        out
    }

    pub(crate) fn pre_html(&self, lines: &[String]) -> String {
        let mut parts = String::new();
        for ln in lines {
            if ln.is_empty() {
                parts.push('\n');
            } else {
                let t = ln.replace('<', "&lt;").replace('>', "&gt;");
                parts.push_str(&encode_outside_math(&t, self.em_policy()));
                parts.push_str("&#10;");
            }
        }
        format!("<pre>\n{parts}</pre>")
    }

    pub(crate) fn greek_cp(tok: &str) -> Option<char> {
        if let Some(&cp) = GREEK_UNI_MAP.get(tok) {
            return Some(cp);
        }
        let mut it = tok.chars();
        if let (Some(c), None) = (it.next(), it.next())
            && GREEK_REV.contains_key(&c)
        {
            return Some(c);
        }
        None
    }

    pub(crate) fn greek_next(&mut self, cp: char) -> Option<String> {
        if let Some(seq) = self.greek.as_ref().and_then(|g| g.get(&cp))
            && !seq.is_empty()
        {
            let i = *self.greek_idx.get(&cp).unwrap_or(&0);
            if i < seq.len() {
                self.greek_idx.insert(cp, i + 1);
                return Some(seq[i].clone());
            }
        }
        GREEK_REV.get(&cp).map(|s| s.to_string())
    }

    /// 孤立希腊斜体回写宏；其余包斜体（`_em` 同式）。
    pub(crate) fn em_render(&mut self, inner: &str) -> String {
        if let Some(m0) = ITAL_SENT_RE.captures(inner)
            && m0.get(0).is_some_and(|m| m.start() == 0 && m.end() == inner.len())
            && let Some(g) = m0.get(1)
            && let Ok(k) = g.as_str().parse::<usize>()
            && k < self.ital_names.len()
        {
            let (glyph, name) = self.ital_names[k].clone();
            if name == "em" {
                return format!("<{}>{}</{}>", self.ital, glyph, self.ital);
            }
            return format!("{}\\{name}{}", "\\(", "\\)");
        }
        if fullmatch(&GREEK_WORD_RE, inner)
            && inner.chars().count() == 1
            && !GREEK_C_DEFER.contains(&inner)
            && let Some(ch) = inner.chars().next()
            && GREEK_REV.contains_key(&ch)
        {
            if self.greek_form.as_deref() == Some("em") {
                return format!("<{}>{}</{}>", self.ital, inner, self.ital);
            }
            let name = self.greek_next(ch);
            return format!("{}\\{}{}", "\\(", name.unwrap_or_else(|| "None".to_string()), "\\)");
        }
        format!("<{}>{}</{}>", self.ital, inner, self.ital)
    }
}
