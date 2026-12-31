//! WP-01：两 MD → TBX 一次性抽取、对账与报告。

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};

use super::md;
use super::tbx::{self, Kind, Record};

#[derive(Debug, Clone, Serialize, Default)]
pub struct FileStats {
    pub path: String,
    pub rows: usize,
    pub pipe_lines: usize,
    pub header_lines: usize,
    pub separator_lines: usize,
    pub column_mismatch: usize,
    pub empty_key: usize,
    pub duplicate_key: usize,
    pub basis_missing: usize,
    pub owner_missing: usize,
    pub und_lang: usize,
    pub definitions: usize,
    pub folded_collisions: usize,
    pub by_lang: BTreeMap<String, usize>,
    pub by_section: BTreeMap<String, usize>,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize)]
struct SampleRow {
    key: String,
    source: String,
    target: String,
    first: String,
    basis: String,
    date: String,
}

fn path_of(root: &Path, value: Option<&str>, default: &str) -> PathBuf {
    match value {
        Some(v) => {
            let p = PathBuf::from(v);
            if p.is_absolute() { p } else { root.join(p) }
        }
        None => root.join(default),
    }
}

fn sha256_hex(text: &str) -> String {
    crate::hex_lower(Sha256::digest(text.as_bytes()))
}

/// 以 UTF-8 字符边界安全截取 `[start, end)` 区间（同 checks::render::safe_slice）。
fn safe_slice(s: &str, start: usize, end: usize) -> &str {
    let mut a = start.min(s.len());
    while a > 0 && !s.is_char_boundary(a) {
        a -= 1;
    }
    let mut b = end.min(s.len());
    while b < s.len() && !s.is_char_boundary(b) {
        b += 1;
    }
    &s[a..b]
}

const FOLD_FIXTURE_REL: &str = "sep-core/tests/fixtures/fold-cases.json";

/// 实际运行折叠 fixture 并返回真实对账结果（不硬编码 pass）。
fn fold_parity_report(root: &Path) -> serde_json::Value {
    let raw = match fs::read_to_string(root.join(FOLD_FIXTURE_REL)) {
        Ok(t) => t,
        Err(_) => include_str!("../../tests/fixtures/fold-cases.json").to_string(),
    };
    let Ok(data) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return json!({
            "cases": 0,
            "fixture": FOLD_FIXTURE_REL,
            "executed": false,
            "parity": "error",
            "failures": 0
        });
    };
    let Some(cases) = data.get("cases").and_then(|v| v.as_array()) else {
        return json!({
            "cases": 0,
            "fixture": FOLD_FIXTURE_REL,
            "executed": false,
            "parity": "missing",
            "failures": 0
        });
    };
    let mut failures = 0usize;
    for c in cases {
        let Some(input) = c.get("input").and_then(|v| v.as_str()) else {
            failures += 1;
            continue;
        };
        let (q, k, n) = super::fold::fold_variants(input);
        let want_q = c.get("norm_key_quote").and_then(|v| v.as_str());
        let want_k = c.get("norm_key").and_then(|v| v.as_str());
        let want_n = c.get("fold_nfd").and_then(|v| v.as_str());
        if Some(q.as_str()) != want_q || Some(k.as_str()) != want_k || Some(n.as_str()) != want_n {
            failures += 1;
        }
    }
    json!({
        "cases": cases.len(),
        "fixture": FOLD_FIXTURE_REL,
        "executed": true,
        "parity": if failures == 0 { "pass" } else { "fail" },
        "failures": failures,
    })
}

/// 写盘后读回：序列化输出与落盘字节一致，且解析后的记录可复序列化为同一字节。
fn roundtrip_matches(path: &Path, kind: Kind, expected: &str) -> bool {
    match tbx::parse(path) {
        Ok(p) => p.raw == expected && tbx::serialize(kind, &p.records, &p.header) == p.raw,
        Err(_) => false,
    }
}

