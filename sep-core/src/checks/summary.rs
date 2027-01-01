use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::json;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

const CJK_MIN: char = '\u{4e00}';
const CJK_MAX: char = '\u{9fff}';
const PUNCT_MIN: char = '\u{3000}';
const PUNCT_MAX: char = '\u{303f}';
const FULL_MIN: char = '\u{ff00}';
const FULL_MAX: char = '\u{ffef}';

#[derive(Debug, Serialize)]
struct Mismatch {
    path: String,
    summary: String,
    h1: String,
}

#[derive(Debug, Serialize)]
struct Dup {
    path: String,
    count: usize,
}

#[derive(Debug, Serialize)]
struct AliasFrag {
    line: usize,
    fragment: String,
}

#[derive(Debug, Serialize)]
struct NavEmpty {
    line: usize,
    title: String,
}

#[derive(Debug, Serialize)]
struct Report {
    entries: usize,
    nav_groups: usize,
    paths_by_top_dir: BTreeMap<String, usize>,
    indent_levels: BTreeMap<String, usize>,
    missing: Vec<String>,
    orphans: Vec<String>,
    bad_names: Vec<String>,
    duplicates: Vec<Dup>,
    frontmatter: Vec<String>,
    near_empty: usize,
    h1_mismatch: Vec<Mismatch>,
    alias_fragments: Vec<AliasFrag>,
    empty_nav_groups: Vec<NavEmpty>,
    unparsed: usize,
    hard: usize,
    ok: bool,
}

fn posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn is_cjk(ch: char) -> bool {
    (CJK_MIN..=CJK_MAX).contains(&ch) || (PUNCT_MIN..=PUNCT_MAX).contains(&ch) || (FULL_MIN..=FULL_MAX).contains(&ch)
}

fn unescape_title(t: &str) -> String {
    t.replace("\\[", "[")
        .replace("\\]", "]")
        .replace("\\*", "*")
        .trim()
        .to_string()
}

fn is_alias(t: &str) -> bool {
    t.contains("— see") || t.contains("——见") || t.trim_start().starts_with('*')
}

fn norm_title(s: &str) -> String {
    let mut out = String::new();
    let mut last_space = false;
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_space = false;
        } else if !last_space {
            out.push(' ');
            last_space = true;
        }
    }
    out.trim().to_string()
}

/// 解析 SUMMARY 行的标题与链接目标；链接目标按括号配对解析，兼容含括号的文件名（089 SEP-042）。
fn split_link(content: &str) -> Option<(String, String)> {
    let mut search = content.len();
    while let Some(pos) = content[..search].rfind("](") {
        if let Some(target) = balanced_link_target(&content[pos + 2..]) {
            let raw_title = content[..pos].trim();
            let without_open = raw_title.strip_prefix('[').unwrap_or(raw_title);
            let title = without_open.strip_suffix(']').unwrap_or(without_open).to_string();
            return Some((title, target));
        }
        if pos == 0 {
            break;
        }
        search = pos;
    }
    None
}

