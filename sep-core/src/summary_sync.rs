//! SUMMARY／mu-lu-s 目录同步（自 `tools/summary_sync.py` 迁移；先迁 report）。
//!
//! 三级匹配：精确路径 → 同名文件 → 英文标题全词唯一命中；歧义一律转人工。

use regex::Regex;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static SLUG_SAFE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^a-z0-9_-]").unwrap());
static LINK_PATH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\]\(([^)]+)\)").unwrap());
static SLUG_PATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]/[A-Za-z0-9][A-Za-z0-9.\-]*\.md$").unwrap());
static TITLE_WORD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z]+").unwrap());
static NON_ALNUM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^a-z0-9]+").unwrap());
static LINK_TEXT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[([^\]]+)\]").unwrap());
static MULU_ROW_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\s*)\*\s\[(.+)\]\(([^)]+)\)\s*$").unwrap());
static MULU_GROUP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\s*)\*\s\\\\\*(.+)$").unwrap());

fn slug_file(slug: &str) -> String {
    SLUG_SAFE_RE.replace_all(slug, "_").to_string()
}

fn fail(command: &str, code: i32, msg: impl Into<String>) -> crate::Envelope {
    crate::Envelope::new(command, code).with_errors(vec![crate::Diagnostic::error("E_SUMMARY", msg)])
}

/// 校验 CLI 传入的 slug 白名单并返回首字符（避免按字节切片 panic）。
fn check_slug(slug: &str, what: &str) -> Result<char, String> {
    if !crate::slug::is_valid(slug) {
        return Err(format!("{what} 非法：{slug:?}（须非空且仅含 ASCII 字母数字、-、_）"));
    }
    slug.chars().next().ok_or_else(|| format!("{what} 为空"))
}

/// SUMMARY 中抽取出的 zh 路径必须落在 `zh/<字母>/<文件>.md`，禁止 `..`／绝对路径。
fn validate_zh_rel(zh: &str) -> Result<(), String> {
    if !SLUG_PATH_RE.is_match(zh) {
        return Err(format!("SUMMARY 中的 zh 路径非法：{zh:?}（须为 <字母>/<文件名>.md）"));
    }
    Ok(())
}

/// 校验 zh 相对路径，并在文件存在时 canonicalize 复核落点仍在 `zh/` 内。
fn guarded_zh_path(root: &Path, zh: &str) -> Result<std::path::PathBuf, String> {
    validate_zh_rel(zh)?;
    let zh_dir = root.join("zh");
    let full = zh_dir.join(zh);
    if full.exists() {
        let base = std::fs::canonicalize(&zh_dir).map_err(|e| format!("zh/ 不可读：{e}"))?;
        let target = std::fs::canonicalize(&full).map_err(|e| format!("{} 不可读：{e}", full.display()))?;
        if !target.starts_with(&base) {
            return Err(format!("zh 路径越界：{zh}"));
        }
    }
    Ok(full)
}

/// 统一委托 `sep_core::atomic_file`（唯一临时名＋sync_all＋拒绝链接目标＋rename），
/// 落盘后再读回复核，保持旧调用方的写后自检语义。
fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("建 {} 失败: {e}", parent.display()))?;
    }
    crate::atomic_file::write_atomic_str(path, text).map_err(|e| format!("写 {} 失败: {e}", path.display()))?;
    let landed = std::fs::read_to_string(path).map_err(|e| format!("读回 {} 失败: {e}", path.display()))?;
    if landed != text {
        return Err(format!("写后复核不一致：{}", path.display()));
    }
    Ok(())
}

/// 多步写盘事务：先记录每个目标文件的原始内容（不存在记 `None`），
/// 任一步失败可整体回滚（恢复旧内容或删除新文件）。
struct FileTxn {
    saved: Vec<(PathBuf, Option<Vec<u8>>)>,
}

impl FileTxn {
    fn new() -> Self {
        Self { saved: Vec::new() }
    }

    fn snapshot(&mut self, path: &Path) -> Result<(), String> {
        if self.saved.iter().any(|(p, _)| p == path) {
            return Ok(());
        }
        let old = match std::fs::read(path) {
            Ok(b) => Some(b),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("读旧 {} 失败：{e}", path.display())),
        };
        self.saved.push((path.to_path_buf(), old));
        Ok(())
    }

    fn write_atomic(&mut self, path: &Path, text: &str) -> Result<(), String> {
        self.snapshot(path)?;
        write_atomic(path, text)
    }

    fn remove_file(&mut self, path: &Path) -> Result<(), String> {
        self.snapshot(path)?;
        std::fs::remove_file(path).map_err(|e| format!("删除 {} 失败：{e}", path.display()))
    }

    fn rollback(&self) -> Vec<String> {
        let mut errs = Vec::new();
        for (path, old) in self.saved.iter().rev() {
            let res = match old {
                Some(bytes) => crate::atomic_file::write_atomic(path, bytes).map_err(|e| e.to_string()),
                None => {
                    if path.exists() {
                        std::fs::remove_file(path).map_err(|e| e.to_string())
                    } else {
                        Ok(())
                    }
                }
            };
            if let Err(e) = res {
                errs.push(format!("{}：{e}", path.display()));
            }
        }
        errs
    }
}

fn summary_lines(root: &Path) -> Result<Vec<String>, String> {
    let path = root.join("zh").join("SUMMARY.md");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    Ok(text.lines().map(|s| s.to_string()).collect())
}

/// 读 SUMMARY 并拒绝空文件（避免基于空目录写入覆盖原目录）。
fn load_summary_lines(root: &Path) -> Result<Vec<String>, (i32, String)> {
    let lines = summary_lines(root).map_err(|err| (crate::EXIT_INPUT_MISSING, err))?;
    if lines.iter().all(|l| l.trim().is_empty()) {
        return Err((crate::EXIT_DATA_ERROR, "zh/SUMMARY.md 为空，拒绝写入".to_string()));
    }
    Ok(lines)
}

/// 三级匹配 `find_zh_doc`。
fn find_zh_doc(lines: &[String], slug: &str, title_en: Option<&str>) -> Option<String> {
    let joined = lines.join("\n");
    let lvl1 = Regex::new(&format!(r"\]\(([a-z0-9]/{}\.md)\)", regex::escape(slug))).ok()?;
    if let Some(c) = lvl1.captures(&joined)
        && let Some(m) = c.get(1)
        && !m.as_str().to_lowercase().contains("-see-")
    {
        return Some(m.as_str().to_string());
    }
    let target = format!("{}.md", slug.to_lowercase());
    let mut cands: Vec<String> = Vec::new();
    for line in lines {
        let Some(pm) = LINK_PATH_RE.captures(line) else {
            continue;
        };
        let path = pm.get(1).map_or("", |m| m.as_str());
        let link_text = &line[..pm.get(0).unwrap().start()];
        if path.to_lowercase().contains("-see-") || link_text.to_lowercase().contains("-see-") {
            continue;
        }
        if path.rsplit('/').next().unwrap_or("").to_lowercase() == target {
            cands.push(path.to_string());
        }
    }
    if !cands.is_empty() {
        cands.sort_by_key(|s| s.len());
        return cands.first().cloned();
    }
    if let Some(title) = title_en {
        let words: Vec<String> = TITLE_WORD_RE
            .find_iter(title)
            .map(|m| m.as_str().to_lowercase())
            .filter(|w| w.len() > 1)
            .collect();
        if words.len() >= 2 {
            let pat = format!(
                r"\b{}\b",
                words.iter().map(|w| regex::escape(w)).collect::<Vec<_>>().join(r"\s+")
            );
            let Ok(re) = Regex::new(&pat) else { return None };
            let mut hits: Vec<String> = Vec::new();
            for line in lines {
                let Some(pm) = LINK_PATH_RE.captures(line) else {
                    continue;
                };
                let path = pm.get(1).map_or("", |m| m.as_str());
                let link_text = &line[..pm.get(0).unwrap().start()];
                if path.to_lowercase().contains("-see-") || link_text.to_lowercase().contains("-see-") {
                    continue;
                }
                let hay = format!("{} {}", link_text, path.replace('/', " ")).to_lowercase();
                if re.is_match(&hay) {
                    hits.push(path.to_string());
                }
            }
            let uniq: HashSet<&String> = hits.iter().collect();
            if uniq.len() == 1 {
                return hits.first().cloned();
            }
        }
    }
    None
}

