//! 1.1 目录链：目录四方重放五门（自 `tools/check_catalog_network.py --gate` 迁移）。
//!
//! G1 装配等值（最新＋旧钉存快照）、G2 en-SUMMARY 重放、G3 mu-lu 重放、
//! G4 目录↔SUMMARY 对账、G5 官方基线快照。判官只读，不写任何账。

use crate::rebuild_catalog;
use crate::{Diagnostic, Envelope, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION};
use regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::LazyLock;

const MULU: &str = "zh/mu-lu-s.md";
const SUMMARY: &str = "zh/SUMMARY.md";
const MAP_PATH: &str = "baseline/mulu-map.json";
const VERDICT: &str = "specs/001-sep-sync-pipeline/catalog-verdict.json";
const OLD_SNAP: &str = "20261027T171130Z-contents.html";
const OLD_ACCOUNT: &str = "specs/054-catalog-network-replay/results/catalog-20261027.json";
const OLD_SKEL: &str = "specs/054-catalog-network-replay/results/catalog-skeleton-20261027.json";
const OLD_RESID: &str = "specs/054-catalog-network-replay/results/catalog-residual-20261027.json";

static LINK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*)\*\s\[(.+)\]\(([^)]+)\)\s*$").unwrap());
static SUMMARY_SLUG_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:zh/)?[a-z0-9]/[A-Za-z0-9][A-Za-z0-9.\-]*\.md$").unwrap()
});
static LINE_LINK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\]\(([^)]+)\)").unwrap());
static WORD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z]+").unwrap());

fn read_text(root: &Path, rel: &str) -> Result<String, String> {
    let path = root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    std::fs::read_to_string(&path).map_err(|e| format!("读 {} 失败: {e}", path.display()))
}

fn read_json(root: &Path, rel: &str) -> Result<Value, String> {
    let text = read_text(root, rel)?;
    serde_json::from_str(&text).map_err(|e| format!("{} 非法 JSON: {e}", rel))
}

fn normalize_key(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("../") {
        rest.to_string()
    } else if path.starts_with("zh/") {
        path.to_string()
    } else {
        format!("zh/{path}")
    }
}

fn unescape_md(s: &str) -> String {
    s.replace("\\[", "[")
        .replace("\\]", "]")
        .replace("\\*", "*")
}

/// SUMMARY 的 link 行：路径 → 链接文字（重复路径文字不一致时报错）。
fn summary_path_text(root: &Path) -> Result<HashMap<String, String>, String> {
    let text = read_text(root, SUMMARY)?;
    let mut out = HashMap::new();
    for ln in text.split('\n') {
        let Some(c) = LINK_RE.captures(ln) else {
            continue;
        };
        let path = c.get(3).map_or("", |m| m.as_str());
        let key = normalize_key(path);
        let title = c.get(2).map_or("", |m| m.as_str()).to_string();
        if let Some(prev) = out.get(&key)
            && prev != &title
        {
            return Err(format!("SUMMARY path 重复且文字不一致: {path}"));
        }
        out.entry(key).or_insert(title);
    }
    Ok(out)
}

/// G3：mulu-map ⊕ SUMMARY → 重建 mu-lu-s.md，逐行全等（另做文字跟随断言）。
fn replay_mulu(root: &Path) -> Result<String, String> {
    let doc = read_json(root, MAP_PATH)?;
    let spt = summary_path_text(root)?;
    let mut fixed: HashMap<i64, Vec<String>> = HashMap::new();
    if let Some(rows) = doc["skeleton"]["fixed_rows"].as_array() {
        for row in rows {
            let Some(arr) = row.as_array() else {
                continue;
            };
            let order = arr.first().and_then(|x| x.as_i64()).unwrap_or(0);
            let text = arr
                .get(1)
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            fixed.entry(order).or_default().push(text);
        }
    }
    let mut out: Vec<String> = Vec::new();
    if let Some(rows) = doc["rows"].as_array() {
        for row in rows {
            let order = row["order"].as_i64().unwrap_or(0);
            if let Some(lines) = fixed.get(&order) {
                out.extend(lines.iter().cloned());
            }
            let indent = " ".repeat(row["indent"].as_u64().unwrap_or(0) as usize);
            if row["kind"].as_str() == Some("link") {
                let path = row["path"].as_str().unwrap_or("");
                let key = normalize_key(path);
                let Some(text) = spt.get(&key) else {
                    return Err(format!("SUMMARY 缺 mu-lu-s 链接路径: {path}"));
                };
                let map_text = row["text"].as_str().unwrap_or("");
                if unescape_md(map_text) != unescape_md(text) {
                    return Err(format!(
                        "mu-lu-s 文字未跟随 SUMMARY: {path}（map={map_text} summary={text}）"
                    ));
                }
                out.push(format!("{indent}* [{map_text}]({path})"));
            } else {
                out.push(format!(
                    "{indent}* \\*{}",
                    row["text"].as_str().unwrap_or("")
                ));
            }
        }
    }
    if let Some(tail) = doc["skeleton"]["tail"].as_array() {
        out.extend(
            tail.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string())),
        );
    }
    Ok(out.join("\n"))
}

