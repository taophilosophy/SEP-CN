//! 抓取栈（064 R5）。离线解析（T072 黄金面）、dry-run 计数（T070）、
//! 词条包抓取与台账（fetch/entry）、目录快照与漂移、全量并发驱动（fetch/all）。

pub mod all;
pub mod entry;

use crate::parser;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

static HTML_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<h2|<html|<body|<!DOCTYPE").unwrap());

fn read_file(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    Some(String::from_utf8_lossy(&bytes).to_string())
}

static ENTRY_PATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]/([A-Za-z0-9][A-Za-z0-9.\-]*)\.md$").unwrap());
static MD_LINK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\]\(([^)]+)\)").unwrap());

fn slugs_from_md(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in text.lines() {
        let Some(c) = MD_LINK_RE.captures(line) else {
            continue;
        };
        let p = c.get(1).map(|m| m.as_str()).unwrap_or("");
        if let Some(m) = ENTRY_PATH_RE.captures(p) {
            let slug = m[1].to_string();
            if slug.to_lowercase().contains("-see-") {
                continue;
            }
            out.insert(slug);
        }
    }
    out
}

fn norm_authors(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(a)) if a.is_empty() => String::new(),
        Some(other) => other.to_string(),
    }
}

fn drift_report(
    upstream: &Value,
    baseline: &Value,
    summary: &BTreeSet<String>,
    mulu: &BTreeSet<String>,
    suspended: &BTreeSet<String>,
) -> Value {
    let up_items: Vec<&Value> = upstream
        .get("items")
        .and_then(|x| x.as_array())
        .map(|a| a.iter().collect())
        .unwrap_or_default();
    let mut up_sorted = up_items.clone();
    up_sorted.sort_by_key(|it| it.get("slug").and_then(|s| s.as_str()).unwrap_or("").to_string());
    let up_map: std::collections::BTreeMap<String, &Value> = up_sorted
        .iter()
        .filter_map(|it| it.get("slug").and_then(|s| s.as_str()).map(|s| (s.to_string(), *it)))
        .collect();
    let base_map: std::collections::BTreeMap<String, &Value> = baseline
        .get("items")
        .and_then(|x| x.as_array())
        .into_iter()
        .flatten()
        .filter_map(|it| it.get("slug").and_then(|s| s.as_str()).map(|s| (s.to_string(), it)))
        .collect();
    let added: Vec<String> = up_map.keys().filter(|k| !base_map.contains_key(*k)).cloned().collect();
    let removed: Vec<String> = base_map.keys().filter(|k| !up_map.contains_key(*k)).cloned().collect();
    let mut renamed = Vec::new();
    let mut authors_changed = Vec::new();
    for slug in up_map.keys() {
        if let Some(base) = base_map.get(slug) {
            let up = up_map[slug];
            // title 恒为字符串或 null（parser 产出）：缺失/null 归一为空串后按文本比较
            let a = base.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let b = up.get("title").and_then(|v| v.as_str()).unwrap_or("");
            if a != b {
                renamed.push(json!({"slug": slug, "old": base.get("title"), "new": up.get("title")}));
            }
            let aa = norm_authors(base.get("authors"));
            let bb = norm_authors(up.get("authors"));
            if aa != bb {
                authors_changed.push(json!({"slug": slug, "old": base.get("authors"), "new": up.get("authors")}));
            }
        }
    }
    let up_alias: Vec<String> = upstream
        .get("alias_rows")
        .and_then(|x| x.as_array())
        .into_iter()
        .flatten()
        .filter_map(|r| r.get("slug").and_then(|s| s.as_str()).map(|s| s.to_string()))
        .collect();
    let base_alias: Vec<String> = baseline
        .get("alias_rows")
        .and_then(|x| x.as_array())
        .into_iter()
        .flatten()
        .filter_map(|r| r.get("slug").and_then(|s| s.as_str()).map(|s| s.to_string()))
        .collect();
    let up_as: BTreeSet<String> = up_alias.into_iter().collect();
    let base_as: BTreeSet<String> = base_alias.into_iter().collect();
    let alias_added: Vec<String> = up_as.difference(&base_as).cloned().collect();
    let alias_removed: Vec<String> = base_as.difference(&up_as).cloned().collect();
    let up_set: BTreeSet<String> = up_map.keys().cloned().collect();
    let up_missing_summary: Vec<String> = up_set
        .difference(summary)
        .filter(|x| !suspended.contains(*x))
        .cloned()
        .collect();
    let summary_only: Vec<String> = summary
        .difference(&up_set)
        .filter(|x| !suspended.contains(*x))
        .cloned()
        .collect();
    let up_missing_mulu: Vec<String> = up_set
        .difference(mulu)
        .filter(|x| !suspended.contains(*x))
        .cloned()
        .collect();
    let mulu_only: Vec<String> = mulu
        .difference(&up_set)
        .filter(|x| !suspended.contains(*x))
        .cloned()
        .collect();
    let changed = !added.is_empty()
        || !removed.is_empty()
        || !renamed.is_empty()
        || !authors_changed.is_empty()
        || !alias_added.is_empty()
        || !alias_removed.is_empty()
        || !up_missing_summary.is_empty()
        || !summary_only.is_empty()
        || !up_missing_mulu.is_empty()
        || !mulu_only.is_empty();
    json!({
        "generated_at": crate::checks::en_source::utc_now_iso(),
        "upstream": {
            "items": up_items.len(),
            "alias_rows": upstream.get("alias_rows").and_then(|x| x.as_array()).map(|a| a.len()).unwrap_or(0),
            "cluster_mothers": upstream.get("cluster_mothers").and_then(|x| x.as_array()).map(|a| a.len()).unwrap_or(0),
        },
        "catalog": {
            "added": added,
            "removed": removed,
            "renamed": renamed,
            "authors_changed": authors_changed,
            "alias_added": alias_added,
            "alias_removed": alias_removed,
        },
        "local": {
            "upstream_missing_in_summary": up_missing_summary,
            "summary_only_upstream": summary_only,
            "upstream_missing_in_mulu": up_missing_mulu,
            "mulu_only_upstream": mulu_only,
        },
        "suspended": suspended,
        "assembly": Value::Null,
        "changed": changed,
    })
}

