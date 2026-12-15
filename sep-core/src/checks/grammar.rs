#![allow(clippy::collapsible_if)]
//! q3 语法扫描器（064 T090；`tools/grammar_audit.py` 移植）。
//! 机检为筛、人审为判；`--init` 写 `state/axis/<slug>.grammar.json`，`--gate` 校验处置。

use crate::axis;
use crate::checks::prose;
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static MIXED_G5_CAUSE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"原因是[^。]{0,40}(造成的|所致|引起的)").unwrap());
static MIXED_G5_BENZHE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"本着[^。]{0,30}为原则").unwrap());
static MIXED_G5_DUIYU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"对于[^。]{0,20}上(，|,)").unwrap());
static MIXED_G5_YOUYU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"由于[^。]{0,30}(使得|导致)").unwrap());
static MIXED_G7_BUDAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"不但[^。]{0,30}反而").unwrap());
static MIXED_G7_ZHIYOU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"只有[^。]{0,30}就").unwrap());
static MIXED_G7_SUIRAN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"虽然[^。]{0,40}但是[^。]{0,20}但是").unwrap());
static MIXED_G7_WULUN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"无论[^。]{0,30}也").unwrap());
static G1_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(由于|针对|对于|关于)[^。]{4,40}(，|,)\s*(导致|使|造成|致使)").unwrap());

const FALSE_POSITIVE: [&str; 9] = [
    "正如",
    "彻底根治",
    "亲眼目睹",
    "凯旋归来",
    "免费赠送",
    "除夕之夜",
    "唯一一次",
    "所有这一切",
    "付之阙如",
];

const PROSE_MAP: [(&str, &str); 11] = [
    ("long-sentence", "G-11"),
    ("passive-bei", "G-9"),
    ("weak-verb", "G-10"),
    ("de-chain", "G-11"),
    ("plural-men", "G-15"),
    ("as-one", "G-16"),
    ("exists-there", "G-12"),
    ("dang-shihou", "G-16"),
    ("tense-adverb", "G-13"),
    ("conj-he-verb", "G-14"),
    ("chenggong-de", "G-10"),
];

#[derive(Debug, Clone, Serialize)]
struct Issue {
    rule: &'static str,
    layer: u8,
    line: usize,
    detail: String,
    verdict: String,
}

#[derive(Debug, Serialize)]
struct FileReport {
    path: String,
    slug: String,
    issues: usize,
    by_rule: BTreeMap<String, usize>,
    samples: Vec<Issue>,
}

#[derive(Debug, Serialize)]
struct Report {
    schema: &'static str,
    files: Vec<FileReport>,
    problems: Vec<String>,
}

fn state_path(root: &Path, slug: &str) -> PathBuf {
    root.join("state").join("axis").join(format!("{slug}.grammar.json"))
}

