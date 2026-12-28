//! 格式层补丁池（自 `tools/en_patch_lib.py` 的解析与 `apply_en_patches` 迁移）。
//!
//! 目录正本 `baseline/en-patches/*.patch`；行锚定，命中数必须等于 expect，
//! 失配即该件转换硬失败（ADR-0062/0063）。

use regex::Regex;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static STRIP_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]*>|<!--.*?-->").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

#[derive(Debug, Clone)]
pub struct Patch {
    pub id: String,
    pub slug: String,
    pub file: String,
    pub origin: String,
    pub expect: usize,
    pub find: String,
    pub replace: String,
    pub context: Vec<String>,
    pub patch_file: String,
}

fn parse_patch(text: &str, patch_file: &str) -> Result<Patch, String> {
    let mut meta: HashMap<String, String> = HashMap::new();
    let mut minus: Vec<String> = Vec::new();
    let mut plus: Vec<String> = Vec::new();
    let mut context: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if let Some(rest) = line.strip_prefix("# ")
            && let Some((k, v)) = rest.split_once(": ")
        {
            meta.insert(k.trim().to_string(), v.trim().to_string());
        }
        if line.starts_with("--- ") || line.starts_with("+++ ") || line.starts_with("@@") {
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix('-') {
            minus.push(rest.to_string());
        } else if let Some(rest) = line.strip_prefix('+') {
            plus.push(rest.to_string());
        } else if let Some(rest) = line.strip_prefix(' ') {
            context.push(rest.to_string());
        }
    }
    if minus.len() != 1 || plus.len() != 1 {
        return Err(format!(
            "{patch_file}: 补丁须恰含 1 减行与 1 加行（实为 {}/{}）",
            minus.len(),
            plus.len()
        ));
    }
    let expect = meta
        .get("expect")
        .and_then(|s| s.parse::<usize>().ok())
        .ok_or_else(|| format!("{patch_file}: expect 非数字"))?;
    for key in ["id", "slug", "file", "category", "source", "origin"] {
        if meta.get(key).is_none_or(|v| v.trim().is_empty()) {
            return Err(format!("{patch_file}: 字段缺失 {key}"));
        }
    }
    let origin = meta.get("origin").map_or("", |s| s.as_str());
    if origin != "upstream-typo" && origin != "converter-gap" {
        return Err(format!("{patch_file}: origin 非法 {origin}"));
    }
    Ok(Patch {
        id: meta.get("id").cloned().unwrap_or_default(),
        slug: meta.get("slug").cloned().unwrap_or_default(),
        file: meta.get("file").cloned().unwrap_or_default(),
        origin: origin.to_string(),
        expect,
        find: minus[0].clone(),
        replace: plus[0].clone(),
        context,
        patch_file: patch_file.to_string(),
    })
}

/// C2 准入谓词：`blank`（空白差）／`tag`（标记差）／None（文字层）。
pub fn admission(find: &str, replace: &str) -> Option<&'static str> {
    let ws = |s: &str| WS_RE.replace_all(s, "").to_string();
    if ws(find) == ws(replace) {
        return Some("blank");
    }
    let tag = |s: &str| ws(&STRIP_TAG_RE.replace_all(s, ""));
    if tag(find) == tag(replace) {
        return Some("tag");
    }
    None
}

/// 变更核心 token（仅空白差）：find 有、replace 无的最长非空白 token（≥4）。
pub fn probe_key(find: &str, replace: &str) -> Option<String> {
    if admission(find, replace) != Some("blank") {
        return None;
    }
    let toks = |s: &str| -> Vec<String> {
        s.split_whitespace()
            .map(|t| t.trim_matches(|c: char| ".,;:()[]\"“”‘’".contains(c)).to_string())
            .collect()
    };
    let ft = toks(find);
    let rt: HashSet<String> = toks(replace).into_iter().collect();
    ft.into_iter()
        .filter(|t| !t.is_empty() && !rt.contains(t) && t.chars().count() >= 4)
        .max_by_key(|t| t.chars().count())
}

