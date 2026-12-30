use crate::atomic_file::is_link_or_reparse;
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

const SKIP_DIRS: [&str; 9] = [
    ".git",
    "node_modules",
    "en",
    "html",
    "baseline",
    "script",
    ".specify",
    ".zcode",
    // 工具缓存（约 90 万文件）只由 run_cache 白名单处理，clean 垃圾扫描不进入。
    ".mimosa",
];
const PROTECTED_PATHS: [&str; 5] = ["en", "html", "zh", "baseline", "zh/SUMMARY.md"];
/// 非 cache 垃圾目录扫描不含 `target`：构建目录只允许经 `--cache --include-target` 显式清理。
const JUNK_DIRS: [&str; 5] = [
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    ".ruff_cache",
    ".screenshots",
];
const JUNK_FILES: [&str; 3] = [".DS_Store", "Thumbs.db", "desktop.ini"];
const JUNK_SUFFIXES: [&str; 6] = [".pyc", ".pyo", ".tmp", ".bak", ".swp", ".log"];
const NEVER_DELETE: [&str; 2] = [".secrets", ".env"];
/// 事实源与治理根目录（按首段路径组件保护）。
const PROTECTED_ROOT_DIRS: [&str; 6] = ["en", "html", "zh", "baseline", "rules", "tasks"];

fn budget_for(kind: &str) -> u64 {
    match kind {
        "rust-build" => 4 * 1024 * 1024 * 1024,
        "build-accel" => 2 * 1024 * 1024 * 1024,
        "tool-cache" | "site-cache" | "site-build" | "node-cache" | "session-draft" | "run-report" => {
            1024 * 1024 * 1024
        }
        "python-cache" => 100 * 1024 * 1024,
        _ => 1024 * 1024 * 1024,
    }
}

fn retention_days_for(kind: &str) -> u32 {
    match kind {
        "run-report" => 30,
        _ => 7,
    }
}

#[derive(Debug, Serialize, Clone)]
struct Target {
    path: String,
    kind: &'static str,
}

#[derive(Debug, Serialize)]
struct Report {
    targets: Vec<Target>,
    /// 实际删除的路径（仅 `--go` 时非空）。空数组不序列化，保持 `--check` 的旧 JSON 形状
    /// （`targets`／`issues`／`ok`），不破坏既有 golden `clean_check` 与下游解析。
    #[serde(skip_serializing_if = "Vec::is_empty")]
    deleted: Vec<String>,
    issues: Vec<String>,
    ok: bool,
}

fn posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn tracked_set(root: &Path) -> Result<HashSet<String>, String> {
    let out = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git 不可用：{e}"))?;
    if !out.status.success() {
        return Err("git ls-files 失败".to_string());
    }
    Ok(out
        .stdout
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).to_string())
        .collect())
}

fn under(rel: &str, prefixes: &[&str]) -> bool {
    prefixes.iter().any(|p| rel == *p || rel.starts_with(&format!("{p}/")))
}

/// 组件级保护判定：保护首段事实源目录、`.secrets`／`.env`／`.git` 以及任何 `..` 路径组件。
fn is_protected_rel(rel: &str) -> bool {
    let mut parts: Vec<String> = Vec::new();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(s) => parts.push(s.to_string_lossy().to_string()),
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
            Component::ParentDir => return true,
        }
    }
    let Some(first) = parts.first().map(String::as_str) else {
        return true;
    };
    if PROTECTED_ROOT_DIRS.contains(&first) {
        return true;
    }
    parts.iter().any(|p| matches!(p.as_str(), ".git" | ".secrets" | ".env"))
}

fn has_tracked_under(rel: &str, tracked: &HashSet<String>) -> bool {
    tracked.iter().any(|t| t == rel || t.starts_with(&format!("{rel}/")))
}

fn is_junk_dir(_rel: &str, name: &str) -> bool {
    JUNK_DIRS.contains(&name)
}

fn is_junk_file(_rel: &str, name: &str) -> bool {
    JUNK_FILES.contains(&name) || JUNK_SUFFIXES.iter().any(|suffix| name.ends_with(suffix))
}

fn tracked_dirs(tracked: &HashSet<String>) -> HashSet<String> {
    let mut dirs = HashSet::new();
    for item in tracked {
        let mut p = item.as_str();
        while let Some(i) = p.rfind('/') {
            p = &p[..i];
            dirs.insert(p.to_string());
        }
    }
    dirs
}

fn handle_dir(root: &Path, path: &Path, tracked: &HashSet<String>, dirs: &HashSet<String>, out: &mut Vec<Target>) {
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let rel = posix(path.strip_prefix(root).unwrap_or(path));
    if SKIP_DIRS.contains(&name.as_str()) || NEVER_DELETE.contains(&name.as_str()) {
        return;
    }
    if is_junk_dir(&rel, &name) {
        if !dirs.contains(&rel) && !has_tracked_under(&rel, tracked) {
            out.push(Target { path: rel, kind: "dir" });
        }
        return;
    }
    scan_children(root, path, tracked, dirs, out);
}

fn handle_file(root: &Path, path: &Path, tracked: &HashSet<String>, out: &mut Vec<Target>) {
    let rel = posix(path.strip_prefix(root).unwrap_or(path));
    if tracked.contains(&rel) {
        return;
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    if is_junk_file(&rel, &name) {
        out.push(Target {
            path: rel,
            kind: "file",
        });
    }
}

fn scan_children(root: &Path, dir: &Path, tracked: &HashSet<String>, dirs: &HashSet<String>, out: &mut Vec<Target>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut subdirs: Vec<PathBuf> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        // 必须先以 symlink_metadata 判链接/reparse，绝不用会跟随链接的 path.is_dir()。
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if is_link_or_reparse(&meta) {
            continue;
        }
        if meta.is_dir() {
            subdirs.push(path);
        } else if meta.is_file() {
            files.push(path);
        }
    }
    subdirs.sort();
    files.sort();
    for path in subdirs {
        handle_dir(root, &path, tracked, dirs, out);
    }
    for path in files {
        handle_file(root, &path, tracked, out);
    }
}

fn protected_issues(root: &Path, targets: &[Target]) -> Vec<String> {
    let mut issues = Vec::new();
    for p in PROTECTED_PATHS {
        if !root.join(p).exists() {
            issues.push(format!("保护件缺失：{p}"));
        }
    }
    for target in targets {
        if under(&target.path, &PROTECTED_PATHS) {
            issues.push(format!("越界目标：{}", target.path));
        }
    }
    issues
}

