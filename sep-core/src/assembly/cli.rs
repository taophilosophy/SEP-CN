//! B3 装配链 CLI（`reassemble.py`／`page_assemble.py` 的 `sep` 等价入口）。
//!
//! 只读判官：不写 `en/`、`baseline`（`--build` 除外，写补集池）。

use crate::assembly::page::Library;
use crate::assembly::reassemble;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use rayon::prelude::*;

const TRIAL: [&str; 15] = [
    "leucippus",
    "david",
    "elias",
    "peirce-benjamin",
    "evolution",
    "reism",
    "holes",
    "lady-masham",
    "richard-sophister",
    "cockburn",
    "penbygull",
    "crathorn",
    "incommensurability",
    "abelard",
    "bayes-theorem",
];

static META_TITLE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<meta name="citation_title" content="([^"]*)""#).unwrap());
static META_AUTHOR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<meta name="citation_author" content="([^"]*)""#).unwrap());

fn read_text(path: &Path) -> Result<String, String> {
    let s = std::fs::read_to_string(path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    Ok(s.strip_prefix('\u{feff}').unwrap_or(&s).to_string())
}

fn load_baseline(root: &Path) -> Result<HashMap<String, Value>, String> {
    let text = read_text(&root.join("baseline").join("entries.json"))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("baseline/entries.json 非法：{e}"))?;
    let mut out = HashMap::new();
    for r in v.get("entries").and_then(|x| x.as_array()).into_iter().flatten() {
        if let Some(slug) = r.get("slug").and_then(|x| x.as_str()) {
            out.insert(slug.to_string(), r.clone());
        }
    }
    Ok(out)
}

fn first_diff(md0: &str, md2: &str) -> Value {
    let a: Vec<char> = md0.chars().collect();
    let b: Vec<char> = md2.chars().collect();
    let mut pre = 0usize;
    while pre < a.len().min(b.len()) && a[pre] == b[pre] {
        pre += 1;
    }
    let mut suf = 0usize;
    while suf < a.len().min(b.len()) - pre && a[a.len() - 1 - suf] == b[b.len() - 1 - suf] {
        suf += 1;
    }
    let slice = |v: &[char]| -> String {
        let start = pre.saturating_sub(60);
        let end = (v.len() + 60 - suf).min(v.len());
        let seg: Vec<char> = v[start..end.max(start)].to_vec();
        let take = seg.len().saturating_sub(140);
        seg[take..].iter().collect()
    };
    json!({"op": "replace", "md": slice(&a), "asm": slice(&b)})
}

