use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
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
const JUNK_DIRS: [&str; 6] = [
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    ".ruff_cache",
    "target",
    ".screenshots",
];
const JUNK_FILES: [&str; 3] = [".DS_Store", "Thumbs.db", "desktop.ini"];
const JUNK_SUFFIXES: [&str; 6] = [".pyc", ".pyo", ".tmp", ".bak", ".swp", ".log"];
const NEVER_DELETE: [&str; 2] = [".secrets", ".env"];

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
        "rust-build" | "build-accel" | "site-cache" | "site-build" | "node-cache" | "python-cache" => 7,
        "tool-cache" | "session-draft" => 7,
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
    if SKIP_DIRS.contains(&name.as_str()) {
        return;
    }
    if is_junk_dir(&rel, &name) {
        if !dirs.contains(&rel) {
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
        if path.is_dir() {
            subdirs.push(path);
        } else {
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

fn delete(root: &Path, target: &Target) -> Result<(), String> {
    let path = root.join(&target.path);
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
    over_budget: bool,
    age_days: u32,
    retention_days: u32,
    eligible: bool,
    reason: &'static str,
    /// 逐文件保留期模式（state／script）：超过保留期的文件数与字节数。
    eligible_files: usize,
    eligible_bytes: u64,
}

#[derive(Debug, Serialize)]
struct CacheReport {
    schema: &'static str,
    dry_run: bool,
    targets: Vec<CacheTarget>,
    total_bytes: u64,
    budget_bytes: u64,
    over_budget: bool,
    over_budget_targets: Vec<String>,
    never_deleted: Vec<String>,
    deleted: Vec<String>,
    failures: Vec<String>,
}

fn dir_usage(path: &Path) -> (usize, u64, Option<SystemTime>) {
    let mut files = 0usize;
    let mut bytes = 0u64;
    // “最新活动”以文件 mtime 为准；空目录才回落到目录自身 mtime
    // （目录 mtime 在增删时更新，新建目录即 now，会把回拨过的文件拉回）。
    let mut newest: Option<SystemTime> = None;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            let Ok(meta) = fs::symlink_metadata(&p) else { continue };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                stack.push(p);
            } else {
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
    (files, bytes, newest)
}

/// 目录最新 mtime 距今的天数（时钟偏差按 0 计）。
fn age_days(newest: Option<SystemTime>) -> u32 {
    let Some(t) = newest else { return 0 };
    match SystemTime::now().duration_since(t) {
        Ok(d) => (d.as_secs() / 86_400).min(u32::MAX as u64) as u32,
        Err(_) => 0,
    }
}

/// 逐文件保留期：返回目录下 mtime 距今 ≥ `retention` 天的普通文件（不跟随符号链接）。
/// 用于 `state/`（运行报告，30 天）与 `script/`（会话草稿，7 天）：按目录整体删除
/// 会被“最近有新文件”无限推迟，故按文件年龄精细清理。
fn expired_files(path: &Path, retention: u32) -> Vec<PathBuf> {
    let cut_secs = retention as u64 * 86_400;
    let now = SystemTime::now();
    let mut out = Vec::new();
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            let Ok(meta) = fs::symlink_metadata(&p) else { continue };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                stack.push(p);
            } else if let Ok(modified) = meta.modified() {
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

/// 删除 `expired_files` 列出的文件并回收空目录（自底向上；不删根目录本身）。
fn prune_expired(root: &Path, rel: &str, retention: u32) -> Result<usize, String> {
    let base = root.join(rel);
    let files = expired_files(&base, retention);
    let count = files.len();
    let mut dirs: HashSet<PathBuf> = HashSet::new();
    for f in &files {
        fs::remove_file(f).map_err(|e| format!("{}：{e}", f.display()))?;
        let mut parent = f.parent();
        while let Some(dir) = parent {
            if dir == base || !dir.starts_with(&base) {
                break;
            }
            dirs.insert(dir.to_path_buf());
            parent = dir.parent();
        }
    }
    // 由深到浅清理空目录；非空目录保留。
    let mut ordered: Vec<PathBuf> = dirs.into_iter().collect();
    ordered.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for dir in ordered {
        let _ = fs::remove_dir(&dir);
    }
    Ok(count)
}

/// 枚举根层白名单之外的嵌套 `.mimosa` 工具缓存目录（相对路径，`/` 分隔）。
/// 不跟随符号链接，跳过巨型冻结/语料目录；`.mimosa` 自身不再向下递归。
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
            if !meta.is_dir() {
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

/// 缓存清理：只处理白名单缓存目录；默认干跑，`--go` 才删除。
/// `include_target` 允许删除 Rust 构建目录与 sccache；
/// `include_mimosa` 允许删除安全扫描插件缓存（约 90 万文件）；
/// `include_state`／`include_script` 分别允许删除运行报告、会话草稿；
/// `include_site` 允许删除站点缓存（`.vitepress/cache-build`）与站点产物（`.vitepress/dist*`、`public/mathjax`）。
pub fn run_cache(
    root: &Path,
    go: bool,
    include_target: bool,
    include_mimosa: bool,
    include_state: bool,
    include_script: bool,
    include_site: bool,
) -> Envelope {
    let mut candidates: Vec<(String, &'static str, bool)> = vec![
        (".mimosa".to_string(), "tool-cache", include_mimosa),
        ("sep-core/.mimosa".to_string(), "tool-cache", include_mimosa),
        ("sep-core/target".to_string(), "rust-build", include_target),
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
    // ADR-0111：`.vitepress/dist-*` 分片属站点产物，同样受 `--include-site` 控制。
    if let Ok(entries) = fs::read_dir(root.join(".vitepress")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("dist-") && entry.path().is_dir() {
                candidates.push((format!(".vitepress/{name}"), "site-build", include_site));
            }
        }
    }
    // A-09 后续：嵌套 `.mimosa`（specs/**、tools/tests 等）同受 `--include-mimosa` 控制。
    for rel in nested_mimosa_dirs(root) {
        candidates.push((rel, "tool-cache", include_mimosa));
    }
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
                    over_budget: false,
                    age_days: 0,
                    retention_days: retention,
                    eligible: false,
                    reason,
                    eligible_files: 0,
                    eligible_bytes: 0,
                })
            };
            if meta.file_type().is_symlink() {
                return excluded("symlink");
            }
            if !meta.is_dir() {
                return None;
            }
            let canon = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            if !canon.starts_with(&root_canon) {
                return excluded("outside-root");
            }
            if under(rel.as_str(), &NEVER_DELETE) {
                return excluded("protected");
            }
            let (files, bytes, newest) = dir_usage(&path);
            let age = age_days(newest);
            // 逐文件保留期：state（运行报告）与 script（会话草稿）按文件年龄删旧留新，
            // 避免目录里只要有一个新文件就把整目录永久挡在保留期内。
            let per_file = matches!(*kind, "run-report" | "session-draft");
            let (eligible_files, eligible_bytes) = if per_file {
                let expired = expired_files(&path, retention);
                let eb: u64 = expired
                    .iter()
                    .filter_map(|p| fs::symlink_metadata(p).ok())
                    .map(|m| m.len())
                    .sum();
                (expired.len(), eb)
            } else {
                (0, 0)
            };
            let has_expired = eligible_files > 0;
            let over_retention = age >= retention;
            let eligible = *eligible_by_flag && if per_file { has_expired } else { over_retention };
            let reason = if !*eligible_by_flag {
                "flag-required"
            } else if !(if per_file { has_expired } else { over_retention }) {
                "retention"
            } else {
                "eligible"
            };
            Some(CacheTarget {
                path: rel.clone(),
                kind,
                files,
                bytes,
                budget_bytes: budget,
                over_budget: bytes > budget,
                age_days: age,
                retention_days: retention,
                eligible,
                reason,
                eligible_files,
                eligible_bytes,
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
    let never_deleted: Vec<String> = NEVER_DELETE
        .iter()
        .filter(|p| root.join(p).exists())
        .map(|p| (*p).to_string())
        .collect();
    let mut deleted = Vec::new();
    let mut failures = Vec::new();
    if go {
        for target in &targets {
            if !target.eligible || under(&target.path, &NEVER_DELETE) {
                continue;
            }
            let per_file = matches!(target.kind, "run-report" | "session-draft");
            if per_file {
                match prune_expired(root, &target.path, target.retention_days) {
                    Ok(0) => {}
                    Ok(n) => deleted.push(format!("{}（{n} 个过期文件）", target.path)),
                    Err(err) => failures.push(err),
                }
                continue;
            }
            let path = root.join(&target.path);
            if !path.exists() {
                // 已被更早的 per-file 清理回收（如 script 逐文件清空 script/__pycache__），
                // 视为已删除，保持 --go 幂等。
                continue;
            }
            match fs::remove_dir_all(&path) {
                Ok(()) => deleted.push(target.path.clone()),
                Err(err) => failures.push(format!("{}：{err}", target.path)),
            }
        }
    }
    let report = CacheReport {
        schema: "sep-cn-cache-report/1",
        dry_run: !go,
        targets,
        total_bytes,
        budget_bytes,
        over_budget: !over_budget_targets.is_empty(),
        over_budget_targets,
        never_deleted,
        deleted,
        failures: failures.clone(),
    };
    let exit = if failures.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    let mut envelope = Envelope::new("clean.cache", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if !failures.is_empty() {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_CACHE", "缓存清理失败")]);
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
    // 顶层分支互不重叠（每个子项只属一个分支），并行遍历后统一排序。
    let per_branch: Vec<Vec<Target>> = children
        .par_iter()
        .map(|path| {
            let mut out = Vec::new();
            if path.is_dir() {
                handle_dir(root, path, tracked, &known_dirs, &mut out);
            } else {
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
    let mut failures = Vec::new();
    if go {
        for target in &targets {
            // 保护路径一律拒删：strict 已在 issues 中报“越界目标”，非 strict 也不得越界。
            if under(&target.path, &PROTECTED_PATHS) {
                continue;
            }
            if let Err(err) = delete(root, target) {
                failures.push(err);
            }
        }
    }
    if !failures.is_empty() {
        issues.extend(failures);
    }
    let ok = issues.is_empty();
    let report = Report {
        targets,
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
        assert!(is_junk_dir("target", "target"));
        assert!(is_junk_dir("sep-core/target", "target"));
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
    }

    fn clean_fixture(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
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
        // strict + go：报越界并拒绝删除
        let env = run(&root, true, true, true);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.errors);
        assert!(root.join("zh/scratch.bak").exists(), "保护路径不得删除");
        let issues = env.data["issues"].as_array().expect("issues");
        assert!(
            issues.iter().any(|v| v.as_str() == Some("越界目标：zh/scratch.bak")),
            "{issues:?}"
        );
        // 非 strict + go：仍不得越过保护路径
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
        assert!(rels.contains("target"));
        assert!(!rels.contains("keep.txt"));
        assert!(!rels.contains("en/index.html"));
        let kinds: std::collections::HashMap<&str, &str> = targets.iter().map(|t| (t.path.as_str(), t.kind)).collect();
        assert_eq!(kinds["target"], "dir");
        assert_eq!(kinds["state/a.tmp"], "file");
        fs::remove_dir_all(&root).expect("清理 fixture 失败");
    }

    #[test]
    fn delete_removes_only_targets() {
        let root = clean_fixture("delete");
        let targets = collect(&root, &fixture_tracked());
        let mut failures = Vec::new();
        for target in &targets {
            if let Err(err) = delete(&root, target) {
                failures.push(err);
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
        assert!(!root.join("target").exists());
        assert!(!root.join("state/a.tmp").exists());
        assert!(!root.join("tools/__pycache__").exists());
        assert!(root.join("keep.txt").exists());
        assert!(root.join("en/index.html").exists());
        fs::remove_dir_all(&root).expect("清理 fixture 失败");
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
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-cache-test-{}-{tag}-{nanos}", std::process::id()));
        fs::create_dir_all(root.join("tools/__pycache__")).expect("fixture pycache");
        fs::write(root.join("tools/__pycache__/a.pyc"), b"abc").expect("fixture pyc");
        fs::create_dir_all(root.join(".mimosa")).expect("fixture mimosa");
        fs::write(root.join(".mimosa/cache.bin"), b"12345").expect("fixture cache");
        // 保留期 7 天：fixture 默认回拨 40 天，保证既有“可删”用例仍过。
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
        }
        for rel in [
            ".vitepress/cache/state.bin",
            ".vitepress/dist/index.html",
            ".vitepress/dist-part/part.html",
            "public/mathjax/tex-svg.js",
        ] {
            backdate(&root.join(rel), 40);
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
        // 把 pycache 改回“新鲜”：age < 7 天 → 不得 eligible，--go 也不删。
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
    fn cache_state_script_prune_expired_files_only() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-cache-perfile-{}-{nanos}", std::process::id()));
        fs::create_dir_all(root.join("state/sub")).expect("state");
        fs::create_dir_all(root.join("script/old")).expect("script old");
        fs::create_dir_all(root.join("script/new")).expect("script new");
        // state：旧文件 40 天（>30 应删）＋新文件（应留）
        fs::write(root.join("state/old.log"), b"old").expect("old log");
        fs::write(root.join("state/sub/old2.json"), b"old2").expect("old json");
        fs::write(root.join("state/fresh.json"), b"fresh").expect("fresh");
        backdate(&root.join("state/old.log"), 40);
        backdate(&root.join("state/sub/old2.json"), 40);
        // script：旧文件 10 天（>7 应删）＋新文件（应留）
        fs::write(root.join("script/old/draft.md"), b"draft").expect("draft");
        fs::write(root.join("script/new/keep.md"), b"keep").expect("keep");
        backdate(&root.join("script/old/draft.md"), 10);

        let dry = run_cache(&root, false, false, false, true, true, false);
        let targets = dry.data["targets"].as_array().expect("targets");
        let state = targets.iter().find(|t| t["path"] == "state").expect("state target");
        assert_eq!(state["eligible"], true);
        assert_eq!(state["eligible_files"], 2);
        assert_eq!(state["eligible_bytes"], 7); // "old" 3 + "old2" 4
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
        // 空目录被回收，但根目录保留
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
