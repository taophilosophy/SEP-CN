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

fn parse_table(text: &str, label: &'static str) -> Vec<TableEntry> {
    let mut out = Vec::new();
    let mut in_fence = false;
    for (i, ln) in text.split('\n').enumerate() {
        let trimmed = ln.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        // 登记册末尾「登记格式说明」以代码围栏承载示例行；示例不是登记行。
        if in_fence || !ln.starts_with("| ") || ln.contains("----") {
            continue;
        }
        let cells: Vec<String> = ln
            .trim()
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().to_string())
            .collect();
        let first = cells.first().cloned().unwrap_or_default();
        // 只过滤真表头：`键`（现行两表）或旧式 `原文/term/key + 译法` 组合。
        // 不得单凭首列等于 term/原文/key 过滤——`term`（词项）是合法登记键。
        let legacy_header = ["原文", "term", "key"]
            .iter()
            .any(|w| w.case_fold().eq(first.case_fold()))
            && cells.get(2).is_some_and(|c| {
                ["译法", "译文", "translation"]
                    .iter()
                    .any(|w| w.case_fold().eq(c.case_fold()))
            });
        if cells.len() < 2
            || first.is_empty()
            || first.case_fold().eq("键".case_fold())
            || legacy_header
            || first.chars().all(|c| ":-— ".contains(c))
        {
            continue;
        }
        // 与 Python 审计同口径：第二列（术语表为原文、人名表为别名）。
        let trans = cells[1].clone();
        out.push(TableEntry {
            table: label,
            line: i + 1,
            forms: main_forms(&trans),
            term: first,
            trans,
        });
    }
    out
}

fn load_tables(root: &Path) -> Vec<TableEntry> {
    let mut out = Vec::new();
    for (rel, label) in [("zh/shu-yu-biao.md", "术语"), ("zh/ren-ming-biao.md", "人名")] {
        let Ok(text) = std::fs::read_to_string(root.join(rel)) else {
            continue;
        };
        out.extend(parse_table(&text, label));
    }
    out
}

/// 全量词条清单（含存根与点号次级页），不做 `>10 非空行` 过滤。
pub(crate) fn all_docs(root: &Path) -> Vec<String> {
    let zh = root.join("zh");
    let Ok(rd) = std::fs::read_dir(&zh) else {
        return Vec::new();
    };
    let mut dirs: Vec<std::path::PathBuf> = rd
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && p.file_name().is_some_and(|n| {
                    let s = n.to_string_lossy();
                    s.chars().count() == 1
                        && s.chars()
                            .next()
                            .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                })
        })
        .collect();
    dirs.sort();
    let mut docs = Vec::new();
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        let mut files: Vec<std::path::PathBuf> = rd
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "md"))
            .collect();
        files.sort();
        for p in files {
            docs.push(p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/"));
        }
    }
    docs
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

fn tsv_cell(s: &str) -> String {
    let s = s.replace(['\t', '\n', '\r'], " ");
    if s.chars().count() > 2000 {
        format!(
            "{}…(+{})",
            s.chars().take(2000).collect::<String>(),
            s.chars().count() - 2000
        )
    } else {
        s
    }
}

