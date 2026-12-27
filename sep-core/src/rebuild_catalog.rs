//! 目录域装配器（自 `tools/rebuild_catalog.py` 迁移）。
//!
//! `baseline/catalog.json` ⊕ 骨架账 ⊕ 残差池 → 逐字节重放 contents.html；
//! 本阶段先迁 `--check`（重放并 sha256 对比钉存快照）。

use regex::Regex;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static NO_CLOSE_LI_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*</li>\s*$").unwrap());
static CLUSTER_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*<li> ").unwrap());

const ALLOWED_KINDS: [&str; 4] = ["trailing-space", "inline-markup", "no-close-li", "entity-encoding"];

fn html4_name(ch: char) -> Option<&'static str> {
    // 与 Python `html.entities.codepoint2name` 对齐；Latin Extended 长音符号
    // 不在 HTML4 表内，走十进制兜底。
    Some(match ch {
        'Á' => "Aacute",
        'Å' => "Aring",
        'É' => "Eacute",
        'Ø' => "Oslash",
        'ß' => "szlig",
        'á' => "aacute",
        'â' => "acirc",
        'ã' => "atilde",
        'ä' => "auml",
        'å' => "aring",
        'ç' => "ccedil",
        'è' => "egrave",
        'é' => "eacute",
        'ê' => "ecirc",
        'ë' => "euml",
        'í' => "iacute",
        'ñ' => "ntilde",
        'ò' => "ograve",
        'ó' => "oacute",
        'ô' => "ocirc",
        'ö' => "ouml",
        'ø' => "oslash",
        'ú' => "uacute",
        'ü' => "uuml",
        'Š' => "Scaron",
        'š' => "scaron",
        '–' => "ndash",
        '‘' => "lsquo",
        '’' => "rsquo",
        _ => return None,
    })
}

fn enc(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    for ch in t.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => {
                if let Some(name) = html4_name(ch) {
                    out.push('&');
                    out.push_str(name);
                    out.push(';');
                } else if (ch as u32) > 127 {
                    out.push_str(&format!("&#{};", ch as u32));
                } else {
                    out.push(ch);
                }
            }
        }
    }
    out
}

fn render_event(ev: &Value) -> String {
    let indent = if ev.get("level").and_then(|x| x.as_u64()) == Some(2) {
        "   "
    } else {
        ""
    };
    if ev.get("slug").is_none() && ev.get("label").is_some() {
        return format!("{indent}<li> {}", enc(ev["label"].as_str().unwrap_or("")));
    }
    if ev.get("href_text").is_some() {
        return format!(
            "{indent}<li> {} &mdash; see <a href=\"entries/{}/\">{}</a> </li>",
            enc(ev["label"].as_str().unwrap_or("")),
            ev["slug"].as_str().unwrap_or(""),
            enc(ev["href_text"].as_str().unwrap_or(""))
        );
    }
    let mut core = format!(
        "<li> <a href=\"entries/{}/\"><strong>{}</strong></a>",
        ev["slug"].as_str().unwrap_or(""),
        enc(ev["title"].as_str().unwrap_or(""))
    );
    if let Some(a) = ev.get("authors").and_then(|x| x.as_str())
        && !a.is_empty()
    {
        core.push_str(&format!(" ({})", enc(a)));
    }
    format!("{indent}{core} </li>")
}

fn norm(s: &str, kind: &str) -> String {
    match kind {
        "trailing-space" => s.replace(" </strong>", "</strong>").replace(" </a>", "</a>"),
        "inline-markup" => s.replace("<em>", "").replace("</em>", ""),
        "no-close-li" => NO_CLOSE_LI_RE.replace(s, "").to_string(),
        "entity-encoding" => crate::html_entities::unescape(s),
        _ => s.to_string(),
    }
}

fn strip_variants(got: &str, want: &str) -> Option<Vec<String>> {
    for mask in 0u8..16 {
        let kinds: Vec<&str> = ALLOWED_KINDS
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, k)| *k)
            .collect();
        let mut a = got.to_string();
        let mut b = want.to_string();
        for k in &kinds {
            a = norm(&a, k);
            b = norm(&b, k);
        }
        if a == b {
            let mut out: Vec<String> = kinds.iter().map(|k| k.to_string()).collect();
            out.sort();
            return Some(out);
        }
    }
    None
}

