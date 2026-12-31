//! `citation-overlap` 门禁：Q 台账与 TBX 同一片段双登记（073-F3／071-T058）。
//!
//! 判据：Q 层条目（`baseline/citations/citations.json` 中 `q_layer=true`）的引文
//! 归一化后，与 TBX 条目（terms／persons／quotations）的 `key` 或 `source` 完全
//! 相等，即双登记。只比 `key`／`source`，不比 `context`——Q-T 的 `context` 按
//! ADR-0118 承载原句全文，属语境内嵌，不是独立登记。
//!
//! 归一化：去斜体标记、标点、弯引号、空白，统一小写。命中输出的 `hash` 沿用
//! F1/Q 台账条目的原文 hash（同一口径），`norm_hash` 为归一化文本的 SHA-256 前 16。
//! 0 命中退出 0，任一命中退出 1。

use crate::termbase::tbx;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::LazyLock;

static PUNCT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"[*_‘’“”".,;:!?()\[\]…—–-]"#).expect("punct regex"));
static SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").expect("space regex"));

fn sha16(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    let hex = crate::hex_lower(hasher.finalize());
    hex[..16].to_string()
}

fn norm(text: &str) -> String {
    let stripped = PUNCT.replace_all(text, " ");
    SPACE.replace_all(stripped.trim(), " ").to_lowercase()
}

