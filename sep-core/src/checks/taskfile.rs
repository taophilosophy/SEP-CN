use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const BODY_MIN: usize = 50;

#[derive(Debug, Serialize)]
struct Violation {
    slug: String,
    rule: &'static str,
    state: String,
    file: String,
    cjk: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    journal: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

#[derive(Debug, Serialize)]
struct Report {
    total: usize,
    by_rule: BTreeMap<String, usize>,
    violations: Vec<Violation>,
}

fn body_cjk(text: &str) -> usize {
    // 去 HTML 注释（DOTALL 等价）
    let mut no_comments = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        no_comments.push_str(&rest[..start]);
        if let Some(end) = rest[start + 4..].find("-->") {
            rest = &rest[start + 4 + end + 3..];
        } else {
            rest = "";
            break;
        }
    }
    no_comments.push_str(rest);
    // 去掉第一条 `^#\s+.*$`（H1）
    let mut out = String::with_capacity(no_comments.len());
    let mut removed_h1 = false;
    for line in no_comments.split_inclusive('\n') {
        if !removed_h1 {
            let trimmed = line.trim_end_matches(['\n', '\r']);
            if trimmed.starts_with('#') && trimmed.chars().nth(1).is_some_and(|c| c.is_whitespace()) {
                removed_h1 = true;
                continue;
            }
        }
        out.push_str(line);
    }
    out.chars().filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c)).count()
}

fn iter_tasks(root: &Path) -> Result<Vec<serde_json::Value>, String> {
    let mut out = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<serde_json::Value>) -> Result<(), String> {
        let entries = fs::read_dir(dir).map_err(|e| format!("读取目录 {} 失败：{e}", dir.display()))?;
        let mut paths: Vec<PathBuf> = Vec::new();
        for ent in entries {
            paths.push(
                ent.map_err(|e| format!("读取目录项 {} 失败：{e}", dir.display()))?
                    .path(),
            );
        }
        paths.sort();
        for path in paths {
            if path.is_dir() {
                walk(&path, out)?;
            } else if path.extension().is_some_and(|ext| ext == "json") {
                // 任务目录内还存放词表/清单等非任务 JSON（无 slug/state）：合法 JSON
                // 按非任务文件跳过；读失败或非法 JSON 必须显式报错，不得静默漏检。
                let text = fs::read_to_string(&path).map_err(|e| format!("读取 {} 失败：{e}", path.display()))?;
                let value: serde_json::Value =
                    serde_json::from_str(&text).map_err(|e| format!("解析 {} 失败：{e}", path.display()))?;
                if value.get("slug").and_then(|v| v.as_str()).is_some()
                    && value.get("state").and_then(|v| v.as_str()).is_some()
                {
                    out.push(value);
                }
            }
        }
        Ok(())
    }
    walk(&root.join("tasks"), &mut out)?;
    Ok(out)
}

fn journal_passed(root: &Path, slug: &str) -> Option<Vec<String>> {
    let letter = slug.chars().next().filter(|c| c.is_alphanumeric()).unwrap_or('0');
    let path = root
        .join("journal")
        .join(letter.to_string())
        .join(format!("{slug}.ndjson"));
    let text = fs::read_to_string(&path).ok()?;
    let mut done = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(event) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if event.get("type").and_then(|v| v.as_str()) == Some("pass")
            && let Some(node) = event.get("node").and_then(|v| v.as_str())
            && !done.iter().any(|n| n == node)
        {
            done.push(node.to_string());
        }
    }
    done.sort();
    Some(done)
}

fn task_doc(task: &serde_json::Value) -> Option<String> {
    let doc = crate::task::zh_doc(task).or_else(|| {
        if task.get("kind").and_then(|v| v.as_str()) == Some("glossary-maintenance") {
            task.get("zh_doc")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        } else {
            None
        }
    })?;
    let doc = doc.trim().to_string();
    (!doc.is_empty()).then_some(doc)
}

fn non_doc_kind(kind: &str) -> bool {
    matches!(kind, "daily-check")
}

