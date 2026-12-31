use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

const OLD_SNAP: &str = "20261027T171130Z-contents.html";
const OLD_ACCOUNT: &str = "specs/054-catalog-network-replay/results/catalog-20261027.json";
const OLD_SKEL: &str = "specs/054-catalog-network-replay/results/catalog-skeleton-20261027.json";
const OLD_RESID: &str = "specs/054-catalog-network-replay/results/catalog-residual-20261027.json";
const VERDICT: &str = "specs/001-sep-sync-pipeline/catalog-verdict.json";

#[derive(Debug, Serialize)]
struct Report {
    ok: bool,
    gates: Vec<Value>,
}

fn load_json(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{} 不可读：{e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} 解析失败：{e}", path.display()))
}

fn s(v: &Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or_default().to_string()
}

fn arr<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key)
        .and_then(|x| x.as_array())
        .map(|a| a.as_slice())
        .unwrap_or(&[])
}

fn obj<'a>(v: &'a Value, key: &str) -> &'a serde_json::Map<String, Value> {
    static EMPTY: std::sync::OnceLock<serde_json::Map<String, Value>> = std::sync::OnceLock::new();
    v.get(key)
        .and_then(|x| x.as_object())
        .unwrap_or_else(|| EMPTY.get_or_init(serde_json::Map::new))
}

fn sha(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(data);
    crate::hex_lower(h.finalize())
}

fn html4() -> &'static HashMap<char, String> {
    static MAP: std::sync::OnceLock<HashMap<char, String>> = std::sync::OnceLock::new();
    MAP.get_or_init(|| {
        let raw: HashMap<String, String> =
            serde_json::from_str(include_str!("html4_entities.json")).unwrap_or_default();
        raw.into_iter()
            .filter_map(|(k, v)| k.parse::<u32>().ok().and_then(char::from_u32).map(|c| (c, v)))
            .collect()
    })
}

fn enc(t: &str) -> String {
    let map = html4();
    let mut out = String::new();
    for ch in t.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => {
                if let Some(name) = map.get(&ch) {
                    out.push('&');
                    out.push_str(name);
                    out.push(';');
                } else if (ch as u32) > 127 {
                    out.push_str(&format!("&#{};", ch as u32));
                } else {
                    out.push(ch);
                }
            }
        }
    }
    out
}

fn render_event(ev: &Value) -> String {
    let level2 = ev.get("level").and_then(|v| v.as_i64()) == Some(2);
    if ev.get("slug").is_none() && ev.get("label").is_some() {
        return format!("{}<li> {}", if level2 { "   " } else { "" }, enc(&s(ev, "label")));
    }
    if let Some(href_text) = ev.get("href_text").and_then(|v| v.as_str()) {
        return format!(
            "{}<li> {} &mdash; see <a href=\"entries/{}/\">{}</a> </li>",
            if level2 { "   " } else { "" },
            enc(&s(ev, "label")),
            s(ev, "slug"),
            enc(href_text)
        );
    }
    let mut core = format!(
        "<li> <a href=\"entries/{}/\"><strong>{}</strong></a>",
        s(ev, "slug"),
        enc(&s(ev, "title"))
    );
    let authors = s(ev, "authors");
    if !authors.is_empty() {
        core.push_str(&format!(" ({})", enc(&authors)));
    }
    format!("{}{} </li>", if level2 { "   " } else { "" }, core)
}

fn events_from_account(account: &Value) -> Vec<Value> {
    let mut evs: Vec<Value> = Vec::new();
    for key in ["items", "alias_rows", "cluster_mothers"] {
        evs.extend(arr(account, key).iter().cloned());
    }
    evs.sort_by_key(|e| e.get("doc_order").and_then(|v| v.as_i64()).unwrap_or(0));
    evs
}

fn rebuild(account: &Value, skel: &Value, resid: &Value) -> String {
    let events = events_from_account(account);
    let mut fixed: HashMap<i64, Vec<String>> = HashMap::new();
    for pair in arr(skel, "fixed_rows") {
        if let Some(a) = pair.as_array()
            && a.len() == 2
            && let Some(order) = a[0].as_i64()
            && let Some(text) = a[1].as_str()
        {
            fixed.entry(order).or_default().push(text.to_string());
        }
    }
    let mut pool: HashMap<i64, String> = HashMap::new();
    for e in arr(resid, "entries") {
        if let Some(order) = e.get("doc_order").and_then(|v| v.as_i64()) {
            pool.insert(order, s(e, "line"));
        }
    }
    let mut out = Vec::new();
    for ev in &events {
        let do_ = ev.get("doc_order").and_then(|v| v.as_i64()).unwrap_or(0);
        if let Some(lines) = fixed.get(&do_) {
            out.extend(lines.iter().cloned());
        }
        if let Some(line) = pool.get(&do_) {
            out.push(line.clone());
        } else {
            out.push(render_event(ev));
        }
    }
    for t in arr(skel, "tail") {
        if let Some(x) = t.as_str() {
            out.push(x.to_string());
        }
    }
    out.join("\n")
}

fn same_snapshot_content(root: &Path, account: &Value, snap_path: &Path, snap_bytes: &[u8]) -> bool {
    let source = s(account, "source");
    if source.is_empty() {
        return true;
    }
    let base = |p: &str| p.replace('\\', "/").rsplit('/').next().unwrap_or(p).to_string();
    if base(&source) == snap_path.file_name().unwrap_or_default().to_string_lossy() {
        return true;
    }
    let mut acc_path = PathBuf::from(&source);
    if !acc_path.is_absolute() {
        acc_path = root.join(&source);
    }
    match fs::read(&acc_path) {
        Ok(bytes) => sha(&bytes) == sha(snap_bytes),
        Err(_) => false,
    }
}

