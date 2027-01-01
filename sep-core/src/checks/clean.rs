use crate::atomic_file::is_link_or_reparse;
use crate::clean_policy::{self, policy};
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

// 缓存／产物／垃圾清理（`sep clean`）。
// 策略（分类、预算、保留期、保护名单、垃圾后缀）的单一机器事实源是
// `rules/clean-policy.json`（ADR-0147），编译期经 `crate::clean_policy` 嵌入；
// 本文件不再保留第二份常量表。

fn protected_root_dirs() -> Vec<&'static str> {
    policy().protected_root_dirs.iter().map(String::as_str).collect()
}

fn protected_paths() -> Vec<&'static str> {
    policy().protected_paths.iter().map(String::as_str).collect()
}

fn never_delete() -> Vec<&'static str> {
    policy().never_delete.iter().map(String::as_str).collect()
}

fn skip_dirs() -> Vec<&'static str> {
    policy().skip_dirs.iter().map(String::as_str).collect()
}

#[derive(Debug, Clone)]
struct Candidate {
    rel: String,
    kind: &'static str,
    eligible: bool,
    budget: u64,
    retention: u32,
    mode: &'static str,
}

fn candidate_from_class(class: &'static clean_policy::ClassPolicy, rel: &str, eligible: bool) -> Candidate {
    Candidate {
        rel: rel.to_string(),
        kind: class.kind.as_str(),
        eligible,
        budget: class.budget_bytes(),
        retention: class.retention_days,
        mode: class.mode.as_str(),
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
    if policy().protected_root_dirs.iter().any(|d| d == first) {
        return true;
    }
    parts.iter().any(|p| matches!(p.as_str(), ".git" | ".secrets" | ".env"))
}

fn has_tracked_under(rel: &str, tracked: &HashSet<String>) -> bool {
    tracked.iter().any(|t| t == rel || t.starts_with(&format!("{rel}/")))
}

fn is_junk_dir(_rel: &str, name: &str) -> bool {
    policy().junk.dirs.iter().any(|d| d == name)
}

fn is_junk_file(_rel: &str, name: &str) -> bool {
    policy().junk.files.iter().any(|f| f == name)
        || policy()
            .junk
            .suffixes
            .iter()
            .any(|suffix| name.ends_with(suffix.as_str()))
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

fn handle_dir(
    root: &Path,
    path: &Path,
    tracked: &HashSet<String>,
    dirs: &HashSet<String>,
    out: &mut Vec<Target>,
    scan_errors: &mut Vec<String>,
) {
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let rel = posix(path.strip_prefix(root).unwrap_or(path));
    if skip_dirs().contains(&name.as_str()) || never_delete().contains(&name.as_str()) {
        return;
    }
    if is_junk_dir(&rel, &name) {
        if !dirs.contains(&rel) && !has_tracked_under(&rel, tracked) {
            out.push(Target { path: rel, kind: "dir" });
        }
        return;
    }
    scan_children(root, path, tracked, dirs, out, scan_errors);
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

/// 089 SEP-051／R6.3：目录与元数据 IO 错误显式进 `scan_errors`，不再 `let Ok(...) else`／`flatten()` 静默跳过。
fn scan_children(
    root: &Path,
    dir: &Path,
    tracked: &HashSet<String>,
    dirs: &HashSet<String>,
    out: &mut Vec<Target>,
    scan_errors: &mut Vec<String>,
) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            scan_errors.push(format!("读取目录失败 {}：{e}", dir.display()));
            return;
        }
    };
    let mut subdirs: Vec<PathBuf> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                scan_errors.push(format!("读取目录项失败 {}：{e}", dir.display()));
                continue;
            }
        };
        let path = entry.path();
        // 必须先以 symlink_metadata 判链接/reparse，绝不用会跟随链接的 path.is_dir()。
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) => {
                scan_errors.push(format!("读取元数据失败 {}：{e}", path.display()));
                continue;
            }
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
        handle_dir(root, &path, tracked, dirs, out, scan_errors);
    }
    for path in files {
        handle_file(root, &path, tracked, out);
    }
}

