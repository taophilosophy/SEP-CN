//! 阶段派生视图（063 D6／T102；自 `tools/stage_of.py` 迁移）。
//!
//! 阶段号是派生视图，不是事实：事实只有 `tasks.state`。只读，不写盘。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

fn load_json(root: &Path, rel: &str) -> Result<Value, String> {
    let p = root.join(rel);
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))
}

fn active_stages(reg: &Value) -> Vec<&Value> {
    reg["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| s.get("status").and_then(Value::as_str) != Some("reserved"))
        .collect()
}

fn stage_by_id<'a>(reg: &'a Value, sid: &str) -> Option<&'a Value> {
    reg["stages"].as_array()?.iter().find(|s| s["id"].as_str() == Some(sid))
}

fn next_stage(reg: &Value, sid: Option<&str>) -> Option<String> {
    let seq: Vec<&str> = active_stages(reg).iter().filter_map(|s| s["id"].as_str()).collect();
    match sid {
        None => seq.contains(&"1.3.1").then(|| "1.3.1".to_string()),
        Some(s) => {
            let i = seq.iter().position(|x| *x == s)?;
            seq.get(i + 1).map(|x| (*x).to_string())
        }
    }
}

/// `(stage_id, state 是否在 state_stage_map 中)`；map 值为 null 时返回 (None, true)。
fn state_stage<'a>(reg: &'a Value, state: &str) -> (Option<&'a str>, bool) {
    match reg["state_stage_map"].as_object().and_then(|m| m.get(state)) {
        None => (None, false),
        Some(Value::String(s)) => (Some(s.as_str()), true),
        Some(_) => (None, true),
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

fn load_tasks(root: &Path) -> Result<BTreeMap<String, Value>, Vec<String>> {
    let mut files = Vec::new();
    walk_json(&root.join("tasks"), &mut files);
    let mut out = BTreeMap::new();
    let mut errors = Vec::new();
    for p in files {
        let rel = p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
        let text = match std::fs::read_to_string(&p) {
            Ok(t) => t,
            Err(e) => {
                errors.push(format!("{rel}: 读取失败：{e}"));
                continue;
            }
        };
        let t: Value = match serde_json::from_str(&text) {
            Ok(t) => t,
            Err(e) => {
                errors.push(format!("{rel}: 非法 JSON：{e}"));
                continue;
            }
        };
        if t.get("kind").and_then(Value::as_str) != Some("retranslate") {
            continue;
        }
        if let Some(slug) = t.get("slug").and_then(Value::as_str) {
            out.insert(slug.to_string(), t);
        }
    }
    if errors.is_empty() { Ok(out) } else { Err(errors) }
}

fn load_tasks_checked(root: &Path) -> Result<BTreeMap<String, Value>, Vec<String>> {
    load_tasks(root)
}

fn tasks_error(errors: Vec<String>) -> Envelope {
    Envelope::new("stage", EXIT_DATA_ERROR)
        .with_errors(errors.into_iter().map(|m| Diagnostic::error("E_TASKS", m)).collect())
}

fn node_stage<'a>(reg: &'a Value, node_id: &str) -> Option<&'a Value> {
    reg["stages"].as_array()?.iter().find(|s| {
        s["nodes"]
            .as_array()
            .is_some_and(|a| a.iter().any(|n| n.as_str() == Some(node_id)))
    })
}

fn nearest_predecessor_state(reg: &Value, pipe: &Value, node_id: &str) -> Option<(String, String)> {
    let nodes: HashMap<&str, &Value> = pipe["nodes"]
        .as_array()?
        .iter()
        .filter_map(|n| n["id"].as_str().map(|id| (id, n)))
        .collect();
    let nreg: HashMap<&str, &Value> = reg["nodes"]
        .as_array()?
        .iter()
        .filter_map(|n| n["identifier"].as_str().map(|id| (id, n)))
        .collect();
    let mut cur = nodes.get(node_id).and_then(|n| n["prev"].as_str()).map(str::to_string);
    let mut seen = BTreeSet::new();
    while let Some(c) = cur {
        if !seen.insert(c.clone()) {
            break;
        }
        if let Some(st) = nreg.get(c.as_str()).and_then(|n| n["state"].as_str()) {
            return Some((c, st.to_string()));
        }
        cur = nodes
            .get(c.as_str())
            .and_then(|n| n["prev"].as_str())
            .map(str::to_string);
    }
    None
}

