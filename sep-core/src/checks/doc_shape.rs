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

fn sorted_names(dir: &Path) -> Result<Vec<String>, String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("读目录 {} 失败：{e}", dir.display()))?;
    let mut names = Vec::new();
    for entry in rd {
        let entry = entry.map_err(|e| format!("读目录项 {} 失败：{e}", dir.display()))?;
        if let Ok(name) = entry.file_name().into_string() {
            names.push(name);
        }
    }
    names.sort();
    Ok(names)
}

fn check_specs(root: &Path) -> Vec<Value> {
    let mut issues = Vec::new();
    let specs = root.join("specs");
    if !specs.is_dir() {
        issues.push(json!({"path": specs.to_string_lossy(), "rule": "specs-dir", "detail": "specs/ 缺失或不可读"}));
        return issues;
    }
    let names = match sorted_names(&specs) {
        Ok(v) => v,
        Err(err) => {
            issues.push(json!({"path": specs.to_string_lossy(), "rule": "specs-unreadable", "detail": err}));
            return issues;
        }
    };
    for name in names {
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

fn config_invalid(path: &Path, detail: impl Into<String>) -> Value {
    json!({
        "path": path.to_string_lossy(),
        "rule": "config-invalid",
        "detail": detail.into(),
    })
}

fn rel_problem(root: &Path, field: &str, rel: &str, problems: &mut Vec<String>) {
    if rel.is_empty() {
        return;
    }
    if Path::new(rel).is_absolute() || rel.split(['/', '\\']).any(|p| p == "..") {
        problems.push(format!("{field}={rel} 越界"));
    } else if !root.join(rel).exists() {
        problems.push(format!("{field}={rel} 不存在"));
    }
}

/// 按 `criteria_carrier` 的 kind 与路径解析承载体（ADR-0126：Python 面已清零，不再回退 tools/*.py）。
fn carrier_problem(root: &Path, key: &str, spec: Option<&Value>) -> Option<String> {
    let Some(spec) = spec else {
        return Some(format!("判据 {key} 未在 criteria_carrier 登记承载体"));
    };
    let Some(obj) = spec.as_object() else {
        return Some(format!("判据 {key} 的 criteria_carrier 登记应为对象"));
    };
    let s = |field: &str| obj.get(field).and_then(Value::as_str).unwrap_or("");
    let kind = s("kind");
    let mut problems: Vec<String> = Vec::new();
    match kind {
        "rust" => {
            let path = s("path");
            if path.is_empty() {
                problems.push("rust 承载体缺 path".to_string());
            } else {
                rel_problem(root, "path", path, &mut problems);
            }
        }
        "aggregate" => {
            let carrier = s("carrier");
            let workflow = s("workflow");
            if carrier.is_empty() && workflow.is_empty() {
                problems.push("aggregate 承载体缺 carrier/workflow".to_string());
            }
            rel_problem(root, "carrier", carrier, &mut problems);
            rel_problem(root, "workflow", workflow, &mut problems);
        }
        "external" => {
            let mut located = false;
            for field in ["config", "workflow", "path"] {
                let rel = s(field);
                if !rel.is_empty() {
                    located = true;
                    rel_problem(root, field, rel, &mut problems);
                }
            }
            if !located {
                problems.push("external 承载体缺 config/workflow/path".to_string());
            }
        }
        "axis" => {
            let path = s("path");
            let host = s("of");
            if path.is_empty() && host.is_empty() {
                problems.push("axis 承载体缺 path/of".to_string());
            }
            rel_problem(root, "path", path, &mut problems);
        }
        "manual" => {}
        "" => problems.push("承载体登记缺 kind".to_string()),
        other => problems.push(format!("未知承载体 kind={other}")),
    }
    if problems.is_empty() {
        None
    } else {
        Some(format!("判据 {key} 承载体不可解析：{}", problems.join("；")))
    }
}

fn check_rule_scope(root: &Path) -> Vec<Value> {
    let mut issues = Vec::new();
    let rules = root.join("rules");
    if !rules.is_dir() {
        issues.push(config_invalid(&rules, "rules/ 目录缺失"));
        return issues;
    }
    let names = match sorted_names(&rules) {
        Ok(v) => v,
        Err(err) => {
            issues.push(json!({"path": rules.to_string_lossy(), "rule": "rules-unreadable", "detail": err}));
            return issues;
        }
    };
    for name in names {
        if !RULE_FILE_RE.is_match(&name) {
            continue;
        }
        let p = rules.join(&name);
        let Ok(text) = std::fs::read_to_string(&p) else {
            issues.push(json!({"path": p.to_string_lossy(), "rule": "rule-unreadable", "detail": "规则文件不可读"}));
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
    let text = match std::fs::read_to_string(&pj) {
        Ok(v) => v,
        Err(e) => {
            issues.push(config_invalid(&pj, format!("读 pipeline.json 失败: {e}")));
            return issues;
        }
    };
    let pipe: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            issues.push(config_invalid(&pj, format!("pipeline.json 非法 JSON: {e}")));
            return issues;
        }
    };
    if !pipe.is_object() {
        issues.push(config_invalid(&pj, "pipeline.json 顶层应为对象"));
        return issues;
    }
    let Some(nodes) = pipe.get("nodes").and_then(|v| v.as_array()) else {
        issues.push(config_invalid(&pj, "pipeline.json 缺 nodes 数组"));
        return issues;
    };
    let Some(owner_map) = pipe.get("criteria_owner").and_then(|v| v.as_object()) else {
        issues.push(config_invalid(&pj, "pipeline.json 缺 criteria_owner 对象"));
        return issues;
    };
    let Some(carrier_map) = pipe.get("criteria_carrier").and_then(|v| v.as_object()) else {
        issues.push(config_invalid(&pj, "pipeline.json 缺 criteria_carrier 对象"));
        return issues;
    };
    let owner: BTreeMap<String, Value> = owner_map.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    let carrier: BTreeMap<String, Value> = carrier_map.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    let mut used: BTreeSet<String> = BTreeSet::new();
    for node in nodes {
        let Some(node) = node.as_object() else {
            issues.push(config_invalid(&pj, "nodes 元素应为对象"));
            continue;
        };
        let Some(id) = node.get("id").and_then(|v| v.as_str()) else {
            issues.push(config_invalid(&pj, "节点缺 id 字符串"));
            continue;
        };
        let Some(criteria) = node.get("criteria").and_then(|v| v.as_array()) else {
            issues.push(config_invalid(&pj, format!("节点 {id} 缺 criteria 数组")));
            continue;
        };
        for c in criteria {
            let Some(key) = c.as_str() else {
                issues.push(config_invalid(&pj, format!("节点 {id} criteria 元素应为字符串")));
                continue;
            };
            used.insert(key.to_string());
            if !owner.contains_key(key) {
                issues.push(json!({
                    "path": pj.to_string_lossy(),
                    "rule": "owner-missing",
                    "detail": format!("节点 {id} 判据 {key} 无 criteria_owner"),
                }));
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
        if let Some(detail) = carrier_problem(root, key, carrier.get(key)) {
            issues.push(json!({
                "path": pj.to_string_lossy(),
                "rule": "carrier-missing",
                "detail": detail,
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
        put(&root.join("sep-core/src/checks/check_a.rs"), "// carrier\n");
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
        let root = scope_root(
            "scope-clean",
            false,
            &["check_a"],
            r#"{"check_a":["n1"]}"#,
            r#"{"check_a":{"kind":"rust","path":"sep-core/src/checks/check_a.rs"}}"#,
        );
        assert!(check_rule_scope(&root).is_empty(), "{:?}", check_rule_scope(&root));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rule_scope_hand_scope_rejected() {
        let root = scope_root(
            "scope-hand",
            true,
            &["check_a"],
            r#"{"check_a":["n1"]}"#,
            r#"{"check_a":{"kind":"rust","path":"sep-core/src/checks/check_a.rs"}}"#,
        );
        assert!(rules(&check_rule_scope(&root)).contains(&"hand-scope".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rule_scope_owner_missing_rejected() {
        let root = scope_root(
            "scope-owner",
            false,
            &["check_a"],
            "{}",
            r#"{"check_a":{"kind":"rust","path":"sep-core/src/checks/check_a.rs"}}"#,
        );
        assert!(rules(&check_rule_scope(&root)).contains(&"owner-missing".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rule_scope_carrier_missing_rejected() {
        let root = scope_root("scope-carrier", false, &["check_b"], r#"{"check_b":["n1"]}"#, "{}");
        let issues = check_rule_scope(&root);
        assert!(rules(&issues).contains(&"carrier-missing".to_string()));
        let detail = issues
            .iter()
            .find(|i| i["rule"] == "carrier-missing")
            .and_then(|i| i["detail"].as_str())
            .unwrap_or("");
        assert!(detail.contains("criteria_carrier"), "{detail}");
        assert!(!detail.contains(".py") && !detail.contains("tools/"), "{detail}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rule_scope_carrier_rust_path_missing_rejected() {
        let root = scope_root(
            "scope-rust-missing",
            false,
            &["check_a"],
            r#"{"check_a":["n1"]}"#,
            r#"{"check_a":{"kind":"rust","path":"sep-core/src/checks/missing.rs"}}"#,
        );
        let issues = check_rule_scope(&root);
        assert!(rules(&issues).contains(&"carrier-missing".to_string()), "{issues:?}");
        let detail = issues
            .iter()
            .find(|i| i["rule"] == "carrier-missing")
            .and_then(|i| i["detail"].as_str())
            .unwrap_or("");
        assert!(detail.contains("missing.rs"), "{detail}");
        assert!(!detail.contains(".py") && !detail.contains("tools/"), "{detail}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rule_scope_carrier_rust_path_traversal_rejected() {
        let root = scope_root(
            "scope-rust-escape",
            false,
            &["check_a"],
            r#"{"check_a":["n1"]}"#,
            r#"{"check_a":{"kind":"rust","path":"../Cargo.toml"}}"#,
        );
        let issues = check_rule_scope(&root);
        let detail = issues
            .iter()
            .find(|i| i["rule"] == "carrier-missing")
            .and_then(|i| i["detail"].as_str())
            .unwrap_or("");
        assert!(detail.contains("越界"), "{detail}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rule_scope_carrier_exception_ok() {
        let root = scope_root(
            "scope-ext",
            false,
            &["ext"],
            r#"{"ext":["n1"]}"#,
            r#"{"ext":{"kind":"external","workflow":".github/workflows/x.yml"}}"#,
        );
        put(&root.join(".github/workflows/x.yml"), "name: x\n");
        assert!(check_rule_scope(&root).is_empty(), "{:?}", check_rule_scope(&root));
        let _ = std::fs::remove_dir_all(&root);

        let root = scope_root(
            "scope-external-missing",
            false,
            &["ext"],
            r#"{"ext":["n1"]}"#,
            r#"{"ext":{"kind":"external","workflow":".github/workflows/none.yml"}}"#,
        );
        assert!(rules(&check_rule_scope(&root)).contains(&"carrier-missing".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rule_scope_manual_carrier_ok() {
        let root = scope_root(
            "scope-manual",
            false,
            &["ext"],
            r#"{"ext":["n1"]}"#,
            r#"{"ext":{"kind":"manual"}}"#,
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
            r#"{"check_a":{"kind":"rust","path":"sep-core/src/checks/check_a.rs"},"check_c":{"kind":"manual"}}"#,
        );
        assert!(rules(&check_rule_scope(&root)).contains(&"orphan-owner".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn corrupt_or_missing_pipeline_is_config_invalid_not_silent_green() {
        let root = scope_root("scope-missing", false, &["check_a"], r#"{"check_a":["n1"]}"#, "{}");
        std::fs::remove_file(root.join("rules/pipeline.json")).unwrap();
        assert!(rules(&check_rule_scope(&root)).contains(&"config-invalid".to_string()));
        assert_eq!(run(&root).exit_code, EXIT_VIOLATION);
        let _ = std::fs::remove_dir_all(&root);

        let root = scope_root("scope-corrupt", false, &["check_a"], r#"{"check_a":["n1"]}"#, "{}");
        std::fs::write(root.join("rules/pipeline.json"), "{truncated").unwrap();
        assert!(rules(&check_rule_scope(&root)).contains(&"config-invalid".to_string()));
        let _ = std::fs::remove_dir_all(&root);

        let root = scope_root("scope-no-owner", false, &["check_a"], r#"{"check_a":["n1"]}"#, "{}");
        std::fs::write(
            root.join("rules/pipeline.json"),
            r#"{"nodes":[{"id":"n1","criteria":["check_a"]}],"criteria_carrier":{}}"#,
        )
        .unwrap();
        assert!(rules(&check_rule_scope(&root)).contains(&"config-invalid".to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }
}
