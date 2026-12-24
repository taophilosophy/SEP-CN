//! `baseline/xref/` 多语种译本对照归档：查询与门禁（specs/083；ADR-0132）。
//!
//! 只读读取 `sources.json`、`catalog.jsonl` 与 `texts/`；不写回。
//! 准入线见 `baseline/xref/README.md`：admitted 须译者／编者实名＋单位可核，
//! 非机翻、非本项目、可溯源；`pending`／`rejected` 不入参照集。

use clap::Subcommand;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};

const SOURCES_REL: &str = "baseline/xref/sources.json";
const CATALOG_REL: &str = "baseline/xref/catalog.jsonl";
const TEXT_PREFIX: &str = "baseline/xref/texts/";
const SOURCE_SCHEMA: &str = "sep-cn-xref-sources/1";
const ITEM_SCHEMA: &str = "sep-cn-xref-item/1";
const TEXT_SCHEMA: &str = "sep-cn-xref-text/1";
const KNOWN_LANGS: &[&str] = &[
    "ru", "pt", "ja", "fa", "tr", "zh-Hans", "zh-Hant", "fr", "it", "es", "de", "ko", "ar", "pl",
];
const REASONS: &[&str] = &[
    "self_project",
    "machine_translation",
    "ai_translation",
    "no_author",
    "no_affiliation",
    "anonymous",
    "nonacademic",
    "unreachable",
    "copyright",
    "duplicate",
    "outdated_only",
    "other",
];
const SELF_MARKERS: &[&str] = &["taophilosophy/sep-cn", "rivensa/sep-cn", "taophilosophy.github.io"];
/// 逐段问题台账（每条 admitted 一份，可选；有则须与其 `ref-errata` 行闭合）。
const ISSUES_PREFIX: &str = "baseline/xref/eval/issues/";
/// 跨条勘误交接表（Q16）；`status=open` 行须与 issues 台账一一对应。
const REF_ERRATA_REL: &str = "baseline/xref/eval/ref-errata.tsv";
/// 版次原文标准化索引（§13.2／Q10）：`status=OK` 的 `path` 须存在，盘上不得有未登记文件。
const SRC_MANIFEST_REL: &str = "baseline/xref/src/manifest.jsonl";
const SRC_PREFIX: &str = "baseline/xref/src/";
const REFETCH_POLICIES: &[&str] = &["allow", "approval_required", "deny"];
const ISSUE_HEAD: &[&str] = &["p_id", "type", "finding", "evidence", "suggestion", "status"];
const ERRATA_HEAD: &[&str] = &[
    "item_id", "slug", "lang", "p_id", "type", "defect", "basis", "handling", "disposition",
    "handoff", "status", "date",
];

#[derive(Debug, Subcommand)]
pub enum XrefCommand {
    /// 列出条目账（可按 slug／lang／status 过滤）
    List {
        #[arg(long)]
        slug: Option<String>,
        #[arg(long)]
        lang: Option<String>,
        #[arg(long)]
        status: Option<String>,
    },
    /// 查某词条可用的已准入译本
    Lookup { slug: String },
    /// 输出某词条规范化正文（或 --path-only 只给路径）
    Show {
        slug: String,
        #[arg(long)]
        lang: Option<String>,
        #[arg(long)]
        source: Option<String>,
        #[arg(long)]
        path_only: bool,
    },
    /// 校验账实一致（同 `sep check xref`）
    Audit,
}

struct Dataset {
    sources: Vec<Value>,
    items: Vec<Value>,
    violations: Vec<String>,
}

fn text_of<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    Ok(crate::hex_lower(Sha256::digest(&bytes)))
}

fn is_sha256(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_lang(s: &str) -> bool {
    KNOWN_LANGS.contains(&s)
}

fn has_self_marker(s: &str) -> bool {
    let low = s.to_ascii_lowercase();
    SELF_MARKERS.iter().any(|m| low.contains(m))
}

fn join_rel(root: &Path, rel: &str) -> PathBuf {
    root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR))
}

fn load_sources(root: &Path) -> Result<Vec<Value>, String> {
    let path = root.join(SOURCES_REL);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("读 {SOURCES_REL} 失败：{e}"))?;
    let value: Value = serde_json::from_str(&text).map_err(|e| format!("{SOURCES_REL} 非法 JSON：{e}"))?;
    if text_of(&value, "schema") != SOURCE_SCHEMA {
        return Err(format!("{SOURCES_REL} schema 须为 {SOURCE_SCHEMA}"));
    }
    value
        .get("sources")
        .and_then(Value::as_array)
        .cloned()
        .ok_or_else(|| format!("{SOURCES_REL} 缺 sources 数组"))
}

