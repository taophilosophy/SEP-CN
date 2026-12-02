//! 1.1 目录链：官方目录基线同步（自 `tools/sync_official_snapshot.py` 迁移）。
//!
//! 从本地冻结的 `html/_catalog/*contents.html` 快照解析 main／alias，与
//! `.github/sep-baseline/official-snapshot.json` 比对；默认只报告，`--write`
//! 才写回。判据：与 Python 版报告 JSON 与写回文件逐字节一致。

use crate::html_entities::unescape;
use crate::{Diagnostic, Envelope, EXIT_DATA_ERROR, EXIT_OK};
use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

const MIN_MAIN: usize = 1800;
const MIN_ALIAS: usize = 600;

static LI_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?s)\s*<li>\s*(.*?)\s*(?:</li>)?\s*$").unwrap());
static ALIAS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(.*?)\s*[—–]\s*see\s+").unwrap());
static HREF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"href="entries/([^"/]+)/""#).unwrap());
static STRONG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<strong>(.*?)</strong>").unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
static SNAP_TIME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d{8})T(\d{6})Z").unwrap());

fn latest_snap(catdir: &Path) -> Result<PathBuf, String> {
    let mut snaps: Vec<PathBuf> = fs::read_dir(catdir)
        .map_err(|e| format!("读 html/_catalog 失败: {e}"))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy().ends_with("contents.html"))
                .unwrap_or(false)
        })
        .collect();
    snaps.sort();
    snaps
        .pop()
        .ok_or_else(|| "html/_catalog 下没有 contents.html 快照".to_string())
}

fn snap_time(snap: &Path) -> String {
    let name = snap.file_name().map_or("", |n| n.to_str().unwrap_or(""));
    if let Some(caps) = SNAP_TIME_RE.captures(name)
        && let (Some(d), Some(t)) = (caps.get(1), caps.get(2))
    {
        let d = d.as_str();
        let t = t.as_str();
        return format!(
            "{}-{}-{} {}:{}:{} UTC",
            &d[0..4],
            &d[4..6],
            &d[6..8],
            &t[0..2],
            &t[2..4],
            &t[4..6]
        );
    }
    utc_now()
}

fn utc_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Howard Hinnant 的 civil_from_days：1970-01-01 起的天数 → 公历年月日。
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

fn strip_tags(input: &str) -> String {
    TAG_RE.replace_all(input, "").to_string()
}

type MainMap = Map<String, Value>;
pub(crate) type ParsedCatalog = (PathBuf, MainMap, Vec<Value>, Vec<String>);

fn parse_contents(raw: &[u8]) -> (MainMap, Vec<Value>, Vec<String>) {
    let text = unescape(&String::from_utf8_lossy(raw));
    let mut main = MainMap::new();
    let mut alias = Vec::new();
    let mut dup = Vec::new();
    for line in text.lines() {
        if !line.contains(r#"href="entries/"#) {
            continue;
        }
        let Some(sm) = HREF_RE.captures(line) else {
            continue;
        };
        let slug = sm.get(1).map_or("", |m| m.as_str()).to_string();
        let inner = LI_RE
            .captures(line)
            .and_then(|c| c.get(1))
            .map_or(line, |m| m.as_str());
        if let Some(am) = ALIAS_RE.captures(inner)
            && !inner.contains("<strong>")
        {
            alias.push(json!({
                "alias": strip_tags(am.get(1).map_or("", |m| m.as_str())).trim(),
                "slug": slug,
            }));
            continue;
        }
        let Some(tm) = STRONG_RE.captures(inner) else {
            continue;
        };
        let title = strip_tags(tm.get(1).map_or("", |m| m.as_str()))
            .trim()
            .to_string();
        let tail = &inner[tm.get(0).map_or(0, |m| m.end())..];
        let authors = WS_RE
            .replace_all(&strip_tags(tail), " ")
            .trim()
            .trim_matches(|c: char| c == '(' || c == ')' || c.is_whitespace())
            .trim()
            .to_string();
        if main.contains_key(&slug) {
            dup.push(slug.clone());
        }
        main.insert(slug, json!({"title": title, "authors": authors}));
    }
    (main, alias, dup)
}