fn render_drift_md(rep: &Value) -> String {
    let get = |path: &[&str]| -> Vec<&Value> {
        let mut cur = rep;
        for k in path {
            cur = cur.get(*k).unwrap_or(&Value::Null);
        }
        cur.as_array().map(|a| a.iter().collect()).unwrap_or_default()
    };
    let mut l: Vec<String> = Vec::new();
    l.push("## 上游目录漂移巡检".to_string());
    l.push(String::new());
    l.push(format!(
        "- 生成时间：{}",
        rep.get("generated_at").and_then(|v| v.as_str()).unwrap_or("—")
    ));
    l.push(format!(
        "- 上游快照：{}",
        rep.get("snapshot").and_then(|v| v.as_str()).unwrap_or("—")
    ));
    let up = rep.get("upstream").cloned().unwrap_or(Value::Null);
    l.push(format!(
        "- 上游统计：主条目 {}／别名行 {}／簇母行 {}",
        up.get("items").and_then(|v| v.as_u64()).unwrap_or(0),
        up.get("alias_rows").and_then(|v| v.as_u64()).unwrap_or(0),
        up.get("cluster_mothers").and_then(|v| v.as_u64()).unwrap_or(0),
    ));
    l.push(String::new());

    let sections: [(&str, &str, Vec<&Value>); 10] = [
        ("上游新增条目（待接入 ADD）", "上游新增条目", get(&["catalog", "added"])),
        (
            "上游删除条目（待裁撤 REMOVE）",
            "上游删除条目",
            get(&["catalog", "removed"]),
        ),
        ("上游改名", "上游改名", get(&["catalog", "renamed"])),
        ("作者变更", "作者变更", get(&["catalog", "authors_changed"])),
        ("别名新增", "别名新增", get(&["catalog", "alias_added"])),
        ("别名消失", "别名消失", get(&["catalog", "alias_removed"])),
        (
            "上游有而 SUMMARY 无",
            "上游有而 SUMMARY 无",
            get(&["local", "upstream_missing_in_summary"]),
        ),
        (
            "SUMMARY 有而上游无",
            "SUMMARY 有而上游无",
            get(&["local", "summary_only_upstream"]),
        ),
        (
            "上游有而 mu-lu-s 无",
            "上游有而 mu-lu-s 无",
            get(&["local", "upstream_missing_in_mulu"]),
        ),
        (
            "mu-lu-s 有而上游无",
            "mu-lu-s 有而上游无",
            get(&["local", "mulu_only_upstream"]),
        ),
    ];
    let mut empty_titles: Vec<&str> = Vec::new();
    for (title, short, rows) in sections {
        if rows.is_empty() {
            empty_titles.push(short);
            continue;
        }
        l.push(format!("### {title}（{}）", rows.len()));
        for r in rows.iter().take(50) {
            let line = match r {
                Value::String(s) => s.clone(),
                other => serde_json::to_string(other).unwrap_or_default(),
            };
            l.push(format!("- {line}"));
        }
        if rows.len() > 50 {
            l.push(format!("- …… 余 {} 条，见 JSON 报告", rows.len() - 50));
        }
        l.push(String::new());
    }
    if !empty_titles.is_empty() {
        l.push(format!(
            "其余 {} 项均无差异：{}",
            empty_titles.len(),
            empty_titles.join("、")
        ));
        l.push(String::new());
    }
    if let Some(susp) = rep.get("suspended").and_then(|v| v.as_array())
        && !susp.is_empty()
    {
        let names: Vec<&str> = susp.iter().filter_map(|v| v.as_str()).collect();
        l.push(format!("（已挂起不计：{}）", names.join("、")));
        l.push(String::new());
    }
    if let Some(a) = rep.get("assembly").and_then(|v| v.as_object()) {
        l.push("### 装配核验（B3.2）".to_string());
        l.push(format!(
            "- 结果：{}",
            if a.get("ok").and_then(|v| v.as_bool()).unwrap_or(false) {
                "全等"
            } else {
                "不等/失败"
            }
        ));
        if let Some(n) = a.get("residual_count").filter(|v| !v.is_null()) {
            l.push(format!("- 残差池：{n} 条（A5 准入四类之外即格式层漂移）"));
        }
        if let Some(err) = a.get("error").and_then(|v| v.as_str()) {
            l.push(format!("- 错误：{err}"));
        }
        l.push(String::new());
    }
    l.push("### 处置路线（specs/054 §3 单向波纹）".to_string());
    l.push("1. `sep fetch catalog`（落快照＋重写 baseline/catalog.json＋与上次快照 diff）".to_string());
    l.push("2. `sep catalog summary-report`（裁决表 ADD/REMOVE/RENAME）".to_string());
    l.push("3. 人工裁定中文标题与归类 → `sep catalog summary-add`／`summary-rename`／`summary-remove`".to_string());
    l.push("4. `sep catalog rebuild --build`（池随快照重冻）→ `--check` 全等".to_string());
    l.push("5. `sep check catalog-network --gate` 四门全绿".to_string());
    l.push(String::new());
    l.join("\n")
}

/// 写报告文件：先建父目录，同目录临时文件＋重命名；失败显式返回（D-20）。
fn write_report_file(path: &str, text: &str) -> Result<(), String> {
    let path = Path::new(path);
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(dir).map_err(|e| format!("建报告目录 {} 失败：{e}", dir.display()))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    if let Err(e) = fs::write(&tmp, text) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("写报告临时文件 {} 失败：{e}", tmp.display()));
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("替换报告 {} 失败：{e}", path.display()));
    }
    Ok(())
}

