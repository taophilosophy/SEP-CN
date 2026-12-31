//! 子代理切片契约校验与边界审计（ADR-0153）。
//!
//! 命令：
//! - `sep slice verify-az <片目录> [--input <队列TSV>]`
//! - `sep slice verify-xref <草稿目录> [--item-id <item_id>]`
//! - `sep slice snapshot <快照文件>`
//! - `sep slice audit <快照文件>`
//!
//! 判官只读（仅 `snapshot` 写快照文件）；契约正文见 `rules/05/subagent-slice-contract.md`。

use crate::atomic_file::write_atomic;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use clap::Subcommand;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

const PROTECTED_DIRS: [&str; 9] = [
    "baseline",
    "zh",
    "en",
    "html",
    "tasks",
    "journal",
    "translations",
    "specs",
    "rules",
];

const AZ_ADJ_HEAD: [&str; 8] = ["slug", "key", "type", "freq", "grade", "translation", "basis", "exit"];
const AZ_CONCEPT_HEAD: [&str; 6] = [
    "key",
    "definition",
    "subjectField",
    "relatedConcept",
    "D_grade",
    "anchor",
];
const AZ_PERSON_HEAD: [&str; 6] = ["name", "translation", "nationality", "life", "basis", "status"];
const AZ_COUNTS_HEAD: [&str; 8] = [
    "slug",
    "queue",
    "adjudicated",
    "new_registered",
    "deferred",
    "missing_concept",
    "status",
    "evidence",
];
const XREF_ISSUE_HEAD: [&str; 6] = ["p_id", "type", "finding", "evidence", "suggestion", "status"];
const AZ_GRADES: [&str; 5] = ["A_direct", "B_check", "C_deferred", "I_person", "W_work"];
const AZ_EXITS: [&str; 8] = [
    "registered",
    "verify",
    "deferred",
    "reject_fragment",
    "reject_trunc",
    "person_line",
    "work_line",
    "merge_request",
];
const XREF_VERDICTS: [&str; 3] = ["ok", "query", "changed"];

#[derive(Debug, Clone, Subcommand)]
pub enum SliceCommand {
    /// 校验 AZ 只读裁定切片（ADR-0136／0153）
    VerifyAz {
        /// 切片目录，如 state/b7/sq1
        dir: String,
        /// 输入队列 TSV（缺省尝试 `state/<批次>/queue-<N>.tsv`）
        #[arg(long)]
        input: Option<String>,
    },
    /// 校验 XREF 只读通读切片草稿（ADR-0138／0153）
    VerifyXref {
        /// 草稿目录，如 `state/xref-readthrough/<item_id>`
        dir: String,
        /// 条目 id（缺省取 state.json 的 item_id）
        #[arg(long = "item-id")]
        item_id: Option<String>,
    },
    /// 记录受保护目录哈希快照（派发前）
    Snapshot {
        /// 快照文件路径（如 state/subagent-boundary-before.json）
        out: String,
    },
    /// 核对受保护目录相对快照的变化（回收后）
    Audit {
        /// 快照文件路径
        snapshot: String,
    },
}

pub fn run(root: &Path, command: SliceCommand) -> Envelope {
    match command {
        SliceCommand::VerifyAz { dir, input } => verify_az(root, &dir, input.as_deref()),
        SliceCommand::VerifyXref { dir, item_id } => verify_xref(root, &dir, item_id.as_deref()),
        SliceCommand::Snapshot { out } => snapshot(root, &out),
        SliceCommand::Audit { snapshot } => audit(root, &snapshot),
    }
}

fn resolve(root: &Path, raw: &str) -> PathBuf {
    let p = Path::new(raw);
    if p.is_absolute() { p.to_path_buf() } else { root.join(p) }
}

fn rel_of(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.to_string_lossy().replace('\\', "/"))
}

fn finish(command: &str, violations: Vec<String>, warnings: Vec<String>, data: Value) -> Envelope {
    let exit = if violations.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    let env = Envelope::new(command, exit).with_data(data);
    if violations.is_empty() {
        if warnings.is_empty() {
            env.with_warnings(vec![Diagnostic::warn("W_SLICE_OK", "切片契约校验通过")])
        } else {
            env.with_warnings(warnings.into_iter().map(|w| Diagnostic::warn("W_SLICE", w)).collect())
        }
    } else {
        env.with_errors(
            violations
                .into_iter()
                .map(|v| Diagnostic::error("E_SLICE", v))
                .collect(),
        )
    }
}

fn read_clean_text(path: &Path, label: &str, violations: &mut Vec<String>) -> Option<String> {
    let bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            violations.push(format!("{label}: 无法读取 {}：{e}", path.display()));
            return None;
        }
    };
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        violations.push(format!("{label}: 含 UTF-8 BOM（须去 BOM）"));
    }
    let body = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        &bytes[3..]
    } else {
        &bytes[..]
    };
    if body.contains(&b'\r') {
        violations.push(format!("{label}: 含 CR 换行（须 LF）"));
    }
    match String::from_utf8(body.to_vec()) {
        Ok(t) => Some(t),
        Err(e) => {
            violations.push(format!("{label}: 非 UTF-8：{e}"));
            None
        }
    }
}

fn parse_tsv(
    path: &Path,
    expected: &[&str],
    label: &str,
    violations: &mut Vec<String>,
) -> Option<(Vec<String>, Vec<Vec<String>>)> {
    let text = read_clean_text(path, label, violations)?;
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    if lines.is_empty() {
        violations.push(format!("{label}: 空文件"));
        return None;
    }
    let head: Vec<String> = lines[0].split('\t').map(str::to_string).collect();
    let exp: Vec<String> = expected.iter().map(|s| (*s).to_string()).collect();
    if head != exp {
        violations.push(format!(
            "{label}: 表头不符，期望 {}，实际 {}",
            exp.join("／"),
            head.join("／")
        ));
        return None;
    }
    let mut rows = Vec::new();
    for (i, line) in lines.iter().enumerate().skip(1) {
        if line.is_empty() {
            violations.push(format!("{label}: 第 {} 行为空", i + 1));
            continue;
        }
        let cols: Vec<String> = line.split('\t').map(str::to_string).collect();
        if cols.len() != exp.len() {
            violations.push(format!("{label}: 第 {} 行列数 {} ≠ {}", i + 1, cols.len(), exp.len()));
        }
        rows.push(cols);
    }
    Some((head, rows))
}

