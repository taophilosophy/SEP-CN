//! 候选池术语性门禁（自 `tools/check_term_pool.py` 迁移，T068／specs/050）。
//!
//! 两条不变量（幂等只读）：
//! I1 无回归：status=new 的非人名候选不得违反 `termhood_ok`；
//! I2 可追溯：每条 `rejected:自动预筛-*` 的键须在 prescreen 全量撤销清单中。

use crate::term_hood::termhood_ok;
use crate::termbase::fold::norm_key;
use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const POOL: &str = "tasks/term-pool.json";
const RESULTS: &str = "specs/008-terminology-campaign/results";

fn latest_manifest(root: &Path) -> Option<PathBuf> {
    let dir = root.join(RESULTS);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name().is_some_and(|n| {
                        let s = n.to_string_lossy();
                        s.starts_with("prescreen-") && s.ends_with(".json")
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files.pop()
}

pub fn run(root: &Path, pool: Option<&str>, manifest: Option<&str>) -> Envelope {
    let pool_path = pool.map_or_else(|| root.join(POOL), |p| root.join(p));
    if !pool_path.is_file() {
        return Envelope::new("check.term-pool", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("候选池缺失: {}", pool_path.display()),
        )]);
    }
    let manifest_path = match manifest {
        Some(p) => Some(root.join(p)),
        None => latest_manifest(root),
    };
    let Ok(text) = std::fs::read_to_string(&pool_path) else {
        return Envelope::new("check.term-pool", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("读 {} 失败", pool_path.display()),
        )]);
    };
    let pool_json: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let cands = pool_json
        .get("candidates")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    let mut regress: Vec<(String, String)> = Vec::new();
    for c in &cands {
        let status = c.get("status").and_then(Value::as_str).unwrap_or("");
        if !status.starts_with("new") {
            continue;
        }
        let typ = c.get("type").and_then(Value::as_str).unwrap_or("");
        if typ == "person" {
            continue;
        }
        let en = c.get("en").and_then(Value::as_str).unwrap_or("");
        if !termhood_ok(en, typ) {
            regress.push((typ.to_string(), en.to_string()));
        }
    }

    let manifest_keys: Option<HashSet<String>> = manifest_path.as_ref().and_then(|p| {
        let text = std::fs::read_to_string(p).ok()?;
        let m: Value = serde_json::from_str(&text).ok()?;
        let mut keys = HashSet::new();
        if let Some(rej) = m.get("rejected").and_then(Value::as_object) {
            for list in rej.values() {
                if let Some(arr) = list.as_array() {
                    for k in arr {
                        if let Some(s) = k.as_str() {
                            keys.insert(norm_key(s));
                        }
                    }
                }
            }
        }
        Some(keys)
    });

    let mut orphan: Vec<String> = Vec::new();
    if let Some(keys) = &manifest_keys {
        for c in &cands {
            let status = c.get("status").and_then(Value::as_str).unwrap_or("");
            if !status.starts_with("rejected:自动预筛") {
                continue;
            }
            let en = c.get("en").and_then(Value::as_str).unwrap_or("");
            if !keys.contains(&norm_key(en)) {
                orphan.push(en.to_string());
            }
        }
    }
    let i1_count = regress.len();
    let i2_count = orphan.len();
    let ok = i1_count == 0 && i2_count == 0;
    let code = if ok { EXIT_OK } else { EXIT_VIOLATION };
    let mut env = Envelope::new("check.term-pool", code).with_data(json!({
        "pool": pool_path.strip_prefix(root).unwrap_or(&pool_path).to_string_lossy().replace('\\', "/"),
        "candidates": cands.len(),
        "manifest": manifest_path.as_ref().map(|p| p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")),
        "manifest_keys": manifest_keys.as_ref().map(HashSet::len),
        "i1_ok": i1_count == 0,
        "i1_count": i1_count,
        "i1": regress.iter().map(|(t, e)| json!({"type": t, "en": e})).collect::<Vec<_>>(),
        "i2_ok": i2_count == 0,
        "i2_count": i2_count,
        "i2": orphan,
        "ok": ok,
    }));
    if !ok {
        env = env.with_errors(vec![Diagnostic::error(
            "E_TERM_POOL",
            format!("候选池术语性门禁未通过：I1 违例 {i1_count}、I2 孤儿 {i2_count}"),
        )]);
    }
    env
}