fn build_terms(
    table: &md::Table,
    concepts: &BTreeMap<String, md::Row>,
    stats: &mut FileStats,
    errors: &mut Vec<String>,
    concept_only: &mut Vec<String>,
) -> Vec<Record> {
    let mut out = Vec::new();
    let mut keys = BTreeSet::new();
    for row in &table.rows {
        let key = row.cell("键");
        if key.is_empty() {
            stats.empty_key += 1;
            errors.push(format!("术语表第 {} 行空键", row.line_no));
            continue;
        }
        if !keys.insert(key.clone()) {
            stats.duplicate_key += 1;
            errors.push(format!("术语表重复键: {}（第 {} 行）", key, row.line_no));
            continue;
        }
        let source = row.cell("原文");
        let target = row.cell("译法");
        let first = row.cell("首现");
        let mut rec = Record::base(Kind::Terms, &key, &source, &target);
        rec.source_lang = tbx::source_lang(&source, &first);
        rec.source_ref = row.cell("依据");
        rec.date = row.cell("裁定日期");
        rec.section = row.section.clone();
        rec.order = row.order;
        rec.first = first;
        if rec.source_ref.is_empty() {
            stats.basis_missing += 1;
        }
        if rec.source_lang == "und" {
            stats.und_lang += 1;
        }
        if let Some(c) = concepts.get(&key) {
            rec.definition = c.cell("定义");
            rec.field = c.cell("学科域");
            rec.relation = c.cell("概念关系");
            if rec.definition.is_empty() && !c.cell("定义").is_empty() {
                rec.definition = c.cell("定义");
            }
            if !rec.definition.is_empty() {
                stats.definitions += 1;
            }
            if rec.source_ref.is_empty() {
                rec.source_ref = c.cell("依据");
            }
            if rec.date.is_empty() {
                rec.date = c.cell("裁定日期");
            }
        }
        out.push(rec);
    }
    for key in concepts.keys() {
        if !keys.contains(key) {
            concept_only.push(key.clone());
        }
    }
    out
}

fn build_persons(table: &md::Table, stats: &mut FileStats, errors: &mut Vec<String>) -> Vec<Record> {
    let mut out = Vec::new();
    let mut keys = BTreeSet::new();
    for row in &table.rows {
        let key = row.cell("原文");
        if key.is_empty() {
            stats.empty_key += 1;
            errors.push(format!("人名表第 {} 行空键", row.line_no));
            continue;
        }
        if !keys.insert(key.clone()) {
            stats.duplicate_key += 1;
            errors.push(format!("人名表重复键: {}（第 {} 行）", key, row.line_no));
            continue;
        }
        let target = row.cell("译法");
        let first = row.cell("首现");
        let mut rec = Record::base(Kind::Persons, &key, &key, &target);
        rec.source_lang = tbx::source_lang(&key, &first);
        rec.source_ref = row.cell("依据");
        rec.date = row.cell("裁定日期");
        rec.section = row.section.clone();
        rec.order = row.order;
        rec.first = first;
        rec.alias = row.cell("别名");
        rec.nationality = row.cell("籍属");
        rec.life = row.cell("生卒");
        rec.definition = "人名条目".to_string();
        rec.field = "人名".to_string();
        if rec.source_ref.is_empty() {
            stats.basis_missing += 1;
        }
        if rec.source_lang == "und" {
            stats.und_lang += 1;
        }
        out.push(rec);
    }
    out
}

fn sample_rows(records: &[Record], n: usize) -> Vec<SampleRow> {
    if records.is_empty() {
        return Vec::new();
    }
    let take = n.min(records.len());
    let step = (records.len() / take).max(1);
    let mut out = Vec::new();
    let mut i = 0;
    while out.len() < take && i < records.len() {
        let r = &records[i];
        out.push(SampleRow {
            key: r.key.clone(),
            source: r.source.clone(),
            target: r.target.clone(),
            first: r.first.clone(),
            basis: r.source_ref.clone(),
            date: r.date.clone(),
        });
        i += step;
    }
    out
}

fn folded_collisions(records: &[Record]) -> usize {
    let mut seen = BTreeSet::new();
    let mut n = 0;
    for r in records {
        let (_, b_key, _) = super::fold::fold_variants(&r.key);
        if !seen.insert(b_key) {
            n += 1;
        }
    }
    n
}