/// 删除前四重防线：保护路径拒删、目标非链接/reparse、父目录 canonical 在根内、真实路径不落入受保护目录。
fn delete(root: &Path, target: &Target) -> Result<(), String> {
    let rel = target.path.as_str();
    if is_protected_rel(rel) || under(rel, &NEVER_DELETE) {
        return Err(format!("受保护路径拒绝删除：{rel}"));
    }
    let path = root.join(rel);
    let meta = fs::symlink_metadata(&path).map_err(|e| format!("{}：{e}", target.path))?;
    if is_link_or_reparse(&meta) {
        return Err(format!("拒绝删除符号链接或重解析点目标：{}", target.path));
    }
    if target.kind == "dir" && !meta.is_dir() {
        return Err(format!("目标类型与登记不符（非目录）：{}", target.path));
    }
    if target.kind != "dir" && !meta.is_file() {
        return Err(format!("目标类型与登记不符（非普通文件）：{}", target.path));
    }
    let root_canon = fs::canonicalize(root).map_err(|e| format!("根目录解析失败：{e}"))?;
    let parent = path.parent().ok_or_else(|| format!("目标无父目录：{}", target.path))?;
    let parent_canon = fs::canonicalize(parent).map_err(|e| format!("父目录解析失败：{e}"))?;
    if !parent_canon.starts_with(&root_canon) {
        return Err(format!("经解析路径越出允许根：{}", target.path));
    }
    if let Ok(canon_target) = fs::canonicalize(&path) {
        for pd in PROTECTED_ROOT_DIRS.iter().copied().chain(NEVER_DELETE) {
            let p_abs = root.join(pd);
            if p_abs.exists()
                && let Ok(p_canon) = fs::canonicalize(&p_abs)
                && canon_target.starts_with(&p_canon)
            {
                return Err(format!("真实路径落入受保护目录（{pd}）：{}", target.path));
            }
        }
    }
    let result = if target.kind == "dir" {
        fs::remove_dir_all(&path)
    } else {
        fs::remove_file(&path)
    };
    result.map_err(|e| format!("{}：{e}", target.path))
}

#[derive(Debug, Serialize)]
struct CacheTarget {
    path: String,
    kind: &'static str,
    files: usize,
    bytes: u64,
    budget_bytes: u64,
    /// R6.3 标准键（与 `budget_bytes` 同值并存以兼容旧脚本）。
    budget: u64,
    over_budget: bool,
    age_days: u32,
    retention_days: u32,
    /// R6.3 标准键（与 `retention_days` 同值并存）。
    retention: u32,
    eligible: bool,
    reason: &'static str,
    eligible_files: usize,
    eligible_bytes: u64,
    /// rust-build 目标中允许清理的子目录（只含 debug／incremental，绝不含 release）。
    cleanup_subdirs: Vec<String>,
    /// 统计期间 IO 错误次数（体积可能被低估）。
    scan_errors: usize,
}

#[derive(Debug, Serialize)]
struct CacheReport {
    schema: &'static str,
    dry_run: bool,
    targets: Vec<CacheTarget>,
    total_bytes: u64,
    budget_bytes: u64,
    budget: u64,
    over_budget: bool,
    over_budget_targets: Vec<String>,
    warnings: Vec<String>,
    never_deleted: Vec<String>,
    deleted: Vec<String>,
    failures: Vec<String>,
}

fn dir_usage(path: &Path) -> (usize, u64, Option<SystemTime>, usize) {
    let mut files = 0usize;
    let mut bytes = 0u64;
    let mut errors = 0usize;
    let mut newest: Option<SystemTime> = None;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => {
                errors += 1;
                continue;
            }
        };
        for entry in entries {
            let Ok(entry) = entry else {
                errors += 1;
                continue;
            };
            let p = entry.path();
            let Ok(meta) = fs::symlink_metadata(&p) else {
                errors += 1;
                continue;
            };
            if is_link_or_reparse(&meta) {
                continue;
            }
            if meta.is_dir() {
                stack.push(p);
            } else if meta.is_file() {
                files += 1;
                bytes += meta.len();
                if let Ok(modified) = meta.modified()
                    && newest.is_none_or(|n| modified > n)
                {
                    newest = Some(modified);
                }
            }
        }
    }
    if newest.is_none() {
        newest = fs::metadata(path).ok().and_then(|m| m.modified().ok());
    }
    (files, bytes, newest, errors)
}

fn age_days(newest: Option<SystemTime>) -> u32 {
    let Some(t) = newest else { return 0 };
    match SystemTime::now().duration_since(t) {
        Ok(d) => (d.as_secs() / 86_400).min(u32::MAX as u64) as u32,
        Err(_) => 0,
    }
}

fn expired_files(root: &Path, path: &Path, retention: u32, tracked: &HashSet<String>) -> Vec<PathBuf> {
    let cut_secs = retention as u64 * 86_400;
    let now = SystemTime::now();
    let mut out = Vec::new();
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            let Ok(meta) = fs::symlink_metadata(&p) else { continue };
            if is_link_or_reparse(&meta) {
                continue;
            }
            if meta.is_dir() {
                stack.push(p);
            } else if meta.is_file()
                && let Ok(modified) = meta.modified()
            {
                let rel = posix(p.strip_prefix(root).unwrap_or(&p));
                if tracked.contains(&rel) || is_protected_rel(&rel) {
                    continue;
                }
                let age = now.duration_since(modified).map(|d| d.as_secs()).unwrap_or(0);
                if age >= cut_secs {
                    out.push(p);
                }
            }
        }
    }
    out.sort();
    out
}

/// 删除过期文件并回收空目录：逐项容错，返回（实际成功删除数，失败明细，成功相对路径）。
fn prune_expired(
    root: &Path,
    rel: &str,
    retention: u32,
    tracked: &HashSet<String>,
) -> (usize, Vec<String>, Vec<String>) {
    let base = root.join(rel);
    let files = expired_files(root, &base, retention, tracked);
    let mut removed_paths = Vec::new();
    let mut failures = Vec::new();
    let mut dirs: HashSet<PathBuf> = HashSet::new();
    for f in &files {
        match fs::remove_file(f) {
            Ok(()) => {
                let r = posix(f.strip_prefix(root).unwrap_or(f));
                removed_paths.push(r);
                let mut parent = f.parent();
                while let Some(d) = parent {
                    if d == base || !d.starts_with(&base) {
                        break;
                    }
                    dirs.insert(d.to_path_buf());
                    parent = d.parent();
                }
            }
            Err(e) => failures.push(format!("{}：{e}", f.display())),
        }
    }
    let mut ordered: Vec<PathBuf> = dirs.into_iter().collect();
    ordered.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for dir in ordered {
        let _ = fs::remove_dir(&dir);
    }
    let count = removed_paths.len();
    (count, failures, removed_paths)
}

