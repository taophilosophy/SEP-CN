//! ISO 5060 人工抽样计划（自 `tools/qa_sample.py` 迁移；ADR-0095）。
//!
//! 规则：H2 分层，每层至少 1 段；总量 ≥ max(20, 10%)；按 sha256(slug:段序号) 升序取。
//! 本工具只产计划，不判定；任一样本 Critical 即转全量复核由人工执行。

use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::path::Path;

struct Seg {
    section: String,
    index: usize,
    text: String,
    hash: String,
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn segments(text: &str) -> Vec<Seg> {
    let mut out: Vec<Seg> = Vec::new();
    let mut section = "全文".to_string();
    let mut buf: Vec<String> = Vec::new();
    let flush = |out: &mut Vec<Seg>, section: &str, buf: &mut Vec<String>| {
        if !buf.is_empty() {
            out.push(Seg {
                section: section.to_string(),
                index: out.len(),
                text: buf.join(" ").trim().to_string(),
                hash: String::new(),
            });
            buf.clear();
        }
    };
    for line in text.split('\n') {
        if let Some(rest) = line.strip_prefix("## ") {
            flush(&mut out, &section, &mut buf);
            section = rest.trim().to_string();
            continue;
        }
        if line.starts_with("# ") {
            continue;
        }
        if line.trim().is_empty() {
            flush(&mut out, &section, &mut buf);
        } else {
            buf.push(line.trim().to_string());
        }
    }
    flush(&mut out, &section, &mut buf);
    out
}

fn plan(path: &str, min_ratio: f64, min_segments: usize) -> Result<serde_json::Value, String> {
    let text = std::fs::read_to_string(path).map_err(|_| format!("missing: {path}"))?;
    let slug = Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut segs = segments(&text);
    if segs.is_empty() {
        return Ok(json!({"slug": slug, "total": 0, "target": 0, "selected": []}));
    }
    let target = min_segments.max((segs.len() as f64 * min_ratio).ceil() as usize);
    for s in &mut segs {
        s.hash = sha256_hex(format!("{slug}:{}", s.index).as_bytes());
    }
    // 分层：H2 首次出现顺序；同层取 hash 最小段。
    let mut section_order: Vec<String> = Vec::new();
    let mut by_section: std::collections::HashMap<String, Vec<usize>> =
        std::collections::HashMap::new();
    for (i, s) in segs.iter().enumerate() {
        if !by_section.contains_key(&s.section) {
            section_order.push(s.section.clone());
        }
        by_section.entry(s.section.clone()).or_default().push(i);
    }
    let mut selected: Vec<usize> = Vec::new();
    for name in &section_order {
        if let Some(ids) = by_section.get(name)
            && let Some(&best) = ids.iter().min_by_key(|&&i| &segs[i].hash)
        {
            selected.push(best);
        }
    }
    let mut picked: HashSet<usize> = selected.iter().copied().collect();
    let mut order: Vec<usize> = (0..segs.len()).collect();
    order.sort_by(|&a, &b| segs[a].hash.cmp(&segs[b].hash));
    for i in order {
        if selected.len() >= target {
            break;
        }
        if picked.insert(i) {
            selected.push(i);
        }
    }
    selected.sort();
    let selected_json: Vec<serde_json::Value> = selected
        .iter()
        .map(|&i| {
            let s = &segs[i];
            json!({
                "section": s.section,
                "index": s.index,
                "hash": s.hash,
                "preview": s.text.chars().take(40).collect::<String>(),
            })
        })
        .collect();
    Ok(json!({
        "slug": slug,
        "total": segs.len(),
        "target": target,
        "sections": section_order.len(),
        "selected": selected_json,
    }))
}

/// CLI 入口：`sep qa-sample <doc> [--min-ratio 0.1] [--min-segments 20]`。
pub fn run(root: &Path, doc: &str, min_ratio: f64, min_segments: usize) -> Envelope {
    let path = if Path::new(doc).is_absolute() {
        Path::new(doc).to_path_buf()
    } else {
        root.join(doc)
    };
    let path_s = path.to_string_lossy().to_string();
    match plan(&path_s, min_ratio, min_segments) {
        Ok(v) => Envelope::new("qa-sample", EXIT_OK).with_data(v),
        Err(e) => Envelope::new("qa-sample", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", e)]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_split_by_h2_and_blank() {
        let text = "# H1\nintro line\n\n## A\np1\np2\n\n## B\np3\n";
        let s = segments(text);
        assert_eq!(s.len(), 3);
        assert_eq!(s[0].section, "全文");
        assert_eq!(s[0].text, "intro line");
        assert_eq!(s[1].section, "A");
        assert_eq!(s[1].text, "p1 p2");
        assert_eq!(s[2].section, "B");
    }

    #[test]
    fn plan_selects_min_per_section_and_target() {
        let root = std::env::temp_dir().join(format!("sep-qa-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let p = root.join("x.md");
        let mut text = String::from("# X\n");
        for i in 0..12 {
            text.push_str(&format!("## S{i}\npara {i}a\n\npara {i}b\n\n"));
        }
        std::fs::write(&p, text).unwrap();
        let v = plan(p.to_str().unwrap(), 0.1, 20).unwrap();
        assert_eq!(v["sections"], 12);
        assert_eq!(v["total"], 24);
        assert_eq!(v["target"], 20);
        // 每层 1 段已选 12 段，再补到 20
        assert_eq!(v["selected"].as_array().unwrap().len(), 20);
        std::fs::remove_dir_all(&root).ok();
    }
}
