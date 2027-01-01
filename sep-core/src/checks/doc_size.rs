use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

use std::process::Command;

const LIMIT_LINES: usize = 1000;
const LIMIT_BYTES: usize = 100 * 1024;
const RULE_LIMIT_LINES: usize = 300;
const RULE_LIMIT_BYTES: usize = 30 * 1024;
const SCAN_DIRS: [&str; 6] = [
    "rules",
    "specs",
    "zh/qian-yan",
    "zh/guan-yu",
    "zh/fang-fa-lun",
    ".specify",
];
const EXEMPT: [&str; 5] = [
    "zh/SUMMARY.md",
    "zh/mu-lu-s.md",
    "zh/shu-yu-biao.md",
    "zh/ren-ming-biao.md",
    "zh/PROGRESS.md",
];

#[derive(Debug, Serialize)]
struct Limits {
    lines: usize,
    bytes: usize,
    rule_lines: usize,
    rule_bytes: usize,
}

#[derive(Debug, Serialize)]
struct Violation {
    path: String,
    lines: usize,
    bytes: usize,
    limit_lines: usize,
    limit_bytes: usize,
}

#[derive(Debug, Serialize)]
struct Report {
    scanned: usize,
    limits: Limits,
    violations: Vec<Violation>,
}

fn posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).map(posix).unwrap_or_else(|_| posix(path))
}

fn is_exempt(rel: &str) -> bool {
    if EXEMPT.contains(&rel) {
        return true;
    }
    if rel.starts_with("specs/008-terminology-campaign/results/audit-") && rel.ends_with(".md") {
        let stem = &rel["specs/008-terminology-campaign/results/audit-".len()..rel.len() - 3];
        let parts: Vec<&str> = stem.split('-').collect();
        if parts.len() == 3
            && parts[0].len() == 4
            && parts[1].len() == 2
            && parts[2].len() == 2
            && parts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit()))
        {
            return true;
        }
    }
    rel == "specs/016-mulu-history-recategorize/results/mu-lu-s.preview.md"
}

fn limits_for(rel: &str) -> (usize, usize) {
    // 规则文本专用阈值：`rules/<两位数字>-*.md`（顶层规则文件），与 `rules/01` 表一致。
    if let Some(rest) = rel.strip_prefix("rules/")
        && !rest.contains('/')
        && rest.ends_with(".md")
    {
        let bytes = rest.as_bytes();
        if bytes.len() >= 4 && bytes[0].is_ascii_digit() && bytes[1].is_ascii_digit() && bytes[2] == b'-' {
            return (RULE_LIMIT_LINES, RULE_LIMIT_BYTES);
        }
    }
    (LIMIT_LINES, LIMIT_BYTES)
}

fn over_limit(lines: usize, bytes: usize, (limit_lines, limit_bytes): (usize, usize)) -> bool {
    lines > limit_lines || bytes > limit_bytes
}

fn walk_md(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            walk_md(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            out.push(path);
        }
    }
}

/// 受管范围：根级 md 与 `SCAN_DIRS` 下任意深度的 md（与 [`collect_docs`] 的文件系统
/// 口径一致；仅用于过滤 `git ls-files` 的候选集）。
fn in_scan_scope(rel: &str) -> bool {
    match rel.split_once('/') {
        Some(_) => SCAN_DIRS
            .iter()
            .any(|dir| rel == *dir || rel.starts_with(&format!("{dir}/"))),
        None => true,
    }
}

/// 仓库受管 Markdown 以 **已跟踪文件** 为准：本地未跟踪的草稿／他会话暂存包不属于
/// 仓库文档，不应令门禁变红（与 `checks.yml` 的干净检出同域；未跟踪杂物由 `junk`／
/// `clean` 门另行处置）。取不到 git（临时目录测试、非仓库根）时退回文件系统遍历。
fn tracked_docs(root: &Path) -> Option<Vec<PathBuf>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--", "*.md"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let mut docs: Vec<PathBuf> = out
        .stdout
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .filter_map(|p| String::from_utf8(p.to_vec()).ok())
        .filter(|rel| in_scan_scope(rel))
        .map(|rel| root.join(rel))
        .filter(|p| p.is_file())
        .collect();
    docs.sort();
    Some(docs)
}

fn collect_docs(root: &Path) -> Vec<PathBuf> {
    if let Some(docs) = tracked_docs(root) {
        return docs;
    }
    let mut docs = Vec::new();
    if let Ok(entries) = fs::read_dir(root) {
        let mut root_md: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().is_some_and(|ext| ext == "md"))
            .collect();
        root_md.sort();
        docs.extend(root_md);
    }
    for name in SCAN_DIRS {
        let dir = root.join(name);
        if dir.is_dir() {
            walk_md(&dir, &mut docs);
        }
    }
    docs
}

