use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::fs;
use std::path::Path;
use std::process::Command;

// 083 Q4：外译本正文（`translations/`，2026-12-26 由 `baseline/xref/texts/` 迁入）与
// `baseline/xref/` 证据归档须保留原语种用字（含日文「」），不改写，故豁免本门禁。
const EXCLUDE_PREFIX: [&str; 7] = [
    "en/",
    "html/",
    "specs/",
    ".zcode/",
    "node_modules/",
    "baseline/xref/",
    "translations/",
];
const ALLOW_FILES: [&str; 1] = ["zh/j/japanese-aesthetics.md"];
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

/// 已跟踪 ＋ 未忽略的未跟踪 `.md`（089 SEP-041：未跟踪的 zh/、rules/ 新文件同样受检）；
/// 排除前缀在扫描阶段统一过滤。`specs/` 整目录豁免（历史规格与证据存档允许原样引文）。
fn tracked_md(root: &Path) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .args([
            "-c",
            "core.quotepath=false",
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "*.md",
        ])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git 不可用：{e}"))?;
    if !out.status.success() {
        return Err("git ls-files 失败".to_string());
    }
    let mut set = std::collections::BTreeSet::new();
    for p in out.stdout.split(|b| *b == 0).filter(|p| !p.is_empty()) {
        let rel = String::from_utf8_lossy(p).to_string();
        if root.join(&rel).is_file() {
            set.insert(rel);
        }
    }
    Ok(set.into_iter().collect())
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
            return Envelope::new("check.quotes", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_GIT", err)]);
        }
    };
    let (hits, allowed) = match scan_files(root, &files) {
        Ok(result) => result,
        Err((rel, err)) => {
            return Envelope::new("check.quotes", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_READ", format!("读取失败：{rel}（{err}）"))]);
        }
    };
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
    let mut envelope =
        Envelope::new("check.quotes", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if !ok {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_QUOTES",
            format!("{violations} 处直角引号／冲突标记"),
        )]);
    }
    envelope
}

/// 扫描给定相对路径；排除前缀在此统一过滤，供 `run` 与单测共用。
/// 073-A2.9：按件扫描（回补归属用），返回 (path, line) 命中；读取失败显式返回错误。
pub(crate) fn scan_docs_checked(root: &Path, rels: &[String]) -> Result<Vec<(String, usize)>, (String, String)> {
    let (hits, _) = scan_files(root, rels)?;
    Ok(hits.into_iter().map(|h| (h.path, h.line)).collect())
}

/// 供回补归属检查调用的兼容包装：读取失败不得静默当作空命中（否则门禁假绿），
/// 改为返回一条显式 `E_READ` 诊断命中，使调用方按失败处理。
#[cfg(test)]
pub(crate) fn scan_docs(root: &Path, rels: &[String]) -> Vec<(String, usize)> {
    match scan_docs_checked(root, rels) {
        Ok(hits) => hits,
        Err((rel, err)) => vec![(format!("E_READ 读取失败：{rel}（{err}）"), 0)],
    }
}