fn load_from(base: &Path) -> Result<HashMap<String, Vec<Patch>>, String> {
    if !base.is_dir() {
        return Err(format!("补丁池目录缺失：{}", base.display()));
    }
    let mut files: Vec<_> = fs::read_dir(base)
        .map_err(|e| format!("读 {} 失败: {e}", base.display()))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "patch"))
        .collect();
    files.sort();
    let index_present = base.join("INDEX.json").exists();
    if files.is_empty() && !index_present {
        return Err(format!(
            "补丁池目录为空（无 *.patch 且无 INDEX.json）：{}",
            base.display()
        ));
    }
    let mut out: HashMap<String, Vec<Patch>> = HashMap::new();
    for path in files {
        let text = fs::read_to_string(&path).map_err(|e| format!("读 {} 失败: {e}", path.display()))?;
        let p = parse_patch(&text, &path.to_string_lossy())?;
        out.entry(p.slug.clone()).or_default().push(p);
    }
    Ok(out)
}

/// 读目录正本 → {slug: [patch]}（按文件名排序）。
pub fn load(root: &Path) -> Result<HashMap<String, Vec<Patch>>, String> {
    load_from(&root.join("baseline").join("en-patches"))
}

fn basename(path: &str) -> String {
    path.replace('\\', "/").rsplit('/').next().unwrap_or("").to_string()
}

