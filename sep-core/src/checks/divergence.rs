//! 原始物分歧账核验（自 `tools/divergence.py verify` 迁移，ADR-0045/0062）。
//!
//! `baseline/entries.json` files[] 的原始钉 vs 当前文件 vs `divergences.json`；
//! `--deep` 加核 `base_snapshot` 或 `base_commit` 的原始字节。

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::Path;

const SCHEMA: &str = "sep-cn-divergences/1";

type ShaFn<'a> = &'a dyn Fn(&str) -> Option<String>;
type BlobFn<'a> = &'a dyn Fn(&str, &str) -> Option<String>;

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
            // Python `ledger_index` 以 path 为键：重复路径覆盖取值、保留首次出现位置。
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

/// 纯核验核心（可单测）：`idx=None` 表示台账缺失。
fn check_consistency(
    idx: Option<&[(String, Rec)]>,
    divs: &[Value],
    sha_of: ShaFn<'_>,
    deep: bool,
    blob_sha: Option<BlobFn<'_>>,
    snapshot_sha: Option<ShaFn<'_>>,
) -> (Value, Vec<Value>) {
    let mut failures: Vec<Value> = Vec::new();
    let mut div_map: HashMap<String, &Value> = HashMap::new();
    for d in divs {
        let Some(p) = d.get("path").and_then(|x| x.as_str()) else {
            continue;
        };
        if div_map.contains_key(p) {
            failures.push(json!({"path": p, "reason": "分歧账重复登记"}));
        }
        div_map.insert(p.to_string(), d);
        if let Some(idx) = idx
            && !idx.iter().any(|(path, _)| path == p)
        {
            failures.push(json!({"path": p, "reason": "分歧账路径不在 baseline/entries.json"}));
        }
    }
    let mut pristine = 0usize;
    let mut divergent = 0usize;
    let empty: &[(String, Rec)] = &[];
    let list = match idx {
        Some(x) => x,
        None => {
            failures.push(json!({"path": "baseline/entries.json", "reason": "台账缺失（先 fetch_entry）"}));
            empty
        }
    };
    for (p, rec) in list {
        let Some(actual) = sha_of(p) else {
            failures.push(json!({"path": p, "slug": rec.slug.as_str(), "reason": "文件缺失"}));
            continue;
        };
        if actual == rec.sha256 {
            pristine += 1;
            if div_map.contains_key(p) {
                failures.push(json!({"path": p, "slug": rec.slug.as_str(), "reason": "文件与原始钉一致但分歧账仍有登记（账已过时，须清理）"}));
            }
            continue;
        }
        let Some(d) = div_map.get(p) else {
            failures.push(json!({"path": p, "slug": rec.slug.as_str(), "reason": "与原始钉不符且未登记分歧（静默改原文，ADR-0045 红灯）"}));
            continue;
        };
        divergent += 1;
        if d.get("upstream_sha256").and_then(|x| x.as_str()) != Some(rec.sha256.as_str()) {
            failures.push(json!({"path": p, "slug": rec.slug.as_str(), "reason": "分歧账 upstream_sha256 与台账钉不符（钉已移动，搬运/修账未完成）"}));
        }
        if d.get("local_sha256").and_then(|x| x.as_str()) != Some(actual.as_str()) {
            failures.push(json!({"path": p, "slug": rec.slug.as_str(), "reason": "分歧账 local_sha256 与现文件不符（登记后又改动）"}));
        }
        let base_commit = d.get("base_commit").and_then(|x| x.as_str()).unwrap_or("");
        let base_snapshot = d.get("base_snapshot").and_then(|x| x.as_str()).unwrap_or("");
        if base_commit.is_empty() && base_snapshot.is_empty() {
            failures.push(json!({"path": p, "slug": rec.slug.as_str(), "reason": "缺 base_commit/base_snapshot 锚点"}));
        } else if deep {
            if !base_snapshot.is_empty() {
                match snapshot_sha.and_then(|f| f(base_snapshot)) {
                    None => failures.push(json!({"path": p, "slug": rec.slug.as_str(), "reason": "base_snapshot 快照缺失，原始字节不可核"})),
                    Some(bs) if bs != rec.sha256 => failures.push(json!({"path": p, "slug": rec.slug.as_str(), "reason": "base_snapshot 快照 ≠ 原始钉（锚点有误）"})),
                    _ => {}
                }
            } else {
                match blob_sha.and_then(|f| f(base_commit, p)) {
                    None => failures.push(json!({"path": p, "slug": rec.slug.as_str(), "reason": "base_commit 原始字节不可核（浅克隆或历史缺失）"})),
                    Some(bs) if bs != rec.sha256 => failures.push(json!({"path": p, "slug": rec.slug.as_str(), "reason": "base_commit 的 blob ≠ 原始钉（登记证据有误）"})),
                    _ => {}
                }
            }
        }
    }
    let summary = json!({
        "schema": SCHEMA,
        "at": "",
        "checked": list.len(),
        "pristine": pristine,
        "divergent": divergent,
        "registered": divs.len(),
        "failures": failures.clone(),
    });
    (summary, failures)
}