pub fn run(root: &Path, docs: &[String], out: Option<&str>, all: bool, tsv: bool) -> Envelope {
    let targets: Vec<String> = if docs.is_empty() {
        if all { all_docs(root) } else { nonstub_docs(root) }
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
    let mut tsv_rows: Vec<[String; 7]> = Vec::new();
    let mut push_tsv = |section: &str, key: &str, table: &str, line: &str, target: &str, forms: &str, detail: &str| {
        tsv_rows.push([
            section.to_string(),
            tsv_cell(key),
            table.to_string(),
            line.to_string(),
            tsv_cell(target),
            tsv_cell(forms),
            tsv_cell(detail),
        ]);
    };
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
        push_tsv("collision", f, "", "", &es.len().to_string(), "", &keys);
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
    for e in &slash_rows {
        push_tsv(
            "alias",
            &e.term,
            e.table,
            &e.line.to_string(),
            &e.forms.first().cloned().unwrap_or_default(),
            &e.trans,
            "归并行",
        );
    }
    for e in &ye_zuo {
        push_tsv("alias", &e.term, e.table, &e.line.to_string(), "", &e.trans, "亦作链");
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
    for e in &poly {
        push_tsv(
            "polysemy",
            &e.term,
            e.table,
            &e.line.to_string(),
            &e.forms.join("；"),
            &e.trans,
            "",
        );
    }
    // ④ 匿名
    rep.push(String::new());
    rep.push("## ④ 匿名（译文使用而登记册未收录，freq≥2）".to_string());
    let mut reg_keys: HashSet<String> = HashSet::new();
    for e in &tables {
        reg_keys.insert(norm_key(&e.term));
        for part in KEY_SLASH_RE.split(&e.term) {
            if !part.trim().is_empty() {
                reg_keys.insert(norm_key(part));
            }
        }
    }
    let mut anon_total = 0usize;
    let mut cache_hits = 0usize;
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
        cache_hits += 1;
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
        for (cnt, form, typ) in &cands {
            push_tsv(
                "anonymous",
                &form.case_fold().collect::<String>(),
                "",
                "",
                doc,
                &format!("{cnt}"),
                typ,
            );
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
        let body = if tsv {
            let mut lines = vec!["section\tkey\ttable\tline\ttarget\tforms\tdetail".to_string()];
            lines.extend(tsv_rows.iter().map(|r| r.join("\t")));
            format!("{}\n", lines.join("\n"))
        } else {
            format!("{report}\n")
        };
        if std::fs::write(&path, body).is_ok() {
            out_path = json!(p);
        }
    }
    Envelope::new("termbase.relations", EXIT_OK).with_data(json!({
        "docs": targets.len(),
        "rows": tables.len(),
        "collisions": collisions.len(),
        "aliases": slash_rows.len() + ye_zuo.len(),
        "polysemy": poly.len(),
        "anonymous": anon_total,
        "cache_hits": cache_hits,
        "all": all,
        "tsv_rows": tsv_rows.len(),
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

    #[test]
    fn table_header_is_not_a_row() {
        let text = "\
| 键 | 原文 | 译法 | 首现 | 依据 | 日期 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| AI art | — | AI 艺术 | digital-art | 学界惯例 | 2026-11-28 |
";
        let rows = parse_table(text, "术语");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].term, "AI art");
        assert_eq!(rows[0].line, 3);
    }

    #[test]
    fn term_key_is_not_a_header() {
        let text = "\
| 键 | 原文 | 译法 | 首现 | 依据 | 日期 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| term | — | 词项 | william-jevons | 学界通行 | 2026-11-07 |
";
        let rows = parse_table(text, "术语");
        assert_eq!(rows.len(), 1, "合法键 term 不得被表头过滤误杀");
        assert_eq!(rows[0].term, "term");
    }

    #[test]
    fn person_header_is_not_a_row() {
        let text = "\
| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现（slug 或书目） | 依据 | 裁定日期 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| Abelard, Peter | — | 阿伯拉尔 | 法兰西 | 1079–1142 | abelard | 学界通行 | 2026-11-01 |
";
        let rows = parse_table(text, "人名");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].term, "Abelard, Peter");
    }

    #[test]
    fn all_docs_follows_zh_layout_not_root_legacy() {
        let base = std::env::temp_dir().join(format!("sep-a1-path-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("zh/a")).unwrap();
        std::fs::create_dir_all(base.join("a")).unwrap();
        std::fs::write(base.join("zh/a/x.md"), "# x\n").unwrap();
        std::fs::write(base.join("a/legacy.md"), "# legacy\n").unwrap();
        let docs = all_docs(&base);
        assert!(docs.contains(&"zh/a/x.md".to_string()));
        assert!(!docs.iter().any(|d| d == "a/legacy.md"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn alias_row_keeps_all_forms() {
        let text = "\
| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现（slug 或书目） | 依据 | 裁定日期 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| Abelard, Peter | 阿伯拉尔／彼得·阿伯拉尔 | 阿伯拉尔 | 法兰西 | 1079–1142 | abelard | 学界通行 | 2026-11-01 |
";
        let rows = parse_table(text, "人名");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].forms, vec!["阿伯拉尔", "彼得·阿伯拉尔"]);
    }

    #[test]
    fn fenced_format_examples_are_not_rows() {
        let text = r#"
| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现（slug 或书目） | 依据 | 裁定日期 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| Abelard, Peter | — | 阿伯拉尔 | 法兰西 | 1079–1142 | abelard | 学界通行 | 2026-11-01 |

## 登记格式说明

```
| al-Farghānī | الفرغاني；阿尔-法尔加尼（旧形） | 法尔加尼 | 中亚（法拉干）／天文学 | c. 798–c. 870 | copernicus | 学界通行 | 2026-11-22 |
| al-Battānī | البتاني；阿尔-巴塔尼（旧形） | 巴塔尼 | 美索不达米亚（哈兰）／天文学 | c. 858–929 | copernicus | 学界通行 | 2026-11-22 |
```
"#;
        let rows = parse_table(text, "人名");
        assert_eq!(rows.len(), 1, "代码围栏内的格式示例不得计入登记行");
        assert_eq!(rows[0].term, "Abelard, Peter");
    }
}
