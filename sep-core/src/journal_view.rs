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

fn fold_pass(path: &Path, reg: &Registry) -> Result<BTreeSet<String>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("读取失败：{e}"))?;
    let mut done = BTreeSet::new();
    for (lineno, line) in text
        .lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.trim()))
        .filter(|(_, l)| !l.is_empty())
    {
        let ev = serde_json::from_str::<Value>(line).map_err(|e| format!("第 {lineno} 行非法 JSON：{e}"))?;
        if ev["type"].as_str() == Some("pass")
            && let Some(n) = ev["node"].as_str()
        {
            done.insert(reg.try_identifier(n).unwrap_or_else(|| n.to_string()));
        }
    }
    Ok(done)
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
        return Envelope::new("journal.view", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_PIPELINE", "输入缺失: rules/pipeline.json")]);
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
            return Envelope::new("journal.view", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_NAMING", e)]);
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
    let mut invalid_details: Vec<String> = Vec::new();

    for path in &files {
        let slug = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        // 与 progress 的 load_journal 同口径：坏行即整份文件排除，不保留半截 pass 集合。
        let done = match fold_pass(path, &reg) {
            Ok(done) => done,
            Err(err) => {
                invalid_details.push(format!("{slug}: {err}"));
                continue;
            }
        };
        total += 1;
        for n in &done {
            *node_count.entry(n.clone()).or_default() += 1;
        }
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

    let invalid_files = invalid_details.len();
    let warnings: Vec<Diagnostic> = invalid_details
        .iter()
        .map(|m| Diagnostic::warn("E_JOURNAL_INVALID", format!("journal 文件整份排除：{m}")))
        .collect();
    let mut envelope = Envelope::new("journal.view", EXIT_OK).with_data(json!({
        "total": total,
        "core_done": core_done.len(),
        "mandatory_ok": mand_ok,
        "saturate": saturate,
        "node_count": node_count,
        "core_done_slugs": core_done,
        "invalid_files": invalid_files,
        "invalid_details": invalid_details,
    }));
    if !warnings.is_empty() {
        envelope = envelope.with_warnings(warnings);
    }
    envelope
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

    #[test]
    fn invalid_json_line_excludes_whole_file_and_reports_counts() {
        // D-26 回归：坏行后曾 break，前半段 pass 仍计入且无任何错误；现按 progress 整份排除并出诊断。
        let root = setup("badline");
        std::fs::write(
            root.join("journal").join("a").join("b.ndjson"),
            "{\"type\":\"pass\",\"node\":\"tr-02\"}\n{not json\n{\"type\":\"pass\",\"node\":\"tr-03\"}\n",
        )
        .unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["total"], 1, "坏文件不计入有效总数：{}", env.data);
        assert_eq!(env.data["invalid_files"], 1);
        assert_eq!(
            env.data["node_count"]["tr-02"], 1,
            "坏行前的 pass 不得计入：{}",
            env.data
        );
        let details = env.data["invalid_details"].as_array().expect("invalid_details");
        assert_eq!(details.len(), 1);
        assert!(
            details[0].as_str().unwrap_or("").contains("b: 第 2 行非法 JSON"),
            "{details:?}"
        );
        assert!(
            env.warnings.iter().any(|w| w.message.contains("第 2 行非法 JSON")),
            "{:?}",
            env.warnings
        );
        std::fs::remove_dir_all(&root).ok();
    }
}
