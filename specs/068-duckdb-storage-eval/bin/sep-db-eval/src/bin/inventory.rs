#![forbid(unsafe_code)]

//! 全项目文件体量清点（Rust；不修改任何文件）。
//! 输出 `specs/068-duckdb-storage-eval/results/inventory.json`。

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Map, Value};

type AnyResult<T> = Result<T, Box<dyn Error>>;

const SKIP: &[&str] = &[
    ".git",
    "node_modules",
    "node_modules@",
    ".venv",
    "__pycache__",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
];

fn main() -> AnyResult<()> {
    let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = crate_dir
        .ancestors()
        .nth(4)
        .ok_or("cannot locate repository root")?
        .to_path_buf();
    let results = root
        .join("specs")
        .join("068-duckdb-storage-eval")
        .join("results");

    let mut top: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    let mut ext: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    let mut total_files = 0u64;
    let mut total_bytes = 0u64;

    let mut stack = vec![root.clone()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            let p = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if ft.is_dir() {
                if SKIP.contains(&name.as_ref()) {
                    continue;
                }
                stack.push(p);
            } else if ft.is_file() {
                let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                total_files += 1;
                total_bytes += size;
                let rel = p.strip_prefix(&root).unwrap_or(&p);
                let key = rel
                    .components()
                    .next()
                    .map(|c| c.as_os_str().to_string_lossy().to_string())
                    .unwrap_or_else(|| "(root)".into());
                let e = top.entry(key).or_insert((0, 0));
                e.0 += 1;
                e.1 += size;
                let ext_key = p
                    .extension()
                    .map(|s| s.to_string_lossy().to_lowercase())
                    .unwrap_or_else(|| "(none)".into());
                let e = ext.entry(ext_key).or_insert((0, 0));
                e.0 += 1;
                e.1 += size;
            }
        }
    }

    let tracked = tracked_stats(&root);
    let mut top_json = Vec::new();
    let mut top_sorted: Vec<_> = top.into_iter().collect();
    top_sorted.sort_by_key(|(_, (_, b))| std::cmp::Reverse(*b));
    for (name, (files, bytes)) in top_sorted {
        top_json.push(json!({
            "top": name,
            "files": files,
            "bytes": bytes,
            "human": human(bytes)
        }));
    }
    let mut ext_json = Vec::new();
    let mut ext_sorted: Vec<_> = ext.into_iter().collect();
    ext_sorted.sort_by_key(|(_, (_, b))| std::cmp::Reverse(*b));
    for (name, (files, bytes)) in ext_sorted.into_iter().take(25) {
        ext_json.push(json!({
            "ext": name,
            "files": files,
            "bytes": bytes,
            "human": human(bytes)
        }));
    }

    let out = json!({
        "schema": "sep-cn-duckdb-inventory/1",
        "root": root.to_string_lossy().replace('\\', "/"),
        "total_files": total_files,
        "total_bytes": total_bytes,
        "total_human": human(total_bytes),
        "tracked": tracked,
        "by_top": top_json,
        "by_ext": ext_json,
    });
    fs::create_dir_all(&results)?;
    let path = results.join("inventory.json");
    fs::write(&path, serde_json::to_string_pretty(&out)? + "\n")?;
    println!("{}", serde_json::to_string_pretty(&out)?);
    eprintln!("[sep-db-inventory] written to {}", path.display());
    Ok(())
}

fn tracked_stats(root: &Path) -> Value {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("ls-files")
        .arg("-z")
        .output();
    let Ok(output) = output else {
        return json!({"error": "git ls-files failed"});
    };
    if !output.status.success() {
        return json!({"error": "git ls-files non-zero"});
    }
    let mut files = 0u64;
    let mut bytes = 0u64;
    for raw in output.stdout.split(|b| *b == 0) {
        if raw.is_empty() {
            continue;
        }
        let rel = String::from_utf8_lossy(raw);
        let p = root.join(rel.as_ref());
        if let Ok(meta) = fs::metadata(&p) {
            files += 1;
            bytes += meta.len();
        }
    }
    json!({
        "files": files,
        "bytes": bytes,
        "human": human(bytes)
    })
}

fn human(n: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = n as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}
