//! 三表术语关系审计（自 `tools/term_relations.py` 迁移，T068／specs/008）。
//!
//! 四类关系只报告不修改：①重名（同一中文主形 ↔ 多登记键）②别名（归并行／亦作链）
//! ③一词多义（主形 ≥2 义）④匿名（harvest-cache 中 freq≥2 且登记册未收录）。
//! 词条扫描按 ADR-0009 的 `zh/<letter>/<slug>` 布局（修正 Python 原实现根级路径失效）。

use crate::termbase::coverage::nonstub_docs;
use crate::termbase::fold::norm_key;
use crate::{EXIT_OK, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;
use unicode_casefold::UnicodeCaseFold;

static FORM_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[/／；、;，]").unwrap());
static ALSO_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"亦作[“"]"#).unwrap());
static KEY_SLASH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*/\s*").unwrap());

const CACHE: &str = "specs/008-terminology-campaign/results/harvest-cache";

struct TableEntry {
    table: &'static str,
    line: usize,
    term: String,
    trans: String,
    forms: Vec<String>,
}

fn main_forms(trans: &str) -> Vec<String> {
    let head = trans.split('（').next().unwrap_or("").trim();
    FORM_SPLIT_RE
        .split(head)
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
        .collect()
}

fn load_tables(root: &Path) -> Vec<TableEntry> {
    let mut out = Vec::new();
    for (rel, label) in [("zh/shu-yu-biao.md", "术语"), ("zh/ren-ming-biao.md", "人名")] {
        let Ok(text) = std::fs::read_to_string(root.join(rel)) else {
            continue;
        };
        for (i, ln) in text.split('\n').enumerate() {
            if !ln.starts_with("| ") || ln.contains("----") {
                continue;
            }
            let cells: Vec<String> = ln
                .trim()
                .trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_string())
                .collect();
            let first = cells.first().cloned().unwrap_or_default();
            if cells.len() < 2
                || first.is_empty()
                || ["原文", "term"].iter().any(|w| w.case_fold().eq(first.case_fold()))
                || first.chars().all(|c| ":-— ".contains(c))
            {
                continue;
            }
            let trans = cells[1].clone();
            out.push(TableEntry {
                table: label,
                line: i + 1,
                forms: main_forms(&trans),
                term: first,
                trans,
            });
        }
    }
    out
}

