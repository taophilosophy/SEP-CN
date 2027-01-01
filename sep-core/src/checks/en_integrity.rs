//! html/ 镜像逐词条完整性深度复核（064 T092；`tools/en_integrity.py` 移植）。
//! 页面真实性、引用闭包（含跨词条入站）、补丁命中、目录结构一致性、游离件。

use crate::html_entities::unescape;
use crate::patch_pool;
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static REF_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?:src|href)="([^"]+)""#).unwrap());
static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static IMG_EXT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.(png|jpe?g|gif|svg|webp)$").unwrap());
static MATH_ASSET_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(eqn|equat|formula|math)").unwrap());
static INLINE_MATH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<math[\s>]|\\\(|\\\[").unwrap());
static MULTI_SLASH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/{2,}").unwrap());
static SCHEME_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([A-Za-z][A-Za-z0-9+.-]*):(.*)$").unwrap());
static TITLE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap());
static H1_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<h1[^>]*>(.*?)</h1>").unwrap());

const MARKERS: [&str; 14] = [
    "attention required",
    "just a moment",
    "access denied",
    "request unsuccessful",
    "incapsula",
    "error 403",
    "error 404",
    "page not found",
    "too many requests",
    "cf-browser-verification",
    "challenge-platform",
    "checking your browser",
    "rate limit",
    "429 too many",
];

#[derive(Debug, Serialize)]
struct Summary {
    audited: usize,
    ran_at: String,
    clean: usize,
    with_hard_issues: usize,
    hard_findings: usize,
    errors: Vec<Value>,
    mathjax_entries: usize,
    math_inline_entries: usize,
    math_asset_entries: usize,
    default_absent_total: usize,
    site_ref_segments: BTreeMap<String, usize>,
    external_ref_domains: BTreeMap<String, usize>,
    problems: Vec<Value>,
}

fn normalize_path(path: &str) -> String {
    let trailing = path.ends_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(seg),
        }
    }
    let mut out = format!("/{}", parts.join("/"));
    if trailing && !out.ends_with('/') {
        out.push('/');
    }
    out
}

/// 引用 → (kind, a, b)，kind ∈ entry/site/external；无法识别返回 None。
fn resolve_ref(src: &str, slug: &str) -> Option<(&'static str, String, String)> {
    let s = unescape(src)
        .split('#')
        .next()
        .unwrap_or("")
        .split('?')
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    if s.is_empty() {
        return None;
    }
    let lower = s.to_lowercase();
    if lower.starts_with("mailto:")
        || lower.starts_with("javascript:")
        || lower.starts_with("tel:")
        || lower.starts_with("data:")
    {
        return None;
    }
    if let Some(idx) = s.find("://") {
        let after = &s[idx + 3..];
        let host = after.split('/').next().unwrap_or("");
        if host != "plato.stanford.edu" {
            return Some((
                "external",
                host.to_string(),
                after.strip_prefix(host).unwrap_or("").to_string(),
            ));
        }
        let path = normalize_path(after.strip_prefix(host).unwrap_or(""));
        return resolve_path(&path);
    }
    if let Some(rest) = s.strip_prefix("//") {
        let host = rest.split('/').next().unwrap_or("");
        if host != "plato.stanford.edu" {
            return Some((
                "external",
                host.to_string(),
                rest.strip_prefix(host).unwrap_or("").to_string(),
            ));
        }
        let path = normalize_path(rest.strip_prefix(host).unwrap_or(""));
        return resolve_path(&path);
    }
    if let Some(c) = SCHEME_RE.captures(&s) {
        let scheme = c.get(1).map(|m| m.as_str()).unwrap_or("");
        let rest = c.get(2).map(|m| m.as_str()).unwrap_or("");
        if scheme != "http" && scheme != "https" {
            let seg = rest.trim_start_matches('/').split('/').next().unwrap_or("").to_string();
            return Some(("site", seg, rest.to_string()));
        }
    }
    let path = if s.starts_with('/') {
        normalize_path(&s)
    } else {
        normalize_path(&format!("/entries/{slug}/{s}"))
    };
    resolve_path(&path)
}

fn resolve_path(path: &str) -> Option<(&'static str, String, String)> {
    let path = MULTI_SLASH_RE.replace_all(path, "/").to_string();
    if let Some(rest) = path.strip_prefix("/entries/") {
        let mut it = rest.splitn(2, '/');
        let slug2 = it.next().unwrap_or("").to_string();
        let fname = it.next().unwrap_or("").to_string();
        return Some(("entry", slug2, fname));
    }
    let seg = path.trim_start_matches('/').split('/').next().unwrap_or("").to_string();
    Some(("site", seg, path))
}

