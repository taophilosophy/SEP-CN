//! 文档形态与规则作用域机检（自 `tools/check_doc_shape.py` 迁移，ADR-0092）。
//!
//! 三查：specs 容器 spec／plan／tasks 三件形态；rules 头部禁手写 applies_to；
//! pipeline.json 的 criteria_owner 与承载体闭合。

use crate::{EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::LazyLock;

static SPEC_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{3}-").unwrap());
static RULE_FILE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^0\d-.*\.md$").unwrap());
static HAND_SCOPE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?mi)^\s*applies_to\s*:").unwrap());

fn sorted_names(dir: &Path) -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

fn check_specs(root: &Path) -> Vec<Value> {
    let mut issues = Vec::new();
    let specs = root.join("specs");
    if !specs.is_dir() {
        return issues;
    }
    for name in sorted_names(&specs) {
        let d = specs.join(&name);
        if !d.is_dir() || !SPEC_RE.is_match(&name) {
            continue;
        }
        let spec = d.join("spec.md").is_file();
        let plan = d.join("plan.md").is_file();
        let tasks = d.join("tasks.md").is_file();
        if !spec {
            issues.push(json!({
                "path": d.to_string_lossy(),
                "rule": "spec-missing",
                "detail": "规格容器缺 spec.md",
            }));
        }
        if tasks && !plan {
            issues.push(json!({
                "path": d.to_string_lossy(),
                "rule": "triple-incomplete",
                "detail": "有 tasks.md 则须有 plan.md（三件套）",
            }));
        }
    }
    issues
}

fn check_rule_scope(root: &Path) -> Vec<Value> {
    let mut issues = Vec::new();
    let rules = root.join("rules");
    if !rules.is_dir() {
        return issues;
    }
    for name in sorted_names(&rules) {
        if !RULE_FILE_RE.is_match(&name) {
            continue;
        }
        let p = rules.join(&name);
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        let head: String = text.lines().take(20).collect::<Vec<_>>().join("\n");
        if HAND_SCOPE_RE.is_match(&head) {
            issues.push(json!({
                "path": p.to_string_lossy(),
                "rule": "hand-scope",
                "detail": "规则头部手写 applies_to；作用域应由 pipeline.json 派生",
            }));
        }
    }
    let pj = rules.join("pipeline.json");
    if !pj.is_file() {
        return issues;
    }
    let Ok(text) = std::fs::read_to_string(&pj) else {
        return issues;
    };
    let Ok(pipe) = serde_json::from_str::<Value>(&text) else {
        return issues;
    };
    let owner: BTreeMap<String, Value> = pipe["criteria_owner"]
        .as_object()
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
        .unwrap_or_default();
    let carrier: BTreeSet<String> = pipe["criteria_carrier"]
        .as_object()
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    let mut used: BTreeSet<String> = BTreeSet::new();
    for node in pipe["nodes"].as_array().into_iter().flatten() {
        for c in node["criteria"].as_array().into_iter().flatten() {
            if let Some(key) = c.as_str() {
                used.insert(key.to_string());
                if !owner.contains_key(key) {
                    issues.push(json!({
                        "path": pj.to_string_lossy(),
                        "rule": "owner-missing",
                        "detail": format!(
                            "节点 {} 判据 {} 无 criteria_owner",
                            node["id"].as_str().unwrap_or(""),
                            key
                        ),
                    }));
                }
            }
        }
    }
    for key in owner.keys() {
        if key == "note" {
            continue;
        }
        if !used.contains(key) {
            issues.push(json!({
                "path": pj.to_string_lossy(),
                "rule": "orphan-owner",
                "detail": format!("criteria_owner 键 {key} 无节点引用"),
            }));
        }
        if carrier.contains(key) {
            continue;
        }
        if !root.join("tools").join(format!("{key}.py")).is_file() {
            issues.push(json!({
                "path": pj.to_string_lossy(),
                "rule": "carrier-missing",
                "detail": format!("判据 {key} 无承载体 tools/{key}.py 且不在 criteria_carrier"),
            }));
        }
    }
    issues
}