pub fn run(root: &Path, strict: bool) -> Envelope {
    let tasks_dir = root.join("tasks");
    if !tasks_dir.is_dir() {
        return Envelope::new("check.taskfile", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "tasks/ 缺失")]);
    }
    // 每份任务账独立核验（只读），并行后按 slug/rule 统一排序。
    let tasks = match iter_tasks(root) {
        Ok(t) => t,
        Err(err) => {
            return Envelope::new("check.taskfile", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_TASKS", err)]);
        }
    };
    let per_task: Vec<Vec<Violation>> = tasks
        .par_iter()
        .map(|task| {
            let mut violations = Vec::new();
            let slug = task["slug"].as_str().unwrap_or_default().to_string();
            let state = task["state"].as_str().unwrap_or_default().to_string();
            let kind = task.get("kind").and_then(|v| v.as_str()).unwrap_or_default();
            let zh_doc = match task_doc(task) {
                Some(doc) => doc,
                None => {
                    if !non_doc_kind(kind) {
                        violations.push(Violation {
                            slug,
                            rule: "zh-docs-missing",
                            state,
                            file: String::new(),
                            cjk: None,
                            journal: None,
                            detail: Some("任务缺 zh_docs（拒绝跳过 I1/I2 与版本钉；非文档 kind 须显式登记）".into()),
                        });
                    }
                    return violations;
                }
            };
            let fp = if Path::new(&zh_doc).is_absolute() {
                PathBuf::from(&zh_doc)
            } else {
                root.join(&zh_doc)
            };
            if kind == "glossary-maintenance" {
                if !fp.exists() {
                    violations.push(Violation {
                        slug,
                        rule: "maintenance-doc-missing",
                        state,
                        file: zh_doc,
                        cjk: None,
                        journal: None,
                        detail: None,
                    });
                }
                return violations;
            }
            let text = match fs::read_to_string(&fp) {
                Ok(t) => t,
                Err(err) => {
                    if !fp.exists() {
                        violations.push(Violation {
                            slug,
                            rule: "zh-doc-missing",
                            state,
                            file: zh_doc,
                            cjk: None,
                            journal: None,
                            detail: None,
                        });
                    } else {
                        violations.push(Violation {
                            slug,
                            rule: "unreadable",
                            state,
                            file: zh_doc,
                            cjk: None,
                            journal: None,
                            detail: Some(err.to_string()),
                        });
                    }
                    return violations;
                }
            };
            let n = body_cjk(&text);
            let passed = journal_passed(root, &slug);
            if state == "cleared" && n >= BODY_MIN {
                violations.push(Violation {
                    slug,
                    rule: "I1-cleared-but-bodied",
                    state,
                    file: zh_doc,
                    cjk: Some(n),
                    journal: passed,
                    detail: None,
                });
            } else if n >= BODY_MIN && passed.as_ref().is_none_or(|p| p.is_empty()) {
                violations.push(Violation {
                    slug,
                    rule: "I2-body-without-pass",
                    state,
                    file: zh_doc,
                    cjk: Some(n),
                    journal: passed,
                    detail: None,
                });
            }
            violations
        })
        .collect();
    let mut violations: Vec<Violation> = per_task.into_iter().flatten().collect();
    violations.sort_by(|a, b| a.slug.cmp(&b.slug).then(a.rule.cmp(b.rule)));
    let mut by_rule = BTreeMap::new();
    for v in &violations {
        *by_rule.entry(v.rule.to_string()).or_insert(0) += 1;
    }
    let total = violations.len();
    let report = Report {
        total,
        by_rule,
        violations,
    };
    let exit = if strict && total > 0 { EXIT_VIOLATION } else { EXIT_OK };
    let mut envelope =
        Envelope::new("check.taskfile", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if strict && total > 0 {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_TASKFILE", format!("{total} 项账实违例"))]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_cjk_ignores_h1_and_comments() {
        let text = "# 标题\n\n正文汉字六个。<!-- 注释里的汉字 -->\n";
        assert_eq!(body_cjk(text), 6);
    }

    #[test]
    fn body_cjk_counts_only_cjk() {
        assert_eq!(body_cjk("abc 汉字 def 两字"), 4);
    }

    // 073-A3.1：对齐 `test_check_taskfile_invariant.py` 的清账／过程记录不变量。

    fn temp(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-taskfile-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn mk(root: &Path, slug: &str, state: &str, cjk: usize, passes: &[&str], kind: &str, zh: bool) {
        let letter = &slug[..1];
        if zh {
            let p = root.join(letter).join(format!("{slug}.md"));
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            let body = format!("# 标题 Title (Author)\n\n{}\n", "学".repeat(cjk));
            fs::write(p, body).unwrap();
        }
        let task = json!({
            "slug": slug,
            "state": state,
            "kind": kind,
            "zh_docs": [format!("{letter}/{slug}.md")],
            "steps": [],
            "scope_files": [],
        });
        let tp = root.join("tasks").join(letter).join(format!("{slug}.json"));
        fs::create_dir_all(tp.parent().unwrap()).unwrap();
        fs::write(tp, task.to_string()).unwrap();
        let jp = root.join("journal").join(letter).join(format!("{slug}.ndjson"));
        fs::create_dir_all(jp.parent().unwrap()).unwrap();
        let body: String = passes
            .iter()
            .map(|n| format!("{}\n", json!({"type": "pass", "node": n})))
            .collect();
        fs::write(jp, body).unwrap();
    }

    fn rules(root: &Path) -> Vec<String> {
        let env = run(root, false);
        env.data["violations"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v["rule"].as_str().map(str::to_string))
            .collect()
    }

    #[test]
    fn clean_entries_pass() {
        let root = temp("clean");
        mk(&root, "a-ok", "cleared", 0, &[], "retranslate", true);
        mk(
            &root,
            "a-done",
            "done",
            800,
            &["draft", "s1", "s2", "S3"],
            "retranslate",
            true,
        );
        assert!(rules(&root).is_empty(), "{:?}", rules(&root));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cleared_but_bodied_detected() {
        let root = temp("cleared-bodied");
        mk(&root, "a-wip", "cleared", 500, &[], "retranslate", true);
        assert!(rules(&root).contains(&"I1-cleared-but-bodied".to_string()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn body_without_any_pass_detected() {
        let root = temp("no-pass");
        mk(&root, "a-nopass", "drafted", 500, &[], "retranslate", true);
        assert!(rules(&root).contains(&"I2-body-without-pass".to_string()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn skeleton_cleared_not_flagged() {
        let root = temp("skeleton");
        mk(&root, "a-skel", "cleared", 0, &[], "retranslate", true);
        assert!(rules(&root).is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn maintenance_doc_missing_separate_rule() {
        let root = temp("maintenance");
        mk(&root, "b-maint", "done", 0, &[], "glossary-maintenance", false);
        assert_eq!(rules(&root), vec!["maintenance-doc-missing".to_string()]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_zh_docs_is_violation_unless_non_doc_kind() {
        let root = temp("no-zh-docs");
        let write_task = |slug: &str, kind: &str, extra: serde_json::Value| {
            let mut task = json!({
                "slug": slug,
                "state": "drafted",
                "kind": kind,
                "steps": [],
            });
            if let (Some(dst), Some(src)) = (task.as_object_mut(), extra.as_object()) {
                for (k, v) in src {
                    dst.insert(k.clone(), v.clone());
                }
            }
            let p = root.join("tasks").join(&slug[..1]).join(format!("{slug}.json"));
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, task.to_string()).unwrap();
        };
        write_task("a-bad", "retranslate", json!({}));
        write_task("b-routine", "daily-check", json!({}));
        let rules = rules(&root);
        assert!(rules.contains(&"zh-docs-missing".to_string()), "{rules:?}");
        let env = run(&root, true);
        let v = env.data["violations"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|v| v["rule"] == "zh-docs-missing")
            .unwrap();
        assert_eq!(v["slug"], "a-bad");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn glossary_maintenance_accepts_legacy_zh_doc_field() {
        let root = temp("legacy-maint");
        fs::create_dir_all(root.join("zh")).unwrap();
        fs::write(root.join("zh/shu-yu-biao.md"), "# 术语表\n").unwrap();
        let task = json!({
            "slug": "ci-hui-biao",
            "state": "done",
            "kind": "glossary-maintenance",
            "zh_doc": "zh/shu-yu-biao.md",
            "steps": [],
        });
        fs::create_dir_all(root.join("tasks/c")).unwrap();
        fs::write(root.join("tasks/c/ci-hui-biao.json"), task.to_string()).unwrap();
        assert!(rules(&root).is_empty(), "{:?}", rules(&root));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn translation_doc_missing_rule() {
        let root = temp("zh-missing");
        mk(&root, "c-gone", "done", 0, &[], "retranslate", false);
        assert_eq!(rules(&root), vec!["zh-doc-missing".to_string()]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn strict_mode_exit_code() {
        let root = temp("strict");
        mk(&root, "a-wip", "cleared", 500, &[], "retranslate", true);
        assert_eq!(run(&root, false).exit_code, EXIT_OK);
        assert_eq!(run(&root, true).exit_code, EXIT_VIOLATION);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_task_json_is_explicit_error() {
        let root = temp("bad-json");
        mk(&root, "a-ok", "done", 0, &[], "retranslate", true);
        // 合法非任务 JSON（无 slug/state）仍按辅助文件跳过。
        fs::write(root.join("tasks/aux.json"), r#"{"note":"aux"}"#).unwrap();
        assert_eq!(run(&root, true).exit_code, EXIT_OK);
        fs::write(root.join("tasks/a/broken.json"), "{not json").unwrap();
        let env = run(&root, true);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_TASKS" && e.message.contains("解析")),
            "{:?}",
            env.errors
        );
        let _ = fs::remove_dir_all(&root);
    }
}