/// `](` 之后的目标串：遇到与外层 `)` 配对的右括号为止（允许内层 `(...)` 与反斜杠转义 `\)`）。
fn balanced_link_target(rest: &str) -> Option<String> {
    let mut depth = 0usize;
    let mut escaped = false;
    for (i, ch) in rest.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        match ch {
            '(' => depth += 1,
            ')' => {
                if depth == 0 {
                    return Some(rest[..i].to_string());
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    None
}

/// 把 SUMMARY 链接解析到仓库根内的规范路径；越界（`..` 逃出根、绝对路径、反斜杠）返回 None。
fn resolve(root: &Path, p: &str) -> Option<PathBuf> {
    if p.is_empty() || p.contains('\\') {
        return None;
    }
    let (base, rel) = match p.strip_prefix("../") {
        Some(rest) => (root.to_path_buf(), rest),
        None => (root.join("zh"), p),
    };
    let mut stack: Vec<std::ffi::OsString> = Vec::new();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(seg) => stack.push(seg.to_os_string()),
            Component::CurDir => {}
            Component::ParentDir => {
                stack.pop()?;
            }
            _ => return None,
        }
    }
    let mut out = base;
    for seg in stack {
        out.push(seg);
    }
    if !out.starts_with(root) {
        return None;
    }
    Some(out)
}

/// 路径规范化键：折叠重复斜杠与 `.` 段，保留 `..` 前缀（用于 ref_set／duplicates 归并）。
fn norm_rel(p: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for seg in p.split('/') {
        match seg {
            "" | "." => {}
            ".." => parts.push(".."),
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn load_baseline_titles(root: &Path) -> Result<HashMap<String, String>, (i32, String)> {
    let path = root.join("baseline").join("entries.json");
    let text =
        fs::read_to_string(&path).map_err(|e| (EXIT_INPUT_MISSING, format!("baseline/entries.json 不可读：{e}")))?;
    let value = serde_json::from_str::<serde_json::Value>(&text)
        .map_err(|e| (EXIT_DATA_ERROR, format!("baseline/entries.json 解析失败：{e}")))?;
    let mut out = HashMap::new();
    let entries = value.get("entries").unwrap_or(&value);
    match entries {
        serde_json::Value::Array(items) => {
            for item in items {
                if let (Some(slug), Some(title)) = (
                    item.get("slug").and_then(|v| v.as_str()),
                    item.get("title").and_then(|v| v.as_str()),
                ) {
                    out.insert(slug.to_string(), title.to_string());
                }
            }
        }
        serde_json::Value::Object(map) => {
            for (slug, item) in map {
                if let Some(title) = item.get("title").and_then(|v| v.as_str()) {
                    out.insert(slug.clone(), title.to_string());
                }
            }
        }
        _ => {
            return Err((
                EXIT_DATA_ERROR,
                "baseline/entries.json 的 entries 须为数组或对象".to_string(),
            ));
        }
    }
    Ok(out)
}

fn first_line(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    Some(text.split('\n').next().unwrap_or_default().to_string())
}

/// SUMMARY 正式条目行 → (title, path)；标题取最后一个可配对的 `](` 之前（兼容转义方括号与文件名括号）。
fn header_rows(text: &str) -> Vec<(String, String)> {
    let line_re = Regex::new(r"^\s*\*\s+(.+)$").unwrap();
    let mut out = Vec::new();
    for raw in text.split('\n') {
        let s = raw.trim_end_matches('\r');
        let Some(caps) = line_re.captures(s) else {
            continue;
        };
        let content = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
        if let Some((title, path)) = split_link(content) {
            out.push((title, path));
        }
    }
    out
}

/// H1 与 SUMMARY 条目文字不一致清单；空标题返回 Err（对应 Python SystemExit）。
fn header_mismatches(root: &Path, text: &str) -> Result<Vec<Mismatch>, String> {
    let mut out = Vec::new();
    for (title, path) in header_rows(text) {
        if path == "../README.md" || is_alias(&title) {
            continue;
        }
        let Some(full) = resolve(root, &path) else {
            continue;
        };
        if !full.is_file() {
            continue;
        }
        let Some(first) = first_line(&full) else {
            continue;
        };
        if first.trim() == "---" {
            continue;
        }
        let want = unescape_title(&title);
        let have = first.trim_start_matches('#').trim().to_string();
        if want.is_empty() {
            return Err(path);
        }
        if want != have {
            out.push(Mismatch {
                path,
                summary: want,
                h1: have,
            });
        }
    }
    Ok(out)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let dir = path.parent().ok_or_else(|| format!("无父目录：{}", path.display()))?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("路径缺文件名：{}", path.display()))?;
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    if let Err(e) = fs::write(&tmp, bytes) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("写临时文件失败 {}：{e}", tmp.display()));
    }
    let back = match fs::read(&tmp) {
        Ok(b) => b,
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            return Err(format!("回读临时文件失败 {}：{e}", tmp.display()));
        }
    };
    if back != bytes {
        let _ = fs::remove_file(&tmp);
        return Err(format!("临时文件回读不一致：{}", tmp.display()));
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("替换 {} 失败：{e}", path.display()));
    }
    let landed = fs::read(path).map_err(|e| format!("读回 {} 失败：{e}", path.display()))?;
    if landed != bytes {
        return Err(format!("写后复核不一致：{}", path.display()));
    }
    Ok(())
}

