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

fn flog(root: &Path, rec: &Value) -> Result<(), String> {
    let _g = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let p = log_path(root);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("建日志目录 {} 失败：{e}", parent.display()))?;
    }
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&p)
        .map_err(|e| format!("打开日志 {} 失败：{e}", p.display()))?;
    writeln!(f, "{rec}").map_err(|e| format!("写日志 {} 失败：{e}", p.display()))?;
    f.flush().map_err(|e| format!("刷新日志 {} 失败：{e}", p.display()))?;
    Ok(())
}

fn checkpoint(root: &Path, done: usize, failed: usize, total: usize, channels: usize) -> Result<(), String> {
    let _g = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let data = json!({
        "at": crate::checks::en_source::utc_now_iso(),
        "config": {"channels": channels},
        "done": done,
        "failed": failed,
        "total": total,
        "remaining": total.saturating_sub(done + failed),
    });
    let text = serde_json::to_string_pretty(&data).map_err(|e| format!("序列化抓取状态失败：{e}"))?;
    let dir = root.join("script");
    std::fs::create_dir_all(&dir).map_err(|e| format!("建状态目录 {} 失败：{e}", dir.display()))?;
    let tmp = dir.join(format!(".fetch-all-status.json.tmp-{}", std::process::id()));
    if let Err(e) = std::fs::write(&tmp, text) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("写临时状态 {} 失败：{e}", tmp.display()));
    }
    if let Err(e) = std::fs::rename(&tmp, dir.join("fetch-all-status.json")) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("替换抓取状态失败：{e}"));
    }
    Ok(())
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
            return Envelope::new("fetch", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_INPUT", "--config 只能是 A 或 B")]);
        }
    };
    let (slugs, _skipped) = match super::select_slugs(root, only, limit, resume) {
        Ok(x) => x,
        Err(e) => {
            return Envelope::new("fetch", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_INPUT", e)]);
        }
    };
    let total = slugs.len();
    if total == 0 {
        return Envelope::new("fetch", crate::EXIT_OK).with_data(json!({"error": "无待处理词条"}));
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
            return Envelope::new("fetch", crate::EXIT_DATA_ERROR)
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
    let mut log_failed = 0usize;
    let mut log_first_error: Option<String> = None;
    let mut checkpoint_failed = 0usize;
    let mut checkpoint_first_error: Option<String> = None;
    let mut record_log = |e: String| {
        log_failed += 1;
        if log_first_error.is_none() {
            log_first_error = Some(e);
        }
    };
    let mut record_checkpoint = |e: String| {
        checkpoint_failed += 1;
        if checkpoint_first_error.is_none() {
            checkpoint_first_error = Some(e);
        }
    };
    for (slug, rec) in results {
        let mut entry = json!({"at": crate::checks::en_source::utc_now_iso(), "slug": slug});
        if rec.get("error").is_some() {
            failed += 1;
            entry["ok"] = json!(false);
            entry["stage"] = json!("fetch");
            entry["error"] = rec.get("error").cloned().unwrap_or(Value::Null);
            fetch_failures.push(rec.clone());
            if let Err(e) = flog(root, &entry) {
                record_log(e);
            }
            continue;
        }
        if rec.get("result").and_then(|x| x.as_str()) == Some("unchanged") {
            unchanged += 1;
            fetched += 1;
            entry["ok"] = json!(true);
            entry["unchanged"] = json!(true);
            entry["stage"] = json!("fetch");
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
                    entry["archive_edition"] = rec.get("archive_edition").cloned().unwrap_or(Value::Null);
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
        if let Err(e) = flog(root, &entry) {
            record_log(e);
        }
        if ((done + failed).is_multiple_of(25) || done + failed == total)
            && let Err(e) = checkpoint(root, done, failed, total, channels)
        {
            record_checkpoint(e);
        }
    }
    if let Err(e) = checkpoint(root, done, failed, total, channels) {
        record_checkpoint(e);
    }

    let mut converted = 0usize;
    let mut convert_failures: Vec<Value> = Vec::new();
    if !no_convert {
        // 只转真变更件，且走 Rust 正式转换链（ADR-0121 normalize）。
        // 不再调 Python yuanwen.py：旧转换器会回退 en/ 的格式归一，且把所有
        // unchanged 件也重转，触发 ADR-0120 的千文件线。
        for slug in &to_convert {
            let env = crate::yuanwen::entry_slug(root, slug, true, true);
            if env.exit_code == 0 {
                converted += 1;
            } else {
                convert_failures.push(json!({
                    "slug": slug,
                    "exit_code": env.exit_code,
                    "errors": env.errors,
                }));
            }
        }
    }
    let elapsed = started.elapsed().as_secs_f64();
    let runtime_failed = !fetch_failures.is_empty() || !convert_failures.is_empty();
    let logging_failed = log_failed > 0 || checkpoint_failed > 0;
    let exit = if runtime_failed || logging_failed { 1 } else { 0 };
    let mut data = json!({
        "total": total,
        "fetched": fetched,
        "unchanged": unchanged,
        "converted": converted,
        "fetch_failures": fetch_failures,
        "convert_failures": convert_failures,
        "elapsed_s": (elapsed * 10.0).round() / 10.0,
    });
    if logging_failed {
        data["log_failures"] = json!(log_failed);
        data["checkpoint_failures"] = json!(checkpoint_failed);
        data["log_first_error"] = json!(log_first_error);
        data["checkpoint_first_error"] = json!(checkpoint_first_error);
    }
    let mut envelope = Envelope::new("fetch", exit).with_data(data);
    if exit != 0 {
        let mut errors = Vec::new();
        if runtime_failed {
            errors.push(Diagnostic::error("E_FETCH", "抓取或转换有失败"));
        }
        if logging_failed {
            errors.push(Diagnostic::error(
                "E_LOG",
                format!(
                    "抓取留痕写入失败（日志 {log_failed}、状态 {checkpoint_failed}）：{}",
                    log_first_error
                        .or(checkpoint_first_error)
                        .unwrap_or_else(|| "未知错误".to_string())
                ),
            ));
        }
        envelope = envelope.with_errors(errors);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn unique_root(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-fetch-all-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("root");
        root
    }

    #[test]
    fn invalid_config_rejected_before_catalog_read() {
        let root = unique_root("config");
        let env = run(&root, None, Some("C"), None, false, true);
        assert_eq!(env.exit_code, 2);
        assert!(env.errors.iter().any(|e| e.code == "E_INPUT"), "{:?}", env.errors);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn missing_and_empty_catalog_yield_zero_total() {
        let root = unique_root("catalog");
        // 无清单 → 输入错误
        let env = run(&root, None, Some("B"), None, false, true);
        assert_eq!(env.exit_code, 2);
        assert!(env.errors.iter().any(|e| e.code == "E_INPUT"));
        // 空清单 → 无待处理词条，不启动运行时
        std::fs::create_dir_all(root.join("baseline")).unwrap();
        std::fs::write(root.join("baseline/catalog.json"), r#"{"items": []}"#).unwrap();
        let env2 = run(&root, None, Some("A"), None, false, true);
        assert_eq!(env2.exit_code, crate::EXIT_OK);
        assert_eq!(env2.data["error"].as_str(), Some("无待处理词条"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn resume_skips_complete_entries_without_network() {
        let root = unique_root("resume");
        std::fs::create_dir_all(root.join("baseline")).unwrap();
        std::fs::create_dir_all(root.join("html/x")).unwrap();
        std::fs::write(root.join("html/x/a.html"), "<html></html>").unwrap();
        std::fs::write(root.join("baseline/catalog.json"), r#"{"items": [{"slug": "alpha"}]}"#).unwrap();
        std::fs::write(
            root.join("baseline/entries.json"),
            r#"{"entries": [{"slug": "alpha", "files": [{"path": "html/x/a.html"}]}]}"#,
        )
        .unwrap();
        let env = run(&root, None, Some("B"), None, true, true);
        assert_eq!(env.exit_code, crate::EXIT_OK);
        assert_eq!(env.data["error"].as_str(), Some("无待处理词条"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn flog_appends_jsonl_and_checkpoint_writes_status() {
        let root = unique_root("log");
        std::fs::create_dir_all(root.join("script")).unwrap();
        flog(&root, &json!({"slug": "alpha", "ok": true})).expect("flog alpha");
        flog(&root, &json!({"slug": "beta", "ok": false})).expect("flog beta");
        let log = std::fs::read_to_string(log_path(&root)).expect("log");
        assert_eq!(log.lines().count(), 2);
        assert!(log.lines().next().unwrap().contains("\"alpha\""));
        checkpoint(&root, 3, 1, 8, 64).expect("checkpoint");
        let status: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("script/fetch-all-status.json")).expect("status"))
                .expect("json");
        assert_eq!(status["done"], 3);
        assert_eq!(status["failed"], 1);
        assert_eq!(status["total"], 8);
        assert_eq!(status["remaining"], 4);
        assert_eq!(status["config"]["channels"], 64);
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn flog_and_checkpoint_report_write_failures() {
        let root = unique_root("log-fail");
        std::fs::write(root.join("script"), b"blocked").expect("block script dir");
        let log_err = flog(&root, &json!({"slug": "alpha", "ok": true})).expect_err("flog 应失败");
        assert!(log_err.contains("script"), "{log_err}");
        let cp_err = checkpoint(&root, 1, 0, 2, 64).expect_err("checkpoint 应失败");
        assert!(cp_err.contains("script"), "{cp_err}");
        std::fs::remove_dir_all(root).ok();
    }
}