pub fn run(root: &Path) -> Envelope {
    let mut issues = check_specs(root);
    issues.extend(check_rule_scope(root));
    let code = if issues.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("check.doc-shape", code).with_data(json!({
        "root": root.to_string_lossy(),
        "issues": issues,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-docshape-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    fn put(path: &Path, text: &str) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, text).unwrap();
    }

    fn rules(issues: &[Value]) -> Vec<String> {
        issues
            .iter()
            .filter_map(|i| i["rule"].as_str().map(str::to_string))
            .collect()
    }

    #[test]
    fn spec_only_card_ok() {
        let root = temp("spec-only");
        put(&root.join("specs/001-card/spec.md"), "# 卡\n");
        assert!(check_specs(&root).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn plan_only_ok_and_full_triple_ok() {
        let root = temp("plan-full");
        put(&root.join("specs/002-plan/spec.md"), "# 卡\n");
        put(&root.join("specs/002-plan/plan.md"), "# 方案\n");
        for n in ["spec", "plan", "tasks"] {
            put(&root.join("specs/003-full").join(format!("{n}.md")), "# x\n");
        }
        assert!(check_specs(&root).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn tasks_without_plan_rejected() {
        let root = temp("tasks-no-plan");
        put(&root.join("specs/004-bad/spec.md"), "# 卡\n");
        put(&root.join("specs/004-bad/tasks.md"), "# 任务\n");
        assert!(rules(&check_specs(&root)).contains(&"triple-incomplete".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_spec_rejected() {
        let root = temp("no-spec");
        put(&root.join("specs/005-bad/plan.md"), "# 方案\n");
        assert!(rules(&check_specs(&root)).contains(&"spec-missing".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    fn scope_root(tag: &str, hand_scope: bool, criteria: &[&str], owner: &str, carrier: &str) -> PathBuf {
        let root = temp(tag);
        put(
            &root.join("rules/09-test.md"),
            if hand_scope { "applies_to: x\n" } else { "# 规则\n" },
        );
        put(&root.join("tools/check_a.py"), "# tool\n");
        let crit = serde_json::to_string(criteria).unwrap();
        put(
            &root.join("rules/pipeline.json"),
            &format!(
                "{{\"nodes\":[{{\"id\":\"n1\",\"criteria\":{crit}}}],\"criteria_owner\":{owner},\"criteria_carrier\":{carrier}}}"
            ),
        );
        root
    }

    #[test]
    fn rule_scope_clean_ok() {
        let root = scope_root("scope-clean", false, &["check_a"], r#"{"check_a":["n1"]}"#, "{}");
        assert!(check_rule_scope(&root).is_empty(), "{:?}", check_rule_scope(&root));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rule_scope_hand_scope_rejected() {
        let root = scope_root("scope-hand", true, &["check_a"], r#"{"check_a":["n1"]}"#, "{}");
        assert!(rules(&check_rule_scope(&root)).contains(&"hand-scope".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rule_scope_owner_missing_rejected() {
        let root = scope_root("scope-owner", false, &["check_a"], "{}", "{}");
        assert!(rules(&check_rule_scope(&root)).contains(&"owner-missing".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rule_scope_carrier_missing_rejected() {
        let root = scope_root("scope-carrier", false, &["check_b"], r#"{"check_b":["n1"]}"#, "{}");
        assert!(rules(&check_rule_scope(&root)).contains(&"carrier-missing".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rule_scope_carrier_exception_ok() {
        let root = scope_root(
            "scope-ext",
            false,
            &["ext"],
            r#"{"ext":["n1"]}"#,
            r#"{"ext":{"kind":"external"}}"#,
        );
        assert!(check_rule_scope(&root).is_empty(), "{:?}", check_rule_scope(&root));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rule_scope_orphan_owner_rejected() {
        let root = scope_root(
            "scope-orphan",
            false,
            &["check_a"],
            r#"{"check_a":["n1"],"check_c":["n9"]}"#,
            "{}",
        );
        assert!(rules(&check_rule_scope(&root)).contains(&"orphan-owner".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }
}