pub fn catalog_drift(
    root: &Path,
    latest: bool,
    fetched: Option<&str>,
    assembly: bool,
    json_out: Option<&str>,
    md: Option<&str>,
) -> Envelope {
    let mut targets: Vec<String> = Vec::new();
    if let Some(f) = fetched {
        targets.push(f.to_string());
    } else if latest && let Ok(entries) = fs::read_dir(root.join("html").join("_catalog")) {
        let mut snaps: Vec<String> = entries
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.ends_with("-contents.html"))
            .collect();
        snaps.sort();
        if let Some(last) = snaps.last() {
            targets.push(format!("html/_catalog/{last}"));
        }
    }
    if targets.is_empty() {
        return Envelope::new("fetch.drift", 2)
            .with_errors(vec![Diagnostic::error("E_INPUT", "需 --fetched <路径> 或 --latest")]);
    }
    let snap = &targets[0];
    let p = if Path::new(snap).is_absolute() {
        std::path::PathBuf::from(snap)
    } else {
        root.join(snap)
    };
    let Some(text) = read_file(&p) else {
        return Envelope::new("fetch.drift", 2)
            .with_errors(vec![Diagnostic::error("E_INPUT", format!("快照不存在：{snap}"))]);
    };
    let upstream = parser::parse_catalog_full(&text);
    let Some(baseline) = load_json(&root.join("baseline").join("catalog.json")) else {
        return Envelope::new("fetch.drift", 2)
            .with_errors(vec![Diagnostic::error("E_INPUT", "baseline/catalog.json 不可读")]);
    };
    let summary = read_file(&root.join("zh").join("SUMMARY.md"))
        .map(|t| slugs_from_md(&t))
        .unwrap_or_default();
    let mulu = read_file(&root.join("zh").join("mu-lu-s.md"))
        .map(|t| slugs_from_md(&t))
        .unwrap_or_default();
    let mut suspended = BTreeSet::new();
    if let Some(vd) = load_json(
        &root
            .join("specs")
            .join("001-sep-sync-pipeline")
            .join("catalog-verdict.json"),
    ) {
        for r in vd.get("remove").and_then(|x| x.as_array()).into_iter().flatten() {
            if let Some(p) = r.get("path").and_then(|x| x.as_str()) {
                let base = p.rsplit('/').next().unwrap_or(p);
                let stem = base.rsplit('.').next().unwrap_or(base);
                suspended.insert(stem.to_string());
            }
        }
    }
    let mut rep = drift_report(&upstream, &baseline, &summary, &mulu, &suspended);
    rep["snapshot"] = json!(
        p.file_name()
            .map(|x| x.to_string_lossy().to_string())
            .unwrap_or_default()
    );
    if assembly {
        let snap_name = p.file_name().map_or("", |x| x.to_str().unwrap_or("")).to_string();
        rep["assembly"] = assembly_check(root, &snap_name);
        // 装配核验不等同于目录漂移：显式置 changed，避免"目录全等但链路坏"漏报。
        if !rep["assembly"]["ok"].as_bool().unwrap_or(false) {
            rep["changed"] = json!(true);
        }
    }
    if let Some(path) = json_out {
        let text = match serde_json::to_string_pretty(&rep) {
            Ok(t) => t,
            Err(e) => {
                return Envelope::new("fetch.drift", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_WRITE", format!("序列化漂移报告失败：{e}"))]);
            }
        };
        if let Err(e) = write_report_file(path, &format!("{text}\n")) {
            return Envelope::new("fetch.drift", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_WRITE", e)]);
        }
    }
    if let Some(path) = md
        && let Err(e) = write_report_file(path, &format!("{}\n", render_drift_md(&rep)))
    {
        return Envelope::new("fetch.drift", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_WRITE", e)]);
    }
    let changed = rep.get("changed").and_then(|x| x.as_bool()).unwrap_or(false);
    Envelope::new("fetch.drift", if changed { 1 } else { 0 }).with_data(rep)
}

/// B3.2 装配核验：用本次快照现场 build 骨架／残差／账，再做 sha256 全等。
fn assembly_check(root: &Path, snap_name: &str) -> Value {
    let stamp = format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let dir = std::env::temp_dir().join(format!("catalog-assembly-{stamp}"));
    let _ = fs::create_dir_all(&dir);
    let skel = dir.join("skeleton.json");
    let resid = dir.join("residual.json");
    let acc = dir.join("account.json");
    let to_s = |p: &Path| p.to_string_lossy().to_string();
    let result = (|| -> Value {
        let b = crate::rebuild_catalog::build(root, Some(snap_name), Some(&to_s(&skel)), Some(&to_s(&resid)));
        if b.exit_code != 0 {
            return json!({"ok": false, "error": "build 失败（残差超出 A5 准入谓词或对齐失败）"});
        }
        let a = crate::rebuild_catalog::build_catalog_ledger(root, Some(snap_name), Some(&to_s(&acc)));
        if a.exit_code != 0 {
            return json!({"ok": false, "error": "build-account 失败"});
        }
        let c = crate::rebuild_catalog::check_paths(
            root,
            Some(snap_name),
            Some(&to_s(&acc)),
            Some(&to_s(&skel)),
            Some(&to_s(&resid)),
        );
        let d = &c.data;
        json!({
            "ok": d.get("equal").and_then(|x| x.as_bool()).unwrap_or(false),
            "residual_count": d.get("residual_used"),
            "sha_rebuilt": d.get("sha_rebuilt"),
            "sha_snapshot": d.get("sha_snapshot"),
            "error": d.get("error"),
        })
    })();
    for p in [&skel, &resid, &acc] {
        let _ = fs::remove_file(p);
    }
    let _ = fs::remove_dir(&dir);
    result
}

/// 上游目录解析规模护栏（D-02）：空壳页／改版页解析结果不得覆盖单源基线。
/// 当前基线 items=1877、alias_rows=653，阈值留出宽余量。
const MIN_CATALOG_ITEMS: usize = 1500;
const MIN_CATALOG_ALIASES: usize = 500;

fn catalog_parse_guard(items: usize, alias_rows: usize) -> Result<(), String> {
    if items < MIN_CATALOG_ITEMS {
        return Err(format!(
            "上游目录解析结果异常：items {items} 低于护栏 {MIN_CATALOG_ITEMS}，拒绝覆盖 baseline/catalog.json"
        ));
    }
    if alias_rows < MIN_CATALOG_ALIASES {
        return Err(format!(
            "上游目录解析结果异常：alias_rows {alias_rows} 低于护栏 {MIN_CATALOG_ALIASES}，拒绝覆盖 baseline/catalog.json"
        ));
    }
    Ok(())
}

/// 旧基线必须可读、可解析且含 `items` 数组；缺失／损坏一律拒绝写回，
/// 避免静默丢失 `items[].bundle`（D-02）。返回解析值与原文供备份。
fn load_catalog_baseline(path: &Path) -> Result<(Value, String), String> {
    let text = fs::read_to_string(path).map_err(|e| format!("baseline/catalog.json 不可读，拒绝写回：{e}"))?;
    let value: Value =
        serde_json::from_str(&text).map_err(|e| format!("baseline/catalog.json 不可解析，拒绝写回：{e}"))?;
    if value.get("items").and_then(|x| x.as_array()).is_none() {
        return Err("baseline/catalog.json 缺少 items 数组，拒绝写回".to_string());
    }
    Ok((value, text))
}

/// 先备份上一版（`catalog.json.bak`，git 忽略），再临时文件＋原子替换＋读回校验；
/// 任何一步失败都返回 Err，由调用方显式报告失败（D-02）。
fn write_catalog_baseline(path: &Path, old_text: &str, catalog: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(catalog).map_err(|e| format!("序列化 catalog 失败：{e}"))?;
    let backup = path.with_extension("json.bak");
    let backup_tmp = path.with_extension("json.bak.tmp");
    if let Err(e) = fs::write(&backup_tmp, old_text) {
        let _ = fs::remove_file(&backup_tmp);
        return Err(format!("写旧基线备份临时文件失败：{e}"));
    }
    if let Err(e) = fs::rename(&backup_tmp, &backup) {
        let _ = fs::remove_file(&backup_tmp);
        return Err(format!("写旧基线备份失败：{e}"));
    }
    let tmp = path.with_extension("json.tmp");
    if let Err(e) = fs::write(&tmp, &text) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("写临时文件失败：{e}"));
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("替换 baseline/catalog.json 失败：{e}"));
    }
    let readback = fs::read_to_string(path).map_err(|e| format!("读回 baseline/catalog.json 失败：{e}"))?;
    if readback != text {
        return Err("baseline/catalog.json 写入后读回不一致".to_string());
    }
    Ok(())
}