fn load_items(root: &Path) -> Result<Vec<Value>, String> {
    let path = root.join(CATALOG_REL);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("读 {CATALOG_REL} 失败：{e}"))?;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value = serde_json::from_str(line).map_err(|e| format!("{CATALOG_REL}:{} 非法 JSON：{e}", i + 1))?;
        out.push(v);
    }
    Ok(out)
}

fn walk_files(dir: &Path, acc: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            walk_files(&p, acc);
        } else if p.is_file() {
            let s = p.to_string_lossy().replace('\\', "/");
            if let Some(pos) = s.find("baseline/xref/texts/") {
                acc.push(s[pos..].to_string());
            }
        }
    }
}

fn check_persons(v: &Value, item_id: &str, violations: &mut Vec<String>) {
    let Some(arr) = v.get("translator").and_then(Value::as_array) else {
        violations.push(format!("{item_id}: 缺 translator 数组"));
        return;
    };
    if arr.is_empty() {
        violations.push(format!("{item_id}: admitted 须有译者（translator 不得为空）"));
        return;
    }
    for (i, p) in arr.iter().enumerate() {
        if text_of(p, "name").trim().is_empty() {
            violations.push(format!("{item_id}: translator[{i}] 缺 name"));
        }
        if text_of(p, "affiliation").trim().is_empty() {
            violations.push(format!("{item_id}: translator[{i}] 缺 affiliation（Q2 口径）"));
        }
    }
}

/// 读取 TSV（制表符分隔、无引号转义）：返回 (表头, 数据行)。首行 BOM 不得存在（ADR-0121 体例）。
fn read_tsv(path: &Path) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(format!("{}: 首字节为 UTF-8 BOM（须去 BOM）", path.display()));
    }
    let text = String::from_utf8(bytes).map_err(|e| format!("{}: 非 UTF-8：{e}", path.display()))?;
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let head = match lines.next() {
        Some(h) => h.split('\t').map(|s| s.to_string()).collect(),
        None => return Ok((Vec::new(), Vec::new())),
    };
    let rows = lines.map(|l| l.split('\t').map(|s| s.to_string()).collect()).collect();
    Ok((head, rows))
}

fn field<'a>(head: &[String], row: &'a [String], name: &str) -> &'a str {
    head.iter()
        .position(|h| h == name)
        .and_then(|i| row.get(i))
        .map(String::as_str)
        .unwrap_or("")
}

/// §13.4／Q10：`src/manifest.jsonl` 与实际 `src/**/*.jsonl` 双向闭合。
fn audit_src_manifest(root: &Path, violations: &mut Vec<String>) {
    let manifest = root.join(SRC_MANIFEST_REL);
    if !manifest.is_file() {
        violations.push(format!("缺 {SRC_MANIFEST_REL}（§13.2 版次原文索引）"));
        return;
    }
    let Ok(text) = std::fs::read_to_string(&manifest) else {
        violations.push(format!("读 {SRC_MANIFEST_REL} 失败"));
        return;
    };
    let mut listed: BTreeMap<String, String> = BTreeMap::new();
    for (i, line) in text.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        let v: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                violations.push(format!("{SRC_MANIFEST_REL}:{i}: 非法 JSON：{e}"));
                continue;
            }
        };
        let id = text_of(&v, "id");
        let status = text_of(&v, "status");
        let rel = text_of(&v, "path");
        let tag = if id.is_empty() {
            format!("{SRC_MANIFEST_REL}:{i}")
        } else {
            format!("src-manifest:{id}")
        };
        if id.is_empty() {
            violations.push(format!("{tag}: 缺 id"));
        }
        if text_of(&v, "edition").trim().is_empty() {
            violations.push(format!("{tag}: 缺 edition"));
        }
        // 仅 `status=OK` 须有可读文件；其余（HTTP 404／NOPARAS）是显式登记的缺口。
        if status == "OK" {
            if rel.is_empty() {
                violations.push(format!("{tag}: status=OK 须有 path"));
            } else if !rel.starts_with(SRC_PREFIX) {
                violations.push(format!("{tag}: path 须在 {SRC_PREFIX} 下（现 `{rel}`）"));
            } else if !join_rel(root, rel).is_file() {
                violations.push(format!("{tag}: path 指向的文件不存在 `{rel}`"));
            } else {
                listed.insert(rel.to_string(), id.to_string());
            }
        } else if !rel.is_empty() {
            violations.push(format!("{tag}: status={status} 不应有 path（现 `{rel}`）"));
        }
    }
    // 反向：盘上不得有 manifest 未登记的 src 分片（manifest.jsonl 自身除外）。
    let mut files = Vec::new();
    walk_src(&root.join(SRC_PREFIX), &mut files);
    files.sort();
    for f in files {
        if !listed.contains_key(&f) {
            violations.push(format!("孤立 src 分片（manifest 无对应 status=OK 条目）：{f}"));
        }
    }
}

