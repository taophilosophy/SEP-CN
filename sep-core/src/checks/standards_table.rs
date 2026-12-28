//! 规范标准表同步（自 `tools/standards_table.py` 迁移，ADR-0083）。
//!
//! 由 `rules/standards.json` 的 `cited` 层渲染 `rules/README.md` 标记区；
//! `--check` 只比对不写。标记缺失即错误，不猜位置。

use crate::{EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde_json::Value;
use std::path::Path;

const BEGIN: &str = "<!-- standards:begin -->";
const END: &str = "<!-- standards:end -->";

fn render(root: &Path) -> Result<(String, usize), String> {
    let p = root.join("rules").join("standards.json");
    let text = std::fs::read_to_string(&p).map_err(|e| format!("读 {} 失败: {e}", p.display()))?;
    let d: Value = serde_json::from_str(&text).map_err(|e| format!("{} 非法 JSON: {e}", p.display()))?;
    let mut rows = vec![
        "| 域 | 标准 | 版本/状态 | 落点 |".to_string(),
        "| ---- | ---- | ---- | ---- |".to_string(),
    ];
    let cited = d.get("cited").and_then(|x| x.as_array()).cloned().unwrap_or_default();
    for c in &cited {
        rows.push(format!(
            "| {} | {} | {} | {} |",
            c.get("domain").and_then(|x| x.as_str()).unwrap_or(""),
            c.get("std").and_then(|x| x.as_str()).unwrap_or(""),
            c.get("status").and_then(|x| x.as_str()).unwrap_or(""),
            c.get("owner").and_then(|x| x.as_str()).unwrap_or(""),
        ));
    }
    Ok((rows.join("\n"), cited.len()))
}

fn rewrite(text: &str, table: &str) -> Result<String, String> {
    let Some(begin_pos) = text.find(BEGIN) else {
        return Err(format!("README 缺 standards 标记（{BEGIN} / {END}）"));
    };
    let Some(end_rel) = text[begin_pos..].find(END) else {
        return Err(format!("README 缺 standards 标记（{BEGIN} / {END}）"));
    };
    let head = &text[..begin_pos];
    let tail = &text[begin_pos + end_rel + END.len()..];
    Ok(format!("{head}{BEGIN}\n{table}\n{END}{tail}"))
}

fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "无父目录"))?;
    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("standards");
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = dir.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    if let Err(e) = std::fs::write(&tmp, text) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

pub fn run(root: &Path, write: bool) -> Envelope {
    let readme = root.join("rules").join("README.md");
    let text = match std::fs::read_to_string(&readme) {
        // Python 文本模式按通用换行读入；Rust 保持同一口径，避免 Windows 检出 CRLF 假红。
        Ok(v) => v.replace("\r\n", "\n").replace('\r', "\n"),
        Err(err) => {
            return Envelope::new("check.standards-table", EXIT_INPUT_MISSING).with_errors(vec![
                crate::Diagnostic::error("E_README", format!("读 {} 失败: {err}", readme.display())),
            ]);
        }
    };
    let (table, cited) = match render(root) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.standards-table", EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_STANDARDS", err)]);
        }
    };
    let new_text = match rewrite(&text, &table) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.standards-table", EXIT_VIOLATION)
                .with_errors(vec![crate::Diagnostic::error("E_MARKER", err)]);
        }
    };
    let matches = new_text == text;
    if write
        && !matches
        && let Err(err) = write_atomic(&readme, &new_text)
    {
        return Envelope::new("check.standards-table", crate::EXIT_DATA_ERROR)
            .with_errors(vec![crate::Diagnostic::error("E_WRITE", err.to_string())]);
    }
    let code = if matches || write { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("check.standards-table", code).with_data(serde_json::json!({
        "matches": matches,
        "written": write && !matches,
        "cited": cited,
    }))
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
        let root = std::env::temp_dir().join(format!("sep-stdtab-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    fn fixture(tag: &str) -> std::path::PathBuf {
        let root = unique(tag);
        fs::create_dir_all(root.join("rules")).expect("rules dir");
        fs::write(
            root.join("rules/standards.json"),
            serde_json::json!({
                "cited": [
                    {"domain": "标点", "std": "GB/T 15834-2011", "status": "现行", "owner": "rules/02"},
                    {"domain": "引文", "std": "GB/T 7714-2025", "status": "现行", "owner": "rules/07"}
                ]
            })
            .to_string(),
        )
        .expect("standards.json");
        fs::write(
            root.join("rules/README.md"),
            "# 规则\n\n<!-- standards:begin -->\n旧表\n<!-- standards:end -->\n尾\n",
        )
        .expect("README");
        root
    }

    #[test]
    fn render_builds_table_from_cited() {
        let root = fixture("render");
        let (table, cited) = render(&root).expect("render");
        assert_eq!(cited, 2);
        assert!(
            table.contains("| 标点 | GB/T 15834-2011 | 现行 | rules/02 |"),
            "{table}"
        );
        assert!(table.contains("| 引文 | GB/T 7714-2025 | 现行 | rules/07 |"));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn rewrite_reports_missing_markers() {
        assert!(rewrite("没有标记", "t").is_err());
        assert!(rewrite("<!-- standards:begin -->\nx", "t").is_err());
        let r = rewrite("前<!-- standards:begin -->\nold\n<!-- standards:end -->后", "NEW").expect("ok");
        assert_eq!(r, "前<!-- standards:begin -->\nNEW\n<!-- standards:end -->后");
    }

    #[test]
    fn run_detects_drift_and_writes_only_when_asked() {
        let root = fixture("run");
        let env = run(&root, false);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["matches"], false);
        assert_eq!(env.data["cited"], 2);
        // 干跑不写
        let before = fs::read_to_string(root.join("rules/README.md")).expect("read");
        assert!(before.contains("旧表"));
        // --write 写回且第二次匹配
        let env2 = run(&root, true);
        assert_eq!(env2.exit_code, EXIT_OK);
        assert_eq!(env2.data["written"], true);
        let after = fs::read_to_string(root.join("rules/README.md")).expect("read");
        assert!(after.contains("| 标点 | GB/T 15834-2011 | 现行 | rules/02 |"));
        let env3 = run(&root, false);
        assert_eq!(env3.exit_code, EXIT_OK);
        assert_eq!(env3.data["matches"], true);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn write_atomic_replaces_by_rename_not_in_place() {
        let root = unique("atomic");
        fs::create_dir_all(root.join("rules")).expect("rules dir");
        let path = root.join("rules/README.md");
        let link = root.join("rules/README.link.md");
        fs::write(&path, "old").expect("write old");
        fs::hard_link(&path, &link).expect("hard link");
        write_atomic(&path, "new").expect("atomic write");
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(fs::read_to_string(&link).unwrap(), "old", "原子替换不得原地改旧 inode");
        let leftovers: Vec<_> = fs::read_dir(root.join("rules"))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "不得残留临时文件：{leftovers:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_reports_missing_standards_or_readme() {
        let root = unique("missing");
        fs::create_dir_all(root.join("rules")).expect("rules dir");
        let env = run(&root, false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        fs::write(root.join("rules/standards.json"), "{}").expect("standards.json");
        let env2 = run(&root, false);
        assert_eq!(env2.exit_code, EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