fn col(row: &[String], i: usize) -> &str {
    row.get(i).map(String::as_str).unwrap_or("")
}

fn nonempty(violations: &mut Vec<String>, label: &str, line_no: usize, field: &str, value: &str) {
    if value.trim().is_empty() {
        violations.push(format!("{label}: 第 {line_no} 行 {field} 为空"));
    }
}

fn parse_uint(violations: &mut Vec<String>, label: &str, line_no: usize, field: &str, value: &str) -> Option<u64> {
    match value.trim().parse::<u64>() {
        Ok(n) => Some(n),
        Err(_) => {
            violations.push(format!(
                "{label}: 第 {line_no} 行 {field} 不是非负整数（实际 “{value}”）"
            ));
            None
        }
    }
}

fn load_subject_fields(root: &Path) -> Result<BTreeSet<String>, String> {
    let path = root.join("tools/data/subject-fields.json");
    let text = fs::read_to_string(&path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("解析 subject-fields 失败：{e}"))?;
    let mut out = BTreeSet::new();
    if let Some(arr) = v.get("level1").and_then(Value::as_array) {
        for x in arr {
            if let Some(s) = x.as_str() {
                out.insert(s.to_string());
            }
        }
    }
    if let Some(arr) = v.get("fields").and_then(Value::as_array) {
        for f in arr {
            let l1 = f.get("level1").and_then(Value::as_str).unwrap_or("");
            if l1.is_empty() {
                continue;
            }
            if let Some(l2s) = f.get("level2").and_then(Value::as_array) {
                for x in l2s {
                    if let Some(l2) = x.as_str() {
                        out.insert(format!("{l1}.{l2}"));
                    }
                }
            }
        }
    }
    Ok(out)
}

fn load_tbx_keys(root: &Path, rel: &str) -> Result<BTreeSet<String>, String> {
    let path = root.join(rel);
    let text = fs::read_to_string(&path).map_err(|e| format!("读 {rel} 失败：{e}"))?;
    let doc = roxmltree::Document::parse(&text).map_err(|e| format!("解析 {rel} 失败：{e}"))?;
    let mut out = BTreeSet::new();
    for node in doc.descendants() {
        if node.is_element()
            && node.tag_name().name() == "descrip"
            && node.attribute("type") == Some("key")
            && let Some(t) = node.text()
        {
            let t = t.trim();
            if !t.is_empty() {
                out.insert(t.to_string());
            }
        }
    }
    Ok(out)
}

