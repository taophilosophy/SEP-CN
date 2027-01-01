//! 目录布局一致性（自 `tools/check_layout.py` 迁移，ADR-0067）。
//!
//! `rules/layout.json` 为唯一事实源，四谓词：L1 根目录 ⊆ 声明；L2 rules/01
//! 职责表 ≡ 声明；L3 已跟踪容器有 index 或豁免；L4 specs 子项准入。
//! 判官只读。

use crate::{EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

static BACKTICK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`([^`]+)`").unwrap());
static NNN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{3}-").unwrap());
static JSON_EXT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\.(json|jsonl)$").unwrap());

fn load_layout(root: &Path) -> Result<Value, String> {
    let p = root.join("rules").join("layout.json");
    let text = std::fs::read_to_string(&p).map_err(|e| format!("读 {} 失败: {e}", p.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} 非法 JSON: {e}", p.display()))
}

fn declared_paths(layout: &Value) -> BTreeSet<String> {
    layout["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e["path"].as_str())
        .filter_map(|p| p.split('/').next())
        .map(|s| s.to_string())
        .collect()
}

fn normalize_table_cell(cell: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for c in BACKTICK_RE.captures_iter(cell) {
        let token = c
            .get(1)
            .map_or("", |m| m.as_str())
            .replace("~~", "")
            .trim()
            .trim_end_matches('/')
            .to_string();
        if token.is_empty() {
            continue;
        }
        let head = token.split('/').next().unwrap_or("");
        if head.starts_with('<') {
            out.insert(format!("{}>", head.split('>').next().unwrap_or("")));
        }
        out.insert(head.to_string());
    }
    out
}

fn table_paths(root: &Path) -> Result<BTreeSet<String>, String> {
    let p = root.join("rules").join("01-repository-structure.md");
    let text = std::fs::read_to_string(&p).map_err(|e| format!("读 {} 失败: {e}", p.display()))?;
    let mut paths = BTreeSet::new();
    let mut in_section = false;
    for line in text.lines() {
        if line.starts_with("## ") {
            in_section = line.contains("目录职责");
            continue;
        }
        if !in_section || !line.starts_with('|') {
            continue;
        }
        let cell = line.split('|').nth(1).unwrap_or("");
        if !cell.contains('`') {
            continue;
        }
        paths.extend(normalize_table_cell(cell));
    }
    if paths.remove("<letter>") {
        for c in "abcdefghijklmnopqrstuvwxyz1".chars() {
            paths.insert(c.to_string());
        }
    }
    Ok(paths)
}

fn check_l1(root: &Path, declared: &BTreeSet<String>) -> Result<Vec<String>, String> {
    let rd = std::fs::read_dir(root).map_err(|e| format!("读根目录失败：{e}"))?;
    let mut out = Vec::new();
    for entry in rd {
        let entry = entry.map_err(|e| format!("遍历根目录失败：{e}"))?;
        let Some(name) = entry.file_name().into_string().ok() else {
            return Err(format!("根目录条目名非 UTF-8：{}", entry.path().display()));
        };
        if !declared.contains(&name) {
            out.push(name);
        }
    }
    out.sort();
    Ok(out)
}

fn check_l3(root: &Path, layout: &Value) -> Vec<Value> {
    let mut bad = Vec::new();
    for e in layout["entries"].as_array().into_iter().flatten() {
        let path = e["path"].as_str().unwrap_or("");
        let tracked = e["tracked"].as_bool().unwrap_or(false);
        let full = root.join(path.replace('/', std::path::MAIN_SEPARATOR_STR));
        if !tracked || !full.is_dir() {
            continue;
        }
        let exempt = e["index_exempt"].as_bool().unwrap_or(false)
            || e["index_exempt"].as_str().map(|s| !s.is_empty()).unwrap_or(false);
        if exempt {
            continue;
        }
        let idx = e["index"].as_str().unwrap_or("");
        if idx.is_empty() || !root.join(idx).exists() {
            bad.push(json!([path, if idx.is_empty() { "（未登记 index）" } else { idx }]));
        }
    }
    bad
}

