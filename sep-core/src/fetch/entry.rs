//! 词条包抓取与台账（064 T072/T074；`tools/fetch_entry.py` 移植）。
//! 双账语义（ADR-0045）：上游与钉一致不写盘不动账；未搬运分歧拒抓。

use crate::http;
use crate::parser;
use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashSet, VecDeque};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;
use std::sync::Mutex;

static SOFT404_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<title>\s*(?:Document Not Found|Update Your Link)").unwrap());

/// SEP 对不存在/已撤稿 URL 返回 HTTP 200 + 错误页正文（软 404）。
pub fn is_soft404(head_html: &str) -> bool {
    SOFT404_RE.is_match(head_html)
}
static SCRIPT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?:src|href)="([A-Za-z0-9][A-Za-z0-9._-]*\.(?:js|css))""#).unwrap());
static LOG_LOCK: Mutex<()> = Mutex::new(());

pub struct BaselineState {
    pub doc: Value,
    load_error: Option<String>,
}

impl BaselineState {
    /// 读取 baseline/entries.json（D-01）：缺失／不可读／非 JSON／缺 entries 数组
    /// 一律返回 Err，禁止回退为空账本继续抓取并覆盖全量钉账。
    pub fn try_load(root: &Path) -> Result<Self, String> {
        let path = root.join("baseline").join("entries.json");
        let text = fs::read_to_string(&path).map_err(|e| format!("baseline/entries.json 不可读：{e}"))?;
        let doc = serde_json::from_str::<Value>(&text).map_err(|e| format!("baseline/entries.json 不可解析：{e}"))?;
        if doc.get("entries").and_then(|x| x.as_array()).is_none() {
            return Err("baseline/entries.json 缺少 entries 数组".to_string());
        }
        Ok(BaselineState { doc, load_error: None })
    }

    /// 兼容旧调用方（fetch/all 仍用 `load`）：载入失败时置毒，`fetch_one` 与
    /// `upsert` 会显式报错，而不是拿空账本读写。
    pub fn load(root: &Path) -> Self {
        match Self::try_load(root) {
            Ok(state) => state,
            Err(e) => BaselineState {
                doc: json!({"schema": "sep-cn-baseline/1", "entries": []}),
                load_error: Some(e),
            },
        }
    }