/// 目录重抓时保留上一版 `items[].bundle`：`parse_catalog_full` 只解析官方目录，
/// 不含包内文件清单；`bundle` 是 ADR-0112 的唯一正本，不能因一次目录抓取丢失。
fn preserve_bundles(old: Option<&Value>, items: &mut [Value]) {
    let Some(old_items) = old.and_then(|c| c.get("items")).and_then(|x| x.as_array()) else {
        return;
    };
    let map: std::collections::HashMap<&str, &Value> = old_items
        .iter()
        .filter_map(|i| i.get("slug").and_then(|s| s.as_str()).map(|s| (s, i)))
        .collect();
    for it in items.iter_mut() {
        if it.get("bundle").is_some_and(|b| !b.is_null()) {
            continue;
        }
        let Some(slug) = it.get("slug").and_then(|s| s.as_str()) else {
            continue;
        };
        if let Some(bundle) = map.get(slug).and_then(|o| o.get("bundle")) {
            it["bundle"] = bundle.clone();
        }
    }
}

pub fn fetch_catalog_live(root: &Path, snapshot_only: bool) -> Envelope {
    let ts = crate::checks::en_source::utc_now_iso().replace([':', '-'], "");
    let rel = format!("html/_catalog/{ts}-contents.html");
    let raw_path = root.join(&rel);
    if let Some(parent) = raw_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let (status, data) = match crate::http::get(
        root,
        &format!("{}/contents.html", crate::http::BASE),
        Some(&raw_path),
        3,
    ) {
        Ok(x) => x,
        Err(e) => {
            return Envelope::new("fetch.catalog", 1).with_errors(vec![Diagnostic::error("E_FETCH", e.to_string())]);
        }
    };
    if status != 200 {
        return Envelope::new("fetch.catalog", 1).with_errors(vec![Diagnostic::error(
            "E_FETCH",
            format!("contents.html HTTP {status}"),
        )]);
    }
    let fetched_at = crate::checks::en_source::utc_now_iso();
    let text = String::from_utf8_lossy(&data).to_string();
    let full = parser::parse_catalog_full(&text);
    let mut items: Vec<Value> = full
        .get("items")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    items.sort_by_key(|it| it.get("slug").and_then(|s| s.as_str()).unwrap_or("").to_string());
    let mut alias_rows: Vec<Value> = full
        .get("alias_rows")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    alias_rows.sort_by_key(|r| r.get("doc_order").and_then(|x| x.as_u64()).unwrap_or(0));
    let mut mothers: Vec<Value> = full
        .get("cluster_mothers")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    mothers.sort_by_key(|r| r.get("doc_order").and_then(|x| x.as_u64()).unwrap_or(0));
    if snapshot_only {
        return Envelope::new("fetch.catalog", EXIT_OK).with_data(json!({
            "fetched_at": fetched_at,
            "snapshot": format!("html/_catalog/{}", raw_path.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default()),
            "entries": items.len(),
            "alias_rows": alias_rows.len(),
            "cluster_mothers": mothers.len(),
            "snapshot_only": true,
        }));
    }
    if let Err(e) = catalog_parse_guard(items.len(), alias_rows.len()) {
        return Envelope::new("fetch.catalog", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_CATALOG", e)]);
    }
    let bpath = root.join("baseline").join("catalog.json");
    let old_text = match load_catalog_baseline(&bpath) {
        Ok((old, old_text)) => {
            preserve_bundles(Some(&old), &mut items);
            old_text
        }
        Err(e) => {
            return Envelope::new("fetch.catalog", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_CATALOG", e)]);
        }
    };
    let catalog = json!({
        "fetched_at": fetched_at,
        "source": format!("html/_catalog/{}", raw_path.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default()),
        "items": items,
        "alias_rows": alias_rows,
        "cluster_mothers": mothers,
    });
    if let Err(e) = write_catalog_baseline(&bpath, &old_text, &catalog) {
        return Envelope::new("fetch.catalog", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_WRITE", e)]);
    }
    // 与上一份快照 diff
    let mut diff = json!({"added": [], "removed": [], "renamed": [], "alias_changed": []});
    let cur_name = raw_path
        .file_name()
        .map(|x| x.to_string_lossy().to_string())
        .unwrap_or_default();
    if let Ok(entries) = fs::read_dir(root.join("html").join("_catalog")) {
        let mut snaps: Vec<String> = entries
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.ends_with("-contents.html") && *n != cur_name)
            .collect();
        snaps.sort();
        if let Some(prev_name) = snaps.last()
            && let Some(prev_text) = read_file(&root.join("html").join("_catalog").join(prev_name))
        {
            let prev = parser::parse_catalog(&prev_text);
            let prev_map: std::collections::BTreeMap<String, Value> = prev
                .iter()
                .filter_map(|i| {
                    i.get("slug")
                        .and_then(|s| s.as_str())
                        .map(|s| (s.to_string(), i.clone()))
                })
                .collect();
            let cur_items = catalog
                .get("items")
                .and_then(|x| x.as_array())
                .cloned()
                .unwrap_or_default();
            let cur_map: std::collections::BTreeMap<String, Value> = cur_items
                .iter()
                .filter_map(|i| {
                    i.get("slug")
                        .and_then(|s| s.as_str())
                        .map(|s| (s.to_string(), i.clone()))
                })
                .collect();
            let added: Vec<String> = cur_map.keys().filter(|k| !prev_map.contains_key(*k)).cloned().collect();
            let removed: Vec<String> = prev_map.keys().filter(|k| !cur_map.contains_key(*k)).cloned().collect();
            let mut renamed = Vec::new();
            let mut alias_changed = Vec::new();
            for slug in cur_map.keys() {
                if let Some(p) = prev_map.get(slug) {
                    let c = &cur_map[slug];
                    if p.get("title") != c.get("title") {
                        renamed.push(json!({"slug": slug, "old": p.get("title"), "new": c.get("title")}));
                    }
                    let pa = p.get("alias_of").is_some_and(|x| !x.is_null());
                    let ca = c.get("alias_of").is_some_and(|x| !x.is_null());
                    if pa != ca {
                        alias_changed.push(slug);
                    }
                }
            }
            diff = json!({"added": added, "removed": removed, "renamed": renamed, "alias_changed": alias_changed});
        }
    }
    Envelope::new("fetch.catalog", EXIT_OK).with_data(json!({
        "fetched_at": catalog.get("fetched_at"),
        "entries": catalog.get("items").and_then(|x| x.as_array()).map(|a| a.len()).unwrap_or(0),
        "aliases": catalog.get("alias_rows").and_then(|x| x.as_array()).map(|a| a.len()).unwrap_or(0),
        "raw": raw_path.to_string_lossy(),
        "reparse": false,
        "new_vs_baseline": diff,
    }))
}

fn referenced_assets(root: &Path, slug: &str) -> BTreeSet<String> {
    let d = root.join("html").join(slug);
    let mut refs = BTreeSet::new();
    let Ok(entries) = fs::read_dir(&d) else {
        return refs;
    };
    let mut files: Vec<_> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "html"))
        .collect();
    files.sort();
    for path in files {
        let Some(txt) = read_file(&path) else {
            continue;
        };
        if !HTML_RE.is_match(&txt) {
            continue;
        }
        for src in parser::package_asset_refs(&txt) {
            refs.insert(src);
        }
    }
    refs
}

