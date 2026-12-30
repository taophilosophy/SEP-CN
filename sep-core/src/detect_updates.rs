//! 上游变更检测（自 `tools/detect_updates.py` 迁移，specs/001 T020-21）。
//!
//! 两源：new.html 的 [NEW]/[REVISED] 条目（时间窗）＋ archinfo 版次核对；
//! 合并为待办队列（NEW → retranslate，REVISED → update）。只报告，不改内容文件。

use crate::http::{BASE, get};
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::LazyLock;

static ITEM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?s)<li>\s*<a href="entries/([^"/]+)/"><strong>(.*?)</strong></a>\s*(?:\(([^()]*(?:\([^()]*\)[^()]*)*)\))?\s*\[(NEW|REVISED):\s*<em>(.*?)</em>\](?:\s*<div class="small">(.*?)</div>)?"#,
    )
    .unwrap()
});
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

fn strip_html(t: &str) -> String {
    WS_RE.replace_all(&TAG_RE.replace_all(t, " "), " ").trim().to_string()
}

fn parse_new_html(text: &str) -> Vec<Value> {
    ITEM_RE
        .captures_iter(text)
        .map(|m| {
            json!({
                "slug": &m[1],
                "title": strip_html(&m[2]),
                "authors": strip_html(m.get(3).map_or("", |x| x.as_str())),
                "event": m[4].to_lowercase(),
                "date": strip_html(&m[5]),
                "changes": strip_html(m.get(6).map_or("", |x| x.as_str())),
            })
        })
        .collect()
}