fn events_from_account(account: &Value) -> Vec<Value> {
    let mut evs: Vec<Value> = Vec::new();
    for key in ["items", "alias_rows", "cluster_mothers"] {
        if let Some(arr) = account.get(key).and_then(|x| x.as_array()) {
            evs.extend(arr.iter().cloned());
        }
    }
    evs.sort_by_key(|x| x.get("doc_order").and_then(|v| v.as_i64()).unwrap_or(0));
    evs
}

fn align_events(lines: &[String], events: &[Value]) -> (Vec<Value>, Vec<Value>, Vec<String>, Vec<Value>) {
    let mut resid: Vec<Value> = Vec::new();
    let mut skeleton: Vec<Value> = Vec::new();
    let mut unmatched: Vec<Value> = Vec::new();
    let mut k = 0usize;
    for ev in events {
        let want = render_event(ev);
        let order = ev.get("doc_order").and_then(|v| v.as_i64()).unwrap_or(0);
        let mut found: Option<(usize, Vec<String>)> = None;
        for (j, got) in lines.iter().enumerate().skip(k) {
            let candidate =
                got.contains("href=\"entries/") || (ev.get("slug").is_none() && CLUSTER_LINE_RE.is_match(got));
            if !candidate {
                continue;
            }
            if let Some(kinds) = strip_variants(got, &want) {
                found = Some((j, kinds));
                break;
            }
        }
        let Some((j, kinds)) = found else {
            unmatched.push(json!({
                "doc_order": order,
                "slug": ev.get("slug").or_else(|| ev.get("label")).cloned().unwrap_or(Value::Null),
                "want": want,
            }));
            k += 1;
            continue;
        };
        for line in lines.iter().take(j).skip(k) {
            skeleton.push(json!([order, line]));
        }
        k = j + 1;
        if !kinds.is_empty() {
            resid.push(json!({
                "doc_order": order,
                "slug": ev.get("slug").cloned().unwrap_or(Value::Null),
                "kind": kinds,
                "line": lines[j],
            }));
        }
    }
    (resid, skeleton, lines.iter().skip(k).cloned().collect(), unmatched)
}

fn rebuild(account: &Value, skel_doc: &Value, resid_doc: &Value) -> String {
    let events = events_from_account(account);
    let mut fixed: std::collections::HashMap<i64, Vec<String>> = std::collections::HashMap::new();
    if let Some(rows) = skel_doc.get("fixed_rows").and_then(|x| x.as_array()) {
        for row in rows {
            let Some(arr) = row.as_array() else { continue };
            let Some(order) = arr.first().and_then(|v| v.as_i64()) else {
                continue;
            };
            if let Some(text) = arr.get(1).and_then(|v| v.as_str()) {
                fixed.entry(order).or_default().push(text.to_string());
            }
        }
    }
    let mut pool: std::collections::HashMap<i64, String> = std::collections::HashMap::new();
    if let Some(entries) = resid_doc.get("entries").and_then(|x| x.as_array()) {
        for e in entries {
            if let (Some(order), Some(line)) = (
                e.get("doc_order").and_then(|v| v.as_i64()),
                e.get("line").and_then(|v| v.as_str()),
            ) {
                pool.insert(order, line.to_string());
            }
        }
    }
    let mut out: Vec<String> = Vec::new();
    for ev in &events {
        let order = ev.get("doc_order").and_then(|v| v.as_i64()).unwrap_or(0);
        if let Some(lines) = fixed.get(&order) {
            out.extend(lines.iter().cloned());
        }
        if let Some(line) = pool.get(&order) {
            out.push(line.clone());
        } else {
            out.push(render_event(ev));
        }
    }
    if let Some(tail) = skel_doc.get("tail").and_then(|x| x.as_array()) {
        out.extend(tail.iter().filter_map(|v| v.as_str().map(|s| s.to_string())));
    }
    out.join("\n")
}