const MAX_AUDIT_ROUNDS: usize = 64;

fn audit_slug<F>(root: &Path, slug: &str, d: &Path, no_fix: bool, fetch: &F) -> (Value, i32)
where
    F: Fn(&str) -> Result<(u16, Vec<u8>), String>,
{
    let refs = referenced_assets(root, slug);
    let initial_missing: Vec<String> = refs.iter().filter(|r| !d.join(r.as_str()).is_file()).cloned().collect();
    if no_fix {
        let fetchable: Vec<Value> = initial_missing
            .iter()
            .map(|r| json!({"asset": r, "http": Value::Null}))
            .collect();
        let rc = if fetchable.is_empty() { 0 } else { 1 };
        return (
            json!({
                "slug": slug,
                "assets": refs.len(),
                "fixed": [],
                "missing_default": [],
                "missing_fetchable": fetchable,
            }),
            rc,
        );
    }
    let base = crate::fetch::entry::entry_base(slug, None);
    let mut fixed: Vec<String> = Vec::new();
    let mut missing_default: Vec<String> = Vec::new();
    let mut missing_fetchable: Vec<Value> = Vec::new();
    let mut attempted: HashSet<String> = HashSet::new();
    let mut converged = false;
    for _ in 0..MAX_AUDIT_ROUNDS {
        let pending: Vec<String> = referenced_assets(root, slug)
            .into_iter()
            .filter(|r| !d.join(r.as_str()).is_file())
            .filter(|r| attempted.insert(r.clone()))
            .collect();
        if pending.is_empty() {
            converged = true;
            break;
        }
        for asset in pending {
            let Some(path) = crate::fetch::entry::safe_join(d, &asset) else {
                missing_fetchable.push(json!({"asset": asset, "http": Value::Null, "error": "非法资产名"}));
                continue;
            };
            match fetch(&format!("{base}{asset}")) {
                Ok((200, body)) => match crate::fetch::entry::write_atomic_bytes(&path, &body) {
                    Ok(()) => fixed.push(asset),
                    Err(e) => {
                        let result = json!({
                            "slug": slug,
                            "assets": referenced_assets(root, slug).len(),
                            "fixed": fixed,
                            "missing_default": missing_default,
                            "missing_fetchable": missing_fetchable,
                            "error": format!("写 {asset} 失败：{e}"),
                        });
                        return (result, 2);
                    }
                },
                Ok((404, _)) => missing_default.push(asset),
                Ok((status, _)) => missing_fetchable.push(json!({"asset": asset, "http": status})),
                Err(e) => missing_fetchable.push(json!({"asset": asset, "http": Value::Null, "error": e})),
            }
        }
    }
    let leftover: Vec<String> = if converged {
        Vec::new()
    } else {
        referenced_assets(root, slug)
            .into_iter()
            .filter(|r| !d.join(r.as_str()).is_file() && !attempted.contains(r))
            .collect()
    };
    let mut result = json!({
        "slug": slug,
        "assets": referenced_assets(root, slug).len(),
        "fixed": fixed,
        "missing_default": missing_default,
        "missing_fetchable": missing_fetchable,
    });
    let mut rc = if result["missing_fetchable"].as_array().is_some_and(|a| !a.is_empty()) {
        1
    } else {
        0
    };
    if !leftover.is_empty() {
        result["error"] = json!(format!(
            "闭包补抓超过迭代上限 {MAX_AUDIT_ROUNDS} 轮，仍有缺件：{}",
            leftover.join(", ")
        ));
        rc = 2;
    }
    (result, rc)
}

pub fn fetch_audit(root: &Path, slugs: &[String], all: bool, no_fix: bool) -> Envelope {
    let fetch = |url: &str| crate::http::get(root, url, None, 3).map_err(|e| e.to_string());
    fetch_audit_with(root, slugs, all, no_fix, &fetch)
}

fn fetch_audit_with<F>(root: &Path, slugs: &[String], all: bool, no_fix: bool, fetch: &F) -> Envelope
where
    F: Fn(&str) -> Result<(u16, Vec<u8>), String>,
{
    let mut targets: Vec<String> = if !slugs.is_empty() {
        slugs.to_vec()
    } else if all {
        let Some(base) = load_json(&root.join("baseline").join("entries.json")) else {
            return Envelope::new("fetch.audit", 2)
                .with_errors(vec![Diagnostic::error("E_INPUT", "baseline/entries.json 不可读")]);
        };
        base.get("entries")
            .and_then(|x| x.as_array())
            .into_iter()
            .flatten()
            .filter_map(|r| r.get("slug").and_then(|s| s.as_str()).map(|s| s.to_string()))
            .collect()
    } else {
        Vec::new()
    };
    if targets.is_empty() {
        return Envelope::new("fetch.audit", 2)
            .with_errors(vec![Diagnostic::error("E_INPUT", "用法: <slug>... | --all [--no-fix]")]);
    }
    let mut results: Vec<Value> = Vec::new();
    let mut code = 0;
    for slug in targets.drain(..) {
        if !crate::slug::is_valid(&slug) {
            results.push(json!({"slug": slug, "error": format!("非法 slug: {slug:?}")}));
            code = code.max(2);
            continue;
        }
        let d = root.join("html").join(&slug);
        if !d.is_dir() {
            results.push(json!({"slug": slug, "error": format!("html/{slug} 不存在")}));
            code = code.max(2);
            continue;
        }
        let (result, rc) = audit_slug(root, &slug, &d, no_fix, fetch);
        code = code.max(rc);
        results.push(result);
    }
    let complete = results
        .iter()
        .filter(|r| {
            r.get("error").is_none()
                && r.get("fixed").and_then(|x| x.as_array()).is_some_and(|a| a.is_empty())
                && r.get("missing_fetchable")
                    .and_then(|x| x.as_array())
                    .is_some_and(|a| a.is_empty())
        })
        .count();
    let count_total = |key: &str| -> usize {
        results
            .iter()
            .map(|r| r.get(key).and_then(|x| x.as_array()).map(|a| a.len()).unwrap_or(0))
            .sum()
    };
    let summary = json!({
        "audited": results.len(),
        "ran_at": crate::checks::en_source::utc_now_iso(),
        "complete": complete,
        "missing_default_total": count_total("missing_default"),
        "missing_fetchable_total": count_total("missing_fetchable"),
        "fixed_total": count_total("fixed"),
        "errors": results.iter().filter(|r| r.get("error").is_some()).cloned().collect::<Vec<_>>(),
        "results": results,
    });
    Envelope::new("fetch.audit", code).with_data(summary)
}

pub fn parse_entry_file(root: &Path, path: &str) -> Envelope {
    let p = if Path::new(path).is_absolute() {
        std::path::PathBuf::from(path)
    } else {
        root.join(path)
    };
    let Some(text) = read_file(&p) else {
        return Envelope::new("fetch.entry.parse", 2)
            .with_errors(vec![Diagnostic::error("E_INPUT", format!("文件不存在：{path}"))]);
    };
    Envelope::new("fetch.entry.parse", EXIT_OK).with_data(parser::parse_entry(&text))
}

