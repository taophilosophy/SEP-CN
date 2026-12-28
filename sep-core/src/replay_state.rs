//! 状态重放诊断（自 `tools/replay_state.py` 迁移，ADR-0080）。
//!
//! 从 journal 折叠每个词条的状态，与 tasks.state 逐条对照。诊断器，不是门禁；
//! 退出码恒 0（输入缺失／日志读取失败除外）。

use crate::journal::{Registry, read_events};
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

fn load_pipeline(root: &Path) -> Result<Value, String> {
    let p = root.join("rules").join("pipeline.json");
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))
}

/// pipeline 的节点链 → 状态序（用于判定“日志在前/视图在前”）。
fn order(reg: &Registry, pipe: &Value) -> Vec<String> {
    let nodes: Vec<&Value> = pipe["nodes"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
    let mut chain = Vec::new();
    let mut cur = nodes
        .iter()
        .find(|n| n["prev"].as_str().is_none())
        .and_then(|n| n["id"].as_str());
    while let Some(c) = cur {
        chain.push(c.to_string());
        let next: Vec<&str> = nodes
            .iter()
            .filter(|n| n["prev"].as_str() == Some(c))
            .filter_map(|n| n["id"].as_str())
            .collect();
        cur = if next.len() == 1 { Some(next[0]) } else { None };
    }
    chain.iter().filter_map(|n| reg.node_to_state.get(n).cloned()).collect()
}

/// 折叠事件 → (state, 依据列表)。
fn replay(reg: &Registry, root: &Path, slug: &str) -> Result<(Option<String>, Vec<String>), String> {
    let mut events = read_events(root, slug)?;
    events.sort_by_key(|e| e["seq"].as_u64().unwrap_or(0));
    let mut cur: Option<String> = None;
    let mut why = Vec::new();
    for ev in events {
        match ev["type"].as_str() {
            Some("import") => {
                let mut st = ev["state_at_import"].as_str().map(str::to_string);
                if st.is_none() {
                    let basis = ev["basis"].as_str().unwrap_or("");
                    if let Some(rest) = basis.strip_prefix("state:") {
                        st = Some(rest.to_string());
                    }
                }
                if let Some(s) = st {
                    cur = Some(reg.normalize_state(&s));
                    why.push(format!("import:{s}"));
                }
            }
            Some("pass") => {
                if let Some(nid) = ev["node"].as_str().and_then(|n| reg.try_identifier(n))
                    && let Some(st) = reg.node_to_state.get(&nid)
                {
                    cur = Some(st.clone());
                    why.push(format!("pass:{nid}"));
                }
            }
            Some("rework") => {
                let fnid = ev["from_node"].as_str().and_then(|n| reg.try_identifier(n));
                cur = Some(
                    fnid.as_ref()
                        .and_then(|f| reg.node_to_state.get(f))
                        .cloned()
                        .unwrap_or_else(|| "pending".to_string()),
                );
                why.push(format!("rework:{}", fnid.unwrap_or_else(|| "reopen".to_string())));
            }
            _ => {}
        }
    }
    Ok((cur, why))
}

fn classify(rank: &HashMap<String, usize>, state: &str, cur: Option<&str>) -> String {
    if Some(state) == cur {
        return "match".to_string();
    }
    let Some(cur) = cur else {
        return "no-journal-evidence".to_string();
    };
    if matches!(state, "pending" | "cleared" | "done") || matches!(cur, "pending" | "cleared" | "done") {
        return if state == "done" {
            "done-not-evented".to_string()
        } else {
            "terminal-vs-node".to_string()
        };
    }
    match (rank.get(state), rank.get(cur)) {
        (Some(a), Some(b)) if b > a => "state-behind-journal（多为回补 pass 不迁移状态）".to_string(),
        (Some(_), Some(_)) => "state-ahead-of-journal（缺 pass 事件）".to_string(),
        _ => "unknown-state".to_string(),
    }
}

fn walk_json(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.filter_map(Result::ok) {
        let p = e.path();
        if p.is_dir() {
            walk_json(&p, out);
        } else if p.extension().is_some_and(|x| x == "json") {
            out.push(p);
        }
    }
}

fn load_tasks(root: &Path) -> BTreeMap<String, Value> {
    let mut files = Vec::new();
    walk_json(&root.join("tasks"), &mut files);
    let mut out = BTreeMap::new();
    for p in files {
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        let Ok(t) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        if t.get("kind").and_then(Value::as_str) != Some("retranslate") {
            continue;
        }
        if let (Some(slug), Some(state)) = (t["slug"].as_str(), t["state"].as_str())
            && !state.is_empty()
        {
            out.insert(slug.to_string(), t);
        }
    }
    out
}

/// CLI 入口：`sep journal replay`。
pub fn run(root: &Path) -> Envelope {
    if !root.join("tasks").is_dir() {
        return Envelope::new("journal.replay", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_TASKS", "输入缺失: tasks/")]);
    }
    let pipe = match load_pipeline(root) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("journal.replay", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_PIPELINE", e)]);
        }
    };
    let reg = match Registry::load(root) {
        Ok(r) => r,
        Err(e) => {
            return Envelope::new("journal.replay", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_NAMING", e)]);
        }
    };
    let order = order(&reg, &pipe);
    let rank: HashMap<String, usize> = order.iter().cloned().enumerate().map(|(i, s)| (s, i)).collect();

    let mut rows = Vec::new();
    let mut classes: BTreeMap<String, usize> = BTreeMap::new();
    let mut read_errors: Vec<Diagnostic> = Vec::new();
    for (slug, t) in load_tasks(root) {
        let state = reg.normalize_state(t["state"].as_str().unwrap_or(""));
        match replay(&reg, root, &slug) {
            Ok((cur, why)) => {
                let cls = classify(&rank, &state, cur.as_deref());
                *classes.entry(cls.clone()).or_default() += 1;
                let last: Vec<String> = why.iter().rev().take(3).rev().cloned().collect();
                rows.push(json!({
                    "slug": slug,
                    "state": state,
                    "replay": cur,
                    "class": cls,
                    "last": last,
                }));
            }
            Err(err) => {
                *classes.entry("journal-read-error".to_string()).or_default() += 1;
                read_errors.push(Diagnostic::error("E_JOURNAL", format!("{slug}: {err}")));
                rows.push(json!({
                    "slug": slug,
                    "state": state,
                    "replay": null,
                    "class": "journal-read-error",
                    "last": [],
                    "error": err,
                }));
            }
        }
    }
    let exit = if read_errors.is_empty() {
        EXIT_OK
    } else {
        EXIT_DATA_ERROR
    };
    let mut envelope = Envelope::new("journal.replay", exit).with_data(json!({
        "total": rows.len(),
        "classes": classes,
        "rows": rows,
    }));
    if !read_errors.is_empty() {
        envelope = envelope.with_errors(read_errors);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-replay-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("rules")).unwrap();
        std::fs::create_dir_all(root.join("tasks").join("a")).unwrap();
        std::fs::create_dir_all(root.join("journal").join("a")).unwrap();
        let naming = json!({
            "nodes": [
                {"identifier": "tr-02", "name": "translate.draft", "aliases": [], "state": "tr-02_checked"},
                {"identifier": "tr-03", "name": "translate.accuracy", "aliases": [], "state": "tr-03_checked"}
            ],
            "state_aliases": {"old_state": "tr-03_checked"}
        });
        let pipe = json!({"nodes": [{"id": "tr-02", "prev": null}, {"id": "tr-03", "prev": "tr-02"}]});
        std::fs::write(
            root.join("rules").join("naming.json"),
            serde_json::to_string(&naming).unwrap(),
        )
        .unwrap();
        std::fs::write(
            root.join("rules").join("pipeline.json"),
            serde_json::to_string(&pipe).unwrap(),
        )
        .unwrap();
        root
    }

    fn task(root: &Path, slug: &str, state: &str) {
        let t = json!({"kind": "retranslate", "slug": slug, "state": state});
        std::fs::write(
            root.join("tasks").join("a").join(format!("{slug}.json")),
            serde_json::to_string(&t).unwrap(),
        )
        .unwrap();
    }

    fn journal(root: &Path, slug: &str, lines: &str) {
        std::fs::create_dir_all(root.join("journal").join("a")).unwrap();
        std::fs::write(root.join("journal").join("a").join(format!("{slug}.ndjson")), lines).unwrap();
    }

    #[test]
    fn pass_matches_task_state() {
        let root = setup("match");
        task(&root, "a", "tr-02_checked");
        journal(&root, "a", "{\"seq\":1,\"type\":\"pass\",\"node\":\"tr-02\"}\n");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["classes"]["match"], 1);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn reopen_replays_pending() {
        let root = setup("reopen");
        task(&root, "a", "pending");
        journal(&root, "a", "{\"seq\":1,\"type\":\"rework\",\"from_node\":null}\n");
        let env = run(&root);
        assert_eq!(env.data["classes"]["match"], 1);
        assert_eq!(env.data["rows"][0]["replay"], "pending");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn import_state_alias_is_normalized() {
        let root = setup("import");
        task(&root, "a", "tr-03_checked");
        journal(
            &root,
            "a",
            "{\"seq\":1,\"type\":\"import\",\"state_at_import\":\"old_state\"}\n",
        );
        let env = run(&root);
        assert_eq!(env.data["classes"]["match"], 1);
        assert_eq!(env.data["rows"][0]["replay"], "tr-03_checked");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn missing_tasks_is_input_missing() {
        let root = setup("no-tasks");
        std::fs::remove_dir_all(root.join("tasks")).unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn classify_done_and_behind() {
        let rank = HashMap::from([("tr-02_checked".to_string(), 0), ("tr-03_checked".to_string(), 1)]);
        assert_eq!(classify(&rank, "done", Some("tr-03_checked")), "done-not-evented");
        assert_eq!(
            classify(&rank, "tr-02_checked", Some("tr-03_checked")),
            "state-behind-journal（多为回补 pass 不迁移状态）"
        );
        assert_eq!(
            classify(&rank, "tr-03_checked", Some("tr-02_checked")),
            "state-ahead-of-journal（缺 pass 事件）"
        );
        assert_eq!(classify(&rank, "tr-03_checked", None), "no-journal-evidence");
    }

    #[test]
    fn corrupt_journal_is_explicit_error_not_no_evidence() {
        let root = setup("bad-journal");
        task(&root, "a", "tr-02_checked");
        journal(&root, "a", "not json\n");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{env:?}");
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_JOURNAL" && e.message.contains("a.ndjson")),
            "{:?}",
            env.errors
        );
        assert_eq!(env.data["classes"]["journal-read-error"], 1);
        let row = &env.data["rows"][0];
        assert_ne!(row["class"], "no-journal-evidence");
        assert!(row["error"].is_string(), "{row}");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn missing_journal_stays_no_evidence_with_ok_exit() {
        let root = setup("no-journal");
        task(&root, "a", "tr-02_checked");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["classes"]["no-journal-evidence"], 1);
        std::fs::remove_dir_all(&root).ok();
    }
}
