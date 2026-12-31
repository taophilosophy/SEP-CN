//! 锚点重建与域聚类（073-A1.5／A1.6）。
//!
//! A1.5：对 `firstOccurrence` 无法解析为有效 slug 的术语，按 `en/` 全文反查：
//! 词边界（token 级）＋变音符折叠＋多词弹性空白；主锚点取命中次数最高者，
//! 同频按字母路径序；零命中不猜，入 `anchor-none.tsv`。
//! A1.6：以主锚点词条在 `zh/mu-lu-s.md` 的二级分区赋初域；未锚定者标“未定”。

use crate::termbase::fold::fold_nfd;
use crate::termbase::tbx;
use crate::{EXIT_DATA_ERROR, EXIT_OK, Envelope};
use regex::Regex;
use serde_json::json;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static WORD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"[A-Z\u{00c0}-\u{024f}\u{1e00}-\u{1eff}\u{02be}\u{02bf}a-z\u{00df}-\u{024f}\u{1e00}-\u{1eff}\u{02be}\u{02bf}][A-Z\u{00c0}-\u{024f}\u{1e00}-\u{1eff}\u{02be}\u{02bf}a-z\u{00df}-\u{024f}\u{1e00}-\u{1eff}\u{02be}\u{02bf}\u{2018}\u{2019}'\-]+",
    )
    .unwrap()
});
static SLUG_FIRST_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^首现[（(]([a-z0-9][a-z0-9.-]*)[）)]$").unwrap());
static FIRST_TRANS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([a-z0-9][a-z0-9.-]*)\s*首译$").unwrap());
static FIRST_TRANS_PAREN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^首译[（(]([a-z0-9][a-z0-9.-]*)[）)]$").unwrap());

#[derive(Clone, Debug)]
enum AnchorClass {
    Valid(String),
    Parsed(String),
    Rebuild,
}

fn classify_first(first: &str, slugs: &HashSet<String>) -> AnchorClass {
    let f = first.trim();
    if f.is_empty() || f == "—" {
        return AnchorClass::Rebuild;
    }
    if slugs.contains(f) {
        return AnchorClass::Valid(f.to_string());
    }
    if let Some(c) = SLUG_FIRST_RE.captures(f)
        && slugs.contains(&c[1])
    {
        return AnchorClass::Parsed(c[1].to_string());
    }
    if let Some(c) = FIRST_TRANS_RE.captures(f)
        && slugs.contains(&c[1])
    {
        return AnchorClass::Parsed(c[1].to_string());
    }
    if let Some(c) = FIRST_TRANS_PAREN_RE.captures(f)
        && slugs.contains(&c[1])
    {
        return AnchorClass::Parsed(c[1].to_string());
    }
    // `首现（slug）` 可能带后缀说明；宽松剥壳后再核 slug。
    if let Some(rest) = f.strip_prefix("首现") {
        let rest = rest.trim_start_matches(['（', '(']).trim_end_matches(['）', ')']);
        let token = rest.split(['；', ';', '，', ',', ' ']).next().unwrap_or("").trim();
        let token = token.trim_end_matches("首译");
        if slugs.contains(token) {
            return AnchorClass::Parsed(token.to_string());
        }
    }
    AnchorClass::Rebuild
}

fn en_docs(root: &Path) -> Vec<(String, PathBuf)> {
    let en = root.join("en");
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(&en) else {
        return out;
    };
    let mut dirs: Vec<PathBuf> = rd
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        let mut files: Vec<PathBuf> = rd
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "md"))
            .collect();
        files.sort();
        for p in files {
            let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
            if name == "SUMMARY-en.md" {
                continue;
            }
            let rel = p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            out.push((rel, p));
        }
    }
    out
}

fn main_slug_from_rel(rel: &str) -> String {
    // en/<letter>/<slug>[.<base>].md -> slug
    let name = rel.rsplit('/').next().unwrap_or(rel);
    let stem = name.trim_end_matches(".md");
    stem.split('.').next().unwrap_or(stem).to_string()
}

fn file_stem_from_rel(rel: &str) -> String {
    // en/<letter>/<slug>[.<base>].md -> slug[.base]（保留文件级身份）
    let name = rel.rsplit('/').next().unwrap_or(rel);
    name.trim_end_matches(".md").to_string()
}

fn term_tokens(key: &str) -> Vec<String> {
    WORD_RE
        .find_iter(key)
        .map(|m| fold_nfd(m.as_str()))
        .filter(|t| !t.is_empty())
        .collect()
}

