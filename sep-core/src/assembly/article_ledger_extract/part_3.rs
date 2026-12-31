//! `assembly/article_ledger_extract.rs` 子模块 part_3（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn split_items(inner: &str) -> Vec<(String, String)> {
    let opens: Vec<(usize, usize, String)> = LI_OPEN_RE
        .captures_iter(inner)
        .map(|m| {
            (
                m.get(0).map_or(0, |x| x.start()),
                m.get(0).map_or(0, |x| x.end()),
                m.get(1).map_or("", |x| x.as_str()).to_string(),
            )
        })
        .collect();
    let mut out = Vec::new();
    let mut pos = 0usize;
    for (idx, (s, e, attrs)) in opens.iter().enumerate() {
        if *s < pos {
            continue;
        }
        let nxt = if idx + 1 < opens.len() {
            opens[idx + 1].0
        } else {
            inner.len()
        };
        let t = match_close(inner, *e, r"<li[^>]*>", r"</li>");
        let mut end = t.map(|(st, _)| st).unwrap_or(nxt);
        if end > nxt {
            let gap = &inner[*e..nxt];
            if gap.matches("<ul").count() <= gap.matches("</ul>").count() {
                end = nxt;
            }
        }
        out.push((attrs.clone(), inner[*e..end].to_string()));
        pos = match t {
            Some((st, en)) if end == st => en,
            _ => end,
        };
    }
    out
}

pub(crate) fn scan_bib(region: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < region.len() {
        let Some(cap) = BI_START.captures(&region[i..]) else {
            if !region[i..].trim().is_empty() {
                out.push(Block::P(region[i..].to_string()));
            }
            break;
        };
        let m = cap.get(0).expect("group 0");
        let mstart = i + m.start();
        let mend = i + m.end();
        if mstart > i && !region[i..mstart].trim().is_empty() {
            out.push(Block::P(region[i..mstart].to_string()));
        }
        let g = m.as_str();
        if let Some(g1) = cap.get(1) {
            let lv: u8 = g1.as_str().parse().unwrap_or(2);
            let close = format!("</h{lv}>");
            let e = region[mend..].find(&close).map(|x| mend + x).unwrap_or(region.len());
            out.push(Block::H(region[mend..e].to_string()));
            i = (e + close.len()).min(region.len());
        } else if g.starts_with("<ul") || g.starts_with("<ol") {
            let tag = if g.starts_with("<ol") { "ol" } else { "ul" };
            let open = format!("<{tag}[^>]*>");
            let close = format!("</{tag}>");
            let Some((cstart, cend)) = match_close(region, mend, &open, &close) else {
                break;
            };
            let items = split_items(&region[mend..cstart]);
            if tag == "ol" {
                out.push(Block::Ol(items));
            } else {
                out.push(Block::Ul(items));
            }
            i = cend;
        } else if g.starts_with("<table") {
            let Some((_, en)) = match_close(region, mend, r"<table[^>]*>", r"</table>") else {
                break;
            };
            out.push(Block::Table);
            i = en;
        } else if g.starts_with("<dl") {
            let Some((cstart, cend)) = match_close(region, mend, r"<dl[^>]*>", r"</dl>") else {
                break;
            };
            let inner = &region[mend..cstart];
            let pairs: Vec<(String, String, String, String)> = DL_PAIR_RE
                .captures_iter(inner)
                .map(|pm| {
                    (
                        pm.get(1).map_or("", |x| x.as_str()).to_string(),
                        pm.get(2).map_or("", |x| x.as_str()).to_string(),
                        pm.get(3).map_or("", |x| x.as_str()).to_string(),
                        pm.get(4).map_or("", |x| x.as_str()).to_string(),
                    )
                })
                .collect();
            let attrs = g[3..g.len().saturating_sub(1)].to_string();
            out.push(Block::Dl { attrs, pairs });
            i = cend;
        } else if g.starts_with("<blockquote") {
            let Some((_, en)) = match_close(region, mend, r"<blockquote[^>]*>", r"</blockquote>") else {
                break;
            };
            out.push(Block::Bq);
            i = en;
        } else {
            let e = region[mend..].find("</p>").map(|x| mend + x).unwrap_or(region.len());
            out.push(Block::P(region[mend..e].to_string()));
            i = (e + 4).min(region.len());
        }
    }
    out
}