fn load_citations(root: &Path) -> std::io::Result<Value> {
    let text = std::fs::read_to_string(root.join("baseline/citations/citations.json"))?;
    serde_json::from_str(&text).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

pub fn run(root: &Path) -> Envelope {
    let doc = match load_citations(root) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.citation-overlap", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "citation-overlap",
                format!("Q 台账缺失或不可解析（先跑 F1 build）: {e}"),
            )]);
        }
    };
    let Some(entries) = doc["citations"].as_array().cloned() else {
        return Envelope::new("check.citation-overlap", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "citation-overlap",
            "Q 台账 citations 字段缺失或不是数组（拒绝空集假绿）",
        )]);
    };
    let mut q_layer: Vec<(String, String, String, String)> = Vec::new();
    for e in &entries {
        if !e.is_object() {
            return Envelope::new("check.citation-overlap", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "citation-overlap",
                "Q 台账 citations 条目必须是对象",
            )]);
        }
        let is_q = match e.get("q_layer") {
            None => false,
            Some(v) => match v.as_bool() {
                Some(b) => b,
                None => {
                    return Envelope::new("check.citation-overlap", EXIT_DATA_ERROR).with_errors(vec![
                        Diagnostic::error("citation-overlap", "Q 台账条目的 q_layer 必须是布尔值"),
                    ]);
                }
            },
        };
        if !is_q {
            continue;
        }
        let id = e["id"].as_str().unwrap_or("").to_string();
        let raw = e["quote"].as_str().unwrap_or("");
        if raw.trim().is_empty() {
            return Envelope::new("check.citation-overlap", EXIT_VIOLATION).with_errors(vec![Diagnostic::error(
                "citation-overlap",
                format!("Q 条目 {id} 的 quote 为空（q_layer=true 须有引文）"),
            )]);
        }
        let f1_hash = e["hash"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| sha16(raw));
        let normalized = norm(raw);
        let norm_hash = sha16(&normalized);
        q_layer.push((id, normalized, f1_hash, norm_hash));
    }
    if q_layer.is_empty() {
        return Envelope::new("check.citation-overlap", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "citation-overlap",
            "Q 台账无 q_layer=true 条目，拒绝空集假绿",
        )]);
    }

    let mut tbx_items: Vec<(String, String, String)> = Vec::new();
    let mut tbx_entries = 0usize;
    for kind in [tbx::Kind::Terms, tbx::Kind::Persons, tbx::Kind::Quotations] {
        let path = root.join("baseline/termbase").join(kind.file_name());
        if !path.exists() {
            return Envelope::new("check.citation-overlap", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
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
    for (id, quote, f1_hash, norm_hash) in &q_layer {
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
                    "hash": f1_hash,
                    "norm_hash": norm_hash,
                    "quote": quote.chars().take(120).collect::<String>(),
                }));
            }
        }
    }

    let ok = hits.is_empty();
    let mut env = Envelope::new("check.citation-overlap", if ok { EXIT_OK } else { EXIT_VIOLATION }).with_data(json!({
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
    use super::*;
    use super::{norm, sha16};
    use crate::termbase::tbx::{Kind, Record};
    use std::fs;

    #[test]
    fn norm_strips_markup_and_case() {
        assert_eq!(
            norm("*Veritas est adaequatio rei et intellectus*."),
            "veritas est adaequatio rei et intellectus"
        );
        assert_eq!(norm("  A  b "), "a b");
    }

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-cov-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        fs::write(p, content).expect("write");
    }

    fn tbx_fixture(root: &Path, key: &str, source: &str) {
        let mut rec = Record::base(Kind::Terms, key, source, "译");
        rec.date = "2026-12-01".to_string();
        let recs = vec![rec];
        let c = tbx::counts(&recs);
        write(
            root,
            "baseline/termbase/terms.tbx",
            &tbx::serialize(Kind::Terms, &recs, &c),
        );
        let mut prec = Record::base(Kind::Persons, "Abelard", "Abelard", "阿伯拉尔");
        prec.date = "2026-12-01".to_string();
        let precs = vec![prec];
        let pc = tbx::counts(&precs);
        write(
            root,
            "baseline/termbase/persons.tbx",
            &tbx::serialize(Kind::Persons, &precs, &pc),
        );
        // quotations.tbx 现为必需输入（缺失即数据错误）；空表也要显式建出。
        write(
            root,
            "baseline/termbase/quotations.tbx",
            &tbx::serialize(Kind::Quotations, &[], &tbx::counts(&[])),
        );
    }

    #[test]
    fn run_reports_missing_citations_or_tbx() {
        let root = unique("missing");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        write(
            &root,
            "baseline/citations/citations.json",
            &json!({"citations": []}).to_string(),
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "缺 TBX 应数据错误");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_passes_without_overlap() {
        let root = unique("ok");
        tbx_fixture(&root, "此在", "Dasein");
        write(
            &root,
            "baseline/citations/citations.json",
            &json!({"citations": [{"id": "Q1", "q_layer": true, "quote": "完全不同的话"}]}).to_string(),
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.data);
        assert_eq!(env.data["q_layer"], 1);
        assert_eq!(env.data["hits"], 0);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_flags_overlap_with_key_or_source() {
        let root = unique("hit");
        tbx_fixture(&root, "此在", "Dasein");
        let raw = "Dasein.";
        let f1_hash = sha16(raw);
        write(
            &root,
            "baseline/citations/citations.json",
            &json!({"citations": [
                {"id": "Q1", "q_layer": true, "quote": raw, "hash": f1_hash},
                {"id": "Q2", "q_layer": false, "quote": "此在"}
            ]})
            .to_string(),
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["hits"], 1, "{:?}", env.data);
        assert_eq!(env.data["details"][0]["field"], "source");
        assert_eq!(env.data["details"][0]["id"], "Q1");
        assert_eq!(env.data["details"][0]["hash"], json!(f1_hash));
        assert_eq!(env.data["details"][0]["norm_hash"], json!(sha16("dasein")));
        assert_ne!(env.data["details"][0]["hash"], env.data["details"][0]["norm_hash"]);
        // 非 Q 层不参与
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn hit_hash_keeps_f1_canonical_and_adds_norm_hash() {
        let root = unique("hashes");
        let raw = "*Veritas est adaequatio rei et intellectus*.";
        let f1_hash = sha16(raw);
        tbx_fixture(&root, "此在", raw);
        write(
            &root,
            "baseline/citations/citations.json",
            &json!({"citations": [
                {"id": "Q1", "q_layer": true, "quote": raw, "hash": f1_hash}
            ]})
            .to_string(),
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["hits"], 1, "{:?}", env.data);
        let detail = &env.data["details"][0];
        let norm_hash = sha16(&norm(raw));
        assert_eq!(detail["hash"], json!(f1_hash));
        assert_eq!(detail["norm_hash"], json!(norm_hash), "norm_hash 应取归一化文本");
        assert_ne!(detail["hash"], detail["norm_hash"]);
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