fn compute(
    root: &Path,
    snap_path: &Path,
    account_path: Option<&Path>,
    skel_path: Option<&Path>,
    resid_path: Option<&Path>,
) -> Value {
    let snap_bytes = match fs::read(snap_path) {
        Ok(b) => b,
        Err(e) => return json!({"equal": false, "error": format!("快照不可读：{e}")}),
    };
    let account = match load_json(account_path.unwrap_or(&root.join("baseline").join("catalog.json"))) {
        Ok(v) => v,
        Err(e) => return json!({"equal": false, "error": e}),
    };
    if !same_snapshot_content(root, &account, snap_path, &snap_bytes) {
        return json!({"equal": false, "error": "账与快照不同时点", "snapshot": snap_path.file_name().unwrap_or_default().to_string_lossy()});
    }
    let skel = match load_json(skel_path.unwrap_or(&root.join("baseline").join("catalog-skeleton.json"))) {
        Ok(v) => v,
        Err(e) => return json!({"equal": false, "error": e}),
    };
    let resid = match load_json(resid_path.unwrap_or(&root.join("baseline").join("catalog-residual.json"))) {
        Ok(v) => v,
        Err(e) => return json!({"equal": false, "error": e}),
    };
    let rebuilt = rebuild(&account, &skel, &resid);
    let h_rb = sha(rebuilt.as_bytes());
    let h_snap = sha(&snap_bytes);
    json!({
        "equal": h_rb == h_snap,
        "sha_rebuilt": h_rb,
        "sha_snapshot": h_snap,
        "snapshot": snap_path.file_name().unwrap_or_default().to_string_lossy(),
        "residual_used": resid.get("count").cloned().unwrap_or(Value::Null),
    })
}

fn g1(root: &Path) -> Value {
    let mut res = Vec::new();
    let mut ok = true;
    let snaps: Vec<String> = fs::read_dir(root.join("html").join("_catalog"))
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| n.ends_with("-contents.html"))
                .collect()
        })
        .unwrap_or_default();
    let mut snaps = snaps;
    snaps.sort();
    let latest = snaps.last().cloned().unwrap_or_default();
    for (snap, tag) in [(latest, "latest"), (OLD_SNAP.to_string(), "20261027")] {
        if snap.is_empty() || !snaps.contains(&snap) {
            res.push(json!({"tag": tag, "ok": false, "error": format!("快照不存在: {snap}")}));
            ok = false;
            continue;
        }
        let entry = if tag == "latest" {
            compute(root, &root.join("html").join("_catalog").join(&snap), None, None, None)
        } else {
            compute(
                root,
                &root.join("html").join("_catalog").join(&snap),
                Some(&root.join(OLD_ACCOUNT)),
                Some(&root.join(OLD_SKEL)),
                Some(&root.join(OLD_RESID)),
            )
        };
        let equal = entry.get("equal").and_then(|v| v.as_bool()).unwrap_or(false);
        let mut e = entry;
        e["tag"] = json!(tag);
        e["ok"] = json!(equal);
        res.push(e);
        ok = ok && equal;
    }
    json!({"gate": "G1", "ok": ok, "checks": res})
}

fn summary_links(path: &Path) -> Result<HashMap<String, String>, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let re = Regex::new(r"^(\s*)\*\s\[(.+)\]\(([^)]+)\)\s*$").unwrap();
    let mut out = HashMap::new();
    for line in text.split('\n') {
        if let Some(c) = re.captures(line) {
            let mut p = c.get(3).unwrap().as_str().to_string();
            if let Some(rest) = p.strip_prefix("../") {
                p = rest.to_string();
            } else if !p.starts_with("zh/") {
                p = format!("zh/{p}");
            }
            let title = c.get(2).unwrap().as_str().to_string();
            if let Some(old) = out.get(&p)
                && old != &title
            {
                return Err(format!("SUMMARY path 重复且文字不一致: {p}"));
            }
            out.insert(p, title);
        }
    }
    Ok(out)
}

fn g3(root: &Path) -> Value {
    let map = match load_json(&root.join("baseline").join("mulu-map.json")) {
        Ok(v) => v,
        Err(e) => return json!({"gate": "G3", "ok": false, "error": e}),
    };
    let spt = match summary_links(&root.join("zh").join("SUMMARY.md")) {
        Ok(v) => v,
        Err(e) => return json!({"gate": "G3", "ok": false, "error": e}),
    };
    let mut fixed: HashMap<i64, Vec<String>> = HashMap::new();
    if let Some(sk) = map.get("skeleton") {
        for pair in arr(sk, "fixed_rows") {
            if let Some(a) = pair.as_array()
                && a.len() == 2
                && let (Some(o), Some(t)) = (a[0].as_i64(), a[1].as_str())
            {
                fixed.entry(o).or_default().push(t.to_string());
            }
        }
    }
    let mut out: Vec<String> = Vec::new();
    for r in arr(&map, "rows") {
        let order = r.get("order").and_then(|v| v.as_i64()).unwrap_or(0);
        if let Some(lines) = fixed.get(&order) {
            out.extend(lines.iter().cloned());
        }
        let indent = " ".repeat(r.get("indent").and_then(|v| v.as_u64()).unwrap_or(0) as usize);
        if s(r, "kind") == "link" {
            let mut key = s(r, "path");
            if let Some(rest) = key.strip_prefix("../") {
                key = rest.to_string();
            } else if !key.starts_with("zh/") {
                key = format!("zh/{key}");
            }
            let Some(st) = spt.get(&key) else {
                return json!({"gate": "G3", "ok": false, "error": "SUMMARY 缺 mu-lu-s 链接路径", "path": s(r, "path")});
            };
            let unesc = |x: &str| x.replace("\\[", "[").replace("\\]", "]").replace("\\*", "*");
            if unesc(&s(r, "text")) != unesc(st) {
                return json!({"gate": "G3", "ok": false, "error": "mu-lu-s 文字未跟随 SUMMARY", "path": s(r, "path")});
            }
            out.push(format!("{indent}* [{}]({})", s(r, "text"), s(r, "path")));
        } else {
            out.push(format!("{indent}* \\*{}", s(r, "text")));
        }
    }
    if let Some(sk) = map.get("skeleton") {
        for t in arr(sk, "tail") {
            if let Some(x) = t.as_str() {
                out.push(x.to_string());
            }
        }
    }
    let rebuilt = out.join("\n");
    let orig = match fs::read_to_string(root.join("zh").join("mu-lu-s.md")) {
        Ok(x) => x,
        Err(e) => return json!({"gate": "G3", "ok": false, "error": e.to_string()}),
    };
    let ok = rebuilt == orig;
    let mut detail = json!({"gate": "G3", "ok": ok});
    if !ok {
        let a: Vec<&str> = rebuilt.split('\n').collect();
        let b: Vec<&str> = orig.split('\n').collect();
        for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
            if x != y {
                detail["first_diff_line"] = json!(i + 1);
                detail["rebuilt"] = json!(x.chars().take(120).collect::<String>());
                detail["orig"] = json!(y.chars().take(120).collect::<String>());
                break;
            }
        }
        detail["line_counts"] = json!([a.len(), b.len()]);
    }
    detail
}

