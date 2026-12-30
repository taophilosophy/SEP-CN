//! `assembly/article_ledger_extract.rs` 子模块 part_2（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn extract_bq(art_inner: &str) -> Option<Vec<Value>> {
    let mut s = cut_doc_regions(art_inner);
    s = blank_comments(&s);
    let mut out: Vec<Value> = Vec::new();
    let mut any = false;
    for m in BQ_OPEN_RE.find_iter(&s) {
        let after: String = s[m.end()..].chars().take(60).collect();
        let after = after.trim_start();
        if after.starts_with("<p") || after.starts_with("<table") {
            out.push(json!(0));
        } else {
            out.push(json!(1));
            any = true;
        }
    }
    if any { Some(out) } else { None }
}

pub(crate) fn extract_photo_pre_h1(art_inner: &str) -> Option<Value> {
    let s = blank_comments(art_inner);
    let m = H1_OPEN_RE.find(&s)?;
    if s[..m.start()].contains("<img") {
        Some(json!(1))
    } else {
        None
    }
}

pub(crate) fn extract_italics(art_inner: &str) -> Option<&'static str> {
    let n_i = I_TAG_RE.find_iter(art_inner).count();
    let n_em = EM_TAG_RE.find_iter(art_inner).count();
    if n_i > 0 && n_em == 0 { Some("i") } else { None }
}

pub(crate) fn extract_greek_form(art_inner: &str) -> Option<&'static str> {
    let n_ent = GREEK_ENT_TAG_RE.find_iter(art_inner).count();
    let n_uni = GREEK_UNI_TAG_RE.find_iter(art_inner).count();
    let n_macro = GREEK_MACRO_RE.find_iter(art_inner).count();
    if (n_ent > 0 || n_uni > 0) && n_macro == 0 {
        Some("em")
    } else {
        None
    }
}

pub(crate) fn extract_note_forms(art_inner: &str) -> Vec<Value> {
    let chars: Vec<char> = art_inner.chars().collect();
    let ci = CharIndex::new(art_inner);
    let mut out = Vec::new();
    for m in NOTE_A_RE.captures_iter(art_inner) {
        let frag = m.get(1).map_or("", |x| x.as_str());
        let inner = m.get(2).map_or("", |x| x.as_str());
        let key = frag.strip_prefix("note-").unwrap_or(frag);
        let ms = m.get(0).map_or(0, |x| x.start());
        let me = m.get(0).map_or(0, |x| x.end());
        let cs = ci.char_pos(ms);
        let ce = ci.char_pos(me);
        let pre: String = chars[cs.saturating_sub(40)..cs].iter().collect();
        let post: String = chars[ce..(ce + 24).min(chars.len())].iter().collect();
        let sup_m = SUP_PRE_RE.captures(&pre);
        let close_m = SUP_POST_RE.captures(&post);
        if let (Some(sm), Some(cm)) = (sup_m, close_m) {
            let sm_lb = sm.get(1).is_some();
            let cm_rb = cm.get(1).is_some();
            if sm_lb && cm_rb && inner.trim() == key {
                out.push(json!({"n": key, "form": Value::Null}));
            } else {
                let sm_start = sm.get(0).map_or(0, |x| x.start());
                let cm_end = cm.get(0).map_or(0, |x| x.end());
                let f0 = cs.saturating_sub(40) + pre[..sm_start].chars().count();
                let f1 = (ce + post[..cm_end].chars().count()).min(chars.len());
                let form: String = chars[f0..f1].iter().collect();
                out.push(json!({"n": key, "form": form}));
            }
        } else {
            // 散文型注释链（锚文含字母：`note 6`／`footnote 14`／`fn. 7`）：
            // C 的 fix_crossrefs 已把它归一为 `[^note-N]` 脚注引用，R 需按账还原
            // 原始锚片段（旧版跳过此形态，导致 R 回退成 `<sup>[N]</sup>`）。
            out.push(json!({"n": key, "form": m.get(0).map_or("", |x| x.as_str())}));
        }
    }
    out
}