fn english_of(link_text: &str) -> String {
    let t = PAREN_TAIL_RE.replace(link_text, "").trim().to_string();
    let t = LEAD_NON_ALNUM_RE.replace(&t, "").to_string();
    t.to_lowercase()
}

pub(crate) fn utcnow_iso() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Howard Hinnant civil_from_days
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

fn write_json_verified(path: &Path, value: &Value) -> Result<(), String> {
    let data = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    write_atomic(path, &data)?;
    let back = std::fs::read_to_string(path).map_err(|e| format!("读回 {} 失败: {e}", path.display()))?;
    let parsed: Value = serde_json::from_str(&back).map_err(|e| format!("JSON 读回解析失败：{e}"))?;
    if parsed != *value {
        return Err(format!("JSON 读回不一致：{}", path.display()));
    }
    Ok(())
}

/// `summary_sync report`：全量对比 → `catalog-verdict.json`。
pub fn report(root: &Path) -> crate::Envelope {
    let catalog: Value = match std::fs::read_to_string(root.join("baseline").join("catalog.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
    {
        Some(v) => v,
        None => {
            return crate::Envelope::new("catalog.summary-report", crate::EXIT_INPUT_MISSING).with_errors(vec![
                crate::Diagnostic::error("E_SUMMARY", "baseline/catalog.json 不可读"),
            ]);
        }
    };
    let items = catalog
        .get("items")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    let lines = match load_summary_lines(root) {
        Ok(l) => l,
        Err((code, err)) => return fail("catalog.summary-report", code, err),
    };
    let mut mapped: HashMap<String, String> = HashMap::new();
    let mut add: Vec<Value> = Vec::new();
    for it in &items {
        let Some(slug) = it.get("slug").and_then(|x| x.as_str()) else {
            continue;
        };
        if it
            .get("alias_of")
            .and_then(|x| x.as_str())
            .is_some_and(|s| !s.is_empty())
        {
            continue;
        }
        let title = it.get("title").and_then(|x| x.as_str());
        if let Some(zh) = find_zh_doc(&lines, slug, title) {
            mapped.insert(slug.to_string(), zh);
        } else {
            add.push(json!({
                "slug": slug,
                "title_en": it.get("title").cloned().unwrap_or(Value::Null),
                "authors": it.get("authors").cloned().unwrap_or(Value::Null),
                "proposed_file": format!("{}/{}.md", slug.chars().next().unwrap_or('?'), slug_file(slug)),
                "disposition": "ADD（需人工定中文标题）",
            }));
        }
    }
    let mapped_paths: HashSet<&String> = mapped.values().collect();
    let mut title_index: HashMap<String, String> = HashMap::new();
    let mut title_count: HashMap<String, usize> = HashMap::new();
    for it in &items {
        let t = it.get("title").and_then(|x| x.as_str()).unwrap_or("");
        let norm = NON_ALNUM_RE.replace_all(&t.to_lowercase(), "").to_string();
        if !norm.is_empty() {
            title_index
                .entry(norm.clone())
                .or_insert_with(|| it.get("slug").and_then(|x| x.as_str()).unwrap_or("").to_string());
            *title_count.entry(norm).or_insert(0) += 1;
        }
    }
    let mut remove: Vec<Value> = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        let Some(pm) = LINK_PATH_RE.captures(line) else {
            continue;
        };
        let path = pm.get(1).map_or("", |m| m.as_str());
        if !SLUG_PATH_RE.is_match(path) {
            continue;
        }
        if path.to_lowercase().contains("-see-") {
            continue;
        }
        if mapped_paths.contains(&path.to_string()) {
            continue;
        }
        let base = path.rsplit('/').next().unwrap_or("").split('.').next().unwrap_or("");
        let link_text = LINK_TEXT_RE
            .captures(line)
            .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
            .unwrap_or_else(|| base.to_string());
        let en = english_of(&link_text);
        let norm = NON_ALNUM_RE.replace_all(&en, "").to_string();
        let rev = title_index.get(&norm);
        let ambiguous = title_count.get(&norm).copied().unwrap_or(0) > 1;
        if rev.is_some() && !ambiguous {
            continue;
        }
        if ambiguous {
            remove.push(json!({
                "line": idx + 1,
                "path": path,
                "disposition": "REMOVE/RENAME 候选（上游同题歧义，标题反查无法定案，需逐行人工裁定）",
            }));
        } else {
            remove.push(json!({
                "line": idx + 1,
                "path": path,
                "disposition": "REMOVE/RENAME 候选（上游无对应；若字母目录中有同义 ADD 则为改名对）",
            }));
        }
    }
    let verdict_path = root
        .join("specs")
        .join("001-sep-sync-pipeline")
        .join("catalog-verdict.json");
    let doc = json!({
        "generated_at": utcnow_iso(),
        "add": add,
        "remove": remove,
        "mapped": mapped.len(),
    });
    if let Err(err) = write_json_verified(&verdict_path, &doc) {
        return crate::Envelope::new("catalog.summary-report", crate::EXIT_DATA_ERROR)
            .with_errors(vec![crate::Diagnostic::error("E_SUMMARY", err)]);
    }
    crate::Envelope::new("catalog.summary-report", crate::EXIT_OK).with_data(json!({
        "add": doc["add"].as_array().map_or(0, |x| x.len()),
        "remove": doc["remove"].as_array().map_or(0, |x| x.len()),
        "mapped": doc["mapped"],
        "verdict": "specs/001-sep-sync-pipeline/catalog-verdict.json",
    }))
}

static SUMMARY_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\s*)\* \[(.*)\]\(([^)]*)\)\s*$").unwrap());
static SUMMARY_PATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]/[A-Za-z0-9][A-Za-z0-9.\-]*\.md$").unwrap());
static INDENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\s*)\* \[").unwrap());
static PAREN_TAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\(([^)]*)\)\s*$").unwrap());
static LEAD_NON_ALNUM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[^A-Za-z0-9\*\[\]]*").unwrap());

fn load_json(root: &Path, rel: &str) -> Option<Value> {
    std::fs::read_to_string(root.join(rel))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
}

fn baseline(root: &Path) -> Option<Value> {
    load_json(root, "baseline/entries.json")
}

fn save_baseline(root: &Path, value: &Value) -> Result<(), String> {
    write_json_verified(&root.join("baseline").join("entries.json"), value)
}

fn entry_from_baseline(root: &Path, slug: &str) -> Option<Value> {
    baseline(root)?
        .get("entries")?
        .as_array()?
        .iter()
        .find(|r| r.get("slug").and_then(|x| x.as_str()) == Some(slug))
        .cloned()
}

fn display_authors(v: Option<&Value>) -> String {
    let Some(arr) = v.and_then(|x| x.as_array()) else {
        return String::new();
    };
    let mut out = Vec::new();
    for a in arr {
        let Some(s) = a.as_str() else { continue };
        if let Some((last, first)) = s.split_once(',') {
            out.push(format!("{} {}", first.trim(), last.trim()));
        } else {
            out.push(s.to_string());
        }
    }
    out.join("、")
}

fn upstream_items(root: &Path) -> Vec<Value> {
    load_json(root, "baseline/catalog.json")
        .and_then(|v| v.get("items").and_then(|x| x.as_array()).cloned())
        .unwrap_or_default()
}

fn latest_snapshot(root: &Path) -> Option<Vec<String>> {
    let dir = root.join("html").join("_catalog");
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with("-contents.html"))
        .collect();
    names.sort();
    let name = names.last()?.clone();
    let text = std::fs::read_to_string(root.join("html").join("_catalog").join(name)).ok()?;
    let full = crate::parser::parse_catalog_full(&text);
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for it in full.get("items").and_then(|x| x.as_array()).into_iter().flatten() {
        let Some(slug) = it.get("slug").and_then(|x| x.as_str()) else {
            continue;
        };
        let alias = it.get("alias_of").and_then(|x| x.as_str()).unwrap_or("");
        if alias.is_empty() && seen.insert(slug.to_string()) {
            out.push(slug.to_string());
        }
    }
    Some(out)
}

