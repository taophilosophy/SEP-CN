//! 三表术语关系审计（自 `tools/term_relations.py` 迁移，T068／specs/008）。
//!
//! 四类关系只报告不修改：①重名（同一中文主形 ↔ 多登记键）②别名（归并行／亦作链）
//! ③一词多义（主形 ≥2 义）④匿名（harvest-cache 中 freq≥2 且登记册未收录）。
//! 词条扫描按 ADR-0009 的 `zh/<letter>/<slug>` 布局（修正 Python 原实现根级路径失效）。

use crate::termbase::coverage::nonstub_docs;
use crate::termbase::fold::norm_key;
use crate::termbase::tbx::Kind;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, Envelope};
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
/// 非术语占位译法（不参与中文主形撞形统计）。
pub(crate) const META_TRANS: &[&str] = &["保留原文", "拉丁原文保留", "保留英文", "保留梵文", "保留拉丁形"];

struct TableEntry {
    table: &'static str,
    line: usize,
    term: String,
    trans: String,
    forms: Vec<String>,
}

pub(crate) fn main_forms(trans: &str) -> Vec<String> {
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
    let mut trans_col: Option<usize> = None;
    for (i, ln) in text.split('\n').enumerate() {
        let trimmed = ln.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        // 登记册末尾“登记格式说明”以代码围栏承载示例行；示例不是登记行。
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
        let trans_header = ["译法", "译文", "translation"]
            .iter()
            .find_map(|w| cells.iter().position(|c| c.case_fold().eq(w.case_fold())));
        // 只过滤真表头：`键`（现行两表）或旧式 `原文/term/key + 译法` 组合。
        // 不得单凭首列等于 term/原文/key 过滤——`term`（词项）是合法登记键。
        let header_first = first.case_fold().eq("键".case_fold())
            || ["原文", "term", "key"]
                .iter()
                .any(|w| w.case_fold().eq(first.case_fold()));
        let legacy_header = header_first && trans_header.is_some();
        if cells.len() < 2
            || first.is_empty()
            || first.case_fold().eq("键".case_fold())
            || legacy_header
            || first.chars().all(|c| ":-— ".contains(c))
        {
            if header_first && let Some(idx) = trans_header {
                trans_col = Some(idx);
            }
            continue;
        }
        let idx = trans_col.unwrap_or(2);
        let trans = cells
            .get(idx)
            .cloned()
            .or_else(|| cells.get(2).cloned())
            .unwrap_or_default();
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

fn load_tables(root: &Path) -> Result<Vec<TableEntry>, String> {
    let mut out = Vec::new();
    for (kind, tbx_rel, md_rel, label) in [
        (Kind::Terms, "baseline/termbase/terms.tbx", "zh/shu-yu-biao.md", "术语"),
        (
            Kind::Persons,
            "baseline/termbase/persons.tbx",
            "zh/ren-ming-biao.md",
            "人名",
        ),
    ] {
        let tbx_path = root.join(tbx_rel);
        if tbx_path.exists() {
            let parsed = crate::termbase::tbx::parse(&tbx_path).map_err(|e| format!("解析 {tbx_rel} 失败：{e}"))?;
            if parsed.kind != kind {
                return Err(format!("{tbx_rel} profile 不符（期望 {}）", kind.file_name()));
            }
            for (idx, rec) in parsed.records.iter().enumerate() {
                out.push(TableEntry {
                    table: label,
                    line: idx + 1,
                    term: rec.key.clone(),
                    trans: rec.target.clone(),
                    forms: main_forms(&rec.target),
                });
            }
            continue;
        }
        // 兼容仅有 MD 视图的旧夹具/外部树；仓库默认源为 TBX。
        let Ok(text) = std::fs::read_to_string(root.join(md_rel)) else {
            continue;
        };
        out.extend(parse_table(&text, label));
    }
    Ok(out)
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
    let tables = match load_tables(root) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("termbase.relations", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_DATA_ERROR", e)]);
        }
    };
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
            if META_TRANS.contains(&f.as_str()) {
                continue;
            }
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
        rep.push(format!("  “{f}”← {keys}"));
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
    // ③ 一词多义（2026-12-31 判据修正，审计 C-2 复核）
    //
    // 判据（两轴，满足其一即计入，保留人审候选召回）：
    //   ① 键名不含并列标记：`/`、`／`、`&`、`;`、`；`（排除 `active/passive` 式并列概念），
    //      且同一条记录译法串拆出 ≥2 个译名（如 `Account = 解释；说明；原理`）；
    //   ② 同一键在**同表**中有 ≥2 条记录且译法不全同（真「分行多义」，如 `true-poly`）。
    //
    // 与 2026-12-30 首版差异：首版只保留②，现行登记册几乎不存在同键多条（TBX 键唯一性由
    // `termbase check` 硬校验），导致发现器在真实全库恒为 0、失去召回；现恢复①并保留②作兜底。
    // 键名并列型（113/147）仍排除，避免把并列概念误报为多义。
    let poly: Vec<&TableEntry> = {
        // 键名并列标记（含括号并列；括号内 `/` 已被 `/` 命中，无需重复分支）
        let key_parallel = |term: &str| {
            let t = term.trim();
            ["/", "／", "&", ";", "；"].iter().any(|m| t.contains(*m))
        };
        // 同键同表的分组（键归一）
        let mut by_key: std::collections::BTreeMap<(String, &'static str), Vec<&TableEntry>> =
            std::collections::BTreeMap::new();
        for e in &tables {
            by_key.entry((norm_key(&e.term), e.table)).or_default().push(e);
        }
        let mut out: Vec<&TableEntry> = Vec::new();
        for e in &tables {
            if key_parallel(&e.term) {
                continue;
            }
            let group = by_key.get(&(norm_key(&e.term), e.table));
            let multi_row = group.is_some_and(|v| v.len() >= 2 && v.iter().any(|o| o.trans.trim() != e.trans.trim()));
            let multi_form = e.forms.len() >= 2;
            if multi_row || multi_form {
                out.push(e);
            }
        }
        out
    };
    rep.push(String::new());
    rep.push(format!(
        "## ③ 一词多义（同键多译法或同键多行；键名并列型不计）：{} 行",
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
        // 089 SEP-044：原子写（自动建父目录、同目录唯一临时名）；失败显式报 E_WRITE／exit 3，
        // 不得静默返回成功让调用方误以为已产出 --out 文件。
        if let Err(err) = crate::atomic_file::write_atomic_str(&path, &body) {
            return Envelope::new("termbase.relations", crate::EXIT_DATA_ERROR).with_errors(vec![
                crate::Diagnostic::error("E_WRITE", format!("写出 {} 失败：{err}", path.display())),
            ]);
        }
        out_path = json!(p);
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
        assert_eq!(rows[0].trans, "AI 艺术");
        assert_eq!(rows[0].forms, vec!["AI 艺术"]);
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
        assert_eq!(rows[0].trans, "词项");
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
        assert_eq!(rows[0].trans, "阿伯拉尔");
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
        // 主形取自“译法”列而非“别名”列；译法列并用 ／ 分隔时保留全部主形。
        let text = "\
| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现（slug 或书目） | 依据 | 裁定日期 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| Abelard, Peter | 旧译名 | 阿伯拉尔／彼得·阿伯拉尔 | 法兰西 | 1079–1142 | abelard | 学界通行 | 2026-11-01 |
";
        let rows = parse_table(text, "人名");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].trans, "阿伯拉尔／彼得·阿伯拉尔");
        assert_eq!(rows[0].forms, vec!["阿伯拉尔", "彼得·阿伯拉尔"]);
    }

    #[test]
    fn trans_column_comes_from_translation_header_not_original_or_alias() {
        let terms = "\
| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| Ajari | 阿闍梨 | 阿阇梨 | kokugaku-school | 学界通行 | 2026-11-28 |
";
        let trows = parse_table(terms, "术语");
        assert_eq!(trows.len(), 1);
        assert_eq!(trows[0].trans, "阿阇梨");
        assert_eq!(trows[0].forms, vec!["阿阇梨"]);

        let persons = "\
| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现（slug 或书目） | 依据 | 裁定日期 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| Abe Masao | 阿部正夫 | 阿部正雄 | 日本 | 1915–2006 | 语料回收 | 学界通行 | 2026-11-24 |
";
        let prows = parse_table(persons, "人名");
        assert_eq!(prows.len(), 1);
        assert_eq!(prows[0].trans, "阿部正雄");
        assert_eq!(prows[0].forms, vec!["阿部正雄"]);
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

    // ---- 080 补遗：relations 审计端到端 ----

    fn relations_root(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-rel-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("zh/a")).unwrap();
        std::fs::create_dir_all(root.join("zh/b")).unwrap();
        std::fs::write(root.join("zh/a/alpha.md"), "# Alpha\n\n正文\n").unwrap();
        std::fs::write(root.join("zh/b/beta.md"), "# Beta\n\n正文\n").unwrap();
        std::fs::write(
            root.join("zh/shu-yu-biao.md"),
            "\
| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| key-one | 一 | 同形 | a/alpha | ADR | 2026-12-01 |
| key-two | 二 | 同形 | a/alpha | ADR | 2026-12-01 |
| alias/row | 别名行 | 甲 | a/alpha | ADR | 2026-12-01 |
| poly-row | 多义 | 甲；乙 | a/alpha | ADR | 2026-12-01 |
| true-poly | 真多义 | 丁 | a/alpha | ADR | 2026-12-01 |
| true-poly | 真多义 | 戊 | a/alpha | ADR | 2026-12-01 |
| also-row | 亦作 | 丙（亦作“亦名”） | a/alpha | ADR | 2026-12-01 |
",
        )
        .unwrap();
        std::fs::write(
            root.join("zh/ren-ming-biao.md"),
            "\
| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现 | 依据 | 裁定日期 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| Person One | — | 人一 | 国 | 1900–1980 | a/alpha | ADR | 2026-12-01 |
",
        )
        .unwrap();
        let cache_dir = root.join(CACHE);
        std::fs::create_dir_all(&cache_dir).unwrap();
        std::fs::write(
            cache_dir.join("a.alpha.json"),
            serde_json::json!({
                "counts": {"quuxology": 5, "single": 1, "registered term": 4, "badtype": 3},
                "types": {"quuxology": "phrase", "single": "phrase", "registered term": "phrase", "badtype": "greek"},
                "forms": {"quuxology": "Quuxology"}
            })
            .to_string(),
        )
        .unwrap();
        root
    }

    #[test]
    fn run_reports_sections_and_writes_tsv_or_markdown() {
        let root = relations_root("run");
        let docs = vec!["zh/a/alpha.md".to_string()];
        let env = run(&root, &docs, None, false, false);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["docs"], 1);
        // 登记行数：术语表 6 行（key-one／key-two／alias/row／poly-row／also-row）
        // ＋2026-12-30 为验证「同键多行」新增 true-poly 两行 = 8 行。
        assert_eq!(env.data["rows"], 8);
        // 同形两行 → 1 组重名；poly-row 的“甲；乙”与 alias/row 的“甲”再撞 1 组 → 2 组；
        // 归并 1 行＋亦作 1 行 → 别名 2；
        // 多义：2026-12-31 判据恢复①同键多译法（`poly-row` 的「甲；乙」）与②同键多行
        // （`true-poly` 的丁／戊各一行）→ 3 行。
        assert_eq!(env.data["collisions"], 2);
        assert_eq!(env.data["aliases"], 2);
        assert_eq!(env.data["polysemy"], 3);
        // 匿名：quuxology 计入；single 频次<2、registered term 无登记但有空格键？登记键为别名甲 等
        // 注意登记键集合含 Person One 与别名甲／别名乙，不阻断 quuxology
        assert_eq!(env.data["cache_hits"], 1);
        let report = env.data["report"].as_str().unwrap();
        assert!(report.contains("## ① 重名"), "{report}");
        assert!(report.contains("## ② 别名"), "{report}");
        assert!(report.contains("## ③ 一词多义"), "{report}");
        assert!(report.contains("## ④ 匿名"), "{report}");
        assert!(report.contains("quuxology") || report.contains("Quuxology"), "{report}");
        assert!(env.data["anonymous"].as_u64().unwrap() >= 1);
        assert!(env.data["tsv_rows"].as_u64().unwrap() >= 4);
        // TSV 写出
        std::fs::create_dir_all(root.join("out")).unwrap();
        let env = run(&root, &docs, Some("out/relations.tsv"), false, true);
        assert_eq!(env.data["out"], "out/relations.tsv");
        let tsv = std::fs::read_to_string(root.join("out/relations.tsv")).unwrap();
        assert!(
            tsv.starts_with("section\tkey\ttable\tline\ttarget\tforms\tdetail\n"),
            "{tsv}"
        );
        assert!(tsv.contains("collision\t同形\t\t\t2\t\t"), "{tsv}");
        assert!(tsv.contains("alias\talias/row\t术语\t"), "{tsv}");
        // 2026-12-31 判据修正：同键多译法（poly-row）与同键多行（true-poly）均计入。
        assert!(tsv.contains("polysemy\ttrue-poly\t术语\t"), "{tsv}");
        assert!(tsv.contains("polysemy\tpoly-row\t术语\t"), "{tsv}");
        assert!(
            tsv.contains("anonymous\tquuxology\t\t\tzh/a/alpha.md\t5\tphrase"),
            "{tsv}"
        );
        // Markdown 写出（相对 out 路径；绝对路径分支另测）
        let env = run(&root, &docs, Some("out/relations.md"), false, false);
        assert_eq!(env.data["out"], "out/relations.md");
        let md = std::fs::read_to_string(root.join("out/relations.md")).unwrap();
        assert!(md.contains("=== 术语关系审计"), "{md}");
        let abs = root.join("out/abs.md");
        let env = run(&root, &docs, Some(&abs.to_string_lossy()), false, false);
        assert_eq!(env.data["out"], abs.to_string_lossy().to_string());
        assert!(abs.is_file());
        // 089 SEP-044：父目录自动创建（原子写）且 --out 不可写时 exit 3／E_WRITE，不得假成功。
        let env = run(&root, &docs, Some("deep/nested/relations.tsv"), false, true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert!(root.join("deep/nested/relations.tsv").is_file());
        let blocked = root.join("blocked");
        std::fs::create_dir_all(&blocked).unwrap();
        let env = run(&root, &docs, Some("blocked"), false, true);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR);
        assert_eq!(env.errors[0].code, "E_WRITE");
        assert!(env.data.is_null(), "写失败不得混入成功数据");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn run_all_and_nonstub_target_selection() {
        let root = relations_root("all");
        let env = run(&root, &[], None, true, false);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["docs"], 2, "all_docs 应列出 zh/a、zh/b 两件");
        assert_eq!(env.data["all"], true);
        // 非 all 且无 docs：走 nonstub_docs（短桩不入选，空跑不报错）
        let env = run(&root, &[], None, false, false);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["all"], false);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn helpers_cover_truncation_and_slug() {
        assert_eq!(doc_letter_slug("zh/a/alpha.md"), ("a".to_string(), "alpha".to_string()));
        assert_eq!(doc_letter_slug("bad"), (String::new(), "bad".to_string()));
        let cell = tsv_cell("a\tb\nc\rd");
        assert_eq!(cell, "a b c d");
        let long = "x".repeat(2010);
        let t = tsv_cell(&long);
        assert!(t.ends_with("…(+10)"), "{}", &t[t.len() - 20..]);
        assert!(main_forms("甲（释义）；乙").len() == 1);
        assert!(main_forms("").is_empty());
    }

    #[test]
    fn collision_report_uses_curly_quotes() {
        let root = relations_root("quotes");
        let docs = vec!["zh/a/alpha.md".to_string()];
        let env = run(&root, &docs, None, false, false);
        let report = env.data["report"].as_str().unwrap();
        assert!(report.contains("  “同形”← "), "{report}");
        // U+300C／U+300D 为直角引号，报告不得输出。
        assert!(!report.contains('\u{300c}') && !report.contains('\u{300d}'), "{report}");
        std::fs::remove_dir_all(&root).ok();
    }
}