    fn ensure_loaded(&self) -> Result<(), String> {
        match &self.load_error {
            Some(e) => Err(e.clone()),
            None => Ok(()),
        }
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
            .and_then(|f| f.get("sha256").and_then(|s| s.as_str()).map(|s| s.to_string()))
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
        let slug = rec.get("slug").and_then(|s| s.as_str()).unwrap_or("").to_string();
        let has_files = rec
            .get("files")
            .and_then(|f| f.as_array())
            .is_some_and(|a| !a.is_empty());
        if !has_files {
            // 护栏（2026-11-25）：fetch_one 的 unchanged 结果无 files，误交 upsert 会把整条
            // 钉账替换成残记录（files[].sha256 丢失）。只接受带 files 的完整记录。
            return Err(format!(
                "upsert_baseline 拒绝无 files 的记录（slug={slug:?}）：unchanged 结果不得覆盖钉账"
            ));
        }
        self.ensure_loaded()?;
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
        entries.sort_by_key(|e| e.get("slug").and_then(|s| s.as_str()).unwrap_or("").to_string());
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
        .and_then(|f| f.get("sha256").and_then(|s| s.as_str()).map(|s| s.to_string()))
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
        if let Ok(v) = serde_json::from_str::<Value>(line)
            && let Some(seq) = v.get("seq").and_then(|x| x.as_u64())
        {
            max_seq = max_seq.max(seq);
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
    crate::hex_lower(h.finalize())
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
    let path = root.join("baseline").join("en-errata").join("divergences.json");
    if let Ok(t) = fs::read_to_string(path)
        && let Ok(v) = serde_json::from_str::<Value>(&t)
    {
        for d in v.get("divergences").and_then(|x| x.as_array()).into_iter().flatten() {
            if let Some(s) = d.get("slug").and_then(|x| x.as_str()) {
                divergent.insert(s.to_string());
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

/// 包内全量发现结果（ADR-0112 决策 4：index 直链 ∪ notes 引用 ∪ 包内已有 ∪ 闭包）。
///
/// 只读本地盘面，不联网。`manifest` 是抓取/账目应覆盖的并集（含尚未落盘的
/// 引用件）；`missing` 是引用已出现但盘面缺的补抓候选；四个来源分列便于回归
/// 断言 chain／cross／shared 不被漏掉。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackageDiscovery {
    pub slug: String,
    pub existing: Vec<String>,
    pub direct: Vec<String>,
    pub notes: Vec<String>,
    pub closure: Vec<String>,
    pub referenced: Vec<String>,
    pub missing: Vec<String>,
    pub manifest: Vec<String>,
}

fn walk_package_files(dir: &Path, prefix: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        let rel = prefix.join(entry.file_name());
        if ft.is_dir() {
            walk_package_files(&entry.path(), &rel, out);
        } else if ft.is_file() {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// 包内全量发现：先枚举盘面（含图片/脚本/次级页），再对全部现有 HTML 页做
/// 引用抽取并迭代到不动点（闭包），最后与盘面取并集。`index.html` 与
/// `notes.html` 的引用分列，其余页面的引用归 `closure`。
pub fn discover_package(root: &Path, slug: &str) -> PackageDiscovery {
    let dir = root.join("html").join(slug);
    let mut existing = Vec::new();
    if dir.is_dir() {
        walk_package_files(&dir, Path::new(""), &mut existing);
    }
    existing.sort();
    existing.dedup();
    let existing_set: HashSet<String> = existing.iter().cloned().collect();

    let mut direct: BTreeSet<String> = BTreeSet::new();
    let mut notes: BTreeSet<String> = BTreeSet::new();
    let mut closure: BTreeSet<String> = BTreeSet::new();
    let mut referenced: BTreeSet<String> = BTreeSet::new();
    let mut queue: VecDeque<String> = existing
        .iter()
        .filter(|name| name.ends_with(".html"))
        .cloned()
        .collect();
    let mut scanned: HashSet<String> = HashSet::new();
    while let Some(name) = queue.pop_front() {
        if !name.ends_with(".html") || !existing_set.contains(&name) || !scanned.insert(name.clone()) {
            continue;
        }
        let Ok(raw) = fs::read(dir.join(&name)) else {
            continue;
        };
        let text = String::from_utf8_lossy(&raw);
        if !parser::looks_like_html_page(&text) {
            continue;
        }
        for r in parser::package_asset_refs(&text) {
            referenced.insert(r.clone());
            if name == "index.html" {
                direct.insert(r.clone());
            } else if name == "notes.html" {
                notes.insert(r.clone());
            } else {
                closure.insert(r.clone());
            }
            if existing_set.contains(&r) && r.ends_with(".html") {
                queue.push_back(r);
            }
        }
    }

    let missing: Vec<String> = referenced
        .iter()
        .filter(|r| !existing_set.contains(*r))
        .cloned()
        .collect();
    let mut manifest: BTreeSet<String> = existing.iter().cloned().collect();
    manifest.extend(referenced.iter().cloned());
    PackageDiscovery {
        slug: slug.to_string(),
        existing,
        direct: direct.into_iter().collect(),
        notes: notes.into_iter().collect(),
        closure: closure.into_iter().collect(),
        referenced: referenced.into_iter().collect(),
        missing,
        manifest: manifest.into_iter().collect(),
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
    if !crate::slug::is_valid(slug) {
        return json!({"slug": slug, "error": format!("非法 slug: {slug:?}")});
    }
    let load_check = {
        let s = state.lock().unwrap_or_else(|e| e.into_inner());
        s.ensure_loaded()
    };
    if let Err(e) = load_check {
        return json!({"slug": slug, "error": format!("baseline/entries.json 不可用，已中止抓取：{e}")});
    }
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
    if is_soft404(&head) {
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
        return json!({"slug": slug, "error": "上游已变且该词条存在未搬运分歧（baseline/en-errata/divergences.json）：先 `sep compare` 差异裁定、`sep check divergence carry <path> --new <快照>` 随迁，再重抓"});
    }
    if force || !idx_path.exists() || !index_same {
        let _ = fs::write(&idx_path, &data);
    }
    let html_text = String::from_utf8_lossy(&fs::read(&idx_path).unwrap_or_default()).to_string();
    let entry = parser::parse_entry(&html_text);
    let pubinfo = entry.get("blocks").and_then(|b| b.as_array()).and_then(|a| {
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
    rec["in_article_markers"] = entry.get("in_article_markers").cloned().unwrap_or(json!(false));
    let zh = find_zh_doc(ctx, slug, title.as_str());
    rec["zh_doc"] = match zh {
        Some(z) => json!(format!("zh/{z}")),
        None => Value::Null,
    };

    let save = |relpath: &str, payload: &[u8], kind: &str| -> Option<Value> {
        let path = safe_join(&edir, relpath)?;
        let same = path.exists() && sha256_file(&path).as_deref() == Some(sha256_hex(payload).as_str());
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
        let (st, notes) = http::get(root, &format!("{base}notes.html"), None, 3).unwrap_or((0, Vec::new()));
        if st == 200 {
            if let Some(f) = save("notes.html", &notes, "notes") {
                files.push(f);
            }
        } else {
            missing.push(json!({"expected": "notes.html", "http_status": st}));
        }
    }
    // 抓取清单＝index 直链 ∪ notes 引用 ∪ 包内已有 ∪ 闭包（ADR-0112 决策 4）。
    // 直链照旧无条件抓（`--force` 语义不变）；notes/闭包引用的缺件在直链抓完后
    // 逐轮发现并补抓，直到不动点，抓回件一并落 `files[]`（kind=supplement），
    // 消除“闭包补抓不回登”。
    let direct_supplements: Vec<String> = entry
        .get("supplements")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| v.as_str().map(|s| s.to_string()))
        .collect();
    let mut attempted: HashSet<String> = direct_supplements.iter().cloned().collect();
    attempted.insert("notes.html".to_string());
    for name in direct_supplements {
        let (st, body) = http::get(root, &format!("{base}{name}"), None, 3).unwrap_or((0, Vec::new()));
        if st == 200 {
            if let Some(f) = save(&name, &body, "supplement") {
                files.push(f);
            }
        } else {
            missing.push(json!({"expected": name, "http_status": st}));
        }
    }
    for _ in 0..64 {
        let pending: Vec<String> = discover_package(root, slug)
            .missing
            .into_iter()
            .filter(|name| name.ends_with(".html") && attempted.insert(name.clone()))
            .collect();
        if pending.is_empty() {
            break;
        }
        for name in pending {
            let (st, body) = http::get(root, &format!("{base}{name}"), None, 3).unwrap_or((0, Vec::new()));
            if st == 200 {
                if let Some(f) = save(&name, &body, "supplement") {
                    files.push(f);
                }
            } else {
                missing.push(json!({"expected": name, "http_status": st}));
            }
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
        if rel.starts_with("../") || rel.starts_with("http:") || rel.starts_with("https:") || rel.starts_with('/') {
            continue;
        }
        let (st, body) = http::get(root, &format!("{base}{rel}"), None, 3).unwrap_or((0, Vec::new()));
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
        let (st, body) = http::get(root, &format!("{base}{rel}"), None, 3).unwrap_or((0, Vec::new()));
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
        &format!("{}/cgi-bin/encyclopedia/archinfo.cgi?entry={slug}", http::BASE),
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
        None => rec["archinfo"].get("latest_edition").cloned().unwrap_or(Value::Null),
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
        let gone = prev.keys().any(|p| !now.contains_key(p) && !p.ends_with("index.html"));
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

pub fn fetch_slugs(root: &Path, slugs: &[String], force: bool, archive_edition: Option<&str>) -> Envelope {
    let state = match BaselineState::try_load(root) {
        Ok(state) => Mutex::new(state),
        Err(e) => {
            return Envelope::new("fetch", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_INPUT",
                format!("baseline/entries.json 不可用，已中止抓取：{e}"),
            )]);
        }
    };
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
    let mut envelope = Envelope::new("fetch", exit).with_data(json!({"fetched": fetched, "failures": failures}));
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_FETCH", "抓取失败")]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("sep-core 应有仓库父目录")
            .to_path_buf()
    }

    fn assert_has(list: &[String], item: &str, label: &str) {
        assert!(list.iter().any(|x| x == item), "{label} 缺 {item}；实得 {list:?}");
    }

    /// A5.3 试金石：两件直链次级页（旧 parser 直链解析为 0）。
    #[test]
    fn discover_package_finds_direct_link_goldens() {
        let root = repo_root();
        let axiom = discover_package(&root, "axiom-choice");
        assert_has(&axiom.manifest, "choice-and-type-theory.html", "axiom-choice manifest");
        assert_has(&axiom.direct, "choice-and-type-theory.html", "axiom-choice index 直链");

        let logic = discover_package(&root, "logic-preference");
        assert_has(&logic.manifest, "figdesc.html", "logic-preference manifest");
        assert_has(&logic.direct, "figdesc.html", "logic-preference index 直链");
    }

    /// A5.3：chain 两类——notes 引用与闭包引用都不得漏。
    #[test]
    fn discover_package_keeps_chain_files() {
        let root = repo_root();
        let evil = discover_package(&root, "evil");
        assert_has(&evil.manifest, "alternate.html", "evil chain（notes）");
        assert_has(&evil.notes, "alternate.html", "evil notes 引用");

        let cond = discover_package(&root, "logic-conditionals");
        assert_has(&cond.manifest, "supplement.html", "logic-conditionals chain（notes）");
        assert_has(&cond.notes, "supplement.html", "logic-conditionals notes 引用");

        let mohism = discover_package(&root, "mohism");
        assert_has(&mohism.manifest, "triads.html", "mohism chain（闭包）");
        assert_has(&mohism.closure, "triads.html", "mohism 闭包引用");

        let nonwell = discover_package(&root, "nonwellfounded-set-theory");
        assert_has(
            &nonwell.manifest,
            "measurable-spaces.html",
            "nonwellfounded chain（闭包）",
        );
        assert_has(&nonwell.closure, "measurable-spaces.html", "nonwellfounded 闭包引用");
    }

    /// A5.3：cross（无任何包内入边）与 shared（多外部包引用）靠“包内已有”
    /// 与直链覆盖；orphan 也不得从清单消失。
    #[test]
    fn discover_package_keeps_cross_shared_and_orphan() {
        let root = repo_root();
        let idiolects = discover_package(&root, "idiolects");
        assert_has(&idiolects.manifest, "appendix.html", "idiolects cross（仅外部入边）");
        assert_has(&idiolects.existing, "appendix.html", "idiolects 包内已有");

        for (slug, file) in [
            ("set-theory", "basic-set-theory.html"),
            ("goedel", "incompleteness-hilbert.html"),
        ] {
            let d = discover_package(&root, slug);
            assert_has(&d.manifest, file, &format!("{slug} shared"));
            assert_has(&d.direct, file, &format!("{slug} shared 直链"));
        }

        let orphan = discover_package(&root, "aristotle-de-motu");
        assert_has(&orphan.manifest, "figdesc.html", "orphan 保留");
        assert_has(&orphan.existing, "figdesc.html", "orphan 包内已有");
    }

    struct TempRoot(PathBuf);

    impl TempRoot {
        fn new(tag: &str) -> Self {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let path = std::env::temp_dir().join(format!("sep-discovery-{tag}-{}-{nanos}", std::process::id()));
            fs::create_dir_all(&path).expect("建临时根");
            Self(path)
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn write_text(path: &Path, text: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("建父目录");
        }
        fs::write(path, text).expect("写文件");
    }

    /// 闭包补抓：index → a.html → b.html（缺），notes → n.html（缺）。
    #[test]
    fn discover_package_computes_missing_closure() {
        let tmp = TempRoot::new("closure");
        let dir = tmp.0.join("html").join("pkg");
        write_text(
            &dir.join("index.html"),
            r#"<!DOCTYPE html><html><body><a href="a.html">a</a></body></html>"#,
        );
        write_text(
            &dir.join("notes.html"),
            r#"<!DOCTYPE html><html><body><a href="n.html">n</a></body></html>"#,
        );
        write_text(
            &dir.join("a.html"),
            r#"<!DOCTYPE html><html><body><a href="b.html">b</a></body></html>"#,
        );
        let d = discover_package(&tmp.0, "pkg");
        assert_has(&d.existing, "a.html", "existing");
        assert_has(&d.direct, "a.html", "direct");
        assert_has(&d.notes, "n.html", "notes");
        assert_has(&d.closure, "b.html", "closure");
        assert_has(&d.missing, "b.html", "missing closure");
        assert_has(&d.missing, "n.html", "missing notes");
        assert_has(&d.manifest, "a.html", "manifest existing");
        assert_has(&d.manifest, "b.html", "manifest closure");
        assert_has(&d.manifest, "n.html", "manifest notes");
    }

    // 073-A3.1 第 19 批：对齐 `test_fetch_entry.py` 与 `test_fetch_all.py`。

    #[test]
    fn soft404_error_pages_detected_and_real_entry_passes() {
        assert!(is_soft404("<html><head><title>Document Not Found</title></head>"));
        assert!(is_soft404(
            "<title> Update Your Link (Stanford Encyclopedia of Philosophy)</title>"
        ));
        assert!(is_soft404("<TITLE>document not found</TITLE>"));
        let page = "<!DOCTYPE html><html lang=\"en\"><head><title>Abduction (Stanford Encyclopedia of Philosophy)</title><meta name=\"citation_title\" content=\"Abduction\"/></head>";
        assert!(!is_soft404(page));
        assert!(!is_soft404("<title>Alcmaeon [Internet Encyclopedia]</title>"));
    }

    #[test]
    fn entry_base_live_and_archive_edition() {
        assert_eq!(
            entry_base("abduction", None),
            "https://plato.stanford.edu/entries/abduction/"
        );
        assert_eq!(
            entry_base("pineal-gland", Some("spr2017")),
            "https://plato.stanford.edu/archives/spr2017/entries/pineal-gland/"
        );
    }

    #[test]
    fn invalid_slug_is_rejected_before_any_disk_write() {
        let root = std::env::temp_dir().join(format!("sep-fetch-slug-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let state = Mutex::new(BaselineState::load(&root));
        let ctx = load_ctx(&root);
        let rec = fetch_one(&root, &state, &ctx, "../outside", false, None);
        assert!(rec["error"].as_str().unwrap_or("").contains("非法 slug"), "{rec}");
        assert!(!root.join("html").exists(), "非法 slug 不得建目录");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn main_sha_of_extracts_main_kind_only() {
        assert_eq!(main_sha_of(None), None);
        assert_eq!(main_sha_of(Some(&json!([]))), None);
        assert_eq!(main_sha_of(Some(&json!([{"sha256": "a", "kind": "notes"}]))), None);
        assert_eq!(
            main_sha_of(Some(&json!([
                {"sha256": "a", "kind": "notes"},
                {"sha256": "b", "kind": "main"}
            ]))),
            Some("b".to_string())
        );
    }

    #[test]
    fn journal_lock_is_idempotent_and_seq_increments() {
        let tmp = TempRoot::new("lock");
        let rec = json!({
            "fetched_at": "2026-11-21T00:00:00Z",
            "pubinfo": {"first_published": "Feb 8, 2006", "substantive_revision": "Nov 20, 2026"},
            "source_url": "https://plato.stanford.edu/entries/x/"
        });
        journal_lock(&tmp.0, "x", None, Some("shaA"), &rec).unwrap();
        let path = tmp.0.join("journal").join("x").join("x.ndjson");
        let read = || -> Vec<Value> {
            fs::read_to_string(&path)
                .unwrap_or_default()
                .lines()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .collect()
        };
        let events = read();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0]["type"], "lock");
        assert_eq!(events[0]["sha256"], "shaA");
        assert_eq!(events[0]["seq"], 1);
        assert_eq!(events[0]["actor"], "fetch_entry");
        assert_eq!(events[0]["pubinfo_date"], "Nov 20, 2026");
        journal_lock(&tmp.0, "x", Some("shaA"), Some("shaA"), &rec).unwrap();
        assert_eq!(read().len(), 1, "sha 相同不落（幂等）");
        journal_lock(&tmp.0, "x", Some("shaA"), Some("shaB"), &rec).unwrap();
        let events = read();
        assert_eq!(events.len(), 2);
        assert_eq!(events[1]["seq"], 2);
        assert_eq!(events[1]["sha256"], "shaB");
    }

    #[test]
    fn merge_files_retains_old_keeps_order_and_appends_new() {
        let old = vec![
            json!({"path": "en/x/index.html", "sha256": "a"}),
            json!({"path": "en/x/fig-old.svg", "sha256": "b"}),
            json!({"path": "en/x/notes.html", "sha256": "c"}),
        ];
        let new = vec![
            json!({"path": "en/x/index.html", "sha256": "A"}),
            json!({"path": "en/x/notes.html", "sha256": "C"}),
            json!({"path": "en/x/fig-new.svg", "sha256": "D"}),
        ];
        let merged = merge_files(&old, Some(&new));
        let paths: Vec<&str> = merged.iter().filter_map(|f| f["path"].as_str()).collect();
        assert_eq!(
            paths,
            vec![
                "en/x/index.html",
                "en/x/fig-old.svg",
                "en/x/notes.html",
                "en/x/fig-new.svg"
            ]
        );
        assert_eq!(merged[0]["sha256"], "A", "钉前移");
        assert_eq!(merged[1]["sha256"], "b", "旧钉保留（注册残件）");
        assert_eq!(merged[3]["sha256"], "D", "新件追加");
        let only_new = merge_files(&[], Some(&vec![json!({"path": "p", "sha256": "1"})]));
        assert_eq!(only_new.len(), 1);
        let only_old = merge_files(&[json!({"path": "p", "sha256": "1"})], None);
        assert_eq!(only_old.len(), 1);
    }

    #[test]
    fn upsert_rejects_record_without_files() {
        let tmp = TempRoot::new("upsert-guard");
        let mut state = BaselineState::load(&tmp.0);
        let err = state
            .upsert(&tmp.0, json!({"slug": "x", "result": "unchanged"}))
            .unwrap_err();
        assert!(err.contains("拒绝无 files"), "{err}");
    }

    /// D-01：损坏的 baseline/entries.json 必须硬错中止，不得被空账本回写。
    #[test]
    fn corrupt_baseline_is_rejected_and_ledger_preserved() {
        let tmp = TempRoot::new("corrupt-baseline");
        let path = tmp.0.join("baseline").join("entries.json");
        write_text(&path, "{ this is not json");
        let before = fs::read(&path).expect("读损坏账本");
        let env = fetch_slugs(&tmp.0, &["alpha".to_string()], false, None);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING, "{env:?}");
        assert!(env.errors.iter().any(|e| e.code == "E_INPUT"), "{:?}", env.errors);
        assert_eq!(fs::read(&path).expect("读损坏账本"), before, "损坏账本不得被覆盖");
    }

    /// D-01：兼容入口 `load` 载入失败置毒；upsert 显式报错且不写回。
    #[test]
    fn poisoned_baseline_load_refuses_upsert() {
        let tmp = TempRoot::new("poisoned-baseline");
        let path = tmp.0.join("baseline").join("entries.json");
        write_text(&path, "{ broken");
        let before = fs::read(&path).expect("读损坏账本");
        let mut state = BaselineState::load(&tmp.0);
        let rec = json!({"slug": "alpha", "files": [{"path": "html/alpha/index.html", "sha256": "x", "kind": "main"}]});
        let err = state.upsert(&tmp.0, rec).unwrap_err();
        assert!(err.contains("baseline/entries.json"), "{err}");
        assert_eq!(fs::read(&path).expect("读损坏账本"), before, "upsert 不得覆盖损坏账本");
    }

    /// D-01：缺失账本同样硬错（区别于显式存在的 entries: []）。
    #[test]
    fn missing_baseline_try_load_is_error_and_creates_nothing() {
        let tmp = TempRoot::new("missing-baseline");
        let path = tmp.0.join("baseline").join("entries.json");
        let err = BaselineState::try_load(&tmp.0).err().expect("缺失账本应报错");
        assert!(err.contains("baseline/entries.json"), "{err}");
        assert!(!path.exists(), "不得创建空账本");
        write_text(&path, r#"{"entries": []}"#);
        assert!(BaselineState::try_load(&tmp.0).is_ok(), "显式空账本是合法输入");
    }

    /// D-01：fetch_one 在账本不可读时于任何磁盘／网络动作前返回错误。
    #[test]
    fn fetch_one_aborts_before_network_when_baseline_unreadable() {
        let tmp = TempRoot::new("abort-baseline");
        write_text(&tmp.0.join("baseline").join("entries.json"), "{ broken");
        let state = Mutex::new(BaselineState::load(&tmp.0));
        let ctx = load_ctx(&tmp.0);
        let rec = fetch_one(&tmp.0, &state, &ctx, "alpha", false, None);
        assert!(
            rec["error"].as_str().unwrap_or("").contains("baseline/entries.json"),
            "{rec}"
        );
        assert!(!tmp.0.join("html").exists(), "账本不可读不得建 html 目录或联网");
    }
}