fn summary_slug_lines(lines: &[String]) -> HashMap<String, (usize, String)> {
    let mut out = HashMap::new();
    for (i, ln) in lines.iter().enumerate() {
        let Some(m) = SUMMARY_LINE_RE.captures(ln) else {
            continue;
        };
        let path = m.get(3).map_or("", |x| x.as_str());
        if !SUMMARY_PATH_RE.is_match(path) {
            continue;
        }
        let title = m.get(2).map_or("", |x| x.as_str());
        if title.contains("— see") || title.trim_start().starts_with('*') {
            continue;
        }
        let base = path.rsplit('/').next().unwrap_or("");
        let stem = base.trim_end_matches(".md");
        out.insert(stem.to_string(), (i, ln.clone()));
    }
    out
}

fn write_summary_lines(root: &Path, lines: &[String]) -> Result<(), String> {
    write_atomic(&root.join("zh").join("SUMMARY.md"), &lines.join("\n"))
}

fn walk_md(root: &Path, out: &mut Vec<std::path::PathBuf>) {
    let skip = [
        ".git",
        ".gitbook",
        "node_modules",
        "en",
        "script",
        "html",
        "__pycache__",
    ];
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.filter_map(|x| x.ok()) {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            // 不复用会跟随链接的 p.is_dir()：symlink／reparse 一律跳过（089 SEP-001 同类防线）。
            let Ok(meta) = std::fs::symlink_metadata(&p) else {
                continue;
            };
            if crate::atomic_file::is_link_or_reparse(&meta) {
                continue;
            }
            if meta.is_dir() {
                if !skip.contains(&name.as_str()) {
                    stack.push(p);
                }
            } else if meta.is_file() && name.ends_with(".md") {
                out.push(p);
            }
        }
    }
}

/// `migrate-plan`：存量文件名 → slug 计划（dry-run JSON）。
pub fn migrate_plan(root: &Path) -> crate::Envelope {
    let upstream = upstream_items(root);
    let lines = match load_summary_lines(root) {
        Ok(l) => l,
        Err((code, err)) => return fail("catalog.migrate-plan", code, err),
    };
    let mut plan: Vec<Value> = Vec::new();
    let mut phase2 = 0usize;
    for it in &upstream {
        let Some(slug) = it.get("slug").and_then(|x| x.as_str()) else {
            continue;
        };
        let alias = it.get("alias_of").and_then(|x| x.as_str()).unwrap_or("");
        if !alias.is_empty() {
            continue;
        }
        let Some(zh) = find_zh_doc(&lines, slug, it.get("title").and_then(|x| x.as_str())) else {
            continue;
        };
        let letter = match check_slug(slug, "slug") {
            Ok(c) => c,
            Err(err) => return fail("catalog.migrate-plan", crate::EXIT_DATA_ERROR, err),
        };
        let letter_s = letter.to_string();
        let parts: Vec<&str> = zh.rsplitn(2, '/').collect();
        let (dir, file) = if parts.len() == 2 {
            (parts[1], parts[0])
        } else {
            ("", zh.as_str())
        };
        let new = if file == "README.md" {
            format!("{letter_s}/README.md")
        } else if !dir.is_empty() && dir != letter_s.as_str() {
            phase2 += 1;
            continue;
        } else {
            format!("{letter_s}/{}.md", slug_file(slug))
        };
        if new != zh {
            plan.push(json!({"old": zh, "new": new, "slug": slug}));
        }
    }
    let doc = json!({
        "generated_at": utcnow_iso(),
        "renames": plan,
        "phase2_cluster_children": phase2,
        "note": "dry-run 计划；执行需 git mv + 全库链接改写，且应等并行会话停止写入后进行",
    });
    let path = root
        .join("specs")
        .join("001-sep-sync-pipeline")
        .join("migration-plan.json");
    if let Err(err) = write_json_verified(&path, &doc) {
        return crate::Envelope::new("catalog.migrate-plan", crate::EXIT_DATA_ERROR)
            .with_errors(vec![crate::Diagnostic::error("E_SUMMARY", err)]);
    }
    crate::Envelope::new("catalog.migrate-plan", crate::EXIT_OK).with_data(json!({
        "file_renames": doc["renames"].as_array().map_or(0, |x| x.len()),
        "phase2_cluster_children": phase2,
    }))
}

/// `mu-lu-s-dedupe`：保留首次出现，删除重复链接行。
pub fn mu_lu_s_dedupe(root: &Path) -> crate::Envelope {
    let path = root.join("zh").join("mu-lu-s.md");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(err) => {
            return crate::Envelope::new("catalog.mu-lu-s-dedupe", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_SUMMARY", err.to_string())]);
        }
    };
    let mut seen: HashSet<String> = HashSet::new();
    let mut out: Vec<String> = Vec::new();
    let mut removed: Vec<String> = Vec::new();
    for ln in text.lines() {
        if let Some(pm) = LINK_PATH_RE.captures(ln) {
            let p = pm.get(1).map_or("", |m| m.as_str()).to_string();
            if seen.contains(&p) && ln.trim_start().starts_with('*') {
                removed.push(ln.trim().chars().take(80).collect());
                continue;
            }
            seen.insert(p);
        }
        out.push(ln.to_string());
    }
    // 089 SEP-042：原子写并保留原尾随换行（旧实现 fs::write 直写且丢尾换行）。
    if !removed.is_empty() {
        let trailing = if text.ends_with('\n') { "\n" } else { "" };
        let body = format!("{}{trailing}", out.join("\n"));
        if let Err(err) = crate::atomic_file::write_atomic_str(&path, &body) {
            return crate::Envelope::new("catalog.mu-lu-s-dedupe", crate::EXIT_DATA_ERROR)
                .with_errors(vec![crate::Diagnostic::error("E_WRITE", err.to_string())]);
        }
    }
    crate::Envelope::new("catalog.mu-lu-s-dedupe", crate::EXIT_OK).with_data(json!({
        "duplicates_removed": removed.len(),
        "lines": removed,
    }))
}

/// `build-mulu`：从 `zh/mu-lu-s.md` 现状抽归类账＋骨架写 `baseline/mulu-map.json`
/// （建账动作，非判定；原 Python `check_catalog_network.py --build-mulu` 承接，specs/054 A6）。
///
/// 数据行＝链接行／组行，`order` 按出现序从 0 递增；其余行进 `skeleton.fixed_rows`
/// （`[锚, 文本]`，锚＝下一条数据行的 `order`；锚 ≥ 数据行数入 `tail`）；锚 0 的骨架行
/// 另冗余入 `head`（重放只走 `fixed_rows`，避免双插）。
pub fn build_mulu(root: &Path) -> crate::Envelope {
    let path = root.join("zh").join("mu-lu-s.md");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(err) => {
            return crate::Envelope::new("catalog.build-mulu", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_SUMMARY", err.to_string())]);
        }
    };
    let mut rows: Vec<Value> = Vec::new();
    let mut skeleton: Vec<(i64, String)> = Vec::new();
    let mut order: i64 = 0;
    let mut links = 0usize;
    let mut groups = 0usize;
    for ln in text.split('\n') {
        if let Some(c) = MULU_ROW_RE.captures(ln) {
            let indent = c.get(1).map_or(0, |m| m.as_str().chars().count());
            rows.push(json!({
                "kind": "link",
                "path": c.get(3).map_or("", |m| m.as_str()),
                "text": c.get(2).map_or("", |m| m.as_str()),
                "indent": indent,
                "order": order,
            }));
            links += 1;
            order += 1;
        } else if let Some(c) = MULU_GROUP_RE.captures(ln) {
            let indent = c.get(1).map_or(0, |m| m.as_str().chars().count());
            rows.push(json!({
                "kind": "group",
                "text": c.get(2).map_or("", |m| m.as_str()),
                "indent": indent,
                "order": order,
            }));
            groups += 1;
            order += 1;
        } else {
            skeleton.push((order, ln.to_string()));
        }
    }
    let mut fixed: Vec<Value> = Vec::new();
    let mut tail: Vec<Value> = Vec::new();
    let mut head: Vec<Value> = Vec::new();
    for (anchor, line) in skeleton {
        if anchor >= order {
            tail.push(json!(line));
        } else {
            if anchor == 0 {
                head.push(json!(line));
            }
            fixed.push(json!([anchor, line]));
        }
    }
    let data = json!({
        "rows": rows.len(),
        "links": links,
        "groups": groups,
        "fixed": fixed.len(),
        "head": head.len(),
        "tail": tail.len(),
        "map": "baseline/mulu-map.json",
    });
    let doc = json!({
        "source": "zh/mu-lu-s.md",
        "rows": rows,
        "skeleton": {"fixed_rows": fixed, "head": head, "tail": tail},
    });
    if let Err(err) = write_json_verified(&root.join("baseline").join("mulu-map.json"), &doc) {
        return crate::Envelope::new("catalog.build-mulu", crate::EXIT_DATA_ERROR)
            .with_errors(vec![crate::Diagnostic::error("E_SUMMARY", err)]);
    }
    crate::Envelope::new("catalog.build-mulu", crate::EXIT_OK).with_data(data)
}