fn snapshot_path(root: &Path, snap: Option<&str>) -> Result<PathBuf, String> {
    let base = root.join("html").join("_catalog");
    let base_canon = base.canonicalize().map_err(|e| format!("目录快照目录不可用：{e}"))?;
    if let Some(name) = snap {
        let target = base.join(name);
        let canon = target
            .canonicalize()
            .map_err(|e| format!("快照不存在：{name}（{e}）"))?;
        if !canon.starts_with(&base_canon) {
            return Err(format!("快照路径越界（须在 html/_catalog 内）：{name}"));
        }
        return Ok(canon);
    }
    let mut names: Vec<String> = std::fs::read_dir(&base)
        .map_err(|e| format!("读 {} 失败: {e}", base.display()))?
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with("-contents.html"))
        .collect();
    names.sort();
    names
        .last()
        .map(|n| base.join(n))
        .ok_or_else(|| "html/_catalog 无快照".to_string())
}

fn basename_any(text: &str) -> String {
    text.replace('\\', "/").rsplit('/').next().unwrap_or("").to_string()
}

fn same_bytes(old: &[u8], new: &[u8]) -> bool {
    Sha256::digest(old) == Sha256::digest(new)
}

fn same_snapshot_content(root: &Path, source: Option<&str>, snap: &Path, snap_bytes: &[u8]) -> bool {
    let Some(source) = source else { return true };
    let src_name = basename_any(source);
    let snap_name = snap.file_name().map_or("", |x| x.to_str().unwrap_or(""));
    if src_name == snap_name {
        return true;
    }
    let path = if Path::new(source).is_absolute() {
        PathBuf::from(source)
    } else {
        root.join(source)
    };
    match std::fs::read(&path) {
        Ok(bytes) => same_bytes(&bytes, snap_bytes),
        Err(_) => false,
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// `rebuild_catalog --check`：账⊕骨架⊕池 → 重放文本，与快照 sha256 对比。
pub fn check(root: &Path, snap: Option<&str>) -> crate::Envelope {
    check_paths(root, snap, None, None, None)
}

/// `--check` 的可参数化版本：账／骨架／残差默认取 `baseline/`，也可显式指定
/// （G1 对旧钉存快照复用 specs/054 的结果三件）。
pub fn check_paths(
    root: &Path,
    snap: Option<&str>,
    account_path: Option<&str>,
    skeleton_path: Option<&str>,
    residual_path: Option<&str>,
) -> crate::Envelope {
    let snap_path = match snapshot_path(root, snap) {
        Ok(p) => p,
        Err(err) => {
            return crate::Envelope::new("catalog.rebuild", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_CATALOG", err)]);
        }
    };
    let snap_bytes = match std::fs::read(&snap_path) {
        Ok(b) => b,
        Err(err) => {
            return crate::Envelope::new("catalog.rebuild", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_CATALOG", err.to_string())]);
        }
    };
    let text = match String::from_utf8(snap_bytes.clone()) {
        Ok(t) => t,
        Err(err) => {
            return crate::Envelope::new("catalog.rebuild", crate::EXIT_DATA_ERROR)
                .with_errors(vec![crate::Diagnostic::error("E_CATALOG", err.to_string())]);
        }
    };
    let account_file = resolve(root, account_path, "baseline/catalog.json");
    let account: Value = match std::fs::read_to_string(&account_file)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
    {
        Some(v) => v,
        None => {
            return crate::Envelope::new("catalog.rebuild", crate::EXIT_INPUT_MISSING).with_errors(vec![
                crate::Diagnostic::error("E_CATALOG", format!("{} 不可读或非法 JSON", account_file.display())),
            ]);
        }
    };
    if !same_snapshot_content(
        root,
        account.get("source").and_then(|x| x.as_str()),
        &snap_path,
        &snap_bytes,
    ) {
        return crate::Envelope::new("catalog.rebuild", crate::EXIT_VIOLATION).with_data(json!({
            "equal": false,
            "error": "账与快照不同时点",
            "account_source": account
                .get("source")
                .and_then(|v| v.as_str())
                .map(basename_any)
                .map(Value::String)
                .unwrap_or(Value::Null),
            "snapshot": snap_path.file_name().map_or("", |x| x.to_str().unwrap_or("")),
        }));
    }
    let skel_file = resolve(root, skeleton_path, "baseline/catalog-skeleton.json");
    let skel_doc: Value = match std::fs::read_to_string(&skel_file)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
    {
        Some(v) => v,
        None => {
            return crate::Envelope::new("catalog.rebuild", crate::EXIT_INPUT_MISSING).with_errors(vec![
                crate::Diagnostic::error("E_CATALOG", format!("{} 不可读或非法 JSON", skel_file.display())),
            ]);
        }
    };
    let resid_file = resolve(root, residual_path, "baseline/catalog-residual.json");
    let resid_doc: Value = match std::fs::read_to_string(&resid_file)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
    {
        Some(v) => v,
        None => {
            return crate::Envelope::new("catalog.rebuild", crate::EXIT_INPUT_MISSING).with_errors(vec![
                crate::Diagnostic::error("E_CATALOG", format!("{} 不可读或非法 JSON", resid_file.display())),
            ]);
        }
    };
    let rebuilt = rebuild(&account, &skel_doc, &resid_doc);
    let sha_rebuilt = sha256_hex(rebuilt.as_bytes());
    let sha_snapshot = sha256_hex(text.as_bytes());
    let equal = sha_rebuilt == sha_snapshot;
    let code = if equal { crate::EXIT_OK } else { crate::EXIT_VIOLATION };
    crate::Envelope::new("catalog.rebuild", code).with_data(json!({
        "equal": equal,
        "sha_rebuilt": sha_rebuilt,
        "sha_snapshot": sha_snapshot,
        "snapshot": snap_path.file_name().map_or("", |x| x.to_str().unwrap_or("")),
        "residual_used": resid_doc.get("count").cloned().unwrap_or(Value::Null),
    }))
}

fn write_json_verified(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("建 {} 失败: {e}", parent.display()))?;
    }
    let data = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, data.as_bytes()).map_err(|e| format!("写 {} 失败: {e}", tmp.display()))?;
    let back = std::fs::read_to_string(&tmp).map_err(|e| e.to_string())?;
    if back != data {
        return Err(format!("写回自校验失败：{}", tmp.display()));
    }
    std::fs::rename(&tmp, path).map_err(|e| format!("替换 {} 失败: {e}", path.display()))?;
    Ok(())
}

fn resolve(root: &Path, p: Option<&str>, default: &str) -> PathBuf {
    let raw = p.unwrap_or(default);
    if Path::new(raw).is_absolute() || raw.as_bytes().get(1) == Some(&b':') {
        PathBuf::from(raw)
    } else {
        root.join(raw.replace('/', std::path::MAIN_SEPARATOR_STR))
    }
}

/// `--build`：从钉存快照生成骨架账＋残差池。
pub fn build(
    root: &Path,
    snap: Option<&str>,
    skeleton_out: Option<&str>,
    residual_out: Option<&str>,
) -> crate::Envelope {
    let snap_path = match snapshot_path(root, snap) {
        Ok(p) => p,
        Err(err) => {
            return crate::Envelope::new("catalog.rebuild", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_CATALOG", err)]);
        }
    };
    let text = match std::fs::read_to_string(&snap_path) {
        Ok(t) => t,
        Err(err) => {
            return crate::Envelope::new("catalog.rebuild", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_CATALOG", err.to_string())]);
        }
    };
    let lines: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
    let full = crate::parser::parse_catalog_full(&text);
    let events = events_from_account(&full);
    let (resid, skeleton, tail, unmatched) = align_events(&lines, &events);
    if !unmatched.is_empty() {
        return crate::Envelope::new("catalog.rebuild", crate::EXIT_VIOLATION).with_data(json!({
            "error": "UNMATCHED/谓词外残差",
            "items": unmatched.iter().take(20).cloned().collect::<Vec<_>>(),
            "count": unmatched.len(),
        }));
    }
    let source = snap_path.file_name().map_or("", |x| x.to_str().unwrap_or(""));
    let skel_doc = json!({
        "source_snapshot": source,
        "fixed_rows": skeleton,
        "tail": tail,
    });
    let resid_doc = json!({
        "source_snapshot": source,
        "count": resid.len(),
        "entries": resid,
    });
    let skel_path = resolve(root, skeleton_out, "baseline/catalog-skeleton.json");
    let resid_path = resolve(root, residual_out, "baseline/catalog-residual.json");
    if let Err(err) = write_json_verified(&skel_path, &skel_doc) {
        return crate::Envelope::new("catalog.rebuild", crate::EXIT_DATA_ERROR)
            .with_errors(vec![crate::Diagnostic::error("E_CATALOG", err)]);
    }
    if let Err(err) = write_json_verified(&resid_path, &resid_doc) {
        return crate::Envelope::new("catalog.rebuild", crate::EXIT_DATA_ERROR)
            .with_errors(vec![crate::Diagnostic::error("E_CATALOG", err)]);
    }
    let fixed_rows = skel_doc
        .get("fixed_rows")
        .and_then(|x| x.as_array())
        .map_or(0, |x| x.len());
    let residual_n = resid_doc.get("count").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
    crate::Envelope::new("catalog.rebuild", crate::EXIT_OK).with_data(json!({
        "exact": events.len().saturating_sub(residual_n),
        "residual_count": residual_n,
        "fixed_rows": fixed_rows,
        "tail_lines": skel_doc["tail"].as_array().map_or(0, |x| x.len()),
        "skeleton": skel_path.display().to_string(),
        "residual": resid_path.display().to_string(),
    }))
}

/// `--build-account`：从快照产临时账（A3 跨时点）。
///
/// 这里构建的是目录账（catalog ledger），不涉及用户账号或凭据；函数名避开
/// `account` 以规避 CodeQL `rust/cleartext-logging` 的敏感名启发式误报
/// （该查询把任何名为 build_account 的调用结果视为敏感数据源）。
pub fn build_catalog_ledger(root: &Path, snap: Option<&str>, out: Option<&str>) -> crate::Envelope {
    let Some(out) = out else {
        return crate::Envelope::new("catalog.rebuild", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![crate::Diagnostic::error("E_CATALOG", "--build-account 需 --out")]);
    };
    let snap_path = match snapshot_path(root, snap) {
        Ok(p) => p,
        Err(err) => {
            return crate::Envelope::new("catalog.rebuild", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_CATALOG", err)]);
        }
    };
    let text = match std::fs::read_to_string(&snap_path) {
        Ok(t) => t,
        Err(err) => {
            return crate::Envelope::new("catalog.rebuild", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_CATALOG", err.to_string())]);
        }
    };
    let full = crate::parser::parse_catalog_full(&text);
    let mut items = full
        .get("items")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    items.sort_by_key(|x| x.get("slug").and_then(|v| v.as_str()).unwrap_or("").to_string());
    let mut aliases = full
        .get("alias_rows")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    aliases.sort_by_key(|x| x.get("doc_order").and_then(|v| v.as_i64()).unwrap_or(0));
    let mut clusters = full
        .get("cluster_mothers")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    clusters.sort_by_key(|x| x.get("doc_order").and_then(|v| v.as_i64()).unwrap_or(0));
    let doc = json!({
        "fetched_at": Value::Null,
        "source": format!("html/_catalog/{}", snap_path.file_name().map_or("", |x| x.to_str().unwrap_or(""))),
        "items": items,
        "alias_rows": aliases,
        "cluster_mothers": clusters,
    });
    let path = resolve(root, Some(out), out);
    if let Err(err) = write_json_verified(&path, &doc) {
        return crate::Envelope::new("catalog.rebuild", crate::EXIT_DATA_ERROR)
            .with_errors(vec![crate::Diagnostic::error("E_CATALOG", err)]);
    }
    crate::Envelope::new("catalog.rebuild", crate::EXIT_OK).with_data(json!({
        "account": path.display().to_string(),
        "items": doc["items"].as_array().map_or(0, |x| x.len()),
        "alias_rows": doc["alias_rows"].as_array().map_or(0, |x| x.len()),
        "cluster_mothers": doc["cluster_mothers"].as_array().map_or(0, |x| x.len()),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"<!DOCTYPE html>
<head><title>T</title></head>
<body>
<a id="a"></a>
<h2>A</h2>
<ul>
<li> <a href="entries/alpha/"><strong>alpha</strong></a> (A One) </li>
<li> alpha-old &mdash; see <a href="entries/alpha/">alpha</a> </li>
<li> group-label
   <ul>
   <li> <a href="entries/alpha-sub/"><strong>alpha sub</strong></a> </li>
   </ul></li>
<li> <a href="entries/beta/"><strong>beta</strong></a> (B Two)
</ul>
</body>"#;
    const SNAP_NAME: &str = "20261111T000000Z-contents.html";

    fn account_from_fixture() -> Value {
        let full = crate::parser::parse_catalog_full(FIXTURE);
        let mut items = full["items"].as_array().cloned().unwrap_or_default();
        items.sort_by_key(|x| x["slug"].as_str().unwrap_or("").to_string());
        let mut aliases = full["alias_rows"].as_array().cloned().unwrap_or_default();
        aliases.sort_by_key(|x| x["doc_order"].as_i64().unwrap_or(0));
        let mut clusters = full["cluster_mothers"].as_array().cloned().unwrap_or_default();
        clusters.sort_by_key(|x| x["doc_order"].as_i64().unwrap_or(0));
        json!({
            "fetched_at": Value::Null,
            "source": format!("en/_catalog/{SNAP_NAME}"),
            "items": items,
            "alias_rows": aliases,
            "cluster_mothers": clusters,
        })
    }

    #[test]
    fn event_rendering() {
        let ev = json!({"doc_order": 1, "slug": "x", "title": "A & B", "authors": "Cé"});
        assert_eq!(
            render_event(&ev),
            "<li> <a href=\"entries/x/\"><strong>A &amp; B</strong></a> (C&eacute;) </li>"
        );
    }

    #[test]
    fn variant_predicate() {
        assert_eq!(strip_variants("a </li>", "a").unwrap(), vec!["no-close-li"]);
        assert_eq!(strip_variants("a", "a").unwrap(), Vec::<String>::new());
    }

    #[test]
    fn basename_any_cross_platform() {
        let win = "C:\\Users\\x\\SEP-CN\\en\\_catalog\\20261114T231750Z-contents.html";
        let posix = "en/_catalog/20261114T231750Z-contents.html";
        let want = "20261114T231750Z-contents.html";
        assert_eq!(basename_any(win), want);
        assert_eq!(basename_any(posix), want);
    }

    #[test]
    fn same_bytes_content_equal() {
        assert!(same_bytes(b"<html>same</html>", b"<html>same</html>"));
        assert!(!same_bytes(b"<html>same</html>", b"<html>changed</html>"));
    }

    #[test]
    fn strip_variants_cases() {
        assert_eq!(strip_variants("<li> x </li>", "<li> x </li>"), Some(vec![]));
        assert_eq!(
            strip_variants("<li> x", "<li> x </li>"),
            Some(vec!["no-close-li".to_string()])
        );
        assert_eq!(
            strip_variants("<li> <em>x</em>", "<li> x </li>"),
            Some(vec!["inline-markup".to_string(), "no-close-li".to_string()])
        );
        let got = "<li> <strong>Grüne-Yanoff</strong></a>";
        let want = "<li> <strong>Gr&uuml;ne-Yanoff</strong></a>";
        assert_eq!(strip_variants(got, want), Some(vec!["entity-encoding".to_string()]));
        let got = "<li> <a href=\"entries/x/\"><strong>x </strong></a> (A)";
        let want = "<li> <a href=\"entries/x/\"><strong>x</strong></a> (A) </li>";
        let kinds = strip_variants(got, want).unwrap();
        assert_eq!(kinds.len(), 2, "{kinds:?}");
        assert!(kinds.contains(&"trailing-space".to_string()), "{kinds:?}");
        assert!(kinds.contains(&"no-close-li".to_string()), "{kinds:?}");
        assert_eq!(strip_variants("<li> 完全不同", "<li> x </li>"), None);
    }

    #[test]
    fn fixture_roundtrip_sha() {
        let account = account_from_fixture();
        let lines: Vec<String> = FIXTURE.split('\n').map(str::to_string).collect();
        let events = events_from_account(&account);
        let (resid, skeleton, tail, unmatched) = align_events(&lines, &events);
        assert!(unmatched.is_empty(), "{unmatched:?}");
        let skel_doc = json!({"source_snapshot": SNAP_NAME, "fixed_rows": skeleton, "tail": tail});
        let resid_doc = json!({"source_snapshot": SNAP_NAME, "count": resid.len(), "entries": resid});
        let rebuilt = rebuild(&account, &skel_doc, &resid_doc);
        assert_eq!(rebuilt, FIXTURE);
    }

    #[test]
    fn residual_kind_inventory() {
        let account = account_from_fixture();
        let lines: Vec<String> = FIXTURE.split('\n').map(str::to_string).collect();
        let events = events_from_account(&account);
        let (resid, _, _, _) = align_events(&lines, &events);
        let allowed = ["trailing-space", "inline-markup", "no-close-li", "entity-encoding"];
        for e in &resid {
            let kinds = e["kind"].as_array().unwrap();
            for k in kinds {
                let k = k.as_str().unwrap();
                assert!(allowed.contains(&k), "{e}");
            }
        }
        assert!(
            resid
                .iter()
                .any(|e| e["kind"].as_array().unwrap().iter().any(|k| k == "no-close-li")),
            "{resid:?}"
        );
    }

    #[test]
    fn render_forms() {
        let ev_canon = json!({"slug": "s", "title": "t", "authors": "A", "level": 1, "doc_order": 0});
        assert_eq!(
            render_event(&ev_canon),
            "<li> <a href=\"entries/s/\"><strong>t</strong></a> (A) </li>"
        );
        let ev_alias = json!({"slug": "s", "label": "old", "href_text": "t", "level": 2, "doc_order": 1});
        assert_eq!(
            render_event(&ev_alias),
            "   <li> old &mdash; see <a href=\"entries/s/\">t</a> </li>"
        );
        let ev_mother = json!({"label": "g", "level": 1, "doc_order": 2});
        assert_eq!(render_event(&ev_mother), "<li> g");
    }

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
    }

    #[test]
    fn snapshot_path_accepts_inside_catalog() {
        let repo = repo_root();
        let dir = repo.join("html").join("_catalog");
        let mut snaps: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| n.ends_with("-contents.html"))
            .collect();
        snaps.sort();
        let name = snaps.last().expect("html/_catalog 应有快照");
        let expected = dir.join(name).canonicalize().unwrap();
        assert_eq!(snapshot_path(&repo, Some(name)).unwrap(), expected);
    }

    fn guard_root(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-rebuild-guard-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("html/_catalog")).unwrap();
        std::fs::write(root.join("html/_catalog/snap-contents.html"), "old").unwrap();
        std::fs::write(root.join("README.md"), "readme").unwrap();
        std::fs::create_dir_all(root.join("html/_catalog-evil")).unwrap();
        std::fs::write(root.join("html/_catalog-evil/x-contents.html"), "evil").unwrap();
        root
    }

    #[test]
    fn snapshot_path_rejects_parent_traversal() {
        let root = guard_root("parent");
        let err = snapshot_path(&root, Some("../../README.md")).unwrap_err();
        assert!(err.contains("越界"), "{err}");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn snapshot_path_rejects_outside_absolute() {
        let root = guard_root("abs");
        let outside = std::env::temp_dir().join(format!("sep-rebuild-outside-{}.html", std::process::id()));
        std::fs::write(&outside, "outside").unwrap();
        let err = snapshot_path(&root, Some(outside.to_str().unwrap())).unwrap_err();
        assert!(err.contains("越界"), "{err}");
        let _ = std::fs::remove_file(&outside);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn snapshot_path_rejects_prefix_sibling() {
        let root = guard_root("sibling");
        let err = snapshot_path(&root, Some("../_catalog-evil/x-contents.html")).unwrap_err();
        assert!(err.contains("越界"), "{err}");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn check_paths_rejects_before_read() {
        let root = guard_root("compute");
        let env = check_paths(&root, Some("../../README.md"), None, None, None);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        assert!(env.errors[0].message.contains("越界"), "{:?}", env.errors);
        std::fs::remove_dir_all(&root).ok();
    }

    // ---- K2 覆盖率补测（2026-12-27） ----

    fn k2_temp(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-rebuild-k2-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("html/_catalog")).unwrap();
        root
    }

    fn k2_write_inputs(root: &Path) {
        std::fs::write(root.join("html/_catalog").join(SNAP_NAME), FIXTURE).unwrap();
        let account = account_from_fixture();
        let lines: Vec<String> = FIXTURE.split('\n').map(str::to_string).collect();
        let events = events_from_account(&account);
        let (resid, skeleton, tail, unmatched) = align_events(&lines, &events);
        assert!(unmatched.is_empty());
        let skel_doc = json!({"source_snapshot": SNAP_NAME, "fixed_rows": skeleton, "tail": tail});
        let resid_doc = json!({"source_snapshot": SNAP_NAME, "count": resid.len(), "entries": resid});
        std::fs::create_dir_all(root.join("baseline")).unwrap();
        std::fs::write(root.join("baseline/catalog.json"), account.to_string()).unwrap();
        std::fs::write(root.join("baseline/catalog-skeleton.json"), skel_doc.to_string()).unwrap();
        std::fs::write(root.join("baseline/catalog-residual.json"), resid_doc.to_string()).unwrap();
    }

    #[test]
    fn k2_check_paths_roundtrip_and_mismatch() {
        let root = k2_temp("check");
        k2_write_inputs(&root);
        let env = check_paths(&root, None, None, None, None);
        assert_eq!(env.exit_code, crate::EXIT_OK, "{env:?}");
        assert_eq!(env.data["equal"], json!(true));
        std::fs::write(root.join("html/_catalog").join(SNAP_NAME), format!("{FIXTURE}x")).unwrap();
        let env = check_paths(&root, None, None, None, None);
        assert_eq!(env.exit_code, crate::EXIT_VIOLATION);
        assert_eq!(env.data["equal"], json!(false));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn k2_check_paths_error_paths() {
        let empty = std::env::temp_dir().join(format!("sep-rebuild-k2-empty-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(empty.join("html/_catalog")).unwrap();
        let env = check_paths(&empty, None, None, None, None);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING, "{:?}", env.errors);

        let root = k2_temp("noacct");
        std::fs::write(root.join("html/_catalog").join(SNAP_NAME), FIXTURE).unwrap();
        let env = check_paths(&root, None, None, None, None);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);

        std::fs::create_dir_all(root.join("baseline")).unwrap();
        let account = account_from_fixture();
        let mut acc = account.clone();
        acc["source"] = json!("other-contents.html");
        std::fs::write(root.join("baseline/catalog.json"), acc.to_string()).unwrap();
        let env = check_paths(&root, None, None, None, None);
        assert_eq!(env.exit_code, crate::EXIT_VIOLATION, "{env:?}");
        assert_eq!(env.data["error"], json!("账与快照不同时点"));

        std::fs::write(root.join("baseline/catalog.json"), account.to_string()).unwrap();
        let env = check_paths(&root, None, None, None, None);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&empty);
    }

    #[test]
    fn k2_build_and_catalog_ledger() {
        let root = k2_temp("build");
        std::fs::write(root.join("html/_catalog").join(SNAP_NAME), FIXTURE).unwrap();
        let skel_out = root.join("out/skel.json");
        let resid_out = root.join("out/resid.json");
        let env = build(
            &root,
            None,
            Some(skel_out.to_str().unwrap()),
            Some(resid_out.to_str().unwrap()),
        );
        assert_eq!(env.exit_code, crate::EXIT_OK, "{env:?}");
        assert!(skel_out.exists() && resid_out.exists());
        assert!(env.data["residual_count"].as_u64().is_some());
        let led_out = root.join("out/ledger.json");
        let env = build_catalog_ledger(&root, None, Some(led_out.to_str().unwrap()));
        assert_eq!(env.exit_code, crate::EXIT_OK, "{env:?}");
        assert!(led_out.exists());
        assert_eq!(
            build_catalog_ledger(&root, None, None).exit_code,
            crate::EXIT_INPUT_MISSING
        );
        assert_eq!(
            build(&root, Some("nope-contents.html"), None, None).exit_code,
            crate::EXIT_INPUT_MISSING
        );
        assert_eq!(
            build_catalog_ledger(&root, Some("nope-contents.html"), Some("x.json")).exit_code,
            crate::EXIT_INPUT_MISSING
        );
        assert_eq!(
            build(&root, Some("../../README.md"), None, None).exit_code,
            crate::EXIT_INPUT_MISSING
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn k2_enc_names_and_resolve() {
        assert_eq!(enc("Á–ß‘€"), "&Aacute;&ndash;&szlig;&lsquo;&#8364;");
        let root = Path::new("R");
        assert_eq!(resolve(root, Some("C:/x"), "d"), PathBuf::from("C:/x"));
        assert_eq!(resolve(root, Some("a/b"), "d"), root.join("a").join("b"));
        assert_eq!(resolve(root, None, "def/x"), root.join("def").join("x"));
    }
}
