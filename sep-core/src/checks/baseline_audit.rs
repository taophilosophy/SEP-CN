//! 基线完整性审计（自 `tools/baseline_audit.py` 迁移；宪法门 I／ADR-0045）。

use crate::{EXIT_OK, Envelope};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::path::Path;

fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    Ok(crate::hex_lower(Sha256::digest(&bytes)))
}

fn load_divergences(root: &Path) -> HashMap<String, Value> {
    let path = root.join("baseline/en-errata/divergences.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        return HashMap::new();
    };
    let Ok(data) = serde_json::from_str::<Value>(&text) else {
        return HashMap::new();
    };
    data.get("divergences")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|d| {
            let p = d.get("path")?.as_str()?.to_string();
            Some((p, d.clone()))
        })
        .collect()
}

pub fn run(root: &Path, slugs: &[String]) -> Envelope {
    let path = root.join("baseline/entries.json");
    let text = match std::fs::read_to_string(&path) {
        Ok(v) => v,
        Err(_) => {
            return Envelope::new("audit.baseline", EXIT_OK).with_data(json!({
                "audited": 0,
                "hash_ok": 0,
                "hash_fail": [],
                "missing_files": [],
                "error": "baseline/entries.json 不存在（先运行 fetch_entry）"
            }));
        }
    };
    let data: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("audit.baseline", EXIT_OK).with_data(json!({
                "audited": 0,
                "hash_ok": 0,
                "hash_fail": [],
                "missing_files": [],
                "error": format!("baseline/entries.json 非法 JSON：{err}")
            }));
        }
    };
    let entries = data
        .get("entries")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let want: HashSet<&str> = slugs.iter().map(String::as_str).collect();
    let recs: Vec<&Value> = entries
        .iter()
        .filter(|r| want.is_empty() || r.get("slug").and_then(|v| v.as_str()).is_some_and(|s| want.contains(s)))
        .collect();
    let seen: HashSet<&str> = recs.iter().filter_map(|r| r.get("slug")?.as_str()).collect();
    let absent: Vec<String> = want
        .iter()
        .filter(|s| !seen.contains(**s))
        .map(|s| (*s).to_string())
        .collect();
    let divs = load_divergences(root);
    let mut hash_ok = 0usize;
    let mut divergent_registered = 0usize;
    let mut hash_fail = Vec::new();
    let mut missing_files = Vec::new();
    for rec in &recs {
        let slug = rec.get("slug").and_then(|v| v.as_str()).unwrap_or("?");
        let files = rec.get("files").and_then(|v| v.as_array()).cloned().unwrap_or_default();
        for f in files {
            let Some(rel) = f.get("path").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(expected) = f.get("sha256").and_then(|v| v.as_str()) else {
                continue;
            };
            let full = root.join(rel);
            if !full.exists() {
                missing_files.push(json!({"slug": slug, "path": rel}));
                continue;
            }
            let actual = match sha256_file(&full) {
                Ok(v) => v,
                Err(err) => {
                    hash_fail.push(json!({"slug": slug, "path": rel, "error": err}));
                    continue;
                }
            };
            if actual == expected {
                hash_ok += 1;
            } else if let Some(div) = divs.get(rel) {
                let local = div.get("local_sha256").and_then(|v| v.as_str()).unwrap_or("");
                let upstream = div.get("upstream_sha256").and_then(|v| v.as_str()).unwrap_or("");
                if local == actual && upstream == expected {
                    divergent_registered += 1;
                    continue;
                }
                hash_fail.push(json!({
                    "slug": slug, "path": rel, "recorded": expected, "actual": actual,
                    "note": "已登记分歧但账目不符（须修账/搬运）"
                }));
            } else {
                hash_fail.push(json!({
                    "slug": slug, "path": rel, "recorded": expected, "actual": actual,
                    "note": "与原始钉不符且未登记分歧（ADR-0045）"
                }));
            }
        }
    }
    let mut out = json!({
        "audited": recs.len(),
        "hash_ok": hash_ok,
        "divergent_registered": divergent_registered,
        "hash_fail": hash_fail,
        "missing_files": missing_files,
        "at": crate::summary_sync::utcnow_iso(),
    });
    if !absent.is_empty() {
        out["not_in_baseline"] = json!(absent);
    }
    Envelope::new("audit.baseline", EXIT_OK).with_data(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn fixture(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-baseline-test-{}-{tag}-{nanos}", std::process::id()));
        fs::create_dir_all(root.join("baseline/en-errata")).expect("baseline");
        fs::create_dir_all(root.join("en/a")).expect("en");
        root
    }

    fn write_entries(root: &Path, sha: &str) {
        let data = json!({
            "entries": [{
                "slug": "a",
                "files": [{"path": "en/a/index.html", "sha256": sha}]
            }]
        });
        fs::write(
            root.join("baseline/entries.json"),
            serde_json::to_string(&data).unwrap(),
        )
        .expect("entries");
    }

    #[test]
    fn hash_ok_and_missing() {
        let root = fixture("ok");
        fs::write(root.join("en/a/index.html"), b"hello").expect("file");
        let sha = sha256_file(&root.join("en/a/index.html")).expect("sha");
        write_entries(&root, &sha);
        let env = run(&root, &[]);
        assert_eq!(env.data["hash_ok"], 1);
        assert_eq!(env.data["hash_fail"].as_array().unwrap().len(), 0);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn divergent_registered_is_not_fail() {
        let root = fixture("div");
        fs::write(root.join("en/a/index.html"), b"local").expect("file");
        let actual = sha256_file(&root.join("en/a/index.html")).expect("sha");
        write_entries(&root, "upstream");
        let div = json!({"divergences": [{
            "path": "en/a/index.html",
            "local_sha256": actual,
            "upstream_sha256": "upstream"
        }]});
        fs::write(
            root.join("baseline/en-errata/divergences.json"),
            serde_json::to_string(&div).unwrap(),
        )
        .expect("div");
        let env = run(&root, &[]);
        assert_eq!(env.data["divergent_registered"], 1);
        assert_eq!(env.data["hash_fail"].as_array().unwrap().len(), 0);
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