fn show_slug(reg: &Value, tasks: &BTreeMap<String, Value>, slug: &str) -> Envelope {
    let Some(t) = tasks.get(slug) else {
        return Envelope::new("stage", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_SLUG",
            format!("未知 slug：{slug}（tasks/ 中无 kind=retranslate 任务）"),
        )]);
    };
    let state = t["state"].as_str().unwrap_or("");
    let (sid, _) = state_stage(reg, state);
    let mut data = json!({
        "slug": slug,
        "state": state,
        "stage": sid,
        "derived_from": format!("state={state}"),
        "next": next_stage(reg, sid),
    });
    if let Some(st) = sid.and_then(|s| stage_by_id(reg, s)) {
        data["name"] = st["name"].clone();
        data["label"] = st["label"].clone();
    }
    Envelope::new("stage", EXIT_OK).with_data(data)
}

fn show_node(reg: &Value, pipe: &Value, node_id: &str) -> Envelope {
    let Some(st) = node_stage(reg, node_id) else {
        return Envelope::new("stage", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_NODE", format!("未知节点：{node_id}"))]);
    };
    if st["status"].as_str() == Some("reserved") {
        return Envelope::new("stage", EXIT_OK).with_data(json!({
            "node": node_id,
            "reserved": true,
        }));
    }
    let mut data = json!({
        "node": node_id,
        "stage": st["id"],
        "name": st["name"],
        "label": st["label"],
    });
    let own_state = reg["nodes"].as_array().and_then(|ns| {
        ns.iter()
            .find(|n| n["identifier"].as_str() == Some(node_id))
            .and_then(|n| n["state"].as_str())
    });
    let cur_sid: Option<String> = if let Some(s) = own_state {
        data["derived_from"] = json!(format!("state={s}"));
        st["id"].as_str().map(str::to_string)
    } else if let Some((pred, pred_state)) = nearest_predecessor_state(reg, pipe, node_id) {
        let (sid, _) = state_stage(reg, &pred_state);
        data["derived_from"] = json!(format!("最近前驱 {pred}（state={pred_state}）→ {}", sid.unwrap_or("")));
        data["current_stage"] = json!(sid);
        sid.map(str::to_string)
    } else {
        data["derived_from"] = json!("无状态位且无有状态前驱（阶段不伪造）");
        data["current_stage"] = Value::Null;
        st["id"].as_str().map(str::to_string)
    };
    data["next"] = json!(next_stage(reg, cur_sid.as_deref()));
    Envelope::new("stage", EXIT_OK).with_data(data)
}

fn show_all(reg: &Value, tasks: &BTreeMap<String, Value>) -> Value {
    let smap = reg["state_stage_map"].as_object();
    let mut by_stage: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_state: BTreeMap<String, usize> = BTreeMap::new();
    let mut unmapped = Vec::new();
    for (slug, t) in tasks {
        let state = t["state"].as_str().unwrap_or("");
        *by_state.entry(state.to_string()).or_default() += 1;
        match smap.and_then(|m| m.get(state)) {
            None => unmapped.push(slug.clone()),
            Some(Value::String(s)) => *by_stage.entry(s.clone()).or_default() += 1,
            Some(_) => *by_stage.entry("—".to_string()).or_default() += 1,
        }
    }
    json!({
        "total": tasks.len(),
        "by_stage": by_stage,
        "by_state": by_state,
        "unmapped": unmapped,
    })
}

/// CLI 入口：`sep stage <slug>`／`--all`／`--node <id>`。
pub fn run(root: &Path, slug: Option<&str>, all: bool, node: Option<&str>) -> Envelope {
    let reg = match load_json(root, "rules/naming.json") {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("stage", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_NAMING", e)]);
        }
    };
    if all {
        let tasks = match load_tasks_checked(root) {
            Ok(t) => t,
            Err(errors) => return tasks_error(errors),
        };
        return Envelope::new("stage", EXIT_OK).with_data(show_all(&reg, &tasks));
    }
    if let Some(n) = node {
        let pipe = match load_json(root, "rules/pipeline.json") {
            Ok(v) => v,
            Err(e) => {
                return Envelope::new("stage", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_PIPELINE", e)]);
            }
        };
        return show_node(&reg, &pipe, n);
    }
    if let Some(s) = slug {
        let tasks = match load_tasks_checked(root) {
            Ok(t) => t,
            Err(errors) => return tasks_error(errors),
        };
        return show_slug(&reg, &tasks, s);
    }
    Envelope::new("stage", EXIT_INPUT_MISSING)
        .with_errors(vec![Diagnostic::error("E_NO_COMMAND", "需要 slug、--all 或 --node")])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-stage-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("rules")).unwrap();
        std::fs::create_dir_all(root.join("tasks").join("a")).unwrap();
        let naming = json!({
            "schema": "sep-naming/v2",
            "stages": [
                {"id": "1.3.1", "name": "n1", "label": "l1", "nodes": ["tr-02"], "status": "accepted"},
                {"id": "2.2", "name": "n2", "label": "l2", "nodes": ["tr-03"], "status": "accepted"},
                {"id": "9.9", "name": "res", "label": "r", "nodes": ["tr-99"], "status": "reserved"}
            ],
            "nodes": [{"identifier": "tr-02", "name": "translate.draft", "state": "tr-02_checked"}],
            "state_stage_map": {"pending": null, "tr-02_checked": "1.3.1"}
        });
        let pipe = json!({
            "nodes": [
                {"id": "tr-02", "prev": null},
                {"id": "tr-03", "prev": "tr-02"}
            ]
        });
        let task = json!({"kind": "retranslate", "slug": "a", "state": "tr-02_checked"});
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
        std::fs::write(
            root.join("tasks").join("a").join("a.json"),
            serde_json::to_string(&task).unwrap(),
        )
        .unwrap();
        root
    }

    #[test]
    fn slug_derives_stage_and_next() {
        let root = setup("slug");
        let env = run(&root, Some("a"), false, None);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["stage"], "1.3.1");
        assert_eq!(env.data["next"], "2.2");
        assert_eq!(env.data["name"], "n1");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn unknown_slug_is_input_missing() {
        let root = setup("unknown");
        let env = run(&root, Some("ghost"), false, None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn all_counts_by_stage_and_state() {
        let root = setup("all");
        let env = run(&root, None, true, None);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["total"], 1);
        assert_eq!(env.data["by_stage"]["1.3.1"], 1);
        assert_eq!(env.data["by_state"]["tr-02_checked"], 1);
        assert!(env.data["unmapped"].as_array().unwrap().is_empty());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn node_uses_nearest_predecessor_state() {
        let root = setup("node");
        let env = run(&root, None, false, Some("tr-03"));
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["stage"], "2.2");
        assert_eq!(env.data["current_stage"], "1.3.1");
        assert_eq!(env.data["next"], "2.2");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn reserved_node_is_reported() {
        let root = setup("reserved");
        let env = run(&root, None, false, Some("tr-99"));
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["reserved"], true);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn unknown_node_is_input_missing() {
        let root = setup("bad-node");
        let env = run(&root, None, false, Some("tr-404"));
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn next_stage_none_starts_at_1_3_1() {
        let root = setup("next");
        let reg = load_json(&root, "rules/naming.json").unwrap();
        assert_eq!(next_stage(&reg, None), Some("1.3.1".to_string()));
        assert_eq!(next_stage(&reg, Some("1.3.1")), Some("2.2".to_string()));
        assert_eq!(next_stage(&reg, Some("2.2")), None);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn corrupt_task_json_is_explicit_error_not_unknown_slug() {
        // D-34 回归：损坏任务文件曾被静默跳过，--all 少计、slug 查询误报未知 slug。
        let root = setup("corrupt");
        std::fs::write(root.join("tasks").join("a").join("broken.json"), "{not json").unwrap();
        let env = run(&root, None, true, None);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_TASKS" && e.message.contains("broken.json")),
            "{:?}",
            env.errors
        );
        // 数据源损坏时不得对任何 slug 给出“未知 slug”的误导结论。
        for query in ["a", "ghost"] {
            let env = run(&root, Some(query), false, None);
            assert_eq!(
                env.exit_code, EXIT_DATA_ERROR,
                "{query}：损坏文件不得被当作不存在：{:?}",
                env.errors
            );
            assert!(env.errors.iter().any(|e| e.code == "E_TASKS"), "{:?}", env.errors);
        }
        std::fs::remove_dir_all(&root).ok();
    }
}