fn g3(root: &Path) -> Value {
    let rebuilt = match replay_mulu(root) {
        Ok(v) => v,
        Err(err) => return json!({"gate": "G3", "ok": false, "error": err}),
    };
    let orig = match read_text(root, MULU) {
        Ok(v) => v,
        Err(err) => return json!({"gate": "G3", "ok": false, "error": err}),
    };
    if rebuilt == orig {
        return json!({"gate": "G3", "ok": true});
    }
    let a: Vec<&str> = rebuilt.split('\n').collect();
    let b: Vec<&str> = orig.split('\n').collect();
    let mut detail = json!({ "line_counts": [a.len(), b.len()] });
    for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
        if x != y {
            detail = json!({
                "first_diff_line": i + 1,
                "rebuilt": x.chars().take(120).collect::<String>(),
                "orig": y.chars().take(120).collect::<String>(),
                "line_counts": [a.len(), b.len()],
            });
            break;
        }
    }
    let mut v = json!({"gate": "G3", "ok": false});
    if let Some(obj) = v.as_object_mut()
        && let Some(d) = detail.as_object()
    {
        for (k, val) in d {
            obj.insert(k.clone(), val.clone());
        }
    }
    v
}

/// find_zh_doc 的纯函数核（与 `tools/common.py zh_doc_from_lines` 三级匹配等价）。
fn find_zh_doc(slug: &str, title_en: Option<&str>, text: &str, lines: &[&str]) -> Option<String> {
    let first = slug.chars().next()?;
    let exact = format!("]({first}/{slug}.md)");
    if let Some(pos) = text.find(&exact) {
        let start = text[..pos].rfind('[').map(|i| i + 1).unwrap_or(0);
        let end = pos + 2 + first.len_utf8() + slug.len() + 3;
        if end <= text.len() {
            let path = &text[start..end];
            if !path.to_lowercase().contains("-see-") {
                return Some(path.to_string());
            }
        }
    }
    let slug_file = format!("{}.md", slug.to_lowercase());
    let mut cands: Vec<String> = Vec::new();
    for line in lines {
        let Some(m) = LINE_LINK_RE.captures(line) else {
            continue;
        };
        let path = m.get(1).map_or("", |x| x.as_str());
        let link_text = &line[..m.get(0).map_or(0, |x| x.start())];
        if path.to_lowercase().contains("-see-") || link_text.to_lowercase().contains("-see-") {
            continue;
        }
        if path.rsplit('/').next().unwrap_or("").to_lowercase() == slug_file {
            cands.push(path.to_string());
        }
    }
    if !cands.is_empty() {
        cands.sort_by_key(|p| p.len());
        return cands.first().cloned();
    }
    if let Some(title) = title_en {
        let words: Vec<String> = WORD_RE
            .find_iter(title)
            .map(|m| m.as_str().to_lowercase())
            .filter(|w| w.len() > 1)
            .collect();
        if words.len() >= 2 {
            let phrase = words
                .iter()
                .map(|w| regex::escape(w))
                .collect::<Vec<_>>()
                .join(r"\s+");
            let re = Regex::new(&format!(r"\b{phrase}\b")).ok()?;
            let mut hits: Vec<String> = Vec::new();
            for line in lines {
                let Some(m) = LINE_LINK_RE.captures(line) else {
                    continue;
                };
                let path = m.get(1).map_or("", |x| x.as_str());
                let link_text = &line[..m.get(0).map_or(0, |x| x.start())];
                if path.to_lowercase().contains("-see-") || link_text.to_lowercase().contains("-see-") {
                    continue;
                }
                let hay = format!("{link_text} {}", path.replace('/', " ")).to_lowercase();
                if re.is_match(&hay) {
                    hits.push(path.to_string());
                }
            }
            let uniq: BTreeSet<String> = hits.into_iter().collect();
            if uniq.len() == 1 {
                return uniq.into_iter().next();
            }
        }
    }
    None
}