fn inbound_map(root: &Path, slugs: &[String]) -> HashMap<String, HashSet<String>> {
    let mut m: HashMap<String, HashSet<String>> = HashMap::new();
    for slug in slugs {
        let d = root.join(slug);
        let Ok(entries) = fs::read_dir(&d) else {
            continue;
        };
        let mut files: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension()
                    .is_some_and(|x| x.to_string_lossy().to_lowercase() == "html")
            })
            .collect();
        files.sort();
        for pf in files {
            let Ok(text) = fs::read_to_string(&pf) else {
                continue;
            };
            let body = COMMENT_RE.replace_all(&text, "").to_string();
            for c in REF_RE.captures_iter(&body) {
                let src = c.get(1).map(|x| x.as_str()).unwrap_or("");
                if let Some(("entry", slug2, fname)) = resolve_ref(src, slug)
                    && slug2 != *slug
                    && !fname.is_empty()
                {
                    m.entry(slug2).or_default().insert(fname);
                }
            }
        }
    }
    m
}

fn read_newline_normalized(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    Some(text.replace("\r\n", "\n").replace('\r', "\n"))
}

fn file_names(dir: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect()
}

fn audit_dir(
    html_root: &Path,
    slug: &str,
    registered: &HashSet<String>,
    inbound: &HashSet<String>,
    default_absent: &HashSet<String>,
    pool: &patch_pool::PatchPool,
) -> (Value, usize) {
    let d = html_root.join(slug);
    if !d.is_dir() {
        return (json!({"slug": slug, "error": format!("html/{slug} 不存在")}), 1);
    }
    let mut res: BTreeMap<String, Value> = BTreeMap::new();
    res.insert("slug".to_string(), json!(slug));
    let rd = match fs::read_dir(&d) {
        Ok(rd) => rd,
        Err(e) => {
            return (json!({"slug": slug, "error": format!("html/{slug} 读取失败：{e}")}), 1);
        }
    };
    let mut listing: Vec<PathBuf> = Vec::new();
    for entry in rd {
        match entry {
            Ok(e) => listing.push(e.path()),
            Err(e) => {
                return (
                    json!({"slug": slug, "error": format!("html/{slug} 目录项读取失败：{e}")}),
                    1,
                );
            }
        }
    }
    let mut subdirs: Vec<String> = listing
        .iter()
        .filter(|p| p.is_dir())
        .map(|p| p.file_name().unwrap_or_default().to_string_lossy().to_string())
        .collect();
    let mut files: Vec<String> = listing
        .iter()
        .filter(|p| p.is_file())
        .map(|p| p.file_name().unwrap_or_default().to_string_lossy().to_string())
        .collect();
    subdirs.sort();
    files.sort();
    let mut hard = 0usize;
    if !subdirs.is_empty() {
        res.insert("nested_dirs".to_string(), json!(subdirs));
    }
    let empty: Vec<String> = files
        .iter()
        .filter(|f| fs::metadata(d.join(f)).map(|m| m.len()).unwrap_or(0) == 0)
        .cloned()
        .collect();
    if !empty.is_empty() {
        res.insert("empty_files".to_string(), json!(empty));
        hard += 1;
    }
    if !files.iter().any(|f| f == "index.html") {
        res.insert("missing_index".to_string(), json!(true));
        hard += 1;
    }

    let pages: Vec<&String> = files.iter().filter(|f| f.to_lowercase().ends_with(".html")).collect();
    let pages_len = pages.len();
    let mut entry_targets: BTreeSet<(String, String)> = BTreeSet::new();
    let mut dir_targets: BTreeSet<String> = BTreeSet::new();
    let mut referenced_self: HashSet<String> = ["index.html".to_string()].into_iter().collect();
    let mut site_seg: Vec<(String, usize)> = Vec::new();
    let mut external: Vec<(String, usize)> = Vec::new();
    let mut mathjax: BTreeSet<String> = BTreeSet::new();
    let mut math_inline_pages: Vec<String> = Vec::new();
    let mut math_assets: Vec<String> = Vec::new();
    let mut suspects: Vec<Value> = Vec::new();
    let mut truncated: Vec<String> = Vec::new();
    let mut no_charset: Vec<String> = Vec::new();
    let mut not_sep: Vec<String> = Vec::new();
    let mut unreadable_pages: Vec<String> = Vec::new();
    let mut patch_mismatch: Vec<Value> = Vec::new();

    let bump = |list: &mut Vec<(String, usize)>, key: &str| {
        if let Some(item) = list.iter_mut().find(|(k, _)| k == key) {
            item.1 += 1;
        } else {
            list.push((key.to_string(), 1));
        }
    };

    for pf in &pages {
        let pf = *pf;
        let Some(txt) = read_newline_normalized(&d.join(pf)) else {
            unreadable_pages.push(pf.clone());
            continue;
        };
        let (txt, mm) = patch_pool::apply(pool, slug, pf, &txt);
        for (id, hits, expect) in mm {
            patch_mismatch.push(json!({"id": id, "file": pf, "hits": hits, "expect": expect}));
        }
        let body = COMMENT_RE.replace_all(&txt, "").to_string();
        let low = body.to_lowercase();
        if pf == "index.html" && !low.contains("stanford encyclopedia of philosophy") {
            not_sep.push(pf.clone());
        } else if pf == "index.html" {
            let mut head_txt = String::new();
            if let Some(c) = TITLE_RE.captures(&body) {
                head_txt.push_str(c.get(1).map(|m| m.as_str()).unwrap_or(""));
            }
            head_txt.push(' ');
            if let Some(c) = H1_RE.captures(&body) {
                head_txt.push_str(c.get(1).map(|m| m.as_str()).unwrap_or(""));
            }
            let head_low = head_txt.to_lowercase();
            for mk in MARKERS {
                if head_low.contains(mk) {
                    suspects.push(json!({"file": pf, "marker": mk}));
                }
            }
        }
        let tail: String = low
            .chars()
            .rev()
            .take(300)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        if !tail.contains("</html>") {
            truncated.push(pf.clone());
        }
        let head3000: String = low.chars().take(3000).collect();
        if !head3000.contains("charset") {
            no_charset.push(pf.clone());
        }
        if INLINE_MATH_RE.is_match(&body) {
            math_inline_pages.push(pf.clone());
        }
        for c in REF_RE.captures_iter(&body) {
            let src = c.get(1).map(|x| x.as_str()).unwrap_or("");
            let Some((kind, a, b)) = resolve_ref(src, slug) else {
                continue;
            };
            if kind == "external" {
                bump(&mut external, &a);
            } else if kind == "site" {
                bump(&mut site_seg, &a);
                if a.to_lowercase().contains("mathjax") {
                    mathjax.insert(src.to_string());
                }
            } else {
                if b.is_empty() {
                    if a != slug {
                        dir_targets.insert(a);
                    }
                } else if a == slug {
                    entry_targets.insert((slug.to_string(), b.clone()));
                    referenced_self.insert(b.clone());
                    if IMG_EXT_RE.is_match(&b) && MATH_ASSET_RE.is_match(&b) {
                        math_assets.push(b.clone());
                    }
                } else {
                    entry_targets.insert((a, b));
                }
            }
        }
    }

    if !unreadable_pages.is_empty() {
        res.insert("unreadable_pages".to_string(), json!(unreadable_pages));
        hard += 1;
    }
    if !not_sep.is_empty() {
        res.insert("not_sep_page".to_string(), json!(not_sep));
        hard += 1;
    }
    if !suspects.is_empty() {
        res.insert("suspect_page".to_string(), json!(suspects));
        hard += 1;
    }
    if !truncated.is_empty() {
        res.insert("truncated".to_string(), json!(truncated));
        hard += 1;
    }
    if !no_charset.is_empty() {
        res.insert("no_charset".to_string(), json!(no_charset));
    }

    let mut missing: Vec<String> = Vec::new();
    let mut case_mismatch: Vec<Value> = Vec::new();
    let mut cross_missing: Vec<Value> = Vec::new();
    let mut defaults: Vec<String> = Vec::new();
    let mut unmirrored: BTreeSet<String> = BTreeSet::new();
    for (slug2, fname) in &entry_targets {
        if slug2 == slug {
            if fname.contains('/') {
                if d.join(fname).is_file() {
                    continue;
                }
                if default_absent.contains(fname) {
                    defaults.push(fname.clone());
                } else {
                    missing.push(fname.clone());
                }
                continue;
            }
            if files.contains(fname) {
                continue;
            }
            if let Some(hit) = files.iter().find(|f| f.to_lowercase() == fname.to_lowercase()) {
                case_mismatch.push(json!({"ref": fname, "on_disk": hit}));
            } else if default_absent.contains(fname) {
                defaults.push(fname.clone());
            } else {
                missing.push(fname.clone());
            }
        } else {
            let d2 = html_root.join(slug2);
            if !d2.is_dir() {
                unmirrored.insert(slug2.clone());
                continue;
            }
            let names2 = file_names(&d2);
            if fname.contains('/') {
                if d2.join(fname).is_file() {
                    continue;
                }
                cross_missing.push(json!({"entry": slug2, "asset": fname}));
                continue;
            }
            if names2.contains(fname) {
                continue;
            }
            if let Some(hit) = names2.iter().find(|f| f.to_lowercase() == fname.to_lowercase()) {
                case_mismatch.push(json!({"ref": format!("{slug2}/{fname}"), "on_disk": format!("{slug2}/{hit}")}));
            } else {
                cross_missing.push(json!({"entry": slug2, "asset": fname}));
            }
        }
    }
    for slug2 in &dir_targets {
        if !html_root.join(slug2).is_dir() {
            unmirrored.insert(slug2.clone());
        }
    }
    if !missing.is_empty() {
        res.insert("missing_assets".to_string(), json!(missing));
        hard += 1;
    }
    if !patch_mismatch.is_empty() {
        res.insert("patch_mismatch".to_string(), json!(patch_mismatch));
        hard += 1;
    }
    if !defaults.is_empty() {
        res.insert("default_absent".to_string(), json!(defaults));
    }
    if !case_mismatch.is_empty() {
        res.insert("case_mismatch".to_string(), json!(case_mismatch));
        hard += 1;
    }
    if !cross_missing.is_empty() {
        res.insert("cross_entry_missing".to_string(), json!(cross_missing));
        hard += 1;
    }

    let ref_lower: HashSet<String> = referenced_self.iter().map(|x| x.to_lowercase()).collect();
    let inb_lower: HashSet<String> = inbound.iter().map(|x| x.to_lowercase()).collect();
    let mut unreg_orphan: Vec<String> = Vec::new();
    let mut unreg_ref: Vec<String> = Vec::new();
    let mut orphan_reg: Vec<String> = Vec::new();
    for f in &files {
        let refd = referenced_self.contains(f)
            || ref_lower.contains(&f.to_lowercase())
            || inbound.contains(f)
            || inb_lower.contains(&f.to_lowercase());
        let regd = registered.contains(f);
        if refd && regd {
            continue;
        }
        if refd && !regd {
            unreg_ref.push(f.clone());
        } else if !refd && regd {
            orphan_reg.push(f.clone());
        } else {
            unreg_orphan.push(f.clone());
        }
    }
    if !unreg_orphan.is_empty() {
        res.insert("unregistered_orphans".to_string(), json!(unreg_orphan));
        hard += 1;
    }
    if !orphan_reg.is_empty() {
        res.insert("registered_orphans".to_string(), json!(orphan_reg));
    }
    if !unreg_ref.is_empty() {
        res.insert("fetched_not_registered".to_string(), json!(unreg_ref));
    }
    let mut reg_missing: Vec<String> = registered.iter().filter(|f| !files.contains(*f)).cloned().collect();
    reg_missing.sort();
    if !reg_missing.is_empty() {
        res.insert("registered_missing".to_string(), json!(reg_missing));
        hard += 1;
    }

    let mathjax_n = if mathjax.is_empty() { 0 } else { 1 };
    let math_inline_n = math_inline_pages.len();
    let math_assets_set: BTreeSet<String> = math_assets.into_iter().collect();
    let math_assets_n = math_assets_set.len();
    let site_map: BTreeMap<String, usize> = site_seg.into_iter().collect();
    let external_map: BTreeMap<String, usize> = external.into_iter().collect();
    let unmirrored_n = unmirrored.len();
    if !mathjax.is_empty() {
        res.insert("mathjax".to_string(), json!(mathjax));
    }
    if !math_inline_pages.is_empty() {
        res.insert("math_inline_pages".to_string(), json!(math_inline_pages));
    }
    if !math_assets_set.is_empty() {
        res.insert("math_asset_refs".to_string(), json!(math_assets_set));
    }

    res.insert(
        "info".to_string(),
        json!({
            "files": files.len(),
            "pages": pages_len,
            "site_refs": site_map,
            "external_refs": external_map,
            "cross_links_unmirrored": unmirrored_n,
            "mathjax": mathjax_n,
            "math_inline": math_inline_n,
            "math_assets": math_assets_n,
        }),
    );
    (json!(res), hard)
}