/// 扫描受管 Markdown，返回 (相对路径, 行数, 字节数)，按字节数降序。
fn scan_docs(root: &Path, docs: &[PathBuf]) -> Result<Vec<(String, usize, usize)>, String> {
    // 文件间独立：并行读取计数，按原路径序收集；首个读取错误仍按路径序报告。
    let probed: Vec<Result<(String, usize, usize), String>> = docs
        .par_iter()
        .map(|path| {
            fs::read(path)
                .map(|data| {
                    (
                        rel(root, path),
                        data.iter().filter(|b| **b == b'\n').count(),
                        data.len(),
                    )
                })
                .map_err(|_| rel(root, path))
        })
        .collect();
    let mut rows: Vec<(String, usize, usize)> = Vec::with_capacity(docs.len());
    for item in probed {
        rows.push(item?);
    }
    rows.sort_by_key(|a| std::cmp::Reverse(a.2));
    Ok(rows)
}

fn scan(root: &Path) -> Result<Vec<(String, usize, usize)>, String> {
    scan_docs(root, &collect_docs(root))
}

enum ExplicitScanError {
    Missing(String),
    Read(String),
}

/// 指定路径模式（089 SEP-039）：只检查显式给出的文件；不存在返回 exit 2（E_INPUT），
/// 不再静默忽略 paths 参数去扫全仓。
fn scan_explicit(root: &Path, paths: &[String]) -> Result<Vec<(String, usize, usize)>, ExplicitScanError> {
    let mut docs = Vec::with_capacity(paths.len());
    for p in paths {
        let path = Path::new(p);
        let full = if path.is_absolute() {
            path.to_path_buf()
        } else {
            root.join(path)
        };
        if !full.is_file() {
            return Err(ExplicitScanError::Missing(p.clone()));
        }
        docs.push(full);
    }
    scan_docs(root, &docs).map_err(ExplicitScanError::Read)
}

pub fn run(root: &Path) -> Envelope {
    run_with_paths(root, &[])
}