fn verify_az(root: &Path, dir_arg: &str, input_arg: Option<&str>) -> Envelope {
    let dir = resolve(root, dir_arg);
    if !dir.is_dir() {
        return Envelope::new("slice.verify-az", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT",
            format!("切片目录不存在：{}", dir.display()),
        )]);
    }
    let dir_name = dir
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let Some(suffix) = dir_name
        .strip_prefix("sq")
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
    else {
        return Envelope::new("slice.verify-az", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT",
            format!("切片目录须命名为 sq<N>（实际 {dir_name}）"),
        )]);
    };

    let mut violations: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    let adj_path = dir.join(format!("adjudication-{dir_name}.tsv"));
    let concept_path = dir.join(format!("concepts-{dir_name}.tsv"));
    let person_path = dir.join(format!("persons-{dir_name}.tsv"));
    let counts_path = dir.join(format!("counts-{dir_name}.tsv"));
    let findings_path = dir.join(format!("findings-{dir_name}.md"));
    let manifest_path = dir.join(format!("manifest-draft-{dir_name}.json"));

    let adj = parse_tsv(&adj_path, &AZ_ADJ_HEAD, "adjudication", &mut violations);
    let concepts = parse_tsv(&concept_path, &AZ_CONCEPT_HEAD, "concepts", &mut violations);
    let persons = parse_tsv(&person_path, &AZ_PERSON_HEAD, "persons", &mut violations);
    let counts = parse_tsv(&counts_path, &AZ_COUNTS_HEAD, "counts", &mut violations);

    let findings = read_clean_text(&findings_path, "findings", &mut violations);
    if let Some(text) = &findings
        && text.trim().is_empty()
    {
        violations.push("findings: 内容为空".to_string());
    }

    let subject_fields = match load_subject_fields(root) {
        Ok(s) => Some(s),
        Err(e) => {
            violations.push(e);
            None
        }
    };
    let tbx_keys = match load_tbx_keys(root, "baseline/termbase/terms.tbx") {
        Ok(s) => Some(s),
        Err(e) => {
            violations.push(e);
            None
        }
    };

    let mut adj_slug_rows: BTreeMap<String, u64> = BTreeMap::new();
    let mut adj_slug_registered: BTreeMap<String, u64> = BTreeMap::new();
    let mut adj_keys: BTreeSet<(String, String)> = BTreeSet::new();
    let mut adj_row_count = 0_u64;

    if let Some((_head, rows)) = &adj {
        adj_row_count = rows.len() as u64;
        for (i, row) in rows.iter().enumerate() {
            let line = i + 2;
            let slug = col(row, 0).trim();
            let key = col(row, 1).trim();
            nonempty(&mut violations, "adjudication", line, "slug", slug);
            nonempty(&mut violations, "adjudication", line, "key", key);
            nonempty(&mut violations, "adjudication", line, "type", col(row, 2));
            nonempty(&mut violations, "adjudication", line, "translation", col(row, 5));
            nonempty(&mut violations, "adjudication", line, "basis", col(row, 6));
            let _ = parse_uint(&mut violations, "adjudication", line, "freq", col(row, 3));
            let grade = col(row, 4).trim();
            if !AZ_GRADES.contains(&grade) {
                violations.push(format!("adjudication: 第 {line} 行 grade “{grade}” 不在允许集合"));
            }
            let exit = col(row, 7).trim();
            if !AZ_EXITS.contains(&exit) {
                violations.push(format!("adjudication: 第 {line} 行 exit “{exit}” 不在允许集合"));
            }
            if !slug.is_empty() && !key.is_empty() && !adj_keys.insert((slug.to_string(), key.to_string())) {
                violations.push(format!("adjudication: 第 {line} 行重复键 ({slug}, {key})"));
            }
            if !slug.is_empty() {
                *adj_slug_rows.entry(slug.to_string()).or_default() += 1;
                if exit == "registered" {
                    *adj_slug_registered.entry(slug.to_string()).or_default() += 1;
                }
            }
        }
    }

    if let Some((_head, rows)) = &concepts {
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for (i, row) in rows.iter().enumerate() {
            let line = i + 2;
            let key = col(row, 0).trim();
            let def = col(row, 1).trim();
            let sf = col(row, 2).trim();
            let rel = col(row, 3).trim();
            let dgrade = col(row, 4).trim();
            let anchor = col(row, 5).trim();
            nonempty(&mut violations, "concepts", line, "key", key);
            nonempty(&mut violations, "concepts", line, "definition", def);
            nonempty(&mut violations, "concepts", line, "subjectField", sf);
            nonempty(&mut violations, "concepts", line, "anchor", anchor);
            if !key.is_empty() && !seen.insert(key.to_string()) {
                violations.push(format!("concepts: 第 {line} 行重复 key “{key}”"));
            }
            let n = def.chars().count();
            if !def.is_empty() && !(12..=80).contains(&n) {
                violations.push(format!("concepts: 第 {line} 行 definition 字数为 {n}（须 12–80）"));
            }
            if !matches!(dgrade, "D1" | "D2") {
                violations.push(format!("concepts: 第 {line} 行 D_grade “{dgrade}” 须为 D1 或 D2"));
            }
            if let Some(set) = &subject_fields
                && !sf.is_empty()
                && !set.contains(sf)
            {
                violations.push(format!("concepts: 第 {line} 行 subjectField “{sf}” 不在受控表"));
            }
            if !rel.is_empty() {
                for seg in rel.split('；') {
                    let seg = seg.trim();
                    if seg.is_empty() {
                        violations.push(format!("concepts: 第 {line} 行 relatedConcept 含空段"));
                        continue;
                    }
                    let Some((kind, target)) = seg.split_once('：') else {
                        violations.push(format!("concepts: 第 {line} 行 relatedConcept 段 “{seg}” 缺“：”"));
                        continue;
                    };
                    let target = target.trim();
                    if !matches!(kind.trim(), "上位" | "下位" | "关联") {
                        violations.push(format!(
                            "concepts: 第 {line} 行 relatedConcept 关系词 “{kind}” 非 上位／下位／关联"
                        ));
                    }
                    if target.is_empty() {
                        violations.push(format!("concepts: 第 {line} 行 relatedConcept 目标为空"));
                    } else if let Some(keys) = &tbx_keys
                        && !keys.contains(target)
                    {
                        violations.push(format!(
                            "concepts: 第 {line} 行 relatedConcept 目标 “{target}” 不在 terms.tbx"
                        ));
                    }
                }
            }
        }
    }

    if let Some((_head, rows)) = &persons {
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for (i, row) in rows.iter().enumerate() {
            let line = i + 2;
            let name = col(row, 0).trim();
            for (idx, field) in AZ_PERSON_HEAD.iter().enumerate() {
                nonempty(&mut violations, "persons", line, field, col(row, idx));
            }
            if !name.is_empty() && !seen.insert(name.to_string()) {
                violations.push(format!("persons: 第 {line} 行重复 name “{name}”"));
            }
        }
    }

    let mut counts_map: BTreeMap<String, (u64, u64, u64, u64)> = BTreeMap::new();
    let mut counts_rows = 0_u64;
    if let Some((_head, rows)) = &counts {
        counts_rows = rows.len() as u64;
        for (i, row) in rows.iter().enumerate() {
            let line = i + 2;
            let slug = col(row, 0).trim();
            nonempty(&mut violations, "counts", line, "slug", slug);
            nonempty(&mut violations, "counts", line, "evidence", col(row, 7));
            let status = col(row, 6).trim();
            if !matches!(status, "完成" | "部分") {
                violations.push(format!("counts: 第 {line} 行 status “{status}” 须为 完成／部分"));
            }
            let queue = parse_uint(&mut violations, "counts", line, "queue", col(row, 1));
            let adj_n = parse_uint(&mut violations, "counts", line, "adjudicated", col(row, 2));
            let new_reg = parse_uint(&mut violations, "counts", line, "new_registered", col(row, 3));
            let deferred = parse_uint(&mut violations, "counts", line, "deferred", col(row, 4));
            let _missing = parse_uint(&mut violations, "counts", line, "missing_concept", col(row, 5));
            if let (Some(q), Some(a), Some(nr), Some(d)) = (queue, adj_n, new_reg, deferred) {
                if a > q {
                    violations.push(format!("counts: 第 {line} 行 adjudicated {a} > queue {q}"));
                }
                if d != q.saturating_sub(a) {
                    violations.push(format!(
                        "counts: 第 {line} 行 deferred {d} ≠ queue − adjudicated（{}）",
                        q.saturating_sub(a)
                    ));
                }
                if nr > a {
                    violations.push(format!("counts: 第 {line} 行 new_registered {nr} > adjudicated {a}"));
                }
                if !slug.is_empty() && counts_map.insert(slug.to_string(), (q, a, nr, d)).is_some() {
                    violations.push(format!("counts: 第 {line} 行重复 slug “{slug}”"));
                }
            }
        }
    }

    if adj.is_some() && counts.is_some() {
        let adj_slugs: BTreeSet<String> = adj_slug_rows.keys().cloned().collect();
        let counts_slugs: BTreeSet<String> = counts_map.keys().cloned().collect();
        for s in adj_slugs.difference(&counts_slugs) {
            violations.push(format!("counts: 缺 slug “{s}”（adjudication 有而行）"));
        }
        for s in counts_slugs.difference(&adj_slugs) {
            violations.push(format!("counts: 多余 slug “{s}”（adjudication 无行）"));
        }
        for (slug, (queue, a, nr, _d)) in &counts_map {
            let actual_rows = adj_slug_rows.get(slug).copied().unwrap_or(0);
            if actual_rows != *a {
                violations.push(format!(
                    "counts: slug “{slug}” adjudicated {a} ≠ adjudication 行数 {actual_rows}"
                ));
            }
            let actual_reg = adj_slug_registered.get(slug).copied().unwrap_or(0);
            if actual_reg != *nr {
                violations.push(format!(
                    "counts: slug “{slug}” new_registered {nr} ≠ exit=registered 行数 {actual_reg}"
                ));
            }
            let _ = queue;
        }
        let _ = adj_row_count;
    }

    // manifest 草稿
    if let Some(text) = read_clean_text(&manifest_path, "manifest-draft", &mut violations) {
        match serde_json::from_str::<Value>(&text) {
            Ok(v) => {
                if v.get("schema").and_then(Value::as_str) != Some("sep-cn-az-slice-manifest/1") {
                    violations.push("manifest-draft: schema 须为 sep-cn-az-slice-manifest/1".to_string());
                }
                if v.get("slice").and_then(Value::as_str) != Some(dir_name.as_str()) {
                    violations.push(format!("manifest-draft: slice 须为 {dir_name}"));
                }
                let expect = [
                    ("adjudication_rows", adj.as_ref().map_or(0, |(_, r)| r.len() as u64)),
                    ("concepts_rows", concepts.as_ref().map_or(0, |(_, r)| r.len() as u64)),
                    ("persons_rows", persons.as_ref().map_or(0, |(_, r)| r.len() as u64)),
                    ("counts_rows", counts_rows),
                ];
                for (field, want) in expect {
                    let got = v.get(field).and_then(Value::as_u64);
                    if got != Some(want) {
                        violations.push(format!("manifest-draft: {field} 须为 {want}（实际 {got:?}）"));
                    }
                }
                let mut declared: Vec<String> = v
                    .get("slugs")
                    .and_then(Value::as_array)
                    .map(|arr| arr.iter().filter_map(Value::as_str).map(str::to_string).collect())
                    .unwrap_or_default();
                if v.get("slugs").and_then(Value::as_array).is_none() {
                    violations.push("manifest-draft: 缺 slugs 数组".to_string());
                }
                declared.sort();
                let actual: Vec<String> = counts_map.keys().cloned().collect();
                if declared != actual {
                    violations.push(format!(
                        "manifest-draft: slugs 与 counts 不一致（声明 {}，实际 {}）",
                        declared.len(),
                        actual.len()
                    ));
                }
            }
            Err(e) => violations.push(format!("manifest-draft: 非法 JSON：{e}")),
        }
    }

    // 输入队列覆盖（--input 或自动尝试 queue-<N>.tsv）
    let mut input_used: Option<String> = None;
    let input_path = match input_arg {
        Some(raw) => Some(resolve(root, raw)),
        None => dir
            .parent()
            .map(|p| p.join(format!("queue-{suffix}.tsv")))
            .filter(|p| p.is_file()),
    };
    if let Some(path) = input_path {
        if !path.is_file() {
            violations.push(format!("--input 文件不存在：{}", path.display()));
        } else {
            input_used = Some(rel_of(root, &path));
            let bytes = fs::read(&path).ok();
            let text = bytes
                .as_deref()
                .and_then(|b| std::str::from_utf8(b).ok())
                .map(str::to_string);
            match text {
                None => violations.push(format!("输入队列非 UTF-8：{}", path.display())),
                Some(text) => {
                    let mut lines = text.lines();
                    let head = lines.next().unwrap_or("");
                    let heads: Vec<&str> = head.split('\t').collect();
                    let slug_i = heads.iter().position(|h| *h == "slug");
                    let key_i = heads.iter().position(|h| *h == "key");
                    match (slug_i, key_i) {
                        (Some(si), Some(ki)) => {
                            let mut input_keys: BTreeSet<(String, String)> = BTreeSet::new();
                            let mut input_by_slug: BTreeMap<String, u64> = BTreeMap::new();
                            for (i, line) in lines.enumerate() {
                                if line.trim().is_empty() {
                                    continue;
                                }
                                let cols: Vec<&str> = line.split('\t').collect();
                                let slug = cols.get(si).copied().unwrap_or("").trim();
                                let key = cols.get(ki).copied().unwrap_or("").trim();
                                if slug.is_empty() || key.is_empty() {
                                    violations.push(format!("input: 第 {} 行缺 slug／key", i + 2));
                                    continue;
                                }
                                input_keys.insert((slug.to_string(), key.to_string()));
                                *input_by_slug.entry(slug.to_string()).or_default() += 1;
                            }
                            let missing: Vec<_> = input_keys.difference(&adj_keys).collect();
                            let extra: Vec<_> = adj_keys.difference(&input_keys).collect();
                            if !missing.is_empty() {
                                violations.push(format!(
                                    "input: adjudication 缺 {} 个输入键（示例：{}）",
                                    missing.len(),
                                    missing
                                        .iter()
                                        .take(3)
                                        .map(|(s, k)| format!("{s}／{k}"))
                                        .collect::<Vec<_>>()
                                        .join("；")
                                ));
                            }
                            if !extra.is_empty() {
                                violations.push(format!(
                                    "input: adjudication 多 {} 个输入外键（示例：{}）",
                                    extra.len(),
                                    extra
                                        .iter()
                                        .take(3)
                                        .map(|(s, k)| format!("{s}／{k}"))
                                        .collect::<Vec<_>>()
                                        .join("；")
                                ));
                            }
                            for (slug, (q, _a, _nr, _d)) in &counts_map {
                                let actual = input_by_slug.get(slug).copied().unwrap_or(0);
                                if actual != *q {
                                    violations.push(format!("input: slug “{slug}” queue 列 {q} ≠ 队列行数 {actual}"));
                                }
                            }
                        }
                        _ => violations.push("input: 队列 TSV 表头须含 slug 与 key 列".to_string()),
                    }
                }
            }
        }
    } else if input_arg.is_none() {
        warnings.push(format!("未找到默认队列 queue-{suffix}.tsv，跳过 --input 覆盖核验"));
    }

    if violations.is_empty() {
        warnings.push(format!(
            "AZ 切片 {dir_name} 契约校验通过（adjudication {} 行，concepts {} 行，persons {} 行，counts {} 行）",
            adj.as_ref().map_or(0, |(_, r)| r.len()),
            concepts.as_ref().map_or(0, |(_, r)| r.len()),
            persons.as_ref().map_or(0, |(_, r)| r.len()),
            counts_rows
        ));
    }

    let data = json!({
        "dir": rel_of(root, &dir),
        "slice": dir_name,
        "adjudication_rows": adj.as_ref().map_or(0, |(_, r)| r.len()),
        "concepts_rows": concepts.as_ref().map_or(0, |(_, r)| r.len()),
        "persons_rows": persons.as_ref().map_or(0, |(_, r)| r.len()),
        "counts_rows": counts_rows,
        "input": input_used,
        "violations": violations,
        "warnings": warnings,
    });
    finish("slice.verify-az", violations, warnings, data)
}