pub(crate) fn zh_doc_from_lines(slug: &str, title_en: &str, lines: &[String]) -> Option<String> {
    let joined = lines.join("\n");
    if let Ok(re) = Regex::new(&format!(r"\]\(([a-z0-9]/{}[.]md)\)", regex::escape(slug)))
        && let Some(c) = re.captures(&joined)
        && !c[1].to_lowercase().contains("-see-")
    {
        return Some(c[1].to_string());
    }
    let Ok(link_re) = Regex::new(r"\]\(([^)]+)\)") else {
        return None;
    };
    let mut cands = Vec::new();
    for line in lines {
        let Some(pm) = link_re.captures(line) else {
            continue;
        };
        let path = pm[1].to_string();
        let text = line[..pm.get(0).unwrap().start()].to_string();
        if path.to_lowercase().contains("-see-") || text.to_lowercase().contains("-see-") {
            continue;
        }
        let base = path.rsplit('/').next().unwrap_or(&path).to_lowercase();
        if base == format!("{}.md", slug.to_lowercase()) {
            cands.push(path);
        }
    }
    if !cands.is_empty() {
        cands.sort_by_key(|p| p.len());
        return Some(cands[0].clone());
    }
    if !title_en.is_empty() {
        let words: Vec<String> = Regex::new(r"[A-Za-z]+")
            .unwrap()
            .find_iter(title_en)
            .map(|m| m.as_str().to_lowercase())
            .filter(|w| w.len() > 1)
            .collect();
        if words.len() >= 2 {
            let phrase = words.join(r"\s+");
            let re = Regex::new(&format!(r"\b{phrase}\b")).ok()?;
            let mut hits = HashSet::new();
            for line in lines {
                let Some(pm) = link_re.captures(line) else {
                    continue;
                };
                let path = pm[1].to_string();
                let text = line[..pm.get(0).unwrap().start()].to_string();
                if path.to_lowercase().contains("-see-") || text.to_lowercase().contains("-see-") {
                    continue;
                }
                let hay = format!("{} {}", text, path.replace('/', " ")).to_lowercase();
                if re.is_match(&hay) {
                    hits.insert(path);
                }
            }
            if hits.len() == 1 {
                return hits.into_iter().next();
            }
        }
    }
    None
}

fn g4(root: &Path) -> Value {
    let account = match load_json(&root.join("baseline").join("catalog.json")) {
        Ok(v) => v,
        Err(e) => return json!({"gate": "G4", "ok": false, "error": e}),
    };
    let summary_text = fs::read_to_string(root.join("zh").join("SUMMARY.md")).unwrap_or_default();
    let lines: Vec<String> = summary_text.split('\n').map(|x| x.to_string()).collect();
    let mut unmapped = Vec::new();
    let mut up = HashMap::new();
    for it in arr(&account, "items") {
        let slug = s(it, "slug");
        let title = s(it, "title");
        if zh_doc_from_lines(&slug, &title, &lines).is_none() {
            unmapped.push(slug.clone());
        }
        up.insert(slug, title);
    }
    let link_re = Regex::new(r"^(\s*)\*\s\[(.+)\]\(([^)]+)\)\s*$").unwrap();
    let slug_re = Regex::new(r"^(?:zh/)?[a-z0-9]/[A-Za-z0-9][A-Za-z0-9.\-]*[.]md$").unwrap();
    let mut slugs_in_summary = HashSet::new();
    for line in &lines {
        if let Some(c) = link_re.captures(line) {
            let p = c.get(3).unwrap().as_str();
            if !slug_re.is_match(p) {
                continue;
            }
            let slug = p.rsplit('/').next().unwrap_or(p).trim_end_matches(".md");
            if slug.to_lowercase().contains("-see-") {
                continue;
            }
            slugs_in_summary.insert(slug.to_string());
        }
    }
    let mut suspended = HashSet::new();
    if let Ok(vd) = load_json(&root.join(VERDICT)) {
        for r in arr(&vd, "remove") {
            let path = s(r, "path");
            if let Some(stem) = path.rsplit('/').next().and_then(|x| x.rsplit_once('.').map(|(a, _)| a)) {
                suspended.insert(stem.to_string());
            }
        }
    }
    let extra: Vec<String> = slugs_in_summary
        .difference(&up.keys().cloned().collect())
        .filter(|x| !suspended.contains(*x))
        .cloned()
        .collect();
    let ok = unmapped.is_empty() && extra.is_empty();
    json!({"gate": "G4", "ok": ok, "upstream": up.len(), "unmapped": unmapped.iter().take(10).collect::<Vec<_>>(), "unmapped_count": unmapped.len(), "extra": extra.iter().take(10).collect::<Vec<_>>(), "extra_count": extra.len(), "suspended": suspended})
}