fn judge_slug(
    root: &Path,
    slug: &str,
    baseline: &HashMap<String, Value>,
    patches: &HashMap<String, Vec<crate::yuanwen::patches::Patch>>,
) -> Value {
    let Some(rec) = baseline.get(slug) else {
        return json!({"slug": slug, "ok": false, "skipped": "not in baseline"});
    };
    let md_rel = rec
        .get("yuanwen")
        .and_then(|y| y.get("md"))
        .and_then(|m| m.as_str())
        .unwrap_or("");
    if md_rel.is_empty() {
        return json!({"slug": slug, "ok": false, "skipped": "no yuanwen md"});
    }
    let md_path = root.join(md_rel);
    let en_idx = root.join("html").join(slug).join("index.html");
    if !en_idx.exists() {
        return json!({"slug": slug, "ok": false, "skipped": "no en package"});
    }
    if !md_path.exists() {
        return json!({"slug": slug, "ok": false, "skipped": "no yuanwen md"});
    }
    let html0 = match read_text(&en_idx) {
        Ok(v) => v,
        Err(e) => return json!({"slug": slug, "ok": false, "skipped": format!("error: {e}")}),
    };
    let md0 = match read_text(&md_path) {
        Ok(v) => v.trim_end_matches('\n').to_string(),
        Err(e) => return json!({"slug": slug, "ok": false, "skipped": format!("error: {e}")}),
    };
    let html1 = match crate::yuanwen::patches::apply(patches, slug, html0, "index.html") {
        Ok(v) => v,
        Err(e) => return json!({"slug": slug, "ok": false, "skipped": format!("patch: {e}")}),
    };
    let title = META_TITLE_RE
        .captures(&html1)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
        .unwrap_or_else(|| slug.to_string());
    let authors: Vec<String> = META_AUTHOR_RE
        .captures_iter(&html1)
        .filter_map(|c| c.get(1))
        .map(|m| crate::html_entities::unescape(m.as_str()))
        .collect();
    let notes_path = root.join("en").join(slug).join("notes.html");
    let notes_html = if notes_path.exists() {
        let raw = match read_text(&notes_path) {
            Ok(v) => v,
            Err(e) => {
                return json!({"slug": slug, "ok": false, "skipped": format!("patch(notes): {e}")});
            }
        };
        match crate::yuanwen::patches::apply(patches, slug, raw, "notes.html") {
            Ok(v) => Some(v),
            Err(e) => {
                return json!({"slug": slug, "ok": false, "skipped": format!("patch(notes): {e}")});
            }
        }
    } else {
        None
    };
    let article_r = reassemble::reassemble_article(&md0, &authors, None);
    let pr = crate::parser::parse_entry(&article_r);
    let sections = pr.get("blocks").and_then(|b| b.as_array()).is_some_and(|blocks| {
        blocks.iter().any(|b| {
            b.get("type")
                .and_then(|t| t.as_str())
                .is_some_and(|t| t.starts_with('h'))
        })
    });
    let md2 = reassemble::convert_from_parts(slug, &title, &authors, &article_r, notes_html.as_deref());
    let ok = md2 == md0;
    let mut res = Map::new();
    res.insert("slug".into(), json!(slug));
    res.insert("ok".into(), json!(ok));
    res.insert("md_len".into(), json!(md0.chars().count()));
    res.insert("b0_mini".into(), json!({"sections": sections, "parses": true}));
    if !ok {
        res.insert("first_diff".into(), first_diff(&md0, &md2));
    }
    Value::Object(res)
}