fn scan_files(root: &Path, rels: &[String]) -> Result<(Vec<Hit>, usize), (String, String)> {
    let targets: Vec<&String> = rels
        .iter()
        .filter(|rel| !EXCLUDE_PREFIX.iter().any(|p| rel.starts_with(p)))
        .collect();
    // 文件间独立：并行扫描，按输入原序合并（错误也按原序优先）。
    let scanned: Vec<FileScan> = targets
        .par_iter()
        .map(|rel| {
            let path = root.join(rel);
            let text = fs::read_to_string(&path).map_err(|err| ((*rel).clone(), err.to_string()))?;
            let is_allowed = ALLOW_FILES.contains(&rel.as_str());
            let mut hits = Vec::new();
            let mut allowed = 0usize;
            for (idx, line) in text.split('\n').enumerate() {
                if MARKERS.iter().any(|m| line.trim_start().starts_with(m)) {
                    hits.push(Hit {
                        path: (*rel).clone(),
                        line: idx + 1,
                        found: vec!["合并冲突标记".to_string()],
                        snippet: line.trim().chars().take(60).collect(),
                    });
                    continue;
                }
                let found: Vec<String> = line.chars().filter_map(label).map(|s| s.to_string()).collect();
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
            Err((rel, err)) => return Err((rel, err)),
        }
    }
    Ok((hits, allowed))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLEAN: &str = "说“如此”即可，单引号用‘甲’。\n";
    const DIRTY: &str = "音译连接号用间隔号「·」；ibn 译「伊本」。\n";
    const JAPANESE: &str = "[^x]: 大橋良介, 1986, 「切れ」の構造, 東京：中央公論社.\n";

    fn tmp_root(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("sep-quotes-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("建临时目录失败");
        root
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("建父目录失败");
        }
        fs::write(path, text).expect("写临时文件失败");
    }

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

    #[test]
    fn clean_file_has_no_hit() {
        let root = tmp_root("clean");
        write(&root, "a/clean.md", CLEAN);
        let (hits, allowed) = scan_files(&root, &["a/clean.md".to_string()]).expect("扫描失败");
        assert!(hits.is_empty());
        assert_eq!(allowed, 0);
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn corner_quotes_are_counted_per_line() {
        let root = tmp_root("dirty");
        write(&root, "rules/x.md", DIRTY);
        let (hits, _) = scan_files(&root, &["rules/x.md".to_string()]).expect("扫描失败");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].path, "rules/x.md");
        assert_eq!(hits[0].line, 1);
        assert_eq!(hits[0].found.len(), 4);
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn allowlist_is_counted_not_reported() {
        let root = tmp_root("allow");
        write(&root, "zh/j/japanese-aesthetics.md", JAPANESE);
        let (hits, allowed) = scan_files(&root, &["zh/j/japanese-aesthetics.md".to_string()]).expect("扫描失败");
        assert!(hits.is_empty());
        assert_eq!(allowed, 2);
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn excluded_prefix_is_skipped() {
        let root = tmp_root("exclude");
        let rels = [
            "specs/s/exec.md",
            "en/a/page.md",
            "html/a/page.md",
            "translations/ja/x.md",
            "baseline/xref/evidence/x.md",
            "a/real.md",
        ];
        for rel in rels {
            write(&root, rel, DIRTY);
        }
        let owned: Vec<String> = rels.iter().map(|s| (*s).to_string()).collect();
        let (hits, allowed) = scan_files(&root, &owned).expect("扫描失败");
        assert_eq!(
            hits.iter().map(|h| h.path.as_str()).collect::<Vec<_>>(),
            vec!["a/real.md"]
        );
        assert_eq!(allowed, 0);
        assert!(EXCLUDE_PREFIX.contains(&"specs/"));
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn merge_markers_are_flagged_by_line() {
        let root = tmp_root("merge");
        write(
            &root,
            "ren-ming-biao.md",
            "| 甲 | — | 乙 |\n<<<<<<< Updated upstream\n| 丙 |\n=======\n| 丁 |\n>>>>>>> Stashed changes\n",
        );
        let (hits, _) = scan_files(&root, &["ren-ming-biao.md".to_string()]).expect("扫描失败");
        let labels: Vec<Vec<String>> = hits.iter().map(|h| h.found.clone()).collect();
        assert_eq!(
            labels,
            vec![vec!["合并冲突标记".to_string()], vec!["合并冲突标记".to_string()]]
        );
        assert_eq!(hits.iter().map(|h| h.line).collect::<Vec<_>>(), vec![2, 6]);
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn setext_underline_is_not_flagged() {
        let root = tmp_root("setext");
        write(&root, "a/heading.md", "标题\n=======\n");
        let (hits, _) = scan_files(&root, &["a/heading.md".to_string()]).expect("扫描失败");
        assert!(hits.is_empty());
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn scan_docs_reports_read_failure_instead_of_empty() {
        let root = tmp_root("scan-docs-missing");
        let rels = ["a/missing.md".to_string()];
        let hits = scan_docs(&root, &rels);
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert!(hits[0].0.contains("E_READ"), "{hits:?}");
        assert!(hits[0].0.contains("a/missing.md"), "{hits:?}");
        assert_eq!(hits[0].1, 0);
        let (rel, err) = scan_docs_checked(&root, &rels).expect_err("读取失败应返回 Err");
        assert_eq!(rel, "a/missing.md");
        assert!(!err.is_empty());
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }
}