fn g4(root: &Path) -> Value {
    let account = match read_json(root, "baseline/catalog.json") {
        Ok(v) => v,
        Err(err) => return json!({"gate": "G4", "ok": false, "error": err}),
    };
    let items = account["items"].as_array().cloned().unwrap_or_default();
    let summary_text = read_text(root, SUMMARY).unwrap_or_default();
    let lines: Vec<&str> = summary_text.split('\n').collect();
    let mut up: Vec<(String, String)> = Vec::new();
    for it in &items {
        let slug = it["slug"].as_str().unwrap_or("").to_string();
        let title = it["title"].as_str().unwrap_or("").to_string();
        up.push((slug, title));
    }
    let unmapped: Vec<String> = up
        .iter()
        .filter(|(slug, title)| find_zh_doc(slug, Some(title), &summary_text, &lines).is_none())
        .map(|(slug, _)| slug.clone())
        .collect();
    let mut slugs_in_summary: BTreeSet<String> = BTreeSet::new();
    for line in &lines {
        let Some(m) = LINK_RE.captures(line) else {
            continue;
        };
        let p = m.get(3).map_or("", |x| x.as_str());
        if !SUMMARY_SLUG_RE.is_match(p) {
            continue;
        }
        let slug = p
            .rsplit('/')
            .next()
            .unwrap_or("")
            .trim_end_matches(".md")
            .to_string();
        if !slug.to_lowercase().contains("-see-") {
            slugs_in_summary.insert(slug);
        }
    }
    let mut suspended: BTreeSet<String> = BTreeSet::new();
    if let Ok(vd) = read_json(root, VERDICT)
        && let Some(rows) = vd["remove"].as_array()
    {
        for r in rows {
            let path = r["path"].as_str().unwrap_or("");
            let base = path.rsplit('/').next().unwrap_or(path);
            let stem = base.split('.').next().unwrap_or(base);
            suspended.insert(stem.to_string());
        }
    }
    let up_set: BTreeSet<String> = up.iter().map(|(s, _)| s.clone()).collect();
    let extra: Vec<String> = slugs_in_summary
        .difference(&up_set)
        .filter(|s| !suspended.contains(*s))
        .cloned()
        .collect();
    let ok = unmapped.is_empty() && extra.is_empty();
    json!({
        "gate": "G4",
        "ok": ok,
        "upstream": up.len(),
        "unmapped": unmapped.iter().take(10).cloned().collect::<Vec<_>>(),
        "unmapped_count": unmapped.len(),
        "extra": extra.iter().take(10).cloned().collect::<Vec<_>>(),
        "extra_count": extra.len(),
        "suspended": suspended.into_iter().collect::<Vec<_>>(),
    })
}

fn value_str<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(|x| x.as_str())
}