pub(crate) fn extract_sup_pos(art_inner: &str) -> Map<String, Value> {
    let sup = crate::yuanwen::inline::sup_map();
    let sub = crate::yuanwen::inline::sub_map();
    let mut seq: Vec<(usize, char, &'static str)> = Vec::new();
    for m in SUP_ENT_RE.captures_iter(art_inner) {
        let (base, is_sup) = match (m.get(1), m.get(2)) {
            (Some(g), _) => (g.as_str(), true),
            (_, Some(g)) => (g.as_str(), false),
            _ => continue,
        };
        let mut cs = base.chars();
        let (Some(ch), None) = (cs.next(), cs.next()) else {
            continue;
        };
        let mapped = if is_sup { sup.get(&ch) } else { sub.get(&ch) };
        if let Some(cp) = mapped {
            seq.push((m.get(0).map_or(0, |x| x.start()), *cp, "ent"));
        }
    }
    for m in SUP_TAG_RE.captures_iter(art_inner) {
        let (base, is_sup) = match (m.get(1), m.get(2)) {
            (Some(g), _) => (g.as_str().trim(), true),
            (_, Some(g)) => (g.as_str().trim(), false),
            _ => continue,
        };
        let mut cs = base.chars();
        let (Some(ch), None) = (cs.next(), cs.next()) else {
            continue;
        };
        let mapped = if is_sup { sup.get(&ch) } else { sub.get(&ch) };
        if let Some(cp) = mapped {
            seq.push((m.get(0).map_or(0, |x| x.start()), *cp, "tag"));
        }
    }
    seq.sort_by_key(|x| x.0);
    let mut order: Vec<char> = Vec::new();
    let mut forms: HashMap<char, Vec<&'static str>> = HashMap::new();
    for (_, cp, form) in seq {
        if !forms.contains_key(&cp) {
            order.push(cp);
        }
        forms.entry(cp).or_default().push(form);
    }
    let mut out = Map::new();
    for cp in order {
        let f = &forms[&cp];
        if f.contains(&"ent") && f.contains(&"tag") {
            out.insert(cp.to_string(), json!(f));
        }
    }
    out
}

pub(crate) fn extract_acad_icons(art_inner: &str) -> Option<Vec<Value>> {
    let scope = ACAD_SCOPE_RE
        .captures(art_inner)
        .and_then(|c| c.get(1).map(|m| m.as_str()));
    let src = scope.unwrap_or(art_inner);
    let table = ACAD_TABLE_RE.captures(src)?;
    let inner = table.get(1).map_or("", |x| x.as_str());
    let mut icons = Vec::new();
    for m in ACAD_ROW_RE.captures_iter(inner) {
        let cell = m.get(1).map_or("", |x| x.as_str());
        if let Some(im) = ACAD_ICON_RE.captures(cell) {
            icons.push(json!([
                im.get(1).map_or("", |x| x.as_str()),
                im.get(2).map_or("", |x| x.as_str())
            ]));
        } else {
            icons.push(json!(["", ""]));
        }
    }
    Some(icons)
}

pub(crate) fn extract_tables(art_inner: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for (st, en) in table_spans(art_inner) {
        let block = &art_inner[st..en];
        let Some(cap) = TABLE_OPEN_RE.captures(block) else {
            continue;
        };
        let open_tag = cap.get(1).map_or("", |x| x.as_str()).to_string();
        let after = &block[cap.get(0).map_or(0, |x| x.end())..];
        let (inner, _) = stash_nested(after);
        let inner = TABLE_CLOSE_TAIL_RE.replace(&inner, "").to_string();
        let thead = inner.contains("<thead>");
        let tbody = inner.contains("<tbody>");
        let mut rows: Vec<Value> = Vec::new();
        for r in TR_RE.captures_iter(&inner) {
            let rbody = r.get(1).map_or("", |x| x.as_str());
            let mut cells: Vec<Value> = Vec::new();
            for c in CELL_RE.captures_iter(rbody) {
                let kind_ch = c.get(1).map_or("d", |x| x.as_str());
                let attrs = c.get(2).map_or("", |x| x.as_str());
                let body = c.get(3).map_or("", |x| x.as_str());
                let span: u64 = COLSPAN_RE
                    .captures(attrs)
                    .and_then(|x| x.get(1))
                    .and_then(|m| m.as_str().parse().ok())
                    .unwrap_or(1);
                let cleaned = body.replace("&nbsp;", "").replace("&#160;", "").replace("&#xa0;", "");
                let kind = if cleaned.trim().is_empty() { "x" } else { kind_ch };
                cells.push(json!([kind, span]));
            }
            rows.push(json!(cells));
        }
        let mut th_rows = 0usize;
        if let Some(tm) = THEAD_RE.captures(&inner)
            && let Some(g) = tm.get(1)
        {
            th_rows = TR_OPEN_RE.find_iter(g.as_str()).count();
        }
        out.push(json!({
            "attrs": open_tag,
            "thead": thead,
            "tbody": tbody,
            "thead_rows": th_rows,
            "rows": rows,
        }));
    }
    out
}

pub(crate) fn greek_name_map() -> HashMap<&'static str, char> {
    crate::yuanwen::inline::greek_uni().iter().copied().collect()
}