fn load_para_index(root: &Path, item_id: &str) -> Result<BTreeSet<String>, String> {
    let path = root.join("baseline/xref/align/para-index-nonzh.jsonl");
    let text = fs::read_to_string(&path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    let mut pids = BTreeSet::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value =
            serde_json::from_str(line).map_err(|e| format!("{}:{} 非法 JSON：{e}", path.display(), i + 1))?;
        if v.get("item_id").and_then(Value::as_str) == Some(item_id)
            && let Some(pid) = v.get("p_id").and_then(Value::as_str)
        {
            pids.insert(pid.to_string());
        }
    }
    Ok(pids)
}

fn verify_xref(root: &Path, dir_arg: &str, item_arg: Option<&str>) -> Envelope {
    let dir = resolve(root, dir_arg);
    if !dir.is_dir() {
        return Envelope::new("slice.verify-xref", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT",
            format!("草稿目录不存在：{}", dir.display()),
        )]);
    }
    let mut violations: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    let state_path = dir.join("state.json");
    let state_text = read_clean_text(&state_path, "state.json", &mut violations);
    let state_json: Option<Value> = match &state_text {
        Some(t) => match serde_json::from_str::<Value>(t) {
            Ok(v) => Some(v),
            Err(e) => {
                violations.push(format!("state.json: 非法 JSON：{e}"));
                None
            }
        },
        None => None,
    };

    let item_id = item_arg
        .map(str::to_string)
        .or_else(|| {
            state_json
                .as_ref()
                .and_then(|v| v.get("item_id"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_default();
    if item_id.trim().is_empty() {
        violations.push("无法确定 item_id（传 --item-id 或 state.json 的 item_id）".to_string());
    }

    let pids = if item_id.trim().is_empty() {
        BTreeSet::new()
    } else {
        match load_para_index(root, &item_id) {
            Ok(p) => {
                if p.is_empty() {
                    violations.push(format!(
                        "段落索引 baseline/xref/align/para-index-nonzh.jsonl 无 item_id={item_id} 的记录"
                    ));
                }
                p
            }
            Err(e) => {
                violations.push(e);
                BTreeSet::new()
            }
        }
    };
    let total = pids.len() as u64;

    if let Some(v) = &state_json {
        if v.get("schema").and_then(Value::as_str) != Some("sep-cn-xref-readthrough/2") {
            violations.push("state.json: schema 须为 sep-cn-xref-readthrough/2".to_string());
        }
        if v.get("item_id").and_then(Value::as_str) != Some(item_id.as_str()) {
            violations.push(format!("state.json: item_id 与 {item_id} 不一致"));
        }
        for field in ["slug", "reader", "date"] {
            if v.get(field)
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or("")
                .is_empty()
            {
                violations.push(format!("state.json: {field} 为空"));
            }
        }
        let verdict = v.get("verdict").and_then(Value::as_str).unwrap_or("");
        if !XREF_VERDICTS.contains(&verdict) {
            violations.push(format!("state.json: verdict “{verdict}” 须为 ok／query／changed"));
        }
        if v.get("status").and_then(Value::as_str) != Some("complete") {
            violations.push("state.json: status 须为 complete".to_string());
        }
        let field_u64 = |name: &str| v.get(name).and_then(Value::as_u64);
        let pt = field_u64("paras_total");
        let pr = field_u64("paras_read");
        let it = field_u64("issues_total");
        let iss = field_u64("issues");
        let io = field_u64("issues_open");
        let ic = field_u64("issues_closed");
        if pt != Some(total) {
            violations.push(format!("state.json: paras_total 须等于段落索引 {total}（实际 {pt:?}）"));
        }
        if pr != Some(total) {
            violations.push(format!(
                "state.json: paras_read 须等于 paras_total {total}（实际 {pr:?}）"
            ));
        }
        if iss != it {
            violations.push(format!("state.json: issues（{iss:?}）须等于 issues_total（{it:?}）"));
        }
        match (io, ic, it) {
            (Some(a), Some(b), Some(c)) if a + b != c => violations.push(format!(
                "state.json: issues_open {a} + issues_closed {b} ≠ issues_total {c}"
            )),
            (Some(_), Some(_), Some(_)) => {}
            _ => violations.push("state.json: issues_open／issues_closed／issues_total 须为数字".to_string()),
        }
    }

    let issues_path = dir.join("issues.tsv");
    let issues = parse_tsv(&issues_path, &XREF_ISSUE_HEAD, "issues", &mut violations);
    let mut open_count = 0_u64;
    let mut closed_count = 0_u64;
    let mut issue_rows = 0_u64;
    if let Some((_head, rows)) = &issues {
        issue_rows = rows.len() as u64;
        let mut seen: BTreeSet<(String, String, String)> = BTreeSet::new();
        for (i, row) in rows.iter().enumerate() {
            let line = i + 2;
            let p_id = col(row, 0).trim();
            let ty = col(row, 1).trim();
            let finding = col(row, 2).trim();
            nonempty(&mut violations, "issues", line, "p_id", p_id);
            nonempty(&mut violations, "issues", line, "type", ty);
            nonempty(&mut violations, "issues", line, "finding", finding);
            nonempty(&mut violations, "issues", line, "evidence", col(row, 3));
            nonempty(&mut violations, "issues", line, "suggestion", col(row, 4));
            let status = col(row, 5).trim();
            match status {
                "open" => open_count += 1,
                "closed" => closed_count += 1,
                _ => violations.push(format!("issues: 第 {line} 行 status “{status}” 须为 open／closed")),
            }
            if !p_id.is_empty() && !pids.contains(p_id) {
                violations.push(format!("issues: 第 {line} 行 p_id “{p_id}” 不在段落索引"));
            }
            if !p_id.is_empty()
                && !ty.is_empty()
                && !finding.is_empty()
                && !seen.insert((p_id.to_string(), ty.to_string(), finding.to_string()))
            {
                violations.push(format!("issues: 第 {line} 行重复 (p_id, type, finding)"));
            }
        }
    }
    if let Some(v) = &state_json {
        let it = v.get("issues_total").and_then(Value::as_u64);
        let io = v.get("issues_open").and_then(Value::as_u64);
        let ic = v.get("issues_closed").and_then(Value::as_u64);
        if it != Some(issue_rows) {
            violations.push(format!(
                "state.json: issues_total {it:?} ≠ issues.tsv 行数 {issue_rows}"
            ));
        }
        if io != Some(open_count) {
            violations.push(format!(
                "state.json: issues_open {io:?} ≠ issues.tsv open 行数 {open_count}"
            ));
        }
        if ic != Some(closed_count) {
            violations.push(format!(
                "state.json: issues_closed {ic:?} ≠ issues.tsv closed 行数 {closed_count}"
            ));
        }
    }

    let md_path = dir.join("read-through.md");
    if let Some(text) = read_clean_text(&md_path, "read-through.md", &mut violations) {
        if text.trim().is_empty() {
            violations.push("read-through.md: 内容为空".to_string());
        }
        let mut headings: BTreeSet<String> = BTreeSet::new();
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("### ") {
                let h = rest.trim();
                if !h.is_empty() {
                    headings.insert(h.to_string());
                }
            }
        }
        let missing: Vec<_> = pids.difference(&headings).take(5).cloned().collect();
        let extra: Vec<_> = headings.difference(&pids).take(5).cloned().collect();
        if !pids.is_subset(&headings) {
            violations.push(format!(
                "read-through.md: 缺 {} 个段落标题（示例：{}）",
                pids.difference(&headings).count(),
                missing.join("、")
            ));
        }
        if !headings.is_subset(&pids) {
            violations.push(format!(
                "read-through.md: 多 {} 个索引外段落标题（示例：{}）",
                headings.difference(&pids).count(),
                extra.join("、")
            ));
        }
    }

    if violations.is_empty() {
        warnings.push(format!(
            "XREF 草稿 {item_id} 校验通过（{total} 段，{issue_rows} 条 issues）"
        ));
    }

    let data = json!({
        "dir": rel_of(root, &dir),
        "item_id": item_id,
        "paragraphs": total,
        "issue_rows": issue_rows,
        "issues_open": open_count,
        "issues_closed": closed_count,
        "violations": violations,
        "warnings": warnings,
    });
    finish("slice.verify-xref", violations, warnings, data)
}

#[derive(Debug, Clone)]
struct FileMeta {
    sha256: String,
    bytes: u64,
}

fn sha256_file(path: &Path) -> Result<(String, u64), String> {
    let mut f = fs::File::open(path).map_err(|e| format!("打开 {} 失败：{e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0_u8; 64 * 1024];
    let mut bytes = 0_u64;
    loop {
        let n = f
            .read(&mut buf)
            .map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        bytes += n as u64;
    }
    Ok((crate::hex_lower(hasher.finalize()), bytes))
}

fn walk_protected(abs: &Path, rel: &str, out: &mut BTreeMap<String, FileMeta>, violations: &mut Vec<String>) {
    let rd = match fs::read_dir(abs) {
        Ok(rd) => rd,
        Err(e) => {
            violations.push(format!("读取目录 {} 失败：{e}", abs.display()));
            return;
        }
    };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let child_rel = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        let md = match fs::symlink_metadata(&p) {
            Ok(md) => md,
            Err(e) => {
                violations.push(format!("stat {} 失败：{e}", p.display()));
                continue;
            }
        };
        if md.file_type().is_symlink() {
            match fs::read_link(&p) {
                Ok(t) => {
                    let data = format!("symlink:{t:?}");
                    let sha = crate::hex_lower(Sha256::digest(data.as_bytes()));
                    out.insert(child_rel, FileMeta { sha256: sha, bytes: 0 });
                }
                Err(e) => violations.push(format!("读取符号链接 {} 失败：{e}", p.display())),
            }
        } else if md.is_dir() {
            walk_protected(&p, &child_rel, out, violations);
        } else if md.is_file() {
            match sha256_file(&p) {
                Ok((sha, bytes)) => {
                    out.insert(child_rel, FileMeta { sha256: sha, bytes });
                }
                Err(e) => violations.push(e),
            }
        }
    }
}

fn collect_protected(root: &Path, violations: &mut Vec<String>) -> BTreeMap<String, FileMeta> {
    let mut out = BTreeMap::new();
    for dir in PROTECTED_DIRS {
        let abs = root.join(dir);
        if abs.is_dir() {
            walk_protected(&abs, dir, &mut out, violations);
        }
    }
    out
}

fn git_head(root: &Path) -> Option<String> {
    let out = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn clean_rel(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(s) => out.push(s),
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn protected_rel_for_output(root: &Path, out_abs: &Path) -> Option<String> {
    let rel = if out_abs.is_absolute() {
        match out_abs.strip_prefix(root) {
            Ok(p) => clean_rel(p),
            Err(_) => return None,
        }
    } else {
        clean_rel(out_abs)
    };
    let s = rel.to_string_lossy().replace('\\', "/");
    for d in PROTECTED_DIRS {
        if s == d || s.starts_with(&format!("{d}/")) {
            return Some(s);
        }
    }
    None
}

fn snapshot(root: &Path, out_arg: &str) -> Envelope {
    let out_abs = resolve(root, out_arg);
    if let Some(rel) = protected_rel_for_output(root, &out_abs) {
        return Envelope::new("slice.snapshot", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT",
            format!("快照文件不得写入受保护目录：{rel}"),
        )]);
    }
    let mut violations = Vec::new();
    let files = collect_protected(root, &mut violations);
    if !violations.is_empty() {
        let data = json!({"violations": violations});
        return Envelope::new("slice.snapshot", EXIT_DATA_ERROR)
            .with_data(data.clone())
            .with_errors(vec![Diagnostic::error("E_DATA", "收集受保护目录失败")]);
    }
    let head = git_head(root);
    let total_bytes: u64 = files.values().map(|m| m.bytes).sum();
    let list: Vec<Value> = files
        .iter()
        .map(|(p, m)| json!({"path": p, "sha256": m.sha256, "bytes": m.bytes}))
        .collect();
    let doc = json!({
        "schema": "sep-cn-slice-boundary/1",
        "head": head,
        "dirs": PROTECTED_DIRS,
        "count": files.len(),
        "total_bytes": total_bytes,
        "files": list,
    });
    let text = match serde_json::to_vec_pretty(&doc) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("slice.snapshot", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_DATA", format!("序列化失败：{e}"))]);
        }
    };
    if let Err(e) = write_atomic(&out_abs, &text) {
        return Envelope::new("slice.snapshot", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_IO",
            format!("写快照 {} 失败：{e}", out_abs.display()),
        )]);
    }
    let data = json!({
        "out": rel_of(root, &out_abs),
        "count": files.len(),
        "total_bytes": total_bytes,
        "head": doc.get("head").cloned().unwrap_or(Value::Null),
    });
    finish(
        "slice.snapshot",
        Vec::new(),
        vec![format!(
            "已写入快照 {}（{} 个文件，{} 字节）",
            rel_of(root, &out_abs),
            files.len(),
            total_bytes
        )],
        data,
    )
}