fn walk_src(dir: &Path, acc: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            walk_src(&p, acc);
        } else if p.is_file() {
            let s = p.to_string_lossy().replace('\\', "/");
            if let Some(pos) = s.find(SRC_PREFIX)
                && s.ends_with(".jsonl")
                && !s.ends_with("manifest.jsonl")
            {
                acc.push(s[pos..].to_string());
            }
        }
    }
}

/// §17／Q16 台账闭合：`issues/<item_id>.tsv` 的 `status=open` 行须与 `ref-errata.tsv` 一一对应。
///
/// 键为 `(item_id, p_id, type, finding|defect)`——两份表对同一缺陷用不同列名（`finding` 与
/// `defect`），逐字相等是 Q16「缺陷只登记、不改归档」的可复算证据。
fn audit_errata_pairing(root: &Path, violations: &mut Vec<String>) {
    let issues_dir = root.join(ISSUES_PREFIX);
    let Ok(rd) = std::fs::read_dir(&issues_dir) else {
        return;
    };
    let mut open_issues: BTreeSet<(String, String, String, String)> = BTreeSet::new();
    let mut open_files = 0usize;
    let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.extension().and_then(|e| e.to_str()) != Some("tsv") {
            continue;
        }
        let item = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        open_files += 1;
        let (head, rows) = match read_tsv(&path) {
            Ok(v) => v,
            Err(e) => {
                violations.push(e);
                continue;
            }
        };
        if head != ISSUE_HEAD {
            violations.push(format!(
                "{item}: 表头须为 {}（现 `{}`）",
                ISSUE_HEAD.join("／"),
                head.join("／")
            ));
            continue;
        }
        for (i, row) in rows.iter().enumerate() {
            if field(&head, row, "status") == "open" {
                open_issues.insert((
                    item.clone(),
                    field(&head, row, "p_id").to_string(),
                    field(&head, row, "type").to_string(),
                    field(&head, row, "finding").to_string(),
                ));
            } else if row.len() != head.len() {
                violations.push(format!("{item}: 第 {} 行字段数不符", i + 2));
            }
        }
    }
    let errata = root.join(REF_ERRATA_REL);
    if !errata.is_file() {
        if open_files > 0 {
            violations.push(format!("缺 {REF_ERRATA_REL}（有 {open_files} 份 issues 台账）"));
        }
        return;
    }
    let (head, rows) = match read_tsv(&errata) {
        Ok(v) => v,
        Err(e) => {
            violations.push(e);
            return;
        }
    };
    if head != ERRATA_HEAD {
        violations.push(format!(
            "{REF_ERRATA_REL}: 表头须为 {}（现 `{}`）",
            ERRATA_HEAD.join("／"),
            head.join("／")
        ));
        return;
    }
    let mut open_errata: BTreeSet<(String, String, String, String)> = BTreeSet::new();
    let mut all_errata: BTreeSet<(String, String, String, String)> = BTreeSet::new();
    for (i, row) in rows.iter().enumerate() {
        if row.len() != head.len() {
            violations.push(format!("{REF_ERRATA_REL}: 第 {} 行字段数不符", i + 2));
            continue;
        }
        let key = (
            field(&head, row, "item_id").to_string(),
            field(&head, row, "p_id").to_string(),
            field(&head, row, "type").to_string(),
            field(&head, row, "defect").to_string(),
        );
        all_errata.insert(key.clone());
        if field(&head, row, "status") == "open" {
            open_errata.insert(key);
        }
    }
    // 方向一：issues 的 `open`（本条未修）必须在 ref-errata 有对应行，不论其交接状态——
    // `forwarded` 是交接领先于修复的合法态（如已写入 en-errata 而译本侧仍待改）。
    for k in open_issues.difference(&all_errata) {
        violations.push(format!(
            "issues 台账 open 行未进 ref-errata：{} {} {}（{}）",
            k.0,
            k.1,
            k.2,
            k.3.chars().take(40).collect::<String>()
        ));
    }
    // 方向二：ref-errata 仍标 `open` 的行不得在 issues 台账消失（防静默删项）。
    for k in open_errata.difference(&open_issues) {
        violations.push(format!(
            "ref-errata open 行在 issues 台账无对应：{} {} {}（{}）",
            k.0,
            k.1,
            k.2,
            k.3.chars().take(40).collect::<String>()
        ));
    }
}

