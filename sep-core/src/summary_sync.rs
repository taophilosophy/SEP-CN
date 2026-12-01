//! SUMMARY／mu-lu-s 目录同步（自 `tools/summary_sync.py` 迁移；先迁 report）。
//!
//! 三级匹配：精确路径 → 同名文件 → 英文标题全词唯一命中；歧义一律转人工。

use regex::Regex;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;

static SLUG_SAFE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[^a-z0-9_-]").unwrap());
static LINK_PATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\]\(([^)]+)\)").unwrap());
static SLUG_PATH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[a-z0-9]/[A-Za-z0-9][A-Za-z0-9.\-]*\.md$").unwrap()
});
static TITLE_WORD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z]+").unwrap());
static NON_ALNUM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^a-z0-9]+").unwrap());
static LINK_TEXT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[([^\]]+)\]").unwrap());

fn slug_file(slug: &str) -> String {
    SLUG_SAFE_RE.replace_all(slug, "_").to_string()
}

fn summary_lines(root: &Path) -> Vec<String> {
    std::fs::read_to_string(root.join("zh").join("SUMMARY.md"))
        .unwrap_or_default()
        .lines()
        .map(|s| s.to_string())
        .collect()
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
        let Some(pm) = LINK_PATH_RE.captures(line) else { continue };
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
            let pat = format!(r"\b{}\b", words.iter().map(|w| regex::escape(w)).collect::<Vec<_>>().join(r"\s+"));
            let Ok(re) = Regex::new(&pat) else { return None };
            let mut hits: Vec<String> = Vec::new();
            for line in lines {
                let Some(pm) = LINK_PATH_RE.captures(line) else { continue };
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
    let re = Regex::new(r"\(([^)]*)\)\s*$").unwrap();
    let t = re.replace(link_text, "").trim().to_string();
    let t = Regex::new(r"^[^A-Za-z0-9\*\[\]]*").unwrap().replace(&t, "").to_string();
    t.to_lowercase()
}

fn utcnow_iso() -> String {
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
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let data = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    std::fs::write(path, data.as_bytes()).map_err(|e| e.to_string())
}

/// `summary_sync report`：全量对比 → `catalog-verdict.json`。
pub fn report(root: &Path) -> crate::Envelope {
    let catalog: Value = match std::fs::read_to_string(root.join("baseline").join("catalog.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
    {
        Some(v) => v,
        None => {
            return crate::Envelope::new("catalog.summary-report", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error(
                    "E_SUMMARY",
                    "baseline/catalog.json 不可读",
                )]);
        }
    };
    let items = catalog.get("items").and_then(|x| x.as_array()).cloned().unwrap_or_default();
    let lines = summary_lines(root);
    let mut mapped: HashMap<String, String> = HashMap::new();
    let mut add: Vec<Value> = Vec::new();
    for it in &items {
        let Some(slug) = it.get("slug").and_then(|x| x.as_str()) else { continue };
        if it.get("alias_of").and_then(|x| x.as_str()).is_some_and(|s| !s.is_empty()) {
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
            title_index.entry(norm.clone()).or_insert_with(|| {
                it.get("slug").and_then(|x| x.as_str()).unwrap_or("").to_string()
            });
            *title_count.entry(norm).or_insert(0) += 1;
        }
    }
    let mut remove: Vec<Value> = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        let Some(pm) = LINK_PATH_RE.captures(line) else { continue };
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
        }
        remove.push(json!({
            "line": idx + 1,
            "path": path,
            "disposition": "REMOVE/RENAME 候选（上游无对应；若字母目录中有同义 ADD 则为改名对）",
        }));
    }
    let verdict_path = root.join("specs").join("001-sep-sync-pipeline").join("catalog-verdict.json");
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_title_extraction() {
        assert_eq!(english_of("中文 Title (Author)"), "title");
    }

    #[test]
    fn slug_file_sanitizes() {
        assert_eq!(slug_file("a/b c"), "a_b_c");
    }
}