fn load_ja_lexicon(root: &Path) -> (Vec<String>, Vec<String>) {
    let path = root.join("tools").join("data").join("ja-loanwords.json");
    let Some(text) = axis::read_doc(&path) else {
        return (Vec::new(), Vec::new());
    };
    let Ok(v) = serde_json::from_str::<Value>(&text) else {
        return (Vec::new(), Vec::new());
    };
    let list = |k: &str| -> Vec<String> {
        v.get(k)
            .and_then(|x| x.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default()
    };
    (list("undecided"), list("deprecated"))
}

fn scan(root: &Path, path: &Path, rel: &str) -> (String, Vec<Issue>) {
    let text = axis::read_doc(path).unwrap_or_default();
    let slug = axis::slug_of(path);
    let mut issues = Vec::new();
    for it in prose::check_file(path, rel) {
        issues.push(Issue {
            rule: PROSE_MAP
                .iter()
                .find(|(k, _)| *k == it.rule)
                .map(|(_, v)| *v)
                .unwrap_or("G-12"),
            layer: 2,
            line: it.line,
            detail: it.detail.chars().take(160).collect(),
            verdict: "pending".to_string(),
        });
    }
    let (undecided, deprecated) = load_ja_lexicon(root);
    let sentences = axis::sentences(&text);
    for (line_no, _base, sent) in &sentences {
        if FALSE_POSITIVE.iter().any(|fp| sent.contains(fp)) {
            continue;
        }
        for (rule, hit) in [
            ("G-5", MIXED_G5_CAUSE.is_match(sent)),
            ("G-5", MIXED_G5_BENZHE.is_match(sent)),
            ("G-5", MIXED_G5_DUIYU.is_match(sent)),
            ("G-5", MIXED_G5_YOUYU.is_match(sent)),
            ("G-7", MIXED_G7_BUDAN.is_match(sent)),
            (
                "G-7",
                MIXED_G7_ZHIYOU
                    .find(sent)
                    .is_some_and(|m| !sent[m.end()..].starts_with('业')),
            ),
            ("G-7", MIXED_G7_SUIRAN.is_match(sent)),
            ("G-7", MIXED_G7_WULUN.is_match(sent)),
        ] {
            if hit {
                issues.push(Issue {
                    rule,
                    layer: 1,
                    line: *line_no,
                    detail: axis::snippet(sent, 90),
                    verdict: "pending".to_string(),
                });
            }
        }
        if G1_RE.is_match(sent.trim()) {
            issues.push(Issue {
                rule: "G-1",
                layer: 1,
                line: *line_no,
                detail: axis::snippet(sent, 90),
                verdict: "pending".to_string(),
            });
        }
    }
    for (line_no, _base, sent) in &sentences {
        for w in &deprecated {
            if !w.is_empty() && sent.contains(w) {
                issues.push(Issue {
                    rule: "G-18",
                    layer: 3,
                    line: *line_no,
                    detail: format!("未定形日源词：{w}｜{}", axis::snippet(sent, 60)),
                    verdict: "pending".to_string(),
                });
            }
        }
        for w in &undecided {
            if !w.is_empty() && sent.contains(w) {
                issues.push(Issue {
                    rule: "G-19",
                    layer: 3,
                    line: *line_no,
                    detail: format!("待定形日源词：{w}"),
                    verdict: "pending".to_string(),
                });
            }
        }
    }
    (slug, issues)
}

fn save(root: &Path, slug: &str, issues: &[Issue]) {
    let dir = root.join("state").join("axis");
    let _ = fs::create_dir_all(&dir);
    let data = json!({"schema": "grammar-report/v1", "slug": slug, "issues": issues});
    let path = state_path(root, slug);
    if let Ok(text) = serde_json::to_string_pretty(&data) {
        let _ = fs::write(path, text + "\n");
    }
}

fn gate(root: &Path, slug: &str, issues: &[Issue]) -> Vec<String> {
    let path = state_path(root, slug);
    let Some(text) = axis::read_doc(&path) else {
        return vec!["报告缺失：先跑 --init".to_string()];
    };
    let Ok(saved) = serde_json::from_str::<Value>(&text) else {
        return vec!["报告缺失：先跑 --init".to_string()];
    };
    let saved_issues = saved
        .get("issues")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut probs = Vec::new();
    for it in &saved_issues {
        let verdict = it.get("verdict").and_then(|v| v.as_str()).unwrap_or("");
        if verdict.is_empty() || verdict == "pending" {
            probs.push(format!(
                "{}@{} 未处置",
                it.get("rule").and_then(|v| v.as_str()).unwrap_or(""),
                it.get("line").map(|v| v.to_string()).unwrap_or_default()
            ));
        }
    }
    if issues.len() > saved_issues.len() {
        probs.push(format!(
            "报告过期：现存 issue {} > 报告 {}，重跑 --init 合并",
            issues.len(),
            saved_issues.len()
        ));
    }
    probs.truncate(80);
    probs
}

pub fn run(root: &Path, paths: Option<&[String]>, init: bool, gate_flag: bool, out: Option<&str>) -> Envelope {
    let targets: Vec<PathBuf> = if let Some(paths) = paths {
        axis::target_paths(root, Some(paths))
    } else {
        axis::target_paths(root, None)
    };
    if targets.is_empty() && paths.is_some() {
        return Envelope::new("audit.grammar", 2).with_errors(vec![Diagnostic::error("E_INPUT", "需要路径或 --all")]);
    }
    let scanned: Vec<(String, Vec<Issue>, String)> = targets
        .par_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(root)
                .map(|x| x.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| p.to_string_lossy().replace('\\', "/"));
            let (slug, issues) = scan(root, p, &rel);
            (slug, issues, rel)
        })
        .collect();
    let mut files = Vec::new();
    let mut problems = Vec::new();
    for (slug, mut issues, rel) in scanned {
        if init {
            let path = state_path(root, &slug);
            let old_text = axis::read_doc(&path);
            let mut old: BTreeMap<(String, usize, String), String> = BTreeMap::new();
            if let Some(text) = old_text {
                if let Ok(v) = serde_json::from_str::<Value>(&text) {
                    for it in v.get("issues").and_then(|x| x.as_array()).into_iter().flatten() {
                        let k = (
                            it.get("rule").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                            it.get("line").and_then(|x| x.as_u64()).unwrap_or(0) as usize,
                            it.get("detail").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        );
                        let verdict = it.get("verdict").and_then(|x| x.as_str()).unwrap_or("").to_string();
                        old.insert(k, verdict);
                    }
                }
            }
            for it in &mut issues {
                let k = (it.rule.to_string(), it.line, it.detail.clone());
                if let Some(verdict) = old.get(&k) {
                    if !verdict.is_empty() && verdict != "pending" {
                        it.verdict = verdict.clone();
                    }
                }
            }
            save(root, &slug, &issues);
        }
        let probs = if gate_flag {
            gate(root, &slug, &issues)
        } else {
            Vec::new()
        };
        for x in &probs {
            problems.push(format!("{slug}: {x}"));
        }
        let mut by_rule = BTreeMap::new();
        for it in &issues {
            *by_rule.entry(it.rule.to_string()).or_insert(0) += 1;
        }
        files.push(FileReport {
            path: rel,
            slug,
            issues: issues.len(),
            by_rule,
            samples: issues.iter().take(8).cloned().collect(),
        });
    }
    let report = Report {
        schema: "grammar-audit/v1",
        files,
        problems: problems.clone(),
    };
    let exit = if gate_flag && !problems.is_empty() {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    let mut envelope =
        Envelope::new("audit.grammar", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if let Some(out) = out {
        if let Ok(text) = serde_json::to_string_pretty(&report) {
            let _ = fs::write(root.join(out), text + "\n");
        }
    }
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_GRAMMAR",
            format!("{} 项未处置", problems.len()),
        )]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 073-A3.1：对齐 `test_axis_gap_cases.py`／`test_six_axis.py` 的语法轴断言。
    fn rules(tag: &str, text: &str) -> Vec<&'static str> {
        let root = std::env::temp_dir().join(format!("sep-grammar-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let p = root.join("sample.md");
        std::fs::write(&p, text).unwrap();
        let (_slug, issues) = scan(&root, &p, "sample.md");
        let _ = std::fs::remove_dir_all(&root);
        issues.into_iter().map(|i| i.rule).collect()
    }

    #[test]
    fn g7_mismatched_conjunction_flagged() {
        assert!(rules("g7", "# 样本\n\n无论天气如何，他也坚持出门。\n").contains(&"G-7"));
    }

    #[test]
    fn g7_clean_sentence_not_flagged() {
        assert!(!rules("g7-clean", "# 样本\n\n无论天气如何，他都坚持出门。\n").contains(&"G-7"));
    }

    #[test]
    fn unicode_sentence_returns_issues() {
        let _ = rules("unicode", "# 样本\n\n这次学习使我明白了“道理”二字。\n");
    }

    #[test]
    fn g5_false_positive_whitelist() {
        let found = rules("g5-fp", "# 样本\n\n正如他所说的一样，彻底根治并非易事。\n");
        assert!(!found.contains(&"G-5"), "{found:?}");
    }
}