fn check_l4(root: &Path, layout: &Value) -> (Vec<Value>, Vec<Value>) {
    let spec = &layout["specs_container"];
    let known: BTreeSet<String> = spec["known_subdirs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(|s| s.to_string()))
        .collect();
    let forbidden: BTreeSet<String> = spec["forbidden_subdirs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(|s| s.to_string()))
        .collect();
    let mut legacy: std::collections::BTreeMap<String, Value> = std::collections::BTreeMap::new();
    for x in spec["legacy_exceptions"].as_array().into_iter().flatten() {
        if let Some(p) = x["path"].as_str() {
            legacy.insert(p.to_string(), x.clone());
        }
    }
    let deny_root_json = spec["root_json_policy"].as_str() == Some("deny");
    let required: Vec<String> = spec["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(|s| s.to_string()))
        .collect();
    let pairs: Vec<(String, String)> = spec["exclusive_pairs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| {
            let a = p.as_array()?;
            Some((a.first()?.as_str()?.to_string(), a.get(1)?.as_str()?.to_string()))
        })
        .collect();
    let base = root.join("specs");
    let mut hard: Vec<Value> = Vec::new();
    let mut warn: Vec<Value> = Vec::new();
    let Ok(rd) = std::fs::read_dir(&base) else {
        hard.push(json!(["specs/", "目录不可读"]));
        return (hard, warn);
    };
    let mut names: Vec<String> = Vec::new();
    for entry in rd {
        match entry {
            Ok(entry) => match entry.file_name().into_string() {
                Ok(name) => names.push(name),
                Err(raw) => hard.push(json!(["specs/", format!("条目名非 UTF-8：{}", raw.to_string_lossy())])),
            },
            Err(e) => hard.push(json!(["specs/", format!("目录项不可读：{e}")])),
        }
    }
    names.sort();
    for name in names {
        let full = base.join(&name);
        if !full.is_dir() {
            continue;
        }
        let rel = format!("specs/{name}");
        if !NNN_RE.is_match(&name) {
            hard.push(json!([rel, "目录名不符 <NNN>-<slug>"]));
            continue;
        }
        let (dirs, files): (BTreeSet<String>, BTreeSet<String>) = match std::fs::read_dir(&full) {
            Ok(rd) => {
                let mut dirs = BTreeSet::new();
                let mut files = BTreeSet::new();
                for entry in rd {
                    match entry {
                        Ok(e) => {
                            let n = e.file_name().to_string_lossy().to_string();
                            if e.path().is_dir() {
                                dirs.insert(n);
                            } else {
                                files.insert(n);
                            }
                        }
                        Err(err) => {
                            hard.push(json!([rel, format!("目录项不可读：{err}")]));
                        }
                    }
                }
                (dirs, files)
            }
            Err(e) => {
                hard.push(json!([rel, format!("子目录不可读：{e}")]));
                continue;
            }
        };
        let exc = legacy.get(&rel);
        for c in dirs.intersection(&forbidden) {
            hard.push(json!([format!("{rel}/{c}"), "禁止子目录"]));
        }
        for c in dirs.difference(&known).filter(|c| !forbidden.contains(*c)) {
            warn.push(json!([format!("{rel}/{c}"), "未知子目录（未登记 known_subdirs）"]));
        }
        let allow_missing = exc.and_then(|x| x["allow_missing_spec"].as_bool()).unwrap_or(false);
        if let Some(req) = required.first()
            && !files.contains(req)
            && !allow_missing
        {
            hard.push(json!([rel, format!("缺 {req}")]));
        }
        if deny_root_json {
            let allow_root = exc.and_then(|x| x["allow_root_json"].as_bool()).unwrap_or(false);
            if !allow_root {
                let allow_files: BTreeSet<String> = exc
                    .and_then(|x| x["allow_root_json_files"].as_array())
                    .into_iter()
                    .flatten()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect();
                for f in &files {
                    if JSON_EXT_RE.is_match(f) && !allow_files.contains(f) {
                        hard.push(json!([format!("{rel}/{f}"), "规格根不得放 JSON（归 results/）"]));
                    }
                }
            }
        }
        let children: BTreeSet<String> = dirs.iter().chain(files.iter()).cloned().collect();
        for (a, b) in &pairs {
            if children.contains(a) && children.contains(b) {
                hard.push(json!([rel, format!("并存：{a} 与 {b}")]));
            }
        }
    }
    (hard, warn)
}

fn check_l2(declared: &BTreeSet<String>, table: &BTreeSet<String>) -> (Vec<String>, Vec<String>) {
    (
        declared.difference(table).cloned().collect(),
        table.difference(declared).cloned().collect(),
    )
}

pub fn run(root: &Path) -> Envelope {
    let layout = match load_layout(root) {
        Ok(v) => v,
        Err(err) => return err_env(err),
    };
    let declared = declared_paths(&layout);
    let table = match table_paths(root) {
        Ok(v) => v,
        Err(err) => return err_env(err),
    };
    let l1 = match check_l1(root, &declared) {
        Ok(v) => v,
        Err(err) => return err_env(err),
    };
    let (l2_missing, l2_extra) = check_l2(&declared, &table);
    let l3 = check_l3(root, &layout);
    let (l4, l4_warn) = check_l4(root, &layout);
    let hard = !l1.is_empty() || !l2_missing.is_empty() || !l2_extra.is_empty() || !l3.is_empty() || !l4.is_empty();
    let code = if hard { EXIT_VIOLATION } else { EXIT_OK };
    Envelope::new("check.layout", code).with_data(json!({
        "declared": declared.len(),
        "L1_undeclared": l1,
        "L2_missing_in_table": l2_missing,
        "L2_extra_in_table": l2_extra,
        "L3_no_index": l3,
        "L4_specs_violation": l4,
        "L4_specs_warning": l4_warn,
        "ok": !hard,
    }))
}

fn err_env(msg: String) -> Envelope {
    Envelope::new("check.layout", crate::EXIT_DATA_ERROR).with_errors(vec![crate::Diagnostic::error("E_LAYOUT", msg)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(cell: &str) -> Vec<String> {
        normalize_table_cell(cell).into_iter().collect()
    }

    // 073-A3.1：对齐 `test_check_layout.py` 的表单元解析组。

    #[test]
    fn cell_single_path() {
        assert_eq!(set("| `zh/` |"), vec!["zh"]);
    }

    #[test]
    fn cell_multi_path() {
        assert_eq!(set("| `zh/`、`en/` |"), vec!["en", "zh"]);
    }

    #[test]
    fn cell_letter_placeholder() {
        assert_eq!(set("| `<letter>/` |"), vec!["<letter>"]);
    }

    #[test]
    fn cell_nested_takes_head() {
        assert_eq!(set("| `zh/a/b/` |"), vec!["zh"]);
    }

    #[test]
    fn l1_flags_undeclared_top_level() {
        let root = std::env::temp_dir().join(format!("sep-layout-l1-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("zh")).unwrap();
        std::fs::create_dir_all(root.join("extra")).unwrap();
        let declared: std::collections::BTreeSet<String> = ["zh".to_string()].into_iter().collect();
        let bad = check_l1(&root, &declared).expect("根目录可读");
        assert_eq!(bad, vec!["extra".to_string()]);
        let _ = std::fs::remove_dir_all(&root);
    }

    fn repo_layout() -> Value {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap_or(Path::new("."));
        load_layout(repo).expect("读仓库 layout.json 失败")
    }

    fn temp(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("sep-layout-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    fn mk_spec(root: &Path, name: &str, children: &[&str]) {
        let d = root.join("specs").join(name);
        std::fs::create_dir_all(&d).unwrap();
        for c in children {
            let p = d.join(c);
            if c.ends_with('/') {
                std::fs::create_dir_all(p).unwrap();
            } else {
                std::fs::write(p, "").unwrap();
            }
        }
    }

    #[test]
    fn declared_paths_cover_containers() {
        let declared = declared_paths(&repo_layout());
        for p in ["rules", "specs", "en", "html", "zh", ".github", "AGENTS.md"] {
            assert!(declared.contains(p), "{p} 未声明");
        }
        for c in "abcdefghijklmnopqrstuvwxyz1".chars() {
            assert!(!declared.contains(&c.to_string()));
        }
    }

    #[test]
    fn l2_identical_and_missing_extra() {
        let a: BTreeSet<String> = ["rules".into(), "specs".into()].into_iter().collect();
        assert_eq!(check_l2(&a, &a), (Vec::new(), Vec::new()));
        let b: BTreeSet<String> = ["rules".into(), "tools".into()].into_iter().collect();
        assert_eq!(check_l2(&a, &b), (vec!["specs".to_string()], vec!["tools".to_string()]));
    }

    #[test]
    fn l4_canonical_passes() {
        let root = temp("l4-canon");
        mk_spec(&root, "001-demo", &["spec.md", "bin/", "results/", "notes.md"]);
        let (hard, warn) = check_l4(&root, &repo_layout());
        assert!(hard.is_empty(), "{hard:?}");
        assert!(warn.is_empty(), "{warn:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn l4_missing_spec_flagged() {
        let root = temp("l4-nospec");
        mk_spec(&root, "001-demo", &["report.md"]);
        let (hard, _) = check_l4(&root, &repo_layout());
        assert!(hard.iter().any(|w| w.to_string().contains("缺 spec.md")), "{hard:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn l4_forbidden_tmp_flagged() {
        let root = temp("l4-tmp");
        mk_spec(&root, "001-demo", &["spec.md", "tmp/"]);
        let (hard, _) = check_l4(&root, &repo_layout());
        assert!(hard.iter().any(|w| w.to_string().contains("禁止子目录")), "{hard:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn l4_root_json_flagged_and_exception_allowed() {
        let root = temp("l4-json");
        mk_spec(&root, "001-demo", &["spec.md", "ledger.json"]);
        let (hard, _) = check_l4(&root, &repo_layout());
        assert!(
            hard.iter().any(|w| w.to_string().contains("规格根不得放 JSON")),
            "{hard:?}"
        );
        mk_spec(&root, "005-translation-campaign", &["spec.md", "ledger.json"]);
        let (hard, _) = check_l4(&root, &repo_layout());
        assert!(
            !hard
                .iter()
                .any(|w| w.to_string().contains("005-translation-campaign/ledger.json")),
            "{hard:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn l4_execution_log_pair_and_bad_dirname() {
        let root = temp("l4-pair");
        mk_spec(&root, "001-demo", &["spec.md", "execution-log.md", "execution-log/"]);
        let (hard, _) = check_l4(&root, &repo_layout());
        assert!(hard.iter().any(|w| w.to_string().contains("并存")), "{hard:?}");
        mk_spec(&root, "script", &["x.md"]);
        let (hard, _) = check_l4(&root, &repo_layout());
        assert!(hard.iter().any(|w| w.to_string().contains("目录名不符")), "{hard:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn l4_unknown_subdir_warns_only() {
        let root = temp("l4-warn");
        mk_spec(&root, "001-demo", &["spec.md", "weird/"]);
        let (hard, warn) = check_l4(&root, &repo_layout());
        assert!(hard.is_empty(), "{hard:?}");
        assert!(warn.iter().any(|w| w.to_string().contains("未知子目录")), "{warn:?}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