fn protected_issues(root: &Path, targets: &[Target]) -> Vec<String> {
    let mut issues = Vec::new();
    for p in protected_paths() {
        if !root.join(p).exists() {
            issues.push(format!("保护件缺失：{p}"));
        }
    }
    for target in targets {
        if under(&target.path, &protected_paths()) {
            issues.push(format!("越界目标：{}", target.path));
        }
    }
    issues
}

/// 删除前四重防线：保护路径拒删、目标非链接/reparse、父目录 canonical 在根内、真实路径不落入受保护目录。
fn delete(root: &Path, target: &Target) -> Result<(), String> {
    let rel = target.path.as_str();
    if is_protected_rel(rel) || under(rel, &never_delete()) {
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
        for pd in protected_root_dirs().into_iter().chain(never_delete()) {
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
struct OutsideReport {
    name: String,
    path: String,
    exists: bool,
    bytes: u64,
    budget_bytes: u64,
    over_budget: bool,
    note: String,
}

#[derive(Debug, Serialize)]
struct CacheReport {
    schema: &'static str,
    dry_run: bool,
    targets: Vec<CacheTarget>,
    /// 仓外缓存（如 Cargo registry）：只报告大小与超预算状态，永不删除（ADR-0111）。
    outside: Vec<OutsideReport>,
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

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

/// 测量仓外缓存（如 `~/.cargo/registry`）大小；只报告，永不删除。
fn scan_outside(home: Option<&Path>) -> Vec<OutsideReport> {
    policy()
        .outside
        .iter()
        .map(|o| {
            let path = home.map(|h| h.join(&o.home_subpath));
            let (exists, bytes) = match path.as_ref() {
                Some(p) if p.exists() => {
                    let (_, bytes, _, _) = dir_usage(p);
                    (true, bytes)
                }
                _ => (false, 0),
            };
            let budget_bytes = o.budget_mib.saturating_mul(1024 * 1024);
            OutsideReport {
                name: o.name.clone(),
                path: format!("~/{}", o.home_subpath),
                exists,
                bytes,
                budget_bytes,
                over_budget: exists && bytes > budget_bytes,
                note: o.note.clone(),
            }
        })
        .collect()
}

fn age_days(newest: Option<SystemTime>) -> u32 {
    let Some(t) = newest else { return 0 };
    match SystemTime::now().duration_since(t) {
        Ok(d) => (d.as_secs() / 86_400).min(u32::MAX as u64) as u32,
        Err(_) => 0,
    }
}

/// 扫描过期文件，同时返回 IO 错误明细（089 SEP-051：read_dir／目录项／symlink_metadata／modified 失败不再静默）。
fn expired_files(root: &Path, path: &Path, retention: u32, tracked: &HashSet<String>) -> (Vec<PathBuf>, Vec<String>) {
    let cut_secs = retention as u64 * 86_400;
    let now = SystemTime::now();
    let mut out = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(e) => {
                errors.push(format!("扫描过期目录失败 {}：{e}", dir.display()));
                continue;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    errors.push(format!("读取过期目录项失败 {}：{e}", dir.display()));
                    continue;
                }
            };
            let p = entry.path();
            let meta = match fs::symlink_metadata(&p) {
                Ok(m) => m,
                Err(e) => {
                    errors.push(format!("读取过期候选元数据失败 {}：{e}", p.display()));
                    continue;
                }
            };
            if is_link_or_reparse(&meta) {
                continue;
            }
            if meta.is_dir() {
                stack.push(p);
            } else if meta.is_file() {
                let modified = match meta.modified() {
                    Ok(t) => t,
                    Err(e) => {
                        errors.push(format!("读取修改时间失败 {}：{e}", p.display()));
                        continue;
                    }
                };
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
    (out, errors)
}

/// 回收空目录：仅豁免 `DirectoryNotEmpty`（并发新写入的文件须保留）；其余 IO 错误一律写入 `failures`（SEP-051）。
fn remove_empty_dir(dir: &Path, failures: &mut Vec<String>) {
    match fs::remove_dir(dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::DirectoryNotEmpty => {}
        Err(e) => failures.push(format!("回收空目录失败 {}：{e}", dir.display())),
    }
}

/// 删除过期文件并回收空目录：逐项容错，返回（实际成功删除数，失败明细，成功相对路径）。
fn prune_expired(
    root: &Path,
    rel: &str,
    retention: u32,
    tracked: &HashSet<String>,
) -> (usize, Vec<String>, Vec<String>) {
    let base = root.join(rel);
    let (files, exp_errors) = expired_files(root, &base, retention, tracked);
    let mut removed_paths = Vec::new();
    let mut failures = exp_errors;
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
        remove_empty_dir(&dir, &mut failures);
    }
    let count = removed_paths.len();
    (count, failures, removed_paths)
}

/// 枚举根层白名单之外的嵌套 `.mimosa` 工具缓存目录（不跟随链接与 junction）。
/// 返回（目录相对路径，扫描 IO 错误明细）；IO 错误不再静默跳过（SEP-051）。
fn nested_mimosa_dirs(root: &Path) -> (Vec<String>, Vec<String>) {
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
    let mut errors: Vec<String> = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(e) => {
                errors.push(format!("扫描嵌套缓存目录失败 {}：{e}", dir.display()));
                continue;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    errors.push(format!("读取嵌套目录项失败 {}：{e}", dir.display()));
                    continue;
                }
            };
            let path = entry.path();
            let meta = match fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(e) => {
                    errors.push(format!("读取嵌套目录元数据失败 {}：{e}", path.display()));
                    continue;
                }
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
    (out, errors)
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
    force: bool,
) -> Envelope {
    let mut candidates: Vec<Candidate> = Vec::new();
    for class in &policy().classes {
        let eligible_by_flag = match class.flag.as_str() {
            "" => true,
            "include-target" => include_target,
            "include-mimosa" => include_mimosa,
            "include-state" => include_state,
            "include-script" => include_script,
            "include-site" => include_site,
            _ => false,
        };
        for path in &class.paths {
            candidates.push(candidate_from_class(class, path, eligible_by_flag));
        }
    }
    let site_build = clean_policy::require_class("site-build");
    let tool_cache = clean_policy::require_class("tool-cache");
    let mut pre_scan_errs: Vec<String> = Vec::new();
    match fs::read_dir(root.join(".vitepress")) {
        Ok(entries) => {
            for entry in entries {
                let entry = match entry {
                    Ok(e) => e,
                    Err(e) => {
                        pre_scan_errs.push(format!(".vitepress 目录项读取失败：{e}"));
                        continue;
                    }
                };
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.starts_with("dist-") {
                    continue;
                }
                match fs::symlink_metadata(entry.path()) {
                    Ok(m) if m.is_dir() && !is_link_or_reparse(&m) => {
                        candidates.push(candidate_from_class(
                            site_build,
                            &format!(".vitepress/{name}"),
                            include_site,
                        ));
                    }
                    Ok(_) => {}
                    Err(e) => {
                        pre_scan_errs.push(format!(".vitepress/{name} 元数据读取失败：{e}"));
                    }
                }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => pre_scan_errs.push(format!(".vitepress 目录读取失败：{e}")),
    }
    let (mimosa_dirs, mimosa_errs) = nested_mimosa_dirs(root);
    pre_scan_errs.extend(mimosa_errs);
    for rel in mimosa_dirs {
        candidates.push(candidate_from_class(tool_cache, &rel, include_mimosa));
    }
    candidates.sort_by(|a, b| a.rel.cmp(&b.rel));
    candidates.dedup_by(|a, b| a.rel == b.rel);

    // git 不可用即 fail-closed：tracked 保护不可失效（R6.2）。
    let tracked = match tracked_set(root) {
        Ok(t) => t,
        Err(err) => {
            return Envelope::new("clean.cache", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_GIT", err)]);
        }
    };
    let root_canon = match fs::canonicalize(root) {
        Ok(c) => c,
        Err(e) => {
            pre_scan_errs.push(format!("根目录 canonicalize 失败：{e}"));
            root.to_path_buf()
        }
    };
    let scanned: Vec<(Option<CacheTarget>, Vec<String>)> = candidates
        .par_iter()
        .map(|cand| {
            let rel = &cand.rel;
            let kind = cand.kind;
            let eligible_by_flag = cand.eligible;
            let budget = cand.budget;
            let retention = cand.retention;
            let path = root.join(rel);
            let mut local_errs: Vec<String> = Vec::new();
            let meta = match fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(e) => {
                    if e.kind() != std::io::ErrorKind::NotFound {
                        local_errs.push(format!("读取缓存目标元数据失败 {rel}：{e}"));
                    }
                    return (None, local_errs);
                }
            };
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
                return (excluded("symlink_or_reparse"), local_errs);
            }
            if !meta.is_dir() {
                return (None, local_errs);
            }
            let canon = match fs::canonicalize(&path) {
                Ok(c) => c,
                Err(e) => {
                    local_errs.push(format!("缓存目标 canonicalize 失败 {rel}：{e}"));
                    return (excluded("canonicalize-failed"), local_errs);
                }
            };
            if !canon.starts_with(&root_canon) {
                return (excluded("outside-root"), local_errs);
            }
            if under(rel.as_str(), &never_delete()) || is_protected_rel(rel) {
                return (excluded("protected"), local_errs);
            }

            let class_mode = cand.mode;
            let per_file = class_mode == "per-file";
            let is_rust_target = class_mode == "rust-target" && path.file_name().is_some_and(|n| n == "target");
            let (files, bytes, newest, mut scan_errors) = dir_usage(&path);
            let mut eligible_files = 0usize;
            let mut eligible_bytes = 0u64;
            let mut cleanup_subdirs: Vec<String> = Vec::new();

            if is_rust_target {
                // 清理 debug／incremental／llvm-cov-target；release 始终保留。
                for sub in ["debug", "incremental", "llvm-cov-target"] {
                    let sub_path = path.join(sub);
                    let sm = match fs::symlink_metadata(&sub_path) {
                        Ok(m) => m,
                        Err(e) => {
                            if e.kind() != std::io::ErrorKind::NotFound {
                                local_errs.push(format!("读取子目录元数据失败 {rel}/{sub}：{e}"));
                            }
                            continue;
                        }
                    };
                    if is_link_or_reparse(&sm) || !sm.is_dir() {
                        continue;
                    }
                    let (sf, sb, s_newest, sub_errs) = dir_usage(&sub_path);
                    scan_errors += sub_errs;
                    // --force 仅对 rust-build 的 debug／incremental 子目录生效：无视保留期立即清理，
                    // 仍绝不触碰 release／（R6.1：release 可执行二进制始终保留）。
                    if force || age_days(s_newest) >= retention {
                        cleanup_subdirs.push(sub.to_string());
                        eligible_files += sf;
                        eligible_bytes += sb;
                    }
                }
            } else if per_file {
                let (expired, exp_errs) = expired_files(root, &path, retention, &tracked);
                eligible_files = expired.len();
                for p in &expired {
                    match fs::symlink_metadata(p) {
                        Ok(m) => eligible_bytes += m.len(),
                        Err(e) => {
                            local_errs.push(format!("读取过期候选大小失败 {}：{e}", p.display()));
                        }
                    }
                }
                local_errs.extend(exp_errs);
            }

            let age = age_days(newest);
            let over_budget = bytes > budget;
            let tracked_hit = !per_file && !is_rust_target && has_tracked_under(rel.as_str(), &tracked);
            let (eligible, reason) = if tracked_hit {
                (false, "git-tracked")
            } else if !eligible_by_flag {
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

            let total_scan_errors = scan_errors + local_errs.len();
            (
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
                    scan_errors: total_scan_errors,
                }),
                local_errs,
            )
        })
        .collect();
    let mut targets: Vec<CacheTarget> = Vec::with_capacity(scanned.len());
    let mut scan_detail: Vec<String> = pre_scan_errs;
    for (item, errs) in scanned {
        if let Some(t) = item {
            targets.push(t);
        }
        scan_detail.extend(errs);
    }
    targets.sort_by(|a, b| a.path.cmp(&b.path));
    let total_bytes: u64 = targets.iter().map(|t| t.bytes).sum();
    let budget_bytes: u64 = targets.iter().map(|t| t.budget_bytes).sum();
    let over_budget_targets: Vec<String> = targets
        .iter()
        .filter(|t| t.over_budget)
        .map(|t| t.path.clone())
        .collect();
    let mut warnings: Vec<String> = Vec::new();
    let mut diag_warnings: Vec<Diagnostic> = Vec::new();
    for t in &targets {
        if t.over_budget {
            let msg = format!("超预算：{}（{} 字节 > 预算 {} 字节）", t.path, t.bytes, t.budget_bytes);
            diag_warnings.push(Diagnostic::warn("W_CACHE_OVER_BUDGET", msg.clone()));
            warnings.push(msg);
        }
        if t.scan_errors > 0 {
            let msg = format!("扫描存在 {} 处 IO 错误，{} 体积可能被低估", t.scan_errors, t.path);
            diag_warnings.push(Diagnostic::warn("W_CACHE_SCAN_ERRORS", msg.clone()));
            warnings.push(msg);
        }
    }
    if !scan_detail.is_empty() {
        scan_detail.sort();
        scan_detail.dedup();
        let total_details = scan_detail.len();
        let summary = format!("扫描 IO 错误明细共 {total_details} 条（逐条列前 20 条）：");
        diag_warnings.push(Diagnostic::warn("W_CACHE_SCAN_ERRORS", summary.clone()));
        warnings.push(summary);
        for msg in scan_detail.iter().take(20) {
            let full = format!("扫描 IO 错误：{msg}");
            diag_warnings.push(Diagnostic::warn("W_CACHE_SCAN_ERRORS", full.clone()));
            warnings.push(full);
        }
    }
    // 仓外缓存（只报告，不删除）：按策略表测量大小并给出超预算状态。
    // 单测进程跳过（`~/.cargo/registry` 体积大，夹具不需要）；scan_outside 另有单元测试。
    let outside: Vec<OutsideReport> = if cfg!(test) {
        Vec::new()
    } else {
        scan_outside(home_dir().as_deref())
    };
    for o in &outside {
        if o.over_budget {
            let msg = format!(
                "仓外缓存超预算：{}（{} 字节 > 预算 {} 字节；不自动删除）",
                o.name, o.bytes, o.budget_bytes
            );
            diag_warnings.push(Diagnostic::warn("W_CACHE_OUTSIDE_OVER_BUDGET", msg.clone()));
            warnings.push(msg);
        }
    }
    let never_deleted: Vec<String> = never_delete()
        .into_iter()
        .filter(|p| root.join(p).exists())
        .map(str::to_string)
        .collect();
    let mut deleted = Vec::new();
    let mut failures = Vec::new();
    if go {
        for target in &targets {
            if !target.eligible || under(&target.path, &never_delete()) || is_protected_rel(&target.path) {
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
            let per_file = clean_policy::class(target.kind).is_some_and(|c| c.mode == "per-file");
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
    // ADR-0147：超预算只告警，不改退出码；--check/--strict 仅因待清理项（eligible）失败。
    let check_failed = !go && ((check || strict) && pending_eligible);
    let failed = !failures.is_empty() || check_failed;
    let report = CacheReport {
        schema: "sep-cn-cache-report/1",
        dry_run: !go,
        targets,
        outside,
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
    let mut envelope = Envelope::new("clean.cache", exit)
        .with_data(serde_json::to_value(&report).unwrap_or(json!({})))
        .with_warnings(diag_warnings);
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

/// 非缓存清理收集：返回（目标清单，扫描 IO 错误明细）。IO 错误不静默返回空集（SEP-051／R6.3）。
fn collect(root: &Path, tracked: &HashSet<String>) -> (Vec<Target>, Vec<String>) {
    let known_dirs = tracked_dirs(tracked);
    let mut root_errs: Vec<String> = Vec::new();
    let mut children: Vec<PathBuf> = match fs::read_dir(root) {
        Ok(entries) => {
            let mut v = Vec::new();
            for e in entries {
                match e {
                    Ok(entry) => v.push(entry.path()),
                    Err(err) => root_errs.push(format!("读取根目录项失败 {}：{err}", root.display())),
                }
            }
            v
        }
        Err(err) => {
            root_errs.push(format!("读取清理根目录失败 {}：{err}", root.display()));
            Vec::new()
        }
    };
    children.sort();
    let per_branch: Vec<(Vec<Target>, Vec<String>)> = children
        .par_iter()
        .map(|path| {
            let mut out = Vec::new();
            let mut errs = Vec::new();
            let meta = match fs::symlink_metadata(path) {
                Ok(m) => m,
                Err(err) => {
                    errs.push(format!("读取顶层项元数据失败 {}：{err}", path.display()));
                    return (out, errs);
                }
            };
            if is_link_or_reparse(&meta) {
                return (out, errs);
            }
            if meta.is_dir() {
                handle_dir(root, path, tracked, &known_dirs, &mut out, &mut errs);
            } else if meta.is_file() {
                handle_file(root, path, tracked, &mut out);
            }
            (out, errs)
        })
        .collect();
    let mut targets: Vec<Target> = Vec::new();
    let mut scan_errors = root_errs;
    for (t, errs) in per_branch {
        targets.extend(t);
        scan_errors.extend(errs);
    }
    targets.sort_by(|a, b| a.path.cmp(&b.path));
    (targets, scan_errors)
}

pub fn run(root: &Path, _check: bool, strict: bool, go: bool) -> Envelope {
    let tracked = match tracked_set(root) {
        Ok(t) => t,
        Err(err) => {
            return Envelope::new("clean", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_GIT", err)]);
        }
    };
    let (targets, scan_errors) = collect(root, &tracked);
    let has_io_error = !scan_errors.is_empty();
    let mut issues: Vec<String> = scan_errors;
    if strict {
        issues.extend(protected_issues(root, &targets));
    }
    let mut deleted = Vec::new();
    let mut failures = Vec::new();
    if go {
        for target in &targets {
            // 保护路径一律拒删（组件级保护，不仅字符串前缀）：非 strict 也静默保护跳过。
            if is_protected_rel(&target.path) || under(&target.path, &protected_paths()) {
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
    let exit = if has_io_error {
        crate::EXIT_DATA_ERROR
    } else if ok {
        EXIT_OK
    } else {
        EXIT_VIOLATION
    };
    let mut envelope = Envelope::new("clean", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if !ok {
        let code = if has_io_error { "E_READ" } else { "E_CLEAN" };
        envelope = envelope.with_errors(vec![Diagnostic::error(code, format!("{} 项问题", issues.len()))]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sep051_scan_and_expired_io_errors_are_not_silent() {
        // 用普通文件冒充目录传给内部函数，跨平台确定性触发 NotADirectory 读取错误（无需改权限位）。
        let root = std::env::temp_dir().join(format!(
            "sep-clean-io-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&root).unwrap();
        let file_path = root.join("plain-file");
        fs::write(&file_path, b"x").unwrap();
        let tracked = HashSet::new();

        let (expired, exp_errs) = expired_files(&root, &file_path, 30, &tracked);
        assert!(expired.is_empty());
        assert!(!exp_errs.is_empty(), "expired_files 的 read_dir 失败必须显式上报");
        assert!(exp_errs[0].contains("plain-file"));

        let mut out = Vec::new();
        let mut scan_errs = Vec::new();
        scan_children(&root, &file_path, &tracked, &HashSet::new(), &mut out, &mut scan_errs);
        assert!(out.is_empty());
        assert!(!scan_errs.is_empty(), "scan_children 的 read_dir 失败必须显式上报");

        // remove_empty_dir：非空目录豁免；非目录（普通文件）等非非空错误必须报告。
        let sub = root.join("nonempty");
        fs::create_dir_all(&sub).unwrap();
        fs::write(sub.join("kept.log"), b"keep").unwrap();
        let mut rm_failures = Vec::new();
        remove_empty_dir(&sub, &mut rm_failures);
        assert!(rm_failures.is_empty(), "目录非空豁免不得报错：{rm_failures:?}");
        assert!(sub.join("kept.log").exists(), "非空目录内的文件必须保留");
        remove_empty_dir(&file_path, &mut rm_failures);
        assert!(!rm_failures.is_empty(), "remove_dir 非非空错误必须进 failures");

        // prune_expired 对不存在基础路径返回的 read_dir 错误（NotFound）进入 failures。
        let (count, prune_failures, _) = prune_expired(&root, "missing-dir", 30, &tracked);
        assert_eq!(count, 0);
        assert!(!prune_failures.is_empty(), "prune_expired 扫描失败必须进 failures");

        fs::remove_dir_all(&root).unwrap();
    }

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
        assert!(under("zh/a.md", &protected_paths()));
        assert!(under("baseline/entries.json", &protected_paths()));
        assert!(!under("specs/x.md", &protected_paths()));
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
        let (targets, scan_errs) = collect(&root, &fixture_tracked());
        assert!(scan_errs.is_empty(), "扫描不得有 IO 错误：{scan_errs:?}");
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
        let (targets, scan_errs) = collect(&root, &fixture_tracked());
        assert!(scan_errs.is_empty(), "扫描不得有 IO 错误：{scan_errs:?}");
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
        let (targets, scan_errs) = collect(&root, &fixture_tracked());
        assert!(scan_errs.is_empty(), "扫描不得有 IO 错误：{scan_errs:?}");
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
        let (targets, scan_errs) = collect(&root, &tracked_set(&root).unwrap_or_default());
        assert!(scan_errs.is_empty(), "扫描不得有 IO 错误：{scan_errs:?}");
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
        git_init(&root);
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
        let checked = run_cache_checked(&root, false, false, false, false, false, false, true, true, false);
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
        git_init(&root);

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

    #[test]
    fn cache_force_cleans_fresh_debug_but_keeps_release() {
        let root = cache_fixture("force");
        fs::create_dir_all(root.join("sep-core/target/release")).expect("release");
        fs::create_dir_all(root.join("sep-core/target/debug")).expect("debug");
        fs::write(root.join("sep-core/target/release/sep.exe"), b"release-binary").expect("rel");
        fs::write(root.join("sep-core/target/debug/obj.o"), b"obj").expect("dbg");
        let dry = run_cache_checked(&root, false, true, false, false, false, false, false, false, true);
        let target = dry.data["targets"]
            .as_array()
            .expect("targets")
            .iter()
            .find(|t| t["path"] == "sep-core/target")
            .expect("target entry");
        assert_eq!(target["eligible"], true, "--force 须无视保留期：{target}");
        let go = run_cache_checked(&root, true, true, false, false, false, false, false, false, true);
        assert_eq!(go.exit_code, EXIT_OK, "{:?}", go.errors);
        assert!(!root.join("sep-core/target/debug").exists());
        assert!(
            root.join("sep-core/target/release/sep.exe").exists(),
            "release 二进制必须保留"
        );
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn outside_report_measures_without_deleting() {
        let nanos = SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let home = std::env::temp_dir().join(format!("sep-clean-home-{}-{nanos}", std::process::id()));
        fs::create_dir_all(home.join(".cargo/registry")).expect("registry");
        fs::write(home.join(".cargo/registry/blob"), b"0123456789").expect("blob");
        let report = scan_outside(Some(&home));
        let cargo = report.iter().find(|r| r.name == "cargo-registry").expect("cargo entry");
        assert!(cargo.exists);
        assert_eq!(cargo.bytes, 10);
        assert!(!cargo.over_budget);
        assert!(home.join(".cargo/registry/blob").exists(), "仓外缓存不得被删除");
        assert!(scan_outside(None).iter().all(|r| !r.exists));
        fs::remove_dir_all(home).expect("cleanup");
    }
}