fn load_baseline(root: &Path) -> (BTreeMap<String, HashSet<String>>, Vec<String>) {
    let path = root.join("baseline").join("entries.json");
    let Some(text) = read_newline_normalized(&path) else {
        return (BTreeMap::new(), Vec::new());
    };
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return (BTreeMap::new(), Vec::new());
    };
    let mut reg = BTreeMap::new();
    let mut order = Vec::new();
    for rec in v.get("entries").and_then(|x| x.as_array()).into_iter().flatten() {
        let Some(slug) = rec.get("slug").and_then(|x| x.as_str()) else {
            continue;
        };
        let prefix = format!("html/{slug}/");
        let names: HashSet<String> = rec
            .get("files")
            .and_then(|x| x.as_array())
            .into_iter()
            .flatten()
            .filter_map(|f| f.get("path").and_then(|p| p.as_str()))
            .filter_map(|p| p.strip_prefix(&prefix).map(|s| s.to_string()))
            .collect();
        reg.insert(slug.to_string(), names);
        order.push(slug.to_string());
    }
    (reg, order)
}

fn load_default_absent(root: &Path) -> HashMap<String, HashSet<String>> {
    let mut out = HashMap::new();
    let path = root
        .join("specs")
        .join("001-sep-sync-pipeline")
        .join("fetch-audit-full.json");
    let Some(text) = read_newline_normalized(&path) else {
        return out;
    };
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return out;
    };
    for r in v.get("results").and_then(|x| x.as_array()).into_iter().flatten() {
        if let (Some(slug), Some(missing)) = (
            r.get("slug").and_then(|x| x.as_str()),
            r.get("missing_default").and_then(|x| x.as_array()),
        ) {
            let set: HashSet<String> = missing
                .iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect();
            out.insert(slug.to_string(), set);
        }
    }
    out
}