fn rewrite_h1(root: &Path, rel: &str, want: &str) -> Result<(), String> {
    let full = resolve(root, rel).ok_or_else(|| format!("{rel} 路径越界或非法"))?;
    let base = fs::canonicalize(root).map_err(|e| format!("根不可读: {e}"))?;
    let target = fs::canonicalize(&full).map_err(|e| format!("{} 不可读: {e}", full.display()))?;
    if !target.starts_with(&base) {
        return Err(format!("{} 越界", full.display()));
    }
    let raw = fs::read(&full).map_err(|e| e.to_string())?;
    let bom = raw.starts_with(&[0xef, 0xbb, 0xbf]);
    let body = if bom { &raw[3..] } else { &raw };
    let text = std::str::from_utf8(body).map_err(|e| format!("{} 非合法 UTF-8，拒绝改写：{e}", full.display()))?;
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut parts = text.split(nl);
    let first = parts.next().unwrap_or_default();
    if !first.trim_start().starts_with("# ") {
        let preview: String = first.chars().take(40).collect();
        return Err(format!("{} 首行不是 H1，拒绝改写：{preview:?}", full.display()));
    }
    let mut out = format!("# {want}");
    for part in parts {
        out.push_str(nl);
        out.push_str(part);
    }
    let mut bytes = Vec::with_capacity(out.len() + 3);
    if bom {
        bytes.extend_from_slice(&[0xef, 0xbb, 0xbf]);
    }
    bytes.extend_from_slice(out.as_bytes());
    write_atomic(&full, &bytes)
}

/// `--sync-headers`：按 SUMMARY 条目文字改写 H1，写回后复算残差（rules/05 后置门）。
fn sync_headers(root: &Path) -> Envelope {
    let summary = root.join("zh").join("SUMMARY.md");
    let Ok(text) = fs::read_to_string(&summary) else {
        return Envelope::new("check.summary.sync", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "zh/SUMMARY.md 缺失")]);
    };
    let mut synced = 0usize;
    let mut changes = Vec::new();
    for (title, path) in header_rows(&text) {
        if path == "../README.md" || is_alias(&title) {
            continue;
        }
        let Some(full) = resolve(root, &path) else {
            continue;
        };
        if !full.is_file() {
            continue;
        }
        let want = unescape_title(&title);
        if want.is_empty() {
            return Envelope::new("check.summary.sync", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_EMPTY_TITLE",
                format!("SUMMARY 条目文字为空：{path}"),
            )]);
        }
        let Some(have) = first_line(&full) else { continue };
        if have.trim() == "---" {
            continue;
        }
        let have = have.trim_start_matches('#').trim().to_string();
        if want == have {
            continue;
        }
        if let Err(err) = rewrite_h1(root, &path, &want) {
            return Envelope::new("check.summary.sync", EXIT_VIOLATION)
                .with_errors(vec![Diagnostic::error("E_WRITE", err)]);
        }
        synced += 1;
        changes.push(json!({"path": path, "from": have, "to": want}));
    }
    let residual = header_mismatches(root, &text).map(|m| m.len()).unwrap_or(0);
    let exit = if residual == 0 { EXIT_OK } else { EXIT_VIOLATION };
    let mut envelope = Envelope::new("check.summary.sync", exit).with_data(json!({
        "synced": synced,
        "residual": residual,
        "changes": changes,
    }));
    if residual > 0 {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_RESIDUAL",
            format!("{residual} 处 H1 残差未归零"),
        )]);
    }
    envelope
}

pub fn run(root: &Path) -> Envelope {
    run_opts(root, false, false)
}