fn selftest(root: &Path, baseline: &HashMap<String, Value>) -> Envelope {
    let slug = "leucippus";
    let Some(rec) = baseline.get(slug) else {
        return Envelope::new("assemble.roundtrip", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_ASSEMBLE", "baseline 缺 leucippus")]);
    };
    let md_rel = rec
        .get("yuanwen")
        .and_then(|y| y.get("md"))
        .and_then(|m| m.as_str())
        .unwrap_or("");
    let md0 = match read_text(&root.join(md_rel)) {
        Ok(v) => v.trim_end_matches('\n').to_string(),
        Err(e) => {
            return Envelope::new("assemble.roundtrip", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_ASSEMBLE", e)]);
        }
    };
    let lines: Vec<&str> = md0.split('\n').collect();
    let idx = lines
        .iter()
        .enumerate()
        .position(|(i, ln)| i > 3 && !ln.trim().is_empty() && !crate::assembly::reassemble::is_block_start(ln));
    let Some(idx) = idx else {
        return Envelope::new("assemble.roundtrip", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_ASSEMBLE", "找不到可删正文段")]);
    };
    let mut kept: Vec<&str> = lines.clone();
    kept.remove(idx);
    let bad = kept.join("\n");
    let html0 = match read_text(&root.join("html").join(slug).join("index.html")) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("assemble.roundtrip", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_ASSEMBLE", e)]);
        }
    };
    let authors: Vec<String> = META_AUTHOR_RE
        .captures_iter(&html0)
        .filter_map(|c| c.get(1))
        .map(|m| crate::html_entities::unescape(m.as_str()))
        .collect();
    let title = META_TITLE_RE
        .captures(&html0)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
        .unwrap_or_else(|| slug.to_string());
    let article_r = reassemble::reassemble_article(&bad, &authors, None);
    let md2 = reassemble::convert_from_parts(slug, &title, &authors, &article_r, None);
    let ok = md2 != bad;
    let data = json!({
        "schema": "sep-cn-b31-selftest/1",
        "selftest": {"ok": ok, "slug": slug},
    });
    Envelope::new("assemble.roundtrip", if ok { EXIT_OK } else { EXIT_INPUT_MISSING }).with_data(data)
}

fn write_json(path: &Path, payload: &Value) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("建 {} 失败：{e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(payload).map_err(|e| e.to_string())?;
    std::fs::write(path, format!("{text}\n")).map_err(|e| format!("写 {} 失败：{e}", path.display()))
}

/// B3.1 往返不动点判官（`reassemble.py` 主程序同式）。
pub fn roundtrip(root: &Path, slugs: &[String], all: bool, selftest_flag: bool, out: Option<&Path>) -> Envelope {
    let baseline = match load_baseline(root) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("assemble.roundtrip", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_ASSEMBLE", e)]);
        }
    };
    if selftest_flag {
        return selftest(root, &baseline);
    }
    let patches = match crate::yuanwen::patches::load(root) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("assemble.roundtrip", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_ASSEMBLE", e)]);
        }
    };
    let list: Vec<String> = if all {
        let mut keys: Vec<String> = baseline.keys().cloned().collect();
        keys.sort();
        keys
    } else if slugs.is_empty() {
        TRIAL.iter().map(|s| s.to_string()).collect()
    } else {
        slugs.to_vec()
    };
    let done = AtomicUsize::new(0);
    let total = list.len();
    let entries: Vec<Value> = list
        .par_iter()
        .map(|slug| {
            let t0 = Instant::now();
            let mut r = judge_slug(root, slug, &baseline, &patches);
            let dt = t0.elapsed();
            r["sec"] = json!((dt.as_secs_f64() * 1000.0).round() / 1000.0);
            if dt.as_secs_f64() > 5.0 {
                eprintln!("[assemble] 慢件 {:.1}s {slug}", dt.as_secs_f64());
            }
            let k = done.fetch_add(1, Ordering::Relaxed) + 1;
            if all && k.is_multiple_of(50) {
                eprintln!("[assemble] {k}/{total}");
            }
            r
        })
        .collect();
    let (mut n_ok, mut n_fail, mut n_skip) = (0usize, 0usize, 0usize);
    for r in &entries {
        if r.get("skipped").is_some_and(|v| !v.is_null()) {
            n_skip += 1;
        } else if r.get("ok").and_then(|v| v.as_bool()).unwrap_or(false) {
            n_ok += 1;
        } else {
            n_fail += 1;
        }
    }
    let payload = json!({
        "schema": "sep-cn-b31-assembly/1",
        "generated_by": "sep assemble roundtrip",
        "total": entries.len(),
        "ok": n_ok,
        "fail": n_fail,
        "skipped": n_skip,
        "entries": entries,
    });
    let out_path = out
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| root.join("specs/053-en-template-audit/results/assembly-trial.json"));
    if let Err(e) = write_json(&out_path, &payload) {
        return Envelope::new("assemble.roundtrip", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_ASSEMBLE", e)]);
    }
    Envelope::new("assemble.roundtrip", if n_fail == 0 { EXIT_OK } else { EXIT_VIOLATION }).with_data(json!({
        "total": payload["total"].clone(),
        "ok": n_ok,
        "fail": n_fail,
        "skipped": n_skip,
        "out": out_path.to_string_lossy(),
    }))
}