fn text_tokens(text: &str) -> Vec<String> {
    WORD_RE
        .find_iter(text)
        .map(|m| fold_nfd(m.as_str()))
        .filter(|t| !t.is_empty())
        .collect()
}

#[derive(Default, Clone)]
struct Hits {
    per_file: BTreeMap<String, usize>,
}

type PerDocCounts = (String, Vec<(usize, usize)>);

fn reverse_lookup(targets: &[Vec<String>], docs: &[(String, PathBuf)]) -> Result<Vec<Hits>, String> {
    use rayon::prelude::*;
    let mut by_seq: HashMap<Vec<String>, Vec<usize>> = HashMap::new();
    let mut lengths_by_first: HashMap<String, Vec<usize>> = HashMap::new();
    for (ti, toks) in targets.iter().enumerate() {
        if toks.is_empty() {
            continue;
        }
        by_seq.entry(toks.clone()).or_default().push(ti);
        lengths_by_first.entry(toks[0].clone()).or_default().push(toks.len());
    }
    for lens in lengths_by_first.values_mut() {
        lens.sort_unstable();
        lens.dedup();
    }
    let per_doc: Result<Vec<PerDocCounts>, String> = docs
        .par_iter()
        .map(|(rel, path)| -> Result<PerDocCounts, String> {
            let text = std::fs::read_to_string(path).map_err(|e| format!("读 en 文档失败 {rel}：{e}"))?;
            let toks = text_tokens(&text);
            let stem = file_stem_from_rel(rel);
            let mut local: HashMap<usize, usize> = HashMap::new();
            for i in 0..toks.len() {
                let Some(lens) = lengths_by_first.get(&toks[i]) else {
                    continue;
                };
                for &len in lens {
                    if i + len > toks.len() {
                        break;
                    }
                    if let Some(tis) = by_seq.get(&toks[i..i + len]) {
                        for &ti in tis {
                            *local.entry(ti).or_default() += 1;
                        }
                    }
                }
            }
            Ok((stem, local.into_iter().collect()))
        })
        .collect();
    let per_doc = per_doc?;
    let mut out = vec![Hits::default(); targets.len()];
    for (stem, local) in per_doc {
        if stem.is_empty() {
            continue;
        }
        for (ti, n) in local {
            out[ti].per_file.insert(stem.clone(), n);
        }
    }
    Ok(out)
}

pub struct AnchorArgs<'a> {
    pub out_map: &'a str,
    pub out_none: &'a str,
    pub json_out: Option<&'a str>,
}

