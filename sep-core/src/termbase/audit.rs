//! 两登记册全量逐条审阅（自 `tools/term_audit.py` 迁移，T036／specs/008 US-3）。
//!
//! 对每一行关联查证凭证（`results/queries/<provider>/`），四态判定：
//! 一致／不一致／查无／未查证；另排查依据列的维基来源（ADR-0012 禁令）。
//! 核验器只报告不修改。

use super::coverage::translations;
use super::fold::norm_key_quote;
use crate::checks::terms::registry_rows;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, Envelope};
use regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use unicode_casefold::UnicodeCaseFold;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

static SAFE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^a-z0-9\u{4e00}-\u{9fff}]+").unwrap());
static TOK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[a-z0-9]+").unwrap());
static WIKI_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"维基").unwrap());
static WIKI_EXEMPT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"撤[除原维基措辞引证]{1,6}").unwrap());

const GREEK: &[(&str, &str)] = &[
    ("α", "alpha"),
    ("β", "beta"),
    ("γ", "gamma"),
    ("δ", "delta"),
    ("ε", "epsilon"),
    ("ζ", "zeta"),
    ("η", "eta"),
    ("θ", "theta"),
    ("ι", "iota"),
    ("κ", "kappa"),
    ("λ", "lambda"),
    ("μ", "mu"),
    ("ν", "nu"),
    ("ξ", "xi"),
    ("ο", "omicron"),
    ("π", "pi"),
    ("ρ", "rho"),
    ("σ", "sigma"),
    ("ς", "sigma"),
    ("τ", "tau"),
    ("υ", "upsilon"),
    ("φ", "phi"),
    ("χ", "chi"),
    ("ψ", "psi"),
    ("ω", "omega"),
];

/// 凭证文件名安全键（与 `cnki_query.safe_key` 同式）：希腊字母须音译，
/// 否则 ω-consistency 会被剥成 consistency，与真词凭证同名覆盖。
pub fn safe_key(key: &str) -> String {
    let mut folded: String = key.case_fold().collect();
    for (k, v) in GREEK {
        folded = folded.replace(k, v);
    }
    SAFE_RE
        .replace_all(&folded, "_")
        .chars()
        .take(80)
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

fn fold_tokens(s: &str) -> HashSet<String> {
    let nfd: String = s.nfd().collect();
    let stripped: String = nfd.chars().filter(|c| canonical_combining_class(*c) == 0).collect();
    TOK_RE
        .find_iter(&stripped.case_fold().collect::<String>())
        .map(|m| m.as_str().to_string())
        .map(|w| {
            if w.chars().count() > 3 && w.ends_with('s') {
                w[..w.len() - 1].to_string()
            } else {
                w
            }
        })
        .collect()
}

fn relevant(hit_en: &str, term: &str) -> bool {
    let a = fold_tokens(hit_en);
    let b = fold_tokens(term);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if b.len() == 1 { a == b } else { b.is_subset(&a) }
}

fn relevant_any(hit_en: &str, term: &str) -> bool {
    if !term.contains('/') {
        return relevant(hit_en, term);
    }
    term.split('/')
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .any(|v| relevant(hit_en, v))
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

fn first_truthy<'a>(h: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().filter_map(|k| h.get(*k)).find(|v| truthy(v))
}

fn providers_of(queries_root: &Path) -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(queries_root) else {
        return Vec::new();
    };
    let mut out: Vec<String> = rd
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    out.sort();
    out
}

fn load_record(queries_root: &Path, prov: &str, key: &str) -> Option<Value> {
    let path = queries_root.join(prov).join(format!("{}.json", safe_key(key)));
    if !path.is_file() {
        return None;
    }
    let text = std::fs::read_to_string(&path).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    v.is_object().then_some(v)
}