pub(crate) fn bib_region(art_inner: &str) -> Option<String> {
    static BIB_OPEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<div id="bibliography">"#).unwrap());
    static DIV_OPEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<div[\s>]").unwrap());
    static BIBLIO_SIB: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^<div id="biblio[^"]*">"#).unwrap());
    let m0 = BIB_OPEN.find(art_inner)?;
    let (tstart, tend) = match_close(art_inner, m0.end(), r"<div[^>]*>", r"</div>")?;
    let mut inner = art_inner[m0.end()..tstart].to_string();
    let mut pos = tend;
    loop {
        let nxt = DIV_OPEN.find(&art_inner[pos..]).map(|x| pos + x.start());
        let seg_end = nxt.unwrap_or(art_inner.len());
        if BI_START.is_match(&art_inner[pos..seg_end]) {
            inner.push_str(&art_inner[pos..seg_end]);
        }
        if let Some(ne) = nxt {
            let s = &art_inner[seg_end..];
            if let Some(m) = BIBLIO_SIB.find(s) {
                let open_end = seg_end + m.end();
                if let Some((cstart, cend)) = match_close(art_inner, open_end, r"<div[^>]*>", r"</div>") {
                    let _ = cstart;
                    inner.push_str(&art_inner[seg_end..cend]);
                    pos = cend;
                    continue;
                }
            }
            let _ = ne;
        }
        break;
    }
    Some(COMMENT_RE.replace_all(&inner, "").to_string())
}

pub(crate) fn extract_bib_heads(region: &str) -> Vec<Value> {
    let mut out = Vec::new();
    for m in BIB_HEAD_RE.captures_iter(region).flatten() {
        let lv: u64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(2);
        let attrs = m.get(2).map_or("", |x| x.as_str());
        let inner = m.get(3).map_or("", |x| x.as_str());
        let id = ID_ATTR_RE
            .captures(attrs)
            .and_then(|c| c.get(1))
            .map_or(Value::Null, |x| json!(x.as_str()));
        let mend = m.get(0).map_or(0, |x| x.end());
        let nx = BLOCK_START_RE.find(&region[mend..]).map(|x| mend + x.start());
        let tail = &region[mend..nx.unwrap_or(region.len())];
        let flat = WS_RE.replace_all(&html_unescape(&strip_tags(tail)), "").to_string();
        let mut rec: Vec<Value> = vec![json!(lv), json!(norm_html(inner)), id];
        if !flat.is_empty() {
            rec.push(json!(tail));
        }
        out.push(Value::Array(rec));
    }
    out
}

pub(crate) fn extract_bib_sections(region: &str) -> Vec<Value> {
    let mut sections: Vec<Value> = Vec::new();
    let mut pend: Option<u8> = None;
    let mut n = 0usize;
    for m in BIB_SCAN_H_RE.captures_iter(region).flatten() {
        if let Some(g1) = m.get(1) {
            if pend.is_some() {
                sections.push(json!([pend, n]));
            }
            pend = g1.as_str().parse().ok();
            n = 0;
        } else if let Some(g3) = m.get(3) {
            n += g3.as_str().matches("<li>").count();
        }
    }
    if pend.is_some() {
        sections.push(json!([pend, n]));
    }
    sections
}

pub(crate) fn md_defs(md: &str) -> Vec<String> {
    MD_DEF_RE
        .captures_iter(md)
        .filter_map(|c| {
            let key = c.get(1)?.as_str();
            if is_note_key(key) {
                return None;
            }
            Some(c.get(2)?.as_str().trim().to_string())
        })
        .collect()
}