/// `divergence verify`：三账一致性；返回 (summary, 失败数)。
pub fn verify(root: &Path, deep: bool) -> (Value, usize) {
    let idx = ledger_index(root);
    let divs = load_divergences(root);
    let sha = |p: &str| sha_of(root, p);
    let blob = |c: &str, p: &str| git_blob_sha(root, c, p);
    let snap = |sp: &str| sha_of(root, sp);
    let (mut summary, failures) = check_consistency(
        idx.as_deref(),
        &divs,
        &sha,
        deep,
        Some(&blob as BlobFn<'_>),
        Some(&snap as ShaFn<'_>),
    );
    summary["at"] = json!(crate::summary_sync::utcnow_iso());
    (summary, failures.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin() -> String {
        sha256_hex(b"upstream-bytes")
    }

    fn local() -> String {
        sha256_hex(b"upstream-bytes + errata")
    }

    fn other() -> String {
        sha256_hex(b"something-else")
    }

    fn idx() -> Vec<(String, Rec)> {
        vec![(
            "en/x/index.html".to_string(),
            Rec {
                slug: "x".to_string(),
                sha256: pin(),
            },
        )]
    }

    fn div_ok() -> Value {
        json!({
            "slug": "x",
            "path": "en/x/index.html",
            "upstream_sha256": pin(),
            "local_sha256": local(),
            "base_commit": "abc123",
            "commit": "def456",
        })
    }

    fn sha_from<'a>(files: &'a [(&'a str, &'a [u8])]) -> impl Fn(&str) -> Option<String> + 'a {
        move |p| {
            files
                .iter()
                .find(|(k, _)| *k == p)
                .map(|(_, b)| sha256_hex(b))
        }
    }

    fn has_reason(failures: &[Value], needle: &str) -> bool {
        failures
            .iter()
            .any(|f| f["reason"].as_str().is_some_and(|r| r.contains(needle)))
    }

    #[test]
    fn sha_hex_shape() {
        assert_eq!(sha256_hex(b"").len(), 64);
    }

    #[test]
    fn pristine_ok() {
        let files: &[(&str, &[u8])] = &[("en/x/index.html", &b"upstream-bytes"[..])];
        let sha = sha_from(files);
        let id = idx();
        let (s, f) = check_consistency(Some(id.as_slice()), &[], &sha, false, None, None);
        assert_eq!(s["pristine"], 1);
        assert_eq!(s["divergent"], 0);
        assert!(f.is_empty());
    }

    #[test]
    fn unregistered_divergence_fails() {
        let files: &[(&str, &[u8])] = &[("en/x/index.html", &b"upstream-bytes + errata"[..])];
        let sha = sha_from(files);
        let id = idx();
        let (s, f) = check_consistency(Some(id.as_slice()), &[], &sha, false, None, None);
        assert_eq!(s["divergent"], 0);
        assert!(has_reason(&f, "未登记分歧"));
    }

    #[test]
    fn registered_divergence_ok() {
        let files: &[(&str, &[u8])] = &[("en/x/index.html", &b"upstream-bytes + errata"[..])];
        let sha = sha_from(files);
        let id = idx();
        let divs = vec![div_ok()];
        let (s, f) = check_consistency(Some(id.as_slice()), &divs, &sha, false, None, None);
        assert_eq!(s["pristine"], 0);
        assert_eq!(s["divergent"], 1);
        assert!(f.is_empty());
    }

    #[test]
    fn stale_upstream_pin() {
        let files: &[(&str, &[u8])] = &[("en/x/index.html", &b"upstream-bytes + errata"[..])];
        let sha = sha_from(files);
        let id = idx();
        let mut d = div_ok();
        d["upstream_sha256"] = json!(other());
        let (_, f) = check_consistency(Some(id.as_slice()), &[d], &sha, false, None, None);
        assert!(has_reason(&f, "upstream_sha256 与台账钉不符"));
    }

    #[test]
    fn stale_local_sha() {
        let files: &[(&str, &[u8])] = &[("en/x/index.html", &b"upstream-bytes + errata"[..])];
        let sha = sha_from(files);
        let id = idx();
        let mut d = div_ok();
        d["local_sha256"] = json!(other());
        let (_, f) = check_consistency(Some(id.as_slice()), &[d], &sha, false, None, None);
        assert!(has_reason(&f, "local_sha256 与现文件不符"));
    }

    #[test]
    fn divergence_obsolete_after_restore() {
        let files: &[(&str, &[u8])] = &[("en/x/index.html", &b"upstream-bytes"[..])];
        let sha = sha_from(files);
        let id = idx();
        let (_, f) = check_consistency(Some(id.as_slice()), &[div_ok()], &sha, false, None, None);
        assert!(has_reason(&f, "账已过时"));
    }

    #[test]
    fn missing_file() {
        let sha = sha_from(&[]);
        let id = idx();
        let (_, f) = check_consistency(Some(id.as_slice()), &[], &sha, false, None, None);
        assert!(has_reason(&f, "文件缺失"));
    }

    #[test]
    fn duplicate_registration() {
        let files: &[(&str, &[u8])] = &[("en/x/index.html", &b"upstream-bytes + errata"[..])];
        let sha = sha_from(files);
        let id = idx();
        let divs = vec![div_ok(), div_ok()];
        let (_, f) = check_consistency(Some(id.as_slice()), &divs, &sha, false, None, None);
        assert!(has_reason(&f, "重复登记"));
    }

    #[test]
    fn missing_base_commit() {
        let files: &[(&str, &[u8])] = &[("en/x/index.html", &b"upstream-bytes + errata"[..])];
        let sha = sha_from(files);
        let id = idx();
        let mut d = div_ok();
        d["base_commit"] = Value::Null;
        let (_, f) = check_consistency(Some(id.as_slice()), &[d], &sha, false, None, None);
        assert!(has_reason(&f, "缺 base_commit/base_snapshot"));
    }

    #[test]
    fn deep_blob_mismatch() {
        let files: &[(&str, &[u8])] = &[("en/x/index.html", &b"upstream-bytes + errata"[..])];
        let sha = sha_from(files);
        let id = idx();
        let blob = |_: &str, _: &str| Some(other());
        let (_, f) = check_consistency(
            Some(id.as_slice()),
            &[div_ok()],
            &sha,
            true,
            Some(&blob as BlobFn<'_>),
            None,
        );
        assert!(has_reason(&f, "blob ≠ 原始钉"));
    }

    #[test]
    fn deep_blob_unavailable() {
        let files: &[(&str, &[u8])] = &[("en/x/index.html", &b"upstream-bytes + errata"[..])];
        let sha = sha_from(files);
        let id = idx();
        let blob = |_: &str, _: &str| None;
        let (_, f) = check_consistency(
            Some(id.as_slice()),
            &[div_ok()],
            &sha,
            true,
            Some(&blob as BlobFn<'_>),
            None,
        );
        assert!(has_reason(&f, "不可核"));
    }

    #[test]
    fn deep_snapshot_anchor_ok() {
        let files: &[(&str, &[u8])] = &[("en/x/index.html", &b"upstream-bytes + errata"[..])];
        let sha = sha_from(files);
        let id = idx();
        let mut d = div_ok();
        d["base_commit"] = Value::Null;
        d["base_snapshot"] = json!("specs/001-sep-sync-pipeline/results/upstream-snapshots/x-1.html");
        let snap = |_: &str| Some(pin());
        let (_, f) = check_consistency(
            Some(id.as_slice()),
            &[d],
            &sha,
            true,
            None,
            Some(&snap as ShaFn<'_>),
        );
        assert!(f.is_empty());
    }

    #[test]
    fn deep_snapshot_missing() {
        let files: &[(&str, &[u8])] = &[("en/x/index.html", &b"upstream-bytes + errata"[..])];
        let sha = sha_from(files);
        let id = idx();
        let mut d = div_ok();
        d["base_commit"] = Value::Null;
        d["base_snapshot"] = json!("specs/001-sep-sync-pipeline/results/upstream-snapshots/x-1.html");
        let snap = |_: &str| None;
        let (_, f) = check_consistency(
            Some(id.as_slice()),
            &[d],
            &sha,
            true,
            None,
            Some(&snap as ShaFn<'_>),
        );
        assert!(has_reason(&f, "快照缺失"));
    }

    #[test]
    fn unknown_divergence_path() {
        let files: &[(&str, &[u8])] = &[("en/x/index.html", &b"upstream-bytes"[..])];
        let sha = sha_from(files);
        let id = idx();
        let mut d = div_ok();
        d["path"] = json!("en/ghost/index.html");
        let (_, f) = check_consistency(Some(id.as_slice()), &[d], &sha, false, None, None);
        assert!(has_reason(&f, "不在 baseline"));
    }

    #[test]
    fn missing_ledger() {
        let sha = sha_from(&[]);
        let (_, f) = check_consistency(None, &[], &sha, false, None, None);
        assert!(has_reason(&f, "台账缺失"));
    }

    #[test]
    fn ledger_index_dedups_by_path_last_wins() {
        let root = std::env::temp_dir().join(format!("sep-divergence-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("baseline")).unwrap();
        let ledger = json!({
            "entries": [
                {"slug": "x", "files": [
                    {"path": "en/x.md", "sha256": "aaa"},
                    {"path": "en/x.md", "sha256": "bbb"}
                ]},
                {"slug": "y", "files": [{"path": "en/y.md", "sha256": "ccc"}]}
            ]
        });
        std::fs::write(
            root.join("baseline").join("entries.json"),
            serde_json::to_string(&ledger).unwrap(),
        )
        .unwrap();
        let idx = ledger_index(&root).unwrap();
        assert_eq!(idx.len(), 2);
        let rec = idx.iter().find(|(p, _)| p == "en/x.md").unwrap();
        assert_eq!(rec.1.sha256, "bbb");
        assert_eq!(rec.1.slug, "x");
        std::fs::remove_dir_all(&root).ok();
    }
}
