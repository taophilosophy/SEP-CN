//! 图片引用检查（自 `tools/check_images.py` 迁移，rules/01 图片三条硬性要求）。
//!
//! 悬空引用、大小写不符、未本地化外链、站点绝对路径、未引用资产。
//! `--gate`：悬空／大小写／外链任一 >0 退出 1；未引用资产只告警。

use crate::{EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::json;
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

static MD_IMG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"!\[(?:[^\[\]]|\[[^\[\]]*\])*\]\(\s*([^)\s]+)").unwrap());
static HTML_IMG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)<img[^>]*\bsrc=["']([^"']+)["']"#).unwrap());
static LINK_IMG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\]\(\s*([^)\s]+\.(?:png|jpe?g|gif|svg|webp|bmp))(?:\s|\))").unwrap());
static REMOTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(https?:|data:|mailto:|ftp:|//)").unwrap());
static ABS_PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^/").unwrap());
static INLINE_CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").unwrap());

const SKIP_DIRS: [&str; 11] = [
    ".git",
    ".gitbook",
    "node_modules",
    "script",
    "state",
    ".zcode",
    ".vitepress",
    "public",
    "dist",
    "en",
    "html",
];
const IMG_EXT: [&str; 7] = [".png", ".jpg", ".jpeg", ".gif", ".svg", ".webp", ".bmp"];

fn walk_md(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            let name = p
                .file_name()
                .map(|x| x.to_string_lossy().to_string())
                .unwrap_or_default();
            if !SKIP_DIRS.contains(&name.as_str()) {
                walk_md(&p, out);
            }
        } else if p.extension().is_some_and(|x| x == "md") {
            out.push(p);
        }
    }
}

fn norm(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn iter_refs(text: &str) -> Vec<(String, &'static str)> {
    let mut out = Vec::new();
    let mut fence = false;
    for raw in text.split('\n') {
        let s = raw.trim();
        if s.starts_with("```") || s.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let line = INLINE_CODE.replace_all(raw, "").to_string();
        for m in MD_IMG.captures_iter(&line) {
            if let Some(g) = m.get(1) {
                out.push((g.as_str().to_string(), "img"));
            }
        }
        for m in HTML_IMG.captures_iter(&line) {
            if let Some(g) = m.get(1) {
                out.push((g.as_str().to_string(), "html"));
            }
        }
        for m in LINK_IMG.captures_iter(&line) {
            if let Some(g) = m.get(1) {
                out.push((g.as_str().to_string(), "link"));
            }
        }
    }
    out
}

fn exact_exists(target: &Path) -> bool {
    if !target.is_file() {
        return false;
    }
    let (Some(dir), Some(base)) = (target.parent(), target.file_name()) else {
        return false;
    };
    let base = base.to_string_lossy().to_string();
    std::fs::read_dir(dir)
        .ok()
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .any(|e| e.file_name().to_string_lossy() == base)
        })
        .unwrap_or(false)
}

