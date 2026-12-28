//! q3 语法扫描器（064 T090；`tools/grammar_audit.py` 移植）。
//! 机检为筛、人审为判；`--init` 写 `state/axis/<slug>.grammar.json`，`--gate` 校验处置。

use crate::axis;
use crate::checks::prose;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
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

fn load_ja_lexicon(root: &Path) -> Result<(Vec<String>, Vec<String>), String> {
    let path = root.join("tools").join("data").join("ja-loanwords.json");
    let text = axis::read_doc(&path)
        .ok_or_else(|| "日源词表缺失或不可读：tools/data/ja-loanwords.json（G-18/G-19 不得静默关闭）".to_string())?;
    let v: Value =
        serde_json::from_str(&text).map_err(|e| format!("日源词表非法 JSON：tools/data/ja-loanwords.json（{e}）"))?;
    let list = |k: &str| -> Result<Vec<String>, String> {
        let arr = v
            .get(k)
            .and_then(|x| x.as_array())
            .ok_or_else(|| format!("日源词表缺 {k} 数组：tools/data/ja-loanwords.json"))?;
        let mut out = Vec::with_capacity(arr.len());
        for (i, x) in arr.iter().enumerate() {
            let s = x
                .as_str()
                .ok_or_else(|| format!("日源词表 {k}[{i}] 非字符串：tools/data/ja-loanwords.json"))?;
            out.push(s.to_string());
        }
        Ok(out)
    };
    Ok((list("undecided")?, list("deprecated")?))
}