fn audit_rows(rows: &[crate::checks::terms::Row], label: &str, queries_root: &Path) -> (Vec<Value>, Vec<String>) {
    let providers = providers_of(queries_root);
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let key = norm_key_quote(&row.term);
        let mut cred_keys = vec![key.clone()];
        if row.term.contains('/') {
            for v in row.term.split('/').map(str::trim).filter(|v| !v.is_empty()) {
                let vk = norm_key_quote(v);
                if vk != key && !cred_keys.contains(&vk) {
                    cred_keys.push(vk);
                }
            }
        }
        let mut hits: Vec<Value> = Vec::new();
        let mut used: Vec<String> = Vec::new();
        let mut cred_stats: Vec<Option<String>> = Vec::new();
        for prov in &providers {
            let mut rec = None;
            for ck in &cred_keys {
                if let Some(r) = load_record(queries_root, prov, ck) {
                    rec = Some(r);
                    break;
                }
            }
            let Some(rec) = rec else { continue };
            used.push(prov.clone());
            let status = rec.get("status").and_then(Value::as_str).map(str::to_string);
            cred_stats.push(status.clone());
            if status.as_deref() == Some("ok")
                && let Some(raw) = rec.get("hits").and_then(Value::as_array)
            {
                for h in raw.iter().take(60) {
                    if let Some(en) = h.get("en").and_then(Value::as_str)
                        && !relevant_any(en, &row.term)
                    {
                        continue;
                    }
                    let source = first_truthy(h, &["standard", "code", "subject"])
                        .cloned()
                        .unwrap_or_else(|| Value::String(prov.clone()));
                    hits.push(json!({
                        "provider": prov,
                        "cn": h.get("cn").cloned().unwrap_or(Value::Null),
                        "en": h.get("en").cloned().unwrap_or(Value::Null),
                        "source": source,
                    }));
                }
            }
        }
        let status = if used.is_empty() {
            "未查证"
        } else if cred_stats.iter().any(|s| s.as_deref() == Some("ok")) && !hits.is_empty() {
            let mine = translations(&row.trans);
            let mut theirs: HashSet<String> = HashSet::new();
            for h in &hits {
                let cn = h.get("cn").and_then(Value::as_str).unwrap_or("");
                theirs.extend(translations(cn));
            }
            if mine.intersection(&theirs).next().is_some() {
                "一致"
            } else {
                "不一致"
            }
        } else {
            "查无"
        };
        let mut obj = Map::new();
        obj.insert("table".into(), json!(label));
        obj.insert("line".into(), json!(row.line));
        obj.insert("term".into(), json!(row.term));
        obj.insert("trans".into(), json!(row.trans));
        obj.insert("basis".into(), json!(row.basis));
        obj.insert("status".into(), json!(status));
        obj.insert("hits".into(), Value::Array(hits));
        obj.insert("providers".into(), json!(used));
        if !row.basis.is_empty() && WIKI_RE.is_match(&row.basis) && !WIKI_EXEMPT_RE.is_match(&row.basis) {
            obj.insert("wiki".into(), json!(true));
        }
        out.push(Value::Object(obj));
    }
    (out, providers)
}

fn py_str(v: &Value) -> String {
    match v {
        Value::Null => "None".to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn to_indent1<T: serde::Serialize>(v: &T) -> String {
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    v.serialize(&mut ser).expect("serialize");
    String::from_utf8(buf).expect("utf8")
}

fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "audit".to_string());
    let tmp = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    std::fs::write(&tmp, content).map_err(|e| format!("写临时文件 {} 失败: {e}", tmp.display()))?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("替换 {} 失败: {e}", path.display()));
    }
    let back = std::fs::read_to_string(path).map_err(|e| format!("回读 {} 失败: {e}", path.display()))?;
    if back != content {
        return Err(format!("回读校验失败：{}", path.display()));
    }
    Ok(())
}