/// `apply-remove`：SUMMARY 行 + stub + baseline 清理（默认 dry-run）。
pub fn apply_remove(root: &Path, slug: &str, yes: bool) -> crate::Envelope {
    if let Err(err) = check_slug(slug, "slug") {
        return fail("catalog.summary-remove", crate::EXIT_DATA_ERROR, err);
    }
    let lines = match load_summary_lines(root) {
        Ok(l) => l,
        Err((code, err)) => return fail("catalog.summary-remove", code, err),
    };
    let Some(zh) = find_zh_doc(&lines, slug, None) else {
        return crate::Envelope::new("catalog.summary-remove", crate::EXIT_DATA_ERROR).with_errors(vec![
            crate::Diagnostic::error("E_SUMMARY", format!("SUMMARY 中找不到 {slug} 的条目")),
        ]);
    };
    let full = match guarded_zh_path(root, &zh) {
        Ok(p) => p,
        Err(err) => return fail("catalog.summary-remove", crate::EXIT_DATA_ERROR, err),
    };
    let mut refs: Vec<String> = Vec::new();
    let mut files = Vec::new();
    walk_md(root, &mut files);
    for p in files {
        if let Ok(t) = std::fs::read_to_string(&p)
            && t.contains(&zh)
        {
            refs.push(p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/"));
        }
    }
    let mut plan = json!({
        "slug": slug,
        "summary_line": zh,
        "delete_file": zh,
        "policy": "FR-022 上游删除→stub 一并删除",
        "referenced_by": refs,
    });
    if !yes {
        plan["note"] = json!("dry-run：确认后加 --yes 执行");
        return crate::Envelope::new("catalog.summary-remove", crate::EXIT_OK).with_data(plan);
    }
    let kept: Vec<String> = lines
        .into_iter()
        .filter(|ln| !(ln.contains(&zh) && ln.contains(&format!("]({zh})"))))
        .collect();
    let mut errors: Vec<String> = Vec::new();
    let mut txn = FileTxn::new();
    if full.exists() {
        match std::fs::metadata(&full) {
            Ok(m) if m.is_file() => {
                if let Err(e) = txn.remove_file(&full) {
                    errors.push(e);
                }
            }
            Ok(_) => errors.push(format!("{} 不是普通文件，拒绝删除", full.display())),
            Err(e) => errors.push(format!("读取 {} 元数据失败：{e}", full.display())),
        }
        if errors.is_empty() && full.exists() {
            errors.push(format!("删除后复核仍存在：{}", full.display()));
        }
    }
    if errors.is_empty() {
        let summary_path = root.join("zh").join("SUMMARY.md");
        if let Err(e) = txn.snapshot(&summary_path) {
            errors.push(format!("快照 zh/SUMMARY.md 失败：{e}"));
        } else if let Err(err) = write_summary_lines(root, &kept) {
            errors.push(format!("写 zh/SUMMARY.md 失败：{err}"));
        }
    }
    if errors.is_empty()
        && let Some(mut base) = baseline(root)
    {
        let entries: Vec<Value> = base["entries"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter(|r| r.get("slug").and_then(|x| x.as_str()) != Some(slug))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        base["entries"] = Value::Array(entries);
        base["updated_at"] = json!(utcnow_iso());
        let base_path = root.join("baseline").join("entries.json");
        if let Err(e) = txn.snapshot(&base_path) {
            errors.push(format!("快照 baseline/entries.json 失败：{e}"));
        } else if let Err(err) = save_baseline(root, &base) {
            errors.push(format!("写 baseline/entries.json 失败：{err}"));
        }
    }
    if !errors.is_empty() {
        let rb = txn.rollback();
        if !rb.is_empty() {
            errors.push(format!("回滚失败：{}", rb.join("；")));
        }
        return fail("catalog.summary-remove", crate::EXIT_DATA_ERROR, errors.join("；"));
    }
    plan["executed"] = json!(true);
    crate::Envelope::new("catalog.summary-remove", crate::EXIT_OK).with_data(plan)
}

/// `apply-add`：SUMMARY 插入 + 建桩 + baseline.zh_doc + 转换。
pub fn apply_add(
    root: &Path,
    slug: &str,
    title_zh: &str,
    file_name: Option<&str>,
    en_lint_gate: bool,
) -> crate::Envelope {
    let letter = match check_slug(slug, "slug") {
        Ok(c) => c,
        Err(err) => return fail("catalog.summary-add", crate::EXIT_DATA_ERROR, err),
    };
    let Some(rec) = entry_from_baseline(root, slug) else {
        return crate::Envelope::new("catalog.summary-add", crate::EXIT_DATA_ERROR).with_errors(vec![
            crate::Diagnostic::error("E_SUMMARY", format!("词条 {slug} 不在基线，先 fetch_entry")),
        ]);
    };
    let title_en = rec.get("title").and_then(|x| x.as_str()).unwrap_or("");
    if title_en.is_empty() {
        return crate::Envelope::new("catalog.summary-add", crate::EXIT_DATA_ERROR)
            .with_errors(vec![crate::Diagnostic::error("E_SUMMARY", "基线记录缺 title")]);
    }
    let fname = slug_file(file_name.unwrap_or(slug));
    let rel = format!("{letter}/{fname}.md");
    if root.join("zh").join(&rel).exists() {
        return crate::Envelope::new("catalog.summary-add", crate::EXIT_DATA_ERROR).with_errors(vec![
            crate::Diagnostic::error("E_SUMMARY", format!("目标文件已存在: {rel}")),
        ]);
    }
    let authors = display_authors(rec.get("authors"));
    let link_text = if authors.is_empty() {
        format!("{title_zh} {title_en}")
    } else {
        format!("{title_zh} {title_en} ({authors})")
    };
    let mut lines = match load_summary_lines(root) {
        Ok(l) => l,
        Err((code, err)) => return fail("catalog.summary-add", code, err),
    };
    let new_line = format!("* [{link_text}]({rel})");
    let mut ins: Option<usize> = None;
    let mut where_ = "append（上游顺序无锚点，回退尾部）".to_string();
    if let Some(order) = latest_snapshot(root)
        && let Some(idx) = order.iter().position(|s| s == slug)
    {
        let slug_lines = summary_slug_lines(&lines);
        let prevs: Vec<&String> = order[..idx]
            .iter()
            .rev()
            .filter(|s| slug_lines.contains_key(*s))
            .collect();
        let nexts: Vec<&String> = order[idx + 1..]
            .iter()
            .filter(|s| slug_lines.contains_key(*s))
            .collect();
        let mut anchor_line: Option<&String> = None;
        if let Some(p) = prevs.first() {
            let (i, ln) = &slug_lines[*p];
            ins = Some(i + 1);
            where_ = format!("after {p}");
            anchor_line = Some(ln);
        } else if let Some(n) = nexts.first() {
            let (i, ln) = &slug_lines[*n];
            ins = Some(*i);
            where_ = format!("before {n}");
            anchor_line = Some(ln);
        }
        if let Some(ln) = anchor_line {
            let ind = INDENT_RE
                .captures(ln)
                .and_then(|m| m.get(1).map(|x| x.as_str().to_string()))
                .unwrap_or_default();
            let idx = ins.unwrap_or(lines.len());
            lines.insert(idx, format!("{ind}{new_line}"));
            ins = Some(idx);
        }
    }
    if ins.is_none() {
        ins = Some(lines.len());
        lines.push(new_line);
    }
    let inserted_at = ins.unwrap_or(lines.len());
    let full = root.join("zh").join(&rel);
    let mut txn = FileTxn::new();
    if let Err(err) = txn.write_atomic(&full, &format!("# {link_text}\n")) {
        let rb = txn.rollback();
        let mut msg = format!("写桩文件失败：{err}");
        if !rb.is_empty() {
            msg.push_str(&format!("；回滚失败：{}", rb.join("；")));
        }
        return fail("catalog.summary-add", crate::EXIT_DATA_ERROR, msg);
    }
    if !full.is_file() {
        let rb = txn.rollback();
        let mut msg = format!("桩文件写后缺失：{}", full.display());
        if !rb.is_empty() {
            msg.push_str(&format!("；回滚失败：{}", rb.join("；")));
        }
        return fail("catalog.summary-add", crate::EXIT_DATA_ERROR, msg);
    }
    let summary_path = root.join("zh").join("SUMMARY.md");
    if let Err(err) = txn.snapshot(&summary_path) {
        let rb = txn.rollback();
        let mut msg = format!("快照 zh/SUMMARY.md 失败：{err}");
        if !rb.is_empty() {
            msg.push_str(&format!("；回滚失败：{}", rb.join("；")));
        }
        return fail("catalog.summary-add", crate::EXIT_DATA_ERROR, msg);
    }
    if let Err(err) = write_summary_lines(root, &lines) {
        let rb = txn.rollback();
        let mut msg = format!("写 zh/SUMMARY.md 失败：{err}");
        if !rb.is_empty() {
            msg.push_str(&format!("；回滚失败：{}", rb.join("；")));
        }
        return fail("catalog.summary-add", crate::EXIT_DATA_ERROR, msg);
    }
    if let Some(mut base) = baseline(root) {
        if let Some(entries) = base.get_mut("entries").and_then(|x| x.as_array_mut()) {
            for r in entries {
                if r.get("slug").and_then(|x| x.as_str()) == Some(slug) {
                    r["zh_doc"] = json!(format!("zh/{rel}"));
                    break;
                }
            }
        }
        base["updated_at"] = json!(utcnow_iso());
        let base_path = root.join("baseline").join("entries.json");
        if let Err(e) = txn.snapshot(&base_path) {
            let rb = txn.rollback();
            let mut msg = format!("快照 baseline/entries.json 失败：{e}");
            if !rb.is_empty() {
                msg.push_str(&format!("；回滚失败：{}", rb.join("；")));
            }
            return fail("catalog.summary-add", crate::EXIT_DATA_ERROR, msg);
        }
        if let Err(err) = save_baseline(root, &base) {
            let rb = txn.rollback();
            let mut msg = format!("写 baseline/entries.json 失败：{err}");
            if !rb.is_empty() {
                msg.push_str(&format!("；回滚失败：{}", rb.join("；")));
            }
            return fail("catalog.summary-add", crate::EXIT_DATA_ERROR, msg);
        }
    }
    let conv = crate::yuanwen::entry_slug(root, slug, true, true);
    let mut data = json!({
        "added": slug,
        "file": rel,
        "summary_line": inserted_at + 1,
        "anchor": where_,
        "link_text": link_text,
        "convert_ok": conv.ok,
        "todo": format!("git add zh/{rel} zh/SUMMARY.md baseline/entries.json 后提交"),
    });
    // 1.1 门（073-A2.2b）：转换后对现盘 en 件（主件＋补充件）只读复检。
    // 默认只报告；`--en-lint-gate` 时红→EXIT_VIOLATION（本命令 1 未被占用）。
    let gate = crate::checks::en_lint::lint_slugs(root, &[slug.to_string()], en_lint_gate);
    let mut code = crate::EXIT_OK;
    if en_lint_gate && gate.get("status").and_then(|v| v.as_str()) == Some("fail") {
        code = crate::EXIT_VIOLATION;
    }
    data["en_gate"] = gate;
    crate::Envelope::new("catalog.summary-add", code).with_data(data)
}

/// 回滚 `git mv`：优先反向 `git mv` 以同步索引；失败退回文件系统 rename。
fn rollback_git_mv(root: &Path, from_zh: &str, to_zh: &str) -> Result<(), String> {
    let status = std::process::Command::new("git")
        .args(["mv", "--force", &format!("zh/{from_zh}"), &format!("zh/{to_zh}")])
        .current_dir(root)
        .status();
    if status.map(|s| s.success()).unwrap_or(false) {
        return Ok(());
    }
    let from = root.join("zh").join(from_zh);
    let to = root.join("zh").join(to_zh);
    if let Some(parent) = to.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::rename(&from, &to).map_err(|e| format!("回滚文件移动失败（{from_zh}→{to_zh}）：{e}"))
}

/// `apply-rename`：git mv + 全库链接改写 + baseline 更新（默认 dry-run）。
pub fn apply_rename(root: &Path, slug: &str, new_slug: &str, yes: bool) -> crate::Envelope {
    if let Err(err) = check_slug(slug, "slug") {
        return fail("catalog.summary-rename", crate::EXIT_DATA_ERROR, err);
    }
    let new_letter = match check_slug(new_slug, "new_slug") {
        Ok(c) => c,
        Err(err) => return fail("catalog.summary-rename", crate::EXIT_DATA_ERROR, err),
    };
    let lines = match load_summary_lines(root) {
        Ok(l) => l,
        Err((code, err)) => return fail("catalog.summary-rename", code, err),
    };
    let Some(old_zh) = find_zh_doc(&lines, slug, None) else {
        return crate::Envelope::new("catalog.summary-rename", crate::EXIT_DATA_ERROR).with_errors(vec![
            crate::Diagnostic::error("E_SUMMARY", format!("SUMMARY 中找不到 {slug} 的条目")),
        ]);
    };
    if let Err(err) = guarded_zh_path(root, &old_zh) {
        return fail("catalog.summary-rename", crate::EXIT_DATA_ERROR, err);
    }
    let new_zh = format!("{new_letter}/{}.md", slug_file(new_slug));
    let mut refs = Vec::new();
    let mut files = Vec::new();
    walk_md(root, &mut files);
    for p in files {
        if let Ok(t) = std::fs::read_to_string(&p)
            && t.contains(&old_zh)
        {
            refs.push(p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/"));
        }
    }
    let mut plan = json!({
        "slug": slug,
        "new_slug": new_slug,
        "old": old_zh,
        "new": new_zh,
        "policy": "FR-022 文件名同步改",
        "links_to_rewrite": refs,
    });
    if !yes {
        plan["note"] = json!("dry-run：确认后加 --yes 执行");
        return crate::Envelope::new("catalog.summary-rename", crate::EXIT_OK).with_data(plan);
    }
    let status = std::process::Command::new("git")
        .args(["mv", &format!("zh/{old_zh}"), &format!("zh/{new_zh}")])
        .current_dir(root)
        .status();
    if !status.map(|s| s.success()).unwrap_or(false) {
        return crate::Envelope::new("catalog.summary-rename", crate::EXIT_DATA_ERROR).with_errors(vec![
            crate::Diagnostic::error("E_SUMMARY", format!("git mv 失败：{old_zh} → {new_zh}")),
        ]);
    }
    let moved_rel = format!("zh/{old_zh}");
    let new_rel = format!("zh/{new_zh}");
    let mut errors: Vec<String> = Vec::new();
    let mut txn = FileTxn::new();
    for rel in &refs {
        // 被移动文件自身若含旧链接，改写目标落在新路径。
        let (label, p) = if rel == &moved_rel {
            (new_rel.clone(), root.join(&new_rel))
        } else {
            (rel.clone(), root.join(rel))
        };
        let t = match std::fs::read_to_string(&p) {
            Ok(t) => t,
            Err(e) => {
                errors.push(format!("读 {label} 失败：{e}"));
                continue;
            }
        };
        let mut nt = t.replace(&old_zh, &new_zh);
        if rel == "zh/SUMMARY.md" {
            match Regex::new(&format!(r"(?<![\w-]){}(?![\w-])", regex::escape(slug))) {
                Ok(re) => nt = re.replace_all(&nt, new_slug).to_string(),
                Err(e) => {
                    errors.push(format!("构造 slug 正则失败（{slug}）：{e}"));
                    continue;
                }
            }
        }
        if let Err(e) = txn.write_atomic(&p, &nt) {
            errors.push(format!("改写 {label} 失败：{e}"));
        } else if !p.is_file() {
            errors.push(format!("改写后复核缺失：{label}"));
        }
    }
    if errors.is_empty()
        && let Some(mut base) = baseline(root)
    {
        if let Some(entries) = base.get_mut("entries").and_then(|x| x.as_array_mut()) {
            for r in entries {
                if r.get("slug").and_then(|x| x.as_str()) == Some(slug) {
                    r["slug"] = json!(new_slug);
                    r["zh_doc"] = json!(format!("zh/{new_zh}"));
                }
            }
        }
        base["updated_at"] = json!(utcnow_iso());
        let base_path = root.join("baseline").join("entries.json");
        if let Err(e) = txn.snapshot(&base_path) {
            errors.push(format!("快照 baseline/entries.json 失败：{e}"));
        } else if let Err(err) = save_baseline(root, &base) {
            errors.push(format!("写 baseline/entries.json 失败：{err}"));
        }
    }
    if !errors.is_empty() {
        let rb = txn.rollback();
        if !rb.is_empty() {
            errors.push(format!("回滚文件失败：{}", rb.join("；")));
        }
        if let Err(e) = rollback_git_mv(root, &new_zh, &old_zh) {
            errors.push(e);
        }
        return fail("catalog.summary-rename", crate::EXIT_DATA_ERROR, errors.join("；"));
    }
    plan["executed"] = json!(true);
    crate::Envelope::new("catalog.summary-rename", crate::EXIT_OK).with_data(plan)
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
        let root = std::env::temp_dir().join(format!("sep-ssync-{}-{tag}-{nanos}", std::process::id()));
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
    fn english_title_extraction() {
        assert_eq!(english_of("中文 Title (Author)"), "title");
    }

    #[test]
    fn slug_file_sanitizes() {
        assert_eq!(slug_file("a/b c"), "a_b_c");
    }

    #[test]
    fn utcnow_iso_matches_pattern() {
        let s = utcnow_iso();
        let re = Regex::new(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$").expect("re");
        assert!(re.is_match(&s), "{s}");
    }

    #[test]
    fn find_zh_doc_three_levels() {
        let lines = vec!["* [Alpha](a/alpha.md)".to_string(), "* [Beta](b/beta.md)".to_string()];
        // 一级：精确 slug
        assert_eq!(find_zh_doc(&lines, "alpha", None), Some("a/alpha.md".to_string()));
        // 一级遇 -see- 跳过；二级同名文件
        let lines2 = vec!["* [Alpha See](c/alpha-see-x.md)".to_string()];
        assert_eq!(find_zh_doc(&lines2, "alpha", None), None);
        // 三级：英文标题全词唯一命中
        let lines3 = vec!["* [Natural Kind Theory](d/nat.md)".to_string()];
        assert_eq!(
            find_zh_doc(&lines3, "gamma", Some("Natural Kind Theory")),
            Some("d/nat.md".to_string())
        );
        // 多条命中 → 歧义返回 None
        let lines4 = vec![
            "* [A Natural Kind](a/n.md)".to_string(),
            "* [B Natural Kind](b/n.md)".to_string(),
        ];
        assert_eq!(find_zh_doc(&lines4, "gamma", Some("Natural Kind")), None);
        // 单字标题词过滤后不足两词 → None
        let lines5 = vec!["* [The X](x/x.md)".to_string()];
        assert_eq!(find_zh_doc(&lines5, "gamma", Some("The X")), None);
    }

    #[test]
    fn display_authors_formats_each_kind() {
        assert_eq!(display_authors(None), "");
        let v = json!(["Douven, Igor", "单独的", 42]);
        assert_eq!(display_authors(Some(&v)), "Igor Douven、单独的");
        assert_eq!(display_authors(Some(&json!("not array"))), "");
    }

    #[test]
    fn summary_slug_lines_skips_alias_placeholder_and_non_slug() {
        let lines: Vec<String> = vec![
            "* [Alpha](a/alpha.md)".to_string(),
            "  * [Beta](b/beta.md)".to_string(),
            "* [别名](x/alias.md) — see y".to_string(),
            "* \\*占位分组".to_string(),
            "* [README](README.md)".to_string(),
            "* \u{5b57}面行".to_string(),
        ];
        let m = summary_slug_lines(&lines);
        assert!(m.contains_key("alpha"));
        assert!(m.contains_key("beta"));
        assert!(!m.contains_key("alias"));
        assert!(!m.contains_key("README"));
        assert_eq!(m["alpha"].0, 0);
    }

    #[test]
    fn baseline_helpers_roundtrip() {
        let root = unique("base");
        write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [{"slug": "demo", "title": "Demo"}]}).to_string(),
        );
        assert!(entry_from_baseline(&root, "demo").is_some());
        assert!(entry_from_baseline(&root, "nope").is_none());
        let mut v = baseline(&root).expect("baseline");
        v["entries"].as_array_mut().expect("arr").push(json!({"slug": "two"}));
        save_baseline(&root, &v).expect("save");
        assert!(entry_from_baseline(&root, "two").is_some());
        // 缺文件 → None
        let empty = unique("nobase");
        assert!(baseline(&empty).is_none());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn write_json_verified_creates_parent() {
        let root = unique("wj");
        let p = root.join("deep/x.json");
        write_json_verified(&p, &json!({"a": 1})).expect("write");
        assert!(p.is_file());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn latest_snapshot_parses_newest_catalog_html() {
        let root = unique("snap");
        // 需要可解析的 catalog HTML；无文件 → None
        assert!(latest_snapshot(&root).is_none());
        fs::remove_dir_all(&root).ok();
    }

    // ---- 080 补遗：summary_sync 写路径端到端 ----

    const SS_HTML: &str = "<!DOCTYPE html><html><head><meta name=\"citation_title\" content=\"Alpha Entry\"><meta name=\"citation_author\" content=\"Author, A.\"></head><body><!-- BEGIN ARTICLE HTML --><h1>Alpha Entry</h1><div id=\"pubinfo\"><em>First published Mon Jan 1, 2024</em></div><p>Body text.</p><!-- END ARTICLE HTML --></body></html>";

    fn ss_fixture(tag: &str) -> std::path::PathBuf {
        let root = unique(tag);
        write(&root, "zh/SUMMARY.md", "* [Alpha](a/alpha.md)\n* [Beta](b/beta.md)\n");
        write(&root, "zh/a/alpha.md", "# Alpha\n\n正文 [Beta](b/beta.md)\n");
        write(&root, "zh/b/beta.md", "# Beta\n\n见 [Alpha](a/alpha.md)\n");
        write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [
                {"slug": "alpha", "title": "Alpha Entry", "authors": ["Author, A."]},
                {"slug": "beta", "title": "Beta"}
            ]})
            .to_string(),
        );
        root
    }

    #[test]
    fn mu_lu_s_dedupe_removes_repeated_links() {
        let root = unique("dedupe");
        assert_eq!(mu_lu_s_dedupe(&root).exit_code, crate::EXIT_INPUT_MISSING);
        let text = "# 目录\n* [Alpha](a/alpha.md)\n* [Beta](b/beta.md)\n* [Alpha 重复](a/alpha.md)\n* [Gamma](c/gamma.md)\n* [Beta 重复](b/beta.md)\n";
        write(&root, "zh/mu-lu-s.md", text);
        let env = mu_lu_s_dedupe(&root);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["duplicates_removed"], 2);
        let lines = env.data["lines"].as_array().unwrap();
        assert_eq!(lines.len(), 2);
        let after = fs::read_to_string(root.join("zh/mu-lu-s.md")).unwrap();
        assert!(!after.contains("Alpha 重复") && !after.contains("Beta 重复"), "{after}");
        assert!(after.contains("a/alpha.md") && after.contains("b/beta.md") && after.contains("c/gamma.md"));
        // 幂等：已有去重结果再跑不再删除
        let env = mu_lu_s_dedupe(&root);
        assert_eq!(env.data["duplicates_removed"], 0);
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn build_mulu_extracts_rows_skeleton_and_tail() {
        let root = unique("mulubuild");
        let text = "---\noutline: [1, 6]\n---\n# H\n\n* [Alpha](a/alpha.md)\n\n## S\n\n  * [Beta](b/beta.md)\ntail\n";
        write(&root, "zh/mu-lu-s.md", text);
        let env = build_mulu(&root);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["rows"], 2);
        assert_eq!(env.data["links"], 2);
        assert_eq!(env.data["head"], 5);
        assert_eq!(env.data["tail"], 2);
        let doc: Value =
            serde_json::from_str(&fs::read_to_string(root.join("baseline/mulu-map.json")).unwrap()).unwrap();
        assert_eq!(doc["source"], "zh/mu-lu-s.md");
        let rows = doc["rows"].as_array().unwrap();
        assert_eq!(rows[0]["kind"], "link");
        assert_eq!(rows[0]["path"], "a/alpha.md");
        assert_eq!(rows[0]["text"], "Alpha");
        assert_eq!(rows[0]["indent"], 0);
        assert_eq!(rows[0]["order"], 0);
        assert_eq!(rows[1]["indent"], 2);
        assert_eq!(rows[1]["order"], 1);
        let fixed = doc["skeleton"]["fixed_rows"].as_array().unwrap();
        assert_eq!(fixed.len(), 8);
        assert_eq!(fixed[0], json!([0, "---"]));
        assert_eq!(fixed[5], json!([1, ""]));
        assert_eq!(fixed[6], json!([1, "## S"]));
        assert_eq!(doc["skeleton"]["head"].as_array().unwrap().len(), 5);
        assert_eq!(doc["skeleton"]["tail"], json!(["tail", ""]));
        // 缺文件 → EXIT_INPUT_MISSING
        let empty = unique("mulubuild-none");
        assert_eq!(build_mulu(&empty).exit_code, crate::EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).ok();
        fs::remove_dir_all(&empty).ok();
    }

    #[test]
    fn migrate_plan_reports_renames_and_cluster_children() {
        let root = unique("migrate");
        write(
            &root,
            "zh/SUMMARY.md",
            "* [Alpha](z/alpha.md)\n* [Beta](b/beta.md)\n* [Natural Kind Theory](n/old-name.md)\n",
        );
        write(
            &root,
            "baseline/catalog.json",
            &json!({"items": [
                {"slug": "alpha", "title": "Alpha"},
                {"slug": "beta", "title": "Beta"},
                {"slug": "natural-kind", "title": "Natural Kind Theory"},
                {"slug": "alias", "alias_of": "alpha", "title": "Alias"}
            ]})
            .to_string(),
        );
        let env = migrate_plan(&root);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["file_renames"], 1);
        assert_eq!(env.data["phase2_cluster_children"], 1);
        let plan: Value = serde_json::from_str(
            &fs::read_to_string(root.join("specs/001-sep-sync-pipeline/migration-plan.json")).unwrap(),
        )
        .unwrap();
        let renames = plan["renames"].as_array().unwrap();
        assert_eq!(renames.len(), 1);
        assert_eq!(renames[0]["old"], "n/old-name.md");
        assert_eq!(renames[0]["new"], "n/natural-kind.md");
        assert_eq!(renames[0]["slug"], "natural-kind");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn apply_remove_dry_run_then_executes() {
        let root = ss_fixture("remove");
        assert_eq!(apply_remove(&root, "ghost", false).exit_code, crate::EXIT_DATA_ERROR);
        // dry-run：只出计划，不动文件
        let env = apply_remove(&root, "alpha", false);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["summary_line"], "a/alpha.md");
        assert_eq!(env.data["delete_file"], "a/alpha.md");
        let refs = env.data["referenced_by"].as_array().unwrap();
        assert!(
            refs.iter().any(|r| r.as_str().unwrap_or("") == "zh/b/beta.md"),
            "{refs:?}"
        );
        assert!(root.join("zh/a/alpha.md").exists());
        // 执行
        let env = apply_remove(&root, "alpha", true);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["executed"], true);
        assert!(!root.join("zh/a/alpha.md").exists());
        let summary = fs::read_to_string(root.join("zh/SUMMARY.md")).unwrap();
        assert!(!summary.contains("a/alpha.md"), "{summary}");
        assert!(summary.contains("b/beta.md"), "{summary}");
        let base: Value =
            serde_json::from_str(&fs::read_to_string(root.join("baseline/entries.json")).unwrap()).unwrap();
        let slugs: Vec<&str> = base["entries"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|e| e["slug"].as_str())
            .collect();
        assert_eq!(slugs, vec!["beta"]);
        assert!(base.get("updated_at").is_some());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn apply_rename_dry_run_lists_references_and_missing() {
        let root = ss_fixture("rename");
        assert_eq!(
            apply_rename(&root, "ghost", "ghost2", false).exit_code,
            crate::EXIT_DATA_ERROR
        );
        let env = apply_rename(&root, "alpha", "alpha-new", false);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["old"], "a/alpha.md");
        assert_eq!(env.data["new"], "a/alpha-new.md");
        let refs = env.data["links_to_rewrite"].as_array().unwrap();
        assert!(
            refs.iter().any(|r| r.as_str().unwrap_or("") == "zh/b/beta.md"),
            "{refs:?}"
        );
        assert!(
            refs.iter().any(|r| r.as_str().unwrap_or("") == "zh/SUMMARY.md"),
            "{refs:?}"
        );
        assert!(root.join("zh/a/alpha.md").exists(), "dry-run 不得移动文件");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn apply_add_writes_summary_stub_baseline_and_guards() {
        let root = unique("add");
        write(&root, "zh/SUMMARY.md", "* [Beta](b/beta.md)\n");
        write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [
                {"slug": "alpha", "title": "Alpha Entry", "authors": ["Author, A."]},
                {"slug": "notitle", "title": ""}
            ]})
            .to_string(),
        );
        write(&root, "baseline/en-patches/INDEX.json", "{}");
        write(&root, "html/alpha/index.html", SS_HTML);
        // 缺基线与缺 title
        assert_eq!(
            apply_add(&root, "ghost", "幽灵", None, false).exit_code,
            crate::EXIT_DATA_ERROR
        );
        assert_eq!(
            apply_add(&root, "notitle", "无题", None, false).exit_code,
            crate::EXIT_DATA_ERROR
        );
        let env = apply_add(&root, "alpha", "阿尔法", None, false);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["added"], "alpha");
        assert_eq!(env.data["file"], "a/alpha.md");
        assert_eq!(env.data["link_text"], "阿尔法 Alpha Entry (A. Author)");
        assert_eq!(env.data["anchor"], "append（上游顺序无锚点，回退尾部）");
        assert_eq!(env.data["convert_ok"], true, "{}", env.data);
        let summary = fs::read_to_string(root.join("zh/SUMMARY.md")).unwrap();
        assert!(
            summary.contains("* [阿尔法 Alpha Entry (A. Author)](a/alpha.md)"),
            "{summary}"
        );
        assert!(root.join("zh/a/alpha.md").is_file());
        let base: Value =
            serde_json::from_str(&fs::read_to_string(root.join("baseline/entries.json")).unwrap()).unwrap();
        let alpha = base["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["slug"] == "alpha")
            .unwrap();
        assert_eq!(alpha["zh_doc"], "zh/a/alpha.md");
        assert!(alpha["yuanwen"]["sha256"].is_string(), "{alpha}");
        // 目标文件已存在 → 拒绝重复添加
        let env = apply_add(&root, "alpha", "阿尔法", None, false);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR);
        assert!(
            env.errors.iter().any(|e| e.message.contains("目标文件已存在")),
            "{:?}",
            env.errors
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn apply_rename_and_add_reject_invalid_slugs_before_slicing() {
        let root = ss_fixture("badslug");
        for bad in ["", "é", "中文", "a/b"] {
            let env = apply_rename(&root, "alpha", bad, false);
            assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "bad={bad:?}");
            assert!(
                env.errors
                    .iter()
                    .any(|e| e.message.contains("new_slug") || e.message.contains("非法")),
                "bad={bad:?}: {:?}",
                env.errors
            );
        }
        let root2 = unique("badslug-add");
        fs::create_dir_all(root2.join("zh")).expect("zh dir");
        write(&root2, "zh/SUMMARY.md", "* [Beta](b/beta.md)\n");
        write(
            &root2,
            "baseline/entries.json",
            &json!({"entries": [{"slug": "é", "title": "Accent"}]}).to_string(),
        );
        let env = apply_add(&root2, "é", "重音", None, false);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(
            env.errors.iter().any(|e| e.message.contains("slug")),
            "{:?}",
            env.errors
        );
        fs::remove_dir_all(&root).ok();
        fs::remove_dir_all(&root2).ok();
    }

    #[test]
    fn apply_add_missing_or_empty_summary_refuses_write() {
        let root = unique("add-nosummary");
        fs::create_dir_all(root.join("zh")).expect("zh dir");
        write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [{"slug": "alpha", "title": "Alpha Entry"}]}).to_string(),
        );
        let env = apply_add(&root, "alpha", "阿尔法", None, false);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(
            !root.join("zh/SUMMARY.md").exists(),
            "缺 SUMMARY 时不得创建只含新行的文件"
        );
        assert!(!root.join("zh/a/alpha.md").exists());
        write(&root, "zh/SUMMARY.md", "\n\n");
        let env = apply_add(&root, "alpha", "阿尔法", None, false);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{:?}", env.errors);
        assert_eq!(fs::read_to_string(root.join("zh/SUMMARY.md")).unwrap(), "\n\n");
        assert!(!root.join("zh/a/alpha.md").exists());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn apply_add_stub_write_failure_leaves_summary_and_baseline_untouched() {
        let root = unique("add-stubfail");
        write(&root, "zh/SUMMARY.md", "* [Beta](b/beta.md)\n");
        fs::write(root.join("zh/a"), "阻塞目录").expect("blocker");
        write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [{"slug": "alpha", "title": "Alpha Entry"}]}).to_string(),
        );
        let env = apply_add(&root, "alpha", "阿尔法", None, false);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(
            env.errors.iter().any(|e| e.message.contains("写桩文件失败")),
            "{:?}",
            env.errors
        );
        assert_eq!(
            fs::read_to_string(root.join("zh/SUMMARY.md")).unwrap(),
            "* [Beta](b/beta.md)\n",
            "写桩失败不得改写 SUMMARY"
        );
        let base: Value =
            serde_json::from_str(&fs::read_to_string(root.join("baseline/entries.json")).unwrap()).unwrap();
        assert!(base["entries"][0].get("zh_doc").is_none(), "{base}");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn apply_remove_delete_failure_is_reported_not_executed() {
        let root = ss_fixture("remove-fail");
        fs::remove_file(root.join("zh/a/alpha.md")).unwrap();
        fs::create_dir_all(root.join("zh/a/alpha.md")).unwrap();
        let env = apply_remove(&root, "alpha", true);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.data.get("executed").is_none(), "{:?}", env.data);
        assert!(
            fs::read_to_string(root.join("zh/SUMMARY.md"))
                .unwrap()
                .contains("a/alpha.md")
        );
        let base: Value =
            serde_json::from_str(&fs::read_to_string(root.join("baseline/entries.json")).unwrap()).unwrap();
        assert!(base["entries"].as_array().unwrap().iter().any(|e| e["slug"] == "alpha"));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn apply_remove_and_rename_reject_zh_path_outside_zh() {
        let root = unique("traversal");
        write(&root, "zh/SUMMARY.md", "* [Alpha](../alpha.md)\n");
        write(&root, "alpha.md", "# 外部文件\n");
        write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [{"slug": "alpha", "title": "Alpha"}]}).to_string(),
        );
        let env = apply_remove(&root, "alpha", true);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(root.join("alpha.md").is_file(), "不得删除 zh/ 外文件");
        assert_eq!(
            fs::read_to_string(root.join("zh/SUMMARY.md")).unwrap(),
            "* [Alpha](../alpha.md)\n"
        );
        let env = apply_remove(&root, "alpha", false);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR);
        let env = apply_rename(&root, "alpha", "alpha-new", false);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR);
        assert!(root.join("alpha.md").is_file());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn file_txn_rolls_back_new_modified_and_deleted_files() {
        let root = unique("txn");
        let modified = root.join("zh/SUMMARY.md");
        let deleted = root.join("zh/a/alpha.md");
        let created = root.join("zh/a/new.md");
        write(&root, "zh/SUMMARY.md", "old summary\n");
        write(&root, "zh/a/alpha.md", "old body\n");
        let mut txn = FileTxn::new();
        txn.remove_file(&deleted).expect("remove");
        txn.write_atomic(&modified, "new summary\n").expect("write modified");
        txn.write_atomic(&created, "new body\n").expect("write created");
        let errs = txn.rollback();
        assert!(errs.is_empty(), "{errs:?}");
        assert_eq!(fs::read_to_string(&modified).unwrap(), "old summary\n");
        assert_eq!(fs::read_to_string(&deleted).unwrap(), "old body\n");
        assert!(!created.exists(), "回滚后新文件应删除");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn write_atomic_replaces_file_and_cleans_temp_on_failure() {
        let root = unique("atomic");
        let p = root.join("zh/SUMMARY.md");
        write_atomic(&p, "第一版\n").expect("write");
        assert_eq!(fs::read_to_string(&p).unwrap(), "第一版\n");
        write_atomic(&p, "第二版\n").expect("rewrite");
        assert_eq!(fs::read_to_string(&p).unwrap(), "第二版\n");
        let dir = root.join("as-dir");
        fs::create_dir_all(&dir).unwrap();
        assert!(write_atomic(&dir, "x").is_err());
        let leftovers: Vec<String> = fs::read_dir(&root)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn write_json_verified_roundtrips_and_leaves_no_tmp() {
        let root = unique("json-roundtrip");
        let p = root.join("baseline/entries.json");
        let v = json!({"schema": "sep-cn-baseline/1", "entries": [{"slug": "a", "title": "甲"}]});
        write_json_verified(&p, &v).expect("write");
        let back: Value = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
        assert_eq!(back, v);
        let leftovers: Vec<String> = fs::read_dir(root.join("baseline"))
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn report_registers_ambiguous_remove_candidate_once_per_line() {
        let root = unique("report-ambig");
        write(
            &root,
            "baseline/catalog.json",
            &json!({"items": [
                {"slug": "foo-a", "title": "Foo"},
                {"slug": "foo-b", "title": "Foo"}
            ]})
            .to_string(),
        );
        write(&root, "zh/SUMMARY.md", "* [Foo](c/shared.md)\n* [Bar](c/bar.md)\n");
        let env = report(&root);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        let doc: Value = serde_json::from_str(
            &fs::read_to_string(root.join("specs/001-sep-sync-pipeline/catalog-verdict.json")).unwrap(),
        )
        .unwrap();
        let remove = doc["remove"].as_array().expect("remove");
        let line1: Vec<&Value> = remove.iter().filter(|r| r["line"] == 1).collect();
        assert_eq!(line1.len(), 1, "歧义行每行只登记一条判定：{line1:?}");
        assert!(
            line1[0]["disposition"].as_str().unwrap_or("").contains("歧义"),
            "{:?}",
            line1[0]
        );
        let line2: Vec<&Value> = remove.iter().filter(|r| r["line"] == 2).collect();
        assert_eq!(line2.len(), 1, "非歧义行仍登记通用候选：{line2:?}");
        assert!(
            line2[0]["disposition"].as_str().unwrap_or("").contains("上游无对应"),
            "{:?}",
            line2[0]
        );
        fs::remove_dir_all(&root).ok();
    }
}
