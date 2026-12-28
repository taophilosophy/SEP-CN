//! catalog `bundle`：包内文件＋sha256 有序清单（073-A5.2；ADR-0112 决策 5）。
//!
//! `baseline/catalog.json` 的 `bundle` 为唯一正本；`baseline/bundles.json` 是由
//! catalog 自动生成的只读投影，供消费与 diff。默认干跑（`--check`），`--write` 才写回。

use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

type Bundle = Vec<(String, String)>;

fn sha256_file(path: &Path) -> std::io::Result<String> {
    let bytes = std::fs::read(path)?;
    let digest = Sha256::digest(&bytes);
    Ok(crate::hex_lower(digest))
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
    if let Some(bad) = slugs.iter().find(|s| !crate::slug::is_valid(s)) {
        return Envelope::new("catalog.bundle", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("bundle", format!("非法 slug: {bad:?}"))]);
    }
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
        if !crate::slug::is_valid(&slug) {
            return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "bundle",
                format!("catalog.json 含非法 slug: {slug:?}"),
            )]);
        }
        if let Some(f) = &filter
            && !f.contains(slug.as_str())
        {
            continue;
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
        let catalog_text = match serde_json::to_string_pretty(&catalog) {
            Ok(t) => format!("{t}\n"),
            Err(e) => {
                return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("bundle", e.to_string())]);
            }
        };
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
        let projection_text = match serde_json::to_string_pretty(&projection) {
            Ok(t) => format!("{t}\n"),
            Err(e) => {
                return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("bundle", e.to_string())]);
            }
        };
        // 两文件先写临时件并读回校验，确认无误后再按序替换；第二次替换失败回滚正本。
        let catalog_tmp = match prepare_temp(&catalog_path, &catalog_text) {
            Ok(t) => t,
            Err(e) => {
                return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("bundle", format!("写 catalog.json 失败: {e}"))]);
            }
        };
        let bundles_tmp = match prepare_temp(&p, &projection_text) {
            Ok(t) => t,
            Err(e) => {
                let _ = std::fs::remove_file(&catalog_tmp);
                return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("bundle", format!("写 bundles.json 失败: {e}"))]);
            }
        };
        if let Err(e) = std::fs::rename(&catalog_tmp, &catalog_path) {
            let _ = std::fs::remove_file(&catalog_tmp);
            let _ = std::fs::remove_file(&bundles_tmp);
            return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "bundle",
                format!("替换 catalog.json 失败: {e}"),
            )]);
        }
        if let Err(e) = std::fs::rename(&bundles_tmp, &p) {
            let _ = std::fs::remove_file(&bundles_tmp);
            let detail = match restore_file(&catalog_path, &raw) {
                Ok(()) => format!("替换 bundles.json 失败（已回滚 catalog.json）: {e}"),
                Err(rb) => format!("替换 bundles.json 失败且回滚 catalog.json 失败（部分写入）: {e}；回滚错误: {rb}"),
            };
            return Envelope::new("catalog.bundle", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("bundle", detail)]);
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