fn load_snapshot(path: &Path) -> Result<BTreeMap<String, String>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("读快照 {} 失败：{e}", path.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("快照非法 JSON：{e}"))?;
    if v.get("schema").and_then(Value::as_str) != Some("sep-cn-slice-boundary/1") {
        return Err("快照 schema 须为 sep-cn-slice-boundary/1".to_string());
    }
    let mut out = BTreeMap::new();
    let arr = v
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| "快照缺 files 数组".to_string())?;
    for item in arr {
        let p = item
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| "快照 files 项缺 path".to_string())?;
        let sha = item
            .get("sha256")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("快照 files[{p}] 缺 sha256"))?;
        out.insert(p.to_string(), sha.to_string());
    }
    let head = v.get("head").and_then(Value::as_str).map(str::to_string);
    // store head separately by encoding into a reserved key? Better return struct:
    // For simplicity, stash as key "\u{0}head" (never a valid path).
    if let Some(h) = head {
        out.insert("\u{0}head".to_string(), h);
    }
    Ok(out)
}

fn audit(root: &Path, snapshot_arg: &str) -> Envelope {
    let snap_path = resolve(root, snapshot_arg);
    if !snap_path.is_file() {
        return Envelope::new("slice.audit", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT",
            format!("快照文件不存在：{}", snap_path.display()),
        )]);
    }
    let snap = match load_snapshot(&snap_path) {
        Ok(s) => s,
        Err(e) => {
            return Envelope::new("slice.audit", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_DATA", e)]);
        }
    };
    let mut violations: Vec<String> = Vec::new();
    let current = collect_protected(root, &mut violations);
    let mut cur_map: BTreeMap<String, String> = BTreeMap::new();
    for (p, m) in &current {
        cur_map.insert(p.clone(), m.sha256.clone());
    }
    let snap_head = snap.get("\u{0}head").cloned();
    let cur_head = git_head(root);
    if let (Some(a), Some(b)) = (&snap_head, &cur_head)
        && a != b
    {
        violations.push(format!("git HEAD 变化：{a} → {b}"));
    }
    let mut added = Vec::new();
    let mut removed = Vec::new();
    let mut changed = Vec::new();
    for (p, sha) in &cur_map {
        match snap.get(p) {
            None => added.push(p.clone()),
            Some(old) if old != sha => changed.push(p.clone()),
            _ => {}
        }
    }
    for p in snap.keys() {
        if p.starts_with('\u{0}') {
            continue;
        }
        if !cur_map.contains_key(p) {
            removed.push(p.clone());
        }
    }
    for p in &added {
        violations.push(format!("受保护目录新增文件：{p}"));
    }
    for p in &removed {
        violations.push(format!("受保护目录删除文件：{p}"));
    }
    for p in &changed {
        violations.push(format!("受保护目录变更文件：{p}"));
    }
    let data = json!({
        "snapshot": rel_of(root, &snap_path),
        "head_before": snap_head,
        "head_now": cur_head,
        "added": added,
        "removed": removed,
        "changed": changed,
        "violations": violations,
    });
    finish("slice.audit", violations, Vec::new(), data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sep-slice-{}-{tag}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(p, content).unwrap();
    }

    fn tbx(root: &Path) {
        let xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<tbx><text><body>\
<conceptEntry id=\"c1\"><descrip type=\"key\">alpha</descrip></conceptEntry>\
<conceptEntry id=\"c2\"><descrip type=\"key\">beta</descrip></conceptEntry>\
</body></text></tbx>\n";
        write(root, "baseline/termbase/terms.tbx", xml);
    }

    fn subject_fields(root: &Path) {
        let j = r#"{"level1":["形而上学与认识论"],"fields":[{"level1":"形而上学与认识论","level2":["形而上学"]}]}"#;
        write(root, "tools/data/subject-fields.json", j);
    }

    fn xref_fixture(tag: &str) -> PathBuf {
        let root = temp_root(tag);
        let item = "pt-x__demo";
        let para = format!(
            "{{\"schema\":\"sep-cn-xref-para/1\",\"item_id\":\"{item}\",\"slug\":\"demo\",\"lang\":\"pt\",\"p_id\":\"demo#pt.p001\",\"order\":1}}\n\
{{\"schema\":\"sep-cn-xref-para/1\",\"item_id\":\"{item}\",\"slug\":\"demo\",\"lang\":\"pt\",\"p_id\":\"demo#pt.p002\",\"order\":2}}\n"
        );
        write(&root, "baseline/xref/align/para-index-nonzh.jsonl", &para);
        let dir = format!("state/xref-readthrough/{item}");
        write(
            &root,
            &format!("{dir}/issues.tsv"),
            "p_id\ttype\tfinding\tevidence\tsuggestion\tstatus\n\
demo#pt.p001\tmeta\t说明误\tev\t改\topen\n",
        );
        write(
            &root,
            &format!("{dir}/read-through.md"),
            "# 通读单\n\n### demo#pt.p001\n**文**：a\n\n### demo#pt.p002\n**文**：b\n",
        );
        write(
            &root,
            &format!("{dir}/state.json"),
            &format!(
                "{{\"schema\":\"sep-cn-xref-readthrough/2\",\"item_id\":\"{item}\",\"slug\":\"demo\",\"reader\":\"agent:t\",\"date\":\"2026-12-31\",\"paras_total\":2,\"paras_read\":2,\"issues_total\":1,\"issues\":1,\"issues_open\":1,\"issues_closed\":0,\"status\":\"complete\",\"verdict\":\"query\",\"notes\":\"\"}}"
            ),
        );
        root
    }

    #[test]
    fn verify_xref_accepts_consistent_draft() {
        let root = xref_fixture("xref-ok");
        let env = verify_xref(&root, "state/xref-readthrough/pt-x__demo", None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn verify_xref_rejects_missing_paragraph_heading() {
        let root = xref_fixture("xref-missing");
        write(
            &root,
            "state/xref-readthrough/pt-x__demo/read-through.md",
            "# 通读单\n\n### demo#pt.p001\n**文**：a\n",
        );
        let env = verify_xref(&root, "state/xref-readthrough/pt-x__demo", None);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn verify_xref_rejects_bad_issue_pid() {
        let root = xref_fixture("xref-badpid");
        write(
            &root,
            "state/xref-readthrough/pt-x__demo/issues.tsv",
            "p_id\ttype\tfinding\tevidence\tsuggestion\tstatus\n\
demo#pt.p999\tmeta\t说明误\tev\t改\topen\n",
        );
        let env = verify_xref(&root, "state/xref-readthrough/pt-x__demo", None);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let _ = fs::remove_dir_all(root);
    }

    fn az_fixture(tag: &str) -> PathBuf {
        let root = temp_root(tag);
        tbx(&root);
        subject_fields(&root);
        write(
            &root,
            "state/b1/queue-1.tsv",
            "slug\tkey\ttype\tfreq\tfiles\tfrom_supplement\tin_main\tstate\tslice\n\
demo\talpha\tterm\t5\t1\t0\t1\tnew\tsq1\n",
        );
        let dir = "state/b1/sq1";
        write(
            &root,
            &format!("{dir}/adjudication-sq1.tsv"),
            "slug\tkey\ttype\tfreq\tgrade\ttranslation\tbasis\texit\n\
demo\talpha\tterm\t5\tA_direct\t阿尔法\t学界通行；首见 demo.md:1\tregistered\n",
        );
        write(
            &root,
            &format!("{dir}/concepts-sq1.tsv"),
            "key\tdefinition\tsubjectField\trelatedConcept\tD_grade\tanchor\n\
alpha\t借以指称第一种基础实体的哲学概念。\t形而上学与认识论.形而上学\t上位：beta\tD1\tdemo\n",
        );
        write(
            &root,
            &format!("{dir}/persons-sq1.tsv"),
            "name\ttranslation\tnationality\tlife\tbasis\tstatus\n",
        );
        write(
            &root,
            &format!("{dir}/counts-sq1.tsv"),
            "slug\tqueue\tadjudicated\tnew_registered\tdeferred\tmissing_concept\tstatus\tevidence\n\
demo\t1\t1\t1\t0\t0\t完成\t入册 1\n",
        );
        write(&root, &format!("{dir}/findings-sq1.md"), "# 发现\n\n无\n");
        write(
            &root,
            &format!("{dir}/manifest-draft-sq1.json"),
            "{\"schema\":\"sep-cn-az-slice-manifest/1\",\"slice\":\"sq1\",\"adjudication_rows\":1,\"concepts_rows\":1,\"persons_rows\":0,\"counts_rows\":1,\"slugs\":[\"demo\"]}",
        );
        root
    }

    #[test]
    fn verify_az_accepts_consistent_slice() {
        let root = az_fixture("az-ok");
        let env = verify_az(&root, "state/b1/sq1", None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn verify_az_rejects_counts_mismatch() {
        let root = az_fixture("az-badcounts");
        write(
            &root,
            "state/b1/sq1/counts-sq1.tsv",
            "slug\tqueue\tadjudicated\tnew_registered\tdeferred\tmissing_concept\tstatus\tevidence\n\
demo\t2\t1\t1\t1\t0\t部分\t入册 1\n",
        );
        let env = verify_az(&root, "state/b1/sq1", None);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn snapshot_and_audit_detect_changes() {
        let root = temp_root("boundary");
        write(&root, "baseline/a.txt", "one");
        let env = snapshot(&root, "state/before.json");
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let env = audit(&root, "state/before.json");
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        write(&root, "baseline/a.txt", "two");
        let env = audit(&root, "state/before.json");
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn snapshot_refuses_protected_output() {
        let root = temp_root("boundary-protected");
        write(&root, "baseline/a.txt", "one");
        let env = snapshot(&root, "baseline/snap.json");
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        let _ = fs::remove_dir_all(root);
    }
}