fn parse_date(text: &str) -> Option<(i64, i64, i64)> {
    let t = text.trim();
    let (mon_part, rest) = t.split_once(char::is_whitespace)?;
    let month = match mon_part {
        "January" => 1,
        "February" => 2,
        "March" => 3,
        "April" => 4,
        "May" => 5,
        "June" => 6,
        "July" => 7,
        "August" => 8,
        "September" => 9,
        "October" => 10,
        "November" => 11,
        "December" => 12,
        _ => return None,
    };
    let rest = rest.trim_start();
    let (day_part, year_part) = rest.split_once(',')?;
    let day: i64 = day_part.trim().parse().ok()?;
    let year: i64 = year_part.trim().parse().ok()?;
    if !(1..=31).contains(&day) {
        return None;
    }
    Some((year, month, day))
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = y - i64::from(m <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn now_parts() -> (i64, i64) {
    let now = crate::summary_sync::utcnow_iso();
    let days = if now.len() >= 10 {
        let y: i64 = now[0..4].parse().unwrap_or(1970);
        let m: i64 = now[5..7].parse().unwrap_or(1);
        let d: i64 = now[8..10].parse().unwrap_or(1);
        days_from_civil(y, m, d)
    } else {
        0
    };
    let secs = if now.len() >= 19 {
        let h: i64 = now[11..13].parse().unwrap_or(0);
        let mi: i64 = now[14..16].parse().unwrap_or(0);
        let s: i64 = now[17..19].parse().unwrap_or(0);
        h * 3600 + mi * 60 + s
    } else {
        0
    };
    (days, secs)
}

fn filter_window(items: &[Value], days: i64) -> (Vec<Value>, usize) {
    let (now_days, now_secs) = now_parts();
    let cut = now_days * 86400 + now_secs - days * 86400;
    let mut out = Vec::new();
    let mut undated = 0usize;
    for it in items {
        let Some((y, m, d)) = parse_date(it["date"].as_str().unwrap_or("")) else {
            undated += 1;
            continue;
        };
        let secs = days_from_civil(y, m, d) * 86400;
        if secs >= cut {
            let mut v = it.clone();
            v["when"] = json!(format!("{y:04}-{m:02}-{d:02}"));
            out.push(v);
        }
    }
    (out, undated)
}

fn parse_feed(text: &str) -> Option<Vec<Value>> {
    if !text.contains("<item") && !text.contains("<entry") {
        return None;
    }
    if text.contains("<!DOCTYPE") || text.contains("<!ENTITY") {
        return None;
    }
    let block_re = Regex::new(r"(?s)<(?:item|entry)\b[^>]*>(.*?)</(?:item|entry)>").ok()?;
    let mut out = Vec::new();
    for b in block_re.captures_iter(text) {
        let inner = &b[1];
        let mut rec = serde_json::Map::new();
        for name in ["title", "link", "pubDate", "updated", "published", "description"] {
            let pat = format!(r"(?s)<(?:[A-Za-z0-9_.-]+:)?{name}\b[^>]*>(.*?)</(?:[A-Za-z0-9_.-]+:)?{name}>");
            if let Ok(re) = Regex::new(&pat)
                && let Some(c) = re.captures(inner)
            {
                let raw = TAG_RE.replace_all(&c[1], " ");
                rec.insert(
                    name.to_string(),
                    json!(strip_html(&crate::html_entities::unescape(&raw))),
                );
            }
        }
        if !rec.is_empty() {
            out.push(Value::Object(rec));
        }
    }
    Some(out)
}

fn filter_synced(web_items: &[Value], baseline: &Value) -> (Vec<Value>, usize) {
    let idx: std::collections::HashMap<&str, &Value> = baseline["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e["slug"].as_str().map(|s| (s, e)))
        .collect();
    let mut out = Vec::new();
    let mut done = 0usize;
    for it in web_items {
        let slug = it["slug"].as_str().unwrap_or("");
        let when = it["when"].as_str().unwrap_or("");
        let b = idx.get(slug).copied();
        let fetched = b
            .and_then(|x| x["fetched_at"].as_str())
            .map(|s| s.chars().take(10).collect::<String>())
            .unwrap_or_default();
        if b.is_some() && !when.is_empty() && !fetched.is_empty() && fetched.as_str() >= when {
            done += 1;
            continue;
        }
        out.push(it.clone());
    }
    (out, done)
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn main_pin(rec: &Value) -> Option<String> {
    rec["files"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|f| f["kind"].as_str() == Some("main"))
        .and_then(|f| f["sha256"].as_str())
        .map(str::to_string)
}

fn verify_web_items(root: &Path, web_items: &[Value], baseline: &Value, limit: usize) -> (Vec<Value>, Vec<String>) {
    let idx: std::collections::HashMap<&str, &Value> = baseline["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e["slug"].as_str().map(|s| (s, e)))
        .collect();
    let mut out = Vec::new();
    let mut same = Vec::new();
    for (i, it) in web_items.iter().enumerate() {
        if i >= limit {
            out.push(it.clone());
            continue;
        }
        let slug = it["slug"].as_str().unwrap_or("");
        let pin = idx.get(slug).and_then(|b| main_pin(b));
        let Some(pin) = pin else {
            out.push(it.clone());
            continue;
        };
        let url = format!("{BASE}/entries/{slug}/");
        match get(root, &url, None, 2) {
            Ok((200, data)) if sha256_hex(&data) == pin => same.push(slug.to_string()),
            _ => out.push(it.clone()),
        }
    }
    (out, same)
}

fn archinfo_drift(root: &Path, slugs: &[Value], baseline: &Value, limit: usize) -> Vec<Value> {
    let base: std::collections::HashMap<&str, &Value> = baseline["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e["slug"].as_str().map(|s| (s, e)))
        .collect();
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for slug in slugs {
        let Some(slug) = slug.as_str() else {
            continue;
        };
        if seen.contains(slug) || out.len() >= limit {
            continue;
        }
        seen.insert(slug.to_string());
        let url = format!("{BASE}/cgi-bin/encyclopedia/archinfo.cgi?entry={slug}");
        let (status, data) = match get(root, &url, None, 2) {
            Ok(v) => v,
            Err(e) => {
                out.push(json!({"slug": slug, "error": format!("archinfo {e}")}));
                continue;
            }
        };
        if status != 200 {
            out.push(json!({"slug": slug, "error": format!("archinfo HTTP {status}")}));
            continue;
        }
        let text = String::from_utf8_lossy(&data);
        let ai = crate::parser::parse_archinfo(&text);
        let pending = ai["pending_change_type"].as_str().map(str::to_string);
        let b = base.get(slug).copied();
        let Some(b) = b else {
            out.push(json!({
                "slug": slug,
                "baseline_edition": null,
                "latest_edition": ai["latest_edition"],
                "change_type": ai["latest_change_type"].as_str().or(pending.as_deref()),
                "pending": pending.is_some(),
                "note": "不在 baseline",
            }));
            continue;
        };
        let b_ed = b["archinfo"]["latest_edition"].as_str().map(str::to_string);
        let cur = ai["latest_edition"].as_str().map(str::to_string);
        if cur.is_some() && b_ed != cur {
            out.push(json!({
                "slug": slug,
                "baseline_edition": b_ed,
                "latest_edition": cur,
                "change_type": ai["latest_change_type"],
                "pending": false,
            }));
        } else if b_ed.is_some() && pending.is_some() {
            out.push(json!({
                "slug": slug,
                "baseline_edition": b_ed,
                "latest_edition": "pending-archive",
                "change_type": pending,
                "pending": true,
            }));
        }
    }
    out
}

fn build_queue(web_items: &[Value], arch_items: &[Value]) -> Vec<Value> {
    let mut q: Vec<Value> = Vec::new();
    let mut seen: std::collections::HashMap<(String, String), usize> = std::collections::HashMap::new();
    let push = |rec: Value,
                key: (String, String),
                q: &mut Vec<Value>,
                seen: &mut std::collections::HashMap<(String, String), usize>| {
        if let Some(&i) = seen.get(&key) {
            if let Some(src) = q[i]["sources"].as_array_mut() {
                src.push(rec["sources"][0].clone());
            }
            return;
        }
        seen.insert(key, q.len());
        q.push(rec);
    };
    for it in web_items {
        let slug = it["slug"].as_str().unwrap_or("").to_string();
        let (action, reason) = if it["event"].as_str() == Some("new") {
            (
                "retranslate",
                format!(
                    "web:new:{}",
                    it["when"].as_str().unwrap_or(it["date"].as_str().unwrap_or(""))
                ),
            )
        } else {
            (
                "update",
                format!(
                    "web:revised:{}",
                    it["when"].as_str().unwrap_or(it["date"].as_str().unwrap_or(""))
                ),
            )
        };
        let rec = json!({
            "slug": slug,
            "action": action,
            "reason": reason,
            "sources": [reason],
            "title": it["title"],
            "changes": it["changes"],
        });
        push(rec, (slug, action.to_string()), &mut q, &mut seen);
    }
    for a in arch_items {
        if a.get("error").is_some() {
            continue;
        }
        let slug = a["slug"].as_str().unwrap_or("").to_string();
        let reason = format!(
            "archinfo:{}->{}",
            a["baseline_edition"].as_str().unwrap_or("—"),
            a["latest_edition"].as_str().unwrap_or("未归档")
        );
        let rec = json!({
            "slug": slug,
            "action": "update",
            "reason": reason,
            "sources": [reason],
        });
        push(rec, (slug, "update".to_string()), &mut q, &mut seen);
    }
    q
}

fn render_queue_md(doc: &Value) -> String {
    let mut l = vec!["## 上游变更待办（new.html ＋ 版次核对）".to_string(), String::new()];
    let srcs: Vec<String> = doc["sources"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, v)| {
            let val = v.as_str().unwrap_or("");
            if let Some(s) = val.strip_prefix("live:") {
                format!("{k} 正常（HTTP {s}）")
            } else if val.starts_with("local:") {
                format!("{k} 本地文件")
            } else if let Some(s) = val.strip_prefix("unavailable:") {
                format!("{k} 不可用（{s}）")
            } else if val == "ok" {
                format!("{k} 正常")
            } else {
                format!("{k} {val}")
            }
        })
        .collect();
    l.push(format!("- 数据源：{}", srcs.join("；")));
    let q = doc["queue"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    l.push(format!("- 窗口：近 {} 个月；队列 {} 条", doc["window_months"], q.len()));
    l.push(String::new());
    for it in q.iter().take(60) {
        let src = it["sources"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(", ");
        let tail = it["changes"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map_or_else(String::new, |s| format!("：{s}"));
        l.push(format!(
            "- `{}` → {}（{}）{}",
            it["slug"].as_str().unwrap_or(""),
            it["action"].as_str().unwrap_or(""),
            src,
            tail
        ));
    }
    if q.len() > 60 {
        l.push(format!("- …… 余 {} 条，见运行工件 queue.json", q.len() - 60));
    }
    l.push(String::new());
    l.join("\n")
}

/// `sep detect-updates` 的运行参数（具名结构，避免长参数列表）。
pub struct RunArgs<'a> {
    pub new_html: Option<&'a str>,
    pub feed: Option<&'a str>,
    pub months: i64,
    pub archinfo: bool,
    pub archinfo_max: usize,
    pub only: Option<&'a [String]>,
    pub out: Option<&'a str>,
    pub md: Option<&'a str>,
    pub verify_web: bool,
    pub no_write: bool,
    pub en_lint_gate: bool,
    pub quiet: bool,
}

/// CLI 入口：`sep detect-updates ...`。
pub fn run(root: &Path, args: RunArgs<'_>) -> Envelope {
    let RunArgs {
        new_html,
        feed,
        months,
        archinfo,
        archinfo_max,
        only,
        out,
        md,
        verify_web,
        no_write,
        en_lint_gate,
        quiet,
    } = args;
    let mut sources = serde_json::Map::new();
    let text = match new_html {
        Some(p) => {
            sources.insert(
                "new_html".into(),
                json!(format!(
                    "local:{}",
                    Path::new(p)
                        .file_name()
                        .map(|s| s.to_string_lossy())
                        .unwrap_or_default()
                )),
            );
            match std::fs::read_to_string(p) {
                Ok(t) => t,
                Err(e) => {
                    return Envelope::new("detect-updates", EXIT_INPUT_MISSING)
                        .with_errors(vec![Diagnostic::error("E_NEW_HTML", e.to_string())]);
                }
            }
        }
        None => {
            let url = format!("{BASE}/new.html");
            match get(root, &url, None, 2) {
                Ok((200, data)) => {
                    sources.insert("new_html".into(), json!("live:200"));
                    String::from_utf8_lossy(&data).to_string()
                }
                Ok((st, _)) => {
                    return Envelope::new("detect-updates", EXIT_DATA_ERROR)
                        .with_errors(vec![Diagnostic::error("E_FETCH", format!("new.html HTTP {st}"))]);
                }
                Err(e) => {
                    return Envelope::new("detect-updates", EXIT_DATA_ERROR)
                        .with_errors(vec![Diagnostic::error("E_FETCH", e.to_string())]);
                }
            }
        }
    };
    let web_all = parse_new_html(&text);
    if web_all.is_empty() {
        return Envelope::new("detect-updates", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_PARSE", "new.html 解析为空（页面改版？）")]);
    }
    let (web_items, undated) = filter_window(&web_all, months * 30);

    let feed_items = match feed {
        Some(p) => {
            let t = match std::fs::read_to_string(p) {
                Ok(t) => t,
                Err(e) => {
                    return Envelope::new("detect-updates", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                        "E_INPUT_MISSING",
                        format!("显式 --feed 不可读：{p}（{e}）"),
                    )]);
                }
            };
            let f = parse_feed(&t);
            sources.insert(
                "feed".into(),
                json!(format!("local:{}", if f.is_some() { "ok" } else { "unavailable" })),
            );
            f
        }
        None => {
            let url = format!("{BASE}/sep.xml");
            match get(root, &url, None, 2) {
                Ok((200, data)) => {
                    let f = parse_feed(&String::from_utf8_lossy(&data));
                    sources.insert(
                        "feed".into(),
                        json!(if f.is_some() { "ok" } else { "unavailable:not-a-feed" }),
                    );
                    f
                }
                Ok((st, _)) => {
                    sources.insert("feed".into(), json!(format!("unavailable:{st}")));
                    None
                }
                Err(_) => {
                    sources.insert("feed".into(), json!("unavailable:fetch-error"));
                    None
                }
            }
        }
    };

    let baseline: Value = match std::fs::read_to_string(root.join("baseline").join("entries.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
    {
        Some(v) => v,
        None => {
            return Envelope::new("detect-updates", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_BASELINE",
                "baseline/entries.json 缺失或不可解析",
            )]);
        }
    };
    let (web_items, synced_skipped) = filter_synced(&web_items, &baseline);
    let (web_items, verified_same) = if verify_web && !web_items.is_empty() {
        verify_web_items(root, &web_items, &baseline, 120)
    } else {
        (web_items, Vec::new())
    };

    let arch_items = if archinfo {
        let slugs: Vec<Value> = match only {
            Some(list) => list.iter().map(|s| json!(s)).collect(),
            None => web_items.iter().map(|it| it["slug"].clone()).collect(),
        };
        archinfo_drift(root, &slugs, &baseline, archinfo_max)
    } else {
        Vec::new()
    };
    let queue = build_queue(&web_items, &arch_items);
    let queue_slugs: Vec<String> = queue
        .iter()
        .filter_map(|q| q["slug"].as_str().map(String::from))
        .collect();
    let feed_list = feed_items.unwrap_or_default();
    let mut doc = json!({
        "generated_at": crate::summary_sync::utcnow_iso(),
        "window_months": months,
        "sources": sources,
        "from_web": web_items,
        "from_web_undated": undated,
        "synced_skipped": synced_skipped,
        "verified_same": verified_same,
        "from_rss": feed_list,
        "from_archinfo": arch_items,
        "queue": queue,
    });

    // --no-write 只抑制默认落盘；显式 --out 一律写。
    let explicit_out = out.is_some();
    if !no_write || explicit_out {
        let out = out.unwrap_or("baseline/queue.json");
        let dst = if Path::new(out).is_absolute() {
            Path::new(out).to_path_buf()
        } else {
            root.join(out)
        };
        if let Some(parent) = dst.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let text = serde_json::to_string_pretty(&doc).unwrap_or_default() + "\n";
        if let Err(e) = crate::atomic_file::write_atomic_str(&dst, &text) {
            return Envelope::new("detect-updates", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_WRITE", e.to_string())]);
        }
        doc["written"] = json!(dst.to_string_lossy());
    }
    if let Some(md) = md {
        let dst = if Path::new(md).is_absolute() {
            Path::new(md).to_path_buf()
        } else {
            root.join(md)
        };
        if let Err(e) = crate::atomic_file::write_atomic_str(&dst, &(render_queue_md(&doc) + "\n")) {
            return Envelope::new("detect-updates", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_WRITE", format!("写队列 Markdown 失败：{e}"))]);
        }
    }
    // 1.3 门（073-A2.5b）：队列中本地有 en 件的复检；默认只报告，
    // `--en-lint-gate` 时超限退出码 1（队列自身不改变退出码）。
    let mut gate_failed = false;
    if !queue_slugs.is_empty()
        && let Some(obj) = doc.as_object_mut()
    {
        let gate = crate::checks::en_lint::lint_slugs(root, &queue_slugs, en_lint_gate);
        gate_failed = en_lint_gate && gate.get("status").and_then(|v| v.as_str()) == Some("fail");
        obj.insert("en_gate".to_string(), gate);
    }
    if quiet {
        doc = Value::Null;
    }
    let code = if gate_failed { EXIT_VIOLATION } else { EXIT_OK };
    Envelope::new("detect-updates", code).with_data(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_new_html_extracts_item() {
        let html = r#"<li><a href="entries/x/"><strong>X Title</strong></a> (A. Author) [NEW: <em>November 6, 2026</em>] <div class="small">Changes to: Main text</div>"#;
        let items = parse_new_html(html);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["slug"], "x");
        assert_eq!(items[0]["event"], "new");
        assert_eq!(items[0]["authors"], "A. Author");
        assert_eq!(items[0]["date"], "November 6, 2026");
    }

    #[test]
    fn parse_date_and_window() {
        assert_eq!(parse_date("November 6, 2026"), Some((2026, 11, 6)));
        assert_eq!(parse_date("nope"), None);
        let items = vec![json!({"slug":"x","date":"November 6, 2026"})];
        let (out, undated) = filter_window(&items, 90 * 30);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0]["when"], "2026-11-06");
        assert_eq!(undated, 0);
    }

    #[test]
    fn feed_rejects_doctype() {
        assert!(parse_feed("<!DOCTYPE feed><item></item>").is_none());
        assert!(parse_feed("<html><body>no feed</body></html>").is_none());
        let f = parse_feed("<rss><item><title>T</title><link>L</link></item></rss>").unwrap();
        assert_eq!(f.len(), 1);
        assert_eq!(f[0]["title"], "T");
    }

    #[test]
    fn queue_merges_sources_and_actions() {
        let web = vec![
            json!({"slug":"a","event":"new","when":"2026-11-01","title":"A","changes":""}),
            json!({"slug":"a","event":"revised","when":"2026-11-02","title":"A","changes":"c"}),
        ];
        let q = build_queue(&web, &[]);
        assert_eq!(q.len(), 2);
        assert_eq!(q[0]["action"], "retranslate");
        assert_eq!(q[1]["action"], "update");
    }

    // 073-A3.1 第 18 批：对齐 `test_catalog_drift.py` 的 detect_updates 组。

    const NEW_FIXTURE: &str = r#"<ul>
<li> <a href="entries/hamann/"><strong>Johann Georg Hamann</strong></a> (Gwen Griffith-Dickson) [REVISED: <em>September 23, 2026</em>]<div class="small">Changes to: Main text, Bibliography</div></li>
<li> <a href="entries/aesthetics-race/"><strong>Aesthetics and Race</strong></a> (Monique Roelofs) [NEW: <em>September 22, 2026</em>]</li>
<li> <a href="entries/old-entry/"><strong>Old Entry</strong></a> (Someone) [REVISED: <em>January 02, 2020</em>]</li>
</ul>
"#;

    #[test]
    fn parse_new_html_multi_items_with_changes() {
        let items = parse_new_html(NEW_FIXTURE);
        let slugs: Vec<&str> = items.iter().filter_map(|i| i["slug"].as_str()).collect();
        assert_eq!(slugs, vec!["hamann", "aesthetics-race", "old-entry"]);
        assert_eq!(items[0]["event"], "revised");
        assert!(items[0]["changes"].as_str().unwrap().contains("Main text"));
        assert_eq!(items[1]["event"], "new");
        assert_eq!(items[1]["title"], "Aesthetics and Race");
    }

    #[test]
    fn filter_window_excludes_old_entries() {
        // 用 365 天窗（而非脚本默认 90）避免测试随日历腐化；2020 条目仍须被排除。
        let (picked, undated) = filter_window(&parse_new_html(NEW_FIXTURE), 365);
        assert_eq!(undated, 0);
        let slugs: Vec<&str> = picked.iter().filter_map(|i| i["slug"].as_str()).collect();
        assert!(slugs.contains(&"hamann"), "{slugs:?}");
        assert!(!slugs.contains(&"old-entry"), "{slugs:?}");
    }

    #[test]
    fn filter_synced_drops_entries_pinned_after_event() {
        let base = json!({"entries": [
            {"slug": "done-one", "fetched_at": "2026-11-19T00:00:00Z"},
            {"slug": "stale-one", "fetched_at": "2026-10-26T00:00:00Z"}
        ]});
        let web = vec![
            json!({"slug": "done-one", "event": "revised", "when": "2026-11-17"}),
            json!({"slug": "stale-one", "event": "revised", "when": "2026-11-17"}),
            json!({"slug": "brand-new", "event": "new", "when": "2026-11-17"}),
        ];
        let (kept, skipped) = filter_synced(&web, &base);
        assert_eq!(skipped, 1);
        let slugs: Vec<&str> = kept.iter().filter_map(|i| i["slug"].as_str()).collect();
        assert_eq!(slugs, vec!["stale-one", "brand-new"]);
    }

    #[test]
    fn queue_merges_web_and_archinfo_sources() {
        let web = vec![
            json!({"slug": "aesthetics-race", "event": "new", "date": "September 22, 2026",
                   "when": "2026-09-22", "title": "x", "changes": ""}),
            json!({"slug": "hamann", "event": "revised", "date": "September 23, 2026",
                   "when": "2026-09-23", "title": "y", "changes": "Main text"}),
        ];
        let arch = vec![json!({"slug": "hamann", "baseline_edition": "Summer 2025",
                               "latest_edition": "Fall 2026",
                               "change_type": "substantive content change"})];
        let q = build_queue(&web, &arch);
        assert!(
            q.iter()
                .any(|r| r["slug"] == "aesthetics-race" && r["action"] == "retranslate")
        );
        assert!(q.iter().any(|r| r["slug"] == "hamann" && r["action"] == "update"));
        let ham = q.iter().find(|r| r["slug"] == "hamann").unwrap();
        assert!(ham["sources"].as_array().unwrap().len() >= 2, "{ham}");
    }

    /// C-47：显式 --feed 路径缺失或不可读必须硬错，不得静默记 unavailable 后成功。
    #[test]
    fn explicit_unreadable_feed_is_input_missing() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-detect-feed-{}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("baseline")).unwrap();
        std::fs::write(root.join("baseline/entries.json"), r#"{"entries": []}"#).unwrap();
        let html = root.join("new.html");
        std::fs::write(
            &html,
            r#"<ul><li><a href="entries/old/"><strong>Old</strong></a> [NEW: <em>January 02, 2020</em>]</li></ul>"#,
        )
        .unwrap();
        let feed = root.join("missing-sep.xml");
        let new_html = html.to_str().unwrap();
        let feed_path = feed.to_str().unwrap();
        fn args<'a>(new_html: &'a str, feed: &'a str) -> RunArgs<'a> {
            RunArgs {
                new_html: Some(new_html),
                feed: Some(feed),
                months: 3,
                archinfo: false,
                archinfo_max: 0,
                only: None,
                out: None,
                md: None,
                verify_web: false,
                no_write: true,
                en_lint_gate: false,
                quiet: false,
            }
        }
        let env = run(&root, args(new_html, feed_path));
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_INPUT_MISSING" && e.message.contains("missing-sep.xml")),
            "{:?}",
            env.errors
        );
        std::fs::write(&feed, b"\xff\xfe").unwrap();
        let env = run(&root, args(new_html, feed_path));
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(
            env.errors.iter().any(|e| e.code == "E_INPUT_MISSING"),
            "{:?}",
            env.errors
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