fn parse_contents(raw: &[u8]) -> (HashMap<String, Value>, Vec<Value>, Vec<String>) {
    // html.unescape 的最小子集：命名实体与数字实体
    let text = String::from_utf8_lossy(raw).to_string();
    let text = html_unescape(&text);
    let li_re = Regex::new(r"(?s)\s*<li>\s*(.*?)\s*(?:</li>)?\s*$").unwrap();
    let alias_re = Regex::new(r"^(.*?)\s*[—–]\s*see\s+").unwrap();
    let href_re = Regex::new(r#"href="entries/([^"/]+)/""#).unwrap();
    let strong_re = Regex::new(r"(?s)<strong>(.*?)</strong>").unwrap();
    let tag_re = Regex::new(r"<[^>]+>").unwrap();
    let ws_re = Regex::new(r"\s+").unwrap();
    let mut main = HashMap::new();
    let mut alias = Vec::new();
    let mut dup = Vec::new();
    for line in text.split('\n') {
        if !line.contains("href=\"entries/") {
            continue;
        }
        let Some(h) = href_re.captures(line) else {
            continue;
        };
        let slug = h[1].to_string();
        let inner = li_re
            .captures(line)
            .map(|c| c[1].to_string())
            .unwrap_or_else(|| line.to_string());
        if let Some(a) = alias_re.captures(&inner)
            && !inner.contains("<strong>")
        {
            let name = tag_re.replace_all(&a[1], "").trim().to_string();
            alias.push(json!({"alias": name, "slug": slug}));
            continue;
        }
        let Some(t) = strong_re.captures(&inner) else {
            continue;
        };
        let title = tag_re.replace_all(&t[1], "").trim().to_string();
        let mut authors = tag_re.replace_all(&inner[t.get(0).unwrap().end()..], "").to_string();
        authors = ws_re.replace_all(&authors, " ").trim().to_string();
        authors = authors.trim_matches(|c| c == '(' || c == ')').trim().to_string();
        if main.contains_key(&slug) {
            dup.push(slug.clone());
        }
        main.insert(slug, json!({"title": title, "authors": authors}));
    }
    (main, alias, dup)
}

fn html_unescape(s: &str) -> String {
    let re = Regex::new(r"&(?:#([0-9]+);|#x([0-9A-Fa-f]+);|([A-Za-z][A-Za-z0-9]+);)").unwrap();
    let names: HashMap<&str, char> = html4().iter().map(|(c, n)| (n.as_str(), *c)).collect();
    re.replace_all(s, |c: &regex::Captures| {
        if let Some(d) = c.get(1) {
            return d
                .as_str()
                .parse::<u32>()
                .ok()
                .and_then(char::from_u32)
                .map(|x| x.to_string())
                .unwrap_or_default();
        }
        if let Some(h) = c.get(2) {
            return u32::from_str_radix(h.as_str(), 16)
                .ok()
                .and_then(char::from_u32)
                .map(|x| x.to_string())
                .unwrap_or_default();
        }
        names
            .get(c.get(3).unwrap().as_str())
            .map(|x| x.to_string())
            .unwrap_or_else(|| c.get(0).unwrap().as_str().to_string())
    })
    .to_string()
}

fn g5(root: &Path) -> Value {
    let mut snaps: Vec<String> = match fs::read_dir(root.join("html").join("_catalog")) {
        Ok(rd) => rd
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.ends_with("contents.html"))
            .collect(),
        Err(e) => return json!({"gate": "G5", "ok": false, "error": format!("读 html/_catalog 失败：{e}")}),
    };
    snaps.sort();
    let Some(snap_name) = snaps.last() else {
        return json!({"gate": "G5", "ok": false, "error": "无 contents.html 快照"});
    };
    let raw = match fs::read(root.join("html").join("_catalog").join(snap_name)) {
        Ok(b) => b,
        Err(e) => return json!({"gate": "G5", "ok": false, "error": format!("读快照 {snap_name} 失败：{e}")}),
    };
    if raw.is_empty() {
        return json!({"gate": "G5", "ok": false, "snapshot": snap_name, "error": "快照为空（拒绝空集假绿）"});
    }
    let (main_new, alias_new, dup) = parse_contents(&raw);
    if main_new.is_empty() {
        return json!({"gate": "G5", "ok": false, "snapshot": snap_name, "error": "快照解析为空（拒绝空集假绿）"});
    }
    let base = match load_json(&root.join(".github").join("sep-baseline").join("official-snapshot.json")) {
        Ok(v) => v,
        Err(e) => return json!({"gate": "G5", "ok": false, "error": format!("官方快照基线缺失或不可解析：{e}")}),
    };
    let account = match load_json(&root.join("baseline").join("catalog.json")) {
        Ok(v) => v,
        Err(e) => {
            return json!({"gate": "G5", "ok": false, "error": format!("baseline/catalog.json 缺失或不可解析：{e}")});
        }
    };
    let bm = obj(&base, "main");
    if bm.is_empty() {
        return json!({"gate": "G5", "ok": false, "error": "官方快照基线 main 为空（拒绝空集假绿）"});
    }
    let ba = arr(&base, "alias");
    let b_alias: HashSet<(String, String)> = ba.iter().map(|x| (s(x, "alias"), s(x, "slug"))).collect();
    let n_alias: HashSet<(String, String)> = alias_new.iter().map(|x| (s(x, "alias"), s(x, "slug"))).collect();
    let am: HashMap<String, &Value> = arr(&account, "items")
        .iter()
        .filter(|it| it.get("alias_of").is_none() || it.get("alias_of").is_some_and(|v| v.is_null()))
        .map(|it| (s(it, "slug"), it))
        .collect();
    let bm_keys: HashSet<String> = bm.keys().cloned().collect();
    let new_keys: HashSet<String> = main_new.keys().cloned().collect();
    let am_keys: HashSet<String> = am.keys().cloned().collect();
    let mut title_chg = Vec::new();
    let mut auth_chg = Vec::new();
    for k in bm_keys.intersection(&new_keys) {
        let old = bm.get(k).cloned().unwrap_or(Value::Null);
        let new = main_new.get(k).cloned().unwrap_or(Value::Null);
        if s(&old, "title") != s(&new, "title") {
            title_chg.push(k.clone());
        }
        if s(&old, "authors") != s(&new, "authors") {
            auth_chg.push(k.clone());
        }
    }
    let mut acct_chg = Vec::new();
    for k in am_keys.intersection(&bm_keys) {
        let a = am.get(k).unwrap();
        let b = bm.get(k).unwrap();
        if s(a, "title") != s(b, "title") || s(a, "authors") != s(b, "authors") {
            acct_chg.push(k.clone());
        }
    }
    title_chg.sort();
    auth_chg.sort();
    acct_chg.sort();
    let ok = bm_keys == new_keys
        && am_keys == bm_keys
        && b_alias == n_alias
        && title_chg.is_empty()
        && auth_chg.is_empty()
        && acct_chg.is_empty()
        && dup.is_empty();
    json!({
        "gate": "G5", "ok": ok, "snapshot": snap_name,
        "baseline_fetched_at": base.get("fetched_at").cloned().unwrap_or(Value::Null),
        "main_old": bm_keys.len(), "main_new": new_keys.len(), "account": am_keys.len(),
        "main_added": new_keys.difference(&bm_keys).take(10).cloned().collect::<Vec<_>>(),
        "main_removed": bm_keys.difference(&new_keys).take(10).cloned().collect::<Vec<_>>(),
        "alias_added": n_alias.difference(&b_alias).take(10).cloned().collect::<Vec<_>>(),
        "alias_removed": b_alias.difference(&n_alias).take(10).cloned().collect::<Vec<_>>(),
        "title_changed": title_chg.iter().take(10).collect::<Vec<_>>(),
        "authors_changed": auth_chg.iter().take(10).collect::<Vec<_>>(),
        "account_mismatch": acct_chg.iter().take(10).collect::<Vec<_>>(),
        "duplicates": dup.iter().take(10).collect::<Vec<_>>(),
    })
}