fn g5(root: &Path) -> Value {
    let (snap, main_new, alias_new, dup) = match crate::catalog_snapshot::latest_parsed(root) {
        Ok(v) => v,
        Err(err) => return json!({"gate": "G5", "ok": false, "error": err}),
    };
    let base = match read_json(root, ".github/sep-baseline/official-snapshot.json") {
        Ok(v) => v,
        Err(err) => return json!({"gate": "G5", "ok": false, "error": err}),
    };
    let account = match read_json(root, "baseline/catalog.json") {
        Ok(v) => v,
        Err(err) => return json!({"gate": "G5", "ok": false, "error": err}),
    };
    let bm: Map<String, Value> = base["main"].as_object().cloned().unwrap_or_default();
    let ba: Vec<Value> = base["alias"].as_array().cloned().unwrap_or_default();
    let mut am: Map<String, Value> = Map::new();
    if let Some(items) = account["items"].as_array() {
        for it in items {
            let alias_of = it.get("alias_of").map(|v| {
                v.as_str().map(|s| !s.is_empty()).unwrap_or_else(|| v.as_bool().unwrap_or(false))
            });
            if alias_of == Some(true) {
                continue;
            }
            if let Some(slug) = value_str(it, "slug") {
                am.insert(slug.to_string(), json!({
                    "title": it.get("title").cloned().unwrap_or(Value::Null),
                    "authors": it.get("authors").cloned().unwrap_or(Value::Null),
                }));
            }
        }
    }
    let b_alias: BTreeSet<(String, String)> = ba
        .iter()
        .map(|x| {
            (
                value_str(x, "alias").unwrap_or("").to_string(),
                value_str(x, "slug").unwrap_or("").to_string(),
            )
        })
        .collect();
    let n_alias: BTreeSet<(String, String)> = alias_new
        .iter()
        .map(|x| {
            (
                value_str(x, "alias").unwrap_or("").to_string(),
                value_str(x, "slug").unwrap_or("").to_string(),
            )
        })
        .collect();
    let main_old: BTreeSet<String> = bm.keys().cloned().collect();
    let main_new_set: BTreeSet<String> = main_new.keys().cloned().collect();
    let account_set: BTreeSet<String> = am.keys().cloned().collect();
    let title_chg: Vec<String> = bm
        .keys()
        .filter(|s| main_new.contains_key(*s))
        .filter(|s| {
            bm[*s].get("title").and_then(|x| x.as_str())
                != main_new[*s].get("title").and_then(|x| x.as_str())
        })
        .cloned()
        .collect();
    let auth_chg: Vec<String> = bm
        .keys()
        .filter(|s| main_new.contains_key(*s))
        .filter(|s| {
            bm[*s].get("authors").and_then(|x| x.as_str())
                != main_new[*s].get("authors").and_then(|x| x.as_str())
        })
        .cloned()
        .collect();
    let acct_chg: Vec<String> = am
        .keys()
        .filter(|s| bm.contains_key(*s))
        .filter(|s| {
            am[*s].get("title").and_then(|x| x.as_str())
                != bm[*s].get("title").and_then(|x| x.as_str())
                || am[*s].get("authors").and_then(|x| x.as_str())
                    != bm[*s].get("authors").and_then(|x| x.as_str())
        })
        .cloned()
        .collect();
    let ok = main_old == main_new_set
        && account_set == main_old
        && b_alias == n_alias
        && title_chg.is_empty()
        && auth_chg.is_empty()
        && acct_chg.is_empty()
        && dup.is_empty();
    json!({
        "gate": "G5",
        "ok": ok,
        "snapshot": snap.file_name().map_or("", |x| x.to_str().unwrap_or("")),
        "baseline_fetched_at": base.get("fetched_at").cloned().unwrap_or(Value::Null),
        "main_old": bm.len(),
        "main_new": main_new.len(),
        "account": am.len(),
        "main_added": main_new_set.difference(&main_old).take(10).cloned().collect::<Vec<_>>(),
        "main_removed": main_old.difference(&main_new_set).take(10).cloned().collect::<Vec<_>>(),
        "alias_added": n_alias.difference(&b_alias).take(10).cloned().collect::<Vec<_>>(),
        "alias_removed": b_alias.difference(&n_alias).take(10).cloned().collect::<Vec<_>>(),
        "title_changed": title_chg.iter().take(10).cloned().collect::<Vec<_>>(),
        "authors_changed": auth_chg.iter().take(10).cloned().collect::<Vec<_>>(),
        "account_mismatch": acct_chg.iter().take(10).cloned().collect::<Vec<_>>(),
        "duplicates": dup.iter().take(10).cloned().collect::<Vec<_>>(),
    })
}

fn g1(root: &Path) -> Value {
    let latest = rebuild_catalog::check_paths(root, None, None, None, None);
    let old = rebuild_catalog::check_paths(
        root,
        Some(OLD_SNAP),
        Some(OLD_ACCOUNT),
        Some(OLD_SKEL),
        Some(OLD_RESID),
    );
    let mut checks = Vec::new();
    for (tag, env) in [("latest", latest), ("20261027", old)] {
        let mut v = env.data.clone();
        if !v.is_object() {
            v = json!({});
        }
        let equal = v.get("equal").and_then(|x| x.as_bool()).unwrap_or(false);
        if let Some(obj) = v.as_object_mut() {
            obj.insert("tag".into(), json!(tag));
            obj.insert("ok".into(), json!(equal));
        }
        checks.push(v);
    }
    let ok = checks
        .iter()
        .all(|c| c.get("ok").and_then(|x| x.as_bool()).unwrap_or(false));
    json!({"gate": "G1", "ok": ok, "checks": checks})
}

fn g2(root: &Path) -> Value {
    let env = crate::yuanwen::write_summary(root, false);
    let matches = env
        .data
        .get("matches")
        .and_then(|x| x.as_bool())
        .unwrap_or(false);
    let detail = if matches {
        "en/SUMMARY.md 与 zh/SUMMARY.md 重放一致".to_string()
    } else {
        "en/SUMMARY.md 与重放结果不一致".to_string()
    };
    json!({"gate": "G2", "ok": matches, "detail": detail})
}

fn gate(root: &Path) -> Envelope {
    let results = vec![g1(root), g2(root), g3(root), g4(root), g5(root)];
    let ok = results
        .iter()
        .all(|r| r.get("ok").and_then(|x| x.as_bool()).unwrap_or(false));
    let code = if ok { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("check.catalog-network", code).with_data(json!({
        "ok": ok,
        "gates": results,
    }))
}

pub fn run(root: &Path, gate_only: bool) -> Envelope {
    if !gate_only {
        return Envelope::new("check.catalog-network", EXIT_INPUT_MISSING).with_errors(vec![
            Diagnostic::error("E_INPUT", "需 --gate（--build-mulu 尚未迁移）"),
        ]);
    }
    gate(root)
}
