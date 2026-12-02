//! 规范标准表同步（自 `tools/standards_table.py` 迁移，ADR-0083）。
//!
//! 由 `rules/standards.json` 的 `cited` 层渲染 `rules/README.md` 标记区；
//! `--check` 只比对不写。标记缺失即错误，不猜位置。

use crate::{Envelope, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION};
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
    let cited = d
        .get("cited")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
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

pub fn run(root: &Path, write: bool) -> Envelope {
    let readme = root.join("rules").join("README.md");
    let text = match std::fs::read_to_string(&readme) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.standards-table", EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error(
                    "E_README",
                    format!("读 {} 失败: {err}", readme.display()),
                )]);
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
    if write && !matches {
        if let Err(err) = std::fs::write(&readme, new_text.as_bytes()) {
            return Envelope::new("check.standards-table", crate::EXIT_DATA_ERROR)
                .with_errors(vec![crate::Diagnostic::error("E_WRITE", err.to_string())]);
        }
    }
    let code = if matches || write {
        EXIT_OK
    } else {
        EXIT_VIOLATION
    };
    Envelope::new("check.standards-table", code).with_data(serde_json::json!({
        "matches": matches,
        "written": write && !matches,
        "cited": cited,
    }))
}