fn stats_for(path: &Path, table: &md::Table, records: &[Record], sha: &str) -> FileStats {
    FileStats {
        path: path.display().to_string(),
        rows: table.rows.len(),
        pipe_lines: table.pipe_lines,
        header_lines: table.header_lines,
        separator_lines: table.separator_lines,
        column_mismatch: table.column_mismatch,
        empty_key: 0,
        duplicate_key: 0,
        basis_missing: records.iter().filter(|r| r.source_ref.trim().is_empty()).count(),
        owner_missing: records.iter().filter(|r| r.owner.trim().is_empty()).count(),
        und_lang: records.iter().filter(|r| r.source_lang == "und").count(),
        definitions: records.iter().filter(|r| !r.definition.trim().is_empty()).count(),
        folded_collisions: 0,
        by_lang: tbx::by_lang(records),
        by_section: tbx::by_section(records),
        sha256: sha.to_string(),
    }
}

fn markdown_table(rows: &[SampleRow], persons: bool) -> String {
    let mut s = String::new();
    if persons {
        s.push_str("| 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n");
        s.push_str("| --- | --- | --- | --- | --- |\n");
    } else {
        s.push_str("| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n");
        s.push_str("| --- | --- | --- | --- | --- | --- |\n");
    }
    for r in rows {
        let cells = if persons {
            vec![&r.key, &r.target, &r.first, &r.basis, &r.date]
        } else {
            vec![&r.key, &r.source, &r.target, &r.first, &r.basis, &r.date]
        };
        let line: Vec<String> = cells.iter().map(|c| c.replace('|', "\\|").replace('\n', " ")).collect();
        s.push_str("| ");
        s.push_str(&line.join(" | "));
        s.push_str(" |\n");
    }
    s
}