pub fn anchors(root: &Path, args: &AnchorArgs) -> Envelope {
    let tbx_path = root.join("baseline/termbase/terms.tbx");
    let parsed = match tbx::parse(&tbx_path) {
        Ok(p) => p,
        Err(e) => {
            return Envelope::new("termbase.anchors", EXIT_DATA_ERROR)
                .with_errors(vec![crate::Diagnostic::error("anchors", e)]);
        }
    };
    let docs = en_docs(root);
    let slug_set: HashSet<String> = docs.iter().map(|(r, _)| main_slug_from_rel(r)).collect();
    let mut rows: Vec<(usize, String, String, String, AnchorClass)> = Vec::new();
    let mut targets: Vec<Vec<String>> = Vec::new();
    let mut target_index: Vec<usize> = Vec::new();
    for (i, rec) in parsed.records.iter().enumerate() {
        let class = classify_first(&rec.first, &slug_set);
        if matches!(class, AnchorClass::Rebuild) {
            let parts: Vec<&str> = rec.key.split(['/', '／']).collect();
            for part in parts {
                let toks = term_tokens(part.trim());
                if !toks.is_empty() {
                    target_index.push(i);
                    targets.push(toks);
                }
            }
        }
        rows.push((i, rec.key.clone(), rec.target.clone(), rec.first.clone(), class));
    }
    let hits = match reverse_lookup(&targets, &docs) {
        Ok(h) => h,
        Err(e) => {
            return Envelope::new("termbase.anchors", EXIT_DATA_ERROR)
                .with_errors(vec![crate::Diagnostic::error("anchors", e)]);
        }
    };
    let mut map_lines =
        vec!["key\ttarget\tcurrent_first\tclass\tfiles\toccurrences\tmain_anchor\tsecondary\tzero_hit".to_string()];
    let mut none_lines = vec!["key\ttarget\tcurrent_first\treason".to_string()];
    let mut n_valid = 0usize;
    let mut n_parsed = 0usize;
    let mut n_rebuilt = 0usize;
    let mut n_zero = 0usize;
    let mut merged: BTreeMap<usize, BTreeMap<String, usize>> = BTreeMap::new();
    for (ti, &record_idx) in target_index.iter().enumerate() {
        for (f, n) in &hits[ti].per_file {
            *merged.entry(record_idx).or_default().entry(f.clone()).or_default() += *n;
        }
    }
    let mut hit_by_key: BTreeMap<usize, (String, Vec<(String, usize)>)> = BTreeMap::new();
    for (record_idx, key, target, first, class) in &rows {
        if !matches!(class, AnchorClass::Rebuild) {
            continue;
        }
        let mut per_file: Vec<(String, usize)> = merged
            .get(record_idx)
            .map(|m| m.iter().map(|(d, n)| (d.clone(), *n)).collect())
            .unwrap_or_default();
        per_file.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        if per_file.is_empty() {
            n_zero += 1;
            none_lines.push(format!(
                "{}\t{}\t{}\t零命中（en/ 全文无 token 级匹配）",
                tsv(key),
                tsv(target),
                tsv(first)
            ));
        } else {
            n_rebuilt += 1;
            let top_main = main_slug_from_rel(&per_file[0].0);
            // 主文优先：主文文件有命中则主锚点取主文，补充件列副锚。
            let main_file = per_file.iter().find(|(f, _)| f == &top_main).map(|(f, _)| f.clone());
            let main = main_file.as_deref().map(main_slug_from_rel).unwrap_or(top_main);
            let files = per_file.len();
            let occurrences: usize = per_file.iter().map(|x| x.1).sum();
            let secondary = per_file
                .iter()
                .filter(|(f, _)| Some(f) != main_file.as_ref())
                .take(8)
                .map(|(d, n)| format!("{d}:{n}"))
                .collect::<Vec<_>>()
                .join("；");
            map_lines.push(format!(
                "{}\t{}\t{}\trebuild\t{}\t{}\t{}\t{}\t0",
                tsv(key),
                tsv(target),
                tsv(first),
                files,
                occurrences,
                tsv(&main),
                tsv(&secondary)
            ));
            hit_by_key.insert(*record_idx, (main, per_file));
        }
    }
    for (_, key, target, first, class) in &rows {
        match class {
            AnchorClass::Valid(_) => n_valid += 1,
            AnchorClass::Parsed(_) => n_parsed += 1,
            AnchorClass::Rebuild => {}
        }
        if let AnchorClass::Valid(s) | AnchorClass::Parsed(s) = class {
            map_lines.push(format!(
                "{}\t{}\t{}\t{}\t1\t1\t{}\t\t0",
                tsv(key),
                tsv(target),
                tsv(first),
                if matches!(class, AnchorClass::Valid(_)) {
                    "valid"
                } else {
                    "parsed"
                },
                tsv(s)
            ));
        }
    }
    let mut json_rows = Vec::new();
    for (record_idx, key, target, first, class) in &rows {
        let (klass, anchor) = match class {
            AnchorClass::Valid(s) => ("valid", s.clone()),
            AnchorClass::Parsed(s) => ("parsed", s.clone()),
            AnchorClass::Rebuild => (
                "rebuild",
                hit_by_key.get(record_idx).map(|(m, _)| m.clone()).unwrap_or_default(),
            ),
        };
        json_rows.push(json!({
            "key": key,
            "target": target,
            "current_first": first,
            "class": klass,
            "anchor": anchor,
        }));
    }
    let map_text = format!("{}\n", map_lines.join("\n"));
    let none_text = format!("{}\n", none_lines.join("\n"));
    let map_path = if Path::new(args.out_map).is_absolute() {
        PathBuf::from(args.out_map)
    } else {
        root.join(args.out_map)
    };
    let none_path = if Path::new(args.out_none).is_absolute() {
        PathBuf::from(args.out_none)
    } else {
        root.join(args.out_none)
    };
    if let Some(parent) = map_path.parent()
        && let Err(e) = std::fs::create_dir_all(parent)
    {
        return Envelope::new("termbase.anchors", EXIT_DATA_ERROR)
            .with_errors(vec![crate::Diagnostic::error("anchors", format!("建目录失败：{e}"))]);
    }
    if let Some(parent) = none_path.parent()
        && let Err(e) = std::fs::create_dir_all(parent)
    {
        return Envelope::new("termbase.anchors", EXIT_DATA_ERROR)
            .with_errors(vec![crate::Diagnostic::error("anchors", format!("建目录失败：{e}"))]);
    }
    if let Err(e) = crate::atomic_file::write_atomic_str(&map_path, &map_text) {
        return Envelope::new("termbase.anchors", EXIT_DATA_ERROR).with_errors(vec![crate::Diagnostic::error(
            "anchors",
            format!("写 {} 失败：{e}", map_path.display()),
        )]);
    }
    if let Err(e) = crate::atomic_file::write_atomic_str(&none_path, &none_text) {
        return Envelope::new("termbase.anchors", EXIT_DATA_ERROR).with_errors(vec![crate::Diagnostic::error(
            "anchors",
            format!("写 {} 失败：{e}", none_path.display()),
        )]);
    }
    if let Some(jo) = args.json_out {
        let p = if Path::new(jo).is_absolute() {
            PathBuf::from(jo)
        } else {
            root.join(jo)
        };
        let body = match serde_json::to_string_pretty(&json!({
            "total": parsed.records.len(),
            "valid": n_valid,
            "parsed": n_parsed,
            "rebuild_hit": n_rebuilt,
            "zero_hit": n_zero,
            "rows": json_rows,
        })) {
            Ok(b) => b,
            Err(e) => {
                return Envelope::new("termbase.anchors", EXIT_DATA_ERROR).with_errors(vec![crate::Diagnostic::error(
                    "anchors",
                    format!("序列化 JSON 失败：{e}"),
                )]);
            }
        };
        if let Err(e) = crate::atomic_file::write_atomic_str(&p, &body) {
            return Envelope::new("termbase.anchors", EXIT_DATA_ERROR).with_errors(vec![crate::Diagnostic::error(
                "anchors",
                format!("写 {} 失败：{e}", p.display()),
            )]);
        }
    }
    Envelope::new("termbase.anchors", EXIT_OK).with_data(json!({
        "total": parsed.records.len(),
        "valid": n_valid,
        "parsed": n_parsed,
        "rebuild_hit": n_rebuilt,
        "zero_hit": n_zero,
        "docs": docs.len(),
        "map": args.out_map,
        "none": args.out_none,
    }))
}

