//! 术语概念层校验（自 `tools/check_term_concepts.py` 迁移，ADR-0084 D5=B）。
//!
//! 指称层 `zh/shu-yu-biao.md` 中裁定日期 ≥ since 的键，必须在
//! `baseline/term-concepts.md` 有定义与学科域都非空的概念行。

use crate::{Envelope, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION};
use regex::Regex;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const REG: &str = "zh/shu-yu-biao.md";
const CON: &str = "baseline/term-concepts.md";

static DATE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap());

fn rows(path: &Path) -> Result<Vec<BTreeMap<String, String>>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("读 {} 失败: {e}", path.display()))?;
    let mut out = Vec::new();
    let mut header: Option<Vec<String>> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if !line.starts_with('|') {
            continue;
        }
        let cells: Vec<String> = line
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().to_string())
            .collect();
        let Some(h) = header.as_ref() else {
            header = Some(cells);
            continue;
        };
        let joined: String = cells.concat();
        if joined.chars().all(|c| matches!(c, '-' | ':' | ' ')) {
            continue;
        }
        let mut row = BTreeMap::new();
        for (k, v) in h.iter().zip(cells.iter()) {
            row.insert(k.clone(), v.clone());
        }
        out.push(row);
    }
    Ok(out)
}

fn check(
    reg_rows: &[BTreeMap<String, String>],
    con_rows: &[BTreeMap<String, String>],
    since: &str,
) -> Vec<(String, String)> {
    let con: BTreeSet<String> = con_rows
        .iter()
        .filter(|r| {
            r.get("定义").map(|x| !x.trim().is_empty()).unwrap_or(false)
                && r.get("学科域").map(|x| !x.trim().is_empty()).unwrap_or(false)
        })
        .filter_map(|r| r.get("键").map(|x| x.trim().to_string()))
        .collect();
    let mut missing = Vec::new();
    for r in reg_rows {
        let key = r.get("键").map(|x| x.trim()).unwrap_or("");
        let date = r.get("裁定日期").map(|x| x.trim()).unwrap_or("");
        if key.is_empty() || !DATE_RE.is_match(date) || date < since {
            continue;
        }
        if !con.contains(key) {
            missing.push((key.to_string(), date.to_string()));
        }
    }
    missing
}

fn resolve(root: &Path, rel: &str) -> PathBuf {
    if Path::new(rel).is_absolute() {
        PathBuf::from(rel)
    } else {
        root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR))
    }
}

pub fn run(
    root: &Path,
    registry: Option<&str>,
    concepts: Option<&str>,
    since: &str,
    strict: bool,
) -> Envelope {
    let reg = resolve(root, registry.unwrap_or(REG));
    let con = resolve(root, concepts.unwrap_or(CON));
    for p in [&reg, &con] {
        if !p.exists() {
            return Envelope::new("check.term-concepts", EXIT_INPUT_MISSING).with_errors(vec![
                crate::Diagnostic::error("E_INPUT", format!("输入缺失: {}", p.display())),
            ]);
        }
    }
    let reg_rows = match rows(&reg) {
        Ok(v) => v,
        Err(err) => return err_env(err),
    };
    let con_rows = match rows(&con) {
        Ok(v) => v,
        Err(err) => return err_env(err),
    };
    let missing = check(&reg_rows, &con_rows, since);
    let code = if strict && !missing.is_empty() {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    Envelope::new("check.term-concepts", code).with_data(json!({
        "since": since,
        "strict": strict,
        "missing": missing.iter().take(20).map(|(k, d)| json!([k, d])).collect::<Vec<_>>(),
        "missing_count": missing.len(),
    }))
}

fn err_env(msg: String) -> Envelope {
    Envelope::new("check.term-concepts", crate::EXIT_DATA_ERROR)
        .with_errors(vec![crate::Diagnostic::error("E_INPUT", msg)])
}