fn doc_letter_slug(doc: &str) -> (String, String) {
    let p = Path::new(doc);
    let letter = p
        .parent()
        .and_then(|x| x.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let slug = p
        .file_stem()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    (letter, slug)
}

pub fn run(root: &Path, docs: &[String], out: Option<&str>) -> Envelope {
    let targets: Vec<String> = if docs.is_empty() {
        nonstub_docs(root)
    } else {
        docs.to_vec()
    };
    let tables = load_tables(root);
    let today = crate::task::now_iso()[..10].to_string();
    let mut rep = vec![format!(
        "=== 术语关系审计 {today} | 词条 {} | 登记行 {} ===",
        targets.len(),
        tables.len()
    )];
    // ① 重名：中文主形 → 多登记键
    let mut zh_index: std::collections::BTreeMap<String, Vec<&TableEntry>> = std::collections::BTreeMap::new();
    for e in &tables {
        for f in &e.forms {
            zh_index.entry(f.clone()).or_default().push(e);
        }
    }
    let collisions: Vec<(&String, &Vec<&TableEntry>)> = zh_index.iter().filter(|(_, es)| es.len() > 1).collect();
    rep.push(String::new());
    rep.push(format!("## ① 重名（同一中文主形 ↔ 多登记键）：{} 组", collisions.len()));
    for (f, es) in &collisions {
        let keys = es
            .iter()
            .map(|e| format!("{}[{} L{}]", e.term, e.table, e.line))
            .collect::<Vec<_>>()
            .join("；");
        rep.push(format!("  「{f}」← {keys}"));
    }
    // ② 别名
    let slash_rows: Vec<&TableEntry> = tables.iter().filter(|e| e.term.contains('/')).collect();
    let ye_zuo: Vec<&TableEntry> = tables.iter().filter(|e| ALSO_RE.is_match(&e.trans)).collect();
    rep.push(String::new());
    rep.push(format!(
        "## ② 别名：归并行 {} 行 | 含亦作链 {} 行（设计内，不构成缺口）",
        slash_rows.len(),
        ye_zuo.len()
    ));
    for e in slash_rows.iter().take(12) {
        rep.push(format!(
            "  归并: {} → {}",
            e.term,
            e.forms.first().cloned().unwrap_or_default()
        ));
    }
    // ③ 一词多义
    let poly: Vec<&TableEntry> = tables.iter().filter(|e| e.forms.len() >= 2).collect();
    rep.push(String::new());
    rep.push(format!(
        "## ③ 一词多义（主形 ≥2 义，按语境分行使用）：{} 行",
        poly.len()
    ));
    for e in poly.iter().take(25) {
        rep.push(format!("  {}[{}] = {}", e.term, e.table, e.forms.join("；")));
    }
    // ④ 匿名
    rep.push(String::new());
    rep.push("## ④ 匿名（译文使用而登记册未收录，freq≥2）".to_string());
    let mut anon_total = 0usize;
    let mut docs_sorted = targets.clone();
    docs_sorted.sort();
    for doc in &docs_sorted {
        let (letter, slug) = doc_letter_slug(doc);
        let cache_p = root.join(CACHE).join(format!("{letter}.{slug}.json"));
        let Ok(text) = std::fs::read_to_string(&cache_p) else {
            continue;
        };
        let Ok(cache) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        let mut reg_keys: HashSet<String> = HashSet::new();
        for e in &tables {
            reg_keys.insert(norm_key(&e.term));
            for part in KEY_SLASH_RE.split(&e.term) {
                if !part.trim().is_empty() {
                    reg_keys.insert(norm_key(part));
                }
            }
        }
        let mut cands: Vec<(u64, String, String)> = Vec::new();
        if let Some(counts) = cache.get("counts").and_then(Value::as_object) {
            for (k, cnt) in counts {
                let Some(n) = cnt.as_u64() else {
                    continue;
                };
                if n < 2 {
                    continue;
                }
                let typ = cache
                    .get("types")
                    .and_then(|v| v.get(k))
                    .and_then(Value::as_str)
                    .unwrap_or("phrase")
                    .to_string();
                if !["phrase", "italic", "ism", "topic"].contains(&typ.as_str()) {
                    continue;
                }
                if reg_keys.contains(k) {
                    continue;
                }
                let form = cache
                    .get("forms")
                    .and_then(|v| v.get(k))
                    .and_then(Value::as_str)
                    .unwrap_or(k.as_str())
                    .to_string();
                cands.push((n, form, typ));
            }
        }
        cands.sort_by(|a, b| b.cmp(a));
        if !cands.is_empty() {
            anon_total += cands.len();
            rep.push(format!("  {doc}：{} 个", cands.len()));
            for (cnt, form, typ) in cands.iter().take(10) {
                rep.push(format!("    {cnt}× [{typ}] {form}"));
            }
        }
    }
    rep.push(format!("  匿名合计：{anon_total} 个（低频尾部随词条翻译核定）"));
    let report = rep.join("\n");
    let mut out_path = Value::Null;
    if let Some(p) = out {
        let path = if Path::new(p).is_absolute() {
            std::path::PathBuf::from(p)
        } else {
            root.join(p)
        };
        if std::fs::write(&path, format!("{report}\n")).is_ok() {
            out_path = json!(p);
        }
    }
    Envelope::new("termbase.relations", EXIT_OK).with_data(json!({
        "docs": targets.len(),
        "rows": tables.len(),
        "collisions": collisions.len(),
        "anonymous": anon_total,
        "out": out_path,
        "report": report,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_forms_split() {
        assert_eq!(
            main_forms("构造主义；建构主义（亦作“构成主义”）"),
            vec!["构造主义", "建构主义"]
        );
    }

    #[test]
    fn slash_and_also_detection() {
        assert!(ALSO_RE.is_match("亦作“构成主义”"));
    }
}