fn rel_display(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

pub fn run(
    root: &Path,
    registry: Option<&str>,
    registry2: Option<&str>,
    queries: Option<&str>,
    out: Option<&str>,
    dry_run: bool,
) -> Envelope {
    let reg1: PathBuf = registry.map_or_else(|| root.join("zh/shu-yu-biao.md"), |p| root.join(p));
    let reg2: PathBuf = registry2.map_or_else(|| root.join("zh/ren-ming-biao.md"), |p| root.join(p));
    let queries_root: PathBuf = queries.map_or_else(
        || root.join("specs/008-terminology-campaign/results/queries"),
        |p| root.join(p),
    );
    let out_dir: PathBuf = out.map_or_else(|| root.join("specs/008-terminology-campaign/results"), |p| root.join(p));
    let rows1 = registry_rows(&reg1);
    let rows2 = registry_rows(&reg2);
    let mut results: Vec<Value> = Vec::new();
    let mut providers: Vec<String> = Vec::new();
    if !rows1.is_empty() {
        let (r, p) = audit_rows(&rows1, "术语", &queries_root);
        results.extend(r);
        providers = p;
    }
    if !rows2.is_empty() {
        let (r, p) = audit_rows(&rows2, "人名", &queries_root);
        results.extend(r);
        if !p.is_empty() {
            providers = p;
        }
    }
    let today = crate::task::now_iso()[..10].to_string();
    let mut counts: Map<String, Value> = Map::new();
    for r in &results {
        let s = r["status"].as_str().unwrap_or("").to_string();
        let n = counts.get(&s).and_then(Value::as_u64).unwrap_or(0);
        counts.insert(s, json!(n + 1));
    }
    let wiki_rows = results.iter().filter(|r| r.get("wiki").is_some()).count();
    let mismatch: Vec<&Value> = results.iter().filter(|r| r["status"] == "不一致").collect();
    let mut lines = vec![
        format!("# 术语战役审阅报告 {today}"),
        String::new(),
        format!(
            "基线：术语/人名两登记册全量 {} 行；查证 provider：{}；四态 + 维基排查。",
            results.len(),
            if providers.is_empty() {
                "（无凭证）".to_string()
            } else {
                providers.join("、")
            }
        ),
        String::new(),
        "## 汇总".to_string(),
        String::new(),
        "| 状态 | 行数 |".to_string(),
        "| ---- | ---- |".to_string(),
    ];
    for k in ["一致", "不一致", "查无", "未查证"] {
        lines.push(format!(
            "| {k} | {} |",
            counts.get(k).and_then(Value::as_u64).unwrap_or(0)
        ));
    }
    lines.push(format!("| 维基来源（禁令排查） | {wiki_rows} |"));
    lines.extend([
        String::new(),
        "## 不一致明细（需裁定，只报告不修改）".to_string(),
        String::new(),
        "| 表 | 行 | 原文 | 现行译法 | 源译名（provider:cn） |".to_string(),
        "| ---- | ---- | ---- | ---- | ---- |".to_string(),
    ]);
    for r in mismatch.iter().take(200) {
        let theirs = r["hits"]
            .as_array()
            .map(|hits| {
                hits.iter()
                    .take(6)
                    .map(|h| format!("{}:{}", py_str(&h["provider"]), py_str(&h["cn"])))
                    .collect::<Vec<_>>()
                    .join("；")
            })
            .unwrap_or_default();
        lines.push(format!(
            "| {} | {} | {} | {} | {} |",
            py_str(&r["table"]),
            py_str(&r["line"]),
            py_str(&r["term"]),
            py_str(&r["trans"]),
            theirs
        ));
    }
    lines.extend([
        String::new(),
        "## 维基来源排查（ADR-0012 禁令）".to_string(),
        String::new(),
    ]);
    if wiki_rows > 0 {
        for r in results.iter().filter(|r| r.get("wiki").is_some()) {
            lines.push(format!(
                "* [{} 第 {} 行] {} —— 依据：{}",
                py_str(&r["table"]),
                py_str(&r["line"]),
                py_str(&r["term"]),
                py_str(&r["basis"])
            ));
        }
    } else {
        lines.push("未发现依据列含维基来源的行。".to_string());
    }
    lines.extend([
        String::new(),
        "## 查无（标准库未收录，不作否定证据）".to_string(),
        String::new(),
    ]);
    let none_rows: Vec<&Value> = results.iter().filter(|r| r["status"] == "查无").collect();
    if none_rows.is_empty() {
        lines.push("无。".to_string());
    } else {
        lines.push(
            none_rows
                .iter()
                .map(|r| py_str(&r["term"]))
                .collect::<Vec<_>>()
                .join("；"),
        );
    }
    lines.extend([
        String::new(),
        "## 未查证（待 cnki_query 补跑）".to_string(),
        String::new(),
    ]);
    let unv: Vec<&Value> = results.iter().filter(|r| r["status"] == "未查证").collect();
    if unv.is_empty() {
        lines.push("无。".to_string());
    } else {
        lines.push(
            unv.iter()
                .take(300)
                .map(|r| {
                    format!(
                        "[{} {}] {}",
                        py_str(&r["table"]),
                        py_str(&r["line"]),
                        py_str(&r["term"])
                    )
                })
                .collect::<Vec<_>>()
                .join("；"),
        );
    }
    let md = format!("{}\n", lines.join("\n"));
    let md_path = out_dir.join(format!("audit-{today}.md"));
    let js_path = out_dir.join(format!("audit-{today}.json"));
    let payload = json!({
        "date": today,
        "providers": providers,
        "counts": Value::Object(counts.clone()),
        "results": results,
    });
    // dry-run：只报告不落盘（073-A3.1）；输出路径字段置 null 以保确定性
    if !dry_run {
        if let Err(e) = std::fs::create_dir_all(&out_dir) {
            return Envelope::new("termbase.audit", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_WRITE",
                format!("建目录 {} 失败: {e}", out_dir.display()),
            )]);
        }
        if let Err(e) = write_atomic(&md_path, &md) {
            return Envelope::new("termbase.audit", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_WRITE", e)]);
        }
        if let Err(e) = write_atomic(&js_path, &to_indent1(&payload)) {
            return Envelope::new("termbase.audit", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_WRITE", e)]);
        }
    }
    let mut sorted: Vec<(&String, &Value)> = counts.iter().collect();
    sorted.sort_by_key(|(k, _)| k.as_str());
    let summary = sorted
        .iter()
        .map(|(k, v)| format!("{k}={}", v.as_u64().unwrap_or(0)))
        .collect::<Vec<_>>()
        .join(" ");
    Envelope::new("termbase.audit", EXIT_OK).with_data(json!({
        "rows": results.len(),
        "terms": rows1.len(),
        "persons": rows2.len(),
        "providers": providers,
        "counts": counts,
        "wiki": wiki_rows,
        "summary": summary,
        "out_md": if dry_run { Value::Null } else { json!(rel_display(root, &md_path)) },
        "out_json": if dry_run { Value::Null } else { json!(rel_display(root, &js_path)) },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_key_greek_and_truncation() {
        assert_eq!(safe_key("ω-consistency"), "omega_consistency");
        assert_eq!(safe_key("Ikhwān al-Ṣafāʾ"), "ikhw_n_al_af");
        assert_eq!(safe_key(&"a".repeat(100)), "a".repeat(80));
    }

    #[test]
    fn relevant_tokens() {
        assert!(relevant("aesthetic judgment", "aesthetic judgments"));
        assert!(relevant_any("aesthetic judgment", "aesthetic judgment / taste"));
        assert!(!relevant("Kant's ethics", "aesthetic judgments"));
        assert!(!relevant("", "x"));
    }

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-taudit-{}-{tag}-{nanos}", std::process::id()));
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

    fn row(term: &str, trans: &str, basis: &str, line: usize) -> crate::checks::terms::Row {
        crate::checks::terms::Row {
            term: term.to_string(),
            orig: Some(term.to_string()),
            trans: trans.to_string(),
            first: String::new(),
            basis: basis.to_string(),
            date: "2026-12-01".to_string(),
            line,
        }
    }

    #[test]
    fn fold_tokens_strips_diacritics_and_plural() {
        let t = fold_tokens("Running, Runs; Café");
        assert!(t.contains("run"));
        assert!(t.contains("cafe"));
        assert!(t.contains("running"), "非复数词不截尾：{t:?}");
    }

    #[test]
    fn truthy_and_first_truthy_respect_python_truthiness() {
        assert!(!truthy(&Value::Null));
        assert!(!truthy(&json!(0)));
        assert!(!truthy(&json!("")));
        assert!(!truthy(&json!([])));
        assert!(!truthy(&json!({})));
        assert!(truthy(&json!(1)));
        assert!(truthy(&json!("x")));
        let h = json!({"standard": "", "code": [], "subject": "philosophy"});
        assert_eq!(
            first_truthy(&h, &["standard", "code", "subject"]),
            Some(&json!("philosophy"))
        );
        assert!(first_truthy(&h, &["standard", "code"]).is_none());
    }

    #[test]
    fn audit_rows_four_states_and_wiki_flag() {
        let root = unique("rows");
        // queries 两个 provider：一个 ok 命中一致，一个 ok 命中不一致，一个 error（查无）
        write(
            &root,
            "queries/prov-a/supervenience.json",
            &json!({"status": "ok", "hits": [{"en": "supervenience", "cn": "随附性", "standard": "GB"}]}).to_string(),
        );
        write(
            &root,
            "queries/prov-b/supervenience.json",
            &json!({"status": "ok", "hits": [{"en": "supervenience", "cn": "附随性"}]}).to_string(),
        );
        write(
            &root,
            "queries/prov-a/natural_kind.json",
            &json!({"status": "error"}).to_string(),
        );
        let rows = vec![
            row("supervenience", "随附性", "学界惯例（维基百科）", 2),
            row("natural kind", "自然类", "ADR", 3),
            row("unchecked term", "未查", "ADR", 4),
        ];
        let (out, providers) = audit_rows(&rows, "术语", &root.join("queries"));
        assert_eq!(providers, vec!["prov-a".to_string(), "prov-b".to_string()]);
        assert_eq!(out.len(), 3);
        assert_eq!(out[0]["status"], "一致");
        assert_eq!(out[0]["hits"].as_array().expect("hits").len(), 2);
        assert_eq!(out[0]["wiki"], true);
        assert_eq!(out[1]["status"], "查无");
        assert_eq!(out[2]["status"], "未查证");
        // 不一致：仅 prov-b 命中且译法不同
        write(
            &root,
            "queries/prov-a/supervenience.json",
            &json!({"status": "ok", "hits": []}).to_string(),
        );
        let rows2 = vec![row("supervenience", "随附性", "", 2)];
        let (out2, _) = audit_rows(&rows2, "术语", &root.join("queries"));
        assert_eq!(out2[0]["status"], "不一致");
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_dry_run_does_not_write_and_counts_states() {
        let root = unique("run");
        write(
            &root,
            "zh/shu-yu-biao.md",
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| supervenience | — | 随附性 | a/demo | ADR | 2026-12-01 |\n",
        );
        write(&root, "zh/ren-ming-biao.md", "");
        write(
            &root,
            "specs/008-terminology-campaign/results/queries/prov-a/supervenience.json",
            &json!({"status": "ok", "hits": [{"en": "supervenience", "cn": "随附性"}]}).to_string(),
        );
        let env = run(&root, None, None, None, None, true);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["rows"], 1);
        assert_eq!(env.data["counts"]["一致"], 1);
        assert_eq!(env.data["out_md"], Value::Null);
        let today = crate::task::now_iso()[..10].to_string();
        assert!(
            !root
                .join(format!("specs/008-terminology-campaign/results/audit-{today}.md"))
                .exists()
        );
        // 非 dry-run 落盘
        let env = run(&root, None, None, None, None, false);
        assert!(
            env.data["out_md"]
                .as_str()
                .expect("md")
                .ends_with(&format!("audit-{today}.md"))
        );
        assert!(
            root.join(format!("specs/008-terminology-campaign/results/audit-{today}.md"))
                .is_file()
        );
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_reports_write_failure_as_data_error() {
        let root = unique("writefail");
        write(
            &root,
            "zh/shu-yu-biao.md",
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| supervenience | — | 随附性 | a/demo | ADR | 2026-12-01 |\n",
        );
        write(&root, "zh/ren-ming-biao.md", "");
        // out_dir 指向普通文件，建目录必然失败
        write(&root, "blocked", "not a directory");
        let env = run(&root, None, None, None, Some("blocked"), false);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert_eq!(env.errors[0].code, "E_WRITE");
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn write_atomic_propagates_rename_failure_and_cleans_tmp() {
        let root = unique("atomic");
        std::fs::create_dir_all(&root).expect("mkdir");
        let target = root.join("audit.md");
        std::fs::create_dir_all(&target).expect("target dir");
        let err = write_atomic(&target, "内容").expect_err("rename 到目录应失败");
        assert!(err.contains("替换"), "{err}");
        let tmp = root.join(format!(".audit.md.{}.tmp", std::process::id()));
        assert!(!tmp.exists(), "失败后不得残留临时文件");
        std::fs::remove_dir_all(&root).expect("cleanup");
    }
}