pub(crate) fn match_def(vis: &str, defs_plain: &[String], used: &HashSet<usize>) -> Option<usize> {
    if vis.is_empty() {
        return None;
    }
    for (i, t) in defs_plain.iter().enumerate() {
        if !used.contains(&i) && t == vis {
            return Some(i);
        }
    }
    let k = 40usize;
    if vis.chars().count() >= k {
        let needle: String = vis.chars().take(k).collect();
        for (i, t) in defs_plain.iter().enumerate() {
            if !used.contains(&i) && t.chars().count() >= k {
                let pre: String = t.chars().take(k).collect();
                if pre == needle {
                    return Some(i);
                }
            }
        }
    }
    None
}

/// 嵌套书目树递归深度上限；超限后整棵子树按纯文本扁平叶节点收束（E-19）。
pub(crate) const MAX_BIB_TREE_DEPTH: usize = 100;

pub(crate) fn tree_nodes(inner: &str, md_plain: &[String], used: &mut HashSet<usize>) -> Vec<Value> {
    tree_nodes_depth(inner, md_plain, used, 0)
}

pub(crate) fn tree_nodes_depth(
    inner: &str,
    md_plain: &[String],
    used: &mut HashSet<usize>,
    depth: usize,
) -> Vec<Value> {
    if depth >= MAX_BIB_TREE_DEPTH {
        let flat = norm_html(inner);
        if flat.is_empty() {
            return Vec::new();
        }
        let mut node = Map::new();
        let mut idx = match_def(&flat, md_plain, used);
        if let Some(i) = idx {
            used.insert(i);
        } else {
            idx = None;
        }
        node.insert("i".into(), idx.map_or(Value::Null, |x| json!(x)));
        node.insert("t".into(), json!(1));
        return vec![Value::Object(node)];
    }
    let mut nodes = Vec::new();
    for (_attrs, sub) in split_items(inner) {
        let mut kids: Vec<(String, String)> = Vec::new();
        let mut rest = String::new();
        let mut pos = 0usize;
        for m in UL_OPEN_RE.captures_iter(&sub) {
            let mstart = m.get(0).map_or(0, |x| x.start());
            let mend = m.get(0).map_or(0, |x| x.end());
            if mstart < pos {
                continue;
            }
            let Some(t) = match_close(&sub, mend, r"<ul[^>]*>", r"</ul>") else {
                continue;
            };
            kids.push((
                m.get(1).map_or("", |x| x.as_str()).to_string(),
                sub[mend..t.0].to_string(),
            ));
            rest.push_str(&sub[pos..mstart]);
            pos = t.1;
        }
        rest.push_str(&sub[pos..]);
        let vis = norm_html(&rest);
        let mut idx = match_def(&vis, md_plain, used);
        if idx.is_none() && kids.is_empty() {
            idx = match_def(&norm_html(&sub), md_plain, used);
        }
        if let Some(i) = idx {
            used.insert(i);
        }
        let mut node = Map::new();
        node.insert("i".into(), idx.map_or(Value::Null, |x| json!(x)));
        if vis.is_empty() && kids.is_empty() {
            node.insert("e".into(), json!(1));
        }
        if !vis.is_empty() {
            node.insert("t".into(), json!(1));
        }
        for (attrs2, inner2) in kids {
            if !node.contains_key("u") {
                node.insert("u".into(), json!(attrs2.trim()));
            }
            let mut c = node.remove("c").and_then(|v| v.as_array().cloned()).unwrap_or_default();
            c.extend(tree_nodes_depth(&inner2, md_plain, used, depth + 1));
            node.insert("c".into(), json!(c));
        }
        nodes.push(Value::Object(node));
    }
    nodes
}

pub(crate) fn extract_bib_tree(region: &str, defs: &[String]) -> Option<Vec<Value>> {
    let md_plain: Vec<String> = defs.iter().map(|t| norm_md(t)).collect();
    let mut used: HashSet<usize> = HashSet::new();
    let mut uls: Vec<Value> = Vec::new();
    for blk in scan_bib(region) {
        let Block::Ul(items) = blk else {
            continue;
        };
        let raw: String = items.iter().map(|(a, b)| format!("<li{a}>{b}</li>")).collect();
        let nodes = tree_nodes(&raw, &md_plain, &mut used);
        uls.push(json!({"nodes": nodes}));
    }
    if uls.is_empty() { None } else { Some(uls) }
}