/// 枚举根层白名单之外的嵌套 `.mimosa` 工具缓存目录（不跟随链接与 junction）。
fn nested_mimosa_dirs(root: &Path) -> Vec<String> {
    let skip = [
        "target",
        "node_modules",
        ".git",
        ".screenshots",
        "html",
        "en",
        "zh",
        "translations",
    ];
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if !meta.is_dir() || is_link_or_reparse(&meta) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if name == ".mimosa" {
                if let Ok(rel) = path.strip_prefix(root) {
                    let rel = rel.to_string_lossy().replace('\\', "/");
                    if rel != ".mimosa" && rel != "sep-core/.mimosa" {
                        out.push(rel);
                    }
                }
                continue;
            }
            if skip.contains(&name.as_str()) {
                continue;
            }
            stack.push(path);
        }
    }
    out.sort();
    out
}

/// 保留原公开签名包装（测试与外部旧调用方兼容）；CLI 走 `run_cache_checked`。
#[allow(clippy::too_many_arguments)]
#[allow(dead_code)]
pub fn run_cache(
    root: &Path,
    go: bool,
    include_target: bool,
    include_mimosa: bool,
    include_state: bool,
    include_script: bool,
    include_site: bool,
) -> Envelope {
    run_cache_checked(
        root,
        go,
        include_target,
        include_mimosa,
        include_state,
        include_script,
        include_site,
        false,
        false,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn run_cache_checked(
    root: &Path,
    go: bool,
    include_target: bool,
    include_mimosa: bool,
    include_state: bool,
    include_script: bool,
    include_site: bool,
    check: bool,
    strict: bool,
) -> Envelope {
    let mut candidates: Vec<(String, &'static str, bool)> = vec![
        (".mimosa".to_string(), "tool-cache", include_mimosa),
        ("sep-core/.mimosa".to_string(), "tool-cache", include_mimosa),
        ("sep-core/target".to_string(), "rust-build", include_target),
        ("target".to_string(), "rust-build", include_target),
        (".sccache".to_string(), "build-accel", include_target),
        ("node_modules/.cache".to_string(), "node-cache", true),
        (".vitepress/cache".to_string(), "site-cache", true),
        (".vitepress/cache-build".to_string(), "site-cache", include_site),
        (".vitepress/dist".to_string(), "site-build", include_site),
        ("public/mathjax".to_string(), "site-build", include_site),
        (".pytest_cache".to_string(), "python-cache", true),
        (".mypy_cache".to_string(), "python-cache", true),
        (".ruff_cache".to_string(), "python-cache", true),
        ("__pycache__".to_string(), "python-cache", true),
        ("tools/__pycache__".to_string(), "python-cache", true),
        ("script/__pycache__".to_string(), "python-cache", true),
        ("state".to_string(), "run-report", include_state),
        ("script".to_string(), "session-draft", include_script),
    ];
    if let Ok(entries) = fs::read_dir(root.join(".vitepress")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let meta = fs::symlink_metadata(entry.path());
            if name.starts_with("dist-")
                && let Ok(m) = meta
                && m.is_dir()
                && !is_link_or_reparse(&m)
            {
                candidates.push((format!(".vitepress/{name}"), "site-build", include_site));
            }
        }
    }
    for rel in nested_mimosa_dirs(root) {
        candidates.push((rel, "tool-cache", include_mimosa));
    }
    candidates.sort_by(|a, b| a.0.cmp(&b.0));
    candidates.dedup_by(|a, b| a.0 == b.0);

    let tracked = tracked_set(root).unwrap_or_default();
    let root_canon = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let scanned: Vec<Option<CacheTarget>> = candidates
        .par_iter()
        .map(|(rel, kind, eligible_by_flag)| {
            let path = root.join(rel);
            let Ok(meta) = fs::symlink_metadata(&path) else {
                return None;
            };
            let budget = budget_for(kind);
            let retention = retention_days_for(kind);
            let excluded = |reason: &'static str| {
                Some(CacheTarget {
                    path: rel.clone(),
                    kind,
                    files: 0,
                    bytes: 0,
                    budget_bytes: budget,
                    budget,
                    over_budget: false,
                    age_days: 0,
                    retention_days: retention,
                    retention,
                    eligible: false,
                    reason,
                    eligible_files: 0,
                    eligible_bytes: 0,
                    cleanup_subdirs: Vec::new(),
                    scan_errors: 0,
                })
            };
            if is_link_or_reparse(&meta) {
                return excluded("symlink_or_reparse");
            }
            if !meta.is_dir() {
                return None;
            }
            let canon = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            if !canon.starts_with(&root_canon) {
                return excluded("outside-root");
            }
            if under(rel.as_str(), &NEVER_DELETE) || is_protected_rel(rel) {
                return excluded("protected");
            }

            let per_file = matches!(*kind, "run-report" | "session-draft");
            let is_rust_target = *kind == "rust-build" && path.file_name().is_some_and(|n| n == "target");
            let (files, bytes, newest, scan_errors) = dir_usage(&path);
            let mut eligible_files = 0usize;
            let mut eligible_bytes = 0u64;
            let mut cleanup_subdirs: Vec<String> = Vec::new();

            if is_rust_target {
                for sub in ["debug", "incremental"] {
                    let sub_path = path.join(sub);
                    let Ok(sm) = fs::symlink_metadata(&sub_path) else {
                        continue;
                    };
                    if is_link_or_reparse(&sm) || !sm.is_dir() {
                        continue;
                    }
                    let (sf, sb, s_newest, _) = dir_usage(&sub_path);
                    if age_days(s_newest) >= retention {
                        cleanup_subdirs.push(sub.to_string());
                        eligible_files += sf;
                        eligible_bytes += sb;
                    }
                }
            } else if per_file {
                let expired = expired_files(root, &path, retention, &tracked);
                eligible_files = expired.len();
                eligible_bytes = expired
                    .iter()
                    .filter_map(|p| fs::symlink_metadata(p).ok())
                    .map(|m| m.len())
                    .sum();
            }

            let age = age_days(newest);
            let over_budget = bytes > budget;
            let tracked_hit = !per_file && !is_rust_target && has_tracked_under(rel.as_str(), &tracked);
            let (eligible, reason) = if tracked_hit {
                (false, "git-tracked")
            } else if !*eligible_by_flag {
                (false, "flag-required")
            } else if is_rust_target {
                if cleanup_subdirs.is_empty() {
                    (false, "retention")
                } else {
                    (true, "eligible")
                }
            } else if per_file {
                if eligible_files > 0 {
                    (true, "eligible")
                } else {
                    (false, "retention")
                }
            } else if age >= retention {
                (true, "eligible")
            } else {
                (false, "retention")
            };

            Some(CacheTarget {
                path: rel.clone(),
                kind,
                files,
                bytes,
                budget_bytes: budget,
                budget,
                over_budget,
                age_days: age,
                retention_days: retention,
                retention,
                eligible,
                reason,
                eligible_files,
                eligible_bytes,
                cleanup_subdirs,
                scan_errors,
            })
        })
        .collect();
    let mut targets: Vec<CacheTarget> = scanned.into_iter().flatten().collect();
    targets.sort_by(|a, b| a.path.cmp(&b.path));
    let total_bytes: u64 = targets.iter().map(|t| t.bytes).sum();
    let budget_bytes: u64 = targets.iter().map(|t| t.budget_bytes).sum();
    let over_budget_targets: Vec<String> = targets
        .iter()
        .filter(|t| t.over_budget)
        .map(|t| t.path.clone())
        .collect();
    let mut warnings: Vec<String> = Vec::new();
    for t in &targets {
        if t.over_budget {
            warnings.push(format!(
                "超预算：{}（{} 字节 > 预算 {} 字节）",
                t.path, t.bytes, t.budget_bytes
            ));
        }
        if t.scan_errors > 0 {
            warnings.push(format!(
                "扫描存在 {} 处 IO 错误，{} 体积可能被低估",
                t.scan_errors, t.path
            ));
        }
    }
    let never_deleted: Vec<String> = NEVER_DELETE
        .iter()
        .filter(|p| root.join(p).exists())
        .map(|p| (*p).to_string())
        .collect();
    let mut deleted = Vec::new();
    let mut failures = Vec::new();
    if go {
        for target in &targets {
            if !target.eligible || under(&target.path, &NEVER_DELETE) || is_protected_rel(&target.path) {
                continue;
            }
            if target.kind == "rust-build" && target.path.split('/').next_back() == Some("target") {
                for sub in &target.cleanup_subdirs {
                    let rel_sub = format!("{}/{}", target.path, sub);
                    let sub_path = root.join(&rel_sub);
                    let Ok(meta) = fs::symlink_metadata(&sub_path) else {
                        continue;
                    };
                    if is_link_or_reparse(&meta) || !meta.is_dir() || has_tracked_under(&rel_sub, &tracked) {
                        continue;
                    }
                    match fs::remove_dir_all(&sub_path) {
                        Ok(()) => deleted.push(rel_sub),
                        Err(err) => failures.push(format!("{rel_sub}：{err}")),
                    }
                }
                continue;
            }
            let per_file = matches!(target.kind, "run-report" | "session-draft");
            if per_file {
                let (n, errs, _paths) = prune_expired(root, &target.path, target.retention_days, &tracked);
                if n > 0 {
                    deleted.push(format!("{}（{n} 个过期文件）", target.path));
                }
                failures.extend(errs);
                continue;
            }
            let path = root.join(&target.path);
            if !path.exists() {
                continue;
            }
            match fs::symlink_metadata(&path) {
                Ok(m) if !is_link_or_reparse(&m) && m.is_dir() => match fs::remove_dir_all(&path) {
                    Ok(()) => deleted.push(target.path.clone()),
                    Err(err) => failures.push(format!("{}：{err}", target.path)),
                },
                _ => failures.push(format!("{}：删除前复核发现路径类型变化，已拒绝删除", target.path)),
            }
        }
    }
    let over_budget = !over_budget_targets.is_empty();
    let pending_eligible = targets.iter().any(|t| t.eligible);
    let check_failed = !go && ((check || strict) && (pending_eligible || over_budget));
    let failed = !failures.is_empty() || check_failed;
    let report = CacheReport {
        schema: "sep-cn-cache-report/1",
        dry_run: !go,
        targets,
        total_bytes,
        budget_bytes,
        budget: budget_bytes,
        over_budget,
        over_budget_targets,
        warnings,
        never_deleted,
        deleted,
        failures: failures.clone(),
    };
    let exit = if failed { EXIT_VIOLATION } else { EXIT_OK };
    let mut envelope = Envelope::new("clean.cache", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if !failures.is_empty() {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_CACHE", "缓存清理部分或全部失败")]);
    } else if check_failed {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_CACHE_CHECK",
            "存在待清理或超预算缓存项（--check/--strict 未通过）",
        )]);
    }
    envelope
}

