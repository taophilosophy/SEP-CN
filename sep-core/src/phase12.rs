//! 阶段 1.2 编排器（`specs/062-phase12-recheck/bin/phase12.py` 的 Rust 替代）。
//!
//! 流程：抓取前快照 → 全量重抓（可选）→ 补转失败件 → 差集 → B3 重建（可选）
//! → 补丁池校验／复核 → I2 保真 → 进度 → 写 `phase12-run.json` 与 `phase12-report.md`。
//! 报告结构与 Python `write_md` 对齐（schema `sep-cn-phase12/1`）。
//! `--no-write` 为干跑：不写任何文件（含结果目录与 B3 产物），且与抓取互斥（须配 `--no-fetch`）。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// `sep phase12` 参数（默认 `fetch = true`、`config = "A"`）。
#[derive(Debug, Clone)]
pub struct Phase12Args {
    /// 是否联网抓取（`--no-fetch` 时 false）。
    pub fetch: bool,
    /// 抓取并发配置：`A`（16 路）／`B`（64 路）。
    pub config: String,
    /// 限定抓取词条数。
    pub limit: Option<usize>,
    /// 限定抓取词条（多个）。
    pub only: Vec<String>,
    /// 抓取后不转换（透传 fetch_all）。
    pub no_convert: bool,
    /// en/ 变化后重建 B3.1／B3.2。
    pub rebuild_b3: bool,
    /// 结果目录覆写（默认 `specs/062-phase12-recheck/results`）。
    pub out_dir: Option<PathBuf>,
    /// 不写任何文件（干跑）；须与 `--no-fetch` 同用（与抓取互斥）。
    pub no_write: bool,
}

