//! TBX 数量控制（069 T104／FR-36）：目录集合＝声明集合；单文件 ≤20 MB 且 ≤50,000 条。

use std::path::Path;

use serde_json::json;

use crate::{Diagnostic, Envelope, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION};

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
                        errors.push(Diagnostic::error(
                            "E_TBX_INVENTORY",
                            "manifest.json 无 volumes[].file",
                        ));
                    } else {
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
            if p.extension().and_then(|s| s.to_str()) == Some("tbx") {
                if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                    actual.push(name.to_string());
                }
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
        if limits && over && !manifest.is_file() {
            errors.push(Diagnostic::error(
                "E_TBX_LIMITS",
                format!("{name} 越限：{bytes} B／{entries} 条（无批准的 manifest.json）"),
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