fn g2(root: &Path) -> Value {
    let text = match build_en_summary(root) {
        Ok(t) => t,
        Err(e) => return json!({"gate": "G2", "ok": false, "detail": e}),
    };
    let target = root.join("en").join("SUMMARY-en.md");
    let old = fs::read_to_string(&target).unwrap_or_default();
    let ok = old == text;
    json!({"gate": "G2", "ok": ok, "detail": if ok { "english summary: 最新（en/SUMMARY-en.md）" } else { "english summary: 需要重生成" }})
}

fn english_title(title: &str) -> Option<String> {
    let mark_re = Regex::new(r"^(\*|\\\*)").unwrap();
    let prefix = mark_re.captures(title).map(|c| c[1].to_string()).unwrap_or_default();
    let body = &title[prefix.len()..];
    let cjk = Regex::new(r"[\u3400-\u4dbf\u4e00-\u9fff]").unwrap();
    let trim_chars = " \t\u{3000}（）《》〈〉「」『』【】，．。、：；！？…·‧—–－";
    if let Some(last) = cjk.find_iter(body).last() {
        let mut tail = body[last.end()..].trim().to_string();
        while tail.chars().next().is_some_and(|c| trim_chars.contains(c)) {
            let cut = tail.chars().next().map(|c| c.len_utf8()).unwrap_or(0);
            tail = tail[cut..].trim_start().to_string();
        }
        if !tail.is_empty() {
            return Some(format!("{}{}", prefix, tail.replace('、', ", ").replace("  ", " ")));
        }
    }
    let head = cjk.split(body).next().unwrap_or("").trim();
    let mut head = head
        .trim_end_matches(|c: char| "：:—–-，, ".contains(c))
        .trim()
        .to_string();
    while head.chars().last().is_some_and(|c| trim_chars.contains(c)) {
        head.pop();
        head = head.trim_end().to_string();
    }
    if Regex::new(r"[A-Za-z]").unwrap().find_iter(&head).count() >= 2 {
        return Some(format!("{}{}", prefix, head.replace('、', ", ")));
    }
    None
}

