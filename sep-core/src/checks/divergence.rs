//! 原始物分歧账核验（自 `tools/divergence.py verify` 迁移，ADR-0045/0062）。
//!
//! `baseline/entries.json` files[] 的原始钉 vs 当前文件 vs `divergences.json`；
//! `--deep` 加核 `base_snapshot` 或 `base_commit` 的原始字节。

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::Path;

const SCHEMA: &str = "sep-cn-divergences/1";

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn sha_of(root: &Path, rel: &str) -> Option<String> {
    let p = root.join(rel);
    std::fs::read(p).ok().map(|b| sha256_hex(&b))
}

struct Rec {
    slug: String,
    sha256: String,
}

fn ledger_index(root: &Path) -> Option<Vec<(String, Rec)>> {
    let text = std::fs::read_to_string(root.join("baseline").join("entries.json")).ok()?;
    let base: Value = serde_json::from_str(&text).ok()?;
    let mut out: Vec<(String, Rec)> = Vec::new();
    let mut pos: HashMap<String, usize> = HashMap::new();
    for r in base.get("entries")?.as_array()? {
        let slug = r.get("slug").and_then(|x| x.as_str()).unwrap_or("");
        for f in r.get("files").and_then(|x| x.as_array()).into_iter().flatten() {
            let (Some(path), Some(sha)) = (
                f.get("path").and_then(|x| x.as_str()),
                f.get("sha256").and_then(|x| x.as_str()),
            ) else {
                continue;
            };
            let rec = Rec {
                slug: slug.to_string(),
                sha256: sha.to_string(),
            };
            if let Some(&i) = pos.get(path) {
                out[i].1 = rec;
            } else {
                pos.insert(path.to_string(), out.len());
                out.push((path.to_string(), rec));
            }
        }
    }
    Some(out)
}

fn load_divergences(root: &Path) -> Vec<Value> {
    let p = root.join("baseline").join("en-errata").join("divergences.json");
    std::fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.get("divergences").and_then(|x| x.as_array()).cloned())
        .unwrap_or_default()
}

fn git_blob_sha(root: &Path, commit: &str, path: &str) -> Option<String> {
    let out = std::process::Command::new("git")
        .args(["show", &format!("{commit}:{path}")])
        .current_dir(root)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(sha256_hex(&out.stdout))
}

/// `divergence verify`：三账一致性；返回 (summary, 失败数)。
pub fn verify(root: &Path, deep: bool) -> (Value, usize) {
    let mut failures: Vec<Value> = Vec::new();
    let idx = ledger_index(root);
    let divs = load_divergences(root);
    let mut div_map: HashMap<String, Value> = HashMap::new();
    for d in &divs {
        let Some(p) = d.get("path").and_then(|x| x.as_str()) else { continue };
        if div_map.contains_key(p) {
            failures.push(json!({"path": p, "reason": "分歧账重复登记"}));
        }
        div_map.insert(p.to_string(), d.clone());
        if let Some(idx) = &idx
            && !idx.iter().any(|(path, _)| path == p)
        {
            failures.push(json!({"path": p, "reason": "分歧账路径不在 baseline/entries.json"}));
        }
    }
    let mut pristine = 0usize;
    let mut divergent = 0usize;
    let idx_list = idx.unwrap_or_else(|| {
        failures.push(json!({"path": "baseline/entries.json", "reason": "台账缺失（先 fetch_entry）"}));
        Vec::new()
    });
    for (p, rec) in &idx_list {
        let Some(actual) = sha_of(root, p) else {
            failures.push(json!({"path": p, "slug": rec.slug, "reason": "文件缺失"}));
            continue;
        };
        if actual == rec.sha256 {
            pristine += 1;
            if div_map.contains_key(p) {
                failures.push(json!({"path": p, "slug": rec.slug, "reason": "文件与原始钉一致但分歧账仍有登记（账已过时，须清理）"}));
            }
            continue;
        }
        let Some(d) = div_map.get(p) else {
            failures.push(json!({"path": p, "slug": rec.slug, "reason": "与原始钉不符且未登记分歧（静默改原文，ADR-0045 红灯）"}));
            continue;
        };
        divergent += 1;
        if d.get("upstream_sha256").and_then(|x| x.as_str()) != Some(rec.sha256.as_str()) {
            failures.push(json!({"path": p, "slug": rec.slug, "reason": "分歧账 upstream_sha256 与台账钉不符（钉已移动，搬运/修账未完成）"}));
        }
        if d.get("local_sha256").and_then(|x| x.as_str()) != Some(actual.as_str()) {
            failures.push(json!({"path": p, "slug": rec.slug, "reason": "分歧账 local_sha256 与现文件不符（登记后又改动）"}));
        }
        let base_commit = d.get("base_commit").and_then(|x| x.as_str()).unwrap_or("");
        let base_snapshot = d.get("base_snapshot").and_then(|x| x.as_str()).unwrap_or("");
        if base_commit.is_empty() && base_snapshot.is_empty() {
            failures.push(json!({"path": p, "slug": rec.slug, "reason": "缺 base_commit/base_snapshot 锚点"}));
        } else if deep {
            if !base_snapshot.is_empty() {
                match sha_of(root, base_snapshot) {
                    None => failures.push(json!({"path": p, "slug": rec.slug, "reason": "base_snapshot 快照缺失，原始字节不可核"})),
                    Some(bs) if bs != rec.sha256 => failures.push(json!({"path": p, "slug": rec.slug, "reason": "base_snapshot 快照 ≠ 原始钉（锚点有误）"})),
                    _ => {}
                }
            } else {
                match git_blob_sha(root, base_commit, p) {
                    None => failures.push(json!({"path": p, "slug": rec.slug, "reason": "base_commit 原始字节不可核（浅克隆或历史缺失）"})),
                    Some(bs) if bs != rec.sha256 => failures.push(json!({"path": p, "slug": rec.slug, "reason": "base_commit 的 blob ≠ 原始钉（登记证据有误）"})),
                    _ => {}
                }
            }
        }
    }
    let summary = json!({
        "schema": SCHEMA,
        "at": crate::summary_sync::utcnow_iso(),
        "checked": idx_list.len(),
        "pristine": pristine,
        "divergent": divergent,
        "registered": divs.len(),
        "failures": failures,
    });
    let n = summary["failures"].as_array().map_or(0, |x| x.len());
    (summary, n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha_hex_shape() {
        assert_eq!(sha256_hex(b"").len(), 64);
    }
}