fn audit_dataset(root: &Path) -> Dataset {
    let mut violations = Vec::new();
    let sources = match load_sources(root) {
        Ok(s) => s,
        Err(e) => {
            violations.push(e);
            Vec::new()
        }
    };
    let items = match load_items(root) {
        Ok(v) => v,
        Err(e) => {
            violations.push(e);
            Vec::new()
        }
    };

    let mut source_adm: BTreeMap<String, String> = BTreeMap::new();
    let mut source_lang: BTreeMap<String, String> = BTreeMap::new();
    for (i, s) in sources.iter().enumerate() {
        let sid = text_of(s, "id");
        let tag = if sid.is_empty() {
            format!("sources[{i}]")
        } else {
            format!("source:{sid}")
        };
        if sid.is_empty() {
            violations.push(format!("{tag}: 缺 id"));
        } else if source_adm.contains_key(sid) {
            violations.push(format!("{tag}: id 重复"));
        }
        let lang = text_of(s, "lang");
        if !is_lang(lang) {
            violations.push(format!("{tag}: 未知 lang `{lang}`"));
        }
        source_lang.insert(sid.to_string(), lang.to_string());
        let adm = text_of(s, "admission");
        let valid_adm = ["admitted", "pending", "rejected"].contains(&adm);
        if !valid_adm {
            violations.push(format!("{tag}: admission 非法 `{adm}`"));
        }
        for key in ["name", "kind", "url", "host_institution"] {
            if text_of(s, key).trim().is_empty() {
                violations.push(format!("{tag}: 缺 {key}"));
            }
        }
        let perm_status = s
            .get("sep_permission")
            .and_then(|p| p.get("status"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if !["granted", "not_stated"].contains(&perm_status) {
            violations.push(format!(
                "{tag}: sep_permission.status 须为 granted 或 not_stated（现 `{perm_status}`）"
            ));
        }
        if adm == "admitted" {
            if text_of(s, "host_institution").trim().is_empty() {
                violations.push(format!("{tag}: admitted 须有 host_institution"));
            }
            if let Some(ev) = s.get("evidence").and_then(Value::as_array) {
                if ev.is_empty() {
                    violations.push(format!("{tag}: admitted 须有 evidence"));
                }
                for (j, e) in ev.iter().enumerate() {
                    let rel = e.as_str().unwrap_or("");
                    if rel.is_empty() || !join_rel(root, rel).is_file() {
                        violations.push(format!("{tag}: evidence[{j}] 不存在 `{rel}`"));
                    }
                }
            } else {
                violations.push(format!("{tag}: admitted 须有 evidence 数组"));
            }
        }
        if adm == "rejected" {
            let rc = text_of(s, "reason_code");
            if !REASONS.contains(&rc) {
                violations.push(format!("{tag}: rejected 须有合法 reason_code（现 `{rc}`）"));
            }
        }
        if adm == "pending" {
            let rc = text_of(s, "reason_code");
            if !rc.is_empty() && !REASONS.contains(&rc) {
                violations.push(format!("{tag}: pending reason_code 非法 `{rc}`"));
            }
        }
        let self_blob = format!(
            "{} {} {} {} {}",
            sid,
            text_of(s, "name"),
            text_of(s, "url"),
            text_of(s, "host_institution"),
            text_of(s, "notes")
        );
        if has_self_marker(&self_blob) {
            violations.push(format!("{tag}: 含本项目来源标记（必须排除）"));
        }
        source_adm.insert(sid.to_string(), adm.to_string());
    }

    let mut seen_ids = BTreeSet::new();
    let mut admitted_paths: BTreeMap<String, String> = BTreeMap::new();
    for (i, it) in items.iter().enumerate() {
        let id = text_of(it, "id");
        let tag = if id.is_empty() {
            format!("catalog[{i}]")
        } else {
            format!("item:{id}")
        };
        if id.is_empty() {
            violations.push(format!("{tag}: 缺 id"));
        } else if !seen_ids.insert(id.to_string()) {
            violations.push(format!("{tag}: id 重复"));
        }
        if text_of(it, "schema") != ITEM_SCHEMA {
            violations.push(format!("{tag}: schema 须为 {ITEM_SCHEMA}"));
        }
        let sid = text_of(it, "source_id");
        let adm_src = source_adm.get(sid).cloned().unwrap_or_default();
        if adm_src.is_empty() {
            violations.push(format!("{tag}: source_id `{sid}` 不存在于 sources.json"));
        }
        let lang = text_of(it, "lang");
        if !is_lang(lang) {
            violations.push(format!("{tag}: 未知 lang `{lang}`"));
        } else if let Some(sl) = source_lang.get(sid)
            && sl != lang
        {
            violations.push(format!("{tag}: lang `{lang}` 与来源 `{sl}` 不一致"));
        }
        if text_of(it, "slug").trim().is_empty() {
            violations.push(format!("{tag}: 缺 slug"));
        }
        for key in ["title_translated", "title_en", "url", "fetched_at"] {
            if text_of(it, key).trim().is_empty() {
                violations.push(format!("{tag}: 缺 {key}"));
            }
        }
        let adm = text_of(it, "admission");
        if !["admitted", "pending", "rejected"].contains(&adm) {
            violations.push(format!("{tag}: admission 非法 `{adm}`"));
        }
        if adm != "admitted" && !text_of(it, "archive_path").is_empty() {
            violations.push(format!("{tag}: {adm} 条目不得有 archive_path"));
        }
        if adm == "rejected" && !REASONS.contains(&text_of(it, "reason_code")) {
            violations.push(format!("{tag}: rejected 须有合法 reason_code"));
        }
        // §14 防复发：重抓策略对每一状态都须显式（admitted 亦须可判「能否自动重抓」）。
        let policy = text_of(it, "refetch_policy");
        if !REFETCH_POLICIES.contains(&policy) {
            violations.push(format!(
                "{tag}: refetch_policy 须为 allow／approval_required／deny（现 `{policy}`）"
            ));
        }
        let self_blob = format!(
            "{} {} {} {} {}",
            id,
            text_of(it, "url"),
            text_of(it, "publication"),
            text_of(it, "title_translated"),
            text_of(it, "notes")
        );
        if has_self_marker(&self_blob) {
            violations.push(format!("{tag}: 含本项目来源标记（必须排除）"));
        }
        if adm == "admitted" {
            if adm_src != "admitted" {
                violations.push(format!("{tag}: 条目 admitted 但来源状态为 `{adm_src}`"));
            }
            check_persons(it, &tag, &mut violations);
            if text_of(it, "sep_edition").trim().is_empty() {
                violations.push(format!("{tag}: admitted 须有 sep_edition（无则 edition_unknown）"));
            }
            for key in ["raw_sha256", "norm_sha256"] {
                if !is_sha256(text_of(it, key)) {
                    violations.push(format!("{tag}: {key} 须为 64 位十六进制"));
                }
            }
            if text_of(it, "rights_note").trim().is_empty() {
                violations.push(format!("{tag}: admitted 须有 rights_note"));
            }
            if !["A", "B", "C"].contains(&text_of(it, "tier")) {
                violations.push(format!("{tag}: tier 须为 A/B/C"));
            }
            let rel = text_of(it, "archive_path");
            if !rel.starts_with(TEXT_PREFIX) {
                violations.push(format!("{tag}: archive_path 须在 {TEXT_PREFIX} 下（现 `{rel}`）"));
            } else if let Some(prev) = admitted_paths.insert(rel.to_string(), id.to_string()) {
                violations.push(format!("{tag}: archive_path 与 {prev} 重复 `{rel}`"));
            } else {
                let abs = join_rel(root, rel);
                if !abs.is_file() {
                    violations.push(format!("{tag}: 正文文件不存在 `{rel}`"));
                } else {
                    match sha256_file(&abs) {
                        Ok(sha) if sha == text_of(it, "norm_sha256") => {}
                        Ok(sha) => violations.push(format!(
                            "{tag}: norm_sha256 不符（catalog {} / file {}）",
                            text_of(it, "norm_sha256"),
                            sha
                        )),
                        Err(e) => violations.push(format!("{tag}: 读正文失败：{e}")),
                    }
                    if let Ok(text) = std::fs::read_to_string(&abs) {
                        let first = text.lines().next().unwrap_or("");
                        let ok = first.starts_with("<!-- sep-xref: ")
                            && first.ends_with(" -->")
                            && serde_json::from_str::<Value>(
                                first.trim_start_matches("<!-- sep-xref: ").trim_end_matches(" -->"),
                            )
                            .map(|m| text_of(&m, "schema") == TEXT_SCHEMA && text_of(&m, "id") == id)
                            .unwrap_or(false);
                        if !ok {
                            violations.push(format!("{tag}: 正文首行元数据头缺失、非法或 id 不符"));
                        }
                    }
                }
            }
        }
    }

    // 正文文件反向闭合：不得有孤立文件。
    let mut files = Vec::new();
    walk_files(&root.join(TEXT_PREFIX), &mut files);
    files.sort();
    for f in files {
        if !admitted_paths.contains_key(&f) {
            violations.push(format!("孤立正文文件（catalog 无对应 admitted 条目）：{f}"));
        }
    }

    // §12.4：同 slug ＋ 同译者集合不得有两条 admitted（同译者同一译文的重复收录）。
    let mut dup_key: BTreeMap<(String, Vec<String>), String> = BTreeMap::new();
    for it in &items {
        if text_of(it, "admission") != "admitted" {
            continue;
        }
        let mut names: Vec<String> = it
            .get("translator")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|p| text_of(p, "name").trim().to_string())
            .collect();
        names.sort();
        let key = (text_of(it, "slug").to_string(), names);
        if let Some(prev) = dup_key.insert(key.clone(), text_of(it, "id").to_string()) {
            violations.push(format!(
                "duplicate：同 slug＋同译者集合出现两条 admitted（{} 与 {}）",
                prev,
                text_of(it, "id")
            ));
            let _ = key;
        }
    }

    audit_src_manifest(root, &mut violations);
    audit_errata_pairing(root, &mut violations);

    Dataset {
        sources,
        items,
        violations,
    }
}

pub fn run(root: &Path) -> Envelope {
    let ds = audit_dataset(root);
    let mut counts = BTreeMap::new();
    for adm in ["admitted", "pending", "rejected"] {
        let sc = ds.sources.iter().filter(|s| text_of(s, "admission") == adm).count();
        let ic = ds.items.iter().filter(|s| text_of(s, "admission") == adm).count();
        counts.insert(format!("{adm}_sources"), sc);
        counts.insert(format!("{adm}_items"), ic);
    }
    let data = json!({
        "sources": ds.sources.len(),
        "items": ds.items.len(),
        "counts": counts,
        "violations": ds.violations,
        "violations_count": ds.violations.len(),
    });
    if ds.violations.is_empty() {
        Envelope::new("check.xref", EXIT_OK).with_data(data)
    } else {
        let errs: Vec<Diagnostic> = ds
            .violations
            .iter()
            .map(|v| Diagnostic::error("E_XREF", v.clone()))
            .collect();
        Envelope::new("check.xref", EXIT_VIOLATION)
            .with_errors(errs)
            .with_data(data)
    }
}

fn load_or_error(root: &Path, command: &str) -> Result<Dataset, Box<Envelope>> {
    let ds = audit_dataset(root);
    if !ds.violations.is_empty() {
        let errs: Vec<Diagnostic> = ds
            .violations
            .iter()
            .map(|v| Diagnostic::error("E_XREF", v.clone()))
            .collect();
        return Err(Box::new(Envelope::new(command, EXIT_DATA_ERROR).with_errors(errs)));
    }
    Ok(ds)
}

fn item_summary(it: &Value) -> Value {
    let translators: Vec<Value> = it
        .get("translator")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|p| {
            json!({
                "name": text_of(p, "name"),
                "affiliation": text_of(p, "affiliation"),
            })
        })
        .collect();
    json!({
        "id": text_of(it, "id"),
        "slug": text_of(it, "slug"),
        "lang": text_of(it, "lang"),
        "source_id": text_of(it, "source_id"),
        "title_translated": text_of(it, "title_translated"),
        "title_en": text_of(it, "title_en"),
        "translator": translators,
        "sep_edition": text_of(it, "sep_edition"),
        "tier": text_of(it, "tier"),
        "archive_path": text_of(it, "archive_path"),
        "admission": text_of(it, "admission"),
    })
}