fn build_en_summary(root: &Path) -> Result<String, String> {
    let text = fs::read_to_string(root.join("zh").join("SUMMARY.md")).map_err(|e| e.to_string())?;
    let entry_re = Regex::new(r"^(\s*)\* \[(.*?)\]\((.*?)\)\s*$").unwrap();
    let section_re = Regex::new(r"^##\s+(.*)$").unwrap();
    let bare_re = Regex::new(r"^(\s*)\* (.+?)\s*$").unwrap();
    let mark_re = Regex::new(r"^(\*|\\\*)").unwrap();
    let cjk = Regex::new(r"[\u3400-\u4dbf\u4e00-\u9fff]").unwrap();
    let mut out = vec!["# Table of contents".to_string(), String::new()];
    let mut emitted = 0;
    for line in text.split('\n') {
        if let Some(c) = section_re.captures(line) {
            out.push(format!("## {}", c[1].trim()));
            out.push(String::new());
            continue;
        }
        if let Some(c) = entry_re.captures(line) {
            let indent = c[1].to_string();
            let title = c[2].to_string();
            let href = c[3].to_string();
            if href == "README.md" && mark_re.is_match(&title) {
                if let Some(en) = english_title(&title) {
                    let label = mark_re.replace(&en, "").to_string();
                    out.push(format!("{indent}* {label}"));
                }
                continue;
            }
            if href.starts_with("../") || href.starts_with('/') {
                continue;
            }
            if !root.join("en").join(&href).exists() {
                continue;
            }
            let Some(en) = english_title(&title) else {
                continue;
            };
            if cjk.is_match(&en) {
                continue;
            }
            out.push(format!("{indent}* [{en}]({href})"));
            emitted += 1;
            continue;
        }
        if let Some(c) = bare_re.captures(line) {
            let indent = c[1].to_string();
            let title = c[2].to_string();
            if mark_re.is_match(&title)
                && let Some(en) = english_title(&title)
            {
                let label = mark_re.replace(&en, "").to_string();
                out.push(format!("{indent}* {label}"));
            }
        }
    }
    while out.last().is_some_and(|x| x.is_empty()) {
        out.pop();
    }
    if emitted == 0 {
        return Err("没有任何可生成条目".into());
    }
    Ok(out.join("\n") + "\n")
}