static TMP_SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// 同目录临时文件写入并读回校验（调用方负责 rename 或清理）。
fn prepare_temp(path: &Path, text: &str) -> std::io::Result<PathBuf> {
    let name = path.file_name().and_then(|n| n.to_str()).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("路径缺文件名: {}", path.display()),
        )
    })?;
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = path.with_file_name(format!(".{name}.{}-{seq}.tmp", std::process::id()));
    if let Err(e) = std::fs::write(&tmp, text) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    match std::fs::read_to_string(&tmp) {
        Ok(back) if back == text => Ok(tmp),
        Ok(_) => {
            let _ = std::fs::remove_file(&tmp);
            Err(std::io::Error::other(format!("临时文件回读不一致：{}", tmp.display())))
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}

/// 用临时文件＋rename 还原既有文件内容。
fn restore_file(path: &Path, original: &str) -> std::io::Result<()> {
    let tmp = prepare_temp(path, original)?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-bundle-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
        std::fs::write(p, content).expect("write");
    }

    fn catalog_with(items: Value) -> String {
        json!({"fetched_at": "2026-12-01T00:00:00Z", "items": items}).to_string()
    }

    #[test]
    fn run_reports_missing_or_invalid_catalog() {
        let root = unique("missing");
        let env = run(&root, false, true, &[]);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR);
        write(&root, "baseline/catalog.json", "not json");
        let env = run(&root, false, true, &[]);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR);
        write(&root, "baseline/catalog.json", "{}");
        let env = run(&root, false, true, &[]);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn scan_package_collects_nested_files_with_relative_paths_and_sha() {
        let root = unique("scan");
        write(&root, "html/demo/index.html", "index");
        write(&root, "html/demo/sub/a.txt", "a");
        let bundle = scan_package(&root, "demo").expect("scan");
        assert_eq!(bundle.len(), 2);
        assert!(
            bundle
                .iter()
                .any(|(f, h)| f == "index.html" && h == &sha256_file(&root.join("html/demo/index.html")).unwrap())
        );
        assert!(bundle.iter().any(|(f, _)| f == "sub/a.txt"));
        // 无包目录 → 空清单
        assert!(scan_package(&root, "nope").expect("scan").is_empty());
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn check_flags_changed_and_missing_packages_without_writing() {
        let root = unique("check");
        write(
            &root,
            "baseline/catalog.json",
            &catalog_with(json!([
                {"slug": "demo", "bundle": []},
                {"slug": "nopkg"}
            ])),
        );
        write(&root, "html/demo/index.html", "index");
        let env = run(&root, false, true, &[]);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["checked"], 2);
        assert_eq!(env.data["changed"].as_array().expect("changed").len(), 2);
        assert_eq!(env.data["missing_package"], json!(["nopkg"]));
        // 干跑不写
        let before = std::fs::read_to_string(root.join("baseline/catalog.json")).expect("read");
        assert!(before.contains("\"bundle\":[]") || before.contains("\"bundle\": []"));
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn write_updates_catalog_and_projection_then_check_is_ok() {
        let root = unique("write");
        write(&root, "baseline/catalog.json", &catalog_with(json!([{"slug": "demo"}])));
        write(&root, "html/demo/index.html", "index");
        let env = run(&root, true, false, &[]);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.data);
        let cat: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("baseline/catalog.json")).unwrap()).unwrap();
        assert_eq!(cat["items"][0]["bundle"].as_array().expect("bundle").len(), 1);
        let proj: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("baseline/bundles.json")).unwrap()).unwrap();
        assert_eq!(proj["source"], "baseline/catalog.json");
        assert_eq!(proj["catalog_fetched_at"], "2026-12-01T00:00:00Z");
        assert_eq!(proj["bundles"]["demo"].as_array().expect("demo").len(), 1);
        let again = run(&root, false, true, &[]);
        assert_eq!(again.exit_code, EXIT_OK);
        assert!(again.data["changed"].as_array().expect("changed").is_empty());
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn write_with_slug_filter_is_rejected_and_filter_limits_check() {
        let root = unique("filter");
        write(
            &root,
            "baseline/catalog.json",
            &catalog_with(json!([
                {"slug": "a"}, {"slug": "b"}
            ])),
        );
        write(&root, "html/a/x.txt", "x");
        let bad = run(&root, true, false, &["a".to_string()]);
        assert_eq!(bad.exit_code, crate::EXIT_DATA_ERROR);
        let env = run(&root, false, true, &["a".to_string()]);
        assert_eq!(env.data["checked"], 1);
        assert_eq!(env.data["changed"], json!(["a"]));
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn write_rolls_back_catalog_and_cleans_temps_when_projection_replace_fails() {
        let root = unique("rollback");
        let original = catalog_with(json!([{"slug": "demo"}]));
        write(&root, "baseline/catalog.json", &original);
        write(&root, "html/demo/index.html", "index");
        // bundles.json 落点被目录占据：正本替换成功后第二次替换必然失败。
        std::fs::create_dir_all(root.join("baseline/bundles.json")).expect("blocker dir");
        let env = run(&root, true, false, &[]);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{:?}", env.data);
        assert!(
            env.errors.iter().any(|e| e.message.contains("bundles.json")),
            "{:?}",
            env.errors
        );
        assert_eq!(
            std::fs::read_to_string(root.join("baseline/catalog.json")).expect("catalog"),
            original,
            "投影替换失败须回滚正本"
        );
        let leftovers: Vec<String> = std::fs::read_dir(root.join("baseline"))
            .expect("read dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        std::fs::remove_dir_all(&root).expect("cleanup");
    }
}
