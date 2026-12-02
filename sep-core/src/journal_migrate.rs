//! 事件日志一次性迁移（自 `tools/journal_migrate.py` 迁移，ADR-0068 W1）。
//!
//! 只读 `tasks/*.json` 的 steps+state，派生 journal 事件。默认干跑；`--go` 才清空并重写
//! `journal/**/*.ndjson`（保留 README.md）。这是历史迁移工具，日常链路不使用。

use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static REVERT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"回退到\s*([A-Za-z0-9._]+)").unwrap());

const NODE_MAP: &[(&str, &str)] = &[
    ("s0", "s0"),
    ("draft", "draft"),
    ("s1", "s1"),
    ("s2", "s2"),
    ("s24", "s2.4"),
    ("s25", "global"),
    ("audit", "global"),
    ("s3", "S3"),
    ("r1", "R1"),
    ("r2", "R2"),
    ("r3", "R3"),
];

#[derive(Clone, Copy)]
enum Mapped {
    Pass(&'static str),
    Rework(Option<&'static str>),
}

fn map_step(step: &str, evidence: &str) -> Option<Mapped> {
    if let Some((_, node)) = NODE_MAP.iter().find(|(k, _)| *k == step) {
        return Some(Mapped::Pass(node));
    }
    if step == "revert-state" {
        let to = REVERT_RE.captures(evidence).and_then(|c| {
            match c.get(1).map(|m| m.as_str()) {
                Some("s2.4_termchecked") => Some("s2.4"),
                Some("s2.5_checked") => Some("global"),
                _ => None,
            }
        });
        return Some(Mapped::Rework(to));
    }
    if step == "reopen" || step.starts_with("rework") {
        return Some(Mapped::Rework(None));
    }
    None
}

fn derive(task: &Value) -> Vec<Value> {
    let mut events = Vec::new();
    let mut seq = 0u64;
    if let Some(sha) = task["version_pin"]["sha256"].as_str() {
        seq += 1;
        events.push(json!({
            "seq": seq,
            "at": task["created_at"].as_str().unwrap_or(""),
            "actor": "migrate",
            "type": "lock",
            "attempt": "main",
            "sha256": sha,
            "pubinfo_date": task["version_pin"]["pubinfo_date"],
            "edition": task["version_pin"]["archive_edition"],
        }));
    }
    let mut has_node = false;
    for s in task["steps"].as_array().into_iter().flatten() {
        let step = s["step"].as_str().unwrap_or("");
        let evidence = s["evidence"].as_str().unwrap_or("");
        let Some(mapped) = map_step(step, evidence) else {
            continue;
        };
        seq += 1;
        let mut ev = json!({
            "seq": seq,
            "at": s["at"].as_str().unwrap_or(""),
            "actor": s["actor"].as_str().unwrap_or("migrate"),
            "type": match mapped { Mapped::Pass(_) => "pass", Mapped::Rework(_) => "rework" },
            "attempt": "main",
        });
        match mapped {
            Mapped::Pass(node) => {
                ev["node"] = json!(node);
                ev["gate"] = json!([]);
                has_node = true;
            }
            Mapped::Rework(from) => {
                ev["from_node"] = json!(from);
                ev["reason"] = json!(truncate_chars(evidence, 200));
            }
        }
        events.push(ev);
    }
    if !has_node {
        seq += 1;
        events.push(json!({
            "seq": seq,
            "at": task["created_at"].as_str().unwrap_or(""),
            "actor": "migrate",
            "type": "import",
            "synthetic": true,
            "basis": format!("state:{}", task["state"].as_str().unwrap_or("?")),
            "attempt": "main",
        }));
    }
    events
}

fn truncate_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn walk_tasks(dir: &Path, out: &mut Vec<PathBuf>) {
    if dir.file_name().is_some_and(|n| n == "manifests") {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.filter_map(Result::ok) {
        let p = e.path();
        if p.is_dir() {
            walk_tasks(&p, out);
        } else if p.extension().is_some_and(|x| x == "json") {
            out.push(p);
        }
    }
}

fn walk_ndjson(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.filter_map(Result::ok) {
        let p = e.path();
        if p.is_dir() {
            walk_ndjson(&p, out);
        } else if p.extension().is_some_and(|x| x == "ndjson") {
            out.push(p);
        }
    }
}

fn letter_of(slug: &str) -> String {
    slug.chars()
        .next()
        .filter(|c| c.is_alphanumeric())
        .map_or_else(|| "0".to_string(), |c| c.to_string())
}

/// CLI 入口：`sep journal migrate [--go] [--report PATH]`。
pub fn run(root: &Path, go: bool, report_path: Option<&str>) -> Envelope {
    let tasks_dir = root.join("tasks");
    if !tasks_dir.is_dir() {
        return Envelope::new("journal.migrate", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_TASKS", "输入缺失: tasks/")]);
    }
    let mut files = Vec::new();
    walk_tasks(&tasks_dir, &mut files);
    files.sort();

    let mut derived: Vec<(String, Vec<Value>)> = Vec::new();
    let mut done_slugs = Vec::new();
    let mut synthetic_slugs = Vec::new();
    let mut total_events = 0usize;
    for p in files {
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        let Ok(task) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        if task["slug"].as_str().is_none()
            || !matches!(task["kind"].as_str(), Some("retranslate" | "update"))
        {
            continue;
        }
        let slug = task["slug"].as_str().unwrap_or_default().to_string();
        let events = derive(&task);
        total_events += events.len();
        if task["steps"]
            .as_array()
            .is_some_and(|a| a.iter().any(|s| s["step"].as_str() == Some("done")))
        {
            done_slugs.push(slug.clone());
        }
        if events.iter().any(|e| e["synthetic"].as_bool() == Some(true)) {
            synthetic_slugs.push(slug.clone());
        }
        derived.push((slug, events));
    }
    done_slugs.sort();
    synthetic_slugs.sort();

    if go {
        let jdir = root.join("journal");
        let mut old = Vec::new();
        walk_ndjson(&jdir, &mut old);
        for p in old {
            let _ = std::fs::remove_file(&p);
        }
        for (slug, events) in &derived {
            let dir = jdir.join(letter_of(slug));
            if std::fs::create_dir_all(&dir).is_err() {
                continue;
            }
            let mut text = String::new();
            for e in events {
                if let Ok(line) = serde_json::to_string(e) {
                    text.push_str(&line);
                    text.push('\n');
                }
            }
            let _ = std::fs::write(dir.join(format!("{slug}.ndjson")), text);
        }
    }

    let report = json!({
        "tasks": derived.len(),
        "events": total_events,
        "done": done_slugs.len(),
        "synthetic": synthetic_slugs.len(),
        "done_slugs": done_slugs,
        "synthetic_slugs": synthetic_slugs,
    });
    if let Some(p) = report_path {
        let pb = Path::new(p);
        let dst = if pb.is_absolute() {
            pb.to_path_buf()
        } else {
            root.join(pb)
        };
        if let Some(parent) = dst.parent()
            && let Err(e) = std::fs::create_dir_all(parent)
        {
            return Envelope::new("journal.migrate", EXIT_VIOLATION)
                .with_errors(vec![Diagnostic::error("E_WRITE", e.to_string())]);
        }
        if let Ok(text) = serde_json::to_string_pretty(&report)
            && let Err(e) = std::fs::write(&dst, format!("{text}\n"))
        {
            return Envelope::new("journal.migrate", EXIT_VIOLATION)
                .with_errors(vec![Diagnostic::error("E_WRITE", e.to_string())]);
        }
    }

    // W1 历史判据：事件 ≥4993、done 在位 ≥385、synthetic ≥766。
    let ok = total_events >= 4993 && done_slugs.len() >= 385 && synthetic_slugs.len() >= 766;
    let code = if ok { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("journal.migrate", code).with_data(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_step_covers_pass_rework_and_skip() {
        assert!(matches!(map_step("s24", ""), Some(Mapped::Pass("s2.4"))));
        assert!(matches!(map_step("audit", ""), Some(Mapped::Pass("global"))));
        assert!(matches!(
            map_step("revert-state", "回退到 s2.4_termchecked"),
            Some(Mapped::Rework(Some("s2.4")))
        ));
        assert!(matches!(map_step("reopen", ""), Some(Mapped::Rework(None))));
        assert!(maps_to_none("clear"));
        assert!(maps_to_none("done"));
    }

    fn maps_to_none(step: &str) -> bool {
        map_step(step, "").is_none()
    }

    #[test]
    fn derive_adds_lock_and_synthetic_import() {
        let task = json!({
            "slug": "a",
            "kind": "retranslate",
            "state": "cleared",
            "created_at": "2026-01-01",
            "version_pin": {"sha256": "abc", "pubinfo_date": "2024", "archive_edition": "e1"},
            "steps": []
        });
        let ev = derive(&task);
        assert_eq!(ev.len(), 2);
        assert_eq!(ev[0]["type"], "lock");
        assert_eq!(ev[1]["type"], "import");
        assert_eq!(ev[1]["basis"], "state:cleared");
    }

    #[test]
    fn derive_pass_avoids_synthetic() {
        let task = json!({
            "slug": "a",
            "kind": "retranslate",
            "state": "s0_checked",
            "steps": [{"step": "s0", "at": "t", "actor": "x", "evidence": ""}]
        });
        let ev = derive(&task);
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0]["type"], "pass");
        assert_eq!(ev[0]["node"], "s0");
    }

    fn setup(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-jmig-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("tasks").join("a")).unwrap();
        std::fs::create_dir_all(root.join("journal").join("a")).unwrap();
        let task = json!({
            "slug": "a",
            "kind": "retranslate",
            "state": "s0_checked",
            "steps": [{"step": "s0", "at": "t", "actor": "x", "evidence": ""}]
        });
        std::fs::write(
            root.join("tasks").join("a").join("a.json"),
            serde_json::to_string(&task).unwrap(),
        )
        .unwrap();
        std::fs::write(root.join("journal").join("README.md"), "index").unwrap();
        std::fs::write(root.join("journal").join("a").join("old.ndjson"), "{}\n").unwrap();
        root
    }

    #[test]
    fn dry_run_leaves_journal_untouched() {
        let root = setup("dry");
        let env = run(&root, false, None);
        assert!(env.data["events"].as_u64().unwrap() >= 1);
        assert!(root.join("journal").join("a").join("old.ndjson").is_file());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn go_rewrites_ndjson_and_keeps_readme() {
        let root = setup("go");
        let _ = run(&root, true, None);
        assert!(!root.join("journal").join("a").join("old.ndjson").exists());
        assert!(root.join("journal").join("README.md").is_file());
        let text = std::fs::read_to_string(root.join("journal").join("a").join("a.ndjson")).unwrap();
        assert!(text.contains("\"type\":\"pass\""));
        std::fs::remove_dir_all(&root).ok();
    }
}