pub fn run(root: &Path) -> Envelope {
    // G1–G5 彼此只读同一快照、无依赖；并行收集仍按 g1..g5 序。
    let gates: Vec<Value> = [g1, g2, g3, g4, g5].into_par_iter().map(|gate| gate(root)).collect();
    let ok = gates
        .iter()
        .all(|g| g.get("ok").and_then(|v| v.as_bool()).unwrap_or(false));
    let report = Report { ok, gates };
    let exit = if ok { EXIT_OK } else { EXIT_VIOLATION };
    let mut envelope =
        Envelope::new("check.catalog", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if !ok {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_CATALOG", "目录五门有红")]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-cat-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        fs::write(p, content).expect("write");
    }

    #[test]
    fn enc_escapes_markup_and_entities() {
        assert_eq!(enc("a & b < c > d"), "a &amp; b &lt; c &gt; d");
        assert!(enc("é").starts_with('&'));
        assert_eq!(enc("plain ASCII"), "plain ASCII");
    }

    #[test]
    fn render_event_covers_item_alias_and_label() {
        let item = json!({"slug": "abduction", "title": "Abduction", "authors": "Douven"});
        let s = render_event(&item);
        assert!(s.contains("<a href=\"entries/abduction/\">"));
        assert!(s.contains("<strong>Abduction</strong>"));
        assert!(s.contains("(Douven)"));
        let alias = json!({"label": "阿伯拉尔", "href_text": "Abelard", "slug": "abelard", "level": 2});
        let s = render_event(&alias);
        assert!(s.starts_with("   <li>"));
        assert!(s.contains("&mdash; see"));
        assert!(s.contains("<a href=\"entries/abelard/\">"));
        let label = json!({"label": "分组行"});
        assert!(render_event(&label).contains(&format!("<li> {}", enc("分组行"))));
        let empty_label = json!({"label": ""});
        assert!(render_event(&empty_label).contains("<li> "));
    }

    #[test]
    fn rebuild_uses_skel_fix_pool_then_events() {
        let account = json!({"items": [
            {"slug": "a", "title": "A", "doc_order": 1},
            {"slug": "b", "title": "B", "doc_order": 2}
        ]});
        let skel = json!({"fixed_rows": [[1, "<li> fixed </li>"]], "tail": ["</ul>"]});
        let resid = json!({"count": 1, "entries": [{"doc_order": 2, "line": "<li> residual </li>"}]});
        let out = rebuild(&account, &skel, &resid);
        let lines: Vec<&str> = out.split('\n').collect();
        assert_eq!(lines[0], "<li> fixed </li>");
        assert!(lines[1].contains("<strong>A</strong>"));
        assert_eq!(lines[2], "<li> residual </li>");
        assert_eq!(lines[3], "</ul>");
    }

    #[test]
    fn same_snapshot_content_detects_same_and_different_time() {
        let root = unique("snap");
        let snap = root.join("html/_catalog/x-contents.html");
        write(&root, "html/_catalog/x-contents.html", "abc");
        let account = json!({"source": "html/_catalog/x-contents.html"});
        assert!(same_snapshot_content(&root, &account, &snap, b"abc"));
        assert!(same_snapshot_content(&root, &account, &snap, b"zzz")); // 同名文件视为同时点
        let other = json!({"source": "baseline/catalog.json"});
        write(&root, "baseline/catalog.json", "zzz");
        assert!(same_snapshot_content(&root, &other, &snap, b"zzz"));
        write(&root, "baseline/catalog.json", "abc");
        assert!(!same_snapshot_content(&root, &other, &snap, b"zzz"));
        let empty = json!({});
        assert!(same_snapshot_content(&root, &empty, &snap, b"anything"));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn compute_reports_unreadable_snapshot_and_equal_when_rebuild_matches() {
        let root = unique("compute");
        write(
            &root,
            "baseline/catalog.json",
            &json!({"items": [{"slug": "a", "title": "A", "doc_order": 1}]}).to_string(),
        );
        write(
            &root,
            "baseline/catalog-skeleton.json",
            &json!({"fixed_rows": [], "tail": []}).to_string(),
        );
        write(
            &root,
            "baseline/catalog-residual.json",
            &json!({"entries": []}).to_string(),
        );
        let snap = root.join("html/_catalog/s-contents.html");
        // 用空 skeleton/account 复算出的内容写回快照再比对
        let account = json!({"items": []});
        let skel = json!({"fixed_rows": [], "tail": []});
        let resid = json!({"entries": []});
        let expected = rebuild(&account, &skel, &resid);
        write(&root, "html/_catalog/s-contents.html", &expected);
        // 账源改为快照同名 → 同时点
        write(
            &root,
            "baseline/catalog.json",
            &json!({"source": "html/_catalog/s-contents.html", "items": []}).to_string(),
        );
        let v = compute(&root, &snap, None, None, None);
        assert_eq!(v["equal"], true, "{v}");
        let missing = root.join("html/_catalog/none-contents.html");
        let v = compute(&root, &missing, None, None, None);
        assert_eq!(v["equal"], false);
        assert!(v["error"].as_str().expect("error").contains("快照不可读"));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn zh_doc_from_lines_three_levels_match_common_py() {
        // 073-A3.1：对齐 test_common.py 的 TestZhDocFromLines。
        let lines: Vec<String> = [
            "* [先天与语言 and language (Fiona Cowie)](a/and-language.md)",
            "* [跨性别女性主义 trans feminism (T. A)](f/feminism-trans.md)",
            "* [音乐史（至1800） history of philosophy of music to 1800 (T. A)](h/hist-westphilmusic-to-1800.md)",
            "* [语言哲学 philosophy of language (S. A)](p/philosophy-language.md)",
            "* [伦理学 ethics (Ross)](e/ethics.md)",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();
        assert_eq!(
            zh_doc_from_lines(
                "abduction",
                "Abduction",
                &["* [统筹 abduction (I. Douven)](a/abduction.md)".to_string()]
            ),
            Some("a/abduction.md".to_string())
        );
        assert_eq!(zh_doc_from_lines("trans", "trans philosophy", &lines), None);
        assert_eq!(zh_doc_from_lines("music", "philosophy of", &lines), None);
        assert_eq!(
            zh_doc_from_lines(
                "solo",
                "quiet unique match",
                &["* [独条 quiet unique match (A. B)](q/quiet-match.md)".to_string()]
            ),
            Some("q/quiet-match.md".to_string())
        );
    }

    // ---- K2 覆盖率补测（2026-12-27）：G1–G5 合成夹具 + english_title/build_en_summary ----

    #[test]
    fn k2_parse_contents_and_unescape() {
        let raw = "<ul>
<li><a href=\"entries/abduction/\"><strong>Abduction</strong></a> (Douven)</li>
<li><a href=\"entries/abelard/\">Abelard — see Peter Abelard</a></li>
<li><a href=\"entries/x/\"><strong>X</strong></a> (A &amp; B)</li>
<li><a href=\"entries/x/\"><strong>X</strong></a> (A &amp; B)</li>
</ul>";
        let (main, alias, dup) = parse_contents(raw.as_bytes());
        assert_eq!(main.len(), 2);
        assert_eq!(main["abduction"]["title"], "Abduction");
        assert_eq!(main["abduction"]["authors"], "Douven");
        assert_eq!(main["x"]["authors"], "A & B");
        assert_eq!(alias.len(), 1);
        assert_eq!(alias[0]["alias"], "Abelard");
        assert_eq!(alias[0]["slug"], "abelard");
        assert_eq!(dup, vec!["x".to_string()]);
        assert_eq!(html_unescape("&amp; &#65; &#x42; &unknown;"), "& A B &unknown;");
    }

    #[test]
    fn k2_english_title_forms() {
        assert_eq!(
            english_title("阿伯拉尔 Abelard (A. B)").as_deref(),
            Some("Abelard (A. B)")
        );
        assert_eq!(english_title("Abduction 绑架").as_deref(), Some("Abduction"));
        assert_eq!(english_title("纯中文"), None);
        let star = english_title("*缩进 Abduction");
        assert_eq!(star.as_deref(), Some("*Abduction"));
    }

    #[test]
    fn k2_build_en_summary_and_g2() {
        let root = unique("g2");
        write(
            &root,
            "zh/SUMMARY.md",
            "## A\n* [阿伯拉尔 Abelard (A. B)](a/abelard.md)\n* [纯中文](a/only-cn.md)\n",
        );
        write(&root, "en/a/abelard.md", "# Abelard\n");
        let out = build_en_summary(&root).unwrap();
        assert!(out.starts_with("# Table of contents\n"));
        assert!(out.contains("## A"));
        assert!(out.contains("* [Abelard (A. B)](a/abelard.md)"));
        assert!(!out.contains("only-cn"));
        write(&root, "en/SUMMARY-en.md", &out);
        let v = g2(&root);
        assert_eq!(v["ok"], json!(true), "{v}");
        write(&root, "en/SUMMARY-en.md", "stale");
        assert_eq!(g2(&root)["ok"], json!(false));
        let empty = unique("g2-empty");
        write(&empty, "zh/SUMMARY.md", "## A\n");
        assert!(build_en_summary(&empty).is_err());
        assert_eq!(g2(&empty)["ok"], json!(false));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&empty);
    }

    #[test]
    fn k2_g4_mapping_and_extra() {
        let root = unique("g4");
        write(
            &root,
            "baseline/catalog.json",
            &json!({"items": [{"slug": "abelard", "title": "Abelard"}]}).to_string(),
        );
        write(&root, "zh/SUMMARY.md", "* [阿伯拉尔 Abelard (A. B)](a/abelard.md)\n");
        let v = g4(&root);
        assert_eq!(v["ok"], json!(true), "{v}");
        assert_eq!(v["unmapped_count"], json!(0));
        write(
            &root,
            "zh/SUMMARY.md",
            "* [阿伯拉尔 Abelard (A. B)](a/abelard.md)\n* [额外 Extra](x/extra.md)\n",
        );
        let v = g4(&root);
        assert_eq!(v["ok"], json!(false));
        assert_eq!(v["extra_count"], json!(1));
        write(&root, "zh/SUMMARY.md", "* [无链接](a/other.md)\n");
        let v = g4(&root);
        assert_eq!(v["unmapped_count"], json!(1));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn k2_g3_rebuild_matches_and_diff() {
        let root = unique("g3");
        let map = json!({
            "rows": [{"order": 1, "kind": "link", "path": "a/abelard.md", "text": "阿伯拉尔 Abelard (A. B)", "indent": 0}],
            "skeleton": {"fixed_rows": [], "tail": []}
        });
        write(&root, "baseline/mulu-map.json", &map.to_string());
        write(&root, "zh/SUMMARY.md", "* [阿伯拉尔 Abelard (A. B)](a/abelard.md)\n");
        write(&root, "zh/mu-lu-s.md", "* [阿伯拉尔 Abelard (A. B)](a/abelard.md)");
        let v = g3(&root);
        assert_eq!(v["ok"], json!(true), "{v}");
        write(&root, "zh/mu-lu-s.md", "* [错字](a/abelard.md)");
        let v = g3(&root);
        assert_eq!(v["ok"], json!(false));
        assert!(v.get("first_diff_line").is_some());
        let missing = unique("g3-missing");
        assert_eq!(g3(&missing)["ok"], json!(false));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&missing);
    }

    #[test]
    fn k2_g5_compares_baseline_and_account() {
        let root = unique("g5");
        write(
            &root,
            "html/_catalog/20261227T000000Z-contents.html",
            "<ul>\n<li><a href=\"entries/abduction/\"><strong>Abduction</strong></a> (Douven)</li>\n</ul>",
        );
        write(
            &root,
            ".github/sep-baseline/official-snapshot.json",
            &json!({"fetched_at": "2026-12-27", "main": {"abduction": {"title": "Abduction", "authors": "Douven"}}, "alias": []}).to_string(),
        );
        write(
            &root,
            "baseline/catalog.json",
            &json!({"items": [{"slug": "abduction", "title": "Abduction", "authors": "Douven"}]}).to_string(),
        );
        let v = g5(&root);
        assert_eq!(v["ok"], json!(true), "{v}");
        write(
            &root,
            ".github/sep-baseline/official-snapshot.json",
            &json!({"fetched_at": "2026-12-27", "main": {"abduction": {"title": "Other", "authors": "Douven"}}, "alias": []}).to_string(),
        );
        let v = g5(&root);
        assert_eq!(v["ok"], json!(false));
        assert_eq!(v["title_changed"], json!(["abduction"]));
        let empty = unique("g5-empty");
        write(&empty, "html/_catalog/keep.txt", "x");
        assert_eq!(g5(&empty)["ok"], json!(false));
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&empty);
    }

    #[test]
    fn k2_g1_and_run_on_synthetic_root() {
        let root = unique("g1");
        // 旧快照链：OLD_SNAP + OLD_ACCOUNT/OLD_SKEL/OLD_RESID，rebuild=空串。
        write(
            &root,
            "specs/054-catalog-network-replay/results/catalog-20261027.json",
            "{\"items\": []}",
        );
        write(
            &root,
            "specs/054-catalog-network-replay/results/catalog-skeleton-20261027.json",
            "{\"fixed_rows\": [], \"tail\": []}",
        );
        write(
            &root,
            "specs/054-catalog-network-replay/results/catalog-residual-20261027.json",
            "{\"entries\": []}",
        );
        write(&root, "html/_catalog/20261027T171130Z-contents.html", "");
        // 最新快照：account 一条 item，rebuild 出 render_event。
        let account = json!({"items": [{"slug": "a", "title": "A", "authors": "X", "doc_order": 1}]});
        write(&root, "baseline/catalog.json", &account.to_string());
        write(
            &root,
            "baseline/catalog-skeleton.json",
            "{\"fixed_rows\": [], \"tail\": []}",
        );
        write(&root, "baseline/catalog-residual.json", "{\"entries\": []}");
        let rebuilt = rebuild(
            &account,
            &json!({"fixed_rows": [], "tail": []}),
            &json!({"entries": []}),
        );
        write(&root, "html/_catalog/20261227T000000Z-contents.html", &rebuilt);
        let v = g1(&root);
        assert_eq!(v["ok"], json!(true), "{v}");
        let env = run(&root);
        assert_eq!(env.data["gates"].as_array().unwrap().len(), 5);
        // 删除 latest → g1 应红
        let _ = fs::remove_file(root.join("html/_catalog/20261227T000000Z-contents.html"));
        let v = g1(&root);
        assert_eq!(v["ok"], json!(false));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn k2_summary_links_and_events() {
        let root = unique("sl");
        write(&root, "zh/SUMMARY.md", "* [A](a/a.md)\n* [A](a/a.md)\n");
        let m = summary_links(&root.join("zh/SUMMARY.md")).unwrap();
        assert_eq!(m["zh/a/a.md"], "A");
        write(&root, "zh/SUMMARY.md", "* [A](a/a.md)\n* [B](a/a.md)\n");
        assert!(summary_links(&root.join("zh/SUMMARY.md")).is_err());
        let evs = events_from_account(&json!({
            "items": [{"slug": "a", "doc_order": 2}],
            "alias_rows": [{"slug": "b", "doc_order": 1}],
            "cluster_mothers": [{"slug": "c", "doc_order": 3}]
        }));
        assert_eq!(
            evs.iter().map(|e| e["slug"].as_str().unwrap()).collect::<Vec<_>>(),
            vec!["b", "a", "c"]
        );
        let _ = fs::remove_dir_all(&root);
    }
}
