#![allow(clippy::collapsible_if, clippy::too_many_arguments)]
//! 词条包抓取与台账（064 T072/T074；`tools/fetch_entry.py` 移植）。
//! 双账语义（ADR-0045）：上游与钉一致不写盘不动账；未搬运分歧拒抓。

use crate::http;
use crate::parser;
use crate::{Diagnostic, EXIT_OK, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;
use std::sync::Mutex;

static SOFT404_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<title>\s*(?:Document Not Found|Update Your Link)").unwrap());
static SCRIPT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?:src|href)="([A-Za-z0-9][A-Za-z0-9._-]*\.(?:js|css))""#).unwrap()
});
static LOG_LOCK: Mutex<()> = Mutex::new(());

pub struct BaselineState {
    pub doc: Value,
}

impl BaselineState {
    pub fn load(root: &Path) -> Self {
        let path = root.join("baseline").join("entries.json");
        let doc = fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .unwrap_or_else(|| json!({"schema": "sep-cn-baseline/1", "entries": []}));
        BaselineState { doc }
    }

    fn entries(&self) -> Vec<Value> {
        self.doc
            .get("entries")
            .and_then(|x| x.as_array())
            .cloned()
            .unwrap_or_default()
    }

    fn rec(&self, slug: &str) -> Option<Value> {
        self.entries()
            .into_iter()
            .find(|r| r.get("slug").and_then(|s| s.as_str()) == Some(slug))
    }

    pub fn main_sha(&self, slug: &str) -> Option<String> {
        self.rec(slug)?
            .get("files")?
            .as_array()?
            .iter()
            .find(|f| f.get("kind").and_then(|k| k.as_str()) == Some("main"))
            .and_then(|f| {
                f.get("sha256")
                    .and_then(|s| s.as_str())
                    .map(|s| s.to_string())
            })
    }