pub fn run(root: &Path, all: bool, slugs: &[String]) -> Envelope {
    let (reg, order) = load_baseline(root);
    let html_root = root.join("html");
    let targets: Vec<String> = if !slugs.is_empty() {
        slugs.to_vec()
    } else if all {
        let mut targets = order;
        let mut extra: Vec<String> = Vec::new();
        if let Ok(rd) = fs::read_dir(&html_root) {
            for e in rd.flatten() {
                let p = e.path();
                if !p.is_dir() {
                    continue;
                }
                let name = e.file_name().to_string_lossy().to_string();
                // 共享资源目录不是词条目录；其余未登记目录必须纳入 --all 审计。
                if matches!(name.as_str(), "assets" | "_catalog") {
                    continue;
                }
                if !targets.iter().any(|s| s == &name) {
                    extra.push(name);
                }
            }
        }
        extra.sort();
        targets.extend(extra);
        targets
    } else {
        Vec::new()
    };
    if targets.is_empty() {
        return Envelope::new("check.en-integrity", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "用法: <slug>... | --all")]);
    }
    let inbound = inbound_map(&html_root, &targets);
    let default_absent = load_default_absent(root);
    let pool = patch_pool::load(root);
    let mut problems: Vec<Value> = Vec::new();
    let mut errors: Vec<Value> = pool
        .errors
        .iter()
        .map(|e| json!({"error": format!("E_PATCH: {e}")}))
        .collect();
    let mut hard_total = pool.errors.len();
    let mut mathjax_n = 0usize;
    let mut math_inline_n = 0usize;
    let mut math_assets_n = 0usize;
    let mut defaults_n = 0usize;
    let mut site_all: Vec<(String, usize)> = Vec::new();
    let mut ext_all: Vec<(String, usize)> = Vec::new();
    for slug in &targets {
        let empty: HashSet<String> = HashSet::new();
        let (res, hard) = audit_dir(
            &html_root,
            slug,
            reg.get(slug).unwrap_or(&empty),
            inbound.get(slug).unwrap_or(&empty),
            default_absent.get(slug).unwrap_or(&empty),
            &pool,
        );
        if res.get("error").is_some() {
            errors.push(res);
            continue;
        }
        hard_total += hard;
        let info = res.get("info").cloned().unwrap_or(Value::Null);
        mathjax_n += info.get("mathjax").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
        math_inline_n += info.get("math_inline").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
        math_assets_n += usize::from(info.get("math_assets").and_then(|x| x.as_u64()).unwrap_or(0) > 0);
        defaults_n += res
            .get("default_absent")
            .and_then(|x| x.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        for key in ["site_refs", "external_refs"] {
            if let Some(map) = info.get(key).and_then(|x| x.as_object()) {
                let target = if key == "site_refs" {
                    &mut site_all
                } else {
                    &mut ext_all
                };
                for (k, v) in map {
                    let n = v.as_u64().unwrap_or(0) as usize;
                    if let Some(item) = target.iter_mut().find(|(kk, _)| kk == k) {
                        item.1 += n;
                    } else {
                        target.push((k.clone(), n));
                    }
                }
            }
        }
        if hard > 0 {
            let mut r = res;
            if let Some(obj) = r.as_object_mut() {
                obj.remove("info");
            }
            problems.push(r);
        }
    }
    let mut site_sorted = site_all;
    site_sorted.sort_by_key(|x| std::cmp::Reverse(x.1));
    let mut ext_sorted = ext_all;
    ext_sorted.sort_by_key(|x| std::cmp::Reverse(x.1));
    let summary = Summary {
        audited: targets.len(),
        ran_at: crate::checks::en_source::utc_now_iso(),
        clean: targets.len().saturating_sub(problems.len() + errors.len()),
        with_hard_issues: problems.len(),
        hard_findings: hard_total,
        errors,
        mathjax_entries: mathjax_n,
        math_inline_entries: math_inline_n,
        math_asset_entries: math_assets_n,
        default_absent_total: defaults_n,
        site_ref_segments: site_sorted.into_iter().take(20).collect(),
        external_ref_domains: ext_sorted.into_iter().take(15).collect(),
        problems,
    };
    let exit = if hard_total > 0 || !summary.errors.is_empty() {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    let mut envelope =
        Envelope::new("check.en-integrity", exit).with_data(serde_json::to_value(&summary).unwrap_or(json!({})));
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_EN_INTEGRITY",
            format!("{hard_total} 处硬问题、{} 个错误", summary.errors.len()),
        )]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    // 073-A3.1：对齐 `test_en_integrity.py` 的引用解析组。

    #[test]
    fn relative_ref_resolves_to_entry() {
        let got = resolve_ref("fig1.png", "abduction").unwrap();
        assert_eq!(
            (got.0, got.1.as_str(), got.2.as_str()),
            ("entry", "abduction", "fig1.png")
        );
    }

    #[test]
    fn parent_relative_ref_normalizes() {
        let got = resolve_ref("../assets/x.png", "abduction").unwrap();
        assert_eq!((got.0, got.1.as_str(), got.2.as_str()), ("entry", "assets", "x.png"));
    }

    #[test]
    fn external_site_ref_is_external() {
        let got = resolve_ref("https://example.com/x?a=1#f", "abduction").unwrap();
        assert_eq!(got.0, "external");
        assert_eq!(got.1, "example.com");
    }

    #[test]
    fn plato_entry_absolute_resolves() {
        let got = resolve_ref("https://plato.stanford.edu/entries/goedel/", "abduction").unwrap();
        assert_eq!((got.0, got.1.as_str(), got.2.as_str()), ("entry", "goedel", ""));
    }

    #[test]
    fn absolute_non_entry_path_is_site() {
        let got = resolve_ref("/symposia/x", "abduction").unwrap();
        assert_eq!((got.0, got.1.as_str()), ("site", "symposia"));
    }

    #[test]
    fn mailto_is_ignored() {
        assert!(resolve_ref("mailto:a@b.c", "abduction").is_none());
    }

    #[test]
    fn normalize_path_collapses_dots_and_slashes() {
        assert_eq!(normalize_path("//a/./b/../c/"), "/a/c/");
        assert_eq!(normalize_path("/entries/x/"), "/entries/x/");
    }

    #[test]
    fn double_slash_entry_path_resolves() {
        let got = resolve_ref("/entries/abduction//fig1.png", "abduction").unwrap();
        assert_eq!(
            (got.0, got.1.as_str(), got.2.as_str()),
            ("entry", "abduction", "fig1.png")
        );
    }

    struct Tmp(PathBuf);

    impl Tmp {
        fn new(tag: &str) -> Self {
            let root = std::env::temp_dir().join(format!("sep-en-integrity-{}-{tag}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn w(root: &Path, rel: &str, text: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(p, text).unwrap();
    }

    fn set(items: &[&str]) -> HashSet<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    fn audit(root: &Path, slug: &str, registered: &[&str], inbound: &[&str], defaults: &[&str]) -> (Value, usize) {
        let pool = crate::patch_pool::load(root);
        audit_dir(
            &root.join("html"),
            slug,
            &set(registered),
            &set(inbound),
            &set(defaults),
            &pool,
        )
    }

    const PAGE: &str = r#"<!DOCTYPE html>
<html><head><meta charset="utf-8" />
<title>Alpha (Stanford Encyclopedia of Philosophy)</title>
<script src="../../MathJax/MathJax.js?config=TeX-MML-AM_CHTML"></script>
</head><body>
<p>正文 \(x^2\) 公式。</p>
<img src="fig1.png" alt="figure" />
<img src="eqn2.gif" alt="equation" />
<a href="notes.html">Notes</a>
<a href="../beta/fig-shared.png">shared figure</a>
<a href="../beta/">related entry</a>
<a href="../../css/style.css">css</a>
<a href="https://example.org/x">ext</a>
</body></html>"#;

    fn base_fixture(tag: &str) -> Tmp {
        let t = Tmp::new(tag);
        w(&t.0, "html/alpha/index.html", PAGE);
        w(&t.0, "html/alpha/fig1.png", "png");
        w(&t.0, "html/alpha/eqn2.gif", "gif");
        w(&t.0, "html/alpha/notes.html", "<html><body>notes</body></html>");
        w(&t.0, "html/beta/fig-shared.png", "png");
        t
    }

    #[test]
    fn clean_package_counts() {
        let t = base_fixture("clean");
        let (res, hard) = audit(
            &t.0,
            "alpha",
            &["index.html", "fig1.png", "eqn2.gif", "notes.html"],
            &[],
            &[],
        );
        assert_eq!(hard, 0, "{res}");
        assert_eq!(res["info"]["pages"], 2);
        assert_eq!(res["info"]["site_refs"]["css"], 1);
        assert_eq!(res["info"]["site_refs"]["MathJax"], 1);
        assert_eq!(res["info"]["external_refs"]["example.org"], 1);
        assert!(res.get("mathjax").is_some());
        assert_eq!(res["math_asset_refs"], json!(["eqn2.gif"]));
    }

    #[test]
    fn case_mismatch_and_missing_asset() {
        let t = base_fixture("case");
        fs::remove_file(t.0.join("html/alpha/fig1.png")).unwrap();
        w(&t.0, "html/alpha/Fig1.png", "png");
        let (res, hard) = audit(&t.0, "alpha", &["index.html", "eqn2.gif", "notes.html"], &[], &[]);
        assert_eq!(
            res["case_mismatch"],
            json!([{"ref": "fig1.png", "on_disk": "Fig1.png"}])
        );
        assert!(res.get("missing_assets").is_none());
        assert!(hard >= 1);
        let t2 = base_fixture("miss");
        fs::remove_file(t2.0.join("html/alpha/fig1.png")).unwrap();
        let (res, _h) = audit(&t2.0, "alpha", &["index.html", "eqn2.gif", "notes.html"], &[], &[]);
        assert_eq!(res["missing_assets"], json!(["fig1.png"]));
    }

    #[test]
    fn cross_entry_missing_and_unmirrored() {
        let t = base_fixture("cross");
        fs::remove_file(t.0.join("html/beta/fig-shared.png")).unwrap();
        let (res, _h) = audit(
            &t.0,
            "alpha",
            &["index.html", "fig1.png", "eqn2.gif", "notes.html"],
            &[],
            &[],
        );
        assert_eq!(
            res["cross_entry_missing"],
            json!([{"entry": "beta", "asset": "fig-shared.png"}])
        );
        let t2 = base_fixture("unmirrored");
        fs::remove_dir_all(t2.0.join("html/beta")).unwrap();
        let (res, hard) = audit(
            &t2.0,
            "alpha",
            &["index.html", "fig1.png", "eqn2.gif", "notes.html"],
            &[],
            &[],
        );
        assert_eq!(hard, 0);
        assert!(res.get("cross_entry_missing").is_none());
        assert_eq!(res["info"]["cross_links_unmirrored"], 1);
    }

    #[test]
    fn orphans_registered_missing_and_fetched_not_registered() {
        let t = base_fixture("orphan");
        w(&t.0, "html/alpha/leftover.html", "<html></html>");
        w(&t.0, "html/alpha/stray.dat", "x");
        let (res, hard) = audit(
            &t.0,
            "alpha",
            &["index.html", "fig1.png", "eqn2.gif", "notes.html", "leftover.html"],
            &[],
            &[],
        );
        assert_eq!(res["registered_orphans"], json!(["leftover.html"]));
        assert_eq!(res["unregistered_orphans"], json!(["stray.dat"]));
        assert_eq!(hard, 1);
        let t2 = base_fixture("regmiss");
        let (res, _h) = audit(
            &t2.0,
            "alpha",
            &["index.html", "fig1.png", "eqn2.gif", "notes.html", "ghost.png"],
            &[],
            &[],
        );
        assert_eq!(res["registered_missing"], json!(["ghost.png"]));
        let t3 = base_fixture("fetched");
        w(&t3.0, "html/alpha/newfig.png", "png");
        w(&t3.0, "html/alpha/notes.html", "<html><img src=\"newfig.png\"></html>");
        let (res, hard) = audit(
            &t3.0,
            "alpha",
            &["index.html", "fig1.png", "eqn2.gif", "notes.html"],
            &[],
            &[],
        );
        assert_eq!(res["fetched_not_registered"], json!(["newfig.png"]));
        assert_eq!(hard, 0);
    }

    #[test]
    fn comments_subdir_and_not_sep_pages() {
        let t = base_fixture("comment");
        let page = format!("{PAGE}\n<!-- <img src=\"commented.png\" /> -->");
        w(&t.0, "html/alpha/index.html", &page);
        let (res, hard) = audit(
            &t.0,
            "alpha",
            &["index.html", "fig1.png", "eqn2.gif", "notes.html"],
            &[],
            &[],
        );
        assert!(res.get("missing_assets").is_none());
        assert_eq!(hard, 0);
        let t2 = Tmp::new("subdir");
        w(
            &t2.0,
            "html/gam/index.html",
            "<html><title>G (Stanford Encyclopedia of Philosophy)</title><img src=\"BN/x.png\"></html>",
        );
        w(&t2.0, "html/gam/BN/x.png", "png");
        let (res, hard) = audit(&t2.0, "gam", &["index.html"], &[], &[]);
        assert_eq!(hard, 0, "{res}");
        fs::remove_file(t2.0.join("html/gam/BN/x.png")).unwrap();
        let (res, _h) = audit(&t2.0, "gam", &["index.html"], &[], &[]);
        assert_eq!(res["missing_assets"], json!(["BN/x.png"]));
        let t3 = Tmp::new("fake");
        w(
            &t3.0,
            "html/fake/index.html",
            "<html><body>totally not SEP</body></html>",
        );
        let (res, _h) = audit(&t3.0, "fake", &["index.html"], &[], &[]);
        assert_eq!(res["not_sep_page"], json!(["index.html"]));
    }

    #[test]
    fn suspect_truncated_nested_and_empty() {
        let t = Tmp::new("suspect");
        w(
            &t.0,
            "html/bad/index.html",
            "<html><title>X (Stanford Encyclopedia of Philosophy)</title><body><h1>Just a moment…</h1></body></html>",
        );
        let (res, _h) = audit(&t.0, "bad", &["index.html"], &[], &[]);
        assert!(res.get("suspect_page").is_some(), "{res}");
        w(&t.0, "html/bad/index.html", "<html><body>no close");
        let (res, _h) = audit(&t.0, "bad", &["index.html"], &[], &[]);
        assert_eq!(res["truncated"], json!(["index.html"]));
        let t2 = Tmp::new("nested");
        w(&t2.0, "html/bad/sub/x.png", "png");
        w(&t2.0, "html/bad/index.html", PAGE);
        w(&t2.0, "html/bad/empty.png", "");
        let (res, _h) = audit(&t2.0, "bad", &["index.html"], &[], &[]);
        assert_eq!(res["nested_dirs"], json!(["sub"]));
        assert_eq!(res["empty_files"], json!(["empty.png"]));
    }

    #[test]
    fn inbound_cross_ref_not_orphan() {
        let t = base_fixture("inbound");
        w(
            &t.0,
            "html/beta/index.html",
            "<html><title>B (Stanford Encyclopedia of Philosophy)</title><body>b</body></html>",
        );
        w(&t.0, "html/beta/appendix.html", "<html></html>");
        w(
            &t.0,
            "html/gam/index.html",
            "<html><title>G (Stanford Encyclopedia of Philosophy)</title><a href=\"../beta/appendix.html\">app</a></html>",
        );
        let inb = inbound_map(&t.0.join("html"), &["alpha".into(), "beta".into(), "gam".into()]);
        let beta = inb.get("beta").cloned().unwrap_or_default();
        assert!(beta.contains("appendix.html"));
        assert!(beta.contains("fig-shared.png"));
        let (res, hard) = audit(
            &t.0,
            "beta",
            &["index.html", "fig-shared.png"],
            &beta.iter().map(String::as_str).collect::<Vec<_>>(),
            &[],
        );
        assert_eq!(hard, 0, "{res}");
        assert_eq!(res["fetched_not_registered"], json!(["appendix.html"]));
        assert!(res.get("registered_orphans").is_none());
    }

    #[test]
    fn default_absent_is_info_only() {
        let t = base_fixture("defaults");
        fs::remove_file(t.0.join("html/alpha/fig1.png")).unwrap();
        let (res, _h) = audit(
            &t.0,
            "alpha",
            &["index.html", "eqn2.gif", "notes.html"],
            &[],
            &["fig1.png"],
        );
        assert!(res.get("missing_assets").is_none());
        assert_eq!(res["default_absent"], json!(["fig1.png"]));
    }

    #[test]
    fn unreadable_page_is_hard_error() {
        let t = base_fixture("unreadable");
        fs::write(t.0.join("html/alpha/bad.html"), [0xff, 0xfe, 0x00]).unwrap();
        let (res, hard) = audit(
            &t.0,
            "alpha",
            &["index.html", "fig1.png", "eqn2.gif", "notes.html", "bad.html"],
            &[],
            &[],
        );
        assert!(hard >= 1, "{res}");
        assert_eq!(res["unreadable_pages"], json!(["bad.html"]));
    }

    #[test]
    fn all_audits_unregistered_html_directory() {
        let t = Tmp::new("all-union");
        let valid = "<!DOCTYPE html><html><head><meta charset=\"utf-8\" /><title>Alpha (Stanford Encyclopedia of Philosophy)</title></head><body><p>x</p></body></html>";
        w(&t.0, "html/alpha/index.html", valid);
        w(&t.0, "html/rogue/index.html", "<html><body>rogue</body></html>");
        w(
            &t.0,
            "baseline/entries.json",
            r#"{"entries":[{"slug":"alpha","files":[{"path":"html/alpha/index.html"}]}]}"#,
        );
        let env = run(&t.0, true, &[]);
        assert_eq!(env.data["audited"], 2, "{}", env.data);
        let problems = env.data["problems"].as_array().cloned().unwrap_or_default();
        assert!(
            problems.iter().any(|p| p["slug"] == "rogue"),
            "未登记目录未入 --all 审计：{}",
            env.data
        );
    }

    #[test]
    fn corrupt_patch_pool_is_hard_error() {
        let t = base_fixture("patch-pool-corrupt");
        w(&t.0, "baseline/en-patches/bad.patch", "not a patch");
        let env = run(&t.0, false, &["alpha".to_string()]);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.errors);
        assert!(
            env.data["errors"].as_array().is_some_and(|a| a
                .iter()
                .any(|e| e["error"].as_str().unwrap_or("").contains("解析补丁失败"))),
            "{}",
            env.data
        );
    }
}