fn get_str<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(|x| x.as_str())
}

/// G5 用：取最新 `contents.html` 快照并解析 main／alias／重复项。
pub(crate) fn latest_parsed(root: &Path) -> Result<ParsedCatalog, String> {
    let catdir = root.join("html").join("_catalog");
    let snap = latest_snap(&catdir)?;
    let raw = fs::read(&snap).map_err(|e| format!("读 {} 失败: {e}", snap.display()))?;
    let (main, alias, dup) = parse_contents(&raw);
    Ok((snap, main, alias, dup))
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, text).map_err(|e| format!("写临时文件失败: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("替换基线失败: {e}"))?;
    let readback = fs::read_to_string(path).map_err(|e| format!("读回基线失败: {e}"))?;
    if readback != text {
        return Err("写入后读回不一致".to_string());
    }
    Ok(())
}

pub fn snapshot(root: &Path, snap_name: Option<&str>, write: bool) -> Envelope {
    let catdir = root.join("html/_catalog");
    let snap = match snap_name {
        Some(name) => catdir.join(name),
        None => match latest_snap(&catdir) {
            Ok(p) => p,
            Err(err) => {
                return Envelope::new("catalog.snapshot", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_SNAPSHOT", err)]);
            }
        },
    };
    if !snap.exists() {
        return Envelope::new("catalog.snapshot", EXIT_DATA_ERROR).with_errors(vec![
            Diagnostic::error("E_SNAPSHOT", format!("快照不存在：{}", snap.display())),
        ]);
    }
    let raw = match fs::read(&snap) {
        Ok(b) => b,
        Err(err) => {
            return Envelope::new("catalog.snapshot", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_SNAPSHOT", format!("读快照失败: {err}"))]);
        }
    };
    let (main_new, alias_new, dup) = parse_contents(&raw);
    if main_new.len() < MIN_MAIN || alias_new.len() < MIN_ALIAS {
        return Envelope::new("catalog.snapshot", EXIT_DATA_ERROR).with_errors(vec![
            Diagnostic::error(
                "E_SNAPSHOT",
                format!(
                    "解析结果异常（main {} / alias {}），低于护栏 {MIN_MAIN}/{MIN_ALIAS}，不写回",
                    main_new.len(),
                    alias_new.len()
                ),
            ),
        ]);
    }
    let base_path = root.join(".github/sep-baseline/official-snapshot.json");
    let base: Value = match fs::read_to_string(&base_path)
        .map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
    {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("catalog.snapshot", EXIT_DATA_ERROR).with_errors(vec![
                Diagnostic::error("E_SNAPSHOT", format!("读基线失败: {err}")),
            ]);
        }
    };
    let bm = base.get("main").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    let ba = base
        .get("alias")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let pair = |x: &Value| {
        (
            get_str(x, "alias").unwrap_or("").to_string(),
            get_str(x, "slug").unwrap_or("").to_string(),
        )
    };
    let b_alias: std::collections::BTreeSet<(String, String)> = ba.iter().map(pair).collect();
    let n_alias: std::collections::BTreeSet<(String, String)> = alias_new.iter().map(pair).collect();

    let mut added_main: Vec<String> = main_new
        .keys()
        .filter(|k| !bm.contains_key(*k))
        .cloned()
        .collect();
    added_main.sort();
    let mut removed_main: Vec<String> = bm
        .keys()
        .filter(|k| !main_new.contains_key(*k))
        .cloned()
        .collect();
    removed_main.sort();
    let alias_added: Vec<Value> = n_alias
        .difference(&b_alias)
        .map(|(a, s)| json!([a, s]))
        .collect();
    let alias_removed: Vec<Value> = b_alias
        .difference(&n_alias)
        .map(|(a, s)| json!([a, s]))
        .collect();

    let mut title_changed = Vec::new();
    let mut authors_changed = Vec::new();
    let mut common: Vec<&String> = bm.keys().filter(|k| main_new.contains_key(*k)).collect();
    common.sort();
    for slug in common {
        let old = &bm[slug];
        let new = &main_new[slug];
        let old_title = get_str(old, "title");
        let new_title = get_str(new, "title");
        if old_title != new_title {
            title_changed.push(json!({"slug": slug, "old": old_title, "new": new_title}));
        }
        let old_auth = old.get("authors");
        let new_auth = new.get("authors");
        if old_auth != new_auth {
            authors_changed.push(json!({"slug": slug, "old": old_auth, "new": new_auth}));
        }
    }

    let changed = !added_main.is_empty()
        || !removed_main.is_empty()
        || !alias_added.is_empty()
        || !alias_removed.is_empty()
        || !title_changed.is_empty()
        || !authors_changed.is_empty()
        || !dup.is_empty();
    let new_fetched_at = snap_time(&snap);
    let snapshot_name = snap.file_name().map_or("", |n| n.to_str().unwrap_or("")).to_string();

    let mut report = Map::new();
    report.insert("snapshot".into(), json!(snapshot_name));
    report.insert("baseline_fetched_at".into(), base.get("fetched_at").cloned().unwrap_or(Value::Null));
    report.insert("new_fetched_at".into(), json!(new_fetched_at));
    report.insert(
        "main".into(),
        json!({
            "old": bm.len(),
            "new": main_new.len(),
            "duplicates": dup,
            "added": added_main,
            "removed": removed_main,
        }),
    );
    report.insert(
        "alias".into(),
        json!({
            "old": ba.len(),
            "new": alias_new.len(),
            "added": alias_added,
            "removed": alias_removed,
        }),
    );
    report.insert("title_changed".into(), Value::Array(title_changed));
    report.insert("authors_changed".into(), Value::Array(authors_changed));
    report.insert("changed".into(), json!(changed));

    if write {
        let mut doc = Map::new();
        doc.insert("fetched_at".into(), json!(new_fetched_at));
        doc.insert("main".into(), Value::Object(main_new));
        doc.insert("alias".into(), Value::Array(alias_new));
        let mut buf = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(
            &mut buf,
            serde_json::ser::PrettyFormatter::with_indent(b" "),
        );
        if let Err(err) = Value::Object(doc).serialize(&mut ser) {
            return Envelope::new("catalog.snapshot", EXIT_DATA_ERROR).with_errors(vec![
                Diagnostic::error("E_SNAPSHOT", format!("序列化基线失败: {err}")),
            ]);
        }
        buf.push(b'\n');
        let text = String::from_utf8_lossy(&buf).into_owned();
        if let Err(err) = write_atomic(&base_path, &text) {
            return Envelope::new("catalog.snapshot", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_SNAPSHOT", err)]);
        }
        report.insert("written".into(), json!(true));
    } else {
        report.insert("written".into(), json!(false));
    }
    Envelope::new("catalog.snapshot", EXIT_OK).with_data(Value::Object(report))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases_and_authors_parse_like_python() {
        let raw = r#"<li><a href="entries/alpha/"><strong>Alpha</strong></a> (Smith)</li>
<li><a href="entries/alpha/">Beta</a> — see Alpha</li>
<li><a href="entries/gamma/"><strong>Gamma</strong></a> (Doe, Roe)</li>"#;
        let (main, alias, dup) = parse_contents(raw.as_bytes());
        assert_eq!(main.len(), 2);
        assert_eq!(main["alpha"]["title"], "Alpha");
        assert_eq!(main["alpha"]["authors"], "Smith");
        assert!(dup.is_empty());
        assert_eq!(alias.len(), 1);
        assert_eq!(alias[0]["alias"], "Beta");
        assert_eq!(alias[0]["slug"], "alpha");
    }
}