    fn files_map(&self, slug: &str) -> Vec<(String, String)> {
        self.rec(slug)
            .and_then(|r| r.get("files").cloned())
            .and_then(|f| f.as_array().cloned())
            .map(|a| {
                a.iter()
                    .filter_map(|f| {
                        Some((
                            f.get("path")?.as_str()?.to_string(),
                            f.get("sha256")?.as_str()?.to_string(),
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn upsert(&mut self, root: &Path, mut rec: Value) -> Result<(), String> {
        let slug = rec
            .get("slug")
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .to_string();
        let new_main = main_sha_of(rec.get("files"));
        let mut entries = self.entries();
        let mut old_main = None;
        if let Some(prev) = entries
            .iter()
            .find(|e| e.get("slug").and_then(|s| s.as_str()) == Some(slug.as_str()))
        {
            old_main = main_sha_of(prev.get("files"));
            if let Some(prev_files) = prev.get("files").and_then(|f| f.as_array()) {
                let merged = merge_files(prev_files, rec.get("files").and_then(|f| f.as_array()));
                rec["files"] = json!(merged);
            }
        }
        entries.retain(|e| e.get("slug").and_then(|s| s.as_str()) != Some(slug.as_str()));
        entries.push(rec.clone());
        entries.sort_by_key(|e| {
            e.get("slug")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string()
        });
        self.doc["entries"] = json!(entries);
        self.doc["updated_at"] = json!(crate::checks::en_source::utc_now_iso());
        let path = root.join("baseline").join("entries.json");
        let text = serde_json::to_string_pretty(&self.doc).map_err(|e| e.to_string())?;
        fs::write(&path, text).map_err(|e| e.to_string())?;
        let _ = journal_lock(root, &slug, old_main.as_deref(), new_main.as_deref(), &rec);
        Ok(())
    }
}

fn main_sha_of(files: Option<&Value>) -> Option<String> {
    files?
        .as_array()?
        .iter()
        .find(|f| f.get("kind").and_then(|k| k.as_str()) == Some("main"))
        .and_then(|f| {
            f.get("sha256")
                .and_then(|s| s.as_str())
                .map(|s| s.to_string())
        })
}

fn merge_files(old: &[Value], new: Option<&Vec<Value>>) -> Vec<Value> {
    let new = new.cloned().unwrap_or_default();
    let mut new_by: std::collections::BTreeMap<String, Value> = new
        .iter()
        .filter_map(|f| {
            f.get("path")
                .and_then(|p| p.as_str())
                .map(|p| (p.to_string(), f.clone()))
        })
        .collect();
    let mut merged = Vec::new();
    for f in old {
        let path = f.get("path").and_then(|p| p.as_str()).unwrap_or("");
        merged.push(new_by.remove(path).unwrap_or_else(|| f.clone()));
    }
    merged.extend(new_by.into_values());
    merged
}

fn journal_lock(
    root: &Path,
    slug: &str,
    old_sha: Option<&str>,
    new_sha: Option<&str>,
    rec: &Value,
) -> Result<(), String> {
    if old_sha == new_sha {
        return Ok(());
    }
    let Some(new_sha) = new_sha else {
        return Ok(());
    };
    let letter = slug.chars().next().unwrap_or('0');
    let path = root
        .join("journal")
        .join(letter.to_string())
        .join(format!("{slug}.ndjson"));
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let mut max_seq = 0u64;
    for line in existing.lines() {
        if let Ok(v) = serde_json::from_str::<Value>(line) {
            if let Some(seq) = v.get("seq").and_then(|x| x.as_u64()) {
                max_seq = max_seq.max(seq);
            }
        }
    }
    let event = json!({
        "type": "lock",
        "at": rec.get("fetched_at"),
        "actor": "fetch_entry",
        "sha256": new_sha,
        "pubinfo_date": rec.get("pubinfo").and_then(|p| p.get("substantive_revision")),
        "source_url": rec.get("source_url"),
        "seq": max_seq + 1,
    });
    let line = format!("{}\n", serde_json::to_string(&event).unwrap_or_default());
    let _guard = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    fs::write(&path, format!("{existing}{line}")).map_err(|e| e.to_string())
}

fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    format!("{:x}", h.finalize())
}

fn sha256_file(path: &Path) -> Option<String> {
    fs::read(path).ok().map(|d| sha256_hex(&d))
}

fn safe_join(base: &Path, rel: &str) -> Option<PathBuf> {
    let p = Path::new(rel);
    if p.is_absolute() {
        return None;
    }
    let mut out = base.to_path_buf();
    for c in p.components() {
        match c {
            Component::Normal(x) => out.push(x),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(out)
}

pub struct Ctx {
    pub divergent: std::collections::HashSet<String>,
    pub summary_lines: Vec<String>,
}

pub fn load_ctx(root: &Path) -> Ctx {
    let mut divergent = std::collections::HashSet::new();
    let path = root
        .join("baseline")
        .join("en-errata")
        .join("divergences.json");
    if let Ok(t) = fs::read_to_string(path) {
        if let Ok(v) = serde_json::from_str::<Value>(&t) {
            for d in v
                .get("divergences")
                .and_then(|x| x.as_array())
                .into_iter()
                .flatten()
            {
                if let Some(s) = d.get("slug").and_then(|x| x.as_str()) {
                    divergent.insert(s.to_string());
                }
            }
        }
    }
    let summary_lines = fs::read_to_string(root.join("zh").join("SUMMARY.md"))
        .map(|t| t.lines().map(|l| l.to_string()).collect())
        .unwrap_or_default();
    Ctx {
        divergent,
        summary_lines,
    }
}

fn find_zh_doc(ctx: &Ctx, slug: &str, title: Option<&str>) -> Option<String> {
    crate::checks::catalog::zh_doc_from_lines(slug, title.unwrap_or(""), &ctx.summary_lines)
}

pub fn entry_base(slug: &str, archive_edition: Option<&str>) -> String {
    match archive_edition {
        Some(ed) => format!("{}/archives/{ed}/entries/{slug}/", http::BASE),
        None => format!("{}/entries/{slug}/", http::BASE),
    }
}

pub fn fetch_one(
    root: &Path,
    state: &Mutex<BaselineState>,
    ctx: &Ctx,
    slug: &str,
    force: bool,
    archive_edition: Option<&str>,
) -> Value {
    let base = entry_base(slug, archive_edition);
    let mut rec = json!({
        "slug": slug,
        "fetched_at": crate::checks::en_source::utc_now_iso(),
        "source_url": base,
    });
    let edir = root.join("html").join(slug);
    let _ = fs::create_dir_all(&edir);
    let mut files: Vec<Value> = Vec::new();
    let mut missing: Vec<Value> = Vec::new();

    let (status, data) = match http::get(root, &base, None, 3) {
        Ok(x) => x,
        Err(e) => return json!({"slug": slug, "error": e.to_string()}),
    };
    if status != 200 {
        return json!({"slug": slug, "error": format!("index.html HTTP {status}")});
    }
    let head = String::from_utf8_lossy(&data[..data.len().min(4096)]);
    if SOFT404_RE.is_match(&head) {
        return json!({"slug": slug, "error": format!("soft 404（SEP 错误页，词条不在或已撤稿）: {base}")});
    }
    let idx_path = edir.join("index.html");
    let (old_main_sha, prev_files) = {
        let s = state.lock().unwrap_or_else(|e| e.into_inner());
        (s.main_sha(slug), s.files_map(slug))
    };
    let new_main_sha = sha256_hex(&data);
    let index_same = old_main_sha.as_deref() == Some(new_main_sha.as_str());
    if old_main_sha.is_some() && !index_same && !force && ctx.divergent.contains(slug) {
        return json!({"slug": slug, "error": "上游已变且该词条存在未搬运分歧（baseline/en-errata/divergences.json）：先 compare.py 差异裁定，divergence.py carry <path> --new <快照> 随迁，再重抓"});
    }
    if force || !idx_path.exists() || !index_same {
        let _ = fs::write(&idx_path, &data);
    }
    let html_text = String::from_utf8_lossy(&fs::read(&idx_path).unwrap_or_default()).to_string();
    let entry = parser::parse_entry(&html_text);
    let pubinfo = entry
        .get("blocks")
        .and_then(|b| b.as_array())
        .and_then(|a| {
            a.iter()
                .find(|b| b.get("type").and_then(|t| t.as_str()) == Some("pubinfo"))
        });
    let title = entry.get("title").cloned().unwrap_or(Value::Null);
    rec["title"] = title.clone();
    rec["authors"] = entry.get("authors").cloned().unwrap_or(json!([]));
    rec["pubinfo"] = json!({
        "first_published": pubinfo.and_then(|p| p.get("first_published")).cloned().unwrap_or(Value::Null),
        "substantive_revision": pubinfo.and_then(|p| p.get("substantive_revision")).cloned().unwrap_or(Value::Null),
    });
    rec["in_article_markers"] = entry
        .get("in_article_markers")
        .cloned()
        .unwrap_or(json!(false));
    let zh = find_zh_doc(ctx, slug, title.as_str());
    rec["zh_doc"] = match zh {
        Some(z) => json!(format!("zh/{z}")),
        None => Value::Null,
    };

    let save = |relpath: &str, payload: &[u8], kind: &str| -> Option<Value> {
        let path = safe_join(&edir, relpath)?;
        let same =
            path.exists() && sha256_file(&path).as_deref() == Some(sha256_hex(payload).as_str());
        if force || !same {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::write(&path, payload);
        }
        let sha = sha256_file(&path)?;
        Some(json!({
            "path": format!("html/{slug}/{relpath}"),
            "sha256": sha,
            "bytes": fs::metadata(&path).map(|m| m.len()).unwrap_or(0),
            "kind": kind,
        }))
    };

    files.push(json!({
        "path": format!("html/{slug}/index.html"),
        "sha256": sha256_file(&idx_path),
        "bytes": fs::metadata(&idx_path).map(|m| m.len()).unwrap_or(0),
        "kind": "main",
    }));

    let refs = entry
        .get("notes_refs")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    if !refs.is_empty() {
        let (st, notes) =
            http::get(root, &format!("{base}notes.html"), None, 3).unwrap_or((0, Vec::new()));
        if st == 200 {
            if let Some(f) = save("notes.html", &notes, "notes") {
                files.push(f);
            }
        } else {
            missing.push(json!({"expected": "notes.html", "http_status": st}));
        }
    }
    for supp in entry
        .get("supplements")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default()
    {
        let name = supp.as_str().unwrap_or("").to_string();
        let (st, body) =
            http::get(root, &format!("{base}{name}"), None, 3).unwrap_or((0, Vec::new()));
        if st == 200 {
            if let Some(f) = save(&name, &body, "supplement") {
                files.push(f);
            }
        } else {
            missing.push(json!({"expected": name, "http_status": st}));
        }
    }
    for img in entry
        .get("images")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default()
    {
        let src = img.get("src").and_then(|s| s.as_str()).unwrap_or("");
        let rel = src.split('?').next().unwrap_or("");
        if rel.starts_with("../")
            || rel.starts_with("http:")
            || rel.starts_with("https:")
            || rel.starts_with('/')
        {
            continue;
        }
        let (st, body) =
            http::get(root, &format!("{base}{rel}"), None, 3).unwrap_or((0, Vec::new()));
        if st == 200 {
            if let Some(f) = save(rel, &body, "image") {
                files.push(f);
            }
        } else {
            missing.push(json!({"expected": rel, "http_status": st}));
        }
    }
    let mut have: std::collections::HashSet<String> = files
        .iter()
        .filter_map(|f| {
            f.get("path")
                .and_then(|p| p.as_str())
                .map(|p| p.rsplit('/').next().unwrap_or("").to_string())
        })
        .collect();
    for c in SCRIPT_RE.captures_iter(&html_text) {
        let rel = c[1].to_string();
        if have.contains(&rel) {
            continue;
        }
        let (st, body) =
            http::get(root, &format!("{base}{rel}"), None, 3).unwrap_or((0, Vec::new()));
        if st == 200 {
            if let Some(f) = save(&rel, &body, "script") {
                files.push(f);
                have.insert(rel);
            }
        } else {
            missing.push(json!({"expected": rel, "http_status": st}));
        }
    }
    let (st, ai) = http::get(
        root,
        &format!(
            "{}/cgi-bin/encyclopedia/archinfo.cgi?entry={slug}",
            http::BASE
        ),
        None,
        3,
    )
    .unwrap_or((0, Vec::new()));
    rec["archinfo"] = if st == 200 {
        parser::parse_archinfo(&String::from_utf8_lossy(&ai))
    } else {
        json!({"error": format!("HTTP {st}")})
    };
    rec["archive_edition"] = match archive_edition {
        Some(ed) => json!(ed),
        None => rec["archinfo"]
            .get("latest_edition")
            .cloned()
            .unwrap_or(Value::Null),
    };
    rec["files"] = json!(files);
    rec["missing"] = json!(missing);

    if !force && !prev_files.is_empty() {
        let now: std::collections::BTreeMap<String, String> = files
            .iter()
            .filter_map(|f| {
                Some((
                    f.get("path")?.as_str()?.to_string(),
                    f.get("sha256")?.as_str()?.to_string(),
                ))
            })
            .collect();
        let prev: std::collections::BTreeMap<String, String> = prev_files.into_iter().collect();
        let changed = now.iter().any(|(p, s)| prev.get(p) != Some(s));
        let gone = prev
            .keys()
            .any(|p| !now.contains_key(p) && !p.ends_with("index.html"));
        if !changed && !gone {
            return json!({
                "slug": slug,
                "result": "unchanged",
                "note": "上游与原始网页钉一致（含脚注/附件），未写盘未动台账（ADR-0045）",
            });
        }
    }
    rec
}

pub fn fetch_slugs(
    root: &Path,
    slugs: &[String],
    force: bool,
    archive_edition: Option<&str>,
) -> Envelope {
    let state = Mutex::new(BaselineState::load(root));
    let ctx = load_ctx(root);
    let mut fetched = Vec::new();
    let mut failures = Vec::new();
    for slug in slugs {
        match fetch_one(root, &state, &ctx, slug, force, archive_edition) {
            rec if rec.get("error").is_some() => failures.push(rec),
            rec if rec.get("result").and_then(|x| x.as_str()) == Some("unchanged") => {
                fetched.push(json!({"slug": slug, "result": "unchanged"}));
            }
            rec => {
                let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
                let _ = s.upsert(root, rec.clone());
                drop(s);
                fetched.push(json!({
                    "slug": slug,
                    "files": rec.get("files").and_then(|f| f.as_array()).map(|a| a.len()).unwrap_or(0),
                    "missing": rec.get("missing"),
                    "archive_edition": rec.get("archive_edition"),
                }));
            }
        }
    }
    let exit = if failures.is_empty() { EXIT_OK } else { 1 };
    let mut envelope =
        Envelope::new("fetch", exit).with_data(json!({"fetched": fetched, "failures": failures}));
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_FETCH", "抓取失败")]);
    }
    envelope
}