/// B3.2 页面级判定（`page_assemble.py` 主程序同式）。
pub fn page(root: &Path, slugs: &[String], all: bool, build: bool, dry: bool, out: Option<&Path>) -> Envelope {
    let lib = match Library::new(root) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("assemble.page", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_ASSEMBLE", e)]);
        }
    };
    let list: Vec<String> = if all {
        let mut keys: Vec<String> = lib.recs.keys().cloned().collect();
        keys.sort();
        keys
    } else {
        slugs.to_vec()
    };
    let entries: Vec<Value> = list
        .par_iter()
        .map(|slug| {
            if build {
                match lib.build_pool(slug, dry) {
                    Ok(v) => v,
                    Err(e) => json!({"slug": slug, "status": "gap", "why": format!("error: {e}")}),
                }
            } else {
                lib.judge(slug)
            }
        })
        .collect();
    let mut counts: HashMap<String, usize> = HashMap::new();
    let (mut tot_page, mut tot_pool) = (0usize, 0usize);
    for r in &entries {
        let status = r.get("status").and_then(|v| v.as_str()).unwrap_or("gap").to_string();
        *counts.entry(status).or_insert(0) += 1;
        tot_page += r.get("page_len").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        tot_pool += r.get("pool_bytes").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    }
    let counts_json: Map<String, Value> = counts.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
    let payload = json!({
        "schema": "sep-cn-b32-page/2",
        "generated_by": "sep assemble page",
        "mode": if build { "build-pool" } else { "judge" },
        "total": entries.len(),
        "counts": counts_json,
        "page_bytes": tot_page,
        "pool_bytes": tot_pool,
        "entries": entries,
    });
    let out_path = out
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| root.join("specs/053-en-template-audit/results/page-scan.json"));
    if let Err(e) = write_json(&out_path, &payload) {
        return Envelope::new("assemble.page", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_ASSEMBLE", e)]);
    }
    let gap = counts.get("gap").copied().unwrap_or(0);
    Envelope::new("assemble.page", if gap == 0 { EXIT_OK } else { EXIT_VIOLATION }).with_data(json!({
        "total": payload["total"].clone(),
        "counts": payload["counts"].clone(),
        "page_bytes": tot_page,
        "pool_bytes": tot_pool,
        "out": out_path.to_string_lossy(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-asmcli-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn read_text_strips_bom() {
        let root = unique("bom");
        fs::create_dir_all(&root).expect("dir");
        fs::write(root.join("bom.txt"), "\u{feff}hello").expect("write");
        assert_eq!(read_text(&root.join("bom.txt")).expect("read"), "hello");
        assert!(read_text(&root.join("missing.txt")).is_err());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn load_baseline_indexes_entries_by_slug() {
        let root = unique("baseline");
        fs::create_dir_all(root.join("baseline")).expect("dir");
        fs::write(
            root.join("baseline/entries.json"),
            json!({"entries": [{"slug": "a", "yuanwen": {"md": "yuanwen/a.md"}}, {"noslug": true}]}).to_string(),
        )
        .expect("write");
        let map = load_baseline(&root).expect("baseline");
        assert_eq!(map.len(), 1);
        assert!(map.contains_key("a"));
        fs::write(root.join("baseline/entries.json"), "not json").expect("bad");
        assert!(load_baseline(&root).is_err());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn first_diff_reports_context_window() {
        let md0 = "header\n\n第一段相同。\n\n原文甲。\n\n结尾。\n";
        let md2 = "header\n\n第一段相同。\n\n组装乙。\n\n结尾。\n";
        let d = first_diff(md0, md2);
        assert_eq!(d["op"], "replace");
        assert!(d["md"].as_str().expect("md").contains("原文甲"));
        assert!(d["asm"].as_str().expect("asm").contains("组装乙"));
    }

    #[test]
    fn write_json_creates_parent_and_trailing_newline() {
        let root = unique("wjson");
        let p = root.join("deep/nested/out.json");
        write_json(&p, &json!({"a": 1})).expect("write");
        let text = fs::read_to_string(&p).expect("read");
        assert!(text.ends_with('\n'));
        assert_eq!(serde_json::from_str::<Value>(&text).expect("json")["a"], 1);
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