impl Default for Phase12Args {
    fn default() -> Self {
        Self {
            fetch: true,
            config: "A".to_string(),
            limit: None,
            only: Vec::new(),
            no_convert: false,
            rebuild_b3: false,
            out_dir: None,
            no_write: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct EntriesFile {
    entries: Vec<EntryRec>,
}

#[derive(Debug, Clone, Deserialize)]
struct EntryRec {
    slug: String,
    #[serde(default)]
    files: Vec<FileRec>,
}

#[derive(Debug, Clone, Deserialize)]
struct FileRec {
    path: String,
    #[serde(default)]
    sha256: String,
    #[serde(default)]
    kind: Option<String>,
}

type Snap = BTreeMap<String, BTreeMap<String, String>>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Delta {
    changed: Vec<String>,
    added: Vec<String>,
    removed: Vec<String>,
}

impl Delta {
    #[cfg(test)]
    fn to_value(&self) -> Value {
        json!({
            "changed": self.changed,
            "added": self.added,
            "removed": self.removed,
        })
    }

    fn counts_value(&self) -> Value {
        json!({
            "changed": self.changed.len(),
            "added": self.added.len(),
            "removed": self.removed.len(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ReviewRow {
    id: String,
    slug: String,
    origin: String,
    expect: usize,
    hits: usize,
    verdict: &'static str,
}

impl ReviewRow {
    fn to_value(&self) -> Value {
        json!({
            "id": self.id,
            "slug": self.slug,
            "origin": self.origin,
            "expect": self.expect,
            "hits": self.hits,
            "verdict": self.verdict,
        })
    }
}

fn error_env(exit_code: i32, code: &str, message: impl Into<String>) -> Envelope {
    Envelope::new("phase12", exit_code).with_errors(vec![Diagnostic::error(code, message)])
}

fn read_entries(path: &Path) -> Result<(Vec<u8>, EntriesFile), String> {
    let bytes = fs::read(path).map_err(|e| format!("读 {} 失败：{e}", path.display()))?;
    let text = std::str::from_utf8(&bytes).map_err(|e| format!("{} 非 UTF-8：{e}", path.display()))?;
    let doc: EntriesFile = serde_json::from_str(text).map_err(|e| format!("解析 {} 失败：{e}", path.display()))?;
    Ok((bytes, doc))
}

fn snap(doc: &EntriesFile) -> Snap {
    let mut out = BTreeMap::new();
    for entry in &doc.entries {
        let mut files = BTreeMap::new();
        for f in &entry.files {
            files.insert(f.path.clone(), f.sha256.clone());
        }
        out.insert(entry.slug.clone(), files);
    }
    out
}

fn diff_snap(a: &Snap, b: &Snap) -> Delta {
    let mut changed = Vec::new();
    for (slug, files) in a {
        if let Some(next) = b.get(slug)
            && files != next
        {
            changed.push(slug.clone());
        }
    }
    let added = b.keys().filter(|s| !a.contains_key(*s)).cloned().collect();
    let removed = a.keys().filter(|s| !b.contains_key(*s)).cloned().collect();
    Delta {
        changed,
        added,
        removed,
    }
}

fn count_md_files(dir: &Path) -> usize {
    let Ok(rd) = fs::read_dir(dir) else {
        return 0;
    };
    let mut n = 0usize;
    for entry in rd.flatten() {
        let ft = entry.file_type().ok();
        if ft.is_some_and(|t| t.is_dir()) {
            n += count_md_files(&entry.path());
        } else if entry.file_name().to_str().is_some_and(|name| name.ends_with(".md")) {
            n += 1;
        }
    }
    n
}

fn progress_value(root: &Path, doc: &EntriesFile) -> Result<Value, String> {
    let mut files_by_kind: Map<String, Value> = Map::new();
    for entry in &doc.entries {
        for f in &entry.files {
            let key = f.kind.clone().unwrap_or_else(|| "null".to_string());
            let n = files_by_kind.get(&key).and_then(Value::as_u64).unwrap_or(0) + 1;
            files_by_kind.insert(key, json!(n));
        }
    }
    let mut out = Map::new();
    out.insert("entries".to_string(), json!(doc.entries.len()));
    out.insert("files_by_kind".to_string(), Value::Object(files_by_kind));
    out.insert("yuanwen_md".to_string(), json!(count_md_files(&root.join("yuanwen"))));
    for (file, key) in [("assembly-scan-all.json", "b31"), ("page-scan-all.json", "b32")] {
        let p = root
            .join("specs")
            .join("053-en-template-audit")
            .join("results")
            .join(file);
        if p.is_file() {
            let text = fs::read_to_string(&p).map_err(|e| format!("读 {} 失败：{e}", p.display()))?;
            let j: Value = serde_json::from_str(&text).map_err(|e| format!("解析 {} 失败：{e}", p.display()))?;
            let value = if key == "b31" {
                json!({
                    "ok": j.get("ok").cloned().unwrap_or(Value::Null),
                    "fail": j.get("fail").cloned().unwrap_or(Value::Null),
                    "total": j.get("total").cloned().unwrap_or(Value::Null),
                })
            } else {
                json!({
                    "counts": j.get("counts").cloned().unwrap_or(Value::Null),
                    "total": j.get("total").cloned().unwrap_or(Value::Null),
                })
            };
            out.insert(key.to_string(), value);
        }
    }
    Ok(Value::Object(out))
}

fn verdict_for(hits: usize, expect: usize, replace_present: bool) -> &'static str {
    if hits == expect {
        "有效"
    } else if hits == 0 && replace_present {
        "已修复"
    } else {
        "失配"
    }
}

fn review_patches(root: &Path) -> Result<Vec<ReviewRow>, String> {
    let loaded = crate::yuanwen::patches::load(root)?;
    let mut all: Vec<&crate::yuanwen::patches::Patch> = loaded.values().flatten().collect();
    all.sort_by(|a, b| a.patch_file.cmp(&b.patch_file));
    let mut order: Vec<String> = Vec::new();
    let mut groups: HashMap<String, Vec<&crate::yuanwen::patches::Patch>> = HashMap::new();
    for patch in all {
        if !groups.contains_key(&patch.slug) {
            order.push(patch.slug.clone());
        }
        groups.entry(patch.slug.clone()).or_default().push(patch);
    }
    let mut rows = Vec::new();
    for slug in order {
        let Some(group) = groups.get(&slug) else {
            continue;
        };
        for patch in group {
            let full = root.join(&patch.file);
            let html = if full.exists() {
                match fs::read(&full) {
                    Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
                    Err(e) => return Err(format!("读取 {} 失败：{e}", full.display())),
                }
            } else {
                String::new()
            };
            let hits = html.matches(&patch.find).count();
            // 空 replace 时 contains("") 恒真，会把未命中误判为“已修复”；必须非空才认。
            let replace_present = !patch.replace.is_empty() && html.contains(&patch.replace);
            let verdict = verdict_for(hits, patch.expect, replace_present);
            rows.push(ReviewRow {
                id: patch.id.clone(),
                slug: patch.slug.clone(),
                origin: patch.origin.clone(),
                expect: patch.expect,
                hits,
                verdict,
            });
        }
    }
    Ok(rows)
}

fn tail_of(env: &Envelope) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for diag in env.warnings.iter().chain(env.errors.iter()) {
        for line in diag.message.lines() {
            lines.push(line.to_string());
        }
    }
    if lines.len() > 3 {
        lines = lines[lines.len() - 3..].to_vec();
    }
    lines
}

fn run_fetch(root: &Path, args: &Phase12Args) -> (i32, Value, Vec<String>) {
    let mut targets: Vec<String> = Vec::new();
    for slug in &args.only {
        if !targets.contains(slug) {
            targets.push(slug.clone());
        }
    }
    if !targets.is_empty()
        && let Some(n) = args.limit
    {
        targets.truncate(n);
    }
    if args.only.is_empty() {
        let env = crate::fetch::fetch_all(
            root,
            None,
            Some(&args.config),
            true,
            false,
            args.limit,
            false,
            args.no_convert,
        );
        return (env.exit_code, env.data.clone(), tail_of(&env));
    }
    if targets.is_empty() {
        return (EXIT_OK, json!({"error": "无待处理词条"}), Vec::new());
    }
    if targets.len() == 1 {
        let env = crate::fetch::fetch_all(
            root,
            Some(&targets[0]),
            Some(&args.config),
            true,
            false,
            None,
            false,
            args.no_convert,
        );
        return (env.exit_code, env.data.clone(), tail_of(&env));
    }

    let (mut total, mut fetched, mut unchanged, mut converted) = (0usize, 0usize, 0usize, 0usize);
    let mut fetch_failures: Vec<Value> = Vec::new();
    let mut convert_failures: Vec<Value> = Vec::new();
    let mut elapsed_s = 0.0f64;
    let mut exit_code = EXIT_OK;
    let mut tails: Vec<String> = Vec::new();
    for slug in &targets {
        let env = crate::fetch::fetch_all(
            root,
            Some(slug),
            Some(&args.config),
            true,
            false,
            None,
            false,
            args.no_convert,
        );
        if env.exit_code != EXIT_OK && exit_code == EXIT_OK {
            exit_code = env.exit_code;
        }
        if let Some(obj) = env.data.as_object() {
            total += obj.get("total").and_then(Value::as_u64).unwrap_or(0) as usize;
            fetched += obj.get("fetched").and_then(Value::as_u64).unwrap_or(0) as usize;
            unchanged += obj.get("unchanged").and_then(Value::as_u64).unwrap_or(0) as usize;
            converted += obj.get("converted").and_then(Value::as_u64).unwrap_or(0) as usize;
            if let Some(arr) = obj.get("fetch_failures").and_then(Value::as_array) {
                fetch_failures.extend(arr.iter().cloned());
            }
            if let Some(arr) = obj.get("convert_failures").and_then(Value::as_array) {
                convert_failures.extend(arr.iter().cloned());
            }
            if let Some(secs) = obj.get("elapsed_s").and_then(Value::as_f64) {
                elapsed_s += secs;
            }
        }
        tails.extend(tail_of(&env));
    }
    if tails.len() > 3 {
        tails = tails[tails.len() - 3..].to_vec();
    }
    let elapsed_s = (elapsed_s * 10.0).round() / 10.0;
    let data = json!({
        "total": total,
        "fetched": fetched,
        "unchanged": unchanged,
        "converted": converted,
        "fetch_failures": fetch_failures,
        "convert_failures": convert_failures,
        "elapsed_s": elapsed_s,
    });
    (exit_code, data, tails)
}

fn last_line_truncated(lines: impl IntoIterator<Item = String>) -> String {
    let joined = lines.into_iter().collect::<Vec<_>>().join("\n");
    let last = joined.lines().last().unwrap_or("");
    last.chars().take(300).collect()
}

fn write_pretty_json(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && let Err(e) = fs::create_dir_all(parent)
    {
        return Err(format!("建 {} 失败：{e}", parent.display()));
    }
    let text = format!("{}\n", json_dumps_pretty(value));
    crate::atomic_file::write_atomic_str(path, &text).map_err(|e| format!("写 {} 失败：{e}", path.display()))
}

fn json_string(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_string())
}

fn json_dumps_pretty(value: &Value) -> String {
    let mut out = String::new();
    push_pretty(&mut out, value, 0);
    out
}

fn push_indent(out: &mut String, level: usize) {
    for _ in 0..level {
        out.push(' ');
    }
}

fn push_pretty(out: &mut String, value: &Value, level: usize) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(n) => out.push_str(&n.to_string()),
        Value::String(s) => out.push_str(&json_string(s)),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push_str("[\n");
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(",\n");
                }
                push_indent(out, level + 1);
                push_pretty(out, item, level + 1);
            }
            out.push('\n');
            push_indent(out, level);
            out.push(']');
        }
        Value::Object(map) => {
            if map.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{\n");
            for (i, (key, val)) in map.iter().enumerate() {
                if i > 0 {
                    out.push_str(",\n");
                }
                push_indent(out, level + 1);
                out.push_str(&json_string(key));
                out.push_str(": ");
                push_pretty(out, val, level + 1);
            }
            out.push('\n');
            push_indent(out, level);
            out.push('}');
        }
    }
}

/// Python `json.dumps(value, ensure_ascii=False)` 的紧凑格式（", "／": "）。
fn python_json_compact(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(true) => "true".to_string(),
        Value::Bool(false) => "false".to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => json_string(s),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(python_json_compact).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(map) => format!(
            "{{{}}}",
            map.iter()
                .map(|(k, v)| format!("{}: {}", json_string(k), python_json_compact(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(m) => !m.is_empty(),
    }
}

fn python_repr_str(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// Python `repr()`／`str(dict)` 形态（单引号）。
fn python_repr(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => python_repr_str(s),
        Value::Array(items) => format!("[{}]", items.iter().map(python_repr).collect::<Vec<_>>().join(", ")),
        Value::Object(map) => format!(
            "{{{}}}",
            map.iter()
                .map(|(k, v)| format!("{}: {}", python_repr_str(k), python_repr(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// Python `str(value)`（顶层字符串不加引号；容器走 `repr` 形态）。
fn python_str(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => python_repr(other),
    }
}

fn int_text(value: Option<&Value>) -> String {
    match value {
        Some(Value::Number(n)) => n.to_string(),
        _ => "0".to_string(),
    }
}

/// 渲染 `phase12-report.md`（与 Python `write_md` 逐行对齐）。
pub(crate) fn render_report_md(report: &Value) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push("# 阶段 1.2 报告：HTML 重抓·基线更新·补丁复核·转换进度".to_string());
    lines.push(String::new());
    lines.push(format!(
        "生成时间：{}",
        report.get("generated_at").and_then(Value::as_str).unwrap_or("")
    ));
    lines.push(String::new());
    lines.push("## 一、抓取与差集".to_string());
    lines.push(String::new());
    lines.push("| 项 | 值 |".to_string());
    lines.push("| --- | --- |".to_string());
    let fetch_val = report.get("fetch").unwrap_or(&Value::Null);
    lines.push(format!(
        "| 抓取 | {} |",
        if truthy(fetch_val) {
            "执行"
        } else {
            "跳过（--no-fetch）"
        }
    ));
    let delta_counts = report.get("delta_counts").cloned().unwrap_or(Value::Null);
    lines.push(format!("| 变化件 | {} |", int_text(delta_counts.get("changed"))));
    lines.push(format!("| 新增件 | {} |", int_text(delta_counts.get("added"))));
    lines.push(format!("| 移除件 | {} |", int_text(delta_counts.get("removed"))));
    let convert_retry = report.get("convert_retry").cloned().unwrap_or(Value::Null);
    let retry_text = if truthy(&convert_retry) {
        convert_retry
            .as_array()
            .map(|rows| {
                rows.iter()
                    .map(|row| {
                        let slug = row.get("slug").and_then(Value::as_str).unwrap_or("");
                        let recovered = row.get("recovered").map(truthy).unwrap_or(false);
                        format!("{} {}", slug, if recovered { "成功" } else { "仍失败" })
                    })
                    .collect::<Vec<_>>()
                    .join("；")
            })
            .unwrap_or_default()
    } else {
        "无失败".to_string()
    };
    lines.push(format!("| 补转 | {} |", retry_text));
    lines.push(String::new());
    if delta_counts.get("changed").and_then(Value::as_u64).unwrap_or(0) > 0 {
        let changed = report
            .get("delta")
            .and_then(|d| d.get("changed"))
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .take(50)
                    .map(|s| format!("`{}`", s.as_str().unwrap_or("")))
                    .collect::<Vec<_>>()
                    .join("、")
            })
            .unwrap_or_default();
        lines.push(format!("变化清单（前 50）：{}", changed));
        lines.push(String::new());
    }
    lines.push("## 二、补丁复核（必要性／有效性／一致性）".to_string());
    lines.push(String::new());
    lines.push("| 补丁 | 词条 | 出处 | 命中/expect | 判定 |".to_string());
    lines.push("| --- | --- | --- | --- | --- |".to_string());
    if let Some(rows) = report
        .get("patches")
        .and_then(|p| p.get("review"))
        .and_then(Value::as_array)
    {
        for row in rows {
            lines.push(format!(
                "| {} | {} | {} | {}/{} | **{}** |",
                row.get("id").and_then(Value::as_str).unwrap_or(""),
                row.get("slug").and_then(Value::as_str).unwrap_or(""),
                row.get("origin").and_then(Value::as_str).unwrap_or(""),
                row.get("hits").and_then(Value::as_i64).unwrap_or(0),
                row.get("expect").and_then(Value::as_i64).unwrap_or(0),
                row.get("verdict").and_then(Value::as_str).unwrap_or("")
            ));
        }
    }
    let summary = report
        .get("patches")
        .and_then(|p| p.get("summary"))
        .cloned()
        .unwrap_or(Value::Null);
    let summary_text = if truthy(&summary) {
        python_json_compact(&summary)
    } else {
        "{}".to_string()
    };
    lines.push(String::new());
    lines.push(format!(
        "一致性：INDEX／C2 准入／`git apply --check` 见 `check_en_patches` 汇总 {}。",
        summary_text
    ));
    lines.push(String::new());
    let empty = json!({});
    let fidelity = report.get("fidelity").cloned().unwrap_or(Value::Null);
    let fidelity_ref = if fidelity.is_object() && truthy(&fidelity) {
        &fidelity
    } else {
        &empty
    };
    let checked = fidelity_ref.get("checked").and_then(Value::as_i64).unwrap_or(0);
    let issue_total = fidelity_ref.get("issue_total").cloned().unwrap_or(Value::Null);
    let progress = report.get("progress").cloned().unwrap_or(Value::Null);
    let pget = |key: &str| progress.get(key).cloned().unwrap_or(Value::Null);
    lines.push("## 三、转换进度".to_string());
    lines.push(String::new());
    lines.push("| 指标 | 值 |".to_string());
    lines.push("| --- | --- |".to_string());
    lines.push(format!(
        "| I2 转换保真 | {} 件，issue {} |",
        checked,
        python_str(&issue_total)
    ));
    lines.push(format!("| 钉账词条 | {} |", int_text(progress.get("entries"))));
    lines.push(format!("| yuanwen md | {} |", int_text(progress.get("yuanwen_md"))));
    lines.push(format!("| B3.1 装配 | {} |", python_str(&pget("b31"))));
    lines.push(format!("| B3.2 页面 | {} |", python_str(&pget("b32"))));
    lines.push(format!("| 资产分类 | {} |", python_str(&pget("files_by_kind"))));
    lines.push(String::new());
    lines.push("## 四、判据".to_string());
    lines.push(String::new());
    lines.push(
        "* 有效＝命中数等于 expect；已修复＝命中 0 且 replace 已存在（可退役）；失配＝其余（转换层会硬失败）。"
            .to_string(),
    );
    lines.push("* 补丁必要性以“上游是否修复”为准；一致性由 INDEX／C2／git apply 三面承载。".to_string());
    lines.push(String::new());
    lines.join("\n")
}

fn run_rebuild_b3(root: &Path, no_write: bool, warnings: &mut Vec<Diagnostic>) -> Value {
    let _ = warnings;
    if no_write {
        warnings.push(Diagnostic::warn(
            "W_REBUILD_B3",
            "--no-write：跳过 --rebuild-b3 落盘步骤",
        ));
        return json!([]);
    }
    let results_dir = root.join("specs").join("053-en-template-audit").join("results");
    let scan_path = results_dir.join("assembly-scan-all.json");
    let page_path = results_dir.join("page-scan-all.json");
    let mut rows = Vec::new();

    let t0 = Instant::now();
    let layout = crate::assembly::layout_extract::build(root);
    let article = crate::assembly::article_ledger_extract::build(root, &[], &[]);
    let (ok, detail) = match (layout, article) {
        (Ok((n, skel, ha)), Ok((p, total))) => (
            true,
            json!({"layout_entries": n, "skeleton": skel, "head_a": ha, "article_processed": p, "article_entries": total}),
        ),
        (l, a) => (
            false,
            json!({
                "layout_err": l.err(),
                "article_err": a.err(),
            }),
        ),
    };
    rows.push(json!({
        "step": "版式账＋结构账抽取",
        "exit": if ok { EXIT_OK } else { EXIT_DATA_ERROR },
        "detail": detail,
        "seconds": (t0.elapsed().as_secs_f64() * 10.0).round() / 10.0,
    }));
    if !ok {
        return Value::Array(rows);
    }

    let t0 = Instant::now();
    let env = crate::assembly::cli::roundtrip(root, &[], true, false, Some(&scan_path));
    rows.push(json!({
        "step": "B3.1 往返扫描",
        "exit": env.exit_code,
        "seconds": (t0.elapsed().as_secs_f64() * 10.0).round() / 10.0,
    }));

    let t0 = Instant::now();
    let env = crate::assembly::cli::page(root, &[], true, true, false, Some(&page_path));
    rows.push(json!({
        "step": "B3.2 池重建",
        "exit": env.exit_code,
        "seconds": (t0.elapsed().as_secs_f64() * 10.0).round() / 10.0,
    }));

    let t0 = Instant::now();
    let env = crate::assembly::cli::page(root, &[], true, false, false, Some(&page_path));
    rows.push(json!({
        "step": "B3.2 终判",
        "exit": env.exit_code,
        "seconds": (t0.elapsed().as_secs_f64() * 10.0).round() / 10.0,
    }));

    Value::Array(rows)
}

/// 汇总各步退出码与判据：任一步失败即整体不通过。
fn compute_ok(
    mismatch_ok: bool,
    i2_ok: bool,
    retry_ok: bool,
    fetch_result: &Value,
    patches_exit: i32,
    b3_rebuild: &Value,
) -> bool {
    let fetch_ok = match fetch_result.get("exit") {
        None => true,
        Some(v) => v.as_i64() == Some(i64::from(EXIT_OK)),
    };
    let patches_ok = patches_exit == EXIT_OK;
    let b3_ok = b3_rebuild.is_null()
        || b3_rebuild.as_array().is_some_and(|rows| {
            rows.iter()
                .all(|r| r.get("exit").and_then(Value::as_i64) == Some(i64::from(EXIT_OK)))
        });
    mismatch_ok && i2_ok && retry_ok && fetch_ok && patches_ok && b3_ok
}

/// CLI 入口：`sep phase12 [--fetch|--no-fetch] ...`。
pub fn run(root: &Path, args: Phase12Args) -> Envelope {
    if args.config != "A" && args.config != "B" {
        return error_env(
            EXIT_INPUT_MISSING,
            "E_INPUT",
            format!("--config 只能是 A 或 B（收到 {}）", args.config),
        );
    }
    if args.no_write && args.fetch {
        return error_env(
            EXIT_INPUT_MISSING,
            "E_INPUT",
            "--no-write 干跑与抓取互斥：请同时传 --no-fetch（或去掉 --no-write）",
        );
    }
    let entries_path = root.join("baseline").join("entries.json");
    if !entries_path.is_file() {
        return error_env(
            EXIT_INPUT_MISSING,
            "E_INPUT",
            format!("缺 baseline/entries.json：{}", entries_path.display()),
        );
    }
    let (baseline_bytes, baseline_doc) = match read_entries(&entries_path) {
        Ok(v) => v,
        Err(e) => return error_env(EXIT_DATA_ERROR, "E_INPUT", e),
    };
    let res_dir = args
        .out_dir
        .as_ref()
        .map(|p| if p.is_absolute() { p.clone() } else { root.join(p) })
        .unwrap_or_else(|| root.join("specs/062-phase12-recheck/results"));
    let before_path = res_dir.join("entries-before.json");
    let fetch_last_path = res_dir.join("fetch-last.json");

    let mut warnings: Vec<Diagnostic> = Vec::new();

    // 抓取前快照：fetch 或不存在时复制 baseline/entries.json（no_write 仅内存等价）。
    let before_doc = if args.fetch || !before_path.exists() {
        if !args.no_write {
            if let Err(e) = fs::create_dir_all(&res_dir) {
                return error_env(
                    EXIT_DATA_ERROR,
                    "E_WRITE",
                    format!("建 {} 失败：{e}", res_dir.display()),
                );
            }
            if let Err(e) = crate::atomic_file::write_atomic(&before_path, &baseline_bytes) {
                return error_env(
                    EXIT_DATA_ERROR,
                    "E_WRITE",
                    format!("写 {} 失败：{e}", before_path.display()),
                );
            }
        }
        baseline_doc.clone()
    } else {
        match read_entries(&before_path) {
            Ok((_, doc)) => doc,
            Err(e) => return error_env(EXIT_DATA_ERROR, "E_INPUT", e),
        }
    };
    let before = snap(&before_doc);

    let mut fetch_result = Value::Null;
    let mut convert_retry: Option<Vec<Value>> = None;
    if args.fetch {
        let (exit_code, data, tail) = run_fetch(root, &args);
        fetch_result = json!({
            "exit": exit_code,
            "json": data,
            "tail": tail,
        });
        if !args.no_write
            && let Err(e) = write_pretty_json(&fetch_last_path, &fetch_result)
        {
            return error_env(EXIT_DATA_ERROR, "E_WRITE", e);
        }
        if let Some(fails) = fetch_result
            .get("json")
            .and_then(|j| j.get("convert_failures"))
            .and_then(Value::as_array)
            && !fails.is_empty()
        {
            let mut rows = Vec::new();
            for failure in fails {
                let Some(slug) = failure.get("slug").and_then(Value::as_str) else {
                    continue;
                };
                let env = crate::yuanwen::entry_slug(root, slug, true, false);
                let mut row = Map::new();
                row.insert("slug".to_string(), json!(slug));
                row.insert("exit".to_string(), json!(env.exit_code));
                row.insert("recovered".to_string(), json!(env.exit_code == EXIT_OK));
                row.insert("at".to_string(), json!(crate::checks::en_source::utc_now_iso()));
                if env.exit_code != EXIT_OK {
                    let error = last_line_truncated(env.errors.iter().map(|d| d.message.clone()));
                    row.insert("error".to_string(), json!(error));
                }
                rows.push(Value::Object(row));
            }
            convert_retry = Some(rows);
        }
    } else if fetch_last_path.exists() {
        match fs::read_to_string(&fetch_last_path)
            .map_err(|e| e.to_string())
            .and_then(|text| serde_json::from_str::<Value>(&text).map_err(|e| e.to_string()))
        {
            Ok(mut value) => {
                if let Some(obj) = value.as_object_mut() {
                    obj.insert("reused".to_string(), json!(true));
                }
                fetch_result = value;
            }
            Err(e) => warnings.push(Diagnostic::warn(
                "W_FETCH_LAST",
                format!("fetch-last.json 不可用（已忽略）：{e}"),
            )),
        }
    }

    let (_after_bytes, after_doc) = match read_entries(&entries_path) {
        Ok(v) => v,
        Err(e) => return error_env(EXIT_DATA_ERROR, "E_INPUT", e),
    };
    let after = snap(&after_doc);
    let delta = diff_snap(&before, &after);

    let b3_rebuild = if args.rebuild_b3 {
        run_rebuild_b3(root, args.no_write, &mut warnings)
    } else {
        Value::Null
    };

    let patches_env = crate::yuanwen::patches::check_with(root, None, None, true, true, false, false);
    let patch_summary = if patches_env.data.is_null() {
        Value::Null
    } else {
        patches_env.data
    };
    let review = match review_patches(root) {
        Ok(rows) => rows,
        Err(e) => {
            warnings.push(Diagnostic::warn("W_PATCH_REVIEW", e));
            Vec::new()
        }
    };
    let fidelity_env = crate::checks::fidelity::run(root, None, None, None, false, true, false);
    let fidelity = if fidelity_env.data.is_null() {
        Value::Null
    } else {
        fidelity_env.data
    };
    let progress = match progress_value(root, &after_doc) {
        Ok(v) => v,
        Err(e) => return error_env(EXIT_DATA_ERROR, "E_PROGRESS", e),
    };

    let mismatch_ok = patch_summary.get("mismatch").and_then(Value::as_i64) == Some(0);
    let i2_issues = fidelity.get("issue_total").cloned().unwrap_or(Value::Null);
    let i2_ok = i2_issues.as_i64() == Some(0);
    let retry_ok = convert_retry.as_ref().is_none_or(|rows| {
        rows.iter()
            .all(|r| r.get("recovered").and_then(Value::as_bool) == Some(true))
    });
    let ok = compute_ok(
        mismatch_ok,
        i2_ok,
        retry_ok,
        &fetch_result,
        patches_env.exit_code,
        &b3_rebuild,
    );

    let review_values: Vec<Value> = review.iter().map(ReviewRow::to_value).collect();
    let delta_trunc = {
        let trunc = |items: &[String]| -> Vec<String> { items.iter().take(200).cloned().collect() };
        json!({
            "changed": trunc(&delta.changed),
            "added": trunc(&delta.added),
            "removed": trunc(&delta.removed),
        })
    };
    let delta_counts = delta.counts_value();
    let retry_report = convert_retry.clone().map(Value::Array).unwrap_or(Value::Null);
    let report = json!({
        "schema": "sep-cn-phase12/1",
        "generated_at": crate::checks::en_source::utc_now_iso(),
        "fetch": fetch_result,
        "convert_retry": retry_report,
        "b3_rebuild": b3_rebuild,
        "delta": delta_trunc,
        "delta_counts": delta_counts,
        "patches": {"summary": patch_summary, "review": review_values},
        "fidelity": fidelity,
        "progress": progress,
    });

    if !args.no_write {
        if let Err(e) = fs::create_dir_all(&res_dir) {
            return error_env(
                EXIT_DATA_ERROR,
                "E_WRITE",
                format!("建 {} 失败：{e}", res_dir.display()),
            );
        }
        if let Err(e) = write_pretty_json(&res_dir.join("phase12-run.json"), &report) {
            return error_env(EXIT_DATA_ERROR, "E_WRITE", e);
        }
        let md_path = res_dir.join("phase12-report.md");
        if let Err(e) = crate::atomic_file::write_atomic_str(&md_path, &render_report_md(&report)) {
            return error_env(
                EXIT_DATA_ERROR,
                "E_WRITE",
                format!("写 {} 失败：{e}", md_path.display()),
            );
        }
    }

    let mut verdicts: Map<String, Value> = Map::new();
    for row in &review {
        let key = row.verdict.to_string();
        let n = verdicts.get(&key).and_then(Value::as_u64).unwrap_or(0) + 1;
        verdicts.insert(key, json!(n));
    }
    let data = json!({
        "phase": "1.2",
        "ok": ok,
        "delta": delta_counts,
        "patch_verdicts": Value::Object(verdicts),
        "i2_issues": i2_issues,
    });
    let exit_code = if ok { EXIT_OK } else { EXIT_VIOLATION };
    let mut envelope = Envelope::new("phase12", exit_code).with_data(data);
    envelope.warnings = warnings;
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static SEQ: AtomicUsize = AtomicUsize::new(0);

    fn unique(tag: &str) -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_nanos();
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("sep-phase12-{}-{tag}-{nanos}-{seq}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("root");
        dir
    }

    fn write_empty_pool(root: &Path) {
        let dir = root.join("baseline").join("en-patches");
        fs::create_dir_all(&dir).expect("pool dir");
        fs::write(
            dir.join("INDEX.json"),
            "{\n \"schema\": \"sep-cn-en-patches-dir/1\",\n \"count\": 0,\n \"patches\": []\n}\n",
        )
        .expect("index");
    }

    fn empty_fixture(tag: &str) -> PathBuf {
        let root = unique(tag);
        fs::create_dir_all(root.join("baseline")).expect("baseline");
        fs::write(
            root.join("baseline").join("entries.json"),
            "{\n \"schema\": \"sep-cn-baseline/1\",\n \"entries\": []\n}\n",
        )
        .expect("entries");
        write_empty_pool(&root);
        root
    }

    fn patch_text(id: &str, slug: &str, file: &str, expect: usize, origin: &str, find: &str, replace: &str) -> String {
        format!(
            "# id: {id}\n# slug: {slug}\n# file: {file}\n# expect: {expect}\n# category: c\n# source: s\n# origin: {origin}\n--- a/{file}\n+++ b/{file}\n@@ -1 +1 @@\n-{find}\n+{replace}\n"
        )
    }

    fn strip_generated_at(text: &str) -> String {
        text.lines()
            .map(|line| {
                if line.starts_with("生成时间：") {
                    "生成时间：<ts>".to_string()
                } else {
                    line.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn diff_snap_reports_changed_added_removed() {
        let root = unique("delta");
        let before_path = root.join("before.json");
        let after_path = root.join("after.json");
        fs::write(
            &before_path,
            json!({"entries": [
                {"slug": "alpha", "files": [{"path": "html/alpha/index.html", "sha256": "a1", "kind": "main"}]},
                {"slug": "beta", "files": [{"path": "html/beta/index.html", "sha256": "b1", "kind": "main"}]},
                {"slug": "gone", "files": [{"path": "html/gone/index.html", "sha256": "g1", "kind": "main"}]}
            ]})
            .to_string(),
        )
        .expect("before");
        fs::write(
            &after_path,
            json!({"entries": [
                {"slug": "alpha", "files": [{"path": "html/alpha/index.html", "sha256": "a1", "kind": "main"}]},
                {"slug": "beta", "files": [{"path": "html/beta/index.html", "sha256": "b2", "kind": "main"}]},
                {"slug": "gamma", "files": [{"path": "html/gamma/index.html", "sha256": "c1", "kind": "main"}]}
            ]})
            .to_string(),
        )
        .expect("after");
        let (_, before_doc) = read_entries(&before_path).expect("parse before");
        let (_, after_doc) = read_entries(&after_path).expect("parse after");
        let delta = diff_snap(&snap(&before_doc), &snap(&after_doc));
        assert_eq!(delta.changed, vec!["beta"]);
        assert_eq!(delta.added, vec!["gamma"]);
        assert_eq!(delta.removed, vec!["gone"]);
        assert_eq!(
            delta.to_value(),
            json!({"changed": ["beta"], "added": ["gamma"], "removed": ["gone"]})
        );
        assert_eq!(delta.counts_value(), json!({"changed": 1, "added": 1, "removed": 1}));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn patch_review_verdicts_follow_python_rules() {
        let root = unique("review");
        let pool = root.join("baseline").join("en-patches");
        fs::create_dir_all(&pool).expect("pool");
        for (slug, body) in [("a", "old x\n"), ("b", "new x\n"), ("c", "old old\n"), ("e", "old\n")] {
            let dir = root.join("html").join(slug);
            fs::create_dir_all(&dir).expect("html dir");
            fs::write(dir.join("index.html"), body).expect("html");
        }
        fs::write(
            pool.join("P-001.patch"),
            patch_text("P-001", "a", "html/a/index.html", 1, "upstream-typo", "old", "new"),
        )
        .expect("p1");
        fs::write(
            pool.join("P-002.patch"),
            patch_text("P-002", "b", "html/b/index.html", 1, "converter-gap", "old", "new"),
        )
        .expect("p2");
        fs::write(
            pool.join("P-003.patch"),
            patch_text("P-003", "c", "html/c/index.html", 1, "upstream-typo", "old", "new"),
        )
        .expect("p3");
        fs::write(
            pool.join("P-004.patch"),
            patch_text("P-004", "d", "html/d/index.html", 1, "upstream-typo", "old", "new"),
        )
        .expect("p4");
        fs::write(
            pool.join("P-005.patch"),
            patch_text("P-005", "e", "html/e/index.html", 2, "converter-gap", "old", "new"),
        )
        .expect("p5");
        let rows = review_patches(&root).expect("review");
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0].verdict, "有效");
        assert_eq!(rows[1].verdict, "已修复");
        assert_eq!(rows[2].verdict, "失配");
        assert_eq!(rows[3].verdict, "失配");
        assert_eq!(rows[4].verdict, "失配");
        assert_eq!(rows[0].hits, 1);
        assert_eq!(rows[2].hits, 2);
        assert_eq!(rows[3].hits, 0);
        assert_eq!(rows[4].origin, "converter-gap");
        assert_eq!(
            rows[0].to_value(),
            json!({
                "id": "P-001",
                "slug": "a",
                "origin": "upstream-typo",
                "expect": 1,
                "hits": 1,
                "verdict": "有效",
            })
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn render_report_md_matches_python_layout() {
        let report = json!({
            "schema": "sep-cn-phase12/1",
            "generated_at": "2026-12-17T00:00:00Z",
            "fetch": {"exit": 0, "json": {"total": 1}, "tail": []},
            "convert_retry": [
                {"slug": "x", "recovered": true, "exit": 0},
                {"slug": "y", "recovered": false, "exit": 1},
            ],
            "b3_rebuild": null,
            "delta": {"changed": ["beta", "gamma"], "added": [], "removed": []},
            "delta_counts": {"changed": 2, "added": 0, "removed": 0},
            "patches": {
                "summary": {"schema": "sep-cn-en-patches-dir/1", "mismatch": 0},
                "review": [
                    {"id": "P-1", "slug": "alpha", "origin": "upstream-typo", "expect": 1, "hits": 1, "verdict": "有效"},
                    {"id": "P-2", "slug": "beta", "origin": "converter-gap", "expect": 1, "hits": 0, "verdict": "已修复"},
                    {"id": "P-3", "slug": "gamma", "origin": "upstream-typo", "expect": 1, "hits": 2, "verdict": "失配"},
                ],
            },
            "fidelity": {"checked": 2, "issue_total": 0},
            "progress": {
                "entries": 3,
                "files_by_kind": {"main": 2, "supplement": 1},
                "yuanwen_md": 5,
                "b31": {"ok": 1, "fail": 0, "total": 1},
                "b32": {"counts": {"pool": 1}, "total": 1},
            },
        });
        let expected = concat!(
            "# 阶段 1.2 报告：HTML 重抓·基线更新·补丁复核·转换进度\n",
            "\n",
            "生成时间：2026-12-17T00:00:00Z\n",
            "\n",
            "## 一、抓取与差集\n",
            "\n",
            "| 项 | 值 |\n",
            "| --- | --- |\n",
            "| 抓取 | 执行 |\n",
            "| 变化件 | 2 |\n",
            "| 新增件 | 0 |\n",
            "| 移除件 | 0 |\n",
            "| 补转 | x 成功；y 仍失败 |\n",
            "\n",
            "变化清单（前 50）：`beta`、`gamma`\n",
            "\n",
            "## 二、补丁复核（必要性／有效性／一致性）\n",
            "\n",
            "| 补丁 | 词条 | 出处 | 命中/expect | 判定 |\n",
            "| --- | --- | --- | --- | --- |\n",
            "| P-1 | alpha | upstream-typo | 1/1 | **有效** |\n",
            "| P-2 | beta | converter-gap | 0/1 | **已修复** |\n",
            "| P-3 | gamma | upstream-typo | 2/1 | **失配** |\n",
            "\n",
            "一致性：INDEX／C2 准入／`git apply --check` 见 `check_en_patches` 汇总 {\"schema\": \"sep-cn-en-patches-dir/1\", \"mismatch\": 0}。\n",
            "\n",
            "## 三、转换进度\n",
            "\n",
            "| 指标 | 值 |\n",
            "| --- | --- |\n",
            "| I2 转换保真 | 2 件，issue 0 |\n",
            "| 钉账词条 | 3 |\n",
            "| yuanwen md | 5 |\n",
            "| B3.1 装配 | {'ok': 1, 'fail': 0, 'total': 1} |\n",
            "| B3.2 页面 | {'counts': {'pool': 1}, 'total': 1} |\n",
            "| 资产分类 | {'main': 2, 'supplement': 1} |\n",
            "\n",
            "## 四、判据\n",
            "\n",
            "* 有效＝命中数等于 expect；已修复＝命中 0 且 replace 已存在（可退役）；失配＝其余（转换层会硬失败）。\n",
            "* 补丁必要性以“上游是否修复”为准；一致性由 INDEX／C2／git apply 三面承载。\n"
        );
        assert_eq!(render_report_md(&report), expected);
    }

    #[test]
    fn json_pretty_matches_python_indent_one() {
        let value = json!({"a": {"b": [1, 2]}, "c": []});
        assert_eq!(
            json_dumps_pretty(&value),
            "{\n \"a\": {\n  \"b\": [\n   1,\n   2\n  ]\n },\n \"c\": []\n}"
        );
    }

    #[test]
    fn no_fetch_empty_fixture_writes_and_is_idempotent() {
        let root = empty_fixture("empty");
        let args = Phase12Args {
            fetch: false,
            ..Phase12Args::default()
        };
        let env = run(&root, args.clone());
        assert_eq!(env.command, "phase12");
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["phase"], "1.2");
        assert_eq!(env.data["ok"], true);
        assert_eq!(env.data["delta"], json!({"changed": 0, "added": 0, "removed": 0}));
        assert_eq!(env.data["patch_verdicts"], json!({}));
        assert_eq!(env.data["i2_issues"], 0);
        assert!(env.errors.is_empty());

        let res = root.join("specs/062-phase12-recheck/results");
        assert_eq!(
            fs::read(res.join("entries-before.json")).expect("before"),
            fs::read(root.join("baseline").join("entries.json")).expect("baseline")
        );
        assert!(!res.join("fetch-last.json").exists());
        let run_json: Value =
            serde_json::from_str(&fs::read_to_string(res.join("phase12-run.json")).expect("run json"))
                .expect("parse run json");
        assert_eq!(run_json["schema"], "sep-cn-phase12/1");
        assert!(run_json["fetch"].is_null());
        assert!(run_json["convert_retry"].is_null());
        assert!(run_json["b3_rebuild"].is_null());
        assert_eq!(run_json["patches"]["summary"]["mismatch"], 0);
        assert_eq!(run_json["fidelity"]["issue_total"], 0);
        assert_eq!(run_json["progress"]["entries"], 0);
        assert_eq!(run_json["progress"]["yuanwen_md"], 0);
        let md1 = fs::read_to_string(res.join("phase12-report.md")).expect("md");
        assert!(md1.starts_with("# 阶段 1.2 报告"));
        assert!(md1.contains("| 抓取 | 跳过（--no-fetch） |\n"));
        assert!(md1.ends_with('\n'));

        let env2 = run(&root, args.clone());
        assert_eq!(env2.exit_code, EXIT_OK, "{:?}", env2.errors);
        let md2 = fs::read_to_string(res.join("phase12-report.md")).expect("md2");
        assert_eq!(strip_generated_at(&md2), strip_generated_at(&md1));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn no_write_leaves_tree_untouched_and_still_reports() {
        let root = empty_fixture("dry");
        let out = root.join("dry-results");
        let args = Phase12Args {
            fetch: false,
            out_dir: Some(out.clone()),
            no_write: true,
            ..Phase12Args::default()
        };
        let env = run(&root, args.clone());
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["ok"], true);
        assert_eq!(env.data["delta"], json!({"changed": 0, "added": 0, "removed": 0}));
        assert!(!out.exists(), "no_write 不得创建 out_dir");
        assert!(!root.join("specs").exists(), "no_write 不得创建默认结果目录");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn no_fetch_minimal_fixture_patch_review_and_progress() {
        let root = unique("minimal");
        fs::create_dir_all(root.join("baseline").join("en-patches")).expect("pool");
        fs::create_dir_all(root.join("html").join("alpha")).expect("html");
        fs::write(root.join("html").join("alpha").join("index.html"), "oldline\n").expect("html");
        fs::write(
            root.join("baseline").join("entries.json"),
            json!({"schema": "sep-cn-baseline/1", "entries": [{
                "slug": "alpha",
                "files": [{"path": "html/alpha/index.html", "sha256": "abc", "kind": "main"}]
            }]})
            .to_string(),
        )
        .expect("entries");
        fs::write(
            root.join("baseline").join("en-patches").join("P-001.patch"),
            patch_text(
                "P-001",
                "alpha",
                "html/alpha/index.html",
                1,
                "upstream-typo",
                "oldline",
                "old line",
            ),
        )
        .expect("patch");
        crate::yuanwen::patches::refresh_index(&root.join("baseline").join("en-patches")).expect("refresh index");
        fs::create_dir_all(root.join("yuanwen").join("sub")).expect("yuanwen");
        fs::write(root.join("yuanwen").join("one.md"), "# a\n").expect("md1");
        fs::write(root.join("yuanwen").join("sub").join("two.md"), "# b\n").expect("md2");
        fs::write(root.join("yuanwen").join("ignored.txt"), "x\n").expect("txt");
        let scan_dir = root.join("specs").join("053-en-template-audit").join("results");
        fs::create_dir_all(&scan_dir).expect("scan dir");
        fs::write(
            scan_dir.join("assembly-scan-all.json"),
            json!({"ok": 3, "fail": 1, "total": 4}).to_string(),
        )
        .expect("scan");
        fs::write(
            scan_dir.join("page-scan-all.json"),
            json!({"counts": {"pool": 2}, "total": 4}).to_string(),
        )
        .expect("page scan");

        let args = Phase12Args {
            fetch: false,
            ..Phase12Args::default()
        };
        let env = run(&root, args.clone());
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["patch_verdicts"], json!({"有效": 1}));
        let res = root.join("specs/062-phase12-recheck/results");
        let run_json: Value =
            serde_json::from_str(&fs::read_to_string(res.join("phase12-run.json")).expect("run json")).expect("parse");
        assert_eq!(run_json["progress"]["entries"], 1);
        assert_eq!(run_json["progress"]["yuanwen_md"], 2);
        assert_eq!(run_json["progress"]["files_by_kind"], json!({"main": 1}));
        assert_eq!(run_json["progress"]["b31"], json!({"ok": 3, "fail": 1, "total": 4}));
        assert_eq!(run_json["progress"]["b32"], json!({"counts": {"pool": 2}, "total": 4}));
        let md = fs::read_to_string(res.join("phase12-report.md")).expect("md");
        assert!(md.contains("| P-001 | alpha | upstream-typo | 1/1 | **有效** |\n"));
        assert!(md.contains("| yuanwen md | 2 |\n"));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn cli_parses_phase12_flags_and_dispatches() {
        let root = empty_fixture("cli");
        let argv = vec![
            "sep",
            "--root",
            root.to_str().expect("path"),
            "phase12",
            "--no-fetch",
            "--no-write",
            "--config",
            "B",
            "--limit",
            "2",
            "--only",
            "alpha",
            "beta",
            "--no-convert",
            "--rebuild-b3",
        ];
        let cli = crate::Cli::try_parse_from(argv).expect("parse");
        match &cli.command {
            crate::Command::Phase12 {
                fetch,
                no_fetch,
                config,
                limit,
                only,
                no_convert,
                rebuild_b3,
                out_dir,
                no_write,
            } => {
                assert!(!*fetch);
                assert!(*no_fetch);
                assert_eq!(config, "B");
                assert_eq!(*limit, Some(2));
                assert_eq!(only, &vec!["alpha".to_string(), "beta".to_string()]);
                assert!(*no_convert);
                assert!(*rebuild_b3);
                assert!(out_dir.is_none());
                assert!(*no_write);
            }
            other => panic!("unexpected command: {other:?}"),
        }
        let env = crate::run(cli.command, &cli.root);
        assert_eq!(env.command, "phase12");
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["phase"], "1.2");
        assert!(!root.join("specs").exists());

        let cli_fetch = crate::Cli::try_parse_from(["sep", "phase12", "--fetch"]).expect("parse --fetch");
        assert!(matches!(
            cli_fetch.command,
            crate::Command::Phase12 {
                fetch: true,
                no_fetch: false,
                ..
            }
        ));
        fs::remove_dir_all(&root).ok();
    }

    fn tree_snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
        fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
            let Ok(rd) = fs::read_dir(dir) else {
                return;
            };
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    walk(base, &p, out);
                } else {
                    let rel = p.strip_prefix(base).unwrap_or(&p).to_string_lossy().replace('\\', "/");
                    out.insert(rel, fs::read(&p).unwrap_or_default());
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(root, root, &mut out);
        out
    }

    #[test]
    fn no_write_with_fetch_fails_without_touching_tree() {
        let root = empty_fixture("dry-fetch");
        fs::create_dir_all(root.join("html").join("alpha")).expect("html");
        fs::write(root.join("html").join("alpha").join("index.html"), "old\n").expect("html file");
        let before = tree_snapshot(&root);
        let out = root.join("dry-out");
        let args = Phase12Args {
            out_dir: Some(out.clone()),
            no_write: true,
            ..Phase12Args::default()
        };
        assert!(args.fetch, "默认 fetch=true");
        let env = run(&root, args);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert_eq!(env.data, Value::Null);
        assert_eq!(env.errors.len(), 1);
        assert_eq!(env.errors[0].code, "E_INPUT");
        assert!(
            env.errors[0].message.contains("--no-fetch"),
            "{}",
            env.errors[0].message
        );
        assert_eq!(tree_snapshot(&root), before, "--no-write 不得改动任何文件");
        assert!(!out.exists());
        assert!(!root.join("specs").exists());
        assert!(!root.join("script").exists());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn fetch_failure_marks_run_not_ok() {
        let root = empty_fixture("fetch-fail");
        let args = Phase12Args {
            only: vec!["bad slug".to_string()],
            ..Phase12Args::default()
        };
        assert!(args.fetch);
        let env = run(&root, args);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.errors);
        assert_eq!(env.data["ok"], false);
        let res = root.join("specs/062-phase12-recheck/results");
        let run_json: Value =
            serde_json::from_str(&fs::read_to_string(res.join("phase12-run.json")).expect("run json")).expect("parse");
        assert_eq!(run_json["fetch"]["exit"], EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn rebuild_b3_failure_marks_run_not_ok() {
        let root = unique("b3-fail");
        fs::create_dir_all(root.join("baseline")).expect("baseline");
        fs::write(
            root.join("baseline").join("entries.json"),
            "{\n \"schema\": \"sep-cn-baseline/1\",\n \"entries\": [{\"slug\": \"alpha\", \"files\": []}]\n}\n",
        )
        .expect("entries");
        write_empty_pool(&root);
        fs::create_dir_all(root.join("html").join("alpha")).expect("html dir");
        fs::write(root.join("html").join("alpha").join("index.html"), [0xffu8, 0xfe, 0xfd]).expect("bad html");
        let args = Phase12Args {
            fetch: false,
            rebuild_b3: true,
            ..Phase12Args::default()
        };
        let env = run(&root, args);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.errors);
        assert_eq!(env.data["ok"], false);
        let res = root.join("specs/062-phase12-recheck/results");
        let run_json: Value =
            serde_json::from_str(&fs::read_to_string(res.join("phase12-run.json")).expect("run json")).expect("parse");
        let rows = run_json["b3_rebuild"].as_array().expect("b3 rows");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["exit"], EXIT_DATA_ERROR);
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn compute_ok_requires_all_step_exits_ok() {
        let ok_rows = json!([{"step": "s", "exit": 0}]);
        assert!(compute_ok(true, true, true, &Value::Null, EXIT_OK, &Value::Null));
        assert!(compute_ok(true, true, true, &json!({"exit": 0}), EXIT_OK, &ok_rows));
        assert!(compute_ok(true, true, true, &json!({"exit": 0}), EXIT_OK, &json!([])));
        assert!(!compute_ok(true, true, true, &json!({"exit": 2}), EXIT_OK, &ok_rows));
        assert!(!compute_ok(
            true,
            true,
            true,
            &json!({"exit": 0}),
            EXIT_VIOLATION,
            &ok_rows
        ));
        assert!(!compute_ok(
            true,
            true,
            true,
            &json!({"exit": 0}),
            EXIT_OK,
            &json!([{"step": "s", "exit": 3}])
        ));
        assert!(!compute_ok(
            true,
            true,
            true,
            &json!({"exit": 0}),
            EXIT_OK,
            &json!([{"step": "s"}])
        ));
        assert!(!compute_ok(
            true,
            true,
            true,
            &json!({"exit": 0}),
            EXIT_OK,
            &json!([{"step": "a", "exit": 0}, {"step": "b", "exit": 1}])
        ));
        assert!(!compute_ok(false, true, true, &Value::Null, EXIT_OK, &Value::Null));
        assert!(!compute_ok(true, false, true, &Value::Null, EXIT_OK, &Value::Null));
        assert!(!compute_ok(true, true, false, &Value::Null, EXIT_OK, &Value::Null));
    }
}