pub fn parse_catalog_file(root: &Path, path: &str) -> Envelope {
    let p = if Path::new(path).is_absolute() {
        std::path::PathBuf::from(path)
    } else {
        root.join(path)
    };
    let Some(text) = read_file(&p) else {
        return Envelope::new("fetch.catalog.parse", 2)
            .with_errors(vec![Diagnostic::error("E_INPUT", format!("文件不存在：{path}"))]);
    };
    Envelope::new("fetch.catalog.parse", EXIT_OK).with_data(parser::parse_catalog_full(&text))
}

fn load_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&read_file(path)?).ok()
}

pub(super) fn select_slugs(
    root: &Path,
    only: Option<&str>,
    limit: Option<usize>,
    resume: bool,
) -> Result<(Vec<String>, usize), String> {
    let mut slugs: Vec<String> = match only {
        Some(slug) => {
            if !crate::slug::is_valid(slug) {
                return Err(format!("非法 slug: {slug:?}"));
            }
            vec![slug.to_string()]
        }
        None => {
            let Some(cat) = load_json(&root.join("baseline").join("catalog.json")) else {
                return Err("baseline/catalog.json 不可读".to_string());
            };
            let mut v: Vec<String> = cat
                .get("items")
                .and_then(|x| x.as_array())
                .into_iter()
                .flatten()
                .filter(|it| it.get("alias_of").is_none_or(|a| a.is_null()))
                .filter_map(|it| it.get("slug").and_then(|s| s.as_str()).map(|s| s.to_string()))
                .collect();
            if let Some(bad) = v.iter().find(|s| !crate::slug::is_valid(s)) {
                return Err(format!("baseline/catalog.json 含非法 slug: {bad:?}"));
            }
            v.sort();
            v
        }
    };
    let mut skipped = 0usize;
    if resume && only.is_none() {
        let base = load_json(&root.join("baseline").join("entries.json"));
        let entries: Vec<Value> = base
            .as_ref()
            .and_then(|b| b.get("entries").and_then(|x| x.as_array()))
            .cloned()
            .unwrap_or_default();
        let mut keep = Vec::new();
        for slug in slugs {
            let rec = entries
                .iter()
                .find(|e| e.get("slug").and_then(|s| s.as_str()) == Some(slug.as_str()));
            let complete = rec
                .and_then(|r| r.get("files").and_then(|f| f.as_array()))
                .is_some_and(|files| {
                    !files.is_empty()
                        && files.iter().all(|f| {
                            f.get("path")
                                .and_then(|p| p.as_str())
                                .is_some_and(|p| root.join(p).exists())
                        })
                });
            if complete {
                skipped += 1;
            } else {
                keep.push(slug);
            }
        }
        slugs = keep;
    }
    if let Some(n) = limit {
        slugs.truncate(n);
    }
    Ok((slugs, skipped))
}

