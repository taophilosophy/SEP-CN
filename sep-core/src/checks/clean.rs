use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde::Serialize;
use serde_json::json;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SKIP_DIRS: [&str; 8] = [
    ".git",
    "node_modules",
    "en",
    "html",
    "baseline",
    "script",
    ".specify",
    ".zcode",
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
const JUNK_PREFIXES: [&str; 2] = [".vitepress/cache", ".vitepress/dist"];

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
    prefixes
        .iter()
        .any(|p| rel == *p || rel.starts_with(&format!("{p}/")))
}

fn is_junk_dir(rel: &str, name: &str) -> bool {
    JUNK_DIRS.contains(&name) || under(rel, &JUNK_PREFIXES)
}

fn is_junk_file(rel: &str, name: &str) -> bool {
    JUNK_FILES.contains(&name)
        || JUNK_SUFFIXES.iter().any(|suffix| name.ends_with(suffix))
        || under(rel, &JUNK_PREFIXES)
}

fn has_tracked_under(rel: &str, tracked: &HashSet<String>) -> bool {
    let prefix = format!("{rel}/");
    tracked.iter().any(|t| t.starts_with(&prefix))
}

fn walk(root: &Path, dir: &Path, tracked: &HashSet<String>, targets: &mut Vec<Target>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            dirs.push(path);
        } else {
            files.push(path);
        }
    }
    dirs.sort();
    files.sort();
    for path in dirs {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let rel = posix(path.strip_prefix(root).unwrap_or(path.as_path()));
        if SKIP_DIRS.contains(&name.as_str()) {
            continue;
        }
        if is_junk_dir(&rel, &name) {
            if !has_tracked_under(&rel, tracked) {
                targets.push(Target {
                    path: rel,
                    kind: "dir",
                });
            }
            continue;
        }
        walk(root, &path, tracked, targets);
    }
    for path in files {
        let rel = posix(path.strip_prefix(root).unwrap_or(path.as_path()));
        if tracked.contains(&rel) {
            continue;
        }
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if is_junk_file(&rel, &name) {
            targets.push(Target {
                path: rel,
                kind: "file",
            });
        }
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

pub fn run(root: &Path, _check: bool, strict: bool, go: bool) -> Envelope {
    let tracked = match tracked_set(root) {
        Ok(t) => t,
        Err(err) => {
            return Envelope::new("clean", 3).with_errors(vec![Diagnostic::error("E_GIT", err)]);
        }
    };
    let mut targets = Vec::new();
    walk(root, root, &tracked, &mut targets);
    targets.sort_by(|a, b| a.path.cmp(&b.path));
    let mut issues = if strict {
        protected_issues(root, &targets)
    } else {
        Vec::new()
    };
    let mut failures = Vec::new();
    if go {
        for target in &targets {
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
    let mut envelope =
        Envelope::new("clean", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if !ok {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_CLEAN",
            format!("{} 项问题", issues.len()),
        )]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junk_paths_are_recognised() {
        assert!(is_junk_dir("target", "target"));
        assert!(is_junk_dir(".vitepress/cache", "cache"));
        assert!(is_junk_file("a/.DS_Store", ".DS_Store"));
        assert!(is_junk_file("a/x.pyc", "x.pyc"));
        assert!(!is_junk_file("a/x.md", "x.md"));
    }

    #[test]
    fn protected_prefixes_are_not_deleted() {
        assert!(under("zh/a.md", &PROTECTED_PATHS));
        assert!(under("baseline/entries.json", &PROTECTED_PATHS));
        assert!(!under("specs/x.md", &PROTECTED_PATHS));
    }
}