pub fn run_extract(
    root: &Path,
    terms_md: Option<&str>,
    persons_md: Option<&str>,
    concepts_md: Option<&str>,
    out_dir: Option<&str>,
) -> Envelope {
    let terms_path = path_of(root, terms_md, "zh/shu-yu-biao.md");
    let persons_path = path_of(root, persons_md, "zh/ren-ming-biao.md");
    let concepts_path = path_of(root, concepts_md, "baseline/term-concepts.md");
    let out = match out_dir {
        Some(v) => path_of(root, Some(v), "baseline/termbase"),
        None => root.join("baseline/termbase"),
    };
    for p in [&terms_path, &persons_path, &concepts_path] {
        if !p.exists() {
            return Envelope::new("termbase extract", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_INPUT_MISSING",
                format!("输入缺失: {}", p.display()),
            )]);
        }
    }

    let terms_table = match md::parse(&terms_path, md::TERM_HEADER) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("termbase extract", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_PARSE", e)]);
        }
    };
    let persons_table = match md::parse(&persons_path, md::PERSON_HEADER) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("termbase extract", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_PARSE", e)]);
        }
    };
    let concepts_table = match md::parse(&concepts_path, md::CONCEPT_HEADER) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("termbase extract", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_PARSE", e)]);
        }
    };

    let mut errors: Vec<String> = Vec::new();
    let mut concept_map: BTreeMap<String, md::Row> = BTreeMap::new();
    for row in &concepts_table.rows {
        let key = row.cell("键");
        if key.is_empty() {
            continue;
        }
        if concept_map.insert(key.clone(), row.clone()).is_some() {
            errors.push(format!("概念表重复键: {}", key));
        }
    }
    let mut concept_only: Vec<String> = Vec::new();
    let mut term_build = FileStats::default();
    let mut person_build = FileStats::default();
    let terms = build_terms(
        &terms_table,
        &concept_map,
        &mut term_build,
        &mut errors,
        &mut concept_only,
    );
    let persons = build_persons(&persons_table, &mut person_build, &mut errors);

    let mut row_counts_match = true;
    for (label, table) in [("术语表", &terms_table), ("人名表", &persons_table)] {
        let expected = table.pipe_lines;
        let got = table.header_lines + table.separator_lines + table.rows.len();
        if expected != got {
            row_counts_match = false;
            errors.push(format!(
                "{}行数不守恒: pipe={} header={} sep={} rows={}",
                label,
                expected,
                table.header_lines,
                table.separator_lines,
                table.rows.len()
            ));
        }
        if table.column_mismatch > 0 {
            row_counts_match = false;
            errors.push(format!("{}有 {} 行列数不符", label, table.column_mismatch));
        }
    }
    for key in &concept_only {
        errors.push(format!("概念表键未在术语表出现: {}", key));
    }

    if !errors.is_empty() {
        return Envelope::new("termbase extract", EXIT_DATA_ERROR)
            .with_errors(
                errors
                    .iter()
                    .map(|e| Diagnostic::error("E_TERMBASE_DATA", e.clone()))
                    .collect(),
            )
            .with_data(json!({"errors": errors.len()}));
    }

    let term_counts = tbx::counts(&terms);
    let person_counts = tbx::counts(&persons);
    let term_text = tbx::serialize(Kind::Terms, &terms, &term_counts);
    let person_text = tbx::serialize(Kind::Persons, &persons, &person_counts);

    let term_path = out.join(Kind::Terms.file_name());
    let person_path = out.join(Kind::Persons.file_name());
    if let Err(e) = tbx::write_atomic(&term_path, &term_text) {
        return Envelope::new("termbase extract", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_WRITE",
            format!("{}: {}", term_path.display(), e),
        )]);
    }
    if let Err(e) = tbx::write_atomic(&person_path, &person_text) {
        return Envelope::new("termbase extract", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_WRITE",
            format!("{}: {}", person_path.display(), e),
        )]);
    }
    let idempotent = roundtrip_matches(&term_path, Kind::Terms, &term_text)
        && roundtrip_matches(&person_path, Kind::Persons, &person_text);

    let term_sha = sha256_hex(&term_text);
    let person_sha = sha256_hex(&person_text);
    let mut term_stats = stats_for(&terms_path, &terms_table, &terms, &term_sha);
    term_stats.empty_key = term_build.empty_key;
    term_stats.duplicate_key = term_build.duplicate_key;
    term_stats.folded_collisions = folded_collisions(&terms);
    let mut person_stats = stats_for(&persons_path, &persons_table, &persons, &person_sha);
    person_stats.empty_key = person_build.empty_key;
    person_stats.duplicate_key = person_build.duplicate_key;
    person_stats.folded_collisions = folded_collisions(&persons);

    let report_dir = match out_dir {
        Some(_) => out.clone(),
        None => root.join("specs/069-tbx-standardization/results/m1"),
    };
    let term_sample = sample_rows(&terms, 100);
    let person_sample = sample_rows(&persons, 100);
    let fold = fold_parity_report(root);
    let report = json!({
        "schema": "sep-cn-tbx-extract/1",
        "profile_version": tbx::PROFILE_VERSION,
        "sort_profile": tbx::SORT_PROFILE,
        "terms": { "stats": term_stats, "sample_100": term_sample },
        "persons": { "stats": person_stats, "sample_100": person_sample },
        "concepts": {
            "rows": concepts_table.rows.len(),
            "keys": concept_map.len(),
            "concept_only": concept_only,
            "definitions": terms.iter().filter(|r| !r.definition.is_empty()).count()
        },
        "checks": {
            "row_counts_match": row_counts_match,
            "key_unique": term_counts.keys_unique == term_counts.entries
                && person_counts.keys_unique == person_counts.entries,
            "serialization_idempotent": idempotent,
            "owner_missing_zero": term_counts.owner_missing == 0 && person_counts.owner_missing == 0
        },
        "fold": fold.clone(),
        "outputs": {
            "terms": term_path.display().to_string(),
            "terms_sha256": term_stats.sha256,
            "persons": person_path.display().to_string(),
            "persons_sha256": person_stats.sha256
        }
    });
    let md_report = format!(
        "# TBX 抽取报告（WP-01）\n\n- profileVersion：`{}`；sortProfile：`{}`\n- 术语：{} 行 → {} 条，SHA-256 `{}`\n- 人名：{} 行 → {} 条，SHA-256 `{}`\n- 概念行：{}；概念专用键：{}\n- 序列化幂等：{}\n\n## 术语抽样（≤100）\n\n{}\n## 人名抽样（≤100）\n\n{}\n",
        tbx::PROFILE_VERSION,
        tbx::SORT_PROFILE,
        terms_table.rows.len(),
        terms.len(),
        term_stats.sha256,
        persons_table.rows.len(),
        persons.len(),
        person_stats.sha256,
        concepts_table.rows.len(),
        concept_only.len(),
        if idempotent { "是" } else { "否" },
        markdown_table(&term_sample, false),
        markdown_table(&person_sample, true)
    );
    let fold_line = if fold["executed"].as_bool().unwrap_or(false) {
        let failures = fold["failures"].as_u64().unwrap_or(0);
        format!(
            "折叠对账：{} 例（A／B／C 三口径差异 {}{}）\n",
            fold["cases"].as_u64().unwrap_or(0),
            failures,
            if fold["parity"] == "pass" { "" } else { "：FAIL" }
        )
    } else {
        format!("折叠对账：未执行（fixture {} 缺失或不可解析）\n", FOLD_FIXTURE_REL)
    };
    let md_report = format!("{fold_line}{md_report}");
    if let Err(e) = fs::create_dir_all(&report_dir) {
        return Envelope::new("termbase extract", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_WRITE",
            format!("建报告目录 {} 失败：{e}", report_dir.display()),
        )]);
    }
    let json_path = report_dir.join("extract-report.json");
    let md_path = report_dir.join("extract-report.md");
    let json_text = match serde_json::to_string_pretty(&report) {
        Ok(s) => s + "\n",
        Err(e) => {
            return Envelope::new("termbase extract", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_WRITE",
                format!("序列化 extract 报告失败：{e}"),
            )]);
        }
    };
    if let Err(e) = crate::atomic_file::write_atomic_str(&json_path, &json_text) {
        return Envelope::new("termbase extract", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_WRITE",
            format!("写 {} 失败：{e}", json_path.display()),
        )]);
    }
    if let Err(e) = crate::atomic_file::write_atomic_str(&md_path, &md_report) {
        return Envelope::new("termbase extract", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_WRITE",
            format!("写 {} 失败：{e}", md_path.display()),
        )]);
    }

    Envelope::new("termbase extract", EXIT_OK).with_data(json!({
        "terms": {"rows": terms_table.rows.len(), "entries": terms.len(), "sha256": term_stats.sha256},
        "persons": {"rows": persons_table.rows.len(), "entries": persons.len(), "sha256": person_stats.sha256},
        "concepts": {"rows": concepts_table.rows.len(), "concept_only": concept_only.len()},
        "checks": {"serialization_idempotent": idempotent, "row_counts_match": row_counts_match},
        "report": {"json": json_path.display().to_string(), "md": md_path.display().to_string()}
    }))
}

