//! catalog `bundle`：包内文件＋sha256 有序清单（073-A5.2；ADR-0112 决策 5）。
//!
//! `baseline/catalog.json` 的 `bundle` 为唯一正本；`baseline/bundles.json` 是由
//! catalog 自动生成的只读投影，供消费与 diff。默认干跑（`--check`），`--write` 才写回。
#![allow(clippy::collapsible_if)]

use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

type Bundle = Vec<(String, String)>;

fn sha256_file(path: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(path)?;
    let digest = Sha256::digest(&bytes);
    Ok(format!("{digest:x}"))
}

fn scan_package(root: &Path, slug: &str) -> std::io::Result<Bundle> {
    let dir = root.join("html").join(slug);
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    let mut files = Vec::new();
    collect(&dir, &dir, &mut files)?;
    files.sort();
    for (rel, abs) in files {
        out.push((rel, sha256_file(&abs)?));
    }
    Ok(out)
}

fn collect(base: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let p = entry.path();
        if p.is_dir() {
            collect(base, &p, out)?;
        } else if p.is_file() {
            let rel = p.strip_prefix(base).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            out.push((rel, p));
        }
    }
    Ok(())
}

fn bundle_json(bundle: &Bundle) -> Value {
    Value::Array(bundle.iter().map(|(f, h)| json!({"file": f, "sha256": h})).collect())
}

fn bundle_from_json(v: &Value) -> Option<Bundle> {
    let arr = v.as_array()?;
    let mut out = Vec::new();
    for item in arr {
        let f = item.get("file")?.as_str()?.to_string();
        let h = item.get("sha256")?.as_str()?.to_string();
        out.push((f, h));
    }
    Some(out)
}

pub fn run(root: &Path, write: bool, check: bool, slugs: &[String]) -> Envelope {
    let catalog_path = root.join("baseline/catalog.json");
    let raw = match std::fs::read_to_string(&catalog_path) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("bundle", format!("读 catalog.json 失败: {e}"))]);
        }
    };
    let mut catalog: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "bundle",
                format!("解析 catalog.json 失败: {e}"),
            )]);
        }
    };
    let items = match catalog.get_mut("items").and_then(Value::as_array_mut) {
        Some(v) => v,
        None => {
            return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("bundle", "catalog.json 缺 items 数组")]);
        }
    };
    let filter: Option<std::collections::HashSet<&str>> = if slugs.is_empty() {
        None
    } else {
        Some(slugs.iter().map(String::as_str).collect())
    };
    if write && filter.is_some() {
        return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "bundle",
            "--write 须全量（不可与 --slug 连用）",
        )]);
    }
    let mut checked = 0usize;
    let mut changed = Vec::new();
    let mut missing = Vec::new();
    let mut all_bundles: Vec<(String, Bundle)> = Vec::new();
    for item in items.iter_mut() {
        let Some(obj) = item.as_object_mut() else {
            continue;
        };
        let Some(slug) = obj.get("slug").and_then(Value::as_str).map(str::to_string) else {
            continue;
        };
        if let Some(f) = &filter {
            if !f.contains(slug.as_str()) {
                continue;
            }
        }
        let computed = match scan_package(root, &slug) {
            Ok(b) => b,
            Err(e) => {
                return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("bundle", format!("扫描 {slug} 失败: {e}"))]);
            }
        };
        if computed.is_empty() {
            missing.push(slug.clone());
        }
        let old = obj.get("bundle").and_then(bundle_from_json);
        if old.as_ref() != Some(&computed) {
            changed.push(slug.clone());
        }
        checked += 1;
        all_bundles.push((slug.clone(), computed.clone()));
        if write {
            obj.insert("bundle".into(), bundle_json(&computed));
        }
    }
    if write {
        let text = match serde_json::to_string_pretty(&catalog) {
            Ok(t) => format!("{t}\n"),
            Err(e) => {
                return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("bundle", e.to_string())]);
            }
        };
        if let Err(e) = write_atomic(&catalog_path, &text) {
            return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("bundle", format!("写 catalog.json 失败: {e}"))]);
        }
        // 投影：从正本生成，不手改。
        let mut bundles = Map::new();
        for (slug, b) in &all_bundles {
            bundles.insert(slug.clone(), bundle_json(b));
        }
        let projection = json!({
            "source": "baseline/catalog.json",
            "catalog_fetched_at": catalog.get("fetched_at").cloned().unwrap_or(Value::Null),
            "bundles": Value::Object(bundles),
        });
        let p = root.join("baseline/bundles.json");
        let text = match serde_json::to_string_pretty(&projection) {
            Ok(t) => format!("{t}\n"),
            Err(e) => {
                return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("bundle", e.to_string())]);
            }
        };
        if let Err(e) = write_atomic(&p, &text) {
            return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("bundle", format!("写 bundles.json 失败: {e}"))]);
        }
    }
    let exit = if check && !changed.is_empty() {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    Envelope::new("catalog.bundle", exit).with_data(json!({
        "checked": checked,
        "changed": changed,
        "missing_package": missing,
        "write": write,
        "check": check,
    }))
}

fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(tmp, path)
}
