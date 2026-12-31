//! 候选池术语性门禁（自 `tools/check_term_pool.py` 迁移，T068／specs/050）。
//!
//! 两条不变量（幂等只读）：
//! I1 无回归：status=new 的非人名候选不得违反 `termhood_ok`；
//! I2 可追溯：每条 `rejected:自动预筛-*` 的键须在 prescreen 全量撤销清单中。

use crate::term_hood::termhood_ok;
use crate::termbase::fold::norm_key;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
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
        Some(p) => root.join(p),
        None => match latest_manifest(root) {
            Some(p) => p,
            None => {
                return Envelope::new("check.term-pool", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                    "E_INPUT_MISSING",
                    format!("未找到 prescreen manifest（{RESULTS}/prescreen-*.json）；用 --manifest 指定"),
                )]);
            }
        },
    };
    let Ok(text) = std::fs::read_to_string(&pool_path) else {
        return Envelope::new("check.term-pool", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("读 {} 失败", pool_path.display()),
        )]);
    };
    let pool_json: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.term-pool", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_PARSE",
                format!("候选池不可解析: {} ({e})", pool_path.display()),
            )]);
        }
    };
    let cands = match pool_json.get("candidates").and_then(Value::as_array) {
        Some(arr) => arr.clone(),
        None => {
            return Envelope::new("check.term-pool", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_DATA_ERROR",
                format!("候选池缺少 candidates 数组: {}", pool_path.display()),
            )]);
        }
    };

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

    let Ok(manifest_text) = std::fs::read_to_string(&manifest_path) else {
        return Envelope::new("check.term-pool", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("读 manifest 失败: {}", manifest_path.display()),
        )]);
    };
    let manifest_json: Value = match serde_json::from_str(&manifest_text) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.term-pool", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_PARSE",
                format!("manifest 不可解析: {} ({e})", manifest_path.display()),
            )]);
        }
    };
    let mut manifest_keys: HashSet<String> = HashSet::new();
    if let Some(rej) = manifest_json.get("rejected").and_then(Value::as_object) {
        for list in rej.values() {
            if let Some(arr) = list.as_array() {
                for k in arr {
                    if let Some(s) = k.as_str() {
                        manifest_keys.insert(norm_key(s));
                    }
                }
            }
        }
    }

    if cands.is_empty() {
        return Envelope::new("check.term-pool", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_DATA_ERROR",
            format!(
                "候选池 candidates 为空数组（截断或损坏），拒绝判绿: {}",
                pool_path.display()
            ),
        )]);
    }

    let mut orphan: Vec<String> = Vec::new();
    for c in &cands {
        let status = c.get("status").and_then(Value::as_str).unwrap_or("");
        if !status.starts_with("rejected:自动预筛") {
            continue;
        }
        let en = c.get("en").and_then(Value::as_str).unwrap_or("");
        if !manifest_keys.contains(&norm_key(en)) {
            orphan.push(en.to_string());
        }
    }
    let i1_count = regress.len();
    let i2_count = orphan.len();
    let ok = i1_count == 0 && i2_count == 0;
    let code = if ok { EXIT_OK } else { EXIT_VIOLATION };
    let mut env = Envelope::new("check.term-pool", code).with_data(json!({
        "pool": pool_path.strip_prefix(root).unwrap_or(&pool_path).to_string_lossy().replace('\\', "/"),
        "candidates": cands.len(),
        "manifest": manifest_path.strip_prefix(root).unwrap_or(&manifest_path).to_string_lossy().replace('\\', "/"),
        "manifest_keys": manifest_keys.len(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-tpool-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        fs::write(p, content).expect("write");
    }

    #[test]
    fn missing_pool_reports_input_missing() {
        let root = unique("missing");
        let env = run(&root, None, None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn pool_passes_when_candidates_termhood_ok_and_no_orphans() {
        let root = unique("ok");
        write(
            &root,
            "tasks/term-pool.json",
            &json!({"candidates": [
                {"status": "new", "type": "quoted", "en": "supervenience"},
                {"status": "new", "type": "person", "en": "the argument is valid"},
                {"status": "rejected:自动预筛-短语", "en": "make a difference"},
                {"status": "done", "type": "phrase", "en": "good"}
            ]})
            .to_string(),
        );
        write(
            &root,
            "specs/008-terminology-campaign/results/prescreen-2026-12-01.json",
            &json!({"rejected": {"短语": ["make a difference"]}}).to_string(),
        );
        let env = run(&root, None, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.data);
        assert_eq!(env.data["candidates"], 4);
        assert_eq!(env.data["i1_count"], 0);
        assert_eq!(env.data["i2_count"], 0);
        assert_eq!(env.data["manifest_keys"], 1);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn pool_flags_regression_and_orphan_when_manifest_given() {
        let root = unique("bad");
        write(
            &root,
            "tasks/term-pool.json",
            &json!({"candidates": [
                {"status": "new", "type": "phrase", "en": "the argument is valid"},
                {"status": "rejected:自动预筛-短语", "en": "natural kind"}
            ]})
            .to_string(),
        );
        write(
            &root,
            "specs/008-terminology-campaign/results/prescreen-2026-12-01.json",
            &json!({"rejected": {"短语": []}}).to_string(),
        );
        let env = run(&root, None, None);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["i1_count"], 1);
        assert_eq!(env.data["i2_count"], 1);
        assert_eq!(env.data["i1"][0]["en"], "the argument is valid");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn pool_uses_latest_prescreen_manifest() {
        let root = unique("latest");
        write(
            &root,
            "tasks/term-pool.json",
            &json!({"candidates": [{"status": "rejected:自动预筛-短语", "en": "natural kind"}]}).to_string(),
        );
        write(
            &root,
            "specs/008-terminology-campaign/results/prescreen-2026-11-01.json",
            &json!({"rejected": {}}).to_string(),
        );
        write(
            &root,
            "specs/008-terminology-campaign/results/prescreen-2026-12-01.json",
            &json!({"rejected": {"短语": ["natural kind"]}}).to_string(),
        );
        let env = run(&root, None, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.data);
        assert!(
            env.data["manifest"]
                .as_str()
                .expect("manifest")
                .ends_with("prescreen-2026-12-01.json")
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn invalid_pool_json_reports_data_error() {
        let root = unique("badpool");
        write(&root, "tasks/term-pool.json", "{not json");
        write(
            &root,
            "specs/008-terminology-campaign/results/prescreen-2026-12-01.json",
            &json!({"rejected": {}}).to_string(),
        );
        let env = run(&root, None, None);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        assert!(!env.errors.is_empty());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn pool_missing_candidates_array_reports_data_error() {
        let root = unique("nocands");
        write(&root, "tasks/term-pool.json", "{}");
        write(
            &root,
            "specs/008-terminology-campaign/results/prescreen-2026-12-01.json",
            &json!({"rejected": {}}).to_string(),
        );
        let env = run(&root, None, None);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        assert!(!env.errors.is_empty());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn missing_manifest_reports_input_missing() {
        let root = unique("nomanifest");
        write(&root, "tasks/term-pool.json", &json!({"candidates": []}).to_string());
        let env = run(&root, None, None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        assert!(!env.errors.is_empty());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn unreadable_or_invalid_manifest_is_reported() {
        let root = unique("badmanifest");
        write(&root, "tasks/term-pool.json", &json!({"candidates": []}).to_string());
        let rel = "specs/008-terminology-campaign/results/prescreen-2026-12-01.json";
        let missing = run(&root, None, Some(rel));
        assert_eq!(missing.exit_code, EXIT_INPUT_MISSING, "{:?}", missing.errors);
        write(&root, rel, "{bad json");
        let invalid = run(&root, None, None);
        assert_eq!(invalid.exit_code, EXIT_DATA_ERROR, "{:?}", invalid.errors);
        fs::remove_dir_all(&root).ok();
    }
}