pub fn fetch_all(
    root: &Path,
    only: Option<&str>,
    config: Option<&str>,
    _all: bool,
    dry_run: bool,
    limit: Option<usize>,
    resume: bool,
    no_convert: bool,
) -> Envelope {
    let cfg = config.unwrap_or("B");
    if cfg != "A" && cfg != "B" {
        return Envelope::new("fetch", 2).with_errors(vec![Diagnostic::error("E_INPUT", "--config 只能是 A 或 B")]);
    }
    if !dry_run {
        return all::run(root, only, config, limit, resume, no_convert);
    }
    let (slugs, skipped) = match select_slugs(root, only, limit, resume) {
        Ok(x) => x,
        Err(e) => {
            return Envelope::new("fetch", 2).with_errors(vec![Diagnostic::error("E_INPUT", e)]);
        }
    };
    Envelope::new("fetch", EXIT_OK).with_data(json!({
        "dry_run": true,
        "config": cfg,
        "total": slugs.len(),
        "resume_skip": skipped,
        "would_fetch": slugs.len(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn preserve_bundles_keeps_old_and_skips_new() {
        let old = json!({"items":[{"slug":"a","bundle":["x.html"]},{"slug":"b"}]});
        let mut items = vec![
            json!({"slug":"a"}),
            json!({"slug":"b"}),
            json!({"slug":"c","bundle":["y.html"]}),
        ];
        preserve_bundles(Some(&old), &mut items);
        assert_eq!(items[0]["bundle"][0], "x.html");
        assert!(items[1].get("bundle").is_none());
        assert_eq!(items[2]["bundle"][0], "y.html");
    }

    // 073-A3.1 第 18 批：对齐 `test_catalog_drift.py`。

    fn set(xs: &[&str]) -> BTreeSet<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    fn full(items: Value, alias: Value) -> Value {
        json!({"items": items, "alias_rows": alias, "cluster_mothers": []})
    }

    fn drift_fixtures() -> (Value, Value) {
        let base = full(
            json!([
                {"slug": "alpha", "title": "alpha", "authors": "A"},
                {"slug": "beta", "title": "beta", "authors": "B"},
                {"slug": "gone", "title": "gone", "authors": "G"}
            ]),
            json!([{"slug": "alpha"}]),
        );
        let up = full(
            json!([
                {"slug": "alpha", "title": "alpha", "authors": "A"},
                {"slug": "beta", "title": "beta", "authors": "B2"},
                {"slug": "newone", "title": "new one", "authors": "N"}
            ]),
            json!([{"slug": "alpha"}, {"slug": "newone"}]),
        );
        (up, base)
    }

    #[test]
    fn slugs_from_md_skips_navigation_and_see_rows() {
        let text = "* [甲 Alpha (A)](a/alpha.md)\n  * [乙 Beta (B)](b/beta.md)\n\
                    * [丙_alias — see gamma](g/gamma-see-gamma.md)\n\
                    * [导航](qian-yan/x.md)\n* 无链接分组行\n";
        assert_eq!(slugs_from_md(text), set(&["alpha", "beta"]));
    }

    #[test]
    fn drift_report_changed_axes() {
        let (up, base) = drift_fixtures();
        let local = set(&["alpha", "beta"]);
        let rep = drift_report(&up, &base, &local, &local, &BTreeSet::new());
        assert_eq!(rep["changed"], true);
        assert_eq!(rep["catalog"]["added"], json!(["newone"]));
        assert_eq!(rep["catalog"]["removed"], json!(["gone"]));
        assert_eq!(rep["catalog"]["authors_changed"][0]["slug"], "beta");
        assert_eq!(rep["catalog"]["alias_added"], json!(["newone"]));
        assert_eq!(rep["local"]["upstream_missing_in_summary"], json!(["newone"]));
    }

    #[test]
    fn drift_report_suspended_not_counted_locally() {
        let (up, base) = drift_fixtures();
        let local = set(&["alpha", "beta"]);
        let rep = drift_report(&up, &base, &local, &local, &set(&["gone"]));
        assert_eq!(rep["catalog"]["removed"], json!(["gone"]), "账层仍如实报告");
        assert_eq!(rep["local"]["summary_only_upstream"], json!([]));
    }

    #[test]
    fn drift_report_clean_and_render() {
        let (_, base) = drift_fixtures();
        let local = set(&["alpha", "beta", "gone"]);
        let rep = drift_report(&base, &base, &local, &local, &BTreeSet::new());
        assert_eq!(rep["changed"], false);
        assert!(render_drift_md(&rep).contains("上游目录漂移巡检"));
    }

    #[test]
    fn drift_report_rename_detected() {
        let (_, base) = drift_fixtures();
        let up = full(
            json!([
                {"slug": "alpha", "title": "alpha renamed", "authors": "A"},
                {"slug": "beta", "title": "beta", "authors": "B"},
                {"slug": "gone", "title": "gone", "authors": "G"}
            ]),
            json!([{"slug": "alpha"}]),
        );
        let local = set(&["alpha", "beta", "gone"]);
        let rep = drift_report(&up, &base, &local, &local, &BTreeSet::new());
        assert_eq!(
            rep["catalog"]["renamed"],
            json!([{"slug": "alpha", "old": "alpha", "new": "alpha renamed"}])
        );
    }

    fn tmp_dir(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sep-fetch-{tag}-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("建临时目录");
        dir
    }

    /// D-02：上游 200 空壳／改版页解析结果低于护栏必须拒绝写回。
    #[test]
    fn catalog_parse_guard_rejects_empty_and_shrunken_results() {
        let err = catalog_parse_guard(0, 0).unwrap_err();
        assert!(err.contains("items 0"), "{err}");
        assert!(catalog_parse_guard(MIN_CATALOG_ITEMS - 1, MIN_CATALOG_ALIASES).is_err());
        assert!(catalog_parse_guard(MIN_CATALOG_ITEMS, MIN_CATALOG_ALIASES - 1).is_err());
        assert!(catalog_parse_guard(MIN_CATALOG_ITEMS, MIN_CATALOG_ALIASES).is_ok());
        assert!(catalog_parse_guard(1877, 653).is_ok());
    }

    /// D-02：旧基线缺失／损坏／缺 items 一律拒绝写回，不得静默丢 bundle。
    #[test]
    fn load_catalog_baseline_rejects_missing_corrupt_and_itemless() {
        let dir = tmp_dir("old-baseline");
        let path = dir.join("catalog.json");
        let missing = load_catalog_baseline(&path).unwrap_err();
        assert!(missing.contains("不可读"), "{missing}");
        fs::write(&path, "{ not json").unwrap();
        let corrupt = load_catalog_baseline(&path).unwrap_err();
        assert!(corrupt.contains("不可解析"), "{corrupt}");
        fs::write(&path, r#"{"fetched_at":"x"}"#).unwrap();
        let itemless = load_catalog_baseline(&path).unwrap_err();
        assert!(itemless.contains("items"), "{itemless}");
        fs::write(&path, r#"{"items":[]}"#).unwrap();
        let (v, raw) = load_catalog_baseline(&path).unwrap();
        assert_eq!(v["items"], json!([]));
        assert_eq!(raw, r#"{"items":[]}"#);
        let _ = fs::remove_dir_all(&dir);
    }

    /// D-02：旧基线备份保留、临时件校验后原子替换。
    #[test]
    fn write_catalog_baseline_backs_up_old_and_replaces_atomically() {
        let dir = tmp_dir("write-baseline");
        let path = dir.join("catalog.json");
        let old_text = r#"{"items":[{"slug":"old","bundle":["a.html"]}]}"#;
        fs::write(&path, old_text).unwrap();
        let new = json!({"items": [{"slug": "new", "bundle": ["b.html"]}]});
        write_catalog_baseline(&path, old_text, &new).unwrap();
        let saved: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved, new);
        assert_eq!(
            fs::read_to_string(path.with_extension("json.bak")).unwrap(),
            old_text,
            "上一版基线须落备份"
        );
        assert!(!path.with_extension("json.tmp").exists(), "成功后不得留临时件");
        assert!(!path.with_extension("json.bak.tmp").exists(), "备份临时件须清理");
        let _ = fs::remove_dir_all(&dir);
    }

    /// D-02：写盘失败必须显式返回 Err（旧实现 if let Ok + let _ 静默成功）。
    #[test]
    fn write_catalog_baseline_propagates_replace_failure_and_cleans_tmp() {
        let dir = tmp_dir("write-fail");
        let path = dir.join("catalog.json");
        // 目标路径被目录占据，rename 必败（跨平台模拟只读／占用写失败）。
        fs::create_dir_all(&path).unwrap();
        let err = write_catalog_baseline(&path, r#"{"items":[]}"#, &json!({"items": [{"slug": "new"}]})).unwrap_err();
        assert!(err.contains("替换"), "{err}");
        assert!(!path.with_extension("json.tmp").exists(), "失败须清理临时文件");
        let _ = fs::remove_dir_all(&dir);
    }

    /// D-20：最小漂移夹具（空快照 vs 空基线，changed=false）。
    fn drift_root(tag: &str) -> std::path::PathBuf {
        let dir = tmp_dir(tag);
        fs::create_dir_all(dir.join("html/_catalog")).unwrap();
        fs::write(dir.join("html/_catalog/2026-01-01-contents.html"), "").unwrap();
        fs::create_dir_all(dir.join("baseline")).unwrap();
        fs::write(
            dir.join("baseline/catalog.json"),
            r#"{"items":[],"alias_rows":[],"cluster_mothers":[]}"#,
        )
        .unwrap();
        fs::create_dir_all(dir.join("zh")).unwrap();
        fs::write(dir.join("zh/SUMMARY.md"), "").unwrap();
        fs::write(dir.join("zh/mu-lu-s.md"), "").unwrap();
        dir
    }

    /// D-20：--json-out／--md 自动建父目录并原子落盘；失败时返回显式 E_WRITE。
    #[test]
    fn catalog_drift_creates_report_parents_and_writes_files() {
        let root = drift_root("drift-out");
        let out_json = root.join("reports/nested/drift.json");
        let out_md = root.join("reports/nested/drift.md");
        let json_s = out_json.to_string_lossy().to_string();
        let md_s = out_md.to_string_lossy().to_string();
        let env = catalog_drift(
            &root,
            false,
            Some("html/_catalog/2026-01-01-contents.html"),
            false,
            Some(json_s.as_str()),
            Some(md_s.as_str()),
        );
        assert_eq!(env.exit_code, 0, "{:?}", env.errors);
        let saved: Value = serde_json::from_str(&fs::read_to_string(&out_json).expect("读 json 报告")).expect("解析");
        assert!(saved.get("catalog").is_some(), "{saved}");
        let md = fs::read_to_string(&out_md).expect("读 md 报告");
        assert!(md.contains("上游目录漂移巡检"), "{md}");
        let leftover: Vec<String> = fs::read_dir(root.join("reports/nested"))
            .expect("read dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.contains(".tmp"))
            .collect();
        assert!(leftover.is_empty(), "不得残留临时件：{leftover:?}");
        let _ = fs::remove_dir_all(&root);
    }

    /// D-20：报告目标不可写（被目录占据）必须显式失败，不得静默返回 changed 退出码。
    #[test]
    fn catalog_drift_reports_write_failure_with_e_write() {
        let root = drift_root("drift-fail");
        let blocked = root.join("blocked");
        fs::create_dir_all(&blocked).unwrap();
        let blocked_s = blocked.to_string_lossy().to_string();
        let env = catalog_drift(
            &root,
            false,
            Some("html/_catalog/2026-01-01-contents.html"),
            false,
            Some(blocked_s.as_str()),
            None,
        );
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_WRITE"), "{:?}", env.errors);
        // md 路径失败同样显式报错（json 已成功写入后仍需中止返回错误）
        let out_json = root.join("r.json");
        let json_s = out_json.to_string_lossy().to_string();
        let env2 = catalog_drift(
            &root,
            false,
            Some("html/_catalog/2026-01-01-contents.html"),
            false,
            Some(json_s.as_str()),
            Some(blocked_s.as_str()),
        );
        assert_eq!(env2.exit_code, EXIT_DATA_ERROR, "{:?}", env2.errors);
        assert!(env2.errors.iter().any(|e| e.code == "E_WRITE"), "{:?}", env2.errors);
        let _ = fs::remove_dir_all(&root);
    }

    /// D-16：联网补抓闭包抓回全部缺件（含次级页新引用与 404 缺省件），迭代至不动点。
    #[test]
    fn fetch_audit_fix_closure_reaches_fixed_point() {
        let dir = tmp_dir("audit-fix");
        let pkg = dir.join("html/pkg");
        fs::create_dir_all(&pkg).unwrap();
        fs::write(
            pkg.join("index.html"),
            r#"<html><body><a href="a.html">a</a><img src="pic.png"><img src="gone.png"></body></html>"#,
        )
        .unwrap();
        let serve = |url: &str| -> Result<(u16, Vec<u8>), String> {
            let tail = url.rsplit('/').next().unwrap_or("");
            match tail {
                "a.html" => Ok((
                    200,
                    br#"<html><body><a href="b.html">b</a><img src="deep.png"></body></html>"#.to_vec(),
                )),
                "b.html" => Ok((200, br#"<html><body><img src="last.png"></body></html>"#.to_vec())),
                "pic.png" => Ok((200, b"PIC".to_vec())),
                "deep.png" => Ok((200, b"DEEP".to_vec())),
                "last.png" => Ok((200, b"LAST".to_vec())),
                "gone.png" => Ok((404, Vec::new())),
                _ => Ok((404, Vec::new())),
            }
        };
        let env = fetch_audit_with(&dir, &["pkg".to_string()], false, false, &serve);
        assert_eq!(env.exit_code, 0, "{env:?}");
        let r = &env.data["results"][0];
        let fixed: Vec<&str> = r["fixed"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        for asset in ["a.html", "b.html", "pic.png", "deep.png", "last.png"] {
            assert!(fixed.contains(&asset), "fixed 缺 {asset}: {fixed:?}");
            assert!(pkg.join(asset).is_file(), "应落盘 {asset}");
        }
        assert_eq!(r["missing_default"], json!(["gone.png"]));
        assert!(r["missing_fetchable"].as_array().unwrap().is_empty());
        assert!(r.get("error").is_none());
        assert_eq!(env.data["fixed_total"], 5);
        assert_eq!(env.data["missing_default_total"], 1);
        assert_eq!(env.data["missing_fetchable_total"], 0);
        let _ = fs::remove_dir_all(&dir);
    }

    /// D-16：--no-fix 保持离线只读，不发起任何补抓请求。
    #[test]
    fn fetch_audit_no_fix_is_offline() {
        let dir = tmp_dir("audit-no-fix");
        let pkg = dir.join("html/pkg");
        fs::create_dir_all(&pkg).unwrap();
        fs::write(pkg.join("index.html"), r#"<html><body><img src="x.png"></body></html>"#).unwrap();
        let calls = std::cell::Cell::new(0usize);
        let serve = |_url: &str| -> Result<(u16, Vec<u8>), String> {
            calls.set(calls.get() + 1);
            Ok((200, Vec::new()))
        };
        let env = fetch_audit_with(&dir, &["pkg".to_string()], false, true, &serve);
        assert_eq!(calls.get(), 0, "--no-fix 不得联网");
        assert_eq!(env.exit_code, 1);
        assert_eq!(
            env.data["results"][0]["missing_fetchable"],
            json!([{"asset": "x.png", "http": null}])
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// D-16：闭包深度超限必须显式报错，不得静默停止。
    #[test]
    fn fetch_audit_fix_closure_cap_is_error() {
        let dir = tmp_dir("audit-cap");
        let pkg = dir.join("html/chain");
        fs::create_dir_all(&pkg).unwrap();
        fs::write(
            pkg.join("index.html"),
            r#"<html><body><a href="a0.html">a</a></body></html>"#,
        )
        .unwrap();
        let serve = |url: &str| -> Result<(u16, Vec<u8>), String> {
            let tail = url.rsplit('/').next().unwrap_or("");
            if let Some(n) = tail
                .strip_prefix('a')
                .and_then(|s| s.strip_suffix(".html"))
                .and_then(|s| s.parse::<usize>().ok())
                && n < 70
            {
                return Ok((
                    200,
                    format!(r#"<html><body><a href="a{}.html">a</a></body></html>"#, n + 1).into_bytes(),
                ));
            }
            Ok((404, Vec::new()))
        };
        let env = fetch_audit_with(&dir, &["chain".to_string()], false, false, &serve);
        assert_eq!(env.exit_code, 2, "{env:?}");
        let err = env.data["results"][0]["error"].as_str().unwrap_or("");
        assert!(err.contains("迭代上限"), "{env:?}");
        assert!(!env.data["errors"].as_array().unwrap().is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn referenced_assets_uses_parser_for_single_quotes_srcset_and_css() {
        let dir = tmp_dir("refs-parser");
        let pkg = dir.join("html/demo");
        fs::create_dir_all(&pkg).unwrap();
        fs::write(
            pkg.join("index.html"),
            r#"<!DOCTYPE html><html><body><img src='a.png'><img srcset="b.png 1x"><div style="background:url('c.png')"></div><a href='notes.html'>n</a></body></html>"#,
        )
        .unwrap();
        let refs = referenced_assets(&dir, "demo");
        for want in ["a.png", "b.png", "c.png", "notes.html"] {
            assert!(refs.contains(want), "缺少 {want}：{refs:?}");
        }
        let _ = fs::remove_dir_all(&dir);
    }
}