fn collect(root: &Path, tracked: &HashSet<String>) -> Vec<Target> {
    let known_dirs = tracked_dirs(tracked);
    let mut children: Vec<PathBuf> = match fs::read_dir(root) {
        Ok(entries) => entries.flatten().map(|e| e.path()).collect(),
        Err(_) => Vec::new(),
    };
    children.sort();
    let per_branch: Vec<Vec<Target>> = children
        .par_iter()
        .map(|path| {
            let mut out = Vec::new();
            let Ok(meta) = fs::symlink_metadata(path) else {
                return out;
            };
            if is_link_or_reparse(&meta) {
                return out;
            }
            if meta.is_dir() {
                handle_dir(root, path, tracked, &known_dirs, &mut out);
            } else if meta.is_file() {
                handle_file(root, path, tracked, &mut out);
            }
            out
        })
        .collect();
    let mut targets: Vec<Target> = per_branch.into_iter().flatten().collect();
    targets.sort_by(|a, b| a.path.cmp(&b.path));
    targets
}

pub fn run(root: &Path, _check: bool, strict: bool, go: bool) -> Envelope {
    let tracked = match tracked_set(root) {
        Ok(t) => t,
        Err(err) => {
            return Envelope::new("clean", 3).with_errors(vec![Diagnostic::error("E_GIT", err)]);
        }
    };
    let targets = collect(root, &tracked);
    let mut issues = if strict {
        protected_issues(root, &targets)
    } else {
        Vec::new()
    };
    let mut deleted = Vec::new();
    let mut failures = Vec::new();
    if go {
        for target in &targets {
            // 保护路径一律拒删（组件级保护，不仅字符串前缀）：非 strict 也静默保护跳过。
            if is_protected_rel(&target.path) || under(&target.path, &PROTECTED_PATHS) {
                continue;
            }
            match delete(root, target) {
                Ok(()) => deleted.push(target.path.clone()),
                Err(err) => failures.push(err),
            }
        }
    }
    if !failures.is_empty() {
        issues.extend(failures);
    }
    let ok = issues.is_empty();
    let report = Report {
        targets,
        deleted,
        issues: issues.clone(),
        ok,
    };
    let exit = if ok { EXIT_OK } else { EXIT_VIOLATION };
    let mut envelope = Envelope::new("clean", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if !ok {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_CLEAN", format!("{} 项问题", issues.len()))]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_paths_are_recognised() {
        assert!(
            !is_junk_dir("target", "target"),
            "target 只归 --cache --include-target 管"
        );
        assert!(!is_junk_dir("sep-core/target", "target"));
        assert!(is_junk_dir("tools/__pycache__", "__pycache__"));
        assert!(is_junk_dir(".pytest_cache", ".pytest_cache"));
        assert!(is_junk_dir(".mypy_cache", ".mypy_cache"));
        assert!(is_junk_dir(".ruff_cache", ".ruff_cache"));
        assert!(is_junk_dir(".screenshots", ".screenshots"));
        assert!(!is_junk_dir("src/cache", "cache"));
        assert!(is_junk_file("state/a.tmp", "a.tmp"));
        assert!(is_junk_file("tools/x.pyc", "x.pyc"));
        assert!(!is_junk_file("state/keep.txt", "keep.txt"));
    }

    #[test]
    fn protected_prefixes_are_not_deleted() {
        assert!(under("zh/a.md", &PROTECTED_PATHS));
        assert!(under("baseline/entries.json", &PROTECTED_PATHS));
        assert!(!under("specs/x.md", &PROTECTED_PATHS));
        assert!(is_protected_rel("zh/a.md"));
        assert!(is_protected_rel("baseline/a/.tmp"));
        assert!(is_protected_rel("x/.secrets/k"));
        assert!(is_protected_rel("x/.env"));
        assert!(is_protected_rel("../outside/a.tmp"));
        assert!(!is_protected_rel("baseline2/a.tmp"));
        assert!(!is_protected_rel("state/a.tmp"));
    }

    fn clean_fixture(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-clean-test-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for dir in ["en", "html", "baseline", "state", "tools/__pycache__", "target", "zh"] {
            fs::create_dir_all(root.join(dir)).expect("建 fixture 目录失败");
        }
        for rel in [
            "en/index.html",
            "html/x.md",
            "baseline/pin.json",
            "zh/SUMMARY.md",
            "keep.txt",
            "state/a.tmp",
            "tools/__pycache__/x.pyc",
            "target/out.o",
        ] {
            fs::write(root.join(rel), "").expect("写 fixture 文件失败");
        }
        root
    }

    fn fixture_tracked() -> HashSet<String> {
        [
            "en/index.html",
            "html/x.md",
            "baseline/pin.json",
            "zh/SUMMARY.md",
            "keep.txt",
        ]
        .iter()
        .map(|s| (*s).to_string())
        .collect()
    }

    #[test]
    fn collect_skips_mimosa_tool_cache() {
        let root = clean_fixture("mimosa");
        fs::create_dir_all(root.join(".mimosa")).expect("建 .mimosa 目录失败");
        fs::write(root.join(".mimosa/cache.log"), "").expect("写 .mimosa 文件失败");
        fs::create_dir_all(root.join("specs/demo/.mimosa")).expect("建嵌套 .mimosa 目录失败");
        fs::write(root.join("specs/demo/.mimosa/junk.tmp"), "").expect("写嵌套 .mimosa 文件失败");
        let targets = collect(&root, &fixture_tracked());
        assert!(
            !targets.iter().any(|t| t.path.contains(".mimosa")),
            "工具缓存不得进入垃圾扫描：{targets:?}"
        );
        assert!(targets.iter().any(|t| t.path == "state/a.tmp"));
        fs::remove_dir_all(&root).expect("清理 fixture 失败");
    }

    fn git_init(root: &Path) {
        let status = Command::new("git")
            .args(["init", "-q"])
            .current_dir(root)
            .status()
            .expect("git init 执行失败");
        assert!(status.success(), "git init 失败");
    }

    #[test]
    fn go_never_deletes_protected_targets() {
        let root = clean_fixture("protected-go");
        git_init(&root);
        fs::write(root.join("zh/scratch.bak"), "x").expect("写保护路径垃圾失败");
        let env = run(&root, true, true, true);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.errors);
        assert!(root.join("zh/scratch.bak").exists(), "保护路径不得删除");
        let issues = env.data["issues"].as_array().expect("issues");
        assert!(
            issues.iter().any(|v| v.as_str() == Some("越界目标：zh/scratch.bak")),
            "{issues:?}"
        );
        let env = run(&root, false, false, true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert!(root.join("zh/scratch.bak").exists(), "非 strict 也不得删除保护路径");
        fs::remove_dir_all(&root).expect("清理 fixture 失败");
    }

    #[test]
    fn collect_prunes_junk_dirs_and_keeps_tracked() {
        let root = clean_fixture("collect");
        let targets = collect(&root, &fixture_tracked());
        let rels: HashSet<&str> = targets.iter().map(|t| t.path.as_str()).collect();
        assert!(rels.contains("state/a.tmp"));
        assert!(rels.contains("tools/__pycache__"));
        assert!(!rels.contains("target"), "非 cache collect 不得收录 target");
        assert!(!rels.contains("keep.txt"));
        assert!(!rels.contains("en/index.html"));
        let kinds: std::collections::HashMap<&str, &str> = targets.iter().map(|t| (t.path.as_str(), t.kind)).collect();
        assert_eq!(kinds["state/a.tmp"], "file");
        fs::remove_dir_all(&root).expect("清理 fixture 失败");
    }

    #[test]
    fn delete_removes_only_targets() {
        let root = clean_fixture("delete");
        let targets = collect(&root, &fixture_tracked());
        let mut failures = Vec::new();
        for target in &targets {
            if is_protected_rel(&target.path) {
                continue;
            }
            if let Err(err) = delete(&root, target) {
                failures.push(err);
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
        assert!(
            root.join("target/out.o").exists(),
            "无 --include-target 不得删 target 内容"
        );
        assert!(!root.join("state/a.tmp").exists());
        assert!(!root.join("tools/__pycache__").exists());
        assert!(root.join("keep.txt").exists());
        assert!(root.join("en/index.html").exists());
        fs::remove_dir_all(&root).expect("清理 fixture 失败");
    }

    #[test]
    fn non_cache_go_never_deletes_target() {
        let root = clean_fixture("non-cache-target");
        git_init(&root);
        let env = run(&root, false, false, true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert!(root.join("target/out.o").exists());
        assert!(!root.join("state/a.tmp").exists());
        fs::remove_dir_all(&root).expect("清理 fixture 失败");
    }

    #[cfg(windows)]
    #[test]
    fn non_cache_junction_escape_never_deletes_outside_files() {
        let root = clean_fixture("junc-escape");
        let victim = std::env::temp_dir().join(format!("sep-junc-victim-{}", std::process::id()));
        let _ = fs::remove_dir_all(&victim);
        fs::create_dir_all(&victim).unwrap();
        fs::write(victim.join("outside.tmp"), b"REAL").unwrap();
        fs::create_dir_all(victim.join("baseline")).unwrap();
        fs::write(victim.join("baseline/entries.json.tmp"), b"KEEP").unwrap();
        let link = root.join("junc-link");
        let status = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                &format!(
                    "New-Item -ItemType Junction -Path '{}' -Target '{}' | Out-Null",
                    link.display(),
                    victim.display()
                ),
            ])
            .status()
            .expect("powershell junction");
        if !status.success() {
            fs::remove_dir_all(&root).ok();
            fs::remove_dir_all(&victim).ok();
            eprintln!("无法创建 junction，跳过此平台子断言");
            return;
        }
        git_init(&root);
        let targets = collect(&root, &tracked_set(&root).unwrap_or_default());
        assert!(
            !targets.iter().any(|t| t.path.contains("outside")),
            "不得穿透 junction 收集外部文件"
        );
        let env = run(&root, false, false, true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert!(victim.join("outside.tmp").exists(), "外部 .tmp 不得被删");
        assert!(
            victim.join("baseline/entries.json.tmp").exists(),
            "外部 baseline 不得被删"
        );
        fs::remove_dir(&link).expect("移除 junction 本身");
        fs::remove_dir_all(&root).ok();
        fs::remove_dir_all(&victim).ok();
    }

    #[test]
    fn protected_issues_detect_missing_summary() {
        let root = clean_fixture("protected");
        assert!(protected_issues(&root, &[]).is_empty());
        fs::remove_file(root.join("zh/SUMMARY.md")).expect("删 SUMMARY 失败");
        assert_eq!(protected_issues(&root, &[]), vec!["保护件缺失：zh/SUMMARY.md"]);
        fs::remove_dir_all(&root).expect("清理 fixture 失败");
    }

    fn backdate(path: &Path, days: u64) {
        let f = fs::OpenOptions::new().write(true).open(path).expect("backdate open");
        let t = SystemTime::now() - std::time::Duration::from_secs(days * 86_400);
        f.set_modified(t).expect("set mtime");
    }

    fn cache_fixture(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-cache-test-{}-{tag}-{nanos}", std::process::id()));
        fs::create_dir_all(root.join("tools/__pycache__")).expect("fixture pycache");
        fs::write(root.join("tools/__pycache__/a.pyc"), b"abc").expect("fixture pyc");
        fs::create_dir_all(root.join(".mimosa")).expect("fixture mimosa");
        fs::write(root.join(".mimosa/cache.bin"), b"12345").expect("fixture cache");
        backdate(&root.join("tools/__pycache__/a.pyc"), 40);
        backdate(&root.join(".mimosa/cache.bin"), 40);
        root
    }

    #[test]
    fn cache_dry_run_reports_without_deleting() {
        let root = cache_fixture("dry");
        let env = run_cache(&root, false, false, false, false, false, false);
        assert_eq!(env.exit_code, EXIT_OK);
        let targets = env.data["targets"].as_array().expect("targets");
        assert_eq!(targets.len(), 2);
        let pyc = targets
            .iter()
            .find(|t| t["path"] == "tools/__pycache__")
            .expect("pycache target");
        assert_eq!(pyc["files"], 1);
        assert_eq!(pyc["bytes"], 3);
        assert_eq!(pyc["eligible"], true);
        assert_eq!(pyc["budget"], pyc["budget_bytes"]);
        assert_eq!(pyc["retention"], pyc["retention_days"]);
        assert_eq!(env.data["budget"], env.data["budget_bytes"]);
        let mimosa = targets.iter().find(|t| t["path"] == ".mimosa").expect("mimosa target");
        assert_eq!(mimosa["eligible"], false);
        assert_eq!(mimosa["reason"], "flag-required");
        assert!(root.join("tools/__pycache__/a.pyc").exists());
        assert!(root.join(".mimosa/cache.bin").exists());
        assert_eq!(env.data["dry_run"], true);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_go_deletes_only_eligible_targets() {
        let root = cache_fixture("go");
        let env = run_cache(&root, true, false, false, false, false, false);
        assert_eq!(env.exit_code, EXIT_OK);
        assert!(!root.join("tools/__pycache__").exists());
        assert!(root.join(".mimosa/cache.bin").exists());
        let deleted = env.data["deleted"].as_array().expect("deleted");
        assert_eq!(deleted.len(), 1);
        assert_eq!(deleted[0], "tools/__pycache__");
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_go_with_flags_deletes_opt_in_targets() {
        let root = cache_fixture("flags");
        let env = run_cache(&root, true, true, true, false, false, false);
        assert_eq!(env.exit_code, EXIT_OK);
        assert!(!root.join("tools/__pycache__").exists());
        assert!(!root.join(".mimosa").exists());
        let deleted = env.data["deleted"].as_array().expect("deleted");
        assert_eq!(deleted.len(), 2);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_target_preserves_release_binary_and_respects_debug_retention() {
        // 过期 debug + 新鲜 release 二进制：--include-target --go 清 debug 留 release/sep.exe。
        let root = cache_fixture("target-release-keep");
        fs::create_dir_all(root.join("sep-core/target/debug")).unwrap();
        fs::create_dir_all(root.join("sep-core/target/release")).unwrap();
        fs::write(root.join("sep-core/target/debug/out.o"), b"obj").unwrap();
        fs::write(root.join("sep-core/target/release/sep.exe"), b"BIN").unwrap();
        backdate(&root.join("sep-core/target/debug/out.o"), 40);
        let no_flag = run_cache(&root, true, false, false, false, false, false);
        assert_eq!(no_flag.exit_code, EXIT_OK);
        assert!(
            root.join("sep-core/target/debug/out.o").exists(),
            "无 --include-target 绝不删 target"
        );
        let go = run_cache(&root, true, true, false, false, false, false);
        assert_eq!(go.exit_code, EXIT_OK, "{:?}", go.errors);
        assert!(
            root.join("sep-core/target/release/sep.exe").exists(),
            "release 二进制必须保留"
        );
        assert!(!root.join("sep-core/target/debug").exists(), "过期 debug 应清理");
        assert!(
            go.data["deleted"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v.as_str() == Some("sep-core/target/debug"))
        );

        // 新鲜 debug（<7 天）不受目标目录其它旧文件影响：按保留期保护。
        let fresh = cache_fixture("target-fresh-debug");
        fs::create_dir_all(fresh.join("target/debug")).unwrap();
        fs::write(fresh.join("target/debug/new.o"), b"fresh").unwrap();
        let dry = run_cache(&fresh, false, true, false, false, false, false);
        assert_eq!(dry.exit_code, EXIT_OK);
        let t = dry.data["targets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["path"] == "target")
            .unwrap();
        assert_eq!(t["eligible"], false);
        assert_eq!(t["reason"], "retention");
        let go2 = run_cache(&fresh, true, true, false, false, false, false);
        assert!(fresh.join("target/debug/new.o").exists(), "新鲜 debug 受保留期保护");
        assert_eq!(go2.exit_code, EXIT_OK);
        fs::remove_dir_all(root).expect("cleanup");
        fs::remove_dir_all(fresh).expect("cleanup");
    }

    #[test]
    fn cache_site_targets_require_include_site() {
        let root = cache_fixture("site");
        for rel in [
            ".vitepress/cache/state.bin",
            ".vitepress/dist/index.html",
            ".vitepress/dist-part/part.html",
            "public/mathjax/tex-svg.js",
        ] {
            let p = root.join(rel);
            fs::create_dir_all(p.parent().expect("parent")).expect("建站点夹具目录失败");
            fs::write(&p, b"site").expect("写站点夹具文件失败");
            backdate(&p, 40);
        }
        let dry = run_cache(&root, false, false, false, false, false, false);
        let targets = dry.data["targets"].as_array().expect("targets");
        let find = |path: &str| {
            targets
                .iter()
                .find(|t| t["path"] == path)
                .unwrap_or_else(|| panic!("缺站点目标 {path}：{targets:?}"))
        };
        assert_eq!(find(".vitepress/cache")["eligible"], true, "站点缓存默认按保留期可清");
        for path in [".vitepress/dist", ".vitepress/dist-part", "public/mathjax"] {
            let t = find(path);
            assert_eq!(t["kind"], "site-build", "{path}");
            assert_eq!(t["eligible"], false, "{path}");
            assert_eq!(t["reason"], "flag-required", "{path}");
        }
        let dry_with_flag = run_cache(&root, false, false, false, false, false, true);
        let flagged = dry_with_flag.data["targets"].as_array().expect("targets");
        for path in [".vitepress/dist", ".vitepress/dist-part", "public/mathjax"] {
            let t = flagged
                .iter()
                .find(|t| t["path"] == path)
                .unwrap_or_else(|| panic!("缺站点目标 {path}"));
            assert_eq!(t["eligible"], true, "--include-site 应放开 {path}");
        }
        let go = run_cache(&root, true, false, false, false, false, true);
        assert_eq!(go.exit_code, EXIT_OK, "{:?}", go.errors);
        assert!(!root.join(".vitepress/cache").exists());
        assert!(!root.join(".vitepress/dist").exists());
        assert!(!root.join(".vitepress/dist-part").exists());
        assert!(!root.join("public/mathjax").exists());
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_nested_mimosa_requires_include_mimosa() {
        let root = cache_fixture("nested-mimosa");
        fs::create_dir_all(root.join("specs/demo/.mimosa")).expect("nested mimosa");
        fs::write(root.join("specs/demo/.mimosa/cache.bin"), b"junk").expect("nested cache");
        backdate(&root.join("specs/demo/.mimosa/cache.bin"), 40);
        let dry = run_cache(&root, false, false, false, false, false, false);
        let targets = dry.data["targets"].as_array().expect("targets");
        let nested = targets
            .iter()
            .find(|t| t["path"] == "specs/demo/.mimosa")
            .unwrap_or_else(|| panic!("缺嵌套 mimosa 目标：{targets:?}"));
        assert_eq!(nested["kind"], "tool-cache");
        assert_eq!(nested["eligible"], false);
        assert_eq!(nested["reason"], "flag-required");
        let dry_with_flag = run_cache(&root, false, false, true, false, false, false);
        let flagged = dry_with_flag.data["targets"].as_array().expect("targets");
        let nested = flagged
            .iter()
            .find(|t| t["path"] == "specs/demo/.mimosa")
            .expect("嵌套 mimosa 目标");
        assert_eq!(nested["eligible"], true, "--include-mimosa 应放开嵌套目录");
        let go = run_cache(&root, true, false, true, false, false, false);
        assert_eq!(go.exit_code, EXIT_OK, "{:?}", go.errors);
        assert!(!root.join("specs/demo/.mimosa").exists());
        assert!(!root.join(".mimosa").exists());
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_retention_blocks_fresh_targets() {
        let root = cache_fixture("retention");
        backdate(&root.join("tools/__pycache__/a.pyc"), 0);
        let env = run_cache(&root, false, false, false, false, false, false);
        let targets = env.data["targets"].as_array().expect("targets");
        let pyc = targets
            .iter()
            .find(|t| t["path"] == "tools/__pycache__")
            .expect("pycache target");
        assert_eq!(pyc["reason"], "retention");
        assert_eq!(pyc["eligible"], false);
        assert!(pyc["age_days"].as_u64().expect("age") < 7);
        assert_eq!(pyc["retention_days"], 7);
        let gone = run_cache(&root, true, false, false, false, false, false);
        assert!(root.join("tools/__pycache__").exists());
        assert!(gone.data["deleted"].as_array().expect("deleted").is_empty());
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_go_is_idempotent() {
        let root = cache_fixture("idem");
        run_cache(&root, true, false, false, false, false, false);
        let again = run_cache(&root, true, false, false, false, false, false);
        assert_eq!(again.exit_code, EXIT_OK);
        assert!(again.data["deleted"].as_array().expect("deleted").is_empty());
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_check_strict_and_over_budget_warnings() {
        let root = cache_fixture("check-strict");
        // 纯干跑 exit 0 且不删；--cache --check --strict 应报非零。
        let plain = run_cache(&root, false, false, false, false, false, false);
        assert_eq!(plain.exit_code, EXIT_OK);
        let checked = run_cache_checked(&root, false, false, false, false, false, false, true, true);
        assert_eq!(checked.exit_code, EXIT_VIOLATION, "{checked:?}");
        assert!(!checked.ok);
        assert!(root.join("tools/__pycache__").exists());

        // 稀疏 2 GiB 文件触发 node-cache（预算 1 GiB）超预算告警（不占磁盘实际块）。
        fs::create_dir_all(root.join("node_modules/.cache")).unwrap();
        let big = fs::File::create(root.join("node_modules/.cache/big.bin")).unwrap();
        big.set_len(2 * 1024 * 1024 * 1024).unwrap();
        backdate(&root.join("node_modules/.cache/big.bin"), 40);
        let over = run_cache(&root, false, false, false, false, false, false);
        assert_eq!(over.exit_code, EXIT_OK, "超预算默认只告警不判失败");
        assert_eq!(over.data["over_budget"], true);
        assert!(
            !over.data["warnings"].as_array().unwrap().is_empty(),
            "超预算 warnings 非空"
        );
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[cfg(windows)]
    #[test]
    fn cache_partial_failure_records_both_deleted_and_failures() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = cache_fixture("partial-fail");
        fs::create_dir_all(root.join("state")).unwrap();
        fs::write(root.join("state/01-ok.log"), b"ok").unwrap();
        fs::write(root.join("state/02-locked.log"), b"lock").unwrap();
        backdate(&root.join("state/01-ok.log"), 40);
        backdate(&root.join("state/02-locked.log"), 40);
        // Windows share_mode(0)：禁止其它句柄打开/删除该文件，从而制造确定性的 PermissionDenied。
        let _lock = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .share_mode(0)
            .open(root.join("state/02-locked.log"))
            .unwrap();
        let env = run_cache(&root, true, false, false, true, false, false);
        assert_ne!(env.exit_code, EXIT_OK, "有删除失败必须非零退出");
        assert!(!env.ok);
        assert!(
            !root.join("state/01-ok.log").exists(),
            "前项成功删除的文件不得因后项失败被漏报/回滚"
        );
        assert!(root.join("state/02-locked.log").exists(), "被锁文件应仍在");
        let deleted = env.data["deleted"].as_array().unwrap();
        assert!(
            deleted
                .iter()
                .any(|v| v.as_str().is_some_and(|s| s.contains("state（1 个过期文件）"))),
            "deleted 须含实际删除 1 项：{deleted:?}"
        );
        assert!(
            !env.data["failures"].as_array().unwrap().is_empty(),
            "failures 须含锁定文件错误"
        );
        drop(_lock);
        let again = run_cache(&root, true, false, false, true, false, false);
        assert_eq!(again.exit_code, EXIT_OK, "解锁后幂等重试应全成功：{:?}", again.errors);
        assert!(!root.join("state/02-locked.log").exists());
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn cache_state_script_prune_expired_files_only() {
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-cache-perfile-{}-{nanos}", std::process::id()));
        fs::create_dir_all(root.join("state/sub")).expect("state");
        fs::create_dir_all(root.join("script/old")).expect("script old");
        fs::create_dir_all(root.join("script/new")).expect("script new");
        fs::write(root.join("state/old.log"), b"old").expect("old log");
        fs::write(root.join("state/sub/old2.json"), b"old2").expect("old json");
        fs::write(root.join("state/fresh.json"), b"fresh").expect("fresh");
        backdate(&root.join("state/old.log"), 40);
        backdate(&root.join("state/sub/old2.json"), 40);
        fs::write(root.join("script/old/draft.md"), b"draft").expect("draft");
        fs::write(root.join("script/new/keep.md"), b"keep").expect("keep");
        backdate(&root.join("script/old/draft.md"), 10);

        let dry = run_cache(&root, false, false, false, true, true, false);
        let targets = dry.data["targets"].as_array().expect("targets");
        let state = targets.iter().find(|t| t["path"] == "state").expect("state target");
        assert_eq!(state["eligible"], true);
        assert_eq!(state["eligible_files"], 2);
        assert_eq!(state["eligible_bytes"], 7);
        let script = targets.iter().find(|t| t["path"] == "script").expect("script target");
        assert_eq!(script["eligible"], true);
        assert_eq!(script["eligible_files"], 1);

        let go = run_cache(&root, true, false, false, true, true, false);
        assert_eq!(go.exit_code, EXIT_OK);
        assert!(!root.join("state/old.log").exists());
        assert!(!root.join("state/sub/old2.json").exists());
        assert!(root.join("state/fresh.json").exists(), "新文件不得删除");
        assert!(!root.join("script/old/draft.md").exists());
        assert!(root.join("script/new/keep.md").exists(), "新文件不得删除");
        assert!(!root.join("state/sub").exists());
        assert!(!root.join("script/old").exists());
        assert!(root.join("state").exists());
        assert!(root.join("script").exists());
        let gone = go.data["deleted"].as_array().expect("deleted");
        assert!(
            gone.iter()
                .any(|v| v.as_str().is_some_and(|s| s.starts_with("state（2 个过期文件）")))
        );
        fs::remove_dir_all(root).expect("cleanup");
    }
}
