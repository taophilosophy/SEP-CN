#![allow(clippy::collapsible_if, clippy::too_many_arguments)]
//! 全量抓取驱动（064 T070/T071；`tools/fetch_all.py` 移植）。
//! tokio multi-thread 编排 + spawn_blocking（ureq 阻塞客户端）；A=16／B=64 路。

use super::entry::{BaselineState, fetch_one, load_ctx};
use crate::{Diagnostic, Envelope};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;

static LOG_LOCK: Mutex<()> = Mutex::new(());

fn log_path(root: &Path) -> std::path::PathBuf {
    root.join("script").join("fetch-all-log.jsonl")
}

fn flog(root: &Path, rec: &Value) {
    let _g = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let p = log_path(root);
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)
    {
        let _ = writeln!(f, "{rec}");
    }
}

fn checkpoint(root: &Path, done: usize, failed: usize, total: usize, channels: usize) {
    let _g = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let data = json!({
        "at": crate::checks::en_source::utc_now_iso(),
        "config": {"channels": channels},
        "done": done,
        "failed": failed,
        "total": total,
        "remaining": total.saturating_sub(done + failed),
    });
    if let Ok(text) = serde_json::to_string_pretty(&data) {
        let _ = std::fs::write(root.join("script").join("fetch-all-status.json"), text);
    }
}

pub fn run(
    root: &Path,
    only: Option<&str>,
    config: Option<&str>,
    limit: Option<usize>,
    resume: bool,
    no_convert: bool,
) -> Envelope {
    let cfg_name = config.unwrap_or("B");
    let channels = match cfg_name {
        "A" => 16usize,
        "B" => 64usize,
        _ => {
            return Envelope::new("fetch", 2)
                .with_errors(vec![Diagnostic::error("E_INPUT", "--config 只能是 A 或 B")]);
        }
    };
    let (slugs, _skipped) = match super::select_slugs(root, only, limit, resume) {
        Ok(x) => x,
        Err(e) => {
            return Envelope::new("fetch", 2).with_errors(vec![Diagnostic::error("E_INPUT", e)]);
        }
    };
    let total = slugs.len();
    if total == 0 {
        return Envelope::new("fetch", 0).with_data(json!({"error": "无待处理词条"}));
    }
    let started = Instant::now();
    let state = Arc::new(Mutex::new(BaselineState::load(root)));
    let ctx = Arc::new(load_ctx(root));
    let root_arc = root.to_path_buf();
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .max_blocking_threads(channels)
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(err) => {
            return Envelope::new("fetch", 3)
                .with_errors(vec![Diagnostic::error("E_TOKIO", err.to_string())]);
        }
    };
    let results: Vec<(String, Value)> = runtime.block_on(async {
        let mut set = tokio::task::JoinSet::new();
        for slug in slugs.clone() {
            let state = Arc::clone(&state);
            let ctx = Arc::clone(&ctx);
            let root = root_arc.clone();
            set.spawn_blocking(move || {
                let rec = fetch_one(&root, &state, &ctx, &slug, false, None);
                (slug, rec)
            });
        }
        let mut out = Vec::new();
        while let Some(joined) = set.join_next().await {
            match joined {
                Ok(x) => out.push(x),
                Err(err) => out.push((
                    "<join-error>".to_string(),
                    json!({"slug": "<join-error>", "error": err.to_string()}),
                )),
            }
        }
        out
    });

    let mut fetched = 0usize;
    let mut unchanged = 0usize;
    let mut done = 0usize;
    let mut failed = 0usize;
    let mut fetch_failures: Vec<Value> = Vec::new();
    let mut to_convert: Vec<String> = Vec::new();
    for (slug, rec) in results {
        let mut entry = json!({"at": crate::checks::en_source::utc_now_iso(), "slug": slug});
        if rec.get("error").is_some() {
            failed += 1;
            entry["ok"] = json!(false);
            entry["stage"] = json!("fetch");
            entry["error"] = rec.get("error").cloned().unwrap_or(Value::Null);
            fetch_failures.push(rec.clone());
            flog(root, &entry);
            continue;
        }
        if rec.get("result").and_then(|x| x.as_str()) == Some("unchanged") {
            unchanged += 1;
            fetched += 1;
            entry["ok"] = json!(true);
            entry["unchanged"] = json!(true);
            entry["stage"] = json!("fetch");
            to_convert.push(slug.clone());
        } else {
            let mut s = state.lock().unwrap_or_else(|e| e.into_inner());
            match s.upsert(root, rec.clone()) {
                Ok(()) => {
                    fetched += 1;
                    entry["ok"] = json!(true);
                    entry["files"] = json!(
                        rec.get("files")
                            .and_then(|f| f.as_array())
                            .map(|a| a.len())
                            .unwrap_or(0)
                    );
                    entry["missing"] = rec.get("missing").cloned().unwrap_or(Value::Null);
                    entry["archive_edition"] =
                        rec.get("archive_edition").cloned().unwrap_or(Value::Null);
                    to_convert.push(slug.clone());
                }
                Err(e) => {
                    failed += 1;
                    entry["ok"] = json!(false);
                    entry["stage"] = json!("upsert");
                    entry["error"] = json!(e);
                    fetch_failures.push(json!({"slug": slug, "error": e}));
                }
            }
        }
        done += 1;
        flog(root, &entry);
        if (done + failed).is_multiple_of(25) || done + failed == total {
            checkpoint(root, done, failed, total, channels);
        }
    }
    checkpoint(root, done, failed, total, channels);

    let mut converted = 0usize;
    let mut convert_failures: Vec<Value> = Vec::new();
    if !no_convert {
        for chunk in to_convert.chunks(80) {
            let mut cmd = std::process::Command::new("python");
            cmd.arg("tools/yuanwen.py").args(chunk).current_dir(root);
            match cmd.output() {
                Ok(out) if out.status.success() => {
                    if let Ok(v) = serde_json::from_slice::<Value>(&out.stdout) {
                        converted += v
                            .get("converted")
                            .and_then(|x| x.as_array())
                            .map(|a| a.len())
                            .unwrap_or(0);
                    }
                }
                Ok(out) => {
                    let text = String::from_utf8_lossy(&out.stdout).to_string();
                    convert_failures.push(json!({"chunk": chunk, "error": text.chars().take(300).collect::<String>()}));
                }
                Err(err) => {
                    convert_failures.push(json!({"chunk": chunk, "error": err.to_string()}));
                }
            }
        }
    }
    let elapsed = started.elapsed().as_secs_f64();
    let exit = if fetch_failures.is_empty() && convert_failures.is_empty() {
        0
    } else {
        1
    };
    let mut envelope = Envelope::new("fetch", exit).with_data(json!({
        "total": total,
        "fetched": fetched,
        "unchanged": unchanged,
        "converted": converted,
        "fetch_failures": fetch_failures,
        "convert_failures": convert_failures,
        "elapsed_s": (elapsed * 10.0).round() / 10.0,
    }));
    if exit != 0 {
        envelope = envelope.with_errors(vec![Diagnostic::error("E_FETCH", "抓取或转换有失败")]);
    }
    envelope
}