/// 对单件应用补丁；filename 限定作用文件（index.html／notes.html／supp）。
pub fn apply(
    patches: &HashMap<String, Vec<Patch>>,
    slug: &str,
    mut html: String,
    filename: &str,
) -> Result<String, String> {
    let Some(items) = patches.get(slug) else {
        return Ok(html);
    };
    for p in items {
        let target = basename(&p.file);
        if !target.is_empty() && target != filename {
            continue;
        }
        let n = html.matches(&p.find).count();
        if n != p.expect {
            return Err(format!(
                "{slug} 补丁 {} 命中 {n} 次，expect {}（上游漂移？先核对 html/ 与 {}）",
                p.id, p.expect, p.patch_file
            ));
        }
        for ctx in &p.context {
            if !ctx.is_empty() && !html.contains(ctx) {
                let snippet: String = ctx.chars().take(40).collect();
                let ellipsis = if ctx.chars().count() > 40 { "…" } else { "" };
                return Err(format!(
                    "{slug} 补丁 {} 上下文失配（{snippet}{ellipsis}；上游漂移？先核对 html/ 与 {}）",
                    p.id, p.patch_file
                ));
            }
        }
        html = html.replace(&p.find, &p.replace);
    }
    Ok(html)
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn index_issues(base: &Path) -> Vec<String> {
    let path = base.join("INDEX.json");
    if !path.exists() {
        return vec!["INDEX.json 缺失（生成物：跑 sep check en-patches --refresh）".to_string()];
    }
    let Ok(text) = fs::read_to_string(&path) else {
        return vec!["INDEX.json 不可读".to_string()];
    };
    let Ok(idx) = serde_json::from_str::<Value>(&text) else {
        return vec!["INDEX.json 不可解析".to_string()];
    };
    let listed: HashMap<String, String> = idx
        .get("patches")
        .and_then(|x| x.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|p| {
                    Some((
                        p.get("id")?.as_str()?.to_string(),
                        p.get("sha256")?.as_str()?.to_string(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    let mut files: Vec<String> = fs::read_dir(base)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".patch"))
        .collect();
    files.sort();
    let ids: HashSet<String> = files.iter().map(|f| f.trim_end_matches(".patch").to_string()).collect();
    let mut issues = Vec::new();
    if listed.keys().cloned().collect::<HashSet<_>>() != ids {
        issues.push("INDEX 与正本 id 集合不一致".to_string());
    }
    for f in files {
        let Ok(raw) = fs::read(base.join(&f)) else { continue };
        let got = sha256_hex(&raw);
        if listed.get(f.trim_end_matches(".patch")) != Some(&got) {
            issues.push(format!("INDEX sha256 与正本不符：{f}（跑 --refresh 再生）"));
        }
    }
    issues
}

fn public_hits(root: &Path, keys: &HashSet<String>) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = keys.iter().map(|k| (k.clone(), Vec::new())).collect();
    if out.is_empty() {
        return out;
    }
    let html = root.join("html");
    let Ok(rd) = fs::read_dir(&html) else { return out };
    let mut slugs: Vec<String> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    slugs.sort();
    for slug in slugs {
        let p = html.join(&slug).join("index.html");
        let Ok(txt) = fs::read_to_string(&p) else { continue };
        for (k, v) in out.iter_mut() {
            if txt.contains(k.as_str()) {
                v.push(slug.clone());
            }
        }
    }
    out
}

/// 重生成 `INDEX.json`（原 specs/039 Python 生成器的 Rust 替代；只写索引，不改正本）。
/// 字段取自各 `*.patch` 头部元数据，`sha256` 为正本字节摘要。
pub fn refresh_index(base: &Path) -> Result<usize, String> {
    let mut files: Vec<PathBuf> = fs::read_dir(base)
        .map_err(|e| format!("读 {} 失败: {e}", base.display()))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "patch"))
        .collect();
    files.sort();
    let mut patches = Vec::new();
    for path in &files {
        let raw = fs::read(path).map_err(|e| format!("读 {} 失败: {e}", path.display()))?;
        let text = String::from_utf8_lossy(&raw);
        let mut meta: HashMap<String, String> = HashMap::new();
        for line in text.lines() {
            let Some(rest) = line.strip_prefix("# ") else { continue };
            let Some((k, v)) = rest.split_once(':') else { continue };
            meta.insert(k.trim().to_string(), v.trim().to_string());
        }
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut entry = serde_json::Map::new();
        for key in ["id", "slug", "file", "category", "source", "origin"] {
            entry.insert(key.to_string(), json!(meta.get(key).cloned().unwrap_or_default()));
        }
        entry.insert(
            "expect".to_string(),
            json!(meta.get("expect").and_then(|s| s.parse::<usize>().ok()).unwrap_or(0)),
        );
        entry.insert("patch".to_string(), json!(format!("baseline/en-patches/{file_name}")));
        entry.insert("sha256".to_string(), json!(sha256_hex(&raw)));
        patches.push(Value::Object(entry));
    }
    let idx = json!({
        "schema": "sep-cn-en-patches-dir/1",
        "generated_at": crate::checks::en_source::utc_now_iso(),
        "note": "生成物，禁手改；正本为同目录 *.patch（ADR-0063 补丁池目录化）。",
        "count": patches.len(),
        "patches": patches,
    });
    let text = serde_json::to_string_pretty(&idx).map_err(|e| e.to_string())?;
    fs::write(base.join("INDEX.json"), format!("{text}\n")).map_err(|e| e.to_string())?;
    Ok(files.len())
}

/// `check_en_patches`：命中计数、准入谓词、INDEX、git apply 预演、公共性探针。
pub fn check(
    root: &Path,
    dir: Option<&str>,
    only: Option<&str>,
    strict: bool,
    git_check: bool,
    no_public: bool,
) -> crate::Envelope {
    check_with(root, dir, only, strict, git_check, no_public, false)
}

/// 同 [`check`]，`refresh` 为真时先重生成 `INDEX.json`（维护用写操作）。
pub fn check_with(
    root: &Path,
    dir: Option<&str>,
    only: Option<&str>,
    strict: bool,
    git_check: bool,
    no_public: bool,
    refresh: bool,
) -> crate::Envelope {
    // --root 可以是相对路径（如 `..`）；git apply 以 root 为 cwd，补丁路径必须先规范化。
    // Windows canonicalize 会加 `\\?\` 前缀，git 打不开，剥掉再用。
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let root = match root.to_string_lossy().strip_prefix(r"\\?\") {
        Some(s) => PathBuf::from(s),
        None => root,
    };
    let root = &root;
    let base = dir.map_or_else(
        || root.join("baseline").join("en-patches"),
        |d| {
            let p = PathBuf::from(d);
            if p.is_absolute() { p } else { root.join(p) }
        },
    );
    let mut refreshed = Value::Null;
    if refresh {
        match refresh_index(&base) {
            Ok(n) => refreshed = json!(n),
            Err(err) => {
                return crate::Envelope::new("check.en-patches", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![crate::Diagnostic::error("E_PATCH", err)]);
            }
        }
    }
    let loaded = match load_from(&base) {
        Ok(v) => v,
        Err(err) => {
            return crate::Envelope::new("check.en-patches", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_PATCH", err)]);
        }
    };
    let mut patches: Vec<&Patch> = Vec::new();
    let mut slugs: Vec<&String> = loaded.keys().collect();
    slugs.sort();
    for slug in slugs {
        if only.is_some_and(|o| o != slug) {
            continue;
        }
        patches.extend(loaded[slug].iter());
    }
    let mut probes: HashMap<String, Vec<String>> = HashMap::new();
    if !no_public {
        let keys: HashSet<String> = patches.iter().filter_map(|p| probe_key(&p.find, &p.replace)).collect();
        probes = public_hits(root, &keys);
    }
    let (mut bad, mut checked, mut admission_bad, mut index_bad, mut git_bad, mut public_candidates) =
        (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    for p in &patches {
        let kind = admission(&p.find, &p.replace);
        if kind.is_none() {
            eprintln!("TEXT-LAYER {} 补丁 {} 改动词符或词序，禁入池", p.slug, p.id);
            admission_bad += 1;
            if strict {
                bad += 1;
            }
        }
        let full = {
            let fp = PathBuf::from(&p.file);
            if fp.is_absolute() { fp } else { root.join(fp) }
        };
        if !full.exists() {
            eprintln!("MISSING FILE {}（补丁 {}）", p.file, p.id);
            bad += 1;
            continue;
        }
        let html = fs::read_to_string(&full).unwrap_or_default();
        let n = html.matches(&p.find).count();
        checked += 1;
        if n != p.expect {
            eprintln!(
                "MISMATCH {} 补丁 {} 命中 {} 次 expect {}（上游漂移？）",
                p.slug, p.id, n, p.expect
            );
            bad += 1;
        }
        if git_check {
            let out = std::process::Command::new("git")
                .args(["apply", "--check", &p.patch_file])
                .current_dir(root)
                .output();
            let ok = out.as_ref().map(|o| o.status.success()).unwrap_or(false);
            if !ok {
                if let Ok(o) = &out {
                    eprintln!("{}", String::from_utf8_lossy(&o.stderr).trim());
                }
                eprintln!("GIT-CHECK {} 补丁 {} 上下文不适用", p.slug, p.id);
                git_bad += 1;
                bad += 1;
            }
        }
        if let Some(key) = probe_key(&p.find, &p.replace)
            && let Some(others) = probes.get(&key)
        {
            let others: Vec<&String> = others.iter().filter(|s| **s != p.slug).collect();
            if !others.is_empty() {
                public_candidates += 1;
                eprintln!(
                    "PUBLIC {} 补丁 {} 变更核心 {:?} 另见于 {} 件",
                    p.slug,
                    p.id,
                    key,
                    others.len()
                );
            }
        }
    }
    if only.is_none() {
        for msg in index_issues(&base) {
            eprintln!("INDEX {msg}");
            index_bad += 1;
            bad += 1;
        }
    }
    let code = if bad == 0 {
        crate::EXIT_OK
    } else {
        crate::EXIT_VIOLATION
    };
    crate::Envelope::new("check.en-patches", code).with_data(json!({
        "schema": "sep-cn-en-patches-dir/1",
        "patches": patches.len(),
        "checked": checked,
        "mismatch": bad,
        "admission_bad": admission_bad,
        "index_bad": index_bad,
        "git_check_bad": git_bad,
        "public_candidates": public_candidates,
        "index_refreshed": refreshed,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sep-en-patches-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap_or(Path::new("."))
            .to_path_buf()
    }

    fn sample_patch() -> String {
        patch_text(Some("upstream-typo"))
    }

    #[test]
    fn load_missing_dir_hard_fails() {
        let d = tmp("missing");
        assert!(load_from(&d.join("nope")).is_err());
    }

    #[test]
    fn load_empty_dir_hard_fails() {
        let d = tmp("empty");
        assert!(load_from(&d).is_err());
    }

    #[test]
    fn load_index_zero_count_is_legal_empty_pool() {
        let d = tmp("zero");
        fs::write(
            d.join("INDEX.json"),
            r#"{"schema":"sep-cn-en-patches-dir/1","count":0,"patches":[]}"#,
        )
        .unwrap();
        assert!(load_from(&d).unwrap().is_empty());
    }

    #[test]
    fn load_ignores_legacy_single_file() {
        let d = tmp("legacy");
        fs::write(d.join("en-patches.json"), r#"{"patches":[]}"#).unwrap();
        assert!(load_from(&d).is_err(), "旧单文件布局不得被当作正本");
    }

    #[test]
    fn load_parses_find_replace_expect() {
        let d = tmp("parse");
        fs::write(d.join("P-900.patch"), sample_patch()).unwrap();
        let out = load_from(&d).unwrap();
        let p = &out["x"][0];
        assert_eq!(p.id, "P-1");
        assert_eq!(p.slug, "x");
        assert_eq!(p.expect, 1);
        assert_eq!(p.find, "old");
        assert_eq!(p.replace, "new");
        assert_eq!(p.context, vec!["a line".to_string(), "d line".to_string()]);
    }

    #[test]
    fn parse_rejects_multi_minus_and_missing_field() {
        let two = sample_patch() + "-second removed line\n";
        assert!(parse_patch(&two, "p.patch").is_err());
        let missing = sample_patch().replace("# source: s\n", "");
        assert!(parse_patch(&missing, "p.patch").is_err());
    }

    #[test]
    fn load_malformed_patch_hard_fails() {
        let d = tmp("malformed");
        let broken = sample_patch().replace("-old\n", "");
        fs::write(d.join("P-902.patch"), broken).unwrap();
        assert!(load_from(&d).is_err(), "缺减行不得静默跳过");
    }

    #[test]
    fn real_pool_passes_admission() {
        let pool = load(&repo_root()).unwrap();
        let mut ids = HashSet::new();
        let mut n = 0;
        for (slug, items) in &pool {
            for p in items {
                assert_eq!(&p.slug, slug);
                assert!(
                    p.patch_file.replace('\\', "/").contains("baseline/en-patches/"),
                    "{}",
                    p.patch_file
                );
                assert!(
                    admission(&p.find, &p.replace).is_some(),
                    "池内补丁 {} 应过准入谓词（文字层禁入池）",
                    p.id
                );
                ids.insert(p.id.clone());
                n += 1;
            }
        }
        assert!(n >= 3, "现役补丁池不应为空（实为 {n}）");
        assert!(ids.contains("P-001") && ids.contains("P-003"), "{ids:?}");
    }

    #[test]
    fn real_pool_reverses_to_identity() {
        let root = repo_root();
        let pool = load(&root).unwrap();
        let mut checked = 0;
        for (slug, items) in &pool {
            let mut groups: HashMap<String, Vec<&Patch>> = HashMap::new();
            for p in items {
                groups.entry(basename(&p.file)).or_default().push(p);
            }
            for (fname, group) in groups {
                let path = root.join("html").join(slug).join(&fname);
                let Ok(text) = fs::read_to_string(&path) else {
                    continue;
                };
                let mut forward = text.clone();
                for p in &group {
                    let n = forward.matches(&p.find).count();
                    assert_eq!(n, p.expect, "正向 {slug}/{fname} {}", p.id);
                    for ctx in &p.context {
                        if !ctx.is_empty() {
                            assert!(forward.contains(ctx), "上下文失配 {slug}/{fname} {}", p.id);
                        }
                    }
                    forward = forward.replace(&p.find, &p.replace);
                }
                let mut back = forward.clone();
                for p in group.iter().rev() {
                    let n = back.matches(&p.replace).count();
                    assert_eq!(n, p.expect, "逆应用 {slug}/{fname} {}", p.id);
                    back = back.replace(&p.replace, &p.find);
                }
                assert_eq!(back, text, "unpatch∘patch ≠ id（{slug}/{fname}）");
                assert_eq!(
                    apply(&pool, slug, text.clone(), &fname).unwrap(),
                    forward,
                    "正向须与生产链同源（{slug}/{fname}）"
                );
                checked += 1;
            }
        }
        assert!(checked > 0, "现役池应至少覆盖一个文件");
    }

    #[test]
    fn apply_is_file_scoped() {
        let mk = |file: &str, find: &str, replace: &str| Patch {
            id: "P-1".into(),
            slug: "x".into(),
            file: file.into(),
            origin: "upstream-typo".into(),
            expect: 1,
            find: find.into(),
            replace: replace.into(),
            context: Vec::new(),
            patch_file: "p.patch".into(),
        };
        let mut map = HashMap::new();
        map.insert(
            "x".to_string(),
            vec![
                mk("html/x/index.html", "old", "new"),
                mk("html/x/notes.html", "alpha", "beta"),
            ],
        );
        assert_eq!(apply(&map, "x", "old alpha".into(), "index.html").unwrap(), "new alpha");
        assert_eq!(
            apply(&map, "x", "old alpha".into(), "notes.html").unwrap(),
            "old beta",
            "index.html 补丁不得作用于 notes.html"
        );
        assert_eq!(apply(&map, "x", "old".into(), "index.html").unwrap(), "new");
    }

    #[test]
    fn public_hits_counts_files() {
        let d = tmp("public");
        for (slug, body) in [("a", "x Einstein1949b y"), ("b", "no hit"), ("c", "x Einstein1949b y")] {
            fs::create_dir_all(d.join("html").join(slug)).unwrap();
            fs::write(d.join("html").join(slug).join("index.html"), body).unwrap();
        }
        let keys: HashSet<String> = ["Einstein1949b".to_string()].into_iter().collect();
        let hits = public_hits(&d, &keys);
        let mut got = hits["Einstein1949b"].clone();
        got.sort();
        assert_eq!(got, vec!["a".to_string(), "c".to_string()]);
    }

    #[test]
    fn index_issues_consistency_and_tamper() {
        let d = tmp("index");
        let body = sample_patch();
        fs::write(d.join("P-900.patch"), &body).unwrap();
        let sha = sha256_hex(body.as_bytes());
        let idx = json!({
            "schema": "sep-cn-en-patches-dir/1",
            "count": 1,
            "patches": [{"id": "P-900", "slug": "x", "file": "html/x/index.html",
                         "expect": 1, "category": "c", "source": "s",
                         "patch": "baseline/en-patches/P-900.patch", "sha256": sha}]
        });
        fs::write(d.join("INDEX.json"), idx.to_string()).unwrap();
        assert!(index_issues(&d).is_empty(), "{:?}", index_issues(&d));
        fs::write(d.join("P-900.patch"), format!("{body}\n")).unwrap();
        let issues = index_issues(&d);
        assert!(issues.iter().any(|m| m.contains("sha256")), "{issues:?}");
    }

    #[test]
    fn index_missing_flagged() {
        let d = tmp("index-missing");
        assert!(!index_issues(&d).is_empty());
    }

    #[test]
    fn check_real_repo_is_green() {
        let env = check_with(&repo_root(), None, None, true, false, true, false);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["mismatch"], 0, "{}", env.data);
        assert!(env.data["patches"].as_u64().unwrap_or(0) >= 3, "{}", env.data);
    }

    #[test]
    fn check_missing_pool_is_input_error() {
        let d = tmp("check-missing");
        let env = check_with(&d, None, None, true, false, true, false);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING, "{:?}", env.errors);
    }

    #[test]
    fn refresh_index_rewrites_generated_index() {
        let d = tmp("refresh");
        fs::write(d.join("P-1.patch"), patch_text(Some("upstream-typo"))).unwrap();
        let n = refresh_index(&d).unwrap();
        assert_eq!(n, 1);
        assert!(index_issues(&d).is_empty(), "{:?}", index_issues(&d));
        let idx: Value = serde_json::from_str(&fs::read_to_string(d.join("INDEX.json")).unwrap()).unwrap();
        assert_eq!(idx["patches"][0]["id"], "P-1");
        assert_eq!(idx["patches"][0]["slug"], "x");
        assert_eq!(idx["patches"][0]["expect"], 1);
        assert_eq!(idx["patches"][0]["origin"], "upstream-typo");
        // 正本变更后 --refresh 重新对齐
        fs::write(d.join("P-1.patch"), format!("{}\n", patch_text(Some("upstream-typo")))).unwrap();
        assert!(!index_issues(&d).is_empty());
        let dir = d.to_string_lossy().to_string();
        let env = check_with(&d, Some(&dir), None, false, false, true, true);
        assert_eq!(
            env.data["index_refreshed"], 1,
            "exit={} data={} errors={:?}",
            env.exit_code, env.data, env.errors
        );
        assert_eq!(env.data["index_bad"], 0, "{}", env.data);
    }

    #[test]
    fn parse_minimal_patch() {
        let t = "# id: P-1\n# slug: x\n# file: html/x/index.html\n# expect: 1\n# category: c\n# source: s\n# origin: upstream-typo\n--- a\n+++ b\n@@ -1 +1 @@\n-old\n+new\n";
        let p = parse_patch(t, "p.patch").unwrap();
        assert_eq!(p.find, "old");
        assert_eq!(p.replace, "new");
        assert_eq!(p.expect, 1);
    }

    #[test]
    fn apply_counts_and_context() {
        let mut map = HashMap::new();
        map.insert(
            "x".to_string(),
            vec![Patch {
                id: "P-1".into(),
                slug: "x".into(),
                file: "html/x/index.html".into(),
                origin: "upstream-typo".into(),
                expect: 1,
                find: "old".into(),
                replace: "new".into(),
                context: vec!["ctx".into()],
                patch_file: "p.patch".into(),
            }],
        );
        assert_eq!(apply(&map, "x", "ctx old".into(), "index.html").unwrap(), "ctx new");
        assert!(apply(&map, "x", "ctx old old".into(), "index.html").is_err());
        assert!(apply(&map, "x", "old".into(), "index.html").is_err());
    }

    // 073-A3.1：对齐 `test_en_patches_dir.py` 的 origin／准入／探针组。

    fn patch_text(origin: Option<&str>) -> String {
        let head = [
            "# id: P-1",
            "# slug: x",
            "# file: html/x/index.html",
            "# expect: 1",
            "# category: c",
            "# source: s",
        ];
        let mut lines: Vec<String> = head.iter().map(|s| s.to_string()).collect();
        if let Some(o) = origin {
            lines.push(format!("# origin: {o}"));
        }
        lines.extend([
            "--- a".to_string(),
            "+++ b".to_string(),
            "@@ -1,3 +1,3 @@".to_string(),
            " a line".to_string(),
            "-old".to_string(),
            "+new".to_string(),
            " d line".to_string(),
        ]);
        lines.join("\n") + "\n"
    }

    #[test]
    fn origin_parsed_and_validated() {
        assert!(parse_patch(&patch_text(Some("converter-gap")), "p.patch").is_ok());
        assert!(parse_patch(&patch_text(None), "p.patch").is_err());
        assert!(parse_patch(&patch_text(Some("whatever")), "p.patch").is_err());
    }

    #[test]
    fn admission_classifies_blank_tag_text() {
        assert_eq!(admission("a b", "a  b"), Some("blank"));
        assert_eq!(admission("x <div>", "x </div>"), Some("tag"));
        assert_eq!(admission("old", "new"), None);
    }

    #[test]
    fn probe_key_glued_token_and_markup_diff() {
        assert_eq!(
            probe_key("b Einstein1949b c", "b Einstein 1949b c"),
            Some("Einstein1949b".to_string())
        );
        assert_eq!(probe_key("x <div>", "x </div>"), None);
    }

    #[test]
    fn apply_context_mismatch_with_multibyte_context_returns_err() {
        let ctx = "中文上下文".repeat(10) + "αβγδεζηθικ";
        let mut map = HashMap::new();
        map.insert(
            "x".to_string(),
            vec![Patch {
                id: "P-1".into(),
                slug: "x".into(),
                file: "html/x/index.html".into(),
                origin: "upstream-typo".into(),
                expect: 1,
                find: "old".into(),
                replace: "new".into(),
                context: vec![ctx.clone()],
                patch_file: "p.patch".into(),
            }],
        );
        let err = apply(&map, "x", "old html".into(), "index.html").expect_err("上下文失配应返回 Err");
        assert!(err.contains("上下文失配"), "{err}");
        let expected: String = ctx.chars().take(40).collect();
        assert!(err.contains(&expected), "{err}");
        assert!(err.contains('…'), "超长上下文应带省略号：{err}");
    }
}
