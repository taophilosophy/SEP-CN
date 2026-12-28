//! TBX 数量控制（069 T104／FR-36）：目录集合＝声明集合；单文件 ≤20 MB 且 ≤50,000 条。

use std::path::Path;

use serde_json::json;

use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};

/// 基线必有的两份 TBX。
const REQUIRED: [&str; 2] = ["terms.tbx", "persons.tbx"];
/// profile v2 起允许的第三份（ADR-0118）；缺失不红。
const ALLOWED_EXTRA: [&str; 1] = ["quotations.tbx"];
const MAX_BYTES: u64 = 20 * 1024 * 1024;
const MAX_ENTRIES: usize = 50_000;

pub fn run(root: &Path, inventory: bool, limits: bool) -> Envelope {
    let dir = root.join("baseline/termbase");
    if !dir.is_dir() {
        return Envelope::new("termbase check", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT_MISSING", "缺 baseline/termbase/ 目录")]);
    }
    let manifest = dir.join("manifest.json");
    let mut declared: Vec<String> = REQUIRED.iter().map(|s| (*s).to_string()).collect();
    let mut required: Vec<String> = declared.clone();
    let mut errors: Vec<Diagnostic> = Vec::new();
    let mut approved_over_limit: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();

    if manifest.is_file() {
        match std::fs::read_to_string(&manifest) {
            Ok(text) => match serde_json::from_str::<serde_json::Value>(&text) {
                Ok(v) => {
                    let vols = v["volumes"].as_array().cloned().unwrap_or_default();
                    let names: Vec<String> = vols
                        .iter()
                        .filter_map(|x| x["file"].as_str().map(str::to_string))
                        .collect();
                    if names.is_empty() {
                        errors.push(Diagnostic::error("E_TBX_INVENTORY", "manifest.json 无 volumes[].file"));
                    } else {
                        // 逐文件批准记录：该卷条目带 approved=true 或非空 approval 字段，
                        // 或整份 manifest 带同级批准标记（只惠及其显式声明的卷）。
                        let manifest_approved = v.get("approved").and_then(|x| x.as_bool()).unwrap_or(false)
                            || v.get("approval")
                                .and_then(|x| x.as_str())
                                .is_some_and(|s| !s.trim().is_empty());
                        for vol in &vols {
                            let Some(file) = vol["file"].as_str() else { continue };
                            let vol_approved = vol.get("approved").and_then(|x| x.as_bool()).unwrap_or(false)
                                || vol
                                    .get("approval")
                                    .and_then(|x| x.as_str())
                                    .is_some_and(|s| !s.trim().is_empty());
                            if manifest_approved || vol_approved {
                                approved_over_limit.insert(file.to_string());
                            }
                        }
                        declared = names.clone();
                        required = names;
                    }
                }
                Err(e) => errors.push(Diagnostic::error(
                    "E_TBX_INVENTORY",
                    format!("manifest.json 解析失败：{e}"),
                )),
            },
            Err(e) => errors.push(Diagnostic::error(
                "E_TBX_INVENTORY",
                format!("manifest.json 读取失败：{e}"),
            )),
        }
    }

    let mut actual: Vec<String> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("tbx")
                && let Some(name) = p.file_name().and_then(|s| s.to_str())
            {
                actual.push(name.to_string());
            }
        }
    }
    actual.sort();
    declared.sort();
    declared.dedup();

    let allowed: Vec<String> = declared
        .iter()
        .cloned()
        .chain(ALLOWED_EXTRA.iter().map(|s| (*s).to_string()))
        .collect();
    let extra: Vec<String> = actual.iter().filter(|n| !allowed.contains(n)).cloned().collect();
    let missing: Vec<String> = required.iter().filter(|n| !actual.contains(n)).cloned().collect();
    if inventory && (!extra.is_empty() || !missing.is_empty()) {
        errors.push(Diagnostic::error(
            "E_TBX_INVENTORY",
            format!("集合不符：多出 {extra:?}；缺失 {missing:?}"),
        ));
    }

    let mut files = Vec::new();
    for name in &actual {
        let p = dir.join(name);
        let bytes = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        let entries = std::fs::read_to_string(&p)
            .map(|t| t.matches("<conceptEntry ").count())
            .unwrap_or(0);
        let over = bytes > MAX_BYTES || entries > MAX_ENTRIES;
        if limits && over && !approved_over_limit.contains(name) {
            let why = if manifest.is_file() {
                "manifest.json 未声明或未批准该文件"
            } else {
                "无批准的 manifest.json"
            };
            errors.push(Diagnostic::error(
                "E_TBX_LIMITS",
                format!("{name} 越限：{bytes} B／{entries} 条（{why}）"),
            ));
        }
        files.push(json!({
            "file": name,
            "bytes": bytes,
            "entries": entries,
            "over_limit": over,
        }));
    }

    let data = json!({
        "declared": declared,
        "actual": actual,
        "extra": extra,
        "missing": missing,
        "max_bytes": MAX_BYTES,
        "max_entries": MAX_ENTRIES,
        "files": files,
        "manifest": manifest.is_file(),
        "approved_over_limit": approved_over_limit.iter().cloned().collect::<Vec<_>>(),
    });
    let mut env = Envelope::new(
        "termbase check",
        if errors.is_empty() { EXIT_OK } else { EXIT_VIOLATION },
    )
    .with_data(data);
    if !errors.is_empty() {
        env = env.with_errors(errors);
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
        let root = std::env::temp_dir().join(format!("sep-tbinv-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn inventory_missing_dir_reports_input_missing() {
        let root = unique("nodir");
        let env = run(&root, true, false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn inventory_ok_with_required_files_and_extra_allowed() {
        let root = unique("ok");
        fs::create_dir_all(root.join("baseline/termbase")).expect("dir");
        for f in ["terms.tbx", "persons.tbx", "quotations.tbx"] {
            fs::write(
                root.join("baseline/termbase").join(f),
                "<tbx><conceptEntry id=\"x\"/></tbx>",
            )
            .expect("write");
        }
        let env = run(&root, true, false);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.data);
        assert_eq!(env.data["extra"].as_array().expect("extra").len(), 0);
        assert_eq!(env.data["missing"].as_array().expect("missing").len(), 0);
        assert_eq!(env.data["files"].as_array().expect("files").len(), 3);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn inventory_flags_extra_and_missing_files() {
        let root = unique("mismatch");
        fs::create_dir_all(root.join("baseline/termbase")).expect("dir");
        fs::write(root.join("baseline/termbase/terms.tbx"), "x").expect("write");
        fs::write(root.join("baseline/termbase/rogue.tbx"), "x").expect("write");
        let env = run(&root, true, false);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["extra"].as_array().expect("extra"), &vec![json!("rogue.tbx")]);
        assert_eq!(
            env.data["missing"].as_array().expect("missing"),
            &vec![json!("persons.tbx")]
        );
        // 不启用 inventory 时集合不符不报错
        let env2 = run(&root, false, false);
        assert_eq!(env2.exit_code, EXIT_OK);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn inventory_honours_manifest_volumes() {
        let root = unique("manifest");
        fs::create_dir_all(root.join("baseline/termbase")).expect("dir");
        fs::write(
            root.join("baseline/termbase/manifest.json"),
            json!({"volumes": [{"file": "terms.tbx"}, {"file": "persons.tbx"}]}).to_string(),
        )
        .expect("manifest");
        fs::write(root.join("baseline/termbase/terms.tbx"), "x").expect("write");
        let env = run(&root, true, false);
        assert_eq!(env.data["manifest"], true);
        assert_eq!(
            env.data["missing"].as_array().expect("missing"),
            &vec![json!("persons.tbx")]
        );
        // 非法 manifest JSON
        fs::write(root.join("baseline/termbase/manifest.json"), "not json").expect("bad manifest");
        let env2 = run(&root, true, false);
        assert!(env2.errors.iter().any(|e| e.code == "E_TBX_INVENTORY"));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn inventory_limits_flag_requires_manifest() {
        let root = unique("limits");
        fs::create_dir_all(root.join("baseline/termbase")).expect("dir");
        let many = "<conceptEntry ".repeat(50_001);
        fs::write(root.join("baseline/termbase/terms.tbx"), many).expect("write");
        fs::write(root.join("baseline/termbase/persons.tbx"), "x").expect("write");
        let env = run(&root, false, true);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert!(env.errors.iter().any(|e| e.code == "E_TBX_LIMITS"), "{:?}", env.errors);
        let files = env.data["files"].as_array().expect("files");
        let terms = files.iter().find(|f| f["file"] == "terms.tbx").expect("terms");
        assert_eq!(terms["over_limit"], true);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn inventory_limits_requires_per_file_manifest_approval() {
        let root = unique("limits-manifest");
        fs::create_dir_all(root.join("baseline/termbase")).expect("dir");
        let many = "<conceptEntry ".repeat(50_001);
        fs::write(root.join("baseline/termbase/terms.tbx"), many).expect("write");
        fs::write(root.join("baseline/termbase/persons.tbx"), "x").expect("write");
        let manifest = root.join("baseline/termbase/manifest.json");
        // 仅声明其它文件（即使已批准）不得豁免未批准的越限文件
        fs::write(
            &manifest,
            json!({"volumes": [{"file": "persons.tbx", "approved": true}]}).to_string(),
        )
        .expect("manifest");
        let env = run(&root, false, true);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_TBX_LIMITS" && e.message.contains("terms.tbx")),
            "{:?}",
            env.errors
        );
        // 声明该文件但无批准记录 → 仍红
        fs::write(
            &manifest,
            json!({"volumes": [{"file": "terms.tbx"}, {"file": "persons.tbx"}]}).to_string(),
        )
        .expect("manifest");
        let env = run(&root, false, true);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert!(env.errors.iter().any(|e| e.code == "E_TBX_LIMITS"), "{:?}", env.errors);
        // 逐文件批准（approved 布尔或 approval 字符串）→ 绿
        for approved in [
            json!({"file": "terms.tbx", "approved": true}),
            json!({"file": "terms.tbx", "approval": "ADR-9999"}),
        ] {
            fs::write(
                &manifest,
                json!({"volumes": [approved, {"file": "persons.tbx"}]}).to_string(),
            )
            .expect("manifest");
            let env = run(&root, false, true);
            assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        }
        // 整份 manifest 批准亦只惠及已声明卷；声明其它文件的审批不得豁免未声明文件
        fs::write(
            &manifest,
            json!({"approved": true, "volumes": [{"file": "terms.tbx"}, {"file": "persons.tbx"}]}).to_string(),
        )
        .expect("manifest");
        let env = run(&root, false, true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        fs::write(
            &manifest,
            json!({"approved": true, "volumes": [{"file": "persons.tbx"}]}).to_string(),
        )
        .expect("manifest");
        let env = run(&root, false, true);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert!(env.errors.iter().any(|e| e.code == "E_TBX_LIMITS"), "{:?}", env.errors);
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