pub fn run_check(root: &Path, kind_name: &str, idempotent: bool) -> Envelope {
    let kind = match kind_name {
        "terms" => Kind::Terms,
        "persons" => Kind::Persons,
        "quotations" => Kind::Quotations,
        other => {
            return Envelope::new("termbase check", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_KIND",
                format!("--kind 只接受 terms／persons／quotations，收到 {}", other),
            )]);
        }
    };
    let path = root.join("baseline/termbase").join(kind.file_name());
    if !path.exists() {
        return Envelope::new("termbase check", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("输入缺失: {}", path.display()),
        )]);
    }
    let parsed = match tbx::parse(&path) {
        Ok(p) => p,
        Err(e) => {
            // 089 SEP-037／ADR-0149：数据损坏（E_PARSE）统一走退出码 3，与 term-anchor 同口径。
            return Envelope::new("termbase check", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_PARSE", e)]);
        }
    };
    let mut errors = tbx::validate(&parsed.records, kind);
    if parsed.kind != kind {
        errors.push(format!("profile 与 --kind 不符: {:?}", parsed.kind));
    }
    if parsed.version != kind.profile_version() {
        errors.push(format!(
            "profileVersion 声明 {} 与 profile 规则 {} 不符",
            parsed.version,
            kind.profile_version()
        ));
    }
    let recomputed = tbx::counts(&parsed.records);
    if recomputed.entries != parsed.header.entries
        || recomputed.keys_unique != parsed.header.keys_unique
        || recomputed.owner_missing != parsed.header.owner_missing
        || recomputed.basis_missing != parsed.header.basis_missing
        || recomputed.und_lang != parsed.header.und_lang
    {
        errors.push("encodingDesc 计数摘要与正文复算不符".to_string());
    }
    if idempotent {
        let again = tbx::serialize(kind, &parsed.records, &parsed.header);
        if again != parsed.raw {
            let pos = again
                .bytes()
                .zip(parsed.raw.bytes())
                .position(|(a, b)| a != b)
                .unwrap_or_else(|| again.len().min(parsed.raw.len()));
            let start = pos.saturating_sub(40);
            let end = pos.saturating_add(40);
            let a = safe_slice(&again, start, end);
            let b = safe_slice(&parsed.raw, start, end);
            errors.push(format!(
                "check --idempotent：重序列化字节不一致 @{} again={:?} raw={:?}",
                pos, a, b
            ));
        }
    }
    let exit = if errors.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("termbase check", exit)
        .with_errors(
            errors
                .iter()
                .map(|e| Diagnostic::error("E_TERMBASE_CHECK", e.clone()))
                .collect(),
        )
        .with_data(json!({
            "kind": kind_name,
            "entries": parsed.records.len(),
            "header": {
                "entries": parsed.header.entries,
                "keys_unique": parsed.header.keys_unique,
                "owner_missing": parsed.header.owner_missing,
                "basis_missing": parsed.header.basis_missing,
                "und_lang": parsed.header.und_lang
            },
            "idempotent": idempotent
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
        let root = std::env::temp_dir().join(format!("sep-tbext-{}-{tag}-{nanos}", std::process::id()));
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

    fn fixture(tag: &str) -> std::path::PathBuf {
        let root = unique(tag);
        write(
            &root,
            "zh/shu-yu-biao.md",
            "## A\n\n| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| 此在 | Dasein | 此在 | a/demo | ADR | 2026-12-01 |\n",
        );
        write(
            &root,
            "zh/ren-ming-biao.md",
            "## A\n\n| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n| Abelard | — | 阿伯拉尔 | 法国 | 1079-1142 | a/abelard | ADR | 2026-12-01 |\n",
        );
        write(
            &root,
            "baseline/term-concepts.md",
            "| 键 | 定义 | 学科域 | 概念关系 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| 此在 | 定义 | 形而上学 | — | ADR | 2026-12-01 |\n",
        );
        root
    }

    #[test]
    fn extract_writes_tbx_and_report() {
        let root = fixture("ok");
        let env = run_extract(&root, None, None, None, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["terms"]["entries"], 1);
        assert_eq!(env.data["persons"]["entries"], 1);
        assert_eq!(env.data["checks"]["serialization_idempotent"], true);
        assert!(root.join("baseline/termbase/terms.tbx").is_file());
        assert!(root.join("baseline/termbase/persons.tbx").is_file());
        assert!(
            root.join("specs/069-tbx-standardization/results/m1/extract-report.json")
                .is_file()
        );
        // 抽取产物可被 check 复核
        let check = run_check(&root, "terms", true);
        assert_eq!(check.exit_code, EXIT_OK, "{:?}", check.errors);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn extract_reports_missing_inputs_and_duplicate_concept_keys() {
        let root = unique("missing");
        let env = run_extract(&root, None, None, None, None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        let root2 = fixture("dup");
        write(
            &root2,
            "baseline/term-concepts.md",
            "| 键 | 定义 | 学科域 | 概念关系 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| 此在 | 定义 | 形而上学 | — | ADR | 2026-12-01 |\n| 此在 | 定义2 | 形而上学 | — | ADR | 2026-12-02 |\n",
        );
        let env2 = run_extract(&root2, None, None, None, None);
        assert_eq!(env2.exit_code, EXIT_DATA_ERROR);
        assert!(env2.errors.iter().any(|e| e.message.contains("概念表重复键")));
        fs::remove_dir_all(&root2).expect("cleanup");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn extract_flags_concept_only_keys_and_row_mismatch() {
        let root = fixture("concept-only");
        write(
            &root,
            "baseline/term-concepts.md",
            "| 键 | 定义 | 学科域 | 概念关系 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| 此在 | 定义 | 形而上学 | — | ADR | 2026-12-01 |\n| 孤键 | 定义 | 形而上学 | — | ADR | 2026-12-01 |\n",
        );
        let env = run_extract(&root, None, None, None, None);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        assert!(env.errors.iter().any(|e| e.message.contains("概念表键未在术语表出现")));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn check_idempotent_slices_chinese_diff_on_char_boundary() {
        let root = unique("idempotent-cjk");
        let long = "在此在之意义中，此在总是已经对其存在有所领会，并且以某种方式与之相关；此在的存在论分析因而必须先于对存在的追问，此在总是我的此在。";
        write(
            &root,
            "zh/shu-yu-biao.md",
            &format!(
                "## A\n\n| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| 此在 | Dasein | {long} | a/demo | ADR | 2026-12-01 |\n"
            ),
        );
        write(
            &root,
            "zh/ren-ming-biao.md",
            "## A\n\n| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n| Abelard | — | 阿伯拉尔 | 法国 | 1079-1142 | a/abelard | ADR | 2026-12-01 |\n",
        );
        write(
            &root,
            "baseline/term-concepts.md",
            "| 键 | 定义 | 学科域 | 概念关系 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| 此在 | 定义 | 形而上学 | — | ADR | 2026-12-01 |\n",
        );
        let env = run_extract(&root, None, None, None, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let path = root.join("baseline/termbase/terms.tbx");
        let raw = fs::read_to_string(&path).expect("tbx");
        // GT-16：用 XML 实体 `&lt;` 表示原文差异，避免在已序列化 XML 文本节点中直接
        // 注入裸 `<` 造成非良构 XML（本测试目的是校验长中文 diff 的字符边界截断）。
        // GT-16：改标签形态 `<term >` 而非向文本节点注入裸 `<`（那会生成非良构 XML）；
        // 重序列化输出标准 `<term>` 与原文产生字节差异，差异点紧邻长中文串以测 char 边界切片。
        let mutated = format!("<term >{long}</term>");
        let raw2 = raw.replacen(&format!("<term>{long}</term>"), &mutated, 1);
        assert_ne!(raw, raw2, "长译法应出现在 TBX 中");
        fs::write(&path, &raw2).unwrap();
        let check = run_check(&root, "terms", true);
        assert_eq!(check.exit_code, EXIT_VIOLATION);
        assert!(
            check.errors.iter().any(|e| e.message.contains("check --idempotent")),
            "{:?}",
            check.errors
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn check_reports_bad_kind_missing_file_and_parse_error() {
        let root = fixture("check");
        let env = run_check(&root, "foo", false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        assert_eq!(env.errors[0].code, "E_KIND");
        let env = run_check(&root, "terms", false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        write(&root, "baseline/termbase/terms.tbx", "not xml");
        let env = run_check(&root, "terms", false);
        assert_eq!(
            env.exit_code, EXIT_DATA_ERROR,
            "TBX 解析失败按数据损坏 exit 3（ADR-0149）"
        );
        assert_eq!(env.errors[0].code, "E_PARSE");
        // profile 不符
        let mut rec = Record::base(Kind::Persons, "Abelard", "Abelard", "阿伯拉尔");
        rec.date = "2026-12-01".to_string();
        let recs = vec![rec];
        let c = tbx::counts(&recs);
        write(
            &root,
            "baseline/termbase/terms.tbx",
            &tbx::serialize(Kind::Persons, &recs, &c),
        );
        let env = run_check(&root, "terms", false);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert!(env.errors.iter().any(|e| e.message.contains("profile")));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn extract_report_checks_are_computed_from_real_validation() {
        let root = fixture("fold-bad");
        // 故意放坏 fixture：报告须实际执行折叠对账并报 fail，而非硬编码 pass/差异 0。
        write(
            &root,
            FOLD_FIXTURE_REL,
            r#"{"schema":"sep-cn-fold-cases/1","cases":[{"input":"Ab","norm_key_quote":"wrong","norm_key":"ab","fold_nfd":"ab"}]}"#,
        );
        let env = run_extract(&root, None, None, None, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["checks"]["row_counts_match"], true);
        assert_eq!(env.data["checks"]["serialization_idempotent"], true);
        let report_path = root.join("specs/069-tbx-standardization/results/m1/extract-report.json");
        let report: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&report_path).expect("report json")).expect("parse report");
        assert_eq!(report["checks"]["row_counts_match"], true);
        assert_eq!(report["checks"]["serialization_idempotent"], true);
        assert_eq!(report["fold"]["executed"], true);
        assert_eq!(report["fold"]["cases"], 1);
        assert_eq!(report["fold"]["failures"], 1);
        assert_eq!(report["fold"]["parity"], "fail");
        let md = fs::read_to_string(root.join("specs/069-tbx-standardization/results/m1/extract-report.md"))
            .expect("report md");
        assert!(md.contains("折叠对账：1 例"), "{md}");
        assert!(md.contains("差异 1"), "{md}");
        assert!(!md.contains("差异 0"), "{md}");
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