pub(crate) fn extract_bib_indices(region: &str, defs_plain: &[String]) -> (Vec<Value>, HashMap<usize, String>) {
    let mut used: HashSet<usize> = HashSet::new();
    let mut ids: HashMap<usize, String> = HashMap::new();
    let mut sections: Vec<Value> = Vec::new();
    let mut cur: Option<Vec<Value>> = None;
    for blk in scan_bib(region) {
        match blk {
            Block::H(..) => {
                if let Some(c) = cur.take() {
                    sections.push(json!(c));
                }
                cur = Some(Vec::new());
            }
            Block::Ul(items) | Block::Ol(items) => {
                let c = cur.get_or_insert_with(Vec::new);
                for (attrs, inner) in items {
                    let vis = norm_html(&inner);
                    let idx = match_def(&vis, defs_plain, &used);
                    c.push(idx.map_or(Value::Null, |x| json!(x)));
                    if let Some(i) = idx {
                        used.insert(i);
                        if let Some(m) = ID_ATTR_RE.captures(&attrs) {
                            ids.insert(i, m.get(1).map_or("", |x| x.as_str()).to_string());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if let Some(c) = cur {
        sections.push(json!(c));
    }
    (sections, ids)
}

pub(crate) fn refs_prose(md: &str) -> (Vec<String>, Vec<String>) {
    let Some(reg) = REFS_HEAD_RE.find(md) else {
        return (Vec::new(), Vec::new());
    };
    let rest = &md[reg.end()..];
    let end = H2_HASH_RE.find(rest).map(|x| x.start()).unwrap_or(rest.len());
    let body = &rest[..end];
    let mut heads: Vec<String> = Vec::new();
    let mut prose: Vec<String> = Vec::new();
    for ln in body.split('\n') {
        let s2 = ln.trim();
        if s2.is_empty() || s2.starts_with('>') || MD_DEF_RE.is_match(ln) {
            continue;
        }
        if s2.starts_with('|') || MD_LIST_RE.is_match(s2) {
            continue;
        }
        if let Some(m) = MD_H3_RE.captures(s2) {
            heads.push(norm_md(m.get(2).map_or("", |x| x.as_str())));
            continue;
        }
        prose.push(norm_md(s2));
    }
    (heads, prose)
}

pub(crate) fn extract_bib_seq_full(region: &str, md: &str, bib_heads: &[Value]) -> (Option<Vec<Value>>, Vec<Value>) {
    if REFS_HEAD_RE.find(md).is_none() {
        return (None, Vec::new());
    }
    let (md_heads, md_prose) = refs_prose(md);
    let tails: HashSet<String> = bib_heads
        .iter()
        .filter_map(|h| h.as_array())
        .filter(|a| a.len() > 3)
        .filter_map(|a| a[3].as_str())
        .map(norm_html)
        .filter(|s| !s.is_empty())
        .collect();
    let defs_plain: Vec<String> = md_defs(md).iter().map(|t| norm_md(t)).collect();
    let mut used: HashSet<usize> = HashSet::new();
    let mut seq: Vec<Value> = Vec::new();
    let mut dls: Vec<Value> = Vec::new();
    let mut n_bq = 0usize;
    let mut hi = 0usize;
    let mut pi = 0usize;
    for blk in scan_bib(region) {
        match blk {
            Block::H(inner) => {
                let vis = norm_html(&inner);
                let idx = (hi..md_heads.len()).find(|&i| md_heads[i] == vis);
                if let Some(i) = idx {
                    hi = i + 1;
                }
                seq.push(json!(["h", idx.map_or(Value::Null, |x| json!(x))]));
            }
            Block::Ul(items) => {
                let mut ids = Vec::new();
                for (_, inner) in items {
                    let vis = norm_html(&inner);
                    let idx = match_def(&vis, &defs_plain, &used);
                    ids.push(idx.map_or(Value::Null, |x| json!(x)));
                    if let Some(i) = idx {
                        used.insert(i);
                    }
                }
                seq.push(json!(["ul", ids]));
            }
            Block::Ol(items) => {
                let mut ids = Vec::new();
                for (_, inner) in items {
                    let vis = norm_html(&inner);
                    let idx = match_def(&vis, &defs_plain, &used);
                    ids.push(idx.map_or(Value::Null, |x| json!(x)));
                    if let Some(i) = idx {
                        used.insert(i);
                    }
                }
                seq.push(json!(["ol", ids]));
            }
            Block::Table => seq.push(json!(["table", Value::Null])),
            Block::Bq => {
                seq.push(json!(["bq", n_bq]));
                n_bq += 1;
            }
            Block::Dl { attrs, pairs } => {
                let mut rec_pairs: Vec<Value> = Vec::new();
                let pi0 = pi;
                let mut ok = true;
                let mut local_used: Vec<usize> = Vec::new();
                for (dt_attrs, dt_in, dd_attrs, dd_in) in &pairs {
                    let mut dti: Option<usize> = None;
                    let mut ddi: Option<usize> = None;
                    let mut ddef: Option<usize> = None;
                    let dtv = norm_html(dt_in);
                    if !dtv.is_empty() {
                        let f = (pi..md_prose.len()).find(|&i| md_prose[i] == dtv);
                        match f {
                            Some(i) => {
                                dti = Some(i);
                                pi = i + 1;
                            }
                            None => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    let ddv = norm_html(dd_in);
                    if !ddv.is_empty() {
                        let f = (pi..md_prose.len()).find(|&i| md_prose[i] == ddv);
                        if let Some(i) = f {
                            ddi = Some(i);
                            pi = i + 1;
                        } else {
                            if YEAR4_RE.is_match(&ddv) {
                                let fd = (0..defs_plain.len())
                                    .find(|&i| !used.contains(&i) && !local_used.contains(&i) && defs_plain[i] == ddv);
                                if let Some(i) = fd {
                                    ddef = Some(i);
                                    local_used.push(i);
                                }
                            }
                            if ddef.is_none() {
                                ok = false;
                                break;
                            }
                        }
                    }
                    rec_pairs.push(json!([
                        dti.map_or(Value::Null, |x| json!(x)),
                        ddi.map_or(Value::Null, |x| json!(x)),
                        dt_attrs,
                        dd_attrs,
                        ddef.map_or(Value::Null, |x| json!(x)),
                    ]));
                }
                if ok && !rec_pairs.is_empty() {
                    used.extend(local_used.iter().copied());
                    dls.push(json!({"attrs": attrs, "pairs": rec_pairs}));
                    seq.push(json!(["dl", dls.len() - 1]));
                } else {
                    pi = pi0;
                    for (_da, dt_in, _a2, dd_in) in &pairs {
                        for txt in [dt_in.as_str(), dd_in.as_str()] {
                            let vis = norm_html(txt);
                            if vis.is_empty() {
                                continue;
                            }
                            let k = (pi..md_prose.len()).find(|&i| md_prose[i] == vis);
                            if let Some(k) = k {
                                pi = k + 1;
                                seq.push(json!(["p", k]));
                            }
                        }
                    }
                }
            }
            Block::P(inner) => {
                let vis = norm_html(&inner);
                if tails.contains(&vis) {
                    continue;
                }
                let idx = (pi..md_prose.len()).find(|&i| md_prose[i] == vis);
                if let Some(i) = idx {
                    pi = i + 1;
                    seq.push(json!(["p", i]));
                    continue;
                }
                let di = match_def(&vis, &defs_plain, &used);
                if let Some(i) = di {
                    used.insert(i);
                }
                seq.push(json!(["pd", di.map_or(Value::Null, |x| json!(x))]));
            }
        }
    }
    (Some(seq), dls)
}