pub fn run_with_paths(root: &Path, paths: &[String]) -> Envelope {
    if !root.is_dir() {
        return Envelope::new("check.doc-size", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "根目录不存在")]);
    }
    let rows = if paths.is_empty() {
        match scan(root) {
            Ok(rows) => rows,
            Err(rel) => {
                return Envelope::new("check.doc-size", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_READ", format!("读取失败：{rel}"))]);
            }
        }
    } else {
        match scan_explicit(root, paths) {
            Ok(rows) => rows,
            Err(ExplicitScanError::Missing(missing)) => {
                return Envelope::new("check.doc-size", crate::EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_INPUT", format!("文件不存在：{missing}"))]);
            }
            Err(ExplicitScanError::Read(rel)) => {
                return Envelope::new("check.doc-size", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_READ", format!("读取失败：{rel}"))]);
            }
        }
    };

    let mut violations = Vec::new();
    for (path, lines, bytes) in &rows {
        if is_exempt(path) {
            continue;
        }
        let (limit_lines, limit_bytes) = limits_for(path);
        if over_limit(*lines, *bytes, (limit_lines, limit_bytes)) {
            violations.push(Violation {
                path: path.clone(),
                lines: *lines,
                bytes: *bytes,
                limit_lines,
                limit_bytes,
            });
        }
    }

    let report = Report {
        scanned: rows.len(),
        limits: Limits {
            lines: LIMIT_LINES,
            bytes: LIMIT_BYTES,
            rule_lines: RULE_LIMIT_LINES,
            rule_bytes: RULE_LIMIT_BYTES,
        },
        violations,
    };
    let exit = if report.violations.is_empty() {
        EXIT_OK
    } else {
        EXIT_VIOLATION
    };
    let mut envelope =
        Envelope::new("check.doc-size", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if !report.violations.is_empty() {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_DOC_SIZE",
            format!("{} 个文件超限", report.violations.len()),
        )]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds_are_inclusive() {
        assert!(!over_limit(LIMIT_LINES, LIMIT_BYTES, (LIMIT_LINES, LIMIT_BYTES)));
        assert!(over_limit(LIMIT_LINES + 1, 0, (LIMIT_LINES, LIMIT_BYTES)));
        assert!(over_limit(0, LIMIT_BYTES + 1, (LIMIT_LINES, LIMIT_BYTES)));
    }

    #[test]
    fn rule_threshold_is_tighter() {
        let limits = (RULE_LIMIT_LINES, RULE_LIMIT_BYTES);
        assert!(over_limit(RULE_LIMIT_LINES + 1, 0, limits));
        assert!(over_limit(0, RULE_LIMIT_BYTES + 1, limits));
        assert!(!over_limit(RULE_LIMIT_LINES, RULE_LIMIT_BYTES, limits));
    }

    #[test]
    fn rule_limits_are_stricter() {
        assert_eq!(limits_for("rules/01-repository-structure.md"), (300, 30 * 1024));
        assert_eq!(limits_for("rules/05-ci-and-tools.md"), (300, 30 * 1024));
        assert_eq!(limits_for("rules/README.md"), (1000, 102400));
        assert_eq!(limits_for("rules/10-foo.md"), (RULE_LIMIT_LINES, RULE_LIMIT_BYTES));
        assert_eq!(limits_for("rules/05/sub.md"), (LIMIT_LINES, LIMIT_BYTES));
        assert_eq!(limits_for("rules/adr/0005-目录重建.md"), (1000, 102400));
        assert_eq!(limits_for("specs/064/tasks.md"), (1000, 102400));
    }

    #[test]
    fn registry_and_daily_reports_are_exempt() {
        assert!(is_exempt("zh/PROGRESS.md"));
        assert!(is_exempt("zh/shu-yu-biao.md"));
        assert!(is_exempt("zh/SUMMARY.md"));
        assert!(!is_exempt("rules/SUMMARY.md"));
        assert!(!is_exempt("rules/PROGRESS.md"));
        assert!(is_exempt("specs/008-terminology-campaign/results/audit-2026-11-18.md"));
        assert!(is_exempt(
            "specs/016-mulu-history-recategorize/results/mu-lu-s.preview.md"
        ));
        assert!(!is_exempt("specs/064-flow-spec-audit/tasks.md"));
        assert!(!is_exempt("specs/008-terminology-campaign/results/audit-all.md"));
        assert!(!is_exempt(
            "specs/008-terminology-campaign/results/audit-2026-11-12.json"
        ));
        assert!(!is_exempt("mu-lu-s.preview.md"));
        assert!(!is_exempt("specs/016-mulu-history-recategorize/results/scheme.md"));
        assert!(!is_exempt(
            "specs/016-mulu-history-recategorize/results/mu-lu-s.preview.md.bak"
        ));
    }

    #[test]
    fn scan_counts_lines_and_bytes() {
        let root = std::env::temp_dir().join(format!("sep-doc-size-{}", std::process::id()));
        fs::create_dir_all(root.join("rules")).expect("建临时目录失败");
        fs::write(root.join("a.md"), "一行\n两行\n").expect("写 a.md 失败");
        fs::write(root.join("rules/b.md"), "x\n").expect("写 b.md 失败");
        let rows = scan(&root).expect("扫描失败");
        assert_eq!(
            rows,
            vec![("a.md".to_string(), 2, 14), ("rules/b.md".to_string(), 1, 2)]
        );
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn limits_for_specs_and_rule_paths() {
        // 073-A3.1：对齐 `test_limits_for_paths`（规则文件专用阈值只认 rules/0X-*.md）。
        assert_eq!(limits_for("specs/001-x/spec.md"), (LIMIT_LINES, LIMIT_BYTES));
        assert_eq!(
            limits_for("rules/05-ci-and-tools.md"),
            (RULE_LIMIT_LINES, RULE_LIMIT_BYTES)
        );
        assert_eq!(limits_for("rules/adr/0005-目录重建.md"), (LIMIT_LINES, LIMIT_BYTES));
    }

    #[test]
    fn tracked_scope_ignores_untracked_md() {
        // 门禁只审计已跟踪文档：他会话的未跟踪暂存包不应令 doc-size／golden 变红。
        let root = std::env::temp_dir().join(format!("sep-doc-size-git-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("rules")).expect("建临时目录失败");
        fs::write(root.join("rules/tracked.md"), "x\n").expect("写 tracked 失败");
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(["init", "-q"])
                .status()
                .expect("git init")
                .success()
        );
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(&root)
                .args(["add", "rules/tracked.md"])
                .status()
                .expect("git add")
                .success()
        );
        fs::write(root.join("rules/untracked.md"), "x\n").expect("写 untracked 失败");
        let rows = scan(&root).expect("扫描失败");
        assert_eq!(rows, vec![("rules/tracked.md".to_string(), 1, 2)]);
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn explicit_paths_filter_and_missing_returns_exit_2() {
        // 089 SEP-039：显式路径存在性校验（缺文件 exit 2）且只扫指定文件。
        let root = std::env::temp_dir().join(format!("sep-doc-size-paths-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("rules")).expect("建临时目录失败");
        let big = "line\n".repeat(301);
        fs::write(root.join("rules/01-big.md"), &big).expect("写 big 失败");
        fs::write(root.join("rules/small.md"), "# ok\n").expect("写 small 失败");
        let env = run_with_paths(&root, &["rules/does-not-exist.md".to_string()]);
        assert_eq!(env.exit_code, 2);
        assert_eq!(env.errors[0].code, "E_INPUT");
        let env = run_with_paths(&root, &["rules/small.md".to_string()]);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["scanned"], 1);
        assert_eq!(env.data["violations"].as_array().unwrap().len(), 0);
        let env = run_with_paths(&root, &["rules/01-big.md".to_string()]);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["scanned"], 1);
        assert_eq!(env.data["violations"].as_array().unwrap().len(), 1);
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn repo_gate_clean() {
        // 073-A3.1：对齐 `test_repo_gate_clean`——当前树不得有超限件。
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap_or(Path::new("."));
        let rows = scan(root).expect("扫描失败");
        let violations: Vec<_> = rows
            .into_iter()
            .filter(|(path, lines, bytes)| !is_exempt(path) && over_limit(*lines, *bytes, limits_for(path)))
            .collect();
        assert!(violations.is_empty(), "{violations:?}");
    }
}