/// `headers_only`：只以 H1 一致性定退出码（Python `--headers`，CI 用）。
pub fn run_opts(root: &Path, sync: bool, headers_only: bool) -> Envelope {
    if sync {
        return sync_headers(root);
    }
    let summary_path = root.join("zh").join("SUMMARY.md");
    let Ok(text) = fs::read_to_string(&summary_path) else {
        return Envelope::new("check.summary", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "zh/SUMMARY.md 缺失")]);
    };
    let line_re = Regex::new(r"^\s*\*\s+(.*)$").unwrap();
    let func_start = Regex::new(r"^(and|of|in|on|to|for|with|is|are)\b").unwrap();
    let func_end = Regex::new(r"\b(and|or|of|in|on|to|for|with)$").unwrap();

    let mut entries: Vec<(String, String, usize)> = Vec::new();
    let mut navs: Vec<(usize, usize, String)> = Vec::new();
    let mut rows_meta: Vec<(usize, usize)> = Vec::new();
    let mut unparsed = 0usize;
    for (idx, raw) in text.split('\n').enumerate() {
        let line_no = idx + 1;
        let s = raw.trim_end_matches('\r');
        let Some(caps) = line_re.captures(s) else {
            continue;
        };
        let content = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
        let indent = s.chars().take_while(|c| c.is_whitespace()).count();
        match split_link(content) {
            Some((title, path)) => {
                entries.push((title, path, indent));
                rows_meta.push((line_no, indent));
            }
            None => {
                if content.contains("](") || content.starts_with('[') {
                    unparsed += 1;
                } else {
                    navs.push((line_no, indent, content.trim().to_string()));
                    rows_meta.push((line_no, indent));
                }
            }
        }
    }

    if entries.is_empty() {
        return Envelope::new("check.summary", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_EMPTY_SUMMARY",
            "zh/SUMMARY.md 无有效条目（空集或格式损坏），拒绝判绿",
        )]);
    }

    // 空分组行：无子行
    let mut nav_empty = Vec::new();
    for (line_no, indent, title) in &navs {
        if title.contains("— see") || title.contains("——见") {
            continue;
        }
        let next = rows_meta.iter().find(|(n, _)| n > line_no).map(|(_, i)| *i);
        if next.is_none_or(|i| i <= *indent) {
            nav_empty.push(NavEmpty {
                line: *line_no,
                title: title.clone(),
            });
        }
    }

    // H1 一致性（与 --sync-headers 共用同一解析）
    let mismatch = match header_mismatches(root, &text) {
        Ok(rows) => rows,
        Err(path) => {
            return Envelope::new("check.summary", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_EMPTY_TITLE",
                format!("SUMMARY 条目文字为空：{path}"),
            )]);
        }
    };

    // 别名片段（基线台账是唯一标题事实源：缺失或非法即硬错，不得跳过门禁）
    let titles = match load_baseline_titles(root) {
        Ok(t) => t,
        Err((code, err)) => {
            return Envelope::new("check.summary", code).with_errors(vec![Diagnostic::error("E_BASELINE", err)]);
        }
    };
    let full_set: HashSet<String> = titles
        .values()
        .filter(|v| !v.is_empty())
        .map(|v| norm_title(v))
        .collect();
    let mut alias_bad = Vec::new();
    for (_line_no, _indent, t) in &navs {
        if !t.contains(" — see") {
            continue;
        }
        let (left, right) = t.split_once(" — see").unwrap();
        let idx = left
            .char_indices()
            .filter(|(_, ch)| is_cjk(*ch))
            .map(|(i, ch)| i + ch.len_utf8())
            .next_back();
        let frag = idx.map(|i| left[i..].trim()).unwrap_or("").replace("\\*", "");
        let frag = frag.trim();
        let nf = norm_title(frag);
        let nr = norm_title(right);
        if frag.is_empty() || nf == nr || full_set.contains(&nf) {
            continue;
        }
        if func_start.is_match(frag) || func_end.is_match(frag) {
            alias_bad.push(AliasFrag {
                line: *_line_no,
                fragment: frag.to_string(),
            });
        }
    }

    // 缺失、孤儿、坏名、重复
    let mut missing = Vec::new();
    let mut ref_set = HashSet::new();
    let mut top_dirs: BTreeMap<String, usize> = BTreeMap::new();
    let mut indent_levels: BTreeMap<String, usize> = BTreeMap::new();
    // 存在性与后续正文抽检均按条目并行；结果按 entries 原序归并。
    let existence: Vec<bool> = entries
        .par_iter()
        .map(|(_t, p, _i)| resolve(root, p).is_some_and(|full| full.is_file()))
        .collect();
    for ((_t, p, indent), exists) in entries.iter().zip(existence) {
        *top_dirs
            .entry(p.split('/').next().unwrap_or_default().to_string())
            .or_insert(0) += 1;
        *indent_levels.entry(indent.to_string()).or_insert(0) += 1;
        ref_set.insert(norm_rel(p));
        if !exists {
            missing.push(p.clone());
        }
    }

    let mut orphans = Vec::new();
    fn walk_orphans(dir: &Path, base: &Path, ref_set: &HashSet<String>, out: &mut Vec<String>) -> Result<(), String> {
        let entries = fs::read_dir(dir).map_err(|e| format!("读目录 {} 失败：{e}", dir.display()))?;
        let mut paths: Vec<PathBuf> = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| format!("读目录项 {} 失败：{e}", dir.display()))?;
            paths.push(entry.path());
        }
        paths.sort();
        for path in paths {
            if path.is_dir() {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                if matches!(name.as_ref(), ".git" | "node_modules" | "script") {
                    continue;
                }
                walk_orphans(&path, base, ref_set, out)?;
            } else if path.extension().is_some_and(|e| e == "md") {
                let rel = posix(path.strip_prefix(base).unwrap_or(&path));
                if !ref_set.contains(&rel) {
                    out.push(rel);
                }
            }
        }
        Ok(())
    }
    if let Err(e) = walk_orphans(&root.join("zh"), &root.join("zh"), &ref_set, &mut orphans) {
        return Envelope::new("check.summary", crate::EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_READ", e)]);
    }
    orphans.sort();

    let mut bad_names = Vec::new();
    for (_t, p, _i) in &entries {
        let name = p.rsplit('/').next().unwrap_or(p);
        // 089 SEP-042：除原有非法字符外，补查 `..`、反斜杠、Windows 保留名与尾随点／空格。
        let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
        let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.as_bytes()[3].is_ascii_digit()
                && stem.as_bytes()[3] != b'0');
        let bad = name
            .chars()
            .any(|c| c.is_whitespace() || c == ':' || is_cjk(c) || matches!(c, '<' | '>' | '|' | '?' | '*' | '"'))
            || (p != "../README.md" && p.split('/').any(|seg| seg == ".."))
            || name.contains('\\')
            || name.ends_with('.')
            || reserved;
        if bad {
            bad_names.push(p.clone());
        }
    }

    let mut counts: HashMap<String, usize> = HashMap::new();
    for (t, p, _i) in &entries {
        if !(t.contains("— see") || t.contains("——见") || p == "../README.md") {
            *counts.entry(norm_rel(p)).or_insert(0) += 1;
        }
    }
    let mut duplicates: Vec<Dup> = counts
        .into_iter()
        .filter(|(_, n)| *n > 1)
        .map(|(path, count)| Dup { path, count })
        .collect();
    duplicates.sort_by(|a, b| a.path.cmp(&b.path));

    let inspected: Vec<(Option<String>, bool)> = entries
        .par_iter()
        .map(|(_t, p, _i)| {
            let Some(full) = resolve(root, p) else {
                return (None, false);
            };
            let Ok(content) = fs::read_to_string(&full) else {
                return (None, false);
            };
            let content = content.strip_prefix('\u{feff}').unwrap_or(&content);
            let lines: Vec<&str> = content.split('\n').collect();
            let fm = lines.first().is_some_and(|l| l.trim() == "---").then(|| p.clone());
            let near = lines.iter().filter(|l| !l.trim().is_empty()).count() <= 1;
            (fm, near)
        })
        .collect();
    let mut frontmatter = Vec::new();
    let mut near_empty = 0usize;
    for (fm, near) in inspected {
        if let Some(p) = fm {
            frontmatter.push(p);
        }
        if near {
            near_empty += 1;
        }
    }

    // 089 SEP-042：orphans（549 存量，含 manifest／附图辅助件）、frontmatter、near_empty
    // （1866 存量为 H1 桩条目的合法形态）在 HEAD 均非零，维持报告项不入 hard；硬门只收
    // 结构解析、缺失、坏名、重复、H1、别名片段与空分组。
    let hard = unparsed
        + missing.len()
        + bad_names.len()
        + duplicates.len()
        + mismatch.len()
        + alias_bad.len()
        + nav_empty.len();
    let report = Report {
        entries: entries.len(),
        nav_groups: navs.len(),
        paths_by_top_dir: top_dirs,
        indent_levels,
        missing,
        orphans,
        bad_names,
        duplicates,
        frontmatter,
        near_empty,
        h1_mismatch: mismatch,
        alias_fragments: alias_bad,
        empty_nav_groups: nav_empty,
        unparsed,
        hard,
        ok: hard == 0,
    };
    let exit = if headers_only {
        if report.h1_mismatch.is_empty() {
            EXIT_OK
        } else {
            EXIT_VIOLATION
        }
    } else if hard == 0 {
        EXIT_OK
    } else {
        EXIT_VIOLATION
    };
    let mut envelope =
        Envelope::new("check.summary", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if hard > 0 {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_SUMMARY", format!("{hard} 项硬错误"))]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn norm_title_collapses_non_alnum() {
        assert_eq!(norm_title("Kant, Immanuel!"), "kant immanuel");
    }

    #[test]
    fn unescape_handles_brackets() {
        assert_eq!(unescape_title("\\[Abailard\\] *x*"), "[Abailard] *x*");
    }

    // 073-A3.1：对齐 `test_check_summary_counts/headers/nav.py` 的三组口径。

    fn temp(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("sep-summary-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    fn put(path: &Path, text: &str) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, text).unwrap();
    }

    fn data(root: &Path) -> serde_json::Value {
        run(root).data
    }

    #[test]
    fn counts_three_way_account() {
        let root = temp("counts");
        put(&root.join("README.md"), "# 首页\n");
        put(&root.join("baseline/entries.json"), "{\"entries\":[]}\n");
        put(&root.join("zh/a/a.md"), "# 词条 A\n");
        put(&root.join("zh/a/b.md"), "# 词条 B\n");
        put(&root.join("zh/guan-yu/guan-yu-sep.md"), "# 关于 SEP\n");
        put(
            &root.join("zh/SUMMARY.md"),
            "* [首页](../README.md)\n\n* \\*分组标签\n  * [词条 A](a/a.md)\n  * [词条 B](a/b.md)\n\n\
             * \\*偶然属性——见本质属性与偶然属性 accidental properties — see essential vs. accidental properties\n\n\
             * [关于 SEP](guan-yu/guan-yu-sep.md)\n",
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let d = data(&root);
        assert_eq!(d["entries"], 4);
        assert_eq!(d["nav_groups"], 2);
        assert_eq!(d["entries"].as_u64().unwrap() + d["nav_groups"].as_u64().unwrap(), 6);
        assert_eq!(d["paths_by_top_dir"]["a"], 2);
        assert_eq!(d["paths_by_top_dir"]["guan-yu"], 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    fn headers_root(tag: &str, summary_lines: &[&str]) -> std::path::PathBuf {
        let root = temp(tag);
        put(&root.join("baseline/entries.json"), "{\"entries\":[]}\n");
        put(
            &root.join("zh/SUMMARY.md"),
            &format!("# Table of contents\n\n{}\n", summary_lines.join("\n")),
        );
        root
    }

    #[test]
    fn headers_escaped_brackets_parse_in_full() {
        let root = headers_root(
            "headers-brackets",
            &["* [格鲁派 Gelukpa \\[dge lugs pa\\] (Douglas Duckworth)](g/gelukpa.md)"],
        );
        put(
            &root.join("zh/g/gelukpa.md"),
            "# 格鲁派 Gelukpa [dge lugs pa] (Douglas Duckworth)\n",
        );
        let env = run_opts(&root, false, true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert!(env.data["h1_mismatch"].as_array().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn headers_mismatch_is_hard_error() {
        let root = headers_root(
            "headers-mismatch",
            &["* [知识的价值 The Value of Knowledge (Duncan Pritchard)](k/knowledge-value.md)"],
        );
        put(
            &root.join("zh/k/knowledge-value.md"),
            "# 知识的价值 knowledge, value of (Duncan Pritchard)\n",
        );
        let env = run_opts(&root, false, true);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["h1_mismatch"][0]["path"], "k/knowledge-value.md");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn headers_skip_alias_readme_placeholder_frontmatter() {
        let root = headers_root(
            "headers-skip",
            &[
                "* [\\*知识——见知识的价值 knowledge — see knowledge, value of](k/knowledge-value.md)",
                "* [\\*知识 knowledge](../README.md)",
                "* [首页](../README.md)",
                "* [分类目录](../mu-lu-s.md)",
            ],
        );
        put(
            &root.join("zh/k/knowledge-value.md"),
            "# 知识的价值 The Value of Knowledge\n",
        );
        put(&root.join("README.md"), "# 斯坦福哲学百科全书简体中文版\n");
        put(&root.join("mu-lu-s.md"), "---\noutline: [1, 6]\n---\n");
        let env = run_opts(&root, false, true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn sync_rewrites_h1_idempotently() {
        let root = headers_root(
            "sync",
            &["* [韩国佛教 Korean Buddhism (Lucy Hyekyung Jee)](k/korean-buddhism.md)"],
        );
        put(
            &root.join("zh/k/korean-buddhism.md"),
            "# 韩国佛教 Buddhism\n\n正文段落\n",
        );
        let env = run_opts(&root, true, false);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["synced"], 1);
        assert_eq!(env.data["residual"], 0);
        let text = std::fs::read_to_string(root.join("zh/k/korean-buddhism.md")).unwrap();
        assert_eq!(text, "# 韩国佛教 Korean Buddhism (Lucy Hyekyung Jee)\n\n正文段落\n");
        let again = run_opts(&root, true, false);
        assert_eq!(again.data["synced"], 0);
        assert_eq!(again.data["residual"], 0);
        let _ = std::fs::remove_dir_all(&root);
    }

    fn nav_root(tag: &str, rows: &[&str]) -> std::path::PathBuf {
        let root = temp(tag);
        put(&root.join("README.md"), "# 斯坦福哲学百科全书简体中文版\n");
        put(&root.join("zh/a/a.md"), "# 词条 A\n");
        put(&root.join("baseline/entries.json"), "{\"entries\":[]}\n");
        put(&root.join("zh/SUMMARY.md"), &format!("{}\n", rows.join("\n")));
        root
    }

    #[test]
    fn linkless_nav_row_passes() {
        let root = nav_root(
            "nav-ok",
            &[
                "* [斯坦福哲学百科全书简体中文版](../README.md)",
                "",
                "## A",
                "",
                "* \\*分组标签",
                "  * [词条 A](a/a.md)",
            ],
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["nav_groups"], 1);
        assert_eq!(env.data["empty_nav_groups"].as_array().unwrap().len(), 0);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn empty_nav_row_fails() {
        let root = nav_root(
            "nav-empty",
            &[
                "* [斯坦福哲学百科全书简体中文版](../README.md)",
                "",
                "## A",
                "",
                "* \\*空分组标签",
                "* [词条 A](a/a.md)",
            ],
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["empty_nav_groups"].as_array().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn broken_link_still_unparsed() {
        let root = nav_root(
            "nav-broken",
            &[
                "* [斯坦福哲学百科全书简体中文版](../README.md)",
                "",
                "## A",
                "",
                "* [词条 A](a/a.md",
            ],
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["unparsed"], 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn headers_mode_ignores_nav_rows() {
        let root = nav_root(
            "nav-headers",
            &[
                "* [斯坦福哲学百科全书简体中文版](../README.md)",
                "",
                "## A",
                "",
                "* \\*分组标签",
                "  * [词条 A](a/a.md)",
            ],
        );
        let env = run_opts(&root, false, true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert!(env.data["h1_mismatch"].as_array().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn childless_alias_row_passes() {
        let root = nav_root(
            "nav-alias",
            &[
                "* [斯坦福哲学百科全书简体中文版](../README.md)",
                "",
                "## A",
                "",
                "* \\*某某——见词条 A some thing — see A",
                "* [词条 A](a/a.md)",
            ],
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["empty_nav_groups"].as_array().unwrap().len(), 0);
        let _ = std::fs::remove_dir_all(&root);
    }

    fn alias_root(tag: &str, alias: &str) -> std::path::PathBuf {
        let root = nav_root(
            tag,
            &[
                "* [斯坦福哲学百科全书简体中文版](../README.md)",
                "",
                "## A",
                "",
                alias,
                "* [词条 A](a/a.md)",
            ],
        );
        put(
            &root.join("baseline/entries.json"),
            "{\"entries\":[{\"slug\":\"a\",\"title\":\"A Thing\"}]}",
        );
        root
    }

    #[test]
    fn alias_fragment_gate_catches_truncation() {
        let root = alias_root("alias-bad", "* \\*某某 thing of — see A");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["alias_fragments"].as_array().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn alias_fragment_gate_passes_complete_title() {
        let root = alias_root("alias-ok", "* \\*某某 A Thing — see A");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["alias_fragments"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn missing_baseline_entries_is_hard_error() {
        let root = nav_root(
            "baseline-missing",
            &[
                "* [斯坦福哲学百科全书简体中文版](../README.md)",
                "",
                "## A",
                "",
                "* [词条 A](a/a.md)",
            ],
        );
        std::fs::remove_file(root.join("baseline/entries.json")).unwrap();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_BASELINE" && e.message.contains("entries.json")),
            "{:?}",
            env.errors
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_baseline_entries_is_data_error() {
        let root = nav_root(
            "baseline-invalid",
            &[
                "* [斯坦福哲学百科全书简体中文版](../README.md)",
                "",
                "## A",
                "",
                "* [词条 A](a/a.md)",
            ],
        );
        put(&root.join("baseline/entries.json"), "{ not json");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_BASELINE" && e.message.contains("解析失败")),
            "{:?}",
            env.errors
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn empty_baseline_entries_does_not_skip_alias_gate() {
        let root = alias_root("alias-empty-baseline", "* \\*某某 thing of — see A");
        put(&root.join("baseline/entries.json"), "{\"entries\":[]}\n");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.errors);
        assert_eq!(env.data["alias_fragments"].as_array().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn sync_refuses_non_h1_first_line_without_writing() {
        let root = headers_root(
            "sync-non-h1",
            &["* [韩国佛教 Korean Buddhism (Lucy Hyekyung Jee)](k/korean-buddhism.md)"],
        );
        put(&root.join("zh/k/korean-buddhism.md"), "正文段落\n# 韩国佛教 Buddhism\n");
        let env = run_opts(&root, true, false);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_WRITE" && e.message.contains("首行不是 H1")),
            "{:?}",
            env.errors
        );
        assert_eq!(
            std::fs::read_to_string(root.join("zh/k/korean-buddhism.md")).unwrap(),
            "正文段落\n# 韩国佛教 Buddhism\n"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rewrite_h1_rejects_invalid_utf8_and_preserves_bom_crlf() {
        let root = temp("rewrite-h1");
        let rel = "a/a.md";
        let path = root.join("zh").join(rel);
        for content in [&b"# \xff\xfe\nbody\n"[..], &b"\n# \xe6\x97\xa7\xe9\xa2\x98\n"[..]] {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, content).unwrap();
            let before = std::fs::read(&path).unwrap();
            assert!(rewrite_h1(&root, rel, "新题").is_err(), "content={content:?}");
            assert_eq!(std::fs::read(&path).unwrap(), before, "失败时不得改写原文件");
        }
        std::fs::write(&path, b"\xef\xbb\xbf# Old\r\n\r\nbody\r\n").unwrap();
        rewrite_h1(&root, rel, "New").expect("合法 H1 应改写成功");
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"\xef\xbb\xbf# New\r\n\r\nbody\r\n",
            "须保留 BOM 与 CRLF"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn split_link_keeps_balanced_parens_in_filename() {
        let (title, path) = split_link("[Foo Bar (Baz)](a/foo(1).md)").expect("应解析出链接");
        assert_eq!(title, "Foo Bar (Baz)");
        assert_eq!(path, "a/foo(1).md");
        assert!(split_link("just a nav group").is_none());
    }

    #[test]
    fn resolve_rejects_escape_and_accepts_root_relative() {
        let root = Path::new("repo");
        assert_eq!(
            resolve(root, "../README.md").as_deref(),
            Some(Path::new("repo/README.md"))
        );
        assert_eq!(resolve(root, "a/x.md").as_deref(), Some(Path::new("repo/zh/a/x.md")));
        assert!(resolve(root, "../../outside.md").is_none());
        assert!(resolve(root, "a/../../outside.md").is_none());
        assert!(resolve(root, "a\\b.md").is_none());
        assert!(resolve(root, "/etc/passwd").is_none());
    }

    #[test]
    fn bad_names_cover_reserved_and_trailing_dot() {
        let root = temp("bad-names");
        put(&root.join("baseline/entries.json"), "{\"entries\":[]}\n");
        put(&root.join("zh/a/good.md"), "# Good\n\nbody\n");
        put(&root.join("zh/a/con.md"), "# Con\n\nbody\n");
        put(&root.join("zh/a/tail."), "# Tail\n\nbody\n");
        put(
            &root.join("zh/SUMMARY.md"),
            "* [Good](a/good.md)\n* [Con](a/con.md)\n* [Bad](a/tail.)\n",
        );
        let env = run(&root);
        let bad = env.data["bad_names"].as_array().expect("bad_names 数组");
        assert!(bad.iter().any(|v| v == "a/con.md"), "{bad:?}");
        assert!(bad.iter().any(|v| v == "a/tail."), "{bad:?}");
        assert!(!bad.iter().any(|v| v == "a/good.md"), "{bad:?}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