pub(crate) fn greek_rev() -> HashMap<char, Vec<&'static str>> {
    let mut rev: HashMap<char, Vec<&'static str>> = HashMap::new();
    for (name, cp) in crate::yuanwen::inline::greek_uni() {
        rev.entry(*cp).or_default().push(*name);
    }
    rev
}

pub(crate) fn extract_greek(art_inner: &str) -> Map<String, Value> {
    let name2cp = greek_name_map();
    let rev = greek_rev();
    let mut order: Vec<char> = Vec::new();
    let mut seq: HashMap<char, Vec<String>> = HashMap::new();
    for m in GREEK_PAT.captures_iter(art_inner).flatten() {
        let (cp, nm) = if let Some(g1) = m.get(1) {
            let name = g1.as_str().to_string();
            let Some(&cp) = name2cp.get(name.as_str()) else {
                continue;
            };
            (cp, name)
        } else {
            let cp = if let Some(g3) = m.get(3) {
                match name2cp.get(g3.as_str()) {
                    Some(c) => *c,
                    None => continue,
                }
            } else if let Some(g4) = m.get(4) {
                match g4.as_str().chars().next() {
                    Some(ch) => ch,
                    None => continue,
                }
            } else {
                continue;
            };
            (cp, "em".to_string())
        };
        if !seq.contains_key(&cp) {
            order.push(cp);
        }
        seq.entry(cp).or_default().push(nm);
    }
    let mut out = Map::new();
    for cp in order {
        let names = &seq[&cp];
        let names_rev = rev.get(&cp).map(Vec::as_slice).unwrap_or(&[]);
        let canon = names_rev.first().copied();
        if names_rev.len() > 1 || canon != Some(names[0].as_str()) || names.iter().any(|n| n == "em") {
            out.insert(cp.to_string(), json!(names));
        }
    }
    out
}

pub(crate) fn mask_md(md: &str) -> String {
    let mut out: Vec<char> = md.chars().collect();
    let n = out.len();
    let blank = |out: &mut Vec<char>, a: usize, b: usize| {
        for c in out.iter_mut().take(b.min(n)).skip(a) {
            if *c != '\n' {
                *c = ' ';
            }
        }
    };
    let mut i = 0usize;
    while i < n {
        if i + 2 < n && out[i] == '`' && out[i + 1] == '`' && out[i + 2] == '`' {
            let mut j = n;
            let mut k = i + 3;
            while k + 2 < n {
                if out[k] == '`' && out[k + 1] == '`' && out[k + 2] == '`' {
                    j = k + 3;
                    break;
                }
                k += 1;
            }
            blank(&mut out, i, j);
            i = j;
            continue;
        }
        if out[i] == '`' {
            let mut found = None;
            let mut j = i + 1;
            while j < n && out[j] != '\n' {
                if out[j] == '`' {
                    found = Some(j + 1);
                    break;
                }
                j += 1;
            }
            if let Some(j) = found {
                blank(&mut out, i, j);
                i = j;
                continue;
            }
        }
        if out[i] == '$' {
            if i + 1 < n && out[i + 1] == '$' {
                let mut found = None;
                let mut k = i + 2;
                while k + 1 < n {
                    if out[k] == '$' && out[k + 1] == '$' {
                        found = Some(k + 2);
                        break;
                    }
                    k += 1;
                }
                if let Some(j) = found {
                    blank(&mut out, i, j);
                    i = j;
                    continue;
                }
            } else {
                let mut found = None;
                let mut k = i + 1;
                while k < n && out[k] != '\n' {
                    if out[k] == '$' {
                        found = Some(k + 1);
                        break;
                    }
                    k += 1;
                }
                if let Some(j) = found {
                    blank(&mut out, i, j);
                    i = j;
                    continue;
                }
            }
        }
        i += 1;
    }
    out.into_iter().collect()
}

pub(crate) fn ital_anchor(text: &str, pos_chars: usize, words: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    let start = pos_chars.saturating_sub(220);
    let end = pos_chars.min(chars.len());
    let slice: String = chars[start..end].iter().collect();
    let pre = ANCHOR_DROP_RE.replace_all(&slice, " ").to_string();
    let all: Vec<&str> = ANCHOR_WORD_RE.find_iter(&pre).map(|m| m.as_str()).collect();
    let tail = if all.len() > words {
        &all[all.len() - words..]
    } else {
        &all[..]
    };
    tail.join(" ")
}