pub fn dispatch(command: &crate::Command, root: &Path) -> Envelope {
    let crate::Command::Xref { command } = command else {
        return Envelope::new("internal", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_DOMAIN",
            format!("xref 域收到非本域命令：{command:?}"),
        )]);
    };
    match command {
        XrefCommand::Audit => run(root),
        XrefCommand::List { slug, lang, status } => {
            let ds = match load_or_error(root, "xref.list") {
                Ok(v) => v,
                Err(e) => return *e,
            };
            let rows: Vec<Value> = ds
                .items
                .iter()
                .filter(|it| {
                    slug.as_deref().is_none_or(|s| text_of(it, "slug") == s)
                        && lang.as_deref().is_none_or(|l| text_of(it, "lang") == l)
                        && status.as_deref().is_none_or(|st| text_of(it, "admission") == st)
                })
                .map(item_summary)
                .collect();
            Envelope::new("xref.list", EXIT_OK).with_data(json!({"count": rows.len(), "items": rows}))
        }
        XrefCommand::Lookup { slug } => {
            let ds = match load_or_error(root, "xref.lookup") {
                Ok(v) => v,
                Err(e) => return *e,
            };
            let rows: Vec<Value> = ds
                .items
                .iter()
                .filter(|it| text_of(it, "slug") == slug && text_of(it, "admission") == "admitted")
                .map(item_summary)
                .collect();
            Envelope::new("xref.lookup", EXIT_OK).with_data(json!({
                "slug": slug,
                "count": rows.len(),
                "matches": rows,
            }))
        }
        XrefCommand::Show {
            slug,
            lang,
            source,
            path_only,
        } => {
            let ds = match load_or_error(root, "xref.show") {
                Ok(v) => v,
                Err(e) => return *e,
            };
            let hits: Vec<&Value> = ds
                .items
                .iter()
                .filter(|it| {
                    text_of(it, "slug") == slug
                        && text_of(it, "admission") == "admitted"
                        && lang.as_deref().is_none_or(|l| text_of(it, "lang") == l)
                        && source.as_deref().is_none_or(|s| text_of(it, "source_id") == s)
                })
                .collect();
            match hits.as_slice() {
                [] => Envelope::new("xref.show", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                    "E_XREF_NOT_FOUND",
                    format!("无匹配的 admitted 译本：slug={slug} lang={lang:?} source={source:?}"),
                )]),
                [one] => {
                    let rel = text_of(one, "archive_path");
                    if *path_only {
                        return Envelope::new("xref.show", EXIT_OK).with_data(json!({
                            "id": text_of(one, "id"),
                            "archive_path": rel,
                        }));
                    }
                    match std::fs::read_to_string(join_rel(root, rel)) {
                        Ok(text) => Envelope::new("xref.show", EXIT_OK).with_data(json!({
                            "id": text_of(one, "id"),
                            "slug": slug,
                            "lang": text_of(one, "lang"),
                            "source_id": text_of(one, "source_id"),
                            "sep_edition": text_of(one, "sep_edition"),
                            "archive_path": rel,
                            "text": text,
                        })),
                        Err(e) => Envelope::new("xref.show", EXIT_DATA_ERROR)
                            .with_errors(vec![Diagnostic::error("E_XREF_IO", format!("读 {rel} 失败：{e}"))]),
                    }
                }
                _ => {
                    let ids: Vec<String> = hits.iter().map(|it| text_of(it, "id").to_string()).collect();
                    Envelope::new("xref.show", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                        "E_XREF_AMBIGUOUS",
                        format!("多个匹配，请用 --lang／--source 限定：{}", ids.join("、")),
                    )])
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static N: AtomicUsize = AtomicUsize::new(0);

    fn temp_root(tag: &str) -> PathBuf {
        let n = N.fetch_add(1, Ordering::SeqCst);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sep-xref-{}-{tag}-{n}-{nanos}", std::process::id()));
        std::fs::create_dir_all(dir.join("baseline/xref/texts/pt")).unwrap();
        std::fs::create_dir_all(dir.join("baseline/xref/evidence/pt-demo")).unwrap();
        std::fs::write(dir.join("baseline/xref/evidence/pt-demo/credit.md"), "evidence\n").unwrap();
        let text_rel = "baseline/xref/texts/pt/consciousness--pt-demo.md";
        let body = "<!-- sep-xref: {\"schema\":\"sep-cn-xref-text/1\",\"id\":\"pt-demo__consciousness\"} -->\n\n# Consciência\n";
        std::fs::write(dir.join(text_rel), body).unwrap();
        let norm = crate::hex_lower(Sha256::digest(body.as_bytes()));
        let sources = json!({
            "schema": SOURCE_SCHEMA,
            "sources": [{
                "id": "pt-demo",
                "lang": "pt",
                "name": "demo",
                "kind": "article",
                "url": "https://example.org/demo",
                "host_institution": "Demo University",
                "sep_permission": {"status": "not_stated"},
                "admission": "admitted",
                "evidence": ["baseline/xref/evidence/pt-demo/credit.md"]
            }]
        });
        std::fs::write(dir.join(SOURCES_REL), serde_json::to_string(&sources).unwrap()).unwrap();
        let item = json!({
            "schema": ITEM_SCHEMA,
            "id": "pt-demo__consciousness",
            "source_id": "pt-demo",
            "lang": "pt",
            "slug": "consciousness",
            "title_translated": "Consciência",
            "title_en": "Consciousness",
            "translator": [{"name": "Ana Silva", "affiliation": "Demo University"}],
            "sep_edition": "unknown",
            "url": "https://example.org/demo",
            "fetched_at": "2026-12-22",
            "raw_sha256": "0".repeat(64),
            "norm_sha256": norm,
            "archive_path": text_rel,
            "admission": "admitted",
            "reason_code": "",
            "tier": "C",
            "rights_note": "demo",
            "refetch_policy": "approval_required"
        });
        std::fs::write(
            dir.join(CATALOG_REL),
            format!("{}\n", serde_json::to_string(&item).unwrap()),
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("baseline/xref/src/Winter_2019")).unwrap();
        std::fs::write(
            dir.join("baseline/xref/src/Winter_2019/consciousness.jsonl"),
            "{\"schema\":\"sep-cn-xref-src/1\"}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join(SRC_MANIFEST_REL),
            format!(
                "{}\n",
                serde_json::to_string(&json!({
                    "id": "pt-demo__consciousness",
                    "slug": "consciousness",
                    "edition": "Winter 2019",
                    "status": "OK",
                    "path": "baseline/xref/src/Winter_2019/consciousness.jsonl"
                }))
                .unwrap()
            ),
        )
        .unwrap();
        dir
    }

    #[test]
    fn audit_ok_for_minimal_dataset() {
        let root = temp_root("ok");
        let env = run(&root);
        assert!(env.is_ok(), "violations: {:?}", env.data["violations"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn audit_flags_missing_affiliation() {
        let root = temp_root("noaff");
        let p = root.join(CATALOG_REL);
        let s = std::fs::read_to_string(&p).unwrap().replace("Demo University", "");
        std::fs::write(&p, s).unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn cli_parses_xref_commands() {
        use clap::Parser;
        let cli = crate::Cli::try_parse_from(["sep", "xref", "lookup", "consciousness"]).unwrap();
        assert!(matches!(cli.command, crate::Command::Xref { .. }));
    }

    #[test]
    fn audit_flags_duplicate_admitted() {
        let root = temp_root("dup");
        let p = root.join(CATALOG_REL);
        let line = std::fs::read_to_string(&p).unwrap();
        let mut second: Value = serde_json::from_str(line.trim()).unwrap();
        second["id"] = json!("pt-demo__consciousness-2");
        second["url"] = json!("https://example.org/demo2");
        // 同一成年人 slug＋同译者集合的第二条 admitted 须判重。
        second["slug"] = json!("consciousness");
        let text_rel = "baseline/xref/texts/pt/consciousness--pt-demo-2.md";
        let body = "<!-- sep-xref: {\"schema\":\"sep-cn-xref-text/1\",\"id\":\"pt-demo__consciousness-2\"} -->\n\n# Consciência\n";
        std::fs::write(root.join(text_rel), body).unwrap();
        second["archive_path"] = json!(text_rel);
        second["norm_sha256"] = json!(crate::hex_lower(Sha256::digest(body.as_bytes())));
        let all = format!("{}{}\n", line, serde_json::to_string(&second).unwrap());
        std::fs::write(&p, all).unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "重复 admitted 未被拦下");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn audit_flags_missing_refetch_policy() {
        let root = temp_root("policy");
        let p = root.join(CATALOG_REL);
        let s = std::fs::read_to_string(&p).unwrap().replace(",\"refetch_policy\":\"approval_required\"", "");
        std::fs::write(&p, s).unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "admitted 缺 refetch_policy 未被拦下");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn audit_flags_src_manifest_orphan() {
        let root = temp_root("src");
        std::fs::create_dir_all(root.join("baseline/xref/src/Winter_2019")).unwrap();
        std::fs::write(
            root.join("baseline/xref/src/Winter_2019/concepts.jsonl"),
            "{\"schema\":\"sep-cn-xref-src/1\"}\n",
        )
        .unwrap();
        std::fs::write(
            root.join(SRC_MANIFEST_REL),
            format!(
                "{}\n",
                serde_json::to_string(&json!({
                    "id": "pt-demo__consciousness",
                    "slug": "consciousness",
                    "edition": "Winter 2019",
                    "status": "OK",
                    "path": "baseline/xref/src/Winter_2019/consciousness.jsonl"
                }))
                .unwrap()
            ),
        )
        .unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "manifest 指向缺失文件、盘上孤立文件未被拦下");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn audit_flags_issues_errata_mismatch() {
        let root = temp_root("errata");
        std::fs::create_dir_all(root.join("baseline/xref/eval/issues")).unwrap();
        std::fs::write(
            root.join("baseline/xref/eval/issues/pt-demo__consciousness.tsv"),
            "p_id\ttype\tfinding\tevidence\tsuggestion\tstatus\n\
             consciousness#pt.p001\ttypo\t误字\t-\t-\topen\n",
        )
        .unwrap();
        std::fs::write(
            root.join(REF_ERRATA_REL),
            format!(
                "{}\n",
                ERRATA_HEAD.join("\t")
            ),
        )
        .unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "issues open 行无 ref-errata 对应未被拦下");
        let _ = std::fs::remove_dir_all(&root);
    }
}