fn case_hit(target: &Path) -> Option<PathBuf> {
    let (dir, base) = (target.parent()?, target.file_name()?.to_string_lossy().to_lowercase());
    let rd = std::fs::read_dir(dir).ok()?;
    for e in rd.filter_map(|e| e.ok()) {
        if e.file_name().to_string_lossy().to_lowercase() == base {
            return Some(e.path());
        }
    }
    None
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

struct Report {
    md_files: usize,
    readable: usize,
    dangling: Vec<(String, String)>,
    case: Vec<(String, String, String)>,
    remote: Vec<(String, String)>,
    absolute: Vec<(String, String)>,
    orphans: Vec<String>,
}

fn scan(root: &Path) -> Report {
    let mut md_files = Vec::new();
    walk_md(root, &mut md_files);
    let mut dangling = Vec::new();
    let mut case = Vec::new();
    let mut remote = Vec::new();
    let mut absolute = Vec::new();
    let mut readable = 0usize;
    let mut referenced: BTreeSet<PathBuf> = BTreeSet::new();
    for path in &md_files {
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        let rel_md = rel(root, path);
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for (r, kind) in iter_refs(text) {
            if !seen.insert(r.clone()) {
                continue;
            }
            if kind == "link" {
                if REMOTE.is_match(&r) || r.starts_with('#') || ABS_PATH.is_match(&r) {
                    continue;
                }
            } else if REMOTE.is_match(&r) || r.starts_with('#') {
                remote.push((rel_md.clone(), r));
                continue;
            } else if ABS_PATH.is_match(&r) {
                absolute.push((rel_md.clone(), r));
                continue;
            }
            let clean = r.split('#').next().unwrap_or(&r);
            let target = norm(&path.parent().unwrap_or(root).join(clean));
            if exact_exists(&target) {
                readable += 1;
                referenced.insert(norm(&target));
                continue;
            }
            let rel_target = rel(root, &target);
            if rel_target.starts_with("en/assets/") && !root.join("en").join("assets").is_dir() {
                continue;
            }
            if let Some(hit) = case_hit(&target) {
                case.push((rel_md.clone(), r, rel(root, &hit)));
            } else {
                dangling.push((rel_md.clone(), r));
            }
        }
    }
    let mut orphans = Vec::new();
    collect_assets(&root.join("assets"), &referenced, root, &mut orphans);
    orphans.sort();
    Report {
        md_files: md_files.len(),
        readable,
        dangling,
        case,
        remote,
        absolute,
        orphans,
    }
}

fn collect_assets(dir: &Path, referenced: &BTreeSet<PathBuf>, root: &Path, out: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.filter_map(|e| e.ok()) {
        let p = e.path();
        if p.is_dir() {
            collect_assets(&p, referenced, root, out);
            continue;
        }
        let name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
        if !IMG_EXT.iter().any(|ext| name.ends_with(ext)) {
            continue;
        }
        if !referenced.contains(&norm(&p)) {
            out.push(rel(root, &p));
        }
    }
}

fn render(res: &Report) -> String {
    let mut out = vec!["# 图片检查报告".to_string(), String::new()];
    out.push(format!(
        "扫描 md {} 个；可解析本地引用 {} 条；悬空 {}、大小写不符 {}、外部地址 {}、站点绝对路径 {}、未引用资产 {}。",
        res.md_files,
        res.readable,
        res.dangling.len(),
        res.case.len(),
        res.remote.len(),
        res.absolute.len(),
        res.orphans.len()
    ));
    if !res.dangling.is_empty() {
        out.push(String::new());
        out.push("## 悬空引用（引用的图片文件不存在）".into());
        for (a, b) in &res.dangling {
            out.push(format!("| {a} | `{b}` |"));
        }
    }
    if !res.case.is_empty() {
        out.push(String::new());
        out.push("## 大小写不符（Linux CI 会 404）".into());
        for (a, b, c) in &res.case {
            out.push(format!("| {a} | `{b}` | `{c}` |"));
        }
    }
    if !res.remote.is_empty() {
        out.push(String::new());
        out.push("## 未本地化（外部地址）".into());
        for (a, b) in &res.remote {
            out.push(format!("| {a} | `{b}` |"));
        }
    }
    if !res.absolute.is_empty() {
        out.push(String::new());
        out.push("## 站点绝对路径（`/...`，告警）".into());
        for (a, b) in &res.absolute {
            out.push(format!("| {a} | `{b}` |"));
        }
    }
    if !res.orphans.is_empty() {
        out.push(String::new());
        out.push("## 未引用资产（`assets/` 下无任何引用的图片）".into());
        for p in &res.orphans {
            out.push(format!("* `{p}`"));
        }
    }
    out.join("\n").trim_end().to_string() + "\n"
}

pub fn run(root: &Path, gate: bool, out: Option<&str>) -> Envelope {
    let res = scan(root);
    let hard = !res.dangling.is_empty() || !res.case.is_empty() || !res.remote.is_empty();
    let hard_n = res.dangling.len() + res.case.len() + res.remote.len();
    let total = hard_n + res.absolute.len() + res.orphans.len();
    let out_path = out
        .map(|x| root.join(x))
        .unwrap_or_else(|| root.join("state").join("image-report.md"));
    let mut written = false;
    if total > 0 {
        if let Some(parent) = out_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        written = std::fs::write(&out_path, render(&res)).is_ok();
    } else if out_path.is_file() {
        let _ = std::fs::remove_file(&out_path);
    }
    let code = if gate && hard { EXIT_VIOLATION } else { EXIT_OK };
    Envelope::new("check.images", code).with_data(json!({
        "md_files": res.md_files,
        "readable": res.readable,
        "dangling": res.dangling,
        "case": res.case,
        "remote": res.remote,
        "absolute": res.absolute,
        "orphans": res.orphans,
        "report": out_path.to_string_lossy(),
        "report_written": written,
    }))
}
