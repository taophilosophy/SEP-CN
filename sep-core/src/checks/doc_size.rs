use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

const LIMIT_LINES: usize = 1000;
const LIMIT_BYTES: usize = 100 * 1024;
const RULE_LIMIT_LINES: usize = 300;
const RULE_LIMIT_BYTES: usize = 30 * 1024;
const SCAN_DIRS: [&str; 6] = ["rules", "specs", "qian-yan", "guan-yu", "fang-fa-lun", ".specify"];
const EXEMPT: [&str; 5] = [
    "SUMMARY.md",
    "mu-lu-s.md",
    "shu-yu-biao.md",
    "ren-ming-biao.md",
    "PROGRESS.md",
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
    let name = rel.rsplit('/').next().unwrap_or(rel);
    if EXEMPT.contains(&name) {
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
    if let Some(rest) = rel.strip_prefix("rules/") {
        let bytes = rest.as_bytes();
        if bytes.len() >= 3
            && bytes[0] == b'0'
            && (b'1'..=b'9').contains(&bytes[1])
            && !rest.contains('/')
            && rel.ends_with(".md")
        {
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

fn collect_docs(root: &Path) -> Vec<PathBuf> {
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
fn scan(root: &Path) -> Result<Vec<(String, usize, usize)>, String> {
    let docs = collect_docs(root);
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

pub fn run(root: &Path) -> Envelope {
    if !root.is_dir() {
        return Envelope::new("check.doc-size", 2).with_errors(vec![Diagnostic::error("E_INPUT", "根目录不存在")]);
    }
    let rows = match scan(root) {
        Ok(rows) => rows,
        Err(rel) => {
            return Envelope::new("check.doc-size", 3)
                .with_errors(vec![Diagnostic::error("E_READ", format!("读取失败：{rel}"))]);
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
        assert_eq!(limits_for("rules/adr/0005-目录重建.md"), (1000, 102400));
        assert_eq!(limits_for("specs/064/tasks.md"), (1000, 102400));
    }

    #[test]
    fn registry_and_daily_reports_are_exempt() {
        assert!(is_exempt("zh/PROGRESS.md"));
        assert!(is_exempt("zh/shu-yu-biao.md"));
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