fn scan(path: &Path, rel: &str, undecided: &[String], deprecated: &[String]) -> (String, Vec<Issue>) {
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
        for w in deprecated {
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
        for w in undecided {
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

fn save(root: &Path, slug: &str, issues: &[Value], text_sha256: &str) {
    let dir = root.join("state").join("axis");
    let _ = fs::create_dir_all(&dir);
    let data = json!({
        "schema": "grammar-report/v2",
        "slug": slug,
        "text_sha256": text_sha256,
        "issues": issues
    });
    let path = state_path(root, slug);
    if let Ok(text) = serde_json::to_string_pretty(&data) {
        let _ = fs::write(path, text + "\n");
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest.iter() {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

const VERDICT_VALUES: [&str; 5] = ["pass", "fixed", "waived", "false-positive", "not-applicable"];

fn gate(root: &Path, slug: &str, issues: &[Issue], text_sha256: &str) -> Vec<String> {
    let path = state_path(root, slug);
    let Some(text) = axis::read_doc(&path) else {
        return vec!["报告缺失：先跑 --init".to_string()];
    };
    let Ok(saved) = serde_json::from_str::<Value>(&text) else {
        return vec!["报告缺失：先跑 --init".to_string()];
    };
    let mut probs = Vec::new();
    let saved_hash = saved.get("text_sha256").and_then(|v| v.as_str()).unwrap_or("");
    if saved_hash.is_empty() {
        probs.push("报告缺 text_sha256（schema v2）：重跑 --init".to_string());
    } else if saved_hash != text_sha256 {
        probs.push("报告过期：正文 text_sha256 已变化，重跑 --init 并复核".to_string());
    }
    let saved_issues = saved
        .get("issues")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut saved_keys = BTreeSet::new();
    for it in &saved_issues {
        let rule = it.get("rule").and_then(|v| v.as_str()).unwrap_or("");
        let line = it.get("line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let detail = it.get("detail").and_then(|v| v.as_str()).unwrap_or("");
        saved_keys.insert((rule.to_string(), line, detail.to_string()));
        let verdict = it.get("verdict").and_then(|v| v.as_str()).unwrap_or("");
        if verdict.is_empty() || verdict == "pending" {
            probs.push(format!("{rule}@{line} 未处置"));
            continue;
        }
        if !VERDICT_VALUES.contains(&verdict) {
            probs.push(format!("{rule}@{line} verdict 非法：{verdict}"));
            continue;
        }
        if matches!(verdict, "fixed" | "waived" | "false-positive") {
            let reviewer = it.get("reviewer").and_then(|v| v.as_str()).unwrap_or("");
            let evidence = it.get("evidence").and_then(|v| v.as_str()).unwrap_or("");
            if reviewer.trim().is_empty() || evidence.trim().is_empty() {
                probs.push(format!("{rule}@{line} 缺 reviewer／evidence（verdict={verdict}）"));
            }
        }
    }
    let current_keys: BTreeSet<(String, usize, String)> = issues
        .iter()
        .map(|it| (it.rule.to_string(), it.line, it.detail.clone()))
        .collect();
    if saved_keys != current_keys {
        probs.push(format!(
            "报告过期：issue 集合与重扫不一致（报告 {} 条／当前 {} 条）",
            saved_keys.len(),
            current_keys.len()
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
    if targets.is_empty() {
        let msg = if paths.is_some() {
            "需要路径或 --all"
        } else {
            "没有可检查的 Markdown 目标（zh/ 缺失或为空）"
        };
        return Envelope::new("audit.grammar", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error("E_INPUT", msg)]);
    }
    let (undecided, deprecated) = match load_ja_lexicon(root) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("audit.grammar", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_DATA", err)]);
        }
    };
    let scanned: Vec<(String, Vec<Issue>, String, String)> = targets
        .par_iter()
        .map(|p| {
            let rel = p
                .strip_prefix(root)
                .map(|x| x.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| p.to_string_lossy().replace('\\', "/"));
            let (slug, issues) = scan(p, &rel, &undecided, &deprecated);
            let hash = fs::read(p).map(|b| sha256_hex(&b)).unwrap_or_default();
            (slug, issues, rel, hash)
        })
        .collect();
    let mut files = Vec::new();
    let mut problems = Vec::new();
    for (slug, issues, rel, text_sha256) in scanned {
        if init {
            let path = state_path(root, &slug);
            let old_text = axis::read_doc(&path);
            let mut old: BTreeMap<(String, usize, String), Value> = BTreeMap::new();
            if let Some(text) = old_text
                && let Ok(v) = serde_json::from_str::<Value>(&text)
            {
                for it in v.get("issues").and_then(|x| x.as_array()).into_iter().flatten() {
                    let k = (
                        it.get("rule").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        it.get("line").and_then(|x| x.as_u64()).unwrap_or(0) as usize,
                        it.get("detail").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    );
                    old.insert(k, it.clone());
                }
            }
            let mut vals: Vec<Value> = issues
                .iter()
                .map(|it| serde_json::to_value(it).unwrap_or_else(|_| json!({})))
                .collect();
            for val in &mut vals {
                let k = (
                    val.get("rule").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    val.get("line").and_then(|x| x.as_u64()).unwrap_or(0) as usize,
                    val.get("detail").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                );
                if let Some(oldv) = old.get(&k)
                    && let Some(obj) = val.as_object_mut()
                {
                    for field in ["verdict", "reviewer", "evidence"] {
                        if let Some(v) = oldv.get(field) {
                            obj.insert(field.to_string(), v.clone());
                        }
                    }
                }
            }
            save(root, &slug, &vals, &text_sha256);
        }
        let probs = if gate_flag {
            gate(root, &slug, &issues, &text_sha256)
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
    if let Some(out) = out
        && let Ok(text) = serde_json::to_string_pretty(&report)
    {
        let _ = fs::write(root.join(out), text + "\n");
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
        let (_slug, issues) = scan(&p, "sample.md", &[], &[]);
        let _ = std::fs::remove_dir_all(&root);
        issues.into_iter().map(|i| i.rule).collect()
    }

    #[test]
    fn g7_mismatched_conjunction_flagged() {
        assert!(rules("g7", "# 样本\n\n他不但没有反对，反而全力支持。\n").contains(&"G-7"));
    }

    #[test]
    fn g7_clean_sentence_not_flagged() {
        assert!(!rules("g7-clean", "# 样本\n\n无论天气如何，他都坚持出门。\n").contains(&"G-7"));
        assert!(!rules("g7-wulun-ye", "# 样本\n\n无论天气如何，他也坚持出门。\n").contains(&"G-7"));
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

    fn gate_root(tag: &str) -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("sep-grammar-gate-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let p = root.join("sample.md");
        std::fs::write(&p, "# 样本\n\n他不但没有反对，反而全力支持。\n").unwrap();
        (root, p)
    }

    fn write_lexicon(root: &Path, content: &str) {
        let dir = root.join("tools").join("data");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ja-loanwords.json"), content).unwrap();
    }

    fn pass_values(issues: &[Issue]) -> Vec<Value> {
        issues
            .iter()
            .map(|it| {
                let mut v = serde_json::to_value(it).unwrap();
                v["verdict"] = json!("pass");
                v
            })
            .collect()
    }

    #[test]
    fn gate_accepts_valid_pass_report() {
        let (root, p) = gate_root("valid");
        let (slug, issues) = scan(&p, "sample.md", &[], &[]);
        let hash = sha256_hex(&fs::read(&p).unwrap());
        save(&root, &slug, &pass_values(&issues), &hash);
        assert!(gate(&root, &slug, &issues, &hash).is_empty());
    }

    #[test]
    fn gate_rejects_non_enum_verdict() {
        let (root, p) = gate_root("bad-verdict");
        let (slug, issues) = scan(&p, "sample.md", &[], &[]);
        let hash = sha256_hex(&fs::read(&p).unwrap());
        let mut vals = pass_values(&issues);
        if let Some(v) = vals.first_mut() {
            v["verdict"] = json!("ok");
        }
        save(&root, &slug, &vals, &hash);
        let probs = gate(&root, &slug, &issues, &hash);
        assert!(probs.iter().any(|p| p.contains("verdict 非法")), "{probs:?}");
    }

    #[test]
    fn gate_rejects_fixed_without_evidence() {
        let (root, p) = gate_root("missing-evidence");
        let (slug, issues) = scan(&p, "sample.md", &[], &[]);
        let hash = sha256_hex(&fs::read(&p).unwrap());
        let mut vals = pass_values(&issues);
        if let Some(v) = vals.first_mut() {
            v["verdict"] = json!("fixed");
        }
        save(&root, &slug, &vals, &hash);
        let probs = gate(&root, &slug, &issues, &hash);
        assert!(probs.iter().any(|p| p.contains("缺 reviewer")), "{probs:?}");
    }

    #[test]
    fn gate_rejects_hash_mismatch_and_stale_set() {
        let (root, p) = gate_root("stale");
        let (slug, issues) = scan(&p, "sample.md", &[], &[]);
        let hash = sha256_hex(&fs::read(&p).unwrap());
        save(&root, &slug, &pass_values(&issues), "deadbeef");
        let probs = gate(&root, &slug, &issues, &hash);
        assert!(probs.iter().any(|p| p.contains("text_sha256")), "{probs:?}");
        save(&root, &slug, &[], &hash);
        let probs = gate(&root, &slug, &issues, &hash);
        assert!(probs.iter().any(|p| p.contains("issue 集合")), "{probs:?}");
    }

    #[test]
    fn empty_all_targets_is_not_green() {
        // A-17 回归：无 zh/ 可扫目标时 --all 曾以空 files／空 problems 判绿。
        let root = std::env::temp_dir().join(format!("sep-grammar-empty-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let env = run(&root, None, false, false, None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_INPUT"), "{:?}", env.errors);
        let no_paths: [String; 0] = [];
        let env = run(&root, Some(&no_paths), false, false, None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_or_invalid_ja_lexicon_is_explicit_error() {
        // A-18 回归：词表缺失／损坏曾静默回落空表，G-18/G-19 两条规则随之隐形失效。
        let root = std::env::temp_dir().join(format!("sep-grammar-ja-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("zh").join("a")).unwrap();
        std::fs::write(root.join("zh/a/test.md"), "# 样本\n\n这里出现违和感一词。\n").unwrap();
        let paths = vec!["zh/a/test.md".to_string()];
        let env = run(&root, Some(&paths), false, false, None);
        assert_eq!(
            env.exit_code, EXIT_DATA_ERROR,
            "缺词表不得静默关闭 G-18/G-19：{:?}",
            env.errors
        );
        assert!(env.errors.iter().any(|e| e.code == "E_DATA"), "{:?}", env.errors);
        write_lexicon(&root, "{not json");
        let env = run(&root, Some(&paths), false, false, None);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "坏 JSON 词表应报数据错误");
        assert!(env.errors.iter().any(|e| e.code == "E_DATA"), "{:?}", env.errors);
        write_lexicon(&root, r#"{"undecided": ["违和感"], "deprecated": []}"#);
        let env = run(&root, Some(&paths), false, false, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(
            env.data["files"][0]["by_rule"]["G-19"].as_u64(),
            Some(1),
            "词表有效时 G-19 应照常命中：{}",
            env.data
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