fn tsv(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

#[derive(Default)]
struct DomainIndex {
    by_slug: HashMap<String, (String, String, String)>, // slug -> level1, level2, title
}

fn parse_mulu(root: &Path) -> DomainIndex {
    let mut idx = DomainIndex::default();
    let Ok(text) = std::fs::read_to_string(root.join("zh/mu-lu-s.md")) else {
        return idx;
    };
    let mut h1 = String::new();
    let mut h2 = String::new();
    let link_re = Regex::new(r"\[([^\]]+)\]\(([a-z0-9]+)/([a-z0-9_.-]+)\.md\)").unwrap();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("# ") {
            h1 = rest.trim().to_string();
            h2.clear();
            continue;
        }
        if let Some(rest) = line.strip_prefix("## ") {
            h2 = rest.trim().to_string();
            continue;
        }
        for cap in link_re.captures_iter(line) {
            let title = cap[1].trim().to_string();
            let slug = cap[3].to_string();
            if h1.is_empty() || h2.is_empty() {
                continue;
            }
            idx.by_slug
                .entry(slug)
                .or_insert_with(|| (h1.clone(), h2.clone(), title));
        }
    }
    idx
}

pub fn domains(root: &Path, anchor_map: &str, out: &str) -> Envelope {
    let idx = parse_mulu(root);
    let map_path = if Path::new(anchor_map).is_absolute() {
        PathBuf::from(anchor_map)
    } else {
        root.join(anchor_map)
    };
    let Ok(text) = std::fs::read_to_string(&map_path) else {
        return Envelope::new("termbase.domains", EXIT_DATA_ERROR).with_errors(vec![crate::Diagnostic::error(
            "domains",
            format!("锚点表缺失: {}", map_path.display()),
        )]);
    };
    let mut lines = vec!["key\ttarget\tmain_anchor\tanchor_title\tlevel1\tlevel2\tsubject_field\tnote".to_string()];
    let mut n_domain = 0usize;
    let mut n_und = 0usize;
    for (i, line) in text.lines().enumerate() {
        if i == 0 || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 7 {
            continue;
        }
        let key = cols[0];
        let target = cols[1];
        let main = cols[6];
        let (level1, level2, title, subject, note) = if let Some((l1, l2, t)) = idx.by_slug.get(main) {
            n_domain += 1;
            (
                l1.clone(),
                l2.clone(),
                t.clone(),
                format!("{l1}.{l2}"),
                "候选，不是结论".to_string(),
            )
        } else {
            n_und += 1;
            (
                String::new(),
                String::new(),
                String::new(),
                "未定".to_string(),
                "锚点不在 mu-lu-s 分区或未锚定".to_string(),
            )
        };
        lines.push(format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            tsv(key),
            tsv(target),
            tsv(main),
            tsv(&title),
            tsv(&level1),
            tsv(&level2),
            tsv(&subject),
            tsv(&note)
        ));
    }
    // 零命中件不在 anchor-map；补为“未定”，保证域草稿覆盖全部 TBX 条目。
    let none_path = map_path.with_file_name("anchor-none.tsv");
    if let Ok(text) = std::fs::read_to_string(&none_path) {
        for (i, line) in text.lines().enumerate() {
            if i == 0 || line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 3 {
                continue;
            }
            n_und += 1;
            lines.push(format!(
                "{}\t{}\t\t\t\t\t未定\t零命中（anchor-none.tsv）",
                tsv(cols[0]),
                tsv(cols[1])
            ));
        }
    }
    let path = if Path::new(out).is_absolute() {
        PathBuf::from(out)
    } else {
        root.join(out)
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Err(e) = std::fs::write(&path, format!("{}\n", lines.join("\n"))) {
        return Envelope::new("termbase.domains", EXIT_DATA_ERROR)
            .with_errors(vec![crate::Diagnostic::error("domains", e.to_string())]);
    }
    Envelope::new("termbase.domains", EXIT_OK).with_data(json!({
        "rows": lines.len() - 1,
        "domained": n_domain,
        "undetermined": n_und,
        "out": out,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_first_forms() {
        let slugs: HashSet<String> = ["abelard", "logic-linear", "goedel"]
            .into_iter()
            .map(str::to_string)
            .collect();
        assert!(matches!(classify_first("abelard", &slugs), AnchorClass::Valid(_)));
        assert!(matches!(
            classify_first("首现（abelard）", &slugs),
            AnchorClass::Parsed(_)
        ));
        assert!(matches!(classify_first("goedel 首译", &slugs), AnchorClass::Parsed(_)));
        assert!(matches!(
            classify_first("语料回收 2026-01", &slugs),
            AnchorClass::Rebuild
        ));
    }

    #[test]
    fn term_tokens_fold_diacritics() {
        let t = term_tokens("Ṣadrā / Sadra");
        assert!(t.contains(&"sadra".to_string()));
    }

    #[test]
    fn main_slug_strips_base() {
        assert_eq!(main_slug_from_rel("en/a/abduction.peirce.md"), "abduction");
        assert_eq!(main_slug_from_rel("en/a/abduction.md"), "abduction");
    }

    fn unique(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-analysis-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
        std::fs::write(p, content).expect("write");
    }

    #[test]
    fn file_stem_and_tokens_helpers() {
        assert_eq!(file_stem_from_rel("en/a/abduction.peirce.md"), "abduction.peirce");
        assert_eq!(file_stem_from_rel("en/a/abduction.md"), "abduction");
        let t = text_tokens("The Ṣadrā and Rāzī discuss being.");
        assert!(t.contains(&"sadra".to_string()));
        assert!(t.contains(&"razi".to_string()));
        assert_eq!(tsv("a\tb\nc\rd"), "a b c d");
    }

    #[test]
    fn reverse_lookup_counts_per_file_including_supplement_identity() {
        let root = unique("lookup");
        write(&root, "en/a/alpha.md", "supervenience and supervenience again");
        write(&root, "en/a/alpha.supplement.md", "supervenience once");
        write(&root, "en/b/beta.md", "nothing relevant");
        let docs = en_docs(&root);
        assert_eq!(docs.len(), 3);
        let targets = vec![vec!["supervenience".to_string()]];
        let hits = reverse_lookup(&targets, &docs).expect("lookup");
        assert_eq!(hits[0].per_file.get("alpha"), Some(&2));
        assert_eq!(hits[0].per_file.get("alpha.supplement"), Some(&1));
        assert!(!hits[0].per_file.contains_key("beta"));
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn parse_mulu_indexes_by_slug_first_heading_wins() {
        let root = unique("mulu");
        write(
            &root,
            "zh/mu-lu-s.md",
            "# 一级\n## 二级\n* [Alpha](a/alpha.md)\n* [Alpha 二次](a/alpha.md)\n## 另一节\n* [Beta](b/beta.md)\n",
        );
        let idx = parse_mulu(&root);
        assert_eq!(idx.by_slug.get("alpha").map(|t| t.0.as_str()), Some("一级"));
        assert_eq!(idx.by_slug.get("alpha").map(|t| t.1.as_str()), Some("二级"));
        assert_eq!(idx.by_slug.get("beta").map(|t| t.1.as_str()), Some("另一节"));
        assert_eq!(idx.by_slug.get("alpha").map(|t| t.2.as_str()), Some("Alpha"));
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    fn terms_fixture(root: &Path) {
        use crate::termbase::tbx::{self, Kind, Record};
        let mut recs = Vec::new();
        let mut r = Record::base(Kind::Terms, "alpha", "alpha", "甲");
        r.first = "alpha".to_string();
        r.date = "2026-12-01".to_string();
        recs.push(r);
        let mut r = Record::base(Kind::Terms, "beta", "beta", "乙");
        r.first = "首现（beta）".to_string();
        r.date = "2026-12-01".to_string();
        recs.push(r);
        let mut r = Record::base(Kind::Terms, "supervenience", "supervenience", "随附性");
        r.first = "—".to_string();
        r.date = "2026-12-01".to_string();
        recs.push(r);
        let mut r = Record::base(Kind::Terms, "nowhere-term", "nowhere-term", "无");
        r.first = "—".to_string();
        r.date = "2026-12-01".to_string();
        recs.push(r);
        let c = tbx::counts(&recs);
        write(
            root,
            "baseline/termbase/terms.tbx",
            &tbx::serialize(Kind::Terms, &recs, &c),
        );
    }

    #[test]
    fn anchors_classifies_valid_parsed_rebuild_and_zero() {
        let root = unique("anchors");
        terms_fixture(&root);
        write(&root, "en/a/alpha.md", "Alpha entry");
        write(&root, "en/b/beta.md", "Beta entry");
        write(&root, "en/s/supervenience.md", "A supervenience discussion.");
        let args = AnchorArgs {
            out_map: "results/map.tsv",
            out_none: "results/none.tsv",
            json_out: Some("results/anchors.json"),
        };
        let env = anchors(&root, &args);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["total"], 4);
        assert_eq!(env.data["valid"], 1);
        assert_eq!(env.data["parsed"], 1);
        assert_eq!(env.data["rebuild_hit"], 1);
        assert_eq!(env.data["zero_hit"], 1);
        let map = std::fs::read_to_string(root.join("results/map.tsv")).expect("map");
        assert!(map.contains("supervenience\t随附性\t—\trebuild"));
        assert!(map.contains("alpha\t甲\talpha\tvalid"));
        let none = std::fs::read_to_string(root.join("results/none.tsv")).expect("none");
        assert!(none.contains("nowhere-term"));
        assert!(root.join("results/anchors.json").is_file());
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn domains_maps_anchor_and_falls_back_to_undetermined() {
        let root = unique("domains");
        write(&root, "zh/mu-lu-s.md", "# 一级\n## 二级\n* [Alpha](a/alpha.md)\n");
        write(
            &root,
            "results/map.tsv",
            "key\ttarget\tcurrent_first\tclass\tfiles\toccurrences\tmain_anchor\tsecondary\tzero_hit\n\
             supervenience\t随附性\t—\trebuild\t1\t1\talpha\t\t0\n",
        );
        write(
            &root,
            "results/anchor-none.tsv",
            "key\ttarget\tcurrent_first\treason\nnowhere-term\t无\t—\t零命中\n",
        );
        let env = domains(&root, "results/map.tsv", "results/domain.tsv");
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["domained"], 1);
        assert_eq!(env.data["undetermined"], 1);
        let out = std::fs::read_to_string(root.join("results/domain.tsv")).expect("domain");
        assert!(out.contains("一级\t二级\t一级.二级\t候选，不是结论"));
        assert!(out.contains("nowhere-term"));
        let env = domains(&root, "results/missing.tsv", "results/x.tsv");
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        std::fs::remove_dir_all(&root).expect("cleanup");
    }
}
