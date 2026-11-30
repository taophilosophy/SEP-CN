use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::fs;
use std::path::Path;
use std::process::Command;

const EXCLUDE_PREFIX: [&str; 5] = ["en/", "html/", "specs/", ".zcode/", "node_modules/"];
const ALLOW_FILES: [&str; 2] = ["j/japanese-aesthetics.md", "zh/j/japanese-aesthetics.md"];
const MARKERS: [&str; 3] = ["<<<<<<< ", ">>>>>>> ", "||||||| "];

#[derive(Debug, Serialize)]
struct Hit {
    path: String,
    line: usize,
    found: Vec<String>,
    snippet: String,
}

#[derive(Debug, Serialize)]
struct Report {
    files: usize,
    hits: Vec<Hit>,
    violations: usize,
    allowed: usize,
    ok: bool,
}

type FileScan = Result<(Vec<Hit>, usize), (String, String)>;

fn tracked_md(root: &Path) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .args(["-c", "core.quotepath=false", "ls-files", "-z", "*.md"])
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

fn label(ch: char) -> Option<&'static str> {
    match ch {
        '\u{300c}' => Some("U+300C 「"),
        '\u{300d}' => Some("U+300D 」"),
        '\u{300e}' => Some("U+300E 『"),
        '\u{300f}' => Some("U+300F 』"),
        _ => None,
    }
}

pub fn run(root: &Path) -> Envelope {
    let files = match tracked_md(root) {
        Ok(f) => f,
        Err(err) => {
            return Envelope::new("check.quotes", 3)
                .with_errors(vec![Diagnostic::error("E_GIT", err)]);
        }
    };
    let targets: Vec<&String> = files
        .iter()
        .filter(|rel| !EXCLUDE_PREFIX.iter().any(|p| rel.starts_with(p)))
        .collect();
    // 文件间独立：并行扫描，按 tracked 原序合并（错误也按原序优先）。
    let scanned: Vec<FileScan> = targets
        .par_iter()
        .map(|rel| {
            let path = root.join(rel);
            let text =
                fs::read_to_string(&path).map_err(|err| ((*rel).clone(), err.to_string()))?;
            let is_allowed = ALLOW_FILES.contains(&rel.as_str());
            let mut hits = Vec::new();
            let mut allowed = 0usize;
            for (idx, line) in text.split('\n').enumerate() {
                if MARKERS.iter().any(|m| line.starts_with(m)) {
                    hits.push(Hit {
                        path: (*rel).clone(),
                        line: idx + 1,
                        found: vec!["合并冲突标记".to_string()],
                        snippet: line.trim().chars().take(60).collect(),
                    });
                    continue;
                }
                let found: Vec<String> = line
                    .chars()
                    .filter_map(label)
                    .map(|s| s.to_string())
                    .collect();
                if found.is_empty() {
                    continue;
                }
                if is_allowed {
                    allowed += found.len();
                    continue;
                }
                hits.push(Hit {
                    path: (*rel).clone(),
                    line: idx + 1,
                    found,
                    snippet: line.trim().chars().take(60).collect(),
                });
            }
            Ok((hits, allowed))
        })
        .collect();
    let mut hits = Vec::new();
    let mut allowed = 0usize;
    for item in scanned {
        match item {
            Ok((file_hits, file_allowed)) => {
                hits.extend(file_hits);
                allowed += file_allowed;
            }
            Err((rel, err)) => {
                return Envelope::new("check.quotes", 3).with_errors(vec![Diagnostic::error(
                    "E_READ",
                    format!("读取失败：{rel}（{err}）"),
                )]);
            }
        }
    }
    let violations: usize = hits.iter().map(|h| h.found.len()).sum();
    let ok = violations == 0;
    let report = Report {
        files: files.len(),
        hits,
        violations,
        allowed,
        ok,
    };
    let exit = if ok { EXIT_OK } else { EXIT_VIOLATION };
    let mut envelope = Envelope::new("check.quotes", exit)
        .with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if !ok {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_QUOTES",
            format!("{violations} 处直角引号／冲突标记"),
        )]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corner_quotes_are_flagged_and_curly_are_not() {
        assert_eq!(label('\u{300c}'), Some("U+300C 「"));
        assert_eq!(label('\u{300e}'), Some("U+300E 『"));
        assert_eq!(label('“'), None);
        assert_eq!(label('”'), None);
    }

    #[test]
    fn conflict_markers_are_recognised() {
        assert!(MARKERS.iter().any(|m| "<<<<<<< HEAD".starts_with(m)));
        assert!(!MARKERS.iter().any(|m| "=======".starts_with(m)));
    }
}