pub(crate) fn extract_greek_ital(
    art_inner: &str,
    md: Option<&str>,
    greek: &Map<String, Value>,
) -> Option<Map<String, Value>> {
    let md = md?;
    if greek.is_empty() {
        return None;
    }
    let name2cp = greek_name_map();
    let greek_chars: HashSet<char> = greek.keys().filter_map(|k| k.chars().next()).collect();
    let masked = mask_md(md);
    let masked_ci = CharIndex::new(&masked);
    let mut stars: Vec<(usize, char)> = Vec::new();
    for m in ITAL_STAR_RE.captures_iter(&masked).flatten() {
        let glyph = m.get(1).map_or("", |x| x.as_str());
        let Some(cp) = glyph.chars().next() else { continue };
        if greek_chars.contains(&cp) {
            let bstart = m.get(0).map_or(0, |x| x.start());
            stars.push((masked_ci.char_pos(bstart), cp));
        }
    }
    if stars.is_empty() {
        return None;
    }
    let need: HashSet<char> = stars.iter().map(|(_, cp)| *cp).collect();
    let ai_ci = CharIndex::new(art_inner);
    let mut occ: HashMap<char, Vec<(String, String)>> = HashMap::new();
    for m in GREEK_PAT.captures_iter(art_inner).flatten() {
        let (cp, nm) = if let Some(g1) = m.get(1) {
            let name = g1.as_str().to_string();
            let Some(&cp) = name2cp.get(name.as_str()) else {
                continue;
            };
            (cp, name)
        } else {
            let cp = if let Some(g3) = m.get(3) {
                match name2cp.get(g3.as_str()) {
                    Some(c) => *c,
                    None => continue,
                }
            } else if let Some(g4) = m.get(4) {
                match g4.as_str().chars().next() {
                    Some(ch) => ch,
                    None => continue,
                }
            } else {
                continue;
            };
            (cp, "em".to_string())
        };
        if !need.contains(&cp) {
            continue;
        }
        let pos = ai_ci.char_pos(m.get(0).map_or(0, |x| x.start()));
        let anchor = ital_anchor(art_inner, pos, 5);
        occ.entry(cp).or_default().push((nm, anchor));
    }
    let mut out: HashMap<char, Vec<Value>> = HashMap::new();
    let mut order: Vec<char> = Vec::new();
    let mut used: HashMap<char, HashSet<usize>> = HashMap::new();
    for (pos, cp) in stars {
        if !out.contains_key(&cp) {
            order.push(cp);
        }
        let key = ital_anchor(md, pos, 5);
        let mut picked: Value = Value::Null;
        if !key.is_empty()
            && let Some(cands) = occ.get(&cp)
        {
            let taken = used.entry(cp).or_default();
            for (idx, (nm, anchor)) in cands.iter().enumerate() {
                if !taken.contains(&idx) && anchor == &key {
                    picked = json!(nm);
                    taken.insert(idx);
                    break;
                }
            }
        }
        out.entry(cp).or_default().push(picked);
    }
    let mut res = Map::new();
    for cp in order {
        if let Some(v) = out.remove(&cp)
            && !v.is_empty()
        {
            res.insert(cp.to_string(), json!(v));
        }
    }
    if res.is_empty() { None } else { Some(res) }
}

pub(crate) fn extract_toc(art_inner: &str) -> Option<String> {
    let m = TOC_OPEN_RE.find(art_inner)?;
    let tail = &art_inner[m.start()..];
    let end = MAIN_TEXT_RE.find(tail).map(|x| x.start())?;
    let mut toc = tail[..end].to_string();
    let mt = MAIN_TEXT_RE.find(art_inner)?;
    let after = &art_inner[mt.end()..];
    if let Some(hit) = H2_OR_DIV_RE.find(after) {
        let lead = &after[..hit.start()];
        if !lead.trim().is_empty() && lead.chars().count() <= 2000 && !ANY_H_RE.is_match(lead) {
            let flat = WS_RE.replace_all(&strip_tags(lead), "").to_string();
            let toc_flat = WS_RE.replace_all(&strip_tags(&toc), "").to_string();
            if !flat.is_empty() && !toc_flat.contains(&flat) {
                toc = format!("{}{}", toc.trim_end(), lead);
            }
        }
    }
    Some(toc)
}

// -------------------------------------------------------------- scan_bib 等

#[derive(Debug, Clone)]
pub(crate) enum Block {
    H(String),
    Ul(Vec<(String, String)>),
    Ol(Vec<(String, String)>),
    Table,
    Dl {
        attrs: String,
        pairs: Vec<(String, String, String, String)>,
    },
    Bq,
    P(String),
}
