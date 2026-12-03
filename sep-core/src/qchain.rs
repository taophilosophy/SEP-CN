//! 六轴工序编排器（自 `tools/qchain.py` 迁移，ADR-0079）。
//!
//! 只编排不裁判：依次跑 cite／logic／grammar／register／measure／punct 六器，
//! 汇总为一张工单；`--gate` 追加各器门禁，任一失败退出 1。不写任务状态。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope, axis, checks};
use serde::Serialize;
use serde_json::{Value, json};
use std::path::Path;

const ORDER: [(&str, &str); 6] = [
    ("rv-03", "cite_audit.py"),
    ("rv-04", "logic_audit.py"),
    ("rv-05", "grammar_audit.py"),
    ("rv-06", "register_audit.py"),
    ("rv-07", "measure_audit.py"),
    ("rv-08", "punct_audit.py"),
];

fn run_check(root: &Path, node: &str, paths: &[String], gate: bool) -> Envelope {
    let paths = Some(paths);
    match node {
        "rv-03" => checks::cite::run(root, paths, false, gate, false, None),
        "rv-04" => checks::logic::run(root, paths, false, gate, 0, None),
        "rv-05" => checks::grammar::run(root, paths, false, gate, None),
        "rv-06" => checks::register::run(root, paths, false, gate, None),
        "rv-07" => checks::measure::run(root, paths, false, gate, None),
        _ => checks::punct::run(root, paths, false, gate, None),
    }
}

fn summarize(node: &str, data: &Value) -> Value {
    let files = data["files"].as_array().cloned().unwrap_or_default();
    let items: usize = match node {
        "rv-03" => files
            .iter()
            .map(|f| f["quote_level"].as_u64().unwrap_or(0) as usize)
            .sum(),
        "rv-04" => files
            .iter()
            .map(|f| f["sentences"].as_u64().unwrap_or(0) as usize)
            .sum(),
        _ => files
            .iter()
            .map(|f| f["issues"].as_u64().unwrap_or(0) as usize)
            .sum(),
    };
    json!({
        "files": files.len(),
        "items": items,
        "problems": data["problems"].as_array().map_or(0, Vec::len),
    })
}

fn to_indent1(v: &Value) -> Result<String, String> {
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    v.serialize(&mut ser).map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&buf).to_string())
}

/// CLI 入口：`sep qchain [paths...] [--all] [--gate] [--out PATH]`。
pub fn run(
    root: &Path,
    paths: &[String],
    all: bool,
    gate: bool,
    out: Option<&str>,
) -> Envelope {
    let targets: Vec<String> = if all {
        axis::target_paths(root, None)
            .into_iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect()
    } else {
        paths.to_vec()
    };
    if targets.is_empty() {
        return Envelope::new("qchain", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_NO_PATH", "需要路径或 --all")]);
    }

    let mut nodes = serde_json::Map::new();
    let mut fails = 0usize;
    for (node, tool) in ORDER {
        let env = run_check(root, node, &targets, gate);
        let rc = env.exit_code;
        if rc == EXIT_VIOLATION {
            fails += 1;
        }
        let problems: Vec<Value> = env.data["problems"]
            .as_array()
            .into_iter()
            .flatten()
            .take(20)
            .cloned()
            .collect();
        nodes.insert(
            node.to_string(),
            json!({
                "tool": tool,
                "rc": rc,
                "summary": summarize(node, &env.data),
                "problems": problems,
            }),
        );
    }
    let doc = json!({
        "schema": "qchain/v1",
        "gate": gate,
        "nodes": nodes,
        "failed_nodes": fails,
    });

    let dst = match out {
        Some(p) => {
            let pb = Path::new(p);
            if pb.is_absolute() {
                pb.to_path_buf()
            } else {
                root.join(pb)
            }
        }
        None => root.join("state").join("axis").join("qchain-latest.json"),
    };
    if let Some(dir) = dst.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    match to_indent1(&doc) {
        Ok(text) => {
            if let Err(e) = std::fs::write(&dst, text) {
                return Envelope::new("qchain", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_WRITE", e.to_string())]);
            }
        }
        Err(e) => {
            return Envelope::new("qchain", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_JSON", e)]);
        }
    }
    let code = if gate && fails > 0 {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    Envelope::new("qchain", code).with_data(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indent1_matches_python_json_dump() {
        let v = json!({"a": 1, "b": ["x"]});
        assert_eq!(
            to_indent1(&v).unwrap(),
            "{\n \"a\": 1,\n \"b\": [\n  \"x\"\n ]\n}"
        );
    }

    #[test]
    fn summary_counts_items_by_node() {
        let data = json!({
            "files": [{"quote_level": 2}, {"quote_level": 3}],
            "problems": ["p1", "p2"]
        });
        let s = summarize("rv-03", &data);
        assert_eq!(s["files"], 2);
        assert_eq!(s["items"], 5);
        assert_eq!(s["problems"], 2);
        let data = json!({"files": [{"issues": 4}], "problems": []});
        assert_eq!(summarize("rv-06", &data)["items"], 4);
    }

    #[test]
    fn no_paths_is_input_missing() {
        let root = std::env::temp_dir();
        let env = run(&root, &[], false, false, None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
    }
}
