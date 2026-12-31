//! 原始物分歧账核验（自 `tools/divergence.py verify` 迁移，ADR-0045/0062）。
//!
//! `baseline/entries.json` files[] 的原始钉 vs 当前文件 vs `divergences.json`；
//! `--deep` 加核 `base_snapshot` 或 `base_commit` 的原始字节。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::Path;

const SCHEMA: &str = "sep-cn-divergences/1";

type ShaFn<'a> = &'a dyn Fn(&str) -> Option<String>;
type BlobFn<'a> = &'a dyn Fn(&str, &str) -> Option<String>;

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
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
        let Some(files) = r.get("files").and_then(|x| x.as_array()) else {
            // entry 缺 files 键或 files 非数组同样不得静默跳过（B06 补遗）。
            return None;
        };
        for f in files {
            let (Some(path), Some(sha)) = (
                f.get("path").and_then(|x| x.as_str()),
                f.get("sha256").and_then(|x| x.as_str()),
            ) else {
                // 畸形 files[] 记录不得被静默丢弃（否则删字段即可逃过钉校验）。
                return None;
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

fn load_divergences(root: &Path) -> Result<Vec<Value>, String> {
    let rel = "baseline/en-errata/divergences.json";
    let p = root.join("baseline").join("en-errata").join("divergences.json");
    let text = std::fs::read_to_string(&p).map_err(|e| format!("分歧账簿不可读（{rel}）：{e}"))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("分歧账簿非法 JSON（{rel}）：{e}"))?;
    v.get("divergences")
        .and_then(|x| x.as_array())
        .cloned()
        .ok_or_else(|| format!("分歧账簿缺 divergences 数组（{rel}）"))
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
        Some(x) => {
            if x.is_empty() {
                failures.push(json!({"path": "baseline/entries.json", "reason": "台账条目为空（拒绝空集假绿）"}));
            }
            x
        }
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
    let (divs, div_error) = match load_divergences(root) {
        Ok(v) => (v, None),
        Err(e) => (Vec::new(), Some(e)),
    };
    let sha = |p: &str| sha_of(root, p);
    let blob = |c: &str, p: &str| git_blob_sha(root, c, p);
    let snap = |sp: &str| sha_of(root, sp);
    let (mut summary, mut failures) = check_consistency(
        idx.as_deref(),
        &divs,
        &sha,
        deep,
        Some(&blob as BlobFn<'_>),
        Some(&snap as ShaFn<'_>),
    );
    if let Some(e) = div_error {
        failures.push(json!({"path": "baseline/en-errata/divergences.json", "reason": e}));
        summary["failures"] = json!(failures.clone());
    }
    summary["at"] = json!(crate::summary_sync::utcnow_iso());
    (summary, failures.len())
}

fn load_divergences_doc(root: &Path) -> Value {
    let p = root.join("baseline").join("en-errata").join("divergences.json");
    std::fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .unwrap_or_else(|| json!({"schema": SCHEMA, "updated_at": null, "divergences": []}))
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    crate::atomic_file::write_atomic_str(path, text).map_err(|e| format!("替换失败 {}：{e}", path.display()))
}

fn save_divergences(root: &Path, doc: &Value) -> Result<(), String> {
    let mut doc = doc.clone();
    doc["schema"] = json!(SCHEMA);
    doc["updated_at"] = json!(crate::summary_sync::utcnow_iso());
    let p = root.join("baseline").join("en-errata").join("divergences.json");
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
    crate::atomic_file::write_atomic_str(&p, &text).map_err(|e| format!("{}: {e}", p.display()))
}

fn git_stdout(root: &Path, args: &[String]) -> Option<String> {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

fn git_subject(root: &Path, commit: Option<&str>, path: &str) -> Result<(String, String), String> {
    let args: Vec<String> = match commit {
        Some(c) => vec!["log".into(), "-1".into(), "--format=%H%n%s".into(), c.into()],
        None => vec![
            "log".into(),
            "-1".into(),
            "--format=%H%n%s".into(),
            "--".into(),
            path.into(),
        ],
    };
    let Some(text) = git_stdout(root, &args) else {
        return Err(match commit {
            Some(c) => format!("提交 {c} 不可解析"),
            None => format!("{path} 无提交史"),
        });
    };
    let mut lines = text.lines();
    let Some(h) = lines.next() else {
        return Err(format!("{path} 无提交史"));
    };
    let subject = lines.next().unwrap_or("").trim().to_string();
    Ok((h.trim().to_string(), subject))
}

fn find_base_commit(root: &Path, path: &str, want: &str) -> Option<String> {
    let args = vec!["log".into(), "--format=%H".into(), "--".into(), path.into()];
    let text = git_stdout(root, &args)?;
    for c in text.split_whitespace() {
        let out = std::process::Command::new("git")
            .args(["show", &format!("{c}:{path}")])
            .current_dir(root)
            .output()
            .ok()?;
        if out.status.success() && sha256_hex(&out.stdout) == want {
            return Some(c.to_string());
        }
    }
    None
}

type LedgerRecords = std::collections::HashMap<String, (String, String, Option<u64>)>;

fn ledger_records(root: &Path) -> Option<LedgerRecords> {
    let text = std::fs::read_to_string(root.join("baseline").join("entries.json")).ok()?;
    let base: Value = serde_json::from_str(&text).ok()?;
    let mut out = std::collections::HashMap::new();
    for r in base["entries"].as_array().into_iter().flatten() {
        let slug = r["slug"].as_str().unwrap_or("").to_string();
        for f in r["files"].as_array().into_iter().flatten() {
            let (Some(path), Some(sha)) = (f["path"].as_str(), f["sha256"].as_str()) else {
                continue;
            };
            out.insert(path.to_string(), (slug.clone(), sha.to_string(), f["bytes"].as_u64()));
        }
    }
    if out.is_empty() { None } else { Some(out) }
}

/// `divergence list`：概览。
pub fn list(root: &Path) -> Envelope {
    let doc = load_divergences_doc(root);
    let n = doc["divergences"].as_array().map_or(0, Vec::len);
    Envelope::new("check.divergence.list", EXIT_OK).with_data(json!({
        "schema": SCHEMA,
        "updated_at": doc["updated_at"],
        "count": n,
        "divergences": doc["divergences"],
    }))
}

/// `divergence register <path>...`：登记批准分歧。
pub fn register(root: &Path, paths: &[String], commit: Option<&str>, reason: Option<&str>) -> Envelope {
    let Some(records) = ledger_records(root) else {
        return Envelope::new("check.divergence.register", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_LEDGER",
            "baseline/entries.json 缺失或为空台账",
        )]);
    };
    let mut doc = load_divergences_doc(root);
    let mut known: std::collections::HashSet<String> = doc["divergences"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| d["path"].as_str().map(str::to_string))
        .collect();
    let mut added = Vec::new();
    for raw in paths {
        let p = raw.replace('\\', "/");
        let Some((slug, pin, bytes)) = records.get(&p) else {
            return Envelope::new("check.divergence.register", EXIT_INPUT_MISSING).with_errors(vec![
                Diagnostic::error("E_PATH", format!("{p} 不在台账，先 fetch_entry")),
            ]);
        };
        let full = root.join(&p);
        if !full.is_file() {
            return Envelope::new("check.divergence.register", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_MISSING", format!("{p} 文件缺失"))]);
        }
        let actual = sha256_hex(&std::fs::read(&full).unwrap_or_default());
        if actual == *pin {
            return Envelope::new("check.divergence.register", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_SAME", format!("{p} 与原始钉一致，无需登记"))]);
        }
        if known.contains(&p) {
            return Envelope::new("check.divergence.register", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_DUP", format!("{p} 已登记"))]);
        }
        let (c, subject) = match git_subject(root, commit, &p) {
            Ok(v) => v,
            Err(e) => {
                return Envelope::new("check.divergence.register", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_GIT", e)]);
            }
        };
        let Some(base) = find_base_commit(root, &p, pin) else {
            return Envelope::new("check.divergence.register", EXIT_INPUT_MISSING).with_errors(vec![
                Diagnostic::error(
                    "E_BASE",
                    format!(
                        "{p} 在提交史中找不到原始字节（钉 {}…）",
                        pin.chars().take(12).collect::<String>()
                    ),
                ),
            ]);
        };
        let entry = json!({
            "slug": slug,
            "path": p,
            "upstream_sha256": pin,
            "local_sha256": actual,
            "bytes": {"upstream": bytes, "local": std::fs::metadata(&full).map(|m| m.len()).ok()},
            "commit": c,
            "subject": subject,
            "base_commit": base,
            "reason": reason,
            "registered_at": crate::summary_sync::utcnow_iso(),
        });
        if let Some(arr) = doc["divergences"].as_array_mut() {
            arr.push(entry);
        } else {
            doc["divergences"] = json!([entry]);
        }
        known.insert(p.clone());
        added.push(p);
    }
    if !added.is_empty()
        && let Err(e) = save_divergences(root, &doc)
    {
        return Envelope::new("check.divergence.register", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_WRITE", e)]);
    }
    Envelope::new("check.divergence.register", EXIT_OK).with_data(json!({"registered": added}))
}

/// `divergence unregister <path>`：注销登记，留 tombstone。
pub fn unregister(root: &Path, path: &str, reason: Option<&str>) -> Envelope {
    let p = path.replace('\\', "/");
    let mut doc = load_divergences_doc(root);
    let Some(arr) = doc["divergences"].as_array_mut() else {
        return Envelope::new("check.divergence.unregister", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_NOT_FOUND", format!("{p} 未登记分歧"))]);
    };
    let Some(pos) = arr.iter().position(|d| d["path"].as_str() == Some(p.as_str())) else {
        return Envelope::new("check.divergence.unregister", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_NOT_FOUND", format!("{p} 未登记分歧"))]);
    };
    let mut hit = arr.remove(pos);
    hit["unregistered_at"] = json!(crate::summary_sync::utcnow_iso());
    hit["unregister_reason"] = json!(reason);
    if !doc["tombstones"].is_array() {
        doc["tombstones"] = json!([]);
    }
    if let Some(t) = doc["tombstones"].as_array_mut() {
        t.push(hit);
    }
    if let Err(e) = save_divergences(root, &doc) {
        return Envelope::new("check.divergence.unregister", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_WRITE", e)]);
    }
    Envelope::new("check.divergence.unregister", EXIT_OK).with_data(json!({"unregistered": p, "reason": reason}))
}

fn pristine_bytes(root: &Path, d: &Value, p: &str) -> Result<Vec<u8>, String> {
    if let Some(snap) = d["base_snapshot"].as_str().filter(|s| !s.is_empty()) {
        return std::fs::read(root.join(snap)).map_err(|e| format!("原始字节不可取（{snap}）：{e}"));
    }
    let Some(base) = d["base_commit"].as_str().filter(|s| !s.is_empty()) else {
        return Err("原始字节不可取（锚点缺失）".into());
    };
    let out = std::process::Command::new("git")
        .args(["show", &format!("{base}:{p}")])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git show 失败：{e}"))?;
    if !out.status.success() {
        return Err(format!("原始字节不可取（base_commit {base}）"));
    }
    Ok(out.stdout)
}

fn three_way_merge(
    base: &[u8],
    ours: &[u8],
    theirs: &[u8],
    labels: (&str, &str, &str),
) -> Result<(Vec<u8>, i32), String> {
    // 唯一临时目录：进程内并发测试会同时调用本函数；只用 pid＋秒级时间戳会在
    // 同秒内碰撞，先删目录的一方让另一方的 `git merge-file` 失败（退出码 128）。
    // 故加入全局原子计数与纳秒时间戳，确保每个调用独占目录。
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("divcarry-{}-{nanos}-{seq}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let result = (|| {
        for (name, data) in [("base", base), ("ours", ours), ("theirs", theirs)] {
            std::fs::write(dir.join(name), data).map_err(|e| e.to_string())?;
        }
        let out = std::process::Command::new("git")
            .current_dir(&dir)
            .args([
                "merge-file",
                "-p",
                "-L",
                &format!("local({})", labels.0),
                "-L",
                &format!("base({})", labels.1),
                "-L",
                &format!("upstream({})", labels.2),
                "ours",
                "base",
                "theirs",
            ])
            .output()
            .map_err(|e| format!("git merge-file 失败：{e}"))?;
        let code = out.status.code().unwrap_or(-1);
        Ok((out.stdout, code))
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

/// `divergence carry <path> --new <snapshot> [--merged <file>]`：逆向补丁搬运。
pub fn carry(root: &Path, path: &str, new_path: &str, merged_path: Option<&str>) -> Envelope {
    let p = path.replace('\\', "/");
    let mut doc = load_divergences_doc(root);
    let Some(pos) = doc["divergences"]
        .as_array()
        .into_iter()
        .flatten()
        .position(|d| d["path"].as_str() == Some(p.as_str()))
    else {
        return Envelope::new("check.divergence.carry", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_NOT_FOUND", format!("{p} 未登记分歧"))]);
    };
    let mut d = doc["divergences"][pos].clone();
    let full = root.join(&p);
    if !full.is_file() {
        return Envelope::new("check.divergence.carry", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_MISSING", format!("{p} 文件缺失"))]);
    }
    let ours = std::fs::read(&full).unwrap_or_default();
    let ours_sha = sha256_hex(&ours);
    if d["local_sha256"].as_str() != Some(ours_sha.as_str()) {
        return Envelope::new("check.divergence.carry", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_LOCAL",
            format!("{p} 现文件与账目 local_sha256 不符（登记后又被改），先核对"),
        )]);
    }
    let theirs = match std::fs::read(new_path) {
        Ok(b) => b,
        Err(_) => {
            return Envelope::new("check.divergence.carry", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_NEW",
                format!("新上游快照 {new_path} 不存在"),
            )]);
        }
    };
    let new_sha = sha256_hex(&theirs);
    if d["upstream_sha256"].as_str() == Some(new_sha.as_str()) {
        return Envelope::new("check.divergence.carry", EXIT_OK).with_data(json!({
            "carry": p,
            "result": "unchanged",
            "note": "新上游与原始钉一致，无需搬运",
        }));
    }
    let base = match pristine_bytes(root, &d, &p) {
        Ok(b) => b,
        Err(e) => {
            return Envelope::new("check.divergence.carry", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_BASE", e)]);
        }
    };
    let local8 = &ours_sha[..ours_sha.len().min(8)];
    let up8 = d["upstream_sha256"].as_str().unwrap_or("").get(..8).unwrap_or("");
    let new8 = &new_sha[..new_sha.len().min(8)];
    let (merged, conflicts) = if let Some(mp) = merged_path {
        match std::fs::read(mp) {
            Ok(b) => (b, 0),
            Err(e) => {
                return Envelope::new("check.divergence.carry", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_MERGED", e.to_string())]);
            }
        }
    } else {
        match three_way_merge(&base, &ours, &theirs, (local8, up8, new8)) {
            Ok((_m, c)) if c < 0 => {
                return Envelope::new("check.divergence.carry", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_MERGE", "git merge-file 失败")]);
            }
            Ok(v) => v,
            Err(e) => {
                return Envelope::new("check.divergence.carry", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_MERGE", e)]);
            }
        }
    };
    let merged_sha = sha256_hex(&merged);
    if conflicts > 0 {
        let outdir = root.join("script").join("tmp");
        if let Err(e) = std::fs::create_dir_all(&outdir) {
            return Envelope::new("check.divergence.carry", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_WRITE",
                format!("建冲突件目录 {} 失败：{e}", outdir.display()),
            )]);
        }
        let stamp: String = crate::summary_sync::utcnow_iso()
            .chars()
            .filter(|c| !matches!(c, ':' | '-'))
            .collect();
        let slug = d["slug"].as_str().unwrap_or("");
        let stem = format!("carry-{slug}-{stamp}");
        let cf = outdir.join(format!("{stem}.html"));
        let of = outdir.join(format!("{stem}-ours.html"));
        let tf = outdir.join(format!("{stem}-theirs.html"));
        for (path, bytes) in [(&cf, &merged), (&of, &ours), (&tf, &theirs)] {
            if let Err(e) = crate::atomic_file::write_atomic(path, bytes) {
                return Envelope::new("check.divergence.carry", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                    "E_WRITE",
                    format!("写冲突件 {} 失败：{e}", path.display()),
                )]);
            }
        }
        return Envelope::new("check.divergence.carry", EXIT_DATA_ERROR).with_data(json!({
            "carry": p,
            "result": "conflict",
            "conflicts": conflicts,
            "conflict_file": rel(root, &cf),
            "ours_file": rel(root, &of),
            "theirs_file": rel(root, &tf),
            "note": format!("人工解决后复跑: sep check divergence carry {p} --new {new_path} --merged <解决件>"),
        }));
    }
    if merged_sha == ours_sha {
        return Envelope::new("check.divergence.carry", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_SUSPICIOUS",
            "合并结果与本地一致（上游变更未体现，可疑）",
        )]);
    }
    let stamp: String = crate::summary_sync::utcnow_iso()
        .chars()
        .filter(|c| !matches!(c, ':' | '-'))
        .collect();
    let slug = d["slug"].as_str().unwrap_or("").to_string();
    let snap_rel = format!("specs/001-sep-sync-pipeline/results/upstream-snapshots/{slug}-{stamp}.html");
    let snap_path = root.join(&snap_rel);
    if snap_path.exists() {
        return Envelope::new("check.divergence.carry", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_SNAP",
            format!("快照 {snap_rel} 已存在，拒绝覆盖"),
        )]);
    }
    if let Some(dir) = snap_path.parent()
        && let Err(e) = std::fs::create_dir_all(dir)
    {
        return Envelope::new("check.divergence.carry", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_WRITE",
            format!("建快照目录 {} 失败：{e}", dir.display()),
        )]);
    }
    if let Err(e) = crate::atomic_file::write_atomic(&snap_path, &theirs) {
        return Envelope::new("check.divergence.carry", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_WRITE",
            format!("写快照 {} 失败：{e}", snap_path.display()),
        )]);
    }
    if let Err(e) = crate::atomic_file::write_atomic(&full, &merged) {
        let mut errs = vec![Diagnostic::error(
            "E_WRITE",
            format!("写回 {} 失败：{e}", full.display()),
        )];
        if let Err(e) = std::fs::remove_file(&snap_path)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            errs.push(Diagnostic::error(
                "E_ROLLBACK",
                format!("清理快照 {} 失败：{e}", snap_path.display()),
            ));
        }
        return Envelope::new("check.divergence.carry", EXIT_DATA_ERROR).with_errors(errs);
    }
    // 写回成功后的回滚：恢复本地原文件并删除本次快照；失败项并入错误列表。
    let rollback = || -> Vec<Diagnostic> {
        let mut errs = Vec::new();
        if let Err(e) = crate::atomic_file::write_atomic(&full, &ours) {
            errs.push(Diagnostic::error(
                "E_ROLLBACK",
                format!("回滚 {} 失败：{e}", full.display()),
            ));
        }
        if let Err(e) = std::fs::remove_file(&snap_path)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            errs.push(Diagnostic::error(
                "E_ROLLBACK",
                format!("清理快照 {} 失败：{e}", snap_path.display()),
            ));
        }
        errs
    };
    let fail_with_rollback = |code: &str, msg: String| -> Vec<Diagnostic> {
        let mut errs = vec![Diagnostic::error(code, msg)];
        errs.extend(rollback());
        errs
    };
    // 基线钉前移：entries.json 必须可读可解析、含该登记项且原子写成功；
    // 任一步失败都报错并回滚，禁止静默留下旧钉而继续推进 divergences.json。
    let epath = root.join("baseline").join("entries.json");
    let entries_text = match std::fs::read_to_string(&epath) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("check.divergence.carry", EXIT_DATA_ERROR).with_errors(fail_with_rollback(
                "E_ENTRIES",
                format!("读 {} 失败：{e}", epath.display()),
            ));
        }
    };
    let mut base_all: Value = match serde_json::from_str(&entries_text) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.divergence.carry", EXIT_DATA_ERROR).with_errors(fail_with_rollback(
                "E_ENTRIES",
                format!("解析 {} 失败：{e}", epath.display()),
            ));
        }
    };
    let located = base_all["entries"]
        .as_array_mut()
        .into_iter()
        .flatten()
        .find(|r| r["slug"].as_str() == Some(slug.as_str()))
        .and_then(|rec| rec["files"].as_array_mut())
        .into_iter()
        .flatten()
        .find(|x| x["path"].as_str() == Some(p.as_str()));
    let Some(f) = located else {
        return Envelope::new("check.divergence.carry", EXIT_DATA_ERROR).with_errors(fail_with_rollback(
            "E_ENTRIES",
            format!("baseline/entries.json 未登记 {slug}/{p}，无法前移台账钉"),
        ));
    };
    f["sha256"] = json!(new_sha);
    f["bytes"] = json!(theirs.len());
    let body = match serde_json::to_string_pretty(&base_all) {
        Ok(b) => b,
        Err(e) => {
            return Envelope::new("check.divergence.carry", EXIT_DATA_ERROR).with_errors(fail_with_rollback(
                "E_ENTRIES",
                format!("序列化 {} 失败：{e}", epath.display()),
            ));
        }
    };
    if let Err(e) = write_atomic(&epath, &body) {
        return Envelope::new("check.divergence.carry", EXIT_DATA_ERROR).with_errors(fail_with_rollback(
            "E_WRITE",
            format!("更新 {} 失败：{e}", epath.display()),
        ));
    }
    let old_up = d["upstream_sha256"].clone();
    d["upstream_sha256"] = json!(new_sha);
    d["local_sha256"] = json!(merged_sha);
    d["bytes"] = json!({"upstream": theirs.len(), "local": merged.len()});
    if let Some(o) = d.as_object_mut() {
        o.remove("base_commit");
    }
    d["base_snapshot"] = json!(snap_rel);
    if !d["history"].is_array() {
        d["history"] = json!([]);
    }
    if let Some(h) = d["history"].as_array_mut() {
        h.push(json!({
            "event": "carry",
            "at": crate::summary_sync::utcnow_iso(),
            "from_upstream_sha256": old_up,
            "to_upstream_sha256": new_sha,
            "conflicts": conflicts,
            "merged": if merged_path.is_some() { "manual" } else { "auto" },
        }));
    }
    let (result, registered) = if merged_sha == new_sha {
        if let Some(arr) = doc["divergences"].as_array_mut() {
            arr.remove(pos);
        }
        if !doc["tombstones"].is_array() {
            doc["tombstones"] = json!([]);
        }
        if let Some(t) = doc["tombstones"].as_array_mut() {
            t.push(json!({
                "path": p,
                "slug": slug,
                "reason": "carry 后与新上游一致（勘误失效）",
                "history": d["history"],
                "at": crate::summary_sync::utcnow_iso(),
            }));
        }
        ("carried-and-unregistered", false)
    } else {
        if let Some(arr) = doc["divergences"].as_array_mut() {
            arr[pos] = d;
        }
        ("carried", true)
    };
    if let Err(e) = save_divergences(root, &doc) {
        return Envelope::new("check.divergence.carry", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_WRITE", e)]);
    }
    let _ = registered;
    Envelope::new("check.divergence.carry", EXIT_OK).with_data(json!({
        "carry": p,
        "result": result,
        "conflicts": conflicts,
        "new_upstream_sha256": new_sha,
        "merged_sha256": merged_sha,
        "snapshot": snap_rel,
    }))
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
        move |p| files.iter().find(|(k, _)| *k == p).map(|(_, b)| sha256_hex(b))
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
        let (_, f) = check_consistency(Some(id.as_slice()), &[d], &sha, true, None, Some(&snap as ShaFn<'_>));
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
        let (_, f) = check_consistency(Some(id.as_slice()), &[d], &sha, true, None, Some(&snap as ShaFn<'_>));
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

    #[test]
    fn corrupt_or_missing_divergence_ledger_fails_verify() {
        let root = std::env::temp_dir().join(format!(
            "sep-divcorrupt-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("baseline/en-errata")).unwrap();
        std::fs::write(root.join("baseline/entries.json"), r#"{"entries":[]}"#).unwrap();
        // 账本损坏：即使所有 pin 都一致，也必须报失败而非按空账绿。
        std::fs::write(root.join("baseline/en-errata/divergences.json"), "{not json").unwrap();
        let (summary, failures) = verify(&root, false);
        assert!(failures > 0, "{summary}");
        assert!(
            summary["failures"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["reason"].as_str().is_some_and(|r| r.contains("分歧账簿非法 JSON"))),
            "{summary}"
        );
        // 账本缺失：同为硬失败。
        std::fs::remove_file(root.join("baseline/en-errata/divergences.json")).unwrap();
        let (summary, failures) = verify(&root, false);
        assert!(failures > 0, "{summary}");
        assert!(
            summary["failures"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f["reason"].as_str().is_some_and(|r| r.contains("分歧账簿不可读"))),
            "{summary}"
        );
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn list_and_unregister_roundtrip() {
        let root = std::env::temp_dir().join(format!("sep-divlist-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("baseline/en-errata")).unwrap();
        std::fs::write(
            root.join("baseline/en-errata/divergences.json"),
            serde_json::to_string(&json!({
                "schema": SCHEMA,
                "updated_at": null,
                "divergences": [{"path": "en/x/index.html", "slug": "x"}]
            }))
            .unwrap(),
        )
        .unwrap();
        let env = list(&root);
        assert_eq!(env.data["count"], 1);
        let env = unregister(&root, "en/x/index.html", Some("test"));
        assert_eq!(env.exit_code, EXIT_OK);
        let doc: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("baseline/en-errata/divergences.json")).unwrap())
                .unwrap();
        assert!(doc["divergences"].as_array().unwrap().is_empty());
        assert_eq!(doc["tombstones"].as_array().unwrap().len(), 1);
        assert_eq!(doc["tombstones"][0]["unregister_reason"], "test");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn register_rejects_unknown_path() {
        let root = std::env::temp_dir().join(format!("sep-divreg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("baseline")).unwrap();
        std::fs::write(root.join("baseline/entries.json"), r#"{"entries":[]}"#).unwrap();
        let env = register(&root, &["en/x/index.html".to_string()], None, None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        assert!(env.errors[0].message.contains("台账"), "{}", env.errors[0].message);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn three_way_merge_clean_changes_on_different_lines() {
        let (merged, code) = three_way_merge(b"a\nb\nc\n", b"A\nb\nc\n", b"a\nb\nC\n", ("l", "b", "u")).unwrap();
        assert_eq!(code, 0);
        let text = String::from_utf8_lossy(&merged);
        assert!(text.contains('A') && text.contains('C'), "{text}");
    }

    // 并发回归：多个线程同时调用必须各自成功（临时目录曾按 pid＋秒级时间戳命名，
    // 同秒并发会互删目录，导致 `git merge-file` 退出码 128；CI Ubuntu 实测复现）。
    #[test]
    fn three_way_merge_is_concurrency_safe() {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                std::thread::spawn(|| {
                    three_way_merge(b"a\nb\nc\n", b"A\nb\nc\n", b"a\nb\nC\n", ("l", "b", "u"))
                        .map(|(merged, code)| (code, String::from_utf8_lossy(&merged).into_owned()))
                })
            })
            .collect();
        for handle in handles {
            let (code, text) = handle.join().expect("线程不应 panic").expect("合并应成功");
            assert_eq!(code, 0, "{text}");
            assert!(text.contains('A') && text.contains('C'), "{text}");
        }
    }

    #[test]
    fn pristine_bytes_reads_snapshot() {
        let root = std::env::temp_dir().join(format!("sep-divsnap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("specs/snap")).unwrap();
        std::fs::write(root.join("specs/snap/x.html"), b"orig").unwrap();
        let d = json!({"base_snapshot": "specs/snap/x.html"});
        assert_eq!(pristine_bytes(&root, &d, "en/x/index.html").unwrap(), b"orig");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn carry_rejects_unregistered_path() {
        let root = std::env::temp_dir().join(format!("sep-divcarry-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("baseline/en-errata")).unwrap();
        std::fs::write(
            root.join("baseline/en-errata/divergences.json"),
            r#"{"schema":"sep-cn-divergences/1","divergences":[]}"#,
        )
        .unwrap();
        let env = carry(&root, "en/x/index.html", "new.html", None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        assert!(env.errors[0].message.contains("未登记分歧"));
        std::fs::remove_dir_all(&root).ok();
    }

    fn git(root: &Path, args: &[&str]) {
        let st = std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .status()
            .unwrap();
        assert!(st.success(), "git {args:?} 失败");
    }

    #[test]
    fn carry_merges_upstream_and_moves_pin() {
        let root = std::env::temp_dir().join(format!("sep-divcarry-e2e-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("baseline/en-errata")).unwrap();
        std::fs::create_dir_all(root.join("en/x")).unwrap();
        let base = b"a\nb\nc\n";
        std::fs::write(root.join("en/x/index.html"), base).unwrap();
        let pin = sha256_hex(base);
        std::fs::write(
            root.join("baseline/entries.json"),
            serde_json::to_string(&json!({"entries": [{
                "slug": "x",
                "files": [{"kind": "main", "path": "en/x/index.html", "sha256": pin, "bytes": base.len()}]
            }]}))
            .unwrap(),
        )
        .unwrap();
        git(&root, &["init", "-q"]);
        git(&root, &["add", "."]);
        git(
            &root,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "commit",
                "-qm",
                "base",
            ],
        );
        let out = std::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(&root)
            .output()
            .unwrap();
        let base_commit = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let ours = b"A\nb\nc\n";
        std::fs::write(root.join("en/x/index.html"), ours).unwrap();
        std::fs::write(
            root.join("baseline/en-errata/divergences.json"),
            serde_json::to_string(&json!({
                "schema": SCHEMA,
                "divergences": [{
                    "slug": "x",
                    "path": "en/x/index.html",
                    "upstream_sha256": pin,
                    "local_sha256": sha256_hex(ours),
                    "base_commit": base_commit
                }]
            }))
            .unwrap(),
        )
        .unwrap();
        let new_path = root.join("new.html");
        let theirs = b"a\nb\nC\n";
        std::fs::write(&new_path, theirs).unwrap();
        let env = carry(&root, "en/x/index.html", new_path.to_str().unwrap(), None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["result"], "carried");
        let merged = std::fs::read(root.join("en/x/index.html")).unwrap();
        assert_eq!(merged, b"A\nb\nC\n");
        let baseline: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("baseline/entries.json")).unwrap()).unwrap();
        assert_eq!(baseline["entries"][0]["files"][0]["sha256"], sha256_hex(theirs));
        let doc: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("baseline/en-errata/divergences.json")).unwrap())
                .unwrap();
        let d = &doc["divergences"][0];
        assert_eq!(d["upstream_sha256"], sha256_hex(theirs));
        assert_eq!(d["local_sha256"], sha256_hex(&merged));
        assert!(d["base_snapshot"].as_str().unwrap().ends_with(".html"));
        assert_eq!(d["history"][0]["event"], "carry");
        assert!(root.join(d["base_snapshot"].as_str().unwrap()).is_file());
        std::fs::remove_dir_all(&root).ok();
    }

    fn carry_fixture(tag: &str, entries: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-divcarry-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("baseline/en-errata")).unwrap();
        std::fs::create_dir_all(root.join("en/x")).unwrap();
        std::fs::create_dir_all(root.join("specs/snap")).unwrap();
        let base = b"a\nb\nc\n";
        let ours = b"A\nb\nc\n";
        std::fs::write(root.join("specs/snap/base.html"), base).unwrap();
        std::fs::write(root.join("en/x/index.html"), ours).unwrap();
        std::fs::write(root.join("baseline/entries.json"), entries).unwrap();
        std::fs::write(
            root.join("baseline/en-errata/divergences.json"),
            serde_json::to_string(&json!({
                "schema": SCHEMA,
                "divergences": [{
                    "slug": "x",
                    "path": "en/x/index.html",
                    "upstream_sha256": sha256_hex(base),
                    "local_sha256": sha256_hex(ours),
                    "base_snapshot": "specs/snap/base.html"
                }]
            }))
            .unwrap(),
        )
        .unwrap();
        let new_path = root.join("new.html");
        std::fs::write(&new_path, b"a\nb\nC\n").unwrap();
        (root, new_path)
    }

    fn snapshots_dir(root: &Path) -> std::path::PathBuf {
        root.join("specs/001-sep-sync-pipeline/results/upstream-snapshots")
    }

    #[test]
    fn carry_fails_and_rolls_back_when_ledger_pin_cannot_advance() {
        let (root, new_path) = carry_fixture("pin-missing", r#"{"entries":[{"slug":"x","files":[]}]}"#);
        let env = carry(&root, "en/x/index.html", new_path.to_str().unwrap(), None);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{env:?}");
        assert!(env.errors.iter().any(|e| e.code == "E_ENTRIES"), "{:?}", env.errors);
        // 本地文件回滚到搬运前，快照清理；分歧账保持原钉。
        assert_eq!(std::fs::read(root.join("en/x/index.html")).unwrap(), b"A\nb\nc\n");
        assert!(
            !snapshots_dir(&root).exists()
                || std::fs::read_dir(snapshots_dir(&root))
                    .unwrap()
                    .filter_map(Result::ok)
                    .next()
                    .is_none(),
            "失败回滚后不应残留快照"
        );
        let doc: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("baseline/en-errata/divergences.json")).unwrap())
                .unwrap();
        assert_eq!(doc["divergences"][0]["upstream_sha256"], sha256_hex(b"a\nb\nc\n"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn carry_reports_unreadable_entries_instead_of_skipping_pin() {
        let (root, new_path) = carry_fixture("pin-dir", "{}");
        let epath = root.join("baseline/entries.json");
        std::fs::remove_file(&epath).unwrap();
        std::fs::create_dir_all(&epath).unwrap();
        let env = carry(&root, "en/x/index.html", new_path.to_str().unwrap(), None);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{env:?}");
        assert!(env.errors.iter().any(|e| e.code == "E_ENTRIES"), "{:?}", env.errors);
        assert_eq!(std::fs::read(root.join("en/x/index.html")).unwrap(), b"A\nb\nc\n");
        let doc: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("baseline/en-errata/divergences.json")).unwrap())
                .unwrap();
        assert_eq!(doc["divergences"][0]["upstream_sha256"], sha256_hex(b"a\nb\nc\n"));
        std::fs::remove_dir_all(&root).ok();
    }
}
