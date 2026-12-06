//! `citation-overlap` 门禁：Q 台账与 TBX 同一片段双登记（073-F3／071-T058）。
//!
//! 判据：Q 层条目（`baseline/citations/citations.json` 中 `q_layer=true`）的引文
//! 归一化后，与 TBX 条目（terms／persons／quotations）的 `key` 或 `source` 完全
//! 相等，即双登记。只比 `key`／`source`，不比 `context`——Q-T 的 `context` 按
//! ADR-0118 承载原句全文，属语境内嵌，不是独立登记。
//!
//! 归一化：去斜体标记、标点、弯引号、空白，统一小写。0 命中退出 0，任一命中退出 1。

use crate::termbase::tbx;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::LazyLock;

static PUNCT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"[*_‘’“”".,;:!?()\[\]…—–-]"#).expect("punct regex"));
static SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").expect("space regex"));

fn sha16(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    let hex = format!("{:x}", hasher.finalize());
    hex[..16].to_string()
}

fn norm(text: &str) -> String {
    let stripped = PUNCT.replace_all(text, " ");
    SPACE.replace_all(stripped.trim(), " ").to_lowercase()
}

fn load_citations(root: &Path) -> std::io::Result<Value> {
    let text = std::fs::read_to_string(root.join("baseline/citations/citations.json"))?;
    serde_json::from_str(&text)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

pub fn run(root: &Path) -> Envelope {
    let doc = match load_citations(root) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.citation-overlap", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error(
                    "citation-overlap",
                    format!("Q 台账缺失或不可解析（先跑 F1 build）: {e}"),
                )]);
        }
    };
    let entries = doc["citations"].as_array().cloned().unwrap_or_default();
    let q_layer: Vec<(String, String)> = entries
        .iter()
        .filter(|e| e["q_layer"].as_bool().unwrap_or(false))
        .map(|e| {
            (
                e["id"].as_str().unwrap_or("").to_string(),
                norm(e["quote"].as_str().unwrap_or("")),
            )
        })
        .collect();

    let mut tbx_items: Vec<(String, String, String)> = Vec::new();
    let mut tbx_entries = 0usize;
    for kind in [tbx::Kind::Terms, tbx::Kind::Persons, tbx::Kind::Quotations] {
        let path = root.join("baseline/termbase").join(kind.file_name());
        if !path.exists() {
            if kind == tbx::Kind::Quotations {
                continue;
            }
            return Envelope::new("check.citation-overlap", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error(
                    "citation-overlap",
                    format!("TBX 缺失: {}", path.display()),
                )]);
        }
        let parsed = match tbx::parse(&path) {
            Ok(p) => p,
            Err(e) => {
                return Envelope::new("check.citation-overlap", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("citation-overlap", e)]);
            }
        };
        tbx_entries += parsed.records.len();
        for rec in &parsed.records {
            let name = kind.file_name().to_string();
            tbx_items.push((name.clone(), "key".to_string(), norm(&rec.key)));
            if !rec.source.is_empty() {
                tbx_items.push((name, "source".to_string(), norm(&rec.source)));
            }
        }
    }

    let mut hits = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (id, quote) in &q_layer {
        if quote.is_empty() {
            continue;
        }
        for (file, field, text) in &tbx_items {
            if text.is_empty() {
                continue;
            }
            if text == quote && seen.insert((id.clone(), file.clone())) {
                hits.push(json!({
                    "id": id,
                    "tbx": file,
                    "field": field,
                    "hash": sha16(quote),
                    "quote": quote.chars().take(120).collect::<String>(),
                }));
            }
        }
    }

    let ok = hits.is_empty();
    let mut env = Envelope::new(
        "check.citation-overlap",
        if ok { EXIT_OK } else { EXIT_VIOLATION },
    )
    .with_data(json!({
        "q_layer": q_layer.len(),
        "tbx_entries": tbx_entries,
        "hits": hits.len(),
        "details": hits,
    }));
    if !ok {
        env = env.with_errors(vec![Diagnostic::error(
            "citation-overlap",
            format!("Q 台账与 TBX 双登记 {} 处（要求 0）", hits.len()),
        )]);
    }
    env
}

#[cfg(test)]
mod tests {
    use super::norm;

    #[test]
    fn norm_strips_markup_and_case() {
        assert_eq!(
            norm("*Veritas est adaequatio rei et intellectus*."),
            "veritas est adaequatio rei et intellectus"
        );
        assert_eq!(norm("  A  b "), "a b");
    }
}
