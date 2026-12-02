//! journal 派生视图（自 `tools/journal_view.py` 迁移，ADR-0068 W4）。
//!
//! 只读：折叠 `journal/<letter>/<slug>.ndjson` 的 pass 集合，现算核心段完成、
//! 强制集完成与完整饱和。stale 由 drift_scan 派生，本视图不实现。

use crate::journal::Registry;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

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

fn fold_pass(path: &Path, reg: &Registry) -> BTreeSet<String> {
    let mut done = BTreeSet::new();
    let Ok(text) = std::fs::read_to_string(path) else {
        return done;
    };
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let Ok(ev) = serde_json::from_str::<Value>(line) else {
            break;
        };
        if ev["type"].as_str() == Some("pass")
            && let Some(n) = ev["node"].as_str()
        {
            done.insert(reg.try_identifier(n).unwrap_or_else(|| n.to_string()));
        }
    }
    done
}

fn str_set(v: Option<&Value>) -> BTreeSet<String> {
    v.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

/// CLI 入口：`sep journal view`。
pub fn run(root: &Path) -> Envelope {
    let pipe_path = root.join("rules").join("pipeline.json");
    let Ok(text) = std::fs::read_to_string(&pipe_path) else {
        return Envelope::new("journal.view", EXIT_INPUT_MISSING).with_errors(vec![
            Diagnostic::error("E_PIPELINE", "输入缺失: rules/pipeline.json"),
        ]);
    };
    let pipe: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("journal.view", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_PIPELINE", e.to_string())]);
        }
    };
    let jdir = root.join("journal");
    if !jdir.is_dir() {
        return Envelope::new("journal.view", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_JOURNAL", "输入缺失: journal/")]);
    }
    let reg = match Registry::load(root) {
        Ok(r) => r,
        Err(e) => {
            return Envelope::new("journal.view", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_NAMING", e)]);
        }
    };

    let pipe_nodes: BTreeSet<String> = pipe["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| n["id"].as_str())
        .map(str::to_string)
        .collect();
    let mand = str_set(pipe.get("mandatory_minimum").and_then(|m| m.get("nodes")));
    let core: BTreeSet<String> = ["tr-02", "tr-03", "tr-04", "rv-09", "sg-01", "sg-02", "sg-03"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    let mut full = pipe_nodes.clone();
    full.extend(mand.iter().cloned());

    let mut files = Vec::new();
    walk_ndjson(&jdir, &mut files);
    files.sort();

    let mut total = 0usize;
    let mut core_done = Vec::new();
    let mut mand_ok = 0usize;
    let mut saturate = 0usize;
    let mut node_count: BTreeMap<String, usize> = BTreeMap::new();

    for path in &files {
        total += 1;
        let done = fold_pass(path, &reg);
        for n in &done {
            *node_count.entry(n.clone()).or_default() += 1;
        }
        let slug = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        if core.is_subset(&done) {
            core_done.push(slug.clone());
        }
        if mand.is_subset(&done) {
            mand_ok += 1;
        }
        if full.is_subset(&done) {
            saturate += 1;
        }
    }
    core_done.sort();

    Envelope::new("journal.view", EXIT_OK).with_data(json!({
        "total": total,
        "core_done": core_done.len(),
        "mandatory_ok": mand_ok,
        "saturate": saturate,
        "node_count": node_count,
        "core_done_slugs": core_done,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-jview-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("rules")).unwrap();
        std::fs::create_dir_all(root.join("journal").join("a")).unwrap();
        let naming = json!({
            "nodes": [
                {"identifier": "tr-02", "name": "translate.draft", "aliases": []},
                {"identifier": "tr-03", "name": "translate.accuracy", "aliases": []}
            ],
            "state_aliases": {}
        });
        let pipe = json!({
            "nodes": [
                {"id": "tr-02", "prev": null},
                {"id": "tr-03", "prev": "tr-02"},
                {"id": "tr-04", "prev": "tr-03"}
            ],
            "mandatory_minimum": {"nodes": ["tr-03"]}
        });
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
            root.join("journal").join("a").join("a.ndjson"),
            "{\"type\":\"pass\",\"node\":\"tr-02\"}\n{\"type\":\"pass\",\"node\":\"tr-03\"}\n",
        )
        .unwrap();
        root
    }

    #[test]
    fn counts_mandatory_and_nodes() {
        let root = setup("counts");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["total"], 1);
        assert_eq!(env.data["core_done"], 0);
        assert_eq!(env.data["mandatory_ok"], 1);
        assert_eq!(env.data["saturate"], 0);
        assert_eq!(env.data["node_count"]["tr-02"], 1);
        assert_eq!(env.data["node_count"]["tr-03"], 1);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn missing_pipeline_is_input_missing() {
        let root = setup("no-pipe");
        std::fs::remove_file(root.join("rules").join("pipeline.json")).unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        std::fs::remove_dir_all(&root).ok();
    }
}
